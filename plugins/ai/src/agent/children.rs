//! Child-process supervisor for CLI agents and outside MCP servers (`PLG.AIX.660.201.COR`).
//!
//! CLI agents spoken to over ACP and outside MCP servers on stdio are the owner's own
//! installed programs. Central starts them, talks to them over their pipes and must be
//! able to stop every one of them, including anything they started in turn, so no
//! process is left behind (#142 decision 4).
//!
//! The supervisor lives in the AI plugin, not in `ext-runtime`: plugins depend only on the
//! plugin SDK (#213 decision 6), and core stays free of AI code.
//!
//! * **Linux and macOS:** each child leads its own process group. [`ChildSupervisor::cancel`]
//!   sends `SIGTERM` to the group; [`ChildSupervisor::kill`] sends `SIGTERM`, waits the grace
//!   period (2 s by default) and then sends `SIGKILL` to the whole group, so grandchildren
//!   go too.
//! * **Windows:** each child is put in a Job Object with kill-on-close, so closing the job
//!   (or Central exiting) ends the child and everything it started. A bare program name is
//!   resolved through `PATH` and `PATHEXT` before spawning, so npm's `.cmd` shims launch.

use std::collections::HashMap;
use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::process::{ExitStatus, Stdio};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use tokio::process::{Child, ChildStderr, ChildStdin, ChildStdout, Command};

/// Default wait between the polite stop signal and the forced kill.
pub const DEFAULT_GRACE: Duration = Duration::from_secs(2);

/// What to start: program, arguments, extra environment and working folder.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ChildSpec {
    /// Program name or path. A bare name is looked up on `PATH` (and `PATHEXT` on Windows).
    pub program: String,
    pub args: Vec<String>,
    /// Extra environment variables. Secrets for outside servers travel only here, never in
    /// arguments, prompts or logs.
    pub env: Vec<(String, String)>,
    pub cwd: Option<PathBuf>,
}

impl ChildSpec {
    pub fn new(program: impl Into<String>) -> Self {
        Self {
            program: program.into(),
            ..Self::default()
        }
    }

    #[must_use]
    pub fn arg(mut self, arg: impl Into<String>) -> Self {
        self.args.push(arg.into());
        self
    }

    #[must_use]
    pub fn args<I, S>(mut self, args: I) -> Self
    where
        I: IntoIterator<Item = S>,
        S: Into<String>,
    {
        self.args.extend(args.into_iter().map(Into::into));
        self
    }

    #[must_use]
    pub fn env(mut self, key: impl Into<String>, value: impl Into<String>) -> Self {
        self.env.push((key.into(), value.into()));
        self
    }

    #[must_use]
    pub fn cwd(mut self, dir: impl Into<PathBuf>) -> Self {
        self.cwd = Some(dir.into());
        self
    }
}

/// Supervisor-wide id of a child; never reused within one supervisor.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct ChildId(pub u64);

/// A started child: its id, operating-system pid and the pipes the caller talks over.
#[derive(Debug)]
pub struct SupervisedChild {
    pub id: ChildId,
    pub pid: u32,
    pub stdin: ChildStdin,
    pub stdout: ChildStdout,
    pub stderr: ChildStderr,
}

#[derive(Debug, thiserror::Error)]
pub enum ChildError {
    #[error("program not found: {0}")]
    NotFound(String),
    #[error("could not start {program}: {source}")]
    Spawn {
        program: String,
        #[source]
        source: std::io::Error,
    },
    #[error("no such child: {0:?}")]
    Unknown(ChildId),
    #[error("could not stop child {id:?}: {message}")]
    Stop { id: ChildId, message: String },
}

struct Entry {
    child: Child,
    #[cfg_attr(not(unix), allow(dead_code))]
    pid: u32,
    #[cfg(windows)]
    job: win::Job,
}

/// Starts, tracks and stops child processes for the AI plugin.
///
/// Cloning shares the same set of children. Dropping the last clone forcibly ends every
/// child still running.
#[derive(Clone)]
pub struct ChildSupervisor {
    inner: Arc<Inner>,
}

struct Inner {
    children: Mutex<HashMap<ChildId, Entry>>,
    next_id: AtomicU64,
    grace: Duration,
}

impl Default for ChildSupervisor {
    fn default() -> Self {
        Self::new()
    }
}

impl ChildSupervisor {
    pub fn new() -> Self {
        Self::with_grace(DEFAULT_GRACE)
    }

