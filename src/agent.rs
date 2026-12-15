//! Explicit capability and approval contracts for trusted local execution.
use crate::{Graph, scheduler::{Outcome, Scheduler, SchedulerError, State, TaskSpec}};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Capability { Analyze, Validate, Transform }
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Manifest { pub capabilities: BTreeSet<Capability> }
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AgentNode {
    Approval,
    Work { agent: String, capability: Capability, approval: String },
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AgentTask { pub kind: AgentNode, pub scheduling: TaskSpec }
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AgentError {
    Scheduler(SchedulerError), UnknownAgent(String), CapabilityDenied(String),
    MissingApproval(String), InvalidAgentId(String),
}

/// Approvals are trusted host inputs; this type does not authenticate a user or
/// execute external providers. Each work node has a direct approval dependency.
pub struct AgentRuntime {
    scheduler: Scheduler,
    tasks: BTreeMap<String, AgentTask>,
}
impl AgentRuntime {
    pub fn new(graph: &Graph, manifests: BTreeMap<String, Manifest>, tasks: BTreeMap<String, AgentTask>, capacity: usize)
        -> Result<Self, AgentError> {
        for agent in manifests.keys() {
            if agent.is_empty() || agent.len() > 128 ||
                !agent.bytes().all(|b| b.is_ascii_alphanumeric() || matches!(b,b'_'|b'-'|b'.')) {
                return Err(AgentError::InvalidAgentId(agent.clone()));
            }
        }
        let scheduler = Scheduler::new(graph, tasks.iter().map(|(id,t)|(id.clone(),t.scheduling)).collect(),capacity)
            .map_err(AgentError::Scheduler)?;
        for (id,task) in &tasks {
            if let AgentNode::Work { agent, capability, approval } = &task.kind {
                let manifest = manifests.get(agent).ok_or_else(||AgentError::UnknownAgent(agent.clone()))?;
                if !manifest.capabilities.contains(capability) {
                    return Err(AgentError::CapabilityDenied(id.clone()));
                }
                if !matches!(tasks.get(approval).map(|t| &t.kind),Some(AgentNode::Approval)) ||
                    !graph.outgoing.get(approval).is_some_and(|targets|targets.contains(id)) {
                    return Err(AgentError::MissingApproval(id.clone()));
                }
            }
        }
        Ok(Self { scheduler, tasks })
    }
    pub fn state(&self,id:&str)->Option<State>{self.scheduler.state(id)}
    pub fn now(&self)->u64{self.scheduler.now()}
    pub fn finished(&self)->bool{self.scheduler.finished()}
    /// Denied approval is terminal; no action is invoked. Work checks the
    /// current batch's approval set again, so a withdrawn grant fails closed.
    pub fn run_batch<F>(&mut self, now:u64, approved:&BTreeSet<String>, execute:F)->Result<usize,AgentError>
    where F:Fn(&str,&str,Capability)->Outcome+Sync {
        let tasks=&self.tasks;
        self.scheduler.run_batch(now,|id|match &tasks[id].kind {
            AgentNode::Approval => if approved.contains(id){Outcome::Success}else{Outcome::Permanent},
            AgentNode::Work {agent,capability,approval} =>
                if approved.contains(approval){execute(id,agent,*capability)}else{Outcome::Permanent},
        }).map_err(AgentError::Scheduler)
    }
}
