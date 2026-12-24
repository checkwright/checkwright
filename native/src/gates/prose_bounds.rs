// spec: canon-kit/SPEC.md §check-prose-bounds — governed prose keeps its sentences and units
// within a bound and states a repeated rule once, under an optional per-file ceiling
use crate::exit::Fault;
use crate::ledger;
use crate::spec;
use crate::walk;
use std::collections::BTreeMap;
use std::path::Path;

pub const CEILING_KNOB: &str = "CANON_KIT_PROSE_BOUND_CEILING_FILE";

pub fn run(args: &[String]) -> i32 {
    match rule(args) {
        Ok(rc) => rc,
        Err(e) => {
            eprintln!("check-prose-bounds: {}", e);
            e.status()
        }
    }
}

use crate::spec::knob_int_or_off as bound;

struct Bounds {
    sentence_max: Option<usize>,
    paragraph_max: Option<usize>,
    repeat_words: Option<usize>,
    repeat_min: usize,
    section_max: Option<usize>,
}
struct Finding {
    line: usize,
    text: String,
}

type Sink = spec::UnitSink;

impl Sink {
    fn section_of(&self, fnr: usize) -> usize {
        self.headings.iter().filter(|h| h.0 < fnr).count()
    }

    fn section_name(&self, idx: usize) -> String {
        match idx {
            0 => "before the first heading".to_string(),
            n => format!("§{}", self.headings[n - 1].1),
        }
    }

    fn judge(&self, text: &str, b: &Bounds) -> Vec<Finding> {
        let mut out: Vec<Finding> = Vec::new();
        for u in &self.units {
            let sec = self.section_name(self.section_of(u.fnr));
            // spec: canon-kit/SPEC.md §check-prose-bounds — assertion A, per sentence
            if let Some(max) = b.sentence_max {
                for (s, e) in spec::sentence_spans(&u.text) {
                    let n = spec::word_count(&u.text[s..e]);
                    if n > max {
                        out.push(Finding {
                            line: u.line_at(s),
                            text: format!("[A] sentence of {} words > {} ({})", n, max, sec),
                        });
                    }
                }
            }
            // spec: canon-kit/SPEC.md §check-prose-bounds — assertion B, per unit
            if let Some(max) = b.paragraph_max {
                let n = spec::word_count(&u.text);
                if n > max {
                    out.push(Finding {
                        line: u.fnr,
                        text: format!("[B] unit of {} words > {} ({})", n, max, sec),
                    });
                }
            }
        }
        if let Some(w) = b.repeat_words {
            out.extend(self.repeats(w, b.repeat_min));
        }
        if let Some(max) = b.section_max {
            out.extend(long_sections(text, max));
        }
        out.sort_by_key(|f| f.line);
        out
    }

    // spec: canon-kit/SPEC.md §check-prose-bounds — assertion C, one finding per section at the
    // first unit carrying a phrase recurring in at least the floor's count of its units
    fn repeats(&self, w: usize, min: usize) -> Vec<Finding> {
        let mut by_section: BTreeMap<usize, Vec<usize>> = BTreeMap::new();
        for (i, u) in self.units.iter().enumerate() {
            by_section.entry(self.section_of(u.fnr)).or_default().push(i);
        }
        let mut out = Vec::new();
        for (sec, members) in by_section {
            if members.len() < min {
                continue;
            }
            let mut seen: BTreeMap<String, Vec<usize>> = BTreeMap::new();
            let mut order: Vec<String> = Vec::new();
            for &ui in &members {
                let words = spec::phrase_words(&self.units[ui].text);
                if words.len() < w {
                    continue;
                }
                for k in 0..=words.len() - w {
                    let key = words[k..k + w].join(" ");
                    let at = seen.entry(key.clone()).or_default();
                    if at.last() != Some(&ui) {
                        if at.is_empty() {
                            order.push(key);
                        }
                        at.push(ui);
                    }
                }
            }
            let hot: Vec<&String> = order.iter().filter(|k| seen[*k].len() >= min).collect();
            if hot.is_empty() {
                continue;
            }
            let first = hot.iter().map(|k| seen[*k][0]).min().unwrap_or(members[0]);
            let merged = merge_overlaps(&hot);
            let shown: Vec<String> = merged.iter().take(3).map(|k| format!("\"{}\"", k)).collect();
            let more = if merged.len() > 3 { format!(" (+{} more)", merged.len() - 3) } else { String::new() };
            out.push(Finding {
                line: self.units[first].fnr,
                text: format!(
                    "[C] a phrase of {} or more words recurs in {} or more units: {}{} ({})",
                    w,
                    min,
                    shown.join(", "),
                    more,
                    self.section_name(sec)
                ),
            });
        }
        out
    }
}

