// spec: canon-kit/SPEC.md §check-prose-bounds — `--emit lower-ceiling [--write] <gate>`, the remedy
// for a ceiling row above its file's count: a row is lowered or dropped, never raised or added
use crate::emit::rewrite::write_replacing;
use crate::exit::Fault;
use crate::gates::{docs_page_length, prose_bounds};
use crate::ledger::{self, Row};
use crate::walk;
use std::collections::{BTreeMap, BTreeSet};

pub const KNOBS: &[&str] = crate::walk::prune_knobs!(
    "CANON_KIT_PROSE_BOUND_GLOBS",
    "CANON_KIT_PROSE_BOUND_SENTENCE_MAX",
    "CANON_KIT_PROSE_BOUND_PARAGRAPH_MAX",
    "CANON_KIT_PROSE_BOUND_REPEAT_WORDS",
    "CANON_KIT_PROSE_BOUND_REPEAT_MIN",
    "CANON_KIT_PROSE_BOUND_SECTION_MAX",
    "CANON_KIT_PROSE_BOUND_CEILING_FILE",
    "CANON_KIT_PAGE_LENGTH_PAGES",
    "CANON_KIT_PAGE_LENGTH_EXCLUDE",
    "CANON_KIT_PAGE_LENGTH_MAX_WORDS",
    "CANON_KIT_PAGE_LENGTH_CEILING_FILE",
);

pub const USAGE: &str = "usage: --emit lower-ceiling [--write] <check-prose-bounds|check-docs-page-length>";

type RowCounts = fn(&str) -> Result<BTreeMap<String, usize>, Fault>;

pub fn emit(args: &[String]) -> Result<String, Fault> {
    let write = args.first().is_some_and(|a| a == "--write");
    let [gate] = &args[usize::from(write)..] else {
        return Err(Fault::usage(USAGE));
    };
    let (knob, needs): (&str, RowCounts) = match gate.as_str() {
        "check-prose-bounds" => (prose_bounds::CEILING_KNOB, prose_bounds::row_counts),
        "check-docs-page-length" => (docs_page_length::CEILING_KNOB, docs_page_length::row_counts),
        _ => return Err(Fault::usage(USAGE)),
    };
    let file = walk::knob_refused(knob)?;
    if file.is_empty() {
        return Err(Fault::refused(format!("{} is empty, so {} has no ceiling to lower", knob, gate)));
    }
    let text = ledger::read(&file, knob)?;
    let parts = split(&file, &text)?;
    let rows = candidates(&file, &parts)?;
    let lowered = lower(&parts, &rows, &needs(".")?);
    if !write {
        return Ok(lowered);
    }
    if lowered != text {
        walk::canonical_path(&file)
            .ok_or_else(|| "it does not resolve".to_string())
            .and_then(|at| write_replacing(&at, lowered.as_bytes()))
            .map_err(|e| Fault::tool(format!("could not rewrite {}: {}", file, e)))?;
        if std::fs::read_to_string(&file).ok().as_deref() != Some(lowered.as_str()) {
            return Err(Fault::tool(format!("{}: the written text does not read back", file)));
        }
    }
    Ok(String::new())
}

// spec: canon-kit/SPEC.md §check-prose-bounds — the file as its reader sees it: a line both sides
// hold, or a conflict hunk's own lines, each line with its terminator and its number
#[derive(Debug, PartialEq)]
enum Part<'a> {
    Line(usize, &'a str),
    Hunk { sides: [Vec<(usize, &'a str)>; 2], end: &'a str },
}

#[derive(Clone, Copy, PartialEq)]
enum At {
    Outside,
    Ours,
    Base,
    Theirs,
}

fn ending(line: &str) -> &str {
    &line[line.trim_end_matches(['\n', '\r']).len()..]
}

// spec: canon-kit/SPEC.md §check-prose-bounds — a conflict marker: seven of one marker character,
// then a blank or the line's end, so a longer run, as a nested merge base writes, is none
fn marker(line: &str) -> Option<char> {
    let c = line.chars().next().filter(|c| matches!(c, '<' | '|' | '=' | '>'))?;
    let rest = line.trim_start_matches(c);
    (line.len() - rest.len() == 7 && (rest.is_empty() || rest.starts_with(char::is_whitespace))).then_some(c)
}

fn split<'a>(file: &str, text: &'a str) -> Result<Vec<Part<'a>>, Fault> {
    let mut parts = Vec::new();
    let mut at = At::Outside;
    let mut opened = 0usize;
    let mut sides: [Vec<(usize, &str)>; 2] = Default::default();
    for (n, line) in text.split_inclusive('\n').enumerate().map(|(i, l)| (i + 1, l)) {
        at = match (at, marker(line)) {
            (At::Outside, None) => {
                parts.push(Part::Line(n, line));
                at
            }
            (At::Ours, None) => {
                sides[0].push((n, line));
                at
            }
            (At::Theirs, None) => {
                sides[1].push((n, line));
                at
            }
            (At::Base, None) => at,
            (At::Outside, Some('<')) => {
                opened = n;
                At::Ours
            }
            (At::Ours, Some('|')) => At::Base,
            (At::Ours | At::Base, Some('=')) => At::Theirs,
            (At::Theirs, Some('>')) => {
                let end = text.split_inclusive('\n').next().map_or("\n", ending);
                parts.push(Part::Hunk { sides: std::mem::take(&mut sides), end });
                At::Outside
            }
            (_, Some(_)) => {
                return Err(Fault::input(format!(
                    "{}:{}: '{}' is out of place, so a conflict hunk is missing a marker — nothing was written",
                    file,
                    n,
                    line.trim_end()
                )))
            }
        };
    }
    if at != At::Outside {
        return Err(Fault::input(format!("{}:{}: the conflict hunk opened here is missing a marker — nothing was written", file, opened)));
    }
    Ok(parts)
}

