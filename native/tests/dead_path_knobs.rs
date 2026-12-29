// spec: gate-sdk/SPEC.md §The knob file — every path knob whose value names nothing, run through the
// gates that declare it; the roster and each row's word are read from the knob tables

mod common;

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use std::process::Stdio;

const BIN: &str = env!("CARGO_BIN_EXE_checkwright-gates");

const DEAD: &str = "no-such-dir/absent.none";
const DEAD_GLOB: &str = "no-such-dir/*.none";

// spec: gate-sdk/SPEC.md §The knob file — a row no gate declares, or no gate can be driven to read,
// with its reader
const READ_ELSEWHERE: &[(&str, &str)] = &[
    ("CONTEXT_KIT_BRIEF_FOOTER_FILE", "the session brief"),
    ("CONTEXT_KIT_BRIEF_NUDGES", "the session brief"),
    ("CONTEXT_KIT_COMPACT_SPELLINGS_FILE", "the session brief"),
    ("CONTEXT_KIT_PUB_LANG_DIR", "doctor"),
    ("DRIFT_KIT_QUEUE_FILE", "the drift reports"),
    ("DRIFT_KIT_PRICE_TABLE", "the usage arms"),
    ("DRIFT_KIT_AGENT_DIR", "the usage arms"),
    ("DRIFT_KIT_KPI_DIRS", "the KPI arms"),
    ("CONTEXT_KIT_GROWTH_PATHS", "the always-loaded growth arm"),
    ("LIFECYCLE_KIT_RULING_CITERS", "the ruling-staleness arm"),
    ("LIFECYCLE_KIT_BOUNDARY_REQUIRE", "the boundary entry, which writes state; lifecycle-kit's smoke holds its refusal"),
    ("GATE_SDK_PAYLOAD_RECIPES", "the installer packer"),
    ("GATE_SDK_PAYLOAD_NOTES", "the installer packer"),
];

// spec: gate-sdk/SPEC.md §The knob file — the lines a knob's kit config is malformed without, or its
// gate reads nothing without
const BESIDE: &[(&str, &[&str])] = &[
    ("CANON_KIT_COMMAND_LIVENESS_GLOBS", &["CANON_KIT_COMMAND_LIVENESS_PATH = multi"]),
    ("CANON_KIT_REACH_GLOBS", &["CANON_KIT_REACH_ROOTS[] = a.txt"]),
    ("CANON_KIT_RESTATEMENT_SOURCES", &["CANON_KIT_RESTATEMENT_PAGES[] = k"]),
    ("CANON_KIT_RULE_ID_FAMILY_DECLARE_GLOBS", FAMILY),
    ("CANON_KIT_RULE_ID_FAMILY_SPEC_GLOBS", FAMILY),
    ("DOCTRINE_KIT_DIRECTION_GLOBS", &["DOCTRINE_KIT_DIRECTION_CLASS_RE[] = x"]),
];

const FAMILY: &[&str] = &[
    "CANON_KIT_RULE_ID_DECLARES[k] = ^(z)",
    "CANON_KIT_RULE_ID_CITES[k] = (y)",
    "CANON_KIT_RULE_ID_DECLARE_GLOBS[] = a.txt",
    "CANON_KIT_RULE_ID_SPEC_GLOBS[] = a.txt",
];

// spec: gate-sdk/SPEC.md §The knob file — the gates whose own reader answers a set pattern another
// exit than the unset knob, each with words that reader says
const READER_MOVES: &[(&str, &str, &str)] = &[
    ("CANON_KIT_REACH_GLOBS", "check-doc-reach", "matches no tracked file"),
    ("DOCTRINE_KIT_DIRECTION_GLOBS", "check-direction-entries", "DIRECTION-ENTRIES: clean (0 file(s) walked"),
    ("GATE_SDK_PIPEFAIL_PATHS", "check-pipefail-readers", "no shell file or directory at"),
    ("GATE_SDK_SCRIPT_FILES", "check-script-preflight", "no script rules file at"),
    ("LIFECYCLE_KIT_AUDIT_FINDINGS_GLOBS", "check-audit-findings", "LIFECYCLE_KIT_AUDIT_ROSTER_FILE is empty"),
];

