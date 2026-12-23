// spec: context-kit/SPEC.md §The handover notes — the one writer of the notes file: a note added or
// dropped, one state line each.
use super::file_survey;
use crate::exit::{self, Fault};
use crate::session_state::{self as state, Line};
use crate::{hook, install, proc, programs, walk};
use std::path::Path;

pub const NOTES_KNOB: &str = "CONTEXT_KIT_HANDOVER_NOTES";

pub const KNOBS: &[&str] = &[NOTES_KNOB];

pub const USAGE: &str = "usage: --emit handover-note <agreement|refusal|reason|warning> --by \"<who>\" [--] \"<text>\"\n       --emit handover-note --drop <n>\n  records one note no other store holds, or removes one that has a home; \"--\" files text beginning with \"-\"";

const TYPES: &[&str] = &["agreement", "refusal", "reason", "warning"];

const LIMIT: usize = 2_000;

enum Act {
    Add { subject: String, who: String, text: String },
    Drop(u64),
}

fn act(args: &[String]) -> Result<Act, Fault> {
    let words: Vec<&str> = args.iter().map(String::as_str).collect();
    match words[..] {
        ["--drop", n] => match n.parse() {
            Ok(n) => Ok(Act::Drop(n)),
            Err(_) => Err(Fault::usage(format!("--drop takes a note's number, not '{}'\n{}", n, USAGE))),
        },
        [kind, "--by", who, ref text @ ..] => {
            if !TYPES.contains(&kind) {
                return Err(Fault::usage(format!("'{}' is no note type: {}", kind, TYPES.join(", "))));
            }
            let text = match text {
                ["--", text] => text,
                [text] if !text.starts_with('-') => text,
                _ => return Err(Fault::usage(USAGE)),
            };
            if who.starts_with('-') || who.trim().is_empty() {
                return Err(Fault::usage(format!("--by names who said it, not '{}'", who)));
            }
            if text.trim().is_empty() {
                return Err(Fault::usage("a note needs its text"));
            }
            Ok(Act::Add { subject: kind.to_string(), who: who.to_string(), text: text.to_string() })
        }
        [kind, ..] if TYPES.contains(&kind) => {
            Err(Fault::usage(format!("a {} note needs --by \"<who>\"\n{}", kind, USAGE)))
        }
        _ => Err(Fault::usage(USAGE)),
    }
}

fn number(line: &str) -> Option<u64> {
    line.split('\t').nth(1)?.rsplit_once('#')?.1.parse().ok()
}

// spec: context-kit/SPEC.md §The handover notes — a note can quote a private conversation, so one is
// written only where git ignores the file, and never where it cannot say
fn ignored(path: &str, configured: &str) -> Result<(), Fault> {
    let asked = proc::run(&programs::GIT, &["check-ignore", "-q", "--", path]).map_err(Fault::tool)?;
    match asked.code() {
        Some(0) => Ok(()),
        _ => Err(Fault::refused(format!(
            "git does not ignore {}, and a note can quote a private conversation \u{2014} add the path to .gitignore, untrack the file where git tracks it, then record the note",
            configured
        ))),
    }
}

fn main_checkout_only(main: Option<&str>) -> Result<(), Fault> {
    match main {
        None => Ok(()),
        Some(m) => Err(Fault::refused(format!(
            "this checkout is a linked worktree of {}, and a note is the main session's \u{2014} record it from there",
            m
        ))),
    }
}

// spec: context-kit/SPEC.md §The handover notes — the numbers a note takes run over the whole file, so
// a number alone names one
fn added(held: &str, kind: &str, who: &str, text: &str, time: &str) -> Result<String, Fault> {
    let next = held.lines().filter_map(number).max().unwrap_or(0) + 1;
    let line = Line::new(state::NOTE, &format!("{}#{}", kind, next), text, who, time).render();
    if held.len() + line.len() > LIMIT {
        return Err(Fault::refused(format!(
            "this note would take the file from {} bytes to {}, past {} \u{2014} move one to the store that owns it, then --drop it:\n{}",
            held.len(),
            held.len() + line.len(),
            LIMIT,
            held.trim_end()
        )));
    }
    Ok(line)
}

fn dropped(held: &str, n: u64) -> Result<(String, String), Fault> {
    let (gone, kept): (Vec<&str>, Vec<&str>) = held.split_inclusive('\n').partition(|l| number(l) == Some(n));
    if gone.is_empty() {
        return Err(Fault::refused(format!("no note carries the number {}", n)));
    }
    Ok((kept.concat(), gone.concat()))
}