// spec: canon-kit/SPEC.md §check-prose-bounds — C lists the phrases, so a run of overlapping
// windows over one longer phrase is shown as that phrase
fn merge_overlaps(keys: &[&String]) -> Vec<String> {
    let mut out: Vec<Vec<&str>> = Vec::new();
    for k in keys {
        let words: Vec<&str> = k.split(' ').collect();
        if let Some(last) = out.last_mut() {
            if last.len() >= words.len() && last[last.len() + 1 - words.len()..] == words[..words.len() - 1] {
                last.push(words[words.len() - 1]);
                continue;
            }
        }
        out.push(words);
    }
    out.into_iter().map(|w| w.join(" ")).collect()
}

const VALVE: &str = "prose-bound-exempt:";
const READER: spec::ProseReader = spec::ProseReader { tilde: true, front_matter: true };

// spec: canon-kit/SPEC.md §check-prose-bounds — the text D counts, line for line: comments and thematic
// breaks blanked outside a fence, a generated region's markers kept for the walk that reads them
fn countable(text: &str) -> String {
    let lines: Vec<&str> = text.lines().collect();
    let mut fence = spec::Fence::with_tilde();
    let (mut comment, mut under_text) = (false, false);
    let mut out = lines[..spec::front_matter_span(&lines)].join("\n");
    for (i, raw) in lines.iter().copied().enumerate().skip(spec::front_matter_span(&lines)) {
        if i > 0 {
            out.push('\n');
        }
        let marker = spec::is_gen_marker(raw, ":begin") || spec::is_gen_marker(raw, ":end");
        // spec: canon-kit/SPEC.md §check-prose-bounds — a marker line ends in `-->`, so it closes a
        // comment the region left open and is kept all the same
        if marker || !comment && (fence.delimits(raw) || fence.is_open()) {
            out.push_str(raw);
            (comment, under_text) = (false, false);
            continue;
        }
        let (mut kept, mut rest) = (String::new(), raw);
        loop {
            if comment {
                let Some(end) = rest.find("-->") else { break };
                rest = &rest[end + 3..];
                comment = false;
            }
            // spec: canon-kit/SPEC.md §check-prose-bounds — an opener in a code span, one its line indents
            // four columns or more, or one nothing closes, is text; one with text before it closes
            // inside its own paragraph
            let open = spec::mask_code_spans(rest, &[]).find("<!--").filter(|&s| {
                let lead = &rest[..s];
                let inline = !spec::is_blank(&kept) || !spec::is_blank(lead);
                let indented = !inline && rest.len() == raw.len() && (s >= 4 || lead.contains('\t'));
                let closed = || {
                    rest[s + 4..].contains("-->")
                        || lines[i + 1..].iter().take_while(|l| !(inline && spec::is_blank(l))).any(|l| l.contains("-->"))
                };
                !indented && closed()
            });
            let Some(start) = open else {
                kept.push_str(rest);
                break;
            };
            kept.push_str(&rest[..start]);
            rest = &rest[start + 4..];
            comment = true;
        }
        if thematic_break(&kept, under_text) {
            kept.clear();
        }
        let block = spec::prose_heading_level(&kept) > 0 || spec::is_table_row(&kept) || spec::is_list_item(&kept);
        under_text = !block && !spec::is_blank(&kept);
        out.push_str(&kept);
    }
    out
}

