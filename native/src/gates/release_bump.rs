// spec: gate-sdk/SPEC.md §check-release-bump — the derivable bump floor: a release note carrying a bullet
// in any declaration-bearing section, or inheriting an outstanding deferred release's floor, may
// not ride a patch-only bump over its predecessor
use crate::exit::Fault;
use crate::declaration;
use crate::release_sections;
use crate::spec;
use crate::{proc, programs};
use crate::emit::release_table::POSTS_KNOB;
use crate::walk;
use std::path::Path;

const GRAMMAR: &str = "<major>.<minor>.<patch>, each a run of ASCII digits";

// spec: gate-sdk/SPEC.md §The declaration cohort — ordering is defined over a stated grammar
// rather than reproduced from `sort -V`, whose prerelease order contradicts the semver line this
// gate's own subject is; a token outside the grammar is a refusal, never a guessed order.
#[derive(Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) struct Version(u64, u64, u64);

impl Version {
    // spec: installer/SPEC.md §Versioning — the highest component that moved from the older
    // version, which the floor and the releases table's Bump column both read
    pub(crate) fn bump_over(&self, older: &Version) -> &'static str {
        if self.0 != older.0 {
            "major"
        } else if self.1 != older.1 {
            "minor"
        } else {
            "patch"
        }
    }
}

// spec: gate-sdk/SPEC.md §The declaration cohort — the refusal names the token, the file or
// disposition line it came from, and the grammar: a refusal whose text does not name where the
// token came from sends its reader to the wrong file.
pub(crate) fn parse_version(token: &str, source: &str) -> Result<Version, String> {
    let fields: Vec<&str> = token.split('.').collect();
    if fields.len() == 3 {
        let mut n = [0u64; 3];
        let mut ok = true;
        for (i, f) in fields.iter().enumerate() {
            match f.parse::<u64>() {
                Ok(v) if !f.is_empty() && f.bytes().all(|b| b.is_ascii_digit()) => n[i] = v,
                _ => ok = false,
            }
        }
        if ok {
            return Ok(Version(n[0], n[1], n[2]));
        }
    }
    Err(format!(
        "version token '{}' from {} is outside the grammar this gate orders ({}) — the ordering could not be derived; treating as failure (not clean).\n  help: a prerelease or build-metadata suffix has no ruled order here (gate-sdk/SPEC.md §check-release-bump names where that ruling is owed); re-key the token to the triple, or land the ordering ruling first.",
        token, source, GRAMMAR
    ))
}

struct Row {
    version: Version,
    raw: String,
    file: String,
}

// spec: gate-sdk/SPEC.md §lib/declaration.sh — the note set is the posts dir filtered by the
// `release:` front-matter key; the announcement post carries no front matter and is not a note
pub fn front_matter_release(text: &str) -> Option<String> {
    let lines: Vec<&str> = text.lines().collect();
    lines[..crate::spec::front_matter_span(&lines)]
        .iter()
        .find_map(|l| l.strip_prefix("release:"))
        .map(|rest| rest.trim_start_matches([' ', '\t']).to_string())
}

// spec: gate-sdk/SPEC.md §check-release-bump — history ∪ live, each line marked live where the file still
// carries it. The `git log` arm silences its own failure and yields no historical disposition;
// the branch is unreachable in a tree that has a repository.
fn collect_dispositions(file: &str) -> Vec<(String, bool)> {
    let mut out: Vec<(String, bool)> = Vec::new();
    if let Ok(c) = proc::run(
        &programs::GIT,
        &["log", "--reverse", "--format=%H", "-p", "-U0", "--", file],
    ) {
        if let Some(bytes) = c.stdout() {
            for line in String::from_utf8_lossy(bytes).lines() {
                if let Some(rest) = line.strip_prefix('+') {
                    if is_disposition(rest) {
                        out.push((rest.to_string(), false));
                    }
                }
            }
        }
    }
    if let Ok(text) = std::fs::read_to_string(file) {
        for line in text.lines() {
            if is_disposition(line) {
                out.push((line.to_string(), true));
            }
        }
    }
    // spec: gate-sdk/SPEC.md §The declaration cohort — `sort -u` here is a byte sort with dedupe
    // over whole lines, not version ordering; it ports as one.
    out.sort();
    out.dedup_by(|later, kept| {
        let same = later.0 == kept.0;
        kept.1 |= same && later.1;
        same
    });
    out
}

