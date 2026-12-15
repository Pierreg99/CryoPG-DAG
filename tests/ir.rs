use cryopg_dag::{Graph, Limits};
use cryopg_dag::ir::{Ir, IrError, MAX_BYTES};

const DIAMOND: &str = "CRYODAG 1\nnode a 2\nnode b 5\nnode c 3\nnode d 1\nedge a b\nedge a c\nedge b d\nedge c d\n";
fn parse(s: &str) -> Ir { Ir::parse(s, Limits::default()).unwrap() }

#[test]
fn canonical_roundtrip() {
    let ir = parse(DIAMOND);
    assert_eq!(ir.canonical().unwrap(), DIAMOND);
    assert_eq!(parse(&ir.canonical().unwrap()).compile().unwrap(), ir.compile().unwrap());
}
#[test]
fn record_order_and_decimal_normalize() {
    let s = "CRYODAG 1\r\nnode b 002\r\nnode a 1\r\nedge a b";
    assert_eq!(parse(s).canonical().unwrap(), "CRYODAG 1\nnode a 1\nnode b 2\nedge a b\n");
}
#[test]
fn edges_canonical_order() {
    let s = "CRYODAG 1\nnode c 1\nnode b 1\nnode a 1\nedge b c\nedge a c\nedge a b\n";
    assert_eq!(parse(s).canonical().unwrap(), "CRYODAG 1\nnode a 1\nnode b 1\nnode c 1\nedge a b\nedge a c\nedge b c\n");
}
#[test]
fn rejects_versions() {
    for s in ["", "CRYODAG 2\n", "CRYODAG 01\n"] {
        assert!(matches!(Ir::parse(s, Limits::default()), Err(IrError::Version)));
    }
}
#[test]
fn rejects_schema() {
    for s in ["node a 0", "node a +1", "node a -1", "node a 18446744073709551616", "node a 1 extra", "node  a 1", "unknown a 1", ""] {
        let input = format!("CRYODAG 1\n{s}\n");
        assert!(matches!(Ir::parse(&input, Limits::default()), Err(IrError::Syntax { line: 2 })));
    }
}
#[test]
fn graph_error_has_line() {
    for s in ["node a 1\nnode a 2", "node a 1\nedge a a", "node a 1\nedge a b"] {
        assert!(matches!(Ir::parse(&format!("CRYODAG 1\n{s}\n"), Limits::default()), Err(IrError::Graph { line: 3, .. })));
    }
}
#[test]
fn rejects_node_after_edge() {
    let s = "CRYODAG 1\nnode a 1\nnode b 1\nedge a b\nnode c 1\n";
    assert!(matches!(Ir::parse(s, Limits::default()), Err(IrError::Syntax { line: 5 })));
}
#[test]
fn closed_cycle_witness() {
    let s = "CRYODAG 1\nnode a 1\nnode b 1\nnode c 1\nedge a b\nedge b c\nedge c b\n";
    match Ir::parse(s, Limits::default()) {
        Err(IrError::Cycle(path)) => assert_eq!(path, ["b","c","b"]),
        other => panic!("expected cycle, got {other:?}"),
    }
}
#[test]
fn acyclic_has_no_witness() {
    let mut g = Graph::default();
    g.add_node("a").unwrap();
    g.add_node("b").unwrap();
    g.add_edge("a","b").unwrap();
    assert_eq!(g.cycle_witness(), None);
}
#[test]
fn long_cycle_is_iterative() {
    let mut g = Graph::default();
    for i in 0..2000 {
        g.add_node(&format!("n{i:04}")).unwrap();
        if i > 0 { g.add_edge(&format!("n{:04}", i-1), &format!("n{i:04}")).unwrap(); }
    }
    g.add_edge("n1999","n0000").unwrap();
    let w = g.cycle_witness().unwrap();
    assert_eq!(w.len(),2001);
    assert_eq!(w.first(),w.last());
}
#[test]
fn weighted_critical_path() {
    let p = parse(DIAMOND).critical_path().unwrap();
    assert_eq!(p.nodes, ["a","b","d"]);
    assert_eq!(p.duration,8);
}
#[test]
fn critical_tie_is_deterministic() {
    let p = parse("CRYODAG 1\nnode b 2\nnode a 2\nnode z 1\nedge b z\nedge a z\n").critical_path().unwrap();
    assert_eq!(p.nodes, ["a","z"]);
}
#[test]
fn empty_and_disconnected() {
    assert_eq!(parse("CRYODAG 1\n").critical_path().unwrap().duration,0);
    assert_eq!(parse("CRYODAG 1\nnode a 1\nnode b 9\n").critical_path().unwrap().nodes,["b"]);
}
#[test]
fn checked_duration_overflow() {
    let s = "CRYODAG 1\nnode a 18446744073709551615\nnode b 1\nedge a b\n";
    assert!(matches!(parse(s).critical_path(),Err(IrError::Overflow)));
}
#[test]
fn bounded_stream_and_utf8() {
    assert!(matches!(Ir::read(std::io::repeat(0).take((MAX_BYTES+1) as u64), Limits::default()), Err(IrError::TooLarge)));
    assert!(matches!(Ir::read(&[255u8][..], Limits::default()), Err(IrError::Utf8)));
}
#[test]
fn stream_roundtrip() {
    let ir = Ir::read(DIAMOND.as_bytes(), Limits::default()).unwrap();
    let mut output = Vec::new();
    ir.write(&mut output).unwrap();
    assert_eq!(output, DIAMOND.as_bytes());
}
#[test]
fn trusted_limits_apply_to_import() {
    assert!(matches!(Ir::parse(DIAMOND, Limits {nodes: 1, edges: 1}),Err(IrError::Graph {line:3,..})));
}
use std::io::Read;
