#![cfg(unix)]
// spec: gate-sdk/SPEC.md §check-crate-arms — a killed test run's scratch goes at a later run's first
// guard, and nothing else in the temp dir does
mod common;

use std::ffi::CString;
use std::os::unix::ffi::OsStrExt;
use std::os::unix::fs::symlink;
use std::path::Path;
use std::process::Stdio;
use std::time::{Duration, Instant, SystemTime};

const TOP: &str = "CHECKWRIGHT_SCRATCH_SWEEP_TOP";
const NAME: &str = "checkwright-crate-test.";

struct Killed(std::process::Child);

impl Drop for Killed {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

fn run_as_child(case: &str, top: &Path) -> std::process::Child {
    common::command(std::env::current_exe().expect("a running test has an executable"))
        .args([case, "--exact", "--ignored", "--nocapture"])
        .env("TMPDIR", top)
        .env(TOP, top)
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .expect("the test binary re-runs")
}

fn age(path: &Path, secs: u64) {
    let now = SystemTime::now().duration_since(SystemTime::UNIX_EPOCH).expect("a clock past the epoch");
    let then = libc::timeval { tv_sec: (now.as_secs() - secs) as libc::time_t, tv_usec: 0 };
    let name = CString::new(path.as_os_str().as_bytes()).expect("a path without NUL");
    assert_eq!(unsafe { libc::utimes(name.as_ptr(), [then, then].as_ptr()) }, 0, "cannot age {}", path.display());
}

#[test]
fn a_killed_runs_scratch_goes_and_nothing_else_does() {
    let top = common::scratch::temp("sweep");
    std::fs::create_dir_all(&*top).expect("scratch");
    let held = top.join("held");
    let child = Killed(run_as_child("a_run_killed_with_its_guard_live", &top));
    let killed = top.join(format!("{}{}", NAME, child.0.id()));
    let until = Instant::now() + Duration::from_secs(60);
    while !held.exists() && Instant::now() < until {
        std::thread::sleep(Duration::from_millis(20));
    }
    assert!(held.exists(), "the child made no scratch");

    // spec: gate-sdk/SPEC.md §check-crate-arms — the largest pid values no kernel hands out
    let dead = |n: u32| top.join(format!("{}{}", NAME, 2_000_000_000 + n));
    let victim = top.join("victim");
    let stand = [
        dead(1),
        top.join(format!("{}2000000002x", NAME)),
        top.join(format!("{}02000000002", NAME)),
        top.join(format!("x{}2000000002", NAME)),
        top.join(format!("{}2000000002.", NAME)),
        top.join(format!("{}2000000002.01", NAME)),
        top.join(format!("{}2000000002.1.1", NAME)),
        top.join(NAME),
        top.join(format!("{}{}", NAME, std::process::id())),
        victim.clone(),
    ];
    for dir in &stand {
        std::fs::create_dir(dir).expect("a planted directory");
        std::fs::write(dir.join("kept"), "kept").expect("a planted file");
    }
    symlink(&victim, dead(3)).expect("a planted link");
    std::fs::write(dead(4), "a file").expect("a planted file");
    age(&dead(4), 7200);
    std::fs::create_dir(dead(5)).expect("a planted directory");
    symlink(&victim, dead(5).join("link")).expect("a planted link");
    let second = top.join(format!("{}2000000006.12", NAME));
    std::fs::create_dir(&second).expect("a planted directory");
    for dir in stand[1..].iter().chain([&dead(5), &second, &killed]) {
        age(dir, 7200);
    }

    let sweep = |what: &str| {
        let done = run_as_child("a_run_making_one_guard", &top).wait().expect("the child ends");
        assert!(done.success(), "{}: the sweeping child failed", what);
    };
    sweep("the first child still runs");
    assert!(killed.join("case/half").exists(), "a live run's scratch was removed");
    assert!(!dead(5).exists() && !second.exists(), "a dead run's scratch stands");

    drop(child);
    assert!(killed.join("case/half").exists(), "the killed run left nothing, so the sweep proves nothing");
    age(&killed, 7200);
    sweep("the first child was killed");
    assert!(!killed.exists(), "the killed run's scratch stands");
    for dir in &stand {
        assert!(dir.join("kept").exists(), "{} was swept", dir.display());
    }
    assert!(std::fs::symlink_metadata(dead(3)).is_ok_and(|m| m.is_symlink()), "a link was swept");
    assert!(dead(4).is_file(), "a file was swept");

    let left = std::fs::read_dir(&*top).expect("scratch").count();
    assert_eq!(left, stand.len() + 3, "a run left its own parent behind");
}

#[test]
#[ignore = "a_killed_runs_scratch_goes_and_nothing_else_does's child"]
fn a_run_killed_with_its_guard_live() {
    let top = std::env::var_os(TOP).expect("this case runs only as its parent's child");
    let case = common::scratch::temp("case");
    std::fs::create_dir_all(&*case).expect("scratch");
    std::fs::write(case.join("half"), "half").expect("scratch");
    std::fs::write(Path::new(&top).join("held"), "").expect("scratch");
    std::thread::sleep(Duration::from_secs(300));
}

#[test]
#[ignore = "a_killed_runs_scratch_goes_and_nothing_else_does's child"]
fn a_run_making_one_guard() {
    assert!(std::env::var_os(TOP).is_some(), "this case runs only as its parent's child");
    let case = common::scratch::temp("case");
    std::fs::create_dir_all(&*case).expect("scratch");
}

#[test]
fn a_process_leaves_a_fresh_directory_of_its_own_name() {
    let top = common::scratch::temp("taken");
    std::fs::create_dir_all(&*top).expect("scratch");
    let done = run_as_child("a_run_whose_name_is_taken", &top).wait().expect("the child ends");
    assert!(done.success(), "the child wrote into another run's scratch, removed it or left its own");
}

#[test]
#[ignore = "a_process_leaves_a_fresh_directory_of_its_own_name's child"]
fn a_run_whose_name_is_taken() {
    let top = std::env::var_os(TOP).expect("this case runs only as its parent's child");
    let own = Path::new(&top).join(format!("{}{}", NAME, std::process::id()));
    let second = Path::new(&top).join(format!("{}{}.1", NAME, std::process::id()));
    let plant = |dir: &Path| {
        std::fs::create_dir(dir).expect("a planted directory");
        std::fs::write(dir.join("kept"), "kept").expect("a planted file");
    };
    plant(&own);
    age(&own, 7200);
    let case = common::scratch::temp("case");
    assert!(case.starts_with(&own) && !own.join("kept").exists(), "an hour-old directory was not replaced");
    drop(case);

    plant(&own);
    let case = common::scratch::temp("case");
    std::fs::create_dir_all(&*case).expect("scratch");
    assert!(case.starts_with(&second), "{} is not under {}", case.display(), second.display());
    drop(case);
    assert!(own.join("kept").exists(), "a fresh directory was removed");
    assert_eq!(std::fs::read_dir(&own).expect("scratch").count(), 1, "a fresh directory was written into");
    assert!(!second.exists(), "the run left its own parent behind");
}