// spec: lifecycle-kit/SPEC.md §templates/stages/ — a release line the live file no longer carries
// discharges only where its release was cut, so a withdrawn release left in history does not
fn discharges(value: &str, live: bool) -> Result<bool, Fault> {
    if live {
        return Ok(true);
    }
    let tag = format!("refs/tags/{}", value);
    Ok(proc::run(&programs::GIT, &["rev-parse", "-q", "--verify", &tag]).map_err(Fault::tool)?.code() == Some(0))
}

struct Outstanding {
    floor: Option<(Version, String)>,
    untagged: Vec<String>,
}

// spec: lifecycle-kit/SPEC.md §templates/stages/ — a deferral is outstanding until a release line
// at or above its version discharges it, read in no order; nothing tracks discharge
fn outstanding(
    dispositions: Vec<(String, bool)>,
    discharges: impl Fn(&str, bool) -> Result<bool, Fault>,
) -> Result<Outstanding, Fault> {
    let mut deferred: Vec<(Version, String)> = Vec::new();
    let mut released: Vec<Version> = Vec::new();
    let mut untagged: Vec<String> = Vec::new();
    for (line, live) in dispositions {
        let value = line.split_whitespace().nth(2).unwrap_or("");
        if let Some(v) = value.strip_prefix("deferred:v") {
            deferred.push((parse_version(v, &line).map_err(Fault::input)?, v.to_string()));
        } else if let Some(v) = value.strip_prefix('v') {
            let version = parse_version(v, &line).map_err(Fault::input)?;
            if discharges(value, live)? {
                released.push(version);
            } else {
                untagged.push(value.to_string());
            }
        }
    }
    let mut floor: Option<(Version, String)> = None;
    for d in deferred {
        if released.iter().any(|r| *r >= d.0) {
            continue;
        }
        if floor.as_ref().map(|f| d.0 >= f.0).unwrap_or(true) {
            floor = Some(d);
        }
    }
    Ok(Outstanding { floor, untagged })
}

// spec: lifecycle-kit/SPEC.md §templates/stages/ — the release-disposition file's one derivation,
// read by this gate and check-front-door-verbs
pub(crate) fn disposition_file() -> Result<String, String> {
    Ok(format!("{}/release-disposition.txt", walk::knob_scalar("GATE_SDK_WORKFLOW_DIR")?))
}

// spec: lifecycle-kit/SPEC.md §templates/stages/ — the disposition line grammar this gate reads:
// a bare iteration slug, the literal keyword, then the value
fn is_disposition(line: &str) -> bool {
    let b = line.as_bytes();
    if b.is_empty() || !(b[0].is_ascii_lowercase() || b[0].is_ascii_digit()) {
        return false;
    }
    let mut i = 0usize;
    while i < b.len() && (b[i].is_ascii_lowercase() || b[i].is_ascii_digit() || b[i] == b'-') {
        i += 1;
    }
    line[i..].starts_with(" release ")
}

// spec: lifecycle-kit/SPEC.md §templates/stages/ — one disposition line per iteration in the live
// file; committed history is not read, since a line rewritten in place stays there by design
fn duplicate_iterations(text: &str) -> Vec<(String, Vec<usize>)> {
    let mut seen: Vec<(String, Vec<usize>)> = Vec::new();
    for (i, line) in text.lines().enumerate() {
        if !is_disposition(line) {
            continue;
        }
        let slug = line.split(' ').next().unwrap_or("");
        match seen.iter_mut().find(|(s, _)| s == slug) {
            Some((_, lines)) => lines.push(i + 1),
            None => seen.push((slug.to_string(), vec![i + 1])),
        }
    }
    seen.retain(|(_, lines)| lines.len() > 1);
    seen
}

