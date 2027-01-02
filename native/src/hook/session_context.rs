// spec: context-kit/SPEC.md §The session-context hook — the session-start member: it assembles the
// session brief on stdout, every step degrading silently, and never fails a session.
use crate::emit::clear_verdict::{self, Posture};
use crate::emit::handover_note;
use crate::hook::{self, agent_context, binding, carry, Payload};
use crate::knobs::dead_path;
use crate::{evidence, proc, programs, walk};
use serde_json::Value;
use std::path::{Path, PathBuf};

pub const NAME: &str = "session-context";

pub const KNOBS: &[&str] = &[
    "CONTEXT_KIT_STATE_FILE",
    "CONTEXT_KIT_DRIFT_REPORT",
    "CONTEXT_KIT_STAGE_RULES",
    "CONTEXT_KIT_SESSION_ROLE_FILE",
    "CONTEXT_KIT_SWEEP_HORIZON_HOURS",
    "CONTEXT_KIT_SWEEP_PRESERVE",
    "CONTEXT_KIT_ENV_PROFILE_FILE",
    "CONTEXT_KIT_BRIEF_COMPONENT_MARK",
    "CONTEXT_KIT_BRIEF_NUDGES",
    "CONTEXT_KIT_BRIEF_FOOTER_FILE",
    "CONTEXT_KIT_BRIEF_COMMANDS",
    "CONTEXT_KIT_BRIEF_BUDGET",
    "CONTEXT_KIT_COMPACT_LIVE_STATE",
    "CONTEXT_KIT_COMPACT_SPELLINGS_FILE",
    "CONTEXT_KIT_COMPACT_COMMANDS",
    carry::FILE_KNOB,
    carry::ROLES_KNOB,
    agent_context::COMMANDS_KNOB,
    agent_context::BUDGET_KNOB,
    clear_verdict::POSTURE_KNOB,
    clear_verdict::MONITORS_KNOB,
    clear_verdict::STATE_COMMANDS_KNOB,
    handover_note::NOTES_KNOB,
    "GATE_SDK_TMP_DIR",
    "GATE_SDK_QUEUE_FILE",
    "GATE_SDK_NATIVE_BIN",
];

const RULE_OPEN: &str = "── Session context (context-kit session-context hook) ──────────────────";
const RULE_CLOSE: &str = "────────────────────────────────────────────────────────────────────────";

struct Knobs {
    state_file: String,
    drift_arm: String,
    stage_rules: String,
    role_file: String,
    horizon: Option<u64>,
    keep: Vec<String>,
    env_profile: String,
    mark: String,
    nudges: Vec<(String, String)>,
    footer_file: String,
    commands: Vec<String>,
    budget: Option<usize>,
    compact: CompactKnobs,
    carry: carry::Knobs,
    posture: Posture,
    verdict: clear_verdict::Knobs,
    tmp_dir: String,
    queue_file: String,
    door: String,
}

fn knobs() -> Result<Knobs, String> {
    Ok(Knobs {
        state_file: walk::knob_scalar("CONTEXT_KIT_STATE_FILE")?,
        drift_arm: walk::knob_scalar("CONTEXT_KIT_DRIFT_REPORT")?,
        stage_rules: walk::knob_scalar("CONTEXT_KIT_STAGE_RULES")?,
        role_file: walk::knob_scalar("CONTEXT_KIT_SESSION_ROLE_FILE")?,
        horizon: horizon_secs(&walk::knob_scalar("CONTEXT_KIT_SWEEP_HORIZON_HOURS")?)?,
        keep: walk::knob_array("CONTEXT_KIT_SWEEP_PRESERVE")?,
        env_profile: walk::knob_scalar("CONTEXT_KIT_ENV_PROFILE_FILE")?,
        mark: walk::knob_scalar("CONTEXT_KIT_BRIEF_COMPONENT_MARK")?,
        nudges: walk::knob_map("CONTEXT_KIT_BRIEF_NUDGES")?,
        footer_file: walk::knob_scalar("CONTEXT_KIT_BRIEF_FOOTER_FILE")?,
        commands: walk::knob_array("CONTEXT_KIT_BRIEF_COMMANDS")?,
        budget: budget_bytes("CONTEXT_KIT_BRIEF_BUDGET", &walk::knob_scalar("CONTEXT_KIT_BRIEF_BUDGET")?)?,
        carry: carry::knobs()?,
        compact: compact_knobs()?,
        posture: Posture::parse(&walk::knob_scalar(clear_verdict::POSTURE_KNOB)?)?,
        verdict: clear_verdict::knobs()?,
        tmp_dir: walk::knob_scalar("GATE_SDK_TMP_DIR")?,
        queue_file: walk::knob_scalar("GATE_SDK_QUEUE_FILE")?,
        door: crate::gates::door_spelling(&hook::at_project(&walk::knob_scalar("GATE_SDK_NATIVE_BIN")?)),
    })
}

// spec: context-kit/SPEC.md §The session-context hook — the compaction block's switches, which a
// dispatched agent's start reads with no other session knob
#[derive(Default)]
struct CompactKnobs {
    live_state: bool,
    spellings_file: String,
    commands: Vec<String>,
}

fn compact_knobs() -> Result<CompactKnobs, String> {
    Ok(CompactKnobs {
        live_state: switch("CONTEXT_KIT_COMPACT_LIVE_STATE", &walk::knob_scalar("CONTEXT_KIT_COMPACT_LIVE_STATE")?)?,
        spellings_file: walk::knob_scalar("CONTEXT_KIT_COMPACT_SPELLINGS_FILE")?,
        commands: walk::knob_array("CONTEXT_KIT_COMPACT_COMMANDS")?,
    })
}

// spec: context-kit/SPEC.md §Layout and configuration — `off` is no sweep, else whole hours; the
// predicate is the table validator's, so a value it admits always reads here
fn horizon_secs(raw: &str) -> Result<Option<u64>, String> {
    if raw == "off" {
        return Ok(None);
    }
    match raw.parse::<u64>() {
        Ok(h) if h > 0 => Ok(Some(h.saturating_mul(3600))),
        _ => Err(format!("CONTEXT_KIT_SWEEP_HORIZON_HOURS is '{}', neither a positive integer nor off", raw)),
    }
}

// spec: context-kit/SPEC.md §Layout and configuration — `off` is no fold, else a positive byte count,
// the table validator's predicate
pub(crate) fn budget_bytes(name: &str, raw: &str) -> Result<Option<usize>, String> {
    if raw == "off" {
        return Ok(None);
    }
    match raw.parse::<usize>() {
        Ok(b) if b > 0 => Ok(Some(b)),
        _ => Err(format!("{} is '{}', neither a positive integer nor off", name, raw)),
    }
}

// spec: context-kit/SPEC.md §The session-context hook — the line naming an overrun and the piece to
// trim, which the agent brief prints in the same words
pub(crate) fn head_line(total: usize, limit: usize, largest: &str) -> String {
    format!("⚠ brief {} bytes, over its {} budget — the harness may show only its head; trim {}\n", total, limit, largest)
}

// spec: context-kit/SPEC.md §Layout and configuration — `on` or `off`, the table validator's predicate
fn switch(name: &str, raw: &str) -> Result<bool, String> {
    match raw {
        "on" => Ok(true),
        "off" => Ok(false),
        _ => Err(format!("{} is '{}', neither on nor off", name, raw)),
    }
}