// spec: canon-kit/SPEC.md §check-prose-bounds — each side is read by the gates' own reader, a line
// it does not hold left blank so a refusal names the file's line; a path both hold takes the smaller
fn candidates(file: &str, parts: &[Part]) -> Result<BTreeMap<String, usize>, Fault> {
    let mut out: BTreeMap<String, usize> = BTreeMap::new();
    for side in 0..2 {
        let mut lines: Vec<(usize, &str)> = Vec::new();
        for p in parts {
            match p {
                Part::Line(n, l) => lines.push((*n, l)),
                Part::Hunk { sides, .. } => lines.extend(&sides[side]),
            }
        }
        let mut text = String::new();
        let mut next = 1usize;
        for (n, l) in lines {
            text.push_str(&"\n".repeat(n - next));
            text.push_str(l.trim_end_matches(['\n', '\r']));
            text.push('\n');
            next = n + 1;
        }
        for (path, Row { count, .. }) in ledger::rows(file, &text)? {
            out.entry(path).and_modify(|c| *c = count.min(*c)).or_insert(count);
        }
    }
    Ok(out)
}

// spec: canon-kit/SPEC.md §check-prose-bounds — the lowered file: a row past its need takes the need,
// one needing none goes, and one the corpus does not hold or whose file grew stands
fn lower(parts: &[Part], rows: &BTreeMap<String, usize>, needs: &BTreeMap<String, usize>) -> String {
    let kept = |path: &str| -> Option<usize> {
        let count = *rows.get(path)?;
        match needs.get(path) {
            Some(0) => None,
            Some(n) => Some(count.min(*n)),
            None => Some(count),
        }
    };
    let row_of = |(n, l): (usize, &str)| ledger::lines(l).next().and_then(|(_, l)| ledger::row(n, l, ledger::NO_UNIT));
    let mut out = String::new();
    let mut written: BTreeSet<String> = BTreeSet::new();
    for p in parts {
        match p {
            Part::Line(n, l) => match row_of((*n, l)) {
                None => out.push_str(l),
                Some(r) => match kept(&r.path) {
                    Some(count) if count == r.count => out.push_str(l),
                    Some(count) => out.push_str(&l.replacen(&digits(l), &count.to_string(), 1)),
                    None => {}
                },
            },
            Part::Hunk { sides, end } => {
                let mut notes: Vec<&str> = Vec::new();
                let mut paths: BTreeSet<String> = BTreeSet::new();
                for (n, l) in sides.iter().flatten() {
                    if let Some(r) = row_of((*n, l)) {
                        paths.insert(r.path);
                    } else {
                        let note = l.trim_end();
                        if !note.is_empty() && !notes.contains(&note) {
                            notes.push(note);
                        }
                    }
                }
                for note in notes {
                    out.push_str(note);
                    out.push_str(end);
                }
                for path in paths {
                    if !written.insert(path.clone()) {
                        continue;
                    }
                    if let Some(count) = kept(&path) {
                        out.push_str(&format!("{} {}{}", count, path, end));
                    }
                }
            }
        }
    }
    out
}

