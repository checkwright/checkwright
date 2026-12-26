// spec: guard-kit/SPEC.md §Testing — the decision-table runner, an `Arm::Run` member:
// its contract is a four-valued exit — 0 clean, 1 a verdict mismatch, 2 a harness refusal, 3 an
// unreadable input or a tool error — which `Arm::Emit` collapses to 0, 2 or 3.
// spec: gate-sdk/SPEC.md §The non-gate arm — an arm table member rather than a hardcoded
// top-level flag, because the member is configured: it needs the vendored guard-kit root.
use super::guard_ps_variants;
use super::guard_variants::{self, Admit, Held, Ledger, Variant};
use crate::exit::{self, Fault};
use crate::guard::binary_count;
use crate::guard::host::Session;
use crate::hook::binding::{TOOL_BASH, TOOL_MONITOR, TOOL_POWERSHELL};
use crate::proc;
use crate::programs;
use crate::walk;
use std::path::Path;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::Mutex;

// spec: guard-kit/SPEC.md §Testing — the declared roster and its omissions are ruled there.
pub const KNOBS: &[&str] = &[
    "GATE_SDK_KIT_DIRS",
    "GATE_SDK_RUN_SCRATCH_DIR",
    "GUARD_KIT_CONSUMER_RULES_CMD",
    "GUARD_KIT_CONSUMER_CASES",
    LIMITS_KNOB,
    TOOL_CMD_KNOB,
    TOOL_CASES_KNOB,
];

const CASES_KNOB: &str = "GUARD_KIT_CONSUMER_CASES";
const TOOL_CMD_KNOB: &str = "GUARD_KIT_TOOL_RULES_CMD";
const TOOL_CASES_KNOB: &str = "GUARD_KIT_TOOL_CASES";
const LIMITS_KNOB: &str = "GUARD_KIT_CONSUMER_VARIANT_LIMITS";

// spec: guard-kit/SPEC.md §Testing — set on a Monitor row from its selector column, never read here
const MONITOR_KNOB: &str = "GUARD_KIT_MONITOR";

// spec: guard-kit/SPEC.md §Testing — the seventh table's knob file, written into the sandbox since an
// indexed knob takes no value from the environment
const SESSION_KNOB_FILE: &str = "GUARD_KIT_KNOB_FILE";
const SESSION_KNOBS: &str = concat!(
    "GUARD_KIT_CHILD_ONLY_RULES[] = cd_compound\n",
    "GUARD_KIT_CHILD_ONLY_RULES[] = expansion\n",
    "GUARD_KIT_CHILD_ONLY_RULES[] = cat_file\n",
    "GUARD_KIT_OFF_RULES[] = find_glob\n",
);

const NAME: &str = "run-guard-tests";

// spec: guard-kit/SPEC.md §Testing — `Drop` is the shell form's `trap 'rm -rf' EXIT`, armed the
// moment the directory exists so no later refusal can leak it.
pub(crate) struct Sandbox {
    pub(crate) root: String,
}

impl Drop for Sandbox {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.root);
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

// spec: guard-kit/SPEC.md §Testing — the PowerShell re-spellings a PowerShell host parses on the
// x64 Windows leg: every derived row of the two PowerShell tables as `<transform>\t<base>\t<variant>`.
pub fn emit_ps_variants(_: &[String]) -> Result<String, Fault> {
    ps_variant_lines(&kit_root()?)
}

fn ps_variant_lines(kit: &str) -> Result<String, Fault> {
    let mut out = String::new();
    for (table, width) in [("powershell-cases.tsv", 2), ("powershell-background-cases.tsv", 3)] {
        let path = format!("{}/guard-tests/{}", kit, table);
        for row in rows(&path, width)? {
            let base = &row[width - 1];
            for v in guard_ps_variants::derive(base) {
                out.push_str(&format!("{}\t{}\t{}\n", v.transform, base, v.cell));
            }
        }
    }
    Ok(out)
}

