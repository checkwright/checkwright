// spec: lifecycle-kit/SPEC.md §bin/enter-stage.sh — the deterministic stamp half of a stage
// transition, mechanized (judgment stays in the skill) spec: gate-sdk/SPEC.md §The non-gate arm —
// an `Arm::Run` because the exit contract is four-state and every code is load-bearing: 0 a
// stamp or a no-op, 1 a refusal, 2 a usage or configuration refusal, 3 a tool error.
use crate::ere::EreCapture;
use crate::evidence;
use crate::exit::{self, Fault};
use crate::marker::{bare, eol};
use crate::proc;
use crate::programs::{self, Program};
use crate::registry;
use crate::stages;
use crate::walk;
use std::path::{Path, PathBuf};

// spec: lifecycle-kit/SPEC.md §bin/enter-stage.sh — the declared roster: the `LIFECYCLE_KIT_*`
// family, the gate-sdk names the arm and its pre-flight gates read, and the session-role
// marker's knob the lead-journal opener writes through.
pub const KNOBS: &[&str] = crate::walk::prune_knobs!(
    "LIFECYCLE_KIT_*",
    "GATE_SDK_TMP_DIR",
    "GATE_SDK_KIT_DIRS",
    "GATE_SDK_POWERSHELL",
    "CONTEXT_KIT_SESSION_ROLE_FILE",
    "DRIFT_KIT_KPI_TARGETS",
);

// spec: lifecycle-kit/SPEC.md §bin/enter-stage.sh — the unnamed-iteration placeholder, resolved
// once: the boundary reset's header rewrite and bootstrap stamp, the boundary-require skip, and
// --rename's refusal to write it all read this rather than repeating the glyph
const UNNAMED: &str = "—";

// spec: lifecycle-kit/SPEC.md §bin/enter-stage.sh — the two pre-flight arms refuse on the same
// terms and recover the same way, so the recovery is one string rather than two that must be
// kept in step
const HELP_PREFLIGHT: &str =
    "resolve the finding above at its source and re-run enter-stage, or escalate it where it is \
     not yours to clear. A hand-written stamp is the operator's override, never a session's: the \
     workflow-state guard blocks it.";

pub fn run(args: &[String]) -> i32 {
    match dispatch(args) {
        Ok(code) => code,
        // spec: lifecycle-kit/SPEC.md §bin/enter-stage.sh — the ledger's fail-closed refusal names
        // every malformed line itself, so an empty message is the already-reported one
        Err(e) if e.is_empty() => e.status(),
        Err(e) => {
            eprintln!("enter-stage: {}", e);
            e.status()
        }
    }
}

struct Cfg {
    stages: Vec<String>,
    first_stage: String,
    queue: String,
    state: String,
    valve: String,
    gap_inbox: String,
    lesson_evidence: String,
    survey_record: String,
    lead_journal: String,
    dispatch_marker: String,
    audit_entry_stage: String,
    waiver_token: String,
    boundary_truncate: Vec<String>,
    boundary_preserve: Vec<String>,
    boundary_require: Vec<String>,
    entry_preflight: Vec<String>,
    journal_pattern: String,
    journal_require: String,
    worktree_check: String,
    worktree_re: Option<EreCapture>,
    tmpdir: String,
    role_file: String,
}

// spec: lifecycle-kit/SPEC.md §bin/enter-stage.sh — the lock pattern compiles once per run through
// the engine's one-group capture; empty is the unclassified default
fn lock_capture() -> Result<Option<EreCapture>, String> {
    let re = walk::knob_scalar("LIFECYCLE_KIT_WORKTREE_LOCK_PID_RE")?;
    if re.is_empty() {
        return Ok(None);
    }
    EreCapture::compile(&re)
        .map(Some)
        .map_err(|e| format!("LIFECYCLE_KIT_WORKTREE_LOCK_PID_RE '{}': {}", re, e))
}

fn cfg() -> Result<Cfg, String> {
    Ok(Cfg {
        stages: walk::knob_array("LIFECYCLE_KIT_STAGES")?,
        first_stage: walk::knob_scalar("LIFECYCLE_KIT_FIRST_STAGE")?,
        queue: walk::knob_scalar("LIFECYCLE_KIT_QUEUE_FILE")?,
        state: walk::knob_scalar("LIFECYCLE_KIT_STATE_FILE")?,
        valve: walk::knob_scalar("LIFECYCLE_KIT_PREFLIGHT_VALVE_FILE")?,
        gap_inbox: walk::knob_scalar("LIFECYCLE_KIT_GAP_INBOX_FILE")?,
        lesson_evidence: walk::knob_scalar("LIFECYCLE_KIT_LESSON_EVIDENCE_FILE")?,
        survey_record: walk::knob_scalar("LIFECYCLE_KIT_SURVEY_RECORD_FILE")?,
        lead_journal: walk::knob_scalar("LIFECYCLE_KIT_LEAD_JOURNAL_FILE")?,
        dispatch_marker: walk::knob_scalar("LIFECYCLE_KIT_DISPATCH_MARKER_FILE")?,
        audit_entry_stage: walk::knob_scalar("LIFECYCLE_KIT_AUDIT_ENTRY_STAGE")?,
        waiver_token: walk::knob_scalar("LIFECYCLE_KIT_WAIVER_TOKEN")?,
        boundary_truncate: walk::knob_array("LIFECYCLE_KIT_BOUNDARY_TRUNCATE")?,
        boundary_preserve: walk::knob_array("LIFECYCLE_KIT_BOUNDARY_PRESERVE")?,
        boundary_require: walk::knob_array("LIFECYCLE_KIT_BOUNDARY_REQUIRE")?,
        entry_preflight: walk::knob_array("LIFECYCLE_KIT_ENTRY_PREFLIGHT")?,
        journal_pattern: walk::knob_scalar("LIFECYCLE_KIT_STAGE_JOURNAL_PATTERN")?,
        journal_require: walk::knob_scalar("LIFECYCLE_KIT_STAGE_JOURNAL_REQUIRE")?,
        worktree_check: walk::knob_scalar("LIFECYCLE_KIT_BOUNDARY_WORKTREE_CHECK")?,
        worktree_re: lock_capture()?,
        tmpdir: walk::knob_scalar("GATE_SDK_TMP_DIR")?,
        role_file: walk::knob_scalar("CONTEXT_KIT_SESSION_ROLE_FILE")?,
    })
}

// spec: lifecycle-kit/SPEC.md §bin/enter-stage.sh — --simulate: read-only preflight, every line
// prefixed 'enter-stage (simulate):' so a transcript can never read as a stamp
struct Say {
    sim: bool,
}

impl Say {
    fn out(&self, line: &str) {
        if self.sim {
            for l in line.split('\n') {
                println!("enter-stage (simulate): {}", l);
            }
        } else {
            println!("{}", line);
        }
    }
    // spec: lifecycle-kit/SPEC.md §bin/enter-stage.sh — the recovery relay: a refusal's help line
    // is its actionable half, so it prints under --simulate too. The mode's designed consumer is
    // the lead, which gates an expensive dispatch on it
    fn help(&self, line: &str) {
        if self.sim {
            eprintln!("enter-stage (simulate):   help: {}", line);
        } else {
            eprintln!("  help: {}", line);
        }
    }
    // spec: lifecycle-kit/SPEC.md §bin/enter-stage.sh — a refused check's own output, relayed
    // verbatim by a real entry and prefixed under --simulate
    fn body(&self, text: &str) {
        let t = text.strip_suffix('\n').unwrap_or(text);
        if self.sim {
            for l in t.split('\n') {
                eprintln!("enter-stage (simulate): {}", l);
            }
        } else {
            eprintln!("{}", t);
        }
    }
}

fn usage(stages: &[String]) -> String {
    format!(
        "usage: --enter-stage [--simulate] <stage>          (stage ∈ {})\n       \
         --enter-stage [--simulate] --rename <name>  (rename the iteration: queue \
         header + column 1 of every stamp)\n       --enter-stage [--simulate] \
         --open-lead-journal  (open the lead journal under a heading keyed on the cursor, and \
         write the session-role marker)\n       \
         --enter-stage --dispatch <stage> [--waive <reason…>]  (the dispatcher: \
         pre-flight, then declare a stage-session dispatch, optionally carrying a user-ruled \
         audit waiver)\n       --enter-stage --dispatch-withdraw <stage>  \
         (withdraw a dispatch whose session ended without entering)\n       \
         --enter-stage [-h|--help]",
        stages.join(" ")
    )
}

fn read(path: &str) -> String {
    std::fs::read(path)
        .map(|b| String::from_utf8_lossy(&b).into_owned())
        .unwrap_or_default()
}

fn dispatch(args: &[String]) -> Result<i32, Fault> {
    let c = cfg().map_err(Fault::refused)?;
    let first = args.first().map(String::as_str).unwrap_or("");

    // spec: gate-sdk/SPEC.md §The bin/-tool contract — the help half; this tool's positionals are
    // membership-validated, so it owes usage on stdout at exit 0 but no leading-'-' refusal
    if first == "-h" || first == "--help" {
        println!("{}", usage(&c.stages));
        return Ok(0);
    }

    let (sim, rest) = if first == "--simulate" {
        (true, &args[1..])
    } else {
        (false, args)
    };
    let say = Say { sim };

    let op = rest.first().map(String::as_str);
    if op == Some(DISPATCH) || op == Some(DISPATCH_WITHDRAW) {
        return dispatch_form(&c, sim, rest);
    }
    if rest.first().map(String::as_str) == Some("--rename") {
        return rename(&c, &say, &rest[1..]);
    }
    if rest.first().map(String::as_str) == Some(OPEN_LEAD_JOURNAL) {
        return open_lead_journal(&c, &say, rest);
    }
    stamp(&c, &say, rest, None)
}

const OPEN_LEAD_JOURNAL: &str = "--open-lead-journal";
const DISPATCH: &str = "--dispatch";
const DISPATCH_WITHDRAW: &str = "--dispatch-withdraw";
const WAIVE: &str = "--waive";

fn marker_file(c: &Cfg) -> String {
    format!("{}/{}", c.tmpdir.trim_end_matches('/'), c.dispatch_marker)
}

// spec: lifecycle-kit/SPEC.md §bin/enter-stage.sh — one line naming `stage` leaves the marker, and
// an emptied marker is deleted; `Ok(false)` when no line names it
fn discharge_marker(c: &Cfg, stage: &str) -> Result<bool, Fault> {
    let path = marker_file(c);
    if !Path::new(&path).is_file() {
        return Ok(false);
    }
    let text = std::fs::read_to_string(&path).map_err(|e| Fault::input(format!("cannot read {}: {}", path, e)))?;
    let Some((kept, _)) = stages::marker_without(&text, stage, &c.waiver_token) else {
        return Ok(false);
    };
    if kept.is_empty() {
        std::fs::remove_file(&path).map_err(|e| Fault::tool(format!("cannot remove {}: {}", path, e)))?;
    } else {
        write_file(&path, &format!("{}\n", kept.join("\n")))?;
    }
    Ok(true)
}

// spec: lifecycle-kit/SPEC.md §bin/enter-stage.sh — the waiver the entry of `stage` would consume
// off the marker, read before the stamp so its pre-flight candidate carries it
fn marker_waiver(c: &Cfg, stage: &str) -> Option<String> {
    let text = std::fs::read_to_string(marker_file(c)).ok()?;
    stages::marker_waiver(&text, stage, &c.waiver_token)
}

// spec: lifecycle-kit/SPEC.md §bin/enter-stage.sh — `--waive <reason…>`: the reason is the rest of
// the argv joined with single spaces; `Err` carries the refusal, exit 2 and nothing written
fn waive_reason(c: &Cfg, stage: &str, words: &[String]) -> Result<String, Fault> {
    if c.waiver_token.is_empty() {
        return Err(Fault::refused("--waive has no waiver token to write — LIFECYCLE_KIT_WAIVER_TOKEN is empty, as it is on a roster with no audit stage"));
    }
    if stage != c.audit_entry_stage {
        return Err(Fault::usage(format!(
            "--waive declares an audit waiver, which only the entry of '{}' (LIFECYCLE_KIT_AUDIT_ENTRY_STAGE) reads — not '{}'",
            c.audit_entry_stage, stage
        )));
    }
    let reason = words.join(" ");
    if reason.contains(['\n', '\r']) {
        return Err(Fault::usage("--waive <reason> spans a line break — the marker holds one declaration per line"));
    }
    if reason.trim().is_empty() {
        return Err(Fault::usage("--waive takes a reason — the ruling the waiver records"));
    }
    Ok(reason.split_whitespace().collect::<Vec<_>>().join(" "))
}

// spec: lifecycle-kit/SPEC.md §bin/enter-stage.sh — --dispatch and --dispatch-withdraw: the lead's
// declaration and its withdrawal, writing scratch only and never lifecycle state
fn dispatch_form(c: &Cfg, sim: bool, rest: &[String]) -> Result<i32, Fault> {
    let form = rest[0].as_str();
    if sim {
        eprintln!(
            "enter-stage: {} takes no '--simulate' — it writes scratch only, and --dispatch runs \
             the simulate itself. Nothing written.",
            form
        );
        eprintln!("{}", usage(&c.stages));
        return Ok(exit::USAGE);
    }
    let waiving = form == DISPATCH && rest.get(2).map(String::as_str) == Some(WAIVE);
    if (rest.len() != 2 && !waiving) || rest.get(1).map_or(true, |s| s.is_empty()) {
        eprintln!("enter-stage: {} takes exactly one <stage> — nothing written.", form);
        eprintln!("{}", usage(&c.stages));
        return Ok(exit::USAGE);
    }
    let stage = &rest[1];
    if !stages::stage_known(&c.stages, stage) {
        eprintln!(
            "enter-stage: '{}' is not a lifecycle stage ({})",
            stage,
            c.stages.join(" ")
        );
        eprintln!("{}", usage(&c.stages));
        return Ok(exit::REFUSED);
    }
    let path = marker_file(c);
    if form == DISPATCH_WITHDRAW {
        if discharge_marker(c, stage)? {
            println!(
                "enter-stage: withdrew one '{}' dispatch declaration from {} (scratch; nothing \
                 tracked written).",
                stage, path
            );
        } else {
            println!(
                "enter-stage: {} holds no '{}' dispatch declaration — no-op, nothing written.",
                path, stage
            );
        }
        return Ok(0);
    }
    let waiver = if waiving {
        match waive_reason(c, stage, &rest[3..]) {
            Ok(r) => Some(r),
            Err(e) => {
                eprintln!("enter-stage: {} — nothing written.", e);
                eprintln!("{}", usage(&c.stages));
                return Ok(e.status());
            }
        }
    } else {
        None
    };
    let code = stamp(c, &Say { sim: true }, &rest[1..2], waiver.as_deref())?;
    if code != 0 {
        eprintln!(
            "enter-stage: --dispatch '{}' refused by the pre-flight above — nothing declared.",
            stage
        );
        return Ok(code);
    }
    walk::make_scratch(&c.tmpdir)
        .map_err(|e| Fault::tool(format!("cannot create the scratch dir {}: {}", c.tmpdir, e)))?;
    let line = match &waiver {
        Some(r) => format!("{} {} {}", stage, c.waiver_token, r),
        None => stage.to_string(),
    };
    append_line(&path, &line)?;
    println!(
        "enter-stage: declared a '{}' stage-session dispatch in {} — the session's own \
         --enter-stage {} discharges it; until then a commit adding no stamp reds \
         (check-dispatch-entry). If the session ends without entering, run --enter-stage \
         --dispatch-withdraw {}.",
        stage, path, stage, stage
    );
    if let Some(r) = &waiver {
        println!(
            "  note: the declaration carries an audit waiver ('{}': {}) — that entry records it \
             ahead of its stamp.",
            c.waiver_token, r
        );
    }
    Ok(0)
}

