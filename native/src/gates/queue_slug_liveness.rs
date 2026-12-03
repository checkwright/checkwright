// spec: queue-kit/SPEC.md §check-queue-slug-liveness — every link into the queue from a
// configured prose surface resolves against the queue's live slug set, no configured citation
// surface cites a retired slug, and every status parenthetical in the queue matches its slug
use crate::exit::Fault;
use crate::queue;
use crate::walk;
use std::path::{Path, PathBuf};

const VALVE: &str = "retired-citation-exempt:";

// spec: queue-kit/SPEC.md §check-queue-slug-liveness — the membership claim: a markdown link whose
// target resolves, relative to the citing page, to the queue file and whose fragment is slug-shaped
fn queue_claims<'a>(line: &'a str, here: &str, page_dir: &str, queue: &str) -> Vec<&'a str> {
    let want = walk::abs_against(here, queue);
    queue::md_links(line)
        .into_iter()
        .filter(|l| !l.path.is_empty() && queue::is_slug(l.frag))
        .filter(|l| {
            let page = if page_dir.is_empty() { "." } else { page_dir };
            walk::abs_against(here, &format!("{}/{}", page, l.path)) == want
        })
        .map(|l| l.frag)
        .collect()
}

// spec: queue-kit/SPEC.md §check-queue-slug-liveness — assertion B's token is single-backtick: a
// double-backtick span is a quoted literal, not a citation
fn single_backtick_slugs(line: &str) -> Vec<&str> {
    let b = line.as_bytes();
    queue::backtick_slugs(line)
        .into_iter()
        .filter(|&(s, e)| !(s >= 2 && b[s - 2] == b'`') && !(e + 1 < b.len() && b[e + 1] == b'`'))
        .map(|(s, e)| &line[s..e])
        .collect()
}

// spec: queue-kit/SPEC.md §check-queue-slug-liveness — the valve rides the line or the one above,
// with a mandatory reason
fn valved(lines: &[&str], i: usize) -> bool {
    let has = |l: &str| {
        l.find(VALVE)
            .map(|at| {
                let rest = l[at + VALVE.len()..].trim_start();
                let reason = rest.split("-->").next().unwrap_or("").trim();
                !reason.is_empty()
            })
            .unwrap_or(false)
    };
    has(lines[i]) || (i > 0 && has(lines[i - 1]))
}

// spec: queue-kit/SPEC.md §check-queue-slug-liveness — assertion C's vocabulary: the configured
// single-word section names lowercased, plus `retired`
fn status_vocabulary(sec: &queue::Sections) -> Vec<(String, Option<String>)> {
    let mut out: Vec<(String, Option<String>)> = Vec::new();
    for name in [&sec.deferred, &sec.icebox, &sec.done] {
        if !name.is_empty() && !name.contains(char::is_whitespace) {
            out.push((name.to_ascii_lowercase(), Some(name.clone())));
        }
    }
    out.push(("retired".to_string(), None));
    out
}

// spec: queue-kit/SPEC.md §check-queue-slug-liveness — `(<status>)` right after the byte at `end`,
// one space allowed between, exactly one vocabulary word inside
fn status_after(line: &str, end: usize) -> Option<&str> {
    let rest = &line[end + 1..];
    let rest = rest.strip_prefix(' ').unwrap_or(rest);
    let inner = rest.strip_prefix('(')?;
    let close = inner.find(')')?;
    let word = &inner[..close];
    if word.is_empty() || !word.bytes().all(|c| c.is_ascii_lowercase()) {
        return None;
    }
    Some(word)
}

// spec: queue-kit/SPEC.md §check-queue-slug-liveness — the section each slug heads an entry in: an
// entry heading anywhere, or a bare bullet in the done section
fn slug_sections(text: &str, sec: &queue::Sections) -> Vec<(String, String)> {
    let mut out: Vec<(String, String)> = Vec::new();
    let mut cur: Option<&str> = None;
    for line in text.lines() {
        if queue::is_section_line(line) {
            cur = queue::heading_name(line);
            continue;
        }
        let Some(name) = cur else { continue };
        let slug = match queue::entry_heading(line) {
            Some((_, s)) => Some(s),
            None if !sec.done.is_empty() && name == sec.done => queue::bare_bullet_slug(line),
            None => None,
        };
        if let Some(s) = slug {
            out.push((s.to_string(), name.to_string()));
        }
    }
    out
}

