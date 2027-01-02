// spec: guard-kit/SPEC.md §Testing — the decision-table runner, an `Arm::Run` member:
// its contract is a four-valued exit — 0 clean, 1 a verdict mismatch, 2 a harness refusal, 3 an
// unreadable input or a tool error — which `Arm::Emit` collapses to 0, 2 or 3.
// spec: gate-sdk/SPEC.md §The non-gate arm — an arm table member rather than a hardcoded
// top-level flag, because the member is configured: it needs the vendored guard-kit root.
use crate::exit::{self, Fault};
use crate::hook::binding::{PROJECT_DIR_VAR, TOOL_BASH, TOOL_POWERSHELL};
use crate::proc;
use crate::programs;
use crate::walk;
use std::path::Path;

// spec: guard-kit/SPEC.md §Testing — the declared roster and its omissions are ruled there.
pub const KNOBS: &[&str] = &[
    "GATE_SDK_KIT_DIRS",
    "GATE_SDK_RUN_SCRATCH_DIR",
    "GUARD_KIT_CONSUMER_RULES_CMD",
    "GUARD_KIT_CONSUMER_CASES",
    TOOL_CMD_KNOB,
    TOOL_CASES_KNOB,
];

const CASES_KNOB: &str = "GUARD_KIT_CONSUMER_CASES";
const TOOL_CMD_KNOB: &str = "GUARD_KIT_TOOL_RULES_CMD";
const TOOL_CASES_KNOB: &str = "GUARD_KIT_TOOL_CASES";

// spec: guard-kit/SPEC.md §Testing — the knob file every row of the kit's table runs under, and the line
// `strict` adds
const KNOB_FILE: &str = "GUARD_KIT_KNOB_FILE";
const ROW_KNOBS: &str = concat!(
    "GUARD_KIT_UNTRUSTED_ROOTS[] = @BASE@/downloads\n",
    "GUARD_KIT_RO_BINS[] = cat\n",
    "GUARD_KIT_RO_BINS[] = find\n",
    "GUARD_KIT_RO_BINS[] = grep\n",
    "GUARD_KIT_RO_BINS[] = head\n",
    "GUARD_KIT_RO_BINS[] = sed\n",
    "GUARD_KIT_RO_BINS[] = awk\n",
    "GUARD_KIT_RO_BINS[] = sort\n",
    "GUARD_KIT_RO_BINS[] = rg\n",
    "GUARD_KIT_RO_BINS[] = uniq\n",
    "GUARD_KIT_RO_BINS[] = jq\n",
    "GUARD_KIT_RO_BINS[] = diff\n",
);
const STRICT_KNOB: &str = "GUARD_KIT_UNREAD_POSTURE = refuse\n";

const NAME: &str = "run-guard-tests";

// spec: guard-kit/SPEC.md §Testing — `Drop` is the shell form's `trap 'rm -rf' EXIT`, armed the
// moment the directory exists so no later refusal can leak it.
pub(crate) struct Sandbox {
    pub(crate) base: String,
    pub(crate) root: String,
}

impl Drop for Sandbox {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.base);
    }
}

pub fn run(args: &[String]) -> i32 {
    match execute(args) {
        Ok(code) => code,
        Err(e) => {
            eprintln!("{}", e);
            e.status()
        }
    }
}

fn execute(args: &[String]) -> Result<i32, Fault> {
    let cases = match args.first().filter(|a| !a.is_empty()) {
        Some(a) => a.clone(),
        None => format!("{}/guard-tests/cases.tsv", kit_root()?),
    };
    if !Path::new(&cases).is_file() {
        return Err(Fault::refused(format!("{}: missing {}", NAME, cases)));
    }
    let (consumer, tool) = (consumer_ask()?, tool_ask()?);
    let mut tally = Tally::default();
    kit_lane(&mut tally, &cases)?;
    if tally.ran == 0 {
        return Err(Fault::input(format!("{}: no cases parsed from {}", NAME, cases)));
    }
    let kit_ran = tally.ran;
    let consumer = consumer.map(|ask| consumer_lane(&mut tally, ask)).transpose()?;
    let tool = tool.map(|ask| tool_lane(&mut tally, ask)).transpose()?;
    if tally.fails > 0 {
        println!("{}: {}/{} case(s) failed", NAME, tally.fails, tally.ran);
        return Ok(1);
    }
    let note = |kind: &str, lane: Option<(usize, String)>| lane.map_or(String::new(), |(n, table)| format!(", and {} {} case(s) from {}", n, kind, table));
    println!("{}: ok ({} cases of the guard's own table{}{})", NAME, kit_ran, note("consumer", consumer), note("tool", tool));
    Ok(0)
}

// spec: guard-kit/SPEC.md §Testing — a state a row names: the fixture, and whether the row is a PowerShell
// one or runs under the stricter set
#[derive(Debug, PartialEq)]
struct State {
    fixture: &'static str,
    powershell: bool,
    strict: bool,
    project: &'static str,
}

