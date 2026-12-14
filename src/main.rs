use cryopg_dag::Graph;
use std::process::ExitCode;

fn demo() -> Result<(), cryopg_dag::GraphError> {
    let mut graph = Graph::default();
    for id in ["analyze", "build", "test", "review"] {
        graph.add_node(id)?;
    }
    for (from, to) in [("analyze", "build"), ("build", "test"), ("test", "review")] {
        graph.add_edge(from, to)?;
    }
    for id in graph.compile()?.order() {
        println!("{id}");
    }
    Ok(())
}

fn main() -> ExitCode {
    let mut args = std::env::args().skip(1);
    match (args.next().as_deref(), args.next()) {
        (Some("demo"), None) => match demo() {
            Ok(()) => ExitCode::SUCCESS,
            Err(error) => {
                eprintln!("{error}");
                ExitCode::FAILURE
            }
        },
        (Some("--help") | Some("-h"), None) => {
            println!("cryopg-dag demo   Print a deterministic example plan");
            ExitCode::SUCCESS
        }
        _ => {
            eprintln!("Usage: cryopg-dag demo");
            ExitCode::from(2)
        }
    }
}
