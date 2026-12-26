// spec: gate-sdk/SPEC.md §The program roster — an interrupted arm stops the consumer command it waits on,
// driven through the binary, since a signal disposition is the process's own
#![cfg(unix)]

mod common;

use std::os::unix::process::{CommandExt, ExitStatusExt};
use std::path::Path;
use std::process::Stdio;
use std::time::{Duration, Instant};

const BIN: &str = env!("CARGO_BIN_EXE_checkwright-gates");

fn appears(path: &Path) {
    let end = Instant::now() + Duration::from_secs(20);
    while !path.exists() {
        assert!(Instant::now() < end, "{} never appeared", path.display());
        std::thread::sleep(Duration::from_millis(25));
    }
}

fn git(dir: &Path, args: &[&str]) -> String {
    let out = common::without_git_env("git")
        .args(["-c", "user.name=t", "-c", "user.email=t@example.invalid"])
        .args(args)
        .current_dir(dir)
        .output()
        .expect("git runs");
    assert!(out.status.success(), "git {:?}: {}", args, String::from_utf8_lossy(&out.stderr));
    String::from_utf8_lossy(&out.stdout).trim().to_string()
}

// spec: gate-sdk/SPEC.md §The program roster — the command traps the signal and takes a moment to clean
// up, and its own child ignores it, so the one proves the grace and the other the kill. Each loop ends
// by itself, so a red case leaves no process
fn interrupted(name: &str, signal: libc::c_int) {
    let dir = common::scratch::temp(format!("checkwright-consumer-stop-{}-{}", std::process::id(), name));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(dir.join("repo/scripts")).expect("the scratch repository");
    let repo = dir.join("repo");
    common::git_init(&repo);
    std::fs::write(repo.join("a.rs"), "one\ntwo\n").expect("the audited file");
    git(&repo, &["add", "a.rs"]);
    git(&repo, &["commit", "-q", "-m", "seed"]);
    let record = format!(
        "# audit-findings v1\nclass: weekly\nrev: {}\nverdict: findings\nfinding: a.rs:1 an unchecked read\nfinding: a.rs:2 a stale count\n",
        git(&repo, &["rev-parse", "HEAD"])
    );
    std::fs::write(repo.join("record.txt"), record).expect("the record");
    let command = format!(
        "cd '{}' || exit 9\n\
         echo \"$3\" >> calls\n\
         trap 'sleep 0.5; echo cleaned > cleaned; exit 1' INT TERM HUP QUIT\n\
         (trap '' INT TERM HUP QUIT; for ((i = 0; i < 300; i++)); do echo > beat; sleep 0.1; done) &\n\
         for ((i = 0; i < 300; i++)); do echo > leader-beat; sleep 0.1; done\n",
        dir.display()
    );
    std::fs::write(dir.join("filer.sh"), command).expect("the consumer command");
    let knobs = format!(
        "LIFECYCLE_KIT_AUDIT_FILE_CMD[] = bash\nLIFECYCLE_KIT_AUDIT_FILE_CMD[] = {}\n",
        dir.join("filer.sh").display()
    );
    std::fs::write(repo.join("scripts/lifecycle-config.knobs"), knobs).expect("the knob file");
    let mut arm = common::scrubbed(BIN);
    arm.args(["--audit-file", "record.txt"])
        .current_dir(&repo)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .env("GIT_CEILING_DIRECTORIES", &*dir);
    // spec: gate-sdk/SPEC.md §The settings cohort, and the crate's first dependency — sound because the
    // hook only calls `signal` between fork and exec; the default first, so a runner started ignoring a
    // signal still drives its case
    unsafe {
        arm.pre_exec(move || {
            libc::signal(signal, libc::SIG_DFL);
            Ok(())
        });
    }
    let arm = arm.spawn().expect("cannot run the binary under test");
    appears(&dir.join("beat"));
    appears(&dir.join("leader-beat"));
    let sent = common::command("kill")
        .args([format!("-{}", signal), arm.id().to_string()])
        .status()
        .is_ok_and(|s| s.success());
    assert!(sent, "kill -{} failed", signal);
    let out = arm.wait_with_output().expect("the arm ran");
    assert_eq!(out.status.signal(), Some(signal), "{}: {:?}: {}", name, out.status, String::from_utf8_lossy(&out.stderr));
    assert!(dir.join("cleaned").exists(), "{}: the command had no moment to clean up", name);
    for beat in ["beat", "leader-beat"] {
        let _ = std::fs::remove_file(dir.join(beat));
    }
    std::thread::sleep(Duration::from_secs(1));
    assert!(!dir.join("leader-beat").exists(), "{}: the command outlived the arm", name);
    assert!(!dir.join("beat").exists(), "{}: the command's own child outlived the arm", name);
    let calls = std::fs::read_to_string(dir.join("calls")).expect("the calls");
    assert_eq!(calls, "a.rs:1\n", "{}: a finding was handed over after the interrupt", name);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn an_interrupted_arm_stops_its_consumer_command() {
    interrupted("int", libc::SIGINT);
}

#[test]
fn a_terminated_arm_stops_its_consumer_command() {
    interrupted("term", libc::SIGTERM);
}

#[test]
fn a_hung_up_arm_stops_its_consumer_command() {
    interrupted("hup", libc::SIGHUP);
}

#[test]
fn a_quit_arm_stops_its_consumer_command() {
    interrupted("quit", libc::SIGQUIT);
}
