// spec: canon-kit/SPEC.md §check-md-line-width — `--emit md-wrap [--write] <file>…`, the gate's
// remedy: each paragraph stretch carrying a finding is re-filled at its file's width
use crate::exit::Fault;
use crate::gates::md_line_width;
use crate::gates::md_unwrapped::{self, is_list_marker, strip_quotes, Line};

pub const KNOBS: &[&str] = &[
    "CANON_KIT_LINE_WIDTH",
    "CANON_KIT_LINE_WIDTH_EXCLUDE",
    "CANON_KIT_QUEUE_FILE",
    "CANON_KIT_UNWRAP_GLOBS",
    "CANON_KIT_UNWRAP_EXCLUDE",
    "CANON_KIT_UNWRAP_DECLARATION_LEADS",
];

pub const USAGE: &str = "usage: --emit md-wrap [--write] <file>…";

pub fn emit(args: &[String]) -> Result<String, Fault> {
    let write = args.first().is_some_and(|a| a == "--write");
    let files: Vec<&String> = args.iter().skip(usize::from(write)).collect();
    if files.is_empty() || files.iter().any(|f| f.starts_with("--")) {
        return Err(Fault::usage(USAGE));
    }
    let governed = md_line_width::governance()?.unwrap_or_default();
    let leads = md_unwrapped::declaration_leads().map_err(Fault::refused)?;
    let mut plans: Vec<(&String, String, String)> = Vec::new();
    let mut refusals: Vec<String> = Vec::new();
    let mut unreadable: Vec<String> = Vec::new();
    for f in files {
        let Some(&width) = governed.get(&crate::walk::toplevel_relative(f)) else {
            refusals.push(format!("{}: no CANON_KIT_LINE_WIDTH element governs it", f));
            continue;
        };
        let text = match std::fs::read_to_string(f) {
            Ok(t) => t,
            Err(e) => {
                unreadable.push(format!("{}: {}", f, e));
                continue;
            }
        };
        match refill(&text, width, &leads) {
            Ok(filled) => plans.push((f, text, filled)),
            Err(lines) => refusals.extend(lines.into_iter().map(|(n, why)| format!("{}:{}: {}", f, n, why))),
        }
    }
    if !unreadable.is_empty() {
        return Err(Fault::input(format!("md-wrap: cannot read, so nothing was written:\n  {}", unreadable.join("\n  "))));
    }
    if !refusals.is_empty() {
        return Err(Fault::refused(format!(
            "md-wrap: {} refusal(s), so nothing was written:\n  {}",
            refusals.len(),
            refusals.join("\n  ")
        )));
    }
    if write {
        super::rewrite::writable_all(plans.iter().filter(|(_, text, filled)| filled != text).map(|(f, ..)| f))?;
    }
    let mut out = String::new();
    let mut failed: Vec<String> = Vec::new();
    for (f, text, filled) in plans {
        if !write {
            out.push_str(&filled);
        } else if filled != text {
            if let Err(e) = super::rewrite::write_over(f, filled.as_bytes()) {
                failed.push(format!("{}: {}", f, e));
            } else if std::fs::read_to_string(f).ok().as_deref() != Some(filled.as_str()) {
                failed.push(format!("{}: the written text does not read back", f));
            }
        }
    }
    if !failed.is_empty() {
        return Err(Fault::tool(format!("md-wrap: could not rewrite:\n  {}", failed.join("\n  "))));
    }
    Ok(out)
}

const NO_REASON: &str = "its line-width-exempt valve carries no reason: give it one, or wrap the line by hand";
const NO_PARAGRAPH: &str =
    "the unwrap scanner reads no paragraph here (an HTML block, a fence, indented code or a rule), so there is nothing to re-fill";
const NO_BREAK: &str = "every break that fits makes a block start or a hard break of the next line";
const NO_FIT: &str = "no fill fits the width: a code span holding whitespace, or the line's prefix, overruns it";
const REREAD: &str = "re-filled, its paragraph would read as another block";

// spec: canon-kit/SPEC.md §check-md-line-width — one unbreakable word of a stretch: a code span or
// any whitespace-free token, with the source lines (0-based) it starts and ends on
#[derive(Debug)]
struct Unit {
    text: String,
    width: usize,
    first: usize,
    last: usize,
}