    /// Supervisor whose [`kill`](Self::kill) waits `grace` before forcing.
    pub fn with_grace(grace: Duration) -> Self {
        Self {
            inner: Arc::new(Inner {
                children: Mutex::new(HashMap::new()),
                next_id: AtomicU64::new(1),
                grace,
            }),
        }
    }

    pub fn grace(&self) -> Duration {
        self.inner.grace
    }

    /// Start `spec` with piped stdin, stdout and stderr. Needs a Tokio runtime.
    pub fn spawn(&self, spec: &ChildSpec) -> Result<SupervisedChild, ChildError> {
        let program = resolve_for_platform(&spec.program)?;
        let mut cmd = Command::new(&program);
        cmd.args(&spec.args)
            .envs(spec.env.iter().map(|(k, v)| (k.as_str(), v.as_str())))
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .kill_on_drop(true);
        if let Some(dir) = &spec.cwd {
            cmd.current_dir(dir);
        }
        #[cfg(unix)]
        cmd.process_group(0);
        #[cfg(windows)]
        {
            // Never flash a console window for a background agent.
            const CREATE_NO_WINDOW: u32 = 0x0800_0000;
            cmd.creation_flags(CREATE_NO_WINDOW);
        }

        let mut child = cmd.spawn().map_err(|source| ChildError::Spawn {
            program: spec.program.clone(),
            source,
        })?;
        let pid = child.id().unwrap_or_default();

        #[cfg(windows)]
        let job = match win::Job::for_child(&child) {
            Ok(job) => job,
            Err(err) => {
                let _ = child.start_kill();
                return Err(ChildError::Spawn {
                    program: spec.program.clone(),
                    source: err,
                });
            }
        };

        let (Some(stdin), Some(stdout), Some(stderr)) =
            (child.stdin.take(), child.stdout.take(), child.stderr.take())
        else {
            let _ = child.start_kill();
            return Err(ChildError::Spawn {
                program: spec.program.clone(),
                source: std::io::Error::other("child pipes missing"),
            });
        };

        let id = ChildId(self.inner.next_id.fetch_add(1, Ordering::Relaxed));
        self.lock().insert(
            id,
            Entry {
                child,
                pid,
                #[cfg(windows)]
                job,
            },
        );
        Ok(SupervisedChild {
            id,
            pid,
            stdin,
            stdout,
            stderr,
        })
    }

    /// Ids of children still tracked, oldest first. Children that exited are dropped first.
    pub fn ids(&self) -> Vec<ChildId> {
        let mut map = self.lock();
        reap(&mut map);
        let mut ids: Vec<_> = map.keys().copied().collect();
        ids.sort();
        ids
    }

    /// Number of children still running.
    pub fn live_count(&self) -> usize {
        self.ids().len()
    }

    /// Whether `id` is still running.
    pub fn is_running(&self, id: ChildId) -> bool {
        let mut map = self.lock();
        reap(&mut map);
        map.contains_key(&id)
    }

    /// Ask `id` to stop (`SIGTERM` to its process group; on Windows the job is ended,
    /// since console programs have no polite stop). The child stays tracked until it exits.
    pub fn cancel(&self, id: ChildId) -> Result<(), ChildError> {
        let map = self.lock();
        let entry = map.get(&id).ok_or(ChildError::Unknown(id))?;
        terminate(entry).map_err(|message| ChildError::Stop { id, message })
    }

    /// Stop `id`: polite signal, wait up to the grace period, then force-kill the child and
    /// everything it started. Returns the child's exit status.
    pub async fn kill(&self, id: ChildId) -> Result<ExitStatus, ChildError> {
        let entry = self.lock().remove(&id).ok_or(ChildError::Unknown(id))?;
        stop_entry(id, entry, self.inner.grace).await
    }