pub fn run(payload: &Payload) -> i32 {
    // spec: context-kit/SPEC.md §The session-context hook — a payload with a child id is answered with
    // that agent's brief before anything of the session's is read
    if payload.value().and_then(binding::child_id).is_some() {
        return match child_brief(payload.value()) {
            Ok(text) => {
                print!("{}", text.unwrap_or_default());
                0
            }
            Err(e) => hook::decline(NAME, &e, payload.value()),
        };
    }
    // spec: context-kit/SPEC.md §The session-context hook — a knob that cannot resolve is the one
    // path that prints no brief: the member declines before its first line
    let k = match knobs() {
        Ok(k) => k,
        Err(e) => return hook::decline(NAME, &e, payload.value()),
    };
    print!("{}", brief(&k, payload.value()));
    0
}

fn child_brief(payload: Option<&Value>) -> Result<Option<String>, String> {
    let k = compact_knobs()?;
    let block = compaction(&k, payload).map_or_else(String::new, |c| compaction_block(k.live_state, c));
    agent_context::text(payload, &block)
}

// spec: context-kit/SPEC.md §The always-loaded meter — under the meter's mark the steps that recurse
// or act are skipped
fn metered() -> bool {
    std::env::var_os(crate::emit::always_loaded::METERED_VAR).is_some_and(|v| !v.is_empty())
}

// spec: context-kit/SPEC.md §The session-context hook — a brief is a sequence of named blocks; a
// foldable one carries its fold rank and the one line that reaches its body
struct Block {
    name: &'static str,
    body: String,
    rank: u8,
    fold: Option<Box<dyn Fn() -> String>>,
    cut: Option<Box<dyn Fn(usize) -> String>>,
}

impl Block {
    fn plain(name: &'static str, body: String) -> Block {
        Block { name, body, rank: 0, fold: None, cut: None }
    }
    fn foldable(name: &'static str, body: String, rank: u8, fold: Box<dyn Fn() -> String>) -> Block {
        Block { name, body, rank, fold: Some(fold), cut: None }
    }
}

const FOLD_RANKS: [u8; 3] = [1, 2, 3];

// spec: context-kit/SPEC.md §The session-context hook — the bytes a cut leaves the session state,
// whatever the other blocks take
const STATE_FLOOR: usize = 1_000;

// spec: context-kit/SPEC.md §The session-context hook — fold by rank while over budget, then cut the
// session state to the room left or its floor; a brief still over budget names its overrun and its largest unfolded block directly under the opening rule
fn fit(mut blocks: Vec<Block>, budget: Option<usize>) -> String {
    let frame = RULE_OPEN.len() + 2 + RULE_CLOSE.len() + 1;
    let size = |bs: &[Block]| frame + bs.iter().map(|b| b.body.len()).sum::<usize>();
    let mut head = String::new();
    if let Some(limit) = budget {
        for rank in FOLD_RANKS {
            if size(&blocks) <= limit {
                break;
            }
            for b in blocks.iter_mut().filter(|b| b.rank == rank) {
                if let Some(fold) = b.fold.take() {
                    b.body = fold();
                }
            }
        }
        let over = size(&blocks).saturating_sub(limit);
        if over > 0 {
            for b in blocks.iter_mut() {
                if let Some(cut) = b.cut.take() {
                    b.body = cut(b.body.len().saturating_sub(over).max(STATE_FLOOR));
                }
            }
        }
        let total = size(&blocks);
        if total > limit {
            let largest = blocks
                .iter()
                .filter(|b| b.fold.is_some() || b.rank == 0)
                .max_by_key(|b| b.body.len())
                .map_or("", |b| b.name);
            head = head_line(total, limit, largest);
        }
    }
    let mut out = format!("{}\n{}\n", RULE_OPEN, head);
    for b in &blocks {
        out.push_str(&b.body);
    }
    out.push_str(RULE_CLOSE);
    out.push('\n');
    out
}

fn brief(k: &Knobs, payload: Option<&Value>) -> String {
    assemble(k, gather(k, payload))
}

// spec: context-kit/SPEC.md §The session-context hook — every input the brief reads, gathered
// before assembly; it derives no default, so an input added here fails to compile in the worst-case
// test until a size is chosen for it. `None` is an input the run did not produce.
struct Gathered {
    stage: String,
    index: String,
    collapsed_index: Option<String>,
    dirty: Option<(Vec<String>, String)>,
    drift: Option<String>,
    commands: Vec<String>,
    nudge: Option<String>,
    backstop: String,
    sweep: Option<String>,
    footer: String,
    rules: Option<Result<String, i32>>,
    profile: Option<String>,
    notice: Option<String>,
    compaction: Option<Compaction>,
    carried: String,
    state: Option<clear_verdict::Brief>,
}

const STATE_HEADING: &str = "Session state (a note is a record, not a permission):";

// spec: context-kit/SPEC.md §The session-context hook — the state lines under their heading, and under
// the clear posture the one line that suggests the clear
fn state_block(posture: Posture, door: &str, lines: &str) -> String {
    let mut out = format!("{}\n{}", STATE_HEADING, lines);
    if posture == Posture::Clear {
        out.push_str(&format!(
            "At a task boundary run {} --clear-verdict, and on \"clear yes\" suggest that the user clear the session. Mid-task, compact.\n",
            door
        ));
    }
    out.push('\n');
    out
}

// spec: context-kit/SPEC.md §The session-context hook — the state block never folds: over budget it is
// cut to the bytes it is given, its own frame among them
fn state_in(posture: Posture, door: String, state: clear_verdict::Brief) -> Block {
    let body = state_block(posture, &door, &state.within(usize::MAX));
    let cut = move |bytes: usize| {
        let frame = state_block(posture, &door, "").len();
        state_block(posture, &door, &state.within(bytes.saturating_sub(frame)))
    };
    Block { cut: Some(Box::new(cut)), ..Block::plain("the session state", body) }
}

// spec: context-kit/SPEC.md §The session-context hook — the compaction block's gathered pieces, read
// only on a start whose source is the compaction value
struct Compaction {
    spellings: Option<String>,
    commands: Vec<String>,
}

const LIVE_STATE_LINE: &str =
    "After compaction: re-read live state (git status, the files and records you act on) before acting on a summary claim.";

// spec: context-kit/SPEC.md §The session-context hook — a start after a compaction is the payload's
// start source at the compaction value; an absent payload or any other value is none
fn compacted(payload: Option<&Value>) -> bool {
    hook::field(payload, &[binding::START_SOURCE]) == binding::START_SOURCE_COMPACT
}

fn compaction(k: &CompactKnobs, payload: Option<&Value>) -> Option<Compaction> {
    compacted(payload).then(|| Compaction {
        spellings: (!k.spellings_file.is_empty())
            .then(|| own_piece("CONTEXT_KIT_COMPACT_SPELLINGS_FILE", &k.spellings_file))
            .flatten(),
        commands: run_commands(&k.commands, "CONTEXT_KIT_COMPACT_COMMANDS"),
    })
}

// spec: context-kit/SPEC.md §The session-context hook — a piece read from a consumer's file, or the
// line that names its knob where the set path names nothing
fn own_piece(knob: &str, file: &str) -> Option<String> {
    dead_path::absent_line(knob, file)
        .or_else(|| std::fs::read(file).ok().map(|b| String::from_utf8_lossy(&b).into_owned()))
}

// spec: context-kit/SPEC.md §The session-context hook — the live-state line, the spellings file
// verbatim, then each command printed as a brief command is; every piece off prints nothing
fn compaction_block(live_state: bool, c: Compaction) -> String {
    let mut out = String::new();
    if live_state {
        out.push_str(LIVE_STATE_LINE);
        out.push('\n');
    }
    if let Some(text) = c.spellings.filter(|t| !t.trim().is_empty()) {
        out.push_str(&with_newline(&text));
    }
    if !out.is_empty() {
        out.push('\n');
    }
    out.push_str(&command_lines(&c.commands));
    out
}

