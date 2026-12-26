// spec: canon-kit/SPEC.md §check-docs-page-length — no declared page runs past the configured
// word bound, under an optional per-page ceiling
use crate::exit::Fault;
use crate::knobs::{self, Binding};
use crate::ledger::{self, Row};
use crate::spec;
use crate::walk;
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

const PAGES_KNOB: &str = "CANON_KIT_PAGE_LENGTH_PAGES";
const EXCLUDE_KNOB: &str = "CANON_KIT_PAGE_LENGTH_EXCLUDE";
const MAX_KNOB: &str = "CANON_KIT_PAGE_LENGTH_MAX_WORDS";
pub const CEILING_KNOB: &str = "CANON_KIT_PAGE_LENGTH_CEILING_FILE";
const STALE_KNOB: &str = "CANON_KIT_PAGE_LENGTH_STALE_EXCLUDE";
const PUBLISHED_KNOB: &str = "CANON_KIT_LINK_ROOT";

pub fn run(args: &[String]) -> i32 {
    match rule(args) {
        Ok(rc) => rc,
        Err(e) => {
            eprintln!("check-docs-page-length: {}", e);
            e.status()
        }
    }
}

type Lengths = Vec<(String, Option<usize>)>;

enum Measure {
    Off { pages: usize },
    Words { bound: usize, counts: Vec<(String, usize)>, corpus: Corpus },
}

// spec: canon-kit/SPEC.md §check-docs-page-length — every page a pattern matches, one page however
// many spellings reach it and named by the shortest, and of those the ones each exclude entry drops,
// in the entries' order
struct Corpus {
    matched: BTreeSet<String>,
    dropped: Vec<BTreeSet<String>>,
}

impl Corpus {
    fn read(root: &str) -> Result<Corpus, Fault> {
        let here = walk::cwd().map_err(Fault::input)?;
        let mut pages: BTreeMap<String, String> = BTreeMap::new();
        for page in expand(root, &walk::knob_array(PAGES_KNOB).map_err(Fault::refused)?).map_err(Fault::input)? {
            let named = pages.entry(walk::file_key(&here, &page)).or_insert_with(|| page.clone());
            if page.len() < named.len() {
                *named = page;
            }
        }
        let mut dropped = Vec::new();
        for entry in walk::knob_array(EXCLUDE_KNOB).map_err(Fault::refused)? {
            let drops = expand(root, &[entry]).map_err(Fault::input)?;
            dropped.push(drops.iter().filter_map(|p| pages.get(&walk::file_key(&here, p)).cloned()).collect());
        }
        Ok(Corpus { matched: pages.into_values().collect(), dropped })
    }

    fn excluded(&self) -> BTreeSet<&String> {
        self.dropped.iter().flatten().collect()
    }

    fn declared(&self) -> Vec<String> {
        let excluded = self.excluded();
        self.matched.iter().filter(|p| !excluded.contains(p)).cloned().collect()
    }
}

// spec: canon-kit/SPEC.md §check-docs-page-length — the count each page's ceiling row must equal,
// zero where the bound alone holds the page, off the gate's own measure
pub fn row_counts(root: &str) -> Result<BTreeMap<String, usize>, Fault> {
    match measure(root)? {
        Measure::Off { .. } => Err(Fault::refused(format!("{} is off, so its ceiling is not read", MAX_KNOB))),
        Measure::Words { bound, counts, .. } => Ok(counts
            .iter()
            .map(|(page, n)| (walk::rel_under(root, page).unwrap_or(page).to_string(), if *n > bound { *n } else { 0 }))
            .collect()),
    }
}

// spec: canon-kit/SPEC.md §check-docs-page-length — the bound and every page's words: the one corpus
// walk and count the gate and `--emit lower-ceiling` share
fn measure(root: &str) -> Result<Measure, Fault> {
    let bound = parse_bound(&crate::walk::knob_scalar(MAX_KNOB).map_err(Fault::refused)?).map_err(Fault::refused)?;
    let corpus = Corpus::read(root)?;
    let pages = corpus.declared();

    let Some(bound) = bound else {
        return Ok(Measure::Off { pages: pages.len() });
    };
    let mut counts: Vec<(String, usize)> = Vec::new();
    for page in pages {
        let n = page_words(&read_page(&page).map_err(Fault::input)?);
        counts.push((page, n));
    }
    Ok(Measure::Words { bound, counts, corpus })
}

