// spec: drift-kit/SPEC.md §The typed-turn census — where each turn the harness marks as a person's
// stands in its transcript, and how many records were not counted and why; never what one says.
// spec: gate-sdk/SPEC.md §The non-gate arm — an arm table member because it reads consumer knobs,
// and `Arm::Emit` because exit is 0 bar a refusal, so no `1` is load-bearing.
use super::compaction_census::{keys, read, Read};
use super::failure_census::body;
use super::period::{self, Period, SINCE};
use crate::exit::Fault;
use crate::sessions::{turns, Scan, Sender, Turn};
use std::collections::HashMap;

pub const KNOBS: &[&str] = &["DRIFT_KIT_SESSIONS_DIR"];

pub const USAGE: &str = "usage: --emit typed-turns [--since <date>] [--all | transcript.jsonl | session8]\n  \
     --since: the turns on or after a UTC date, YYYY-MM-DD\n  \
     session8: an eight-character session id, read with its children's transcripts\n  --all: \
     every transcript under DRIFT_KIT_SESSIONS_DIR, its counts alone\n  bare: a top-level session's own \
     transcript and its children's; a delegated session must pass the operand";

const NAME: &str = "typed-turns";

#[derive(Default)]
struct Census {
    transcripts: usize,
    unmarked: usize,
    typed: usize,
    undated: usize,
    other: usize,
    unnamed: usize,
    command: usize,
    unsigned: usize,
    repeated: usize,
    seen: HashMap<String, usize>,
    lines: String,
}

impl Census {
    // spec: drift-kit/SPEC.md §The typed-turn census — the mark is asked of the whole transcript, before the cut
    fn take(&mut self, transcript: &str, found: Vec<Turn>, period: &Period) {
        let at = self.transcripts;
        self.transcripts += 1;
        self.unmarked += usize::from(!found.iter().any(|t| t.sender.is_marked()));
        let (session, agent) = keys(transcript);
        for t in found {
            let day = period::day(t.time.as_deref());
            if day.as_deref().is_some_and(|d| !period.holds(d)) {
                continue;
            }
            if t.uuid.is_some_and(|u| *self.seen.entry(u).or_insert(at) != at) {
                self.repeated += 1;
                continue;
            }
            let placed = day.is_some() || period.is_open();
            match t.sender {
                Sender::Unnamed => self.unnamed += 1,
                Sender::Person if !placed => self.undated += 1,
                _ if !placed => {}
                Sender::Person => {
                    self.typed += 1;
                    let time = t.time.as_deref().unwrap_or("-");
                    self.lines.push_str(&format!("{} {} {} line={}\n", session, agent, time, t.line));
                }
                Sender::Other => self.other += 1,
                Sender::Command => self.command += 1,
                Sender::Unmarked => self.unsigned += 1,
            }
        }
    }

    // spec: drift-kit/SPEC.md §The typed-turn census — No mark is not no turn: `-` where no transcript
    // read carries one, and where no typed turn is counted beside a kind the binding does not name
    fn closing(&self) -> String {
        let unknown = self.unmarked == self.transcripts || (self.typed == 0 && self.unnamed > 0);
        let typed = if unknown { "-".to_string() } else { self.typed.to_string() };
        let mut out = vec![
            format!("{} turn(s) in {} transcript(s)", typed, self.transcripts),
            format!(
                "not counted: {} of another origin, {} slash or shell command(s), {} with no origin mark",
                self.other, self.command, self.unsigned
            ),
        ];
        for (n, what) in [
            (self.unnamed, "record(s) of an origin kind this arm does not know, so a turn typed among them is unknown"),
            (self.unmarked, "transcript(s) where the harness marked no origin, so a turn typed there is unknown"),
            (self.undated, "typed turn(s) left out, with no readable time"),
            (self.repeated, "record(s) passed over, each counted in another transcript"),
        ] {
            if n > 0 {
                out.push(format!("{} {}", n, what));
            }
        }
        out.iter().map(|l| format!("{}: {}\n", NAME, l)).collect()
    }
}

fn census(scan: &Scan, all: bool, period: &Period) -> Result<String, Fault> {
    let mut census = Census::default();
    for t in &scan.transcripts {
        census.take(t, turns(&body(t)?), period);
    }
    let mut out = if all { String::new() } else { std::mem::take(&mut census.lines) };
    out.push_str(&census.closing());
    out.extend(scan.left_out().map(|l| format!("{}: {}\n", NAME, l)));
    Ok(out)
}

