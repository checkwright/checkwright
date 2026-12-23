// spec: delegation-kit/SPEC.md §The context-size check — the context reading both halves share, and
// the before-tool-call member that advises a dispatched agent past the hand-off size.
use crate::emit::stage_economics::{self, Tokens};
use crate::hook::{self, binding};
use serde_json::Value;
use std::collections::HashSet;

pub const NAME: &str = "context-size-advisory";
pub const KNOB: &str = "DELEGATION_KIT_CONTEXT_HANDOFF";
pub const BANDS_KNOB: &str = "DELEGATION_KIT_CONTEXT_HANDOFF_BANDS";

// spec: delegation-kit/SPEC.md §The context-size check — the tail read's bound: a chunk at a time,
// never past the window, whatever the transcript's length
const CHUNK: u64 = 64 * 1024;
pub(crate) const WINDOW: u64 = 4 * 1024 * 1024;

// spec: delegation-kit/SPEC.md §The context-size check — one assistant record's reading, the line
// it sits on, the context it carries and its usage counts
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Reading {
    pub line: usize,
    pub context: u64,
    pub tokens: Tokens,
}

// spec: delegation-kit/SPEC.md §The context-size check — the reading, fed lines newest first: a
// message id's first line met is its last, every later one is dropped, and an all-zero or
// unparseable record reads nothing
#[derive(Default)]
pub struct Backward {
    seen: HashSet<String>,
}

impl Backward {
    pub fn read(&mut self, line: usize, text: &str) -> Option<Reading> {
        let r = stage_economics::record(text)?;
        if !self.seen.insert(r.id) || r.tokens == Tokens::default() {
            return None;
        }
        let t = r.tokens;
        Some(Reading { line, context: t.input + t.cache_write() + t.cache_read, tokens: t })
    }
}

// spec: delegation-kit/SPEC.md §The context-size check — a whole transcript's readings, oldest first
pub fn readings(body: &str) -> Vec<Reading> {
    let mut back = Backward::default();
    let lines: Vec<&str> = body.lines().collect();
    let mut out: Vec<Reading> = lines.iter().enumerate().rev().filter_map(|(n, l)| back.read(n, l)).collect();
    out.reverse();
    out
}

// spec: delegation-kit/SPEC.md §The context-size check — the size, `None` when the knob is empty; a
// carried `--knobs` fault or a refused read is the error the loud advisory names; the kit's table
// validator has refused a value that is no positive integer before this read, so it only parses
pub(crate) fn size() -> Result<Option<u64>, String> {
    if let Some(fault) = hook::knob_fault() {
        return Err(fault);
    }
    let v = crate::walk::knob_scalar(KNOB)?;
    if v.is_empty() {
        return Ok(None);
    }
    count(KNOB, &v).map(Some)
}

// spec: delegation-kit/SPEC.md §The context-size check — the size and the bands per size, the bands
// read once the size is set; `None` while the size is empty
pub(crate) fn config() -> Result<Option<(u64, u64)>, String> {
    let Some(size) = size()? else { return Ok(None) };
    count(BANDS_KNOB, &crate::walk::knob_scalar(BANDS_KNOB)?).map(|bands| Some((size, bands)))
}

fn count(knob: &str, v: &str) -> Result<u64, String> {
    v.parse().map_err(|e| format!("{} reads '{}' as no count: {}", knob, v, e))
}

// spec: delegation-kit/SPEC.md §The context-size check — band 0 below the size, band 1 from it, and
// one more band per further `1/bands` of it, counted exactly
pub fn band(context: u64, size: u64, bands: u64) -> u128 {
    if context < size {
        return 0;
    }
    u128::from(context - size) * u128::from(bands) / u128::from(size) + 1
}

// spec: delegation-kit/SPEC.md §The context-size check — the two newest readings' contexts, newest
// first, read backward from the tail a chunk at a time and never past the window
pub(crate) fn newest_two(path: &str) -> Result<Vec<u64>, String> {
    if path.is_empty() {
        return Err("the payload names no transcript".to_string());
    }
    let (mut back, mut found) = (Backward::default(), Vec::new());
    backward(path, |line| {
        found.extend(back.read(0, &String::from_utf8_lossy(line)).map(|r| r.context));
        found.len() == 2
    })?;
    Ok(found)
}