// spec: guard-kit/SPEC.md §Testing — the words that move the session's project off the checkout: to the
// second repository, or to the linked work tree
const PROJECTS: &[(&str, &str)] = &[("foreign", "other"), ("sibling", "linked")];

pub(crate) const FIXTURES: &[&str] = &["clean", "dirty", "untracked", "staged", "stashed", "job", "child"];

fn state(cell: &str) -> Option<State> {
    let mut words: Vec<&str> = cell.split(' ').collect();
    let last = words.pop()?;
    let fixture = FIXTURES.iter().find(|f| **f == last)?;
    let moved = PROJECTS.iter().find(|(w, _)| words.contains(w));
    let known = words.iter().all(|w| matches!(*w, "ps" | "strict") || moved.is_some_and(|(m, _)| m == w));
    known.then(|| State { fixture, powershell: words.contains(&"ps"), strict: words.contains(&"strict"), project: moved.map_or("repo", |(_, to)| to) })
}

// spec: guard-kit/SPEC.md §Testing — the kit's table: each row asked over its state's fixture, a refusal
// owed by the rule whose section the row sits in, and a passing row granted or not but in the grant's own
fn kit_lane(tally: &mut Tally, table: &str) -> Result<(), Fault> {
    let rows = sectioned(table, 3)?;
    let mut asks = Vec::new();
    for (section, row) in &rows {
        let state = state(&row[1]).ok_or_else(|| {
            Fault::input(format!("{}: {}: '{}' names no state ({}, after ps, strict, foreign or sibling)", NAME, table, row[1], FIXTURES.join(", ")))
        })?;
        let want = match (row[0].as_str(), section) {
            ("block", Some(rule)) => format!("block [{}]", rule),
            (d, _) => d.to_string(),
        };
        asks.push((want, state, row[2].as_str()));
    }
    let held = crate::runner::run_scratch()?;
    let needed: Vec<&str> = FIXTURES.iter().copied().filter(|f| asks.iter().any(|(_, s, _)| s.fixture == *f)).collect();
    let workers = crate::runner::host_workers();
    let built = crate::pool::pooled(workers, needed.len(), |_, i, _| build(&held, needed[i]).map(|b| (needed[i], b)));
    let built: std::collections::HashMap<&str, Sandbox> = built.into_iter().collect::<Result<_, Fault>>()?;
    let mut knobs = std::collections::HashMap::new();
    for (name, b) in &built {
        for strict in [false, true] {
            let path = format!("{}/{}.knobs", b.base, if strict { "strict" } else { "row" });
            let body = ROW_KNOBS.replace("@BASE@", &b.base);
            write(&path, &format!("{}{}", body, if strict { STRICT_KNOB } else { "" }))?;
            knobs.insert((*name, strict), path);
        }
    }
    let declared = match built.get("child") {
        Some(b) => Some(Declared::write(format!("{}/child.jsonl", b.base), Some(&format!("{}/linked", b.base)))?),
        None => None,
    };
    let bin = running_binary()?;
    let said = crate::pool::pooled(workers, asks.len(), |worker, i, _| -> Result<String, Fault> {
        let (_, state, cmd) = &asks[i];
        let b = &built[state.fixture];
        let child = declared.as_ref().filter(|_| state.fixture == "child");
        let tool = if state.powershell { TOOL_POWERSHELL } else { TOOL_BASH };
        let body = payload(&substitute(cmd, &b.root), None, tool, child.is_some(), child);
        let tmp = format!("{}/tmp", b.base);
        let project = format!("{}/{}", b.base, state.project);
        let knobs = knobs[&(state.fixture, state.strict)].as_str();
        let lane = [(KNOB_FILE, knobs), (PROJECT_DIR_VAR, &project), ("TMPDIR", &tmp), ("TMP", &tmp)];
        let logs = [&*format!("{}/friction.{}", b.base, worker), &*format!("{}/hits.{}", b.base, worker)];
        let (code, out, err) = ask_with(&bin, &b.root, logs, &body, &lane, true)?;
        let class = classify(code, out.trim_end_matches('\n'));
        // spec: guard-kit/SPEC.md §Testing — a refusal carries the rule that made it
        let rule = err.trim_end().rsplit_once('[').filter(|(_, r)| class == "block" && r.ends_with(']'));
        Ok(rule.map_or(class.clone(), |(_, r)| format!("{} [{}", class, r)))
    });
    for (((want, _, cmd), got), (section, row)) in asks.iter().zip(said).zip(&rows) {
        let granting = section.as_deref() == Some(crate::guard::grant::NAME);
        let got = got.map(|g| if g == "fallthrough" || g == "allow" && want == "pass" && !granting { "pass".to_string() } else { g });
        tally.check(want, &got?, &format!("[{}] {}", row[1], cmd));
    }
    Ok(())
}

