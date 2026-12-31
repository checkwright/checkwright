// spec: gate-sdk/SPEC.md §The harness-integration arm — the `--knobs` token driven end to end: the
// named file is the only file layer inside a repository and outside one, a file the arm cannot use
// declines naming it, and the token on a member that reads a repository is refused

mod common;

use std::path::{Path, PathBuf};
use std::process::Stdio;

const BIN: &str = env!("CARGO_BIN_EXE_checkwright-gates");

struct Scratch(common::scratch::Scratch);

impl Scratch {
    fn new(case: &str) -> Scratch {
        let dir = common::scratch::temp(format!("checkwright-hook-knobs-{}-{}", std::process::id(), case));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("free")).expect("cannot make the scratch dir");
        std::fs::create_dir_all(dir.join("state").join("tmp")).expect("cannot make the state dir");
        Scratch(dir)
    }

    fn at(&self, rel: &str) -> PathBuf {
        self.0.join(rel)
    }

    fn abs(&self, rel: &str) -> String {
        self.at(rel).display().to_string()
    }

    // spec: installer/SPEC.md §The user install — the knob file `init --user` writes: two absolute
    // scalars under the state dir
    fn user_knobs(&self) -> String {
        let file = self.abs("member.knobs");
        let text = format!(
            "GATE_SDK_TMP_DIR = {}\nDELEGATION_KIT_STOP_LOG = {}\n",
            self.abs("state/tmp"),
            self.abs("state/stop.log")
        );
        std::fs::write(&file, text).expect("knob file");
        file
    }
}

struct Fired {
    code: Option<i32>,
    stdout: String,
    stderr: String,
}

// spec: gate-sdk/SPEC.md §lib/test-hermetic.sh — the run reads no knob or git setting of the invoking
// environment, and git's discovery stops at the scratch dir
fn fire(s: &Scratch, from: &Path, args: &[&str], env: &[(&str, String)], payload: &str) -> Fired {
    let mut c = common::scrubbed(BIN);
    c.arg("--hook").args(args).current_dir(from).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped());
    c.env("HOME", s.at("home")).env("GIT_CEILING_DIRECTORIES", &s.0).env("PWD", from);
    for (k, v) in env {
        c.env(k, v);
    }
    finish(c, payload)
}

fn finish(mut c: std::process::Command, payload: &str) -> Fired {
    let mut child = c.spawn().expect("cannot run the binary under test");
    if let Err(e) = std::io::Write::write_all(&mut child.stdin.take().expect("piped stdin"), payload.as_bytes()) {
        assert_eq!(e.kind(), std::io::ErrorKind::BrokenPipe, "payload: {}", e);
    }
    let out = child.wait_with_output().expect("cannot await the binary under test");
    Fired {
        code: out.status.code(),
        stdout: String::from_utf8_lossy(&out.stdout).into_owned(),
        stderr: String::from_utf8_lossy(&out.stderr).into_owned(),
    }
}

const RUNNING: &str = r#"{"session_id":"s-1","hook_event_name":"SubagentStop","background_tasks":[{"id":"t1","type":"shell","status":"running"}]}"#;
const QUIET: &str = r#"{"session_id":"s-1","hook_event_name":"SubagentStop"}"#;
const MEMBER: &str = "subagent-stop-liveness";
const NOTICE: &str = "every hook guard in this tree is off";

fn refused_turn_end(f: &Fired, case: &str) {
    assert_eq!(f.code, Some(2), "case {}: the running shell task did not refuse: {} {}", case, f.stdout, f.stderr);
    assert!(f.stderr.contains("background shell task"), "case {}: {}", case, f.stderr);
    assert!(!f.stdout.contains(NOTICE), "case {}: {}", case, f.stdout);
}