// spec: lifecycle-kit/SPEC.md §bin/enter-stage.sh — --open-lead-journal: the lead journal's opener,
// not stage motion — no stamp, no pre-flight, no queue write, nothing tracked
fn open_lead_journal(c: &Cfg, say: &Say, rest: &[String]) -> Result<i32, Fault> {
    if let Some(msg) = surplus_refusal(rest) {
        eprintln!("{}", msg);
        eprintln!("{}", usage(&c.stages));
        return Ok(exit::USAGE);
    }
    if !Path::new(&c.state).is_file() {
        eprintln!("enter-stage: state file not found: {}", c.state);
        return Ok(exit::INPUT);
    }
    let key = cursor_key(&read(&c.state));
    let heading = format!("{}{}", LEAD_OPEN_MARK, key);
    let lj = lead_journal_file(c);
    let body = read(&lj);
    let segs = lead_segments(&body);

    // spec: lifecycle-kit/SPEC.md §bin/enter-stage.sh — the no-op needs the live segment undisposed:
    // a disposed one is dropped and reopened like any other
    if let Some(last) = segs.last() {
        if last.key == Some(key.as_str()) && !last.disposed() {
            if say.sim {
                say.out(&format!(
                    "{} already opens its last segment with '{}' — the real opener would be an \
                     idempotent no-op.",
                    lj, heading
                ));
            } else {
                println!(
                    "enter-stage: {} already opens its last segment with '{}' — idempotent no-op, \
                     nothing written.",
                    lj, heading
                );
            }
            role_marker(c, say)?;
            return Ok(0);
        }
    }

    let dropped: Vec<String> = segs
        .iter()
        .filter(|s| s.disposed())
        .map(|s| s.label())
        .collect();

    if say.sim {
        say.out(&format!(
            "--open-lead-journal would append '{}' to {} — no write.",
            heading, lj
        ));
        for d in &dropped {
            say.out(&format!("would drop the disposed segment: {}", d));
        }
        role_marker(c, say)?;
        return Ok(0);
    }

    walk::make_scratch(&c.tmpdir)
        .map_err(|e| Fault::tool(format!("cannot create the scratch dir {}: {}", c.tmpdir, e)))?;
    // spec: lifecycle-kit/SPEC.md §bin/enter-stage.sh — append, never overwrite: the file is
    // rewritten only when a disposed segment is dropped, and then every other segment is kept
    if dropped.is_empty() {
        let mut add = String::new();
        if !body.is_empty() {
            if !body.ends_with('\n') {
                add.push('\n');
            }
            add.push('\n');
        }
        add.push_str(&heading);
        add.push('\n');
        append_raw(&lj, &add)?;
    } else {
        let mut kept: String = segs
            .iter()
            .filter(|s| !s.disposed())
            .flat_map(|s| s.lines.iter().copied())
            .collect();
        while kept.ends_with("\n\n") {
            kept.pop();
        }
        if !kept.is_empty() {
            if !kept.ends_with('\n') {
                kept.push('\n');
            }
            kept.push('\n');
        }
        kept.push_str(&heading);
        kept.push('\n');
        write_file(&lj, &kept)?;
    }
    println!(
        "enter-stage: opened the lead journal {} under '{}' — append under it; never overwrite the \
         file.",
        lj, heading
    );
    for d in &dropped {
        println!("  note: dropped the disposed segment: {}", d);
    }
    role_marker(c, say)?;
    Ok(0)
}

// spec: lifecycle-kit/SPEC.md §bin/enter-stage.sh — the opener writes the session-role marker: the
// lead's id, a held line left alone, an underived id a skip at exit 0, an unwritable marker exit 3
fn role_marker(c: &Cfg, say: &Say) -> Result<(), Fault> {
    let path = &c.role_file;
    let id = match crate::emit::session_id::inputs().and_then(|i| crate::emit::session_id::lead(&i)) {
        Ok(id) => id,
        Err(e) => {
            let skip = format!(
                "the session-role marker {} — the session id did not derive ({}); the journal is \
                 opened, and only the executor-facing suppression is lost.",
                path, e
            );
            if say.sim {
                say.out(&format!("would skip {}", skip));
            } else {
                eprintln!("enter-stage: skipped {}", skip);
            }
            return Ok(());
        }
    };
    let line = format!("lead {}", id);
    let held = read(path);
    if held.strip_suffix('\n').unwrap_or(&held) == line {
        if say.sim {
            say.out(&format!(
                "the session-role marker {} already holds '{}' — the real opener would leave it \
                 alone.",
                path, line
            ));
        } else {
            println!(
                "enter-stage: the session-role marker {} already holds '{}' — left alone.",
                path, line
            );
        }
        return Ok(());
    }
    if say.sim {
        say.out(&format!(
            "would write '{}' to the session-role marker {} — no write.",
            line, path
        ));
        return Ok(());
    }
    if let Some(dir) = Path::new(path).parent().filter(|d| !d.as_os_str().is_empty()) {
        std::fs::create_dir_all(dir).map_err(|e| {
            Fault::tool(format!("cannot create the session-role marker's dir {}: {}", dir.display(), e))
        })?;
    }
    write_file(path, &format!("{}\n", line))?;
    println!("enter-stage: wrote '{}' to the session-role marker {}.", line, path);
    Ok(())
}

// spec: lifecycle-kit/SPEC.md §bin/enter-stage.sh — --rename: the two-surface iteration rename in
// one motion, no stamp appended and no stage token written, so the cursor is untouched and this
// is not stage motion
fn rename(c: &Cfg, say: &Say, rest: &[String]) -> Result<i32, Fault> {
    if rest.len() != 1 {
        eprintln!("enter-stage: --rename takes exactly one <name> — nothing written.");
        eprintln!("{}", usage(&c.stages));
        return Ok(exit::USAGE);
    }
    let name = &rest[0];
    if name.is_empty() {
        eprintln!("enter-stage: --rename <name> is empty — nothing written.");
        return Ok(exit::USAGE);
    }
    // spec: lifecycle-kit/SPEC.md §bin/enter-stage.sh — the placeholder refusal precedes the slug
    // grammar that would already reject it, so a session trying to un-name an iteration is told
    // which writer owns that value rather than that its name is malformed
    if name == UNNAMED {
        eprintln!(
            "enter-stage: --rename must not write the unnamed placeholder '{}' — only the \
             iteration-boundary reset writes it; nothing written.",
            UNNAMED
        );
        return Ok(exit::USAGE);
    }
    // spec: lifecycle-kit/SPEC.md §bin/enter-stage.sh — the slug grammar is a refusal because
    // column 1 is whitespace-delimited: a two-word name silently shifts every field of every stamp
    if !is_slug(name) {
        eprintln!(
            "enter-stage: --rename '{}' is not a queue slug ([a-z0-9][a-z0-9-]*) — nothing written.",
            name
        );
        return Ok(exit::USAGE);
    }
    if !Path::new(&c.queue).is_file() {
        eprintln!("enter-stage: queue file not found: {}", c.queue);
        return Ok(exit::INPUT);
    }
    if !Path::new(&c.state).is_file() {
        eprintln!("enter-stage: state file not found: {}", c.state);
        return Ok(exit::INPUT);
    }

    let queue_text = read(&c.queue);
    let state_text = read(&c.state);
    let hdr = match stages::header(&queue_text) {
        Some(h) => h.to_string(),
        None => {
            eprintln!(
                "enter-stage: no '## Iteration:' header in {} — nothing written.",
                c.queue
            );
            return Ok(exit::INPUT);
        }
    };
    let cur = stages::header_iter(&hdr);
    let moves = stages::data_lines(&state_text)
        .iter()
        .filter(|l| stages::stamp_iteration(l) != name.as_str())
        .count();

    if cur == *name && moves == 0 {
        if say.sim {
            println!(
                "enter-stage (simulate): the iteration is already named '{}' in {} and in every \
                 stamp of {} — the real rename would be an idempotent no-op.",
                name, c.queue, c.state
            );
            return Ok(0);
        }
        println!(
            "enter-stage: the iteration is already named '{}' in {} and in every stamp of {} — \
             idempotent no-op, nothing written.",
            name, c.queue, c.state
        );
        return Ok(0);
    }

    if held_by_an_earlier(c, &state_text, name)? {
        eprintln!(
            "enter-stage: --rename '{}' is the name of an earlier iteration in the history of {}, and \
             DRIFT_KIT_KPI_TARGETS binds a measure whose review is recorded by iteration name, so that \
             one's record would pass for this one's — take another name; nothing written.",
            name, c.state
        );
        return Ok(exit::USAGE);
    }

    let new_queue = rewrite_header(&queue_text, name);
    let new_state = rewrite_column_one(&state_text, name);

    // spec: lifecycle-kit/SPEC.md §bin/enter-stage.sh — the columns-2-to-last witness: the writer
    // proves it touched only the field it meant to.
    if fields_two_to_last(&state_text) != fields_two_to_last(&new_state) {
        eprintln!(
            "enter-stage: the rename would alter columns 2 through NF (stage, session id, date, \
             head) of {} — refusing, nothing written.",
            c.state
        );
        return Ok(exit::INPUT);
    }

    let scratch = Scratch::new(&c.tmpdir, "rename.", say.sim)?;
    let tq = scratch.path("queue");
    let ts = scratch.path("state");
    write_file(&tq, &new_queue)?;
    write_file(&ts, &new_state)?;

    // spec: lifecycle-kit/SPEC.md §bin/enter-stage.sh — the rename pre-flight names the gate and
    // never a substrate: the resolver yields the shell member's argv or the binary's, and a gate
    // it cannot dispatch is exit 3 — never a rename that proceeds unchecked
    match preflight_gate("check-stage-evidence", &tq, &ts)? {
        GateRun::Undispatchable => {
            eprintln!(
                "enter-stage: check-stage-evidence could not be dispatched (see above) — the \
                 rename could not be pre-flighted; nothing written."
            );
            return Ok(exit::TOOL);
        }
        GateRun::Refused(out) => {
            if say.sim {
                eprintln!(
                    "enter-stage (simulate): check-stage-evidence would refuse the rename to '{}':",
                    name
                );
            } else {
                eprintln!(
                    "enter-stage: check-stage-evidence refuses the rename to '{}' — nothing written:",
                    name
                );
            }
            say.body(&out);
            return Ok(1);
        }
        GateRun::Passed => {}
    }

    super::rewrite::writable_all([&c.queue, &c.state])?;
    if say.sim {
        say.out(&format!(
            "--rename '{}' would rewrite both surfaces — no write:",
            name
        ));
        say.out(&format!(
            "{}: '## Iteration: {}' -> '## Iteration: {}'",
            c.queue, cur, name
        ));
        say.out(&format!(
            "{}: column 1 of {} stamp(s) -> '{}'; columns 2 through NF proved unchanged",
            c.state, moves, name
        ));
        return Ok(0);
    }

    // spec: lifecycle-kit/SPEC.md §bin/enter-stage.sh — the rename is a whole-file rewrite by
    // construction (every data line's column 1 moves), which is why it is the writer's own mode
    // rather than an append like the stamp path
    write_file(&c.queue, &new_queue)?;
    write_file(&c.state, &new_state)?;
    println!(
        "enter-stage: renamed the iteration to '{}' — header in {}, column 1 of {} stamp(s) in \
         {}; columns 2 through NF proved unchanged.",
        name, c.queue, moves, c.state
    );
    println!(
        "  next: commit {} and {} together — the rename writes both, and check-stage-evidence \
         requires them to agree.",
        c.queue, c.state
    );
    if let Some(l) = stages::last_added_stamp(&new_state, &state_text, &c.stages) {
        println!("  subject: {}", stages::rename_subject(stages::stamp_stage(l), name));
    }
    Ok(0)
}

fn is_slug(s: &str) -> bool {
    let mut it = s.bytes();
    match it.next() {
        Some(b) if b.is_ascii_lowercase() || b.is_ascii_digit() => {}
        _ => return false,
    }
    it.all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
}

fn rewrite_header(text: &str, name: &str) -> String {
    let mut done = false;
    let mut out = String::new();
    for l in lines_with_ends(text) {
        if !done && l.starts_with("## Iteration:") {
            out.push_str(&format!("## Iteration: {}{}", name, eol(text)));
            done = true;
            continue;
        }
        out.push_str(l);
    }
    out
}

