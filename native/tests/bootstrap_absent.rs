// spec: installer/SPEC.md §Selection — the roster's `# absent:` line, read by both bootstraps over a
// scratch package on the host the test runs on: the POSIX half under `sh`, the PowerShell half under
// each PowerShell that resolves
mod common;

use std::path::{Path, PathBuf};

const HOSTS: [&str; 6] = [
    "x86_64-unknown-linux-gnu",
    "aarch64-unknown-linux-gnu",
    "x86_64-apple-darwin",
    "aarch64-apple-darwin",
    "x86_64-pc-windows-msvc",
    "aarch64-pc-windows-msvc",
];

struct Dir(PathBuf);

impl Drop for Dir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn resolves(name: &str) -> bool {
    let file = if cfg!(windows) { format!("{}.exe", name) } else { name.to_string() };
    std::env::var_os("PATH").is_some_and(|p| std::env::split_paths(&p).any(|d| d.join(&file).is_file()))
}

fn shells() -> Vec<&'static str> {
    ["sh", "powershell", "pwsh"].into_iter().filter(|s| if *s == "sh" { cfg!(unix) } else { resolves(s) }).collect()
}

fn refusal(shell: &str, case: &str, lines: &dyn Fn(&str) -> String) -> String {
    let dir = Dir(std::env::temp_dir().join(format!("checkwright-absent-{}-{}-{}", std::process::id(), shell, case)));
    let roster: String = HOSTS.iter().map(|t| lines(t)).collect();
    std::fs::create_dir_all(dir.0.join("bin")).unwrap();
    std::fs::create_dir_all(dir.0.join("payload/artifact")).unwrap();
    std::fs::write(dir.0.join("payload/artifact/targets.list"), format!("# a header\nother-triple\n{}", roster)).unwrap();
    let file = if shell == "sh" { "checkwright.sh" } else { "checkwright.ps1" };
    let script = dir.0.join("bin").join(file);
    std::fs::copy(Path::new(env!("CARGO_MANIFEST_DIR")).join("../installer/bin").join(file), &script).unwrap();
    let mut c = common::scrubbed(shell);
    if shell != "sh" {
        c.args(["-NoProfile", "-ExecutionPolicy", "Bypass", "-File"]);
    }
    let out = c.arg(&script).arg("init").output().expect("the bootstrap did not spawn");
    let err = String::from_utf8_lossy(&out.stderr).into_owned();
    assert_eq!((out.status.code(), out.stdout.len()), (Some(2), 0), "{} {}: {}", shell, case, err);
    err
}

#[test]
fn an_absent_host_is_sent_to_the_last_release_that_carries_it() {
    for shell in shells() {
        let err = refusal(shell, "carried", &|t| format!("# absent: {} 1.2.3\n", t));
        let host = HOSTS.iter().find(|t| err.contains(&format!("maps to {}, which this release shipped without; 1.2.3 is the last release that carries it", t)));
        assert!(host.is_some() && err.contains("this host, detected as "), "{}: {}", shell, err);
        for owed in ["set CHECKWRIGHT_VERSION to 1.2.3", "run npx checkwright@1.2.3 init.", "unchanged and keeps working", "expected to carry this platform again"] {
            assert!(err.contains(owed), "{} lacks {:?}: {}", shell, owed, err);
        }
    }
}

#[test]
fn an_absent_host_no_release_carries_is_offered_none() {
    for shell in shells() {
        let err = refusal(shell, "none", &|t| format!("# absent: {} none\n", t));
        assert!(err.contains("which this release shipped without, and no earlier release carries it"), "{}: {}", shell, err);
        assert!(err.contains("nothing to install on this platform yet"), "{}: {}", shell, err);
        assert!(!err.contains("CHECKWRIGHT_VERSION") && !err.contains("npx"), "{}: {}", shell, err);
    }
}

// spec: installer/SPEC.md §Selection — the retired answer stays its own, and a line of another form or
// another triple is no absent line
#[test]
fn a_retired_or_unread_line_is_not_taken_for_an_absent_one() {
    for shell in shells() {
        let err = refusal(shell, "retired", &|t| format!("# retired: {} 1.2.3\n", t));
        assert!(err.contains("which this release no longer publishes; 1.2.3 was the last release") && !err.contains("shipped without"), "{}: {}", shell, err);
        assert!(err.contains("set CHECKWRIGHT_VERSION to 1.2.3") && err.contains("run npx checkwright@1.2.3 init."), "{}: {}", shell, err);
        let err = refusal(shell, "unread", &|t| format!("# absent: {}-x 1.2.3\n# absent:  {} 1.2.3\n# Absent: {} 1.2.3\n# absent: {}\n", t, t, t, t));
        assert!(err.contains("maps to no target this payload declares"), "{}: {}", shell, err);
    }
}