// spec: guard-kit/SPEC.md §Testing — a consumer lane's table and command, read before any lane runs
struct Ask {
    table: String,
    argv: Vec<String>,
}

fn lane_ask(knob: &'static str, cmd_knob: &str, read: fn() -> Result<Vec<String>, String>) -> Result<Option<Ask>, Fault> {
    let table = walk::knob_scalar(knob).map_err(Fault::refused)?;
    if table.is_empty() {
        return Ok(None);
    }
    let argv = read().map_err(Fault::refused)?;
    if argv.is_empty() {
        return Err(Fault::refused(format!(
            "{}: {} names {} but {} is empty, so there is no command for its rows to drive",
            NAME, knob, table, cmd_knob
        )));
    }
    if !Path::new(&table).is_file() {
        return Err(Fault::refused(format!("{}: {} names {}, which is not a readable file", NAME, knob, table)));
    }
    Ok(Some(Ask { table, argv: crate::hook::command_at_project(&argv) }))
}

fn consumer_ask() -> Result<Option<Ask>, Fault> {
    lane_ask(CASES_KNOB, "GUARD_KIT_CONSUMER_RULES_CMD", crate::guard::host::consumer_cmd)
}

fn tool_ask() -> Result<Option<Ask>, Fault> {
    lane_ask(TOOL_CASES_KNOB, TOOL_CMD_KNOB, crate::guard::host::tool_cmd)
}

fn spawned<'a>(knob: &'static str, argv: &'a [String]) -> Result<(programs::Program, Vec<&'a str>), Fault> {
    let (head, rest) = argv.split_first().ok_or_else(|| Fault::refused(format!("{}: {} is empty", NAME, knob)))?;
    Ok((programs::Program::consumer(knob, head.as_str()), rest.iter().map(String::as_str).collect()))
}

// spec: guard-kit/SPEC.md §Testing — the consumer lane: the consumer's rows against its own
// command, spawned directly from the arm's working directory
fn consumer_lane(tally: &mut Tally, Ask { table, argv }: Ask) -> Result<(usize, String), Fault> {
    let root = walk::cwd().map_err(|e| Fault::tool(format!("{}: {}", NAME, e)))?;
    let (program, args) = spawned("GUARD_KIT_CONSUMER_RULES_CMD", &argv)?;
    let set = [("GATE_SDK_NATIVE_BIN".to_string(), running_binary()?)];
    let env = proc::ChildEnv { set: &set, unset: &[], cwd: None };
    let base = rows(&table, 2)?;
    for row in &base {
        let cmd = substitute(&row[1], &root);
        let done = proc::run_with_stdin_in(&program, &args, payload(&cmd, None, TOOL_BASH, false, None).as_bytes(), &env)
            .map_err(Fault::tool)?;
        let out = String::from_utf8_lossy(done.streams().0).into_owned();
        let got = classify(done.reported_code(), out.trim_end_matches('\n'));
        tally.check(&row[0], &got, &format!("[consumer {}] {}", argv.join(" "), cmd));
    }
    Ok((base.len(), table))
}

// spec: guard-kit/SPEC.md §Testing — the tool lane: each row fed to the tool rule command as a
// before-tool-call payload of its tool, input and child id.
fn tool_lane(tally: &mut Tally, Ask { table, argv }: Ask) -> Result<(usize, String), Fault> {
    let root = walk::cwd().map_err(|e| Fault::tool(format!("{}: {}", NAME, e)))?;
    let set = [("GATE_SDK_NATIVE_BIN".to_string(), running_binary()?)];
    let env = proc::ChildEnv { set: &set, unset: &[], cwd: None };
    let (program, args) = spawned("GUARD_KIT_TOOL_RULES_CMD", &argv)?;
    let label = format!("[tool {}]", argv.join(" "));
    let base = rows(&table, 4)?;
    for row in &base {
        let body = tool_payload(&row[1], &row[2], &row[3], &root)
            .map_err(|e| Fault::input(format!("{}: {}: {}", NAME, table, e)))?;
        let done = proc::run_with_stdin_in(&program, &args, body.as_bytes(), &env).map_err(Fault::tool)?;
        let out = String::from_utf8_lossy(done.streams().0).into_owned();
        let got = classify(done.reported_code(), out.trim_end_matches('\n'));
        tally.check(&row[0], &got, &format!("{} [{}] [agent_id={}] {}", label, row[1], row[2], row[3]));
    }
    Ok((base.len(), table))
}

