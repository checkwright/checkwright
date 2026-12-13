// spec: gate-sdk/SPEC.md §Output contract — every bundled gate run over a corpus holding nothing it
// reads, and each that passes there says not applicable on its rendered clean line

mod common;

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::process::Stdio;

const BIN: &str = env!("CARGO_BIN_EXE_checkwright-gates");

const NOT_APPLICABLE: &str = "not applicable: ";

// spec: gate-sdk/SPEC.md §Output contract — a real pass is admitted by name with the opening it
// prints: a gate whose corpus is every tracked path reads the scratch repository's one file
const REAL_PASSES: &[(&str, &str)] = &[("check-leftover-files", "1 file(s) judged in the tracked tree;")];

// spec: gate-sdk/SPEC.md §Output contract — a refusal naming neither a coupled knob nor a coupled path
// is admitted by name with its cause
const ADMITTED_REFUSALS: &[(&str, &str)] = &[];

struct Scratch(PathBuf);

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn empty_corpus(case: &str) -> Scratch {
    let dir = std::env::temp_dir().join(format!("checkwright-empty-corpus-{}-{}", case, std::process::id()));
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

fn run_gate(gate: &str, scratch: &Scratch) -> std::process::Output {
    common::scrubbed(BIN)
        .arg(gate)
        .current_dir(&scratch.0)
        .stdin(Stdio::null())
        .env("GATE_SDK_TMP_DIR", scratch.0.join(".tmp"))
        .env("GIT_CEILING_DIRECTORIES", std::env::temp_dir())
        .output()
        .expect("cannot run the binary under test")
}

fn knob_defaults() -> HashMap<String, Vec<String>> {
    let out = common::scrubbed(BIN).args(["--emit", "knob-roster"]).output().expect("cannot run the binary under test");
    assert!(out.status.success(), "--emit knob-roster exited {:?}", out.status.code());
    String::from_utf8_lossy(&out.stdout)
        .lines()
        .filter_map(|l| {
            let mut cols = l.splitn(3, '\t');
            let name = cols.next()?.to_string();
            let values = cols.nth(1).unwrap_or("").split_whitespace().map(str::to_string).collect();
            Some((name, values))
        })
        .collect()
}

fn couples(gate: &str) -> Vec<String> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let mut dirs: Vec<PathBuf> = std::fs::read_dir(&root)
        .expect("cannot list the source tree")
        .filter_map(|e| e.ok().map(|e| e.path().join("checks")))
        .collect();
    dirs.push(root.join("scripts"));
    let Some(text) = dirs.iter().find_map(|d| std::fs::read_to_string(d.join(format!("{}.gate", gate))).ok()) else {
        return Vec::new();
    };
    text.lines()
        .filter_map(|l| l.strip_prefix("# graph:"))
        .flat_map(|l| l.split_whitespace())
        .filter_map(|w| w.strip_prefix("couples="))
        .flat_map(|c| c.split(','))
        .map(str::to_string)
        .collect()
}

fn cause_candidates(gate: &str, defaults: &HashMap<String, Vec<String>>) -> Vec<String> {
    let mut names = Vec::new();
    for token in couples(gate) {
        if token.starts_with("kit:") {
            continue;
        }
        if let Some(knob) = token.strip_prefix("knob:") {
            let name = knob.split('/').next().unwrap_or(knob);
            names.push(name.to_string());
            names.extend(defaults.get(name).into_iter().flatten().cloned());
            continue;
        }
        let head = token.split(['*', '?', '[', '{']).next().unwrap_or("").trim_end_matches('/');
        names.push(head.to_string());
    }
    names.retain(|n| n.len() >= 2);
    names
}

// spec: gate-sdk/SPEC.md §Output contract — a knob-shaped word names the knob, and a word holding a
// separator or an extension names the path read
fn names_an_input(word: &str) -> bool {
    let word = word.trim_matches(|c: char| !c.is_alphanumeric() && c != '_' && c != '/' && c != '.');
    let knob = word.contains('_')
        && word.chars().next().is_some_and(|c| c.is_ascii_uppercase())
        && word.chars().all(|c| c.is_ascii_uppercase() || c.is_ascii_digit() || c == '_');
    let path = word.contains('/') || word.rsplit_once('.').is_some_and(|(stem, ext)| !stem.is_empty() && (2..=5).contains(&ext.len()));
    knob || path
}

#[test]
fn a_gate_that_cannot_run_on_an_empty_corpus_names_what_it_lacked() {
    let scratch = empty_corpus("refusal");
    let defaults = knob_defaults();
    let mut unnamed = Vec::new();
    let mut refused = 0usize;
    for gate in &bundled() {
        let out = run_gate(gate, &scratch);
        if out.status.code() == Some(0) {
            continue;
        }
        refused += 1;
        let text = format!("{}{}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr));
        let named = cause_candidates(gate, &defaults).iter().any(|c| text.contains(c.as_str()))
            || text.split_whitespace().any(names_an_input);
        if !named && !ADMITTED_REFUSALS.iter().any(|(g, _)| g == gate) {
            unnamed.push(format!("{}: {}", gate, text.lines().next().unwrap_or("")));
        }
    }
    assert!(refused > 0, "no bundled gate exited non-zero on the empty corpus, so the rule read nothing");
    assert!(
        unnamed.is_empty(),
        "exited non-zero on an empty corpus naming no knob or path its couples name:\n{}",
        unnamed.join("\n")
    );
}

#[test]
fn a_gate_passing_an_empty_corpus_says_not_applicable() {
    let scratch = empty_corpus("pass");
    let gates = bundled();
    assert!(!gates.is_empty(), "--list named no bundled gate");
    let mut unsignalled = Vec::new();
    let mut passed = 0usize;
    for gate in &gates {
        let out = run_gate(gate, &scratch);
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
