// spec: context-kit/SPEC.md §The clear verdict — the reading of a session's live state, which the arm
// and the session brief share, and the arm's answer over it.
use crate::exit::{self, Fault};
use crate::hook::launches::{self, End, Kind, Launch, Unread};
use crate::hook::{self, binding, context_size, session_context};
use crate::session_state::{self as state, Line};
use crate::{evidence, proc, sessions, walk};
use serde_json::Value;
use std::path::Path;

mod worktrees;

pub const MONITORS_KNOB: &str = "CONTEXT_KIT_HANDOVER_MONITORS";
pub const STATE_COMMANDS_KNOB: &str = "CONTEXT_KIT_HANDOVER_COMMANDS";
pub const POSTURE_KNOB: &str = "CONTEXT_KIT_HANDOVER";
const TMP_KNOB: &str = "GATE_SDK_TMP_DIR";

pub const KNOBS: &[&str] = &[MONITORS_KNOB, STATE_COMMANDS_KNOB, super::handover_note::NOTES_KNOB, TMP_KNOB];

const USAGE: &str = "usage: --clear-verdict [--answered <subject>[,<subject>...]]\n  prints this session's live state and whether clearing it is safe: 0 clear yes, 1 clear no, 2 refused, 3 no answer";

// spec: context-kit/SPEC.md §The session-context hook — what a session start prints of the state, and
// whether it suggests a clear; the table validator takes the same reading
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Posture {
    Off,
    Compact,
    Clear,
}

impl Posture {
    pub fn parse(raw: &str) -> Result<Posture, String> {
        match raw {
            "off" => Ok(Posture::Off),
            "compact" => Ok(Posture::Compact),
            "clear" => Ok(Posture::Clear),
            _ => Err(format!("{} must be off|compact|clear (got '{}')", POSTURE_KNOB, raw)),
        }
    }
}

// spec: context-kit/SPEC.md §The clear verdict — the arm's own bound, a configured command's two, and
// the brief's
const LIMIT: usize = 8_000;
const BRIEF_LIMIT: usize = 4_000;
const COMMAND_LIMIT: usize = 4_000;
const COMMAND_SECS: u64 = 30;

const PRODUCER: &str = "--clear-verdict";
const TRANSCRIPT: &str = "session transcript";
const SHOWN: usize = 120;

const ASKS: &[(&str, &str)] = &[
    ("chat", "Is a direction, agreement, refusal or reason held only in this chat? File it, or record a note."),
    ("outside", "Is work of this session running that its harness did not launch: a detached process, a remote run, a timer?"),
];

#[derive(Default)]
pub struct Knobs {
    monitors: Vec<String>,
    commands: Vec<String>,
    notes: String,
    tmp: String,
}

pub fn knobs() -> Result<Knobs, String> {
    Ok(Knobs {
        monitors: walk::knob_array(MONITORS_KNOB)?,
        commands: walk::knob_array(STATE_COMMANDS_KNOB)?,
        notes: walk::knob_scalar(super::handover_note::NOTES_KNOB)?,
        tmp: walk::knob_scalar(TMP_KNOB)?,
    })
}

// spec: context-kit/SPEC.md §The clear verdict — which session is read: its id, empty where nothing
// names one, its transcript or why there is none, and whether it is one starting now, whose absent or
// undated transcript is a session that has launched nothing yet
struct Session {
    id: String,
    transcript: Result<String, String>,
    starting: bool,
}

// spec: context-kit/SPEC.md §The clear verdict — the arm reads the session whose id the harness
// exports to its shells, an agent's shells carrying their main session's; a working directory other
// than the one the harness filed the transcript under is answered by the id, which names one file
fn own_session(i: &sessions::Inputs) -> Session {
    let id = i.harness_id.clone();
    if id.is_empty() || !id.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_') {
        let why = format!("no session to read: {} is '{}'", binding::SESSION_ID_VAR, id);
        return Session { id: String::new(), transcript: Err(why), starting: false };
    }
    let here = sessions::top_level(&sessions::sessions_dir(i), &id);
    let transcript = if Path::new(&here).exists() || !i.sessions_dir.is_empty() {
        here
    } else {
        let every = format!("{}/{}/*", sessions::config_home(&i.config_home, &i.home), binding::PROJECTS_DIR);
        match &walk::glob_entries_soft(&sessions::top_level(&every, &id))[..] {
            [one] => one.clone(),
            _ => here,
        }
    };
    Session { id, transcript: Ok(transcript), starting: false }
}