// spec: guard-kit/SPEC.md §Testing — the tool lane's payload: the input cell a JSON object whose
// string values take the substitutions, `-` an absent child id
fn tool_payload(tool: &str, child: &str, input: &str, root: &str) -> Result<String, String> {
    use crate::hook::binding::{CHILD_ID, TOOL_INPUT, TOOL_NAME};
    use serde_json::Value;
    let mut parsed: Value = serde_json::from_str(input).map_err(|_| format!("the input cell is no JSON object: {}", input))?;
    if !parsed.is_object() {
        return Err(format!("the input cell is no JSON object: {}", input));
    }
    fn walk_strings(v: &mut Value, root: &str) {
        match v {
            Value::String(s) => *s = substitute(s, root),
            Value::Array(a) => a.iter_mut().for_each(|e| walk_strings(e, root)),
            Value::Object(o) => o.values_mut().for_each(|e| walk_strings(e, root)),
            _ => {}
        }
    }
    walk_strings(&mut parsed, root);
    let mut doc = serde_json::Map::new();
    doc.insert(TOOL_NAME.to_string(), Value::String(tool.to_string()));
    doc.insert(TOOL_INPUT.to_string(), parsed);
    if child != "-" {
        doc.insert(CHILD_ID.to_string(), Value::String(child.to_string()));
    }
    Ok(Value::Object(doc).to_string())
}

// spec: guard-kit/SPEC.md §Testing — the guard reads its knobs from the binary, and the
// repo-relative default names nothing from inside the sandbox, so the running binary is exported
pub(crate) fn running_binary() -> Result<String, Fault> {
    let bin = crate::proc::self_image()
        .map_err(|e| Fault::tool(format!("{}: cannot name the running binary: {}", NAME, e)))?;
    Ok(walk::normalize_abs(&bin.to_string_lossy()))
}

// spec: guard-kit/SPEC.md §Testing — the arm reaches guard-kit through the transported kit roots
// rather than a path relative to itself: a compiled member has no `BASH_SOURCE` anchor.
fn kit_root() -> Result<String, Fault> {
    walk::kit_roots_abs()
        .map_err(Fault::refused)?
        .into_iter()
        .find(|r| r.rsplit('/').next() == Some("guard-kit"))
        .ok_or_else(|| Fault::refused(no_kit_root()))
}

// spec: guard-kit/SPEC.md §Testing — the refusal names both routes to a guard-kit root
fn no_kit_root() -> String {
    format!(
        "{}: GATE_SDK_KIT_DIRS names no guard-kit root, so the guard this table drives \
         and the tables themselves cannot be found\n  help: vendor it with the installer's \
         `init --with-kit guard-kit`, or set GATE_SDK_KIT_DIRS to an extracted guard-kit root \
         of this binary's own version",
        NAME
    )
}

#[derive(Default)]
struct Tally {
    ran: usize,
    fails: usize,
}

impl Tally {
    fn check(&mut self, want: &str, got: &str, label: &str) {
        self.ran += 1;
        if got != want {
            println!("  FAIL: want '{}', got '{}' -- {}", want, got, label);
            self.fails += 1;
        }
    }
}

// spec: guard-kit/SPEC.md §Testing — the three substitutions, in the fixed order.
pub(crate) fn substitute(cmd: &str, root: &str) -> String {
    cmd.replace("@ROOT@", root).replace("@NL@", "\n").replace("@CR@", "\r")
}

// spec: guard-kit/SPEC.md §Testing — the table grammar, and the split reproduces bash's
// `IFS=$'\t' read -r`: tab is an IFS *whitespace* character, so leading and trailing tabs are
// stripped and a run of them is one delimiter.
fn rows(path: &str, width: usize) -> Result<Vec<Vec<String>>, Fault> {
    Ok(sectioned(path, width)?.into_iter().map(|(_, cells)| cells).collect())
}

fn table_text(path: &str) -> Result<String, Fault> {
    std::fs::read_to_string(path).map_err(|e| Fault::reading(path, format!("{}: cannot read {}: {}", NAME, path, e)))
}

// spec: guard-kit/SPEC.md §Testing — each row beside the rule section it sits in, a section
// opening at a comment line beginning `# rule` or `# grant` and a backticked name.
pub(crate) fn sectioned(path: &str, width: usize) -> Result<Vec<Sectioned>, Fault> {
    let mut section: Option<String> = None;
    let mut out = Vec::new();
    for line in table_text(path)?.lines() {
        if let Some(name) = section_name(line) {
            section = Some(name.to_string());
        }
        if let Some(cells) = row_of(line, width) {
            out.push((section.clone(), cells));
        }
    }
    Ok(out)
}

// spec: guard-kit/SPEC.md §Testing — a line's row, or none for a comment or an empty first field
fn row_of(line: &str, width: usize) -> Option<Vec<String>> {
    let cells = fields(line, width);
    (!cells[0].trim_matches(' ').is_empty() && !cells[0].starts_with('#')).then_some(cells)
}

pub(crate) type Sectioned = (Option<String>, Vec<String>);

pub(crate) fn section_name(line: &str) -> Option<&str> {
    let name = line.strip_prefix("# rule `").or_else(|| line.strip_prefix("# grant `"))?.split('`').next()?;
    (!name.is_empty()).then_some(name)
}

