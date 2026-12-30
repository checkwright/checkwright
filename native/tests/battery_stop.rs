// spec: gate-sdk/SPEC.md §run-gates — an interrupted run stopping every gate it has live, each with what
// it started. Driven through the binary, since a session and a signal disposition are the process's own
#![cfg(unix)]

mod common;

use common::stop::{self, Bystander, SIGNALS};
use std::os::unix::process::{CommandExt, ExitStatusExt};
use std::path::Path;
use std::process::{Child, Command, Output, Stdio};
use std::time::{Duration, Instant};

const BIN: &str = env!("CARGO_BIN_EXE_checkwright-gates");

// spec: gate-sdk/SPEC.md §run-gates — a gate records its own id and its child's. The child is one
// program that ends by itself, in the foreground: a shell's background child ignores the interrupt, and
// a shell loop goes on from one that arrives as the command it waits for ends
const WAITS: &str = "echo $$ > \"pid.$me\"\n(echo $BASHPID > \"child.$me\"; exec sleep 60)\n";

fn cleans() -> String {
    format!("trap 'echo > \"cleaned.$me\"; exit 1' INT TERM HUP QUIT\n{}", WAITS)
}

fn deaf() -> String {
    format!("trap '' INT TERM HUP QUIT\n{}", WAITS)
}

fn consumer(case: &str, gates: &[(&str, String)]) -> common::scratch::Scratch {
    let dir = common::scratch::temp(format!("checkwright-battery-stop-{}-{}", std::process::id(), case));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(dir.join("gates")).expect("the gates directory");
    std::fs::create_dir_all(dir.join("docs")).expect("the docs directory");
    common::git_init(&dir);
    let names: Vec<String> = gates.iter().map(|(n, _)| format!("check-{}\n", n)).collect();
    std::fs::write(dir.join("gates/gates.list"), names.concat()).expect("the registry");
    for (name, body) in gates {
        let text = format!(
            "#!/usr/bin/env bash\n# graph: couples=docs/*.md dir=one valve=none tier=precommit\ncd '{}' || exit 3\nme={}\n{}",
            dir.display(),
            name,
            body
        );
        stop::program(&dir.join(format!("gates/check-{}.sh", name)), &text);
    }
    dir
}

fn configured(program: &str, dir: &Path) -> Command {
    let sdk = Path::new(env!("CARGO_MANIFEST_DIR")).parent().expect("repository root").join("gate-sdk");
    let mut c = common::scrubbed(program);
    c.current_dir(dir)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .env("GATE_SDK_GATES_DIR", dir.join("gates"))
        .env("GATE_SDK_KIT_DIRS", sdk)
        .env("GATE_SDK_TMP_DIR", dir.join(".tmp"))
        .env("GATE_SDK_JOBS", "2")
        .env("GATE_SDK_VERBOSE", "1")
        .env("GIT_CEILING_DIRECTORIES", dir.parent().expect("the scratch's parent"));
    c
}

fn battery(dir: &Path) -> Command {
    let mut c = configured(BIN, dir);
    c.arg("--run");
    c
}

fn said(out: &Output) -> String {
    format!("{:?}: {}{}", out.status, String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr))
}

// spec: gate-sdk/SPEC.md §run-gates — the signal goes to the runner alone, with both gates live and a
// third waiting for a place
fn stopped(case: &str, dir: &Path, mut arm: Command, signal: libc::c_int) -> Duration {
    stop::starting(&mut arm, libc::SIG_DFL);
    let arm: Child = arm.process_group(0).spawn().expect("cannot run the binary under test");
    let mut bystander = Bystander::beside(&arm);
    let started: Vec<libc::pid_t> =
        ["pid.one", "child.one", "pid.two", "child.two"].iter().map(|f| stop::recorded(&dir.join(f))).collect();
    let at = Instant::now();
    stop::send(arm.id() as libc::pid_t, signal);
    let out = arm.wait_with_output().expect("the runner ended");
    let took = at.elapsed();
    assert_eq!(out.status.signal(), Some(signal), "{}: {}", case, said(&out));
    for pid in started {
        stop::gone(pid, &format!("{}: a gate's process {}", case, pid));
    }
    bystander.unharmed();
    assert!(!dir.join("pid.three").exists(), "{}: a waiting gate started after the interrupt", case);
    let printed = String::from_utf8_lossy(&out.stdout).into_owned();
    assert!(!printed.contains("PASS") && !printed.contains("FAIL"), "{}: an interrupted run reported a gate: {}", case, printed);
    took
}