pub fn emit(args: &[String]) -> Result<String, Fault> {
    let act = act(args)?;
    main_checkout_only(walk::main_checkout_root().as_deref())?;
    let (path, configured) = file_survey::anchored_capture_fault(NOTES_KNOB)?;
    let held = exit::read_optional(&path, "notes file").map_err(|f| Fault::tool(f.message))?;
    let unwritten = |e: String| Fault::tool(format!("cannot write {}: {}", configured, e));
    match act {
        Act::Add { subject, who, text } => {
            ignored(&path, &configured)?;
            let time = hook::utc_stamp(super::kpi::now_epoch());
            let line = added(held.as_deref().unwrap_or_default(), &subject, &who, &text, &time)?;
            let file = Path::new(&path);
            if let Some(dir) = file.parent().filter(|_| held.is_none()) {
                std::fs::create_dir_all(dir).map_err(|e| unwritten(e.to_string()))?;
                std::fs::write(file, "").map_err(|e| unwritten(e.to_string()))?;
            }
            file_survey::append(file, &line).map_err(|e| unwritten(e.to_string()))?;
            Ok(format!("handover-note: {}", line))
        }
        Act::Drop(n) => {
            let (kept, gone) = dropped(held.as_deref().unwrap_or_default(), n)?;
            install::write_atomically(Path::new(&path), kept.as_bytes()).map_err(unwritten)?;
            Ok(format!("handover-note: dropped {}\n", gone.trim_end()))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const TIME: &str = "2026-01-31T13:40:00Z";

    fn words(a: &[&str]) -> Result<Act, Fault> {
        act(&a.iter().map(|s| s.to_string()).collect::<Vec<_>>())
    }

    // spec: context-kit/SPEC.md §The handover notes — each refusal of the call itself
    #[test]
    fn a_call_out_of_shape_is_refused() {
        for bad in [
            &["advice", "--by", "the user", "text"][..],
            &["warning", "text"],
            &["warning"],
            &["warning", "--by", "", "text"],
            &["warning", "--by", "--drop", "text"],
            &["warning", "--by", "the user", " "],
            &["warning", "--by", "the user"],
            &["warning", "--by", "the user", "--text"],
            &["warning", "--by", "the user", "two", "texts"],
            &["--drop"],
            &["--drop", "two"],
            &["--drop", "1", "2"],
            &[],
        ] {
            assert_eq!(words(bad).err().map(|f| f.status()), Some(2), "{:?}", bad);
        }
        for good in [&["reason", "--by", "the user", "text"][..], &["refusal", "--by", "the user", "--", "-n is off"]] {
            assert!(matches!(words(good), Ok(Act::Add { .. })), "{:?}", good);
        }
        assert!(matches!(words(&["--drop", "2"]), Ok(Act::Drop(2))));
    }

    // spec: context-kit/SPEC.md §The handover notes — numbers run over every type, and a gone one's
    // place is not refilled while a later one stands
    #[test]
    fn a_note_takes_the_next_number_and_leaves_by_it() {
        let one = added("", "warning", "the user", "a\tb", TIME).unwrap();
        assert_eq!(one, "note\twarning#1\ta\\tb\tthe user\t2026-01-31T13:40:00Z\n");
        let two = one.clone() + &added(&one, "reason", "the user", "c", TIME).unwrap();
        let (kept, gone) = dropped(&two, 1).unwrap();
        assert_eq!(gone, one);
        let next = added(&kept, "warning", "the user", "d", TIME).unwrap();
        assert!(next.starts_with("note\twarning#3\t"), "{}", next);
        assert_eq!(dropped(&kept, 1).unwrap_err().status(), 2);
    }

    #[test]
    fn an_addition_past_the_limit_names_what_could_leave() {
        let held = added("", "warning", "the user", &"x".repeat(1_900), TIME).unwrap();
        let refused = added(&held, "reason", "the user", &"y".repeat(100), TIME).unwrap_err();
        assert_eq!(refused.status(), 2);
        assert!(refused.message.contains("warning#1"), "{}", refused.message);
    }

    #[test]
    fn a_linked_worktree_is_refused() {
        assert_eq!(main_checkout_only(Some("main")).unwrap_err().status(), 2);
        assert!(main_checkout_only(None).is_ok());
    }
}
