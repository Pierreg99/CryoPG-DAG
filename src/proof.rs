//! Finite propositional Horn-rule proof verification with explicit provenance.
//! This is not a general theorem prover: all axioms and rules are caller-trusted.
use crate::{Graph, GraphError};
use std::collections::{BTreeMap,BTreeSet};

#[derive(Debug,Clone,PartialEq,Eq)]
pub struct Rule { pub premises:BTreeSet<String>, pub conclusion:String }
#[derive(Debug,Clone,PartialEq,Eq)]
pub enum ProofNode { Axiom(String), Apply(String) }
#[derive(Debug,Clone,PartialEq,Eq)]
pub struct VerifiedFact { pub proposition:String, pub parents:Vec<String>, pub source:ProofNode }
#[derive(Debug,Clone,PartialEq,Eq)]
pub enum ProofError {
    Graph(GraphError), NodeMismatch, InvalidSymbol, InvalidRule(String),
    UnknownAxiom(String), UnknownRule(String), AxiomHasParents(String), PremiseMismatch(String),
    ResourceLimit,
}
fn symbol(s:&str)->bool {
    !s.is_empty() && s.len()<=128 && s.bytes().all(|b|b.is_ascii_alphanumeric()||matches!(b,b'_'|b'-'|b'.'))
}

/// Verify every node in topological order, returning no partial proof on error.
/// A rule requires its exact set of already-verified parent propositions.
pub fn verify(graph:&Graph,nodes:&BTreeMap<String,ProofNode>,axioms:&BTreeSet<String>,rules:&BTreeMap<String,Rule>)
    ->Result<BTreeMap<String,VerifiedFact>,ProofError>{
    if axioms.len()>10_000 || rules.len()>10_000 {return Err(ProofError::ResourceLimit);}
    let mut total=0usize;
    for (name,rule) in rules {
        total=total.checked_add(rule.premises.len()).ok_or(ProofError::ResourceLimit)?;
        if total>50_000{return Err(ProofError::ResourceLimit);}
        if !symbol(name)||!symbol(&rule.conclusion)||rule.premises.is_empty()||rule.premises.iter().any(|p|!symbol(p)){
            return Err(ProofError::InvalidRule(name.chars().take(128).collect()));
        }
    }
    if axioms.iter().any(|a|!symbol(a)){return Err(ProofError::InvalidSymbol);}
    let plan=graph.compile().map_err(ProofError::Graph)?;
    if nodes.len()!=plan.order().len()||plan.order().iter().any(|n|!nodes.contains_key(n)){return Err(ProofError::NodeMismatch);}
    let mut parents:BTreeMap<&str,Vec<String>>=plan.order().iter().map(|id|(id.as_str(),vec![])).collect();
    for (from,targets) in &graph.outgoing {
        for to in targets {parents.get_mut(to.as_str()).expect("validated graph").push(from.clone());}
    }
    let mut verified:BTreeMap<String,VerifiedFact>=BTreeMap::new();
    for id in plan.order(){
        let dependencies=&parents[id.as_str()];
        let node=&nodes[id];
        let proposition=match node{
            ProofNode::Axiom(fact)=>{
                if !symbol(fact){return Err(ProofError::InvalidSymbol);}
                if !dependencies.is_empty(){return Err(ProofError::AxiomHasParents(id.clone()));}
                if !axioms.contains(fact){return Err(ProofError::UnknownAxiom(id.clone()));}
                fact.clone()
            }
            ProofNode::Apply(name)=>{
                if !symbol(name){return Err(ProofError::InvalidSymbol);}
                let rule=rules.get(name).ok_or_else(||ProofError::UnknownRule(id.clone()))?;
                let found:BTreeSet<String>=dependencies.iter().map(|p|verified[p].proposition.clone()).collect();
                if found!=rule.premises||found.len()!=dependencies.len(){return Err(ProofError::PremiseMismatch(id.clone()));}
                rule.conclusion.clone()
            }
        };
        verified.insert(id.clone(),VerifiedFact{proposition,parents:dependencies.clone(),source:node.clone()});
    }
    Ok(verified)
}