fn status_findings(
    text: &str,
    sec: &queue::Sections,
    retired: &dyn Fn() -> Result<Vec<String>, String>,
    qpath: &Path,
) -> Result<Vec<String>, String> {
    let vocab = status_vocabulary(sec);
    let mut cands: Vec<(usize, &str, &str)> = Vec::new();
    for (i, line) in text.lines().enumerate() {
        // spec: queue-kit/SPEC.md §check-queue-slug-liveness — a status follows a backticked token's
        // closing backtick or a same-file link's closing paren
        let mut cited: Vec<(&str, usize)> = queue::backtick_slugs(line).into_iter().map(|(s, e)| (&line[s..e], e)).collect();
        cited.extend(
            queue::md_links(line)
                .into_iter()
                .filter(|l| l.path.is_empty() && queue::is_slug(l.frag))
                .map(|l| (l.frag, l.close)),
        );
        for (slug, end) in cited {
            if let Some(word) = status_after(line, end) {
                if vocab.iter().any(|(w, _)| w == word) {
                    cands.push((i + 1, slug, word));
                }
            }
        }
    }
    if cands.is_empty() {
        return Ok(Vec::new());
    }
    let homes = slug_sections(text, sec);
    let retired = retired()?;
    let mut out = Vec::new();
    for (ln, slug, word) in cands {
        let home = homes.iter().find(|(s, _)| s == slug).map(|(_, n)| n.as_str());
        let is_retired = retired.iter().any(|r| r == slug);
        if home.is_none() && !is_retired {
            continue;
        }
        let agrees = match vocab.iter().find(|(w, _)| w == word) {
            Some((_, Some(section))) => home == Some(section.as_str()),
            _ => is_retired,
        };
        if !agrees {
            let actual = match home {
                Some(n) => n.to_string(),
                None => "retired".to_string(),
            };
            out.push(format!(
                "{}:{}:{} says ({}) but is {}",
                qpath.display(),
                ln,
                slug,
                word,
                actual
            ));
        }
    }
    Ok(out)
}

fn surface_files(root: &Path, knob: &str) -> Result<Vec<PathBuf>, String> {
    let globs = queue::knob_array(knob)?;
    if globs.is_empty() {
        return Ok(Vec::new());
    }
    walk::glob_corpus(root, &globs).map_err(|e| {
        format!(
            "{} — the check could not run; treating as failure (not clean)",
            e
        )
    })
}

fn read(p: &Path) -> Result<String, String> {
    std::fs::read_to_string(p).map_err(|e| {
        format!(
            "cannot read {} ({}) — the check could not run; treating as failure (not clean)",
            p.display(),
            e
        )
    })
}

pub fn run(args: &[String]) -> i32 {
    match rule(args) {
        Ok(rc) => rc,
        Err(e) => {
            eprintln!("check-queue-slug-liveness: {}", e);
            e.status()
        }
    }
}

