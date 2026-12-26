// spec: lifecycle-kit/SPEC.md §The due query — which machine-due roster classes are due at a given
// instant: a pure function of its flags and the roster, one document per due class
use crate::exit::{self, Fault};
use crate::gates::audit_roster::{self, Due, Last, Roster, Term};
use crate::knobs;
use crate::stages;
use crate::walk;
use serde_json::{json, Value};

pub const CONTRACT: &str = "1.0.0";

pub const KNOBS: &[&str] = &["LIFECYCLE_KIT_AUDIT_ROSTER_FILE", "LIFECYCLE_KIT_STAGES"];

pub const USAGE: &str = "usage: --emit audit-due --now <YYYY-MM-DDTHH:MM:SSZ> [--event <name>]...\n  prints one JSON line per roster class whose machine due fires at --now; nothing when none is due\n  an --event no roster block's due: names is refused";

struct Args {
    now: i64,
    events: Vec<String>,
}

fn parse(args: &[String]) -> Result<Args, Fault> {
    let mut now: Option<i64> = None;
    let mut events = Vec::new();
    let mut it = args.iter();
    while let Some(a) = it.next() {
        let flag = a.as_str();
        if flag != "--now" && flag != "--event" {
            return Err(Fault::usage(format!("unknown argument '{}'\n{}", a, USAGE)));
        }
        let Some(v) = it.next() else {
            return Err(Fault::usage(format!("{} takes a value\n{}", flag, USAGE)));
        };
        if flag == "--now" {
            if now.is_some() {
                return Err(Fault::usage(format!("--now is given twice\n{}", USAGE)));
            }
            now = Some(crate::release_body::instant_epoch(v).ok_or_else(|| {
                Fault::usage(format!("--now '{}' is not a real UTC instant in the form YYYY-MM-DDTHH:MM:SSZ\n{}", v, USAGE))
            })?);
        } else if audit_roster::word(v) {
            events.push(v.clone());
        } else {
            return Err(Fault::usage(format!("--event '{}' is off the event-name grammar [a-z][a-z0-9-]*\n{}", v, USAGE)));
        }
    }
    let now = now.ok_or_else(|| Fault::usage(format!("--now is required\n{}", USAGE)))?;
    Ok(Args { now, events })
}

// spec: lifecycle-kit/SPEC.md §The due query — an empty roster knob refuses, since a scheduler
// asking with no roster would otherwise read nothing due forever; the refusal names each knob file
// it read or found absent, and the gates-directory locator no knob file can set
fn empty_roster(files: &[(String, bool)], gates_dir: &str) -> Fault {
    let read = if files.is_empty() {
        "no lifecycle-kit knob file".to_string()
    } else {
        files
            .iter()
            .map(|(p, present)| format!("{} ({})", p, if *present { "read" } else { "absent" }))
            .collect::<Vec<_>>()
            .join(", ")
    };
    Fault::refused(format!(
        "LIFECYCLE_KIT_AUDIT_ROSTER_FILE is empty after reading {} — the knob files sit in the gates directory, GATE_SDK_GATES_DIR='{}', which no knob file sets: a caller whose gates directory is elsewhere exports it, else set the roster knob to the roster the scheduler asks about (lifecycle-kit/SPEC.md §The due query)",
        read, gates_dir
    ))
}

fn lifecycle_knob_files() -> Result<Vec<(String, bool)>, Fault> {
    Ok(knobs::layer_files()
        .map_err(Fault::refused)?
        .into_iter()
        .filter(|f| f.kit == "lifecycle-kit")
        .map(|f| {
            let present = std::path::Path::new(&f.path).is_file();
            (f.path, present)
        })
        .collect())
}

