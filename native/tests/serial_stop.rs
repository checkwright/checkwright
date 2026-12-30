// spec: evidence-kit/SPEC.md §bin/run-validate.sh — an interrupted run stopping the one program it waits
// on, whichever that is, with what the program started. Driven through the binary, since a session and a
// signal disposition are the process's own
#![cfg(unix)]

mod common;

use common::stop::{self, Bystander, SIGNALS};
use std::io::Write;
use std::os::unix::process::{CommandExt, ExitStatusExt};
use std::path::Path;
use std::process::{Command, Output, Stdio};
use std::time::{Duration, Instant};

const BIN: &str = env!("CARGO_BIN_EXE_checkwright-gates");
const HEADER: &str = "# contract: evidence-manifest v2\n";
const QUICK: Duration = Duration::from_secs(25);

// spec: evidence-kit/SPEC.md §bin/run-validate.sh — what a case interrupts records its own id and its child's.
// The child is one program that ends by itself, in the foreground: a shell's background child ignores the
// interrupt, and a shell loop goes on from one that arrives as the command it waits for ends
const SLOW: &str = "echo $$ > pid\n(echo $BASHPID > child; exec sleep 60)\n";
const CLEANS: &str = "trap 'echo > cleaned; exit 1' INT TERM HUP QUIT\n";

// spec: evidence-kit/SPEC.md §bin/run-validate.sh — `again.sh` is quick once and slow after it, so a
// re-run or a control is the program the interrupt meets
fn consumer(case: &str, slow: &str, knobs: &str) -> common::scratch::Scratch {
    let dir = common::scratch::temp(format!("checkwright-serial-stop-{}-{}", std::process::id(), case));
    let _ = std::fs::remove_dir_all(&dir);
    for sub in ["scripts", ".workflow", ".tmp"] {
        std::fs::create_dir_all(dir.join(sub)).expect("the scratch repository");
    }
    common::git_init(&dir);
    std::fs::write(dir.join(".workflow/validate-evidence.txt"), HEADER).expect("the manifest");
    std::fs::write(dir.join(".workflow/validate-baseline.txt"), "# baseline\none one pass\n").expect("the baseline");
    std::fs::write(dir.join("slow.sh"), slow).expect("the slow program");
    std::fs::write(dir.join("quick.sh"), "exit 0\n").expect("the quick program");
    std::fs::write(dir.join("again.sh"), "[[ -e .tmp/ran ]] || { echo > .tmp/ran; exit 0; }\nexec bash slow.sh\n").expect("the second run");
    let text = format!("EVIDENCE_KIT_RUN_ID = serial\nEVIDENCE_KIT_SUITES[] = one\n{}", knobs);
    std::fs::write(dir.join("scripts/evidence-config.knobs"), text).expect("the knob file");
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
    stop::starting(&mut arm, libc::SIG_DFL);
    arm
}

fn said(out: &Output) -> String {
    format!("{:?}: {}{}", out.status, String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr))
}

fn folded_nothing(case: &str, dir: &Path) {
    let manifest = std::fs::read_to_string(dir.join(".workflow/validate-evidence.txt")).expect("the manifest");
    assert_eq!(manifest, HEADER, "{}: an interrupted run folded a line", case);
}

// spec: evidence-kit/SPEC.md §bin/run-validate.sh — the signal goes to the run alone, and `limit` is the
// longest its stop may take
fn stopped(case: &str, dir: &Path, ids: &[&str], signal: libc::c_int, limit: Duration) -> Duration {
    let arm = arm(dir).process_group(0).spawn().expect("cannot run the binary under test");
    let mut bystander = Bystander::beside(&arm);
    let started: Vec<libc::pid_t> = ids.iter().map(|f| stop::recorded(&dir.join(f))).collect();
    let at = Instant::now();
    stop::send(arm.id() as libc::pid_t, signal);
    let out = stop::ended(case, arm, &started, limit);
    let took = at.elapsed();
    assert_eq!(out.status.signal(), Some(signal), "{}: {}", case, said(&out));
    for pid in started {
        stop::gone(pid, &format!("{}: the program's process {}", case, pid));
    }
    bystander.unharmed();
    folded_nothing(case, dir);
    took
}

fn each_signal(stage: &str, knobs: &str) {
    for signal in SIGNALS {
        let case = format!("{}-{}", stage, signal);
        let dir = consumer(&case, &format!("{}{}", CLEANS, SLOW), knobs);
        stopped(&case, &dir, &["pid", "child"], signal, QUICK);
        assert!(dir.join("cleaned").exists(), "{}: the program had no moment to clean up", case);
    }
}