#[test]
fn an_interrupted_run_stops_every_live_gate_with_what_it_started() {
    for signal in SIGNALS {
        let case = format!("signal-{}", signal);
        let dir = consumer(&case, &[("one", cleans()), ("two", cleans()), ("three", cleans())]);
        let took = stopped(&case, &dir, battery(&dir), signal);
        for gate in ["one", "two"] {
            assert!(dir.join(format!("cleaned.{}", gate)).exists(), "{}: gate {} had no moment to clean up", case, gate);
        }
        assert!(took < Duration::from_secs(20), "{}: the stop waited out its grace: {:?}", case, took);
    }
}

// spec: gate-sdk/SPEC.md §run-gates — a stop asked for by signal is the same with the two bounds set
#[test]
fn a_bounded_run_is_stopped_as_an_unbounded_one() {
    let dir = consumer("bounded", &[("one", cleans()), ("two", cleans()), ("three", cleans())]);
    let mut arm = battery(&dir);
    arm.env("GATE_SDK_STALL_MINUTES", "5").env("GATE_SDK_CAP_MINUTES", "5");
    let took = stopped("bounded", &dir, arm, libc::SIGTERM);
    for gate in ["one", "two"] {
        assert!(dir.join(format!("cleaned.{}", gate)).exists(), "gate {} had no moment to clean up", gate);
    }
    assert!(took < Duration::from_secs(20), "the stop waited out its grace: {:?}", took);
}

// spec: gate-sdk/SPEC.md §run-gates — the gates share one grace, so two that ignore the signal cost one
#[test]
fn a_gate_that_ignores_the_signal_is_killed_at_the_graces_end() {
    let dir = consumer("deaf", &[("one", deaf()), ("two", deaf()), ("three", cleans())]);
    let took = stopped("deaf", &dir, battery(&dir), libc::SIGTERM);
    assert!(took >= Duration::from_secs(29), "the grace was cut short: {:?}", took);
    assert!(took < Duration::from_secs(50), "the gates did not share one grace: {:?}", took);
}

// spec: gate-sdk/SPEC.md §run-gates — a stopped run keeps no record of itself. The run after it, whose
// gates end at once, writes all three, so an absent one is the stop's doing; a binary with no release
// stamp stores no verdict
#[test]
fn a_stopped_run_writes_no_timings_log_or_verdict() {
    let ends = |body: String| format!("[[ -e .tmp/go ]] && exit 0\ncd .tmp || exit 3\n{}", body);
    let dir = consumer("records", &[("one", ends(cleans())), ("two", ends(cleans())), ("three", ends(cleans()))]);
    let tmp = dir.join(".tmp");
    std::fs::create_dir_all(&tmp).expect("the temporary directory");
    std::fs::write(dir.join(".gitignore"), ".tmp/\n").expect("the ignore file");
    for args in [&["add", "-A"][..], &["-c", "user.name=t", "-c", "user.email=t@example.invalid", "commit", "-qm", "seed"]] {
        assert!(configured("git", &dir).args(args).status().is_ok_and(|s| s.success()), "git {:?}", args);
    }
    let recording = || {
        let mut arm = battery(&dir);
        arm.env("GATE_SDK_SARIF_FILE", tmp.join("run.sarif")).env("GATE_SDK_VERDICT_STORE", tmp.join("verdicts"));
        arm
    };
    let written = || {
        let verdicts = std::fs::read_dir(tmp.join("verdicts")).map_or(0, |d| d.count());
        (tmp.join("gate-timings.txt").exists(), tmp.join("run.sarif").exists(), verdicts)
    };
    stopped("records", &tmp, recording(), libc::SIGTERM);
    assert_eq!(written(), (false, false, 0), "an interrupted run left a record");
    std::fs::write(tmp.join("go"), "").expect("the gates' release");
    let out = recording().output().expect("cannot run the binary under test");
    assert_eq!(out.status.code(), Some(0), "{}", said(&out));
    let stamped = usize::from(!env!("CHECKWRIGHT_RELEASE").is_empty());
    assert_eq!(written(), (true, true, stamped), "{}", said(&out));
}

