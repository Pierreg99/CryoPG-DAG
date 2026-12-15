//! Small integer-only WASM ABI. Zero is an error sentinel; no pointers or unsafe blocks.
#![deny(unsafe_op_in_unsafe_fn)]
use cryopg_dag::{Limits,api::analyze_v1};
#[no_mangle]
pub extern "C" fn omega_diamond_duration(a:u32,b:u32,c:u32,d:u32)->u64 {
    if [a,b,c,d].contains(&0){return 0;}
    let ir=format!("CRYODAG 1\nnode a {a}\nnode b {b}\nnode c {c}\nnode d {d}\nedge a b\nedge a c\nedge b d\nedge c d\n");
    analyze_v1(&ir,Limits::default()).map(|r|r.critical.duration).unwrap_or(0)
}
#[no_mangle]
pub extern "C" fn omega_chain_duration(nodes:u32,duration:u32)->u64{
    if !(1..=200).contains(&nodes)||duration==0{return 0;}
    let mut ir=String::from("CRYODAG 1\n");
    for i in 0..nodes{ir.push_str(&format!("node n{i:03} {duration}\n"));}
    for i in 1..nodes{ir.push_str(&format!("edge n{:03} n{i:03}\n",i-1));}
    analyze_v1(&ir,Limits::default()).map(|r|r.critical.duration).unwrap_or(0)
}