// spec: lifecycle-kit/SPEC.md §The due query — the first term that fires names the line's why
fn why(due: &Due, last: &Last, now: i64, events: &[String]) -> Option<String> {
    let Due::Machine(terms) = due else { return None };
    let at = match last {
        Last::Never => return Some("never".to_string()),
        Last::Stamp { at, .. } => *at,
        Last::Unread => return None,
    };
    terms.iter().find_map(|t| match (t, at) {
        (Term::Interval { .. }, None) => Some("untimed".to_string()),
        (Term::Interval { text, secs }, Some(at)) => {
            at.checked_add(*secs).is_some_and(|end| end <= now).then(|| format!("interval:{}", text))
        }
        (Term::Event(name), _) => events.contains(name).then(|| format!("event:{}", name)),
    })
}

fn render(roster: &Roster, now: i64, events: &[String]) -> String {
    let mut out = String::new();
    for b in &roster.blocks {
        let Some(why) = why(&b.due, &b.last, now, events) else { continue };
        let prompt = b.value("prompt").map_or(Value::Null, |v| json!(v.0));
        let line = json!({
            "class": b.class().unwrap_or(""),
            "contract": CONTRACT,
            "prompt": prompt,
            "scope": b.paths,
            "why": why,
        });
        out.push_str(&line.to_string());
        out.push('\n');
    }
    out
}

// spec: lifecycle-kit/SPEC.md §The due query — an event no block's due: names refuses, since a caller
// passing a misspelled one would otherwise read nothing due forever; the refusal names the roster's own
fn unknown_events(roster: &Roster, passed: &[String]) -> Option<Fault> {
    let mut known: Vec<&str> = Vec::new();
    for b in &roster.blocks {
        let Due::Machine(terms) = &b.due else { continue };
        for t in terms {
            if let Term::Event(name) = t {
                if !known.contains(&name.as_str()) {
                    known.push(name);
                }
            }
        }
    }
    let unknown: Vec<&str> = passed.iter().map(String::as_str).filter(|e| !known.contains(e)).collect();
    if unknown.is_empty() {
        return None;
    }
    let has = if known.is_empty() { "names no event at all".to_string() } else { format!("names: {}", known.join(", ")) };
    Some(Fault::refused(format!(
        "no block of the roster has a due: naming the event {} — the roster {}; pass one it names, or give a block's due: the term event:<name> (lifecycle-kit/SPEC.md §The due query)",
        unknown.iter().map(|e| format!("'{}'", e)).collect::<Vec<_>>().join(", "),
        has
    )))
}

fn answer(text: &str, stage_roster: &[String], a: &Args) -> Result<String, Fault> {
    let roster = audit_roster::read(text, stage_roster);
    if let Some((line, first)) = roster.findings.first() {
        return Err(Fault::refused(format!(
            "the roster fails check-audit-roster's grammar ({} finding(s), first at line {}: {}) — run check-audit-roster and fix the roster before asking what is due",
            roster.findings.len(),
            line,
            first
        )));
    }
    match unknown_events(&roster, &a.events) {
        Some(refusal) => Err(refusal),
        None => Ok(render(&roster, a.now, &a.events)),
    }
}

fn plan(args: &[String]) -> Result<String, Fault> {
    let a = parse(args)?;
    let path = walk::knob_scalar("LIFECYCLE_KIT_AUDIT_ROSTER_FILE").map_err(Fault::refused)?;
    if path.is_empty() {
        return Err(empty_roster(&lifecycle_knob_files()?, &knobs::gates_dir()));
    }
    let stage_roster = stages::stages().map_err(Fault::refused)?;
    let text = super::read_text(&path).map_err(|m| Fault::reading(&path, m))?;
    answer(&text, &stage_roster, &a)
}

pub fn emit(args: &[String]) -> Result<String, Fault> {
    plan(args).map_err(|e| {
        let doc = exit::error_document(CONTRACT, e.kind);
        e.with_stdout(doc.trim_end().to_string())
    })
}

#[cfg(test)]
mod tests {
    use super::super::test_shard_plan::rules::{contract_file, contract_json, failures};
    use super::*;

    const C: &str = "audit-due";

