// spec: canon-kit/SPEC.md §check-duplicate-text — no run of the configured word count is stated in
// two declared files
use crate::exit::Fault;
use crate::spec;
use crate::walk;
use std::collections::hash_map::DefaultHasher;
use std::collections::{HashMap, HashSet};
use std::hash::{Hash, Hasher};
use std::path::{Path, PathBuf};

const GLOBS_KNOB: &str = "CANON_KIT_DUPLICATE_TEXT_GLOBS";
const EXCLUDE_KNOB: &str = "CANON_KIT_DUPLICATE_TEXT_EXCLUDE";
const MIN_KNOB: &str = "CANON_KIT_DUPLICATE_TEXT_MIN_WORDS";
const WITHIN_KNOB: &str = "CANON_KIT_DUPLICATE_TEXT_WITHIN_FILE";
const VALVE: &str = "duplicate-text-exempt:";

pub fn run(args: &[String]) -> i32 {
    match rule(args) {
        Ok(rc) => rc,
        Err(e) => {
            eprintln!("check-duplicate-text: {}", e);
            e.status()
        }
    }
}

struct Doc {
    rel: String,
    units: Vec<Vec<(String, usize)>>,
    reasonless: HashSet<usize>,
}

// spec: canon-kit/SPEC.md §check-duplicate-text — the phrase stream's units, the front-matter span
// out of the walk and tilde fences read, and a reasoned valve holding out its line and the one
// below; a reasonless one holds nothing
fn read_doc(full: &str, rel: &str) -> Result<Doc, Fault> {
    let text = spec::read_text(Path::new(full)).map_err(Fault::input)?;
    let mut sink = spec::UnitSink::default();
    let mut reasonless: HashSet<usize> = HashSet::new();
    for (i, l) in text.lines().enumerate() {
        match super::task_path_claim::valve_reason(l, VALVE) {
            Some(r) if r.is_empty() => reasonless.extend([i + 1, i + 2]),
            Some(_) => sink.held.extend([i + 1, i + 2]),
            None => {}
        }
    }
    let reader = spec::ProseReader { tilde: true, front_matter: true };
    spec::walk_prose(&[full.to_string()], &[], reader, &mut sink).map_err(Fault::input)?;
    let units = sink
        .units
        .iter()
        .map(spec::phrase_words_lined)
        .filter(|w| !w.is_empty())
        .collect();
    Ok(Doc { rel: rel.to_string(), units, reasonless })
}

struct Finding {
    doc: usize,
    line: usize,
    first_doc: usize,
    first_line: usize,
    len: usize,
    quote: String,
    reasonless: bool,
}

fn window_hash(ids: &[u32]) -> u64 {
    let mut h = DefaultHasher::new();
    ids.hash(&mut h);
    h.finish()
}

// spec: canon-kit/SPEC.md §check-duplicate-text — a window is matched against every earlier unit
// stating it (another file's, unless within-file is on), extended while both agree; the longest is
// the run, the earliest of equal ones its first occurrence, reported where it passes the span so far
fn find_runs(docs: &[Doc], n: usize, within_file: bool) -> Vec<Finding> {
    let mut intern: HashMap<&str, u32> = HashMap::new();
    type Interned<'a> = (usize, &'a [(String, usize)], Vec<u32>);
    let mut units: Vec<Interned> = Vec::new();
    for (d, doc) in docs.iter().enumerate() {
        for u in &doc.units {
            let ids = u
                .iter()
                .map(|(w, _)| {
                    let next = intern.len() as u32;
                    *intern.entry(w.as_str()).or_insert(next)
                })
                .collect();
            units.push((d, u.as_slice(), ids));
        }
    }
    let mut seen: HashMap<u64, Vec<(usize, usize)>> = HashMap::new();
    for (g, (_, _, ids)) in units.iter().enumerate() {
        for j in 0..(ids.len() + 1).saturating_sub(n) {
            seen.entry(window_hash(&ids[j..j + n])).or_default().push((g, j));
        }
    }
    let mut out = Vec::new();
    for (g, (d, words, ids)) in units.iter().enumerate() {
        let mut covered = 0usize;
        // spec: canon-kit/SPEC.md §check-duplicate-text — a start inside a run already extended on its
        // diagonal, the same earlier unit at the same offset, ends where that run ended, so its
        // length is read rather than re-extended and a long shared run costs about its length
        let mut reach: HashMap<(usize, isize), usize> = HashMap::new();
        for k in 0..(ids.len() + 1).saturating_sub(n) {
            let window = &ids[k..k + n];
            let mut best: Option<(usize, usize, usize)> = None;
            for &(fg, fj) in seen[&window_hash(window)].iter().take_while(|(fg, _)| *fg < g) {
                let (fd, _, fids) = &units[fg];
                if !within_file && fd == d {
                    continue;
                }
                let diagonal = (fg, fj as isize - k as isize);
                let len = match reach.get(&diagonal) {
                    Some(&end) if end > k => {
                        if k + n > end {
                            continue;
                        }
                        end - k
                    }
                    _ => {
                        if &fids[fj..fj + n] != window {
                            continue;
                        }
                        let mut len = n;
                        while k + len < ids.len() && fj + len < fids.len() && ids[k + len] == fids[fj + len] {
                            #[cfg(test)]
                            tests::EXTENDED.with(|c| c.set(c.get() + 1));
                            len += 1;
                        }
                        reach.insert(diagonal, k + len);
                        len
                    }
                };
                if best.map_or(true, |(l, _, _)| len > l) {
                    best = Some((len, fg, fj));
                }
            }
            let Some((len, fg, fj)) = best.filter(|(len, _, _)| k + len > covered) else {
                continue;
            };
            covered = k + len;
            let (fd, fwords, _) = &units[fg];
            let lines = |ws: &[(String, usize)], doc: usize| ws.iter().any(|(_, l)| docs[doc].reasonless.contains(l));
            out.push(Finding {
                doc: *d,
                line: words[k].1,
                first_doc: *fd,
                first_line: fwords[fj].1,
                len,
                quote: words[k..k + n].iter().map(|w| w.0.as_str()).collect::<Vec<_>>().join(" "),
                reasonless: lines(&words[k..k + len], *d) || lines(&fwords[fj..fj + len], *fd),
            });
        }
    }
    out
}