fn digits(line: &str) -> String {
    line.trim_start().chars().take_while(char::is_ascii_digit).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::exit;

    fn run(text: &str, needs: &[(&str, usize)]) -> Result<String, Fault> {
        let parts = split("c.txt", text)?;
        let rows = candidates("c.txt", &parts)?;
        Ok(lower(&parts, &rows, &needs.iter().map(|(p, n)| (p.to_string(), *n)).collect()))
    }

    #[test]
    fn a_row_only_ever_falls_and_every_other_line_keeps_its_bytes() {
        let text = "# contract: x\r\n\r\n  07 ./a.md \r\n2 b.md\n3 c.md\n4 gone.md";
        let needs = [("a.md", 5), ("b.md", 9), ("c.md", 0), ("new.md", 6)];
        assert_eq!(run(text, &needs).expect("lowers"), "# contract: x\r\n\r\n  5 ./a.md \r\n2 b.md\n4 gone.md");
        assert_eq!(run(text, &[("a.md", 7), ("b.md", 2), ("c.md", 3)]).expect("stands"), text);
    }

    // spec: canon-kit/SPEC.md §check-prose-bounds — over every pairing of a side's count and a need,
    // the row written is at most the smaller side's
    #[test]
    fn a_merged_row_never_exceeds_either_side() {
        for ours in 1..5usize {
            for theirs in 1..5usize {
                for need in 0..6usize {
                    let text = format!("<<<<<<< a\n{} f.md\n=======\n{} f.md\n>>>>>>> b\n", ours, theirs);
                    let got = run(&text, &[("f.md", need)]).expect("lowers");
                    let want = ours.min(theirs).min(need);
                    let want = if want == 0 { String::new() } else { format!("{} f.md\n", want) };
                    assert_eq!(got, want, "{} {} {}", ours, theirs, need);
                }
            }
        }
    }

    #[test]
    fn two_hunks_are_each_written_in_their_place() {
        let text = "# c\n<<<<<<< a\n# note\n9 b.md\n5 a.md\n||||||| base\n1 a.md\n=======\n# note\n# other\n4 a.md\n>>>>>>> b\n3 m.md\n<<<<<<< a\n8 z.md\n=======\n7 z.md\n>>>>>>> b\n";
        assert_eq!(run(text, &[]).expect("lowers"), "# c\n# note\n# other\n4 a.md\n9 b.md\n3 m.md\n7 z.md\n");
    }

    #[test]
    fn a_side_with_no_line_leaves_the_other_sides_rows() {
        let text = "<<<<<<< a\n=======\n4 a.md\n5 b.md\n>>>>>>> b\n";
        assert_eq!(run(text, &[("a.md", 0)]).expect("lowers"), "5 b.md\n");
        let text = "<<<<<<< a\n4 a.md\n=======\n>>>>>>> b\n";
        assert_eq!(run(text, &[]).expect("lowers"), "4 a.md\n");
    }

    #[test]
    fn a_path_moved_between_hunks_is_written_once_in_the_first() {
        let text = "<<<<<<< a\n4 a.md\n=======\n>>>>>>> b\n3 m.md\n<<<<<<< a\n=======\n2 a.md\n>>>>>>> b\n";
        assert_eq!(run(text, &[]).expect("lowers"), "2 a.md\n3 m.md\n");
    }

    #[test]
    fn a_nested_base_is_read_by_neither_side() {
        let text = "<<<<<<< a\n4 a.md\n||||||| base\n<<<<<<<<< x\n1 a.md\n=========\n1 a.md\n>>>>>>>>> y\n=======\n5 a.md\n>>>>>>> b\n";
        assert_eq!(run(text, &[]).expect("lowers"), "4 a.md\n");
    }

    #[test]
    fn a_hunk_missing_a_marker_or_a_side_that_does_not_parse_is_refused_at_its_line() {
        for (text, line) in [
            ("1 a.md\n<<<<<<< a\n2 b.md\n=======\n3 b.md\n", 2),
            ("<<<<<<< a\n2 b.md\n>>>>>>> b\n", 3),
            ("1 a.md\n=======\n3 b.md\n>>>>>>> b\n", 2),
            ("1 a.md\n>>>>>>> b\n", 2),
            ("<<<<<<< a\n2 b.md\n<<<<<<< a\n=======\n>>>>>>> b\n", 3),
            ("1 a.md\n<<<<<<< a\n2 b.md\n=======\n3 a.md\n>>>>>>> b\n", 5),
            ("<<<<<<< a\n2 b.md\n=======\nmany b.md\n>>>>>>> b\n", 4),
        ] {
            let fault = run(text, &[]).expect_err(text);
            assert_eq!(fault.status(), exit::INPUT, "{:?}", text);
            assert!(fault.message.starts_with(&format!("c.txt:{}: ", line)), "{:?}: {}", text, fault.message);
        }
    }
}
