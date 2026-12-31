// spec: delegation-kit/SPEC.md §The turn-end liveness hook — the SubagentStop member: it logs one
// open key=value record per firing and speaks through its exit status — 2 with a stderr reason on a
// refusing reading or a running shell task of its own, else 0 — plus a knob-fault decline's envelope.
use crate::emit::kpi;
use crate::evidence::{lock_read, LockRead, WAIT_DONE, WAIT_LIMIT, WAIT_PID};
use crate::guard::confinement::{self, Declaration};
use crate::guard::host;
use crate::hook;
use crate::hook::binding::{
    child_id, CHILD_TRANSCRIPT, CHILD_TYPE, EVENT_NAME, LIVE_TASKS, LOOP_GUARD, RECORD_TIME, SESSION_ID, TASK_ID,
    TASK_KIND, TASK_KIND_CHILD, TASK_KIND_SHELL, TASK_RUNNING, TASK_STATUS,
};
use crate::release_body::instant_epoch;
use crate::walk::WorkTree;
use crate::{proc, programs};
use crate::{exit, walk};
use serde_json::Value;
use std::time::{Duration, SystemTime};

// spec: delegation-kit/SPEC.md §The turn-end liveness hook — the bounded call keeps a hung READER
// from being read as a live PRODUCER; the shell form spent `timeout 10` where `timeout(1)` was
// installed, and the compiled form waits unconditionally, removing one optional program.
const READER_BOUND_SECS: u64 = 10;

// spec: delegation-kit/SPEC.md §The turn-end liveness hook — the record's field set is OPEN: a
// reader parses by key and never by position or arity, and the writer's set is this one table, so
// per-session attribution can be added later without moving any existing reader.
// spec: delegation-kit/SPEC.md §The turn-end liveness hook — `runs` sits between `records` and
// `decision`: beside the count whose set it names, and before `keys`, which stays last as the one
// free-ish value a space-delimited parse must never step over.
// spec: delegation-kit/SPEC.md §The turn-end liveness hook — `spawn` sits immediately after
// `verdict`, the one verdict it explains, and is `-` on every other.
// spec: delegation-kit/SPEC.md §The turn-end liveness hook — `wait` sits before `decision`, the
// field it explains: one log spans a change of the wait set
// spec: delegation-kit/SPEC.md §The turn-end liveness hook — `stall_age` and `stalled` follow `runs`,
// the bound immediately before the set it explains
// spec: delegation-kit/SPEC.md §The turn-end liveness hook — `window` sits immediately before `wait`,
// the bound the firing was taken under
// spec: delegation-kit/SPEC.md §The turn-end liveness hook — `freed` follows `runs`, whose membership
// it divides
const FIELDS: &[&str] = &[
    "event",
    "session",
    "live",
    "verdict",
    "spawn",
    "records",
    "runs",
    "freed",
    "stall_age",
    "stalled",
    "window",
    "wait",
    "decision",
    "keys",
];

// spec: delegation-kit/SPEC.md §The turn-end liveness hook — one firing's whole observable: the
// exit status the harness reads, and the refusal reason, which IS the blocking message. Returned
// rather than printed so the member's cases can assert both without a process.
pub struct Firing {
    pub code: i32,
    pub stderr: String,
}

// spec: delegation-kit/SPEC.md §The turn-end liveness hook — the wait set, `DELEGATION_KIT_STOP_WAIT`'s
// two members; the table validator admits no third
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Wait {
    Refuse,
    ResumeWait,
}

impl Wait {
    fn token(self) -> &'static str {
        match self {
            Wait::Refuse => "refuse",
            Wait::ResumeWait => "resume-wait",
        }
    }
}

const NAME: &str = "subagent-stop-liveness";

// spec: delegation-kit/SPEC.md §The turn-end liveness hook — the six knob reads, any fault among
// them the firing's decline reason; the window is read under `resume-wait` alone and is `0` elsewhere
pub(crate) struct Inputs {
    log: String,
    liveness_cmd: Vec<String>,
    run_dir: String,
    wait: Wait,
    stall_age: u64,
    window: u64,
}

fn seconds(knob: &str) -> Result<u64, String> {
    let v = walk::knob_scalar(knob)?;
    v.parse::<u64>().map_err(|_| format!("{} must be a non-negative integer (got '{}')", knob, v))
}

pub(crate) fn inputs() -> Result<Inputs, String> {
    let log = walk::knob_scalar("DELEGATION_KIT_STOP_LOG")?;
    let liveness_cmd = walk::knob_array("DELEGATION_KIT_LIVENESS_CMD")?;
    let run_dir = walk::knob_scalar("GATE_SDK_TMP_DIR")?;
    let wait = match walk::knob_scalar("DELEGATION_KIT_STOP_WAIT")?.as_str() {
        "resume-wait" => Wait::ResumeWait,
        _ => Wait::Refuse,
    };
    let stall_age = seconds("DELEGATION_KIT_STOP_STALL_AGE")?;
    let window = match wait {
        Wait::ResumeWait => seconds("DELEGATION_KIT_STOP_WAIT_WINDOW")?,
        Wait::Refuse => 0,
    };
    tree_free_inputs(&run_dir, &log, &liveness_cmd)?;
    Ok(Inputs { log, liveness_cmd, run_dir, wait, stall_age, window })
}

pub fn run(payload: Option<&Value>) -> i32 {
    if let Some(code) = hook::decline_on_fault(NAME, payload) {
        return code;
    }
    let Inputs { log, liveness_cmd, run_dir, wait, stall_age, window } = match inputs() {
        Ok(i) => i,
        Err(e) => return hook::decline(NAME, &e, payload),
    };
    // spec: delegation-kit/SPEC.md §The turn-end liveness hook — the record set is the main
    // checkout's: from a linked worktree a relative scratch dir resolves there, where an isolated
    // session's launch records are written and the shell guard reads them
    let run_dir = walk::capture_path(&run_dir);
    let reader = reader_argv(&liveness_cmd, &run_dir);
    let site = Site {
        cwd: &walk::cwd().unwrap_or_default(),
        default_reader: liveness_cmd.is_empty(),
        tree_at: |dir| walk::work_tree_at(dir, &[]),
    };
    let firing = fire(payload, &log, reader.as_deref(), &run_dir, wait, stall_age, window, &site);
    if !firing.stderr.is_empty() {
        eprint!("{}", firing.stderr);
    }
    firing.code
}

// spec: delegation-kit/SPEC.md §The turn-end liveness hook — what the release reads of the firing
// itself: the hook's working directory, whether the default reader is the one that answers, and the
// read that places a path in a work tree
pub struct Site<'a> {
    pub cwd: &'a str,
    pub default_reader: bool,
    pub tree_at: fn(&str) -> Option<WorkTree>,
}

// spec: delegation-kit/SPEC.md §The turn-end liveness hook — the firing itself, the reader argv
// already resolved and `None` where nothing resolved. Nothing here writes stdout: a firing emits no
// hook JSON on any path, and a byte there would be a decision it never makes.
#[allow(clippy::too_many_arguments)]
pub fn fire(
    payload: Option<&Value>,
    log: &str,
    reader: Option<&[String]>,
    run_dir: &str,
    wait: Wait,
    stall_age: u64,
    window: u64,
    site: &Site,
) -> Firing {
    let event = sanitize(&hook::field(payload, &[EVENT_NAME]));
    let session = sanitize(&hook::field(payload, &[SESSION_ID]));
    let keys = sanitize(&top_level_keys(payload));
    // spec: delegation-kit/SPEC.md §The turn-end liveness hook — the contracted loop guard, read
    // only to bound the one arm whose condition never resolves
    let continuing = payload
        .and_then(|d| d.get(LOOP_GUARD))
        .and_then(Value::as_bool)
        .unwrap_or(false);

    let reading = reader.map(read_liveness);

    // spec: delegation-kit/SPEC.md §The turn-end liveness hook — the record set is read AFTER the
    // reader ran, so a record created during the reading is counted rather than missed and an
    // in-flight record errs toward refusing
    let run_keys = read_run_keys(run_dir);
    let records = run_keys.len();
    let runs = sanitize(&run_keys.join(","));

    let verdict = match &reading {
        None => "unavailable",
        Some(Reading::Unstarted(_)) => "unstarted",
        Some(Reading::Unanswered) => "error",
        Some(Reading::Exit(0)) => "green",
        Some(Reading::Exit(1)) => "red",
        // spec: delegation-kit/SPEC.md §The turn-end liveness hook — reader exit 2 or 3 splits by
        // record count, naming the DIAGNOSIS without deciding the refusal: over a non-empty set it
        // is `corrupt`, over an empty one `unresolved`, and both refuse
        Some(Reading::Exit(c)) if reader_could_not_read(*c) && records > 0 => "corrupt",
        Some(Reading::Exit(c)) if reader_could_not_read(*c) => "unresolved",
        Some(Reading::Exit(_)) => "error",
    };
    let spawn = match &reading {
        Some(Reading::Unstarted(e)) => sanitize(e),
        _ => "-".to_string(),
    };
    let live = if verdict == "red" { "yes" } else { "no" };
    let stalled = if verdict == "red" { stalled_records(run_dir, &run_keys, stall_age) } else { Vec::new() };
    // spec: delegation-kit/SPEC.md §The turn-end liveness hook — the release: a `red` allows only
    // where the listing holds a record and every one is free
    let own = if verdict == "red" && site.default_reader { own_trees(site, payload) } else { None };
    let freed = own.as_ref().map(|own| freed_records(run_dir, &run_keys, own, site.tree_at, payload)).unwrap_or_default();
    let released = !run_keys.is_empty() && freed.len() == run_keys.len();

    let mut decision = if matches!(verdict, "red" | "corrupt" | "unresolved") && !released {
        "refuse"
    } else {
        "allow"
    };
    // spec: delegation-kit/SPEC.md §The turn-end liveness hook — `unresolved` refuses ONCE: its
    // condition is a reader that cannot run, which no turn content changes, so a second refusal is
    // a loop that spends the session's whole budget; `red` and `corrupt` stay unconditional
    if verdict == "unresolved" && continuing {
        decision = "allow";
    }
    let reader_refused = decision == "refuse";
    let mut marked = Vec::new();
    match wait {
        // spec: delegation-kit/SPEC.md §The turn-end liveness hook — under `refuse` the harness's task
        // view refuses beside the reading, unconditionally like `red`, and leaves `verdict` what the
        // reader said
        Wait::Refuse => {
            if own_shell_task_running(payload, true) {
                decision = "refuse";
            }
        }
        // spec: delegation-kit/SPEC.md §The turn-end liveness hook — under `resume-wait` the task view
        // refuses nothing: an own running task is the completion path that turns `red` into an allow,
        // unless a record declares a handback. Both reads happen only on `red`, marker first.
        Wait::ResumeWait => {
            if verdict == "red" {
                marked = marked_records(run_dir, &run_keys);
                if marked.is_empty() && own_shell_task_running(payload, false) {
                    decision = "allow";
                }
            }
        }
    }
    // spec: delegation-kit/SPEC.md §The turn-end liveness hook — the short-wait window refuses an
    // allowing firing once over a running `shell` task the session launched; ownership errs toward
    // no refusal, and the loop guard's firing allows
    let mut waiting = Vec::new();
    if window > 0 && decision == "allow" && !continuing {
        waiting = own_running_ids(payload);
        if !waiting.is_empty() {
            decision = "refuse";
        }
    }
    // spec: delegation-kit/SPEC.md §The turn-end liveness hook — a harness helper's firing allows on
    // every arm and keeps its verdict, so `red`, `corrupt` or `unresolved` beside `allow` marks it
    if harness_helper(payload) {
        decision = "allow";
    }

    let values = [
        event.as_str(),
        session.as_str(),
        live,
        verdict,
        spawn.as_str(),
        &records.to_string(),
        runs.as_str(),
        &sanitize(&freed.join(",")),
        &stall_age.to_string(),
        &sanitize(&stalled.join(",")),
        &window.to_string(),
        wait.token(),
        decision,
        keys.as_str(),
    ];
    append_record(log, &hook::utc_stamp(kpi::now_epoch()), &values);

    if decision != "refuse" {
        return Firing { code: 0, stderr: String::new() };
    }
    if !waiting.is_empty() {
        let set = (verdict == "red" && !released).then_some((run_dir, runs.as_str()));
        return Firing { code: exit::HOOK_BLOCK, stderr: window_refusal(&waiting, window, set) };
    }
    if !reader_refused {
        return Firing { code: exit::HOOK_BLOCK, stderr: TASK_REFUSAL.to_string() };
    }
    let marked = (wait == Wait::ResumeWait && verdict == "red").then_some(marked.as_slice());
    let mut stderr = refusal(verdict, reader, run_dir, &runs, marked);
    if own.is_some() {
        let held: Vec<&str> = run_keys.iter().filter(|k| !freed.contains(k)).map(String::as_str).collect();
        stderr.push_str(&held_clause(&held));
    }
    if !stalled.is_empty() {
        stderr.push_str(&stall_clause(&stalled, stall_age));
    }
    Firing { code: exit::HOOK_BLOCK, stderr }
}

// spec: delegation-kit/SPEC.md §The turn-end liveness hook — the prompt line naming the worktree a
// dispatched session will work in, read here alone
const WORKTREE_KEY: &str = "turn-end-worktree:";

