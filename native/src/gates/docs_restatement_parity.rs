// spec: canon-kit/SPEC.md §check-docs-restatement-parity — every arm and kit-knob token a
// declared restating page carries in its code still occurs in its source
use super::docs_cmd::{block_spans, kit_knob_prefixes, kit_knob_runs};
use crate::exit::Fault;
use crate::spec;
use crate::walk;
use std::collections::BTreeSet;
use std::path::Path;

pub fn run(args: &[String]) -> i32 {
    match rule(args) {
        Ok(rc) => rc,
        Err(e) => {
            eprintln!("check-docs-restatement-parity: {}", e);
            e.status()
        }
    }
}

// consumer-value-exempt: the README beside a restating page, the pairing the rule itself states
const SOURCE: &str = "README.md";

fn rule(args: &[String]) -> Result<i32, Fault> {
    let root = args.first().map(String::as_str).unwrap_or(".");
    if !Path::new(root).is_dir() {
        return Err(Fault::refused(format!("not a directory: {}", root)));
    }
    let globs = crate::walk::knob_array("CANON_KIT_RESTATEMENT_PAGES").map_err(Fault::refused)?;
    let mut pages: Vec<String> = if globs.is_empty() {
        Vec::new()
    } else {
        walk::glob_corpus(Path::new(root), &globs).map_err(Fault::input)?
            .into_iter()
            .filter(|p| p.is_file())
            .map(|p| spec::strip_dot_slash(&p.display().to_string()))
            .collect()
    };
    pages.sort();
    pages.dedup();

    let map = walk::knob_map(SOURCES_KNOB).map_err(Fault::refused)?;
    let pairs = pair(root, &pages, &map).map_err(Fault::refused)?;
    let prefixes = kit_knob_prefixes().map_err(Fault::refused)?;
    let mut bad: Vec<String> = Vec::new();
    let mut ntok = 0usize;
    for (page, source) in &pairs {
        let src = spec::read_text(Path::new(source)).map_err(Fault::input)?;
        let held = source_tokens(&src, &prefixes);
        let text = spec::read_text(Path::new(page)).map_err(Fault::input)?;
        for (ln, tok) in page_tokens(&text, &prefixes) {
            ntok += 1;
            if !held.contains(&tok) {
                bad.push(format!("{}:{}: '{}' occurs nowhere in {}", page, ln, tok, source));
            }
        }
    }

    if !bad.is_empty() {
        println!("check-docs-restatement-parity: a restating page names a token its source no longer carries:");
        for b in &bad {
            println!("  {}", b);
        }
        println!("  help: the source is the owner — re-spell the page's code to the arm or knob the source now names, or drop the token from the page; the page may carry a subset, never a token its source lacks.");
        return Ok(1);
    }
    if pairs.is_empty() {
        println!("DOCS-RESTATEMENT-PARITY: clean (not applicable: no declared restating page — 0 token(s) to hold)");
        return Ok(0);
    }
    println!("DOCS-RESTATEMENT-PARITY: clean ({} page(s), {} token(s) held to their source)", pairs.len(), ntok);
    Ok(0)
}

const SOURCES_KNOB: &str = "CANON_KIT_RESTATEMENT_SOURCES";

// spec: canon-kit/SPEC.md §check-docs-restatement-parity — a page's map key is its path from the
// root, the root spelled with or without a leading `./` as the pages are
fn page_key(root: &str, page: &str) -> String {
    if root == "." {
        return page.to_string();
    }
    let base = spec::strip_dot_slash(root.trim_end_matches('/'));
    page.strip_prefix(base.as_str()).and_then(|r| r.strip_prefix('/')).unwrap_or(page).to_string()
}

