#![cfg(unix)]
// spec: gate-sdk/SPEC.md §run-gates — a call that sweeps its user's private temp dir answers as one
// that finds nothing there, an entry it cannot remove among what it finds
mod common;

use std::ffi::CString;
use std::os::unix::ffi::OsStrExt;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;

fn age(path: &Path) {
    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).expect("a clock past the epoch");
    let then = libc::timeval { tv_sec: (now.as_secs() - 7200) as _, tv_usec: 0 };
    let name = CString::new(path.as_os_str().as_bytes()).expect("a path without NUL");
    assert_eq!(unsafe { libc::utimes(name.as_ptr(), [then, then].as_ptr()) }, 0, "cannot age {}", path.display());
}

// spec: context-kit/SPEC.md §The clear verdict — each row's last field is the time it was read
fn answer(top: &Path) -> (Option<i32>, Vec<String>, String) {
    let out = common::scrubbed(env!("CARGO_BIN_EXE_checkwright-gates"))
        .arg("--clear-verdict")
        .current_dir(top.join("repo"))
        .env("HOME", top.join("home"))
        .env("TMPDIR", top.join("tmp"))
        .output()
        .expect("the binary runs");
    let rows = String::from_utf8_lossy(&out.stdout)
        .lines()
        .map(|l| l.rsplit_once('\t').map_or(l, |(row, _)| row).to_string())
        .collect();
    (out.status.code(), rows, String::from_utf8_lossy(&out.stderr).into_owned())
}

#[test]
fn a_sweep_that_cannot_remove_an_entry_changes_nothing_the_call_says() {
    let top = common::scratch::temp("private-sweep");
    for dir in ["repo", "home", "tmp"] {
        std::fs::create_dir_all(top.join(dir)).expect("scratch");
    }
    common::git_init(&top.join("repo"));
    let before = answer(&top);
    assert!(!before.1.is_empty(), "the call answered nothing: {:?}", before);

    let uid = unsafe { libc::geteuid() };
    let private = top.join("tmp").join(format!("checkwright-{}", uid));
    assert!(private.is_dir(), "the call used no private temp dir, so it proves nothing");
    let stuck = private.join("fence-run.2000000000.0");
    let shut = stuck.join("shut");
    std::fs::create_dir_all(&shut).expect("a planted directory");
    std::fs::write(shut.join("held"), "").expect("a planted file");
    std::fs::set_permissions(&shut, std::fs::Permissions::from_mode(0o000)).expect("a shut directory");
    let gone = private.join("checkwright-merged.2000000000.0");
    std::fs::write(&gone, "").expect("a planted file");
    age(&stuck);
    age(&gone);

    let after = answer(&top);
    let stands = stuck.exists();
    if stands {
        std::fs::set_permissions(&shut, std::fs::Permissions::from_mode(0o700)).expect("an opened directory");
    }
    assert!(!gone.exists(), "the call swept nothing, so it proves nothing");
    // spec: gate-sdk/SPEC.md §run-gates — root opens the shut directory, and no other user does
    assert!(stands || uid == 0, "the shut directory went, so no removal failed");
    assert_eq!(after, before);
}
