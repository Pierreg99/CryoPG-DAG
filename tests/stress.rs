use cryopg_dag::{Graph,GraphError,Limits,api::analyze_v1,ir::Ir};
#[test]
fn maximum_default_chain(){
    let n=10_000;
    let mut input=String::from("CRYODAG 1\n");
    for i in 0..n{input.push_str(&format!("node n{i:05} 1\n"));}
    for i in 1..n{input.push_str(&format!("edge n{:05} n{i:05}\n",i-1));}
    let a=analyze_v1(&input,Limits::default()).unwrap();
    assert_eq!(a.order.len(),n);assert_eq!(a.critical.duration,n as u64);
    assert_eq!(a.critical.nodes.len(),n);assert_eq!(a.canonical,input);
}
#[test]
fn dense_bounded_acyclic_graph(){
    let mut g=Graph::new(Limits{nodes:1000,edges:5000});
    for i in 0..1000{g.add_node(&format!("n{i:04}")).unwrap();}
    for i in 0..1000{for j in 1..=5{if i+j<1000{
        g.add_edge(&format!("n{i:04}"),&format!("n{:04}",i+j)).unwrap();
    }}}
    assert_eq!(g.edge_count(),4985);
    assert_eq!(g.compile().unwrap().order().len(),1000);
}
#[test]
fn edge_ceiling_is_enforced(){
    let mut g=Graph::new(Limits{nodes:3,edges:1});
    for id in ["a","b","c"]{g.add_node(id).unwrap();}
    g.add_edge("a","b").unwrap();
    assert_eq!(g.add_edge("b","c"),Err(GraphError::EdgeLimit));
}
fn next(seed:&mut u64)->u8{
    *seed=seed.wrapping_mul(6364136223846793005).wrapping_add(1);(*seed>>32) as u8
}
#[test]
fn deterministic_mutation_corpus(){
    let mut seed=0x5eed_u64;
    let original=b"CRYODAG 1\nnode a 1\nnode b 2\nedge a b\n";
    for i in 0..512{
        let mut data=original.to_vec();
        let count=(next(&mut seed)%8)+1;
        for _ in 0..count{let pos=next(&mut seed) as usize%data.len();data[pos]=next(&mut seed);}
        if i%7==0{data.truncate(next(&mut seed) as usize%data.len());}
        if let Ok(ir)=Ir::read(data.as_slice(),Limits::default()){
            let canonical=ir.canonical().unwrap();
            let roundtrip=Ir::parse(&canonical,Limits::default()).unwrap();
            assert_eq!(roundtrip.canonical().unwrap(),canonical);
        }
    }
}