// spec: lifecycle-kit/SPEC.md §The iteration boundary — the set record drop and the blank lines it keeps
fn drop_set_record(text: &str) -> (String, bool) {
    let lines = lines_with_ends(text);
    let bare = |l: &str| l.trim_end_matches('\n').trim_end_matches('\r').to_string();
    let Some(hdr) = lines.iter().position(|l| l.starts_with("## Iteration:")) else {
        return (text.to_string(), false);
    };
    let end = (hdr + 1..lines.len())
        .find(|&i| {
            let b = bare(lines[i]);
            is_separator(&b) || b.starts_with("## ")
        })
        .unwrap_or(lines.len());
    let Some(open) = (hdr + 1..end).find(|&i| bare(lines[i]).trim() == "**Set record**") else {
        return (text.to_string(), false);
    };
    let blank = |i: usize| bare(lines[i]).trim().is_empty();
    let mut last = end;
    while last > open + 1 && blank(last - 1) {
        last -= 1;
    }
    let mut from = open;
    while from > hdr + 1 && blank(from - 1) {
        from -= 1;
    }
    let mut gap = false;
    if from > hdr + 1 && last < lines.len() && is_separator(&bare(lines[last])) {
        if from < open {
            from += 1;
        } else {
            gap = true;
        }
    }
    let mut out = String::new();
    for (i, l) in lines.iter().enumerate() {
        if i == last && gap {
            out.push_str(eol(text));
        }
        if i < from || i >= last {
            out.push_str(l);
        }
    }
    (out, true)
}

// spec: lifecycle-kit/SPEC.md §bin/enter-stage.sh — every data line's column 1 is rewritten, not
// only the last: the first-stage entry truncates the state file, so every line below the
// separator belongs to the current iteration by construction — which is what check-stage-evidence
fn rewrite_column_one(text: &str, name: &str) -> String {
    let mut out = String::new();
    let mut below = false;
    for l in lines_with_ends(text) {
        let bare = l.trim_end_matches(['\n', '\r']);
        if !below {
            out.push_str(l);
            if is_separator(bare) {
                below = true;
            }
            continue;
        }
        if bare.split_whitespace().next().is_none() {
            out.push_str(l);
            continue;
        }
        let mut f: Vec<&str> = bare.split_whitespace().collect();
        f[0] = name;
        out.push_str(&f.join(" "));
        out.push_str(eol(text));
    }
    out
}

fn fields_two_to_last(text: &str) -> Vec<String> {
    stages::data_lines(text)
        .iter()
        .map(|l| {
            l.split_whitespace()
                .skip(1)
                .collect::<Vec<&str>>()
                .join(" ")
        })
        .collect()
}

// spec: lifecycle-kit/SPEC.md §bin/enter-stage.sh — the surplus-argument refusal; the '--simulate'
// branch names the flag-first spelling because that is the misuse the refusal exists to catch
fn surplus_refusal(rest: &[String]) -> Option<String> {
    let surplus = rest.get(1)?;
    let (before, after, operand) = if rest[0] == OPEN_LEAD_JOURNAL {
        (OPEN_LEAD_JOURNAL, OPEN_LEAD_JOURNAL, OPEN_LEAD_JOURNAL)
    } else {
        ("the stage", "the stage name", "<stage>")
    };
    Some(if surplus == "--simulate" {
        format!(
            "enter-stage: '--simulate' is read before {}, never after it — spell it \
             '--enter-stage --simulate {}'. Nothing written.",
            before, operand
        )
    } else {
        format!(
            "enter-stage: unexpected argument '{}' after {} — nothing written.",
            surplus, after
        )
    })
}