fn execute(args: &[String]) -> Result<i32, Fault> {
    let kit = kit_root()?;
    let cases = positional(args, 0, &format!("{}/guard-tests/cases.tsv", kit));
    let bg_cases = positional(args, 1, &format!("{}/guard-tests/background-cases.tsv", kit));
    let ps_cases = positional(args, 2, &format!("{}/guard-tests/powershell-cases.tsv", kit));
    let ps_bg_cases = positional(args, 3, &format!("{}/guard-tests/powershell-background-cases.tsv", kit));
    let limits = positional(args, 4, &format!("{}/guard-tests/variant-limits.tsv", kit));
    let monitor_cases = positional(args, 5, &format!("{}/guard-tests/monitor-cases.tsv", kit));
    let session_cases = positional(args, 6, &format!("{}/guard-tests/session-cases.tsv", kit));
    for f in [&cases, &bg_cases, &ps_cases, &ps_bg_cases, &limits, &monitor_cases, &session_cases] {
        if !Path::new(f).is_file() {
            return Err(Fault::refused(format!("{}: missing {}", NAME, f)));
        }
    }
    let (consumer, tool) = (consumer_ask()?, tool_ask()?);
    let held = crate::runner::run_scratch()?;
    let sandbox = build_sandbox(&held)?;
    let log = format!("{}/friction.log", sandbox.root);

    let mut tally = Tally::default();
    for (want, cmd) in rows(&cases, 2)?
        .into_iter()
        .map(|r| (r[0].clone(), r[1].clone()))
    {
        let cmd = substitute(&cmd, &sandbox.root);
        let got = decide(&sandbox.root, &log, &cmd, None, TOOL_BASH, &[])?;
        tally.check(&want, &got, &format!("[--hook shell-guard] {}", cmd));
    }
    for row in rows(&bg_cases, 3)? {
        let (want, rib, cmd) = (row[0].clone(), row[1].clone(), row[2].clone());
        let cmd = substitute(&cmd, &sandbox.root);
        let got = decide(&sandbox.root, &log, &cmd, Some(&rib), TOOL_BASH, &[])?;
        tally.check(&want, &got, &format!("[--hook shell-guard] [run_in_background={}] {}", rib, cmd));
    }
    for (want, cmd) in rows(&ps_cases, 2)?
        .into_iter()
        .map(|r| (r[0].clone(), r[1].clone()))
    {
        let cmd = substitute(&cmd, &sandbox.root);
        let got = decide(&sandbox.root, &log, &cmd, None, TOOL_POWERSHELL, &[])?;
        tally.check(&want, &got, &format!("[--hook shell-guard] [PowerShell] {}", cmd));
    }
    for row in rows(&ps_bg_cases, 3)? {
        let (want, rib, cmd) = (row[0].clone(), row[1].clone(), row[2].clone());
        let cmd = substitute(&cmd, &sandbox.root);
        let got = decide(&sandbox.root, &log, &cmd, Some(&rib), TOOL_POWERSHELL, &[])?;
        tally.check(&want, &got, &format!("[--hook shell-guard] [PowerShell] [run_in_background={}] {}", rib, cmd));
    }
    for row in rows(&monitor_cases, 3)? {
        let (want, selector, cmd) = (row[0].clone(), row[1].clone(), row[2].clone());
        let cmd = substitute(&cmd, &sandbox.root);
        let got = decide(&sandbox.root, &log, &cmd, None, TOOL_MONITOR, &[(MONITOR_KNOB, selector.as_str())])?;
        tally.check(&want, &got, &format!("[--hook shell-guard] [Monitor {}={}] {}", MONITOR_KNOB, selector, cmd));
    }
    session_lane(&mut tally, &sandbox.root, &log, &session_cases)?;

    if tally.ran == 0 {
        return Err(Fault::input(format!(
            "{}: no cases parsed from {} / {} / {} / {} / {} / {}",
            NAME, cases, bg_cases, ps_cases, ps_bg_cases, monitor_cases, session_cases
        )));
    }
    let kit_ran = tally.ran;
    let tables = [(cases.as_str(), false, TOOL_BASH), (bg_cases.as_str(), true, TOOL_BASH), (ps_cases.as_str(), false, TOOL_POWERSHELL), (ps_bg_cases.as_str(), true, TOOL_POWERSHELL)];
    let (derived, limit_rows) = variant_lane(&mut tally, &sandbox.root, &held, &tables, &limits)?;
    let consumer = consumer.map(|ask| consumer_lane(&mut tally, ask)).transpose()?;
    let tool = tool.map(|ask| tool_lane(&mut tally, ask)).transpose()?;
    if tally.fails > 0 {
        println!(
            "{}: {}/{} case(s) failed",
            NAME, tally.fails, tally.ran
        );
        return Ok(1);
    }
    let consumer_note = consumer.map_or(String::new(), |c| {
        let derived_note = c.derived.map_or(String::new(), |(n, limit_rows, limits)| {
            format!(" with {} derived re-spelling(s) under {} limit row(s) from {}", n, limit_rows, limits)
        });
        format!(", and {} consumer case(s) from {}{}", c.rows, c.table, derived_note)
    });
    let tool_note = tool.map_or(String::new(), |(n, table)| format!(", and {} tool case(s) from {}", n, table));
    println!(
        "{}: ok ({} cases across the generic ruleset, the backgrounding arm, the PowerShell reader and its backgrounding arm, the Monitor tool, the session scope, and {} derived row(s) of the four tables under {} limit row(s){}{})",
        NAME, kit_ran, derived, limit_rows, consumer_note, tool_note
    );
    Ok(0)
}

