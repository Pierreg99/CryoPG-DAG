use cryopg_dag::{Graph, Limits};
use cryopg_dag::ir::Ir;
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

fn ir_command(command: &str) -> Result<(), cryopg_dag::ir::IrError> {
    let ir = Ir::read(std::io::stdin().lock(), Limits::default())?;
    match command {
        "canonical" => ir.write(std::io::stdout().lock())?,
        "critical" => {
            let path = ir.critical_path()?;
            println!("duration {}", path.duration);
            for id in path.nodes { println!("{id}"); }
        }
        _ => unreachable!("validated command"),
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
        (Some(command @ ("canonical" | "critical")), None) => match ir_command(command) {
            Ok(()) => ExitCode::SUCCESS,
            Err(error) => { eprintln!("{error}"); ExitCode::FAILURE }
        },
        (Some("--help") | Some("-h"), None) => {
            println!("cryopg-dag demo | canonical | critical (IR commands read stdin)");
            ExitCode::SUCCESS
        }
        _ => {
            eprintln!("Usage: cryopg-dag demo | canonical | critical");
            ExitCode::from(2)
        }
    }
}
