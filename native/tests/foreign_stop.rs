// spec: delegation-kit/SPEC.md §Testing — the stop's process-wide halves driven through the binary,
// since a signal disposition is the process's own: an inherited ignored `SIGCHLD`, and an interrupt
// inside and outside a running group
#![cfg(unix)]

mod common;

use std::os::unix::process::{CommandExt, ExitStatusExt};
use std::path::{Path, PathBuf};
use std::process::{Child, Stdio};
use std::time::{Duration, Instant};

const BIN: &str = env!("CARGO_BIN_EXE_checkwright-gates");

struct Scratch(PathBuf);

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

impl Scratch {
    // spec: delegation-kit/SPEC.md §Testing — a committed source repository, a prompt beside it, and
    // the one adapter `s` running the script `adapter.sh`
    fn new(case: &str, adapter: &str) -> Scratch {
        let dir = std::env::temp_dir().join(format!("checkwright-foreign-stop-{}-{}", std::process::id(), case));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("src/scripts")).expect("the source repository");
        std::fs::write(dir.join("prompt.md"), "audit\n").expect("the prompt");
        common::git_init(&dir.join("src"));
        let committed = common::without_git_env("git")
            .args(["-c", "user.name=t", "-c", "user.email=t@example.invalid", "commit", "--allow-empty", "-q", "-m", "x"])
            .current_dir(dir.join("src"))
            .status()
            .is_ok_and(|s| s.success());
        assert!(committed, "the scratch commit failed");
        std::fs::write(dir.join("adapter.sh"), adapter).expect("the adapter script");
        let knobs = format!("DELEGATION_KIT_FOREIGN_ADAPTERS[] = s=bash\nDELEGATION_KIT_FOREIGN_ADAPTERS[] = s={}\n", dir.join("adapter.sh").display());
        std::fs::write(dir.join("src/scripts/delegation-config.knobs"), knobs).expect("the consumer knob file");
        Scratch(dir)
    }

    fn at(&self, rel: &str) -> PathBuf {
        self.0.join(rel)
    }

    fn spawn(&self, prefix: &[&str], path: Option<&Path>) -> Child {
        self.launch(prefix, path, &["--foreign-run", "s", &self.at("prompt.md").display().to_string(), "--key", "k"])
    }

    // spec: delegation-kit/SPEC.md §Testing — the arm's argv `arm`, behind `prefix` (a launcher's
    // words) and with `path` first on the search path where given
    fn launch(&self, prefix: &[&str], path: Option<&Path>, arm: &[&str]) -> Child {
        let (program, rest) = match prefix.split_first() {
            Some((p, rest)) => (p.to_string(), rest.iter().map(|w| w.to_string()).collect()),
            None => (BIN.to_string(), Vec::new()),
        };
        let mut c = common::scrubbed(program);
        c.args(rest)
            .args(arm)
            .current_dir(self.at("src"))
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .env("GIT_CEILING_DIRECTORIES", &self.0)
            .env("GATE_SDK_TMP_DIR", self.at("src").join(".tmp"))
            .env("DELEGATION_KIT_FOREIGN_TIMEOUT", "60");
        if let Some(dir) = path {
            let inherited = std::env::var_os("PATH").unwrap_or_default();
            let mut dirs = vec![dir.to_path_buf()];
            dirs.extend(std::env::split_paths(&inherited));
            c.env("PATH", std::env::join_paths(dirs).expect("a joinable path"));
        }
        // spec: gate-sdk/SPEC.md §The settings cohort, and the crate's first dependency — sound because
        // the hook only calls `signal` between fork and exec; the default first, so a runner started
        // ignoring `SIGINT` still drives the interrupt cases
        unsafe {
            c.pre_exec(|| {
                libc::signal(libc::SIGINT, libc::SIG_DFL);
                Ok(())
            });
        }
        c.spawn().expect("cannot run the binary under test")
    }

    fn appears(&self, rel: &str) {
        let end = Instant::now() + Duration::from_secs(30);
        while !self.at(rel).exists() {
            assert!(Instant::now() < end, "{} never appeared", rel);
            std::thread::sleep(Duration::from_millis(25));
        }
    }
}

fn interrupt(child: &Child) {
    let sent = common::command("kill")
        .args(["-INT", &child.id().to_string()])
        .status()
        .is_ok_and(|s| s.success());
    assert!(sent, "kill -INT failed");
}

// spec: delegation-kit/SPEC.md §Testing — the arm launched under an ignored `SIGCHLD` still reports
// its adapter's exit, since it restores the default before any spawn
#[test]
fn an_inherited_ignored_sigchld_still_reports_the_adapters_exit() {
    let s = Scratch::new("chld", "exit 3\n");
    let child = s.spawn(&["bash", "-c", "trap '' CHLD; exec \"$0\" \"$@\"", BIN], None);
    let out = child.wait_with_output().expect("the arm ran");
    let line = String::from_utf8_lossy(&out.stdout).into_owned();
    assert!(line.contains(" exit=3 "), "{}\n{}", line, String::from_utf8_lossy(&out.stderr));
}