fn stamp(c: &Cfg, say: &Say, rest: &[String], declared: Option<&str>) -> Result<i32, Fault> {
    // spec: lifecycle-kit/SPEC.md §bin/enter-stage.sh — refuse before parsing anything, so the
    // fail-closed rule reaches the argument the tool cannot act on rather than dropping it
    if let Some(msg) = surplus_refusal(rest) {
        eprintln!("{}", msg);
        eprintln!("{}", usage(&c.stages));
        return Ok(exit::USAGE);
    }
    let stage = match rest.first() {
        Some(s) if !s.is_empty() => s.clone(),
        _ => {
            eprintln!("{}", usage(&c.stages));
            return Ok(exit::USAGE);
        }
    };
    if !stages::stage_known(&c.stages, &stage) {
        eprintln!(
            "enter-stage: '{}' is not a lifecycle stage ({})",
            stage,
            c.stages.join(" ")
        );
        eprintln!("{}", usage(&c.stages));
        return Ok(exit::REFUSED);
    }
    if !Path::new(&c.queue).is_file() {
        eprintln!("enter-stage: queue file not found: {}", c.queue);
        return Ok(exit::INPUT);
    }
    if !Path::new(&c.state).is_file() {
        eprintln!("enter-stage: state file not found: {}", c.state);
        return Ok(exit::INPUT);
    }

    let queue_text = read(&c.queue);
    let state_text = read(&c.state);
    let hdr = stages::header(&queue_text).unwrap_or("").to_string();
    let cur_iter = if hdr.is_empty() {
        String::new()
    } else {
        stages::header_iter(&hdr)
    };
    let first = stage == c.first_stage;
    let stamp_iter = if first {
        UNNAMED.to_string()
    } else {
        cur_iter.clone()
    };

    // spec: lifecycle-kit/SPEC.md §The state machine — a boundary whose scratch directory is no scratch
    // directory is refused ahead of every write, a simulated one alike, and a repository git refuses
    // ahead of that, since git answers nothing about the directory there
    let mut scratch_root = None;
    if first {
        if c.worktree_check == "1" {
            inside_git()?;
        }
        let here = walk::cwd().map_err(Fault::tool)?;
        let leaves = walk::Leaves { knob: "LIFECYCLE_KIT_BOUNDARY_PRESERVE", path: &|f| wipe_leaves(f, &c.boundary_preserve) };
        match walk::sweep_root(&here, &c.tmpdir, &[&c.queue, &c.state], &leaves) {
            Ok(root) => scratch_root = root,
            Err((why, help)) => {
                eprintln!(
                    "enter-stage: GATE_SDK_TMP_DIR is '{}', which {} — the boundary empties that directory, \
                     so nothing was deleted or stamped.\n  help: {}",
                    c.tmpdir, why, help
                );
                return Ok(exit::REFUSED);
            }
        }
    }

    // spec: lifecycle-kit/SPEC.md §bin/enter-stage.sh — the session id is derived **in process**:
    // after the port this arm sits behind the front-end that cds to the git toplevel, so the cwd
    // source 3 slugs is the project directory the harness keys transcripts on.
    let id = crate::emit::session_id::emit(&[])
        .map_err(|e| Fault::input(format!("could not read the session id ({}) — nothing written.", e)))?
        .trim()
        .to_string();
    let today = date_today()?;
    // spec: lifecycle-kit/SPEC.md §bin/enter-stage.sh — the sole production writer of <head>, read
    // in the state file's own work tree at the instant of the append; 'none' where there is no work
    // tree or no commit to name is a value, never an omission
    let head_at = head_of(&c.state);
    let stamp_line = format!("{} {} {} {} {}", stamp_iter, stage, id, today, head_at);

    // spec: lifecycle-kit/SPEC.md §The state machine — the idempotence guard keys on the head
    // too, so a re-entry after HEAD moved appends rather than reporting a no-op: re-running this
    // tool IS the stated remedy for a stale recorded head, and a guard blind to the head would
    if let Some(last) = stages::data_lines(&state_text).last() {
        if stages::stamp_iteration(last) == stamp_iter
            && stages::stamp_stage(last) == stage
            && stages::stamp_id(last) == Some(id.as_str())
            && stages::stamp_head(last) == Some(head_at.as_str())
        {
            if say.sim {
                println!(
                    "enter-stage (simulate): '{}' is already the last stamp in {} — the real entry \
                     would be an idempotent no-op.",
                    stamp_line, c.state
                );
                return Ok(0);
            }
            println!(
                "enter-stage: '{}' already stamped in {} — idempotent no-op, nothing written.",
                stamp_line, c.state
            );
            return Ok(0);
        }
    }

    // spec: lifecycle-kit/SPEC.md §bin/enter-stage.sh — the dispatcher's declared waiver is written
    // by the entry consuming it, ahead of its stamp, unless the iteration already carries one; a
    // boundary entry is never an audit entry and records none
    let waiver = if first {
        None
    } else {
        declared.map(str::to_string).or_else(|| marker_waiver(c, &stage))
    };
    let already_waived = stages::data_lines(&state_text)
        .iter()
        .any(|l| stages::stamp_iteration(l) == stamp_iter && stages::stamp_stage(l) == c.waiver_token);
    let waiver_line = waiver
        .as_ref()
        .filter(|_| !already_waived)
        .map(|_| format!("{} {} {} {} {}", stamp_iter, c.waiver_token, id, today, head_at));
    let end = eol(&state_text);
    let ended = state_text.is_empty() || state_text.ends_with('\n');
    let appended = format!(
        "{}{}{}{end}",
        if ended { "" } else { end },
        waiver_line.as_ref().map_or_else(String::new, |w| format!("{}{end}", w)),
        stamp_line
    );

    let scratch = Scratch::new(&c.tmpdir, "", say.sim)?;
    let tmpstate = scratch.path("state");
    let tmpqueue = scratch.path("queue");
    let mut truncated: Vec<String> = Vec::new();
    let mut wiped = Wiped::default();
    let mut unspared: Vec<String> = Vec::new();

    // spec: lifecycle-kit/SPEC.md §bin/enter-stage.sh — the pre-flight hand-off: the cursor is
    // the last stamp, so the temp file carrying the candidate transition is the STATE file, not
    // the queue.
    let new_queue_boundary;
    let mut set_record_dropped = false;
    let pre_queue: &str = if first {
        let (kept, dropped) = drop_set_record(&queue_text);
        set_record_dropped = dropped;
        new_queue_boundary = rewrite_header(&kept, UNNAMED);
        write_file(&tmpqueue, &new_queue_boundary)?;
        let header_only = through_separator(&state_text);
        write_file(&tmpstate, &format!("{}{end}{end}{}{end}", header_only, stamp_line))?;
        &tmpqueue
    } else {
        write_file(&tmpstate, &format!("{}{}", state_text, appended))?;
        &c.queue
    };

    // spec: lifecycle-kit/SPEC.md §bin/enter-stage.sh — the built-in pre-flight names the gate and
    // never a substrate, the rename pre-flight's own resolution: a gate it cannot dispatch is
    // exit 3, never an entry that proceeds unchecked.
    match preflight_gate("check-stage-entry", pre_queue, &tmpstate)? {
        GateRun::Undispatchable => {
            eprintln!(
                "enter-stage: check-stage-entry could not be dispatched (see above) — the entry \
                 could not be pre-flighted; nothing written."
            );
            return Ok(exit::TOOL);
        }
        GateRun::Refused(out) => {
            if say.sim {
                eprintln!(
                    "enter-stage (simulate): check-stage-entry would refuse the entry to '{}':",
                    stage
                );
            } else {
                eprintln!(
                    "enter-stage: check-stage-entry refuses the entry to '{}' — nothing written:",
                    stage
                );
            }
            say.body(&out);
            say.help(HELP_PREFLIGHT);
            return Ok(1);
        }
        GateRun::Passed => {}
    }

    let mut valve = Valve::new();
    // spec: lifecycle-kit/SPEC.md §bin/enter-stage.sh — LIFECYCLE_KIT_ENTRY_PREFLIGHT: each entry
    // matching the entered stage runs after the built-in pre-flight with the same '<queue> <state>'
    // argv the built-in gets; a non-zero exit refuses the entry, nothing written
    for pf in &c.entry_preflight {
        let Some((key, cmd)) = pf.split_once('=') else {
            continue;
        };
        if key != stage {
            continue;
        }
        let argv: Vec<String> = cmd.split_whitespace().map(String::from).collect();
        if argv.is_empty() {
            continue;
        }
        let out = run_preflight_command(&argv, pre_queue, &tmpstate)?;
        if out.ok {
            continue;
        }
        // spec: lifecycle-kit/SPEC.md §bin/enter-stage.sh — the valve reaches this arm and no
        // other: LIFECYCLE_KIT_ENTRY_PREFLIGHT is the consumer-wired precondition, and a
        // consumer-wired precondition is the only one whose deadlock a consumer can reach at all
        valve.query(c, &cur_iter, &stage)?;
        if valve.armed {
            valve.report.push(format!(
                "the pre-flight valve admitted this entry past a refusing \
                 LIFECYCLE_KIT_ENTRY_PREFLIGHT command for '{}' — the findings it would have \
                 refused on:",
                stage
            ));
            valve.report.push(indent_two(&out.text));
            continue;
        }
        if say.sim {
            eprintln!(
                "enter-stage (simulate): LIFECYCLE_KIT_ENTRY_PREFLIGHT command for '{}' would \
                 refuse the entry:",
                stage
            );
        } else {
            eprintln!(
                "enter-stage: LIFECYCLE_KIT_ENTRY_PREFLIGHT command for '{}' refuses the entry — \
                 nothing written:",
                stage
            );
        }
        say.body(&out.text);
        say.help(HELP_PREFLIGHT);
        // spec: lifecycle-kit/SPEC.md §bin/enter-stage.sh — the refusal names the configured
        // ledger and its state, so a typo'd path cannot masquerade as a never-armed valve
        if !c.valve.is_empty() {
            let why = if Path::new(&c.valve).is_file() {
                format!("carries no 'armed' line for '{} {}'", cur_iter, stage)
            } else {
                "does not exist (header-only is its resting state, so this is 'not armed' rather \
                 than an error — check the path if you meant to arm it)"
                    .to_string()
            };
            say.help(&format!(
                "or, for the one cause the pre-flight valve is sanctioned for — a stage whose \
                 entry pre-flight is refused by a precondition only a later stage can clear — \
                 append '{} {} armed <reason>' to the valve ledger {}, which {}, and re-run \
                 enter-stage {}. Reaching for it twice in one iteration is the failure rather than \
                 a supported mode, and the admitted entry prints the count that makes the second \
                 reach visible.",
                cur_iter, stage, c.valve, why, stage
            ));
        }
        return Ok(1);
    }

    // spec: lifecycle-kit/SPEC.md §bin/enter-stage.sh — the predecessor-journal assertion, the
    // same refusal contract as the boundary-precondition family: exit 1, the expected path
    // printed, nothing written.
    let mut skipped: Option<String> = None;
    if !first && c.journal_require == "1" {
        let pred_stage = stages::current_stage(&state_text);
        if !pred_stage.is_empty() {
            let pred_journal = journal_path(&c.journal_pattern, &pred_stage);
            let pred_file = repo_anchored(&pred_journal).map_err(Fault::tool)?;
            // spec: lifecycle-kit/SPEC.md §bin/enter-stage.sh — three-way, because the opener made
            // unwritten a state distinct from absent: absent means this tool never ran for that
            // stage, unwritten means it ran and the session did not
            let why = if !Path::new(&pred_file).is_file() {
                Some("does not exist")
            } else if std::fs::metadata(&pred_file).map(|m| m.len()).unwrap_or(0) == 0 {
                Some("is empty")
            } else if !journal_written(&pred_file) {
                Some(
                    "carries only this tool's own opening line(s) — it was opened at that stage's \
                     entry and never written into",
                )
            } else {
                None
            };
            // spec: lifecycle-kit/SPEC.md §bin/enter-stage.sh — side by side, the stage named is the
            // one being entered: no predecessor to assert, so the check is skipped and says so
            if pred_stage == stage {
                let lines = stages::data_lines(&state_text);
                let holder = lines.last().and_then(|l| stages::stamp_id(l)).unwrap_or("no session");
                skipped = Some(format!(
                    "note: the predecessor-journal check was skipped — the cursor already names '{}', \
                     held by session {}{}.",
                    stage,
                    holder,
                    why.map(|w| format!("; {} {}", pred_journal, w)).unwrap_or_default()
                ));
            } else if let Some(why) = why {
                if say.sim {
                    eprintln!(
                        "enter-stage (simulate): entry to '{}' would be refused — the predecessor \
                         stage '{}' left no resume journal: {} {}.",
                        stage, pred_stage, pred_journal, why
                    );
                } else {
                    eprintln!(
                        "enter-stage: entry to '{}' refused — the predecessor stage '{}' left no \
                         resume journal: {} {} (nothing written).",
                        stage, pred_stage, pred_journal, why
                    );
                }
                say.help(&format!(
                    "append to {} yourself, stating plainly that '{}' left none, then re-run \
                     enter-stage {}. The assertion is evadable by design and this is the escape: \
                     what it buys is that the absence becomes deliberate and written instead of \
                     silent and unnoticed, at the one moment someone is looking. Where the file \
                     exists, its opening line already names the session that owed it and when, so \
                     the stand-in is an append under a header rather than a record invented from \
                     nothing.",
                    pred_journal, pred_stage, stage
                ));
                return Ok(1);
            }
        }
    }

    // spec: lifecycle-kit/SPEC.md §bin/enter-stage.sh — the iteration-boundary entry refuses on a
    // non-empty ## Lessons Learned: an untriaged lesson must not cross into the next iteration
    if first {
        let lessons = section_bullets(&queue_text, "## Lessons Learned");
        if !lessons.is_empty() {
            let body = lessons.join("\n");
            if say.sim {
                eprintln!(
                    "enter-stage (simulate): iteration-boundary entry to '{}' would be refused — \
                     ## Lessons Learned is non-empty:",
                    stage
                );
            } else {
                eprintln!(
                    "enter-stage: iteration-boundary entry to '{}' refused — ## Lessons Learned is \
                     non-empty; the close stage must disposition every lesson before the next \
                     iteration begins (nothing written):",
                    stage
                );
            }
            say.body(&body);
            say.help(&format!(
                "run the close ritual's disposition step (rule/task/harvest/discard, stamping {}), \
                 clear the section, then re-run enter-stage {}.",
                c.lesson_evidence, stage
            ));
            return Ok(1);
        }
    }

    // spec: lifecycle-kit/SPEC.md §The committed gap inbox — the iteration-boundary gap-inbox
    // check: one detector (any bullet), two dispositions. Close-skipped refuses as it always did;
    // post-close admits, because no stage of the closing iteration is coming back.
    if first && Path::new(&c.gap_inbox).is_file() {
        let gaps: Vec<String> = read(&c.gap_inbox)
            .lines()
            .filter(|l| is_bullet(l))
            .map(String::from)
            .collect();
        if !gaps.is_empty() {
            let n = gaps.len();
            let body = gaps.join("\n");
            let cursor = stages::current_stage(&state_text);
            let closing = c.stages.last().cloned().unwrap_or_default();
            // spec: lifecycle-kit/SPEC.md §The committed gap inbox — the discriminator, one cursor
            // read shared with the --emit-file-gap arm. A never-named closing iteration has no
            // close to have skipped, and a boundary with no cursor at all is that case too.
            if cur_iter == UNNAMED || cursor == closing || cursor.is_empty() {
                if say.sim {
                    eprintln!(
                        "enter-stage (simulate): iteration-boundary entry to '{}' would not refuse \
                         for the gap inbox — it would carry {} bullet(s) from {} into '{}''s own \
                         intake:",
                        stage, n, c.gap_inbox, stage
                    );
                } else {
                    eprintln!(
                        "enter-stage: {} holds {} bullet(s) and no stage of the closing iteration \
                         is coming back for them — they do not refuse this entry; they are this \
                         iteration's '{}' intake:",
                        c.gap_inbox, n, stage
                    );
                }
                say.body(&body);
                say.help(&format!(
                    "disposition each bullet in this session, after the stamp: promote it to a \
                     queue entry, fix it inline, or discard it with cause in the commit message — \
                     then truncate {} to its header in the same commit. Deleting a bullet without \
                     a disposition is not a drain.",
                    c.gap_inbox
                ));
                say.help(
                    "a promoted entry's provenance sentence carries the bullet's own date and \
                     names the iteration whose close generated it — the finding's disposition \
                     lands in this iteration's ledger, and saying so is what keeps that legible.",
                );
            } else {
                if say.sim {
                    eprintln!(
                        "enter-stage (simulate): iteration-boundary entry to '{}' would be refused \
                         — {} holds {} untriaged gap bullet(s) and the cursor never reached '{}', \
                         the closing stage of '{}':",
                        stage, c.gap_inbox, n, closing, cur_iter
                    );
                } else {
                    eprintln!(
                        "enter-stage: iteration-boundary entry to '{}' refused — {} holds {} \
                         untriaged gap bullet(s) and the cursor never reached '{}', the closing \
                         stage of '{}' (nothing written):",
                        stage, c.gap_inbox, n, closing, cur_iter
                    );
                }
                say.body(&body);
                say.help(&format!(
                    "run the closing stage's gap-drain step — disposition each bullet (promote to \
                     a deferred entry, fix inline, or discard with cause in the \
                     commit message), truncate the inbox to its header, then re-run enter-stage {}.",
                    stage
                ));
                return Ok(1);
            }
        }
    }

    // spec: lifecycle-kit/SPEC.md §bin/enter-stage.sh — the iteration-boundary linked-worktree
    // refusal: at an iteration boundary no linked worktree should be live.
    if first && c.worktree_check == "1" && inside_git()? {
        let rows = worktree_scan(c.worktree_re.as_ref());
        if !rows.is_empty() {
            let mut lines: Vec<String> = Vec::new();
            let (mut live, mut orphaned, mut unclassified) = (0, 0, 0);
            for r in &rows {
                match r.class {
                    Class::Live => {
                        live += 1;
                        lines.push(format!(
                            "live         {} — lock reason names pid {}; {}",
                            r.path,
                            r.pid,
                            worktree_loss(&r.path, &r.head)
                        ));
                    }
                    Class::Orphaned => {
                        orphaned += 1;
                        lines.push(format!(
                            "orphaned     {} — {}",
                            r.path,
                            worktree_loss(&r.path, &r.head)
                        ));
                    }
                    Class::Unclassified => {
                        unclassified += 1;
                        lines.push(format!(
                            "unclassified {} — {}",
                            r.path,
                            worktree_loss(&r.path, &r.head)
                        ));
                    }
                }
            }
            if say.sim {
                eprintln!(
                    "enter-stage (simulate): iteration-boundary entry to '{}' would be refused — \
                     {} linked worktree(s) still stand:",
                    stage,
                    rows.len()
                );
            } else {
                eprintln!(
                    "enter-stage: iteration-boundary entry to '{}' refused — {} linked worktree(s) \
                     still stand (nothing written):",
                    stage,
                    rows.len()
                );
            }
            say.body(&lines.join("\n"));
            if live > 0 {
                say.help(&format!(
                    "a live reading says the pid in the lock reason is alive; it is NOT evidence \
                     that an agent still holds this path. Where a harness locks with the pid of \
                     the process supervising its agents, that pid outlives every one of them and \
                     stays alive for as long as this session does, so waiting for it never \
                     returns. Establish the holder from the dispatch you know is in flight, never \
                     from the pid: with one in flight, wait for that child and re-run enter-stage \
                     {}. With none, the path is residue — where the loss report beside it says \
                     removal is lossless, reap it with 'git worktree unlock <path>' then 'git \
                     worktree remove <path>' with NO force (an unforced remove refuses on its own \
                     if the path holds modified or untracked files) and delete the branch ref it \
                     leaves behind. Read that loss gate literally: git's refusal covers the dirty \
                     half only, so a clean path whose branch carries commits removes without a \
                     complaint and the branch delete then takes those commits with it. A path the \
                     report does not call lossless: leave it standing and surface it.",
                    stage
                ));
            }
            if orphaned > 0 {
                say.help(
                    "an orphaned worktree's holder is gone, so its lock states a fact that has \
                     become false: reap it with 'git worktree remove --force --force <path>' — git \
                     requires --force TWICE to remove a LOCKED worktree, once being enough only \
                     for an unlocked dirty one — and delete the branch ref it leaves behind, since \
                     'worktree remove' clears the directory only and a reap that stops there \
                     accretes refs this check cannot see.",
                );
            }
            if unclassified > 0 {
                say.help(&format!(
                    "reap each path with 'git worktree remove <path>' (or --force where the child \
                     left it locked) and delete the branch ref it leaves behind — 'worktree \
                     remove' clears the directory only, so a reap that stops there accretes refs \
                     this check cannot see. Then re-run enter-stage {}.",
                    stage
                ));
            }
            return Ok(1);
        }
    }

    // spec: lifecycle-kit/SPEC.md §bin/enter-stage.sh — the mid-iteration worktree advisory: the
    // same scan away from the boundary, orphaned paths only and never a refusal.
    if !first && c.worktree_check == "1" && inside_git()? {
        let adv: Vec<String> = worktree_scan(c.worktree_re.as_ref())
            .iter()
            .filter(|r| matches!(r.class, Class::Orphaned))
            .map(|r| format!("orphaned     {} — {}", r.path, worktree_loss(&r.path, &r.head)))
            .collect();
        if !adv.is_empty() {
            if say.sim {
                eprintln!(
                    "enter-stage (simulate): {} orphaned worktree(s) stand — advisory, this entry \
                     would not refuse:",
                    adv.len()
                );
            } else {
                eprintln!(
                    "enter-stage: {} orphaned worktree(s) stand — advisory, this entry is not \
                     refused:",
                    adv.len()
                );
            }
            say.body(&adv.join("\n"));
            say.help(
                "the holder of each is gone: reap with 'git worktree remove --force --force \
                 <path>' and delete the branch ref it leaves behind. Left standing they refuse the \
                 next iteration boundary.",
            );
        }
    }

    // spec: lifecycle-kit/SPEC.md §bin/enter-stage.sh — LIFECYCLE_KIT_BOUNDARY_REQUIRE: at the
    // iteration boundary each member must carry a data line whose first token is the closing
    // iteration's name, else the entry refuses (fail-closed on a missing file)
    if first && cur_iter != UNNAMED {
        for br in &c.boundary_require {
            let msg = if !Path::new(br).is_file() {
                Some(format!(
                    "required boundary file not found: {}",
                    br
                ))
            } else if !names_iteration(&read(br), &cur_iter) {
                Some(format!(
                    "no line naming the closing iteration '{}' in {}",
                    cur_iter, br
                ))
            } else {
                None
            };
            let Some(msg) = msg else { continue };
            if say.sim {
                eprintln!(
                    "enter-stage (simulate): iteration-boundary entry to '{}' would be refused — {}",
                    stage, msg
                );
            } else {
                eprintln!(
                    "enter-stage: iteration-boundary entry to '{}' refused — {} (nothing written).",
                    stage, msg
                );
            }
            say.help(&format!(
                "the closing iteration owes {} a line whose first word is its name, written by the \
                 step that file belongs to: '<iteration> release <version|none> — <basis>' for a \
                 release disposition, --emit kpi-review --record for the measure review.",
                br
            ));
            return Ok(1);
        }
    }

    // spec: lifecycle-kit/SPEC.md §bin/enter-stage.sh — the two kit-owned surfaces (lesson
    // evidence, survey record) reset as built-in members
    let mut members: Vec<String> = Vec::new();
    if first {
        members.extend([c.lesson_evidence.clone(), c.survey_record.clone()]);
        members.extend(c.boundary_truncate.iter().cloned());
        members.retain(|bt| Path::new(bt).is_file());
    }
    let mut written: Vec<&str> = vec![&c.state];
    if first {
        written.push(&c.queue);
        written.extend(members.iter().map(String::as_str));
    }
    if !valve.report.is_empty() {
        written.push(&c.valve);
    }
    super::rewrite::writable_all(&written)?;

    if say.sim {
        // spec: lifecycle-kit/SPEC.md §bin/enter-stage.sh — --simulate reports the would-be
        // admission and leaves the ledger byte-identical: the real entry would proceed, so the
        // mode's verdict is exit 0, and the line it names is the one a real entry would consume
        if !valve.report.is_empty() {
            for r in &valve.report {
                say.out(r);
            }
            say.out(&format!(
                "the valve line at {}:{} would be consumed (state 'armed' -> 'used'); its reason: {}",
                c.valve, valve.line, valve.reason
            ));
            say.out(&format!(
                "this iteration already carries {} used valve line(s) — no write, the ledger is \
                 untouched.",
                valve.used
            ));
        }
        if let (Some(w), Some(r)) = (&waiver_line, &waiver) {
            say.out(&format!(
                "the entry would record the declared audit waiver '{}' ahead of its stamp; its \
                 reason: {}",
                w, r
            ));
        }
        if set_record_dropped {
            say.out(&format!(
                "the boundary would drop the closing iteration's set record from under the header \
                 in {}.",
                c.queue
            ));
        }
        if let Some(s) = &skipped {
            say.out(s);
        }
        println!(
            "enter-stage (simulate): entry to '{}' would proceed — no stamp, nothing written.",
            stage
        );
        return Ok(0);
    }

    if first {
        move_file(&tmpstate, &c.state)?;
        for bt in members {
            let kept = stages::truncate_to_header(&read(&bt));
            write_file(&bt, &kept)?;
            truncated.push(bt);
        }
        move_file(&tmpqueue, &c.queue)?;
    } else {
        // spec: lifecycle-kit/SPEC.md §bin/enter-stage.sh — the live stamp is an append, never a
        // rewrite of the pre-flight temp copy: a concurrent session's stamp landing between the
        // copy and the write would be lost by a whole-file move
        append_raw(&c.state, &appended)?;
    }
    scratch.clear();
    let discharged = match discharge_marker(c, &stage) {
        Ok(d) => d,
        Err(e) => {
            eprintln!(
                "enter-stage: the stamp landed, but its dispatch declaration could not be \
                 discharged ({}) — run --enter-stage --dispatch-withdraw {}.",
                e, stage
            );
            false
        }
    };

    // spec: lifecycle-kit/SPEC.md §bin/enter-stage.sh — the consumption rides the write, not the
    // match: this tool writes no ledger line ever, it rewrites the state token of exactly one line
    // the arming session already wrote, so the ledger's line set stays the arming session's alone
    if !valve.report.is_empty() {
        let body = read(&c.valve);
        write_file(&c.valve, &consume_valve_line(&body, valve.line))?;
    }

    // spec: lifecycle-kit/SPEC.md §bin/enter-stage.sh — the boundary scratch wipe, distinct from
    // the truncate above. Runs last so this run's own temporaries are already gone and never
    // candidates; '.gitkeep', '.gitignore' and the lead journal are invariants a keep-list can't unset.
    if let Some(root) = &scratch_root {
        wiped = wipe(root, &c.tmpdir, &c.lead_journal, &c.boundary_preserve);
        unspared = non_root_preserve(&c.boundary_preserve);
    }

    // spec: lifecycle-kit/SPEC.md §bin/enter-stage.sh — the journal open runs after the boundary
    // wipe and never under --simulate: a skeleton written ahead of the wipe is deleted by it
    // silently, and the first stage would then look like every firing of the absence this opener
    let mut journal = String::new();
    if c.journal_require == "1" {
        // spec: lifecycle-kit/SPEC.md §bin/enter-stage.sh — both lines name the anchored path,
        // which a raw append resolves from any working directory
        let p = journal_path(&c.journal_pattern, &stage);
        let shown = repo_anchored(&p).unwrap_or_else(|_| p.clone());
        let opened =
            repo_anchored(&p).and_then(|f| journal_open(&f, &stage, &stamp_iter, &id, &today, &head_at));
        match opened {
            Ok(()) => journal = shown,
            Err(_) => {
                eprintln!(
                    "enter-stage: the stamp landed, but the resume journal at {} could not be \
                     opened — write it yourself.",
                    shown
                );
            }
        }
    }

    if !valve.report.is_empty() {
        for r in &valve.report {
            println!("{}", r);
        }
        println!("  valve reason: {}", valve.reason);
        // spec: lifecycle-kit/SPEC.md §bin/enter-stage.sh — the prior-use count is the whole
        // mechanism: nothing prohibits the second reach, the count announces it to the session
        // taking it, in its own transcript, at the one moment someone is looking
        println!(
            "  note: this iteration carried {} used valve line(s) before this one — reaching for \
             the valve twice in one iteration is the failure rather than a supported mode.",
            valve.used
        );
        println!(
            "  next: commit {} with the stamp, and file the blocking task this reason names before \
             the closing stage ends.",
            c.valve
        );
    }
    if first {
        println!(
            "enter-stage: iteration-boundary reset — stamped '{}'; header set to '## Iteration: \
             {}'.",
            stamp_line, UNNAMED
        );
        if set_record_dropped {
            println!(
                "  note: dropped the closing iteration's set record from under the header in {}.",
                c.queue
            );
        }
        println!(
            "  next: commit {} and {} together (the boundary reset writes both), hook enabled.",
            c.queue, c.state
        );
        println!("  subject: {}", stages::boundary_subject(&stage));
    } else {
        println!(
            "enter-stage: stamped '{}'; the cursor is now '{}' (no queue write — stage motion never \
             touches it).",
            stamp_line, stage
        );
        if let Some(s) = &skipped {
            println!("  {}", s);
        }
        if let (Some(w), Some(r)) = (&waiver_line, &waiver) {
            println!(
                "  note: recorded the dispatcher's audit waiver '{}' ahead of the stamp; its reason: \
                 {}",
                w, r
            );
        } else if let Some(r) = &waiver {
            println!(
                "  note: the consumed declaration carried an audit waiver ({}), and '{}' already \
                 carries a '{}' line — nothing more recorded.",
                r, stamp_iter, c.waiver_token
            );
        }
        println!("  next: commit {}, hook enabled.", c.state);
        println!("  subject: {}", stages::entry_subject(&stage));
        if let (Some(_), Some(r)) = (&waiver_line, &waiver) {
            println!("  body: {}: {}", c.waiver_token, r);
        }
    }
    if discharged {
        println!(
            "  note: discharged one '{}' dispatch declaration from {}.",
            stage,
            marker_file(c)
        );
    }
    if !truncated.is_empty() {
        println!(
            "  note: boundary-truncated to the '# contract:' header: {} — commit alongside the \
             reset.",
            truncated.join(" ")
        );
    }
    if !wiped.removed.is_empty() {
        println!(
            "  note: boundary-wiped from {}: {}",
            c.tmpdir,
            wiped.removed.join(" ")
        );
    }
    if !wiped.failed.is_empty() {
        println!(
            "  note: boundary-wipe could not remove from {}: {}",
            c.tmpdir,
            wiped.failed.join(" ")
        );
    }
    if !wiped.live.is_empty() {
        println!(
            "  note: boundary-wipe kept the record of a run that is not over: {}",
            wiped.live.join(" ")
        );
    }
    for e in &unspared {
        println!(
            "  note: boundary-preserve entry '{}' is not a scratch-root name and spared nothing",
            e
        );
    }
    if !journal.is_empty() {
        println!(
            "  note: resume journal opened at {} — append each finding as you confirm it with --emit journal \"<finding>\"; \
             your stage template's last step owns what it owes at the end.",
            journal
        );
    }

    // spec: lifecycle-kit/SPEC.md §The survey record — the read trigger: the entry report prints
    // the record's headings (the questions), never the findings, at the one moment a stage
    // session is guaranteed to be looking. Findings stay behind the witness.
    if Path::new(&c.survey_record).is_file() {
        let qs: Vec<&str> = read_headings(&c.survey_record);
        if !qs.is_empty() {
            println!(
                "  note: {} carries {} survey(s) this iteration — before buying one of these \
                 again, run its witness (diff the corpus since its rev, re-run its oracle) and \
                 cite its finding if both hold — its inferred claims are not carried:",
                c.survey_record,
                qs.len()
            );
            for q in qs {
                println!("    {}", q);
            }
        }
    }

    // spec: lifecycle-kit/SPEC.md §bin/enter-stage.sh — the undisposed-journal advisory: the lead
    // journal survives the wipe, so the boundary makes an undisposed one loud and never blocking
    // (the entering session cannot discharge a disposition it has no context to judge).
    // spec: lifecycle-kit/SPEC.md §bin/enter-stage.sh — the boundary key is read off the state text
    // captured before the reset truncated it; only a last segment opened under it is exempt
    if first {
        let lj = lead_journal_file(c);
        let boundary_key = cursor_key(&state_text);
        let body = read(&lj);
        let segs = lead_segments(&body);
        let n = segs.len();
        let prior: Vec<(usize, &Segment)> = segs
            .iter()
            .enumerate()
            .filter(|(i, s)| !(i + 1 == n && s.key == Some(boundary_key.as_str())))
            .filter(|(_, s)| !s.disposed())
            .collect();
        if Path::new(&lj).is_file() && !prior.is_empty() {
            println!(
                "  note: {} crossed this boundary carrying no '{}' line — the prior lead's journal \
                 is undisposed. Anything in it that must outlive the iteration belongs in a \
                 committed channel (a gap bullet, a survey block, a knowledge-friction line); \
                 these are its headings:",
                lj, DISPOSITION_MARK
            );
            for (_, s) in &prior {
                for h in s.lines.iter().map(|l| l.trim_end()).filter(|l| is_h2(l)) {
                    println!("    {}", h);
                }
            }
            // spec: lifecycle-kit/SPEC.md §bin/enter-stage.sh — a direction those segments captured
            // and the file still holds open, named to the session that was not told it
            let texts: Vec<String> = segs.iter().map(|s| s.lines.concat()).collect();
            let mut open = super::directions::ledger(&texts);
            open.retain(|e| e.state == super::directions::State::Open && prior.iter().any(|(i, _)| *i == e.segment));
            if !open.is_empty() {
                println!(
                    "  it also holds {} open operator direction(s) this session was not told. Land each on \
                     its owner surface, or raise it with the operator:",
                    open.len()
                );
                for e in &open {
                    println!("    {}", e.direction.line());
                }
            }
        }
    }
    Ok(0)
}

