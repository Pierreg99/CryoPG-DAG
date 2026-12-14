use cryopg_dag::{Graph, GraphError, Limits};

fn graph(ids: &[&str], edges: &[(&str, &str)]) -> Graph {
    let mut g = Graph::default();
    for id in ids {
        g.add_node(id).unwrap();
    }
    for (a, b) in edges {
        g.add_edge(a, b).unwrap();
    }
    g
}

#[test]
fn empty_graph() {
    assert!(Graph::default().compile().unwrap().order().is_empty());
}

#[test]
fn diamond_graph() {
    let g = graph(&["d", "c", "b", "a"], &[("a", "c"), ("a", "b"), ("c", "d"), ("b", "d")]);
    assert_eq!(g.compile().unwrap().order(), ["a", "b", "c", "d"]);
}

#[test]
fn insertion_order_is_irrelevant() {
    let a = graph(&["c", "b", "a"], &[("a", "c"), ("b", "c")]);
    let b = graph(&["a", "b", "c"], &[("b", "c"), ("a", "c")]);
    assert_eq!(a.compile(), b.compile());
}

#[test]
fn disconnected_graph() {
    let g = graph(&["z", "a", "m"], &[("z", "a")]);
    assert_eq!(g.compile().unwrap().order(), ["m", "z", "a"]);
}

#[test]
fn cycles_fail_closed() {
    let g = graph(&["a", "b", "c", "independent"], &[("a", "b"), ("b", "c"), ("c", "a")]);
    assert_eq!(g.compile(), Err(GraphError::Cycle));
}

#[test]
fn rejects_duplicate_nodes() {
    let mut g = graph(&["a"], &[]);
    assert_eq!(g.add_node("a"), Err(GraphError::DuplicateNode("a".into())));
    assert_eq!(g.node_count(), 1);
}

#[test]
fn rejects_invalid_ids() {
    let mut g = Graph::default();
    for id in ["", "a b", "../a", "x\n", "☃"] {
        assert!(matches!(g.add_node(id), Err(GraphError::InvalidId(_))));
    }
    assert!(matches!(g.add_node(&"a".repeat(129)), Err(GraphError::InvalidId(_))));
    assert_eq!(g.node_count(), 0);
}

#[test]
fn rejects_unknown_endpoints() {
    let mut g = graph(&["a"], &[]);
    assert_eq!(g.add_edge("a", "b"), Err(GraphError::UnknownNode("b".into())));
    assert_eq!(g.add_edge("b", "a"), Err(GraphError::UnknownNode("b".into())));
    assert_eq!(g.edge_count(), 0);
}

#[test]
fn rejects_self_edge_and_duplicate_edge() {
    let mut g = graph(&["a", "b"], &[("a", "b")]);
    assert_eq!(g.add_edge("a", "a"), Err(GraphError::SelfEdge("a".into())));
    assert_eq!(g.add_edge("a", "b"), Err(GraphError::DuplicateEdge("a".into(), "b".into())));
    assert_eq!(g.edge_count(), 1);
}

#[test]
fn limits_do_not_mutate_graph() {
    let mut g = Graph::new(Limits { nodes: 2, edges: 1 });
    g.add_node("a").unwrap();
    g.add_node("b").unwrap();
    g.add_edge("a", "b").unwrap();
    assert_eq!(g.add_node("c"), Err(GraphError::NodeLimit));
    assert_eq!(g.add_edge("b", "a"), Err(GraphError::EdgeLimit));
    assert_eq!((g.node_count(), g.edge_count()), (2, 1));
    assert_eq!(g.compile().unwrap().order(), ["a", "b"]);
}

#[test]
fn long_chain_is_iterative() {
    let mut g = Graph::default();
    for i in 0..1000 {
        g.add_node(&format!("n{i:04}")).unwrap();
        if i > 0 {
            g.add_edge(&format!("n{:04}", i - 1), &format!("n{i:04}")).unwrap();
        }
    }
    let p = g.compile().unwrap();
    assert_eq!(p.order().len(), 1000);
    assert_eq!(p.order()[999], "n0999");
}
