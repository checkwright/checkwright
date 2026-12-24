// spec: canon-kit/SPEC.md §check-amendment-queue — the Task↔amendment bidirectional rule and
// spec-readiness: the queue's section filing on one pass, then the on-disk pairing in both
// directions
use crate::exit::Fault;
use crate::spec;
use std::path::Path;

// spec: canon-kit/SPEC.md §check-amendment-queue — arm (d): the retired design-pending tag, red on
// any line of a feature, active or design-pending section
const RETIRED_TAG: &str = "[design-pending]";

pub fn run(args: &[String]) -> i32 {
    match rule(args) {
        Ok(rc) => rc,
        Err(e) => {
            eprintln!("check-amendment-queue: {}", e);
            e.status()
        }
    }
}

// spec: canon-kit/SPEC.md §The shared spec adapters — `SPEC_SECTION_RE` is `^## ` and nothing more, and the
// three classifying patterns are `^## (<name>|…)[[:space:]]*$` over an unescaped `|` join, so a
// heading's class is decided by comparing the trimmed name against the configured sets
enum Sec {
    Feature,
    Active,
    Deferred,
    Other,
}

struct Sets {
    feature: Vec<String>,
    active: Vec<String>,
    deferred: String,
    icebox: String,
}

fn classify(line: &str, s: &Sets) -> Option<Sec> {
    let name = trim_end_space(line.strip_prefix("## ")?);
    // spec: canon-kit/SPEC.md §check-amendment-queue — feature is tested first, so a section
    // named in both sets classifies as feature; the order is load-bearing, not incidental
    if s.feature.iter().any(|n| n == name) {
        return Some(Sec::Feature);
    }
    if s.active.iter().any(|n| n == name) {
        return Some(Sec::Active);
    }
    if name == s.deferred || (!s.icebox.is_empty() && name == s.icebox) {
        return Some(Sec::Deferred);
    }
    Some(Sec::Other)
}

// spec: queue-kit/SPEC.md §The queue format — the entry's tag line, re-implemented: the first
// non-blank line under the heading at `at` when it opens with a bracket, else nothing
fn tag_line<'a>(lines: &[&'a str], at: usize) -> &'a str {
    lines[at + 1..]
        .iter()
        .find(|l| !l.trim().is_empty())
        .filter(|l| l.starts_with('['))
        .copied()
        .unwrap_or("")
}

fn is_space(c: u8) -> bool {
    c == b' ' || c == b'\t' || c == b'\r' || c == 0x0b || c == 0x0c
}

fn trim_end_space(s: &str) -> &str {
    let b = s.as_bytes();
    let mut e = b.len();
    while e > 0 && is_space(b[e - 1]) {
        e -= 1;
    }
    &s[..e]
}

fn trim_space(s: &str) -> &str {
    let b = s.as_bytes();
    let mut i = 0usize;
    while i < b.len() && is_space(b[i]) {
        i += 1;
    }
    trim_end_space(&s[i..])
}

fn basename(p: &str) -> &str {
    match p.rfind('/') {
        Some(i) => &p[i + 1..],
        None => p,
    }
}

// spec: canon-kit/SPEC.md §check-amendment-queue — `grep -oE '\[spec:[[:space:]]*[^]]+\]'`
// piped through the two `sed` strips: every non-overlapping occurrence on the line, its
// content being whatever lies between the tag and the first `]` after at least one character
fn spec_refs_in(line: &str) -> Vec<String> {
    let b = line.as_bytes();
    let mut out: Vec<String> = Vec::new();
    let mut i = 0usize;
    while i < b.len() {
        if !b[i..].starts_with(b"[spec:") {
            i += 1;
            continue;
        }
        let mut j = i + 6;
        while j < b.len() && is_space(b[j]) {
            j += 1;
        }
        // spec: canon-kit/SPEC.md §check-amendment-queue — `[^]]+` needs one character, and it
        // cannot cross a `]`, so the match ends at the first `]` at or after that character
        let mut k = j;
        while k < b.len() && b[k] != b']' {
            k += 1;
        }
        if k == j || k >= b.len() {
            i += 1;
            continue;
        }
        out.push(trim_space(&line[i + 6..k]).to_string());
        i = k + 1;
    }
    out
}

// spec: canon-kit/SPEC.md §check-amendment-queue — one resolution for a `[spec:]` ref and an
// amendment citation alike: a path resolves as a file, under the queue holder's root too, a bare
// basename against the amendment set
fn resolves(r: &str, disk: &[String], holder: Option<&str>) -> bool {
    if r.contains('/') {
        Path::new(r).is_file() || holder.is_some_and(|top| Path::new(&crate::walk::abs_against(top, r)).is_file())
    } else {
        disk.iter().any(|f| basename(f) == r)
    }
}