    // spec: lifecycle-kit/SPEC.md §The due query — the golden roster: one block per why shape, a
    // prose block never judged, a timed block not yet due, a null prompt and an empty scope
    const ROSTER: &str = "# roster\n\nclass: first-run\nscope: s\ndue: 7d\npaths: lifecycle-kit\nlast: never\n\nclass: hand-stamped\nscope: s\ndue: 30d\nprompt: audits/hand.md\nlast: it close\ncorpus: c\nhits: 0\ndeclined: none\n\nclass: weekly\nscope: s\ndue: 168h, event:release-prep\nprompt: audits/weekly.md\npaths: native/src 'docs/*.md'\nverdicts: clear findings\nlast: it - 2026-11-20T09:00:00Z\ncorpus: c\nhits: 2\ndeclined: none\n\nclass: on-release\nscope: s\ndue: 30d, event:release-prep\nlast: it close 2026-11-30T09:00:00Z\ncorpus: c\nhits: 0\ndeclined: none\n\nclass: fresh\nscope: s\ndue: 30d\nlast: it close 2026-11-30T09:00:00Z\ncorpus: c\nhits: 0\ndeclined: none\n\nclass: reviewed\nscope: s\ndue: each release\nlast: never\n";

    fn stage_roster() -> Vec<String> {
        ["scope", "build", "close"].iter().map(|s| s.to_string()).collect()
    }

    fn owned(args: &[&str]) -> Vec<String> {
        args.iter().map(|s| s.to_string()).collect()
    }

    fn at(args: &[&str]) -> Args {
        parse(&owned(args)).expect("the arguments parse")
    }

    // spec: lifecycle-kit/SPEC.md §The due query — due.jsonl is the arm's bytes over the golden
    // roster, every line holds to schema.json, and the empty-knob refusal is error.json at 2
    #[test]
    fn each_golden_is_the_arms_bytes() {
        let got = answer(ROSTER, &stage_roster(), &at(&["--now", "2026-12-01T09:00:00Z", "--event", "release-prep"])).unwrap();
        assert_eq!(got, contract_file(C, "due.jsonl"), "docs/contracts/audit-due/v1/due.jsonl is stale; the arm now writes:\n{}", got);
        let schema = contract_json(C, "schema.json");
        for line in got.lines() {
            let v: Value = serde_json::from_str(line).unwrap();
            assert!(failures(&schema, &v).is_empty(), "{} fails {:?}", line, failures(&schema, &v));
        }
        let whys: Vec<String> = got.lines().map(|l| serde_json::from_str::<Value>(l).unwrap()["why"].as_str().unwrap().to_string()).collect();
        assert_eq!(whys, ["never", "untimed", "interval:168h", "event:release-prep"]);
        let e = empty_roster(&[], "scripts");
        assert_eq!(e.status(), 2);
        assert_eq!(exit::error_document(CONTRACT, e.kind), contract_file(C, "error.json"));
    }

