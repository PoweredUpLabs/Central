//! One-shot CLI fallback (`AGT.RTR.210.504.COR`, #142 decision 9).
//!
//! For CLI agents with no ACP mode: run the owner's own command once per turn, from a
//! per-provider template such as `claude -p {prompt}`, and return its stdout as one reply.
//! No tools and no writes: the CLI gets the prompt and nothing else, and Central never
//! offers it its MCP server. A run that takes longer than the timeout (120 s by default)
//! is killed and reported as an error.
//!
//! The template is split on whitespace, and `{prompt}` stands for one whole argument, so
//! the prompt is never parsed by a shell. With no `{prompt}` in the template the prompt goes
//! to the program's stdin.

use std::io::{Read, Write};
use std::path::PathBuf;
use std::process::{Child, Command, Stdio};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use crate::agent::provider::{
    AgentProvider, ProviderCapabilities, ProviderError, ProviderEvent, ProviderRequest,
    ProviderStream, ProviderUsage, ProviderWire,
};

/// Default limit for one run.
pub const DEFAULT_TIMEOUT: Duration = Duration::from_secs(120);

const PROMPT_TOKEN: &str = "{prompt}";

/// A one-shot CLI provider built from a launch template.
pub struct OneShotCli {
    program: String,
    args: Vec<String>,
    env: Vec<(String, String)>,
    cwd: Option<PathBuf>,
    timeout: Duration,
    running: Arc<Mutex<Option<u32>>>,
    cancelled: Arc<Mutex<bool>>,
}

impl OneShotCli {
    /// Build from a template like `claude -p {prompt}`. Fails on an empty template.
    pub fn from_template(template: &str) -> Result<Self, ProviderError> {
        let mut parts = template.split_whitespace().map(str::to_string);
        let program = parts
            .next()
            .ok_or_else(|| ProviderError::Message("one-shot template is empty".into()))?;
        Ok(Self {
            program,
            args: parts.collect(),
            env: Vec::new(),
            cwd: None,
            timeout: DEFAULT_TIMEOUT,
            running: Arc::new(Mutex::new(None)),
            cancelled: Arc::new(Mutex::new(false)),
        })
    }

    #[must_use]
    pub fn with_timeout(mut self, timeout: Duration) -> Self {
        self.timeout = timeout;
        self
    }

    /// Extra environment for the CLI (for example its own API key). Never logged.
    #[must_use]
    pub fn with_env(mut self, key: impl Into<String>, value: impl Into<String>) -> Self {
        self.env.push((key.into(), value.into()));
        self
    }

    /// Working folder, a folder under the app data dir (#142 decision 7).
    #[must_use]
    pub fn with_cwd(mut self, dir: impl Into<PathBuf>) -> Self {
        self.cwd = Some(dir.into());
        self
    }

    pub fn timeout(&self) -> Duration {
        self.timeout
    }

    /// The prompt sent to the CLI: the last user message.
    fn prompt(request: &ProviderRequest) -> Option<String> {
        request
            .messages
            .iter()
            .rev()
            .find(|m| m.role == "user")
            .map(|m| m.content.clone())
    }