// spec: context-kit/SPEC.md §The session-context hook — a configured command's stdout with a blank
// line after it, one that printed nothing silent
pub(crate) fn command_lines(texts: &[String]) -> String {
    let mut out = String::new();
    for text in texts.iter().filter(|t| !t.trim().is_empty()) {
        out.push_str(&with_newline(text));
        out.push('\n');
    }
    out
}

pub(crate) fn run_commands(cmds: &[String], knob: &'static str) -> Vec<String> {
    cmds.iter()
        .filter_map(|cmd| {
            let words: Vec<&str> = cmd.split_ascii_whitespace().collect();
            configured(&words, knob).map(|(_, text)| text)
        })
        .collect()
}

// spec: context-kit/SPEC.md §The session-context hook — the gathering half: every command the
// brief spawns, every file it reads and every act it takes, skipped where the assembly would drop it
fn gather(k: &Knobs, payload: Option<&Value>) -> Gathered {
    let stage = std::fs::read(&k.state_file)
        .map(|b| crate::stages::current_stage(&String::from_utf8_lossy(&b)))
        .unwrap_or_default();
    let lead = is_lead(&k.role_file, payload);
    let metered = metered();
    let index_text = |collapse: bool| {
        let mut index = vec!["--emit", "queue-index"];
        if collapse {
            index.push("--collapse-deferred");
        }
        match own_arm(&index) {
            Some((0, text)) => format!("{}\n", text),
            _ => "(queue-index unavailable)\n\n".to_string(),
        }
    };
    let full_board = stage == "close" || stage == "scope";
    let drift = (!k.drift_arm.is_empty() && !metered && unknown_drift_arm(k).is_none())
        .then(|| own_arm(&["--emit", &k.drift_arm, "--trend"]).map(|(_, text)| text))
        .flatten();
    // spec: context-kit/SPEC.md §The session-context hook — a brief command's line is the point,
    // so it prints whatever status the command exits
    let commands = run_commands(&k.commands, "CONTEXT_KIT_BRIEF_COMMANDS");
    let compaction = compaction(&k.compact, payload);
    let nudge = (!lead)
        .then(|| k.nudges.iter().find(|(s, _)| *s == stage))
        .flatten()
        .and_then(|(_, file)| own_piece("CONTEXT_KIT_BRIEF_NUDGES", file));
    let rules = (!lead && !stage.is_empty() && !k.stage_rules.is_empty()).then(|| {
        let mut words: Vec<&str> = k.stage_rules.split_ascii_whitespace().collect();
        words.push(&stage);
        match configured(&words, "CONTEXT_KIT_STAGE_RULES") {
            Some((0, block)) => Ok(block),
            failed => Err(failed.map_or(NOT_STARTED, |(rc, _)| rc)),
        }
    });
    let profile = Path::new(&k.env_profile).is_file().then(|| {
        if !metered {
            let _ = own_arm(&["--emit", "env-probe"]);
        }
        std::fs::read(&k.env_profile).ok().map(|b| String::from_utf8_lossy(&b).into_owned())
    });
    Gathered {
        index: index_text(!full_board),
        collapsed_index: full_board.then(|| index_text(true)),
        dirty: dirty_surface(&k.mark),
        drift,
        commands,
        nudge,
        backstop: memory_backstop(),
        sweep: (!metered).then(|| sweep(k, std::time::SystemTime::now())),
        footer: footer(k),
        rules,
        profile: profile.flatten(),
        notice: (!metered)
            .then(|| own_arm(&["--emit", "update-notice"]))
            .flatten()
            .filter(|(rc, _)| *rc == 0)
            .map(|(_, text)| text),
        compaction,
        carried: carry::print(&carry::for_main(&carry::load(&k.carry))),
        state: (k.posture != Posture::Off).then(|| clear_verdict::for_brief(&k.verdict, payload)),
        stage,
    }
}

// spec: context-kit/SPEC.md §The session-context hook — the assembly half, pure over its inputs:
// the frames, the block order and the fold, which the worst-case test holds at build time
fn assemble(k: &Knobs, g: Gathered) -> String {
    let mut blocks: Vec<Block> = Vec::new();
    if let Some(c) = g.compaction {
        blocks.push(Block::plain("the compaction block", compaction_block(k.compact.live_state, c)));
    }
    match g.collapsed_index {
        Some(collapsed) => {
            let door = k.door.clone();
            blocks.push(Block::foldable(
                "the queue index",
                g.index,
                3,
                Box::new(move || {
                    let mut text = collapsed.clone();
                    text.insert_str(
                        text.len() - 1,
                        &format!("(Deferred board folded to fit the brief budget — full board: {} --emit queue-index)\n", door),
                    );
                    text
                }),
            ));
        }
        None => blocks.push(Block::plain("the queue index", g.index)),
    }

    if let Some((changed, text)) = g.dirty {
        let (mark, door) = (k.mark.clone(), k.door.clone());
        blocks.push(Block::foldable(
            "the dirty-surface pub-index",
            text,
            1,
            Box::new(move || folded_surface(&changed, &mark, &door)),
        ));
    }

    if let Some(line) = unknown_drift_arm(k) {
        blocks.push(Block::plain("the drift line", line));
    }
    if let Some(text) = g.drift {
        let line = text.trim_end_matches('\n');
        if !line.is_empty() {
            blocks.push(Block::plain(
                "the drift line",
                format!("{}  (full: {} --emit {})\n\n", line, k.door, k.drift_arm),
            ));
        }
    }

    blocks.push(Block::plain("the brief commands", command_lines(&g.commands)));
    if let Some(state) = g.state {
        blocks.push(state_in(k.posture, k.door.clone(), state));
    }
    blocks.push(Block::plain("the carried rules", g.carried));

    if let Some(text) = g.nudge {
        blocks.push(Block::plain("the stage nudge", format!("{}\n", with_newline(&text))));
    }

    blocks.push(Block::plain("the memory backstop", g.backstop));
    if let Some(line) = g.sweep {
        blocks.push(Block::plain("the sweep line", line));
    }
    blocks.push(Block::plain("the footer", g.footer));

    if let Some(rules) = g.rules {
        let text = match rules {
            Ok(block) => {
                let block = block.trim_end_matches('\n');
                if block.is_empty() {
                    String::new()
                } else {
                    format!(
                        "\nCraft rules for the {} stage — follow the doctrine link before the matching action:\n{}\n",
                        g.stage, block
                    )
                }
            }
            Err(rc) => format!(
                "\n⚠ craft rules unavailable: the CONTEXT_KIT_STAGE_RULES command exited {} — fix the knob (context-kit/SPEC.md §Layout and configuration).\n",
                rc
            ),
        };
        blocks.push(Block::plain("the craft rules", text));
    }

    if let Some(body) = g.profile {
        blocks.push(profile_block(&k.env_profile, &body));
    }

    if let Some(text) = g.notice {
        blocks.push(Block::plain("the update notice", text));
    }
    fit(blocks, k.budget)
}

fn profile_block(file: &str, body: &str) -> Block {
    let (name, size) = (file.to_string(), body.len());
    Block::foldable(
        "the env profile",
        format!("\nLocal env profile ({}) — adapt commands to this box:\n{}", file, body),
        2,
        Box::new(move || {
            format!(
                "\nLocal env profile ({}, {} bytes) folded to fit the brief budget — read it before adapting commands to this box.\n",
                name, size
            )
        }),
    )
}

// spec: context-kit/SPEC.md §The session-context hook — a drift knob naming no arm says so where the
// drift line stands, since the child's refusal would be dropped with its line
fn unknown_drift_arm(k: &Knobs) -> Option<String> {
    let known = k.drift_arm.is_empty() || crate::emit::lookup(&format!("--emit-{}", k.drift_arm)).is_some();
    (!known).then(|| {
        format!(
            "(no drift line: CONTEXT_KIT_DRIFT_REPORT names '{}', and {} --emit has no such arm)\n\n",
            k.drift_arm, k.door
        )
    })
}

