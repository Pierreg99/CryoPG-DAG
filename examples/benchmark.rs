//! Bounded repeatable benchmark; results are runner measurements, not SLA.
use cryopg_dag::{Limits,api::analyze_v1};
use std::time::Instant;
fn chain(n:usize)->String{
    let mut input=String::from("CRYODAG 1\n");
    for i in 0..n{input.push_str(&format!("node n{i:05} 1\n"));}
    for i in 1..n{input.push_str(&format!("edge n{:05} n{i:05}\n",i-1));}
    input
}
fn main(){
    for size in [100,1000,10_000]{
        let input=chain(size);
        let warmup=analyze_v1(&input,Limits::default()).unwrap();
        assert_eq!(warmup.critical.duration,size as u64);
        let mut samples=Vec::new();
        for _ in 0..5{
            let start=Instant::now();
            let result=analyze_v1(std::hint::black_box(&input),Limits::default()).unwrap();
            let elapsed=start.elapsed().as_micros();
            assert_eq!(result.critical.duration,size as u64);
            samples.push(elapsed);
        }
        samples.sort_unstable();
        println!("BENCH_CHAIN nodes={size} samples=5 p50_us={} p95_nearest_rank_us={} raw_sorted_us={:?}",samples[2],samples[4],samples);
    }
}