fn declined(f: &Fired, names: &[&str]) {
    assert_eq!(f.code, Some(0), "a decline exits 0: {}", f.stderr);
    let message = serde_json::from_str::<serde_json::Value>(&f.stdout)
        .ok()
        .and_then(|v| v["systemMessage"].as_str().map(str::to_owned))
        .unwrap_or_else(|| panic!("the decline printed no systemMessage: {}", f.stdout));
    assert!(message.contains("--knobs"), "{}", message);
    for n in names {
        assert!(message.contains(n), "the decline did not name {}: {}", n, message);
    }
    assert!(!f.stdout.contains(NOTICE), "{}", f.stdout);
}

fn git_init(dir: &Path) {
    let ok = common::command("git")
        .args(["init", "-q"])
        .current_dir(dir)
        .status()
        .is_ok_and(|s| s.success());
    assert!(ok, "git init failed in {}", dir.display());
}

// spec: gate-sdk/SPEC.md §The harness-integration arm — outside any repository the file's absolute
// values are the member's, and the turn end it guards is refused on a running task
#[test]
fn the_knob_file_runs_the_member_with_no_repository() {
    let s = Scratch::new("outside");
    let file = s.user_knobs();
    refused_turn_end(&fire(&s, &s.at("free"), &[MEMBER, "--knobs", &file], &[], RUNNING), "outside");
    let log = std::fs::read_to_string(s.at("state/stop.log")).expect("the file's log was not written");
    assert!(log.contains("decision=refuse"), "{}", log);
    let f = fire(&s, &s.at("free"), &[MEMBER, "--knobs", &file], &[], QUIET);
    assert_eq!((f.code, f.stdout.as_str()), (Some(0), ""), "{}", f.stderr);
}

// spec: gate-sdk/SPEC.md §The knob file — inside a repository no toplevel is entered and neither the
// project's knob file nor `<KIT>_KNOB_FILE` is read: each names a log the run must not write
#[test]
fn the_knob_file_is_the_only_layer_inside_a_repository() {
    let s = Scratch::new("inside");
    let repo = s.at("free");
    git_init(&repo);
    std::fs::create_dir_all(repo.join("scripts")).expect("scripts dir");
    std::fs::write(repo.join("scripts/delegation-kit-config.knobs"), format!("DELEGATION_KIT_STOP_LOG = {}\n", s.abs("project.log")))
        .expect("project knob file");
    std::fs::write(s.at("env.knobs"), "this line is not in the grammar\n").expect("env knob file");
    let file = s.user_knobs();
    let env = vec![("DELEGATION_KIT_KNOB_FILE", s.abs("env.knobs"))];
    refused_turn_end(&fire(&s, &repo.join("scripts"), &[MEMBER, "--knobs", &file], &env, RUNNING), "inside");
    assert!(s.at("state/stop.log").is_file(), "the file's log was not written");
    assert!(!s.at("project.log").exists(), "the project knob file was read");
}

// spec: gate-sdk/SPEC.md §The harness-integration arm — a file the arm cannot use declines at exit 0
// naming `--knobs` and the file, and the line where one is at fault
#[test]
fn an_unusable_knob_file_declines_naming_it() {
    let s = Scratch::new("declines");
    let at = s.at("free");
    declined(&fire(&s, &at, &[MEMBER, "--knobs", "rel.knobs"], &[], RUNNING), &["relative path: rel.knobs"]);
    let missing = s.abs("missing.knobs");
    declined(&fire(&s, &at, &[MEMBER, "--knobs", &missing], &[], RUNNING), &[&missing]);
    // comment-tier-exempt: the undeclared name is assembled from parts rather than spelled, so
    // check-kit-ref-liveness does not read a knob no kit declares as a dangling reference
    let undeclared = format!("GATE_SDK_TMP_DIR = /x\n{}_NO_SUCH_KNOB = 1\n", "DELEGATION_KIT");
    for (case, text, line) in [
        ("malformed", "GATE_SDK_TMP_DIR = /x\nno equals sign here\n", ":2:"),
        ("unowned", "NO_SUCH_THING = 1\n", ":1:"),
        ("undeclared", undeclared.as_str(), ":2:"),
    ] {
        let file = s.abs(&format!("{}.knobs", case));
        std::fs::write(&file, text).expect("knob file");
        let f = fire(&s, &at, &[MEMBER, "--knobs", &file], &[], RUNNING);
        declined(&f, &[&format!("{}{}", file, line)]);
    }
    assert!(!s.at("state/stop.log").exists(), "a declined firing logged");
}