fn rule(args: &[String]) -> Result<i32, Fault> {
    let root = args.first().map(String::as_str).unwrap_or(".");
    if !Path::new(root).is_dir() {
        return Err(Fault::refused(format!("not a directory: {}", root)));
    }
    let (bound, counts, corpus) = match measure(root)? {
        Measure::Off { pages } => {
            println!("DOCS-PAGE-LENGTH: clean (not applicable: {} page(s), nothing asserted: {} is off)", pages, MAX_KNOB);
            return Ok(0);
        }
        Measure::Words { bound, counts, corpus } => (bound, counts, corpus),
    };
    let left_out: BTreeMap<String, Result<usize, String>> =
        corpus.excluded().into_iter().map(|p| (p.clone(), spec::read_text(Path::new(p)).map(|t| page_words(&t)))).collect();
    let finished = finished_exclusions(&corpus, &left_out, bound)?;
    let lengths: Vec<(&str, Option<usize>)> = counts.iter().map(|(p, n)| (p.as_str(), Some(*n))).collect();
    let longest = longest(&lengths);
    let ceiling_file = walk::knob_refused(CEILING_KNOB)?;
    let clean = if !ceiling_file.is_empty() {
        let rows = ledger::ceiling(&ceiling_file, CEILING_KNOB)?;
        let (held, findings) = against_rows(root, &ceiling_file, &counts, &rows, bound);
        if !findings.is_empty() {
            println!(
                "check-docs-page-length: {} page(s) disagree with the ceiling in {} — a page past {} word(s) must equal its row:",
                findings.len(),
                ceiling_file,
                bound
            );
            for f in &findings {
                println!("  {}", f);
            }
            println!(
                "  help: shorten a page that grew, or split it into a parent and sub-pages. A pass that shortens a page writes its lowered row in the same commit, so the slack cannot hide a later growth: '{}' writes it, and raises no row. Every page past the bound: '{}= {}'.",
                super::door_command("--emit lower-ceiling --write check-docs-page-length").map_err(Fault::refused)?,
                CEILING_KNOB,
                super::door_command("--only check-docs-page-length").map_err(Fault::refused)?
            );
        }
        findings.is_empty().then(|| {
            format!("{} page(s), {} held at a ceiling row in {}, no other past {} word(s){}", counts.len(), held, ceiling_file, bound, longest)
        })
    } else {
        let over: Vec<&(String, usize)> = counts.iter().filter(|(_, n)| *n > bound).collect();
        if !over.is_empty() {
            println!("check-docs-page-length: {} page(s) past {} word(s):", over.len(), bound);
            for (page, n) in &over {
                println!("  {}: {} word(s), the bound is {}", page, n, bound);
            }
            println!("  help: shorten the page, or split it into a parent and sub-pages.");
        }
        over.is_empty().then(|| format!("{} page(s), none past {} word(s){}", counts.len(), bound, longest))
    };
    if !finished.is_empty() {
        println!("check-docs-page-length: {} exclude entry(ies) whose every dropped page is within {} word(s):", finished.len(), bound);
        for f in &finished {
            println!("  {}", f);
        }
        println!("  help: delete the entry, or bind it with `permanent:<reason>` where the page is left out for good.");
        return Ok(1);
    }
    let Some(clean) = clean else {
        return Ok(1);
    };
    println!("DOCS-PAGE-LENGTH: clean ({}{})", clean, left_out_report(root, &corpus, &left_out)?);
    Ok(0)
}

// spec: canon-kit/SPEC.md §check-docs-page-length — `, the longest <page> at <n>`, empty where no
// page's words were read
fn longest(lengths: &[(&str, Option<usize>)]) -> String {
    match lengths.iter().filter_map(|(p, n)| n.map(|n| (p, n))).max_by_key(|(_, n)| *n) {
        Some((page, n)) => format!(", the longest {} at {}", page, n),
        None => String::new(),
    }
}

// spec: canon-kit/SPEC.md §check-docs-page-length — one finding per exclude entry whose every
// dropped page is within the bound, a `permanent:` one never judged
fn finished_exclusions(corpus: &Corpus, words: &BTreeMap<String, Result<usize, String>>, bound: usize) -> Result<Vec<String>, Fault> {
    if walk::knob_scalar(STALE_KNOB).map_err(Fault::refused)? != "on" {
        return Ok(Vec::new());
    }
    let entries = knobs::class_bindings(EXCLUDE_KNOB).map_err(Fault::refused)?;
    let mut out = Vec::new();
    for ((entry, binding), pages) in entries.iter().zip(&corpus.dropped) {
        if pages.is_empty() || matches!(binding, Some(Binding::Permanent(_))) {
            continue;
        }
        let mut read = Vec::new();
        for page in pages {
            read.push((page, *words[page].as_ref().map_err(|e| Fault::input(format!("{}, so the exclude entry {} that drops it is not judged", e, entry)))?));
        }
        if read.iter().all(|(_, n)| *n <= bound) {
            let pages: Vec<String> = read.iter().map(|(p, n)| format!("{} at {} word(s)", p, n)).collect();
            out.push(format!("{}: drops {}, the bound is {}", entry, pages.join(", "), bound));
        }
    }
    Ok(out)
}