fn cardinality_findings(disposition: &str) -> Result<Vec<String>, Fault> {
    if !Path::new(disposition).exists() {
        return Ok(Vec::new());
    }
    let text = read_text(disposition).map_err(Fault::input)?;
    Ok(duplicate_iterations(&text)
        .into_iter()
        .map(|(slug, lines)| {
            let at: Vec<String> = lines.iter().map(|n| n.to_string()).collect();
            format!(
                "{}: lines {} are {} disposition lines for iteration '{}', and the file carries one line per iteration (lifecycle-kit/SPEC.md §templates/stages/)",
                disposition,
                at.join(", "),
                lines.len(),
                slug
            )
        })
        .collect())
}

// spec: gate-sdk/SPEC.md §Fail-closed contract — an unreadable file is an error the caller
// surfaces, never a silently smaller corpus; bytes that are not UTF-8 are read as the shell
// holder's tools read them rather than refused
pub fn read_text(path: &str) -> Result<String, String> {
    std::fs::read(path)
        .map(|b| String::from_utf8_lossy(&b).into_owned())
        .map_err(|e| format!("cannot read {}: {}", path, e))
}

pub fn run(args: &[String]) -> i32 {
    match rule(args) {
        Ok(rc) => rc,
        Err(e) => {
            eprintln!("check-release-bump: {}", e);
            e.status()
        }
    }
}