// spec: guard-kit/SPEC.md §Testing — the seventh table: each row fed as its session class under a
// child-only list and an off list, a class off its set an input the lane cannot parse
fn session_lane(tally: &mut Tally, root: &str, log: &str, table: &str) -> Result<(), Fault> {
    let knobs = format!("{}/session-cases.knobs", root);
    write(&knobs, SESSION_KNOBS)?;
    for row in rows(table, 3)? {
        let Some(session) = session_class(&row[1]) else {
            return Err(Fault::input(format!(
                "{}: {}: a row's class is child, main or unreadable (got '{}')",
                NAME, table, row[1]
            )));
        };
        let cmd = substitute(&row[2], root);
        let got = decide_payload(root, log, &payload(&cmd, None, TOOL_BASH, session), &[(SESSION_KNOB_FILE, &knobs)])?;
        tally.check(&row[0], &got, &format!("[--hook shell-guard] [session {}] {}", row[1], cmd));
    }
    Ok(())
}

fn session_class(spelled: &str) -> Option<Session> {
    match spelled {
        "child" => Some(Session::Child),
        "main" => Some(Session::Main),
        "unreadable" => Some(Session::Unreadable),
        _ => None,
    }
}

// spec: guard-kit/SPEC.md §Testing — the variant lane's config: the binary-count note off, since it is
// no rule; a row the note fires on is held to the verdict this config gives it.
const VARIANT_LANE: &[(&str, &str)] = &[("GUARD_KIT_GREP_BINARY_NOTE", "off")];

// spec: guard-kit/SPEC.md §Testing — one derived row: its ask, and what its answer is judged against
struct Derived<'a> {
    section: Option<&'a str>,
    want: String,
    flag: Option<&'a str>,
    tool: &'static str,
    variant: Variant,
    added: bool,
    cmd: String,
}

// spec: guard-kit/SPEC.md §Testing — the variant lane: each row's re-spellings and added writes
// asked on the pool and judged in table order, each against its own relation, a failure green only
// under a limit row held from both sides.
fn variant_lane(
    tally: &mut Tally,
    root: &str,
    scratch: &Path,
    tables: &[(&str, bool, &'static str)],
    limits: &str,
) -> Result<(usize, usize), Fault> {
    let mut ledger =
        Ledger::parse(&rows(limits, 3)?, limits).map_err(|e| Fault::input(format!("{}: {}", NAME, e)))?;
    let workers = crate::runner::host_workers();
    let logs = worker_logs(scratch, workers)?;
    let mut derived = 0;
    for &(table, flagged, tool) in tables {
        let base = sectioned(table, if flagged { 3 } else { 2 })?;
        let asks = derived_rows(&base, flagged, tool, root, &logs[0])?;
        let answers = pooled(workers, asks.len(), |worker, i| {
            decide(root, &logs[worker], &asks[i].cmd, asks[i].flag, tool, VARIANT_LANE)
        });
        for (row, answer) in asks.iter().zip(answers) {
            let got = answer?;
            derived += 1;
            tally.ran += 1;
            let held = if row.added { guard_variants::added_relation(&got) } else { guard_variants::relation(&row.want, &got, &row.variant.transform) };
            let Some(why) = unadmitted(&mut ledger, held, row.section, &row.variant, &got) else {
                continue;
            };
            let tool_note = if row.tool == TOOL_BASH { "" } else { " [PowerShell]" };
            let flag_note = row.flag.map_or(String::new(), |f| format!(" [run_in_background={}]", f));
            println!(
                "  FAIL: want '{}', got '{}' -- [--hook shell-guard]{} [variant {} of {}, {}]{} {}",
                row.want, got, tool_note, row.variant.transform, rule_label(row.section), why, flag_note, row.cmd
            );
            tally.fails += 1;
        }
    }
    for finding in ledger.stale() {
        println!("  FAIL: {} -- {}", finding, limits);
        tally.fails += 1;
    }
    tally.ran += ledger.len();
    Ok((derived, ledger.len()))
}

fn derived_rows<'a>(
    base: &'a [Sectioned],
    flagged: bool,
    tool: &'static str,
    root: &str,
    log: &str,
) -> Result<Vec<Derived<'a>>, Fault> {
    let split = |r: &'a [String]| if flagged { (Some(r[1].as_str()), r[2].as_str()) } else { (None, r[1].as_str()) };
    let authored: std::collections::HashSet<(Option<&str>, &str)> = base.iter().map(|(_, r)| split(r)).collect();
    let mut out = Vec::new();
    for (section, row) in base {
        let (flag, cell) = split(row);
        let base_cmd = substitute(cell, root);
        let want = if tool == TOOL_BASH && binary_count::fires(&base_cmd) {
            decide(root, log, &base_cmd, flag, tool, VARIANT_LANE)?
        } else {
            row[0].clone()
        };
        let (respelled, added) = if tool == TOOL_BASH {
            (guard_variants::derive(cell), guard_variants::added_writes(cell))
        } else {
            (guard_ps_variants::derive(cell), Vec::new())
        };
        for (variant, added) in respelled.into_iter().map(|v| (v, false)).chain(added.into_iter().map(|v| (v, true))) {
            if authored.contains(&(flag, variant.cell.as_str())) {
                continue;
            }
            let cmd = substitute(&variant.cell, root);
            out.push(Derived { section: section.as_deref(), want: want.clone(), flag, tool, variant, added, cmd });
        }
    }
    Ok(out)
}