// spec: delegation-kit/SPEC.md §The context-size check — a transcript's lines from its tail, newest
// first, until the reader has its answer or the window ends
pub(crate) fn backward(path: &str, mut answered: impl FnMut(&[u8]) -> bool) -> Result<(), String> {
    use std::io::{Read, Seek, SeekFrom};
    let fault = |e: std::io::Error| format!("cannot read the transcript {}: {}", path, e);
    let mut f = std::fs::File::open(path).map_err(fault)?;
    let len = f.metadata().map_err(fault)?.len();
    let floor = len.saturating_sub(WINDOW);
    let (mut pos, mut carry) = (len, Vec::new());
    while pos > floor {
        let start = pos.saturating_sub(CHUNK).max(floor);
        let mut buf = vec![0u8; (pos - start) as usize];
        f.seek(SeekFrom::Start(start)).map_err(fault)?;
        f.read_exact(&mut buf).map_err(fault)?;
        buf.extend_from_slice(&carry);
        pos = start;
        let cut = match (pos, buf.iter().position(|&b| b == b'\n')) {
            (0, _) => 0,
            (_, Some(i)) => i + 1,
            (_, None) => {
                carry = buf;
                continue;
            }
        };
        for line in buf[cut..].split(|&b| b == b'\n').rev() {
            if answered(line) {
                return Ok(());
            }
        }
        carry = buf[..cut.saturating_sub(1)].to_vec();
    }
    Ok(())
}

fn advisory(context: u64, size: u64) -> String {
    format!(
        "{}: this agent's context is {} tokens, past the hand-off size of {} that {} sets. Finish the \
         step in hand, land its findings in your journal, and hand back; your dispatcher re-dispatches \
         what remains.",
        NAME, context, size, KNOB
    )
}

// spec: delegation-kit/SPEC.md §The context-size check — what the advisory decides, off the two
// newest contexts: it speaks at the newest record's band crossing and is silent otherwise
pub fn crossed(contexts: &[u64], size: u64, bands: u64) -> Option<u64> {
    let now = *contexts.first()?;
    let before = contexts.get(1).map_or(0, |c| band(*c, size, bands));
    (band(now, size, bands) > before).then_some(now)
}

// spec: delegation-kit/SPEC.md §The context-size check — what a call gets: nothing, the advisory, or
// the loud notice naming what went unchecked
#[derive(Debug, PartialEq)]
pub enum Said {
    Silent,
    Advise(String),
    Unchecked(String),
}

// spec: delegation-kit/SPEC.md §The context-size check — a carried `--knobs` fault is named first,
// whoever calls, as every tree-free member routes it; the agent's own transcript is read, never the
// session's the payload's transcript path names
pub fn decide(payload: Option<&Value>) -> Said {
    if let Some(fault) = hook::knob_fault() {
        return Said::Unchecked(format!("{}, so no context was checked", fault));
    }
    let Some(child) = payload.and_then(binding::child_id) else {
        return Said::Silent;
    };
    let (size, bands) = match config() {
        Ok(Some(c)) => c,
        Ok(None) => return Said::Silent,
        Err(e) => return Said::Unchecked(format!("{}, so this agent's context was not checked", e)),
    };
    let unchecked = |why: &str| {
        Said::Unchecked(format!(
            "{}, so this agent's context was not checked against the hand-off size of {} ({})",
            why, size, KNOB
        ))
    };
    let own = payload.and_then(|p| binding::child_transcript(p, child)).unwrap_or_default();
    match newest_two(&own) {
        Err(e) => unchecked(&e),
        Ok(c) if c.is_empty() => unchecked("the transcript holds no usage record within the read window"),
        Ok(c) => crossed(&c, size, bands).map_or(Said::Silent, |now| Said::Advise(advisory(now, size))),
    }
}

