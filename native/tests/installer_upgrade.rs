// spec: installer/SPEC.md §update — the upgrade view driven end to end: a scratch package whose newer
// release adds a gate, over a tree whose placed binary is a stub that lists the kit's descriptors off
// the disk, so a roster read after the payload write would take the added gate as prior
#![cfg(unix)]

mod common;

use std::ffi::OsStr;
use std::path::{Path, PathBuf};
use std::process::Stdio;

const BIN: &str = env!("CARGO_BIN_EXE_checkwright-gates");

struct Scratch {
    dir: common::scratch::Scratch,
    pkg: PathBuf,
    bin: PathBuf,
    repo: PathBuf,
}

// spec: delegation-kit/SPEC.md §The turn-end liveness hook — a file a case spawns is written by a
// child process, so no sibling test's fork holds its write descriptor into the spawn as ETXTBSY
fn by_a_child(script: &str, args: &[&OsStr]) {
    let out = common::command("sh").arg("-c").arg(script).arg("sh").args(args).output().expect("sh did not spawn");
    assert!(out.status.success(), "the writer failed: {}", String::from_utf8_lossy(&out.stderr));
}

fn git(s: &Scratch, args: &[&str]) -> String {
    let out = common::without_git_env("git").arg("-C").arg(&s.repo).args(args).output().expect("git did not spawn");
    String::from_utf8_lossy(&out.stdout).into_owned()
}

fn release(s: &Scratch, version: &str, gates: &[&str]) {
    std::fs::write(s.pkg.join("package.json"), format!("{{\"name\":\"scratch\",\"version\":\"{}\"}}\n", version)).expect("package.json");
    let checks = s.pkg.join("payload").join("a-kit").join("checks");
    std::fs::create_dir_all(&checks).expect("the kit's checks directory");
    for g in gates {
        std::fs::write(checks.join(format!("{}.gate", g)), "# graph: couples=* dir=one valve=none tier=precommit\n# spec: a-kit/SPEC.md §x — a scratch gate\n")
            .expect("a descriptor");
    }
    std::fs::write(checks.join("check-page.gate"), "# graph: couples=* dir=one valve=none tier=precommit\n# projection: knob:GATE_SDK_GRAPH_ARTIFACT\n# install: zero-config\n")
        .expect("the page's reader");
}

fn scratch(case: &str) -> Scratch {
    let dir = common::scratch::temp(format!("checkwright-installer-upgrade-{}-{}", std::process::id(), case));
    let _ = std::fs::remove_dir_all(&dir);
    let pkg = dir.join("pkg");
    let art = pkg.join("payload").join("artifact").join("t");
    let repo = dir.join("repo");
    for d in [&art, &repo, &dir.join("home")] {
        std::fs::create_dir_all(d).expect("cannot make the scratch tree");
    }
    std::fs::write(pkg.join("profiles.list"), "starter\ta-kit\n").expect("profiles.list");
    let bin = art.join(Path::new(BIN).file_name().expect("a binary name"));
    by_a_child("cp \"$1\" \"$2\"", &[OsStr::new(BIN), bin.as_os_str()]);
    let s = Scratch { dir, pkg, bin, repo };
    git(&s, &["init", "-q"]);
    git(&s, &["config", "user.name", "Scratch"]);
    git(&s, &["config", "user.email", "scratch@example.com"]);
    s
}

// spec: gate-sdk/SPEC.md §lib/test-hermetic.sh — the run reads no knob, git setting or identity of
// the invoking environment
fn init(s: &Scratch) -> (Option<i32>, String, String) {
    let out = common::scrubbed(&s.bin)
        .arg("--init")
        .current_dir(&s.repo)
        .stdin(Stdio::null())
        .env_remove("EMAIL")
        .env("HOME", s.dir.join("home"))
        .env("XDG_CONFIG_HOME", s.dir.join("home"))
        .env("GATE_SDK_UPDATE_CHECK", "off")
        .env("GIT_CEILING_DIRECTORIES", &s.dir)
        .output()
        .expect("cannot run the binary under test");
    (out.status.code(), String::from_utf8_lossy(&out.stdout).into_owned(), String::from_utf8_lossy(&out.stderr).into_owned())
}