fn folded_surface(changed: &[String], mark: &str, door: &str) -> String {
    let mut out = format!(
        "Uncommitted changes touch: {}\nTheir pub-index is folded to fit the brief budget — run it per component:\n",
        changed.join(" ")
    );
    for c in changed {
        out.push_str(&format!("  {} --emit pub-index {}/{}/\n", door, c, mark));
    }
    out.push('\n');
    out
}

// spec: context-kit/SPEC.md §The session-context hook — the status a shell reports for a command it
// could not start, which step 8's warning names
const NOT_STARTED: i32 = 127;

fn with_newline(text: &str) -> String {
    if text.ends_with('\n') {
        text.to_string()
    } else {
        format!("{}\n", text)
    }
}

// spec: gate-sdk/SPEC.md §run-gates — a sibling arm is this binary re-exec'd as a child, never an
// in-process dispatch: the child resolves its own knobs and its fault stays its own
fn own_arm(args: &[&str]) -> Option<(i32, String)> {
    spawned(&own_image()?, args)
}

fn own_image() -> Option<programs::Program> {
    let exe = crate::proc::self_image().ok()?;
    Some(programs::CHECKWRIGHT_GATES.at(exe.display().to_string()))
}

// spec: context-kit/SPEC.md §The session-context hook — under a designation every child runs in the
// configuration root with the designation exported, so it reads the project and not the clone
pub(crate) fn designated() -> (Option<String>, Vec<(String, String)>) {
    let root = walk::config_root().ok().flatten();
    let env = root.iter().map(|r| (walk::PROJECT_VAR.to_string(), r.clone())).collect();
    (root, env)
}

fn spawned(program: &programs::Program, args: &[&str]) -> Option<(i32, String)> {
    let (root, env) = designated();
    let done = proc::run_in(program, args, &env, root.as_deref().map(Path::new)).ok()?;
    Some((done.reported_code(), String::from_utf8_lossy(done.streams().0).into_owned()))
}

// spec: context-kit/SPEC.md §The session-context hook — a configured command is split on blanks and
// spawned with no shell: a first word beginning `--` names an arm of this binary, any other a program,
// a relative path among them answering against the configuration root
pub(crate) fn program_of<'a>(words: &'a [&'a str], knob: &'static str) -> Option<(programs::Program, &'a [&'a str])> {
    let (head, rest) = words.split_first()?;
    if head.starts_with("--") {
        return Some((own_image()?, words));
    }
    let program = if head.contains(['/', '\\']) { walk::anchored(head) } else { head.to_string() };
    Some((programs::Program::consumer(knob, program), rest))
}

fn configured(words: &[&str], knob: &'static str) -> Option<(i32, String)> {
    let (program, args) = program_of(words, knob)?;
    spawned(&program, args)
}

// spec: context-kit/SPEC.md §The session-context hook — lead iff the marker's id is the 8-char
// prefix of this fire's payload session id; an absent or unparseable payload is an absent signal
fn is_lead(role_file: &str, payload: Option<&Value>) -> bool {
    let Ok(text) = std::fs::read_to_string(role_file) else { return false };
    let mut fields = text.lines().next().unwrap_or("").split_whitespace();
    let (role, sid) = (fields.next().unwrap_or(""), fields.next().unwrap_or(""));
    let own: String = hook::field(payload, &[hook::binding::SESSION_ID]).chars().take(8).collect();
    role == "lead" && !sid.is_empty() && own == sid
}

// spec: context-kit/SPEC.md §The session-context hook — step 2: a component is a top-level
// directory holding the configured mark, and an empty mark turns the step off
fn changed_components(paths: &[String], mark: &str, holds_mark: &dyn Fn(&str) -> bool) -> Vec<String> {
    if mark.is_empty() {
        return Vec::new();
    }
    let mut out: Vec<String> = paths
        .iter()
        .filter_map(|p| p.split_once('/').map(|(top, _)| top.to_string()))
        .filter(|top| holds_mark(top))
        .collect();
    out.sort();
    out.dedup();
    out
}

fn dirty_surface(mark: &str) -> Option<(Vec<String>, String)> {
    let away = hook::away_root();
    let status = crate::listing::status(away.as_deref(), &[])?;
    let paths: Vec<String> = status.into_iter().map(|s| s.path).collect();
    let changed = changed_components(&paths, mark, &|top| {
        Path::new(&hook::at_project(top)).join(mark).is_dir()
    });
    if changed.is_empty() {
        return None;
    }
    let mut out = format!(
        "Uncommitted changes touch: {}\nPublic API surface of those components (pub-index — read the file for bodies):\n\n",
        changed.join(" ")
    );
    for c in &changed {
        if let Some((0, text)) = own_arm(&["--emit", "pub-index", &format!("{}/{}/", c, mark)]) {
            out.push_str(&text);
        }
    }
    out.push('\n');
    Some((changed, out))
}

fn holds_content(dir: &Path) -> bool {
    let Ok(entries) = walk::list_dir(dir) else { return false };
    entries.iter().any(|(name, is_dir)| {
        if *is_dir {
            holds_content(&dir.join(name))
        } else {
            name != ".gitkeep"
        }
    })
}

fn memory_backstop() -> String {
    let Some((0, dirs)) = own_arm(&["--emit", "memory-dirs"]) else { return String::new() };
    match dirs.lines().find(|d| Path::new(d).is_dir() && holds_content(Path::new(d))) {
        Some(d) => format!(
            "⚠ harness memory dir holds content ({}) — durable facts belong in a tracked surface (context-kit/SPEC.md §The memory-off doctrine), not per-session memory.\n\n",
            d
        ),
        None => String::new(),
    }
}

// spec: context-kit/SPEC.md §The session-context hook — when a path came to stand where it is: a copy
// keeps its source's modified time, and neither of these moves with it
#[cfg(unix)]
fn arrived(m: &std::fs::Metadata) -> Option<std::time::SystemTime> {
    use std::os::unix::fs::MetadataExt;
    std::time::UNIX_EPOCH.checked_add(std::time::Duration::from_secs(u64::try_from(m.ctime()).ok()?))
}

#[cfg(not(unix))]
fn arrived(m: &std::fs::Metadata) -> Option<std::time::SystemTime> {
    m.created().ok()
}

fn stale(path: &Path, now: std::time::SystemTime, horizon: u64) -> bool {
    path.symlink_metadata()
        .ok()
        .and_then(|m| m.modified().ok().max(arrived(&m)))
        .and_then(|t| now.duration_since(t).ok())
        .is_some_and(|age| age.as_secs() > horizon)
}

struct Spare<'a> {
    keep: &'a [String],
    marker: &'a str,
}

// spec: context-kit/SPEC.md §The session-context hook — step 6, depth-first so a stale directory
// goes once it is empty; the count is what was removed. A keep-list name is matched at the scratch
// root alone and never descended; the marker is matched by its whole resolved path at any depth
fn sweep_dir(dir: &Path, root: bool, now: std::time::SystemTime, horizon: u64, spare: &Spare) -> usize {
    let Ok(entries) = walk::list_dir(dir) else { return 0 };
    let mut swept = 0;
    for (name, is_dir) in entries {
        if walk::PLACEHOLDERS.contains(&name.as_str()) || (root && spare.keep.contains(&name)) {
            continue;
        }
        let path = dir.join(&name);
        if walk::normalize_abs(&path.to_string_lossy()) == spare.marker {
            continue;
        }
        let old = stale(&path, now, horizon);
        if is_dir {
            swept += sweep_dir(&path, false, now, horizon, spare);
            if old && std::fs::remove_dir(&path).is_ok() {
                swept += 1;
            }
        } else if old && !evidence::live_record(&path) && std::fs::remove_file(&path).is_ok() {
            swept += 1;
        }
    }
    swept
}