// spec: lifecycle-kit/SPEC.md §bin/enter-stage.sh — the disposition mark is a presence marker on
// a segment's last non-empty line, the stage journal's `DONE` shape with a disposition semantic
pub const DISPOSITION_MARK: &str = "DISPOSED";

// spec: lifecycle-kit/SPEC.md §bin/enter-stage.sh — the segment heading's fixed lead, spelled once
// because the opener writes it and the boundary advisory reads it
const LEAD_OPEN_MARK: &str = "## lead-journal opened after ";

fn lead_journal_file(c: &Cfg) -> String {
    lead_journal_spelled(&c.tmpdir, &c.lead_journal)
}

pub fn lead_journal_spelled(tmpdir: &str, name: &str) -> String {
    format!("{}/{}", tmpdir.trim_end_matches('/'), name)
}

// spec: lifecycle-kit/SPEC.md §The journal arm — the lead form's disposed read is the segment
// reader the opener and the boundary advisory share, called a third time rather than copied
pub fn lead_journal_last_disposed(text: &str) -> bool {
    lead_segments(text).last().is_some_and(|s| s.disposed())
}

pub fn lead_last_segment(text: &str) -> String {
    lead_segments(text).last().map(|s| s.lines.concat()).unwrap_or_default()
}

// spec: lifecycle-kit/SPEC.md §The direction forms — each segment's text beside whether it is disposed
pub fn lead_segment_texts(text: &str) -> Vec<(String, bool)> {
    lead_segments(text).iter().map(|s| (s.lines.concat(), s.disposed())).collect()
}

pub fn ends_disposed<'a>(lines: impl DoubleEndedIterator<Item = &'a str>) -> bool {
    lines.map(str::trim).rev().find(|l| !l.is_empty()) == Some(DISPOSITION_MARK)
}

// spec: lifecycle-kit/SPEC.md §bin/enter-stage.sh — fields 2 through the last of the last stamp,
// never the whole line, because --rename rewrites column 1
fn cursor_key(state_text: &str) -> String {
    fields_two_to_last(state_text)
        .pop()
        .filter(|k| !k.is_empty())
        .unwrap_or_else(|| "none".to_string())
}

struct Segment<'a> {
    key: Option<&'a str>,
    lines: Vec<&'a str>,
}

impl Segment<'_> {
    fn disposed(&self) -> bool {
        ends_disposed(self.lines.iter().copied())
    }
    fn label(&self) -> String {
        match self.key {
            Some(k) => format!("{}{}", LEAD_OPEN_MARK, k),
            None => "(the content before the first opening heading)".to_string(),
        }
    }
}

// spec: lifecycle-kit/SPEC.md §bin/enter-stage.sh — content before the first heading is a segment
// too, so a journal no opener wrote reads as one keyless segment; a blank-only one is no segment
fn lead_segments(text: &str) -> Vec<Segment<'_>> {
    let mut segs = vec![Segment {
        key: None,
        lines: Vec::new(),
    }];
    for l in lines_with_ends(text) {
        if let Some(k) = l.trim_end().strip_prefix(LEAD_OPEN_MARK) {
            segs.push(Segment {
                key: Some(k.trim()),
                lines: vec![l],
            });
            continue;
        }
        if let Some(s) = segs.last_mut() {
            s.lines.push(l);
        }
    }
    segs.retain(|s| s.key.is_some() || s.lines.iter().any(|l| !l.trim().is_empty()));
    segs
}

fn is_h2(l: &str) -> bool {
    let mut b = l.bytes();
    b.next() == Some(b'#') && b.next() == Some(b'#') && matches!(b.next(), Some(c) if c.is_ascii_whitespace())
}

struct Valve {
    queried: bool,
    armed: bool,
    line: usize,
    used: usize,
    reason: String,
    report: Vec<String>,
}

impl Valve {
    fn new() -> Valve {
        Valve {
            queried: false,
            armed: false,
            line: 0,
            used: 0,
            reason: String::new(),
            report: Vec::new(),
        }
    }

    // spec: lifecycle-kit/SPEC.md §bin/enter-stage.sh — the ledger is read only where the question
    // "is it armed?" is actually asked, which is a LIFECYCLE_KIT_ENTRY_PREFLIGHT refusal. Parsing
    // it on every entry would let a malformed ledger wedge entries that never needed a valve.
    fn query(&mut self, c: &Cfg, iter: &str, stage: &str) -> Result<(), Fault> {
        if self.queried {
            return Ok(());
        }
        self.queried = true;
        if c.valve.is_empty() || !Path::new(&c.valve).is_file() {
            return Ok(());
        }
        let body = read(&c.valve);
        // spec: lifecycle-kit/SPEC.md §bin/enter-stage.sh — the valve ledger's two fail-closed
        // shapes, refused together so one pass names every malformed line: a data line under four
        // fields, and a state token that is neither 'armed' nor 'used'.
        let mut bad: Vec<String> = Vec::new();
        for (i, l) in body.lines().enumerate() {
            if l.starts_with('#') || l.trim().is_empty() {
                continue;
            }
            let f: Vec<&str> = l.split_whitespace().collect();
            if f.len() < 4 {
                bad.push(format!(
                    "  line {} carries {} field(s), fewer than the four <iteration> <stage> \
                     armed|used <reason...> requires: {}",
                    i + 1,
                    f.len(),
                    l
                ));
                continue;
            }
            if f[2] != "armed" && f[2] != "used" {
                bad.push(format!(
                    "  line {} carries state token {}, which is neither armed nor used: {}",
                    i + 1,
                    f[2],
                    l
                ));
            }
        }
        if !bad.is_empty() {
            eprintln!(
                "enter-stage: the pre-flight valve ledger {} cannot be parsed, so whether this \
                 entry is armed is unanswerable — nothing written:",
                c.valve
            );
            for b in &bad {
                eprintln!("{}", b);
            }
            return Err(Fault::input(String::new()));
        }
        // spec: lifecycle-kit/SPEC.md §bin/enter-stage.sh — the match: the FIRST armed line whose
        // iteration and stage both equal the entering entry's; the prior-used count is every used
        // line of this iteration, whatever stage it names.
        for (i, l) in body.lines().enumerate() {
            if l.starts_with('#') || l.trim().is_empty() {
                continue;
            }
            let f: Vec<&str> = l.split_whitespace().collect();
            if f.len() < 4 {
                continue;
            }
            if f[0] == iter && f[2] == "used" {
                self.used += 1;
            }
            if !self.armed && f[0] == iter && f[1] == stage && f[2] == "armed" {
                self.armed = true;
                self.line = i + 1;
                self.reason = f[3..].join(" ");
            }
        }
        Ok(())
    }
}