// spec: canon-kit/SPEC.md §check-docs-page-length — the clean line's tail: the pages an exclude
// entry drops, the published ones no pattern matches, and the entries that drop none
fn left_out_report(root: &str, corpus: &Corpus, words: &BTreeMap<String, Result<usize, String>>) -> Result<String, Fault> {
    let excluded: Vec<(&str, Option<usize>)> = words.iter().map(|(p, n)| (p.as_str(), n.as_ref().ok().copied())).collect();
    let mut out = format!("; {} excluded{}", excluded.len(), longest(&excluded));
    match unmatched(root, corpus)? {
        Ok(pages) => {
            let lengths: Vec<(&str, Option<usize>)> = pages.iter().map(|(p, n)| (p.as_str(), *n)).collect();
            out.push_str(&format!("; {} published outside every pattern{}", pages.len(), longest(&lengths)));
        }
        Err(e) => out.push_str(&format!("; the published pages outside every pattern not counted: {}", e)),
    }
    match corpus.dropped.iter().filter(|d| d.is_empty()).count() {
        0 => {}
        1 => out.push_str("; 1 exclude entry drops no page"),
        n => out.push_str(&format!("; {} exclude entries drop no page", n)),
    }
    Ok(out)
}

// spec: canon-kit/SPEC.md §check-docs-page-length — the pages under `CANON_KIT_LINK_ROOT` no pattern
// matches, less those marked generated; an unreadable one has no length, an unwalkable tree no count,
// and a page is one page however each knob spells it
fn unmatched(root: &str, corpus: &Corpus) -> Result<Result<Lengths, String>, Fault> {
    let published = walk::knob_scalar(PUBLISHED_KNOB).map_err(Fault::refused)?;
    let published = match published.as_str() {
        "" | "." => Path::new(root).to_path_buf(),
        p => walk::onto(Path::new(root), p),
    };
    if !published.is_dir() {
        return Ok(Ok(Vec::new()));
    }
    let here = match walk::cwd() {
        Ok(here) => here,
        Err(e) => return Ok(Err(e)),
    };
    let matched: BTreeSet<String> = corpus.matched.iter().map(|p| walk::file_key(&here, p)).collect();
    let prune = walk::prune_dirs().map_err(Fault::refused)?;
    Ok(walk::find_pruned(&published, &prune).map(|files| {
        files
            .iter()
            .map(|p| p.display().to_string())
            .filter(|p| p.ends_with(".md") && !matched.contains(&walk::file_key(&here, p)))
            .filter_map(|p| {
                let text = spec::read_text(Path::new(&p)).ok();
                if text.as_deref().is_some_and(spec::marked_generated) {
                    return None;
                }
                let folded = walk::lexical_on(&here, &p, cfg!(windows));
                Some((walk::rel_under(&here, &folded).unwrap_or(&p).to_string(), text.map(|t| page_words(&t))))
            })
            .collect()
    }))
}

// spec: canon-kit/SPEC.md §check-docs-page-length — the ceiling: the count of pages held at their
// row, and one finding per page that disagrees, each carrying the edit that settles it
fn against_rows(root: &str, file: &str, counts: &[(String, usize)], rows: &BTreeMap<String, Row>, bound: usize) -> (usize, Vec<String>) {
    let mut held = 0usize;
    let mut out = Vec::new();
    for (page, n) in counts {
        let n = *n;
        let rel = walk::rel_under(root, page).unwrap_or(page);
        match rows.get(rel) {
            Some(r) if n <= bound => out.push(format!(
                "{}: {} word(s), within the bound of {} — delete its row '{}' at {}:{}",
                page, n, bound, r.spelled(), file, r.line
            )),
            Some(r) if n == r.count => held += 1,
            Some(r) if n > r.count => out.push(format!(
                "{}: {} word(s) against a ceiling row of {} at {}:{} — shorten the page",
                page, n, r.count, file, r.line
            )),
            Some(r) => out.push(format!(
                "{}: {} word(s) against a ceiling row of {} — lower the row at {}:{} to '{} {}'",
                page, n, r.count, file, r.line, n, rel
            )),
            None if n > bound => out.push(format!(
                "{}: {} word(s) and no ceiling row, the bound is {} — shorten or split the page, or hold it at its present length with the row '{} {}'",
                page, n, bound, n, rel
            )),
            None => {}
        }
    }
    (held, out)
}

