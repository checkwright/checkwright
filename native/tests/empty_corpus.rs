// spec: gate-sdk/SPEC.md §Output contract — every bundled gate run over a corpus holding nothing it
// reads, and each that passes there says not applicable on its rendered clean line

mod common;

use std::path::PathBuf;
use std::process::Stdio;

const BIN: &str = env!("CARGO_BIN_EXE_checkwright-gates");

const NOT_APPLICABLE: &str = "not applicable: ";

// spec: gate-sdk/SPEC.md §Output contract — a real pass is admitted by name with the opening it
// prints: a gate whose corpus is every tracked path reads the scratch repository's one file
const REAL_PASSES: &[(&str, &str)] = &[("check-leftover-files", "1 file(s) judged in the tracked tree;")];

struct Scratch(PathBuf);

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn empty_corpus() -> Scratch {
    let dir = std::env::temp_dir().join(format!("checkwright-empty-corpus-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("cannot create the scratch repository");
    let scratch = Scratch(dir);
    common::git_init(&scratch.0);
    std::fs::write(scratch.0.join("a.txt"), "x\n").expect("cannot write the scratch file");
    for args in [&["add", "a.txt"][..], &["-c", "user.name=t", "-c", "user.email=t@t", "commit", "-qm", "init"][..]] {
        let ok = common::without_git_env("git")
            .args(args)
            .current_dir(&scratch.0)
            .status()
            .is_ok_and(|s| s.success());
        assert!(ok, "git {:?} failed in {}", args, scratch.0.display());
    }
    scratch
}

fn bundled() -> Vec<String> {
    let out = common::scrubbed(BIN).arg("--list").output().expect("cannot run the binary under test");
    assert!(out.status.success(), "--list exited {:?}", out.status.code());
    String::from_utf8_lossy(&out.stdout)
        .lines()
        .filter_map(|l| l.split('\t').next())
        .filter(|n| !n.is_empty())
        .map(str::to_string)
        .collect()
}

#[test]
fn a_gate_passing_an_empty_corpus_says_not_applicable() {
    let scratch = empty_corpus();
    let gates = bundled();
    assert!(!gates.is_empty(), "--list named no bundled gate");
    let mut unsignalled = Vec::new();
    let mut passed = 0usize;
    for gate in &gates {
        let out = common::scrubbed(BIN)
            .arg(gate)
            .current_dir(&scratch.0)
            .stdin(Stdio::null())
            .env("GATE_SDK_TMP_DIR", scratch.0.join(".tmp"))
            .env("GIT_CEILING_DIRECTORIES", std::env::temp_dir())
            .output()
            .expect("cannot run the binary under test");
        if out.status.code() != Some(0) {
            continue;
        }
        let stdout = String::from_utf8_lossy(&out.stdout);
        let Some(clean) = stdout.lines().rev().find(|l| l.contains(": clean (")) else {
            continue;
        };
        passed += 1;
        let rest = clean.split_once(": clean (").map_or("", |(_, r)| r);
        let admitted = REAL_PASSES.iter().any(|(g, opening)| g == gate && rest.starts_with(opening));
        if !rest.starts_with(NOT_APPLICABLE) && !admitted {
            unsignalled.push(format!("{}: {}", gate, clean));
        }
    }
    assert!(passed > 0, "no bundled gate passed the empty corpus, so the rule read nothing");
    assert!(
        unsignalled.is_empty(),
        "passed an empty corpus without opening `{}`:\n{}",
        NOT_APPLICABLE,
        unsignalled.join("\n")
    );
}