// spec: lifecycle-kit/SPEC.md §bin/enter-stage.sh — the consumption rewrites field 3 of exactly one
// line rather than substituting the token's text, because an iteration or stage name may itself
// contain the token and a text substitution would rewrite the wrong field on that line
fn consume_valve_line(body: &str, n: usize) -> String {
    let mut out = String::new();
    for (i, l) in lines_with_ends(body).into_iter().enumerate() {
        if i + 1 == n {
            let bare = l.strip_suffix('\n').unwrap_or(l);
            let mut f: Vec<&str> = bare.split_whitespace().collect();
            if f.len() >= 3 {
                f[2] = "used";
            }
            out.push_str(&f.join(" "));
            out.push_str(eol(body));
        } else {
            out.push_str(l);
        }
    }
    out
}

fn indent_two(text: &str) -> String {
    let t = text.strip_suffix('\n').unwrap_or(text);
    t.split('\n')
        .map(|l| format!("  {}", l))
        .collect::<Vec<String>>()
        .join("\n")
}

enum GateRun {
    Passed,
    Refused(String),
    Undispatchable,
}

// spec: lifecycle-kit/SPEC.md §bin/enter-stage.sh — both arms name a gate and never a substrate.
// spec: gate-sdk/SPEC.md §run-gates — the member runs as a **child process** and never as an in-
// process call: `native/src/runner.rs` records the ground as the declared-knob discipline, fault
fn preflight_gate(name: &str, queue: &str, state: &str) -> Result<GateRun, Fault> {
    let dirs: Vec<String> = walk::kit_roots_abs()
        .map_err(Fault::refused)?
        .into_iter()
        .map(|r| format!("{}/checks", r))
        .collect();
    let Some(src) = registry::resolve(name, &dirs) else {
        eprintln!(
            "gate_command: {} resolves in none of: {} — the gate could not run; treating as \
             failure (not clean)",
            name,
            dirs.join(" ")
        );
        return Ok(GateRun::Undispatchable);
    };
    let exe = crate::proc::self_image()
        .map_err(|e| Fault::tool(format!("cannot resolve this binary's own path: {}", e)))?
        .display()
        .to_string();
    let inv = match registry::invocation(name, &src, &exe) {
        Ok(i) => i,
        Err(e) => {
            eprintln!("{}", e);
            return Ok(GateRun::Undispatchable);
        }
    };
    let program = inv.program;
    let mut argv: Vec<String> = inv.args;
    argv.push(queue.to_string());
    argv.push(state.to_string());

    let args: Vec<&str> = argv.iter().map(String::as_str).collect();
    let env: Vec<(String, String)> = match inv.substrate {
        registry::Substrate::Compiled => Vec::new(),
        _ => vec![("GATE_SDK_NATIVE_BIN".to_string(), exe)],
    };
    let merged = proc::run_merged_in(&program, &args, &env, None).map_err(Fault::tool)?;
    if merged.succeeded() {
        Ok(GateRun::Passed)
    } else {
        Ok(GateRun::Refused(
            String::from_utf8_lossy(merged.output()).into_owned(),
        ))
    }
}

struct PreflightOut {
    ok: bool,
    text: String,
}

// spec: lifecycle-kit/SPEC.md §bin/enter-stage.sh — each LIFECYCLE_KIT_ENTRY_PREFLIGHT entry's
// <command> is split on whitespace and spawned as argv with **no interpreter word prepended**, so
// the configured path rides its own exec bit.
fn run_preflight_command(
    argv: &[String],
    queue: &str,
    state: &str,
) -> Result<PreflightOut, Fault> {
    let mut args: Vec<&str> = argv[1..].iter().map(String::as_str).collect();
    args.push(queue);
    args.push(state);
    let program = Program::consumer("LIFECYCLE_KIT_ENTRY_PREFLIGHT", argv[0].as_str());
    let merged = proc::run_merged_in(&program, &args, &[], None).map_err(Fault::tool)?;
    Ok(PreflightOut {
        ok: merged.succeeded(),
        text: String::from_utf8_lossy(merged.output()).into_owned(),
    })
}

enum Class {
    Live,
    Orphaned,
    Unclassified,
}

struct Row {
    class: Class,
    pid: String,
    path: String,
    head: String,
}

fn inside_git() -> Result<bool, Fault> {
    Ok(crate::walk::toplevel_opt().map_err(Fault::tool)?.is_some())
}

// spec: lifecycle-kit/SPEC.md §bin/enter-stage.sh — the linked-worktree scan: one porcelain parse
// classified live/orphaned/unclassified, shared by the boundary refusal and the mid-iteration
// advisory so the two cannot disagree about what a path is. The main checkout is skipped.
fn worktree_scan(re: Option<&EreCapture>) -> Vec<Row> {
    let Ok(c) = proc::run(&programs::GIT, &["worktree", "list", "--porcelain"]) else {
        return Vec::new();
    };
    let Some(raw) = c.stdout() else {
        return Vec::new();
    };
    let text = String::from_utf8_lossy(raw).into_owned();

    let mut entries: Vec<(String, String, bool, String)> = Vec::new();
    let (mut path, mut head, mut locked, mut reason) =
        (String::new(), String::new(), false, String::new());
    let flush = |path: &mut String, head: &mut String, locked: &mut bool, reason: &mut String, out: &mut Vec<(String, String, bool, String)>| {
        if !path.is_empty() {
            out.push((path.clone(), head.clone(), *locked, reason.clone()));
        }
        path.clear();
        head.clear();
        *locked = false;
        reason.clear();
    };
    for l in text.lines() {
        if let Some(p) = l.strip_prefix("worktree ") {
            flush(&mut path, &mut head, &mut locked, &mut reason, &mut entries);
            path = p.to_string();
        } else if let Some(h) = l.strip_prefix("HEAD ") {
            head = h.to_string();
        } else if l == "locked" || l.starts_with("locked ") || l.starts_with("locked\t") {
            locked = true;
            reason = if l.len() > 7 { l[7..].to_string() } else { String::new() };
        }
    }
    flush(&mut path, &mut head, &mut locked, &mut reason, &mut entries);

    // spec: lifecycle-kit/SPEC.md §bin/enter-stage.sh — the main checkout is skipped; it is the
    // porcelain's first entry
    entries
        .into_iter()
        .skip(1)
        .map(|(path, head, locked, reason)| {
            let mut pid = String::new();
            let class = match re {
                None => Class::Unclassified,
                Some(_) if !locked => Class::Orphaned,
                Some(re) => match re.capture(&reason) {
                    Some((i, j)) => {
                        pid = String::from_utf8_lossy(&reason.as_bytes()[i..j]).into_owned();
                        match crate::evidence::pid_alive(&pid) {
                            Ok(true) => Class::Live,
                            _ => Class::Orphaned,
                        }
                    }
                    None => Class::Unclassified,
                },
            };
            Row {
                class,
                pid: if pid.is_empty() { "-".to_string() } else { pid },
                path,
                head,
            }
        })
        .collect()
}

// spec: lifecycle-kit/SPEC.md §bin/enter-stage.sh — the loss report: the two facts that decide
// whether removing a residue worktree loses anything, read mechanically at the moment of refusal
// rather than left for the session to re-derive per path with a hand-run 'git status'.
fn worktree_loss(p: &str, h: &str) -> String {
    if !Path::new(p).is_dir() {
        return "directory already gone — prunable residue".to_string();
    }
    let dirty = match proc::run(&programs::GIT, &["-C", p, "status", "--porcelain"]) {
        Ok(c) => match c.stdout() {
            Some(o) => !String::from_utf8_lossy(o).trim().is_empty(),
            None => false,
        },
        Err(_) => false,
    };
    let commits = match proc::run(&programs::GIT, &["rev-list", "--count", h, "^HEAD"]) {
        Ok(c) => match c.stdout() {
            Some(o) => {
                let s = String::from_utf8_lossy(o).trim().to_string();
                if !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit()) {
                    s
                } else {
                    "?".to_string()
                }
            }
            None => "?".to_string(),
        },
        Err(_) => "?".to_string(),
    };
    if !dirty && commits == "0" {
        return "clean, no commit unreachable from HEAD — removal is lossless".to_string();
    }
    format!(
        "{}, {} commit(s) unreachable from HEAD",
        if dirty { "dirty" } else { "clean" },
        commits
    )
}

fn through_separator(text: &str) -> String {
    let mut out = String::new();
    for l in lines_with_ends(text) {
        out.push_str(l);
        if is_separator(l.trim_end_matches(['\n', '\r'])) {
            break;
        }
    }
    bare(out.strip_suffix('\n').unwrap_or(&out)).to_string()
}

fn is_separator(l: &str) -> bool {
    l.starts_with("---") && l[3..].bytes().all(|b| b == b' ' || b == b'\t')
}

#[derive(Default)]
struct Wiped {
    removed: Vec<String>,
    failed: Vec<String>,
    live: Vec<String>,
}

#[derive(Default)]
struct Kept {
    failed: Vec<PathBuf>,
    live: Vec<PathBuf>,
}

// spec: lifecycle-kit/SPEC.md §The state machine — the report names the removed set the way it
// names the truncated set: one line per immediate child the wipe deletes, never the nested paths
// `remove_member`'s recursion touches; `root` is the resolved path, `shown` the setting it is spelled by
fn wipe(root: &Path, shown: &str, lead_journal: &str, preserve: &[String]) -> Wiped {
    let mut out = Wiped::default();
    let spelled = |p: &Path| match p.strip_prefix(root) {
        Ok(rest) => walk::child(Path::new(shown), &rest.display().to_string()).display().to_string(),
        Err(_) => p.display().to_string(),
    };
    let mut take = |child: &Path, is_dir: bool, remove: fn(&Path, bool, &mut Kept)| {
        let mut kept = Kept::default();
        remove(child, is_dir, &mut kept);
        if kept.failed.is_empty() && kept.live.is_empty() {
            out.removed.push(spelled(child));
        }
        out.failed.extend(kept.failed.iter().map(|p| spelled(p)));
        out.live.extend(kept.live.iter().map(|p| spelled(p)));
    };
    for (child, is_dir) in walk::unnamed_children(root) {
        take(&child, is_dir, remove_unnamed);
    }
    if let Ok(kids) = walk::list_dir(root) {
        for (base, is_dir) in kids {
            if base == lead_journal || wipe_leaves(&base, preserve) {
                continue;
            }
            take(&walk::child(root, &base), is_dir, remove_member);
        }
    }
    out
}

// spec: gate-sdk/SPEC.md §Layout and configuration — a path under the scratch root the wipe leaves: a
// placeholder of the root's own, or anything in a child the keep list spares
fn wipe_leaves(path: &str, preserve: &[String]) -> bool {
    walk::PLACEHOLDERS.contains(&path) || spared(path.split('/').next().unwrap_or(path), preserve)
}

// spec: lifecycle-kit/SPEC.md §Layout and configuration — an entry is a name or a glob over the
// root's own children, matched whole; a name spelled with glob characters still spares itself
fn spared(base: &str, preserve: &[String]) -> bool {
    preserve.iter().any(|e| !e.contains('/') && (e == base || walk::glob_match(e, base)))
}

// spec: lifecycle-kit/SPEC.md §The state machine — a residue path is the finding, so a failure
// keeps its own path however deep it sits; only a wholly-removed child's own path reaches the
// caller's removed set. A live run's record is kept with the directories above it
fn remove_member(p: &Path, is_dir: bool, kept: &mut Kept) {
    let dir = is_dir && !p.is_symlink();
    let live = kept.live.len();
    if dir {
        // spec: gate-sdk/SPEC.md §The crate's crosser — the listing goes through `walk`, the crate's
        // one filesystem-walking module, and `list_dir` sorts, which keeps the report order stable
        for (kid, kid_dir) in walk::unnamed_children(p) {
            remove_unnamed(&kid, kid_dir, kept);
        }
        if let Ok(kids) = walk::list_dir(p) {
            for (base, kid_dir) in kids {
                remove_member(&walk::child(p, &base), kid_dir, kept);
            }
        }
    } else if evidence::live_record(p) {
        kept.live.push(p.to_path_buf());
    }
    if kept.live.len() > live {
        return;
    }
    let res = if dir { std::fs::remove_dir(p) } else { std::fs::remove_file(p) };
    if res.is_err() {
        kept.failed.push(p.to_path_buf());
    }
}

// spec: lifecycle-kit/SPEC.md §bin/enter-stage.sh — a member no listing names is removed whole, and a failure is named at it
fn remove_unnamed(p: &Path, is_dir: bool, kept: &mut Kept) {
    let res = if is_dir && !p.is_symlink() { std::fs::remove_dir_all(p) } else { std::fs::remove_file(p) };
    if res.is_err() {
        kept.failed.push(p.to_path_buf());
    }
}

// spec: lifecycle-kit/SPEC.md §bin/enter-stage.sh — a keep-list entry is a scratch-root name or
// glob, so one containing '/' spares nothing and is named rather than refused
fn non_root_preserve(preserve: &[String]) -> Vec<String> {
    preserve.iter().filter(|e| e.contains('/')).cloned().collect()
}

// spec: lifecycle-kit/SPEC.md §The state machine — the one expansion every reader shares: a
// dispatcher granting the path, a stage session writing it, and the entry asserting its
// predecessor's must name one file or the assertion reads a file nobody wrote
pub fn journal_path(pattern: &str, stage: &str) -> String {
    pattern.replace("<stage>", stage)
}

// spec: lifecycle-kit/SPEC.md §The stage-machine adapters — the derivation's one anchor: every
// reader resolves the spelled path here, or a call from a subdirectory names a second file
pub fn repo_anchored(spelled: &str) -> Result<String, String> {
    let root = match crate::walk::toplevel_opt()? {
        Some(t) => t,
        None => crate::walk::cwd()?,
    };
    Ok(crate::walk::abs_against(&root, spelled))
}