// spec: gate-sdk/SPEC.md §The knob file — a row whose reader refuses: the argv that reads it in this
// tree and the lines set beside it
const REFUSED_BY: &[(&str, &[&str], &[&str])] = &[
    ("CANON_KIT_COMMAND_LIVENESS_SCRIPT_DIRS", &["check-command-liveness"], &[]),
    ("CANON_KIT_COMMAND_LIVENESS_VERBS_FILE", &["check-command-liveness"], &["CANON_KIT_COMMAND_LIVENESS_GLOBS[] = README.md"]),
    ("CANON_KIT_ENFORCEMENT_CATALOGS", &["check-restatement-patterns"], &[]),
    ("CANON_KIT_GLOSSARY_FILE", &["check-surface-duplication"], &[]),
    ("CANON_KIT_PAGE_LENGTH_CEILING_FILE", &["check-docs-page-length"], &[]),
    ("CANON_KIT_PROSE_BOUND_CEILING_FILE", &["check-prose-bounds"], &[]),
    ("CANON_KIT_SUPERSESSION_FILE", &["check-supersession"], &[]),
    ("CONTEXT_KIT_BREVITY_FILE", &["check-brevity"], &[]),
    ("CONTEXT_KIT_CARRY_FILE", &["check-context-load"], &[]),
    ("CONTEXT_KIT_CEILING_FILE", &["check-surface-ratchet"], &[]),
    ("CONTEXT_KIT_FOOTPRINT_FILE", &["check-footprint-fresh"], &[]),
    ("CONTEXT_KIT_SETTINGS_FILE", &["check-settings-paths"], &[]),
    ("CONTEXT_KIT_SURFACES", &["check-value-rollup-fresh"], &[]),
    ("DELEGATION_KIT_AGENT_DIR", &["check-agent-tier-explicit"], &[]),
    ("DELEGATION_KIT_CLAUSE_TARGETS", &["check-delegation-clauses"], &[]),
    ("DOCTRINE_KIT_AGENT_FILE", &["check-doctrine-registration"], &[]),
    ("DOCTRINE_KIT_DOCTRINE_FILE", &["check-doctrine-registration"], &[]),
    ("DRIFT_KIT_CLAUSE_TARGETS", &["check-drift-clauses"], &[]),
    ("DRIFT_KIT_KPIS_FILE", &["check-value-rollup-fresh"], &[]),
    ("EVIDENCE_KIT_BASELINE_FILE", &["check-evidence-baseline"], &[]),
    ("EVIDENCE_KIT_MANIFEST_FILE", &["check-evidence-manifest"], &[]),
    ("EVIDENCE_KIT_RUNNER_DOC", &["check-battery-roster"], &[]),
    ("GATE_SDK_CLAUSE_TARGETS", &["check-gate-sdk-clauses"], &["GATE_SDK_PRACTICES_FILE = README.md"]),
    ("GATE_SDK_COMMIT_MSG_RECORDS", &["check-commit-subject"], &[]),
    ("GATE_SDK_CONFIG_DECLARED", &["check-config-surface"], &[]),
    ("GATE_SDK_CONFIG_RETIRING", &["check-config-surface"], &[]),
    ("GATE_SDK_DOCKERFILES", &["check-action-pinning"], &[]),
    ("GATE_SDK_ENFORCEMENT_FILE", &["check-enforcement-fresh"], &[]),
    ("GATE_SDK_ENFORCE_SCAN_DIR", &["check-value-rollup-fresh"], &[]),
    ("GATE_SDK_EXEC_WRITE_HELPERS", &["check-exec-write"], &["GATE_SDK_EXEC_WRITE_PATHS = native/src/*.rs"]),
    ("GATE_SDK_GRAPH_ARTIFACT", &["check-graph"], &[]),
    ("GATE_SDK_HOOK_PAGES_DIR", &["check-hook-knobs-fresh"], &[]),
    ("GATE_SDK_INSTALL_DOCS", &["check-install-toolchain"], &[]),
    ("GATE_SDK_KIT_DIRS", &["check-manifest-count"], &[]),
    ("GATE_SDK_LEFTOVER_ROOTS", &["check-leftover-files"], &[]),
    ("GATE_SDK_MARKED_BLOCKS", &["check-marked-block-fresh"], &[]),
    ("GATE_SDK_MSG_PATTERN_FILES", &["check-commit-msg", "LICENSE"], &[]),
    (
        "GATE_SDK_NATIVE_RUNNERS_FILE",
        &["--emit", "shipped-roster", "--jobs", "LICENSE", "--releases", "LICENSE", "--version", "1.2.3", "--stalled-after", "1", "--out", DEAD],
        &[],
    ),
    ("GATE_SDK_PAYLOAD_LICENSE", &["check-plugin-parity"], &[]),
    ("GATE_SDK_PIPEFAIL_BASELINE", &["check-pipefail-readers"], &["GATE_SDK_PIPEFAIL_PATHS = scripts"]),
    ("GATE_SDK_PRACTICES_FILE", &["check-gate-sdk-clauses"], &["GATE_SDK_CLAUSE_TARGETS[] = README.md"]),
    ("GATE_SDK_PROJECTION_ROSTER", &["check-projection-roster"], &[]),
    ("GATE_SDK_REGISTRY_DOC", &["check-kit-registration"], &[]),
    ("GATE_SDK_RELEASES_PAGE", &["check-release-table-fresh"], &[]),
    ("GATE_SDK_RELEASE_POSTS_DIR", &["check-release-bump"], &[]),
    ("GATE_SDK_RUNNER_DOC", &["check-kit-registration"], &[]),
    ("GATE_SDK_SCRIPT_RULES", &["check-script-preflight"], &[]),
    ("GATE_SDK_STRINGS_FILES", &["check-binary-strings"], &[]),
    ("GATE_SDK_TOOL_LEXICONS", &["check-tree-terms"], &[]),
    ("GATE_SDK_TREE_TERMS_PATTERN_FILES", &["check-tree-terms"], &[]),
    ("GUARD_KIT_CONSUMER_CASES", GUARD_TABLES, &[]),
    ("GUARD_KIT_CONSUMER_VARIANT_LIMITS", GUARD_TABLES, &[]),
    ("GUARD_KIT_TOOL_CASES", GUARD_TABLES, &[]),
    ("LIFECYCLE_KIT_FINDING_LEDGER_FILE", &["check-finding-classes"], &[]),
    ("LIFECYCLE_KIT_LESSON_EVIDENCE_FILE", &["check-merge-attrs"], &[]),
    ("LIFECYCLE_KIT_RULING_RECORD", &["check-authority-claim"], &[]),
    ("LIFECYCLE_KIT_SKILLS_DIR", &["check-stage-skill-coverage"], &[]),
    ("LIFECYCLE_KIT_STAGE_CONTRACT_FRAME", &["--emit", "stage-contract", "build"], &[]),
    ("LIFECYCLE_KIT_STAGE_CONTRACT_SWEEP_FRAME", &["--emit", "stage-contract", "build", "--mode", "sweep"], &[]),
    ("LIFECYCLE_KIT_STATE_FILE", &["check-merge-attrs"], &[]),
    ("QUEUE_KIT_ROADMAP_FILE", &["check-roadmap-fresh"], &[]),
    ("SITE_KIT_CNAME", &["check-docs-cname-parity"], &[]),
    ("SITE_KIT_DOCS_DIR", &["check-docs-nav-reachable"], &[]),
    ("SITE_KIT_HIGHLIGHT_TOKENS", &["check-docs-highlight-coverage"], &[]),
    ("SITE_KIT_RELEASE_NOTES_DIR", &["check-docs-since"], &[]),
];