// spec: gate-sdk/SPEC.md §The harness-integration arm — every tree-free member takes the carried
// fault through its route at its first act: each fail-open one declines naming the file and line, and
// `wakeup-guard`'s denial names them; the roster is the one the grammar refusal prints
#[test]
fn every_tree_free_member_routes_the_carried_fault() {
    let s = Scratch::new("route");
    let at = s.at("free");
    let file = s.user_knobs();
    let refusal = fire(&s, &at, &["shell-guard", "--knobs", &file], &[], "{}").stderr;
    let members: Vec<String> = refusal
        .lines()
        .find_map(|l| l.split_once("tree-free members only: "))
        .map(|(_, list)| list.split(", ").map(str::to_owned).collect())
        .unwrap_or_else(|| panic!("the grammar refusal named no tree-free member: {}", refusal));
    assert!(members.len() > 1, "{:?}", members);
    let bad = s.abs("unowned.knobs");
    std::fs::write(&bad, "GATE_SDK_TMP_DIR = /x\nNO_SUCH_THING = 1\n").expect("knob file");
    let line = format!("{}:2:", bad);
    for m in &members {
        let f = fire(&s, &at, &[m, "--knobs", &bad], &[], "{}");
        if m == "wakeup-guard" {
            assert_eq!(f.code, Some(2), "{}: {} {}", m, f.stdout, f.stderr);
            assert!(f.stderr.contains(&line), "{} did not name {}: {}", m, line, f.stderr);
        } else {
            declined(&f, &[&line]);
        }
    }
}

// spec: gate-sdk/SPEC.md §The harness-integration arm — an unreadable file declines too; a reader
// whose privilege reads it anyway leaves the case unprovable on this host
#[cfg(unix)]
#[test]
fn an_unreadable_knob_file_declines() {
    let s = Scratch::new("unreadable");
    let file = s.user_knobs();
    let Some(_locked) = common::locked_file::Locked::lock(std::path::Path::new(&file), "an-unreadable-knob-file") else {
        return;
    };
    declined(&fire(&s, &s.at("free"), &[MEMBER, "--knobs", &file], &[], RUNNING), &[&file]);
}

// spec: gate-sdk/SPEC.md §The harness-integration arm — `--knobs` on a member that reads a
// repository is refused at exit 2 naming the tree-free members, wherever the arm stands, and the
// token order is the grammar's
#[test]
fn the_token_is_refused_off_a_tree_free_member_and_out_of_order() {
    let s = Scratch::new("grammar");
    let file = s.user_knobs();
    let f = fire(&s, &s.at("free"), &["shell-guard", "--knobs", &file], &[], "{}");
    assert_eq!(f.code, Some(2), "{} {}", f.stdout, f.stderr);
    assert!(f.stderr.contains("--knobs") && f.stderr.contains(MEMBER), "{}", f.stderr);
    git_init(&s.at("free"));
    let f = fire(&s, &s.at("free"), &[MEMBER, "--knobs", &file, "--observe"], &[], RUNNING);
    assert_eq!(f.code, Some(2), "{} {}", f.stdout, f.stderr);
    assert!(f.stderr.contains("token outside the --hook grammar: --observe"), "{}", f.stderr);
}