// spec: canon-kit/SPEC.md §check-md-line-width — the stretch's content, each line past its prefix,
// cut into units: whitespace separates them except inside a code span, which a backtick run opens
// and the next run of the same length closes
fn units(parts: &[(usize, &str)]) -> Vec<Unit> {
    let mut joined = String::new();
    let mut starts: Vec<(usize, usize)> = Vec::new();
    for (k, (line, text)) in parts.iter().enumerate() {
        if k > 0 {
            joined.push('\n');
        }
        starts.push((joined.len(), *line));
        joined.push_str(text);
    }
    let line_at = |at: usize| starts.iter().rev().find(|(s, _)| *s <= at).map_or(0, |(_, l)| *l);
    let b = joined.as_bytes();
    let ws = |c: u8| matches!(c, b' ' | b'\t' | b'\n');
    let run_at = |i: usize| b[i..].iter().take_while(|&&c| c == b'`').count();
    let mut out = Vec::new();
    let mut i = 0usize;
    while i < b.len() {
        if ws(b[i]) {
            i += 1;
            continue;
        }
        let start = i;
        while i < b.len() && !ws(b[i]) {
            match b[i] {
                b'\\' if i + 1 < b.len() && !ws(b[i + 1]) => i += 2,
                b'`' => {
                    let run = run_at(i);
                    let mut k = i + run;
                    let mut close = None;
                    while k < b.len() {
                        if b[k] == b'`' {
                            let r = run_at(k);
                            if r == run {
                                close = Some(k + r);
                                break;
                            }
                            k += r;
                        } else {
                            k += 1;
                        }
                    }
                    i = close.unwrap_or(i + run);
                }
                _ => i += 1,
            }
        }
        let text = joined[start..i].replace('\n', " ");
        out.push(Unit { width: text.chars().count(), text, first: line_at(start), last: line_at(i - 1) });
    }
    out
}

// spec: canon-kit/SPEC.md §check-md-line-width — the most units from `start` one line holds, never
// fewer than one, so an over-width unit takes a line of its own
fn fit(units: &[Unit], start: usize, prefix: usize, width: usize) -> usize {
    let mut used = prefix + units[start].width;
    let mut end = start + 1;
    while end < units.len() && used + 1 + units[end].width <= width {
        used += 1 + units[end].width;
        end += 1;
    }
    end
}

fn compose(prefix: &str, units: &[Unit]) -> String {
    let mut s = prefix.to_string();
    for (k, u) in units.iter().enumerate() {
        if k > 0 {
            s.push(' ');
        }
        s.push_str(&u.text);
    }
    s
}

// spec: canon-kit/SPEC.md §check-md-line-width — the hazard test is the unwrap scanner itself:
// the candidate lines, read after everything above them, as it reads each
fn read_after(above: &[String], next: &[&str], leads: &[String]) -> Vec<Line> {
    let text: String = above.iter().map(String::as_str).chain(next.iter().copied()).flat_map(|l| [l, "\n"]).collect();
    let verdicts = md_unwrapped::scan(&text, leads);
    verdicts[verdicts.len() - next.len()..].to_vec()
}

#[derive(Clone, Copy)]
enum Origin {
    Kept(usize),
    Opens(usize),
    Fills(usize),
}