// spec: delegation-kit/SPEC.md §The turn-end liveness hook — a session's own trees beside the clone's
// common dir: the linked worktrees that still stand, so a declared one git does not answer for leaves
// the list empty and the session still has an own tree
struct OwnTrees {
    common: String,
    standing: Vec<WorkTree>,
}

fn linked(t: &WorkTree) -> bool {
    host::distinct(&t.git_dir, &t.common)
}

// spec: delegation-kit/SPEC.md §The turn-end liveness hook — the linked worktree of the working
// directory and the declared one; `None` where the session has neither, a declared path in the main
// checkout or in another clone counting as no line
fn own_trees(site: &Site, payload: Option<&Value>) -> Option<OwnTrees> {
    let here = (site.tree_at)(site.cwd)?;
    let mut own = OwnTrees { common: here.common.clone(), standing: Vec::new() };
    let mut has_own = linked(&here);
    if has_own {
        own.standing.push(here);
    }
    if let Some(Declaration::Declared(path)) = payload.map(|p| confinement::read_key(WORKTREE_KEY, p)) {
        match (site.tree_at)(&path) {
            None => has_own = true,
            Some(t) if linked(&t) && host::same_file(&t.common, &own.common) => {
                has_own = true;
                own.standing.push(t);
            }
            Some(_) => {}
        }
    }
    has_own.then_some(own)
}

// spec: delegation-kit/SPEC.md §The turn-end liveness hook — two seconds, the coarsest file time a
// supported filesystem keeps
const FILE_TIME_GRAIN: Duration = Duration::from_secs(2);

// spec: delegation-kit/SPEC.md §The turn-end liveness hook — the free records: each names another
// linked worktree of this clone, or the main checkout with its last write more than the file-time
// grain before the child's start, the time read after the tree line
fn freed_records(
    run_dir: &str,
    run_keys: &[String],
    own: &OwnTrees,
    tree_at: fn(&str) -> Option<WorkTree>,
    payload: Option<&Value>,
) -> Vec<String> {
    let start = std::cell::OnceCell::new();
    let predates = |rec: &std::path::Path| {
        let start = *start.get_or_init(|| child_transcript(payload).and_then(|t| child_start(&t)));
        let written = std::fs::metadata(rec).and_then(|m| m.modified()).ok();
        written.and_then(|w| w.checked_add(FILE_TIME_GRAIN)).zip(start).is_some_and(|(w, s)| w < s)
    };
    let free = |key: &&String| {
        let rec = std::path::Path::new(run_dir).join(format!("{}.run", key));
        let LockRead::Held { tree, .. } = lock_read(&rec) else { return false };
        let Some(t) = tree.work().and_then(tree_at).filter(|t| host::same_file(&t.common, &own.common)) else {
            return false;
        };
        if linked(&t) {
            own.standing.iter().all(|o| host::apart(o, &t))
        } else {
            host::same_file(&t.git_dir, &t.common) && predates(&rec)
        }
    };
    run_keys.iter().filter(free).cloned().collect()
}

// spec: delegation-kit/SPEC.md §The turn-end liveness hook — the child's start: the transcript's first
// timestamp; a line that does not parse ahead of it, or one that is no UTC instant, is none
fn child_start(transcript: &[u8]) -> Option<SystemTime> {
    for line in transcript.split(|b| *b == b'\n').filter(|l| !l.iter().all(u8::is_ascii_whitespace)) {
        let record: Value = serde_json::from_slice(line).ok()?;
        if let Some(at) = record.get(RECORD_TIME) {
            return instant(at.as_str()?);
        }
    }
    None
}

fn instant(at: &str) -> Option<SystemTime> {
    let (whole, part) = match at.split_once('.') {
        Some((whole, part)) => (format!("{}Z", whole), part.strip_suffix('Z')?),
        None => (at.to_string(), "0"),
    };
    if part.is_empty() || part.len() > 9 || !part.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    let secs = u64::try_from(instant_epoch(&whole)?).ok()?;
    let nanos = format!("{:0<9}", part).parse::<u32>().ok()?;
    SystemTime::UNIX_EPOCH.checked_add(Duration::new(secs, nanos))
}

fn held_clause(held: &[&str]) -> String {
    if held.is_empty() {
        return String::new();
    }
    format!(
        "A record is let go if it names another linked worktree of this clone, or names the main checkout and was written before this agent started. The records that held this turn end are {}.\n",
        held.join(",")
    )
}

// spec: delegation-kit/SPEC.md §The turn-end liveness hook — a record past the stall bound is named,
// never decided on: its age is the time since its last write, and one whose time cannot be read or
// lies in the future is not named
fn stalled_records(run_dir: &str, run_keys: &[String], stall_age: u64) -> Vec<String> {
    if stall_age == 0 {
        return Vec::new();
    }
    let bound = Duration::from_secs(stall_age);
    let now = SystemTime::now();
    run_keys
        .iter()
        .filter(|key| {
            std::fs::metadata(std::path::Path::new(run_dir).join(format!("{}.run", key)))
                .and_then(|m| m.modified())
                .ok()
                .and_then(|t| now.duration_since(t).ok())
                .is_some_and(|age| age > bound)
        })
        .cloned()
        .collect()
}

fn stall_clause(stalled: &[String], stall_age: u64) -> String {
    format!(
        "The records past the stall bound of {}s are {}: their producer may be hung. Inspect it, stop it if it is hung, then delete its record once it has exited. Waiting stays the way forward for a producer that is only slow.\n",
        stall_age,
        stalled.join(",")
    )
}

fn reader_could_not_read(code: i32) -> bool {
    code == exit::REFUSED || code == exit::INPUT
}

const TASK_REFUSAL: &str = "turn-end refused: the harness shows a background shell task of this session still running (a call moved to the background, or a backgrounded launch); await its completion notification before ending the turn. Where the task is this session's own wait and nothing will make its condition true, stop it instead.\n";

// spec: delegation-kit/SPEC.md §The turn-end liveness hook — only the session's own launches
// count; where ownership cannot be shown, `unknown_is_own` decides: `refuse` stays unscoped,
// `resume-wait` withholds the allow.
fn own_shell_task_running(payload: Option<&Value>, unknown_is_own: bool) -> bool {
    if !own_running_ids(payload).is_empty() {
        return true;
    }
    let running = running_shell_tasks(payload);
    let unshown = !running.is_empty()
        && (child_transcript(payload).is_none()
            || running.iter().any(|t| t.get(TASK_ID).and_then(Value::as_str).map_or(true, str::is_empty)));
    unknown_is_own && unshown
}

// spec: delegation-kit/SPEC.md §The turn-end liveness hook — the window's own task ids: ownership
// shown, never assumed, so an absent transcript or id names none
fn own_running_ids(payload: Option<&Value>) -> Vec<String> {
    let running = running_shell_tasks(payload);
    if running.is_empty() {
        return Vec::new();
    }
    let Some(transcript) = child_transcript(payload) else {
        return Vec::new();
    };
    running
        .iter()
        .filter_map(|t| t.get(TASK_ID).and_then(Value::as_str))
        .filter(|id| !id.is_empty() && has_whole_token(&transcript, id.as_bytes()))
        .map(String::from)
        .collect()
}

// spec: delegation-kit/SPEC.md §The turn-end liveness hook — only an object element of an array
// `background_tasks` with `type` `shell` and `status` `running` counts; anything else in the view
// contributes nothing, so a malformed view degrades to the record-set decision
fn running_shell_tasks(payload: Option<&Value>) -> Vec<&Value> {
    payload
        .and_then(|d| d.get(LIVE_TASKS))
        .and_then(Value::as_array)
        .map(|tasks| {
            tasks
                .iter()
                .filter(|t| {
                    t.get(TASK_KIND).and_then(Value::as_str) == Some(TASK_KIND_SHELL)
                        && t.get(TASK_STATUS).and_then(Value::as_str) == Some(TASK_RUNNING)
                })
                .collect()
        })
        .unwrap_or_default()
}

fn child_transcript(payload: Option<&Value>) -> Option<Vec<u8>> {
    payload
        .and_then(|d| d.get(CHILD_TRANSCRIPT))
        .and_then(Value::as_str)
        .and_then(|p| std::fs::read(p).ok())
}

// spec: delegation-kit/SPEC.md §The turn-end liveness hook — the window arm's message: the own task
// ids, the window, the in-turn call in its two forms with its timeout set to the window, the
// notification for a task with neither, and the observer exit; a `red` reading adds its record set
fn window_refusal(ids: &[String], window: u64, set: Option<(&str, &str)>) -> String {
    let mut text = format!(
        "turn-end refused once: the background shell tasks this session launched that are still running are {}, and the short-wait window is {}s, so wait for them in this turn rather than end the turn on them.\n\
         Make one foreground shell call with its timeout set to {} seconds: `{WAIT_PID}` on the pid the task's own launch record names, or `{WAIT_DONE}` on the task's own artifact, with the loop's limit a little under that timeout. A task with neither waits on its completion notification.\n\
         {WAIT_LIMIT}\n\
         Where the task is this session's own wait and nothing will make its condition true, stop it instead.\n\
         The next turn end allows, so a wait that outlasts the window ends the turn on the completion path.\n",
        ids.join(","),
        window,
        window
    );
    if let Some((run_dir, runs)) = set {
        text.push_str(&format!("A launch record under {} also names a live producer. The record set read was runs={}.\n", run_dir, runs));
    }
    text
}

// spec: delegation-kit/SPEC.md §The turn-end liveness hook — the marker read: each record parsed by
// the grammar's one parser, and a `handoff=` path absolute on this host that is a non-empty regular
// file, links followed, marks it. Liveness stays the reader's; this decides none.
fn marked_records(run_dir: &str, run_keys: &[String]) -> Vec<String> {
    run_keys
        .iter()
        .filter(|key| {
            let rec = std::path::Path::new(run_dir).join(format!("{}.run", key));
            match lock_read(&rec) {
                LockRead::Held { handoff: Some(h), .. } => marks(&h, cfg!(windows)),
                _ => false,
            }
        })
        .cloned()
        .collect()
}

// spec: delegation-kit/SPEC.md §The turn-end liveness hook — a path this host cannot place is no
// marker; the host a parameter so a test injecting the other one answers for both
fn marks(handoff: &str, windows: bool) -> bool {
    crate::walk::absolute_on(handoff, windows) && std::fs::metadata(handoff).is_ok_and(|m| m.is_file() && m.len() > 0)
}

// spec: delegation-kit/SPEC.md §The turn-end liveness hook — the helper test: all three marks, each
// read positively, so an absent key fails its mark
fn harness_helper(payload: Option<&Value>) -> bool {
    let Some(d) = payload else {
        return false;
    };
    let untyped = d.get(CHILD_TYPE).and_then(Value::as_str) == Some("");
    let transcript_absent = d
        .get(CHILD_TRANSCRIPT)
        .and_then(Value::as_str)
        .filter(|p| !p.is_empty())
        .is_some_and(|p| {
            matches!(std::fs::metadata(p), Err(e) if e.kind() == std::io::ErrorKind::NotFound)
        });
    let unlisted = match (
        child_id(d),
        d.get(LIVE_TASKS).and_then(Value::as_array),
    ) {
        (Some(id), Some(tasks)) => !tasks.iter().any(|t| {
            t.get(TASK_KIND).and_then(Value::as_str) == Some(TASK_KIND_CHILD)
                && t.get(TASK_ID).and_then(Value::as_str) == Some(id)
        }),
        _ => false,
    };
    untyped && transcript_absent && unlisted
}

// spec: delegation-kit/SPEC.md §The turn-end liveness hook — a whole token is bounded on both
// sides by a byte outside `[A-Za-z0-9_-]` or by the file's start or end
fn has_whole_token(text: &[u8], token: &[u8]) -> bool {
    let inner = |b: u8| b.is_ascii_alphanumeric() || b == b'_' || b == b'-';
    text.windows(token.len()).enumerate().any(|(i, w)| {
        w == token
            && (i == 0 || !inner(text[i - 1]))
            && text.get(i + token.len()).map_or(true, |&b| !inner(b))
    })
}

// spec: delegation-kit/SPEC.md §The turn-end liveness hook — the record's line form: the stamp,
// then one `key=value` per FIELDS entry, two spaces between. Composed from the table rather than
// spelled per field, so adding an attribution key is a one-table edit.
fn append_record(log: &str, stamp: &str, values: &[&str]) {
    let mut line = stamp.to_string();
    for (k, v) in FIELDS.iter().zip(values) {
        line.push_str("  ");
        line.push_str(k);
        line.push('=');
        line.push_str(v);
    }
    line.push('\n');
    let log = &walk::capture_path(log);
    if let Some(dir) = std::path::Path::new(log).parent() {
        if !dir.as_os_str().is_empty() {
            let _ = std::fs::create_dir_all(dir);
        }
    }
    // spec: delegation-kit/SPEC.md §The turn-end liveness hook — the log write is best-effort: an
    // unwritable log is not a reason to refuse a turn, which is the shell form's `2>/dev/null`
    use std::io::Write;
    if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(log) {
        let _ = f.write_all(line.as_bytes());
    }
}