// spec: guard-kit/SPEC.md §Testing — the kit's own eight tables cut to one row, so the consumer's are
// reached at once
const GUARD_TABLES: &[&str] = &["--run-guard-tests", ONE_ROW, NO_ROW, NO_ROW, NO_ROW, NO_ROW, NO_ROW, NO_ROW, NO_ROW];
const ONE_ROW: &str = "@one-row@";
const NO_ROW: &str = "@no-row@";

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Word {
    Input,
    Reported,
    Corpus,
    ReaderRefuses,
}

const WORDS: &[(&str, Word)] = &[
    (".input()", Word::Input),
    (".reported()", Word::Reported),
    (".corpus()", Word::Corpus),
    (".reader_refuses()", Word::ReaderRefuses),
];

fn source(rel: &str) -> String {
    let at = Path::new(env!("CARGO_MANIFEST_DIR")).join("src").join(rel);
    std::fs::read_to_string(&at).unwrap_or_else(|e| panic!("cannot read {}: {}", at.display(), e))
}

// spec: gate-sdk/SPEC.md §The knob file — a row's name is a literal, or a gate module's constant
fn row_name(argument: &str) -> String {
    let argument = argument.trim_start();
    if let Some(rest) = argument.strip_prefix('"') {
        return rest.split('"').next().unwrap_or_default().to_string();
    }
    let path = argument.split([',', ')']).next().unwrap_or_default().trim();
    let mut parts = path.rsplit("::");
    let (name, module) = (parts.next().unwrap_or_default(), parts.next().unwrap_or_default());
    let rel = if path.contains("::gates::") { format!("gates/{}.rs", module) } else { format!("{}.rs", module) };
    let text = source(&rel);
    let decl = format!("const {}: &str = \"", name);
    let (_, value) = text.split_once(&decl).unwrap_or_else(|| panic!("{} names no string constant in {}", path, rel));
    value.split('"').next().unwrap_or_default().to_string()
}