fn rule(args: &[String]) -> Result<i32, Fault> {
    let posts = crate::emit::release_table::posts_dir(args, 0).map_err(Fault::refused)?;
    let posts = posts.as_str();
    if posts.is_empty() {
        println!("RELEASE-BUMP: clean (not applicable: {} is empty, so no release note and no disposition file was read and nothing was checked)", POSTS_KNOB);
        return Ok(0);
    }
    let disposition = match args.get(1).filter(|a| !a.is_empty()) {
        Some(a) => a.clone(),
        None => disposition_file().map_err(Fault::refused)?,
    };
    let disposition = disposition.as_str();
    if !Path::new(posts).is_dir() {
        return Err(Fault::refused(format!("posts dir not found: {}", posts)));
    }
    let duplicates = cardinality_findings(disposition)?;
    if !duplicates.is_empty() {
        println!("check-release-bump: the live disposition file carries more than one line for an iteration:");
        for f in &duplicates {
            println!("  {}", f);
        }
        println!("  help: rewrite that iteration's line in place, keeping the current disposition, rather than appending a second.");
    }
    let red = !duplicates.is_empty();

    let mut rows: Vec<Row> = Vec::new();
    for f in walk::glob_files(Path::new(posts), &["*.md".to_string()]).map_err(Fault::input)? {
        let path = f.display().to_string();
        let text = read_text(&path).map_err(Fault::input)?;
        if let Some(v) = front_matter_release(&text) {
            if v.is_empty() {
                continue;
            }
            let raw = v.strip_prefix('v').unwrap_or(&v).to_string();
            rows.push(Row {
                version: parse_version(&raw, &path).map_err(Fault::input)?,
                raw,
                file: path,
            });
        }
    }

    let outstanding = outstanding(collect_dispositions(disposition), discharges)?;
    let floor = outstanding.floor.as_ref();
    // spec: gate-sdk/SPEC.md §check-release-bump — the tag read's honest limit, named beside the red it
    // can cause: a clone lacking its tags reads a shipped release as withdrawn
    let tag_note = || {
        if !outstanding.untagged.is_empty() {
            println!("  note: release line(s) only history holds name no tag this clone resolves ({}), so they consume no deferral; if the clone lacks its tags, fetch them (git fetch --tags) before reading this as an owed bump.", outstanding.untagged.join(", "));
        }
    };

    if rows.len() < 2 {
        if let Some(f) = floor {
            println!("check-release-bump: an outstanding deferred release (v{}, {}) floors the newest note, and a single-note tree cannot ride it out:", f.1, disposition);
            println!("  help: cut the note at v{} or above, or discharge the deferral with a disposition line releasing at or above it.", f.1);
            tag_note();
            return Ok(1);
        }
        if red {
            return Ok(1);
        }
        println!(
            "RELEASE-BUMP: clean (not applicable: {} release note(s) under {} — no predecessor to derive a floor against)",
            rows.len(),
            posts
        );
        return Ok(0);
    }

    // spec: gate-sdk/SPEC.md §The declaration cohort — the row form ties on the path's byte order
    rows.sort_by(|a, b| a.version.cmp(&b.version).then_with(|| a.file.cmp(&b.file)));
    let newest = &rows[rows.len() - 1];
    let prev = &rows[rows.len() - 2];

    // spec: installer/SPEC.md §The upgrade contract — roster presence binds a note under
    // composition, under each section's own heading; a tagged note is history and is not
    // retro-fitted
    let tag = format!("refs/tags/v{}", newest.raw);
    let under_composition = proc::run(&programs::GIT, &["rev-parse", "-q", "--verify", &tag]).map_err(Fault::tool)?.code() != Some(0);
    let text = read_text(&newest.file).map_err(Fault::input)?;
    let roster = release_sections::roster().map_err(Fault::refused)?;
    let roster_state = if under_composition {
        for s in &roster {
            if declaration::section_bullets(&text, &[s.heading.as_str()]).is_none() {
                return Err(Fault::input(format!("newest note {} is under composition (v{} carries no tag) and has no '{}' section — every roster section is fixed on a note under composition, not optional (installer/SPEC.md §The upgrade contract owns the note grammar)", newest.file, newest.raw, s.heading)));
            }
        }
        "asserted"
    } else {
        "dormant"
    };

    // spec: installer/SPEC.md §The upgrade contract — the declaration-bearing sections derive the
    // floor, where non-empty = at least one bullet, a section found by an alias counts and one
    // absent from a tagged note counts zero
    let counts: Vec<(&release_sections::Section, usize)> = roster
        .iter()
        .filter(|s| s.role.declaration_bearing())
        .map(|s| (s, declaration::section_bullets(&text, &s.names()).map(|b| b.len()).unwrap_or(0)))
        .collect();

    if under_composition {
        let findings = table_findings(&text, &roster, &counts);
        if !findings.is_empty() {
            println!("check-release-bump: newest note {} (v{}, under composition) carries no summary table that agrees with its sections:", newest.file, newest.raw);
            for f in findings {
                println!("  {}", f);
            }
            println!("  help: the brief section opens with this table, one row per declaration-bearing section in roster order, each Entries cell that section's bullet count (installer/SPEC.md §The upgrade contract):");
            for line in expected_table(&counts) {
                println!("    {}", line);
            }
            return Ok(1);
        }
    }

    let patch_only = newest.version.bump_over(&prev.version) == "patch";
    if patch_only && (counts.iter().any(|(_, n)| *n > 0) || floor.is_some()) {
        println!("check-release-bump: v{} is a patch-only bump over v{}, but its note carries phase-B work (installer/SPEC.md §Versioning — the floor is minor):", newest.raw, prev.raw);
        for (s, n) in counts.iter().filter(|(_, n)| *n > 0) {
            println!("  {}: {} bullet(s) under '{}'", newest.file, n, s.heading);
        }
        if let Some(f) = floor {
            println!("  {}: an outstanding deferred release (v{}) whose unconsumed criteria this note inherits", disposition, f.1);
        }
        println!("  help: bump the minor instead (re-key the note's 'release:' and re-tag the plan), or move the declared work out of this release's note.");
        if floor.is_some() {
            tag_note();
        }
        return Ok(1);
    }

    // spec: installer/SPEC.md §Versioning — the floor's second input binds the next qualifying note
    // numerically, gated on under_composition (the roster assertion's own "not retro-fitted
    // against history" rule).
    if under_composition {
        if let Some(f) = floor {
            if f.0 > newest.version {
                println!("check-release-bump: v{} falls below an outstanding deferred release (v{}) recorded in {} — installer/SPEC.md §Versioning: a later note may not fall below that version:", newest.raw, f.1, disposition);
                println!("  help: bump to v{} or above, or discharge the deferral with a disposition line releasing at or above it.", f.1);
                tag_note();
                return Ok(1);
            }
        }
    }

    if red {
        return Ok(1);
    }
    let inheriting = match floor {
        Some(f) => format!(", inheriting outstanding deferral v{}", f.1),
        None => String::new(),
    };
    println!(
        "RELEASE-BUMP: clean (newest note v{} holds the derivable floor over v{}{}; {} note(s); section roster and summary table {})",
        newest.raw,
        prev.raw,
        inheriting,
        rows.len(),
        roster_state
    );
    Ok(0)
}