// spec: delegation-kit/SPEC.md §The turn-end liveness hook — every value is one whitespace-free
// token, so a payload string can never split the space-delimited line
pub(super) fn sanitize(v: &str) -> String {
    let out: String = v
        .chars()
        .map(|c| if c.is_whitespace() { '_' } else { c })
        .collect();
    if out.is_empty() {
        "-".to_string()
    } else {
        out
    }
}

// spec: delegation-kit/SPEC.md §The turn-end liveness hook — the payload's top-level key set,
// comma-joined; sorted where the shell form's `keys_unsorted` was document order, because
// `preserve_order` would add a dependency and the record is parsed by key, never by order.
fn top_level_keys(payload: Option<&Value>) -> String {
    payload
        .and_then(Value::as_object)
        .map(|m| m.keys().cloned().collect::<Vec<_>>().join(","))
        .unwrap_or_default()
}

// spec: delegation-kit/SPEC.md §The turn-end liveness hook — with no repository the scratch dir and
// the log are absolute, and an override head with a separator is rooted, or the firing declines
fn tree_free_inputs(run_dir: &str, log: &str, cmd: &[String]) -> Result<(), String> {
    hook::tree_free_path("GATE_SDK_TMP_DIR", run_dir)?;
    hook::tree_free_path("DELEGATION_KIT_STOP_LOG", log)?;
    match cmd.first() {
        Some(head) if head.contains(['/', '\\']) => hook::tree_free_path("DELEGATION_KIT_LIVENESS_CMD", head),
        _ => Ok(()),
    }
}

// spec: delegation-kit/SPEC.md §The turn-end liveness hook — the reader argv, resolved once for
// both the spawn and the refusal text: an empty knob is the DEFAULT and an override is its own argv,
// the scratch dir appended.
fn reader_argv(cmd: &[String], run_dir: &str) -> Option<Vec<String>> {
    if cmd.is_empty() {
        let exe = crate::proc::self_image().ok()?;
        return Some(vec![
            exe.display().to_string(),
            "check-producer-liveness".to_string(),
            run_dir.to_string(),
        ]);
    }
    // spec: delegation-kit/SPEC.md §The turn-end liveness hook — executability is the override's
    // resolution predicate: a first element naming no executable program cannot be spawned, so it
    // resolves to no reader at all.
    let mut argv = hook::command_at_project(cmd);
    let program = argv[0].as_str();
    let runnable = if program.contains('/') || program.contains('\\') {
        proc::is_executable(std::path::Path::new(program))
    } else {
        proc::which(program).is_some()
    };
    if !runnable {
        return None;
    }
    argv.push(run_dir.to_string());
    Some(argv)
}

// spec: gate-sdk/SPEC.md §The program roster — the default reader's head is this binary itself;
// any other head is the override's, named by its knob
fn reader_program(head: &str) -> programs::Program {
    let own = crate::proc::self_image().ok().map(|p| p.display().to_string());
    if own.as_deref() == Some(head) {
        programs::CHECKWRIGHT_GATES.at(head)
    } else {
        programs::Program::consumer("DELEGATION_KIT_LIVENESS_CMD", head)
    }
}

// spec: delegation-kit/SPEC.md §The turn-end liveness hook — what a resolved reader yielded: its
// exit class, no answer from a child that ran, or the operating system's refusal to start it
enum Reading {
    Exit(i32),
    Unanswered,
    Unstarted(String),
}

// spec: delegation-kit/SPEC.md §The turn-end liveness hook — the reading is a CHILD's exit class,
// for the default exactly as for an override: one code path with two values of one argv, so every
// row of the verdict table stays true of both.
fn read_liveness(argv: &[String]) -> Reading {
    let args: Vec<&str> = argv[1..].iter().map(String::as_str).collect();
    let start = hook::away_root();
    match proc::run_bounded_in(&reader_program(&argv[0]), &args, start.as_deref().map(std::path::Path::new), READER_BOUND_SECS) {
        Ok(Some(code)) => Reading::Exit(code),
        // spec: delegation-kit/SPEC.md §The turn-end liveness hook — a timeout and a failed wait are
        // a reader that RAN and did not answer: `error`, which allows, so a refusal is only ever the
        // reader's own verdict
        Ok(None) | Err(proc::BoundedError::Wait) => Reading::Unanswered,
        // spec: delegation-kit/SPEC.md §The turn-end liveness hook — a spawn that never started is
        // `unstarted`, not `error`: `error` reports a reader that RAN, so reporting it here would
        // name a reading that was never taken.
        Err(proc::BoundedError::Spawn(e)) => Reading::Unstarted(e),
    }
}

// spec: delegation-kit/SPEC.md §The turn-end liveness hook — the record set is the run dir's own
// `*.run` membership, a single-level listing rather than a walk beneath it, which is the shell
// form's `shopt -s nullglob; records=("$RUN_DIR"/*.run)`. An unreadable dir is an empty set.
// spec: delegation-kit/SPEC.md §The turn-end liveness hook — the keys are kept rather than counted
// away: `records` is this set's length and `runs` is its members, so the count and the names are
// one derivation over one listing and never two readings that could disagree.
fn read_run_keys(run_dir: &str) -> Vec<String> {
    let mut keys: Vec<String> = walk::list_dir(std::path::Path::new(run_dir))
        .map(|entries| {
            entries
                .iter()
                .filter(|(name, is_dir)| !is_dir && name.ends_with(".run"))
                .map(|(name, _)| name[..name.len() - ".run".len()].to_string())
                .collect()
        })
        .unwrap_or_default();
    keys.sort();
    keys
}

