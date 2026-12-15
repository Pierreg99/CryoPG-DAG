//! Wave 03: deterministic scheduler with cooperative, bounded execution.
//! All times are monotonic logical milliseconds. No arbitrary command execution.
use crate::{Graph, GraphError};
use std::collections::BTreeMap;
use std::time::Instant;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TaskSpec {
    pub priority: i32,
    pub timeout_ms: u64,
    pub max_attempts: u8,
    pub retry_delay_ms: u64,
}
impl Default for TaskSpec {
    fn default() -> Self {
        Self { priority: 0, timeout_ms: 30_000, max_attempts: 1, retry_delay_ms: 0 }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Failure { Permanent, Retryable, Timeout, Panic }
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Outcome { Success, Retryable, Permanent, Panic }
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum State {
    Pending { ready_at: u64 },
    Running { deadline: u64, cancel_requested: bool },
    Succeeded,
    Failed(Failure),
    Cancelled,
    Blocked,
}
impl State {
    pub fn terminal(self) -> bool {
        matches!(self, Self::Succeeded | Self::Failed(_) | Self::Cancelled | Self::Blocked)
    }
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SchedulerError {
    Graph(GraphError), InvalidConcurrency, InvalidSpec(String), SpecMismatch,
    UnknownTask, StaleLease, ClockReversed,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Lease { id: String, attempt: u8 }
impl Lease {
    pub fn id(&self) -> &str { &self.id }
    pub fn attempt(&self) -> u8 { self.attempt }
}
#[derive(Debug)]
struct Task { spec: TaskSpec, state: State, attempts: u8, parents: Vec<String> }

#[derive(Debug)]
pub struct Scheduler {
    tasks: BTreeMap<String, Task>,
    order: Vec<String>,
    capacity: usize,
    now: u64,
}

impl Scheduler {
    pub fn new(graph: &Graph, specs: BTreeMap<String, TaskSpec>, capacity: usize) -> Result<Self, SchedulerError> {
        if !(1..=64).contains(&capacity) { return Err(SchedulerError::InvalidConcurrency); }
        let order = graph.compile().map_err(SchedulerError::Graph)?.order().to_vec();
        if specs.len() != order.len() || order.iter().any(|id| !specs.contains_key(id)) {
            return Err(SchedulerError::SpecMismatch);
        }
        let mut tasks = BTreeMap::new();
        for (id, spec) in specs {
            if spec.timeout_ms == 0 || !(1..=16).contains(&spec.max_attempts) {
                return Err(SchedulerError::InvalidSpec(id));
            }
            tasks.insert(id, Task { spec, state: State::Pending { ready_at: 0 }, attempts: 0, parents: vec![] });
        }
        for (from, targets) in &graph.outgoing {
            for to in targets {
                tasks.get_mut(to).expect("validated graph").parents.push(from.clone());
            }
        }
        Ok(Self { tasks, order, capacity, now: 0 })
    }

    #[cfg(target_os = "linux")]
    pub(crate) fn process_limits_ok(&self) -> bool {
        self.capacity <= 16 && self.tasks.len() <= 10_000
            && self.tasks.values().all(|t| t.spec.timeout_ms <= 30_000)
    }

    pub fn state(&self, id: &str) -> Option<State> { self.tasks.get(id).map(|t| t.state) }
    pub fn running(&self) -> usize {
        self.tasks.values().filter(|t| matches!(t.state, State::Running { .. })).count()
    }
    pub fn finished(&self) -> bool { self.tasks.values().all(|t| t.state.terminal()) }
    pub fn now(&self) -> u64 { self.now }
    fn advance(&mut self, now: u64) -> Result<(), SchedulerError> {
        if now < self.now { return Err(SchedulerError::ClockReversed); }
        self.now = now;
        Ok(())
    }
    fn propagate(&mut self) {
        for id in &self.order {
            let t = &self.tasks[id];
            if matches!(t.state, State::Pending { .. }) && t.parents.iter().any(|p| {
                matches!(self.tasks[p].state, State::Failed(_) | State::Cancelled | State::Blocked)
            }) {
                self.tasks.get_mut(id).expect("known task").state = State::Blocked;
            }
        }
    }

    /// Descending priority, then ascending ID; running leases retain their slot
    /// until acknowledged, including overdue or cancellation-requested leases.
    pub fn dispatch(&mut self, now: u64) -> Result<Vec<Lease>, SchedulerError> {
        self.advance(now)?;
        self.propagate();
        let slots = self.capacity - self.running();
        let mut ready: Vec<(i32, String)> = self.tasks.iter().filter_map(|(id,t)| {
            if matches!(t.state, State::Pending { ready_at } if ready_at <= now)
                && t.parents.iter().all(|p| self.tasks[p].state == State::Succeeded) {
                Some((t.spec.priority, id.clone()))
            } else { None }
        }).collect();
        ready.sort_by(|a,b| b.0.cmp(&a.0).then_with(|| a.1.cmp(&b.1)));
        let mut leases = Vec::new();
        for (_,id) in ready.into_iter().take(slots) {
            let t = self.tasks.get_mut(&id).expect("known task");
            t.attempts += 1;
            t.state = State::Running { deadline: now.saturating_add(t.spec.timeout_ms), cancel_requested: false };
            leases.push(Lease { id, attempt: t.attempts });
        }
        Ok(leases)
    }

    /// Requests cancellation. Running work retains its slot until completion;
    /// this API does not kill a thread or claim OS isolation.
    pub fn cancel(&mut self, id: &str, now: u64) -> Result<(), SchedulerError> {
        if !self.tasks.contains_key(id) { return Err(SchedulerError::UnknownTask); }
        self.advance(now)?;
        let t = self.tasks.get_mut(id).expect("known task");
        t.state = match t.state {
            State::Pending { .. } => State::Cancelled,
            State::Running { deadline, .. } => State::Running { deadline, cancel_requested: true },
            other => other,
        };
        self.propagate();
        Ok(())
    }

    /// Acknowledge actual worker completion. A result at or after the deadline
    /// counts as timeout. Cancellation wins over timeout and callback outcome.
    /// Retries apply only to retryable failures/timeouts and retain backoff.
    pub fn complete(&mut self, lease: &Lease, now: u64, outcome: Outcome) -> Result<(), SchedulerError> {
        let task = self.tasks.get(&lease.id).ok_or(SchedulerError::StaleLease)?;
        let State::Running { deadline, cancel_requested } = task.state else { return Err(SchedulerError::StaleLease); };
        if task.attempts != lease.attempt { return Err(SchedulerError::StaleLease); }
        self.advance(now)?;
        let t = self.tasks.get_mut(&lease.id).expect("known task");
        let failure = if now >= deadline { Some(Failure::Timeout) } else {
            match outcome {
                Outcome::Success => None, Outcome::Retryable => Some(Failure::Retryable),
                Outcome::Permanent => Some(Failure::Permanent), Outcome::Panic => Some(Failure::Panic),
            }
        };
        t.state = if cancel_requested { State::Cancelled } else {
            match failure {
                None => State::Succeeded,
                Some(Failure::Timeout | Failure::Retryable) if t.attempts < t.spec.max_attempts =>
                    State::Pending { ready_at: now.saturating_add(t.spec.retry_delay_ms) },
                Some(reason) => State::Failed(reason),
            }
        };
        self.propagate();
        Ok(())
    }

    /// Run one batch using trusted in-process callbacks only. At most capacity
    /// callbacks are spawned; all threads are joined before any slot is reused.
    /// Timeout is evaluated on actual completion, not a hard kill. A callback
    /// that never returns will block this method; use a separately governed
    /// process isolation adapter for untrusted or non-cooperative tasks.
    pub fn run_batch<F>(&mut self, now: u64, execute: F) -> Result<usize, SchedulerError>
    where F: Fn(&str) -> Outcome + Sync {
        let leases = self.dispatch(now)?;
        let count = leases.len();
        let start = Instant::now();
        let mut results = std::thread::scope(|scope| {
            let execute = &execute;
            let start = &start;
            let mut workers = Vec::new();
            for lease in leases {
                let fallback = lease.clone();
                let job = move || {
                    let outcome = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| execute(lease.id())))
                        .unwrap_or(Outcome::Panic);
                    let elapsed = u64::try_from(start.elapsed().as_millis()).unwrap_or(u64::MAX);
                    (lease, now.saturating_add(elapsed), outcome)
                };
                match std::thread::Builder::new().spawn_scoped(scope, job) {
                    Ok(worker) => workers.push((fallback, Some(worker))),
                    Err(_) => workers.push((fallback, None)),
                }
            }
            workers.into_iter().map(|(lease, worker)| {
                worker.and_then(|w| w.join().ok()).unwrap_or_else(|| {
                    let elapsed = u64::try_from(start.elapsed().as_millis()).unwrap_or(u64::MAX);
                    (lease, now.saturating_add(elapsed), Outcome::Permanent)
                })
            }).collect::<Vec<_>>()
        });
        results.sort_by(|a,b| a.1.cmp(&b.1).then_with(|| a.0.id.cmp(&b.0.id)));
        for (lease, time, outcome) in results { self.complete(&lease, time, outcome)?; }
        Ok(count)
    }
}
