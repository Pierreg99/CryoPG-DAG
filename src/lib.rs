#![forbid(unsafe_code)]
//! Bounded graph construction and deterministic topological compilation.
//! Edges point from a prerequisite to its dependent. No task code is executed.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Limits {
    pub nodes: usize,
    pub edges: usize,
}

impl Default for Limits {
    fn default() -> Self {
        Self { nodes: 10_000, edges: 50_000 }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GraphError {
    InvalidId(String),
    DuplicateNode(String),
    UnknownNode(String),
    SelfEdge(String),
    DuplicateEdge(String, String),
    NodeLimit,
    EdgeLimit,
    Cycle,
}

impl fmt::Display for GraphError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{self:?}")
    }
}

impl std::error::Error for GraphError {}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Plan {
    order: Vec<String>,
}

impl Plan {
    pub fn order(&self) -> &[String] {
        &self.order
    }
}

#[derive(Debug, Clone)]
pub struct Graph {
    outgoing: BTreeMap<String, BTreeSet<String>>,
    edges: usize,
    limits: Limits,
}

impl Default for Graph {
    fn default() -> Self {
        Self::new(Limits::default())
    }
}

impl Graph {
    pub fn new(limits: Limits) -> Self {
        Self { outgoing: BTreeMap::new(), edges: 0, limits }
    }

    pub fn node_count(&self) -> usize {
        self.outgoing.len()
    }

    pub fn edge_count(&self) -> usize {
        self.edges
    }

    pub fn add_node(&mut self, id: &str) -> Result<(), GraphError> {
        if id.is_empty() || id.len() > 128 ||
            !id.bytes().all(|b| b.is_ascii_alphanumeric() || matches!(b, b'_' | b'-' | b'.')) {
            return Err(GraphError::InvalidId(id.chars().take(128).collect()));
        }
        if self.outgoing.contains_key(id) {
            return Err(GraphError::DuplicateNode(id.into()));
        }
        if self.node_count() >= self.limits.nodes {
            return Err(GraphError::NodeLimit);
        }
        self.outgoing.insert(id.into(), BTreeSet::new());
        Ok(())
    }

    /// Rejects invalid endpoints and duplicates without changing graph state.
    /// Longer cycles are detected by compile(), not by insertion.
    pub fn add_edge(&mut self, prerequisite: &str, dependent: &str) -> Result<(), GraphError> {
        if !self.outgoing.contains_key(dependent) {
            return Err(GraphError::UnknownNode(dependent.chars().take(128).collect()));
        }
        let targets = self.outgoing.get_mut(prerequisite)
            .ok_or_else(|| GraphError::UnknownNode(prerequisite.chars().take(128).collect()))?;
        if prerequisite == dependent {
            return Err(GraphError::SelfEdge(prerequisite.into()));
        }
        if targets.contains(dependent) {
            return Err(GraphError::DuplicateEdge(prerequisite.into(), dependent.into()));
        }
        if self.edges >= self.limits.edges {
            return Err(GraphError::EdgeLimit);
        }
        targets.insert(dependent.into());
        self.edges += 1;
        Ok(())
    }

    /// Kahn's algorithm with a lexicographic ready queue.
    /// Returns no partial plan if any cycle exists.
    pub fn compile(&self) -> Result<Plan, GraphError> {
        let mut indegree: BTreeMap<&str, usize> = self.outgoing.keys()
            .map(|id| (id.as_str(), 0)).collect();
        for targets in self.outgoing.values() {
            for target in targets {
                *indegree.get_mut(target.as_str()).expect("validated endpoint") += 1;
            }
        }
        let mut ready: BTreeSet<&str> = indegree.iter()
            .filter_map(|(&id, &degree)| (degree == 0).then_some(id)).collect();
        let mut order = Vec::with_capacity(self.node_count());
        while let Some(id) = ready.pop_first() {
            order.push(id.to_owned());
            for target in &self.outgoing[id] {
                let degree = indegree.get_mut(target.as_str()).expect("validated endpoint");
                *degree -= 1;
                if *degree == 0 {
                    ready.insert(target.as_str());
                }
            }
        }
        if order.len() != self.node_count() {
            return Err(GraphError::Cycle);
        }
        Ok(Plan { order })
    }
}

/// Versioned graph interchange and analysis.
pub mod ir;

/// Bounded, deterministic task scheduling and trusted in-process adapters.
pub mod scheduler;

/// Typed agent contracts and local symbolic proofs.
pub mod agent;
pub mod proof;

/// Stable v1 analysis facade for local SDKs.
pub mod api;

/// Trusted leaf-process lifecycle integration, available only on Linux.
#[cfg(target_os = "linux")]
pub mod process_runtime;