// spec: canon-kit/SPEC.md §check-prose-bounds — three or more of one `-`, `*` or `_`, at most three
// spaces in; an unspaced run of `-` under a line of text underlines a heading instead
fn thematic_break(line: &str, under_text: bool) -> bool {
    let t = line.trim_start_matches(' ');
    let mark = t.trim_end();
    line.len() - t.len() <= 3
        && super::md_unwrapped::is_rule(mark)
        && !mark.starts_with('=')
        && !(under_text && mark.bytes().all(|b| b == b'-'))
}

// spec: canon-kit/SPEC.md §check-prose-bounds — assertion D, one finding per section. The walk honours
// no valve, since a valved heading still opens its section; a unit with a valved line leaves the sum
fn long_sections(text: &str, max: usize) -> Vec<Finding> {
    let mut whole = Sink::default();
    spec::walk_prose_text("", &countable(text), &[], READER, &mut whole);
    let lines: Vec<&str> = text.lines().collect();
    let valved = |fnr: usize| lines[fnr.saturating_sub(2)..fnr].iter().any(|l| l.contains(VALVE));
    let first = whole.units.iter().map(|u| u.fnr).min().unwrap_or(1);
    let mut words: BTreeMap<usize, usize> = BTreeMap::new();
    for u in whole.units.iter().filter(|u| !(u.fnr..=u.line_at(usize::MAX)).any(valved)) {
        *words.entry(whole.section_of(u.fnr)).or_default() += spec::word_count(&u.text);
    }
    words
        .into_iter()
        .filter(|(_, n)| *n > max)
        .map(|(sec, n)| Finding {
            line: if sec == 0 { first } else { whole.headings[sec - 1].0 },
            text: format!("[D] section of {} words > {} ({})", n, max, whole.section_name(sec)),
        })
        .filter(|f| !valved(f.line))
        .collect()
}

fn bounds() -> Result<Bounds, Fault> {
    Ok(Bounds {
        sentence_max: bound("CANON_KIT_PROSE_BOUND_SENTENCE_MAX")?,
        paragraph_max: bound("CANON_KIT_PROSE_BOUND_PARAGRAPH_MAX")?,
        repeat_words: bound("CANON_KIT_PROSE_BOUND_REPEAT_WORDS")?,
        repeat_min: bound("CANON_KIT_PROSE_BOUND_REPEAT_MIN")?.unwrap_or(usize::MAX),
        section_max: bound("CANON_KIT_PROSE_BOUND_SECTION_MAX")?,
    })
}

// spec: canon-kit/SPEC.md §check-prose-bounds — the count each governed file's ceiling row must
// equal, zero where the file owes none, off the gate's own findings
pub fn row_counts(root: &str) -> Result<BTreeMap<String, usize>, Fault> {
    Ok(judged(root, &bounds()?)?.into_iter().map(|(rel, fs)| (rel, fs.len())).collect())
}

// spec: canon-kit/SPEC.md §check-prose-bounds — every governed file, by its path under the root, with
// its findings: the one corpus walk and count the gate and `--emit lower-ceiling` share
fn judged(root: &str, b: &Bounds) -> Result<Vec<(String, Vec<Finding>)>, Fault> {
    let globs: Vec<String> = walk::knob_array("CANON_KIT_PROSE_BOUND_GLOBS").map_err(Fault::refused)?
        .into_iter()
        .filter(|g| !g.is_empty())
        .collect();
    let mut files: Vec<(String, String)> = Vec::new();
    if !globs.is_empty() {
        for p in walk::glob_corpus(Path::new(root), &globs).map_err(Fault::input)? {
            let full = p.display().to_string();
            let rel = match walk::rel_under(root, &full) {
                Some(r) => r.to_string(),
                None => spec::strip_dot_slash(&full),
            };
            files.push((full, rel));
        }
    }
    files.sort_by(|a, b| a.1.cmp(&b.1));
    files.dedup_by(|a, b| a.1 == b.1);

    let mut per_file: Vec<(String, Vec<Finding>)> = Vec::new();
    for (full, rel) in files {
        let mut sink = Sink::default();
        let text = spec::read_text(Path::new(&full)).map_err(Fault::input)?;
        spec::walk_prose_text(&full, &text, &[VALVE], READER, &mut sink);
        per_file.push((rel, sink.judge(&text, b)));
    }
    Ok(per_file)
}