    /// Stop every child at once (Stop all, #141). All children get the polite signal
    /// together, so the whole set is gone within one grace period.
    pub async fn kill_all(&self) -> Vec<(ChildId, Result<ExitStatus, ChildError>)> {
        let entries: Vec<(ChildId, Entry)> = self.lock().drain().collect();
        let grace = self.inner.grace;
        let mut tasks = Vec::with_capacity(entries.len());
        for (id, entry) in entries {
            tasks.push(tokio::spawn(async move {
                (id, stop_entry(id, entry, grace).await)
            }));
        }
        let mut out = Vec::with_capacity(tasks.len());
        for task in tasks {
            if let Ok(result) = task.await {
                out.push(result);
            }
        }
        out.sort_by_key(|(id, _)| *id);
        out
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, HashMap<ChildId, Entry>> {
        self.inner
            .children
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
    }
}

impl Drop for Inner {
    fn drop(&mut self) {
        let map = self
            .children
            .get_mut()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        for entry in map.values_mut() {
            force(entry);
        }
    }
}

fn reap(map: &mut HashMap<ChildId, Entry>) {
    map.retain(|_, entry| matches!(entry.child.try_wait(), Ok(None)));
}

async fn stop_entry(
    id: ChildId,
    mut entry: Entry,
    grace: Duration,
) -> Result<ExitStatus, ChildError> {
    if let Ok(Some(status)) = entry.child.try_wait() {
        // The leader is gone; make sure nothing it started survives.
        force(&mut entry);
        return Ok(status);
    }
    terminate(&entry).map_err(|message| ChildError::Stop { id, message })?;
    let status = match tokio::time::timeout(grace, entry.child.wait()).await {
        Ok(Ok(status)) => Some(status),
        Ok(Err(err)) => {
            return Err(ChildError::Stop {
                id,
                message: err.to_string(),
            })
        }
        Err(_) => None,
    };
    // Always sweep the group: grandchildren outlive a leader that exited politely.
    force(&mut entry);
    match status {
        Some(status) => Ok(status),
        None => entry.child.wait().await.map_err(|err| ChildError::Stop {
            id,
            message: err.to_string(),
        }),
    }
}

#[cfg(unix)]
fn group_signal(pid: u32, signal: nix::sys::signal::Signal) -> Result<(), String> {
    use nix::errno::Errno;
    use nix::unistd::Pid;
    let Ok(raw) = i32::try_from(pid) else {
        return Err(format!("pid {pid} out of range"));
    };
    if raw <= 0 {
        return Err("child has no pid".into());
    }
    match nix::sys::signal::killpg(Pid::from_raw(raw), signal) {
        Ok(()) | Err(Errno::ESRCH) => Ok(()),
        Err(err) => Err(err.to_string()),
    }
}

#[cfg(unix)]
fn terminate(entry: &Entry) -> Result<(), String> {
    group_signal(entry.pid, nix::sys::signal::Signal::SIGTERM)
}

#[cfg(unix)]
fn force(entry: &mut Entry) {
    let _ = group_signal(entry.pid, nix::sys::signal::Signal::SIGKILL);
    let _ = entry.child.start_kill();
}

#[cfg(windows)]
fn terminate(entry: &Entry) -> Result<(), String> {
    entry.job.terminate().map_err(|err| err.to_string())
}

#[cfg(windows)]
fn force(entry: &mut Entry) {
    let _ = entry.job.terminate();
    let _ = entry.child.start_kill();
}

#[cfg(not(any(unix, windows)))]
fn terminate(entry: &Entry) -> Result<(), String> {
    let _ = entry;
    Ok(())
}

#[cfg(not(any(unix, windows)))]
fn force(entry: &mut Entry) {
    let _ = entry.child.start_kill();
}

fn resolve_for_platform(program: &str) -> Result<PathBuf, ChildError> {
    if program.trim().is_empty() {
        return Err(ChildError::NotFound(program.to_string()));
    }
    if cfg!(windows) {
        let path = std::env::var_os("PATH").unwrap_or_default();
        let pathext =
            std::env::var_os("PATHEXT").unwrap_or_else(|| OsString::from(".COM;.EXE;.BAT;.CMD"));
        resolve_program(program, &path, Some(&pathext))
            .ok_or_else(|| ChildError::NotFound(program.to_string()))
    } else {
        // The OS searches PATH itself; keep the name as given.
        Ok(PathBuf::from(program))
    }
}

/// Find `program` the way a Windows shell would: a name with a folder or extension is used
/// as is (with `PATHEXT` tried when it has no extension), and a bare name is looked for in
/// each `PATH` folder with each `PATHEXT` extension in turn (`.cmd` shims from npm
/// included). With `pathext` of `None` only the exact name is tried. Pure, so it is tested
/// on every platform.
pub fn resolve_program(
    program: &str,
    path_var: &std::ffi::OsStr,
    pathext: Option<&std::ffi::OsStr>,
) -> Option<PathBuf> {
    let exts: Vec<String> = pathext
        .and_then(|p| p.to_str())
        .map(|p| {
            p.split(';')
                .map(str::trim)
                .filter(|e| !e.is_empty())
                .map(|e| e.to_ascii_lowercase())
                .collect()
        })
        .unwrap_or_default();
    let candidate = Path::new(program);
    let has_ext = candidate.extension().is_some();
    let has_dir = candidate.components().count() > 1 || candidate.is_absolute();

    let try_dir = |base: &Path| -> Option<PathBuf> {
        let exact = base.join(program);
        if has_ext && exact.is_file() {
            return Some(exact);
        }
        for ext in &exts {
            let with_ext = base.join(format!("{program}{ext}"));
            if with_ext.is_file() {
                return Some(with_ext);
            }
        }
        if exts.is_empty() && exact.is_file() {
            return Some(exact);
        }
        None
    };

    if has_dir {
        return try_dir(Path::new(""));
    }
    std::env::split_paths(path_var).find_map(|dir| try_dir(&dir))
}

#[cfg(windows)]
mod win {
    use std::io;

