//! Linux-only scheduler integration for host-approved leaf or namespace actions.
//! No arbitrary graph-supplied commands or unsandboxed fallback.
use crate::scheduler::{Lease, Outcome, Scheduler, SchedulerError, State};
use std::collections::BTreeMap;
use std::io;
use std::path::{Component, Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

#[derive(Debug)]
pub enum ProcessError {
    Scheduler(SchedulerError),
    InvalidConfiguration,
    IsolationRequired,
    Invariant,
    ProcessIo { task: String, source: io::Error },
}
impl From<SchedulerError> for ProcessError {
    fn from(error: SchedulerError) -> Self { Self::Scheduler(error) }
}

/// Host approval is expressed by registration. The program and its arguments
/// must be trusted, bounded leaf work that does not create descendants.
#[derive(Debug)]
pub struct ProcessAction {
    program: PathBuf,
    args: Vec<String>,
    cwd: PathBuf,
    native: Option<NativeRoot>,
}

#[derive(Debug)]
struct NativeRoot { launcher: PathBuf, root: PathBuf }
impl ProcessAction {
    pub fn new(program: PathBuf, args: Vec<String>, cwd: PathBuf,
               isolation_required: bool) -> Result<Self, ProcessError> {
        if isolation_required { return Err(ProcessError::IsolationRequired); }
        if !program.is_absolute() || !program.is_file()
            || !cwd.is_absolute() || !cwd.is_dir() || args.len() > 31
            || args.iter().any(|a| a.len() > 4096 || a.contains('\0')) {
            return Err(ProcessError::InvalidConfiguration);
        }
        Ok(Self { program, args, cwd, native: None })
    }

    /// Explicit host-approved native action. The launcher and immutable minimal
    /// root must be provisioned and trusted by the host; no fallback is allowed.
    pub fn isolated(launcher: PathBuf, root: PathBuf, program: PathBuf,
                    args: Vec<String>) -> Result<Self, ProcessError> {
        let invalid = || ProcessError::InvalidConfiguration;
        if !launcher.is_absolute() || !root.is_absolute() || !program.is_absolute()
            || args.len() > 31 || args.iter().any(|a| a.len() > 4096 || a.contains('\0')) {
            return Err(invalid());
        }
        let launcher = launcher.canonicalize().map_err(|_| invalid())?;
        let root = root.canonicalize().map_err(|_| invalid())?;
        if !launcher.is_file() || !root.is_dir() || root == Path::new("/") {
            return Err(invalid());
        }
        let relative = program.strip_prefix("/").map_err(|_| invalid())?;
        let mut parts = relative.components();
        let Some(Component::Normal(first)) = parts.next() else { return Err(invalid()); };
        if ["proc", "dev", "tmp", "work"].iter().any(|x| first == std::ffi::OsStr::new(x))
            || parts.any(|p| !matches!(p, Component::Normal(_))) {
            return Err(invalid());
        }
        let target = root.join(relative).canonicalize().map_err(|_| invalid())?;
        if !target.starts_with(&root) || !target.is_file() { return Err(invalid()); }
        for name in ["proc", "dev", "tmp", "work"] {
            let mount = root.join(name);
            let meta = std::fs::symlink_metadata(&mount).map_err(|_| invalid())?;
            if !meta.file_type().is_dir() { return Err(invalid()); }
        }
        Ok(Self { program, args, cwd: root.clone(), native: Some(NativeRoot { launcher, root }) })
    }

    fn spawn(&self) -> io::Result<Child> {
        let mut command = if let Some(native) = &self.native {
            let mut c = Command::new(&native.launcher);
            c.args(["--unshare-user", "--unshare-pid", "--unshare-net", "--unshare-ipc",
                    "--unshare-uts", "--disable-userns", "--die-with-parent", "--new-session",
                    "--cap-drop", "ALL", "--clearenv", "--setenv", "PATH", "/bin:/usr/bin",
                    "--setenv", "HOME", "/work", "--setenv", "LANG", "C", "--ro-bind"])
                .arg(&native.root).args(["/", "--proc", "/proc", "--dev", "/dev",
                    "--tmpfs", "/tmp", "--tmpfs", "/work", "--chdir", "/work", "--"])
                .arg(&self.program).args(&self.args);
            c
        } else {
            let mut c = Command::new(&self.program);
            c.args(&self.args);
            c
        };
        command.current_dir(&self.cwd).env_clear().env("LANG", "C")
            .stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null())
            .spawn()
    }
}

struct Active { lease: Lease, child: Child }