fn rows_by<T>(says: impl Fn(&str) -> Option<T>) -> BTreeMap<String, T> {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("src/knobs");
    let mut out = BTreeMap::new();
    for entry in std::fs::read_dir(&dir).expect("cannot list the knob tables") {
        let file = entry.expect("cannot read a knob table's name").file_name().to_string_lossy().into_owned();
        if file == "mod.rs" || file == "dead_path.rs" {
            continue;
        }
        for chunk in source(&format!("knobs/{}", file)).split("Row::").skip(1) {
            let Some(said) = says(chunk) else { continue };
            let (_, argument) = chunk.split_once('(').expect("a row opens its arguments");
            out.insert(row_name(argument), said);
        }
    }
    assert!(!out.is_empty(), "no knob table row says what its path names");
    out
}

fn worded() -> BTreeMap<String, Word> {
    rows_by(|chunk| WORDS.iter().find(|(call, _)| chunk.contains(call)).map(|(_, word)| *word))
}

fn of(rows: &BTreeMap<String, Word>, words: &[Word]) -> BTreeSet<String> {
    rows.iter().filter(|(_, w)| words.contains(w)).map(|(n, _)| n.clone()).collect()
}

fn printed(args: &[&str]) -> Vec<String> {
    let out = common::scrubbed(BIN).args(args).output().expect("cannot run the binary under test");
    assert!(out.status.success(), "{:?} exited {:?}", args, out.status.code());
    String::from_utf8_lossy(&out.stdout).lines().map(str::to_string).collect()
}

fn gates() -> Vec<String> {
    printed(&["--list"]).iter().filter_map(|l| l.split('\t').next()).filter(|n| !n.is_empty()).map(str::to_string).collect()
}

fn shapes() -> BTreeMap<String, String> {
    printed(&["--emit", "knob-roster"])
        .iter()
        .filter_map(|l| {
            let mut cols = l.split('\t');
            Some((cols.next()?.to_string(), cols.next()?.to_string()))
        })
        .collect()
}

fn prefix(knob: &str) -> String {
    if knob.starts_with("GATE_SDK_") {
        return "GATE_SDK".to_string();
    }
    format!("{}_KIT", knob.split_once("_KIT_").unwrap_or_else(|| panic!("{} names no kit", knob)).0)
}

// spec: gate-sdk/SPEC.md §The knob file — the tracked file a knob is set in, by its kit's name
fn knob_file(knob: &str) -> String {
    let kit = prefix(knob).to_lowercase().replace("gate_sdk", "gate-sdk").replace("_kit", "");
    format!("scripts/{}-config.knobs", kit)
}

fn beside(knob: &str) -> Vec<(String, String)> {
    let lines = BESIDE.iter().find(|(k, _)| *k == knob).map_or(&[][..], |(_, l)| l);
    lines.iter().map(|l| (knob.to_string(), l.to_string())).collect()
}

fn spread<T: Sync, R: Send>(items: &[T], each: impl Fn(&T) -> R + Sync) -> Vec<R> {
    let lanes = std::thread::available_parallelism().map_or(1, |n| n.get()).min(4);
    let share = items.len() / lanes + 1;
    let each = &each;
    std::thread::scope(|s| {
        let held: Vec<_> = items.chunks(share).map(|c| s.spawn(move || c.iter().map(each).collect::<Vec<R>>())).collect();
        held.into_iter().flat_map(|h| h.join().expect("a lane panicked")).collect()
    })
}

// spec: gate-sdk/SPEC.md §The knob file — a packed element is spelled in its row's own packing
fn dead_line(knob: &str, word: Word, shapes: &BTreeMap<String, String>) -> String {
    line_naming(knob, if word == Word::Corpus { DEAD_GLOB } else { DEAD }, shapes)
}