#[test]
fn an_interrupted_run_stops_the_suite_it_runs_alone() {
    each_signal("suite", "EVIDENCE_KIT_RUN_one = bash slow.sh\n");
}

#[test]
fn an_interrupted_run_stops_its_pre_hook() {
    each_signal("hook", "EVIDENCE_KIT_RUN_one = bash quick.sh\nEVIDENCE_KIT_PRE_HOOK = bash slow.sh\n");
}

#[test]
fn an_interrupted_run_stops_a_re_run() {
    each_signal("rerun", "EVIDENCE_KIT_RUN_one = bash again.sh\nEVIDENCE_KIT_FLAKE_RUNS_one = 1\n");
}

#[test]
fn an_interrupted_run_stops_a_control() {
    each_signal(
        "control",
        "EVIDENCE_KIT_RUN_one = bash again.sh\nEVIDENCE_KIT_CONTROLS[] = guard\nEVIDENCE_KIT_CONTROL_guard = one one BREAK=1\n",
    );
}

#[test]
fn an_interrupted_run_stops_a_consumer_parser() {
    each_signal("parser", "EVIDENCE_KIT_RUN_one = bash quick.sh\nEVIDENCE_KIT_PARSER_one = bash slow.sh\n");
}

#[test]
fn a_suite_that_ignores_the_signal_is_killed_at_the_graces_end() {
    let deaf = format!("trap '' INT TERM HUP QUIT\n{}", SLOW);
    let dir = consumer("deaf", &deaf, "EVIDENCE_KIT_RUN_one = bash slow.sh\n");
    let took = stopped("deaf", &dir, &["pid", "child"], libc::SIGTERM, Duration::from_secs(55));
    assert!(took >= Duration::from_secs(34), "the grace was cut short: {:?}", took);
}

// spec: gate-sdk/SPEC.md §run-gates — a battery in the suite's group gets the signal and stops its own
// gates, a deaf one at its grace's end, before the suite's own grace ends
#[test]
fn a_suite_that_is_a_battery_stops_its_gates_first() {
    let sdk = Path::new(env!("CARGO_MANIFEST_DIR")).parent().expect("repository root").join("gate-sdk");
    let suite = format!(
        "export GATE_SDK_GATES_DIR=\"$PWD/gates\" GATE_SDK_KIT_DIRS='{}' GATE_SDK_JOBS=2\n'{}' --run\n",
        sdk.display(),
        BIN
    );
    let dir = consumer("nested", &suite, "EVIDENCE_KIT_RUN_one = bash slow.sh\n");
    std::fs::create_dir_all(dir.join("gates")).expect("the gates directory");
    std::fs::write(dir.join("gates/gates.list"), "check-one\ncheck-two\n").expect("the registry");
    for (name, trap) in [("one", "trap 'echo > \"$at/cleaned\"; exit 1' INT TERM HUP QUIT"), ("two", "trap '' INT TERM HUP QUIT")] {
        let text = format!(
            "#!/usr/bin/env bash\n# graph: couples=docs/*.md dir=one valve=none tier=precommit\nat='{}'\n{}\n\
             echo $$ > \"$at/pid.{name}\"\n(echo $BASHPID > \"$at/child.{name}\"; exec sleep 60)\n",
            dir.display(),
            trap
        );
        stop::program(&dir.join(format!("gates/check-{}.sh", name)), &text);
    }
    let ids = ["pid.one", "child.one", "pid.two", "child.two"];
    let took = stopped("nested", &dir, &ids, libc::SIGTERM, Duration::from_secs(34));
    assert!(dir.join("cleaned").exists(), "the nested gate had no moment to clean up");
    assert!(took >= Duration::from_secs(29), "the battery's grace was cut short: {:?}", took);
}

#[test]
fn a_suite_alone_keeps_the_runs_standard_input() {
    let dir = consumer("input", "read -r line; printf '%s' \"$line\" > .tmp/heard\n", "EVIDENCE_KIT_RUN_one = bash slow.sh\n");
    let mut arm = arm(&dir).stdin(Stdio::piped()).spawn().expect("cannot run the binary under test");
    arm.stdin.take().expect("the piped input").write_all(b"said\n").expect("the input");
    let out = stop::ended("input", arm, &[], QUICK);
    assert_eq!(out.status.code(), Some(0), "{}", said(&out));
    assert_eq!(std::fs::read_to_string(dir.join(".tmp/heard")).expect("the suite's reading"), "said");
}

