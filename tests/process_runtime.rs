#![cfg(target_os = "linux")]
use cryopg_dag::Graph;
use cryopg_dag::process_runtime::{ProcessAction, ProcessError, ProcessRuntime};
use cryopg_dag::scheduler::{Failure, Scheduler, State, TaskSpec};
use std::collections::BTreeMap;
use std::path::PathBuf;
use std::time::{Duration, Instant};

fn action(path: &str, args: &[&str]) -> ProcessAction {
    ProcessAction::new(PathBuf::from(path), args.iter().map(|x| x.to_string()).collect(),
                       std::env::temp_dir(), false).unwrap()
}
fn scheduler(ids: &[&str], edges: &[(&str,&str)], capacity: usize, spec: TaskSpec) -> Scheduler {
    let mut g = Graph::default();
    let mut specs = BTreeMap::new();
    for id in ids { g.add_node(id).unwrap(); specs.insert((*id).into(), spec); }
    for (a,b) in edges { g.add_edge(a,b).unwrap(); }
    Scheduler::new(&g,specs,capacity).unwrap()
}
fn until(r: &mut ProcessRuntime, check: impl Fn(&ProcessRuntime) -> bool) {
    let end = Instant::now() + Duration::from_secs(5);
    while !check(r) {
        assert!(Instant::now() < end, "bounded test deadline exceeded");
        r.tick().unwrap();
        std::thread::sleep(Duration::from_millis(5));
    }
}
#[test]
fn actual_success_and_dependency() {
    let s = scheduler(&["a","b"], &[("a","b")], 2, TaskSpec::default());
    let mut r = ProcessRuntime::new(s, BTreeMap::from([
        ("a".into(),action("/bin/true",&[])), ("b".into(),action("/bin/true",&[]))
    ])).unwrap();
    r.tick().unwrap();
    assert_eq!(r.active_count(),1);
    assert!(matches!(r.state("b"),Some(State::Pending{..})));
    until(&mut r, ProcessRuntime::finished);
    assert_eq!(r.state("a"),Some(State::Succeeded));
    assert_eq!(r.state("b"),Some(State::Succeeded));
}
#[test]
fn failed_child_blocks_dependent() {
    let s = scheduler(&["a","b"], &[("a","b")], 1, TaskSpec::default());
    let mut r = ProcessRuntime::new(s, BTreeMap::from([
        ("a".into(),action("/bin/false",&[])), ("b".into(),action("/bin/true",&[]))
    ])).unwrap();
    until(&mut r,ProcessRuntime::finished);
    assert_eq!(r.state("a"),Some(State::Failed(Failure::Permanent)));
    assert_eq!(r.state("b"),Some(State::Blocked));
}
#[test]
fn cancellation_kills_actual_direct_child_before_slot_release() {
    let s = scheduler(&["a","b"], &[], 1, TaskSpec::default());
    let mut r = ProcessRuntime::new(s, BTreeMap::from([
        ("a".into(),action("/bin/sleep",&["10"])), ("b".into(),action("/bin/true",&[]))
    ])).unwrap();
    r.tick().unwrap();
    assert_eq!(r.active_count(),1);
    r.cancel("a").unwrap();
    assert_eq!(r.active_count(),1);
    assert!(matches!(r.state("a"),Some(State::Running{cancel_requested:true,..})));
    assert!(matches!(r.state("b"),Some(State::Pending{..})));
    until(&mut r,ProcessRuntime::finished);
    assert_eq!(r.state("a"),Some(State::Cancelled));
    assert_eq!(r.state("b"),Some(State::Succeeded));
    assert_eq!(r.active_count(),0);
}
#[test]
fn timeout_kills_actual_direct_child_and_retries() {
    let spec = TaskSpec {timeout_ms:100,max_attempts:2,retry_delay_ms:200,..Default::default()};
    let s = scheduler(&["a"], &[], 1, spec);
    let mut r = ProcessRuntime::new(s, BTreeMap::from([
        ("a".into(),action("/bin/sleep",&["10"]))
    ])).unwrap();
    r.tick().unwrap();
    until(&mut r, |r| matches!(r.state("a"),Some(State::Pending{..})));
    assert_eq!(r.active_count(),0);
    until(&mut r, |r| r.active_count()==1);
    until(&mut r,ProcessRuntime::finished);
    assert_eq!(r.state("a"),Some(State::Failed(Failure::Timeout)));
    assert_eq!(r.active_count(),0);
}
#[test]
fn bounded_parallel_admission() {
    let s = scheduler(&["a","b","c"], &[], 2, TaskSpec::default());
    let mut r = ProcessRuntime::new(s, BTreeMap::from([
        ("a".into(),action("/bin/sleep",&["10"])),
        ("b".into(),action("/bin/sleep",&["10"])),
        ("c".into(),action("/bin/true",&[]))
    ])).unwrap();
    r.tick().unwrap();
    assert_eq!(r.active_count(),2);
    assert!(matches!(r.state("c"),Some(State::Pending{..})));
    r.cancel("a").unwrap();
    r.cancel("b").unwrap();
    until(&mut r,ProcessRuntime::finished);
    assert_eq!(r.state("c"),Some(State::Succeeded));
}
#[test]
fn missing_approval_never_spawns() {
    let s = scheduler(&["a"], &[], 1, TaskSpec::default());
    let mut r = ProcessRuntime::new(s,BTreeMap::new()).unwrap();
    r.tick().unwrap();
    assert_eq!(r.active_count(),0);
    assert_eq!(r.state("a"),Some(State::Failed(Failure::Permanent)));
}
#[test]
fn isolation_required_never_falls_back() {
    assert!(matches!(ProcessAction::new("/bin/true".into(),vec![],
        std::env::temp_dir(),true),Err(ProcessError::IsolationRequired)));
    assert!(matches!(ProcessAction::new("true".into(),vec![],
        std::env::temp_dir(),false),Err(ProcessError::InvalidConfiguration)));
}
#[test]
fn excessive_capacity_and_timeout_rejected() {
    let s = scheduler(&["a"],&[],17,TaskSpec::default());
    assert!(matches!(ProcessRuntime::new(s,BTreeMap::new()),Err(ProcessError::InvalidConfiguration)));
    let s = scheduler(&["a"],&[],1,TaskSpec {timeout_ms:30001,..Default::default()});
    assert!(matches!(ProcessRuntime::new(s,BTreeMap::new()),Err(ProcessError::InvalidConfiguration)));
}