// spec: delegation-kit/SPEC.md §Testing — a `SIGINT` during the turn reaches the group, whose trap
// runs, and the arm then ends by that signal with no line
#[test]
fn an_interrupt_during_the_turn_stops_the_group_and_ends_the_arm_by_it() {
    let adapter = |s: &Path| {
        format!(
            "trap \"echo trapped > '{}'; exit 0\" INT\necho started > '{}'\nwhile :; do sleep 0.1; done\n",
            s.join("trapped").display(),
            s.join("started").display()
        )
    };
    let dir = std::env::temp_dir().join(format!("checkwright-foreign-stop-{}-turn", std::process::id()));
    let s = Scratch::new("turn", &adapter(&dir));
    let child = s.spawn(&[], None);
    s.appears("started");
    interrupt(&child);
    let out = child.wait_with_output().expect("the arm ran");
    assert_eq!(out.status.signal(), Some(libc::SIGINT), "{:?}: {}", out.status, String::from_utf8_lossy(&out.stderr));
    assert!(out.stdout.is_empty(), "an interrupted arm printed: {}", String::from_utf8_lossy(&out.stdout));
    assert!(s.at("trapped").exists(), "the group never saw the interrupt");
}

// spec: delegation-kit/SPEC.md §Testing — a resumed turn stopped after the rotation leaves no
// `verdict.txt`: the open's is rotated, and the stopped turn's state is unknown
#[test]
fn a_turn_stopped_after_the_rotation_leaves_no_verdict() {
    let dir = std::env::temp_dir().join(format!("checkwright-foreign-stop-{}-verdict", std::process::id()));
    let adapter = format!(
        "if [ -e '{o}' ]; then echo > '{s}'; while :; do sleep 0.1; done; fi\necho > '{o}'\necho opened\n",
        o = dir.join("opened").display(),
        s = dir.join("started").display()
    );
    let s = Scratch::new("verdict", &adapter);
    let script = s.at("adapter.sh").display().to_string();
    let knobs = ["ADAPTERS", "RESUME"]
        .iter()
        .map(|k| format!("DELEGATION_KIT_FOREIGN_{k}[] = s=bash\nDELEGATION_KIT_FOREIGN_{k}[] = s={script}\n"))
        .collect::<String>();
    std::fs::write(s.at("src/scripts/delegation-config.knobs"), knobs).expect("the consumer knob file");
    let open = s.spawn(&[], None).wait_with_output().expect("the open ran");
    let line = String::from_utf8_lossy(&open.stdout).into_owned();
    assert!(open.status.success() && line.contains("resumable"), "{}\n{}", line, String::from_utf8_lossy(&open.stderr));
    let run = s.at("src/.tmp/foreign/k");
    assert_eq!(std::fs::read_to_string(run.join("verdict.txt")).ok().as_deref(), Some(line.as_str()));
    let child = s.launch(&[], None, &["--foreign-resume", "k", &s.at("prompt.md").display().to_string()]);
    s.appears("started");
    interrupt(&child);
    let out = child.wait_with_output().expect("the resume ran");
    assert_eq!(out.status.signal(), Some(libc::SIGINT), "{:?}: {}", out.status, String::from_utf8_lossy(&out.stderr));
    assert!(!run.join("verdict.txt").exists(), "a stopped turn left a verdict");
    assert_eq!(std::fs::read_to_string(run.join("verdict.1.txt")).ok().as_deref(), Some(line.as_str()), "the open's verdict is rotated");
}

// spec: delegation-kit/SPEC.md §Testing — a `SIGINT` during the clone ends the arm by it at once under
// its default disposition, before any spawn
#[test]
fn an_interrupt_during_the_clone_ends_the_arm_at_once() {
    let real = std::env::split_paths(&std::env::var_os("PATH").unwrap_or_default())
        .map(|d| d.join("git"))
        .find(|p| p.is_file())
        .expect("git on the search path");
    let dir = std::env::temp_dir().join(format!("checkwright-foreign-stop-{}-clone", std::process::id()));
    let s = Scratch::new("clone", &format!("echo spawned > '{}'\n", dir.join("spawned").display()));
    std::fs::create_dir_all(s.at("bin")).expect("the fake git's dir");
    let fake = format!(
        "#!/bin/sh\nfor a in \"$@\"; do [ \"$a\" = clone ] && {{ echo > '{}'; exec sleep 5; }}; done\nexec '{}' \"$@\"\n",
        s.at("cloning").display(),
        real.display()
    );
    std::fs::write(s.at("bin/git"), fake).expect("the fake git");
    use std::os::unix::fs::PermissionsExt;
    std::fs::set_permissions(s.at("bin/git"), std::fs::Permissions::from_mode(0o755)).expect("an executable fake git");
    let child = s.spawn(&[], Some(&s.at("bin")));
    s.appears("cloning");
    let sent = Instant::now();
    interrupt(&child);
    let mut child = child;
    while child.try_wait().expect("the arm is waitable").is_none() {
        assert!(sent.elapsed() < Duration::from_secs(3), "the arm outlived the interrupt");
        std::thread::sleep(Duration::from_millis(25));
    }
    let out = child.wait_with_output().expect("the arm ran");
    assert_eq!(out.status.signal(), Some(libc::SIGINT), "{:?}: {}", out.status, String::from_utf8_lossy(&out.stderr));
    assert!(out.stdout.is_empty(), "an interrupted arm printed: {}", String::from_utf8_lossy(&out.stdout));
    assert!(!s.at("spawned").exists(), "the adapter spawned after the interrupt");
}