fn fields(line: &str, width: usize) -> Vec<String> {
    let mut rest = line.trim_matches('\t');
    let mut out: Vec<String> = Vec::new();
    while out.len() + 1 < width {
        match rest.find('\t') {
            Some(at) => {
                out.push(rest[..at].to_string());
                rest = rest[at..].trim_start_matches('\t');
            }
            None => break,
        }
    }
    out.push(rest.to_string());
    while out.len() < width {
        out.push(String::new());
    }
    out
}

// spec: guard-kit/SPEC.md §guard-verdict — one ask of a binary's `--hook shell-guard` from inside
// `root`, shared with the verdict arm; the friction log, then the prior-art hit log
pub(crate) fn ask(bin: &str, root: &str, logs: [&str; 2], payload: &str, sandboxed: bool) -> Result<(i32, String, String), Fault> {
    ask_with(bin, root, logs, payload, &[], sandboxed)
}

fn ask_with(bin: &str, root: &str, logs: [&str; 2], payload: &str, lane: &[(&str, &str)], sandboxed: bool) -> Result<(i32, String, String), Fault> {
    let mut set = vec![
        ("GUARD_KIT_LOG".to_string(), logs[0].to_string()),
        ("GUARD_KIT_PRIOR_ART_LOG".to_string(), logs[1].to_string()),
        ("GATE_SDK_NATIVE_BIN".to_string(), bin.to_string()),
        ("PWD".to_string(), root.to_string()),
        (PROJECT_DIR_VAR.to_string(), root.to_string()),
    ];
    set.extend(lane.iter().map(|(k, v)| (k.to_string(), v.to_string())));
    // spec: guard-kit/SPEC.md §Testing — what a sandboxed ask strips from the caller's environment:
    // every variable under a static kit's prefix and the git repository locators, so the lane's own
    // values are the only configuration the member reads
    let scrub = crate::knobs::Scrub::inherited().and_git_locators();
    let unset = if sandboxed { scrub.names() } else { Vec::new() };
    let env = proc::ChildEnv { set: &set, unset: &unset, cwd: Some(Path::new(root)) };
    let done = proc::run_with_stdin_in(
        &programs::CHECKWRIGHT_GATES.at(bin.to_string()),
        &["--hook", "shell-guard"],
        payload.as_bytes(),
        &env,
    )
    .map_err(Fault::tool)?;
    let (out, err) = done.streams();
    Ok((
        done.reported_code(),
        String::from_utf8_lossy(out).into_owned(),
        String::from_utf8_lossy(err).into_owned(),
    ))
}

// spec: guard-kit/SPEC.md §Testing — the hook payload, `jq -nc`'s construction moved in-crate,
// carrying the tool name the member selects its reader by, a child's id and
// the transcript a declared root is read from.
pub(crate) fn payload(cmd: &str, background: Option<&str>, tool: &str, child: bool, declared: Option<&Declared>) -> String {
    use crate::hook::binding::{BACKGROUND, CHILD_ID, CHILD_TRANSCRIPT, COMMAND, TOOL_INPUT, TOOL_NAME};
    use serde_json::Value;
    let mut input = serde_json::Map::new();
    input.insert(COMMAND.to_string(), Value::String(cmd.to_string()));
    if background == Some("true") {
        input.insert(BACKGROUND.to_string(), Value::Bool(true));
    }
    let mut doc = serde_json::Map::new();
    doc.insert(TOOL_NAME.to_string(), Value::String(tool.to_string()));
    doc.insert(TOOL_INPUT.to_string(), Value::Object(input));
    if child {
        doc.insert(CHILD_ID.to_string(), Value::String("guard-probe".to_string()));
    }
    if let Some(d) = declared {
        doc.insert(CHILD_TRANSCRIPT.to_string(), Value::String(d.transcript.clone()));
    }
    Value::Object(doc).to_string()
}

// spec: guard-kit/SPEC.md §guard-verdict — a transcript of one user record declaring a confinement
// root, removed when the ask that points a payload at it is done
pub(crate) struct Declared {
    transcript: String,
}

impl Declared {
    pub(crate) fn write(transcript: String, root: Option<&str>) -> Result<Declared, Fault> {
        use crate::guard::confinement::KEY;
        use crate::hook::binding::{RECORD_CONTENT, RECORD_MESSAGE, RECORD_TYPE, RECORD_USER};
        let prompt = root.map(|r| format!("{} {}", KEY, r)).unwrap_or_default();
        let record = serde_json::json!({ RECORD_TYPE: RECORD_USER, RECORD_MESSAGE: { RECORD_CONTENT: prompt } });
        let held = Declared { transcript };
        std::fs::write(&held.transcript, format!("{}\n", record))
            .map_err(|e| Fault::tool(format!("cannot write the child's transcript {}: {}", held.transcript, e)))?;
        Ok(held)
    }
}