fn rule(args: &[String]) -> Result<i32, Fault> {
    let root = args.first().map(String::as_str).unwrap_or(".");
    if !Path::new(root).is_dir() {
        return Err(Fault::refused(format!("not a directory: {}", root)));
    }
    let b = bounds()?;
    let ceiling_file = walk::knob_refused(CEILING_KNOB)?;
    let rows = if ceiling_file.is_empty() { None } else { Some(ledger::ceiling(&ceiling_file, CEILING_KNOB)?) };
    let per_file = judged(root, &b)?;
    if per_file.is_empty() {
        println!("PROSE-BOUNDS: clean (not applicable: 0 governed file(s); nothing scanned)");
        return Ok(0);
    }
    let total: usize = per_file.iter().map(|f| f.1.len()).sum();

    // spec: canon-kit/SPEC.md §check-prose-bounds — D is named only where its bound is set
    let (section, remedy) = match b.section_max {
        Some(_) => ("section, ", " cut the long section, or divide it under headings of its own,"),
        None => ("", ""),
    };
    let help = format!("  help: split the long sentence at its colons and semicolons, break the long unit into paragraphs or bullets,{} and state a rule repeated across a section's units once, above them — or, for a deliberate keep, tag '<!-- prose-bound-exempt: <reason> -->' on the flagged line or the one above. The bounds are the CANON_KIT_PROSE_BOUND_* knobs (canon-kit/SPEC.md §check-prose-bounds).", remedy);
    let Some(rows) = rows else {
        if total == 0 {
            println!("PROSE-BOUNDS: clean ({} governed file(s); no sentence, {}unit or repeated phrase over its bound)", per_file.len(), section);
            return Ok(0);
        }
        println!("check-prose-bounds: {} finding(s) across {} governed file(s):", total, per_file.len());
        for (rel, fs) in &per_file {
            for f in fs {
                println!("{}:{}: {}", rel, f.line, f.text);
            }
        }
        println!("{}", help);
        return Ok(1);
    };

    let mut over: Vec<String> = Vec::new();
    let mut under: Vec<String> = Vec::new();
    let mut held = 0usize;
    for (rel, fs) in &per_file {
        let n = fs.len();
        match rows.get(rel).map(|r| r.count) {
            Some(r) if n == r => held += 1,
            Some(r) if n > r => {
                over.push(format!("{}: {} finding(s) against a ceiling row of {} — shorten the prose:", rel, n, r));
                over.extend(fs.iter().map(|f| format!("{}:{}: {}", rel, f.line, f.text)));
            }
            Some(r) if n == 0 => under.push(format!("{}: no finding against a ceiling row of {} — delete its row", rel, r)),
            Some(r) => under.push(format!("{}: {} finding(s) against a ceiling row of {} — lower the row to '{} {}'", rel, n, r, n, rel)),
            None if n > 0 => {
                over.push(format!("{}: {} finding(s) and no ceiling row — shorten the prose:", rel, n));
                over.extend(fs.iter().map(|f| format!("{}:{}: {}", rel, f.line, f.text)));
            }
            None => {}
        }
    }
    if over.is_empty() && under.is_empty() {
        println!(
            "PROSE-BOUNDS: clean ({} governed file(s); {} finding(s) held at the ceiling rows of {} file(s) in {})",
            per_file.len(),
            total,
            held,
            ceiling_file
        );
        return Ok(0);
    }
    println!("check-prose-bounds: the findings disagree with the ceiling in {} — a row must equal its file's count:", ceiling_file);
    for l in over.iter().chain(under.iter()) {
        println!("{}", l);
    }
    if !over.is_empty() {
        println!("{}", help);
    }
    if !under.is_empty() {
        println!(
            "  help: a pass that removed findings records the lowered row in the same commit, so the slack cannot hide a later regression. '{}' writes it, and raises no row. The worklist is 'CANON_KIT_PROSE_BOUND_CEILING_FILE= {}'.",
            super::door_command("--emit lower-ceiling --write check-prose-bounds").map_err(Fault::refused)?,
            super::door_command("--only check-prose-bounds").map_err(Fault::refused)?
        );
    }
    Ok(1)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn overlapping_windows_show_as_one_phrase() {
        let a = "a b c".to_string();
        let b = "b c d".to_string();
        let c = "x y z".to_string();
        assert_eq!(merge_overlaps(&[&a, &b, &c]), vec!["a b c d", "x y z"]);
    }

    fn sections(text: &str, max: usize) -> Vec<(usize, String)> {
        long_sections(text, max).into_iter().map(|f| (f.line, f.text)).collect()
    }

    // spec: canon-kit/SPEC.md §check-prose-bounds — a section is one heading's own text, summed over
    // its units, and the text before the first heading is one that reports at its first unit
    #[test]
    fn a_section_is_its_own_headings_text_and_nothing_below_a_sub_heading() {
        let text = "---\ntitle: x\n---\n\none two\nthree\n\nfour\n\n# Top\n\none two\n\n- three\n- four\n\n## Sub\n\none two three\n";
        assert_eq!(
            sections(text, 3),
            vec![(5, "[D] section of 4 words > 3 (before the first heading)".to_string()), (10, "[D] section of 6 words > 3 (§Top)".to_string())]
        );
        assert!(sections(text, 6).is_empty());
    }

    // spec: canon-kit/SPEC.md §check-prose-bounds — a held-out block counts nothing, and a `#` line
    // inside a fence opens no section
    #[test]
    fn a_section_counts_no_fence_table_heading_comment_or_generated_region() {
        let text = "# A long heading of many words\n\none `two three` four\n\n```sh\n# not a heading\nfive six\n```\n\n~~~\nseven\n~~~\n\n| eight | nine |\n\n<!-- ten eleven -->\n\n<!-- generated:x:begin -->\ntwelve\n<!-- generated:x:end -->\n\nlast\n";
        assert_eq!(sections(text, 3), vec![(1, "[D] section of 4 words > 3 (§A long heading of many words)".to_string())]);
        assert!(sections(text, 4).is_empty());
    }

    // spec: canon-kit/SPEC.md §check-prose-bounds — a valved unit leaves the sum, a valve at the
    // finding's line exempts the section, and a valved heading's words never join the section above
    #[test]
    fn a_valve_frees_a_unit_a_section_or_the_headless_text() {
        let unit = "# A\n\none two\n\n<!-- prose-bound-exempt: kept -->\nthree four five\n";
        assert!(sections(unit, 2).is_empty());
        let above = "# A\n\none two\n\n<!-- prose-bound-exempt: kept -->\n# B\n\none two three\n\n# C\n\none two three\n";
        assert_eq!(sections(above, 2), vec![(10, "[D] section of 3 words > 2 (§C)".to_string())]);
        let on = "# A\n\none\n\n# B <!-- prose-bound-exempt: kept -->\n\none two three\n";
        assert!(sections(on, 2).is_empty());
        let headless = "<!-- prose-bound-exempt: kept -->\none\n\ntwo three four\n\n# A\n\none\n";
        assert!(sections(headless, 2).is_empty());
    }

    // spec: canon-kit/SPEC.md §check-prose-bounds — the valve frees the whole unit, each wrapped line
    // of it, and the unit after it still counts
    #[test]
    fn a_valve_frees_every_line_of_a_hard_wrapped_unit() {
        let valve = "<!-- prose-bound-exempt: kept -->\n";
        let para = format!("# A\n\n{valve}one two\nthree four\nfive six\n\nseven\n");
        assert_eq!(sections(&para, 0), vec![(1, "[D] section of 1 words > 0 (§A)".to_string())]);
        let item = format!("# A\n\n{valve}- one two\n  three four\n  five\n- six\n");
        assert_eq!(sections(&item, 0), vec![(1, "[D] section of 2 words > 0 (§A)".to_string())]);
        let inline = "# A\n\none two\nthree <!-- prose-bound-exempt: kept --> four\nfive six\n\nseven\n";
        assert_eq!(sections(inline, 0), vec![(1, "[D] section of 1 words > 0 (§A)".to_string())]);
    }

    // spec: canon-kit/SPEC.md §check-prose-bounds — a comment counts nothing on one line or several and
    // opens no section from inside; an opener a fence or a code span holds, or nothing closes, is text
    #[test]
    fn a_comment_counts_nothing_however_many_lines_it_takes() {
        let long = "# A\n\none <!-- two\nthree\n\n# not a heading\n```\nfour --> five\n\nsix <!-- seven --> eight\n";
        assert_eq!(sections(long, 0), vec![(1, "[D] section of 4 words > 0 (§A)".to_string())]);
        let kept = "# A\n\n```html\n<!-- x\n```\n\none `<!--` three\n\n# B\n\none --> three <!-- five\n";
        assert_eq!(
            sections(kept, 0),
            vec![(1, "[D] section of 3 words > 0 (§A)".to_string()), (9, "[D] section of 5 words > 0 (§B)".to_string())]
        );
    }

    // spec: canon-kit/SPEC.md §check-prose-bounds — an opener four columns in is an indented code
    // block's text and hides no section after it; three columns in, it opens a comment
    #[test]
    fn an_opener_in_an_indented_code_block_hides_no_section() {
        let page = |lead: &str| format!("# A\n\n{lead}<!-- sample\n\ntwo three\n\n# B\n\nfour five\n\n<!-- real -->\n\nsix\n");
        for lead in ["    ", "      ", "\t", "  \t"] {
            let lines: Vec<usize> = sections(&page(lead), 2).into_iter().map(|f| f.0).collect();
            assert_eq!(lines, vec![1, 7], "{lead:?}");
        }
        assert_eq!(sections(&page("   "), 0), vec![(1, "[D] section of 1 words > 0 (§A)".to_string())]);
        assert!(sections("# A\n\n    <!-- one whole line -->\n\none\n", 1).is_empty());
    }

    // spec: canon-kit/SPEC.md §check-prose-bounds — an opener that begins its line runs to the next
    // line holding a closer, whatever block that line is in
    #[test]
    fn a_comment_closes_at_the_first_closer_even_inside_a_fence() {
        let page = "# A\n\none\n\n<!-- open\n\n# B\n\n```\ntwo -->\n```\n\nthree\n";
        assert!(sections(page, 1).is_empty(), "{:?}", sections(page, 1));
    }

    // spec: canon-kit/SPEC.md §check-prose-bounds — a thematic break counts nothing, spaced or not and
    // under text too; an underline and a break four spaces in count as they did
    #[test]
    fn a_thematic_break_counts_nothing_and_an_underline_still_does() {
        for mark in ["---", "* * *", "___", "   - - -", "*****"] {
            assert!(sections(&format!("# A\n\none two\n\n{mark}\n\nthree\n"), 3).is_empty(), "{mark:?}");
        }
        for mark in ["***", "- - -"] {
            assert!(sections(&format!("# A\n\none two\n{mark}\nthree\n"), 3).is_empty(), "{mark:?}");
        }
        for mark in ["---", "==="] {
            assert_eq!(sections(&format!("# A\n\none two\n{mark}\n\nthree\n"), 3).len(), 1, "{mark:?}");
        }
        assert!(sections("# A\n---\n- one\n---\n", 2).is_empty());
        assert_eq!(sections("# A\n\n    ---\n", 0).len(), 1);
    }
}