pub(crate) fn expand(root: &str, globs: &[String]) -> Result<Vec<(String, String)>, Fault> {
    let globs: Vec<String> = globs.iter().filter(|g| !g.is_empty()).cloned().collect();
    if globs.is_empty() {
        return Ok(Vec::new());
    }
    let mut out: Vec<(String, String)> = walk::glob_corpus(Path::new(root), &globs)
        .map_err(Fault::input)?
        .into_iter()
        .map(|p| {
            let full = p.display().to_string();
            let rel = spec::strip_dot_slash(walk::rel_under(root, &full).unwrap_or(&full));
            (full, rel)
        })
        .collect();
    out.sort_by(|a, b| a.1.cmp(&b.1));
    let mut seen: HashSet<PathBuf> = HashSet::new();
    out.retain(|(full, _)| seen.insert(identity(full)));
    Ok(out)
}

// spec: canon-kit/SPEC.md §check-duplicate-text — a file is its resolved path, so two spellings or
// a symlink alias are one file; an unresolvable one keeps its spelling
fn identity(full: &str) -> PathBuf {
    walk::canonical_path(full).unwrap_or_else(|| PathBuf::from(full))
}

fn rule(args: &[String]) -> Result<i32, Fault> {
    let root = args.first().map(String::as_str).unwrap_or(".");
    if !Path::new(root).is_dir() {
        return Err(Fault::refused(format!("not a directory: {}", root)));
    }
    // spec: canon-kit/SPEC.md §Layout and configuration — both scalars are validated by the kit's
    // knob table before this gate reads them, so a parse failure here is a validator bug
    let raw_n = walk::knob_scalar(MIN_KNOB).map_err(Fault::refused)?;
    let n: usize = raw_n
        .parse()
        .map_err(|e| Fault::refused(format!("{} is '{}', not an integer despite table validation: {}", MIN_KNOB, raw_n, e)))?;
    let within_file = walk::knob_scalar(WITHIN_KNOB).map_err(Fault::refused)? == "on";
    let excluded: HashSet<PathBuf> = expand(root, &walk::knob_array(EXCLUDE_KNOB).map_err(Fault::refused)?)?
        .into_iter()
        .map(|f| identity(&f.0))
        .collect();
    let files: Vec<(String, String)> = expand(root, &walk::knob_array(GLOBS_KNOB).map_err(Fault::refused)?)?
        .into_iter()
        .filter(|f| !excluded.contains(&identity(&f.0)))
        .collect();
    if files.is_empty() {
        println!("DUPLICATE-TEXT: clean (not applicable: 0 file(s); nothing compared)");
        return Ok(0);
    }
    let docs: Vec<Doc> = files.iter().map(|(full, rel)| read_doc(full, rel)).collect::<Result<_, _>>()?;
    let unit_count: usize = docs.iter().map(|d| d.units.len()).sum();
    let mut found = find_runs(&docs, n, within_file);
    let scope = if within_file { "two units" } else { "two files" };
    if found.is_empty() {
        println!(
            "DUPLICATE-TEXT: clean ({} file(s), {} unit(s); no run of {} words or more stated in {})",
            docs.len(),
            unit_count,
            n,
            scope
        );
        return Ok(0);
    }
    found.sort_by_key(|f| (f.doc, f.line));
    println!(
        "check-duplicate-text: {} run(s) of {} words or more stated in {}, across {} file(s):",
        found.len(),
        n,
        scope,
        docs.len()
    );
    for f in &found {
        let more = if f.len > n { " …" } else { "" };
        let valve = if f.reasonless { " (its duplicate-text-exempt valve carries no reason)" } else { "" };
        println!(
            "{}:{}: a run of {} words first stated at {}:{}: \"{}{}\"{}",
            docs[f.doc].rel, f.line, f.len, docs[f.first_doc].rel, f.first_line, f.quote, more, valve
        );
    }
    println!("  help: state it once, in the file whose tier owns it, and point to that home from every other: a link or a section citation. For a deliberate keep, tag '<!-- duplicate-text-exempt: <reason> -->' on the copy's line or the one above. The run length is {} (canon-kit/SPEC.md §check-duplicate-text).", MIN_KNOB);
    Ok(1)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn doc(rel: &str, units: &[&[(&str, usize)]]) -> Doc {
        Doc {
            rel: rel.to_string(),
            units: units.iter().map(|u| u.iter().map(|(w, l)| (w.to_string(), *l)).collect()).collect(),
            reasonless: HashSet::new(),
        }
    }

    fn words(s: &str, line: usize) -> Vec<(&str, usize)> {
        s.split(' ').map(|w| (w, line)).collect()
    }

    // spec: canon-kit/SPEC.md §check-duplicate-text — overlapping windows are one run at its full
    // length, and a third file's copy names the earliest occurrence
    #[test]
    fn a_shared_run_is_one_finding_per_later_copy_at_its_full_length() {
        let a = words("x a b c d e y", 1);
        let b = words("a b c d e z", 4);
        let c = words("q a b c", 9);
        let docs = [doc("a.md", &[&a]), doc("b.md", &[&b]), doc("c.md", &[&c])];
        let f = find_runs(&docs, 3, false);
        assert_eq!(f.len(), 2);
        assert_eq!((f[0].doc, f[0].line, f[0].first_doc, f[0].first_line, f[0].len), (1, 4, 0, 1, 5));
        assert_eq!(f[0].quote, "a b c");
        assert_eq!((f[1].doc, f[1].first_doc, f[1].len), (2, 0, 3));
    }

    // spec: canon-kit/SPEC.md §check-duplicate-text — an earlier unit sharing only the run's prefix
    // never splits it: the longest earlier match is the run, and of equal ones the earliest
    #[test]
    fn a_repeated_prefix_is_one_run_against_the_unit_stating_all_of_it() {
        let a1 = words("a b c x", 1);
        let a2 = words("a b c d e", 3);
        let b = words("a b c d e", 5);
        let c = words("a b c d e", 7);
        let docs = [doc("a.md", &[&a1, &a2]), doc("b.md", &[&b]), doc("c.md", &[&c])];
        let f = find_runs(&docs, 3, false);
        assert_eq!(f.len(), 2);
        assert_eq!((f[0].doc, f[0].first_doc, f[0].first_line, f[0].len), (1, 0, 3, 5));
        assert_eq!((f[1].doc, f[1].first_doc, f[1].first_line, f[1].len), (2, 0, 3, 5));
    }

    // spec: canon-kit/SPEC.md §check-duplicate-text — two units of one file pair only under
    // within-file, and a run repeated inside one unit is never read
    #[test]
    fn within_file_pairs_two_units_of_one_file_only_when_on() {
        let u1 = words("a b c d", 1);
        let u2 = words("a b c d", 3);
        let same = words("a b c a b c", 5);
        let docs = [doc("a.md", &[&u1, &u2]), doc("b.md", &[&same])];
        assert!(find_runs(&docs[..1], 3, false).is_empty());
        assert_eq!(find_runs(&docs[..1], 3, true).len(), 1);
        assert!(find_runs(&docs[1..], 3, true).is_empty());
    }

    // spec: canon-kit/SPEC.md §check-duplicate-text — a start inside a reported span that another
    // earlier unit carries further is its own run, at its full length
    #[test]
    fn a_start_inside_a_reported_span_reaching_past_it_is_its_own_run() {
        let a1 = words("alpha bravo charlie delta echo xray", 1);
        let a2 = words("charlie delta echo foxtrot golf hotel india", 3);
        let b = words("alpha bravo charlie delta echo foxtrot golf hotel india", 5);
        let docs = [doc("a.md", &[&a1, &a2]), doc("b.md", &[&b])];
        let f = find_runs(&docs, 3, false);
        assert_eq!(f.len(), 2);
        assert_eq!((f[0].first_line, f[0].len, f[0].quote.as_str()), (1, 5, "alpha bravo charlie"));
        assert_eq!((f[1].first_line, f[1].len, f[1].quote.as_str()), (3, 7, "charlie delta echo"));
    }

    // spec: canon-kit/SPEC.md §check-duplicate-text — a window never crosses a unit boundary
    #[test]
    fn a_run_split_across_two_units_is_no_run() {
        let a = words("a b c d e f", 1);
        let b1 = words("a b c", 3);
        let b2 = words("d e f", 4);
        let docs = [doc("a.md", &[&a]), doc("b.md", &[&b1, &b2])];
        assert!(find_runs(&docs, 4, false).is_empty());
    }

    thread_local! {
        pub(super) static EXTENDED: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
    }

    // spec: canon-kit/SPEC.md §check-duplicate-text — one long shared run is one finding at its full
    // length, extended about once per word rather than once per start
    #[test]
    fn one_long_shared_run_is_extended_about_once_per_word() {
        let long: Vec<String> = (0..3000).map(|i| format!("w{}", i)).collect();
        let a: Vec<(&str, usize)> = long.iter().map(|w| (w.as_str(), 1)).collect();
        let b = a.iter().map(|(w, _)| (*w, 2)).collect::<Vec<_>>();
        let docs = [doc("a.md", &[&a]), doc("b.md", &[&b])];
        EXTENDED.with(|c| c.set(0));
        let f = find_runs(&docs, 12, false);
        let extended = EXTENDED.with(|c| c.get());
        assert_eq!((f.len(), f[0].len), (1, 3000));
        assert!(extended < 2 * 3000, "a {}-word run took {} extension steps", 3000, extended);
    }

    // spec: canon-kit/SPEC.md §check-duplicate-text — reading a known diagonal's end finds what
    // extending every start finds, over small-alphabet units dense in repeats and shifted copies
    #[test]
    fn the_diagonal_skip_finds_what_extending_every_start_finds() {
        fn extended_everywhere(docs: &[Doc], n: usize) -> Vec<(usize, usize, usize, usize, usize)> {
            let units: Vec<(usize, Vec<&str>)> =
                docs.iter().enumerate().flat_map(|(d, doc)| doc.units.iter().map(move |u| (d, u.iter().map(|w| w.0.as_str()).collect()))).collect();
            let mut out = Vec::new();
            for (g, (d, ids)) in units.iter().enumerate() {
                let mut covered = 0usize;
                for k in 0..(ids.len() + 1).saturating_sub(n) {
                    let mut best: Option<(usize, usize, usize)> = None;
                    for (fg, (fd, fids)) in units.iter().enumerate().take(g) {
                        for fj in 0..(fids.len() + 1).saturating_sub(n) {
                            if fd == d || fids[fj..fj + n] != ids[k..k + n] {
                                continue;
                            }
                            let mut len = n;
                            while k + len < ids.len() && fj + len < fids.len() && ids[k + len] == fids[fj + len] {
                                len += 1;
                            }
                            if best.map_or(true, |(l, _, _)| len > l) {
                                best = Some((len, fg, fj));
                            }
                        }
                    }
                    if let Some((len, fg, fj)) = best.filter(|(len, _, _)| k + len > covered) {
                        covered = k + len;
                        out.push((*d, k, units[fg].0, fj, len));
                    }
                }
            }
            out
        }
        let mut seed = 7u32;
        let mut next = || {
            seed = seed.wrapping_mul(1_103_515_245).wrapping_add(12_345);
            ["a", "b", "c"][(seed >> 16) as usize % 3]
        };
        let mut runs = 0usize;
        for _ in 0..40 {
            let texts: Vec<Vec<(&str, usize)>> = (0..4).map(|u| (0..30).map(|i| (next(), u * 100 + i)).collect()).collect();
            let docs: Vec<Doc> = texts.iter().enumerate().map(|(i, t)| doc(&format!("{}.md", i), &[t])).collect();
            let got: Vec<_> =
                find_runs(&docs, 3, false).iter().map(|f| (f.doc, f.line % 100, f.first_doc, f.first_line % 100, f.len)).collect();
            let want = extended_everywhere(&docs, 3);
            assert_eq!(got, want);
            runs += want.len();
        }
        assert!(runs > 40, "the corpus is too sparse in shared runs to compare anything: {}", runs);
    }
}