// spec: guard-kit/SPEC.md §Testing — each worker's own friction log, the prior-art and unread logs
// beside it, in a directory outside the sandbox no row can name
fn worker_logs(scratch: &Path, workers: usize) -> Result<Vec<String>, Fault> {
    (0..workers)
        .map(|w| {
            let dir = walk::normalize_abs(&walk::child(scratch,&format!("guard-worker-{}", w)).to_string_lossy());
            mkdir(&dir)?;
            Ok(format!("{}/friction.log", dir))
        })
        .collect()
}

// spec: guard-kit/SPEC.md §Testing — `ask` over 0..n on a pool, its answers in index order. Indices
// are claimed in order and none after a fault, so every answer ahead of the first fault is present
// and the fault ends the list.
fn pooled<T: Send>(workers: usize, n: usize, ask: impl Fn(usize, usize) -> Result<T, Fault> + Sync) -> Vec<Result<T, Fault>> {
    let next = AtomicUsize::new(0);
    let faulted = AtomicBool::new(false);
    let slots: Vec<Mutex<Option<Result<T, Fault>>>> = (0..n).map(|_| Mutex::new(None)).collect();
    std::thread::scope(|s| {
        for worker in 0..workers.min(n) {
            let (next, faulted, slots, ask) = (&next, &faulted, &slots, &ask);
            s.spawn(move || {
                while !faulted.load(Ordering::SeqCst) {
                    let i = next.fetch_add(1, Ordering::SeqCst);
                    let Some(slot) = slots.get(i) else { return };
                    let answer = ask(worker, i);
                    if answer.is_err() {
                        faulted.store(true, Ordering::SeqCst);
                    }
                    *slot.lock().expect("a derived row's slot is poisoned") = Some(answer);
                }
            });
        }
    });
    slots
        .into_iter()
        .map_while(|m| m.into_inner().expect("a derived row's slot is poisoned"))
        .collect()
}

fn unadmitted(ledger: &mut Ledger, held: Held, section: Option<&str>, variant: &Variant, got: &str) -> Option<&'static str> {
    match held {
        Held::Holds => None,
        Held::Never => Some("no limit admits this class"),
        Held::Limitable => match ledger.admit(section, &variant.transform, got) {
            Admit::Admitted => None,
            Admit::NoLimit => Some("no limit row"),
            Admit::BelowFloor => Some("below its limit row's floor"),
        },
    }
}

fn rule_label(section: Option<&str>) -> String {
    section.map_or("no rule section".to_string(), |s| format!("rule {}", s))
}

struct Consumer {
    rows: usize,
    table: String,
    derived: Option<(usize, usize, String)>,
}

// spec: guard-kit/SPEC.md §Testing — a consumer lane's table and command, read before any lane runs;
// the limits table is empty where the consumer names none
struct Ask {
    table: String,
    limits: String,
    argv: Vec<String>,
}