// spec: lifecycle-kit/SPEC.md §The state machine — the opening line's fixed lead, spelled once
// because two readers must agree on it by construction: the opener writes it and the entry
// assertion tells the tool's own bytes from a session's by it
pub const JOURNAL_MARK: &str = "# stage-journal ";

// spec: lifecycle-kit/SPEC.md §bin/enter-stage.sh — the predicate the entry assertion reads.
// Non-emptiness went vacuous the moment the opener started writing the file, so "the owing session
// wrote something" is a line that is neither blank nor an opener heading.
pub fn journal_written(p: &str) -> bool {
    read(p)
        .lines()
        .any(|l| !l.trim().is_empty() && !l.starts_with(JOURNAL_MARK))
}

// spec: lifecycle-kit/SPEC.md §bin/enter-stage.sh — the opener: append, never overwrite, so a stage
// running several sessions accumulates a heading per session instead of losing its predecessors'
// work. The heading carries the stamp's own five fields, so an unwritten journal names who owed it.
pub fn journal_open(
    p: &str,
    stage: &str,
    iter: &str,
    id: &str,
    date: &str,
    head: &str,
) -> Result<(), String> {
    if let Some(parent) = Path::new(p).parent() {
        if !parent.as_os_str().is_empty() && !parent.is_dir() {
            std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        }
    }
    let nonempty = std::fs::metadata(p).map(|m| m.len() > 0).unwrap_or(false);
    let mut body = String::new();
    if nonempty {
        body.push('\n');
    }
    body.push_str(&format!(
        "{}{} — {} {} {} {}\n",
        JOURNAL_MARK, stage, iter, id, date, head
    ));
    append_raw(p, &body).map_err(|e| e.message)
}

fn is_bullet(l: &str) -> bool {
    let b = l.as_bytes();
    b.first() == Some(&b'-') && matches!(b.get(1), Some(c) if c.is_ascii_whitespace())
}

fn section_bullets(text: &str, heading: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut inside = false;
    for l in text.lines() {
        if l.trim_end() == heading {
            inside = true;
            continue;
        }
        if l.starts_with("## ") {
            inside = false;
        }
        if inside && is_bullet(l) {
            out.push(l.to_string());
        }
    }
    out
}

// spec: lifecycle-kit/SPEC.md §bin/enter-stage.sh — a name another start in the state file's history
// carries, asked only where a measure is bound; a state file with no history holds none
fn held_by_an_earlier(c: &Cfg, state_text: &str, name: &str) -> Result<bool, Fault> {
    if walk::knob_map("DRIFT_KIT_KPI_TARGETS").map_err(Fault::refused)?.is_empty() {
        return Ok(false);
    }
    let own = stages::first_head(state_text);
    let held = super::queue_flow::history(&c.state, None)?;
    Ok(held.is_ok_and(|h| h.starts.iter().any(|s| s.head != own && s.label == name)))
}

fn names_iteration(text: &str, iter: &str) -> bool {
    text.lines().any(|l| {
        !l.starts_with('#')
            && !l.trim().is_empty()
            && l.split_whitespace().next() == Some(iter)
    })
}

fn read_headings(path: &str) -> Vec<&'static str> {
    // comment-tier-exempt: the leak is a lifetime device local to this one reader — the record is
    // small and read exactly here — and states nothing the SPEC owns
    let body: &'static str = Box::leak(read(path).into_boxed_str());
    body.lines().filter(|l| is_h2(l)).collect()
}

fn lines_with_ends(text: &str) -> Vec<&str> {
    let mut out = Vec::new();
    let mut start = 0usize;
    let b = text.as_bytes();
    for i in 0..b.len() {
        if b[i] == b'\n' {
            out.push(&text[start..=i]);
            start = i + 1;
        }
    }
    if start < text.len() {
        out.push(&text[start..]);
    }
    out
}

fn date_today() -> Result<String, Fault> {
    let today = crate::emit::kpi::today_iso();
    if today.is_empty() {
        return Err(Fault::tool("could not read today's date — nothing written."));
    }
    Ok(today)
}

fn head_of(state: &str) -> String {
    let dir = Path::new(state)
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .map(|p| p.display().to_string())
        .unwrap_or_else(|| ".".to_string());
    match proc::run(&programs::GIT, &["-C", &dir, "rev-parse", "--short", "HEAD"]) {
        Ok(c) => match c.stdout() {
            Some(o) => {
                let s = String::from_utf8_lossy(o).trim().to_string();
                if s.is_empty() {
                    "none".to_string()
                } else {
                    s
                }
            }
            None => "none".to_string(),
        },
        Err(_) => "none".to_string(),
    }
}

struct Scratch {
    dir: String,
    tag: String,
    pid: u32,
}

impl Scratch {
    // spec: lifecycle-kit/SPEC.md §bin/enter-stage.sh — `--simulate` writes nothing, so it leaves
    // no self-ignore behind: its temporaries are gone before it exits
    fn new(dir: &str, tag: &str, sim: bool) -> Result<Scratch, Fault> {
        let made = if sim { std::fs::create_dir_all(dir) } else { walk::make_scratch(dir) };
        made.map_err(|e| Fault::tool(format!("cannot create the scratch dir {}: {}", dir, e)))?;
        Ok(Scratch {
            dir: dir.to_string(),
            tag: tag.to_string(),
            pid: std::process::id(),
        })
    }
    // spec: lifecycle-kit/SPEC.md §bin/enter-stage.sh — `check-stage-entry` echoes the candidate
    // state file's path in its refusal, so the temp name is observable output rather than a detail
    fn path(&self, what: &str) -> String {
        format!("{}/enter-stage.{}{}.{}", self.dir, self.tag, what, self.pid)
    }
    fn clear(&self) {
        for what in ["queue", "state"] {
            let _ = std::fs::remove_file(self.path(what));
        }
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        self.clear();
    }
}

// spec: gate-sdk/SPEC.md §The bin/-tool contract — the scratch copy's bytes go through the one
// rewrite, since a rename of the copy would take its mode and replace a link at `dst`
fn move_file(src: &str, dst: &str) -> Result<(), Fault> {
    let body = std::fs::read(src).map_err(|e| Fault::tool(format!("cannot read {}: {}", src, e)))?;
    write_bytes(dst, &body)?;
    let _ = std::fs::remove_file(src);
    Ok(())
}

fn write_file(path: &str, body: &str) -> Result<(), Fault> {
    write_bytes(path, body.as_bytes())
}

fn write_bytes(path: &str, body: &[u8]) -> Result<(), Fault> {
    super::rewrite::write_over(path, body).map_err(|e| Fault::tool(format!("cannot write {}: {}", path, e)))
}

fn append_raw(path: &str, body: &str) -> Result<(), Fault> {
    use std::io::Write;
    let mut f = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)
        .map_err(|e| Fault::tool(format!("cannot open {}: {}", path, e)))?;
    f.write_all(body.as_bytes())
        .map_err(|e| Fault::tool(format!("cannot append to {}: {}", path, e)))
}

fn append_line(path: &str, line: &str) -> Result<(), Fault> {
    append_raw(path, &format!("{}\n", line))
}

#[cfg(test)]
mod tests {
    use super::*;

    // spec: lifecycle-kit/SPEC.md §bin/enter-stage.sh — the columns-2-to-last witness reads to
    // the last field rather than to a pinned column, so a sixth field a later grammar appends is
    // inside the witness rather than outside it.
    #[test]
    fn the_rename_witness_reaches_the_last_field_whatever_the_arity() {
        let five = "# h\n\n---\n\nold a bb ccc dddd\n";
        let six = "# h\n\n---\n\nold a bb ccc dddd eeeee\n";
        assert_eq!(fields_two_to_last(five), vec!["a bb ccc dddd"]);
        assert_eq!(fields_two_to_last(six), vec!["a bb ccc dddd eeeee"]);
        assert_eq!(
            fields_two_to_last(&rewrite_column_one(six, "new")),
            fields_two_to_last(six)
        );
        assert!(rewrite_column_one(six, "new").contains("new a bb ccc dddd eeeee"));
    }

    // spec: lifecycle-kit/SPEC.md §bin/enter-stage.sh — the lead journal's key survives a rename,
    // since the rename rewrites the one column the key leaves out
    #[test]
    fn the_lead_journal_key_survives_a_rename_and_names_none_without_a_stamp() {
        let state = "# h\n\n---\n\nold scope aaaa 2026-01-01 none\nold close bbbb 2026-01-02 1234abc\n";
        assert_eq!(cursor_key(state), "close bbbb 2026-01-02 1234abc");
        assert_eq!(cursor_key(&rewrite_column_one(state, "new")), cursor_key(state));
        assert_eq!(cursor_key("# h\n\n---\n\n"), "none");
    }

    // spec: lifecycle-kit/SPEC.md §bin/enter-stage.sh — segments split at the opening heading, a
    // heading-less journal is one keyless segment, and disposition is per segment
    #[test]
    fn the_lead_journal_reads_as_segments_each_disposed_on_its_own() {
        let bare = "# lead journal\n\n## roster\nprose\n";
        let segs = lead_segments(bare);
        assert_eq!(segs.len(), 1);
        assert_eq!(segs[0].key, None);
        assert!(!segs[0].disposed());

        let mixed = format!(
            "{m}a b c d\n## roster\nDISPOSED\n\n{m}e f g h\n## live\nprose\n",
            m = LEAD_OPEN_MARK
        );
        let segs = lead_segments(&mixed);
        assert_eq!(segs.len(), 2, "a blank-only leading run must not count as a segment");
        assert_eq!(segs[0].key, Some("a b c d"));
        assert!(segs[0].disposed());
        assert_eq!(segs[1].key, Some("e f g h"));
        assert!(!segs[1].disposed());
        assert_eq!(
            segs.iter().flat_map(|s| s.lines.iter().copied()).collect::<String>(),
            mixed,
            "segmenting must lose no byte"
        );
    }

    // spec: lifecycle-kit/SPEC.md §bin/enter-stage.sh — the consumption rewrites field 3 of exactly
    // one line rather than substituting the token's text, so an iteration whose *name* carries the
    // token is not rewritten on the wrong field
    #[test]
    fn the_valve_consumption_rewrites_one_field_of_one_line() {
        let led = "# c\narmed-iteration build armed a reason armed twice\narmed-iteration close armed another\n";
        let got = consume_valve_line(led, 2);
        assert_eq!(
            got,
            "# c\narmed-iteration build used a reason armed twice\narmed-iteration close armed another\n"
        );
    }

    // spec: lifecycle-kit/SPEC.md §bin/enter-stage.sh — each writer keeps the line ends its file has:
    // on a CRLF text it gives its LF twin's result with every line ended CRLF
    #[test]
    fn a_writer_keeps_crlf_line_ends() {
        let crlf = |t: &str| t.replace('\n', "\r\n");
        let state = "# head\n\n---\nold build a b\n\nold close c d\n";
        assert_eq!(rewrite_column_one(&crlf(state), "new"), crlf(&rewrite_column_one(state, "new")));
        let queue = "# q\n\n## Iteration: old\n\n  A preamble.\n  **Set record**\n  **Push need (2026-06-01, inside the budget):** the closing push.\n---\n\n## Done\n";
        assert_eq!(rewrite_header(&crlf(queue), "new"), crlf(&rewrite_header(queue, "new")));
        assert_eq!(drop_set_record(&crlf(queue)).0, crlf(&drop_set_record(queue).0));
        let led = "# c\ndemo build armed a reason\n";
        assert_eq!(consume_valve_line(&crlf(led), 2), crlf(&consume_valve_line(led, 2)));
        let inbox = "# inbox\n\n# more\n\n- a gap\n";
        assert_eq!(stages::truncate_to_header(&crlf(inbox)), crlf(&stages::truncate_to_header(inbox)));
    }

    // spec: lifecycle-kit/SPEC.md §bin/enter-stage.sh — the journal-written predicate tells the
    // opener's own bytes from a session's, which a bare non-emptiness test cannot once the tool
    // writes the file itself
    #[test]
    fn an_opened_but_unwritten_journal_is_not_written() {
        let dir = crate::scratch::temp(format!("enter-stage-journal-{}", std::process::id()));
        let _ = std::fs::create_dir_all(&dir);
        let p = walk::child(&dir, "build-journal.md").display().to_string();
        let _ = std::fs::remove_file(&p);
        journal_open(&p, "build", "iter", "deadbeef", "2026-01-01", "none").expect("open");
        assert!(!journal_written(&p), "a bare skeleton read as written");
        append_raw(&p, "a session wrote this\n").expect("append");
        assert!(journal_written(&p));
        journal_open(&p, "build", "iter", "cafe0001", "2026-01-02", "none").expect("reopen");
        let body = read(&p);
        assert!(body.contains("a session wrote this"), "the opener overwrote");
        assert_eq!(body.matches(JOURNAL_MARK).count(), 2);
        let _ = std::fs::remove_dir_all(&dir);
    }

