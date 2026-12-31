// spec: guard-kit/SPEC.md §The generic ruleset — the grant's scratch target, held where the host makes a
// link: a write through one takes no grant, and the same write to a plain scratch target is granted

mod common;

use std::path::Path;
use std::process::Stdio;

const BIN: &str = env!("CARGO_BIN_EXE_checkwright-gates");

struct Scratch(common::scratch::Scratch);

fn git(root: &Path, args: &[&str]) {
    let done = common::without_git_env("git")
        .arg("-C")
        .arg(root)
        .args(args)
        .env("GIT_CEILING_DIRECTORIES", std::env::temp_dir())
        .output()
        .expect("cannot run git");
    assert!(done.status.success(), "git {:?}: {}", args, String::from_utf8_lossy(&done.stderr));
}

// spec: guard-kit/SPEC.md §Testing — a repository holding a gitignored `.tmp/`, a tracked file and a
// tracked directory
fn scratch() -> Scratch {
    let dir = common::scratch::temp(format!("checkwright-grant-link-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(dir.join(".tmp/real")).expect("cannot create the scratch dir");
    std::fs::create_dir_all(dir.join("sub")).expect("cannot create the tracked dir");
    std::fs::write(dir.join(".gitignore"), ".tmp/\nfriction.log\n").expect("ignore file");
    std::fs::write(dir.join("tracked.md"), "tracked\n").expect("tracked file");
    std::fs::write(dir.join("sub/kept.md"), "tracked\n").expect("tracked dir");
    git(&dir, &["init", "-q"]);
    git(&dir, &["add", ".gitignore", "tracked.md", "sub/kept.md"]);
    Scratch(dir)
}

#[cfg(unix)]
fn link(target: &Path, at: &Path, _dir: bool) -> bool {
    std::os::unix::fs::symlink(target, at).is_ok()
}

#[cfg(windows)]
fn link(target: &Path, at: &Path, dir: bool) -> bool {
    if dir {
        std::os::windows::fs::symlink_dir(target, at).is_ok()
    } else {
        std::os::windows::fs::symlink_file(target, at).is_ok()
    }
}

// spec: gate-sdk/SPEC.md §lib/test-hermetic.sh — the case reads no knob of the invoking environment
fn granted(root: &Path, command: &str) -> bool {
    let payload = serde_json::json!({"tool_name": "Bash", "tool_input": {"command": command}}).to_string();
    let mut c = common::scrubbed(BIN);
    c.args(["--hook", "shell-guard"]).current_dir(root).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped());
    c.env("GATE_SDK_NATIVE_BIN", BIN)
        .env("GUARD_KIT_LOG", root.join("friction.log"))
        .env("PWD", root)
        .env("CLAUDE_PROJECT_DIR", root)
        .env("GIT_CEILING_DIRECTORIES", std::env::temp_dir());
    let mut child = c.spawn().expect("cannot run the binary under test");
    if let Err(e) = std::io::Write::write_all(&mut child.stdin.take().expect("piped stdin"), payload.as_bytes()) {
        assert_eq!(e.kind(), std::io::ErrorKind::BrokenPipe, "payload: {}", e);
    }
    let out = child.wait_with_output().expect("cannot await the binary under test");
    out.status.code() == Some(0) && String::from_utf8_lossy(&out.stdout).contains("\"permissionDecision\":\"allow\"")
}

#[test]
fn a_scratch_write_through_a_link_takes_no_grant() {
    let s = scratch();
    let root: &Path = &s.0;
    let pairs = [
        ("echo x >> .tmp/l", "echo x >> .tmp/plain"),
        ("echo x > .tmp/l", "echo x > .tmp/plain"),
        ("echo x > .tmp/dl/f", "echo x > .tmp/real/f"),
    ];
    for (_, plain) in pairs {
        assert!(granted(root, plain), "{:?} is a plain scratch write and takes its grant", plain);
    }
    let linked = link(&root.join("tracked.md"), &root.join(".tmp/l"), false)
        && link(&root.join("sub"), &root.join(".tmp/dl"), true);
    if !linked {
        return;
    }
    for (through, _) in pairs {
        assert!(!granted(root, through), "{:?} reaches through a link and takes no grant", through);
    }
}