// spec: canon-kit/SPEC.md §check-docs-restatement-parity — a page's source is the file the map
// names for it, else the README beside it; a page with no source and a key naming no declared
// page are configuration errors, never a pass, so every page is paired before any compare
fn pair(root: &str, pages: &[String], map: &[(String, String)]) -> Result<Vec<(String, String)>, String> {
    let rel = |p: &str| page_key(root, p);
    for (key, _) in map {
        if !pages.iter().any(|p| rel(p) == *key) {
            return Err(format!(
                "{}[{}] names no declared restating page (CANON_KIT_RESTATEMENT_PAGES): drop the key or declare the page",
                SOURCES_KNOB, key
            ));
        }
    }
    let mut pairs: Vec<(String, String)> = Vec::new();
    for page in pages {
        let key = rel(page);
        let source = match map.iter().find(|(k, _)| *k == key) {
            Some((_, v)) => {
                let s = if root == "." { v.clone() } else { walk::child(Path::new(root), v).display().to_string() };
                if !Path::new(&s).is_file() {
                    return Err(format!("{}[{}] = {} is not a file to hold the page to", SOURCES_KNOB, key, v));
                }
                s
            }
            None => {
                let s = sibling(page);
                if !Path::new(&s).is_file() {
                    return Err(format!(
                        "{} is a declared restating page (CANON_KIT_RESTATEMENT_PAGES) with no {} beside it and no {} entry to hold it to",
                        page, SOURCE, SOURCES_KNOB
                    ));
                }
                s
            }
        };
        pairs.push((page.clone(), source));
    }
    Ok(pairs)
}

fn sibling(page: &str) -> String {
    match page.rfind('/') {
        Some(i) => format!("{}/{}", &page[..i], SOURCE),
        None => SOURCE.to_string(),
    }
}

// spec: canon-kit/SPEC.md §check-docs-restatement-parity — the page's tokens are read from its
// code alone, inline spans and fenced lines; prose outside code is a narrative mention
fn page_tokens(text: &str, prefixes: &[String]) -> Vec<(usize, String)> {
    let mut spans: Vec<(usize, String)> = Vec::new();
    let mut para: Vec<(usize, &str)> = Vec::new();
    let mut fenced = spec::Fence::default();
    for (i, raw) in text.lines().enumerate() {
        let fence = fenced.delimits(raw);
        if fence || fenced.is_open() || raw.trim().is_empty() {
            spans.extend(block_spans(&para));
            para.clear();
            if !fence && fenced.is_open() {
                spans.push((i + 1, raw.to_string()));
            }
            continue;
        }
        para.push((i + 1, raw));
    }
    spans.extend(block_spans(&para));
    spans.into_iter().flat_map(|(ln, span)| tokens(&span, prefixes).into_iter().map(move |t| (ln, t))).collect()
}

// spec: canon-kit/SPEC.md §check-docs-restatement-parity — the source is read whole, prose
// included, and a token is held by a whole-token occurrence, so `--run` is not found inside
// `--run-gate-tests`
fn source_tokens(text: &str, prefixes: &[String]) -> BTreeSet<String> {
    tokens(text, prefixes).into_iter().collect()
}

fn tokens(text: &str, prefixes: &[String]) -> Vec<String> {
    let mut out = arm_tokens(text);
    out.extend(kit_knob_runs(text, prefixes));
    out
}

