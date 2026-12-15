//! CRYODAG 1: bounded, deterministic, dependency-free graph interchange.
use super::{Graph, GraphError, Limits, Plan};
use std::collections::BTreeMap;
use std::fmt;
use std::io::{self, Read, Write};

pub const VERSION: u32 = 1;
pub const MAX_BYTES: usize = 16 * 1024 * 1024;
const HEADER: &str = "CRYODAG 1";

#[derive(Debug)]
pub enum IrError {
    TooLarge,
    Version,
    Syntax { line: usize },
    Graph { line: usize, error: GraphError },
    Cycle(Vec<String>),
    Overflow,
    Io(io::Error),
    Utf8,
}
impl fmt::Display for IrError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{self:?}")
    }
}
impl std::error::Error for IrError {}

#[derive(Debug, Clone)]
pub struct Ir {
    graph: Graph,
    durations: BTreeMap<String, u64>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CriticalPath {
    pub nodes: Vec<String>,
    pub duration: u64,
}

impl Ir {
    /// Parses node records followed by edge records. Noncanonical record ordering
    /// within each section is accepted. No partial IR escapes on failure.
    pub fn parse(input: &str, limits: Limits) -> Result<Self, IrError> {
        if input.len() > MAX_BYTES {
            return Err(IrError::TooLarge);
        }
        let mut lines = input.lines();
        if lines.next() != Some(HEADER) {
            return Err(IrError::Version);
        }
        let mut graph = Graph::new(limits);
        let mut durations = BTreeMap::new();
        let mut in_edges = false;
        for (index, line) in lines.enumerate() {
            let number = index + 2;
            let fields: Vec<&str> = line.split(' ').take(4).collect();
            let syntax = || IrError::Syntax { line: number };
            let graph_error = |error| IrError::Graph { line: number, error };
            match fields.as_slice() {
                ["node", id, value] if !in_edges => {
                    if value.is_empty() || !value.bytes().all(|b| b.is_ascii_digit()) {
                        return Err(syntax());
                    }
                    let duration = value.parse::<u64>().map_err(|_| syntax())?;
                    if duration == 0 {
                        return Err(syntax());
                    }
                    graph.add_node(id).map_err(graph_error)?;
                    durations.insert((*id).to_owned(), duration);
                }
                ["edge", from, to] => {
                    in_edges = true;
                    graph.add_edge(from, to).map_err(graph_error)?;
                }
                _ => return Err(syntax()),
            }
        }
        let ir = Self { graph, durations };
        ir.compile()?;
        Ok(ir)
    }

    /// Reads at most MAX_BYTES + 1 from a caller-owned stream.
    pub fn read(reader: impl Read, limits: Limits) -> Result<Self, IrError> {
        let mut bytes = Vec::new();
        reader.take((MAX_BYTES + 1) as u64).read_to_end(&mut bytes).map_err(IrError::Io)?;
        if bytes.len() > MAX_BYTES {
            return Err(IrError::TooLarge);
        }
        let input = std::str::from_utf8(&bytes).map_err(|_| IrError::Utf8)?;
        Self::parse(input, limits)
    }

    /// Canonical encoding uses LF, lexicographic nodes and edges, decimal u64,
    /// and exactly one trailing LF. It never writes beyond MAX_BYTES.
    pub fn canonical(&self) -> Result<String, IrError> {
        use std::fmt::Write as _;
        let mut out = String::from("CRYODAG 1\n");
        for (id, duration) in &self.durations {
            writeln!(&mut out, "node {id} {duration}").expect("String write");
            if out.len() > MAX_BYTES { return Err(IrError::TooLarge); }
        }
        for (from, targets) in &self.graph.outgoing {
            for to in targets {
                writeln!(&mut out, "edge {from} {to}").expect("String write");
                if out.len() > MAX_BYTES { return Err(IrError::TooLarge); }
            }
        }
        Ok(out)
    }

    pub fn write(&self, mut writer: impl Write) -> Result<(), IrError> {
        writer.write_all(self.canonical()?.as_bytes()).map_err(IrError::Io)
    }

    pub fn compile(&self) -> Result<Plan, IrError> {
        self.graph.compile().map_err(|error| match error {
            GraphError::Cycle => IrError::Cycle(self.graph.cycle_witness().unwrap_or_default()),
            other => IrError::Graph { line: 0, error: other },
        })
    }

    /// Longest dependency path with positive node durations; assumes unlimited
    /// parallel resources. Ties use lexical predecessor then lexical endpoint.
    pub fn critical_path(&self) -> Result<CriticalPath, IrError> {
        let plan = self.compile()?;
        let mut finish = self.durations.clone();
        let mut parent: BTreeMap<String, String> = BTreeMap::new();
        for from in plan.order() {
            for to in &self.graph.outgoing[from] {
                let candidate = finish[from].checked_add(self.durations[to]).ok_or(IrError::Overflow)?;
                if candidate > finish[to] ||
                    (candidate == finish[to] && parent.get(to).map_or(true, |p| from < p)) {
                    finish.insert(to.clone(), candidate);
                    parent.insert(to.clone(), from.clone());
                }
            }
        }
        let mut best: Option<(&String, u64)> = None;
        for (id, &duration) in &finish {
            if best.map_or(true, |(_, d)| duration > d) {
                best = Some((id, duration));
            }
        }
        let Some((end, duration)) = best else {
            return Ok(CriticalPath { nodes: Vec::new(), duration: 0 });
        };
        let mut nodes = vec![end.clone()];
        let mut current = end;
        while let Some(previous) = parent.get(current) {
            nodes.push(previous.clone());
            current = previous;
        }
        nodes.reverse();
        Ok(CriticalPath { nodes, duration })
    }
}

impl Graph {
    /// Iterative DFS. Returns a closed path where every consecutive pair is
    /// an actual directed edge. Deterministic traversal; no recursive stack.
    pub fn cycle_witness(&self) -> Option<Vec<String>> {
        let mut color: BTreeMap<&str, u8> = self.outgoing.keys().map(|k| (k.as_str(), 0)).collect();
        for root in self.outgoing.keys().map(String::as_str) {
            if color[root] != 0 { continue; }
            color.insert(root, 1);
            let mut stack = vec![(root, self.outgoing[root].iter())];
            while !stack.is_empty() {
                let next = stack.last_mut().expect("nonempty").1.next().map(String::as_str);
                match next {
                    Some(to) if color[to] == 0 => {
                        color.insert(to, 1);
                        stack.push((to, self.outgoing[to].iter()));
                    }
                    Some(to) if color[to] == 1 => {
                        let start = stack.iter().position(|(id, _)| *id == to).expect("gray node in stack");
                        let mut witness: Vec<String> = stack[start..].iter().map(|(id, _)| (*id).to_owned()).collect();
                        witness.push(to.to_owned());
                        return Some(witness);
                    }
                    Some(_) => {}
                    None => {
                        let (id, _) = stack.pop().expect("nonempty");
                        color.insert(id, 2);
                    }
                }
            }
        }
        None
    }
}