fn consumer_ask() -> Result<Option<Ask>, Fault> {
    let table = crate::walk::knob_scalar(CASES_KNOB).map_err(Fault::refused)?;
    let limits = crate::walk::knob_scalar(LIMITS_KNOB).map_err(Fault::refused)?;
    if table.is_empty() && !limits.is_empty() {
        return Err(Fault::refused(format!(
            "{}: {} names {} but {} is empty, so there are no rows to derive",
            NAME, LIMITS_KNOB, limits, CASES_KNOB
        )));
    }
    if table.is_empty() {
        return Ok(None);
    }
    let argv = crate::guard::host::consumer_cmd().map_err(Fault::refused)?;
    if argv.is_empty() {
        return Err(Fault::refused(format!(
            "{}: {} names {} but GUARD_KIT_CONSUMER_RULES_CMD is empty, so there is no command for its rows to drive",
            NAME, CASES_KNOB, table
        )));
    }
    readable(CASES_KNOB, &table)?;
    if !limits.is_empty() {
        readable(LIMITS_KNOB, &limits)?;
    }
    Ok(Some(Ask { table, limits, argv }))
}

fn readable(knob: &str, table: &str) -> Result<(), Fault> {
    if !Path::new(table).is_file() {
        return Err(Fault::refused(format!("{}: {} names {}, which is not a readable file", NAME, knob, table)));
    }
    Ok(())
}

fn spawned<'a>(knob: &'static str, argv: &'a [String]) -> Result<(programs::Program, Vec<&'a str>), Fault> {
    let (head, rest) = argv.split_first().ok_or_else(|| Fault::refused(format!("{}: {} is empty", NAME, knob)))?;
    Ok((programs::Program::consumer(knob, head.as_str()), rest.iter().map(String::as_str).collect()))
}

// spec: guard-kit/SPEC.md §Testing — the consumer lane: the consumer's rows against its own
// command, spawned directly from the arm's working directory, the rows' bash re-spellings derived
// only where the consumer names its limits table.
fn consumer_lane(tally: &mut Tally, Ask { table, limits, argv }: Ask) -> Result<Consumer, Fault> {
    let root = walk::cwd().map_err(|e| Fault::tool(format!("{}: {}", NAME, e)))?;
    let bin = running_binary()?;
    let (program, args) = spawned("GUARD_KIT_CONSUMER_RULES_CMD", &argv)?;
    let set = [("GATE_SDK_NATIVE_BIN".to_string(), bin)];
    let env = proc::ChildEnv { set: &set, unset: &[], cwd: None };
    let mut ledger = None;
    if !limits.is_empty() {
        let parsed = Ledger::parse(&rows(&limits, 3)?, &limits)
            .map_err(|e| Fault::input(format!("{}: {}: {}", NAME, LIMITS_KNOB, e)))?;
        ledger = Some(parsed);
    }
    let ask = |cmd: &str| -> Result<String, Fault> {
        let done = proc::run_with_stdin_in(&program, &args, payload(cmd, None, TOOL_BASH, Session::Main).as_bytes(), &env)
            .map_err(Fault::tool)?;
        let out = String::from_utf8_lossy(done.streams().0).into_owned();
        Ok(classify(done.reported_code(), out.trim_end_matches('\n')))
    };
    let label = format!("[consumer {}]", argv.join(" "));
    let base = sectioned(&table, 2)?;
    for (_, row) in &base {
        let cmd = substitute(&row[1], &root);
        tally.check(&row[0], &ask(&cmd)?, &format!("{} {}", label, cmd));
    }
    let Some(mut ledger) = ledger else {
        return Ok(Consumer { rows: base.len(), table, derived: None });
    };
    let authored: std::collections::HashSet<&str> = base.iter().map(|(_, r)| r[1].as_str()).collect();
    let mut derived = 0;
    for (section, row) in &base {
        for variant in guard_variants::derive(&row[1]) {
            if authored.contains(variant.cell.as_str()) {
                continue;
            }
            let cmd = substitute(&variant.cell, &root);
            let got = ask(&cmd)?;
            derived += 1;
            tally.ran += 1;
            let held = guard_variants::relation(&row[0], &got, &variant.transform);
            let Some(why) = unadmitted(&mut ledger, held, section.as_deref(), &variant, &got) else {
                continue;
            };
            println!(
                "  FAIL: want '{}', got '{}' -- {} [variant {} of {}, {}] {}",
                row[0], got, label, variant.transform, rule_label(section.as_deref()), why, cmd
            );
            tally.fails += 1;
        }
    }
    for finding in ledger.stale() {
        println!("  FAIL: {} -- {}", finding, limits);
        tally.fails += 1;
    }
    tally.ran += ledger.len();
    Ok(Consumer { rows: base.len(), table, derived: Some((derived, ledger.len(), limits)) })
}