// spec: gate-sdk/SPEC.md §The harness-integration arm — an observed run's child reads the parent's
// layer, so its log lands under the file's scratch dir carrying the refusal, and a bound call takes
// the bound-call decline
#[test]
fn an_observed_run_hands_the_file_to_its_child_and_a_bound_call_declines() {
    let s = Scratch::new("observe");
    let file = s.user_knobs();
    let f = fire(&s, &s.at("free"), &[MEMBER, "--observe", "--knobs", &file], &[], RUNNING);
    assert_eq!((f.code, f.stdout.as_str()), (Some(0), ""), "{}", f.stderr);
    let log = std::fs::read_to_string(s.at("state/tmp/hook-observe.log")).expect("the observe log was not written");
    assert!(log.contains("would=block"), "{}", log);
    let f = fire(&s, &s.at("free"), &[MEMBER, "--binding", "antigravity", "--knobs", &file], &[], RUNNING);
    assert_eq!(f.code, Some(0), "{}", f.stderr);
    assert!(f.stdout.contains("bound call"), "{}", f.stdout);
}

// spec: gate-sdk/SPEC.md §The harness-integration arm — in a repository that is not the project the harness
// names, a member with no knob naming a program takes the project's configuration as every other one does;
// with no project named, the repository's own
#[test]
fn a_member_keeps_the_project_s_configuration_in_another_repository() {
    let s = Scratch::new("foreign");
    for (name, bin, root, size) in [("own", "bin/own", "on", 100), ("clone", "bin/theirs", "off", 900)] {
        let at = s.at(name);
        std::fs::create_dir_all(at.join("scripts")).expect("scripts dir");
        git_init(&at);
        std::fs::write(at.join("scripts/gate-sdk-config.knobs"), format!("GATE_SDK_NATIVE_BIN = {}\n", bin)).expect("knob file");
        let rules = format!(
            "DELEGATION_KIT_MUTATING_TYPES[] = worker\nDELEGATION_KIT_REQUIRE_ROOT = {}\nDELEGATION_KIT_CONTEXT_HANDOFF = {}\n",
            root, size
        );
        std::fs::write(at.join("scripts/delegation-config.knobs"), rules).expect("knob file");
    }
    let turn = |id: &str, read: u32| {
        let usage = serde_json::json!({"input_tokens": 0, "cache_creation_input_tokens": 0, "cache_read_input_tokens": read, "output_tokens": 1});
        serde_json::json!({"type": "assistant", "message": {"id": id, "model": "m", "usage": usage}}).to_string()
    };
    std::fs::create_dir_all(s.at("t/subagents")).expect("transcript dir");
    std::fs::write(s.at("t.jsonl"), turn("p", 1)).expect("transcript");
    std::fs::write(s.at("t/subagents/agent-abc.jsonl"), format!("{}\n{}\n", turn("a", 50), turn("b", 110))).expect("transcript");
    let state = |of: &str| {
        let file = s.at(of).join(".workflow/WORKFLOW-STATE.txt").display().to_string();
        serde_json::json!({"hook_event_name": "PreToolUse", "tool_name": "Write", "tool_input": {"file_path": file}}).to_string()
    };
    let dispatch = r#"{"hook_event_name":"PreToolUse","tool_name":"Agent","tool_input":{"subagent_type":"worker","prompt":"x"}}"#;
    let call = serde_json::json!({
        "hook_event_name": "PreToolUse", "tool_name": "Bash", "agent_id": "abc", "agent_type": "worker", "transcript_path": s.abs("t.jsonl")
    })
    .to_string();
    let project = [("CLAUDE_PROJECT_DIR", s.abs("own"))];
    for (env, keeper, other, door) in [(&project[..], "own", "clone", "bin/own"), (&[][..], "clone", "own", "bin/theirs")] {
        let named = !env.is_empty();
        let held = |member: &str, payload: &str| fire(&s, &s.at("clone"), &[member], env, payload);
        let f = held("workflow-state-guard", &state(keeper));
        assert!(f.code == Some(2) && f.stderr.contains(door), "project named {}: {:?} {}", named, f.code, f.stderr);
        let f = held("workflow-state-guard", &state(other));
        assert_eq!((f.code, f.stdout.as_str(), f.stderr.as_str()), (Some(0), "", ""), "project named {}", named);
        let f = held("agent-dispatch-guard", dispatch);
        assert_eq!(f.code == Some(2) && f.stderr.contains("confinement-root"), named, "{:?} {} {}", f.code, f.stdout, f.stderr);
        let f = held("context-size-advisory", &call);
        assert_eq!((f.code, f.stdout.contains("hand-off size of 100")), (Some(0), named), "{} {}", f.stdout, f.stderr);
    }
}

