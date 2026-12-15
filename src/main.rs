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

fn ir_command(command: &str, path: Option<&str>) -> Result<(), cryopg_dag::ir::IrError> {
    let ir = if let Some(path)=path {
        let file=std::fs::File::open(path).map_err(cryopg_dag::ir::IrError::Io)?;
        Ir::read(file,Limits::default())?
    } else { Ir::read(std::io::stdin().lock(), Limits::default())? };
    match command {
        "canonical" => ir.write(std::io::stdout().lock())?,
        "validate" => { ir.critical_path()?; println!("valid"); }
        "plan" => { for id in ir.compile()?.order(){println!("{id}");} }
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
    let args:Vec<String>=std::env::args().skip(1).collect();
    let command=args.first().map(String::as_str);
    if args.len()==1 && command==Some("demo"){
        return match demo(){Ok(())=>ExitCode::SUCCESS,Err(error)=>{eprintln!("{error}");ExitCode::FAILURE}};
    }
    if args.len()==1 && matches!(command,Some("--help"|"-h")){
        println!("cryopg-dag demo | canonical | critical | plan | validate [--file PATH]");
        return ExitCode::SUCCESS;
    }
    if let Some(cmd @ ("canonical"|"critical"|"plan"|"validate"))=command {
        let path=match args.as_slice(){
            [_]=>None,
            [_,flag,path] if flag=="--file"=>Some(path.as_str()),
            _=>{eprintln!("invalid arguments");return ExitCode::from(2);}
        };
        return match ir_command(cmd,path){Ok(())=>ExitCode::SUCCESS,Err(error)=>{eprintln!("{error}");ExitCode::FAILURE}};
    }
    eprintln!("Usage: cryopg-dag demo | canonical | critical | plan | validate [--file PATH]");
    ExitCode::from(2)
}