    // spec: lifecycle-kit/SPEC.md §The due query — the empty-roster refusal names each knob file
    // read or found absent, and the locator with its value as the remedy
    #[test]
    fn the_empty_roster_refusal_names_the_files_read_and_the_locator() {
        let knobs = crate::knobenv::lock();
        let d = crate::scratch::temp(format!("checkwright-audit-due-gates.{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).expect("scratch");
        std::fs::write(d.join("lifecycle-config.knobs"), "LIFECYCLE_KIT_AUDIT_FINDINGS_GLOBS[] = a/*.txt\n").expect("write");
        let gates = d.display().to_string();
        knobs.set("GATE_SDK_GATES_DIR", &gates);
        for k in ["LIFECYCLE_KIT_KNOB_FILE", "LIFECYCLE_KIT_LOCAL_KNOB_FILE", "LIFECYCLE_KIT_AUDIT_ROSTER_FILE"] {
            knobs.remove(k);
        }
        crate::knobs::reset(&knobs);
        let files = lifecycle_knob_files().expect("the layer files resolve");
        let message = empty_roster(&files, &crate::knobs::gates_dir()).to_string();
        knobs.remove("GATE_SDK_GATES_DIR");
        crate::knobs::reset(&knobs);
        let _ = std::fs::remove_dir_all(&d);
        assert!(message.contains(&format!("{}/lifecycle-config.knobs (read)", gates)), "{}", message);
        assert!(message.contains(&format!("{}/lifecycle-config.local.knobs (absent)", gates)), "{}", message);
        assert!(message.contains(&format!("GATE_SDK_GATES_DIR='{}'", gates)), "{}", message);
        assert!(empty_roster(&[], "scripts").to_string().contains("after reading no lifecycle-kit knob file"));
    }

    // spec: lifecycle-kit/SPEC.md §The due query — an interval fires once at plus it is not after
    // now, an event only when named, and nothing due prints nothing
    #[test]
    fn an_interval_fires_at_its_end_and_an_event_only_when_named() {
        let r = audit_roster::read(ROSTER, &stage_roster());
        let weekly = &r.blocks[2];
        assert_eq!(why(&weekly.due, &weekly.last, crate::release_body::instant_epoch("2026-11-27T08:59:59Z").unwrap(), &[]), None);
        assert_eq!(
            why(&weekly.due, &weekly.last, crate::release_body::instant_epoch("2026-11-27T09:00:00Z").unwrap(), &[]).as_deref(),
            Some("interval:168h")
        );
        let quiet = answer(&ROSTER.replace("due: 7d\npaths: lifecycle-kit\nlast: never", "due: each close\nlast: never").replace("hand-stamped\nscope: s\ndue: 30d", "hand-stamped\nscope: s\ndue: event:x"), &stage_roster(), &at(&["--now", "2026-11-21T09:00:00Z"])).unwrap();
        assert_eq!(quiet, "");
    }

    // spec: lifecycle-kit/SPEC.md §The due query — an event no block names refuses at 2 beside one that
    // is named, and names the events the roster has; a roster with none says so
    #[test]
    fn an_event_no_block_names_is_refused_with_the_rosters_own() {
        let ask = |roster: &str, events: &[&str]| {
            let mut args = vec!["--now", "2026-12-01T09:00:00Z"];
            events.iter().for_each(|e| args.extend(["--event", e]));
            answer(roster, &stage_roster(), &at(&args))
        };
        for passed in [&["release-perp"][..], &["release-prep", "release-perp"]] {
            let e = ask(ROSTER, passed).unwrap_err();
            assert_eq!(e.status(), 2, "{:?}", passed);
            assert!(e.message.contains("the event 'release-perp' — the roster names: release-prep;"), "{}", e.message);
        }
        let e = ask("class: a\nscope: s\ndue: 1h\nlast: never\n", &["release-prep"]).unwrap_err();
        assert!(e.message.contains("names no event at all"), "{}", e.message);
        assert!(ask(ROSTER, &["release-prep"]).is_ok() && ask(ROSTER, &[]).is_ok());
    }

    // spec: lifecycle-kit/SPEC.md §The due query — the refusals at 2: the argument grammar and a
    // roster assertion A refuses
    #[test]
    fn the_argument_grammar_and_a_refused_roster_exit_2() {
        for bad in [
            &[][..],
            &["--now"],
            &["--now", "2026-12-01"],
            &["--now", "2026-02-30T00:00:00Z"],
            &["--now", "2026-12-01T00:00:00Z", "--now", "2026-12-01T00:00:00Z"],
            &["--now", "2026-12-01T00:00:00Z", "--event", "Release"],
            &["--now", "2026-12-01T00:00:00Z", "--since", "x"],
        ] {
            assert_eq!(parse(&owned(bad)).err().map(|e| e.status()), Some(2), "{:?}", bad);
        }
        let e = answer("class: a\nscope: s\ndue: 1h, soon\nlast: never\n", &stage_roster(), &at(&["--now", "2026-12-01T00:00:00Z"])).unwrap_err();
        assert_eq!(e.status(), 2);
        assert!(e.message.contains("check-audit-roster"), "{}", e.message);
    }
}