// spec: gate-sdk/SPEC.md §The harness-integration arm — a designation names the project ahead of the
// harness's: a rule command's words resolve in it for a call in it, in the harness's project and outside
// any repository, and the command starts in it for all but the one inside the harness's project
#[test]
fn a_designated_project_supplies_the_rule_commands_wherever_the_call_is_made() {
    let s = Scratch::new("designated");
    let own = format!("rules/own{}", std::env::consts::EXE_SUFFIX);
    for name in ["ops", "product"] {
        let at = s.at(name);
        for dir in ["scripts", "rules", "drop"] {
            std::fs::create_dir_all(at.join(dir)).expect("project dirs");
        }
        git_init(&at);
        std::fs::write(at.join("drop/in.txt"), "x\n").expect("bundle");
        for (file, says) in [("where", "started"), ("rules/where", "named")] {
            let note = format!("[x]\n\tnote = \"{{\\\"guardKitNote\\\":\\\"{} {}\\\"}}\"\n", says, name);
            std::fs::write(at.join(file), note).expect("note file");
        }
    }
    let program = s.at("ops").join(&own);
    if std::fs::hard_link(BIN, &program).is_err() {
        std::fs::copy(BIN, &program).expect("rule program");
    }
    let payload = |tool: &str, input: serde_json::Value| {
        serde_json::json!({"hook_event_name": "PreToolUse", "tool_name": tool, "tool_input": input}).to_string()
    };
    let bash = |command: &str| payload("Bash", serde_json::json!({"command": command}));
    let read = payload("Read", serde_json::json!({"file_path": "a.txt"}));
    let knobs = |lines: String| std::fs::write(s.at("ops/scripts/guard-config.knobs"), lines).expect("knob file");
    let product = ("CLAUDE_PROJECT_DIR", s.abs("product"));
    let env = [product.clone(), ("GATE_SDK_PROJECT", s.abs("ops"))];
    for (member, knob, call) in [("shell-guard", "GUARD_KIT_CONSUMER_RULES_CMD", &bash("ls")), ("tool-guard", "GUARD_KIT_TOOL_RULES_CMD", &read)] {
        let command = |words: &[&str]| knobs(words.iter().map(|w| format!("{}[] = {}\n", knob, w)).collect());
        for (from, start) in [("ops", "ops"), ("product", "product"), ("free", "ops")] {
            let held = |env: &[(&str, String)]| fire(&s, &s.at(from), &[member], env, call);
            command(&[&own, "--hook", "none"]);
            let f = held(&env);
            assert!(f.code == Some(2) && f.stderr.contains("no such hook member: none"), "{} in {}: {:?} {}{}", member, from, f.code, f.stdout, f.stderr);
            for (words, says) in [
                (["--file", "where"].as_slice(), "started ops".to_string()),
                (&["--file", "rules/where"], "named ops".to_string()),
                (&["--file=where"], format!("started {}", start)),
            ] {
                command(&[&["git", "config"], words, &["--get", "x.note"]].concat());
                let f = held(&env);
                assert!(f.code == Some(0) && f.stdout.contains(&says), "{} in {}, {:?}: {:?} {}{}", member, from, words, f.code, f.stdout, f.stderr);
            }
            let f = held(&env[..1]);
            assert!(!f.stdout.contains("named") && !f.stdout.contains("started"), "{} in {}, none designated: {}", member, from, f.stdout);
        }
    }
    knobs("GUARD_KIT_UNTRUSTED_ROOTS[] = drop\n".to_string());
    let f = fire(&s, &s.at("ops"), &["shell-guard"], &env, &bash("awk 1 drop/in.txt"));
    assert_eq!(f.code, Some(2), "the designated project's own download: {}{}", f.stdout, f.stderr);
}

