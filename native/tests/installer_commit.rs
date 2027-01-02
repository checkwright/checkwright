// spec: installer/SPEC.md §init — the commit `init` and `uninstall` make, driven end to end: a scratch
// package carrying the binary built for this test run, and a scratch repository whose identity and
// every other setting sit in its own config, never the process environment
#![cfg(unix)]

mod common;

use std::ffi::OsStr;
use std::path::{Path, PathBuf};
use std::process::Stdio;

const BIN: &str = env!("CARGO_BIN_EXE_checkwright-gates");

struct Scratch {
    dir: common::scratch::Scratch,
    bin: PathBuf,
    repo: PathBuf,
}

// spec: installer/SPEC.md §Layout — a package is its `package.json`, its profile roster and a
// payload holding each kit beside the artifact directory the running binary sits in
fn scratch(case: &str) -> Scratch {
    let dir = common::scratch::temp(format!("checkwright-installer-commit-{}-{}", std::process::id(), case));
    let _ = std::fs::remove_dir_all(&dir);
    let pkg = dir.join("pkg");
    let art = pkg.join("payload").join("artifact").join("t");
    let repo = dir.join("repo");
    for d in [&art, &pkg.join("payload").join("a-kit"), &repo, &dir.join("home")] {
        std::fs::create_dir_all(d).expect("cannot make the scratch tree");
    }
    let repo = repo.canonicalize().expect("the repository's resolved path");
    std::fs::write(pkg.join("package.json"), "{\"name\":\"scratch\",\"version\":\"1.2.3\"}\n").expect("package.json");
    std::fs::write(pkg.join("profiles.list"), "starter\ta-kit\n").expect("profiles.list");
    std::fs::write(pkg.join("payload").join("a-kit").join("x.txt"), "x\n").expect("the kit's file");
    let bin = art.join(Path::new(BIN).file_name().expect("a binary name"));
    by_a_child("cp \"$1\" \"$2\"", &[OsStr::new(BIN), bin.as_os_str()]);
    let s = Scratch { dir, bin, repo };
    git(&s, &["init", "-q"]);
    git(&s, &["config", "user.name", "Scratch"]);
    git(&s, &["config", "user.email", "scratch@example.com"]);
    git(&s, &["config", "maintenance.auto", "false"]);
    s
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

// spec: gate-sdk/SPEC.md §lib/test-hermetic.sh — the run reads no knob, git setting or identity of
// the invoking environment
fn verb(s: &Scratch, bin: &Path, args: &[&str]) -> (Option<i32>, String, String) {
    verb_with(s, bin, args, &[])
}

// spec: installer/SPEC.md §init — `verb` with variables the case itself exports, set after the scrub
fn verb_with(s: &Scratch, bin: &Path, args: &[&str], env: &[(&str, &str)]) -> (Option<i32>, String, String) {
    let mut c = common::scrubbed(bin);
    c.args(args).current_dir(&s.repo).stdin(Stdio::null()).env_remove("EMAIL");
    c.env("HOME", s.dir.join("home"))
        .env("XDG_CONFIG_HOME", s.dir.join("home"))
        .env("GATE_SDK_UPDATE_CHECK", "off")
        .env("GIT_CEILING_DIRECTORIES", &s.dir);
    for (k, v) in env {
        c.env(k, v);
    }
    let out = c.output().expect("cannot run the binary under test");
    (
        out.status.code(),
        String::from_utf8_lossy(&out.stdout).into_owned(),
        String::from_utf8_lossy(&out.stderr).into_owned(),
    )
}

fn hook(s: &Scratch, body: &str) {
    let hooks = s.repo.join(".git").join("hooks");
    std::fs::create_dir_all(&hooks).expect("cannot make the hooks directory");
    let text = format!("#!/bin/sh\n{}\n", body);
    by_a_child("printf '%s' \"$1\" > \"$2\" && chmod 755 \"$2\"", &[OsStr::new(&text), hooks.join("pre-commit").as_os_str()]);
}

fn staged(s: &Scratch) -> Vec<String> {
    git(s, &["diff", "--cached", "--name-only"]).lines().map(str::to_string).collect()
}

// spec: installer/SPEC.md §init — a refusing adopter pre-commit fails the `init` verb at exit 1 with
// the files staged, the hook named with its directory, and the follow-up block still printed
#[test]
fn a_refusing_pre_commit_fails_init_with_the_files_staged_and_the_hook_named() {
    let s = scratch("refused");
    hook(&s, "echo 'the hook speaks' >&2\nexit 1");
    let (code, out, err) = verb(&s, &s.bin, &["--init"]);
    assert_eq!(code, Some(1), "init did not exit 1: {}", err);
    let staged = staged(&s);
    assert!(staged.iter().any(|p| p == "a-kit/x.txt") && staged.iter().any(|p| p == "checkwright.lock"), "the install is not staged: {:?}", staged);
    assert!(err.contains("the hook speaks"), "git's account was not relayed: {}", err);
    let hooks = Path::new(".git").join("hooks").display().to_string();
    let named = err.lines().any(|l| {
        l.starts_with("checkwright init: the commit failed, and your pre-commit hook in ")
            && l.contains(&hooks)
            && l.ends_with("judged it — the files are staged")
    });
    assert!(named, "the refusal did not name the hook and its directory: {}", err);
    assert!(err.contains("The kit directories (a-kit) are a vendored dependency") && err.contains("--no-commit"), "{}", err);
    assert!(out.contains("\nnext:\n") && out.contains("\nthen: "), "the follow-up block did not print: {}", out);
}

// spec: installer/SPEC.md §init — with no identity git's strict read accepts, `init` refuses at exit 1
// before any write, after relaying git's account
#[test]
fn an_identity_less_init_refuses_before_any_write() {
    let s = scratch("noident-init");
    git(&s, &["config", "user.name", ""]);
    let (code, _, err) = verb(&s, &s.bin, &["--init"]);
    assert_eq!(code, Some(1), "init did not exit 1: {}", err);
    assert!(!s.repo.join("checkwright.lock").exists(), "the manifest was written");
    assert!(staged(&s).is_empty(), "files were staged");
    assert_eq!(git(&s, &["status", "--porcelain", "--untracked-files=all"]), "", "the worktree was written");
    assert!(err.contains("fatal: "), "git's account was not relayed: {}", err);
    assert!(err.contains("checkwright init: git has no identity to make the commit with\n"), "{}", err);
    assert!(err.contains("help: set user.name and user.email") && err.contains("--no-commit to stage the vendoring"), "{}", err);
}

// spec: installer/SPEC.md §uninstall — the identity precondition refuses before anything is removed
#[test]
fn an_identity_less_uninstall_refuses_before_any_removal() {
    let s = scratch("noident-uninstall");
    let (code, _, err) = verb(&s, &s.bin, &["--init"]);
    assert_eq!(code, Some(0), "the install failed: {}", err);
    git(&s, &["config", "user.name", ""]);
    let (code, _, err) = verb(&s, &s.bin, &["--uninstall"]);
    assert_eq!(code, Some(1), "uninstall did not exit 1: {}", err);
    assert!(s.repo.join("checkwright.lock").is_file() && s.repo.join("a-kit").join("x.txt").is_file(), "files were removed");
    assert_eq!(git(&s, &["status", "--porcelain", "--untracked-files=all"]), "", "the worktree was written");
    assert!(err.contains("checkwright uninstall: git has no identity to make the commit with\n"), "{}", err);
    assert!(err.contains("--no-commit to stage the removal"), "{}", err);
}

// spec: installer/SPEC.md §uninstall — the clone opted in to the placed hooks, `core.hooksPath` naming
// the directory `--install-hooks` made; a value set beforehand is recorded for the restore line
fn opted_in(s: &Scratch) {
    let placed = s.repo.join("scripts").join(s.bin.file_name().expect("a binary name"));
    let (code, _, err) = verb(s, &placed, &["--install-hooks"]);
    assert_eq!(code, Some(0), "the hooks were not placed: {}", err);
}

// spec: installer/SPEC.md §uninstall — a signing program that refuses fails the removal's commit
// after the files and the hooks directory are gone
fn refuse_signing(s: &Scratch) {
    git(s, &["config", "commit.gpgSign", "true"]);
    git(s, &["config", "gpg.program", "false"]);
}

const LEFT: &str = "this clone's core.hooksPath still names the hooks directory that was just removed.";

// spec: installer/SPEC.md §uninstall — a commit failing after the hooks directory's removal still
// reports the line restoring `core.hooksPath`, read before the chain record went
#[test]
fn a_failed_uninstall_commit_still_prints_the_restore_line() {
    let s = scratch("restore");
    let (code, _, err) = verb(&s, &s.bin, &["--init"]);
    assert_eq!(code, Some(0), "the install failed: {}", err);
    opted_in(&s);
    refuse_signing(&s);
    let (code, out, err) = verb(&s, &s.bin, &["--uninstall"]);
    assert_eq!(code, Some(1), "uninstall did not exit 1: {}", err);
    assert!(err.contains("checkwright uninstall: the commit failed"), "{}", err);
    assert!(
        out.contains("Undo that yourself with:\n  git config --unset core.hooksPath\n"),
        "the restore line was lost: {}",
        out
    );
}

// spec: installer/SPEC.md §uninstall — the line restores the value the chain record kept where one
// was set before the opt-in, and a commit failing after the removal prints it
#[test]
fn a_failed_uninstall_commit_restores_the_value_the_record_kept() {
    let s = scratch("restore-prior");
    let (code, _, err) = verb(&s, &s.bin, &["--init"]);
    assert_eq!(code, Some(0), "the install failed: {}", err);
    std::fs::create_dir_all(s.repo.join(".husky")).expect("the prior hooks directory");
    std::fs::write(s.repo.join(".husky").join("README"), "theirs\n").expect("a file in it");
    git(&s, &["add", ".husky"]);
    git(&s, &["commit", "-q", "-m", "theirs"]);
    git(&s, &["config", "core.hooksPath", ".husky"]);
    opted_in(&s);
    refuse_signing(&s);
    let (code, out, err) = verb(&s, &s.bin, &["--uninstall"]);
    assert_eq!(code, Some(1), "uninstall did not exit 1: {}", err);
    assert!(
        out.contains("Undo that yourself with:\n  git config core.hooksPath '.husky'\n"),
        "the prior value was lost: {}",
        out
    );
}

// spec: installer/SPEC.md §uninstall — a chain record that cannot be read is reported with its own
// sentence, no command advised, and a commit failing after the removal still prints it
#[test]
fn a_failed_uninstall_commit_reports_a_record_it_could_not_read() {
    let s = scratch("restore-unread");
    let (code, _, err) = verb(&s, &s.bin, &["--init"]);
    assert_eq!(code, Some(0), "the install failed: {}", err);
    opted_in(&s);
    let record = s.repo.join(".git").join("gate-hooks").join("chain");
    std::fs::write(&record, "not a record\n").expect("cannot spoil the record");
    refuse_signing(&s);
    let (code, out, err) = verb(&s, &s.bin, &["--uninstall"]);
    assert_eq!(code, Some(1), "uninstall did not exit 1: {}", err);
    assert!(
        out.contains(LEFT) && out.contains("cannot read the chain record") && out.contains("no command is advised"),
        "the unread record was not reported: {}",
        out
    );
    assert!(!out.contains("Undo that yourself with"), "a command was advised over an unknown value: {}", out);
}

// spec: installer/SPEC.md §uninstall — a git failure staging the removal is an exit after the hooks
// directory's removal, so it prints the restore line too
#[test]
fn a_removal_that_cannot_be_staged_still_prints_the_restore_line() {
    let s = scratch("restore-stage");
    let (code, _, err) = verb(&s, &s.bin, &["--init"]);
    assert_eq!(code, Some(0), "the install failed: {}", err);
    opted_in(&s);
    std::fs::write(s.repo.join("scripts").join("gates.list"), "# ours now\n").expect("cannot edit a file to be kept");
    std::fs::write(s.repo.join(".gitattributes"), "checkwright.lock filter=refuse\n").expect("cannot name the filter");
    git(&s, &["config", "filter.refuse.clean", "false"]);
    git(&s, &["config", "filter.refuse.required", "true"]);
    let (code, out, err) = verb(&s, &s.bin, &["--uninstall", "--no-commit"]);
    assert_eq!(code, Some(3), "uninstall did not exit 3: {}", err);
    assert!(err.contains("could not stage the removal"), "{}", err);
    assert!(out.contains(LEFT) && out.contains("git config --unset core.hooksPath"), "the restore line was lost: {}", out);
}

// spec: installer/SPEC.md §init — the commit needs the author and the committer both, so a read
// that fails for either half alone refuses, though the other half is exported
const AUTHOR: [(&str, &str); 2] = [("GIT_AUTHOR_NAME", "Author"), ("GIT_AUTHOR_EMAIL", "author@example.com")];
const COMMITTER: [(&str, &str); 2] = [("GIT_COMMITTER_NAME", "Committer"), ("GIT_COMMITTER_EMAIL", "committer@example.com")];

fn refused_with_only(case: &str, exported: &[(&str, &str)]) {
    let s = scratch(case);
    git(&s, &["config", "user.name", ""]);
    let (code, _, err) = verb_with(&s, &s.bin, &["--init"], exported);
    assert_eq!(code, Some(1), "init did not exit 1: {}", err);
    assert!(err.contains("checkwright init: git has no identity to make the commit with\n"), "{}", err);
    assert!(!s.repo.join("checkwright.lock").exists(), "the manifest was written");
}

// spec: installer/SPEC.md §init — an author alone is no identity to commit with
#[test]
fn an_author_identity_alone_refuses() {
    refused_with_only("author-alone", &AUTHOR);
}

// spec: installer/SPEC.md §init — a committer alone is no identity to commit with
#[test]
fn a_committer_identity_alone_refuses() {
    refused_with_only("committer-alone", &COMMITTER);
}

// spec: installer/SPEC.md §init — both halves exported pass with no configured name, so the two
// refusals above are of the half missing and not of the empty config
#[test]
fn both_exported_halves_pass_the_precondition() {
    let s = scratch("both-halves");
    git(&s, &["config", "user.name", ""]);
    let both: Vec<(&str, &str)> = AUTHOR.iter().chain(COMMITTER.iter()).copied().collect();
    let (code, _, err) = verb_with(&s, &s.bin, &["--init"], &both);
    assert_eq!(code, Some(0), "init did not exit 0: {}", err);
}

// spec: installer/SPEC.md §init — the identity precondition is waived where the clean-worktree check
// is, by `--no-commit`, a personal install and `--dry-run`, since it matters only where a commit is
// made
fn waived(case: &str, flag: &str) -> (Scratch, String, String) {
    let s = scratch(case);
    git(&s, &["config", "user.name", ""]);
    let (code, out, err) = verb(&s, &s.bin, &["--init", flag]);
    assert_eq!(code, Some(0), "init {} did not exit 0: {}", flag, err);
    assert!(!err.contains("no identity"), "{} refused for want of an identity: {}", flag, err);
    (s, out, err)
}

#[test]
fn no_commit_runs_with_no_identity_and_stages_the_vendoring() {
    let (s, _, _) = waived("waive-no-commit", "--no-commit");
    assert!(staged(&s).iter().any(|p| p == "checkwright.lock"), "the vendoring was not staged: {:?}", staged(&s));
}

#[test]
fn a_personal_install_runs_with_no_identity_and_commits_nothing() {
    let (s, _, _) = waived("waive-personal", "--personal");
    assert!(s.repo.join("checkwright.lock").is_file(), "the install was not made");
    assert!(staged(&s).is_empty(), "a personal install staged files: {:?}", staged(&s));
}

#[test]
fn a_dry_run_runs_with_no_identity_and_writes_nothing() {
    let (s, _, _) = waived("waive-dry-run", "--dry-run");
    assert!(!s.repo.join("checkwright.lock").exists(), "a dry run wrote the manifest");
}

// spec: installer/SPEC.md §init — the precondition runs before the run knows whether anything will
// change, so a re-run with nothing to change refuses too
#[test]
fn an_identity_less_rerun_with_nothing_to_change_refuses() {
    let s = scratch("noident-nothing");
    let (code, _, err) = verb(&s, &s.bin, &["--init"]);
    assert_eq!(code, Some(0), "the install failed: {}", err);
    git(&s, &["config", "user.name", ""]);
    let (code, _, err) = verb(&s, &s.bin, &["--init"]);
    assert_eq!(code, Some(1), "the re-run did not exit 1: {}", err);
    assert!(err.contains("checkwright init: git has no identity to make the commit with\n"), "{}", err);
}

// spec: installer/SPEC.md §update — update is init with one added precondition, so the identity
// refusal reaches it under init's own prefix
#[test]
fn an_identity_less_update_refuses_under_inits_prefix() {
    let s = scratch("noident-update");
    let (code, _, err) = verb(&s, &s.bin, &["--init"]);
    assert_eq!(code, Some(0), "the install failed: {}", err);
    git(&s, &["config", "user.name", ""]);
    let (code, _, err) = verb(&s, &s.bin, &["--update"]);
    assert_eq!(code, Some(1), "update did not exit 1: {}", err);
    assert!(err.contains("checkwright init: git has no identity to make the commit with\n"), "{}", err);
    assert!(err.contains("--no-commit to stage the vendoring"), "{}", err);
}

// spec: installer/SPEC.md §uninstall — everything a refusal must leave as it was: each path of the
// clone with its mode and bytes, git's own directory, index and config included
fn whole_tree(s: &Scratch) -> std::collections::BTreeMap<PathBuf, (u32, Vec<u8>)> {
    use std::os::unix::fs::PermissionsExt;
    let (mut seen, mut dirs) = (std::collections::BTreeMap::new(), vec![s.repo.clone()]);
    while let Some(d) = dirs.pop() {
        for e in std::fs::read_dir(&d).expect("a readable directory") {
            let p = e.expect("a directory entry").path();
            let m = std::fs::symlink_metadata(&p).expect("a path just listed");
            let body = if m.is_file() { std::fs::read(&p).expect("a readable file") } else { Vec::new() };
            if m.is_dir() {
                dirs.push(p.clone());
            }
            seen.insert(p, (m.permissions().mode(), body));
        }
    }
    seen
}

// spec: installer/SPEC.md §uninstall — the refused run and its dry run exit `code`, say `why` and that
// nothing was removed, and leave the whole clone byte for byte
fn refuses_untouched(s: &Scratch, runs: &[&[&str]], code: i32, why: &str) {
    git(s, &["status"]);
    let before = whole_tree(s);
    for args in runs {
        let (got, _, err) = verb(s, &s.bin, args);
        assert_eq!(got, Some(code), "{:?} did not exit {}: {}", args, code, err);
        assert!(err.contains(why) && err.contains("nothing was removed"), "{:?}: {}", args, err);
        let after = whole_tree(s);
        let moved: Vec<&PathBuf> = before
            .keys()
            .chain(after.keys())
            .filter(|p| before.get(*p) != after.get(*p))
            .collect();
        assert!(moved.is_empty(), "the refused {:?} changed {:?}", args, moved);
    }
}

// spec: installer/SPEC.md §What init seeds — the block is written where a registered member requires
// the agent file, so the scratch kit ships the doctrine and the declaration of its one reader
const DOCTRINE: &str = include_str!("../../doctrine-kit/DOCTRINE.md");
const READER: &str = include_str!("../../doctrine-kit/checks/check-doctrine-registration.gate");
const RUNS: [&[&str]; 2] = [&["--uninstall", "--dry-run"], &["--uninstall"]];
const END: &str = "<!-- doctrine-kit:end -->\n";

const PUBLISHED: &str = "{\"name\":\"scratch\",\"version\":\"1.2.3\",\"repository\":{\"type\":\"git\",\"url\":\"git+https://github.com/o/r.git\"},\"checkwright\":{\"commit\":\"0123456789012345678901234567890123456789\"}}\n";

// spec: installer/SPEC.md §uninstall — an install whose committed agent file the doctrine block was
// appended to, and that file's text once installed
fn with_a_block(case: &str, install: &[&str]) -> (Scratch, PathBuf, String) {
    let s = scratch(case);
    let kit = s.dir.join("pkg").join("payload").join("doctrine-kit");
    std::fs::create_dir_all(kit.join("checks")).expect("the doctrine kit");
    std::fs::write(kit.join("checks").join("check-doctrine-registration.gate"), READER).expect("the reader's declaration");
    std::fs::write(kit.join("DOCTRINE.md"), DOCTRINE).expect("the doctrine");
    std::fs::write(s.dir.join("pkg").join("profiles.list"), "starter\ta-kit\nstarter\tdoctrine-kit\n").expect("profiles.list");
    std::fs::write(
        s.dir.join("pkg").join("package.json"),
        PUBLISHED,
    )
    .expect("package.json");
    let agent = s.repo.join("CLAUDE.md");
    std::fs::write(&agent, "# Ours\n").expect("the agent file");
    git(&s, &["add", "."]);
    git(&s, &["commit", "-q", "-m", "ours"]);
    let (code, out, err) = verb(&s, &s.bin, install);
    assert_eq!(code, Some(0), "the install failed: {}{}", out, err);
    git(&s, &["add", "."]);
    git(&s, &["commit", "-q", "-m", "the install"]);
    let text = std::fs::read_to_string(&agent).expect("the agent file");
    assert!(text.contains(END), "init appended no block: {}", text);
    (s, agent, text)
}

fn half_open(case: &str, install: &[&str], rostered: bool) {
    let (s, agent, text) = with_a_block(case, install);
    std::fs::write(&agent, text.replace(END, "")).expect("the half-open block");
    git(&s, &["commit", "-qam", "lose the end marker"]);
    refuses_untouched(&s, &RUNS, 3, "end marker missing");
    std::fs::write(&agent, &text).expect("the block closed again");
    git(&s, &["commit", "-qam", "restore the end marker"]);
    let (code, _, err) = verb(&s, &s.bin, &["--uninstall"]);
    assert_eq!(code, Some(0), "uninstall failed over the restored marker: {}", err);
    assert_eq!(std::fs::read_to_string(&agent).expect("the kept agent file"), "# Ours\n");
    assert!(!s.repo.join("a-kit").exists() && !s.repo.join("doctrine-kit").exists(), "a kit outlived the uninstall");
    assert_eq!(s.repo.join("checkwright.lock").exists(), rostered, "the residual manifest records the kept agent file alone");
}

// spec: installer/SPEC.md §uninstall — a half-open block in a rostered agent file refuses before the
// first deletion, and the restored marker lets the removal through
#[test]
fn a_half_open_block_refuses_before_any_removal() {
    half_open("half-open", &["--init"], true);
}

// spec: installer/SPEC.md §uninstall — the same where the profile name, not a row, says init wrote it
#[test]
fn a_half_open_block_of_a_doctrine_reference_refuses_before_any_removal() {
    half_open("half-open-reference", &["--init", "--doctrine-reference"], false);
}

// spec: installer/SPEC.md §uninstall — a directory that denies the removal refuses before the first
// deletion; the super-user is denied by no mode, so the case is any other account's
#[test]
fn a_directory_denying_the_removal_refuses_before_any_removal() {
    let s = scratch("denied");
    let (code, _, err) = verb(&s, &s.bin, &["--init"]);
    assert_eq!(code, Some(0), "the install failed: {}", err);
    let kit = s.repo.join("a-kit");
    by_a_child("chmod 555 \"$1\"", &[kit.as_os_str()]);
    let probe = kit.join("probe");
    if std::fs::write(&probe, "").is_err() {
        refuses_untouched(&s, &RUNS, 3, "does not let this account remove");
    }
    by_a_child("chmod 755 \"$1\"", &[kit.as_os_str()]);
}

// spec: installer/SPEC.md §uninstall — an index another process holds refuses before the first
// deletion; a dry run stages nothing, so it is not asked
#[test]
fn a_held_index_refuses_before_any_removal() {
    let s = scratch("held-index");
    let (code, _, err) = verb(&s, &s.bin, &["--init"]);
    assert_eq!(code, Some(0), "the install failed: {}", err);
    std::fs::write(s.repo.join(".git").join("index.lock"), "").expect("cannot hold the index");
    refuses_untouched(&s, &[&["--uninstall"], &["--uninstall", "--no-commit"]], 3, "git's index is locked");
}

const YOURS: &str = "<!DOCTYPE html>\n<title>Our own page</title>\n";
const KEPT: &str = "1 file(s) init did not write were kept:\n";
const PAGE_GATE: &str = "# graph: couples=* dir=one valve=none tier=precommit\n# projection: knob:GATE_SDK_GRAPH_ARTIFACT\n# install: zero-config\n";

fn row(s: &Scratch, path: &str) -> bool {
    let lock = std::fs::read_to_string(s.repo.join("checkwright.lock")).expect("the manifest");
    lock.contains(&format!("\"{}\"", path))
}

// spec: installer/SPEC.md §init — the graph page at `at`, spelled `named` in the knob, over the
// adopter's own file: kept, reported and row-less through a plan, a run and a re-run, taken by
// `--force`, and regenerated by every run after that
fn the_page_meets_the_rule(case: &str, knob: Option<&str>, page: &Path, named: &str, rostered: bool) {
    let s = scratch(case);
    kit_file(&s, "checks/check-page.gate", PAGE_GATE);
    let page = s.repo.join(page);
    std::fs::create_dir_all(page.parent().expect("a parent")).expect("the page's directory");
    std::fs::write(&page, YOURS).expect("the adopter's page");
    if let Some(value) = knob {
        std::fs::create_dir_all(s.repo.join("scripts")).expect("the gates directory");
        std::fs::write(s.repo.join("scripts").join("gate-sdk-config.knobs"), format!("GATE_SDK_GRAPH_ARTIFACT = {}\n", value))
            .expect("the knob file");
    }
    git(&s, &["add", "."]);
    git(&s, &["commit", "-q", "-m", "ours"]);
    let read = || std::fs::read_to_string(&page).expect("the page");
    let (code, out, err) = verb(&s, &s.bin, &["--init", "--dry-run"]);
    assert_eq!(code, Some(0), "the plan failed: {}", err);
    let plan = format!("would keep 1 file(s) init did not write (--force to overwrite):\n  {}\n", named);
    assert!(out.contains(&plan), "the plan does not keep the page: {}", out);
    for run in ["first", "second"] {
        let (code, out, err) = verb(&s, &s.bin, &["--init"]);
        assert_eq!(code, Some(0), "the {} init failed: {}", run, err);
        assert_eq!(read(), YOURS, "the {} init wrote the adopter's page", run);
        assert!(out.contains(&format!("{}  {}\n", KEPT, named)), "the {} init did not report it: {}", run, out);
        assert!(out.contains("check-graph reads the graph page"), "the report does not say what stays red: {}", out);
        assert!(!row(&s, named), "the {} init recorded a page it kept", run);
    }
    let (code, _, err) = verb(&s, &s.bin, &["--init", "--force"]);
    assert_eq!(code, Some(0), "init --force failed: {}", err);
    let ours = read();
    assert!(ours.contains("GENERATED, DO NOT EDIT"), "--force did not take the page: {}", ours);
    assert_eq!(row(&s, named), rostered, "the taken page's row");
    std::fs::write(&page, format!("{}<!-- an older release's page -->\n", ours)).expect("a stale page");
    git(&s, &["commit", "-qam", "a stale page"]);
    let (code, out, err) = verb(&s, &s.bin, &["--init"]);
    assert_eq!(code, Some(0), "the re-run failed: {}", err);
    assert_eq!(read(), ours, "a re-run did not regenerate init's own page");
    assert!(!out.contains("init did not write were kept"), "init's own page was reported kept: {}", out);
}

#[test]
fn a_page_of_yours_at_the_default_graph_path_is_kept() {
    the_page_meets_the_rule("page-default", None, Path::new("scripts/CHECK-GRAPH.html"), "scripts/CHECK-GRAPH.html", true);
}

#[test]
fn a_page_of_yours_at_a_moved_graph_path_is_kept() {
    the_page_meets_the_rule("page-moved", Some("docs/graph.html"), Path::new("docs/graph.html"), "docs/graph.html", true);
}

// spec: installer/SPEC.md §init — a path outside the repository holds no row, so an emitted page there
// is known by its own marks
#[test]
fn a_page_of_yours_outside_the_repository_is_kept() {
    the_page_meets_the_rule("page-outside", Some("../graph.html"), Path::new("../graph.html"), "../graph.html", false);
}

// spec: gate-sdk/SPEC.md §git-hook — a commit git makes through whatever hooks this clone starts, with
// its status and both streams
fn commit(s: &Scratch) -> (bool, String) {
    commit_with(s, &[])
}

fn commit_with(s: &Scratch, env: &[(&str, &str)]) -> (bool, String) {
    let mut c = common::scrubbed("git");
    c.arg("-C").arg(&s.repo).args(["commit", "-q", "--allow-empty", "-m", "docs: a note"]);
    c.envs(env.iter().copied());
    let out = c.env("HOME", s.dir.join("home")).stdin(Stdio::null()).output().expect("git did not spawn");
    (out.status.success(), format!("{}{}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr)))
}

fn installed(case: &str) -> Scratch {
    let s = scratch(case);
    let (code, _, err) = verb(&s, &s.bin, &["--init"]);
    assert_eq!(code, Some(0), "the install failed: {}", err);
    s
}

// spec: installer/SPEC.md §doctor — the hooks finding moves no exit status, so the last lines carry it
fn doctor(s: &Scratch) -> String {
    let (code, out, err) = verb(s, &s.bin, &["--doctor"]);
    assert_eq!(code, Some(0), "doctor did not exit 0: {}{}", out, err);
    out
}

fn key(s: &Scratch) -> String {
    git(s, &["config", "--get", "core.hooksPath"]).trim_end().to_string()
}

fn placed(repo: &Path) -> String {
    repo.join(".git").join("gate-hooks").display().to_string()
}

const SPOKE: &str = "the hook speaks";
const CLEAN: &str = "\nDOCTOR: clean\n";

// spec: gate-sdk/SPEC.md §install-hooks — a clone whose key names a gate-hooks directory not its own:
// doctor names the path and the command, and that command, run bare, starts this clone's hooks with
// the earlier one chained from this clone
fn repaired_by_a_bare_run(s: &Scratch, was: &Path) {
    let said = doctor(s);
    assert!(said.contains(&placed(was)) && said.contains("--install-hooks") && !said.ends_with(CLEAN), "{}", said);
    assert!(!said.contains("--force"), "a command stronger than the repair needs: {}", said);
    opted_in(s);
    assert_eq!(key(s), placed(&s.repo));
    let record = std::fs::read_to_string(s.repo.join(".git").join("gate-hooks").join("chain")).expect("the chain record");
    assert!(record.contains(&format!("dir={}\n", s.repo.join(".git").join("hooks").display())), "{}", record);
    assert!(record.contains("restore=\n"), "the restore value is not the one before the first opt-in: {}", record);
    let (landed, said) = commit(s);
    assert!(landed && said.contains(SPOKE), "the earlier hook did not run: {}", said);
    assert!(doctor(s).ends_with(CLEAN), "{}", doctor(s));
}

#[test]
fn a_moved_clone_is_named_and_repaired() {
    let mut s = installed("hooks-moved");
    hook(&s, &format!("echo '{}'", SPOKE));
    opted_in(&s);
    assert!(doctor(&s).ends_with(CLEAN), "{}", doctor(&s));
    let was = s.repo.clone();
    s.repo = was.with_file_name("moved");
    std::fs::rename(&was, &s.repo).expect("the clone moved");
    repaired_by_a_bare_run(&s, &was);
}

#[test]
fn a_copied_clone_is_named_and_repaired_with_the_first_left_alone() {
    let mut s = installed("hooks-copied");
    hook(&s, &format!("echo '{}'", SPOKE));
    opted_in(&s);
    let was = s.repo.clone();
    s.repo = was.with_file_name("copy");
    by_a_child("cp -R \"$1\" \"$2\"", &[was.as_os_str(), s.repo.as_os_str()]);
    repaired_by_a_bare_run(&s, &was);
    s.repo = was;
    assert_eq!(key(&s), placed(&s.repo));
}

// spec: gate-sdk/SPEC.md §install-hooks — another tool's directory beside the clone's own hooks, its
// pre-commit holding `body`
fn managed(s: &Scratch, body: &str) -> PathBuf {
    let dir = s.repo.join(".git").join("managed");
    std::fs::create_dir_all(&dir).expect("the other tool's directory");
    let text = format!("#!/bin/sh\n{}\n", body);
    by_a_child("printf '%s' \"$1\" > \"$2\" && chmod 755 \"$2\"", &[OsStr::new(&text), dir.join("pre-commit").as_os_str()]);
    dir
}

// spec: installer/SPEC.md §doctor — the key another tool took after the opt-in is named with a command
// that repairs it
#[test]
fn a_key_another_tool_took_is_named_and_repaired() {
    let s = installed("hooks-taken");
    opted_in(&s);
    let dir = managed(&s, &format!("echo '{}'", SPOKE)).display().to_string();
    git(&s, &["config", "core.hooksPath", &dir]);
    let said = doctor(&s);
    assert!(said.contains(&dir) && said.contains("--install-hooks --force") && !said.ends_with(CLEAN), "{}", said);
    let placed_bin = s.repo.join("scripts").join(s.bin.file_name().expect("a binary name"));
    let (code, _, err) = verb(&s, &placed_bin, &["--install-hooks", "--force"]);
    assert_eq!(code, Some(0), "the named command failed: {}", err);
    let (landed, said) = commit(&s);
    assert!(landed && said.contains(SPOKE), "the other tool's hook did not run: {}", said);
    assert!(doctor(&s).ends_with(CLEAN), "{}", doctor(&s));
}

// spec: installer/SPEC.md §doctor — no finding where the hooks were never placed, where the key is
// unset, and where the other directory starts ours through a path it reads from a file beside its hooks
#[test]
fn a_clone_that_chose_its_hooks_is_no_finding() {
    let s = installed("hooks-chosen");
    let chained = "next=\"$(cat \"$(dirname \"$0\")/hooks-dir\")\"\n[ -x \"$next/${0##*/}\" ] || exit 0\nexec \"$next/${0##*/}\" \"$@\"";
    let dir = managed(&s, chained);
    by_a_child("cp -p \"$1/pre-commit\" \"$1/commit-msg\"", &[dir.as_os_str()]);
    git(&s, &["config", "core.hooksPath", &dir.display().to_string()]);
    assert!(doctor(&s).ends_with(CLEAN), "never placed: {}", doctor(&s));
    git(&s, &["config", "--unset", "core.hooksPath"]);
    opted_in(&s);
    std::fs::write(dir.join("hooks-dir"), format!("{}\n", placed(&s.repo))).expect("the file it reads");
    git(&s, &["config", "core.hooksPath", &dir.display().to_string()]);
    assert!(doctor(&s).ends_with(CLEAN), "the other directory starts ours: {}", doctor(&s));
    git(&s, &["config", "--unset", "core.hooksPath"]);
    assert!(doctor(&s).ends_with(CLEAN), "the key unset: {}", doctor(&s));
}

// spec: installer/SPEC.md §uninstall — the hooks stay while `holder` names another install, the dry run
// saying so first; the removal still commits through them, and so does the commit after it
fn kept_for(s: &Scratch, holder: &str) {
    let hooks = s.repo.join(".git").join("gate-hooks");
    let (code, out, err) = verb(s, &s.bin, &["--uninstall", "--dry-run"]);
    assert_eq!(code, Some(0), "the plan failed: {}", err);
    assert!(out.contains("would keep the placed git hooks") && out.contains(holder), "{}", out);
    let (code, out, err) = verb(s, &s.bin, &["--uninstall"]);
    assert_eq!(code, Some(0), "uninstall failed: {}{}", out, err);
    assert!(hooks.join("pre-commit").is_file(), "the hooks another install uses were removed: {}", out);
    assert!(out.contains("kept the placed git hooks") && out.contains(holder), "{}", out);
    assert!(out.contains("git config --unset core.hooksPath") && out.contains(&hooks.display().to_string()), "{}", out);
    assert!(!out.contains(LEFT), "the kept directory was reported removed: {}", out);
    assert_eq!(key(s), placed(&s.repo));
    let (landed, said) = commit(s);
    assert!(landed && said.contains("no gate ran"), "a commit after the uninstall: {}", said);
}

#[test]
fn an_uninstall_keeps_the_hooks_another_branch_uses() {
    let s = installed("hooks-branch");
    opted_in(&s);
    git(&s, &["branch", "still-installed"]);
    kept_for(&s, "still-installed");
    git(&s, &["checkout", "-q", "still-installed"]);
    let (code, out, err) = verb(&s, &s.bin, &["--uninstall"]);
    assert_eq!(code, Some(0), "the last uninstall failed: {}{}", out, err);
    assert!(!s.repo.join(".git").join("gate-hooks").exists(), "the last uninstall kept the hooks: {}", out);
}

// spec: installer/SPEC.md §uninstall — a registry of yours stays, and the kept hooks still let this
// worktree commit, its binary gone
#[test]
fn an_uninstall_keeps_the_hooks_another_worktree_uses() {
    let s = installed("hooks-worktree");
    opted_in(&s);
    let other = s.repo.with_file_name("other");
    git(&s, &["worktree", "add", "-q", "--detach", &other.display().to_string()]);
    std::fs::write(s.repo.join("scripts").join("gates.list"), "# ours now\n").expect("an edited registry");
    git(&s, &["commit", "-qam", "our registry", "--no-verify"]);
    kept_for(&s, &other.display().to_string());
    assert!(s.repo.join("scripts").join("gates.list").is_file(), "the edited registry was removed");
}

// spec: gate-sdk/SPEC.md §git-hook — git runs a hook with no shebang line through `sh`, so a chained
// one runs as it ran before the opt-in
#[test]
fn a_chained_hook_with_no_shebang_line_runs() {
    let s = installed("hooks-no-shebang");
    let file = s.repo.join(".git").join("hooks").join("pre-commit");
    hook(&s, "");
    let body = format!("echo '{}' \"$#\"\nexit \"$(cat .git/verdict)\"\n", SPOKE);
    by_a_child("printf '%s' \"$1\" > \"$2\"", &[OsStr::new(&body), file.as_os_str()]);
    opted_in(&s);
    for (verdict, lands) in [("0", true), ("7", false)] {
        std::fs::write(s.repo.join(".git").join("verdict"), verdict).expect("the verdict the hook reads");
        let (landed, said) = commit(&s);
        assert!(said.contains(&format!("{} 0", SPOKE)), "the earlier hook did not run: {}", said);
        assert_eq!(landed, lands, "{}", said);
        assert_eq!(said.contains("exited 7"), !lands, "{}", said);
    }
}

fn kit_file(s: &Scratch, rel: &str, body: &str) {
    let at = s.dir.join("pkg").join("payload").join("a-kit").join(rel);
    std::fs::create_dir_all(at.parent().expect("a parent")).expect("a kit directory");
    std::fs::write(at, body).expect("a kit file");
}

fn ignoring(s: &Scratch, rules: &str) {
    std::fs::write(s.repo.join(".gitignore"), rules).expect("the ignore rules");
    git(s, &["add", ".gitignore"]);
    git(s, &["commit", "-q", "-m", "ignore rules"]);
}

// spec: installer/SPEC.md §init — one commit holding every recorded path, whatever the ignore rules
// say, each path they cover named on the run that first tracks it
fn lands_whole(s: &Scratch, args: &[&str], named: &str) {
    let count = || git(s, &["rev-list", "--count", "HEAD"]).trim().parse::<u32>().expect("a count");
    let before = count();
    let (code, out, err) = verb(s, &s.bin, args);
    assert_eq!(code, Some(0), "{:?} failed: {}{}", args, out, err);
    assert_eq!(count(), before + 1, "{:?} did not land one commit: {}", args, out);
    assert_eq!(out.matches("this repository ignores").count(), 1, "{}", out);
    assert!(out.contains(&format!("\n  {}\n", named)), "{}", out);
    let lock = std::fs::read_to_string(s.repo.join("checkwright.lock")).expect("the manifest");
    let lock: serde_json::Value = serde_json::from_str(&lock).expect("a manifest that parses");
    let tracked = git(s, &["ls-tree", "-r", "--name-only", "HEAD"]);
    let rows = lock["files"].as_object().expect("the recorded files").keys().map(String::as_str);
    let missing: Vec<&str> = rows.chain(["checkwright.lock"]).filter(|p| !tracked.lines().any(|t| t == *p)).collect();
    assert!(missing.is_empty(), "{:?} left {:?} out of its commit", args, missing);
}

#[test]
fn an_install_and_an_update_commit_what_the_ignore_rules_cover() {
    let s = scratch("ignored");
    kit_file(&s, "bin/tool.sh", "one\n");
    ignoring(&s, "bin/\n*.lock\n");
    lands_whole(&s, &["--init"], "a-kit/bin/tool.sh");
    std::fs::write(s.dir.join("pkg").join("package.json"), "{\"name\":\"scratch\",\"version\":\"1.2.4\"}\n").expect("package.json");
    kit_file(&s, "bin/tool.sh", "two\n");
    kit_file(&s, "bin/more.sh", "new\n");
    lands_whole(&s, &["--update"], "a-kit/bin/more.sh");
    let (code, out, err) = verb(&s, &s.bin, &["--uninstall"]);
    assert_eq!(code, Some(0), "uninstall failed: {}{}", out, err);
    assert_eq!(git(&s, &["ls-files"]), ".gitignore\n");
}

#[test]
fn a_doctrine_install_stages_what_the_ignore_rules_cover() {
    for (mode, kit) in [("--doctrine-only", true), ("--doctrine-reference", false)] {
        let (s, _, _) = with_a_block(&format!("ignored{}", mode), &["--init", mode]);
        ignoring(&s, "doctrine-kit/\n*.lock\n");
        let (code, out, err) = verb(&s, &s.bin, &["--uninstall"]);
        assert_eq!(code, Some(0), "uninstall failed: {}{}", out, err);
        git(&s, &["commit", "-qam", "the agent file"]);
        let (code, out, err) = verb(&s, &s.bin, &["--init", mode]);
        assert_eq!(code, Some(0), "{} failed: {}{}", mode, out, err);
        let staged = staged(&s);
        assert!(staged.iter().any(|p| p == "checkwright.lock"), "{}: {:?}", mode, staged);
        assert_eq!(staged.iter().any(|p| p == "doctrine-kit/DOCTRINE.md"), kit, "{}: {:?}", mode, staged);
    }
}

// spec: installer/SPEC.md §init — an ignored agent file of the project's own takes the block and is
// never staged, on the install, on an update, and in a clone that lacks the file
#[test]
fn an_ignored_agent_file_of_yours_stays_out_of_the_index() {
    const SAID: &str = "note: CLAUDE.md is ignored by your project";
    for mode in ["starter", "--doctrine-only", "--doctrine-reference"] {
        let (mut s, agent, _) = with_a_block(&format!("private{}", mode), &["--init", "--doctrine-only"]);
        let (code, _, err) = verb(&s, &s.bin, &["--uninstall"]);
        assert_eq!(code, Some(0), "uninstall failed: {}", err);
        git(&s, &["rm", "-q", "--cached", "--ignore-unmatch", "CLAUDE.md", "checkwright.lock"]);
        let _ = std::fs::remove_file(s.repo.join("checkwright.lock"));
        ignoring(&s, "CLAUDE.md\n");
        std::fs::write(&agent, "# Private\n\nmine alone\n").expect("the private file");
        let args: &[&str] = if mode == "starter" { &["--init"] } else { &["--init", mode] };
        let unstaged = |s: &Scratch, out: &str| {
            assert_eq!(out.matches(SAID).count(), 1, "{}: {}", mode, out);
            assert_eq!(git(s, &["ls-files", "CLAUDE.md"]), "", "{}: the file was staged", mode);
            assert_eq!(git(s, &["log", "--format=%h", "--all", "-S", "mine alone"]), "", "{}: the file was committed", mode);
            assert!(!row(s, "CLAUDE.md"), "{}: the manifest holds a row", mode);
        };
        let (code, out, err) = verb(&s, &s.bin, args);
        assert_eq!(code, Some(0), "{}: {}{}", mode, out, err);
        unstaged(&s, &out);
        let text = std::fs::read_to_string(&agent).expect("the private file");
        assert!(text.starts_with("# Private\n\nmine alone\n") && text.ends_with(END), "{}: {}", mode, text);

        git(&s, &["add", "."]);
        git(&s, &["commit", "-q", "--allow-empty", "-m", "the install"]);
        let fresh = s.dir.join("fresh");
        by_a_child("git clone -q \"$1\" \"$2\"", &[s.repo.as_os_str(), fresh.as_os_str()]);
        let manifest = s.dir.join("pkg").join("package.json");
        let newer = std::fs::read_to_string(&manifest).expect("package.json").replace("1.2.3", "1.2.4");
        std::fs::write(&manifest, newer).expect("package.json");
        let first = std::mem::replace(&mut s.repo, fresh);
        git(&s, &["config", "user.name", "Scratch"]);
        git(&s, &["config", "user.email", "scratch@example.com"]);
        assert!(doctor(&s).ends_with(CLEAN), "{}", mode);
        for _ in 0..2 {
            let (code, out, err) = verb(&s, &s.bin, &["--update"]);
            assert_eq!(code, Some(0), "{}: {}{}", mode, out, err);
            unstaged(&s, &out);
            s.repo = first.clone();
        }
        git(&s, &["commit", "-q", "--allow-empty", "-m", "the update"]);
        let (code, out, err) = verb(&s, &s.bin, &["--uninstall"]);
        assert_eq!(code, Some(0), "{}: {}{}", mode, out, err);
        assert_eq!(git(&s, &["ls-files", "CLAUDE.md"]), "", "{}: the uninstall staged the file", mode);
        assert_eq!(std::fs::read_to_string(&agent).expect("the private file"), "# Private\n\nmine alone\n", "{}", mode);
    }
}

// spec: installer/SPEC.md §init — no history holds an untracked file, so one at a vendored path with
// bytes of its own refuses before the first write, and only `--force` takes the path
#[test]
fn an_untracked_file_at_a_vendored_path_is_never_overwritten() {
    let s = scratch("untracked");
    ignoring(&s, "a-kit/\n");
    let yours = s.repo.join("a-kit").join("x.txt");
    std::fs::create_dir_all(s.repo.join("a-kit")).expect("the directory");
    std::fs::write(&yours, "mine\n").expect("your file");
    git(&s, &["status"]);
    let before = whole_tree(&s);
    for args in [&["--init", "--dry-run"][..], &["--init"], &["--init", "--personal"], &["--init", "--no-commit"]] {
        let (code, out, err) = verb(&s, &s.bin, args);
        assert_eq!(code, Some(2), "{:?}: {}{}", args, out, err);
        assert!(err.contains("\n  a-kit/x.txt\n") && err.contains("nothing was written") && err.contains("--force"), "{}", err);
        assert!(whole_tree(&s) == before, "the refused {:?} changed the clone", args);
    }
    let (code, _, err) = verb(&s, &s.bin, &["--init", "--force"]);
    assert_eq!(code, Some(0), "the forced install failed: {}", err);
    assert_eq!(std::fs::read_to_string(&yours).expect("the kit's file"), "x\n");
}

// spec: installer/SPEC.md §update — a path a release adds meets the same refusal
#[test]
fn an_untracked_file_at_a_path_an_update_adds_is_never_overwritten() {
    let s = installed("untracked-update");
    ignoring(&s, "more.txt\n");
    std::fs::write(s.dir.join("pkg").join("package.json"), "{\"name\":\"scratch\",\"version\":\"1.2.4\"}\n").expect("package.json");
    kit_file(&s, "more.txt", "new\n");
    std::fs::write(s.repo.join("a-kit").join("more.txt"), "mine\n").expect("your file");
    git(&s, &["status"]);
    let before = whole_tree(&s);
    let (code, out, err) = verb(&s, &s.bin, &["--update"]);
    assert_eq!(code, Some(2), "{}{}", out, err);
    assert!(err.contains("\n  a-kit/more.txt\n"), "{}", err);
    assert!(whole_tree(&s) == before, "the refused update changed the clone");
}

#[test]
fn a_file_an_ended_run_left_behind_is_no_conflict() {
    let s = scratch("half-way");
    ignoring(&s, "a-kit/\n");
    std::fs::create_dir_all(s.repo.join("a-kit")).expect("the directory");
    std::fs::write(s.repo.join("a-kit").join("x.txt"), "x\n").expect("the kit's file");
    lands_whole(&s, &["--init"], "a-kit/x.txt");
}

// spec: installer/SPEC.md §init — a file of yours that git ignores and does not track takes init's
// lines and is never staged, on the install, a re-run, an update and the uninstall
#[test]
fn an_ignored_seam_of_yours_stays_out_of_the_index() {
    const YOURS: &str = "# mine alone\n";
    let s = scratch("private-seam");
    ignoring(&s, &format!("{}\n", SEAM));
    std::fs::create_dir_all(s.repo.join("scripts")).expect("the gates directory");
    std::fs::write(s.repo.join(SEAM), YOURS).expect("your knob file");
    let unstaged = |out: &str, said: usize| {
        assert_eq!(out.matches(&format!("note: {} is ignored by your project", SEAM)).count(), said, "{}", out);
        assert_eq!(git(&s, &["ls-files", SEAM]), "", "the file was staged");
        assert_eq!(git(&s, &["log", "--format=%h", "--all", "-S", "mine alone"]), "", "the file was committed");
        assert!(std::fs::read_to_string(s.repo.join(SEAM)).expect("your file").starts_with(YOURS));
    };
    for run in ["--init", "--init", "--update"] {
        if run == "--update" {
            std::fs::write(s.dir.join("pkg").join("package.json"), "{\"name\":\"scratch\",\"version\":\"1.2.4\"}\n").expect("package.json");
        }
        let (code, out, err) = verb(&s, &s.bin, &[run]);
        assert_eq!(code, Some(0), "{}: {}{}", run, out, err);
        unstaged(&out, 1);
        assert!(std::fs::read_to_string(s.repo.join(SEAM)).expect("your file").contains("GATE_SDK_NATIVE_BIN = scripts/"), "{}", run);
    }
    assert!(doctor(&s).contains("(verified in place)"), "{}", doctor(&s));
    let (code, out, err) = verb(&s, &s.bin, &["--uninstall"]);
    assert_eq!(code, Some(0), "{}{}", out, err);
    unstaged(&out, 0);
}

// spec: installer/SPEC.md §init — a seam holding only init's own lines is init's, ignored or not
#[test]
fn an_ignored_seam_of_ours_alone_is_staged() {
    let s = scratch("our-seam");
    ignoring(&s, "*.knobs\n");
    let (code, out, err) = verb(&s, &s.bin, &["--init", "--no-commit"]);
    assert_eq!(code, Some(0), "{}{}", out, err);
    git(&s, &["rm", "-q", "--cached", "scripts/gate-sdk-config.knobs"]);
    let (code, out, err) = verb(&s, &s.bin, &["--init", "--no-commit"]);
    assert_eq!(code, Some(0), "{}{}", out, err);
    assert!(staged(&s).iter().any(|p| p == "scripts/gate-sdk-config.knobs"), "{:?}", staged(&s));
}

const SEAM: &str = "scripts/gate-sdk-config.knobs";

// spec: installer/SPEC.md §The manifest — a package naming its repository and its SPEC base, so the
// run declares every knob the installer can set
fn published(s: &Scratch, version: &str) {
    let text = format!(
        "{{\"name\":\"scratch\",\"version\":\"{}\",\"repository\":{{\"url\":\"git+https://github.com/o/r.git\"}},\"checkwright\":{{\"spec_base_url\":\"https://specs.example/v\"}}}}\n",
        version
    );
    std::fs::write(s.dir.join("pkg").join("package.json"), text).expect("package.json");
}

fn seam_holding(case: &str, rules: &str, text: &str) -> Scratch {
    let s = scratch(case);
    if !rules.is_empty() {
        ignoring(&s, rules);
    }
    std::fs::create_dir_all(s.repo.join("scripts")).expect("the gates directory");
    std::fs::write(s.repo.join(SEAM), text).expect("your knob file");
    s
}

fn seam(s: &Scratch) -> String {
    std::fs::read_to_string(s.repo.join(SEAM)).expect("the knob file")
}

fn ran(s: &Scratch, args: &[&str]) -> String {
    let (code, out, err) = verb(s, &s.bin, args);
    assert_eq!(code, Some(0), "{:?}: {}{}", args, out, err);
    out
}

// spec: installer/SPEC.md §init — the private file is named once by the run, and neither its path nor
// its value reaches the index, a commit or the manifest
fn stays_private(s: &Scratch, args: &[&str], value: &str) {
    let out = ran(s, args);
    assert_eq!(out.matches(&format!("note: {} is ignored by your project", SEAM)).count(), 1, "{:?}: {}", args, out);
    assert_eq!(git(s, &["ls-files", SEAM]), "", "{:?} staged the file", args);
    assert_eq!(git(s, &["log", "--format=%h", "--all", "--", SEAM]), "", "{:?} committed the file", args);
    assert_eq!(git(s, &["log", "--format=%h", "--all", "-S", value]), "", "{:?} committed the value", args);
    assert_eq!(git(s, &["grep", "--cached", "-l", "-F", value]), "", "{:?} staged the value", args);
    let lock = std::fs::read_to_string(s.repo.join("checkwright.lock")).expect("the manifest");
    assert!(!lock.contains(value), "{:?} recorded the value: {}", args, lock);
}

// spec: installer/SPEC.md §init — one knob the installer can set, alone in the ignored file, whether
// this run sets that knob or leaves the line as it stands
fn a_private_knob_alone(case: &str, line: &str, value: &str) {
    for declares in [false, true] {
        let s = seam_holding(&format!("private-{}-{}", case, declares), &format!("{}\n", SEAM), &format!("{}\n", line));
        std::fs::create_dir_all(s.repo.join("private-kit")).expect("your own kit");
        if declares {
            published(&s, "1.2.3");
        }
        for args in [&["--init"][..], &["--init"], &["--init", "--force"], &["--update"], &["--update", "--force"]] {
            if args[0] == "--update" {
                match declares {
                    true => published(&s, "1.2.4"),
                    false => std::fs::write(s.dir.join("pkg").join("package.json"), "{\"name\":\"scratch\",\"version\":\"1.2.4\"}\n").expect("package.json"),
                }
            }
            stays_private(&s, args, value);
        }
    }
}

#[test]
fn a_private_update_upstream_stays_out_of_every_commit() {
    a_private_knob_alone("upstream", "GATE_SDK_UPDATE_UPSTREAM = hidden-owner/hidden-repo", "hidden-owner");
}

#[test]
fn a_private_spec_base_stays_out_of_every_commit() {
    a_private_knob_alone("spec-base", "GATE_SDK_SPEC_BASE_URL = https://hidden.example/specs", "hidden.example");
}

#[test]
fn a_private_kit_set_stays_out_of_every_commit() {
    a_private_knob_alone("kit-dirs", "GATE_SDK_KIT_DIRS = private-kit", "private-kit");
}

// spec: installer/SPEC.md §init — a run that stopped before its commit, or before its manifest, reads
// the same file again beside init's own lines
#[test]
fn a_private_knob_stays_out_of_a_run_taken_up_again() {
    const LINE: &str = "GATE_SDK_UPDATE_UPSTREAM = hidden-owner/hidden-repo\n";
    let s = seam_holding("private-resumed", &format!("{}\n", SEAM), LINE);
    stays_private(&s, &["--init", "--no-commit"], "hidden-owner");
    stays_private(&s, &["--init", "--no-commit"], "hidden-owner");
    git(&s, &["reset", "-q"]);
    std::fs::remove_file(s.repo.join("checkwright.lock")).expect("the manifest");
    stays_private(&s, &["--init", "--no-commit"], "hidden-owner");
    assert!(seam(&s).starts_with(LINE), "{}", seam(&s));
}

// spec: installer/SPEC.md §init — the committed manifest names a file git does not track, so a clone
// that lacks the file writes its own and leaves it out of the index too
#[test]
fn a_clone_of_an_install_with_a_private_knob_file_leaves_it_out() {
    let mut s = seam_holding("private-clone", &format!("{}\n", SEAM), "GATE_SDK_UPDATE_UPSTREAM = hidden-owner/hidden-repo\n");
    stays_private(&s, &["--init"], "hidden-owner");
    let fresh = s.dir.join("fresh");
    by_a_child("git clone -q \"$1\" \"$2\"", &[s.repo.as_os_str(), fresh.as_os_str()]);
    s.repo = fresh;
    git(&s, &["config", "user.name", "Scratch"]);
    git(&s, &["config", "user.email", "scratch@example.com"]);
    stays_private(&s, &["--init"], "hidden-owner");
    assert!(seam(&s).contains("GATE_SDK_NATIVE_BIN = scripts/"), "{}", seam(&s));
}

// spec: installer/SPEC.md §init — an install that stopped before its manifest, and a personal one made
// a committed one, hold init's own lines alone, so their seam is still staged
#[test]
fn an_ignored_seam_of_an_unfinished_or_personal_install_is_staged() {
    let s = scratch("our-seam-half-way");
    published(&s, "1.2.3");
    ignoring(&s, "*.knobs\n");
    ran(&s, &["--init", "--no-commit"]);
    git(&s, &["reset", "-q"]);
    std::fs::remove_file(s.repo.join("checkwright.lock")).expect("the manifest");
    ran(&s, &["--init", "--no-commit"]);
    assert!(staged(&s).iter().any(|p| p == SEAM), "half-way: {:?}", staged(&s));

    let s = scratch("our-seam-personal");
    published(&s, "1.2.3");
    ignoring(&s, "*.knobs\n");
    ran(&s, &["--init", "--personal"]);
    std::fs::write(s.repo.join(".git").join("info").join("exclude"), "").expect("the exclude file");
    ran(&s, &["--init", "--no-commit"]);
    assert!(staged(&s).iter().any(|p| p == SEAM), "personal: {:?}", staged(&s));
}

// spec: installer/SPEC.md §Placement — the note names the file, each knob it sets and each line of
// yours that line replaces, on a first install and where `--force` takes the seam back
#[test]
fn a_replaced_knob_value_is_named_with_the_line_it_held() {
    const YOURS: &str = "GATE_SDK_UPDATE_UPSTREAM = mine/fork";
    let s = seam_holding("replaced", "", &format!("{}\n", YOURS));
    published(&s, "1.2.3");
    git(&s, &["add", "."]);
    git(&s, &["commit", "-q", "-m", "ours"]);
    let says = |out: &str| {
        let note = out.split_once(&format!("\n{} ", SEAM)).expect("the note").1.split("\n\n").next().expect("a paragraph").to_string();
        assert!(note.contains("  set:  GATE_SDK_UPDATE_UPSTREAM = https://github.com/o/r.git"), "{}", out);
        assert!(note.contains(&format!("  replaced: {}", YOURS)), "{}", out);
    };
    says(&ran(&s, &["--init"]));
    assert!(!ran(&s, &["--init"]).contains("replaced:"), "a run that replaced nothing said it did");
    std::fs::write(s.repo.join(SEAM), seam(&s).replace("GATE_SDK_UPDATE_UPSTREAM = https://github.com/o/r.git", YOURS)).expect("your edit");
    git(&s, &["commit", "-qam", "ours again"]);
    assert!(!ran(&s, &["--init"]).contains("replaced:"), "a kept file was reported replaced");
    assert!(seam(&s).contains(YOURS), "{}", seam(&s));
    says(&ran(&s, &["--init", "--force"]));
}

// spec: gate-sdk/SPEC.md §The knob file — the reader drops a leading byte-order mark, so the line
// after it is the knob init sets, and the file keeps the mark and its line ends
#[test]
fn a_marked_crlf_knob_file_takes_our_knobs_once() {
    let s = seam_holding("marked", "", "\u{feff}GATE_SDK_UPDATE_UPSTREAM = mine/fork\r\n# ours\r\n");
    published(&s, "1.2.3");
    git(&s, &["add", "."]);
    git(&s, &["commit", "-q", "-m", "ours"]);
    let out = ran(&s, &["--init"]);
    let text = seam(&s);
    assert!(text.starts_with("\u{feff}# ours\r\n"), "{:?}", text);
    assert_eq!(text.matches("GATE_SDK_UPDATE_UPSTREAM").count(), 1, "{:?}", text);
    assert_eq!(text.matches('\n').count(), text.matches("\r\n").count(), "{:?}", text);
    assert!(out.contains("  replaced: GATE_SDK_UPDATE_UPSTREAM = mine/fork"), "{}", out);
}

// spec: installer/SPEC.md §init — the tool floor is read over the payload, so a knob file an uninstall
// kept, naming kit directories now gone, refuses nothing
#[test]
fn an_init_after_an_uninstall_that_kept_the_knob_file_lands() {
    let s = scratch("kept-seam");
    let pkg = s.dir.join("pkg");
    std::fs::create_dir_all(pkg.join("payload").join("canon-kit")).expect("a second kit");
    std::fs::write(pkg.join("payload").join("canon-kit").join("c.txt"), "c\n").expect("its file");
    std::fs::write(pkg.join("profiles.list"), "starter\ta-kit\nstarter\tcanon-kit\n").expect("profiles.list");
    ran(&s, &["--init"]);
    std::fs::write(s.repo.join(SEAM), format!("{}# mine\n", seam(&s))).expect("your line");
    git(&s, &["commit", "-qam", "a line of ours"]);
    let out = ran(&s, &["--uninstall"]);
    assert!(s.repo.join(SEAM).is_file() && !s.repo.join("a-kit").exists(), "{}", out);
    ran(&s, &["--init"]);
    assert!(s.repo.join("a-kit").join("x.txt").is_file() && seam(&s).contains("# mine\n"), "{}", seam(&s));
}

// spec: installer/SPEC.md §Payload recipes — a registry of yours keeps the dropped gate, so the report
// names the line that still starts it
#[test]
fn a_gate_dropped_from_a_registry_of_yours_is_named_with_its_line() {
    let s = scratch("kept-drop");
    kit_file(&s, "checks/check-fresh.gate", "# graph: couples=* dir=one valve=none tier=precommit\n# gate: check-fresh\n");
    std::fs::create_dir_all(s.repo.join("scripts")).expect("the gates directory");
    std::fs::write(s.repo.join("scripts").join("gates.list"), "# ours\ncheck-gate-substrate-parity\ncheck-fresh\n").expect("your registry");
    git(&s, &["add", "."]);
    git(&s, &["commit", "-q", "-m", "ours"]);
    let out = ran(&s, &["--init", "--without-gate", "check-fresh"]);
    assert!(out.contains("  drop: check-fresh — it still runs until you delete its line, scripts/gates.list:3\n"), "{}", out);
}

// spec: installer/SPEC.md §init — the recorded hash of a page this run regenerated to the bytes the
// tree held is no change: nothing is written and no commit is made
#[test]
fn a_regenerated_page_alone_makes_no_commit() {
    let s = scratch("page-rehash");
    kit_file(&s, "checks/check-page.gate", PAGE_GATE);
    ran(&s, &["--init"]);
    let gate = "#!/bin/sh\n# graph: couples=* dir=one valve=none tier=precommit\nexit 0\n";
    std::fs::write(s.repo.join("scripts").join("check-ours.sh"), gate).expect("your gate");
    let list = s.repo.join("scripts").join("gates.list");
    let text = std::fs::read_to_string(&list).expect("the registry");
    std::fs::write(&list, format!("{}check-ours\n", text)).expect("your registry");
    let bin = s.repo.join("scripts").join(s.bin.file_name().expect("a binary name"));
    let (code, page, err) = verb(&s, &bin, &["--emit", "graph"]);
    assert_eq!(code, Some(0), "{}", err);
    let at = s.repo.join("scripts").join("CHECK-GRAPH.html");
    assert_ne!(std::fs::read_to_string(&at).expect("the page"), page, "the page did not move");
    std::fs::write(&at, page).expect("the regenerated page");
    git(&s, &["add", "."]);
    git(&s, &["commit", "-qm", "ours"]);
    let (head, before) = (git(&s, &["rev-parse", "HEAD"]), std::fs::read(s.repo.join("checkwright.lock")).expect("the manifest"));
    let out = ran(&s, &["--init"]);
    assert_eq!(git(&s, &["rev-parse", "HEAD"]), head, "{}", out);
    assert_eq!(git(&s, &["status", "--porcelain"]), "", "{}", out);
    assert!(std::fs::read(s.repo.join("checkwright.lock")).expect("the manifest") == before, "the manifest was rewritten");
}

// spec: installer/SPEC.md §The manifest — merge markers in the manifest are named as what they are, by
// every verb that reads it, and nothing is written
#[test]
fn a_manifest_that_is_not_json_is_called_that_by_every_verb() {
    let s = installed("not-json");
    let lock = s.repo.join("checkwright.lock");
    let text = std::fs::read_to_string(&lock).expect("the manifest");
    std::fs::write(&lock, format!("<<<<<<< ours\n{}=======\n>>>>>>> theirs\n", text)).expect("a conflicted manifest");
    git(&s, &["commit", "-qam", "a bad merge"]);
    let head = git(&s, &["rev-parse", "HEAD"]);
    for (args, want) in [(&["--init"][..], 3), (&["--init", "--doctrine-only"], 3), (&["--update"], 3), (&["--uninstall"], 3), (&["--diff"], 3), (&["--doctor"], 3), (&["--prove"], 2)] {
        let (code, out, err) = verb(&s, &s.bin, args);
        assert_eq!(code, Some(want), "{:?}: {}{}", args, out, err);
        assert!(err.contains("checkwright.lock") && err.contains(" is not JSON"), "{:?}: {}", args, err);
        assert!(err.contains("git") && !err.contains("Upgrade the installer"), "{:?}: {}", args, err);
    }
    assert_eq!(git(&s, &["rev-parse", "HEAD"]), head);
    assert_eq!(git(&s, &["status", "--porcelain"]), "");
    git(&s, &["checkout", "-q", "HEAD~1", "--", "checkwright.lock"]);
    git(&s, &["commit", "-q", "-m", "restored"]);
    ran(&s, &["--init"]);
}

// spec: installer/SPEC.md §init — a directory at a path the run writes refuses before the first write,
// with or without `--force`
#[test]
fn a_directory_at_a_path_init_writes_refuses_before_the_first_write() {
    for (case, at) in [("kit", "a-kit/x.txt"), ("registry", "scripts/gates.list"), ("page", "scripts/CHECK-GRAPH.html"), ("lock", "checkwright.lock"), ("workflow", ".github/workflows/gates.yml")] {
        let s = scratch(&format!("directory-{}", case));
        kit_file(&s, "checks/check-page.gate", PAGE_GATE);
        std::fs::write(s.dir.join("pkg").join("package.json"), PUBLISHED).expect("package.json");
        git(&s, &["remote", "add", "origin", "https://github.com/me/mine.git"]);
        std::fs::create_dir_all(s.repo.join(at)).expect("your directory");
        std::fs::write(s.repo.join(at).join("mine.txt"), "mine\n").expect("your file");
        git(&s, &["add", "."]);
        git(&s, &["commit", "-q", "-m", "ours"]);
        git(&s, &["status"]);
        let before = whole_tree(&s);
        for args in [&["--init", "--dry-run"][..], &["--init"], &["--init", "--force"]] {
            let (code, out, err) = verb(&s, &s.bin, args);
            assert_eq!(code, Some(2), "{} {:?}: {}{}", case, args, out, err);
            assert!(err.contains(&format!("\n  {}\n", at)) && err.contains("nothing was written"), "{}", err);
            assert!(whole_tree(&s) == before, "{}: the refused {:?} changed the clone", case, args);
        }
    }
}

// spec: installer/SPEC.md §Payload recipes — a new member is named, and a registry of yours is left as it was
#[test]
fn a_new_check_is_named_and_a_registry_of_yours_is_left_as_it_was() {
    const LIST: &str = "scripts/gates.list";
    const MINE: &str = "# mine alone\ncheck-gate-substrate-parity\n# unregistered: check-gate-substrate-parity\n";
    let s = scratch("private-registry");
    kit_file(&s, "checks/check-fresh.gate", "# gate: check-fresh\n");
    ignoring(&s, &format!("{}\n", LIST));
    std::fs::create_dir_all(s.repo.join("scripts")).expect("the gates directory");
    std::fs::write(s.repo.join(LIST), MINE).expect("your registry");
    let (code, out, err) = verb(&s, &s.bin, &["--init"]);
    assert_eq!(code, Some(0), "{}{}", out, err);
    assert_eq!(std::fs::read_to_string(s.repo.join(LIST)).expect("your registry"), MINE);
    assert!(out.contains("new gate(s) scripts/gates.list does not register, measured on this tree:\n"), "{}", out);
    assert!(out.contains("\n  check-fresh — "), "{}", out);
    assert_eq!(git(&s, &["ls-files", LIST]), "", "the registry was staged");
}

// spec: installer/SPEC.md §doctor — the other directory's files mention ours in a form that holds no
// absolute path: doctor reports no finding, and a commit with the gate binary gone is refused
fn reached_by_a_mention(case: &str, hooks_path: &str, files: &[(&str, &str)]) {
    let s = installed(case);
    opted_in(&s);
    for (rel, body) in files {
        let at = s.repo.join(rel);
        std::fs::create_dir_all(at.parent().expect("a parent")).expect("the other tool's directory");
        let bin = Path::new("scripts").join(s.bin.file_name().expect("a name")).display().to_string();
        let text = format!("#!/bin/sh\n{}\n", body.replace("BIN", &bin));
        by_a_child("printf '%s' \"$1\" > \"$2\" && chmod 755 \"$2\"", &[OsStr::new(&text), at.as_os_str()]);
    }
    git(&s, &["config", "core.hooksPath", hooks_path]);
    let said = doctor(&s);
    assert!(said.ends_with(CLEAN) && said.contains("mentions the gate hooks"), "{}", said);
    std::fs::remove_file(s.repo.join("scripts").join(s.bin.file_name().expect("a name"))).expect("the gate binary");
    let (landed, said) = commit(&s);
    assert!(!landed, "the other tool's hook starts no gate: {}", said);
}

#[test]
fn a_husky_hook_that_calls_ours_is_no_finding() {
    let ours = "exec \"$(git rev-parse --git-common-dir)/gate-hooks/pre-commit\"";
    reached_by_a_mention("mention-husky", ".husky/_", &[(".husky/_/pre-commit", ". \"${0%/*}/h\""), (".husky/_/h", "sh -e \".husky/${0##*/}\""), (".husky/pre-commit", ours), (".husky/_/commit-msg", ". \"${0%/*}/h\""), (".husky/commit-msg", TO_MESSAGE)]);
}

#[test]
fn a_hook_that_asks_git_for_our_directory_is_no_finding() {
    let ours = "exec \"$(git rev-parse --git-common-dir)/gate-hooks/pre-commit\"";
    reached_by_a_mention("mention-common-dir", ".managed", &[(".managed/pre-commit", ours), (".managed/commit-msg", TO_MESSAGE)]);
}

#[test]
fn a_hook_that_calls_the_binary_is_no_finding() {
    let calls = [(".managed/pre-commit", "exec BIN --git-hook pre-commit"), (".managed/commit-msg", "exec BIN --git-hook commit-msg \"$1\"")];
    reached_by_a_mention("mention-git-hook", ".managed", &calls);
}

// spec: installer/SPEC.md §doctor — a hook that starts ours out of doctor's sight: the line claims only
// what holds either way, and names calling ours from it ahead of taking the key back
#[test]
fn a_hook_doctor_cannot_read_is_reported_without_a_guess() {
    let s = installed("mention-none");
    opted_in(&s);
    let dir = managed(&s, "exec sh ./start-gates \"$@\"").display().to_string();
    git(&s, &["config", "core.hooksPath", &dir]);
    let said = doctor(&s);
    assert!(said.contains(&format!("git starts the hooks of {}, so no gate runs unless they start ours", dir)), "{}", said);
    let (call, force) = (said.find("--git-hook pre-commit"), said.find("--install-hooks --force"));
    assert!(call.is_some() && call < force, "{}", said);
}

// spec: installer/SPEC.md §doctor — git passes over a hook with no executable bit, so the gates it
// would start are reported, and the command named restores it, the hook a link to the binary or a copy
#[test]
fn a_placed_hook_without_the_executable_bit_is_named_and_repaired() {
    for (case, script) in [("linked", "chmod 644 \"$1\""), ("copied", "cp \"$1\" \"$1.n\" && chmod 644 \"$1.n\" && mv -f \"$1.n\" \"$1\"")] {
        let s = installed(&format!("hooks-inert-{}", case));
        opted_in(&s);
        let hook = s.repo.join(".git").join("gate-hooks").join("pre-commit");
        by_a_child(script, &[hook.as_os_str()]);
        let said = doctor(&s);
        assert!(said.contains("not executable, so git passes over") && !said.ends_with(CLEAN), "{}", said);
        let fix = said.split("help: run ").nth(1).and_then(|h| h.trim_end().strip_suffix('.')).expect("a command");
        assert!(fix.contains("--install-hooks"), "{}", said);
        by_a_child("cd \"$1\" && eval \"$2\"", &[s.repo.as_os_str(), OsStr::new(fix)]);
        assert!(doctor(&s).ends_with(CLEAN), "{}", doctor(&s));
    }
}

// spec: installer/SPEC.md §uninstall — git's colours and another setting of its `grep` hide no branch
#[test]
fn an_uninstall_keeps_the_hooks_under_any_git_setting() {
    for (at, (name, value)) in [("color.ui", "always"), ("color.grep", "always"), ("submodule.recurse", "true")].into_iter().enumerate() {
        let s = installed(&format!("hooks-setting-{}", at));
        opted_in(&s);
        git(&s, &["branch", "still-installed"]);
        git(&s, &["config", name, value]);
        kept_for(&s, "the branch still-installed still holds an install");
    }
}

// spec: installer/SPEC.md §uninstall — a branch git cannot read may hold an install, so the hooks stay
// and the line says which; one it can read beside it is still found
#[test]
fn an_uninstall_keeps_the_hooks_where_a_branch_cannot_be_read() {
    let gone = "1111111111111111111111111111111111111111\n";
    for (case, body) in [("missing", gone), ("garbled", "not a commit\n")] {
        let s = installed(&format!("hooks-unread-{}", case));
        opted_in(&s);
        std::fs::write(s.repo.join(".git").join("refs").join("heads").join("broken"), body).expect("a branch of no commit");
        kept_for(&s, "broken");
        let s = installed(&format!("hooks-unread-beside-{}", case));
        opted_in(&s);
        git(&s, &["branch", "still-installed"]);
        std::fs::write(s.repo.join(".git").join("refs").join("heads").join("broken"), body).expect("a branch of no commit");
        kept_for(&s, "the branch still-installed still holds an install");
    }
}

// spec: gate-sdk/SPEC.md §install-hooks — only an absolute path whose parent is, or is spelled as, a
// clone's git directory is another clone's: any other key is the project's own choice, missing or not
#[test]
fn a_key_that_could_name_no_clone_is_the_projects_own() {
    for (at, named) in ["tools/gate-hooks", "ABS/tools/gate-hooks", "ABS/gone/gate-hooks"].into_iter().enumerate() {
        let s = installed(&format!("hooks-not-a-clone-{}", at));
        std::fs::create_dir_all(s.repo.join("tools")).expect("the tools directory");
        let set = named.replace("ABS", &s.repo.display().to_string());
        git(&s, &["config", "core.hooksPath", &set]);
        let bin = s.repo.join("scripts").join(s.bin.file_name().expect("a binary name"));
        let (code, out, err) = verb_with(&s, &bin, &["--install-hooks"], &[("GATE_SDK_HOOKS_FOREIGN_PATH", "refuse")]);
        assert_eq!(code, Some(2), "{}: {}{}", named, out, err);
        assert_eq!(key(&s), set, "the key was moved");
    }
}

// spec: gate-sdk/SPEC.md §git-hook — a branch whose own registry predates the install holds none, so its
// commit lands with one line; any one sign of an install beside that registry, and a missing binary refuses
#[test]
fn a_registry_that_stands_alone_is_no_install_and_any_sign_of_one_refuses() {
    let s = scratch("registry-alone");
    std::fs::create_dir_all(s.repo.join("scripts")).expect("the gates directory");
    std::fs::write(s.repo.join("scripts").join("gates.list"), "check-ours\n").expect("your registry");
    git(&s, &["add", "."]);
    git(&s, &["commit", "-qm", "ours"]);
    git(&s, &["branch", "before"]);
    ran(&s, &["--init"]);
    opted_in(&s);
    git(&s, &["branch", "installed"]);
    let out = ran(&s, &["--uninstall"]);
    assert!(out.contains("the branch installed still holds an install"), "{}", out);
    git(&s, &["checkout", "-q", "before"]);
    let (landed, said) = commit(&s);
    assert!(landed && said.contains("pre-commit: no install in this worktree — no gate ran"), "{}", said);
    let lock = git(&s, &["show", "installed:checkwright.lock"]);
    for (sign, text) in [("checkwright.lock", lock.as_str()), (SEAM, "# ours\n"), ("gate-sdk/README.md", "vendored\n")] {
        let at = s.repo.join(sign);
        std::fs::create_dir_all(at.parent().expect("a parent")).expect("its directory");
        std::fs::write(&at, text).expect("a sign of an install");
        let (landed, said) = commit(&s);
        assert!(!landed && said.contains("cannot start the gate binary"), "{}: {}", sign, said);
        git(&s, &["add", sign]);
        git(&s, &["commit", "-q", "--no-verify", "-m", "tracked"]);
        std::fs::remove_file(&at).expect("the sign deleted");
        let (landed, said) = commit(&s);
        assert!(!landed && said.contains("cannot start the gate binary"), "{} deleted: {}", sign, said);
        git(&s, &["reset", "-q", "--hard", "HEAD~1"]);
    }
}

// spec: gate-sdk/SPEC.md §git-hook — a gates directory named by a rooted path takes no verdict, a project
// elsewhere among them: whatever became of its install, the commit that cannot start its gates refuses
#[test]
fn a_rooted_gates_directory_or_a_project_elsewhere_never_reads_as_no_install() {
    let s = installed("project-elsewhere");
    let bin = s.repo.join("scripts").join(s.bin.file_name().expect("a binary name"));
    let named = format!("GATE_SDK_NATIVE_BIN = {}", bin.display());
    let text = seam(&s);
    let was = text.lines().find(|l| l.starts_with("GATE_SDK_NATIVE_BIN")).expect("the binary's line");
    std::fs::write(s.repo.join(SEAM), text.replace(was, &named)).expect("the project's absolute binary");
    git(&s, &["commit", "-qam", "absolute"]);
    let work = Scratch { dir: common::scratch::temp("work"), bin: bin.clone(), repo: s.dir.join("work") };
    std::fs::create_dir_all(work.dir.join("home")).expect("a home");
    std::fs::create_dir_all(work.repo.join("scripts")).expect("the work clone");
    git(&work, &["init", "-q"]);
    git(&work, &["config", "user.name", "Scratch"]);
    git(&work, &["config", "user.email", "scratch@example.com"]);
    std::fs::write(work.repo.join("scripts").join("gates.list"), "check-ours\n").expect("its own registry");
    let left = installed("left-over-edits");
    std::fs::write(left.repo.join("scripts").join("gates.list"), "# ours now\n").expect("an edit of yours");
    git(&left, &["commit", "-qam", "edited", "--no-verify"]);
    ran(&left, &["--uninstall"]);
    let residue = std::fs::read_to_string(left.repo.join("checkwright.lock")).expect("the manifest over the kept file");
    assert!(residue.contains("scripts/gates.list"), "{}", residue);
    let works = [("its own registry", &work), ("an uninstall's residue", &left)];
    for (kind, work) in works {
        let (code, out, err) = verb(work, &bin, &["--install-hooks", "--project", &s.repo.display().to_string()]);
        assert_eq!(code, Some(0), "{}{}", out, err);
        let (landed, said) = commit(work);
        assert!(landed && !said.contains("no install"), "{}, the project's own battery: {}", kind, said);
    }

    // spec: gate-sdk/SPEC.md §git-hook — the refusal names the project, its marker and what it lost
    let mut passed = Vec::new();
    let named = |passed: &mut Vec<String>, state: &str, remedy: &str| {
        for (kind, work) in works {
            let case = format!("{}, over {}", state, kind);
            unrefused(passed, work, &case, &[]);
            let (_, said) = commit(work);
            let project = s.repo.display().to_string();
            if ![remedy, &project, "the marker "].iter().all(|w| said.contains(w)) || said.contains("this tree") {
                passed.push(format!("{}, the remedy: {}", case, said));
            }
        }
    };
    let held = s.repo.join("scripts").display().to_string();
    std::fs::remove_file(s.repo.join(SEAM)).expect("the knob file deleted");
    named(&mut passed, "the knob file deleted", &format!("restore {}", s.repo.join(SEAM).display()));
    git(&s, &["checkout", "-q", "--", SEAM]);
    std::fs::rename(s.repo.join("scripts"), s.repo.join("moved")).expect("the gates directory moved");
    named(&mut passed, "the gates directory moved", &format!("restore {}:", held));
    std::fs::rename(s.repo.join("moved"), s.repo.join("scripts")).expect("and back");
    std::fs::rename(&bin, s.repo.join("away")).expect("the binary moved");
    named(&mut passed, "the binary moved", "restore it: git checkout the path GATE_SDK_NATIVE_BIN names");
    std::fs::rename(s.repo.join("away"), &bin).expect("and back");
    git(&s, &["checkout", "-q", "--orphan", "before"]);
    git(&s, &["rm", "-rfq", "."]);
    named(&mut passed, "a branch from before the install", "holds neither checkwright.lock nor ");

    let s = scratch("rooted-gates");
    std::fs::create_dir_all(s.repo.join("scripts")).expect("the gates directory");
    std::fs::write(s.repo.join("scripts").join("gates.list"), "check-ours\n").expect("your registry");
    git(&s, &["add", "."]);
    git(&s, &["commit", "-qm", "ours"]);
    git(&s, &["branch", "before"]);
    ran(&s, &["--init"]);
    opted_in(&s);
    git(&s, &["branch", "installed"]);
    ran(&s, &["--uninstall"]);
    git(&s, &["checkout", "-q", "before"]);
    unrefused(&mut passed, &s, "a rooted gates directory", &[("GATE_SDK_GATES_DIR", "/nonexistent/gates")]);
    assert!(passed.is_empty(), "no refusal: {:#?}", passed);
}

fn unrefused(passed: &mut Vec<String>, s: &Scratch, case: &str, env: &[(&str, &str)]) {
    let (landed, said) = commit_with(s, env);
    if landed || !said.contains("cannot start the gate binary") {
        passed.push(format!("{}: {}", case, said));
    }
}

fn another_tool(s: &Scratch, hooks: &[(&str, &str)]) {
    for (rel, body) in hooks {
        let at = s.repo.join(rel);
        std::fs::create_dir_all(at.parent().expect("a parent")).expect("the other tool's directory");
        let text = format!("#!/bin/sh\n{}\n", body);
        by_a_child("printf '%s' \"$1\" > \"$2\" && chmod 755 \"$2\"", &[OsStr::new(&text), at.as_os_str()]);
    }
    git(s, &["config", "core.hooksPath", ".managed"]);
}

const TO_COMMIT: &str = "exec \"$(git rev-parse --git-common-dir)/gate-hooks/pre-commit\"";
const TO_MESSAGE: &str = "exec \"$(git rev-parse --git-common-dir)/gate-hooks/commit-msg\" \"$1\"";

// spec: installer/SPEC.md §doctor — each of the two hooks is read by itself: one the other directory
// does not hold, or holds with no call of ours, is the finding, with the call to add
#[test]
fn a_directory_that_starts_one_of_our_hooks_names_the_other() {
    for (case, hooks, missing) in [
        ("only-message", &[(".managed/commit-msg", TO_MESSAGE)][..], "pre-commit"),
        ("only-commit", &[(".managed/pre-commit", TO_COMMIT)], "commit-msg"),
        ("idle-commit", &[(".managed/pre-commit", "exit 0"), (".managed/commit-msg", TO_MESSAGE)], "pre-commit"),
    ] {
        let s = installed(case);
        opted_in(&s);
        another_tool(&s, hooks);
        let said = doctor(&s);
        let verdict = said.lines().find(|l| l.starts_with("DOCTOR:")).unwrap_or_default();
        assert!(verdict.contains("1 hooks finding") && verdict.contains(missing), "{}: {}", case, said);
        assert!(said.contains(&format!("--git-hook {}", missing)), "{}: {}", case, said);
    }
}

// spec: installer/SPEC.md §doctor — a hook's file that is no regular one has no lines to read, so the run
// ends rather than wait on a pipe nobody writes to
#[test]
fn a_pipe_where_a_hook_is_read_ends_the_run() {
    let s = installed("piped");
    opted_in(&s);
    another_tool(&s, &[(".husky/_/pre-commit", "exit 0"), (".husky/_/commit-msg", "exit 0")]);
    git(&s, &["config", "core.hooksPath", ".husky/_"]);
    by_a_child("mkfifo \"$1\"", &[s.repo.join(".husky").join("pre-commit").as_os_str()]);
    let mut c = common::scrubbed(&s.bin);
    c.arg("--doctor").current_dir(&s.repo).stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::piped());
    c.env("HOME", s.dir.join("home")).env("GATE_SDK_UPDATE_CHECK", "off");
    let child = c.spawn().expect("cannot run the binary under test");
    let out = common::stop::ended("a pipe in a hook's place", child, &[], std::time::Duration::from_secs(20));
    let said = String::from_utf8_lossy(&out.stdout);
    assert!(out.status.success() && said.contains("hooks finding"), "{}", said);
}

// spec: installer/SPEC.md §doctor — a mention counts in a hook git starts or a file that hook names, and
// not in a comment line or a file beside them
#[test]
fn a_mention_no_hook_reaches_is_not_read_as_a_start() {
    for (case, hooks) in [
        ("readme", &[(".managed/pre-commit", "exit 0"), (".managed/commit-msg", "exit 0"), (".managed/README.md", TO_COMMIT)][..]),
        ("comment", &[(".managed/pre-commit", "  # exec .git/gate-hooks/pre-commit"), (".managed/commit-msg", "# exec .git/gate-hooks/commit-msg")]),
        ("comment-named", &[(".managed/pre-commit", ". .managed/run.sh"), (".managed/commit-msg", "exit 0"), (".managed/run.sh", "# .git/gate-hooks/pre-commit")]),
    ] {
        let s = installed(&format!("unreached-{}", case));
        opted_in(&s);
        another_tool(&s, hooks);
        let said = doctor(&s);
        assert!(said.contains("git starts the hooks of .managed, so no gate runs unless they start ours"), "{}: {}", case, said);
        assert!(said.contains("DOCTOR: toolchain clean, 1 hooks finding"), "{}: {}", case, said);
    }
}

// spec: installer/SPEC.md §doctor — a file the hook names is read where the hook spells it from the
// project's top, from its own directory, or through a shell expansion
#[test]
fn a_file_the_hook_names_is_read_for_the_call() {
    let ours = "exec \"$(git rev-parse --git-common-dir)/gate-hooks/${0##*/}\" \"$@\"";
    for (case, call, at) in [
        ("top", "sh tools/gates.sh", "tools/gates.sh"),
        ("toplevel", ". \"$(git rev-parse --show-toplevel)/tools/gates.sh\"", "tools/gates.sh"),
        ("beside", ". \"$(dirname \"$0\")/gates.sh\"", ".managed/gates.sh"),
    ] {
        let s = installed(&format!("named-{}", case));
        opted_in(&s);
        another_tool(&s, &[(".managed/pre-commit", call), (".managed/commit-msg", call), (at, ours)]);
        let said = doctor(&s);
        assert!(said.ends_with(CLEAN) && said.contains("mentions the gate hooks"), "{}: {}", case, said);
    }
}

// spec: installer/SPEC.md §doctor — under an empty key git runs no hook, which is the finding, and the
// command it names repairs it
#[test]
fn an_empty_hooks_path_is_a_finding() {
    let s = installed("hooks-empty");
    opted_in(&s);
    git(&s, &["config", "core.hooksPath", ""]);
    let said = doctor(&s);
    assert!(said.contains("DOCTOR: toolchain clean, 1 hooks finding — core.hooksPath is set to the empty string, so git runs no hook\n"), "{}", said);
    assert!(said.contains("git config --unset core.hooksPath") && said.contains("--install-hooks"), "{}", said);
}

// spec: gate-sdk/SPEC.md §install-hooks — where another value of the key stays in force, the receipt's
// two lines, followed, leave doctor with no finding; where none does, the one line is enough
#[test]
fn the_disable_lines_followed_leave_no_finding() {
    for (case, local, global) in [("earlier", ".husky", ""), ("global", "", "/srv/hooks"), ("none", "", "")] {
        let s = installed(&format!("disable-{}", case));
        if !local.is_empty() {
            git(&s, &["config", "core.hooksPath", local]);
        }
        let config = s.dir.join("home").join("global.gitconfig");
        let text = if global.is_empty() { String::new() } else { format!("[core]\n\thooksPath = {}\n", global) };
        std::fs::write(&config, text).expect("a global config");
        let env = [("GIT_CONFIG_GLOBAL", config.to_str().expect("a path in text"))];
        let bin = s.repo.join("scripts").join(s.bin.file_name().expect("a name"));
        for run in ["the first run", "a second run"] {
            let (code, out, err) = verb_with(&s, &bin, &["--install-hooks"], &env);
            assert_eq!(code, Some(0), "{}: {}{}", case, out, err);
            let then = out.lines().find_map(|l| l.trim().strip_prefix("then:  delete the hooks directory "));
            assert_eq!(then.is_some(), case != "none", "{}, {}: {}", case, run, out);
            if run == "a second run" {
                let undo = out.lines().find_map(|l| l.strip_prefix("Disable with:  ")).expect("the off switch");
                by_a_child("cd \"$1\" && eval \"$2\"", &[s.repo.as_os_str(), OsStr::new(undo)]);
                if let Some(dir) = then {
                    std::fs::remove_dir_all(dir).expect("the hooks directory");
                }
            }
        }
        let (_, out, _) = verb_with(&s, &s.bin, &["--doctor"], &env);
        assert!(out.ends_with(CLEAN), "{}: {}", case, out);
    }
}

// spec: installer/SPEC.md §What init seeds — the package carries this repository's own gate-sdk, so
// the cases below read the dispositions and the pattern list that ship
fn shipped(case: &str) -> Scratch {
    let s = scratch(case);
    let kit = Path::new(env!("CARGO_MANIFEST_DIR")).join("../gate-sdk");
    by_a_child("cp -R \"$1\" \"$2\"", &[kit.as_os_str(), s.dir.join("pkg").join("payload").join("gate-sdk").as_os_str()]);
    std::fs::write(s.dir.join("pkg").join("profiles.list"), "starter\tgate-sdk\n").expect("profiles.list");
    let readme = format!("# Widget\n\n    /{}/you/bin/widget --help\n", "home");
    std::fs::write(s.repo.join("README.md"), readme).expect("your README");
    std::fs::create_dir_all(s.repo.join("scripts")).expect("your scripts");
    std::fs::write(s.repo.join("scripts").join("lib.sh"), "#!/usr/bin/env bash\nhello() {\n  echo hello\n}\n").expect("a sourced script");
    git(&s, &["add", "."]);
    git(&s, &["commit", "-q", "-m", "ours"]);
    s
}

const LIST: &str = "scripts/gates.list";
const PAGE: &str = "scripts/CHECK-GRAPH.html";
const PATTERNS: &str = "scripts/msg-patterns.list";

fn registers(s: &Scratch, gate: &str) -> bool {
    std::fs::read_to_string(s.repo.join(LIST)).expect("the registry").lines().any(|l| l == gate)
}

fn commits(s: &Scratch, message: &str) -> (bool, String) {
    let mut c = common::scrubbed("git");
    c.arg("-C").arg(&s.repo).args(["commit", "-q", "-m", message]);
    let out = c.env("HOME", s.dir.join("home")).stdin(Stdio::null()).output().expect("git did not spawn");
    (out.status.success(), format!("{}{}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr)))
}

// spec: installer/SPEC.md §init — no page is seeded where no registered gate reads it, so the first
// edit of the registry commits; the gate selected, its page is seeded and recorded
#[test]
fn a_fresh_install_seeds_no_page_and_an_edited_registry_commits() {
    let s = shipped("no-page");
    ran(&s, &["--init"]);
    assert!(!registers(&s, "check-graph") && !s.repo.join(PAGE).exists() && !row(&s, PAGE));
    opted_in(&s);
    let text = std::fs::read_to_string(s.repo.join(LIST)).expect("the registry");
    let line = text.lines().find(|l| l.starts_with("check-")).expect("a registered gate");
    std::fs::write(s.repo.join(LIST), text.replacen(&format!("{}\n", line), "", 1)).expect("your registry");
    git(&s, &["add", "."]);
    let (landed, said) = commits(&s, "Drop a check");
    assert!(landed, "the first commit was refused: {}", said);

    let s = shipped("page-selected");
    ran(&s, &["--init", "--with-gate", "check-graph"]);
    assert!(registers(&s, "check-graph") && s.repo.join(PAGE).is_file() && row(&s, PAGE));
}

// spec: installer/SPEC.md §What init seeds — over an unedited registry a run names each gate that left
// with the page it read, removes the page and its row, and leaves the pattern list as it stands
#[test]
fn a_rerun_names_what_left_and_never_weakens_the_pattern_list() {
    let s = shipped("left");
    let kit = s.dir.join("pkg").join("payload").join("gate-sdk");
    let (gate, template) = (kit.join("checks").join("check-graph.gate"), kit.join("templates").join("msg-patterns.list"));
    let (now, shipped_list) = (std::fs::read_to_string(&gate).expect("the gate"), std::fs::read_to_string(&template).expect("the template"));
    let old = now.replace("# install: on-surface", "# install: zero-config");
    let five: String = shipped_list.lines().map(|l| if l.starts_with("# ") { l } else { l.trim_start_matches('#') }).map(|l| format!("{}\n", l)).collect();
    assert_ne!(five, shipped_list, "the template comments no pattern out");
    std::fs::write(&gate, old).expect("the earlier gate");
    std::fs::write(&template, &five).expect("the earlier template");
    ran(&s, &["--init"]);
    assert!(registers(&s, "check-graph") && row(&s, PAGE));
    std::fs::write(&gate, now).expect("the gate");
    std::fs::write(&template, &shipped_list).expect("the template");
    let left = "init: check-graph left scripts/gates.list — this release does not register it by default; --with-gate check-graph keeps it. scripts/CHECK-GRAPH.html, which no registered check reads, is removed.\n";
    let list = || std::fs::read_to_string(s.repo.join(PATTERNS)).expect("the list");
    for args in [&["--init", "--dry-run"][..], &["--init"]] {
        let out = ran(&s, args);
        assert!(out.contains(left), "{:?}: {}", args, out);
        assert_eq!(s.repo.join(PAGE).is_file(), args.len() == 2, "{:?}: the page", args);
        assert!(!out.contains(&format!("  {}\n", PATTERNS)), "{:?} reports the list: {}", args, out);
        assert_eq!(list(), five, "{:?} rewrote the list", args);
    }
    assert!(!registers(&s, "check-graph") && !row(&s, PAGE) && row(&s, PATTERNS));
    assert_eq!(git(&s, &["status", "--porcelain"]), "", "the removal was not committed");
    let out = ran(&s, &["--init", "--force"]);
    assert!(!out.contains(" left scripts/gates.list") && !out.contains(PAGE), "a later run said it again: {}", out);
    assert_eq!(list(), five, "--force rewrote the list");
    std::fs::write(s.repo.join(PATTERNS), "mine\n").expect("your list");
    git(&s, &["commit", "-qam", "write a list"]);
    let out = ran(&s, &["--init", "--force"]);
    assert!(list() == "mine\n" && !out.contains(PATTERNS), "{}", out);
    std::fs::remove_file(s.repo.join(PATTERNS)).expect("your list");
    git(&s, &["commit", "-qam", "delete the list"]);
    ran(&s, &["--init"]);
    assert_eq!(list(), shipped_list, "a deleted list was not seeded again");
}

// spec: installer/SPEC.md §init — a page whose gate left is removed only at init's bytes: a changed one
// is named and kept by every run, and one whose gate the user's own registry dropped is named alone
#[test]
fn a_page_no_gate_reads_is_removed_only_where_init_wrote_it() {
    let from_earlier = |case: &str| {
        let s = shipped(case);
        let gate = s.dir.join("pkg").join("payload").join("gate-sdk").join("checks").join("check-graph.gate");
        let now = std::fs::read_to_string(&gate).expect("the gate");
        std::fs::write(&gate, now.replace("# install: on-surface", "# install: zero-config")).expect("the earlier gate");
        ran(&s, &["--init"]);
        std::fs::write(&gate, now).expect("the gate");
        s
    };
    let s = from_earlier("page-changed");
    std::fs::write(s.repo.join(PAGE), YOURS).expect("your page");
    git(&s, &["commit", "-qam", "write a page"]);
    let kept = "scripts/CHECK-GRAPH.html, which no registered check reads, has changed since init wrote it, so it stays and is yours.\n";
    for (args, lead) in [(&["--init", "--dry-run"][..], "keeps it. "), (&["--init"], "keeps it. "), (&["--init", "--force"], "init: ")] {
        let out = ran(&s, args);
        assert!(out.contains(&format!("{}{}", lead, kept)), "{:?}: {}", args, out);
        assert!(!out.contains(&format!("  {}\n", PAGE)), "{:?} names the page twice: {}", args, out);
        assert_eq!(std::fs::read_to_string(s.repo.join(PAGE)).expect("your page"), YOURS, "{:?}", args);
    }
    ran(&s, &["--uninstall"]);
    assert_eq!(std::fs::read_to_string(s.repo.join(PAGE)).expect("your page"), YOURS, "uninstall took the page");

    let s = from_earlier("page-by-hand");
    let text = std::fs::read_to_string(s.repo.join(LIST)).expect("the registry");
    std::fs::write(s.repo.join(LIST), text.replacen("check-graph\n", "", 1)).expect("your registry");
    git(&s, &["commit", "-qam", "drop the gate"]);
    let out = ran(&s, &["--init"]);
    assert!(out.contains("init: scripts/CHECK-GRAPH.html, which no registered check reads, is removed.\n"), "{}", out);
    assert!(!s.repo.join(PAGE).exists() && !row(&s, PAGE) && git(&s, &["status", "--porcelain"]).is_empty());
}

// spec: installer/SPEC.md §init — over a registry of the user's the line gives the lines to add, for
// the checks no flag asked for; spec: installer/SPEC.md §Selecting kits and gates — a flag given twice,
// on the command line or by an earlier run's record, is one entry
#[test]
fn a_kept_registry_is_given_lines_and_no_flag_is_repeated() {
    let s = shipped("own-lines");
    ran(&s, &["--init"]);
    let text = std::fs::read_to_string(s.repo.join(LIST)).expect("the registry");
    std::fs::write(s.repo.join(LIST), format!("{}# mine\n", text)).expect("your registry");
    git(&s, &["commit", "-qam", "edit the registry"]);
    let recorded = || std::fs::read_to_string(s.repo.join("checkwright.lock")).expect("the manifest");
    for args in [&["--init", "--with-gate", "check-tree-terms", "--with-gate=check-tree-terms"][..], &["--init", "--with-gate", "check-tree-terms", "--without-seed", "TASK-QUEUE.md"]] {
        let out = ran(&s, args);
        assert!(out.contains("\nscripts/gates.list is yours, so init's change is not placed there:\n  add:  check-tree-terms\n"), "{:?}: {}", args, out);
        let end = "to check your own work: add these lines to scripts/gates.list — commit messages are held to scripts/msg-patterns.list, and the scripts directly under scripts/ to ShellCheck, which must be installed first:\n  check-commit-msg\n  check-shellcheck\n";
        assert!(out.ends_with(end), "{:?}: {}", args, out);
        assert_eq!(recorded().matches("check-tree-terms\"").count(), 1, "{:?}: {}", args, recorded());
    }
    let held = recorded();
    let twice = held.replace("\"check-tree-terms\"", "\"check-tree-terms\", \"check-tree-terms\"");
    assert_ne!(held, twice);
    std::fs::write(s.repo.join("checkwright.lock"), twice).expect("an earlier run's record");
    git(&s, &["commit", "-qam", "an earlier run"]);
    let out = ran(&s, &["--init"]);
    assert_eq!(recorded(), held);
    let (_, lines) = out.split_once("installed first:\n").expect("the lines to add");
    let text = std::fs::read_to_string(s.repo.join(LIST)).expect("the registry");
    std::fs::write(s.repo.join(LIST), lines.lines().fold(text, |t, l| format!("{}{}\n", t, l.trim()))).expect("your registry");
    git(&s, &["commit", "-qam", "add the lines"]);
    let out = ran(&s, &["--init"]);
    assert!(!out.contains("to check your own work:"), "{}", out);
    opted_in(&s);
    std::fs::write(s.repo.join("notes.md"), "a note\n").expect("your notes");
    git(&s, &["add", "."]);
    let (landed, said) = commits(&s, &format!("Add notes\n\nhttps://{}.ai/share/x", "claude"));
    assert!(!landed && said.contains("check-commit-msg"), "{}", said);
}

// spec: installer/SPEC.md §init — the line for your own work, followed as printed: what it registers
// passes the tree as it stood and refuses a planted fault
#[test]
fn the_line_for_your_own_work_registers_checks_that_hold() {
    let s = shipped("own-work");
    let out = ran(&s, &["--init", "--without-seed", "TASK-QUEUE.md"]);
    let line = out.lines().find_map(|l| l.strip_prefix("to check your own work: run init again with ")).unwrap_or_else(|| panic!("no line: {}", out));
    let (flags, held) = line.split_once(" — ").expect("the line's two halves");
    assert_eq!(held, "commit messages and tracked files are held to scripts/msg-patterns.list, and the scripts directly under scripts/ to ShellCheck, which must be installed first.");
    if common::command("shellcheck").arg("--version").output().is_err() {
        let args: Vec<&str> = ["--init"].into_iter().chain(flags.split(' ')).collect();
        assert_ne!(verb(&s, &s.bin, &args).0, Some(0), "a check whose program is absent was registered");
        return;
    }
    let args: Vec<&str> = ["--init"].into_iter().chain(flags.split(' ')).collect();
    let out = ran(&s, &args);
    assert!(!out.contains("to check your own work:"), "{}", out);
    assert!(["check-commit-msg", "check-tree-terms", "check-shellcheck"].iter().all(|g| registers(&s, g)));
    opted_in(&s);
    let placed = s.repo.join("scripts").join(s.bin.file_name().expect("a binary name"));
    let (code, out, err) = verb(&s, &placed, &["--run"]);
    assert_eq!(code, Some(0), "the first battery: {}{}", out, err);
    let link = format!("https://{}.ai/share/x", "claude");
    let notes = s.repo.join("notes.md");
    let deploy = s.repo.join("scripts").join("deploy.sh");
    std::fs::write(&notes, "a note\n").expect("your notes");
    git(&s, &["add", "."]);
    let (landed, said) = commits(&s, &format!("Add notes\n\n{}", link));
    assert!(!landed && said.contains("check-commit-msg"), "{}", said);
    let (landed, said) = commits(&s, "Add notes");
    assert!(landed, "{}", said);
    for (at, bad, gate) in [(&notes, format!("{}\n", link), "check-tree-terms"), (&deploy, "#!/usr/bin/env bash\ncd \"$1\"\nunused=1\n".to_string(), "check-shellcheck")] {
        std::fs::write(at, bad).expect("a planted fault");
        git(&s, &["add", "."]);
        let (landed, said) = commits(&s, "Add a fault");
        assert!(!landed && said.contains(gate), "{}", said);
        std::fs::remove_file(at).expect("the planted fault");
        git(&s, &["add", "."]);
    }
}