fn tool_ask() -> Result<Option<Ask>, Fault> {
    let table = crate::walk::knob_scalar(TOOL_CASES_KNOB).map_err(Fault::refused)?;
    if table.is_empty() {
        return Ok(None);
    }
    let argv = crate::guard::host::tool_cmd().map_err(Fault::refused)?;
    if argv.is_empty() {
        return Err(Fault::refused(format!(
            "{}: {} names {} but {} is empty, so there is no command for its rows to drive",
            NAME, TOOL_CASES_KNOB, table, TOOL_CMD_KNOB
        )));
    }
    readable(TOOL_CASES_KNOB, &table)?;
    Ok(Some(Ask { table, limits: String::new(), argv }))
}

// spec: guard-kit/SPEC.md §Testing — the tool lane: each row fed to the tool rule command as a
// before-tool-call payload of its tool, input and child id.
fn tool_lane(tally: &mut Tally, Ask { table, argv, .. }: Ask) -> Result<(usize, String), Fault> {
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

fn positional(args: &[String], at: usize, default: &str) -> String {
    match args.get(at) {
        Some(a) if !a.is_empty() => a.clone(),
        _ => default.to_string(),
    }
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

// spec: guard-kit/SPEC.md §Testing — each row beside the rule section it sits in, a section
// opening at a comment line beginning `# rule` and a backticked rule name.
fn sectioned(path: &str, width: usize) -> Result<Vec<Sectioned>, Fault> {
    let body = std::fs::read_to_string(path)
        .map_err(|e| Fault::reading(path, format!("{}: cannot read {}: {}", NAME, path, e)))?;
    let mut section: Option<String> = None;
    let mut out = Vec::new();
    for line in body.lines() {
        if let Some(name) = section_name(line) {
            section = Some(name.to_string());
        }
        let cells = fields(line, width);
        if cells[0].trim_matches(' ').is_empty() || cells[0].starts_with('#') {
            continue;
        }
        out.push((section.clone(), cells));
    }
    Ok(out)
}

type Sectioned = (Option<String>, Vec<String>);

fn section_name(line: &str) -> Option<&str> {
    let name = line.strip_prefix("# rule `")?.split('`').next()?;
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

// spec: guard-kit/SPEC.md §Testing — one case, spawned from inside the sandbox with the same inputs
// the harness supplied, driving the `--hook shell-guard` member directly with no front end.
fn decide(root: &str, log: &str, cmd: &str, background: Option<&str>, tool: &str, lane: &[(&str, &str)]) -> Result<String, Fault> {
    decide_payload(root, log, &payload(cmd, background, tool, Session::Main), lane)
}

fn decide_payload(root: &str, log: &str, payload: &str, lane: &[(&str, &str)]) -> Result<String, Fault> {
    let hits = format!("{}.prior-art", log);
    let (code, out, _) = ask_in(&running_binary()?, root, [log, &hits], payload, lane)?;
    // spec: guard-kit/SPEC.md §Testing — the shell form captured the guard in `$( … )`, which
    // strips every trailing newline before the ladder's emptiness arm reads it.
    Ok(classify(code, out.trim_end_matches('\n')))
}

// spec: guard-kit/SPEC.md §guard-verdict — one ask of a binary's `--hook shell-guard` from inside
// `root`, shared with the verdict arm; the friction log, then the prior-art hit log
pub(crate) fn ask(bin: &str, root: &str, logs: [&str; 2], payload: &str, sandboxed: bool) -> Result<(i32, String, String), Fault> {
    if !sandboxed {
        return ask_with(bin, root, logs, payload, &[], false);
    }
    // spec: guard-kit/SPEC.md §guard-verdict — a backgrounded Monitor verdict is asked through the
    // selector the caller exports, the one knob a sandboxed verdict keeps, as the Monitor lane pins it
    let selector = std::env::var(MONITOR_KNOB).ok();
    let lane: Vec<(&str, &str)> = selector.iter().map(|s| (MONITOR_KNOB, s.as_str())).collect();
    ask_with(bin, root, logs, payload, &lane, true)
}

// spec: guard-kit/SPEC.md §Testing — an ask's unread log rides beside its friction log, never the
// project's own.
pub(crate) fn unread_log(friction: &str) -> String {
    format!("{}.unread", friction)
}

// spec: guard-kit/SPEC.md §Testing — a sandboxed ask under a lane's own knob values alone
fn ask_in(bin: &str, root: &str, logs: [&str; 2], payload: &str, lane: &[(&str, &str)]) -> Result<(i32, String, String), Fault> {
    ask_with(bin, root, logs, payload, lane, true)
}

fn ask_with(bin: &str, root: &str, logs: [&str; 2], payload: &str, lane: &[(&str, &str)], sandboxed: bool) -> Result<(i32, String, String), Fault> {
    let mut set = vec![
        ("GUARD_KIT_LOG".to_string(), logs[0].to_string()),
        ("GUARD_KIT_PRIOR_ART_LOG".to_string(), logs[1].to_string()),
        ("GUARD_KIT_UNREAD_LOG".to_string(), unread_log(logs[0])),
        ("GATE_SDK_NATIVE_BIN".to_string(), bin.to_string()),
        ("PWD".to_string(), root.to_string()),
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
// carrying the tool name the member selects its reader by and the child id its session class names.
pub(crate) fn payload(cmd: &str, background: Option<&str>, tool: &str, session: Session) -> String {
    use crate::hook::binding::{BACKGROUND, CHILD_ID, COMMAND, TOOL_INPUT, TOOL_NAME};
    use serde_json::Value;
    let mut input = serde_json::Map::new();
    input.insert(COMMAND.to_string(), Value::String(cmd.to_string()));
    if background == Some("true") {
        input.insert(BACKGROUND.to_string(), Value::Bool(true));
    }
    let mut doc = serde_json::Map::new();
    doc.insert(TOOL_NAME.to_string(), Value::String(tool.to_string()));
    doc.insert(TOOL_INPUT.to_string(), Value::Object(input));
    match session {
        Session::Main => {}
        Session::Child => {
            doc.insert(CHILD_ID.to_string(), Value::String("guard-probe".to_string()));
        }
        Session::Unreadable => {
            doc.insert(CHILD_ID.to_string(), Value::Null);
        }
    }
    Value::Object(doc).to_string()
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

// spec: guard-kit/SPEC.md §Testing — the sandbox's five preconditions, each a case's precondition
// rather than scenery: the section enumerates them and says what turns green for the wrong reason
// when a harness builds four.
pub(crate) fn build_sandbox(base: &Path) -> Result<Sandbox, Fault> {
    let made = walk::child(base, "guard-sandbox");
    let _ = std::fs::remove_dir_all(&made);
    mkdir(&made.display().to_string())?;
    // spec: gate-sdk/SPEC.md §The crate's crosser — `sandbox.root` is composed into paths by
    // string concatenation (`at`, below), so it must be stripped, unlike a caller that only
    // compares this producer's answer against its own.
    let root = walk::canonicalize(&made)
        .map(|c| walk::normalize_abs(walk::strip_extended_prefix(&c)))
        .ok_or_else(|| Fault::tool(format!("{}: cannot resolve the sandbox {}", NAME, made.display())))?;
    let sandbox = Sandbox { root };
    let at = |rel: &str| format!("{}/{}", sandbox.root, rel);

    git(&sandbox.root, &["init", "-q"])?;
    write(&at(".gitignore"), "scratch.txt\n.tmp/\nfriction.log\n")?;
    write(&at("tracked.md"), "tracked\n")?;
    write(&at("two words.md"), "tracked\n")?;
    write(&at("scratch.txt"), "scratch\n")?;
    git(&sandbox.root, &["add", "tracked.md", "two words.md"])?;

    mkdir(&at(".tmp"))?;
    write(&at(".tmp/dead-producer.run"), "pid=2147483646 run=dead-producer\n")?;
    write(&at(".tmp/notes.txt"), "not a record\n")?;
    mkdir(&at(".tmp/held"))?;

    mkdir(&at(".claude"))?;
    write(
        &at(".claude/settings.json"),
        concat!(
            "{ \"permissions\": { \"allow\": [",
            "\"Bash(git status)\", \"Bash(ls)\", \"Bash(printf:*)\", ",
            "\"Bash(bash scripts/check-*.sh)\", \"Bash(scripts/check-*.sh *)\", ",
            "\"Bash(rm -rf .tmp/*)\", \"Bash(bash */checks/check-*.sh)\", ",
            "\"Bash(find .tmp/* -exec cat {} +)\", \"Bash(git rm -q *)\", \"Bash(gh run watch *)\"",
            "] } }\n"
        ),
    )?;
    Ok(sandbox)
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
        assert_eq!(section_name("# rule `cd_compound` — cd in a compound command"), Some("cd_compound"));
        assert_eq!(section_name("# rule `git_c_root`'s arm (d) — an export"), Some("git_c_root"));
        assert_eq!(section_name("#          rule `append_scratch`'s create grant reaches it"), None);
        assert_eq!(section_name("# rules `a` and `b`"), None);
        assert_eq!(section_name("block\tcd deploy && ls"), None);
    }

    // spec: guard-kit/SPEC.md §Testing — the backgrounding flag rides beside the command.
    #[test]
    fn the_payload_carries_the_backgrounding_flag_only_when_the_row_sets_it() {
        let main = |background, tool| payload("ls", background, tool, Session::Main);
        assert_eq!(main(None, TOOL_BASH), r#"{"tool_input":{"command":"ls"},"tool_name":"Bash"}"#);
        assert_eq!(main(Some("false"), TOOL_BASH), r#"{"tool_input":{"command":"ls"},"tool_name":"Bash"}"#);
        assert_eq!(
            main(Some("true"), TOOL_BASH),
            r#"{"tool_input":{"command":"ls","run_in_background":true},"tool_name":"Bash"}"#
        );
        assert_eq!(main(None, TOOL_POWERSHELL), r#"{"tool_input":{"command":"ls"},"tool_name":"PowerShell"}"#);
        assert_eq!(main(None, TOOL_MONITOR), r#"{"tool_input":{"command":"ls"},"tool_name":"Monitor"}"#);
    }

    // spec: guard-kit/SPEC.md §Testing — the pool's answers come back in table order whichever
    // finishes first, no two rows share a worker's logs at once, and a fault ends the list with
    // every row ahead of it answered
    #[test]
    fn the_pool_answers_in_order_and_stops_at_a_fault() {
        let busy: Vec<AtomicBool> = (0..4).map(|_| AtomicBool::new(false)).collect();
        let got = pooled(4, 40, |worker, i| {
            assert!(!busy[worker].swap(true, Ordering::SeqCst), "worker {} took two rows at once", worker);
            std::thread::sleep(std::time::Duration::from_millis(if i % 4 == 0 { 5 } else { 0 }));
            busy[worker].store(false, Ordering::SeqCst);
            Ok(i)
        });
        let got: Vec<usize> = got.into_iter().map(|r| r.unwrap_or(usize::MAX)).collect();
        assert_eq!(got, (0..40).collect::<Vec<_>>());

        let asked = AtomicUsize::new(0);
        let got = pooled(4, 4000, |_, i| {
            asked.fetch_add(1, Ordering::SeqCst);
            std::thread::sleep(std::time::Duration::from_millis(1));
            if i == 9 { Err(Fault::tool("no spawn")) } else { Ok(i) }
        });
        assert!(got.iter().take(9).all(Result::is_ok), "a row ahead of the fault went unanswered");
        assert!(got.get(9).is_some_and(Result::is_err), "the fault is not at its own row");
        assert!(asked.load(Ordering::SeqCst) < 4000, "the pool asked every row past a fault");

        assert!(pooled(4, 0, |_, i| Ok(i)).is_empty());
        assert_eq!(pooled(8, 1, |_, i| Ok(i)).len(), 1);
    }

    // spec: guard-kit/SPEC.md §Testing — a session class builds the payload the guard reads back as
    // that class, and a class off the set is none
    #[test]
    fn a_session_class_builds_the_payload_the_guard_reads_as_it() {
        for (spelled, class) in [("child", Session::Child), ("main", Session::Main), ("unreadable", Session::Unreadable)] {
            assert_eq!(session_class(spelled), Some(class));
            let doc = serde_json::from_str(&payload("ls", None, TOOL_BASH, class)).expect("a payload is JSON");
            assert_eq!(Session::read(&doc), class, "{}", spelled);
        }
        assert_eq!(session_class("Main"), None);
        for odd in ["\"\"", "7", "{}", "false"] {
            let doc = serde_json::from_str(&format!(r#"{{"agent_id":{}}}"#, odd)).expect("a payload is JSON");
            assert_eq!(Session::read(&doc), Session::Unreadable, "{}", odd);
        }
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

    // spec: guard-kit/SPEC.md §Testing — every line the Windows leg parses is a transform, an
    // eligible base and a variant the deriver made of it; an unreadable table refuses
    #[test]
    fn each_powershell_variant_line_names_its_transform_base_and_variant() {
        let kit = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../guard-kit");
        let lines = ps_variant_lines(&kit.display().to_string()).unwrap();
        let mut n = 0;
        for line in lines.lines() {
            let f: Vec<&str> = line.split('\t').collect();
            assert_eq!(f.len(), 3, "{}", line);
            assert!(guard_ps_variants::TRANSFORMS.contains(&f[0]), "{}", line);
            assert!(guard_ps_variants::derive(f[1]).iter().any(|v| v.transform == f[0] && v.cell == f[2]), "{}", line);
            n += 1;
        }
        assert!(n > 0);
        assert!(lines.lines().any(|l| l.starts_with("ps-alias-lead\t")));
        assert!(ps_variant_lines("/nonexistent").is_err());
    }
}
