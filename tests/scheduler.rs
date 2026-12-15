use cryopg_dag::Graph;
use cryopg_dag::scheduler::{Scheduler, TaskSpec, State, Outcome, Failure, SchedulerError};
use std::collections::BTreeMap;
use std::sync::{Barrier, atomic::{AtomicUsize, Ordering}};

fn setup(nodes: &[&str], edges: &[(&str,&str)], capacity: usize, spec: TaskSpec) -> Scheduler {
    let mut g = Graph::default();
    let mut specs = BTreeMap::new();
    for id in nodes { g.add_node(id).unwrap(); specs.insert((*id).into(),spec); }
    for (a,b) in edges { g.add_edge(a,b).unwrap(); }
    Scheduler::new(&g,specs,capacity).unwrap()
}

#[test]
fn dependency_and_capacity() {
    let mut s=setup(&["a","b","c"],&[("a","c"),("b","c")],1,TaskSpec::default());
    let a=s.dispatch(0).unwrap().pop().unwrap();
    assert_eq!(a.id(),"a");
    assert!(s.dispatch(0).unwrap().is_empty());
    s.complete(&a,1,Outcome::Success).unwrap();
    let b=s.dispatch(1).unwrap().pop().unwrap();
    assert_eq!(b.id(),"b");
    s.complete(&b,2,Outcome::Success).unwrap();
    let c=s.dispatch(2).unwrap().pop().unwrap();
    assert_eq!(c.id(),"c");
    s.complete(&c,3,Outcome::Success).unwrap();
    assert!(s.finished());
}
#[test]
fn priority_and_lexical_tie() {
    let mut g=Graph::default(); let mut specs=BTreeMap::new();
    for (id,p) in [("a",0),("c",9),("b",9)] {
        g.add_node(id).unwrap(); specs.insert(id.into(),TaskSpec { priority:p,..Default::default() });
    }
    let mut s=Scheduler::new(&g,specs,2).unwrap();
    let leases=s.dispatch(0).unwrap();
    assert_eq!(leases.iter().map(|l|l.id()).collect::<Vec<_>>(),["b","c"]);
}
#[test]
fn invalid_configuration() {
    let mut g=Graph::default(); g.add_node("a").unwrap();
    assert!(matches!(Scheduler::new(&g,BTreeMap::new(),0),Err(SchedulerError::InvalidConcurrency)));
    assert!(matches!(Scheduler::new(&g,BTreeMap::new(),1),Err(SchedulerError::SpecMismatch)));
    assert!(matches!(Scheduler::new(&g,BTreeMap::from([("a".into(),TaskSpec {max_attempts:0,..Default::default()})]),1),Err(SchedulerError::InvalidSpec(_))));
}
#[test]
fn cancel_pending_blocks_descendants() {
    let mut s=setup(&["a","b","c"],&[("a","b"),("b","c")],1,TaskSpec::default());
    s.cancel("a",0).unwrap();
    assert_eq!(s.state("a"),Some(State::Cancelled));
    assert_eq!(s.state("b"),Some(State::Blocked));
    assert_eq!(s.state("c"),Some(State::Blocked));
    assert!(s.finished());
}
#[test]
fn cancellation_retains_slot() {
    let mut s=setup(&["a","b"],&[],1,TaskSpec::default());
    let a=s.dispatch(0).unwrap().pop().unwrap();
    s.cancel("a",1).unwrap();
    assert_eq!(s.running(),1);
    assert!(s.dispatch(2).unwrap().is_empty());
    s.complete(&a,3,Outcome::Success).unwrap();
    assert_eq!(s.state("a"),Some(State::Cancelled));
    assert_eq!(s.dispatch(3).unwrap()[0].id(),"b");
}
#[test]
fn timeout_is_checked_on_ack_and_slot_retained() {
    let mut s=setup(&["a","b"],&[],1,TaskSpec {timeout_ms:5,..Default::default()});
    let a=s.dispatch(0).unwrap().pop().unwrap();
    assert!(s.dispatch(5).unwrap().is_empty());
    s.complete(&a,5,Outcome::Success).unwrap();
    assert_eq!(s.state("a"),Some(State::Failed(Failure::Timeout)));
    assert_eq!(s.dispatch(5).unwrap()[0].id(),"b");
}
#[test]
fn failure_propagates_only_downstream() {
    let mut s=setup(&["a","b","c","z"],&[("a","b"),("b","c")],2,TaskSpec::default());
    let leases=s.dispatch(0).unwrap();
    s.complete(&leases[0],1,Outcome::Permanent).unwrap();
    assert_eq!(s.state("c"),Some(State::Blocked));
    s.complete(&leases[1],1,Outcome::Success).unwrap();
    assert_eq!(s.state("z"),Some(State::Succeeded));
    assert!(s.finished());
}
#[test]
fn retry_backoff_and_stale_ack() {
    let mut s=setup(&["a"],&[],1,TaskSpec {max_attempts:2,retry_delay_ms:7,..Default::default()});
    let a=s.dispatch(0).unwrap().pop().unwrap();
    s.complete(&a,1,Outcome::Retryable).unwrap();
    assert!(s.dispatch(7).unwrap().is_empty());
    let b=s.dispatch(8).unwrap().pop().unwrap();
    assert_eq!(b.attempt(),2);
    assert_eq!(s.complete(&a,8,Outcome::Success),Err(SchedulerError::StaleLease));
    s.complete(&b,9,Outcome::Retryable).unwrap();
    assert_eq!(s.state("a"),Some(State::Failed(Failure::Retryable)));
}
#[test]
fn permanent_failure_never_retries() {
    let mut s=setup(&["a"],&[],1,TaskSpec {max_attempts:3,..Default::default()});
    let a=s.dispatch(0).unwrap().pop().unwrap();
    s.complete(&a,1,Outcome::Permanent).unwrap();
    assert!(s.finished());
    assert!(s.dispatch(2).unwrap().is_empty());
}
#[test]
fn monotonic_clock() {
    let mut s=setup(&["a"],&[],1,TaskSpec::default());
    let a=s.dispatch(10).unwrap().pop().unwrap();
    assert_eq!(s.complete(&a,9,Outcome::Success),Err(SchedulerError::ClockReversed));
    assert_eq!(s.running(),1);
}
#[test]
fn real_parallel_callbacks_and_dependency() {
    let mut s=setup(&["a","b","c"],&[("a","c"),("b","c")],2,TaskSpec::default());
    let barrier=Barrier::new(2);
    let active=AtomicUsize::new(0); let peak=AtomicUsize::new(0);
    assert_eq!(s.run_batch(0,|id| {
        assert!(id=="a" || id=="b");
        let n=active.fetch_add(1,Ordering::SeqCst)+1;
        peak.fetch_max(n,Ordering::SeqCst);
        barrier.wait();
        active.fetch_sub(1,Ordering::SeqCst);
        Outcome::Success
    }).unwrap(),2);
    assert_eq!(peak.load(Ordering::SeqCst),2);
    let now=s.now();
    assert_eq!(s.run_batch(now,|id| { assert_eq!(id,"c"); Outcome::Success }).unwrap(),1);
    assert!(s.finished());
    assert_eq!(s.state("c"),Some(State::Succeeded));
}
#[test]
fn callback_panic_is_contained() {
    let mut s=setup(&["a"],&[],1,TaskSpec::default());
    s.run_batch(0,|_| panic!("test callback")).unwrap();
    assert_eq!(s.state("a"),Some(State::Failed(Failure::Panic)));
}
#[test]
fn actual_elapsed_timeout() {
    let mut s=setup(&["a"],&[],1,TaskSpec {timeout_ms:1,..Default::default()});
    s.run_batch(0,|_| { std::thread::sleep(std::time::Duration::from_millis(10)); Outcome::Success }).unwrap();
    assert_eq!(s.state("a"),Some(State::Failed(Failure::Timeout)));
}
