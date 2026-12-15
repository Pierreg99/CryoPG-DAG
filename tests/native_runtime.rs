#![cfg(target_os = "linux")]
use cryopg_dag::Graph;
use cryopg_dag::process_runtime::{ProcessAction, ProcessError, ProcessRuntime};
use cryopg_dag::scheduler::{Failure, Scheduler, State, TaskSpec};
use std::collections::BTreeMap;
use std::fs;
use std::net::TcpListener;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{Duration, Instant};

static SEQ: AtomicUsize = AtomicUsize::new(0);
struct Fixture { base: PathBuf, root: PathBuf, launcher: PathBuf }
impl Drop for Fixture {
    fn drop(&mut self) { let _ = fs::remove_dir_all(&self.base); }
}
fn unavailable(reason: &str) -> Option<Fixture> {
    assert_ne!(std::env::var("CRYODAG_REQUIRE_NATIVE").ok().as_deref(), Some("1"), "{reason}");
    eprintln!("RUST_NATIVE_NOT_RUN: {reason}");
    None
}
impl Fixture {
    fn create() -> Option<Self> {
        let launcher = ["/usr/bin/bwrap","/bin/bwrap"].iter()
            .map(PathBuf::from).find(|p| p.is_file());
        let Some(launcher) = launcher else { return unavailable("Bubblewrap missing"); };
        let base = std::env::temp_dir().join(format!("cryodag-native-{}-{}",
            std::process::id(), SEQ.fetch_add(1,Ordering::SeqCst)));
        fs::create_dir(&base).unwrap();
        let root = base.join("root");
        let fixture = Self { base, root, launcher };
        fs::create_dir(&fixture.root).unwrap();
        for d in ["bin","proc","dev","tmp","work"] {
            fs::create_dir(fixture.root.join(d)).unwrap();
        }
        let source = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests_py/fixtures/isolation_probe.c");
        let status = Command::new("cc").arg("-static").arg(source)
            .arg("-o").arg(fixture.root.join("bin/probe")).status();
        if !matches!(status,Ok(s) if s.success()) { return unavailable("static fixture build failed"); }
        let mut r = fixture.runtime(&["ready".into()],2000);
        until(&mut r, ProcessRuntime::finished);
        if r.state("a") != Some(State::Succeeded) { return unavailable("namespace preflight failed"); }
        Some(fixture)
    }
    fn action(&self,args: &[String]) -> ProcessAction {
        ProcessAction::isolated(self.launcher.clone(),self.root.clone(),"/bin/probe".into(),args.to_vec()).unwrap()
    }
    fn runtime(&self,args: &[String],timeout_ms:u64) -> ProcessRuntime {
        let mut g=Graph::default();g.add_node("a").unwrap();
        let s=Scheduler::new(&g,BTreeMap::from([("a".into(),TaskSpec {timeout_ms,..Default::default()})]),1).unwrap();
        ProcessRuntime::new(s,BTreeMap::from([("a".into(),self.action(args))])).unwrap()
    }
}
fn until(r:&mut ProcessRuntime, check:impl Fn(&ProcessRuntime)->bool) {
    let end=Instant::now()+Duration::from_secs(5);
    while !check(r) {
        assert!(Instant::now()<end,"runtime test deadline");
        r.tick().unwrap();
        std::thread::sleep(Duration::from_millis(10));
    }
}
fn count_fixture(token:&str)->usize {
    fs::read_dir("/proc").unwrap().filter_map(Result::ok)
        .filter_map(|p| fs::read(p.path().join("cmdline")).ok())
        .filter(|data| {
            let args:Vec<_>=data.split(|b|*b==0).collect();
            args.first().copied()==Some(b"/bin/probe".as_slice())
                && args.iter().any(|a| *a==token.as_bytes())
        }).count()
}
fn tree_test(cancel:bool) {
    let Some(f)=Fixture::create() else {return;};
    let token=f.base.to_string_lossy().into_owned();
    let mut r=f.runtime(&["tree".into(),token.clone()],2000);
    r.tick().unwrap();
    // Observe both actual fixture processes before termination.
    until(&mut r, |_| count_fixture(&token)>=2);
    if cancel {r.cancel("a").unwrap();}
    until(&mut r,ProcessRuntime::finished);
    assert_eq!(r.state("a"),Some(if cancel {State::Cancelled} else {State::Failed(Failure::Timeout)}));
    let end=Instant::now()+Duration::from_secs(2);
    while count_fixture(&token)!=0 {
        assert!(Instant::now()<end,"native fixture process tree still alive");
        std::thread::sleep(Duration::from_millis(10));
    }
    eprintln!("RUST_NATIVE_TREE_PASS cancel={cancel}");
}
#[test]
fn actual_rust_native_filesystem_and_network() {
    let Some(f)=Fixture::create() else {return;};
    let marker=f.base.join("host-marker");
    fs::write(&marker,"test-only").unwrap();
    let listener=TcpListener::bind("127.0.0.1:0").unwrap();
    let args=[marker.to_string_lossy().into_owned(),
        fs::read_link("/proc/self/ns/net").unwrap().to_string_lossy().into_owned(),
        listener.local_addr().unwrap().port().to_string()];
    let mut r=f.runtime(&args,3000);
    until(&mut r,ProcessRuntime::finished);
    assert_eq!(r.state("a"),Some(State::Succeeded));
    assert_eq!(fs::read_to_string(marker).unwrap(),"test-only");
    assert!(!f.root.join("bin/new-file").exists());
    assert!(!f.root.join("work/ok").exists());
    eprintln!("RUST_NATIVE_FS_NET_PASS");
}
#[test]
fn actual_native_tree_cancel() {tree_test(true);}
#[test]
fn actual_native_tree_timeout() {tree_test(false);}
#[test]
fn invalid_native_root_and_launcher_denied() {
    assert!(matches!(ProcessAction::isolated("/bin/true".into(),"/".into(),"/bin/true".into(),vec![]),
        Err(ProcessError::InvalidConfiguration)));
    assert!(matches!(ProcessAction::isolated("/missing-cryodag-launcher".into(),"/tmp".into(),"/bin/true".into(),vec![]),
        Err(ProcessError::InvalidConfiguration)));
}