// spec: evidence-kit/SPEC.md §bin/run-validate.sh — at its limit a wait names and kills what still holds the
// output of a run that has exited, no id of it having been given
#[test]
fn a_wait_at_its_limit_ends_what_outlived_the_run() {
    let dir = common::scratch::temp(format!("checkwright-serial-stop-{}-held", std::process::id()));
    std::fs::create_dir_all(&*dir).expect("the scratch directory");
    let mut run = common::command("sh");
    run.args(["-c", "sleep 61 & echo $! > held; exec sleep 2"]).current_dir(&*dir);
    let run = run.stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().expect("the run starts");
    let held = stop::recorded(&dir.join("held"));
    let wait = std::panic::AssertUnwindSafe(|| stop::ended("held", run, &[], Duration::from_secs(4)));
    let failure = std::panic::catch_unwind(wait).expect_err("the wait passed over a held output");
    let failure = failure.downcast_ref::<String>().expect("the failure's text");
    assert!(failure.contains("(Some(") && failure.contains("sleep 61"), "{}", failure);
    stop::gone(held, "what held the output");
}

// spec: evidence-kit/SPEC.md §bin/run-validate.sh — typed at a terminal, a suite alone still reads it
#[test]
fn a_suite_alone_reads_the_runs_terminal() {
    let dir = consumer("typed", "echo > .tmp/up; read -r line </dev/tty; printf '%s' \"$line\" > .tmp/heard\n", "EVIDENCE_KIT_RUN_one = bash slow.sh\n");
    let (mut near, far) = stop::terminal();
    let mut arm = arm(&dir);
    arm.stdin(far.try_clone().expect("the terminal"));
    stop::on_terminal(&mut arm, &far);
    let arm = arm.spawn().expect("cannot run the binary under test");
    stop::appears(&dir.join(".tmp/up"));
    near.write_all(b"typed\n").expect("the typed line");
    let out = stop::ended("typed", arm, &[], QUICK);
    drop((near, far));
    assert_eq!(out.status.code(), Some(0), "{}", said(&out));
    assert_eq!(std::fs::read_to_string(dir.join(".tmp/heard")).expect("the suite's reading"), "typed");
}

// spec: evidence-kit/SPEC.md §bin/run-validate.sh — the suite counts the interrupts it gets: one typed at
// the terminal reaches it once on Linux, one sent to the run alone is passed on to it. It waits on a
// builtin, since bash runs a trap only between commands
#[test]
fn at_a_terminal_the_suite_gets_each_interrupt_and_the_run_ends_by_it() {
    let suite = "n=0\ntrap 'n=$((n + 1)); echo $n > count' INT\necho $$ > pid\n\
         end=$((SECONDS + 20)); until ((n > 0 || SECONDS >= end)); do read -r -t 0.1 _ <> <(:); done\n\
         end=$((SECONDS + 2)); until ((SECONDS >= end)); do read -r -t 0.1 _ <> <(:); done\nexit 1\n";
    for typed in [true, false] {
        let case = if typed { "typed-interrupt" } else { "sent-interrupt" };
        let dir = consumer(case, suite, "EVIDENCE_KIT_RUN_one = bash slow.sh\n");
        let (mut near, far) = stop::terminal();
        let mut arm = arm(&dir);
        arm.stdin(far.try_clone().expect("the terminal"));
        stop::on_terminal(&mut arm, &far);
        let arm = arm.spawn().expect("cannot run the binary under test");
        let suite = stop::recorded(&dir.join("pid"));
        std::thread::sleep(Duration::from_millis(300));
        if typed {
            near.write_all(b"\x03").expect("the typed interrupt");
        } else {
            stop::send(arm.id() as libc::pid_t, libc::SIGINT);
        }
        let out = stop::ended(case, arm, &[suite], QUICK);
        drop((near, far));
        assert_eq!(out.status.signal(), Some(libc::SIGINT), "{}: {}", case, said(&out));
        stop::gone(suite, case);
        let count = std::fs::read_to_string(dir.join("count")).unwrap_or_default();
        if cfg!(target_os = "linux") || !typed {
            assert_eq!(count.trim(), "1", "{}: the suite's count of interrupts", case);
        }
        folded_nothing(case, &dir);
    }
}