const TABLE_HEADER: [&str; 3] = ["Section", "Entries", "Who acts"];

fn cells(line: &str) -> Vec<String> {
    let body = line.trim();
    let body = body.strip_prefix('|').unwrap_or(body);
    let body = body.strip_suffix('|').unwrap_or(body);
    body.split('|').map(|c| c.trim().to_string()).collect()
}

fn link(s: &release_sections::Section) -> String {
    format!("[{}](#{})", s.heading, spec::anchor_slug(&s.heading))
}

fn expected_table(counts: &[(&release_sections::Section, usize)]) -> Vec<String> {
    let mut out = vec![format!("| {} |", TABLE_HEADER.join(" | ")), "|---|---|---|".to_string()];
    out.extend(counts.iter().map(|(s, n)| format!("| {} | {} | <who acts> |", link(s), n)));
    out
}

// spec: installer/SPEC.md §The upgrade contract — the summary table under the brief section: its
// header, its row set equal to the declaration-bearing roles in roster order, each link naming its
// section's anchor and each count that section's bullets; the audience cell is not read
fn table_findings(
    text: &str,
    roster: &[release_sections::Section],
    counts: &[(&release_sections::Section, usize)],
) -> Vec<String> {
    let Some(brief) = release_sections::find(roster, release_sections::Role::Brief) else {
        return Vec::new();
    };
    let lines = declaration::section_lines(text, &[brief.heading.as_str()]).unwrap_or_default();
    let rows: Vec<Vec<String>> = lines.iter().filter(|l| l.trim_start().starts_with('|')).map(|l| cells(l)).collect();
    if rows.len() < 2 || rows[0] != TABLE_HEADER {
        return vec![format!("'{}' carries no table under the header | {} |", brief.heading, TABLE_HEADER.join(" | "))];
    }
    let body = &rows[2..];
    let mut out = Vec::new();
    if body.len() != counts.len() {
        out.push(format!("the table holds {} row(s) for {} declaration-bearing section(s)", body.len(), counts.len()));
    }
    for (i, (s, n)) in counts.iter().enumerate() {
        let Some(row) = body.get(i) else { break };
        let want = link(s);
        if row.first().map(String::as_str) != Some(want.as_str()) {
            out.push(format!("row {}: Section cell '{}' is not {}", i + 1, row.first().map(String::as_str).unwrap_or(""), want));
        }
        let got = row.get(1).map(String::as_str).unwrap_or("");
        if got.parse::<usize>().ok() != Some(*n) {
            out.push(format!("row {}: Entries cell '{}' is not the {} bullet(s) '{}' holds", i + 1, got, n, s.heading));
        }
    }
    out
}

