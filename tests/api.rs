use cryopg_dag::{Limits,api::analyze_v1};
use std::io::Write;
use std::process::{Command,Stdio};
const EX:&str=include_str!("../examples/diamond.dag");
#[test]
fn rust_facade(){
    let a=analyze_v1(EX,Limits::default()).unwrap();
    assert_eq!(a.canonical,EX.replace("\r\n","\n"));assert_eq!(a.order,["a","b","c","d"]);assert_eq!(a.critical.duration,8);
}
#[test]
fn cli_plan_and_validate_stdin(){
    for (cmd,expected) in [("plan","a\nb\nc\nd\n"),("validate","valid\n")]{
        let mut child=Command::new(env!("CARGO_BIN_EXE_cryopg-dag")).arg(cmd).stdin(Stdio::piped()).stdout(Stdio::piped()).spawn().unwrap();
        child.stdin.take().unwrap().write_all(EX.as_bytes()).unwrap();
        let out=child.wait_with_output().unwrap();
        assert!(out.status.success());assert_eq!(out.stdout,expected.as_bytes());
    }
}
#[test]
fn explicit_local_file_input(){
    let path=std::env::temp_dir().join(format!("cryodag-{}-{}.dag",std::process::id(),std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos()));
    let mut file=std::fs::OpenOptions::new().create_new(true).write(true).open(&path).unwrap();
    let canonical=EX.replace("\r\n","\n");
    let crlf=canonical.replace("\n","\r\n");
    file.write_all(crlf.as_bytes()).unwrap();drop(file);
    let output=Command::new(env!("CARGO_BIN_EXE_cryopg-dag")).args(["canonical","--file"]).arg(&path).output();
    std::fs::remove_file(path).unwrap();let out=output.unwrap();
    assert!(out.status.success());assert_eq!(out.stdout,canonical.as_bytes());
}