// spec: guard-kit/SPEC.md §The prior-art advisory — a designation through a link and one on the resolved
// directory hold the same relative members, whichever way the call names its own directory, and a member
// that is itself a link keeps its own name
#[cfg(unix)]
#[test]
fn a_project_designated_through_a_link_holds_its_relative_members() {
    let s = Scratch::new("linked");
    let real = std::fs::canonicalize(&s.0).expect("the resolved scratch dir");
    for name in ["ops/scripts", "ops/drop", "ops/docs", "ops/past", "product", "kept"] {
        std::fs::create_dir_all(real.join(name)).expect("project dirs");
    }
    for name in ["ops", "product"] {
        git_init(&real.join(name));
    }
    std::os::unix::fs::symlink(real.join("ops"), real.join("alias")).expect("a link to the project");
    std::os::unix::fs::symlink(real.join("kept"), real.join("ops/away")).expect("a root that is a link");
    std::fs::write(real.join("ops/drop/in.txt"), "x\n").expect("bundle");
    std::fs::write(real.join("kept/in.txt"), "x\n").expect("bundle");
    std::fs::write(real.join("ops/docs/R.md"), "## Cmd\n\nProcedure: `ops-run`\n").expect("page");
    let rules = "GUARD_KIT_UNTRUSTED_ROOTS[] = drop\nGUARD_KIT_UNTRUSTED_ROOTS[] = away\nGUARD_KIT_PRIOR_ART_ROOTS[] = past\nGUARD_KIT_PRIOR_ART_MAP[zed] = docs/R.md§Cmd\n";
    std::fs::write(real.join("ops/scripts/guard-config.knobs"), rules).expect("knob file");
    let named = |rel: &str| real.join(rel).display().to_string();
    let product = ("CLAUDE_PROJECT_DIR", named("product"));
    for project in ["ops", "alias"] {
        let env = [product.clone(), ("GATE_SDK_PROJECT", named(project))];
        let ask = |member: &str, tool: &str, input: serde_json::Value, cwd: Option<&str>| {
            let mut call = serde_json::json!({"hook_event_name": "PreToolUse", "tool_name": tool, "tool_input": input});
            if let Some(cwd) = cwd {
                call["cwd"] = named(cwd).into();
            }
            fire(&s, &real.join("ops"), &[member], &env, &call.to_string())
        };
        for cwd in [None, Some("ops"), Some(project)] {
            for file in ["drop/in.txt", "away/in.txt"] {
                let shell = ask("shell-guard", "Bash", serde_json::json!({"command": format!("awk 1 {}", file)}), cwd);
                let read = ask("untrusted-read-guard", "Read", serde_json::json!({"file_path": file}), cwd);
                for f in [shell, read] {
                    let root = format!("untrusted root '{}'", file.split('/').next().unwrap_or_default());
                    assert!(f.code == Some(2) && f.stderr.contains(&root), "{} by {}, from {:?}: {:?} {}{}", file, project, cwd, f.code, f.stdout, f.stderr);
                }
            }
            let f = ask("shell-guard", "Bash", serde_json::json!({"command": "cat past/a past/zed-1"}), cwd);
            assert!(f.code == Some(0) && f.stdout.contains("ops-run"), "the note by {}, from {:?}: {}{}", project, cwd, f.stdout, f.stderr);
        }
    }
}