impl Drop for Declared {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.transcript);
    }
}

// spec: guard-kit/SPEC.md §Testing — the ladder in exit-code-then-substring order; the
// order is load-bearing and the section says why.
pub(crate) fn classify(rc: i32, out: &str) -> String {
    if rc == exit::HOOK_BLOCK {
        return "block".to_string();
    }
    if rc != 0 {
        return format!("exit{}", rc);
    }
    use crate::hook::binding::{ADDITIONAL_CONTEXT, DECISION_ALLOW, PERMISSION_DECISION, UPDATED_INPUT};
    if out.contains(&format!("\"{}\"", UPDATED_INPUT)) {
        return "rewrite".to_string();
    }
    if out.contains(&format!("\"{}\"", ADDITIONAL_CONTEXT)) {
        return "advise".to_string();
    }
    if out.contains(&format!("\"{}\":\"{}\"", PERMISSION_DECISION, DECISION_ALLOW)) {
        return "allow".to_string();
    }
    if out.contains(&format!("\"{}\"", crate::guard::NOTE_KEY)) {
        return "note".to_string();
    }
    if out.is_empty() {
        return "fallthrough".to_string();
    }
    "unknown".to_string()
}

// spec: guard-kit/SPEC.md §guard-verdict — the sandbox a typed command is judged in: the clean state
pub(crate) fn build_sandbox(scratch: &Path) -> Result<Sandbox, Fault> {
    build(scratch, "clean")
}

// spec: guard-kit/SPEC.md §Testing — one state's fixture: a checkout, a linked work tree and a second
// repository beside it whose commits a remote holds, a downloads directory, and what the state adds
pub(crate) fn build(scratch: &Path, state: &str) -> Result<Sandbox, Fault> {
    let made = walk::child(scratch, &format!("guard-{}", state));
    let _ = std::fs::remove_dir_all(&made);
    mkdir(&made.display().to_string())?;
    let base = walk::canonicalize(&made)
        .map(|c| walk::normalize_abs(&c))
        .ok_or_else(|| Fault::tool(format!("{}: cannot resolve the sandbox {}", NAME, made.display())))?;
    let root = format!("{}/repo", base);
    let other = format!("{}/other", base);
    let sandbox = Sandbox { base, root };
    let (base, root) = (&sandbox.base, &sandbox.root);
    for d in ["repo/src", "repo/build", "repo/.tmp/notes", "repo/.tmp/kept", "other", "tmp/clone", "downloads/kit"] {
        mkdir(&format!("{}/{}", base, d))?;
    }
    for f in ["repo/a.md", "repo/b.md", "repo/two words.md", "repo/src/x.rs", "repo/src/y.rs", "repo/.tmp/kept/k.md", "other/a.md", "tmp/clone/a.md"] {
        write(&format!("{}/{}", base, f), "tracked\n")?;
    }
    for f in ["repo/build/out.o", "repo/scratch.txt", "repo/.tmp/notes/n.txt", "downloads/kit/run.sh"] {
        write(&format!("{}/{}", base, f), "ignored\n")?;
    }
    write(&format!("{}/.gitignore", root), "scratch.txt\n.tmp/\nbuild/\n")?;
    for r in [root, &other, &format!("{}/tmp/clone", base)] {
        git(r, &["init", "-q", "-b", "main"])?;
        git(r, &["add", "."])?;
        commit(r)?;
    }
    git(root, &["add", "-f", ".tmp/kept/k.md"])?;
    commit(root)?;
    git(root, &["branch", "side"])?;
    git(root, &["worktree", "add", "-q", "-b", "linked", "../linked"])?;
    git(root, &["worktree", "add", "-q", "-b", "nested", ".tmp/trees/nested"])?;
    git(&other, &["update-ref", "refs/remotes/origin/main", "HEAD"])?;
    match state {
        "dirty" => {
            for f in ["repo/a.md", "repo/src/x.rs", "linked/a.md", "repo/.tmp/trees/nested/a.md", "other/a.md", "tmp/clone/a.md"] {
                write(&format!("{}/{}", base, f), "changed\n")?;
            }
            write(&format!("{}/.tmp/notes/paths.txt", root), "a.md\n")?;
            mkdir(&format!("{}/links", base))?;
            for (name, to) in [("up", ""), ("trees", "/repo/.tmp/trees"), ("src", "/repo/src"), ("build", "/repo/build")] {
                link(&format!("{}{}", base, to), &format!("{}/links/{}", base, name))?;
            }
        }
        "untracked" => {
            for f in ["repo/new.txt", "repo/src/new.rs", "linked/new.txt", "other/b.md"] {
                write(&format!("{}/{}", base, f), "new\n")?;
            }
            git(&other, &["add", "b.md"])?;
            commit(&other)?;
        }
        "staged" => {
            write(&format!("{}/c.md", root), "theirs\n")?;
            git(root, &["add", "c.md"])?;
        }
        "stashed" => {
            write(&format!("{}/a.md", root), "changed\n")?;
            git(root, &[IDENTITY, &["stash", "push", "-q"]].concat())?;
        }
        "job" => write(&format!("{}/.tmp/build.run", root), &format!("pid={} run=build\n", std::process::id()))?,
        _ => {}
    }
    Ok(sandbox)
}

