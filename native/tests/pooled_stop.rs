// spec: evidence-kit/SPEC.md §bin/run-validate.sh — *Suites side by side*: an interrupted run stops every
// suite it runs, each with what it started, driven through the binary, since a signal disposition is the
// process's own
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

// spec: evidence-kit/SPEC.md §bin/run-validate.sh — the suite's child runs in the foreground, since a
// shell starts a background one ignoring the interrupt. Its loop ends by itself, so a red case leaves no
// process
fn interrupted(name: &str, signal: libc::c_int) {
    let dir = common::scratch::temp(format!("checkwright-pooled-stop-{}-{}", std::process::id(), name));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(dir.join("scripts")).expect("the scratch repository");
    std::fs::create_dir_all(dir.join(".workflow")).expect("the workflow directory");
    std::fs::create_dir_all(dir.join(".tmp")).expect("the scratch directory");
    common::git_init(&dir);
    let header = "# contract: evidence-manifest v2\n";
    std::fs::write(dir.join(".workflow/validate-evidence.txt"), header).expect("the manifest");
    std::fs::write(dir.join(".workflow/validate-baseline.txt"), "# baseline\n").expect("the baseline");
    let suite = "trap 'echo cleaned > \"cleaned.$1\"; exit 1' INT TERM HUP\n\
         echo > \"started.$1\"\n\
         (for ((i = 0; i < 300; i++)); do echo > \"beat.$1\"; sleep 0.1; done)\n";
    std::fs::write(dir.join("suite.sh"), suite).expect("the suite");
    let mut knobs = String::from("EVIDENCE_KIT_RUN_ID = stop\nEVIDENCE_KIT_JOBS = 2\n");
    for s in ["one", "two", "three"] {
        knobs.push_str(&format!(
            "EVIDENCE_KIT_SUITES[] = {s}\nEVIDENCE_KIT_PARALLEL_SUITES[] = {s}\nEVIDENCE_KIT_RUN_{s} = bash suite.sh {s}\n"
        ));
    }
    std::fs::write(dir.join("scripts/evidence-config.knobs"), knobs).expect("the knob file");
    for args in [&["add", "-A"][..], &["commit", "-q", "-m", "seed"][..]] {
        let ok = common::without_git_env("git")
            .args(["-c", "user.name=t", "-c", "user.email=t@example.invalid"])
            .args(args)
            .current_dir(&*dir)
            .status()
            .is_ok_and(|s| s.success());
        assert!(ok, "git {:?}", args);
    }
    let mut arm = common::scrubbed(BIN);
    arm.arg("--run-validate")
        .current_dir(&*dir)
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
    appears(&dir.join("beat.one"));
    appears(&dir.join("beat.two"));
    let sent = common::command("kill")
        .args([format!("-{}", signal), arm.id().to_string()])
        .status()
        .is_ok_and(|s| s.success());
    assert!(sent, "kill -{} failed", signal);
    let out = arm.wait_with_output().expect("the arm ran");
    assert_eq!(out.status.signal(), Some(signal), "{}: {:?}: {}", name, out.status, String::from_utf8_lossy(&out.stderr));
    for s in ["one", "two"] {
        assert!(dir.join(format!("cleaned.{}", s)).exists(), "{}: suite {} had no moment to clean up", name, s);
        let _ = std::fs::remove_file(dir.join(format!("beat.{}", s)));
    }
    std::thread::sleep(Duration::from_secs(1));
    for s in ["one", "two"] {
        assert!(!dir.join(format!("beat.{}", s)).exists(), "{}: suite {}'s child outlived the run", name, s);
    }
    assert!(!dir.join("started.three").exists(), "{}: a waiting suite started after the interrupt", name);
    let manifest = std::fs::read_to_string(dir.join(".workflow/validate-evidence.txt")).expect("the manifest");
    assert_eq!(manifest, header, "{}: an interrupted run folded a line", name);
}

#[test]
fn an_interrupted_run_stops_every_pooled_suite() {
    interrupted("int", libc::SIGINT);
}

#[test]
fn a_terminated_run_stops_every_pooled_suite() {
    interrupted("term", libc::SIGTERM);
}

#[test]
fn a_hung_up_run_stops_every_pooled_suite() {
    interrupted("hup", libc::SIGHUP);
}