fn is_name_byte(c: u8) -> bool {
    c.is_ascii_alphanumeric() || c == b'.' || c == b'_' || c == b'-'
}

// spec: canon-kit/SPEC.md §check-amendment-queue — arm (e)'s basename test: the glob's `*` takes one
// or more name bytes and `?` exactly one; every other glob byte is literal
fn glob_matches(g: &[u8], s: &[u8]) -> bool {
    match g.first() {
        None => s.is_empty(),
        Some(b'*') => (1..=s.len())
            .take_while(|&n| is_name_byte(s[n - 1]))
            .any(|n| glob_matches(&g[1..], &s[n..])),
        Some(b'?') => !s.is_empty() && is_name_byte(s[0]) && glob_matches(&g[1..], &s[1..]),
        Some(&c) => s.first() == Some(&c) && glob_matches(&g[1..], &s[1..]),
    }
}

// spec: canon-kit/SPEC.md §check-amendment-queue — arm (e)'s token: a maximal run of name bytes and
// `/` whose last segment matches the glob, with a sentence-final period read as punctuation
fn citation_tokens(line: &str, glob: &str) -> Vec<String> {
    let b = line.as_bytes();
    let mut out: Vec<String> = Vec::new();
    let mut i = 0usize;
    while i < b.len() {
        if !(is_name_byte(b[i]) || b[i] == b'/') {
            i += 1;
            continue;
        }
        let start = i;
        while i < b.len() && (is_name_byte(b[i]) || b[i] == b'/') {
            i += 1;
        }
        let mut run = &line[start..i];
        loop {
            let base = basename(run);
            if !base.is_empty() && glob_matches(glob.as_bytes(), base.as_bytes()) {
                out.push(run.to_string());
                break;
            }
            match run.strip_suffix('.') {
                Some(r) => run = r,
                None => break,
            }
        }
    }
    out
}

// spec: canon-kit/SPEC.md §check-amendment-queue — arm (e) skips fenced blocks and HTML comments,
// inline or spanning lines, and reads every other line of the amendment body
fn amendment_citations(body: &str, glob: &str) -> Vec<(usize, String)> {
    let mut out: Vec<(usize, String)> = Vec::new();
    let mut fence = crate::spec::Fence::default();
    let mut comment = false;
    for (idx, line) in body.lines().enumerate() {
        if !comment && fence.delimits(line) {
            continue;
        }
        if fence.is_open() {
            continue;
        }
        let mut visible = String::new();
        let mut rest = line;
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
                    Some(o) => {
                        visible.push_str(&rest[..o]);
                        visible.push(' ');
                        rest = &rest[o + 4..];
                        comment = true;
                    }
                    None => {
                        visible.push_str(rest);
                        break;
                    }
                }
            }
        }
        for tok in citation_tokens(&visible, glob) {
            out.push((idx + 1, tok));
        }
    }
    out
}