// spec: canon-kit/SPEC.md §check-docs-restatement-parity — an arm token is `--`, a lowercase
// letter, then `[a-z0-9-]`, not glued to a preceding word character
fn arm_tokens(text: &str) -> Vec<String> {
    let b = text.as_bytes();
    let tail = |c: u8| c.is_ascii_lowercase() || c.is_ascii_digit() || c == b'-';
    let mut out = Vec::new();
    let mut i = 0usize;
    while i + 2 < b.len() {
        let glued = i > 0 && (b[i - 1].is_ascii_alphanumeric() || b[i - 1] == b'-' || b[i - 1] == b'_');
        if b[i] == b'-' && b[i + 1] == b'-' && b[i + 2].is_ascii_lowercase() && !glued {
            let mut j = i + 3;
            while j < b.len() && tail(b[j]) {
                j += 1;
            }
            out.push(String::from_utf8_lossy(&b[i..j]).into_owned());
            i = j;
            continue;
        }
        i += 1;
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_arm_token_is_whole_and_unglued() {
        assert_eq!(
            arm_tokens("x --run-gate-tests a --emit md-section a--b ---c --9 --run"),
            vec!["--run-gate-tests", "--emit", "--run"]
        );
    }

    #[test]
    fn a_page_is_read_in_its_code_and_nowhere_else() {
        let prefixes = vec!["WIDGET_KIT_".to_string()];
        let page = "Prose names --prose-only and WIDGET_KIT_PROSE.\n\nRun `--emit graph`.\n\n```bash\ngates --run-gate-tests WIDGET_KIT_X\n```\n";
        assert_eq!(
            page_tokens(page, &prefixes),
            vec![
                (3, "--emit".to_string()),
                (6, "--run-gate-tests".to_string()),
                (6, "WIDGET_KIT_X".to_string()),
            ]
        );
    }

    #[test]
    fn a_source_holds_a_token_whole_and_never_as_a_prefix() {
        let held = source_tokens("run --run-gate-tests and WIDGET_KIT_XY", &["WIDGET_KIT_".to_string()]);
        assert!(held.contains("--run-gate-tests"));
        assert!(!held.contains("--run"));
        assert!(!held.contains("WIDGET_KIT_X"));
    }

    #[test]
    fn the_source_is_the_readme_in_the_pages_own_directory() {
        assert_eq!(sibling("docs/canon-kit/index.md"), "docs/canon-kit/README.md");
        assert_eq!(sibling("index.md"), "README.md");
    }

    // spec: canon-kit/SPEC.md §check-docs-restatement-parity — the no-source arm is exit 2, which
    // a `bad/` fixture (held to exit 1) cannot express, so it is asserted here
    #[test]
    fn a_declared_page_with_no_source_is_a_configuration_error() {
        let dir = std::env::temp_dir().join(format!("ck-restate-{}", std::process::id()));
        let kit = dir.join("kit");
        std::fs::create_dir_all(&kit).expect("cannot create the scratch page directory");
        std::fs::write(kit.join("index.md"), "`--emit graph`\n").expect("cannot write the scratch page");
        let pages = vec![format!("{}/kit/index.md", dir.display())];
        let err = pair(".", &pages, &[]).expect_err("a page with no sibling README was paired rather than refused");
        assert!(err.contains("no README.md beside it"), "{}", err);
        std::fs::write(kit.join(SOURCE), "`--emit graph`\n").expect("cannot write the scratch source");
        let paired = pair(".", &pages, &[]).expect("a page with its sibling README was refused");
        assert_eq!(paired[0].1, format!("{}/kit/README.md", dir.display()));
        let _ = std::fs::remove_dir_all(&dir);
    }

    // spec: canon-kit/SPEC.md §check-docs-restatement-parity — a `./`-spelled root keys a page as the
    // bare spelling does
    #[test]
    fn a_dot_slash_root_keys_a_page_from_the_root() {
        assert_eq!(page_key("./fixture", "fixture/docs/a.md"), "docs/a.md");
        assert_eq!(page_key("fixture/", "fixture/docs/a.md"), "docs/a.md");
        assert_eq!(page_key("fixture", "fixture/docs/a.md"), "docs/a.md");
        assert_eq!(page_key(".", "docs/a.md"), "docs/a.md");
    }

    // spec: canon-kit/SPEC.md §check-docs-restatement-parity — a mapped page is held to its mapped
    // source over the README beside it; a mapped source that is no file and a key naming no declared
    // page are exit 2, which a `bad/` fixture cannot express
    #[test]
    fn a_mapped_page_is_held_to_its_mapped_source_and_a_stale_or_dangling_entry_refuses() {
        let dir = std::env::temp_dir().join(format!("ck-restate-map-{}", std::process::id()));
        let root = dir.display().to_string();
        std::fs::create_dir_all(dir.join("docs")).expect("cannot create the scratch page directory");
        std::fs::write(dir.join("docs").join("setup.md"), "`--emit graph`\n").expect("cannot write the scratch page");
        std::fs::write(dir.join("docs").join(SOURCE), "nothing\n").expect("cannot write the scratch sibling");
        std::fs::write(dir.join(SOURCE), "`--emit graph`\n").expect("cannot write the scratch source");
        let pages = vec![format!("{}/docs/setup.md", root)];
        let map = |k: &str, v: &str| vec![(k.to_string(), v.to_string())];
        let paired = pair(&root, &pages, &map("docs/setup.md", SOURCE)).expect("a mapped page was refused");
        assert_eq!(paired[0].1, walk::child(&dir, SOURCE).display().to_string());
        let err = pair(&root, &pages, &map("docs/gone.md", SOURCE)).expect_err("a stale key was read");
        assert!(err.contains("CANON_KIT_RESTATEMENT_SOURCES[docs/gone.md] names no declared"), "{}", err);
        let err = pair(&root, &pages, &map("docs/setup.md", "missing.md")).expect_err("a dangling source was read");
        assert!(err.contains("= missing.md is not a file"), "{}", err);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