// spec: gate-sdk/SPEC.md §Layout and configuration — a path under the scratch root the sweep leaves: a
// placeholder at any depth, or anything in a child the keep list names
fn sweep_leaves(path: &str, keep: &[String]) -> bool {
    let (top, leaf) = (path.split('/').next(), path.rsplit('/').next());
    leaf.is_some_and(|n| walk::PLACEHOLDERS.contains(&n)) || keep.iter().any(|k| top == Some(k.as_str()))
}

// spec: context-kit/SPEC.md §The session-context hook — the scratch dir and the marker resolve against
// the toplevel the member runs at, or the project it follows away from its own, so the marker match
// compares whole paths; an observed run deletes nothing (gate-sdk/SPEC.md §The harness-integration arm)
fn sweep(k: &Knobs, now: std::time::SystemTime) -> String {
    let Some(horizon) = k.horizon else { return String::new() };
    let Some(here) = hook::away_root().or_else(|| walk::cwd().ok()) else { return String::new() };
    let named = PathBuf::from(walk::abs_against(&here, &k.role_file));
    let marker = named.parent().zip(named.file_name()).map_or_else(String::new, |(dir, leaf)| {
        let dir = walk::physical_against(&here, &dir.to_string_lossy());
        walk::normalize_abs(&walk::child(Path::new(&dir), &leaf.to_string_lossy()).to_string_lossy())
    });
    let keep: Vec<String> = k.keep.iter().filter(|e| !e.contains('/')).cloned().collect();
    let mut lines: Vec<String> = Vec::new();
    if !hook::observed() {
        let spare = Spare { keep: &keep, marker: &marker };
        let leaves = walk::Leaves { knob: "CONTEXT_KIT_SWEEP_PRESERVE", path: &|f| sweep_leaves(f, &keep) };
        match walk::sweep_root(&here, &k.tmp_dir, &[&k.state_file, &k.queue_file], &leaves) {
            Err((why, help)) => lines.push(format!("scratch sweep skipped: GATE_SDK_TMP_DIR is '{}', which {} — {}", k.tmp_dir, why, help)),
            Ok(root) => match root.map_or(0, |r| sweep_dir(&r, true, now, horizon, &spare)) {
                0 => {}
                n => lines.push(format!("Tidied {} stale scratch path(s) from {}/.", n, k.tmp_dir)),
            },
        }
    }
    for e in k.keep.iter().filter(|e| e.contains('/')) {
        lines.push(format!(
            "sweep keep-list entry '{}' spares nothing: CONTEXT_KIT_SWEEP_PRESERVE names scratch-root children",
            e
        ));
    }
    if lines.is_empty() {
        return String::new();
    }
    format!("{}\n\n", lines.join("\n"))
}