fn rule(args: &[String]) -> Result<i32, Fault> {
    let queue = match args.first() {
        Some(q) => q.clone(),
        None => crate::walk::knob_scalar("CANON_KIT_QUEUE_FILE").map_err(Fault::refused)?,
    };
    let root = args.get(1).map(String::as_str).unwrap_or(".");
    // spec: canon-kit/SPEC.md §check-amendment-queue — an absent queue is an absent subject, and a
    // queue path naming anything but a file still refuses
    if !spec::queue_present(&queue).map_err(Fault::input)? {
        println!(
            "AMENDMENT-QUEUE: clean (not applicable: no queue file at {} — work tracked outside the queue grammar has no entry to pair)",
            queue
        );
        return Ok(0);
    }
    if !Path::new(&queue).is_file() {
        return Err(Fault::input(format!("not a file: {}", queue)));
    }
    let sets = Sets {
        feature: crate::walk::knob_array("CANON_KIT_FEATURE_SECTIONS").map_err(Fault::refused)?,
        active: crate::walk::knob_array("CANON_KIT_ACTIVE_SECTIONS").map_err(Fault::refused)?,
        deferred: crate::walk::knob_scalar("CANON_KIT_DEFERRED_SECTION").map_err(Fault::refused)?,
        icebox: crate::walk::knob_scalar("CANON_KIT_ICEBOX_SECTION").map_err(Fault::refused)?,
    };
    let text = spec::read_text(Path::new(&queue)).map_err(Fault::input)?;

    let mut missing: Vec<String> = Vec::new();
    let mut dready: Vec<String> = Vec::new();
    let mut mready: Vec<String> = Vec::new();
    let mut retired: Vec<String> = Vec::new();

    // spec: canon-kit/SPEC.md §check-amendment-queue — awk's `sec` is unset until the first
    // heading, so a line above every section is classified by no arm; `Other` is that state
    let mut sec = Sec::Other;
    let lines: Vec<&str> = text.lines().collect();
    for (idx, line) in lines.iter().enumerate() {
        if let Some(c) = classify(line, &sets) {
            sec = c;
            continue;
        }
        if matches!(sec, Sec::Other) {
            continue;
        }
        let at = format!("{}:{}: {}", queue, idx + 1, line);
        if line.contains(RETIRED_TAG) {
            retired.push(at.clone());
        }
        if !line.starts_with("### ") || spec::entry_heading_slug(line).is_none() {
            continue;
        }
        let tagged = tag_line(&lines, idx).contains("[spec:");
        match sec {
            Sec::Feature if !tagged => missing.push(at),
            Sec::Active if tagged => mready.push(at),
            Sec::Deferred if tagged => dready.push(at),
            _ => {}
        }
    }

    let mut errors = String::new();
    let mut block = |head: &str, items: &[String]| {
        if items.is_empty() {
            return;
        }
        errors.push_str(head);
        errors.push('\n');
        for it in items {
            errors.push_str("  ");
            errors.push_str(it);
            errors.push('\n');
        }
    };
    block(
        "feature-section entries without [spec:] (spec-writing is an authoring-stage activity — write the amendment, then promote):",
        &missing,
    );
    block(
        "design-pending-section entries already carrying [spec:] (promote to a feature section):",
        &dready,
    );
    block(
        "[spec:]-tagged entries misfiled in an active non-feature section (a spec-ready entry belongs in a feature section):",
        &mready,
    );
    block(
        "[design-pending] is retired — section membership is the state; delete the tag:",
        &retired,
    );

    // spec: canon-kit/SPEC.md §check-amendment-queue — bidirectional pairing on disk. The
    // amendment set is enumerated once and reused for both directions, where the shell re-runs
    // the finder per reference; the walk is the same walk and the verdict cannot differ.
    let holder = crate::queue::holder_root(args.first(), &queue)?;
    let holder = holder.as_deref();
    let disk = spec::amendments_held(root, holder, false).map_err(Fault::input)?;
    let read = holder.map(|top| format!(", under the working directory or {}", top)).unwrap_or_default();

    let mut refs: Vec<String> = Vec::new();
    for line in text.lines() {
        refs.extend(spec_refs_in(line));
    }
    refs.sort();
    refs.dedup();

    let mut ref_bases: Vec<String> = Vec::new();
    for r in &refs {
        if r.is_empty() {
            continue;
        }
        ref_bases.push(basename(r).to_string());
        if r.contains('/') {
            if !resolves(r, &disk, holder) {
                errors.push_str(&format!(
                    "queue references [spec: {}] but no such file exists at that path{}\n",
                    r, read
                ));
            }
        } else if !resolves(r, &disk, holder) {
            errors.push_str(&format!(
                "queue references [spec: {}] but no amendment file named {} exists on disk{}\n",
                r, r, read
            ));
        }
    }

    for f in &disk {
        let base = basename(f);
        if !ref_bases.iter().any(|b| b == base) {
            errors.push_str(&format!(
                "amendment on disk with no queue entry: {} (expected a task tagged [spec: {}])\n",
                f, base
            ));
        }
    }

    let glob = crate::walk::knob_scalar("CANON_KIT_AMENDMENT_GLOB").map_err(Fault::refused)?;
    let glob = basename(&glob).to_string();
    for f in &disk {
        let body = spec::read_text(Path::new(f)).map_err(Fault::input)?;
        for (ln, tok) in amendment_citations(&body, &glob) {
            if !resolves(&tok, &disk, holder) {
                errors.push_str(&format!(
                    "{}:{}: cites {}, which names no file — an amendment is deleted on merge; cite the canonical section it merged into\n",
                    f, ln, tok
                ));
            }
        }
    }

    if !errors.is_empty() {
        println!("check-amendment-queue: Task↔amendment bidirectional-rule violation(s):");
        println!();
        print!("{}", errors);
        println!("  help: pair every amendment with a [spec: …] queue entry and vice versa; delete every retired [design-pending] tag (section membership is the state); give every feature entry a [spec:] ref; cite a merged amendment by the canonical section it merged into, never by filename");
        return Ok(1);
    }

    println!("AMENDMENT-QUEUE: clean (every amendment ↔ a queue entry; feature entries spec-ready; no retired design-pending tag)");
    Ok(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    // spec: canon-kit/SPEC.md §check-amendment-queue — arm (e)'s token boundaries
    #[test]
    fn a_citation_token_is_a_glob_basename_with_an_optional_path_prefix() {
        let g = "SPEC-*.md";
        assert_eq!(citation_tokens("see canon-kit/SPEC-x.md here", g), vec!["canon-kit/SPEC-x.md"]);
        assert_eq!(citation_tokens("the `SPEC-a_b.md` file", g), vec!["SPEC-a_b.md"]);
        assert_eq!(citation_tokens("ends with SPEC-x.md.", g), vec!["SPEC-x.md"]);
        assert!(citation_tokens("a `SPEC-<feature>.md` placeholder", g).is_empty());
        assert!(citation_tokens("the glob `SPEC-*.md` and */SPEC-*.md", g).is_empty());
        assert!(citation_tokens("SPEC-.md and XSPEC-x.md and SPEC.md", g).is_empty());
        assert!(citation_tokens("SPEC-x.mdx", g).is_empty());
    }

    // spec: canon-kit/SPEC.md §check-amendment-queue — arm (e) reads no fenced block and no HTML
    // comment, whether the comment sits inline or spans lines
    #[test]
    fn fences_and_comments_are_skipped() {
        let body = "a SPEC-one.md\n```\nSPEC-fenced.md\n```\nx <!-- SPEC-inline.md --> SPEC-two.md\n<!--\nSPEC-spanning.md\n-->\nSPEC-three.md";
        let got: Vec<(usize, String)> = amendment_citations(body, "SPEC-*.md");
        assert_eq!(
            got,
            vec![
                (1, "SPEC-one.md".to_string()),
                (5, "SPEC-two.md".to_string()),
                (9, "SPEC-three.md".to_string())
            ]
        );
    }

    #[test]
    fn a_spec_ref_is_the_content_between_the_tag_and_the_first_bracket() {
        assert_eq!(spec_refs_in("- **a** [spec: SPEC-x.md] — p"), vec!["SPEC-x.md"]);
        assert_eq!(
            spec_refs_in("[spec:a] and [spec:  b/c.md  ]"),
            vec!["a", "b/c.md"]
        );
        assert!(spec_refs_in("[spec:]").is_empty());
        assert!(spec_refs_in("[spec: unterminated").is_empty());
    }

    // spec: canon-kit/SPEC.md §check-amendment-queue — a section named in both the feature and
    // the active set is a feature section, because the feature set is tested first
    #[test]
    fn the_feature_set_wins_over_the_active_set_on_a_shared_name() {
        let s = Sets {
            feature: vec!["New Features".into()],
            active: vec!["New Features".into(), "Technical Debt".into()],
            deferred: "Deferred".into(),
            icebox: String::new(),
        };
        assert!(matches!(
            classify("## New Features", &s),
            Some(Sec::Feature)
        ));
        assert!(matches!(
            classify("## Technical Debt  ", &s),
            Some(Sec::Active)
        ));
        assert!(matches!(classify("## Deferred", &s), Some(Sec::Deferred)));
        assert!(matches!(classify("## Done", &s), Some(Sec::Other)));
        assert!(classify("### x", &s).is_none());
    }

    // spec: queue-kit/SPEC.md §The queue format — the `[spec:]` tag is read off the tag line under
    // the heading, and a body paragraph is never a tag line
    #[test]
    fn the_tag_line_is_the_first_non_blank_line_when_it_opens_with_a_bracket() {
        let lines = ["### a", "", "[spec: SPEC-a.md]", "", "body", "### b", "", "prose [spec: x]"];
        assert_eq!(tag_line(&lines, 0), "[spec: SPEC-a.md]");
        assert_eq!(tag_line(&lines, 5), "");
    }

    // spec: canon-kit/SPEC.md §check-amendment-queue — an empty icebox knob omits the term
    // rather than matching a section whose heading is empty
    #[test]
    fn an_empty_icebox_knob_matches_no_section() {
        let s = Sets {
            feature: Vec::new(),
            active: Vec::new(),
            deferred: "Deferred".into(),
            icebox: String::new(),
        };
        assert!(matches!(classify("## ", &s), Some(Sec::Other)));
    }
}
