//! Background scan for delegated Tasks (`AGT.RUN.510.502.COR`): once at start, then every
//! minute while the AI plugin is on.

use std::sync::{Arc, Condvar, Mutex, MutexGuard, OnceLock, PoisonError};
use std::thread;
use std::time::Duration;

use central_plugin_sdk::Host;

use super::dispatch::TaskDispatcher;
use crate::agent::schedule::ai_enabled;
use crate::voice::app::host_ctx::with_ai_host;

const SCAN_EVERY: Duration = Duration::from_secs(60);
/// The plugin starts before the vault opens, so the first scan retries until it can read.
const RETRY_FIRST_SCAN: Duration = Duration::from_secs(2);

/// Lends the plugin's host to a closure; false when there is none yet.
pub type HostSource = Arc<dyn Fn(&mut dyn FnMut(&dyn Host)) -> bool + Send + Sync>;

/// Tells one started loop, and every scan it began, to stop.
#[derive(Default)]
pub struct StopSignal {
    state: Mutex<SignalState>,
    changed: Condvar,
}

#[derive(Default)]
struct SignalState {
    stopped: bool,
    wake: bool,
}

impl StopSignal {
    fn state(&self) -> MutexGuard<'_, SignalState> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }

    pub fn is_stopped(&self) -> bool {
        self.state().stopped
    }

    pub fn stop(&self) {
        self.state().stopped = true;
        self.changed.notify_all();
    }

    fn wake(&self) {
        self.state().wake = true;
        self.changed.notify_all();
    }

    /// Wait for the next tick. False once stopped.
    fn wait(&self, time: Duration) -> bool {
        let (mut st, _) = self
            .changed
            .wait_timeout_while(self.state(), time, |s| !s.stopped && !s.wake)
            .unwrap_or_else(PoisonError::into_inner);
        st.wake = false;
        !st.stopped
    }
}

/// The timer around a [`TaskDispatcher`].
pub struct DispatchLoop {
    dispatcher: TaskDispatcher,
    hosts: HostSource,
    interval: Duration,
    current: Mutex<Option<Arc<StopSignal>>>,
}

impl DispatchLoop {
    pub fn new(dispatcher: TaskDispatcher, hosts: HostSource, interval: Duration) -> Self {
        Self {
            dispatcher,
            hosts,
            interval,
            current: Mutex::new(None),
        }
    }

    fn current(&self) -> MutexGuard<'_, Option<Arc<StopSignal>>> {
        self.current.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Start scanning, or scan right away when already started.
    pub fn start(&self) {
        let mut current = self.current();
        if let Some(signal) = current.as_ref() {
            signal.wake();
            return;
        }
        let signal = Arc::new(StopSignal::default());
        let (dispatcher, hosts, interval, stop) = (
            self.dispatcher.clone(),
            self.hosts.clone(),
            self.interval,
            signal.clone(),
        );
        let started = thread::Builder::new()
            .name("agent-tasks".into())
            .spawn(move || run_loop(&dispatcher, &hosts, interval, &stop));
        match started {
            Ok(_) => *current = Some(signal),
            Err(e) => tracing::warn!("agent task scan did not start: {e}"),
        }
    }

    /// Stop scanning, cancel what runs and drop its result. Never waits for a provider. With
    /// a host, tasks go back to To do now; without one, each run puts its own task back.
    pub fn stop(&self, host: Option<&dyn Host>) {
        let Some(signal) = self.current().take() else {
            return;
        };
        signal.stop();
        self.dispatcher.abort_all(host);
    }
}

fn run_loop(
    dispatcher: &TaskDispatcher,
    hosts: &HostSource,
    interval: Duration,
    stop: &Arc<StopSignal>,
) {
    let mut ready = false;
    loop {
        if stop.is_stopped() {
            return;
        }
        let mut queue = Vec::new();
        hosts(&mut |host| {
            if !ai_enabled(host) {
                ready = true;
                return;
            }
            match dispatcher.load_queue(host) {
                Ok(tasks) => {
                    ready = true;
                    queue = tasks;
                }
                Err(e) if ready => tracing::warn!("agent task scan failed: {e}"),
                Err(_) => {}
            }
        });
        if !queue.is_empty() {
            // On its own thread, so a slow agent never delays the next scan. Agents that are
            // still busy then are skipped.
            let (dispatcher, hosts, stop) = (dispatcher.clone(), hosts.clone(), stop.clone());
            let scan = thread::Builder::new()
                .name("agent-task-run".into())
                .spawn(move || {
                    hosts(&mut |host| dispatcher.run_queue(host, std::mem::take(&mut queue), &stop))
                });
            if let Err(e) = scan {
                tracing::warn!("agent task run did not start: {e}");
            }
        }
        let time = if ready {
            interval
        } else {
            interval.min(RETRY_FIRST_SCAN)
        };
        if !stop.wait(time) {
            return;
        }
    }
}

fn app_loop() -> &'static DispatchLoop {
    static LOOP: OnceLock<DispatchLoop> = OnceLock::new();
    LOOP.get_or_init(|| {
        DispatchLoop::new(
            TaskDispatcher::new(),
            Arc::new(|f| with_ai_host(|host| f(host)).is_some()),
            SCAN_EVERY,
        )
    })
}

/// Start the app's task scan: on activate, and when AI is switched on.
pub fn start() {
    app_loop().start();
}

/// Stop the app's task scan: on uninstall, and when AI is switched off.
pub fn stop(host: Option<&dyn Host>) {
    app_loop().stop(host);
}