// spec: delegation-kit/SPEC.md §The turn-end liveness hook — the message branch is three-way
// because the three refusing verdicts have three findings and three remedies; folding `unresolved`
// onto `corrupt`'s arm would print "does not parse" over a case holding no record to parse
// spec: delegation-kit/SPEC.md §The turn-end liveness hook — the `red` and `corrupt` arms name the
// record set the decision was taken over, which at `records=1` is the matched record exactly and
// above it the candidate set; `unresolved` takes no such field, its set being empty by construction
// spec: delegation-kit/SPEC.md §The turn-end liveness hook — `red` under `resume-wait` (`marked` is
// Some) splits on the marker; neither arm names deleting or emptying the handoff file
fn refusal(verdict: &str, reader: Option<&[String]>, run_dir: &str, runs: &str, marked: Option<&[String]>) -> String {
    let wait = format!("`{WAIT_PID}` on the pid the record names, or `{WAIT_DONE}` on the artifact. {WAIT_LIMIT}");
    let ways = format!("Two ways forward: wait for the producer on its own artifact, in a loop that ends when the condition goes true or at a time limit of yours; or delete the record once the producer has exited. The loop is {wait}");
    let (finding, ways, look) = match (verdict, marked) {
        ("red", Some(m)) if !m.is_empty() => (
            format!("a launch record under {} declares a handback while a producer is live, so the handback waits for the producer. The marked records are {}; the record set read was runs={}", run_dir, m.join(","), runs),
            format!("Wait for the producer on its own artifact before handing back, or delete a record whose producer has exited. The wait is {wait}"),
            "to see the record set for yourself",
        ),
        ("red", Some(_)) => (
            format!("a launch record under {} names a live producer and no running task of this session's own will resume it, so this turn may not end on it. The record set read was runs={}", run_dir, runs),
            format!("Three ways forward: wait for the producer in-turn on its own artifact; background a wait on that artifact, so that its completion resumes this session; or delete a record whose producer has exited. Either wait is {wait}"),
            "to see the record set for yourself",
        ),
        ("red", None) => (
            format!("a launch record under {} names a live producer, so this turn may not end on it. The record set read was runs={}", run_dir, runs),
            ways,
            "to see the record set for yourself",
        ),
        ("corrupt", _) => (
            format!("a launch record under {} does not parse, so no reading says whether a producer is live and this turn may not end on it. The record set read was runs={}", run_dir, runs),
            ways,
            "to see which record is malformed",
        ),
        _ => (
            format!("the liveness reader produced no reading at all, and there is no launch record under {} for it to have been about, so nothing says whether a producer is live and this turn may not end on it", run_dir),
            "The reader is what to fix here, not a record: it failed over an empty record set, so this is a reader that could not run at all rather than a malformed record. Under a worktree-isolated dispatch, binary-dispatched gates do not resolve — the lawful response there is to report the gate as unavailable and return, never to build one.".to_string(),
            "to see the reader's own reason",
        ),
    };
    // spec: delegation-kit/SPEC.md §The turn-end liveness hook — the reader argv is printed as the
    // hook spawned it, interpreter word and all where there is one, so re-running it by hand is the
    // same invocation rather than a transcription of it
    format!(
        "turn-end refused: {}.\n{}\nRun `{}` {}.\n",
        finding,
        ways,
        reader.map(|a| a.join(" ")).unwrap_or_default(),
        look
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    // spec: delegation-kit/SPEC.md §The turn-end liveness hook — the payload the recovered case
    // table fires with, carried verbatim so the `keys` expectation below is over its real key set
    const PAYLOAD: &str = r#"{"session_id":"s-1","transcript_path":"/x/y.jsonl","hook_event_name":"SubagentStop","stop_hook_active":false}"#;
    const CONTINUING: &str = r#"{"session_id":"s-1","hook_event_name":"SubagentStop","stop_hook_active":true}"#;

    // comment-tier-exempt: one scratch root per case, named for the case, so parallel tests never
    // share a run dir or a log
    struct Scratch(crate::scratch::Scratch);

    impl Scratch {
        fn new(case: &str) -> Scratch {
            let d = crate::scratch::temp(format!("cw-stop-{}-{}", std::process::id(), case));
            let _ = std::fs::remove_dir_all(&d);
            std::fs::create_dir_all(d.join("runs")).expect("scratch must be creatable");
            Scratch(d)
        }
        fn at(&self, rel: &str) -> String {
            walk::child(&self.0, rel).display().to_string()
        }
        // spec: delegation-kit/SPEC.md §The turn-end liveness hook — a reader stub is written by a
        // CHILD process, so this multithreaded test process never holds a write descriptor a
        // sibling test's fork could inherit and turn this case's spawn into `ETXTBSY`
        fn script(&self, name: &str, text: &str) -> String {
            let p = self.at(name);
            let writer = proc::run(
                &programs::BASH,
                &["-c", "printf '%s' \"$1\" > \"$2\" && chmod +x \"$2\"", "stub", text, &p],
            )
            .expect("the stub writer must spawn");
            if let Some(report) = writer.failure_report() {
                panic!("the stub writer failed for {}: {}", p, report);
            }
            p
        }
        // spec: delegation-kit/SPEC.md §The turn-end liveness hook — a reader stub is written the
        // way the contract requires an override to be written, one the host starts with no
        // interpreter word prepended: a shebang script with its own bit on unix, a `.cmd` elsewhere
        #[cfg(unix)]
        fn stub(&self, name: &str, code: i32, record: Option<(&str, &str)>) -> String {
            let write = record
                .map(|(path, line)| format!("printf '%s\\n' '{}' > '{}'\n", line, path))
                .unwrap_or_default();
            self.script(name, &format!("#!/usr/bin/env bash\n{}exit {}\n", write, code))
        }
        #[cfg(not(unix))]
        fn stub(&self, name: &str, code: i32, record: Option<(&str, &str)>) -> String {
            let write = record
                .map(|(path, line)| format!("(echo {})> \"{}\"\r\n", line, path))
                .unwrap_or_default();
            self.script(&format!("{}.cmd", name), &format!("@echo off\r\n{}exit /b {}\r\n", write, code))
        }
        // comment-tier-exempt: a reader stub's resolved argv, one per exit class — the case table's own shape
        fn reader(&self, name: &str, code: i32) -> Vec<String> {
            let p = self.stub(name, code, None);
            reader_argv(&[p], &self.at("runs")).expect("an executable stub must resolve")
        }
        fn record(&self, name: &str) {
            std::fs::write(self.0.join("runs").join(name), "pid=1 run=k\n").expect("record");
        }
        fn log(&self, name: &str) -> String {
            std::fs::read_to_string(self.at(name)).unwrap_or_default()
        }
    }

    // spec: delegation-kit/SPEC.md §The turn-end liveness hook — a firing outside every linked
    // worktree under an override: the release never applies, so a case here reads the rest alone
    fn fire(
        payload: Option<&Value>,
        log: &str,
        reader: Option<&[String]>,
        run_dir: &str,
        wait: Wait,
        stall_age: u64,
        window: u64,
    ) -> Firing {
        super::fire(payload, log, reader, run_dir, wait, stall_age, window, &Site { cwd: "", default_reader: false, tree_at: |_| None })
    }

    fn payload(src: &str) -> Option<Value> {
        if src.is_empty() {
            return None;
        }
        serde_json::from_str(src).ok()
    }

    // spec: gate-sdk/SPEC.md §The port-candidate criteria — criterion 2: a port proves the two
    // substrates agree at port time and nothing keeps them agreeing after. These expectations are
    // the deleted case table's, carried forward as the coverage that replaces a spent oracle.
    fn want(line: &str, case: &str, parts: &[&str]) {
        for p in parts {
            assert!(line.contains(p), "case {}: line lacks '{}': {}", case, p, line);
        }
    }

    // comment-tier-exempt: one row parsed back by key, never by position — the record's own contract
    fn field(line: &str, key: &str) -> String {
        line.split_whitespace()
            .find_map(|t| t.strip_prefix(&format!("{}=", key)))
            .unwrap_or_default()
            .to_string()
    }

    // spec: delegation-kit/SPEC.md §The turn-end liveness hook — case A: no reader at all. The
    // hook holds no reading, so it says so rather than reporting a clean tree it never asked
    // about, and allows.
    // spec: delegation-kit/SPEC.md §The turn-end liveness hook — `keys` is the SORTED set, the
    // ruled replacement for `jq keys_unsorted`'s document order, so the ruling is asserted here
    // rather than the deleted table's literal.
    #[test]
    fn no_reader_at_all_is_unavailable_and_allows() {
        let s = Scratch::new("no-reader");
        let f = fire(payload(PAYLOAD).as_ref(), &s.at("a.log"), None, &s.at("runs"), Wait::Refuse, 0, 0);
        assert_eq!(f.code, 0, "{}", s.log("a.log"));
        assert!(f.stderr.is_empty(), "an allowing firing must write no reason");
        want(&s.log("a.log"), "no-reader", &[
            "event=SubagentStop", "session=s-1", "live=no", "verdict=unavailable", "spawn=-",
            "records=0", "runs=-", "wait=refuse", "decision=allow",
            "keys=hook_event_name,session_id,stop_hook_active,transcript_path",
        ]);
    }

    // spec: delegation-kit/SPEC.md §The turn-end liveness hook — the firing/non-firing pair `runs`
    // owes: a populated run dir names its records' keys, an empty one renders the absent token
    #[test]
    fn the_record_set_is_named_by_key_and_an_empty_set_renders_absent() {
        let s = Scratch::new("runs-pair");
        fire(payload(PAYLOAD).as_ref(), &s.at("empty.log"), None, &s.at("runs"), Wait::Refuse, 0, 0);
        let empty = s.log("empty.log");
        assert_eq!(field(&empty, "runs"), "-", "an empty record set renders absent: {}", empty);
        assert_eq!(field(&empty, "records"), "0");

        s.record("beta.run");
        s.record("alpha.run");
        fire(payload(PAYLOAD).as_ref(), &s.at("full.log"), None, &s.at("runs"), Wait::Refuse, 0, 0);
        let full = s.log("full.log");
        assert_eq!(
            field(&full, "runs"), "alpha,beta",
            "the set is the `.run` basenames, suffix stripped, sorted and comma-joined: {}", full
        );
        assert_eq!(
            field(&full, "records"), "2",
            "the count and the names are one derivation over one listing"
        );
    }

    // spec: delegation-kit/SPEC.md §The turn-end liveness hook — the record set reaches the refused
    // session too, on the two record-bearing arms and never on `unresolved`, whose set is empty by
    // construction
    #[test]
    fn the_two_record_bearing_arms_name_the_set_and_unresolved_does_not() {
        let s = Scratch::new("runs-message");
        s.record("sibling.run");
        let red = fire(payload(PAYLOAD).as_ref(), &s.at("mr.log"), Some(&s.reader("mrr", 1)), &s.at("runs"), Wait::Refuse, 0, 0);
        assert_eq!(red.code, 2, "{}", s.log("mr.log"));
        want(&red.stderr, "red-runs", &["runs=sibling"]);
        let corrupt = fire(payload(PAYLOAD).as_ref(), &s.at("mc.log"), Some(&s.reader("mcc", 2)), &s.at("runs"), Wait::Refuse, 0, 0);
        assert_eq!(corrupt.code, 2, "{}", s.log("mc.log"));
        want(&corrupt.stderr, "corrupt-runs", &["runs=sibling"]);

        let u = Scratch::new("runs-message-unresolved");
        let unresolved = fire(payload(PAYLOAD).as_ref(), &u.at("mu.log"), Some(&u.reader("muu", 2)), &u.at("runs"), Wait::Refuse, 0, 0);
        assert_eq!(unresolved.code, 2, "{}", u.log("mu.log"));
        assert!(
            !unresolved.stderr.contains("runs="),
            "the unresolved arm named a record set that is empty by construction: {}",
            unresolved.stderr
        );
    }

    // spec: delegation-kit/SPEC.md §The turn-end liveness hook — cases B-E: one firing per reader
    // exit class over a non-empty record set. The exit code is the predicate; `corrupt` carries
    // `live=no decision=refuse`, which is why decision cannot be derived from live.
    #[test]
    fn each_reader_exit_class_takes_its_own_verdict_arm() {
        for (verdict, code, live, decision, rc) in [
            ("green", 0, "live=no", "allow", 0),
            ("red", 1, "live=yes", "refuse", 2),
            ("corrupt", 2, "live=no", "refuse", 2),
            ("corrupt", 3, "live=no", "refuse", 2),
            ("error", 77, "live=no", "allow", 0),
        ] {
            let s = Scratch::new(&format!("class-{}-{}", verdict, code));
            s.record("k.run");
            let stub = s.reader(&format!("reader-{}", verdict), code);
            let log = s.at(&format!("{}.log", verdict));
            let f = fire(payload(PAYLOAD).as_ref(), &log, Some(&stub), &s.at("runs"), Wait::Refuse, 0, 0);
            let line = s.log(&format!("{}.log", verdict));
            assert_eq!(f.code, rc, "reader exit {} must map to exit {}: {}", code, rc, line);
            assert_eq!(
                !f.stderr.is_empty(), rc == 2,
                "a refusal carries its reason on stderr and an allow carries none: {}", verdict
            );
            want(&line, verdict, &[
                &format!("verdict={}", verdict), "spawn=-", live, "records=1", "wait=refuse",
                &format!("decision={}", decision),
            ]);
        }
    }

    // spec: delegation-kit/SPEC.md §The turn-end liveness hook — a reader that outlives the wait
    // bound ran and did not answer: `error`, which allows, so an override owes its own bound
    #[cfg(unix)]
    #[test]
    fn a_reader_past_the_wait_bound_is_error_and_allows() {
        let _knobs = crate::knobenv::lock();
        let s = Scratch::new("past-bound");
        s.record("k.run");
        let p = s.script("hung", "#!/bin/sh\nexec sleep 60\n");
        let reader = reader_argv(&[p], &s.at("runs")).expect("an executable stub must resolve");
        let started = std::time::Instant::now();
        let f = fire(payload(PAYLOAD).as_ref(), &s.at("h.log"), Some(&reader), &s.at("runs"), Wait::Refuse, 0, 0);
        let line = s.log("h.log");
        assert!(
            started.elapsed() >= std::time::Duration::from_secs(READER_BOUND_SECS),
            "the reader was abandoned before the bound: {}", line
        );
        assert_eq!(f.code, 0, "{}", line);
        assert!(f.stderr.is_empty(), "an allowing firing must write no reason");
        want(&line, "past-bound", &["verdict=error", "spawn=-", "live=no", "records=1", "decision=allow"]);
    }

    // spec: delegation-kit/SPEC.md §The turn-end liveness hook — case F: each refusing arm names
    // its own finding and its own remedy, and the red arm names the reader command so the session
    // can see the record set for itself
    #[test]
    fn each_refusing_arm_names_its_own_finding_and_remedy() {
        let s = Scratch::new("messages");
        s.record("k.run");
        let red = fire(payload(PAYLOAD).as_ref(), &s.at("r.log"), Some(&s.reader("rr", 1)), &s.at("runs"), Wait::Refuse, 0, 0);
        assert_eq!(red.code, 2, "{}", s.log("r.log"));
        want(&red.stderr, "red-message", &[
            "turn-end refused", "wait for the producer on its own artifact",
            "delete the record once the producer has exited", &s.at("runs"), WAIT_PID, WAIT_DONE, WAIT_LIMIT,
        ]);
        let corrupt = fire(payload(PAYLOAD).as_ref(), &s.at("c.log"), Some(&s.reader("cc", 2)), &s.at("runs"), Wait::Refuse, 0, 0);
        assert_eq!(corrupt.code, 2, "{}", s.log("c.log"));
        want(&corrupt.stderr, "corrupt-message", &["does not parse", "which record is malformed"]);
    }

    // spec: delegation-kit/SPEC.md §The turn-end liveness hook — case F2: the SAME reader exit
    // over an EMPTY record set is a different reading. It still refuses — the count names the
    // diagnosis and decides nothing.
    #[test]
    fn reader_exit_two_over_an_empty_set_is_unresolved_not_corrupt() {
        let s = Scratch::new("unresolved");
        let f = fire(payload(PAYLOAD).as_ref(), &s.at("u.log"), Some(&s.reader("ru", 2)), &s.at("runs"), Wait::Refuse, 0, 0);
        assert_eq!(f.code, 2, "{}", s.log("u.log"));
        want(&s.log("u.log"), "unresolved", &[
            "verdict=unresolved", "live=no", "records=0", "decision=refuse",
        ]);
        want(&f.stderr, "unresolved-message", &[
            "turn-end refused", "produced no reading at all", "the reader's own reason",
        ]);
        assert!(
            !f.stderr.contains("does not parse"),
            "the unresolved arm reused the corrupt arm's wording over a case holding no record"
        );
        let t = Scratch::new("unresolved-3");
        let f = fire(payload(PAYLOAD).as_ref(), &t.at("u.log"), Some(&t.reader("ru", 3)), &t.at("runs"), Wait::Refuse, 0, 0);
        assert_eq!(f.code, 2, "{}", t.log("u.log"));
        want(&t.log("u.log"), "unresolved-3", &["verdict=unresolved", "records=0", "decision=refuse"]);
    }

    // spec: delegation-kit/SPEC.md §The turn-end liveness hook — the task view: a green reader over
    // an empty record set, varied only in `background_tasks`; a running `shell` element refuses
    // beside the green verdict, even when the harness is already continuing, and nothing else does
    #[test]
    fn a_running_shell_task_refuses_beside_a_green_reading() {
        let shell = r#"{"id":"t1","type":"shell","status":"running","description":"d","command":"c"}"#;
        let with = |tasks: &str, active: bool| {
            format!(
                r#"{{"session_id":"s-1","hook_event_name":"SubagentStop","stop_hook_active":{},"background_tasks":{}}}"#,
                active, tasks
            )
        };
        for (case, src, rc) in [
            ("shell-running", with(&format!("[{}]", shell), false), 2),
            ("shell-completed", with(&format!("[{}]", shell.replace("running", "completed")), false), 0),
            ("subagent-running", with(&format!("[{}]", shell.replace("shell", "subagent")), false), 0),
            ("not-an-array", with(r#""running""#, false), 0),
            ("shell-running-continuing", with(&format!("[{}]", shell), true), 2),
        ] {
            let s = Scratch::new(case);
            let log = s.at(&format!("{}.log", case));
            let f = fire(payload(&src).as_ref(), &log, Some(&s.reader("rg", 0)), &s.at("runs"), Wait::Refuse, 0, 0);
            let line = s.log(&format!("{}.log", case));
            assert_eq!(f.code, rc, "case {}: {}", case, line);
            let decision = if rc == 2 { "decision=refuse" } else { "decision=allow" };
            want(&line, case, &["verdict=green", "records=0", decision]);
            assert!(!line.contains("running"), "case {}: the log carried a value of the view: {}", case, line);
            if rc == 2 {
                want(&f.stderr, case, &["turn-end refused", "background shell task", "completion notification", "nothing will make its condition true, stop it"]);
            } else {
                assert!(f.stderr.is_empty(), "case {}: an allow carries no reason", case);
            }
        }
    }

    // spec: delegation-kit/SPEC.md §The turn-end liveness hook — the task view's ownership: a
    // running `shell` element refuses only when its `id` is a whole token of the emitter's
    // transcript, and every way of not holding that transcript falls back to refusing
    #[test]
    fn only_the_emitting_sessions_own_shell_task_refuses() {
        let shell = r#"{"id":"t1","type":"shell","status":"running"}"#;
        let with = |task: &str, transcript: Option<&str>| {
            let key = transcript
                .map(|p| format!(r#","agent_transcript_path":{}"#, Value::from(p)))
                .unwrap_or_default();
            format!(
                r#"{{"session_id":"s-1","hook_event_name":"SubagentStop","stop_hook_active":false,"background_tasks":[{}]{}}}"#,
                task, key
            )
        };
        for (case, body, task, present, rc) in [
            ("own", r#"{"toolUseResult":{"backgroundTaskId":"t1"}}"#, shell, true, 2),
            ("foreign", r#"{"toolUseResult":{"backgroundTaskId":"t9"}}"#, shell, true, 0),
            ("transcript-absent", "", shell, false, 2),
            ("transcript-unreadable", "", shell, true, 2),
            ("id-inside-a-longer-token", r#"{"text":"t1x at-t1 t1_"}"#, shell, true, 0),
            ("id-absent", r#"{"text":"t1"}"#, r#"{"type":"shell","status":"running"}"#, true, 2),
            ("id-empty", r#"{"text":"t1"}"#, r#"{"id":"","type":"shell","status":"running"}"#, true, 2),
        ] {
            let s = Scratch::new(case);
            let transcript = s.at("agent.jsonl");
            if case != "transcript-unreadable" {
                std::fs::write(&transcript, body).expect("transcript");
            }
            let src = with(task, present.then_some(transcript.as_str()));
            let log = s.at(&format!("{}.log", case));
            let f = fire(payload(&src).as_ref(), &log, Some(&s.reader("ro", 0)), &s.at("runs"), Wait::Refuse, 0, 0);
            let line = s.log(&format!("{}.log", case));
            assert_eq!(f.code, rc, "case {}: {}", case, line);
            let decision = if rc == 2 { "decision=refuse" } else { "decision=allow" };
            want(&line, case, &["verdict=green", "records=0", decision]);
            assert!(!line.contains("running"), "case {}: the log carried a value of the view: {}", case, line);
            assert!(!line.contains(&transcript), "case {}: the log carried the transcript path: {}", case, line);
            if rc == 0 {
                assert!(f.stderr.is_empty(), "case {}: an allow carries no reason", case);
            } else {
                assert_eq!(f.stderr, TASK_REFUSAL, "case {}", case);
            }
        }
    }

    // spec: delegation-kit/SPEC.md §The turn-end liveness hook — the helper firing/non-firing pair:
    // over every combination of the three conditions, and over each key absent, only all three
    // together allow, on the task view and on every refusing reader arm alike
    #[test]
    fn only_a_firing_meeting_all_three_helper_conditions_is_a_helper() {
        let real = "a-real";
        let with = |agent_type: Option<&str>, transcript: Option<&str>, agent_id: Option<&str>| {
            let mut d = serde_json::json!({
                "session_id": "s-1",
                "hook_event_name": "SubagentStop",
                "stop_hook_active": false,
                "background_tasks": [
                    {"id": real, "type": "subagent", "status": "running"},
                    {"id": "t1", "type": "shell", "status": "running"},
                ],
            });
            for (k, v) in [("agent_type", agent_type), ("agent_transcript_path", transcript), ("agent_id", agent_id)] {
                if let Some(v) = v {
                    d[k] = Value::from(v);
                }
            }
            d.to_string()
        };
        for untyped in [false, true] {
            for absent in [false, true] {
                for unlisted in [false, true] {
                    let case = format!("helper-{}{}{}", untyped as u8, absent as u8, unlisted as u8);
                    let s = Scratch::new(&case);
                    let transcript = s.at("agent.jsonl");
                    if !absent {
                        std::fs::write(&transcript, r#"{"toolUseResult":{"backgroundTaskId":"t1"}}"#).expect("transcript");
                    }
                    let src = with(
                        Some(if untyped { "" } else { "stage-session" }),
                        Some(&transcript),
                        Some(if unlisted { "a-help" } else { real }),
                    );
                    let helper = untyped && absent && unlisted;
                    for (arm, code, records) in [("green", 0, false), ("red", 1, true), ("unresolved", 2, false)] {
                        if records {
                            s.record("k.run");
                        }
                        let log = s.at(&format!("{}.log", arm));
                        let f = fire(payload(&src).as_ref(), &log, Some(&s.reader(&format!("r-{}", arm), code)), &s.at("runs"), Wait::Refuse, 0, 0);
                        let line = s.log(&format!("{}.log", arm));
                        let _ = std::fs::remove_file(s.0.join("runs").join("k.run"));
                        assert_eq!(f.code, if helper { 0 } else { 2 }, "case {} {}: {}", case, arm, line);
                        want(&line, &case, &[
                            &format!("verdict={}", arm),
                            if helper { "decision=allow" } else { "decision=refuse" },
                        ]);
                        assert_eq!(f.stderr.is_empty(), helper, "case {} {}: {}", case, arm, f.stderr);
                        assert!(!line.contains("stage-session") && !line.contains("a-help"),
                            "case {} {}: the log carried a payload value: {}", case, arm, line);
                    }
                }
            }
        }
        for (case, src) in [
            ("helper-type-key-absent", with(None, Some("/nonexistent/agent.jsonl"), Some("a-help"))),
            ("helper-transcript-key-absent", with(Some(""), None, Some("a-help"))),
            ("helper-id-key-absent", with(Some(""), Some("/nonexistent/agent.jsonl"), None)),
            ("helper-id-empty", with(Some(""), Some("/nonexistent/agent.jsonl"), Some(""))),
        ] {
            let s = Scratch::new(case);
            let log = s.at("k.log");
            let f = fire(payload(&src).as_ref(), &log, Some(&s.reader("rk", 0)), &s.at("runs"), Wait::Refuse, 0, 0);
            assert_eq!(f.code, 2, "case {}: an absent key must fail its condition: {}", case, s.log("k.log"));
        }
        let s = Scratch::new("helper-no-view");
        let bare = r#"{"session_id":"s-1","hook_event_name":"SubagentStop","stop_hook_active":false,"agent_type":"","agent_transcript_path":"/nonexistent/agent.jsonl","agent_id":"a-help"}"#;
        let f = fire(payload(bare).as_ref(), &s.at("n.log"), Some(&s.reader("rn", 1)), &s.at("runs"), Wait::Refuse, 0, 0);
        assert_eq!(f.code, 2, "a firing with no view cannot show its id unlisted, so it is no helper: {}", s.log("n.log"));
    }

    // comment-tier-exempt: what a case's record carries in its `handoff=` field, the marker axis
    #[derive(Clone, Copy, PartialEq)]
    enum Mark {
        Unmarked,
        File,
        Empty,
        Missing,
        Dir,
        Context,
    }

    // comment-tier-exempt: a spelling the record's grammar admits and this host cannot place — a drive on POSIX, none on Windows
    fn context_spelling(abs: &str) -> String {
        if cfg!(windows) {
            return abs.get(2..).unwrap_or(abs).to_string();
        }
        format!("C:{}", abs)
    }

    // spec: delegation-kit/SPEC.md §The turn-end liveness hook — the handoff file itself, read as
    // the other host would, is no marker, while this host's reading marks it
    #[test]
    fn a_marker_the_host_cannot_place_marks_nothing() {
        let s = Scratch::new("marker-host");
        let handoff = s.at("handoff");
        std::fs::write(&handoff, "report\n").expect("handoff");
        assert!(marks(&handoff, cfg!(windows)));
        assert!(!marks(&handoff, !cfg!(windows)), "{} marked on the other host", handoff);
    }

    // comment-tier-exempt: the reader axis beside the exit classes — no reader resolved, or one that cannot start
    const UNAVAILABLE: i32 = -1;
    const UNSTARTED: i32 = -2;

    // spec: delegation-kit/SPEC.md §The turn-end liveness hook — the `resume-wait` table, one firing
    // per row and per way of not being a marker or not being own; every reading but `red` decides
    // as under `refuse`, the task view refusing nothing
    #[test]
    fn resume_wait_takes_each_row_of_its_table() {
        let _knobs = crate::knobenv::lock();
        let own = r#"{"id":"t1","type":"shell","status":"running"}"#;
        let mine = Some(r#"{"toolUseResult":{"backgroundTaskId":"t1"}}"#);
        let theirs = Some(r#"{"toolUseResult":{"backgroundTaskId":"t9"}}"#);
        let empty_id = r#"{"id":"","type":"shell","status":"running"}"#;
        let no_id = r#"{"type":"shell","status":"running"}"#;
        for (case, reader, record, mark, task, body, active, verdict, rc) in [
            ("rw-red-own", 1, true, Mark::Unmarked, own, mine, false, "red", 0),
            ("rw-red-own-continuing", 1, true, Mark::Unmarked, own, mine, true, "red", 0),
            ("rw-red-no-task", 1, true, Mark::Unmarked, "", mine, false, "red", 2),
            ("rw-red-no-task-continuing", 1, true, Mark::Unmarked, "", mine, true, "red", 2),
            ("rw-red-foreign-task", 1, true, Mark::Unmarked, own, theirs, false, "red", 2),
            ("rw-red-marked", 1, true, Mark::File, own, mine, false, "red", 2),
            ("rw-marker-missing", 1, true, Mark::Missing, own, mine, false, "red", 0),
            ("rw-marker-empty", 1, true, Mark::Empty, own, mine, false, "red", 0),
            ("rw-marker-dir", 1, true, Mark::Dir, own, mine, false, "red", 0),
            ("rw-marker-context", 1, true, Mark::Context, own, mine, false, "red", 0),
            ("rw-transcript-unreadable", 1, true, Mark::Unmarked, own, None, false, "red", 2),
            ("rw-id-empty", 1, true, Mark::Unmarked, empty_id, mine, false, "red", 2),
            ("rw-id-absent", 1, true, Mark::Unmarked, no_id, mine, false, "red", 2),
            ("rw-corrupt", 2, true, Mark::Unmarked, own, mine, false, "corrupt", 2),
            ("rw-unresolved", 2, false, Mark::Unmarked, own, mine, false, "unresolved", 2),
            ("rw-unresolved-continuing", 2, false, Mark::Unmarked, own, mine, true, "unresolved", 0),
            ("rw-green-own", 0, true, Mark::Unmarked, own, mine, false, "green", 0),
            ("rw-green-marked", 0, true, Mark::File, "", mine, false, "green", 0),
            ("rw-error", 77, true, Mark::Unmarked, own, mine, false, "error", 0),
            ("rw-unavailable", UNAVAILABLE, true, Mark::File, "", mine, false, "unavailable", 0),
            ("rw-unstarted", UNSTARTED, true, Mark::File, "", mine, false, "unstarted", 0),
        ] {
            let s = Scratch::new(case);
            let handoff = s.at("handoff");
            match mark {
                Mark::File | Mark::Context => std::fs::write(&handoff, "report\n").expect("handoff"),
                Mark::Empty => std::fs::write(&handoff, "").expect("handoff"),
                Mark::Dir => std::fs::create_dir_all(&handoff).expect("handoff"),
                Mark::Unmarked | Mark::Missing => {}
            }
            let spelled = if mark == Mark::Context { context_spelling(&handoff) } else { handoff.clone() };
            if record {
                let line = if mark == Mark::Unmarked {
                    "pid=1 run=k\n".to_string()
                } else {
                    format!("pid=1 run=k handoff={}\n", spelled)
                };
                let rec = s.0.join("runs").join("k.run");
                std::fs::write(&rec, line).expect("record");
                if mark == Mark::Context {
                    let read = crate::evidence::lock_read(&rec);
                    assert!(matches!(read, crate::evidence::LockRead::Held { handoff: Some(_), .. }), "case {}", case);
                }
            }
            let transcript = s.at("agent.jsonl");
            if let Some(b) = body {
                std::fs::write(&transcript, b).expect("transcript");
            }
            let src = format!(
                r#"{{"session_id":"s-1","hook_event_name":"SubagentStop","stop_hook_active":{},"agent_transcript_path":{},"background_tasks":[{}]}}"#,
                active, Value::from(transcript.as_str()), task
            );
            let argv = match reader {
                UNAVAILABLE => None,
                UNSTARTED => reader_argv(&[s.script("ru", "#!/nonexistent/interpreter\nexit 1\n")], &s.at("runs")),
                code => Some(s.reader("r", code)),
            };
            let f = fire(payload(&src).as_ref(), &s.at("w.log"), argv.as_deref(), &s.at("runs"), Wait::ResumeWait, 0, 0);
            let line = s.log("w.log");
            assert_eq!(f.code, rc, "case {}: {}", case, line);
            let decision = if rc == 2 { "decision=refuse" } else { "decision=allow" };
            want(&line, case, &[&format!("verdict={}", verdict), "wait=resume-wait", decision]);
            assert_eq!(f.stderr.is_empty(), rc == 0, "case {}: {}", case, f.stderr);
            assert!(!f.stderr.contains(&handoff), "case {}: a refusal named the handoff file: {}", case, f.stderr);
            match (verdict, rc) {
                ("red", 2) if mark == Mark::File => want(&f.stderr, case, &[
                    "declares a handback while a producer is live", "The marked records are k",
                    "the handback waits for the producer", "delete a record whose producer has exited", WAIT_PID,
                ]),
                ("red", 2) => want(&f.stderr, case, &[
                    "no running task of this session's own will resume it", "in-turn on its own artifact",
                    "background a wait", "delete a record whose producer has exited", WAIT_PID,
                ]),
                ("corrupt", _) => want(&f.stderr, case, &["does not parse"]),
                ("unresolved", 2) => want(&f.stderr, case, &["produced no reading at all"]),
                _ => {}
            }
        }
    }

    // spec: delegation-kit/SPEC.md §The turn-end liveness hook — the stub-driven lane takes the
    // window on both sides, and under `refuse` the window is read as `0`
    #[test]
    fn the_window_refuses_an_allowing_turn_end_once_over_an_own_task() {
        let own = r#"{"id":"t1","type":"shell","status":"running"}"#;
        let mine = Some(r#"{"toolUseResult":{"backgroundTaskId":"t1"}}"#);
        let theirs = Some(r#"{"toolUseResult":{"backgroundTaskId":"t9"}}"#);
        for (case, reader, wait, window, body, active, helper, verdict, rc) in [
            ("win-green", 0, Wait::ResumeWait, 600, mine, false, false, "green", 2),
            ("win-red-own", 1, Wait::ResumeWait, 600, mine, false, false, "red", 2),
            ("win-unavailable", UNAVAILABLE, Wait::ResumeWait, 600, mine, false, false, "unavailable", 2),
            ("win-continuing", 0, Wait::ResumeWait, 600, mine, true, false, "green", 0),
            ("win-helper", 0, Wait::ResumeWait, 600, mine, false, true, "green", 0),
            ("win-foreign", 0, Wait::ResumeWait, 600, theirs, false, false, "green", 0),
            ("win-unreadable", 0, Wait::ResumeWait, 600, None, false, false, "green", 0),
            ("win-zero", 0, Wait::ResumeWait, 0, mine, false, false, "green", 0),
            ("win-refuse", 0, Wait::Refuse, 0, mine, false, false, "green", 2),
        ] {
            let s = Scratch::new(case);
            if verdict == "red" {
                s.record("k.run");
            }
            let transcript = s.at("agent.jsonl");
            if let Some(b) = body {
                std::fs::write(&transcript, b).expect("transcript");
            }
            let mut d = serde_json::json!({
                "session_id": "s-1",
                "hook_event_name": "SubagentStop",
                "stop_hook_active": active,
                "agent_transcript_path": transcript,
                "background_tasks": [serde_json::from_str::<Value>(own).expect("task")],
            });
            if helper {
                d["agent_type"] = Value::from("");
                d["agent_id"] = Value::from("a-help");
                d["agent_transcript_path"] = Value::from(s.at("absent.jsonl"));
            }
            let argv = (reader != UNAVAILABLE).then(|| s.reader("r", reader));
            let f = fire(Some(&d), &s.at("w.log"), argv.as_deref(), &s.at("runs"), wait, 0, window);
            let line = s.log("w.log");
            assert_eq!(f.code, rc, "case {}: {}", case, line);
            let decision = if rc == 2 { "decision=refuse" } else { "decision=allow" };
            want(&line, case, &[&format!("verdict={}", verdict), &format!("window={}", window), decision]);
            match case {
                "win-refuse" => assert_eq!(f.stderr, TASK_REFUSAL, "case {}", case),
                _ if rc == 2 => {
                    want(&f.stderr, case, &[
                        "refused once", "still running are t1", "window is 600s", "timeout set to 600 seconds",
                        WAIT_PID, WAIT_DONE, WAIT_LIMIT,
                        "completion notification", "stop it instead",
                    ]);
                    assert_eq!(f.stderr.contains("runs=k"), verdict == "red", "case {}: {}", case, f.stderr);
                }
                _ => assert!(f.stderr.is_empty(), "case {}: an allow carries no reason", case),
            }
        }
    }

    fn aged(s: &Scratch, name: &str, secs: u64) {
        let p = s.0.join("runs").join(name);
        std::fs::write(&p, "pid=1 run=k\n").expect("record");
        let then = std::time::SystemTime::now() - std::time::Duration::from_secs(secs);
        std::fs::File::options().write(true).open(&p).and_then(|f| f.set_modified(then)).expect("an aged record");
    }

    // spec: delegation-kit/SPEC.md §The turn-end liveness hook — the stall bound names a `red`
    // reading's old records and decides nothing: the same firing with no bound takes the same
    // decision, `green` names nothing, an allowed `red` names its row, and `0` names nothing
    #[test]
    fn a_record_past_the_stall_bound_is_named_and_decides_nothing() {
        let s = Scratch::new("stall");
        aged(&s, "old.run", 600);
        aged(&s, "new.run", 0);
        let red = fire(payload(PAYLOAD).as_ref(), &s.at("b.log"), Some(&s.reader("rb", 1)), &s.at("runs"), Wait::Refuse, 60, 0);
        let bounded = s.log("b.log");
        let unbound = fire(payload(PAYLOAD).as_ref(), &s.at("z.log"), Some(&s.reader("rz", 1)), &s.at("runs"), Wait::Refuse, 0, 0);
        let zero = s.log("z.log");
        assert!(red.code == 2 && unbound.code == 2, "{} / {}", bounded, zero);
        assert_eq!((field(&bounded, "stall_age"), field(&bounded, "stalled")), ("60".to_string(), "old".to_string()), "{}", bounded);
        assert_eq!(field(&bounded, "decision"), field(&zero, "decision"));
        want(&red.stderr, "stall-refusal", &["stall bound of 60s are old:", "may be hung", "Inspect it, stop it if it is hung", "only slow"]);
        assert_eq!((field(&zero, "stall_age"), field(&zero, "stalled")), ("0".to_string(), "-".to_string()), "{}", zero);
        assert!(!unbound.stderr.contains("stall bound"), "{}", unbound.stderr);
        let fields: Vec<&str> = bounded.split_whitespace().skip(1).map(|t| t.split('=').next().unwrap_or_default()).collect();
        let at = |k: &str| fields.iter().position(|f| *f == k);
        assert!(at("runs") < at("stall_age") && at("stall_age") < at("stalled") && at("stalled") < at("window") && at("window").map(|i| i + 1) == at("wait"), "{:?}", fields);

        let green = fire(payload(PAYLOAD).as_ref(), &s.at("g.log"), Some(&s.reader("rg", 0)), &s.at("runs"), Wait::Refuse, 60, 0);
        assert_eq!(green.code, 0);
        want(&s.log("g.log"), "stall-green", &["verdict=green", "stall_age=60", "stalled=-"]);

        let transcript = s.at("agent.jsonl");
        std::fs::write(&transcript, r#"{"toolUseResult":{"backgroundTaskId":"t1"}}"#).expect("transcript");
        let src = format!(
            r#"{{"session_id":"s-1","hook_event_name":"SubagentStop","stop_hook_active":false,"agent_transcript_path":{},"background_tasks":[{{"id":"t1","type":"shell","status":"running"}}]}}"#,
            Value::from(transcript.as_str())
        );
        let allowed = fire(payload(&src).as_ref(), &s.at("w.log"), Some(&s.reader("rw", 1)), &s.at("runs"), Wait::ResumeWait, 60, 0);
        assert!(allowed.code == 0 && allowed.stderr.is_empty(), "{}", allowed.stderr);
        want(&s.log("w.log"), "stall-resume-wait", &["verdict=red", "stalled=old", "decision=allow"]);
    }

    // comment-tier-exempt: 2026-01-01T00:00:00.5Z, the instant START spells
    const START_MS: u64 = 1_767_225_600_500;
    const START: &str = r#"{"type":"user","timestamp":"2026-01-01T00:00:00.500Z"}"#;

    struct Isolated {
        s: Scratch,
        main: String,
        linked: String,
        second: String,
    }

    impl Isolated {
        fn new(case: &str) -> Isolated {
            let s = Scratch::new(case);
            let main = s.0.join("main");
            std::fs::create_dir_all(&main).expect("the main work tree");
            let main_s = main.display().to_string();
            let git = |args: &[&str]| {
                let c = proc::run(&programs::GIT, &[&["-C", main_s.as_str()], args].concat()).expect("git must spawn");
                assert!(c.failure_report().is_none(), "git {:?}: {:?}", args, c.failure_report());
                String::from_utf8_lossy(c.stdout().unwrap_or_default()).trim().to_string()
            };
            git(&["init", "-q"]);
            git(&["config", "user.email", "t@example.com"]);
            git(&["config", "user.name", "t"]);
            git(&["config", "maintenance.auto", "false"]);
            git(&["commit", "-q", "--allow-empty", "-m", "seed"]);
            let head = git(&["rev-parse", "HEAD"]);
            for name in ["linked", "second"] {
                walk::link_worktree(&main, name, &s.0.join(name), &head, walk::Slashes::Native, false).expect("a linked worktree");
            }
            Isolated { main: main_s, linked: s.at("linked"), second: s.at("second"), s }
        }

        // comment-tier-exempt: a record written `before` milliseconds ahead of the transcript's start, negative after it
        fn record(&self, key: &str, second_line: &str, before: i64) {
            let p = self.s.0.join("runs").join(format!("{}.run", key));
            std::fs::write(&p, format!("pid=1 run={}{}", key, second_line)).expect("record");
            let at = START_MS.checked_add_signed(-before).expect("a file time");
            let at = SystemTime::UNIX_EPOCH + Duration::from_millis(at);
            std::fs::File::options().write(true).open(&p).and_then(|f| f.set_modified(at)).expect("an aged record");
        }

        fn names(&self, tree: &str) -> String {
            format!("\ntree={}\n", tree)
        }

        fn payload(&self, transcript: Option<&str>, tasks: Value) -> Value {
            let path = self.s.at("agent.jsonl");
            if let Some(text) = transcript {
                std::fs::write(&path, text).expect("transcript");
            }
            serde_json::json!({
                "session_id": "s-1",
                "hook_event_name": "SubagentStop",
                "stop_hook_active": false,
                "agent_transcript_path": path,
                "background_tasks": tasks,
            })
        }

        // comment-tier-exempt: one `red` firing, its log line beside its decision
        fn red(&self, payload: &Value, wait: Wait, window: u64, cwd: &str, default_reader: bool) -> (Firing, String) {
            self.read(1, payload, wait, window, cwd, default_reader)
        }

        fn read(&self, code: i32, payload: &Value, wait: Wait, window: u64, cwd: &str, default_reader: bool) -> (Firing, String) {
            let log = self.s.at("w.log");
            let reader = self.s.reader("r", code);
            let site = Site { cwd, default_reader, tree_at: |dir| walk::work_tree_at(dir, &[]) };
            let f = super::fire(Some(payload), &log, Some(&reader), &self.s.at("runs"), wait, 0, window, &site);
            (f, self.s.log("w.log"))
        }
    }

    // spec: delegation-kit/SPEC.md §The turn-end liveness hook — the release and each condition it
    // needs, from inside a linked worktree: `own` is the firing's tree and `kid` a second linked
    // worktree, whose record is free whenever written and with no start to read
    #[test]
    fn a_linked_firing_is_released_from_runs_in_other_work_trees() {
        let _knobs = crate::knobenv::lock();
        let tree = |t: &Isolated, name: &str| match name {
            "main" => t.names(&t.main),
            "own" => t.names(&t.linked),
            "kid" => t.names(&t.second),
            "gone" => t.names(&t.s.at("absent")),
            "clone" => {
                let other = t.s.at("other");
                let c = proc::run(&programs::GIT, &["init", "-q", &other]).expect("git must spawn");
                assert!(c.failure_report().is_none(), "{:?}", c.failure_report());
                t.names(&other)
            }
            "none" => t.names("none"),
            "empty" => t.names(""),
            "malformed" => format!("\ntrees={}\n", t.main),
            _ => "\n".to_string(),
        };
        for (case, name, before, transcript, rc) in [
            ("rel-main", "main", 60_000, Some(START), 0),
            ("rel-second-earlier", "kid", 60_000, Some(START), 0),
            ("rel-past-the-grain", "main", 2_200, Some(START), 0),
            ("rel-untimed-lead", "main", 60_000, Some("{\"type\":\"mode\"}\n\n{\"timestamp\":\"2026-01-01T00:00:00.500Z\"}"), 0),
            ("rel-second-later", "kid", -5_000, Some(START), 0),
            ("rel-second-no-transcript", "kid", 60_000, None, 0),
            ("rel-second-untimed-transcript", "kid", 60_000, Some("{\"type\":\"user\"}"), 0),
            ("hold-written-after", "main", -5_000, Some(START), 2),
            ("hold-within-the-grain", "main", 1_000, Some(START), 2),
            ("hold-at-the-grain", "main", 2_000, Some(START), 2),
            ("hold-own-tree", "own", 60_000, Some(START), 2),
            ("hold-empty-line", "empty", 60_000, Some(START), 2),
            ("hold-no-line", "", 60_000, Some(START), 2),
            ("hold-malformed-line", "malformed", 60_000, Some(START), 2),
            ("hold-none", "none", 60_000, Some(START), 2),
            ("hold-no-such-tree", "gone", 60_000, Some(START), 2),
            ("hold-another-clone", "clone", 60_000, Some(START), 2),
            ("hold-no-transcript", "main", 60_000, None, 2),
            ("hold-untimed-transcript", "main", 60_000, Some("{\"type\":\"user\"}"), 2),
            ("hold-unread-lead", "main", 60_000, Some("{\"type\"\n{\"timestamp\":\"2026-01-01T00:00:00.500Z\"}"), 2),
            ("hold-zoneless-start", "main", 60_000, Some("{\"timestamp\":\"2026-01-01T00:00:00.500\"}"), 2),
        ] {
            let t = Isolated::new(case);
            t.record("k", &tree(&t, name), before);
            let (f, line) = t.red(&t.payload(transcript, serde_json::json!([])), Wait::Refuse, 0, &t.linked, true);
            assert_eq!(f.code, rc, "case {}: {}", case, line);
            let (freed, decision) = if rc == 0 { ("k", "decision=allow") } else { ("-", "decision=refuse") };
            want(&line, case, &["verdict=red", decision]);
            assert_eq!(field(&line, "freed"), freed, "case {}: {}", case, line);
            assert_eq!(f.stderr.is_empty(), rc == 0, "case {}: {}", case, f.stderr);
            assert_eq!(f.stderr.contains("The records that held this turn end are k."), rc == 2, "case {}: {}", case, f.stderr);
        }
    }

    // spec: delegation-kit/SPEC.md §The turn-end liveness hook — the release needs an own tree and
    // the default reader, and neither refusal speaks of a release it cannot make
    #[test]
    fn no_release_outside_a_linked_worktree_or_under_an_override() {
        let _knobs = crate::knobenv::lock();
        for (case, from_main, default_reader, rc) in [
            ("site-released", false, true, 0),
            ("site-main-checkout", true, true, 2),
            ("site-override", false, false, 2),
        ] {
            let t = Isolated::new(case);
            t.record("k", &t.names(&t.second), 60_000);
            let cwd = if from_main { &t.main } else { &t.linked };
            let (f, line) = t.red(&t.payload(Some(START), serde_json::json!([])), Wait::Refuse, 0, cwd, default_reader);
            assert_eq!(f.code, rc, "case {}: {}", case, line);
            assert_eq!(field(&line, "freed"), if rc == 0 { "k" } else { "-" }, "case {}: {}", case, line);
            assert!(!f.stderr.contains("held this turn end"), "case {}: {}", case, f.stderr);
        }
    }

    // spec: delegation-kit/SPEC.md §The turn-end liveness hook — only a `red` reading is released: a
    // record set the reader could not read refuses beside a record a `red` one would free
    #[test]
    fn a_corrupt_reading_is_never_released() {
        let _knobs = crate::knobenv::lock();
        let t = Isolated::new("rel-corrupt");
        t.record("k", &t.names(&t.main), 60_000);
        let (f, line) = t.read(2, &t.payload(Some(START), serde_json::json!([])), Wait::Refuse, 0, &t.linked, true);
        assert_eq!(f.code, 2, "{}", line);
        want(&line, "rel-corrupt", &["verdict=corrupt", "decision=refuse"]);
        assert_eq!(field(&line, "freed"), "-", "{}", line);
    }

    // spec: delegation-kit/SPEC.md §The turn-end liveness hook — every record must be free: one that
    // holds keeps the turn end, `freed` names the free one alone and the refusal names the other
    #[test]
    fn one_record_that_holds_keeps_the_turn_end_beside_a_free_one() {
        let _knobs = crate::knobenv::lock();
        let t = Isolated::new("rel-beside");
        t.record("earlier", &t.names(&t.main), 60_000);
        t.record("mine", &t.names(&t.linked), -5_000);
        for wait in [Wait::Refuse, Wait::ResumeWait] {
            let (f, line) = t.red(&t.payload(Some(START), serde_json::json!([])), wait, 0, &t.linked, true);
            assert_eq!(f.code, 2, "{}", line);
            let line = line.lines().last().unwrap_or_default();
            assert_eq!((field(line, "runs"), field(line, "freed")), ("earlier,mine".to_string(), "earlier".to_string()), "{}", line);
            want(&f.stderr, "rel-beside", &["runs=earlier,mine", "The records that held this turn end are mine."]);
        }
    }

    // comment-tier-exempt: a dispatched child's transcript, its first user record carrying `prompt` at START's instant
    fn dispatched(prompt: &str) -> String {
        serde_json::json!({"type":"user","timestamp":"2026-01-01T00:00:00.500Z","message":{"content":prompt}}).to_string()
    }

    impl Isolated {
        // comment-tier-exempt: the firing of a dispatched child, whose id makes its prompt readable
        fn child(&self, transcript: &str) -> Value {
            let mut p = self.payload(Some(transcript), serde_json::json!([]));
            p["agent_id"] = "a1".into();
            p["agent_type"] = "t".into();
            p
        }

        fn git(&self, args: &[&str]) {
            let c = proc::run(&programs::GIT, &[&["-C", self.main.as_str()], args].concat()).expect("git must spawn");
            assert!(c.failure_report().is_none(), "git {:?}: {:?}", args, c.failure_report());
        }
    }

    // spec: delegation-kit/SPEC.md §The turn-end liveness hook — a session in the main checkout whose
    // dispatch declares its worktree, `linked`, standing and then removed: a sibling's record frees it
    // whenever written, the main checkout's from before its start, its own worktree's never
    #[test]
    fn a_declared_worktree_releases_a_main_checkout_session_from_its_siblings_alone() {
        let _knobs = crate::knobenv::lock();
        let t = Isolated::new("rel-declared");
        let inside = t.s.0.join("linked").join("sub");
        std::fs::create_dir_all(&inside).expect("a directory in the declared worktree");
        let other = t.s.at("other");
        t.git(&["init", "-q", &other]);
        let line = dispatched(&format!("Build the batch.\n  turn-end-worktree: {}\nmore", t.linked));
        let (second, main, own) = (t.names(&t.second), t.names(&t.main), t.names(&t.linked));
        let (within, clone, gone) = (t.names(&inside.display().to_string()), t.names(&other), t.names(&t.s.at("absent")));
        let (none, empty, bad) = (t.names("none"), t.names(""), format!("\ntrees={}\n", t.second));
        let standing: &[(&str, &str, i64, i32)] = &[
            ("second-before", &second, 60_000, 0),
            ("second-after", &second, -5_000, 0),
            ("main-before", &main, 60_000, 0),
            ("own-before", &own, 60_000, 2),
            ("own-after", &own, -5_000, 2),
            ("within-own-before", &within, 60_000, 2),
            ("within-own-after", &within, -5_000, 2),
            ("main-after", &main, -5_000, 2),
            ("main-within-the-grain", &main, 1_000, 2),
            ("empty-line", &empty, 60_000, 2),
            ("no-line", "\n", 60_000, 2),
            ("malformed-line", &bad, 60_000, 2),
            ("tree-none", &none, 60_000, 2),
            ("another-clone", &clone, 60_000, 2),
            ("no-such-tree", &gone, 60_000, 2),
        ];
        let removed: &[(&str, &str, i64, i32)] = &[
            ("removed-second-before", &second, 60_000, 0),
            ("removed-second-after", &second, -5_000, 0),
            ("removed-main-before", &main, 60_000, 0),
            ("removed-main-after", &main, -5_000, 2),
            ("removed-own", &own, -5_000, 2),
        ];
        for cases in [standing, removed] {
            for (case, tree, before, rc) in cases {
                t.record("k", tree, *before);
                let (f, log) = t.red(&t.child(&line), Wait::Refuse, 0, &t.main, true);
                let row = log.lines().last().unwrap_or_default();
                assert_eq!((f.code, field(row, "freed").as_str()), (*rc, if *rc == 0 { "k" } else { "-" }), "case {}: {}", case, row);
                assert_eq!(f.stderr.is_empty(), *rc == 0, "case {}: {}", case, f.stderr);
                assert_eq!(f.stderr.contains("The records that held this turn end are k."), *rc == 2, "case {}: {}", case, f.stderr);
            }
            t.record("k", &second, -5_000);
            let (f, _) = t.red(&t.child(&line), Wait::Refuse, 0, &t.main, false);
            assert!(f.code == 2 && !f.stderr.contains("held this turn end"), "an override releases nothing: {}", f.stderr);
            t.record("mine", &own, -5_000);
            let (f, log) = t.red(&t.child(&line), Wait::Refuse, 0, &t.main, true);
            let row = log.lines().last().unwrap_or_default();
            assert_eq!((f.code, field(row, "runs"), field(row, "freed")), (2, "k,mine".to_string(), "k".to_string()), "{}", row);
            want(&f.stderr, "declared-beside", &["The records that held this turn end are mine."]);
            std::fs::remove_file(t.s.0.join("runs").join("mine.run")).expect("the second record");
            if std::path::Path::new(&t.linked).exists() {
                t.git(&["worktree", "remove", "--force", &t.linked]);
                assert!(!std::path::Path::new(&t.linked).exists(), "the declared worktree is removed");
            }
        }
    }

    // spec: delegation-kit/SPEC.md §The turn-end liveness hook — a session in a linked worktree that
    // declares a second one owns both, so a record naming either holds it
    #[test]
    fn a_linked_session_that_declares_another_worktree_owns_both() {
        let _knobs = crate::knobenv::lock();
        let t = Isolated::new("rel-both");
        let line = dispatched(&format!("turn-end-worktree: {}", t.second));
        let undeclared = dispatched("work");
        for (tree, prompt, rc) in [(&t.linked, &line, 2), (&t.second, &line, 2), (&t.second, &undeclared, 0)] {
            t.record("k", &t.names(tree), 60_000);
            let (f, log) = t.red(&t.child(prompt), Wait::Refuse, 0, &t.linked, true);
            assert_eq!(f.code, rc, "{} under {}: {}", tree, prompt, log);
        }
    }

    // spec: delegation-kit/SPEC.md §The turn-end liveness hook — a line that cannot be used counts as no
    // line: the refusal is the undeclared dispatch's own, with no sentence on the release
    #[test]
    fn a_line_that_cannot_be_used_releases_nothing() {
        let _knobs = crate::knobenv::lock();
        let t = Isolated::new("rel-unusable");
        let other = t.s.at("other");
        t.git(&["init", "-q", &other]);
        t.record("k", &t.names(&t.second), 60_000);
        let good = format!("turn-end-worktree: {}", t.linked);
        let fire = |transcript: &str| t.red(&t.child(transcript), Wait::Refuse, 0, &t.main, true).0;
        assert_eq!(fire(&dispatched(&good)).code, 0, "the control: the usable line releases");
        let plain = fire(&dispatched("work"));
        assert!(plain.code == 2 && !plain.stderr.contains("held this turn end"), "{}", plain.stderr);
        for (case, transcript) in [
            ("relative", dispatched("turn-end-worktree: linked")),
            ("no value", dispatched("turn-end-worktree:")),
            ("two lines", dispatched(&format!("{good}\n{good}"))),
            ("inside a sentence", dispatched(&format!("use {good}"))),
            ("a later user record", format!("{}\n{}", dispatched("work"), dispatched(&good))),
            ("the main checkout", dispatched(&format!("turn-end-worktree: {}", t.main))),
            ("another clone", dispatched(&format!("turn-end-worktree: {}", other))),
            ("the other key", dispatched(&format!("confinement-root: {}", t.linked))),
            ("an unreadable transcript", format!("not json\n{}", dispatched(&good))),
        ] {
            let f = fire(&transcript);
            assert_eq!((f.code, f.stderr.as_str()), (2, plain.stderr.as_str()), "case {}", case);
        }
    }

    // spec: delegation-kit/SPEC.md §The turn-end liveness hook — this hook alone reads the line: no
    // other module's shipped half spells the key, and the confinement read answers undeclared
    #[test]
    fn no_other_module_reads_the_declared_worktree() {
        let _knobs = crate::knobenv::lock();
        assert_eq!(confinement::parse("turn-end-worktree: /w/t"), Declaration::Absent);
        let key = WORKTREE_KEY.trim_end_matches(':');
        let src = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
        let files = walk::find_files(&src, &["rs"]).expect("cannot enumerate the crate modules");
        assert!(files.len() > 50, "the scan reached {} modules", files.len());
        let spells = |path: &&std::path::PathBuf| {
            let text = std::fs::read_to_string(path).expect("a module").replace("\r\n", "\n");
            text.split("#[cfg(test)]\nmod tests").next().unwrap_or_default().contains(key)
        };
        let spelled: Vec<_> = files.iter().filter(spells).map(|p| p.strip_prefix(&src).expect("under src")).collect();
        assert_eq!(spelled, [std::path::Path::new("hook/stop_liveness.rs")]);
    }

    // spec: delegation-kit/SPEC.md §The turn-end liveness hook — the release decides the reading's part
    // alone: an own task still refuses under `refuse`, the window still applies, and a declared
    // handback on a freed record is no longer this session's to wait for
    #[test]
    fn a_release_leaves_the_task_view_and_the_window_deciding() {
        let _knobs = crate::knobenv::lock();
        let own = r#"{"id":"t1","type":"shell","status":"running"}"#;
        let started = format!("{}\n{}", START, r#"{"toolUseResult":{"backgroundTaskId":"t1"}}"#);
        for (case, wait, window, task, handoff, rc) in [
            ("rel-task-refuse", Wait::Refuse, 0, true, false, 2),
            ("rel-resume-wait", Wait::ResumeWait, 0, false, false, 0),
            ("rel-handoff", Wait::ResumeWait, 0, false, true, 0),
            ("rel-window", Wait::ResumeWait, 600, true, false, 2),
        ] {
            let t = Isolated::new(case);
            let report = t.s.at("handoff");
            std::fs::write(&report, "report\n").expect("handoff");
            let mark = if handoff { format!(" handoff={}", report) } else { String::new() };
            t.record("k", &format!("{}{}", mark, t.names(&t.main)), 60_000);
            let tasks: Vec<Value> = task.then(|| serde_json::from_str(own).expect("task")).into_iter().collect();
            let (f, line) = t.red(&t.payload(Some(&started), Value::from(tasks)), wait, window, &t.linked, true);
            assert_eq!(f.code, rc, "case {}: {}", case, line);
            assert_eq!(field(&line, "freed"), "k", "case {}: {}", case, line);
            match case {
                "rel-task-refuse" => assert_eq!(f.stderr, TASK_REFUSAL, "case {}", case),
                "rel-window" => {
                    want(&f.stderr, case, &["refused once", "still running are t1"]);
                    assert!(!f.stderr.contains("runs="), "case {}: {}", case, f.stderr);
                }
                _ => assert!(f.stderr.is_empty(), "case {}: {}", case, f.stderr),
            }
        }
    }

    // spec: delegation-kit/SPEC.md §The turn-end liveness hook — a harness helper allows on every arm
    // under `resume-wait` too, a declared handback over a `red` reading included
    #[test]
    fn a_helper_allows_under_resume_wait_on_a_marked_red() {
        let s = Scratch::new("rw-helper");
        let handoff = s.at("handoff");
        std::fs::write(&handoff, "report\n").expect("handoff");
        std::fs::write(s.0.join("runs").join("k.run"), format!("pid=1 run=k handoff={}\n", handoff)).expect("record");
        let src = r#"{"session_id":"s-1","hook_event_name":"SubagentStop","stop_hook_active":false,"agent_type":"","agent_transcript_path":"/nonexistent/agent.jsonl","agent_id":"a-help","background_tasks":[{"id":"t1","type":"shell","status":"running"}]}"#;
        let f = fire(payload(src).as_ref(), &s.at("h.log"), Some(&s.reader("rh", 1)), &s.at("runs"), Wait::ResumeWait, 0, 0);
        assert_eq!(f.code, 0, "{}", s.log("h.log"));
        assert!(f.stderr.is_empty());
        want(&s.log("h.log"), "rw-helper", &["verdict=red", "wait=resume-wait", "decision=allow"]);
    }

    // spec: delegation-kit/SPEC.md §The turn-end liveness hook — case F4: `unresolved` refuses
    // ONCE, its condition being invariant under turn content; `red` and `corrupt` on the same
    // payload still refuse.
    #[test]
    fn unresolved_allows_once_the_harness_is_already_continuing() {
        let s = Scratch::new("continuing");
        let f = fire(payload(CONTINUING).as_ref(), &s.at("uc.log"), Some(&s.reader("ruc", 2)), &s.at("runs"), Wait::Refuse, 0, 0);
        assert_eq!(f.code, 0, "{}", s.log("uc.log"));
        want(&s.log("uc.log"), "unresolved-continuing", &[
            "verdict=unresolved", "records=0", "decision=allow",
        ]);
        s.record("k.run");
        for (verdict, code) in [("red", 1), ("corrupt", 2)] {
            let log = s.at(&format!("{}c.log", verdict));
            let g = fire(payload(CONTINUING).as_ref(), &log, Some(&s.reader(&format!("c{}", verdict), code)), &s.at("runs"), Wait::Refuse, 0, 0);
            assert_eq!(
                g.code, 2,
                "{} still refuses while continuing: {}", verdict, s.log(&format!("{}c.log", verdict))
            );
            want(&s.log(&format!("{}c.log", verdict)), verdict, &[
                &format!("verdict={}", verdict), "decision=refuse",
            ]);
        }
    }

    // spec: delegation-kit/SPEC.md §The turn-end liveness hook — case F3: the record set is
    // counted AFTER the reader ran: a stub that writes a record and then exits 2 reads as
    // `corrupt` over records=1, where counting first would miss the in-flight record.
    #[test]
    fn the_record_set_is_counted_after_the_reader_ran() {
        let _knobs = crate::knobenv::lock();
        let s = Scratch::new("race");
        let path = s.stub("reader-race", 2, Some((&s.at("runs/r.run"), "pid=1 run=r")));
        let stub = reader_argv(std::slice::from_ref(&path), &s.at("runs")).expect("an executable stub must resolve");
        let f = fire(payload(PAYLOAD).as_ref(), &s.at("race.log"), Some(&stub), &s.at("runs"), Wait::Refuse, 0, 0);
        assert_eq!(f.code, 2, "{}", s.log("race.log"));
        want(&s.log("race.log"), "race", &["verdict=corrupt", "records=1", "decision=refuse"]);
    }

    // spec: delegation-kit/SPEC.md §The turn-end liveness hook — the `unstarted` arm pinned: a shebang
    // naming no interpreter fails the spawn with `ENOENT` every time, and the body exits 1 over a
    // record, so a reader that somehow ran would refuse rather than allow.
    #[test]
    fn a_resolved_reader_that_cannot_start_is_unstarted_and_allows() {
        let _knobs = crate::knobenv::lock();
        let s = Scratch::new("unstarted");
        s.record("k.run");
        let path = s.script("reader-unstarted", "#!/nonexistent/interpreter\nexit 1\n");
        let reader = reader_argv(std::slice::from_ref(&path), &s.at("runs")).expect("an executable stub must resolve");
        let f = fire(payload(PAYLOAD).as_ref(), &s.at("n.log"), Some(&reader), &s.at("runs"), Wait::Refuse, 0, 0);
        let line = s.log("n.log");
        assert_eq!(f.code, 0, "an unstarted reader allows: {}", line);
        assert!(f.stderr.is_empty(), "an allowing firing must write no reason: {}", line);
        want(&line, "unstarted", &["verdict=unstarted", "live=no", "records=1", "decision=allow"]);
        let spawn = field(&line, "spawn");
        assert!(
            !spawn.is_empty() && spawn != "-",
            "an unstarted firing carries the spawn error: {}", line
        );
    }

    // spec: delegation-kit/SPEC.md §The turn-end liveness hook — case G: an OVERRIDE that resolves
    // to nothing is `unavailable`'s remaining producer once the unset knob means the default, so
    // the hook degrades and allows rather than refusing every turn end behind a mis-set knob.
    #[test]
    fn an_unresolvable_override_is_unavailable_and_allows() {
        let _knobs = crate::knobenv::lock();
        let s = Scratch::new("absent");
        s.record("k.run");
        let reader = reader_argv(&[s.at("nowhere/check.sh")], &s.at("runs"));
        assert!(reader.is_none(), "a path that is not there resolves to no reader");
        let f = fire(payload(PAYLOAD).as_ref(), &s.at("g.log"), reader.as_deref(), &s.at("runs"), Wait::Refuse, 0, 0);
        assert_eq!(f.code, 0, "{}", s.log("g.log"));
        assert!(f.stderr.is_empty());
        want(&s.log("g.log"), "absent-reader", &["verdict=unavailable", "live=no", "decision=allow"]);
    }

    // spec: delegation-kit/SPEC.md §The turn-end liveness hook — the unset knob is the DEFAULT and
    // not an absence: it resolves to the running executable, which carries the gate as a member, so
    // the argv is the binary, the gate name and the run dir.
    #[test]
    fn an_unset_knob_resolves_the_running_executable_and_the_gate_name() {
        let _knobs = crate::knobenv::lock();
        let argv = reader_argv(&[], "/run/dir").expect("the default must resolve");
        let exe = crate::proc::self_image().expect("a running test has an executable");
        assert_eq!(
            argv,
            vec![exe.display().to_string(), "check-producer-liveness".to_string(), "/run/dir".to_string()],
            "the default is the running executable spawned with the gate name and the run dir"
        );
    }

    // spec: delegation-kit/SPEC.md §The turn-end liveness hook — an override is spawned DIRECTLY
    // with the scratch dir as its only argument, so one lacking the executable bit resolves to no
    // reader rather than being run under a borrowed interpreter.
    #[test]
    fn an_override_is_spawned_with_no_interpreter_word_and_owes_its_own_bit() {
        let _knobs = crate::knobenv::lock();
        let s = Scratch::new("override-argv");
        let exec = s.stub("with-bit", 0, None);
        assert_eq!(
            reader_argv(std::slice::from_ref(&exec), "/run/dir").expect("an executable override must resolve"),
            vec![exec.clone(), "/run/dir".to_string()],
            "argv[0] is the override itself, and the run dir is its only argument"
        );

        let plain = s.at("no-bit");
        std::fs::write(&plain, "#!/usr/bin/env bash\nexit 0\n").expect("stub must be writable");
        // spec: gate-sdk/SPEC.md §check-gate-binary-fresh — off unix `is_executable` is file-ness,
        // so no file lacks the bit and this half has no premise there
        #[cfg(unix)]
        assert!(
            reader_argv(std::slice::from_ref(&plain), "/run/dir").is_none(),
            "an override without the executable bit cannot be spawned, so it resolves to no reader"
        );
        assert_eq!(
            reader_argv(&["bash".to_string(), plain.clone()], "/run/dir").expect("an interpreter on PATH resolves"),
            vec!["bash".to_string(), plain.clone(), "/run/dir".to_string()],
            "an argv may name its interpreter, and the run dir follows its last element"
        );
        assert!(
            reader_argv(&["checkwright-no-such-program".to_string()], "/run/dir").is_none(),
            "a first element naming no program on PATH resolves to no reader"
        );
    }

    // spec: delegation-kit/SPEC.md §The turn-end liveness hook — case H: an unwritable log drops
    // the line silently. The reading still decides, so the firing allows on its verdict rather
    // than on the log.
    #[test]
    fn an_unwritable_log_drops_the_line_and_decides_anyway() {
        let s = Scratch::new("unwritable");
        std::fs::write(s.at("blocker"), "not a directory\n").expect("blocker");
        let f = fire(payload(PAYLOAD).as_ref(), &s.at("blocker/probe.log"), None, &s.at("runs"), Wait::Refuse, 0, 0);
        assert_eq!(f.code, 0, "{}", s.log("blocker/probe.log"));
    }

    // spec: delegation-kit/SPEC.md §The turn-end liveness hook — case I: whitespace in a payload
    // value must not split the space-delimited line. The FIELD COUNT is the assertion, because a
    // split is invisible to a substring match.
    #[test]
    fn whitespace_in_a_payload_cannot_split_the_line() {
        let s = Scratch::new("spacey");
        let f = fire(
            payload(r#"{"session_id":"a b\tc","hook_event_name":"Subagent Stop"}"#).as_ref(),
            &s.at("i.log"),
            None,
            &s.at("runs"),
            Wait::Refuse,
            0,
            0,
        );
        let line = s.log("i.log");
        assert_eq!(f.code, 0, "{}", line);
        assert_eq!(
            line.split_whitespace().count(), FIELDS.len() + 1,
            "want one whitespace-separated field per key plus the stamp, got: {}", line
        );
    }

    // spec: delegation-kit/SPEC.md §The turn-end liveness hook — case J: an empty payload degrades
    // every payload-derived field to `-`, and the refusal is exact, because the decision reads the
    // liveness reader and no payload field.
    #[test]
    fn an_empty_payload_degrades_its_fields_and_still_decides() {
        let s = Scratch::new("empty-payload");
        s.record("k.run");
        let f = fire(None, &s.at("j.log"), Some(&s.reader("rj", 1)), &s.at("runs"), Wait::Refuse, 0, 0);
        assert_eq!(f.code, 2, "{}", s.log("j.log"));
        want(&s.log("j.log"), "empty-payload", &[
            "event=-", "session=-", "keys=-", "live=yes", "decision=refuse",
        ]);
    }

    // spec: delegation-kit/SPEC.md §The turn-end liveness hook — case K: one firing appends
    // exactly one line, so the log is a firing count as well as a record.
    #[test]
    fn one_firing_appends_exactly_one_line() {
        let s = Scratch::new("append");
        let log = s.at("k.log");
        fire(payload(PAYLOAD).as_ref(), &log, None, &s.at("runs"), Wait::Refuse, 0, 0);
        fire(payload(PAYLOAD).as_ref(), &log, None, &s.at("runs"), Wait::Refuse, 0, 0);
        assert_eq!(s.log("k.log").lines().filter(|l| !l.is_empty()).count(), 2);
    }

    // spec: delegation-kit/SPEC.md §The turn-end liveness hook — every value is one whitespace-free
    // token and an absent one is `-`, so the space-delimited line can never be split by content
    #[test]
    fn every_logged_value_is_one_token() {
        assert_eq!(sanitize("a b\tc\nd"), "a_b_c_d");
        assert_eq!(sanitize(""), "-");
        assert_eq!(sanitize("plain"), "plain");
    }

    // spec: delegation-kit/SPEC.md §The turn-end liveness hook — the record is open: a reader
    // parses by key, so the writer's field set is the table and the line is composed from it
    #[test]
    fn the_record_is_key_addressed_over_the_field_table() {
        let values = ["SubagentStop", "s1", "no", "green", "-", "0", "-", "-", "0", "-", "0", "refuse", "allow", "a,b"];
        assert_eq!(values.len(), FIELDS.len(), "the table and the row must agree");
        let dir = crate::scratch::temp(format!("cw-stop-{}", std::process::id()));
        let log = dir.join("subagent-stop-liveness.log");
        let path = log.display().to_string();
        append_record(&path, "1970-01-01T00:00:00Z", &values);
        let text = std::fs::read_to_string(&path).expect("the record must be written");
        let _ = std::fs::remove_dir_all(&dir);
        for (k, v) in FIELDS.iter().zip(values) {
            assert!(
                text.contains(&format!("{}={}", k, v)),
                "the record must carry {} by key",
                k
            );
        }
        assert!(text.starts_with("1970-01-01T00:00:00Z  event="));
    }

    // spec: delegation-kit/SPEC.md §The turn-end liveness hook — the keys value is derived from the
    // payload rather than transcribed, and an unreadable payload yields the absent token
    #[test]
    fn the_key_set_comes_from_the_payload() {
        let doc: Value =
            serde_json::from_str(r#"{"session_id":"s","hook_event_name":"SubagentStop"}"#)
                .expect("the fixture must parse");
        assert_eq!(top_level_keys(Some(&doc)), "hook_event_name,session_id");
        assert_eq!(sanitize(&top_level_keys(None)), "-");
    }
}
