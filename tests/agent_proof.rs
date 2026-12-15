use cryopg_dag::{Graph,GraphError};
use cryopg_dag::agent::*;
use cryopg_dag::proof::*;
use cryopg_dag::scheduler::{TaskSpec,State,Outcome,Failure};
use std::collections::{BTreeMap,BTreeSet};
use std::sync::atomic::{AtomicUsize,Ordering};

fn graph(ids:&[&str],edges:&[(&str,&str)])->Graph{
    let mut g=Graph::default();for id in ids{g.add_node(id).unwrap();}
    for (a,b) in edges{g.add_edge(a,b).unwrap();}g
}
fn agent_task(kind:AgentNode)->AgentTask{AgentTask{kind,scheduling:TaskSpec::default()}}
fn tasks()->BTreeMap<String,AgentTask>{
    BTreeMap::from([
        ("gate".into(),agent_task(AgentNode::Approval)),
        ("work".into(),agent_task(AgentNode::Work{agent:"worker".into(),capability:Capability::Validate,approval:"gate".into()}))
    ])
}
fn manifests()->BTreeMap<String,Manifest>{
    BTreeMap::from([("worker".into(),Manifest{capabilities:BTreeSet::from([Capability::Validate])})])
}
#[test]
fn approved_dispatch_is_real(){
    let g=graph(&["gate","work"],&[("gate","work")]);
    let mut rt=AgentRuntime::new(&g,manifests(),tasks(),2).unwrap();
    let grants=BTreeSet::from(["gate".into()]);
    let calls=AtomicUsize::new(0);
    assert_eq!(rt.run_batch(0,&grants,|_,_,_|panic!("approval is not work")).unwrap(),1);
    let now=rt.now();
    rt.run_batch(now,&grants,|id,agent,cap|{
        assert_eq!((id,agent,cap),("work","worker",Capability::Validate));
        calls.fetch_add(1,Ordering::SeqCst);Outcome::Success
    }).unwrap();
    assert_eq!(calls.load(Ordering::SeqCst),1);
    assert_eq!(rt.state("work"),Some(State::Succeeded));assert!(rt.finished());
}
#[test]
fn denied_approval_blocks_work(){
    let g=graph(&["gate","work"],&[("gate","work")]);
    let mut rt=AgentRuntime::new(&g,manifests(),tasks(),1).unwrap();
    rt.run_batch(0,&BTreeSet::new(),|_,_,_|panic!("never execute")).unwrap();
    assert_eq!(rt.state("gate"),Some(State::Failed(Failure::Permanent)));
    assert_eq!(rt.state("work"),Some(State::Blocked));
}
#[test]
fn withdrawal_fails_closed(){
    let g=graph(&["gate","work"],&[("gate","work")]);
    let mut rt=AgentRuntime::new(&g,manifests(),tasks(),1).unwrap();
    rt.run_batch(0,&BTreeSet::from(["gate".into()]),|_,_,_|panic!("not work")).unwrap();
    let now=rt.now();let calls=AtomicUsize::new(0);
    rt.run_batch(now,&BTreeSet::new(),|_,_,_|{calls.fetch_add(1,Ordering::SeqCst);Outcome::Success}).unwrap();
    assert_eq!(calls.load(Ordering::SeqCst),0);
    assert_eq!(rt.state("work"),Some(State::Failed(Failure::Permanent)));
}
#[test]
fn missing_approval_edge_is_rejected(){
    let g=graph(&["gate","work"],&[]);
    assert!(matches!(AgentRuntime::new(&g,manifests(),tasks(),1),Err(AgentError::MissingApproval(_))));
}
#[test]
fn missing_capability_is_rejected(){
    let g=graph(&["gate","work"],&[("gate","work")]);
    let m=BTreeMap::from([("worker".into(),Manifest{capabilities:BTreeSet::new()})]);
    assert!(matches!(AgentRuntime::new(&g,m,tasks(),1),Err(AgentError::CapabilityDenied(_))));
}
#[test]
fn unknown_agent_is_rejected(){
    let g=graph(&["gate","work"],&[("gate","work")]);
    assert!(matches!(AgentRuntime::new(&g,BTreeMap::new(),tasks(),1),Err(AgentError::UnknownAgent(_))));
}
fn proof_nodes()->BTreeMap<String,ProofNode>{
    BTreeMap::from([("a".into(),ProofNode::Axiom("rain".into())),("b".into(),ProofNode::Axiom("outside".into())),("c".into(),ProofNode::Apply("wet-rule".into()))])
}
fn axioms()->BTreeSet<String>{BTreeSet::from(["rain".into(),"outside".into()])}
fn rules()->BTreeMap<String,Rule>{BTreeMap::from([("wet-rule".into(),Rule{premises:axioms(),conclusion:"wet".into()})])}
#[test]
fn proof_verifies_and_records_provenance(){
    let g=graph(&["c","b","a"],&[("b","c"),("a","c")]);
    let v=verify(&g,&proof_nodes(),&axioms(),&rules()).unwrap();
    assert_eq!(v["c"].proposition,"wet");assert_eq!(v["c"].parents,["a","b"]);
    assert_eq!(v["c"].source,ProofNode::Apply("wet-rule".into()));
}
#[test]
fn proof_rejects_missing_premise(){
    let g=graph(&["a","b","c"],&[("a","c")]);
    assert!(matches!(verify(&g,&proof_nodes(),&axioms(),&rules()),Err(ProofError::PremiseMismatch(_))));
}
#[test]
fn proof_rejects_untrusted_axiom(){
    let g=graph(&["a","b","c"],&[("a","c"),("b","c")]);
    assert!(matches!(verify(&g,&proof_nodes(),&BTreeSet::new(),&rules()),Err(ProofError::UnknownAxiom(_))));
}
#[test]
fn proof_rejects_unknown_rule(){
    let g=graph(&["a","b","c"],&[("a","c"),("b","c")]);
    assert!(matches!(verify(&g,&proof_nodes(),&axioms(),&BTreeMap::new()),Err(ProofError::UnknownRule(_))));
}
#[test]
fn proof_rejects_cycle(){
    let g=graph(&["a","b","c"],&[("a","c"),("c","a")]);
    assert!(matches!(verify(&g,&proof_nodes(),&axioms(),&rules()),Err(ProofError::Graph(GraphError::Cycle))));
}
#[test]
fn proof_rejects_axiom_with_parents(){
    let g=graph(&["a","b","c"],&[("a","b"),("b","c")]);
    assert!(matches!(verify(&g,&proof_nodes(),&axioms(),&rules()),Err(ProofError::AxiomHasParents(_))));
}
#[test]
fn proof_rejects_duplicate_parent_facts(){
    let g=graph(&["a","b","c"],&[("a","c"),("b","c")]);
    let mut n=proof_nodes();n.insert("b".into(),ProofNode::Axiom("rain".into()));
    assert!(matches!(verify(&g,&n,&axioms(),&rules()),Err(ProofError::PremiseMismatch(_))));
}