// spec: gate-sdk/SPEC.md §The harness-integration arm — what a hook quotes comes from the project that
// supplies the configuration, the designated one first: neither the page an advisory reads nor the changed
// files a brief lists is the directory's the call stands in
#[test]
fn a_hook_quotes_the_project_s_files_and_never_the_call_s() {
    let s = Scratch::new("quoted");
    let past = s.at("mine/past").display().to_string().replace('\\', "/");
    for name in ["mine", "ops", "theirs", "folder"] {
        let at = s.at(name);
        for dir in ["scripts", "docs", "past", &format!("{}-part/src", name)] {
            std::fs::create_dir_all(at.join(dir)).expect("project dirs");
        }
        std::fs::write(at.join("docs/R.md"), format!("## Cmd\n\nProcedure: `{}-run`\n", name)).expect("page");
        let rules = format!("GUARD_KIT_PRIOR_ART_ROOTS[] = past\nGUARD_KIT_PRIOR_ART_ROOTS[] = {}\nGUARD_KIT_PRIOR_ART_MAP[zed] = docs/R.md§Cmd\n", past);
        std::fs::write(at.join("scripts/guard-config.knobs"), rules).expect("knob file");
        std::fs::write(at.join("scripts/context-config.knobs"), "CONTEXT_KIT_BRIEF_COMPONENT_MARK = src\n").expect("knob file");
        if name != "folder" {
            git_init(&at);
        }
        std::fs::write(at.join(format!("{}-part/src/new", name)), "x\n").expect("a changed file");
    }
    let read = serde_json::json!({"hook_event_name": "PreToolUse", "tool_name": "Bash", "tool_input": {"command": format!("cat {past}/zed-1 {past}/zed-2")}}).to_string();
    let start = r#"{"hook_event_name":"SessionStart","source":"startup"}"#;
    let project = ("CLAUDE_PROJECT_DIR", s.abs("mine"));
    let designated = ("GATE_SDK_PROJECT", s.abs("ops"));
    let no_git = ("PATH", s.abs("free"));
    for (env, page) in [(vec![project.clone()], "mine-run"), (vec![project.clone(), designated], "ops-run")] {
        for (from, git) in [("mine", true), ("theirs", true), ("theirs", false), ("folder", true), ("folder", false)] {
            let env: Vec<_> = env.iter().cloned().chain((!git).then(|| no_git.clone())).collect();
            let f = fire(&s, &s.at(from), &["shell-guard"], &env, &read);
            let quoted: Vec<&str> = ["mine-run", "ops-run", "theirs-run", "folder-run"].into_iter().filter(|p| f.stdout.contains(p)).collect();
            assert_eq!((f.code, quoted), (Some(0), vec![page]), "from {}, git {}: {}{}", from, git, f.stdout, f.stderr);
        }
    }
    for from in ["mine", "theirs", "folder"] {
        let f = fire(&s, &s.at(from), &["session-context"], std::slice::from_ref(&project), start);
        assert!(f.stdout.contains("mine-part") && !f.stdout.contains("theirs-part"), "the brief from {}: {}{}", from, f.stdout, f.stderr);
    }
}