// spec: canon-kit/SPEC.md §check-md-line-width — the re-fill of one text at one width: the text
// with each finding's stretch re-filled, or each line (1-based) that cannot be, with why
fn refill(text: &str, width: usize, leads: &[String]) -> Result<String, Vec<(usize, &'static str)>> {
    let findings = md_line_width::scan(text, width);
    if findings.is_empty() {
        return Ok(text.to_string());
    }
    let src: Vec<(&str, &str)> = text
        .split_inclusive('\n')
        .map(|l| {
            let body = l.strip_suffix('\n').map_or(l, |b| b.strip_suffix('\r').unwrap_or(b));
            (body, &l[body.len()..])
        })
        .collect();
    let verdicts = md_unwrapped::scan(text, leads);
    let (held, marked) = md_line_width::valve_windows(text);
    let barrier = |i: usize| held.contains(&(i + 1)) || marked.contains(&(i + 1));
    let mut refused: Vec<(usize, &'static str)> = Vec::new();
    for o in &findings {
        if o.reasonless {
            refused.push((o.line, NO_REASON));
        } else if !verdicts[o.line - 1].para {
            refused.push((o.line, NO_PARAGRAPH));
        }
    }
    if !refused.is_empty() {
        return Err(refused);
    }
    let mut segments: Vec<(usize, usize)> = Vec::new();
    let mut open: Option<usize> = None;
    for (i, v) in verdicts.iter().enumerate() {
        if open.is_some() && v.para && v.soft && !barrier(i) {
            continue;
        }
        if let Some(a) = open.take() {
            segments.push((a, i - 1));
        }
        if v.para && !barrier(i) {
            open = Some(i);
        }
    }
    if let Some(a) = open {
        segments.push((a, verdicts.len() - 1));
    }
    let mut out: Vec<String> = Vec::new();
    let mut terms: Vec<&str> = Vec::new();
    let mut origin: Vec<Origin> = Vec::new();
    let mut next = 0usize;
    for (a, b) in segments {
        let over: Vec<usize> = findings.iter().map(|o| o.line - 1).filter(|l| (a..=b).contains(l)).collect();
        let (Some(&first), Some(&last)) = (over.first(), over.last()) else { continue };
        keep(&src, next..first, &mut out, &mut terms, &mut origin);
        let kept = match stretch(&src, &verdicts, (first, last, b), width, leads, &mut out) {
            Ok(kept) => kept,
            Err(why) => {
                refused.push((first + 1, why));
                out.truncate(origin.len());
                first
            }
        };
        let term = if src[first].1.is_empty() { "\n" } else { src[first].1 };
        let filled = out.len() - origin.len();
        for k in 0..filled {
            let at_end = k + 1 == filled && kept == b + 1;
            terms.push(if at_end { src[b].1 } else { term });
            origin.push(if k == 0 { Origin::Opens(first) } else { Origin::Fills(first) });
        }
        keep(&src, kept..b + 1, &mut out, &mut terms, &mut origin);
        next = b + 1;
    }
    keep(&src, next..src.len(), &mut out, &mut terms, &mut origin);
    if !refused.is_empty() {
        return Err(refused);
    }
    let filled: String = out.iter().zip(&terms).map(|(l, t)| format!("{}{}", l, t)).collect();
    verify(&filled, width, leads, &verdicts, &origin)?;
    Ok(filled)
}

fn keep<'a>(
    src: &[(&'a str, &'a str)],
    lines: std::ops::Range<usize>,
    out: &mut Vec<String>,
    terms: &mut Vec<&'a str>,
    origin: &mut Vec<Origin>,
) {
    for (i, &(body, term)) in src.iter().enumerate().take(lines.end).skip(lines.start) {
        out.push(body.to_string());
        terms.push(term);
        origin.push(Origin::Kept(i));
    }
}

// spec: canon-kit/SPEC.md §check-md-line-width — one stretch, source lines `first..=end` with its
// last finding on `last`, filled greedily onto `out`; answers the first source line kept as written
fn stretch(
    src: &[(&str, &str)],
    verdicts: &[Line],
    (first, last, end): (usize, usize, usize),
    width: usize,
    leads: &[String],
    out: &mut Vec<String>,
) -> Result<usize, &'static str> {
    let line = src[first].0;
    let qat = strip_quotes(line).1;
    let mut p = verdicts[first].content;
    if !verdicts[first].soft && is_list_marker(&line[p..]) {
        p += line[p..].find([' ', '\t']).unwrap_or(line.len() - p);
        p = line.len() - line[p..].trim_start_matches([' ', '\t']).len();
    }
    let lead = &line[..p];
    let later: String = line[..qat].chars().chain(line[qat..p].chars().map(|c| if c == '\t' { '\t' } else { ' ' })).collect();
    let parts: Vec<(usize, &str)> = (first..=end)
        .map(|i| (i, if i == first { &line[p..] } else { &src[i].0[verdicts[i].content..] }))
        .map(|(i, s)| (i, s.trim_end_matches([' ', '\t'])))
        .collect();
    let units = units(&parts);
    let tail = &src[end].0[src[end].0.trim_end_matches([' ', '\t']).len()..];
    let (lead_w, later_w) = (lead.chars().count(), later.chars().count());
    let above = out.len();
    let opener = verdicts[first].soft;
    let holds = |out: &[String], lines: &[&str]| {
        let opens = out.len() == above;
        read_after(out, lines, leads).iter().enumerate().all(|(k, v)| if k == 0 && opens { v.para && v.soft == opener } else { v.soft })
    };
    let mut start = 0usize;
    while start < units.len() {
        let (prefix, prefix_w) = if out.len() == above { (lead, lead_w) } else { (later.as_str(), later_w) };
        let greedy = fit(&units, start, prefix_w, width);
        let mut chosen = None;
        for e in (start + 1..=greedy).rev() {
            let filled = compose(prefix, &units[start..e]);
            if e == units.len() {
                let closing = format!("{}{}", filled, tail);
                if (e == start + 1 || closing.chars().count() <= width) && holds(out, &[&closing]) {
                    chosen = Some((e, closing));
                    break;
                }
                continue;
            }
            let following = compose(&later, &units[e..fit(&units, e, later_w, width)]);
            if holds(out, &[&filled, &following]) {
                chosen = Some((e, filled));
                break;
            }
        }
        let (e, filled) = chosen.ok_or(NO_BREAK)?;
        out.push(filled);
        start = e;
        if start < units.len() {
            let s = units[start - 1].last;
            if s >= last && units[start].first > s && read_after(out, &[src[s + 1].0], leads)[0] == verdicts[s + 1] {
                return Ok(s + 1);
            }
        }
    }
    Ok(end + 1)
}