fn starting_session(payload: Option<&Value>) -> Session {
    let named = |key: &str| hook::field(payload, &[key]);
    let transcript = Some(named(binding::TRANSCRIPT_PATH)).filter(|p| !p.is_empty());
    Session {
        id: named(binding::SESSION_ID),
        transcript: transcript.ok_or_else(|| "the start payload names no transcript".to_string()),
        starting: true,
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Others {
    Read,
    Counted,
}

struct Out {
    lines: Vec<Line>,
    time: String,
}

impl Out {
    fn say(&mut self, kind: &str, subject: &str, value: &str, source: &str) {
        self.lines.push(Line::new(kind, subject, value, source, &self.time));
    }

    // spec: context-kit/SPEC.md §The clear verdict — for a value whose paths are already escaped
    fn held(&mut self, kind: &str, subject: &str, value: &str, source: &str) {
        self.lines.push(Line::held(kind, subject, value, source, &self.time));
    }
}

// spec: context-kit/SPEC.md §The clear verdict — every source in turn; the facts stand in the order
// they are cut from the end of
fn read(s: &Session, k: &Knobs, others: Others, time: &str) -> Vec<Line> {
    let mut out = Out { lines: Vec::new(), time: time.to_string() };
    let launched = launched(&mut out, s);
    let transcript = s.transcript.as_deref().unwrap_or_default();
    worktrees::others(&mut out, others, transcript);
    let repo = worktrees::own(&mut out);
    context(&mut out, s);
    out.lines.extend(repo);
    let written = records(&mut out, k, &s.id, &launched.live);
    for (n, l) in launched.live.iter().enumerate() {
        launch(&mut out, k, l, &written[n]);
    }
    notes(&mut out, &k.notes, launched.began.as_deref());
    for command in &k.commands {
        configured(&mut out, command);
    }
    out.lines
}

#[derive(Default)]
struct Launched {
    live: Vec<Launch>,
    began: Option<String>,
}

fn launched(out: &mut Out, s: &Session) -> Launched {
    let mut unread = |why: &str| out.say(state::UNSURE, "transcript", why, TRANSCRIPT);
    let path = match &s.transcript {
        Ok(path) => path,
        Err(why) => {
            unread(why);
            return Launched::default();
        }
    };
    let file = match std::fs::File::open(path) {
        Ok(f) => f,
        Err(e) if s.starting && exit::names_nothing(&e) => return Launched::default(),
        Err(e) => {
            unread(&format!("it cannot be read: {}", e));
            return Launched::default();
        }
    };
    let reading = match launches::read(std::io::BufReader::with_capacity(1 << 20, file), true) {
        Ok(r) => r,
        Err(Unread::Line(n)) => {
            unread(&format!("line {} does not parse", n));
            return Launched::default();
        }
        Err(Unread::File(e)) => {
            unread(&format!("it cannot be read: {}", e));
            return Launched::default();
        }
    };
    if reading.began.is_none() && !s.starting {
        unread("it holds no dated record");
    }
    let agents = sessions::subagents_dir(path);
    let mut live = Vec::new();
    for mut l in reading.launches {
        match &l.end {
            None => live.push(l),
            Some(End::Notified(at)) if l.kind == Kind::Agent => match newest_record(&agents, &l.id) {
                Ok(Some(newest)) if newest > *at => {
                    l.at = at.clone();
                    live.push(l);
                }
                Ok(_) => {}
                Err(why) => out.say(state::UNSURE, &format!("agent {}", l.id), &why, "agent transcript"),
            },
            Some(_) => {}
        }
    }
    Launched { live, began: reading.began }
}

// spec: context-kit/SPEC.md §The clear verdict — the time of an agent's newest record; none where the
// harness kept no transcript for it, which nothing can have been written to since
fn newest_record(agents: &str, id: &str) -> Result<Option<String>, String> {
    let path = format!("{}/{}{}{}", agents, binding::CHILD_TRANSCRIPT_PREFIX, id, binding::TRANSCRIPT_SUFFIX);
    if matches!(exit::lookup(Path::new(&path)), exit::Lookup::Absent) {
        return Ok(None);
    }
    let (mut newest, mut parsed) = (None, true);
    context_size::backward(&path, |line| {
        if line.is_empty() {
            return false;
        }
        let Ok(v) = serde_json::from_slice::<Value>(line) else {
            parsed = false;
            return true;
        };
        newest = v.get(binding::RECORD_TIME).and_then(Value::as_str).map(str::to_string);
        newest.is_some()
    })?;
    if !parsed {
        return Err("its newest records do not parse, so it cannot be told to have ended".to_string());
    }
    newest.map(Some).ok_or_else(|| "its transcript holds no dated record, so it cannot be told to have ended".to_string())
}

fn clock(at: &str) -> &str {
    at.get(11..16).unwrap_or("at a time not recorded")
}

fn shown(what: &str) -> String {
    match what.char_indices().nth(SHOWN) {
        Some((end, _)) => format!("{}…", &what[..end]),
        None => what.to_string(),
    }
}

// spec: context-kit/SPEC.md §The clear verdict — an expected monitor's whole command, blanks at either
// end aside; no element is a prefix or a pattern
fn expected(monitors: &[String], l: &Launch) -> bool {
    let bare = |s: &str| s.trim_matches([' ', '\t']).to_string();
    l.kind == Kind::Monitor && monitors.iter().any(|m| bare(m) == bare(&l.what))
}

fn launch(out: &mut Out, k: &Knobs, l: &Launch, written: &[String]) {
    if expected(&k.monitors, l) {
        return out.say(state::FACT, &format!("monitor {}", l.id), &format!("expected: {}", l.what), TRANSCRIPT);
    }
    let (kind, subject) = match l.kind {
        Kind::Agent => (state::AGENT, l.id.clone()),
        Kind::Command => (state::JOB, format!("command {}", l.id)),
        Kind::Monitor => (state::JOB, format!("monitor {}", l.id)),
    };
    let mut said = vec![shown(&l.what)];
    said.extend(written.iter().map(|key| format!("record {}", key)));
    said.push(match (&l.end, l.pending) {
        (Some(_), _) => format!("notified as ended {}, its transcript written after that", clock(&l.at)),
        (None, true) => format!("called {}, no result yet", clock(&l.at)),
        (None, false) => format!("launched {}, no completion yet", clock(&l.at)),
    });
    said.retain(|s| !s.is_empty());
    out.say(kind, &subject, &said.join(", "), TRANSCRIPT);
}

fn context(out: &mut Out, s: &Session) {
    let Ok(path) = &s.transcript else { return };
    if matches!(exit::lookup(Path::new(path)), exit::Lookup::Absent) {
        return;
    }
    match context_size::newest_two(path) {
        Ok(read) => {
            if let Some(tokens) = read.first() {
                out.say(state::FACT, "session", &format!("context {} tokens", tokens), TRANSCRIPT);
            }
        }
        Err(why) => out.say(state::UNSURE, "session", &why, TRANSCRIPT),
    }
}

// spec: context-kit/SPEC.md §The clear verdict — whether a launch's command wrote `run=<key>`, the
// whole key and no longer one's head
fn wrote(l: &Launch, key: &str) -> bool {
    let part = |c: char| c.is_alphanumeric() || matches!(c, '_' | '-' | '.');
    let written = format!("run={}", key);
    l.kind != Kind::Agent
        && l.what.match_indices(&written).any(|(at, _)| {
            !l.what[..at].ends_with(part) && !l.what[at + written.len()..].starts_with(part)
        })
}

// spec: context-kit/SPEC.md §The clear verdict — every live record, and per live launch the keys of
// the records it wrote, which print on its line
fn records(out: &mut Out, k: &Knobs, id: &str, live: &[Launch]) -> Vec<Vec<String>> {
    let mut written = vec![Vec::new(); live.len()];
    let dir = walk::capture_path(&k.tmp);
    let dir = Path::new(&dir);
    if std::fs::symlink_metadata(dir).is_err_and(|e| exit::names_nothing(&e)) {
        return written;
    }
    let entries = match walk::list_dir(dir) {
        Ok(entries) => entries,
        Err(why) => {
            out.say(state::UNSURE, "records", &why, &k.tmp);
            return written;
        }
    };
    for (name, is_dir) in entries {
        let Some(stem) = name.strip_suffix(".run").filter(|_| !is_dir) else { continue };
        let (subject, source) = (format!("record {}", stem), format!("{}/{}", k.tmp, name));
        let (pid, key, session) = match evidence::lock_read(&walk::child(dir, &name)) {
            evidence::LockRead::Absent => continue,
            evidence::LockRead::Corrupt => {
                out.say(state::UNSURE, &subject, "it names no process", &source);
                continue;
            }
            evidence::LockRead::Held { pid, run_key, session, .. } => (pid, run_key, session),
        };
        match evidence::pid_alive(&pid) {
            Ok(true) => {}
            Ok(false) => continue,
            Err(_) => {
                out.say(state::UNSURE, &subject, &format!("process {} cannot be probed", pid), &source);
                continue;
            }
        }
        if let Some(n) = live.iter().position(|l| wrote(l, &key)) {
            written[n].push(key);
            continue;
        }
        match session {
            Some(s) if !id.is_empty() && s == id => {
                out.say(state::JOB, &subject, &format!("a live producer of this session, process {}", pid), &source);
            }
            Some(s) if !id.is_empty() => {
                out.say(state::FACT, &subject, &format!("a live producer of session {}", s), &source);
            }
            _ => out.say(state::UNSURE, &subject, &format!("a live producer, process {}, and no session named", pid), &source),
        }
    }
    written
}

// spec: context-kit/SPEC.md §The handover notes — a note older than the session's first record, or one
// whose age cannot be told, is a duty
fn notes(out: &mut Out, knob: &str, began: Option<&str>) {
    let text = match exit::read_optional(&walk::capture_path(knob), "notes file") {
        Ok(None) => return,
        Ok(Some(text)) => text,
        Err(e) => return out.say(state::UNSURE, "notes", &e, knob),
    };
    let parsed = state::parse(text.as_bytes());
    for (n, why) in &parsed.faults {
        out.say(state::UNSURE, "notes", &format!("line {}: {}", n, why), knob);
    }
    for mut l in parsed.lines {
        if l.kind != state::NOTE {
            out.say(state::UNSURE, "notes", &format!("a line of kind {}, not a note", l.kind), knob);
            continue;
        }
        let second = |t: &str| t.get(..19).map(str::to_string);
        let own = began.and_then(second).zip(second(&l.time)).is_some_and(|(began, at)| at >= began);
        if !own {
            l.kind = state::DUTY.to_string();
        }
        out.lines.push(l);
    }
}

// spec: context-kit/SPEC.md §The clear verdict — a configured command's lines, and one `unsure` for
// each way it failed; one naming this arm would start itself without end, so it is not started
fn configured(out: &mut Out, command: &str) {
    let words: Vec<&str> = command.split_ascii_whitespace().collect();
    let program = session_context::program_of(&words, STATE_COMMANDS_KNOB).filter(|_| !words.contains(&PRODUCER));
    let ran = match program {
        None => Err("it names no program this arm can start".to_string()),
        Some((program, args)) => {
            let (root, env) = session_context::designated();
            let env: Vec<(&str, &str)> = env.iter().map(|(n, v)| (n.as_str(), v.as_str())).collect();
            proc::run_bounded_capture(&program, args, COMMAND_SECS, &env, root.as_deref().map(Path::new))
        }
    };
    let (lines, unsure) = judged(ran);
    out.lines.extend(lines);
    for why in unsure {
        out.say(state::UNSURE, "command", &why, command);
    }
}

fn judged(ran: Result<Option<(i32, Vec<u8>)>, String>) -> (Vec<Line>, Vec<String>) {
    let mut unsure = Vec::new();
    let printed = match ran {
        Err(why) => {
            unsure.push(why);
            Vec::new()
        }
        Ok(None) => {
            unsure.push(format!("it ran past {} seconds", COMMAND_SECS));
            Vec::new()
        }
        Ok(Some((code, printed))) => {
            if code != 0 {
                unsure.push(format!("it exited {}", code));
            }
            if printed.len() > COMMAND_LIMIT {
                unsure.push(format!("it printed {} bytes, more than {}", printed.len(), COMMAND_LIMIT));
            }
            if printed.is_empty() {
                unsure.push("it printed nothing".to_string());
            }
            printed
        }
    };
    let whole = match printed.get(..COMMAND_LIMIT) {
        Some(head) if printed.len() > COMMAND_LIMIT => head.iter().rposition(|b| *b == b'\n').map_or(0, |n| n + 1),
        _ => printed.len(),
    };
    let parsed = state::parse(&printed[..whole]);
    unsure.extend(parsed.faults.iter().map(|(n, why)| format!("line {}: {}", n, why)));
    if parsed.lines.iter().any(|l| l.kind == state::CLEAR) {
        unsure.push("it printed a clear line".to_string());
    }
    (parsed.lines.into_iter().filter(|l| l.kind != state::CLEAR).collect(), unsure)
}

fn answered(args: &[String]) -> Result<Vec<String>, Fault> {
    match args {
        [] => Ok(Vec::new()),
        [flag, subjects] if flag == "--answered" => Ok(subjects.split(',').map(str::to_string).collect()),
        _ => Err(Fault::usage(USAGE)),
    }
}

struct Printed {
    text: String,
    yes: bool,
}

// spec: context-kit/SPEC.md §The clear verdict — the lines cut to the room the answer leaves, the
// answer read over what prints
fn print(lines: &[Line], answered: &[String], time: &str) -> Printed {
    let mut room = LIMIT;
    loop {
        let kept = state::cut(lines.to_vec(), room, PRODUCER, time);
        let answer = state::answer(&kept, answered, "session", time);
        let text = state::render(&kept) + &answer.line.render();
        if text.len() <= LIMIT || room == 0 {
            return Printed { text, yes: answer.yes };
        }
        room = room.saturating_sub(text.len() - LIMIT);
    }
}

fn verdict(args: &[String]) -> Result<Printed, Fault> {
    let answered = answered(args)?;
    let k = knobs().map_err(Fault::refused)?;
    let session = own_session(&super::session_id::inputs().map_err(Fault::tool)?);
    let time = hook::utc_stamp(super::kpi::now_epoch());
    let mut lines = read(&session, &k, Others::Read, &time);
    let asks = ASKS.iter().map(|(subject, value)| Line::new(state::ASK, subject, value, "session", &time));
    lines.splice(..0, asks);
    if let Some(a) = answered.iter().find(|a| !lines.iter().any(|l| l.kind == state::ASK && l.subject == **a)) {
        return Err(Fault::refused(format!("--answered names '{}', and no question carries that subject", a)));
    }
    Ok(print(&lines, &answered, &time))
}

// spec: context-kit/SPEC.md §The session-context hook — the reading a session start prints: no
// question, no answer, the other worktrees counted alone
pub fn for_brief(k: &Knobs, payload: Option<&Value>) -> String {
    let time = hook::utc_stamp(super::kpi::now_epoch());
    let mut lines = read(&starting_session(payload), k, Others::Counted, &time);
    lines.retain(|l| l.kind != state::ASK);
    state::render(&state::cut(lines, BRIEF_LIMIT, "session-context", &time))
}

pub fn run(args: &[String]) -> i32 {
    use std::io::Write;
    let result = verdict(args).and_then(|p| {
        let mut to = std::io::stdout().lock();
        to.write_all(p.text.as_bytes())
            .and_then(|()| to.flush())
            .map_err(|e| Fault::tool(format!("the answer could not be printed: {}", e)))?;
        Ok(i32::from(!p.yes))
    });
    exit::finish("clear-verdict", result)
}

#[cfg(test)]
mod tests {
    use super::*;

    const TIME: &str = "2026-01-31T14:05:09Z";
    const FACT: &str = "fact\ta\tb\tc\t2026-01-31T14:05:09Z\n";

    fn launch(kind: Kind, what: &str) -> Launch {
        let (id, at) = ("t1".to_string(), "2026-01-31T14:01:00.000Z".to_string());
        Launch { kind, id, what: what.to_string(), at, pending: false, end: None, named: false }
    }

    // spec: context-kit/SPEC.md §The clear verdict — each way a configured command fails leaves a cause,
    // and its well-formed lines stand beside it
    #[test]
    fn each_command_failure_is_named_beside_the_lines_that_read() {
        let causes = |ran| {
            let (lines, unsure) = judged(ran);
            (lines.len(), unsure.join("; "))
        };
        let printed = |code, out: &str| causes(Ok(Some((code, out.as_bytes().to_vec()))));
        assert_eq!(printed(0, FACT), (1, String::new()));
        assert_eq!(printed(3, FACT), (1, "it exited 3".to_string()));
        assert_eq!(printed(0, ""), (0, "it printed nothing".to_string()));
        assert_eq!(causes(Ok(None)), (0, "it ran past 30 seconds".to_string()));
        assert_eq!(causes(Err("it cannot start".to_string())), (0, "it cannot start".to_string()));
        let (lines, cause) = printed(0, &format!("{}clear\tyes\t-\tc\t{}\nbroken\n", FACT, TIME));
        assert_eq!(lines, 1);
        assert!(cause.contains("line 3: ") && cause.contains("a clear line"), "{}", cause);
        let (lines, cause) = printed(0, &FACT.repeat(200));
        assert_eq!((lines, cause.as_str()), (COMMAND_LIMIT / FACT.len(), "it printed 6400 bytes, more than 4000"));
    }

    #[test]
    fn a_record_belongs_to_the_launch_whose_command_wrote_its_whole_key() {
        let by = |what: &str| wrote(&launch(Kind::Command, what), "own");
        assert!(by("echo \"pid=$! run=own\" > own.run") && by("run=own"));
        assert!(!by("run=own-later") && !by("dry-run=own") && !by("run=o"));
        assert!(!wrote(&launch(Kind::Agent, "run=own"), "own"));
    }

    #[test]
    fn an_expected_monitor_is_its_whole_command_and_no_other_launch() {
        let listed = [" tools/watch --all".to_string()];
        assert!(expected(&listed, &launch(Kind::Monitor, "tools/watch --all\t")));
        assert!(!expected(&listed, &launch(Kind::Monitor, "tools/watch --all --more")));
        assert!(!expected(&listed, &launch(Kind::Command, "tools/watch --all")));
    }

    #[test]
    fn the_whole_answer_stays_within_its_limit_and_blocking_lines_never_go_unsaid() {
        let many = |kind: &str| -> Vec<Line> {
            (0..200).map(|n| Line::new(kind, &format!("s{}", n), &"v".repeat(80), "git", TIME)).collect()
        };
        let facts = print(&many(state::FACT), &[], TIME);
        assert!(facts.yes && facts.text.len() <= LIMIT && facts.text.contains("\nfact\tcut\t"));
        let jobs = print(&many(state::JOB), &[], TIME);
        assert!(!jobs.yes && jobs.text.len() <= LIMIT && jobs.text.contains("\nunsure\tcut\t"));
    }

    #[test]
    fn a_session_no_one_named_is_not_read() {
        for id in ["", "../escape"] {
            let i = sessions::Inputs {
                session_id: String::new(),
                harness_id: id.to_string(),
                child: String::new(),
                sessions_dir: String::new(),
                config_home: String::new(),
                home: String::new(),
                here: String::new(),
            };
            assert!(own_session(&i).transcript.is_err(), "{:?}", id);
        }
    }
}
