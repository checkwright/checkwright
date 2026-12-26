// spec: evidence-kit/SPEC.md §bin/run-validate.sh — *Suites side by side*: what a pooled suite sees of
// the terminal, and an interrupted run stopping every suite it runs, each with what it started. Driven
// through the binary, since a session and a signal disposition are the process's own
#![cfg(unix)]

mod common;

use std::os::unix::io::{AsRawFd, FromRawFd};
use std::os::unix::process::{CommandExt, ExitStatusExt};
use std::path::Path;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

const BIN: &str = env!("CARGO_BIN_EXE_checkwright-gates");
const HEADER: &str = "# contract: evidence-manifest v2\n";

fn appears(path: &Path) {
    let end = Instant::now() + Duration::from_secs(20);
    while !path.exists() {
        assert!(Instant::now() < end, "{} never appeared", path.display());
        std::thread::sleep(Duration::from_millis(25));
    }
}

// spec: evidence-kit/SPEC.md §bin/run-validate.sh — three suites over one script, `$1` its suite, two
// running at once
fn consumer(name: &str, suite: &str) -> common::scratch::Scratch {
    let dir = common::scratch::temp(format!("checkwright-pooled-{}-{}", std::process::id(), name));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(dir.join("scripts")).expect("the scratch repository");
    std::fs::create_dir_all(dir.join(".workflow")).expect("the workflow directory");
    std::fs::create_dir_all(dir.join(".tmp")).expect("the scratch directory");
    common::git_init(&dir);
    std::fs::write(dir.join(".workflow/validate-evidence.txt"), HEADER).expect("the manifest");
    std::fs::write(dir.join(".workflow/validate-baseline.txt"), "# baseline\n").expect("the baseline");
    std::fs::write(dir.join("suite.sh"), suite).expect("the suite");
    let mut knobs = String::from("EVIDENCE_KIT_RUN_ID = pooled\nEVIDENCE_KIT_JOBS = 2\n");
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
    dir
}

fn arm(dir: &Path) -> Command {
    let mut arm = common::scrubbed(BIN);
    arm.arg("--run-validate")
        .current_dir(dir)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .env("GIT_CEILING_DIRECTORIES", dir);
    arm
}

// spec: evidence-kit/SPEC.md §bin/run-validate.sh — the suite's child runs in the foreground, since a
// shell starts a background one ignoring the interrupt. Its loop ends by itself, so a red case leaves no
// process
fn interrupted(name: &str, signal: libc::c_int) {
    let suite = "trap 'echo cleaned > \"cleaned.$1\"; exit 1' INT TERM HUP QUIT\n\
         echo > \"started.$1\"\n\
         (for ((i = 0; i < 300; i++)); do echo > \"beat.$1\"; sleep 0.1; done)\n";
    let dir = consumer(name, suite);
    let mut arm = arm(&dir);
    // spec: gate-sdk/SPEC.md §The settings cohort, and the crate's first dependency — sound because the
    // hook only calls `signal` and `setrlimit` between fork and exec: the default first, so a runner
    // started ignoring a signal still drives its case, and no core file for a quit
    unsafe {
        arm.pre_exec(move || {
            libc::signal(signal, libc::SIG_DFL);
            libc::setrlimit(libc::RLIMIT_CORE, &libc::rlimit { rlim_cur: 0, rlim_max: 0 });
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
    assert_eq!(manifest, HEADER, "{}: an interrupted run folded a line", name);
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

#[test]
fn a_quit_run_stops_every_pooled_suite() {
    interrupted("quit", libc::SIGQUIT);
}

// spec: evidence-kit/SPEC.md §bin/run-validate.sh — the run holds a terminal in its foreground, as a
// typed one does. A suite the read stops never ends, so a red case kills each suite's group itself
#[test]
fn a_pooled_suite_that_reads_the_terminal_ends() {
    let suite = "echo $$ > \"pid.$1\"\n\
         read -r -t 3 line </dev/tty && echo read > \"tty.$1\" || echo failed > \"tty.$1\"\n\
         read -r line && echo read > \"in.$1\" || echo empty > \"in.$1\"\n";
    let dir = consumer("tty", suite);
    // spec: gate-sdk/SPEC.md §The settings cohort, and the crate's first dependency — sound because the
    // calls open one descriptor this test then owns, and `ptsname` is read before any other call to it
    let (near, far) = unsafe {
        let near = libc::posix_openpt(libc::O_RDWR | libc::O_NOCTTY);
        assert!(near >= 0 && libc::grantpt(near) == 0 && libc::unlockpt(near) == 0, "no pseudo-terminal");
        let name = std::ffi::CStr::from_ptr(libc::ptsname(near)).to_owned();
        let far = libc::open(name.as_ptr(), libc::O_RDWR | libc::O_NOCTTY);
        assert!(far >= 0, "the terminal does not open");
        (std::fs::File::from_raw_fd(near), std::fs::File::from_raw_fd(far))
    };
    let mut arm = arm(&dir);
    let tty = far.as_raw_fd();
    // spec: gate-sdk/SPEC.md §The settings cohort, and the crate's first dependency — sound because the
    // hook only calls `setsid` and `ioctl` between fork and exec, on a descriptor open in both
    unsafe {
        arm.pre_exec(move || {
            if libc::setsid() == -1 || libc::ioctl(tty, libc::TIOCSCTTY as _, 0) == -1 {
                return Err(std::io::Error::last_os_error());
            }
            Ok(())
        });
    }
    let mut child = arm.spawn().expect("cannot run the binary under test");
    let end = Instant::now() + Duration::from_secs(20);
    while child.try_wait().expect("the arm's status").is_none() {
        if Instant::now() > end {
            for s in ["one", "two"] {
                if let Ok(pid) = std::fs::read_to_string(dir.join(format!("pid.{}", s))) {
                    let _ = common::command("kill").args(["-KILL", "--", &format!("-{}", pid.trim())]).status();
                }
            }
            let _ = child.kill();
            let _ = child.wait();
            panic!("a pooled suite that read the terminal never ended");
        }
        std::thread::sleep(Duration::from_millis(25));
    }
    drop((near, far));
    for s in ["one", "two", "three"] {
        let seen = |what: &str| std::fs::read_to_string(dir.join(format!("{}.{}", what, s))).unwrap_or_default();
        assert_eq!((seen("tty").trim(), seen("in").trim()), ("failed", "empty"), "suite {}", s);
    }
}