    fn run(&self, prompt: &str) -> Result<String, ProviderEvent> {
        let uses_arg = self.args.iter().any(|a| a.contains(PROMPT_TOKEN));
        let args: Vec<String> = self
            .args
            .iter()
            .map(|a| a.replace(PROMPT_TOKEN, prompt))
            .collect();
        let mut cmd = Command::new(&self.program);
        cmd.args(&args)
            .envs(self.env.iter().map(|(k, v)| (k.as_str(), v.as_str())))
            .stdin(if uses_arg {
                Stdio::null()
            } else {
                Stdio::piped()
            })
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        if let Some(dir) = &self.cwd {
            cmd.current_dir(dir);
        }
        #[cfg(unix)]
        {
            use std::os::unix::process::CommandExt;
            cmd.process_group(0);
        }
        let mut child = cmd.spawn().map_err(|err| {
            ProviderEvent::Error(format!("could not start {}: {err}", self.program))
        })?;
        if !uses_arg {
            if let Some(mut stdin) = child.stdin.take() {
                let _ = stdin.write_all(prompt.as_bytes());
            }
        }
        // Read the pipes on their own threads so a chatty CLI can't fill a pipe and stall.
        let stdout = child.stdout.take().map(spawn_reader);
        let stderr = child.stderr.take().map(spawn_reader);
        *lock(&self.running) = Some(child.id());

        let outcome = wait_with_timeout(&mut child, self.timeout, &self.cancelled);
        *lock(&self.running) = None;
        let out = stdout.and_then(|h| h.join().ok()).unwrap_or_default();
        let err = stderr.and_then(|h| h.join().ok()).unwrap_or_default();

        if *lock(&self.cancelled) {
            return Err(ProviderEvent::Cancelled);
        }
        match outcome {
            Wait::Exited(true) => Ok(out.trim().to_string()),
            Wait::Exited(false) => {
                let detail = err.lines().find(|l| !l.trim().is_empty()).unwrap_or("");
                Err(ProviderEvent::Error(format!(
                    "{} exited with an error{}{detail}",
                    self.program,
                    if detail.is_empty() { "" } else { ": " }
                )))
            }
            Wait::TimedOut => Err(ProviderEvent::Error(format!(
                "{} took longer than {} s and was stopped",
                self.program,
                self.timeout.as_secs()
            ))),
            Wait::Failed(msg) => Err(ProviderEvent::Error(msg)),
        }
    }
}

impl AgentProvider for OneShotCli {
    fn wire(&self) -> ProviderWire {
        ProviderWire::OneShotCli
    }

    fn capabilities(&self) -> ProviderCapabilities {
        ProviderCapabilities {
            streaming: false,
            tools: false,
        }
    }

    /// Runs the CLI once and blocks until it exits, times out or is cancelled. Any tools in
    /// the request are ignored: a one-shot CLI never makes tool calls.
    fn start(&self, request: ProviderRequest) -> Result<ProviderStream, ProviderError> {
        let prompt = Self::prompt(&request)
            .ok_or_else(|| ProviderError::Message("no user message to send".into()))?;
        *lock(&self.cancelled) = false;
        let events = match self.run(&prompt) {
            Ok(text) => vec![
                ProviderEvent::TextDelta(text),
                ProviderEvent::Done {
                    usage: ProviderUsage::default(),
                },
            ],
            Err(event) => vec![event],
        };
        Ok(ProviderStream::from_events(events))
    }

    fn cancel(&self) {
        *lock(&self.cancelled) = true;
        if let Some(pid) = *lock(&self.running) {
            kill_tree(pid);
        }
    }
}

enum Wait {
    Exited(bool),
    TimedOut,
    Failed(String),
}

fn wait_with_timeout(child: &mut Child, timeout: Duration, cancelled: &Mutex<bool>) -> Wait {
    let start = Instant::now();
    loop {
        match child.try_wait() {
            Ok(Some(status)) => return Wait::Exited(status.success()),
            Ok(None) if *lock(cancelled) => {
                kill_tree(child.id());
                let _ = child.kill();
                let _ = child.wait();
                return Wait::Exited(false);
            }
            Ok(None) if start.elapsed() >= timeout => {
                kill_tree(child.id());
                let _ = child.kill();
                let _ = child.wait();
                return Wait::TimedOut;
            }
            Ok(None) => std::thread::sleep(Duration::from_millis(20)),
            Err(err) => return Wait::Failed(err.to_string()),
        }
    }
}

fn spawn_reader<R: Read + Send + 'static>(mut pipe: R) -> std::thread::JoinHandle<String> {
    std::thread::spawn(move || {
        let mut buf = Vec::new();
        let _ = pipe.read_to_end(&mut buf);
        String::from_utf8_lossy(&buf).into_owned()
    })
}

#[cfg(unix)]
fn kill_tree(pid: u32) {
    if let Ok(raw) = i32::try_from(pid) {
        if raw > 0 {
            let _ = nix::sys::signal::killpg(
                nix::unistd::Pid::from_raw(raw),
                nix::sys::signal::Signal::SIGKILL,
            );
        }
    }
}

#[cfg(not(unix))]
fn kill_tree(pid: u32) {
    // Windows: the leader is killed by `Child::kill` in the wait loop; children it started
    // are not swept here (tech debt in #159; the ACP path uses the Job Object supervisor).
    let _ = pid;
}

fn lock<T>(m: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    m.lock().unwrap_or_else(std::sync::PoisonError::into_inner)
}