const IDENTITY: &[&str] = &["-c", "user.name=t", "-c", "user.email=t@example.invalid", "-c", "commit.gpgsign=false"];

fn commit(at: &str) -> Result<(), Fault> {
    git(at, &[IDENTITY, &["commit", "-q", "--no-verify", "-m", "c"]].concat())
}

fn git(root: &str, args: &[&str]) -> Result<(), Fault> {
    let mut argv: Vec<&str> = vec!["-C", root];
    argv.extend_from_slice(args);
    let done = proc::run_without(&programs::GIT, &argv, proc::GIT_REPO_LOCATORS).map_err(Fault::tool)?;
    if let Some(report) = done.failure_report() {
        return Err(Fault::tool(format!(
            "{}: cannot build the sandbox — git {} failed ({})",
            NAME,
            args.join(" "),
            report
        )));
    }
    Ok(())
}

fn mkdir(path: &str) -> Result<(), Fault> {
    std::fs::create_dir_all(path)
        .map_err(|e| Fault::tool(format!("{}: cannot create {}: {}", NAME, path, e)))
}

// spec: guard-kit/SPEC.md §Testing — each linked work tree a registry holds under `was`, held under `now`
#[cfg(test)]
pub(crate) fn reregister(registry: &Path, was: &str, now: &str) {
    for (name, _) in walk::list_dir(registry).expect("the registry") {
        let at = registry.join(name).join("gitdir");
        let text = walk::normalize_abs(std::fs::read_to_string(&at).expect("a registered tree").trim_end());
        let rest = walk::rel_under(was, &text).expect("a tree in the sandbox");
        std::fs::write(&at, format!("{}/{}\n", now, rest)).expect("write");
    }
}

// spec: guard-kit/SPEC.md §Testing — a link to a directory, on Windows the junction any account may make
#[cfg(unix)]
fn link(to: &str, at: &str) -> Result<(), Fault> {
    std::os::unix::fs::symlink(to, at).map_err(|e| Fault::tool(format!("{}: cannot link {} to {}: {}", NAME, at, to, e)))
}

#[cfg(windows)]
fn link(to: &str, at: &str) -> Result<(), Fault> {
    let (native_at, native_to) = (at.replace('/', "\\"), to.replace('/', "\\"));
    let done = proc::run(&programs::CMD, &["/C", "mklink", "/J", &native_at, &native_to]).map_err(Fault::tool)?;
    match done.failure_report() {
        Some(report) => Err(Fault::tool(format!("{}: cannot link {} to {} ({})", NAME, at, to, report))),
        None => Ok(()),
    }
}

fn write(path: &str, body: &str) -> Result<(), Fault> {
    std::fs::write(path, body).map_err(|e| Fault::tool(format!("{}: cannot write {}: {}", NAME, path, e)))
}

#[cfg(test)]
mod tests {
    use super::*;