// spec: context-kit/SPEC.md §The session-context hook — step 7: a configured footer file prints
// verbatim, else the built-in one, its public-surface line spelled with the component mark; a set
// path that names nothing is said above the built-in one
fn footer(k: &Knobs) -> String {
    let dead = dead_path::absent_line("CONTEXT_KIT_BRIEF_FOOTER_FILE", &k.footer_file);
    if dead.is_none() && !k.footer_file.is_empty() {
        return std::fs::read_to_string(&k.footer_file)
            .map(|t| with_newline(&t))
            .unwrap_or_default();
    }
    let mut out = dead.map_or_else(String::new, |l| with_newline(&l));
    out.push_str(
        "Before opening source for a task, run the matching surface index first\n(index, then read the one you need):\n",
    );
    if !k.mark.is_empty() {
        out.push_str(&format!(
            "  • {} --emit pub-index <component>/{}/    — public API surface (ships rust, ts)\n",
            k.door, k.mark
        ));
    }
    out.push_str(&format!(
        "  • {door} --emit md-index <file.md>            — large markdown / SPEC outline\n  • {door} --emit md-section <file.md> \"<head>\" — extract one section by heading\n",
        door = k.door
    ));
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    // spec: context-kit/SPEC.md §The session-context hook — a changed path names its top-level
    // directory, which is a component only where it holds the mark; an empty mark is no step
    #[test]
    fn a_component_is_a_changed_top_level_directory_holding_the_mark() {
        let paths: Vec<String> = ["alpha/src/lib.rs", "beta/notes.md", "README.md", "alpha/src/new.rs"]
            .map(String::from)
            .to_vec();
        let holds = |top: &str| top == "alpha";
        assert_eq!(changed_components(&paths, "src", &holds), vec!["alpha"]);
        assert!(changed_components(&paths, "", &holds).is_empty());
        assert!(changed_components(&["README.md".to_string()], "src", &holds).is_empty());
    }

    // spec: context-kit/SPEC.md §The session-context hook — the marker's id against the payload's
    // own, eight characters of it; no payload, another id and another role are each no signal
    #[test]
    fn the_lead_signal_is_the_markers_id_matching_the_payloads() {
        let dir = crate::scratch::temp(format!("cw-session-role-{}", std::process::id()));
        std::fs::create_dir_all(&dir).expect("scratch dir");
        let file = dir.join("session-role");
        std::fs::write(&file, "lead abcd1234\n").expect("marker");
        let f = file.display().to_string();
        let own: Value = serde_json::from_str(r#"{"session_id":"abcd1234-ffff"}"#).expect("json");
        let other: Value = serde_json::from_str(r#"{"session_id":"00001234-ffff"}"#).expect("json");
        assert!(is_lead(&f, Some(&own)));
        assert!(!is_lead(&f, Some(&other)));
        assert!(!is_lead(&f, None));
        std::fs::write(&file, "stage abcd1234\n").expect("marker");
        assert!(!is_lead(&f, Some(&own)));
        assert!(!is_lead(&walk::child(&dir, "absent").display().to_string(), Some(&own)));
        let _ = std::fs::remove_dir_all(&dir);
    }

    // spec: context-kit/SPEC.md §The session-context hook — the sweep spares the two keep files, the
    // marker and a root keep-list name whole at any age, and anything younger than the horizon; it
    // takes a stale directory once it is empty, a nested keep-list basename, and nothing at off
    #[test]
    fn the_sweep_takes_only_stale_paths_and_spares_the_keep_files() {
        let _knobs = crate::knobenv::lock();
        let dir = crate::scratch::temp(format!("cw-session-sweep-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        for d in ["old", "kept/deep", "other"] {
            std::fs::create_dir_all(dir.join(d)).expect("scratch dir");
        }
        let files = [
            "fresh.txt",
            ".gitkeep",
            ".gitignore",
            "old/inner.txt",
            "session-role",
            "kept/deep/note.txt",
            "other/kept",
        ];
        for f in files {
            std::fs::write(dir.join(f), "x").expect("scratch file");
        }
        let marker = walk::normalize_abs(&walk::child(&dir, "session-role").to_string_lossy());
        let keep = vec!["kept".to_string()];
        let spare = Spare { keep: &keep, marker: &marker };
        let horizon = 3600;
        let now = std::time::SystemTime::now();
        assert_eq!(sweep_dir(&dir, true, now, horizon, &spare), 0);
        let later = now + std::time::Duration::from_secs(horizon + 60);
        assert_eq!(sweep_dir(&dir, true, later, horizon, &spare), 5);
        assert!(dir.join(".gitkeep").is_file() && dir.join(".gitignore").is_file());
        assert!(dir.join("session-role").is_file() && dir.join("kept/deep/note.txt").is_file());
        assert!(!dir.join("old").exists() && !dir.join("fresh.txt").exists() && !dir.join("other").exists());
        std::fs::write(dir.join("aged.txt"), "x").expect("scratch file");
        let k = Knobs {
            horizon: None,
            tmp_dir: dir.display().to_string(),
            role_file: String::new(),
            keep: Vec::new(),
            ..knobs_for_test("", "")
        };
        assert_eq!(sweep(&k, later), "");
        assert!(dir.join("aged.txt").is_file());
        let _ = std::fs::remove_dir_all(&dir);
    }

    // spec: gate-sdk/SPEC.md §The harness-integration arm — an observed run skips the sweep, so a
    // stale path the enforcing run takes survives the trial
    #[test]
    fn an_observed_run_sweeps_nothing() {
        let env = crate::knobenv::lock();
        let dir = crate::scratch::temp(format!("cw-session-observed-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("scratch dir");
        std::fs::write(dir.join("aged.txt"), "x").expect("scratch file");
        let k = Knobs { horizon: Some(3600), tmp_dir: dir.display().to_string(), ..knobs_for_test("", "") };
        let later = std::time::SystemTime::now() + std::time::Duration::from_secs(3600 + 60);
        env.set(hook::OBSERVED_VAR, "1");
        let trial = sweep(&k, later);
        env.remove(hook::OBSERVED_VAR);
        assert_eq!(trial, "");
        assert!(dir.join("aged.txt").is_file());
        assert!(sweep(&k, later).starts_with("Tidied 1 stale scratch path(s)"));
        assert!(!dir.join("aged.txt").exists());
        let _ = std::fs::remove_dir_all(&dir);
    }

    fn scratch_for_sweep(name: &str) -> (crate::scratch::Scratch, Knobs) {
        let dir = crate::scratch::temp(format!("cw-session-{}-{}", name, std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("scratch dir");
        let k = Knobs { tmp_dir: dir.display().to_string(), ..knobs_for_test("", "") };
        (dir, k)
    }

    // spec: context-kit/SPEC.md §The session-context hook — a path that arrived inside the horizon is
    // kept whatever modified time it carries, and goes once its arrival is past the horizon too
    #[test]
    fn a_recent_arrival_with_an_old_modified_time_is_kept() {
        let _knobs = crate::knobenv::lock();
        let (dir, k) = scratch_for_sweep("arrival");
        let copied = dir.join("copied.txt");
        std::fs::write(&copied, "x").expect("scratch file");
        let now = std::time::SystemTime::now();
        let old = now - std::time::Duration::from_secs(10 * 86400);
        std::fs::File::options().write(true).open(&copied).and_then(|f| f.set_modified(old)).expect("an old modified time");
        assert_eq!(sweep(&k, now), "");
        assert!(copied.is_file(), "a fresh copy was swept on its source's date");
        assert!(sweep(&k, now + std::time::Duration::from_secs(3600 + 60)).starts_with("Tidied 1 stale"));
        assert!(!copied.exists());
    }

    // spec: context-kit/SPEC.md §The session-context hook — a run record of a live process is kept at
    // any age; a dead process's record and one no reader parses go as any stale path does
    #[test]
    fn a_live_producers_run_record_outlives_the_horizon() {
        let _knobs = crate::knobenv::lock();
        let (dir, k) = scratch_for_sweep("record");
        let mut child = std::process::Command::new("git")
            .args(["hash-object", "--stdin"])
            .stdin(std::process::Stdio::piped())
            .stdout(std::process::Stdio::null())
            .spawn()
            .expect("a live child");
        let record = format!("pid={} run=live\ntree=none\n", child.id());
        std::fs::write(dir.join("live.run"), &record).expect("record");
        std::fs::write(dir.join("unread.run"), "no record\n").expect("record");
        let later = std::time::SystemTime::now() + std::time::Duration::from_secs(3600 + 60);
        let first = sweep(&k, later);
        let kept = dir.join("live.run").is_file();
        drop(child.stdin.take());
        child.wait().expect("the child ends");
        assert!(kept, "a live producer's record was swept: {}", first);
        assert!(first.starts_with("Tidied 1 stale") && !dir.join("unread.run").exists(), "{}", first);
        assert!(sweep(&k, later).starts_with("Tidied 1 stale"));
        assert!(!dir.join("live.run").exists());
    }

    // spec: gate-sdk/SPEC.md §Layout and configuration — a scratch directory holding a .git entry is
    // another checkout: the step names it in one line and sweeps nothing
    #[test]
    fn a_scratch_directory_that_is_a_checkout_is_named_and_kept() {
        let _knobs = crate::knobenv::lock();
        let (dir, k) = scratch_for_sweep("checkout");
        std::fs::write(dir.join(".git"), "gitdir: elsewhere\n").expect("a .git file");
        std::fs::write(dir.join("aged.txt"), "x").expect("scratch file");
        let later = std::time::SystemTime::now() + std::time::Duration::from_secs(3600 + 60);
        let out = sweep(&k, later);
        assert!(dir.join("aged.txt").is_file() && dir.join(".git").is_file(), "{}", out);
        assert!(out.starts_with("scratch sweep skipped: GATE_SDK_TMP_DIR is '") && out.contains(".git") && out.trim_end().lines().count() == 1, "{}", out);
    }

    // spec: gate-sdk/SPEC.md §Layout and configuration — a tracked file the keep list names is no bar: the
    // sweep runs and leaves it; one the list does not name stops the sweep, and its neighbours stay too
    #[test]
    fn a_tracked_file_stops_the_sweep_only_where_no_list_keeps_it() {
        let _knobs = crate::knobenv::lock();
        let (base, k) = scratch_for_sweep("tracked");
        let dir = base.join("scratch");
        std::fs::create_dir_all(dir.join("kept")).expect("scratch dir");
        std::fs::create_dir_all(dir.join("old")).expect("scratch dir");
        let k = Knobs { tmp_dir: dir.display().to_string(), keep: vec!["kept".to_string()], ..k };
        let git = |args: &[&str]| {
            let at = base.display().to_string();
            let c = crate::proc::run(&crate::programs::GIT, &[&["-C", at.as_str()][..], args].concat()).expect("git spawns");
            assert_eq!(c.code(), Some(0), "{:?}", args);
        };
        git(&["init", "-q"]);
        for f in ["kept/a.txt", "old/.gitkeep", "old/b.txt", "aged.txt"] {
            std::fs::write(dir.join(f), "x").expect("scratch file");
        }
        let later = std::time::SystemTime::now() + std::time::Duration::from_secs(3600 + 60);
        git(&["add", "-f", "scratch/kept/a.txt", "scratch/old/.gitkeep", "scratch/old/b.txt"]);
        let held = sweep(&k, later);
        assert!(held.contains("holds old/b.txt, a file git tracks") && held.contains("CONTEXT_KIT_SWEEP_PRESERVE"), "{}", held);
        assert!(dir.join("aged.txt").is_file() && dir.join("old/b.txt").is_file());
        git(&["rm", "-q", "--cached", "scratch/old/b.txt"]);
        let swept = sweep(&k, later);
        assert!(swept.starts_with("Tidied 2 stale"), "{}", swept);
        assert!(dir.join("kept/a.txt").is_file() && dir.join("old/.gitkeep").is_file());
        assert!(!dir.join("aged.txt").exists() && !dir.join("old/b.txt").exists());
    }

    fn knobs_for_test(mark: &str, footer_file: &str) -> Knobs {
        Knobs {
            state_file: String::new(),
            drift_arm: String::new(),
            stage_rules: String::new(),
            role_file: String::new(),
            horizon: Some(3600),
            keep: Vec::new(),
            env_profile: String::new(),
            mark: mark.to_string(),
            nudges: Vec::new(),
            footer_file: footer_file.to_string(),
            commands: Vec::new(),
            budget: Some(9000),
            compact: CompactKnobs::default(),
            carry: carry::Knobs { file: String::new(), keyed: Vec::new() },
            posture: Posture::Off,
            verdict: clear_verdict::Knobs::default(),
            tmp_dir: String::new(),
            queue_file: String::new(),
            door: "./gates".to_string(),
        }
    }

    // spec: context-kit/SPEC.md §The session-context hook — only the compaction value of the start
    // source is a compaction; any other value, known or not, and an absent payload are none
    #[test]
    fn only_the_compaction_source_marks_a_compacted_start() {
        let read = |s: &str| compacted(Some(&serde_json::from_str::<Value>(s).expect("json")));
        assert!(read(r#"{"source":"compact"}"#));
        for other in [r#"{"source":"startup"}"#, r#"{"source":"resume"}"#, r#"{"source":"later"}"#, r#"{"source":7}"#, "{}"] {
            assert!(!read(other), "{}", other);
        }
        assert!(!compacted(None));
    }

    // spec: context-kit/SPEC.md §The session-context hook — the compaction block opens the brief under
    // the opening rule, its pieces in order: the live-state line, the spellings, then each command;
    // every piece off prints nothing, and a brief with no compaction carries no block
    #[test]
    fn the_compaction_block_opens_the_brief_in_its_piece_order() {
        let c = || Compaction { spellings: Some("say ABC, never abc".into()), commands: vec!["primer".into(), String::new()] };
        let block = compaction_block(true, c());
        assert_eq!(block, format!("{}\nsay ABC, never abc\n\nprimer\n\n", LIVE_STATE_LINE));
        assert_eq!(compaction_block(false, Compaction { spellings: None, commands: Vec::new() }), "");
        assert_eq!(compaction_block(false, c()), "say ABC, never abc\n\nprimer\n\n");
        let k = Knobs { compact: CompactKnobs { live_state: true, ..CompactKnobs::default() }, ..knobs_for_test("", "") };
        let first_text = |brief: &str| brief.lines().skip(1).find(|l| !l.is_empty()).unwrap_or("").to_string();
        let brief = assemble(&k, Gathered { compaction: Some(c()), ..small() });
        assert_eq!(first_text(&brief), LIVE_STATE_LINE);
        assert!(!assemble(&k, small()).contains(LIVE_STATE_LINE));
        let tight = Knobs { budget: Some(10), ..k };
        let over = assemble(&tight, Gathered { compaction: Some(c()), ..small() });
        let mut text = over.lines().skip(1).filter(|l| !l.is_empty());
        assert!(text.next().unwrap_or("").starts_with("⚠ brief "), "{}", over);
        assert_eq!(text.next(), Some(LIVE_STATE_LINE));
    }

    fn state(facts: usize) -> clear_verdict::Brief {
        let time = "2026-01-31T14:05:09Z".to_string();
        let fact = |n| crate::session_state::Line::new("fact", &format!("STATE{}", n), &"v".repeat(60), "s", &time);
        clear_verdict::Brief { lines: (0..facts).map(fact).collect(), time }
    }

    // spec: context-kit/SPEC.md §The session-context hook — a full state takes its 4,000 bytes where the
    // budget has them, else what the folded brief leaves, and the brief keeps to its budget
    #[test]
    fn a_full_state_is_cut_to_the_room_the_budget_leaves() {
        let k = Knobs { posture: Posture::Clear, ..knobs_for_test("", "") };
        let at = |other: usize| assemble(&k, Gathered { footer: line(other), state: Some(state(200)), ..small() });
        let lines = |out: &str| out.lines().filter(|l| l.starts_with("fact\tSTATE")).map(|l| l.len() + 1).sum::<usize>();
        let (roomy, tight) = (at(1000), at(7000));
        assert!((3800..=4000).contains(&lines(&roomy)), "{}", lines(&roomy));
        assert!((1000..2000).contains(&lines(&tight)), "{}", lines(&tight));
        for out in [&roomy, &tight] {
            assert!(out.len() <= 9000 && !out.contains("⚠ brief") && out.contains("\nfact\tcut\t"), "{}", out);
        }
    }

    // spec: context-kit/SPEC.md §The session-context hook — with no room left the state block keeps its
    // floor, and a line that blocks a clear stands in it before any fact
    #[test]
    fn a_state_with_no_room_left_keeps_its_floor_and_its_blocking_lines() {
        let k = Knobs { posture: Posture::Clear, ..knobs_for_test("", "") };
        let mut held = state(200);
        let job = crate::session_state::Line::new("job", "command b1", "make all", "s", &held.time);
        held.lines.push(job);
        let out = assemble(&k, Gathered { footer: line(9500), state: Some(held), ..small() });
        let from = out.find(STATE_HEADING).expect("the state prints");
        let block = &out[from..from + out[from..].find("\n\n").expect("the block ends") + 2];
        assert!((800..=1000).contains(&block.len()), "{} bytes: {}", block.len(), block);
        assert!(block.contains("\njob\tcommand b1\t") && block.contains("\nfact\tcut\t") && out.contains("⚠ brief"), "{}", out);
    }

    fn small() -> Gathered {
        Gathered {
            stage: String::new(),
            index: "index\n".into(),
            collapsed_index: None,
            dirty: None,
            drift: None,
            commands: Vec::new(),
            nudge: None,
            backstop: String::new(),
            sweep: None,
            footer: String::new(),
            rules: None,
            profile: None,
            notice: None,
            compaction: None,
            carried: String::new(),
            state: None,
        }
    }

    // spec: context-kit/SPEC.md §The session-context hook — the carried rules print after the brief
    // commands and never fold, so a brief over budget heads with its overrun and still carries them
    #[test]
    fn the_carried_rules_follow_the_brief_commands_and_never_fold() {
        let g = || Gathered { commands: vec!["CMD".into()], carried: "RULE\n\n".into(), ..small() };
        let out = assemble(&knobs_for_test("", ""), g());
        assert!(out.find("CMD").expect("command") < out.find("RULE").expect("rule"), "{}", out);
        let tight = Knobs { budget: Some(10), ..knobs_for_test("", "") };
        let over = assemble(&tight, g());
        assert!(over.contains("⚠ brief ") && over.contains("RULE\n"), "{}", over);
    }

    // spec: context-kit/SPEC.md §The session-context hook — the session state follows the brief commands
    // under either posture, never folds, and only the clear posture suggests a clear
    #[test]
    fn the_session_state_prints_under_a_posture_and_only_clear_suggests_one() {
        let at = |posture: Posture, budget: usize| {
            let k = Knobs { posture, budget: Some(budget), ..knobs_for_test("", "") };
            let g = Gathered { commands: vec!["CMD".into()], carried: "RULE\n\n".into(), state: Some(state(1)), ..small() };
            assemble(&k, g)
        };
        for (posture, suggests) in [(Posture::Compact, false), (Posture::Clear, true)] {
            for budget in [9000, 10] {
                let out = at(posture, budget);
                let found = |s: &str| out.find(s).expect("printed");
                assert!(found("CMD") < found(STATE_HEADING) && found("\nfact\tSTATE0\t") < found("RULE"), "{}", out);
                assert_eq!(out.contains("run ./gates --clear-verdict, and on \"clear yes\""), suggests, "{}", out);
            }
        }
        assert!(!assemble(&knobs_for_test("", ""), small()).contains(STATE_HEADING));
    }

    // spec: context-kit/SPEC.md §The session-context hook — a drift knob naming no arm, a path among
    // them, prints one line in the drift line's place; an empty knob and a real arm print none
    #[test]
    fn a_drift_knob_naming_no_arm_prints_one_line_and_an_empty_one_none() {
        let at = |arm: &str| assemble(&Knobs { drift_arm: arm.into(), ..knobs_for_test("", "") }, small());
        for bad in ["drift-reprot", "scripts/drift.sh", "--emit-drift-report"] {
            let out = at(bad);
            let said: Vec<&str> = out.lines().filter(|l| l.contains("CONTEXT_KIT_DRIFT_REPORT")).collect();
            assert_eq!(said, vec![format!("(no drift line: CONTEXT_KIT_DRIFT_REPORT names '{}', and ./gates --emit has no such arm)", bad)]);
        }
        for quiet in ["", "drift-report"] {
            assert!(!at(quiet).contains("CONTEXT_KIT_DRIFT_REPORT"), "{}", quiet);
        }
    }

    // spec: context-kit/SPEC.md §The session-context hook — the built-in footer drops its
    // public-surface line with the mark, and a footer file replaces all of it
    #[test]
    fn the_footer_follows_the_mark_and_yields_to_a_file() {
        let k = knobs_for_test;
        let built_in = footer(&k("lib", ""));
        assert!(built_in.contains("./gates --emit pub-index <component>/lib/"));
        assert_eq!(built_in.lines().count(), 5);
        let no_mark = footer(&k("", ""));
        assert!(!no_mark.contains("pub-index") && no_mark.contains("md-section"));
        assert_eq!(footer(&k("src", "/no/such/footer/file")), "");
    }

    fn sized(name: &'static str, bytes: usize) -> Block {
        Block::plain(name, format!("{}\n", "x".repeat(bytes - 1)))
    }

    fn folding(name: &'static str, bytes: usize, rank: u8, folded: &'static str) -> Block {
        Block::foldable(name, format!("{}\n", "y".repeat(bytes - 1)), rank, Box::new(move || folded.to_string()))
    }

    // spec: context-kit/SPEC.md §The session-context hook — the fold runs pub-index, then profile,
    // then board, and stops at the first rank that fits
    #[test]
    fn an_over_budget_brief_folds_in_rank_order_and_stops_once_it_fits() {
        let blocks = || {
            vec![
                folding("the queue index", 3000, 3, "BOARD\n"),
                folding("the dirty-surface pub-index", 4000, 1, "SURFACE\n"),
                sized("the footer", 500),
                folding("the env profile", 3000, 2, "PROFILE\n"),
            ]
        };
        let one = fit(blocks(), Some(7000));
        assert!(one.contains("SURFACE\n") && !one.contains("PROFILE") && !one.contains("BOARD"));
        let two = fit(blocks(), Some(4000));
        assert!(two.contains("SURFACE\n") && two.contains("PROFILE\n") && !two.contains("BOARD"));
        let three = fit(blocks(), Some(1300));
        assert!(three.contains("SURFACE\n") && three.contains("PROFILE\n") && three.contains("BOARD\n"));
        assert!(!one.contains('⚠') && !two.contains('⚠') && !three.contains('⚠'));
        assert!(one.len() <= 7000 && two.len() <= 4000 && three.len() <= 1300);
    }

    // spec: context-kit/SPEC.md §The session-context hook — a brief over budget after every fold
    // names its overrun and its largest unfolded block on the line under the opening rule; off folds nothing
    #[test]
    fn a_brief_still_over_budget_heads_with_its_overrun_and_off_folds_nothing() {
        let blocks = || vec![sized("the craft rules", 2000), folding("the env profile", 3000, 2, "P\n"), sized("the footer", 400)];
        let over = fit(blocks(), Some(1000));
        let second = over.lines().nth(1).unwrap_or("");
        assert!(second.starts_with("⚠ brief "), "{}", second);
        assert!(second.contains("over its 1000 budget") && second.ends_with("trim the craft rules"), "{}", second);
        assert!(over.contains("P\n"));
        let off = fit(blocks(), None);
        assert!(!off.contains('⚠') && !off.contains("P\n") && off.contains(&"y".repeat(2999)));
    }

    fn line(bytes: usize) -> String {
        format!("{}\n", "x".repeat(bytes - 1))
    }

    // spec: context-kit/SPEC.md §Layout and configuration — the output past which the harness shows a preview

    // spec: context-kit/SPEC.md §Testing — the budget held at build time over the kit's frames and
    // assembly: every gathered input at its largest realistic size fits the default budget with no head
    // line, and a full session state over all of it still ends under the harness's own cap
    #[test]
    fn the_worst_case_brief_fits_the_default_budget() {
        let _env = crate::knobenv::lock();
        let budget = match crate::knobs::default_of("CONTEXT_KIT_BRIEF_BUDGET") {
            Ok((_, _, crate::knobs::Value::Scalar(s))) => budget_bytes("B", &s).expect("default budget"),
            other => panic!("CONTEXT_KIT_BRIEF_BUDGET default unreadable: {:?}", other.map(|(_, w, _)| w)),
        };
        let k = Knobs {
            drift_arm: "drift-report".into(),
            env_profile: "ENV.local.md".into(),
            compact: CompactKnobs { live_state: true, ..CompactKnobs::default() },
            budget,
            posture: Posture::Clear,
            ..knobs_for_test("src", "")
        };
        let changed: Vec<String> = ["alpha", "beta", "gamma", "native"].map(String::from).to_vec();
        let surface = format!("Uncommitted changes touch: {}\n{}\n", changed.join(" "), "pub fn item(x: u8) -> u8\n".repeat(4000));
        let board = "- **slug** — a deferred entry's one index line, its board tags beside it\n".repeat(150);
        let collapsed = format!("{}Deferred: 150 entries\n\n", "  • a-slug — an active entry's index line, cut at the width the queue-index arm prints\n".repeat(15));
        let gathered = |state| Gathered {
            stage: "close".into(),
            index: format!("{}{}\n", collapsed, board),
            collapsed_index: Some(collapsed.clone()),
            dirty: Some((changed.clone(), surface.clone())),
            drift: Some(line(240)),
            commands: vec![line(600), line(300)],
            nudge: Some(line(700)),
            backstop: line(220),
            sweep: Some(line(120)),
            footer: footer(&k),
            rules: Some(Ok(line(3000))),
            profile: Some("- a hand-authored gotcha line about this box's tools\n".repeat(400)),
            notice: Some(line(200)),
            compaction: Some(Compaction { spellings: Some(line(300)), commands: vec![line(300)] }),
            // spec: context-kit/SPEC.md §The carried rules — check-context-load bounds the carried
            // rules against this budget, so the kit's frames hold without them
            carried: String::new(),
            state,
        };
        let cap = budget.expect("the default budget is a byte count");
        let out = assemble(&k, gathered(None));
        assert!(out.len() <= cap, "worst-case brief is {} bytes over a {} budget", out.len(), cap);
        assert!(!out.contains("⚠ brief"));
        assert!(out.contains("./gates --emit pub-index native/src/") && out.contains("ENV.local.md, 21200 bytes"));
        assert!(out.contains("Deferred board folded") && out.contains("Craft rules for the close stage"));
        let full = assemble(&k, gathered(Some(state(200))));
        assert!(full.len() < binding::HOOK_OUTPUT_LIMIT, "with a full session state the brief is {} bytes", full.len());
        assert!(full.contains("⚠ brief") && full.contains("\nfact\tSTATE0\t") && full.contains("\nfact\tcut\t"));
    }

    #[test]
    fn the_budget_reads_a_positive_integer_or_off() {
        assert_eq!(budget_bytes("B", "off"), Ok(None));
        assert_eq!(budget_bytes("B", "9000"), Ok(Some(9000)));
        assert!(budget_bytes("B", "0").is_err() && budget_bytes("B", "many").is_err());
    }
}