pub fn run(payload: Option<&Value>) -> i32 {
    match decide(payload) {
        Said::Silent => 0,
        Said::Advise(text) => hook::advise(&text),
        Said::Unchecked(reason) => hook::decline(NAME, &reason, payload),
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    pub(crate) fn assistant(id: &str, input: u64, cache_write: u64, cache_read: u64, output: u64) -> String {
        format!(
            r#"{{"type":"assistant","timestamp":"2026-01-02T03:04:05.000Z","message":{{"id":"{}","model":"m","usage":{{"input_tokens":{},"cache_creation_input_tokens":{},"cache_read_input_tokens":{},"output_tokens":{}}}}}}}"#,
            id, input, cache_write, cache_read, output
        )
    }

    fn tool_result() -> String {
        r#"{"type":"user","message":{"content":"x"}}"#.to_string()
    }

    // spec: delegation-kit/SPEC.md §The context-size check — a streamed id counts once, at its last
    // line; an all-zero record and an unparseable line read nothing
    #[test]
    fn the_reading_dedups_skips_zero_and_skips_garbage() {
        let body = [
            assistant("a", 10, 20, 30, 1),
            assistant("a", 10, 20, 30, 7),
            "{not json".to_string(),
            assistant("z", 0, 0, 0, 0),
            tool_result(),
            assistant("b", 5, 0, 100, 2),
        ]
        .join("\n");
        let r = readings(&body);
        assert_eq!(r.len(), 2, "{:?}", r);
        assert_eq!((r[0].line, r[0].context, r[0].tokens.output), (1, 60, 7));
        assert_eq!((r[1].line, r[1].context), (5, 105));
    }

    // spec: delegation-kit/SPEC.md §The context-size check — the bands: the size, then each `1/bands`
    // of it, a quarter at the default
    #[test]
    fn a_band_is_the_size_then_each_further_share_past_it() {
        let at = [99, 100, 124, 125, 149, 150, 200];
        assert_eq!(at.map(|c| band(c, 100, 4)), [0, 1, 1, 2, 2, 3, 5]);
        assert_eq!(at.map(|c| band(c, 100, 2)), [0, 1, 1, 1, 1, 2, 3]);
        assert_eq!(at.map(|c| band(c, 100, 1)), [0, 1, 1, 1, 1, 1, 2]);
        assert_eq!(band(u64::MAX, u64::MAX, u64::MAX), 1);
        assert_eq!(band(u64::MAX, 1, u64::MAX), u128::from(u64::MAX - 1) * u128::from(u64::MAX) + 1);
        assert_eq!(crossed(&[u64::MAX, u64::MAX - 1], 1, u64::MAX), Some(u64::MAX));
        assert_eq!(crossed(&[u64::MAX - 1, u64::MAX - 2], 1, u64::MAX), Some(u64::MAX - 1));
        assert_eq!(crossed(&[100, 99], 100, 4), Some(100));
        assert_eq!(crossed(&[100], 100, 4), Some(100));
        assert_eq!(crossed(&[124, 100], 100, 4), None);
        assert_eq!(crossed(&[125, 124], 100, 4), Some(125));
        assert_eq!(crossed(&[99, 130], 100, 4), None);
        assert_eq!(crossed(&[], 100, 4), None);
        assert_eq!(crossed(&[130, 120], 100, 2), None);
        assert_eq!(crossed(&[155, 140], 100, 2), Some(155));
    }

    struct Fixture {
        dir: crate::scratch::Scratch,
    }

    impl Fixture {
        fn new(tag: &str) -> Fixture {
            let dir = crate::scratch::temp(format!("ctx-size-{}-{}", tag, std::process::id()));
            let _ = std::fs::remove_dir_all(&dir);
            std::fs::create_dir_all(&dir).expect("cannot make the fixture dir");
            Fixture { dir }
        }

        // comment-tier-exempt: the agent's own transcript where the harness lays it out, beside a
        // session transcript past every size these cases set, so reading the session's reds them
        fn transcript(&self, lines: &[String]) -> String {
            let sub = crate::walk::child(&crate::walk::child(&self.dir, "session"), binding::SUBAGENTS_DIR);
            std::fs::create_dir_all(&sub).expect("cannot make the subagents dir");
            std::fs::write(self.dir.join("session.jsonl"), format!("{}\n", assistant("parent", 0, 0, PARENT, 1)))
                .expect("cannot write the session transcript");
            let p = crate::walk::child(&sub, "agent-abc.jsonl");
            std::fs::write(&p, lines.iter().map(|l| format!("{}\n", l)).collect::<String>())
                .expect("cannot write the transcript");
            p.display().to_string()
        }
    }

    const PARENT: u64 = 120_081;

    // spec: delegation-kit/SPEC.md §The context-size check — a child's payload as the harness sends
    // it: its transcript path names the session's transcript, two directories above the child's own
    fn payload(agent: bool, own: &str) -> Value {
        let session = std::path::Path::new(own)
            .parent()
            .and_then(std::path::Path::parent)
            .map(|d| d.with_extension("jsonl").display().to_string())
            .unwrap_or_default();
        let mut v = serde_json::json!({"hook_event_name": "PreToolUse", "transcript_path": session});
        if agent {
            v["agent_id"] = Value::String("abc".to_string());
        }
        v
    }

    // spec: delegation-kit/SPEC.md §The context-size check — silent on a top-level payload, with the
    // size empty and below the size; advising at the crossing and a quarter past, silent between, and
    // again on a re-crossing after a compaction
    #[test]
    fn the_hook_advises_at_each_band_crossing_and_is_silent_otherwise() {
        let fx = Fixture::new("bands");
        let below = fx.transcript(&[assistant("a", 1, 0, 50, 1), tool_result()]);
        let m = hook::Marked::new("ctx-size", Some(&format!("{} = 100\n", KNOB)));
        assert_eq!(newest_two(&below), Ok(vec![51]));
        assert_eq!(decide(Some(&payload(false, &below))), Said::Silent);
        assert_eq!(decide(Some(&payload(true, &below))), Said::Silent);
        let cases: &[(&[u64], Option<u64>)] = &[
            (&[90, 101], Some(101)),
            (&[101, 120], None),
            (&[120, 126], Some(126)),
            (&[126, 30, 110], Some(110)),
        ];
        for (seq, want) in cases {
            let lines: Vec<String> =
                seq.iter().enumerate().map(|(i, c)| assistant(&format!("m{}", i), 0, 0, *c, 1)).collect();
            let p = fx.transcript(&lines);
            let said = decide(Some(&payload(true, &p)));
            match want {
                Some(now) => assert_eq!(said, Said::Advise(advisory(*now, 100)), "{:?}", seq),
                None => assert_eq!(said, Said::Silent, "{:?}", seq),
            }
            assert_eq!(decide(Some(&payload(false, &p))), Said::Silent, "{:?}", seq);
        }
        m.set(BANDS_KNOB, "2");
        for (seq, want) in [([120u64, 130], None), ([140, 155], Some(155u64))] {
            let lines: Vec<String> =
                seq.iter().enumerate().map(|(i, c)| assistant(&format!("m{}", i), 0, 0, *c, 1)).collect();
            let p = fx.transcript(&lines);
            let said = decide(Some(&payload(true, &p)));
            match want {
                Some(now) => assert_eq!(said, Said::Advise(advisory(now, 100)), "{:?} at two bands", seq),
                None => assert_eq!(said, Said::Silent, "{:?} at two bands", seq),
            }
        }
        let p = fx.transcript(&[assistant("a", 0, 0, 500, 1)]);
        for bad in ["0", "", "1.5"] {
            m.set(BANDS_KNOB, bad);
            assert!(config().is_err_and(|e| e.contains(BANDS_KNOB)), "'{}' must be refused naming the knob", bad);
            let Said::Unchecked(why) = decide(Some(&payload(true, &p))) else { panic!("'{}' was not loud", bad) };
            assert!(why.contains(BANDS_KNOB), "{}", why);
        }
        m.set(BANDS_KNOB, "4");
        m.set(KNOB, "");
        assert_eq!(decide(Some(&payload(true, &p))), Said::Silent, "an empty size must be off");
    }

    // spec: delegation-kit/SPEC.md §The context-size check — the advisory names the context, the size
    // and the knob, and the next step
    #[test]
    fn the_advisory_names_the_context_the_size_the_knob_and_the_step() {
        let text = advisory(126, 100);
        for part in ["126 tokens", "size of 100", KNOB, "Finish the step in hand", "hand back"] {
            assert!(text.contains(part), "{}", text);
        }
    }

    // spec: delegation-kit/SPEC.md §The context-size check — an absent transcript and a refused knob
    // read are each loud, never a block
    #[test]
    fn an_absent_transcript_and_a_refused_knob_are_loud() {
        let m = hook::Marked::new("ctx-size-loud", Some(&format!("{} = 100\n", KNOB)));
        let fx = Fixture::new("loud");
        let missing = fx.transcript(&[]);
        std::fs::remove_file(&missing).expect("the agent's own transcript must be removable");
        assert!(newest_two(&missing).is_err_and(|e| e.contains("cannot read the transcript")));
        assert!(newest_two("").is_err_and(|e| e.contains("names no transcript")));
        let loud = |p: &Value| match decide(Some(p)) {
            Said::Unchecked(r) => r,
            other => panic!("not loud: {:?}", other),
        };
        let absent = loud(&payload(true, &missing));
        assert!(absent.contains("cannot read the transcript") && absent.contains("size of 100"), "{}", absent);
        let bare = serde_json::json!({"hook_event_name": "PreToolUse", "agent_id": "abc"});
        assert!(loud(&bare).contains("names no transcript"));
        let empty = fx.transcript(&[r#"{"type":"user"}"#.to_string()]);
        assert!(loud(&payload(true, &empty)).contains("no usage record"));
        assert_eq!(run(Some(&payload(true, &missing))), 0, "a loud notice blocks nothing");
        m.set(KNOB, "0");
        assert!(size().is_err(), "a zero size must be refused");
        m.carry("--knobs names a relative path: rel.knobs, and takes an absolute file only");
        for agent in [true, false] {
            let fault = loud(&payload(agent, &missing));
            assert!(fault.starts_with("--knobs") && fault.contains("no context was checked"), "{}", fault);
        }
    }

    // spec: delegation-kit/SPEC.md §The context-size check — the agent's own transcript is read through
    // each route the payload offers, never the session's: a fresh agent below the size under a session
    // past it is silent, and one whose own transcript is absent is loud, never advised off the session
    #[test]
    fn the_agents_own_transcript_is_read_never_the_sessions() {
        let _m = hook::Marked::new("ctx-size-own", Some(&format!("{} = 100\n", KNOB)));
        let fx = Fixture::new("own");
        let fresh = fx.transcript(&[assistant("a", 0, 0, 24, 1), tool_result()]);
        assert_eq!(decide(Some(&payload(true, &fresh))), Said::Silent, "the session's context was read as the agent's");
        let crossing = fx.transcript(&[assistant("a", 0, 0, 90, 1), assistant("b", 0, 0, 110, 1)]);
        let session = payload(true, &crossing)[binding::TRANSCRIPT_PATH].as_str().expect("named").to_string();
        assert_eq!(newest_two(&session), Ok(vec![PARENT]), "the session transcript must sit past the size");
        let advised = Said::Advise(advisory(110, 100));
        assert_eq!(decide(Some(&payload(true, &crossing))), advised, "the derived child name");
        let mut keyed = payload(true, &crossing);
        keyed[binding::TRANSCRIPT_PATH] = Value::from(crossing.as_str());
        assert_eq!(decide(Some(&keyed)), advised, "a transcript path already the agent's");
        let elsewhere = crate::walk::child(&fx.dir, "elsewhere.jsonl");
        std::fs::write(&elsewhere, format!("{}\n", assistant("e", 0, 0, 130, 1))).expect("cannot write the transcript");
        let mut named = payload(true, &crossing);
        named[binding::CHILD_TRANSCRIPT] = Value::from(elsewhere.display().to_string());
        assert_eq!(decide(Some(&named)), Said::Advise(advisory(130, 100)), "the child transcript key");
        std::fs::remove_file(&crossing).expect("the agent's own transcript must be removable");
        let Said::Unchecked(why) = decide(Some(&payload(true, &crossing))) else {
            panic!("an absent own transcript must be loud, never read off the session's")
        };
        assert!(why.contains(&crossing), "{}", why);
    }

    // spec: delegation-kit/SPEC.md §The context-size check — a child transcript key naming a missing
    // file is loud and allows the call, never read off the session's transcript beside it
    #[test]
    fn a_child_transcript_key_naming_a_missing_file_is_loud_and_allows() {
        let _m = hook::Marked::new("ctx-size-key-missing", Some(&format!("{} = 100\n", KNOB)));
        let fx = Fixture::new("key-missing");
        let own = fx.transcript(&[assistant("a", 0, 0, 24, 1)]);
        let gone = crate::walk::child(&fx.dir, "gone.jsonl").display().to_string();
        let mut named = payload(true, &own);
        named[binding::CHILD_TRANSCRIPT] = Value::from(gone.as_str());
        let Said::Unchecked(why) = decide(Some(&named)) else {
            panic!("a missing child transcript must be loud")
        };
        assert!(why.contains("cannot read the transcript") && why.contains(&gone) && why.contains("size of 100"), "{}", why);
        assert_eq!(run(Some(&named)), 0, "a loud notice blocks nothing");
    }

    // spec: delegation-kit/SPEC.md §The context-size check — a line split across chunks is read whole,
    // and a transcript padded past the window reads nothing beyond it
    #[test]
    fn the_tail_read_joins_chunks_and_stops_at_the_window() {
        let fx = Fixture::new("window");
        let pad = format!(r#"{{"type":"user","pad":"{}"}}"#, "x".repeat(CHUNK as usize + 17));
        let p = fx.transcript(&[assistant("old", 0, 0, 7, 1), pad.clone(), assistant("new", 0, 0, 9, 1), pad.clone()]);
        assert_eq!(newest_two(&p), Ok(vec![9, 7]));
        let mut lines = vec![assistant("far", 0, 0, 5, 1)];
        lines.extend(std::iter::repeat_n(pad, (WINDOW / CHUNK) as usize + 2));
        let q = fx.transcript(&lines);
        assert_eq!(newest_two(&q), Ok(vec![]), "a record past the window was read");
    }
}