// spec: canon-kit/SPEC.md §check-md-line-width — the postcondition, checked before anything is
// written: the gate reads the result clean, and the unwrap scanner reads every kept line as it
// read it before and every re-filled line as the paragraph text it was
fn verify(filled: &str, width: usize, leads: &[String], before: &[Line], origin: &[Origin]) -> Result<(), Vec<(usize, &'static str)>> {
    let source = |o: Origin| match o {
        Origin::Kept(i) | Origin::Opens(i) | Origin::Fills(i) => i + 1,
    };
    let over: Vec<(usize, &'static str)> =
        md_line_width::scan(filled, width).iter().map(|o| (source(origin[o.line - 1]), NO_FIT)).collect();
    if !over.is_empty() {
        return Err(over);
    }
    let after = md_unwrapped::scan(filled, leads);
    for (v, &o) in after.iter().zip(origin) {
        let holds = match o {
            Origin::Kept(i) => v.soft == before[i].soft && v.para == before[i].para,
            Origin::Opens(i) => v.para && v.soft == before[i].soft,
            Origin::Fills(_) => v.soft,
        };
        if !holds {
            return Err(vec![(source(o), REREAD)]);
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn words(text: &str) -> Vec<String> {
        text.lines().flat_map(|l| l[strip_quotes(l).1..].split_whitespace().map(String::from).collect::<Vec<_>>()).collect()
    }

    fn wrap(text: &str, width: usize) -> String {
        let filled = refill(text, width, &[]).unwrap_or_else(|e| panic!("refused {:?} for {:?}", e, text));
        assert!(md_line_width::scan(&filled, width).is_empty(), "gate red after:\n{}", filled);
        assert_eq!(words(text), words(&filled), "words moved:\n{}", filled);
        assert_eq!(refill(&filled, width, &[]).as_deref(), Ok(filled.as_str()), "a second run changed:\n{}", filled);
        filled
    }

    fn refused(text: &str, width: usize) -> Vec<usize> {
        refill(text, width, &[]).expect_err("must refuse").iter().map(|(n, _)| *n).collect()
    }

    // spec: canon-kit/SPEC.md §check-md-line-width — a malformed argv refuses before the knob read,
    // so none reaches a file
    #[test]
    fn a_malformed_argv_refuses_with_the_usage() {
        let _knobs = crate::knobenv::lock();
        for args in [&[][..], &["--write"], &["--help"], &["a.md", "--b.md"]] {
            let argv: Vec<String> = args.iter().map(|a| a.to_string()).collect();
            let fault = emit(&argv).expect_err("a malformed argv must refuse");
            assert_eq!(fault.message, USAGE, "{:?}", args);
            assert_eq!(fault.status(), crate::exit::USAGE, "{:?}", args);
        }
    }

    #[test]
    fn a_clean_file_is_byte_identical() {
        for text in ["short\n", "short\r\nlines\r\n", "no newline at end", "# a heading far past the width\n"] {
            assert_eq!(refill(text, 20, &[]).as_deref(), Ok(text));
        }
    }

    #[test]
    fn a_stretch_opens_at_the_first_finding_and_runs_to_the_paragraph_end() {
        let text = "Kept as written.\nThis line runs well past the twenty-column width.\nshort tail\n\nNext para.\n";
        assert_eq!(
            wrap(text, 20),
            "Kept as written.\nThis line runs well\npast the\ntwenty-column width.\nshort tail\n\nNext para.\n"
        );
    }

    #[test]
    fn a_list_item_continues_at_its_content_column() {
        assert_eq!(wrap("- one two three four five six\n", 14), "- one two\n  three four\n  five six\n");
        assert_eq!(wrap("10. one two three four five\n", 14), "10. one two\n    three four\n    five\n");
        assert_eq!(wrap("- item\n  one two three four five six\n", 14), "- item\n  one two\n  three four\n  five six\n");
    }

    #[test]
    fn a_block_quote_repeats_its_markers() {
        assert_eq!(wrap("> one two three four five six\n", 14), "> one two\n> three four\n> five six\n");
        assert_eq!(wrap("> > - one two three four five\n", 16), "> > - one two\n> >   three four\n> >   five\n");
    }

    #[test]
    fn a_code_span_is_one_word() {
        assert_eq!(wrap("see `a b c d` and more words here\n", 14), "see `a b c d`\nand more words\nhere\n");
        assert_eq!(wrap("x ``a ` b`` y z w v\n", 12), "x ``a ` b``\ny z w v\n");
    }

    #[test]
    fn an_over_width_token_takes_a_line_of_its_own() {
        let long = "x".repeat(30);
        let text = format!("aaa bbb ccc ddd eee\nfff {} ggg\n", long);
        assert_eq!(wrap(&text, 12), format!("aaa bbb ccc\nddd eee fff\n{}\nggg\n", long));
    }

    #[test]
    fn a_break_backs_off_a_block_start() {
        assert_eq!(wrap("aaaa bbbb - cc dd\n", 10), "aaaa\nbbbb - cc\ndd\n");
        assert_eq!(wrap("aaaa bbbb # cc dd\n", 10), "aaaa\nbbbb # cc\ndd\n");
        assert_eq!(wrap("aaaa bbbb 1. cc dd\n", 10), "aaaa\nbbbb 1. cc\ndd\n");
        assert_eq!(wrap("aaaa bbbb = cccccccccc\n", 10), "aaaa\nbbbb =\ncccccccccc\n");
        assert_eq!(wrap("aaaa bbbb == cccccccccc\n", 10), "aaaa\nbbbb ==\ncccccccccc\n");
        assert_eq!(wrap("aaaa bbbb = cc dd\n", 10), "aaaa bbbb\n= cc dd\n");
    }

    #[test]
    fn a_break_backs_off_a_trailing_backslash() {
        assert_eq!(wrap("aaaa bb\\ cc dd ee\n", 10), "aaaa\nbb\\ cc dd\nee\n");
    }

    #[test]
    fn a_hard_break_ends_the_stretch_and_keeps_its_marker() {
        assert_eq!(wrap("one two three four  \nfive\n", 10), "one two\nthree\nfour  \nfive\n");
        assert_eq!(wrap("one two three four\\\nfive\n", 10), "one two\nthree\nfour\\\nfive\n");
    }

    #[test]
    fn the_fill_stops_early_where_a_line_ends_on_a_source_line_s_last_word() {
        let text = "one two three four five six\nseven\neight nine\n";
        assert_eq!(wrap(text, 14), "one two three\nfour five six\nseven\neight nine\n");
    }

    #[test]
    fn a_valve_held_line_inside_a_stretch_stays_as_written() {
        let held = "a command no wrap may split <!-- line-width-exempt: a pasted command -->";
        let text = format!("one two three four five\n{}\nthe line it holds stays too\nsix seven eight nine ten\n", held);
        assert_eq!(
            wrap(&text, 14),
            format!("one two three\nfour five\n{}\nthe line it holds stays too\nsix seven\neight nine ten\n", held)
        );
    }

    #[test]
    fn a_crlf_file_keeps_its_line_endings() {
        assert_eq!(wrap("one two three four\r\nfive\r\n", 10), "one two\r\nthree four\r\nfive\r\n");
    }

    #[test]
    fn an_unfillable_line_is_refused_naming_it() {
        assert_eq!(refused("intro\n`a b c d e f g h i j`\n", 12), vec![2]);
        assert_eq!(refused("<!-- line-width-exempt: -->\none two three four five\n", 12), vec![2]);
        assert_eq!(refused("<div>\none two three four five\n</div>\n", 12), vec![2]);
        assert_eq!(refused("    one two three four five\n", 12), vec![1]);
    }

    // spec: canon-kit/SPEC.md §check-md-line-width — the four invariants over the gate's fixture
    // trees: each file either re-fills to the gate's clean verdict with its words in place and a
    // second run unchanged, or refuses naming exactly its lines no re-fill owns
    #[test]
    fn the_invariants_hold_over_both_fixture_trees() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../canon-kit/gate-tests/check-md-line-width");
        let cases: [(&str, &str, usize, &[usize]); 4] = [
            ("good", "docs/a.md", 40, &[]),
            ("good", "guide/b.md", 60, &[]),
            ("bad", "docs/a.md", 40, &[7, 18]),
            ("bad", "guide/b.md", 60, &[]),
        ];
        for (tree, file, width, refuses) in cases {
            let text = std::fs::read_to_string(root.join(tree).join(file)).expect("fixture");
            if refuses.is_empty() {
                let filled = wrap(&text, width);
                if tree == "good" {
                    assert_eq!(filled, text, "{}/{}", tree, file);
                }
            } else {
                assert_eq!(refused(&text, width), refuses, "{}/{}", tree, file);
            }
        }
    }
}