fn expand(root: &str, globs: &[String]) -> Result<Vec<String>, String> {
    if globs.is_empty() {
        return Ok(Vec::new());
    }
    let mut out: Vec<String> = walk::glob_corpus(Path::new(root), globs)?
        .into_iter()
        .filter(|p| p.is_file())
        .map(|p| spec::strip_dot_slash(&p.display().to_string()))
        .collect();
    out.sort();
    out.dedup();
    Ok(out)
}

// spec: canon-kit/SPEC.md §check-docs-page-length — the bound is a positive integer or `off`
fn parse_bound(raw: &str) -> Result<Option<usize>, String> {
    let t = raw.trim();
    if t == "off" {
        return Ok(None);
    }
    match t.parse::<usize>() {
        Ok(n) if n > 0 => Ok(Some(n)),
        _ => Err(format!("{} is '{}', neither a positive integer nor off", MAX_KNOB, raw)),
    }
}

fn read_page(page: &str) -> Result<String, String> {
    spec::read_text(Path::new(page)).map_err(|e| format!("cannot read declared page {}: {}", page, e))
}

// spec: canon-kit/SPEC.md §check-docs-page-length — the measure: whitespace-separated tokens after
// the front-matter block, HTML comments skipped outside a fence, table rows and fenced blocks
// counted; an opening `---` nothing closes delimits no block, so the page counts whole
fn page_words(text: &str) -> usize {
    let raw: Vec<&str> = text.lines().collect();
    let body = spec::front_matter_span(&raw);
    let mut fence = spec::Fence::default();
    let mut comment = false;
    let mut words = 0usize;
    for line in &raw[body..] {
        if !comment && fence.delimits(line) {
            words += line.split_whitespace().count();
            continue;
        }
        if fence.is_open() {
            words += line.split_whitespace().count();
            continue;
        }
        let table = line.trim_start().starts_with('|');
        let mut rest: &str = line;
        loop {
            if comment {
                match rest.find("-->") {
                    Some(e) => {
                        rest = &rest[e + 3..];
                        comment = false;
                    }
                    None => break,
                }
            } else {
                match rest.find("<!--") {
                    Some(s) => {
                        words += tokens(&rest[..s], table);
                        rest = &rest[s + 4..];
                        comment = true;
                    }
                    None => {
                        words += tokens(rest, table);
                        break;
                    }
                }
            }
        }
    }
    words
}

// spec: canon-kit/SPEC.md §check-docs-page-length — a table row's cell delimiters are markup, not
// words: its tokens split at `|` too, and a token of only `-` and `:` is its separator row's
fn tokens(seg: &str, table: bool) -> usize {
    if !table {
        return seg.split_whitespace().count();
    }
    seg.split(|c: char| c.is_whitespace() || c == '|')
        .filter(|t| t.chars().any(|c| c != '-' && c != ':'))
        .count()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn front_matter_and_comments_are_skipped_and_tables_and_fences_count() {
        let page = "---\ntitle: not counted here\n---\n# One two\n\nthree <!-- skipped\nstill skipped --> four\n\n| five | six |\n\n```sh\nseven <!-- eight -->\n```\n";
        assert_eq!(page_words(page), 13);
    }

    #[test]
    fn a_table_counts_its_cells_whatever_its_spacing() {
        let spaced = "| one | two |\n| --- | :---: |\n| three | four |\n";
        let compact = "|one|two|\n|---|:---:|\n|three|four|\n";
        assert_eq!(page_words(spaced), 4);
        assert_eq!(page_words(compact), 4);
        assert_eq!(page_words("- one --- two\n"), 4);
    }

    #[test]
    fn a_page_with_no_front_matter_counts_from_its_first_line() {
        assert_eq!(page_words("one two\n---\nthree\n"), 4);
    }

    #[test]
    fn an_unclosed_front_matter_rule_delimits_no_block() {
        assert_eq!(page_words("---\ntitle: counted\n\none two\n"), 5);
    }

    #[test]
    fn a_shorter_run_inside_a_longer_fence_is_the_blocks_text() {
        let page = "````md\n```\n<!-- one two three -->\n```\n````\nfour <!-- skipped --> five\n";
        assert_eq!(page_words(page), 11);
    }

    // spec: canon-kit/SPEC.md §check-docs-page-length — the exit-3 unreadable page and the exit-2 bad
    // bound, which a `bad/` fixture held to exit 1 cannot express
    #[test]
    fn an_unreadable_page_and_a_bad_bound_are_refusals() {
        assert!(read_page("no/such/page-length.md")
            .unwrap_err()
            .contains("cannot read declared page"));
        for bad in ["0", "-1", "many", "", "OFF"] {
            assert!(parse_bound(bad).unwrap_err().contains("neither a positive integer nor off"));
        }
        assert_eq!(parse_bound(" 1500 "), Ok(Some(1500)));
        assert_eq!(parse_bound("off"), Ok(None));
    }
}