pub fn emit(args: &[String]) -> Result<String, Fault> {
    let (period, operand) =
        period::take(args, &[SINCE]).map_err(|why| Fault::usage(format!("{}: {}\n{}", NAME, why, USAGE)))?;
    match read(NAME, USAGE, &operand)? {
        Read::Transcripts(scan, all) => {
            let mut out = census(&scan, all, &period)?;
            if all {
                if let Some(notice) = super::overhead_meter::no_sessions_dir(&super::overhead_meter::inputs()?) {
                    out.push_str(&format!("{}: {}\n", NAME, notice));
                }
            }
            Ok(out)
        }
        Read::Report(r) => Ok(r),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::hook::binding::ORIGINS_OTHER;
    use serde_json::{json, Value};

    const WORD: &str = "periwinkle";
    const TOP: &str = "/s/11112222-0000.jsonl";

    fn signed(mut v: Value, origin: Option<&str>, time: Option<&str>) -> Value {
        if let Some(kind) = origin {
            let holder = if v["type"] == "user" { &mut v } else { &mut v["attachment"] };
            holder["origin"] = json!({"kind": kind});
        }
        if let Some(t) = time {
            v["timestamp"] = json!(t);
        }
        v
    }

    fn user(origin: Option<&str>, text: &str, time: Option<&str>) -> Value {
        signed(json!({"type": "user", "message": {"role": "user", "content": text}}), origin, time)
    }

    fn queued(origin: Option<&str>, text: &str, time: Option<&str>) -> Value {
        signed(json!({"type": "attachment", "attachment": {"type": "queued_command", "prompt": text}}), origin, time)
    }

    fn run(transcripts: &[(&str, Vec<Value>)], since: Option<&str>) -> String {
        let period = Period { since: since.map(str::to_string), until: None };
        let mut c = Census::default();
        for (path, records) in transcripts {
            let text: String = records.iter().map(|v| format!("{}\n", v)).collect();
            c.take(path, turns(&text), &period);
        }
        let closing = c.closing();
        std::mem::take(&mut c.lines) + &closing
    }

    // spec: drift-kit/SPEC.md §The typed-turn census — both record shapes, the time formatted from the
    // instant and never copied, the line counted from 1, and no word of a turn in the output
    #[test]
    fn a_marked_turn_of_each_shape_is_placed_and_its_text_never_printed() {
        let records = vec![
            json!({"type": "system"}),
            user(Some("human"), WORD, Some("2026-02-03T04:05:06.789Z")),
            json!({"type": "assistant", "message": {"content": [{"type": "text", "text": WORD}]}}),
            queued(Some("human"), WORD, Some("2026-02-03T04:05:09Z")),
            user(Some("human"), WORD, Some(WORD)),
        ];
        let out = run(&[(TOP, records)], None);
        assert_eq!(
            out,
            "11112222 - 2026-02-03T04:05:06Z line=2\n\
             11112222 - 2026-02-03T04:05:09Z line=4\n\
             11112222 - - line=5\n\
             typed-turns: 3 turn(s) in 1 transcript(s)\n\
             typed-turns: not counted: 0 of another origin, 0 slash or shell command(s), 0 with no origin mark\n"
        );
        assert!(!out.contains(WORD));
    }

    // spec: drift-kit/SPEC.md §The typed-turn census — the three disjoint counts, over both shapes, with
    // a tool result in none and a skill's command a turn
    #[test]
    fn each_record_that_is_no_typed_turn_falls_in_its_count() {
        let mut records: Vec<Value> =
            ORIGINS_OTHER.iter().flat_map(|k| [user(Some(k), "x", None), queued(Some(k), "x", None)]).collect();
        let other = records.len();
        records.push(json!({"type": "user", "message": {"content": [{"type": "tool_result", "content": "x"}]}}));
        records.push(json!({"type": "user", "isCompactSummary": true, "message": {"content": "x"}}));
        records.push(user(None, "<command-name>/x</command-name>", None));
        records.push(user(None, "<bash-input>x</bash-input>", None));
        records.push(queued(None, "<command-name>/x</command-name>", None));
        records.push(queued(None, "x", None));
        records.push(user(Some("human"), "<command-message>x</command-message>", None));
        let out = run(&[(TOP, records)], None);
        assert_eq!(
            out.lines().skip(1).collect::<Vec<_>>(),
            [
                "typed-turns: 1 turn(s) in 1 transcript(s)".to_string(),
                format!(
                    "typed-turns: not counted: {} of another origin, 3 slash or shell command(s), 2 with no origin mark",
                    other
                ),
            ]
        );
    }

    // spec: drift-kit/SPEC.md §The typed-turn census — a kind the binding does not name is said, in no
    // other count, and with no typed turn beside it the count is unknown and never 0
    #[test]
    fn a_kind_the_binding_does_not_name_is_counted_apart_and_never_a_zero() {
        let on = Some("2026-02-03T00:00:00Z");
        let renamed = |t: Option<&str>| vec![user(Some("renamed-human"), WORD, t); 3];
        let said = "typed-turns: 3 record(s) of an origin kind this arm does not know, so a turn typed among them is unknown\n";
        for since in [None, Some("2026-02-03")] {
            for records in [renamed(on), renamed(None)] {
                let out = run(&[(TOP, records)], since);
                assert_eq!(
                    out,
                    format!(
                        "typed-turns: - turn(s) in 1 transcript(s)\n\
                         typed-turns: not counted: 0 of another origin, 0 slash or shell command(s), 0 with no origin mark\n{}",
                        said
                    )
                );
            }
        }
        let mut mixed = renamed(on);
        mixed.push(user(Some("peer"), "x", on));
        assert!(run(&[(TOP, mixed.clone())], None).starts_with("typed-turns: - turn(s) in 1"));
        mixed.push(user(Some("human"), "x", on));
        let out = run(&[(TOP, mixed)], None);
        assert!(out.contains("\ntyped-turns: 1 turn(s) in 1 transcript(s)\n") && out.ends_with(said), "{}", out);
        let before = run(&[(TOP, renamed(on))], Some("2026-02-04"));
        assert!(before.starts_with("typed-turns: 0 turn(s) in 1") && !before.contains("unknown"), "{}", before);
        assert!(!before.contains(WORD) && !out.contains(WORD));
    }

    // spec: drift-kit/SPEC.md §The typed-turn census — No mark is not no turn: a transcript with no mark
    // cannot answer, and one marked record of any kind lets it
    #[test]
    fn a_transcript_with_no_mark_answers_a_dash_and_never_a_zero() {
        let said = "typed-turns: 1 transcript(s) where the harness marked no origin, so a turn typed there is unknown\n";
        let bare = vec![user(None, "x", None)];
        let renamed = json!({"type": "user", "origin": {"from": "human"}, "message": {"content": "x"}});
        for unread in [bare.clone(), vec![], vec![renamed]] {
            let out = run(&[(TOP, unread)], None);
            assert!(out.starts_with("typed-turns: - turn(s) in 1 transcript(s)\n") && out.ends_with(said), "{}", out);
        }
        assert!(run(&[], None).starts_with("typed-turns: - turn(s) in 0 transcript(s)\n"));
        let peer = vec![user(None, "x", None), user(Some("peer"), "x", None)];
        let out = run(&[(TOP, peer.clone())], None);
        assert!(out.starts_with("typed-turns: 0 turn(s) in 1 transcript(s)\n") && !out.contains("unknown"), "{}", out);
        let out = run(&[(TOP, peer), ("/s/33334444.jsonl", bare)], None);
        assert!(out.starts_with("typed-turns: 0 turn(s) in 2 transcript(s)\n") && out.ends_with(said), "{}", out);
    }

    // spec: drift-kit/SPEC.md §The typed-turn census — The period cuts every count, a typed turn with no
    // time is counted apart, and the mark is asked before the cut
    #[test]
    fn since_cuts_every_count_and_leaves_the_undated_turn_out() {
        let (before, on) = (Some("2026-02-02T23:59:59Z"), Some("2026-02-03T00:00:00Z"));
        let mut records = Vec::new();
        for t in [before, on, None] {
            records.extend([
                user(Some("human"), "x", t),
                user(Some("peer"), "x", t),
                user(None, "<bash-input>x</bash-input>", t),
                user(None, "x", t),
            ]);
        }
        let out = run(&[(TOP, records)], Some("2026-02-03"));
        assert_eq!(
            out,
            "11112222 - 2026-02-03T00:00:00Z line=5\n\
             typed-turns: 1 turn(s) in 1 transcript(s)\n\
             typed-turns: not counted: 1 of another origin, 1 slash or shell command(s), 1 with no origin mark\n\
             typed-turns: 1 typed turn(s) left out, with no readable time\n"
        );
        let out = run(&[(TOP, vec![user(Some("human"), "x", before)])], Some("2026-02-03"));
        assert!(out.starts_with("typed-turns: 0 turn(s) in 1 transcript(s)\n") && !out.contains("unknown"), "{}", out);
    }

    // spec: drift-kit/SPEC.md §The typed-turn census — A copied session: a uuid is counted in the first
    // transcript read that holds it
    #[test]
    fn a_record_two_transcripts_hold_is_counted_in_the_first() {
        let turn = |id: &str| {
            let mut v = user(Some("human"), "x", Some("2026-02-03T00:00:00Z"));
            v["uuid"] = json!(id);
            v
        };
        let out = run(&[(TOP, vec![turn("a"), turn("b")]), ("/s/33334444.jsonl", vec![turn("a"), turn("c")])], None);
        assert_eq!(out.lines().filter(|l| l.contains(" line=")).count(), 3);
        assert!(out.contains("33334444 - 2026-02-03T00:00:00Z line=2\n"), "{}", out);
        assert!(out.contains("typed-turns: 3 turn(s) in 2"), "{}", out);
        assert!(out.ends_with("typed-turns: 1 record(s) passed over, each counted in another transcript\n"), "{}", out);
    }
}