/// Owns the scheduler so callers cannot mix live leases with callback execution.
/// A caller drives tick() periodically; no hidden worker or busy-wait loop.
pub struct ProcessRuntime {
    scheduler: Scheduler,
    actions: BTreeMap<String, ProcessAction>,
    active: BTreeMap<String, Active>,
    start: Instant,
    base: u64,
}
impl ProcessRuntime {
    pub fn new(scheduler: Scheduler, actions: BTreeMap<String, ProcessAction>) -> Result<Self, ProcessError> {
        if scheduler.running() != 0 || !scheduler.process_limits_ok()
            || actions.keys().any(|id| scheduler.state(id).is_none()) {
            return Err(ProcessError::InvalidConfiguration);
        }
        let base = scheduler.now();
        Ok(Self { scheduler, actions, active: BTreeMap::new(), start: Instant::now(), base })
    }
    fn now(&self) -> u64 {
        self.base.saturating_add(u64::try_from(self.start.elapsed().as_millis()).unwrap_or(u64::MAX))
    }
    pub fn state(&self, id: &str) -> Option<State> { self.scheduler.state(id) }
    pub fn finished(&self) -> bool { self.scheduler.finished() && self.active.is_empty() }
    pub fn active_count(&self) -> usize { self.active.len() }

    /// Requests cancellation. The next tick initiates child termination.
    /// The scheduler does not release a slot before try_wait confirms exit.
    pub fn cancel(&mut self, id: &str) -> Result<(), ProcessError> {
        let now = self.now();
        self.scheduler.cancel(id, now)?;
        Ok(())
    }

    /// Reap observed exits, kill cancelled/overdue direct children, then admit
    /// ready tasks using the existing deterministic priority and capacity rules.
    /// On process I/O failure, retain the lease and admit no new work that tick.
    pub fn tick(&mut self) -> Result<(), ProcessError> {
        let ids: Vec<_> = self.active.keys().cloned().collect();
        for id in ids {
            let Some(State::Running { deadline, cancel_requested }) = self.scheduler.state(&id)
                else { return Err(ProcessError::Invariant); };
            let stop = cancel_requested || self.now() >= deadline;
            let active = self.active.get_mut(&id).ok_or(ProcessError::Invariant)?;
            let map_error = |source| ProcessError::ProcessIo { task: id.clone(), source };
            let mut status = active.child.try_wait().map_err(&map_error)?;
            if status.is_none() && stop {
                if let Err(kill_error) = active.child.kill() {
                    status = active.child.try_wait().map_err(&map_error)?;
                    if status.is_none() { return Err(map_error(kill_error)); }
                } else {
                    status = active.child.try_wait().map_err(&map_error)?;
                }
            }
            if let Some(status) = status {
                let lease = active.lease.clone();
                let outcome = if status.success() { Outcome::Success } else { Outcome::Permanent };
                // Existing scheduler classifies cancellation/deadline and retries.
                let now = self.now();
                self.scheduler.complete(&lease, now, outcome)?;
                self.active.remove(&id);
            }
        }
        let now = self.now();
        let leases = self.scheduler.dispatch(now)?;
        for lease in leases {
            let id = lease.id().to_owned();
            let Some(State::Running { deadline, .. }) = self.scheduler.state(&id)
                else { return Err(ProcessError::Invariant); };
            let now = self.now();
            if now >= deadline {
                self.scheduler.complete(&lease, now, Outcome::Permanent)?;
                continue;
            }
            match self.actions.get(&id).map(ProcessAction::spawn) {
                Some(Ok(child)) => { self.active.insert(id, Active { lease, child }); }
                _ => {
                    // Unknown/unapproved action or failed spawn: no fallback.
                    let now = self.now();
                    self.scheduler.complete(&lease, now, Outcome::Permanent)?;
                }
            }
        }
        Ok(())
    }
}

impl Drop for ProcessRuntime {
    fn drop(&mut self) {
        // Best effort, bounded cleanup on misuse; callers must cancel and tick
        // until all children are reaped. This is not a crash recovery guarantee.
        for active in self.active.values_mut() {
            if matches!(active.child.try_wait(), Ok(None)) { let _ = active.child.kill(); }
        }
        let end = Instant::now() + Duration::from_millis(250);
        while !self.active.is_empty() {
            self.active.retain(|_, a| !matches!(a.child.try_wait(), Ok(Some(_))));
            if self.active.is_empty() || Instant::now() >= end { break; }
            std::thread::sleep(Duration::from_millis(5));
        }
    }
}