fn rule(args: &[String]) -> Result<i32, Fault> {
    let queue_knob = queue::knob_scalar("QUEUE_KIT_QUEUE_FILE").map_err(Fault::refused)?;
    let sec = queue::Sections::with_done().map_err(Fault::refused)?;

    let scanroot = args.first().map(String::as_str).unwrap_or(".");
    let root = Path::new(scanroot);
    if !root.is_dir() {
        return Err(Fault::refused(format!("not a directory: {}", scanroot)));
    }
    let prose = surface_files(root, "QUEUE_KIT_PROSE_SURFACE_GLOBS").map_err(Fault::refused)?;
    let cites = surface_files(root, "QUEUE_KIT_CITATION_SURFACE_GLOBS").map_err(Fault::refused)?;

    // spec: queue-kit/SPEC.md §check-queue-slug-liveness — the queue is looked for at the
    // configured path first and under the scan root second, so a case dir and a repo root
    // both resolve it
    let mut qpath = PathBuf::from(&queue_knob);
    if !qpath.is_file() {
        qpath = root.join(&queue_knob);
    }
    if !qpath.is_file() {
        if prose.is_empty() && cites.is_empty() {
            println!("QUEUE-SLUG-LIVENESS: clean (not applicable: no queue file and no surface configured — nothing to resolve)");
            return Ok(0);
        }
        return Err(Fault::refused(format!("queue file not found: {}", queue_knob)));
    }
    let qtext = read(&qpath).map_err(Fault::input)?;
    let live = queue::live_slugs(&qtext, &sec);
    let qfile = qpath.display().to_string();
    let cell: std::cell::OnceCell<Result<Vec<String>, String>> = std::cell::OnceCell::new();
    let retired = || cell.get_or_init(|| queue::retired_set(&qfile, &live)).clone();

    let here = walk::cwd().map_err(Fault::input)?;
    let mut dead: Vec<String> = Vec::new();
    for f in &prose {
        let text = read(f).map_err(Fault::input)?;
        let dir = f.parent().map(|d| d.display().to_string()).unwrap_or_default();
        for (i, line) in text.lines().enumerate() {
            for tok in queue_claims(line, &here, &dir, &qfile) {
                if !live.iter().any(|s| s == tok) {
                    dead.push(format!("{}:{}:{}", f.display(), i + 1, tok));
                }
            }
        }
    }

    let mut stale: Vec<String> = Vec::new();
    if !cites.is_empty() {
        let ret = retired().map_err(Fault::tool)?;
        if !ret.is_empty() {
            let stems = queue::tracked_stems(&qfile);
            for f in &cites {
                let text = read(f).map_err(Fault::input)?;
                let lines: Vec<&str> = text.lines().collect();
                for (i, line) in lines.iter().enumerate() {
                    for tok in single_backtick_slugs(line) {
                        if ret.iter().any(|r| r == tok)
                            && queue::name_live_at(&stems, tok).is_empty()
                            && !valved(&lines, i)
                        {
                            stale.push(format!("{}:{}:{}", f.display(), i + 1, tok));
                        }
                    }
                }
            }
        }
    }

    let status = status_findings(&qtext, &sec, &retired, &qpath).map_err(Fault::tool)?;

    if !dead.is_empty() {
        println!("check-queue-slug-liveness: link into the queue claims membership but names no live task:");
        for x in &dead {
            println!("  {}", x);
        }
        println!("  help: a link to <queue-file>#<slug> claims the slug is a live queue task. If the");
        println!("        task landed, drop the link and cite its owning SPEC; otherwise fix the");
        println!("        slug or restore the task to the queue.");
    }
    if !stale.is_empty() {
        println!("check-queue-slug-liveness: governed prose cites a retired queue slug as a live pointer:");
        for x in &stale {
            println!("  {}", x);
        }
        println!("  help: name the owning SPEC section or the defect itself in place of the slug; a");
        println!("        line that is history takes '<!-- retired-citation-exempt: <reason> -->' on it");
        println!("        or the line above.");
    }
    if !status.is_empty() {
        println!("check-queue-slug-liveness: status parenthetical disagrees with where the cited slug is:");
        for x in &status {
            println!("  {}", x);
        }
        println!("  help: correct the parenthetical to the slug's current section, or drop it.");
    }
    if !dead.is_empty() || !stale.is_empty() || !status.is_empty() {
        return Ok(1);
    }

    println!(
        "QUEUE-SLUG-LIVENESS: clean ({} prose surface(s), {} citation surface(s) scanned; every link into the queue resolves to a live task, no retired slug is cited and every status parenthetical agrees in {})",
        prose.len(),
        cites.len(),
        qpath.display()
    );
    Ok(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sec() -> queue::Sections {
        queue::Sections {
            active: vec!["New Features".into()],
            deferred: "Deferred".into(),
            icebox: "Icebox".into(),
            done: "Done".into(),
        }
    }

    // spec: queue-kit/SPEC.md §check-queue-slug-liveness — a claim is a link resolving to the queue
    // file from the citing page's directory, with a slug-shaped fragment; bold code claims nothing
    #[test]
    fn a_claim_is_a_link_into_the_queue_file_with_a_slug_fragment() {
        let l = "see [a-b](../TASK-QUEUE.md#a-b), [c](other.md#c), [d](../TASK-QUEUE.md#Not) and **`e`**";
        assert_eq!(queue_claims(l, "/r", "docs", "TASK-QUEUE.md"), vec!["a-b"]);
        assert_eq!(queue_claims("[x](TASK-QUEUE.md#x)", "/r", "", "TASK-QUEUE.md"), vec!["x"]);
        assert!(queue_claims("[x](TASK-QUEUE.md#x)", "/r", "docs", "TASK-QUEUE.md").is_empty());
    }

    // spec: queue-kit/SPEC.md §check-queue-slug-liveness — an absolute page directory and a relative
    // queue path resolve against one base, so a page an absolute glob reaches still claims
    #[test]
    fn an_absolute_page_dir_claims_against_a_relative_queue() {
        let l = "[a-b](../TASK-QUEUE.md#a-b)";
        assert_eq!(queue_claims(l, "/r", "/r/docs", "TASK-QUEUE.md"), vec!["a-b"]);
        assert_eq!(queue_claims(l, "/r", "/r/docs", "/r/TASK-QUEUE.md"), vec!["a-b"]);
        assert!(queue_claims(l, "/r", "/elsewhere/docs", "TASK-QUEUE.md").is_empty());
    }

    #[test]
    fn a_retired_citation_token_is_single_backtick() {
        assert_eq!(single_backtick_slugs("see `a-b` and ``c-d``"), vec!["a-b"]);
        assert_eq!(single_backtick_slugs("**`x`**"), vec!["x"]);
    }

    #[test]
    fn the_valve_needs_a_reason_on_the_line_or_the_one_above() {
        let lines = vec!["<!-- retired-citation-exempt: history -->", "`x`", "`y`"];
        assert!(valved(&lines, 1));
        assert!(!valved(&lines, 2));
        let bare = vec!["`x` <!-- retired-citation-exempt: -->"];
        assert!(!valved(&bare, 0));
    }

    #[test]
    fn a_status_parenthetical_agrees_with_the_slug_section() {
        let q = "## New Features\n\n### a-live\n\nx\n\n## Deferred\n\n### b-def\n\ncites [c-ice](#c-ice) (icebox), `b-def` (deferred), [a-live](#a-live) (deferred), `d-done` (retired), `gone` (retired), `x-none` (done), `d-done` (landed 2026)\n\n## Icebox\n\n### c-ice\n\ny\n\n## Done\n\n- d-done\n";
        let ret = || Ok(vec!["d-done".to_string(), "gone".to_string()]);
        let out = status_findings(q, &sec(), &ret, Path::new("Q.md")).expect("status");
        assert_eq!(out, vec!["Q.md:11:a-live says (deferred) but is New Features".to_string()]);
        let q2 = "## Deferred\n\n### b-def\n\n`d-done` (icebox) and `gone` (done)\n\n## Done\n\n- d-done\n";
        let out = status_findings(q2, &sec(), &ret, Path::new("Q.md")).expect("status");
        assert_eq!(
            out,
            vec![
                "Q.md:5:d-done says (icebox) but is Done".to_string(),
                "Q.md:5:gone says (done) but is retired".to_string(),
            ]
        );
    }

    #[test]
    fn a_multi_word_section_is_outside_the_vocabulary() {
        let mut s = sec();
        s.icebox = "Cold Storage".into();
        let words: Vec<String> = status_vocabulary(&s).into_iter().map(|(w, _)| w).collect();
        assert_eq!(words, vec!["deferred", "done", "retired"]);
    }
}