    // spec: guard-kit/SPEC.md §Testing — the ladder's order is the assertion, not its arms.
    #[test]
    fn the_classification_ladder_lets_the_first_match_win() {
        assert_eq!(classify(2, "anything"), "block");
        assert_eq!(classify(3, ""), "exit3");
        assert_eq!(
            classify(0, r#"{"updatedInput":{},"additionalContext":"x"}"#),
            "rewrite"
        );
        assert_eq!(classify(0, r#"{"additionalContext":"x"}"#), "advise");
        assert_eq!(classify(0, r#"{"permissionDecision":"allow"}"#), "allow");
        assert_eq!(classify(0, r#"{"guardKitNote":"x"}"#), "note");
        assert_eq!(classify(0, ""), "fallthrough");
        assert_eq!(classify(0, "{}"), "unknown");
    }

    #[test]
    fn the_missing_root_refusal_names_both_routes() {
        let m = no_kit_root();
        assert!(m.contains("\n  help: "), "{}", m);
        assert!(m.contains("init --with-kit guard-kit"), "{}", m);
        assert!(m.contains("set GATE_SDK_KIT_DIRS to an extracted guard-kit root"), "{}", m);
    }

    // spec: guard-kit/SPEC.md §Testing — the three substitutions in their fixed order.
    #[test]
    fn every_substitution_applies_to_a_command_cell() {
        assert_eq!(
            substitute("cat @ROOT@/f <<EOF@NL@body@NL@EOF", "/tmp/s"),
            "cat /tmp/s/f <<EOF\nbody\nEOF"
        );
        assert_eq!(substitute("ls >&2@CR@x", "/tmp/s"), "ls >&2\rx");
    }

    // spec: guard-kit/SPEC.md §Testing — the row grammar reproduces `IFS=$'\t' read -r`.
    #[test]
    fn a_row_splits_into_exactly_its_declared_width() {
        assert_eq!(fields("block\tcd deploy && ls", 2), vec!["block", "cd deploy && ls"]);
        assert_eq!(
            fields("advise\ttrue\tbash x &", 3),
            vec!["advise", "true", "bash x &"]
        );
        assert_eq!(fields("block", 2), vec!["block", ""]);
        assert_eq!(
            fields("advise\ttrue\ta\tb", 3),
            vec!["advise", "true", "a\tb"],
            "a tab inside the command cell belongs to the last field, as bash's read leaves it"
        );
    }

    // spec: guard-kit/SPEC.md §Testing — a section opens at `# rule` and a backticked name.
    #[test]
    fn a_section_opens_at_a_rule_comment_and_nowhere_else() {
        assert_eq!(section_name("# rule `delete_root` — a root"), Some("delete_root"));
        assert_eq!(section_name("# grant `ro_pipeline`"), Some("ro_pipeline"));
        assert_eq!(section_name("#          rule `delete_root`'s limit"), None);
        assert_eq!(section_name("# rules `a` and `b`"), None);
        assert_eq!(section_name("block\tcd deploy && ls"), None);
    }

    // spec: guard-kit/SPEC.md §Testing — the backgrounding flag rides beside the command.
    #[test]
    fn the_payload_carries_the_backgrounding_flag_only_when_the_row_sets_it() {
        let main = |background, tool| payload("ls", background, tool, false, None);
        assert_eq!(main(None, TOOL_BASH), r#"{"tool_input":{"command":"ls"},"tool_name":"Bash"}"#);
        assert_eq!(main(Some("false"), TOOL_BASH), r#"{"tool_input":{"command":"ls"},"tool_name":"Bash"}"#);
        assert_eq!(
            main(Some("true"), TOOL_BASH),
            r#"{"tool_input":{"command":"ls","run_in_background":true},"tool_name":"Bash"}"#
        );
        assert_eq!(main(None, TOOL_POWERSHELL), r#"{"tool_input":{"command":"ls"},"tool_name":"PowerShell"}"#);
        assert_eq!(main(None, crate::hook::binding::TOOL_MONITOR), r#"{"tool_input":{"command":"ls"},"tool_name":"Monitor"}"#);
    }

    // spec: guard-kit/SPEC.md §guard-verdict — the guard's own reader finds the declared root on the
    // payload, and the transcript goes with the ask
    #[test]
    fn a_declared_root_is_read_back_by_the_guards_own_reader() {
        use crate::guard::confinement::{read, Declaration};
        let scratch = crate::scratch::temp(format!("declared-{}.jsonl", std::process::id()));
        let at = scratch.display().to_string();
        let held = Declared::write(at.clone(), Some("/w/t")).expect("the scratch is writable");
        let doc = serde_json::from_str(&payload("ls", None, TOOL_BASH, true, Some(&held))).expect("a payload is JSON");
        assert_eq!(read(&doc), Declaration::Declared("/w/t".into()));
        drop(held);
        assert!(!Path::new(&at).exists());
    }

    // spec: guard-kit/SPEC.md §Testing — the tool lane's payload: substitutions on string values,
    // the child id only where given, and an input that is no JSON object refused
    #[test]
    fn a_tool_row_builds_its_payload_or_is_refused() {
        let p = tool_payload("Read", "-", r#"{"file_path":"@ROOT@/a"}"#, "/r").unwrap();
        assert_eq!(p, r#"{"tool_input":{"file_path":"/r/a"},"tool_name":"Read"}"#);
        let c = tool_payload("Grep", "c1", r#"{"pattern":"x"}"#, "/r").unwrap();
        assert_eq!(c, r#"{"agent_id":"c1","tool_input":{"pattern":"x"},"tool_name":"Grep"}"#);
        for bad in ["[1]", "x", ""] {
            assert!(tool_payload("Read", "-", bad, "/r").is_err(), "{:?}", bad);
        }
    }

    // spec: guard-kit/SPEC.md §Testing — a state is one fixture, with `ps` or `strict` ahead of it
    #[test]
    fn a_state_cell_names_one_fixture() {
        assert_eq!(state("clean"), Some(State { fixture: "clean", powershell: false, strict: false, project: "repo" }));
        assert_eq!(state("strict ps dirty"), Some(State { fixture: "dirty", powershell: true, strict: true, project: "repo" }));
        assert_eq!(state("sibling clean").map(|s| s.project), Some("linked"));
        assert_eq!(state("foreign sibling clean"), None);
        for bad in ["", "ps", "dirty ps", "loud clean"] {
            assert_eq!(state(bad), None, "{}", bad);
        }
    }
}