// spec: gate-sdk/SPEC.md §lib/declaration.sh — the untagged notes: each note in the posts dir whose
// `release:` version has no tag, as (version, path). The tag probe's non-zero status is the *no
// such tag* verdict rather than a failure, so it is read through the exit code (§Fail-closed
pub fn untagged_notes(posts: &Path) -> Result<Vec<(String, String)>, String> {
    let mut untagged: Vec<(String, String)> = Vec::new();
    for f in walk::glob_files(posts, &["*.md".to_string()])? {
        let path = f.display().to_string();
        let text = read_text(&path)?;
        let v = match front_matter_release(&text) {
            Some(v) if !v.is_empty() => v,
            _ => continue,
        };
        let tag = format!("refs/tags/{}", v);
        if proc::run(&programs::GIT, &["rev-parse", "-q", "--verify", &tag])?.code() != Some(0) {
            untagged.push((v, path));
        }
    }
    Ok(untagged)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_grammar_is_three_digit_runs_and_anything_else_is_a_named_refusal() {
        assert!(parse_version("1.0.0", "x").is_ok());
        assert_eq!(parse_version("10.2.30", "x").ok(), Some(Version(10, 2, 30)));
        for bad in ["1.0.0-rc1", "1.0", "1.0.0.1", "1.0.x", "v1.0.0", "1..0", ""] {
            let e = parse_version(bad, "a-source").expect_err("admitted a token outside the grammar");
            assert!(e.contains(bad) || bad.is_empty(), "the refusal did not name the token: {}", e);
            assert!(e.contains("a-source"), "the refusal did not name its source: {}", e);
            assert!(e.contains(GRAMMAR), "the refusal did not name the grammar: {}", e);
        }
    }

    // spec: gate-sdk/SPEC.md §The declaration cohort — field-wise numeric, which is where the
    // ordering parts company with a lexical one
    #[test]
    fn ordering_is_field_wise_numeric() {
        assert!(parse_version("0.10.0", "x").unwrap() > parse_version("0.9.0", "x").unwrap());
        assert!(parse_version("1.0.0", "x").unwrap() > parse_version("0.99.99", "x").unwrap());
        assert!(parse_version("0.1.2", "x").unwrap() > parse_version("0.1.1", "x").unwrap());
    }

    #[test]
    fn the_front_matter_key_is_read_from_the_first_block_only() {
        assert_eq!(
            front_matter_release("---\nrelease: v1.2.3\n---\n\n# x\n").as_deref(),
            Some("v1.2.3")
        );
        assert_eq!(front_matter_release("# no front matter\nrelease: v1.2.3\n"), None);
        assert_eq!(
            front_matter_release("---\ntitle: x\n---\n\nrelease: v1.2.3\n"),
            None
        );
        assert_eq!(front_matter_release("---\nrelease: v1.2.3\n...\n").as_deref(), Some("v1.2.3"));
        assert_eq!(front_matter_release("---\ntitle: x\n...\nrelease: v1.2.3\n---\n"), None);
        assert_eq!(front_matter_release("---\nrelease: v1.2.3\n"), None);
        assert_eq!(front_matter_release("# x\n\n---\nrelease: v1.2.3\n---\n"), None);
    }

    #[test]
    fn a_disposition_line_is_a_slug_the_keyword_and_a_value() {
        assert!(is_disposition("some-iter release v0.1.0"));
        assert!(!is_disposition("Some-iter release v0.1.0"));
        assert!(!is_disposition("some-iter released v0.1.0"));
        assert!(!is_disposition("# a comment line"));
    }

    #[test]
    fn two_lines_for_one_iteration_are_one_finding_naming_both_lines() {
        let text = "# header\nalpha release deferred:v0.2.0 — held\nbeta release v0.1.0 — shipped\nalpha release v0.2.0 — shipped\n";
        assert_eq!(duplicate_iterations(text), vec![("alpha".to_string(), vec![2, 4])]);
        assert!(duplicate_iterations("alpha release v0.1.0\nbeta release v0.2.0\n").is_empty());
        assert!(duplicate_iterations("# alpha release v0.1.0\nalpha release v0.1.0\n").is_empty());
    }

    fn lines(v: &[(&str, bool)]) -> Vec<(String, bool)> {
        v.iter().map(|(l, live)| (l.to_string(), *live)).collect()
    }

    #[test]
    fn a_history_only_release_discharges_only_where_its_tag_resolves_and_is_named_where_not() {
        let set = lines(&[("a release deferred:v0.2.0 — held", false), ("a release v0.2.0 — shipped", false)]);
        let tagged = outstanding(set.clone(), |_, _| Ok(true)).unwrap();
        assert!(tagged.floor.is_none() && tagged.untagged.is_empty());
        let tagless = outstanding(set, |_, live| Ok(live)).unwrap();
        assert_eq!(tagless.floor.map(|f| f.1).as_deref(), Some("0.2.0"));
        assert_eq!(tagless.untagged, vec!["v0.2.0".to_string()]);
    }

    #[test]
    fn discharge_reads_no_order_and_the_highest_outstanding_deferral_floors() {
        let earlier = lines(&[("b release v0.3.0 — shipped", true), ("c release deferred:v0.2.0 — held", true)]);
        assert!(outstanding(earlier, |_, _| Ok(true)).unwrap().floor.is_none());
        let two = lines(&[("a release deferred:v0.4.0 — held", true), ("b release deferred:v0.5.0 — held", true), ("c release v0.4.0 — shipped", true)]);
        assert_eq!(outstanding(two, |_, _| Ok(true)).unwrap().floor.map(|f| f.1).as_deref(), Some("0.5.0"));
    }
}