    use windows_sys::Win32::Foundation::{CloseHandle, HANDLE};
    use windows_sys::Win32::System::JobObjects::{
        AssignProcessToJobObject, CreateJobObjectW, JobObjectExtendedLimitInformation,
        SetInformationJobObject, TerminateJobObject, JOBOBJECT_EXTENDED_LIMIT_INFORMATION,
        JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE,
    };

    /// A Job Object holding one child and everything it starts; closing it kills them all.
    pub(super) struct Job(HANDLE);

    // SAFETY: a job handle is a kernel object handle, usable from any thread.
    unsafe impl Send for Job {}
    // SAFETY: as above; the methods only pass the handle to thread-safe kernel calls.
    unsafe impl Sync for Job {}

    impl Job {
        pub(super) fn for_child(child: &tokio::process::Child) -> io::Result<Self> {
            let process = child
                .raw_handle()
                .ok_or_else(|| io::Error::other("child already exited"))?;
            // SAFETY: plain Win32 calls with valid arguments; every handle is checked.
            unsafe {
                let job = CreateJobObjectW(std::ptr::null(), std::ptr::null());
                if job.is_null() {
                    return Err(io::Error::last_os_error());
                }
                let job = Job(job);
                let mut info: JOBOBJECT_EXTENDED_LIMIT_INFORMATION = std::mem::zeroed();
                info.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;
                let size =
                    u32::try_from(std::mem::size_of::<JOBOBJECT_EXTENDED_LIMIT_INFORMATION>())
                        .unwrap_or(u32::MAX);
                if SetInformationJobObject(
                    job.0,
                    JobObjectExtendedLimitInformation,
                    std::ptr::from_ref(&info).cast(),
                    size,
                ) == 0
                {
                    return Err(io::Error::last_os_error());
                }
                if AssignProcessToJobObject(job.0, process as HANDLE) == 0 {
                    return Err(io::Error::last_os_error());
                }
                Ok(job)
            }
        }

        pub(super) fn terminate(&self) -> io::Result<()> {
            // SAFETY: the handle is owned by `self` and still open.
            if unsafe { TerminateJobObject(self.0, 1) } == 0 {
                return Err(io::Error::last_os_error());
            }
            Ok(())
        }
    }

    impl Drop for Job {
        fn drop(&mut self) {
            // SAFETY: closing the handle we own; kill-on-close ends any process left.
            unsafe {
                CloseHandle(self.0);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resolve_program_finds_cmd_shim_through_pathext() {
        let dir = tempfile::tempdir().expect("tempdir");
        std::fs::write(dir.path().join("gemini.cmd"), "@echo off").expect("write");
        let path = std::env::join_paths([dir.path()]).expect("join");
        let found = resolve_program("gemini", &path, Some(".COM;.EXE;.BAT;.CMD".as_ref()));
        assert_eq!(found, Some(dir.path().join("gemini.cmd")));
        assert_eq!(
            resolve_program("missing", &path, Some(".EXE;.CMD".as_ref())),
            None
        );
        // An explicit extension is used as given.
        assert_eq!(
            resolve_program("gemini.cmd", &path, Some(".EXE".as_ref())),
            Some(dir.path().join("gemini.cmd"))
        );
    }
}
