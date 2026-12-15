// spec: canon-kit/SPEC.md §check-docs-page-length — no declared page runs past the configured
// word bound
use crate::exit::Fault;
use crate::spec;
use crate::walk;
use std::path::Path;

const PAGES_KNOB: &str = "CANON_KIT_PAGE_LENGTH_PAGES";
const EXCLUDE_KNOB: &str = "CANON_KIT_PAGE_LENGTH_EXCLUDE";
const MAX_KNOB: &str = "CANON_KIT_PAGE_LENGTH_MAX_WORDS";

pub fn run(args: &[String]) -> i32 {
    match rule(args) {
        Ok(rc) => rc,
        Err(e) => {
            eprintln!("check-docs-page-length: {}", e);
            e.status()
        }
    }
}

fn rule(args: &[String]) -> Result<i32, Fault> {
    let root = args.first().map(String::as_str).unwrap_or(".");
    if !Path::new(root).is_dir() {
        return Err(Fault::refused(format!("not a directory: {}", root)));
    }
    let bound = parse_bound(&crate::walk::knob_scalar(MAX_KNOB).map_err(Fault::refused)?).map_err(Fault::refused)?;
    let excluded = expand(root, &crate::walk::knob_array(EXCLUDE_KNOB).map_err(Fault::refused)?).map_err(Fault::input)?;
    let pages: Vec<String> = expand(root, &crate::walk::knob_array(PAGES_KNOB).map_err(Fault::refused)?)
        .map_err(Fault::input)?
        .into_iter()
        .filter(|p| !excluded.contains(p))
        .collect();

    let Some(bound) = bound else {
        println!(
            "DOCS-PAGE-LENGTH: clean (not applicable: {} page(s), nothing asserted: {} is off)",
            pages.len(),
            MAX_KNOB
        );
        return Ok(0);
    };

    let mut counts: Vec<(String, usize)> = Vec::new();
    for page in pages {
        let n = page_words(&read_page(&page).map_err(Fault::input)?);
        counts.push((page, n));
    }
    let over: Vec<&(String, usize)> = counts.iter().filter(|(_, n)| *n > bound).collect();
    if !over.is_empty() {
        println!(
            "check-docs-page-length: {} page(s) past {} word(s):",
            over.len(),
            bound
        );
        for (page, n) in &over {
            println!("  {}: {} word(s), the bound is {}", page, n, bound);
        }
        println!("  help: shorten the page, or split it into a parent and sub-pages.");
        return Ok(1);
    }
    let longest = match counts.iter().max_by_key(|(_, n)| *n) {
        Some((page, n)) => format!(", the longest {} at {}", page, n),
        None => String::new(),
    };
    println!(
        "DOCS-PAGE-LENGTH: clean ({} page(s), none past {} word(s){})",
        counts.len(),
        bound,
        longest
    );
    Ok(0)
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