// spec: installer/SPEC.md §update — the placed binary's roster is read before any payload write, so
// a gate the release adds is named new even where the prior binary reads its roster off the disk
#[test]
fn an_upgrade_names_the_gate_the_release_adds() {
    let s = scratch("adds-a-gate");
    release(&s, "1.2.2", &["check-old"]);
    let (code, _, err) = init(&s);
    assert_eq!(code, Some(0), "the first init failed: {}", err);
    let placed = std::fs::read_dir(s.repo.join("scripts"))
        .expect("init placed no scripts directory")
        .filter_map(Result::ok)
        .map(|e| e.path())
        .find(|p| p.file_name().is_some_and(|n| n.to_string_lossy().starts_with("checkwright-gates")))
        .expect("init placed no gate binary under scripts/");
    let stub = format!(
        "#!/bin/sh\nif [ \"$*\" = '--emit feature-roster --json' ]; then\n  sep=''\n  printf '{{\"contract\":\"1.0.0\",\"features\":['\n  for f in a-kit/checks/*.gate; do\n    n=$(basename \"$f\" .gate)\n    printf '%s{{\"class\":\"gate\",\"kit\":\"a-kit\",\"name\":\"%s\",\"purpose\":\"\",\"state\":\"unarmed\"}}' \"$sep\" \"$n\"\n    sep=','\n  done\n  printf ']}}\\n'\n  exit 0\nfi\nexec '{}' \"$@\"\n",
        s.bin.display()
    );
    by_a_child("printf '%s' \"$1\" > \"$2\" && chmod 755 \"$2\"", &[OsStr::new(&stub), placed.as_os_str()]);
    git(&s, &["commit", "-qam", "the stub prior binary"]);
    release(&s, "1.2.3", &["check-old", "check-new"]);
    let (code, out, err) = init(&s);
    assert_eq!(code, Some(0), "the upgrading init failed: {}\n{}", out, err);
    let view = out.split("new since v1.2.2, not armed:\n").nth(1).unwrap_or_else(|| panic!("no upgrade view: {}", out));
    let rows: Vec<&str> = view.lines().take_while(|l| l.starts_with("  ")).collect();
    assert!(rows.iter().any(|l| l.contains("check-new")), "the added gate is not named new: {:?}", rows);
    assert!(!rows.iter().any(|l| l.contains("check-old")), "a prior gate is named new: {:?}", rows);
}

// spec: installer/SPEC.md §update — an upgrade to a release adding no gate prints the header closed by
// the none token, with no row after it; the prior binary is the placed one, whose roster carries the
// binary's own rows as the in-process read does
#[test]
fn an_upgrade_adding_nothing_unarmed_prints_none() {
    let s = scratch("adds-nothing");
    release(&s, "1.2.2", &["check-old"]);
    let (code, _, err) = init(&s);
    assert_eq!(code, Some(0), "the first init failed: {}", err);
    release(&s, "1.2.3", &["check-old"]);
    let (code, out, err) = init(&s);
    assert_eq!(code, Some(0), "the upgrading init failed: {}\n{}", out, err);
    let after = out.split("new since v1.2.2, not armed: none\n").nth(1).unwrap_or_else(|| panic!("no none line: {}", out));
    assert!(!after.lines().next().is_some_and(|l| l.starts_with("  ")), "a row follows the none line: {}", out);
}

// spec: installer/SPEC.md §init — an install an earlier release made holds a row for the graph page, so
// the upgrade regenerates it with no report; once the knob moves onto a file of the adopter's, which
// no row names, the upgrade keeps that file and names it
#[test]
fn an_upgrade_regenerates_its_own_graph_page_and_keeps_yours() {
    let s = scratch("graph-page");
    release(&s, "1.2.2", &["check-old"]);
    let (code, _, err) = init(&s);
    assert_eq!(code, Some(0), "the first init failed: {}", err);
    let page = s.repo.join("scripts").join("CHECK-GRAPH.html");
    let ours = std::fs::read_to_string(&page).expect("init's page");
    std::fs::write(&page, "an earlier release's page\n").expect("the earlier page");
    git(&s, &["commit", "-qam", "the page as an earlier release wrote it"]);
    release(&s, "1.2.3", &["check-old"]);
    let (code, out, err) = init(&s);
    assert_eq!(code, Some(0), "the upgrading init failed: {}\n{}", out, err);
    assert_eq!(std::fs::read_to_string(&page).expect("the page"), ours, "the upgrade did not regenerate the page");
    assert!(!out.contains("init did not write were kept"), "init's own page was reported kept: {}", out);

    let yours = s.repo.join("graph.html");
    std::fs::write(&yours, "ours\n").expect("the adopter's file");
    let local = s.repo.join("scripts").join("gate-sdk-config.knobs");
    let seam = std::fs::read_to_string(&local).expect("the seam");
    std::fs::write(&local, format!("{}GATE_SDK_GRAPH_ARTIFACT = graph.html\n", seam)).expect("the moved knob");
    git(&s, &["add", "."]);
    git(&s, &["commit", "-q", "-m", "move the page onto our file"]);
    release(&s, "1.2.4", &["check-old"]);
    let (code, out, err) = init(&s);
    assert_eq!(code, Some(0), "the second upgrade failed: {}\n{}", out, err);
    assert_eq!(std::fs::read_to_string(&yours).expect("the file"), "ours\n", "the upgrade wrote the adopter's file");
    assert!(out.contains("1 file(s) init did not write were kept:\n  graph.html\n"), "the kept file is not named: {}", out);
}