    // spec: lifecycle-kit/SPEC.md §bin/enter-stage.sh — the spare test is anchored at the scratch
    // root: a nested '.gitkeep' or keep-list basename is deleted with its ancestors, and a spared
    // root directory is kept whole
    #[test]
    fn the_wipe_spares_root_names_only_and_a_spared_directory_whole() {
        let dir = crate::scratch::temp(format!("enter-stage-wipe-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("doomed-sub")).expect("mk");
        std::fs::create_dir_all(dir.join("mixed-sub")).expect("mk");
        std::fs::create_dir_all(dir.join("x/y")).expect("mk");
        std::fs::create_dir_all(dir.join("kept-dir/deep")).expect("mk");
        std::fs::write(dir.join(".gitkeep"), "").expect("w");
        std::fs::write(dir.join(".gitignore"), "*\n").expect("w");
        std::fs::write(dir.join("keep-me"), "live").expect("w");
        std::fs::write(dir.join("doomed.log"), "stale").expect("w");
        std::fs::write(dir.join("doomed-sub/nested.txt"), "stale").expect("w");
        std::fs::write(dir.join("mixed-sub/keep-me"), "stale").expect("w");
        std::fs::write(dir.join("x/y/.gitkeep"), "").expect("w");
        std::fs::write(dir.join("kept-dir/deep/file"), "live").expect("w");
        let keep = ["keep-me".to_string(), "kept-dir".to_string()];
        let wiped = wipe(&dir, ".tmp", "lead.md", &keep);
        assert!(dir.join(".gitkeep").exists(), "the kit invariant was deleted");
        assert!(dir.join(".gitignore").exists(), "the scratch dir's self-ignore was deleted");
        assert!(dir.join("keep-me").exists(), "a PRESERVE member was deleted");
        assert!(!dir.join("mixed-sub").exists(), "a nested keep-list basename was spared");
        assert!(!dir.join("x").exists(), "a nested .gitkeep kept its ancestors");
        assert!(dir.join("kept-dir/deep/file").exists(), "a spared directory was descended");
        assert!(!dir.join("doomed.log").exists(), "an unlisted file survived");
        assert!(!dir.join("doomed-sub").exists(), "an all-unlisted subdir survived");
        assert!(dir.is_dir(), "the scratch dir itself was removed");
        let removed_leaf: Vec<String> = wiped
            .removed
            .iter()
            .map(|w| w.rsplit('/').next().unwrap_or(w).to_string())
            .collect();
        let mut got = removed_leaf.clone();
        got.sort();
        let mut expected = vec![
            "doomed.log".to_string(),
            "doomed-sub".to_string(),
            "mixed-sub".to_string(),
            "x".to_string(),
        ];
        expected.sort();
        assert_eq!(
            got, expected,
            "the removed set names {:?}, not the four immediate children",
            wiped.removed
        );
        assert!(
            !wiped.removed.iter().any(|w| w.contains("x/y") || w.contains("nested.txt")),
            "a nested path leaked into the removed set: {:?}",
            wiped.removed
        );
        assert!(wiped.failed.is_empty(), "a removal failed: {:?}", wiped.failed);
        let _ = std::fs::remove_dir_all(&dir);
    }

    // spec: lifecycle-kit/SPEC.md §Layout and configuration — a glob entry spares what it matches
    // whole, one holding a '/' spares nothing even where it could match, and a name is literal too
    #[test]
    fn a_keep_list_entry_spares_the_children_it_matches_whole() {
        let keep = ["record-*.green", "a[1]", "sub/*", "x[/]y", "*/"].map(str::to_string);
        for base in ["record-1.green", "record-.green", "a1", "a[1]"] {
            assert!(spared(base, &keep), "{} was not spared", base);
        }
        for base in ["record-1.greenish", "a-record-1.green", "a2", "sub", "x[/]y", "xy", "other"] {
            assert!(!spared(base, &keep), "{} was spared", base);
        }
    }

    // spec: lifecycle-kit/SPEC.md §bin/enter-stage.sh — a member whose name is not UTF-8 is removed, at the root and nested
    #[cfg(target_os = "linux")]
    #[test]
    fn the_wipe_removes_a_member_whose_name_is_not_utf8() {
        use std::os::unix::ffi::OsStrExt;
        let dir = crate::scratch::temp(format!("enter-stage-wipe-unnamed-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let bad = std::ffi::OsStr::from_bytes(b"bad\xff");
        std::fs::create_dir_all(dir.join("sub").join(bad)).expect("mk");
        std::fs::write(dir.join("sub").join(bad).join("f"), "").expect("w");
        std::fs::write(dir.join("sub/named"), "").expect("w");
        std::fs::write(dir.join(bad), "").expect("w");
        std::fs::write(dir.join("plain"), "").expect("w");
        std::fs::write(dir.join(".gitkeep"), "").expect("w");
        let wiped = wipe(&dir, ".tmp", "lead.md", &[]);
        let left = walk::list_dir(&dir);
        let _ = std::fs::remove_dir_all(&dir);
        assert_eq!(left, Ok(vec![(".gitkeep".to_string(), false)]), "the wipe left {:?}, failing {:?}", left, wiped.failed);
        assert!(wiped.failed.is_empty(), "a removal failed: {:?}", wiped.failed);
        let mut leaves: Vec<String> =
            wiped.removed.iter().map(|w| w.rsplit('/').next().unwrap_or(w).to_string()).collect();
        leaves.sort();
        assert_eq!(leaves, ["bad\u{fffd}", "plain", "sub"]);
    }

    // spec: lifecycle-kit/SPEC.md §The state machine — the leaf-level contract: a missing path is
    // named at its own path, never rolled into a parent's name
    #[test]
    fn a_removal_that_fails_is_named_at_its_own_path() {
        let mut kept = Kept::default();
        let missing = crate::scratch::temp(format!("enter-stage-absent-{}", std::process::id()));
        remove_member(&missing, false, &mut kept);
        assert_eq!(kept.failed, vec![missing.to_path_buf()]);
        assert_eq!(
            non_root_preserve(&["session-role".to_string(), "a/b".to_string()]),
            vec!["a/b".to_string()]
        );
    }

    // spec: lifecycle-kit/SPEC.md §The state machine — a child failing partway is never folded
    // into the removed set: only a wholly-removed child's own name reaches it, and the failure
    // keeps the nested path that actually failed
    #[test]
    #[cfg(unix)]
    fn a_partially_failed_child_is_absent_from_removed_and_named_at_its_failed_path() {
        use std::os::unix::fs::PermissionsExt;
        let dir = crate::scratch::temp(format!("enter-stage-wipe-mixed-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("ok-child")).expect("mk");
        std::fs::write(dir.join("ok-child/file"), "").expect("w");
        std::fs::create_dir_all(dir.join("locked-child")).expect("mk");
        std::fs::write(dir.join("locked-child/file"), "").expect("w");
        std::fs::set_permissions(dir.join("locked-child"), std::fs::Permissions::from_mode(0o555))
            .expect("chmod");
        let wiped = wipe(&dir, ".tmp", "lead.md", &[]);
        let _ = std::fs::set_permissions(
            dir.join("locked-child"),
            std::fs::Permissions::from_mode(0o755),
        );
        assert!(
            wiped.removed.iter().any(|w| w.ends_with("ok-child")),
            "a wholly-removed child was not named once: {:?}",
            wiped.removed
        );
        assert!(
            !wiped.removed.iter().any(|w| w.contains("locked-child")),
            "a partially-failed child's own name leaked into removed: {:?}",
            wiped.removed
        );
        assert!(
            wiped.failed.iter().any(|w| w.ends_with("locked-child/file")),
            "the failed leaf kept no path of its own: {:?}",
            wiped.failed
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    // spec: lifecycle-kit/SPEC.md §bin/enter-stage.sh — the shipped lock pattern's group yields the
    // holder's pid through the engine's one-group capture
    #[test]
    fn the_consumer_lock_pattern_captures_the_holders_pid() {
        let re = r"^claude agent [^ ]+ \(pid ([0-9]+) start [0-9]+\)$";
        let cap = EreCapture::compile(re).expect("the shipped pattern must compile");
        let reason = "claude agent a1b2 (pid 4321 start 99)";
        assert_eq!(cap.capture(reason).map(|(i, j)| &reason[i..j]), Some("4321"));
        assert_eq!(cap.capture("some other tool is holding this"), None);
    }

    // spec: lifecycle-kit/SPEC.md §bin/enter-stage.sh — the slug grammar is a refusal because
    // column 1 is whitespace-delimited: a two-word name silently shifts every field of every stamp
    #[test]
    fn the_rename_slug_grammar_refuses_what_would_shift_a_stamps_fields() {
        assert!(is_slug("a-name-9"));
        assert!(is_slug("0"));
        assert!(!is_slug(""));
        assert!(!is_slug("two words"));
        assert!(!is_slug("Upper-Case"));
        assert!(!is_slug("-leading-dash"));
        assert!(!is_slug(UNNAMED));
    }

    // spec: lifecycle-kit/SPEC.md §bin/enter-stage.sh — a surplus argument is refused rather than
    // dropped, and the refusal reaches the stamp path the sibling --rename arity check never did
    #[test]
    fn a_surplus_argument_after_the_stage_is_refused_by_name() {
        assert!(surplus_refusal(&[]).is_none());
        assert!(surplus_refusal(&["build".to_string()]).is_none());
        let trailing = surplus_refusal(&["build".to_string(), "--simulate".to_string()])
            .expect("a trailing --simulate must refuse");
        assert!(trailing.contains("--enter-stage --simulate <stage>"), "{}", trailing);
        let other = surplus_refusal(&["build".to_string(), "extra".to_string()])
            .expect("any surplus argument must refuse");
        assert!(other.contains("'extra'"), "{}", other);
        let opener = surplus_refusal(&[OPEN_LEAD_JOURNAL.to_string(), "--simulate".to_string()])
            .expect("a trailing --simulate after the opener must refuse");
        assert!(opener.contains("--enter-stage --simulate --open-lead-journal"), "{}", opener);
    }

    // spec: lifecycle-kit/SPEC.md §bin/enter-stage.sh — `--simulate`'s contract is that it runs
    // everything up to the write and writes nothing.
    #[test]
    fn no_pre_dispatch_refusal_path_writes_a_byte() {
        let dir = crate::scratch::temp(format!("enter-stage-nowrite-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("mk");
        let q = walk::child(&dir, "TASK-QUEUE.md").display().to_string();
        let s = walk::child(&dir, "WORKFLOW-STATE.txt").display().to_string();
        let v = walk::child(&dir, "valve.txt").display().to_string();
        std::fs::write(&q, "# q\n\n## Iteration: demo\n\n## Done\n").expect("w");
        std::fs::write(&s, "# c\n\n---\n\ndemo scope aaaaaaaa 2026-06-01 none\n").expect("w");
        std::fs::write(&v, "# c\ndemo build armed a reason\n").expect("w");
        let before: Vec<(String, Vec<u8>)> = [&q, &s, &v]
            .iter()
            .map(|p| ((*p).clone(), std::fs::read(p).expect("read")))
            .collect();

        assert_eq!(rewrite_header(&read(&q), "renamed").matches("## Iteration: renamed").count(), 1);
        let mangled = read(&s).replace("scope", "spec");
        assert_ne!(fields_two_to_last(&read(&s)), fields_two_to_last(&mangled));
        std::fs::write(&v, "# c\ndemo build\n").expect("w");
        let bad_before = std::fs::read(&v).expect("read");
        let mut valve = Valve::new();
        let c = Cfg {
            stages: vec!["scope".into(), "build".into()],
            first_stage: "scope".into(),
            queue: q.clone(),
            state: s.clone(),
            valve: v.clone(),
            gap_inbox: String::new(),
            lesson_evidence: String::new(),
            survey_record: String::new(),
            lead_journal: "lead-journal.md".into(),
            dispatch_marker: "stage-dispatch.txt".into(),
            audit_entry_stage: "build".into(),
            waiver_token: "align-waived".into(),
            boundary_truncate: vec![],
            boundary_preserve: vec![],
            boundary_require: vec![],
            entry_preflight: vec![],
            journal_pattern: "<stage>.md".into(),
            journal_require: "0".into(),
            worktree_check: "0".into(),
            worktree_re: None,
            tmpdir: dir.display().to_string(),
            role_file: String::new(),
        };
        assert!(valve.query(&c, "demo", "build").is_err(), "a malformed ledger must refuse");
        assert_eq!(std::fs::read(&v).expect("read"), bad_before, "the fail-closed refusal wrote the ledger");

        for (p, body) in before.iter().take(2) {
            assert_eq!(&std::fs::read(p).expect("read"), body, "a refusal path wrote {}", p);
        }
        let _ = std::fs::remove_dir_all(&dir);
    }

    const SET_RECORD: &str =
        "  **Set record**\n\n  **Push need (2026-06-01, inside the budget):** the closing push.\n\n";

    // spec: lifecycle-kit/SPEC.md §The iteration boundary — the boundary drops the set record
    #[test]
    fn the_boundary_drops_a_set_record_ended_by_a_rule() {
        let q = format!("# q\n\n## Iteration: demo\n\n{}---\n\n## Done\n", SET_RECORD);
        let (out, dropped) = drop_set_record(&q);
        assert!(dropped);
        assert_eq!(out, "# q\n\n## Iteration: demo\n\n---\n\n## Done\n");
    }

    #[test]
    fn the_boundary_drops_a_set_record_ended_by_a_heading() {
        let q = format!("# q\n\n## Iteration: demo\n\n{}## New Features\n\n## Done\n", SET_RECORD);
        let (out, dropped) = drop_set_record(&q);
        assert!(dropped);
        assert_eq!(out, "# q\n\n## Iteration: demo\n\n## New Features\n\n## Done\n");
    }

    #[test]
    fn the_boundary_keeps_a_preamble_above_the_set_record() {
        let q = format!(
            "# q\n\n## Iteration: demo\n\n  A consumer preamble.\n\n{}---\n\n## Done\n",
            SET_RECORD
        );
        let (out, dropped) = drop_set_record(&q);
        assert!(dropped);
        assert_eq!(out, "# q\n\n## Iteration: demo\n\n  A consumer preamble.\n\n---\n\n## Done\n");
    }

    #[test]
    fn a_record_abutting_the_rule_leaves_no_preamble_as_setext_text() {
        let want = "# q\n\n## Iteration: demo\n\n  A consumer preamble.\n\n---\n\n## Done\n";
        let q = "# q\n\n## Iteration: demo\n\n  A consumer preamble.\n\n  **Set record**\n\n  **Push need (2026-06-01, inside the budget):** the closing push.\n---\n\n## Done\n";
        let (out, dropped) = drop_set_record(q);
        assert!(dropped);
        assert_eq!(out, want);
        let q = "# q\n\n## Iteration: demo\n\n  A consumer preamble.\n  **Set record**\n  **Push need (2026-06-01, inside the budget):** the closing push.\n---\n\n## Done\n";
        let (out, dropped) = drop_set_record(q);
        assert!(dropped);
        assert_eq!(out, want);
    }

    #[test]
    fn a_queue_with_no_set_record_is_left_as_it_is() {
        let q = "# q\n\n## Iteration: demo\n\n  A consumer preamble.\n\n---\n\n## New Features\n\n  **Set record**\n";
        let (out, dropped) = drop_set_record(q);
        assert!(!dropped, "an opening line outside the header region is no set record");
        assert_eq!(out, q);
    }

    #[test]
    fn the_rename_keeps_the_set_record() {
        let q = format!("# q\n\n## Iteration: old\n\n{}---\n\n## Done\n", SET_RECORD);
        let renamed = rewrite_header(&q, "new");
        assert_eq!(renamed, q.replace("## Iteration: old", "## Iteration: new"));
    }
}