// spec: guard-kit/SPEC.md §The generic ruleset — the checkout a call runs in is told off the disk where git
// is absent, refuses it or answers another work tree
#[test]
fn a_delete_of_the_checkout_is_refused_where_git_answers_nothing() {
    let s = Scratch::new("checkout");
    let slashed = |rel: &str| s.at(rel).display().to_string().replace('\\', "/");
    let git = |at: &str, args: &[&str]| {
        let ok = common::without_git_env("git").arg("-C").arg(s.at(at)).args(args).status().is_ok_and(|s| s.success());
        assert!(ok, "git {:?} failed", args);
    };
    for name in ["repo", "lost"] {
        std::fs::create_dir_all(s.at(name).join("sub")).expect("repository dirs");
        git_init(&s.at(name));
    }
    git("repo", &["-c", "user.name=t", "-c", "user.email=t@example.invalid", "commit", "-q", "--allow-empty", "-m", "x"]);
    git("repo", &["worktree", "add", "-q", "--detach", &slashed("linked")]);
    git("lost", &["config", "core.worktree", &slashed("no-such-tree")]);
    let delete = |path: &str| {
        serde_json::json!({"hook_event_name": "PreToolUse", "tool_name": "Bash", "tool_input": {"command": format!("rm -rf {}", path)}}).to_string()
    };
    let refused = |f: &Fired, case: &str| {
        assert!(f.code == Some(2) && f.stderr.contains("the checkout this call runs in"), "{}: {:?} {}{}", case, f.code, f.stdout, f.stderr);
    };
    let absent = ("PATH", s.abs("free"));
    let foreign = ("GIT_TEST_ASSUME_DIFFERENT_OWNER", "1".to_string());
    let none = ("GIT_TERMINAL_PROMPT", "0".to_string());
    for (case, from, project, git, path) in [
        ("no git", "repo", "repo", &absent, slashed("repo")),
        ("no git, above a subdirectory", "repo/sub", "repo", &absent, "..".to_string()),
        ("no git, spelled through a subdirectory", "repo/sub", "repo", &absent, slashed("repo/sub/..")),
        ("no git, a linked tree", "linked", "linked", &absent, slashed("linked")),
        ("an owner git refuses", "repo", "repo", &foreign, slashed("repo")),
        ("an owner git refuses, a linked tree", "linked", "linked", &foreign, slashed("linked")),
        ("a work tree that is not there", "lost", "lost", &none, slashed("lost")),
    ] {
        let env = [("CLAUDE_PROJECT_DIR", s.abs(project)), git.clone()];
        refused(&fire(&s, &s.at(from), &["shell-guard"], &env, &delete(&path)), case);
    }
    let env = [("CLAUDE_PROJECT_DIR", s.abs("repo")), absent.clone()];
    let f = fire(&s, &s.at("repo"), &["shell-guard"], &env, &delete("sub"));
    assert_eq!(f.code, Some(0), "a directory inside it: {}{}", f.stdout, f.stderr);
    #[cfg(unix)]
    {
        let gone = s.abs("repo/gone");
        std::fs::create_dir(&gone).expect("the start directory");
        let mut c = common::scrubbed("/bin/sh");
        c.args(["-c", "cd \"$1\" && rmdir \"$1\" && exec \"$0\" --hook shell-guard", BIN, &gone]);
        c.env("GIT_CEILING_DIRECTORIES", &s.0).env("HOME", s.at("home")).env("CLAUDE_PROJECT_DIR", s.at("repo"));
        c.stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped());
        let payload = delete(&slashed("repo")).replacen('{', &format!("{{\"cwd\":\"{}\",", gone), 1);
        refused(&finish(c, &payload), "a start directory since deleted");
    }
}

// spec: gate-sdk/SPEC.md §The harness-integration arm — a project the harness names relative is none: the
// call's own directory would answer it
#[test]
fn a_relative_project_directory_declines_wherever_the_call_is_made() {
    let s = Scratch::new("relative");
    std::fs::create_dir_all(s.at("repo/sub")).expect("repository dirs");
    git_init(&s.at("repo"));
    let push = r#"{"hook_event_name":"PreToolUse","tool_name":"Bash","tool_input":{"command":"git push --force"}}"#;
    for from in ["repo", "repo/sub", "free"] {
        for named in [".", "..", "sub"] {
            let f = fire(&s, &s.at(from), &["shell-guard"], &[("CLAUDE_PROJECT_DIR", named.to_string())], push);
            assert_eq!(f.code, Some(0), "{} from {}: {}", named, from, f.stderr);
            assert!(f.stdout.contains("systemMessage") && f.stdout.contains("relative path"), "{} from {}: {}", named, from, f.stdout);
            assert!(f.stderr.contains(&format!("CLAUDE_PROJECT_DIR names '{}'", named)), "{} from {}: {}", named, from, f.stderr);
        }
        let f = fire(&s, &s.at(from), &["shell-guard"], &[("CLAUDE_PROJECT_DIR", s.abs("repo"))], push);
        assert_eq!(f.code, Some(2), "named absolute, from {}: {}", from, f.stderr);
    }
}