// spec: gate-sdk/SPEC.md §run-gates — a signal ignored when the run starts stays ignored
#[test]
fn a_run_started_ignoring_the_signal_runs_to_its_end() {
    let waits = "echo $$ > \"pid.$me\"\nfor ((i = 0; i < 300; i++)); do [[ -e go ]] && exit 0; sleep 0.1; done\nexit 1\n";
    let dir = consumer("ignored", &[("one", waits.to_string())]);
    let mut arm = battery(&dir);
    stop::starting(&mut arm, libc::SIG_IGN);
    let arm = arm.spawn().expect("cannot run the binary under test");
    stop::recorded(&dir.join("pid.one"));
    for signal in SIGNALS {
        stop::send(arm.id() as libc::pid_t, signal);
    }
    std::thread::sleep(Duration::from_millis(300));
    std::fs::write(dir.join("go"), "").expect("the gate's release");
    let out = arm.wait_with_output().expect("the runner ended");
    assert_eq!(out.status.code(), Some(0), "{}", said(&out));
}

// spec: gate-sdk/SPEC.md §run-gates — an uninterrupted run leaves no gate, and what a gate leaves running
// at its own end is untouched
#[test]
fn an_uninterrupted_run_leaves_no_gate_and_no_harm_to_what_one_left() {
    let leaves = "echo $$ > \"pid.$me\"\n(sleep 2; echo > late) >/dev/null 2>&1 &\nexit 0\n";
    let plain = "echo $$ > \"pid.$me\"\nexit 0\n";
    let dir = consumer("whole", &[("one", leaves.to_string()), ("two", plain.to_string())]);
    let out = battery(&dir).output().expect("cannot run the binary under test");
    assert_eq!(out.status.code(), Some(0), "{}", said(&out));
    for gate in ["one", "two"] {
        let pid = stop::recorded(&dir.join(format!("pid.{}", gate)));
        assert!(!stop::live(pid), "gate {} outlived an uninterrupted run", gate);
    }
    stop::appears(&dir.join("late"));
}

// spec: gate-sdk/SPEC.md §run-gates — a gate has no terminal, so one that opens it is refused at once
// rather than stopped by a read it cannot make
#[test]
fn a_gate_cannot_open_the_terminal() {
    let asks = "{ : </dev/tty; } 2>/dev/null && echo opened > tty || echo refused > tty\nexit 0\n";
    let dir = consumer("terminal", &[("one", asks.to_string())]);
    let (near, far) = stop::terminal();
    let mut arm = battery(&dir);
    stop::on_terminal(&mut arm, &far);
    let out = arm.output().expect("cannot run the binary under test");
    drop((near, far));
    assert_eq!(out.status.code(), Some(0), "{}", said(&out));
    assert_eq!(std::fs::read_to_string(dir.join("tty")).expect("the gate's answer").trim(), "refused");
}

// spec: gate-sdk/SPEC.md §git-hook — the hook a commit starts stops its gate as a run does, and the
// commit is not made
#[test]
fn an_interrupted_hook_stops_its_gate_and_refuses_the_commit() {
    for signal in SIGNALS {
        let gate = format!("echo $PPID > runner\n{}", cleans());
        let dir = consumer(&format!("hook-{}", signal), &[("one", gate)]);
        std::fs::write(dir.join("docs/a.md"), "a\n").expect("the staged file");
        let hook = dir.join(".git/hooks/pre-commit");
        std::fs::create_dir_all(hook.parent().expect("the hooks directory")).expect("the hooks directory");
        stop::program(&hook, &format!("#!/bin/sh\nexec '{}' --git-hook pre-commit\n", BIN));
        assert!(configured("git", &dir).args(["add", "docs/a.md"]).status().is_ok_and(|s| s.success()), "git add");
        let mut commit = configured("git", &dir);
        commit.args(["-c", "user.name=t", "-c", "user.email=t@example.invalid", "commit", "-q", "-m", "seed"]);
        stop::starting(&mut commit, libc::SIG_DFL);
        let commit = commit.process_group(0).spawn().expect("cannot run git");
        let mut bystander = Bystander::beside(&commit);
        let gates = ["pid.one", "child.one"].map(|f| stop::recorded(&dir.join(f)));
        stop::send(stop::recorded(&dir.join("runner")), signal);
        let out = commit.wait_with_output().expect("git ended");
        assert!(!out.status.success(), "signal {}: the commit went on: {}", signal, said(&out));
        for pid in gates {
            stop::gone(pid, &format!("signal {}: the hook's gate process {}", signal, pid));
        }
        assert!(dir.join("cleaned.one").exists(), "signal {}: the gate had no moment to clean up", signal);
        bystander.unharmed();
        let head = configured("git", &dir).args(["rev-parse", "-q", "--verify", "HEAD"]).output().expect("cannot run git");
        assert!(!head.status.success(), "signal {}: an interrupted hook let the commit through", signal);
    }
}