fn line_naming(knob: &str, path: &str, shapes: &BTreeMap<String, String>) -> String {
    let value = match knob {
        "CANON_KIT_LINE_WIDTH" => format!("100 {}", path),
        "CANON_KIT_EMBED_LANGS" => format!("sh|bash,sh|{}", path),
        "GATE_SDK_MARKED_BLOCKS" => format!("{} k a.txt cat a.txt", path),
        _ => path.to_string(),
    };
    match shapes.get(knob).map(String::as_str) {
        Some("scalar") => format!("{} = {}", knob, value),
        Some("indexed") => format!("{}[] = {}", knob, value),
        Some("keyed") if knob.ends_with("CONFIG_RETIRING") => format!("{}[{}] = gate-sdk kv", knob, value),
        Some("keyed") => format!("{}[k] = {}", knob, value),
        other => panic!("--emit knob-roster prints no shape for {}: {:?}", knob, other),
    }
}

struct Scratch(common::scratch::Scratch);

impl Scratch {
    fn new(case: &str) -> Scratch {
        let dir = common::scratch::temp(format!("checkwright-dead-path-{}-{}", case, std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("scripts")).expect("cannot create the scratch repository");
        let scratch = Scratch(dir);
        common::git_init(&scratch.0);
        scratch.write("a.txt", "x\n");
        scratch.write("k", "x\n");
        scratch.track();
        scratch
    }

    fn write(&self, rel: &str, text: &str) {
        let at = self.0.join(rel);
        std::fs::create_dir_all(at.parent().expect("a file under the scratch")).expect("cannot create a scratch dir");
        std::fs::write(at, text).expect("cannot write a scratch file");
    }

    fn track(&self) {
        for args in [&["add", "-A"][..], &["-c", "user.name=t", "-c", "user.email=t@t", "commit", "-qm", "x"][..]] {
            let ok = common::without_git_env("git").args(args).current_dir(&self.0).status().is_ok_and(|s| s.success());
            assert!(ok, "git {:?} failed in {}", args, self.0.display());
        }
    }

    // spec: gate-sdk/SPEC.md §The knob file — the knobs one run sets, each in its kit's tracked file,
    // and none left from the run before
    fn set(&self, lines: &[(String, String)]) {
        let mut files: BTreeMap<String, String> = BTreeMap::new();
        for (knob, line) in lines {
            files.entry(knob_file(knob)).or_default().push_str(&format!("{}\n", line));
        }
        for entry in std::fs::read_dir(self.0.join("scripts")).expect("cannot list the scratch knob files").flatten() {
            if entry.file_name().to_string_lossy().ends_with("-config.knobs") {
                std::fs::remove_file(entry.path()).expect("cannot remove a scratch knob file");
            }
        }
        for (file, text) in files {
            self.write(&file, &text);
        }
    }

    fn run(&self, args: &[&str], payload: Option<&str>) -> (Option<i32>, String) {
        let mut c = common::scrubbed(BIN);
        c.args(args)
            .current_dir(&self.0)
            .stdin(if payload.is_some() { Stdio::piped() } else { Stdio::null() })
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .env("GATE_SDK_TMP_DIR", self.0.join(".tmp"))
            .env("GIT_CEILING_DIRECTORIES", std::env::temp_dir());
        let mut child = c.spawn().expect("cannot run the binary under test");
        if let Some(text) = payload {
            let mut stdin = child.stdin.take().expect("piped stdin");
            if let Err(e) = std::io::Write::write_all(&mut stdin, text.as_bytes()) {
                assert_eq!(e.kind(), std::io::ErrorKind::BrokenPipe, "payload: {}", e);
            }
        }
        let out = child.wait_with_output().expect("cannot await the binary under test");
        (out.status.code(), format!("{}{}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr)))
    }
}

fn dead_lines(rows: &BTreeMap<String, Word>, words: &[Word]) -> Vec<(String, String)> {
    let shapes = shapes();
    rows.iter().filter(|(_, w)| words.contains(w)).map(|(n, w)| (n.clone(), dead_line(n, *w, &shapes))).collect()
}

// spec: gate-sdk/SPEC.md §The knob file — the knobs a run's own lines say name nothing, each line
// opening with `lead`
fn said(text: &str, lead: &str) -> BTreeSet<String> {
    text.lines()
        .filter_map(|l| l.strip_prefix(lead))
        .filter(|l| l.contains(" names nothing on disk: ") || l.contains(" matches no file: ") || l.contains(" matches no file at all: "))
        .filter_map(|l| l.split(' ').next())
        .map(str::to_string)
        .collect()
}

fn elsewhere(rows: &BTreeMap<String, Word>, words: &[Word]) -> BTreeSet<String> {
    let held: BTreeSet<String> = READ_ELSEWHERE.iter().map(|(n, _)| n.to_string()).collect();
    let stray: Vec<&String> = held.iter().filter(|n| !rows.contains_key(*n)).collect();
    assert!(stray.is_empty(), "READ_ELSEWHERE names a row that says nothing of its path: {:?}", stray);
    held.intersection(&of(rows, words)).cloned().collect()
}

#[test]
fn every_dead_input_stops_the_gates_that_declare_it() {
    let rows = worded();
    let scratch = Scratch::new("input");
    scratch.set(&dead_lines(&rows, &[Word::Input]));
    let ran = spread(&gates(), |gate| {
        let (code, text) = scratch.run(&[gate], None);
        let named = said(&text, &format!("{}: ", gate));
        let refused = code == Some(2) && text.contains("(set in scripts/") && text.contains("  help: ");
        let wrong = (!named.is_empty() && !refused).then(|| format!("{} exited {:?}: {}", gate, code, text));
        (named, wrong)
    });
    let wrong: Vec<&String> = ran.iter().filter_map(|(_, w)| w.as_ref()).collect();
    assert!(wrong.is_empty(), "a dead input named with no refusal: {:#?}", wrong);
    let held: BTreeSet<String> = ran.into_iter().flat_map(|(n, _)| n).collect();
    let owed = &of(&rows, &[Word::Input]) - &elsewhere(&rows, &[Word::Input]);
    assert_eq!(held, owed, "the inputs some gate refuses (left) are the input rows less READ_ELSEWHERE (right)");
}

// spec: gate-sdk/SPEC.md §The knob file — a value shaped as a glob that matches a file on disk names
// one only for a row whose readers expand it
#[test]
fn a_glob_shaped_input_is_dead_unless_its_readers_expand_it() {
    const MATCHES: &str = "scr?pts";
    let rows = worded();
    let expanding: BTreeSet<String> = rows_by(|chunk| chunk.contains(".expands_globs()").then_some(())).into_keys().collect();
    let shapes = shapes();
    let scratch = Scratch::new("glob");
    let inputs = of(&rows, &[Word::Input]);
    scratch.set(&inputs.iter().map(|n| (n.clone(), line_naming(n, MATCHES, &shapes))).collect::<Vec<_>>());
    let ran = spread(&gates(), |gate| said(&scratch.run(&[gate], None).1, &format!("{}: ", gate)));
    let held: BTreeSet<String> = ran.into_iter().flatten().collect();
    let owed = &(&inputs - &elsewhere(&rows, &[Word::Input])) - &expanding;
    assert_eq!(held, owed, "the inputs refused with a glob-shaped value (left) are those no reader expands (right)");
}

const QUEUE: &str = "GATE_SDK_QUEUE_FILE";
const QUEUE_TAKERS: &[&str] = &["CANON_KIT_QUEUE_FILE", "EVIDENCE_KIT_QUEUE_FILE", "LIFECYCLE_KIT_QUEUE_FILE", "QUEUE_KIT_QUEUE_FILE"];

// spec: gate-sdk/SPEC.md §The knob file — a value taken whole from a set knob is judged by the taking
// row's own word and named by the knob the consumer wrote
#[test]
fn an_inherited_value_is_judged_as_a_written_one_and_names_the_knob_written() {
    let scratch = Scratch::new("inherited");
    let every = gates();
    let runs = |knobs: &[&str]| {
        scratch.set(&knobs.iter().map(|k| (k.to_string(), format!("{} = {}", k, DEAD))).collect::<Vec<_>>());
        spread(&every, |gate| {
            let (code, text) = scratch.run(&[gate], None);
            let named = &said(&text, &format!("{}: ", gate)) | &said(&text, &format!("note: {}: ", gate));
            (code, named, text)
        })
    };
    let (unset, written, inherited) = (runs(&[]), runs(QUEUE_TAKERS), runs(&[QUEUE]));
    let only: BTreeSet<String> = [QUEUE.to_string()].into();
    let mut judged = 0;
    let mut wrong = Vec::new();
    for (i, gate) in every.iter().enumerate() {
        let ((_, none, _), (code, direct, _), (moved, taken, text)) = (&unset[i], &written[i], &inherited[i]);
        if !none.is_empty() {
            wrong.push(format!("{} speaks of {:?} in a tree that sets nothing", gate, none));
        }
        if direct.is_empty() {
            continue;
        }
        judged += 1;
        let lines = text.lines().filter(|l| l.contains(QUEUE) && l.contains(DEAD)).count();
        let refusal = format!("{}: {} names nothing on disk: {} (set in scripts/gate-sdk-config.knobs)", gate, QUEUE, DEAD);
        if taken != &only || code != moved || lines != 1 || (text.contains("(set in ") && !text.contains(&refusal)) {
            wrong.push(format!("{} exited {:?} for the written value and {:?} for the inherited one: {}", gate, code, moved, text));
        }
    }
    assert!(wrong.is_empty(), "{:#?}", wrong);
    assert!(judged > 0, "no gate reads a queue file it takes from {}", QUEUE);
}

// spec: installer/SPEC.md §doctor — one line per set path that names nothing, an inherited one under
// the knob the consumer wrote, and none of them moving the exit
#[test]
fn doctor_lists_each_dead_path_once_by_the_knob_the_consumer_wrote() {
    let scratch = Scratch::new("doctor");
    scratch.write("scripts/gates.list", "");
    scratch.write(
        "checkwright.lock",
        r#"{"schema":"checkwright-lock v1","version":"1.0.0","profile":"core","kits":["gate-sdk"],"files":{"scripts/gates.list":"h"}}"#,
    );
    let listed = || {
        let (code, text) = scratch.run(&["--doctor"], None);
        assert!(text.contains("\ninstalled\n"), "doctor read no install: {}", text);
        let lines: Vec<String> =
            text.lines().map(str::trim).filter(|l| l.starts_with("dead path") || l.starts_with("unmatched")).map(str::to_string).collect();
        (code, lines)
    };
    scratch.set(&[]);
    let (clean, none) = listed();
    assert!(none.is_empty(), "a tree that sets nothing lists {:?}", none);
    let line = |knob: &str, line: &str| (knob.to_string(), line.to_string());
    scratch.set(&[
        line(QUEUE, "GATE_SDK_QUEUE_FILE = gone/queue.md"),
        line("GATE_SDK_DENY_TERMS", "GATE_SDK_DENY_TERMS = scripts/gate?.list a.txt"),
        line("GATE_SDK_LINT_EXTRA_DIRS", "GATE_SDK_LINT_EXTRA_DIRS = scr?pts"),
        line("GATE_SDK_SCRIPT_FILES", "GATE_SDK_SCRIPT_FILES = gone/*.sh a.*"),
        line("CANON_KIT_DELTA_BASE_DIR", "CANON_KIT_DELTA_BASE_DIR = gone/specs"),
    ]);
    let (code, mut lines) = listed();
    lines.sort();
    assert_eq!(
        lines,
        [
            "dead path    GATE_SDK_DENY_TERMS names nothing on disk: scripts/gate?.list",
            "dead path    GATE_SDK_QUEUE_FILE names nothing on disk: gone/queue.md",
            "unmatched    CANON_KIT_DELTA_BASE_DIR names nothing on disk: gone/specs",
            "unmatched    GATE_SDK_SCRIPT_FILES matches no file: gone/*.sh",
        ]
    );
    assert_eq!(code, clean, "doctor's exit with dead paths set (left) and with none (right)");
}

#[test]
fn a_dead_pattern_or_reported_input_is_noted_and_moves_no_exit() {
    const WORDED: &[Word] = &[Word::Corpus, Word::Reported];
    let rows = worded();
    let shapes = shapes();
    let whole = Scratch::new("noted");
    let mut lines = dead_lines(&rows, WORDED);
    for (knob, _) in BESIDE {
        lines.extend(beside(knob).into_iter().filter(|(_, l)| !lines.iter().any(|(_, held)| held == l)).collect::<Vec<_>>());
    }
    whole.set(&lines);
    let mut pairs: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for (gate, named) in spread(&gates(), |g| (g.clone(), said(&whole.run(&[g], None).1, &format!("note: {}: ", g)))) {
        for knob in named {
            pairs.entry(knob).or_default().push(gate.clone());
        }
    }
    let held: BTreeSet<String> = pairs.keys().cloned().collect();
    let owed = &of(&rows, WORDED) - &elsewhere(&rows, WORDED);
    assert_eq!(held, owed, "the rows some gate notes (left) are the pattern and reported rows less READ_ELSEWHERE (right)");

    let pairs: Vec<(String, Vec<String>)> = pairs.into_iter().collect();
    let moved: Vec<String> = spread(&pairs, |(knob, gates)| {
        let scratch = Scratch::new(knob);
        let mut wrong = Vec::new();
        scratch.set(&beside(knob));
        let before: Vec<Option<i32>> = gates.iter().map(|g| scratch.run(&[g], None).0).collect();
        let mut lines = beside(knob);
        lines.push((knob.clone(), dead_line(knob, rows[knob], &shapes)));
        scratch.set(&lines);
        for (gate, was) in gates.iter().zip(before) {
            let (code, text) = scratch.run(&[gate], None);
            if !said(&text, &format!("note: {}: ", gate)).contains(knob) {
                wrong.push(format!("{} says nothing of {}: {}", gate, knob, text));
            }
            match READER_MOVES.iter().find(|(k, g, _)| k == knob && g == gate) {
                Some((_, _, words)) if code == was || !text.contains(words) => {
                    wrong.push(format!("{} with {} is on READER_MOVES and exited {:?} after {:?}: {}", gate, knob, code, was, text))
                }
                None if code != was => wrong.push(format!("{} with {} exited {:?} after {:?}: {}", gate, knob, code, was, text)),
                _ => {}
            }
        }
        wrong
    })
    .into_iter()
    .flatten()
    .collect();
    assert!(moved.is_empty(), "{:#?}", moved);
    let stale: Vec<_> = READER_MOVES.iter().filter(|(k, g, _)| !pairs.iter().any(|(p, gs)| p == k && gs.iter().any(|x| x == g))).collect();
    assert!(stale.is_empty(), "READER_MOVES names a gate that declares no such knob: {:?}", stale);
}

// spec: gate-sdk/SPEC.md §lib/test-hermetic.sh — every kit's gitignored overlay is pinned to a file
// of this case's own, so a seat's local knobs never reach it
#[test]
fn every_row_whose_reader_refuses_names_an_argv_that_does() {
    let rows = worded();
    let shapes = shapes();
    let listed: BTreeSet<String> = REFUSED_BY.iter().map(|(k, _, _)| k.to_string()).collect();
    let owed = &of(&rows, &[Word::ReaderRefuses]) - &elsewhere(&rows, &[Word::ReaderRefuses]);
    assert_eq!(listed, owed, "REFUSED_BY (left) carries each row whose reader refuses, less READ_ELSEWHERE (right)");
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).parent().expect("the crate sits under the repository");
    let prefixes: BTreeSet<String> = shapes.keys().map(|n| prefix(n)).collect();
    let scratch = Scratch::new("reader");
    scratch.write("empty.knobs", "");
    scratch.write("no-row.tsv", "# none\n");
    scratch.write("one-row.tsv", "fallthrough\tgit status\n");
    let at = |rel: &str| scratch.0.join(rel).display().to_string();
    let wrong: Vec<String> = spread(REFUSED_BY, |(knob, argv, beside)| {
        let overlay = format!("{}.knobs", knob);
        let lines: String = beside.iter().map(|l| format!("{}\n", l)).collect();
        scratch.write(&overlay, &format!("{}\n{}", dead_line(knob, rows[*knob], &shapes), lines));
        let mut c = common::scrubbed(BIN);
        for a in argv.iter() {
            match *a {
                ONE_ROW => c.arg(at("one-row.tsv")),
                NO_ROW => c.arg(at("no-row.tsv")),
                other => c.arg(other),
            };
        }
        for p in &prefixes {
            c.env(format!("{}_LOCAL_KNOB_FILE", p), at(if *p == prefix(knob) { &overlay } else { "empty.knobs" }));
        }
        let out = c.current_dir(root).stdin(Stdio::null()).output().expect("cannot run the binary under test");
        let text = format!("{}{}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr));
        let refused = !out.status.success() && (text.contains(DEAD) || (text.contains(knob) && !text.contains("malformed")));
        (!refused).then(|| format!("{:?} with {} dead exited {:?}: {}", argv, knob, out.status.code(), text))
    })
    .into_iter()
    .flatten()
    .collect();
    assert!(wrong.is_empty(), "{:#?}", wrong);
}

// spec: gate-sdk/SPEC.md §The knob file — the refusal is a gate's alone: the shell guard answers a
// command as it did, whatever the knobs name
#[test]
fn a_dead_input_blocks_no_command() {
    let rows = worded();
    let scratch = Scratch::new("guard");
    let answers = || {
        ["git status", "cd a && git status"].map(|command| {
            let payload = format!(
                r#"{{"session_id":"s","hook_event_name":"PreToolUse","tool_name":"Bash","tool_input":{{"command":"{}"}}}}"#,
                command
            );
            scratch.run(&["--hook", "shell-guard"], Some(&payload))
        })
    };
    let before = answers();
    assert_eq!(before.each_ref().map(|(code, _)| *code), [Some(0), Some(2)], "{:?}", before);
    scratch.set(&dead_lines(&rows, &[Word::Input]));
    assert_eq!(answers(), before, "the guard's answers with every input dead (left) and with none set (right)");
}
