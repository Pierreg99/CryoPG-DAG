use std::process::Command;

#[test]
fn demo_prints_plan() {
    let output = Command::new(env!("CARGO_BIN_EXE_cryopg-dag")).arg("demo").output().unwrap();
    assert!(output.status.success());
    assert_eq!(String::from_utf8(output.stdout).unwrap(), "analyze\nbuild\ntest\nreview\n");
}

#[test]
fn invalid_command_fails() {
    let output = Command::new(env!("CARGO_BIN_EXE_cryopg-dag")).arg("unknown").output().unwrap();
    assert_eq!(output.status.code(), Some(2));
}
