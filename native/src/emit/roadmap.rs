// spec: queue-kit/SPEC.md §The roadmap arm — the public roadmap projected off the queue's
// [roadmap:] tags. The arm ships the projection *grammar* only; every horizon and track name is a knob
// (§The tag algebra), so not one enters here.
use crate::exit::Fault;
use crate::marker;
use crate::queue::{self, RoadmapEntry, Sections};

pub const USAGE: &str = "\
usage: --emit roadmap [--emit|--write] [queue-file]
  --emit (default): print the generated block, the surface check-roadmap-fresh byte-compares.
  --write: splice that block between QUEUE_KIT_ROADMAP_FILE's markers, touching nothing outside them.
";

enum Mode {
    Emit,
    Write,
}

fn parse(args: &[String]) -> Result<(Mode, String), Fault> {
    let mut mode = Mode::Emit;
    let mut file = String::new();
    for a in args {
        match a.as_str() {
            "--emit" => mode = Mode::Emit,
            "--write" => mode = Mode::Write,
            other if other.starts_with('-') => {
                return Err(Fault::usage(format!("unknown option: {}\n{}", other, USAGE)))
            }
            other => file = other.to_string(),
        }
    }
    Ok((mode, file))
}

// spec: queue-kit/SPEC.md §The roadmap arm — every configured horizon gets its heading, in the
// knob array's own order; an empty horizon is its heading alone, one blank line between horizons.
fn body(entries: &[RoadmapEntry], horizons: &[String], base: &str) -> String {
    let mut out = String::new();
    for (i, h) in horizons.iter().enumerate() {
        if i > 0 {
            out.push('\n');
        }
        out.push_str(&format!("### {}\n", h));
        let mut bullets = String::new();
        for e in entries {
            if e.slug.is_empty() || e.tags != 1 {
                continue;
            }
            // path-dialect-exempt: a queue `[roadmap:]` tag's `horizon/track` field — the `/` is
            // the tag grammar's field separator rather than a path separator, as the `split_once`
            // below reads it (queue-kit/SPEC.md §The tag algebra)
            if !e.field.starts_with(&format!("{}/", h)) {
                continue;
            }
            // spec: queue-kit/SPEC.md §The tag algebra — bash's `${fieldv#*/}`: the track is
            // everything past the *first* slash, so a three-field value fails the next test
            // rather than silently projecting its middle segment
            let track = match e.field.split_once('/') {
                Some((_, t)) => t,
                None => continue,
            };
            if track.is_empty() || track.contains('/') {
                continue;
            }
            // spec: queue-kit/SPEC.md §The roadmap arm — the whitelist: an entry with no single
            // summary tag contributes no prose, so unmarked body text can never reach the page
            // even when the gate is bypassed
            if e.summaries != 1 || e.summary.is_empty() {
                continue;
            }
            bullets.push_str(&format!(
                "- [{}]({}#{}) *({})* — {}\n",
                e.slug, base, e.slug, track, e.summary
            ));
        }
        if !bullets.is_empty() {
            out.push('\n');
            out.push_str(&bullets);
        }
    }
    // comment-tier-exempt: load-bearing blank — kramdown ends a list only on a blank
    // line, else the :end marker abuts the last bullet and is absorbed into that <li>;
    // the byte-compare strips trailing newlines on both sides, so it still holds.
    out.push('\n');
    out
}

pub fn emit(args: &[String]) -> Result<String, Fault> {
    let (mode, file) = parse(args)?;
    let (file, spelled) = if file.is_empty() {
        (
            queue::knob_scalar("QUEUE_KIT_QUEUE_FILE").map_err(Fault::refused)?,
            crate::walk::knob_spelled("QUEUE_KIT_QUEUE_FILE").map_err(Fault::refused)?,
        )
    } else {
        (file.clone(), file)
    };
    let text = std::fs::read_to_string(&file)
        .map_err(|_| Fault::reading(&file, format!("queue file not found: {}", file)))?;
    let horizons = queue::knob_array("QUEUE_KIT_HORIZONS").map_err(Fault::refused)?;
    if horizons.is_empty() {
        return Err(Fault::refused(
            "QUEUE_KIT_HORIZONS is empty — no roadmap vocabulary is configured",
        ));
    }
    let sec = Sections::active_and_deferred().map_err(Fault::refused)?;
    let page = queue::knob_scalar("QUEUE_KIT_ROADMAP_FILE").map_err(Fault::refused)?;
    let spelled_page = crate::walk::knob_spelled("QUEUE_KIT_ROADMAP_FILE").map_err(Fault::refused)?;
    let text = body(&queue::roadmap_entries(&text, &sec), &horizons, &link_base(&spelled_page, &spelled));

    if let Mode::Emit = mode {
        return Ok(text);
    }

    if page.is_empty() {
        return Err(Fault::refused(
            "--write needs QUEUE_KIT_ROADMAP_FILE; it is empty (no projection page configured)",
        ));
    }
    if !std::path::Path::new(&page).is_file() {
        return Err(Fault::refused(format!("projection page not found: {}", page)));
    }
    let name = queue::knob_scalar("QUEUE_KIT_ROADMAP_MARKER").map_err(Fault::refused)?;
    marker::write_block(&page, &begin(&name), &end(&name), &text).map_err(Fault::input)?;
    Ok(format!("roadmap: replaced the {} block in {}\n", name, page))
}

// spec: queue-kit/SPEC.md §The roadmap arm — the queue file's path relative to the page's directory,
// both as spelled, so the link is the same with or without a designation; the lexical relative
// path from the page file is one level too deep, its first `..` the page's own name
fn link_base(page: &str, queue: &str) -> String {
    if page.is_empty() {
        return queue.to_string();
    }
    let from_file = crate::walk::relative_to(&format!("/{}", page), &format!("/{}", queue));
    from_file.strip_prefix("../").map(str::to_string).unwrap_or(from_file)
}

// spec: gate-sdk/SPEC.md §lib/inject.sh — the marker pair's spelling, derived from the configured
// name at both readers so the arm and check-roadmap-fresh cannot disagree about what bounds the
// block they compare.
pub fn begin(name: &str) -> String {
    format!("<!-- {}:begin -->", name)
}

pub fn end(name: &str) -> String {
    format!("<!-- {}:end -->", name)
}

#[cfg(test)]
mod tests {
    use super::*;

    // spec: gate-sdk/SPEC.md §The non-gate arm — `--help` is no per-arm help flag: it is the
    // member's shape refusal, which carries the usage
    #[test]
    fn help_is_a_refusal_carrying_the_usage() {
        let _knobs = crate::knobenv::lock();
        for help in ["--help", "-h"] {
            let err = emit(&[help.to_string()]).expect_err("help must refuse");
            assert!(err.contains(help) && err.contains(USAGE), "{}", err);
        }
    }

    fn entry(tags: usize, field: &str, slug: &str, sums: usize, summary: &str) -> RoadmapEntry {
        RoadmapEntry {
            tags,
            field: field.to_string(),
            slug: slug.to_string(),
            summaries: sums,
            summary: summary.to_string(),
        }
    }

    fn horizons() -> Vec<String> {
        vec!["soon".to_string(), "someday".to_string()]
    }

    // spec: queue-kit/SPEC.md §The roadmap arm — an empty horizon is its heading alone, and the
    // block ends on one blank line the kramdown list needs
    #[test]
    fn every_configured_horizon_gets_a_heading_in_the_knobs_own_order() {
        let e = vec![entry(1, "soon/alpha", "a-thing", 1, "A public sentence.")];
        assert_eq!(
            body(&e, &horizons(), "TASK-QUEUE.md"),
            "### soon\n\n- [a-thing](TASK-QUEUE.md#a-thing) *(alpha)* — A public sentence.\n\n\
             ### someday\n\n"
        );
    }

    #[test]
    fn an_empty_horizon_before_a_filled_one_is_its_heading_and_one_blank_line() {
        let e = vec![entry(1, "someday/alpha", "a-thing", 1, "A public sentence.")];
        assert_eq!(
            body(&e, &horizons(), "TASK-QUEUE.md"),
            "### soon\n\n### someday\n\n- [a-thing](TASK-QUEUE.md#a-thing) *(alpha)* — \
             A public sentence.\n\n"
        );
    }

    // spec: queue-kit/SPEC.md §The roadmap arm — the link target is the queue relative to the page's
    // directory, and an unconfigured page leaves the queue path as the arm read it
    #[test]
    fn the_link_base_is_the_queue_relative_to_the_pages_directory() {
        assert_eq!(link_base("ROADMAP.md", "TASK-QUEUE.md"), "TASK-QUEUE.md");
        assert_eq!(link_base("docs/roadmap.md", "TASK-QUEUE.md"), "../TASK-QUEUE.md");
        assert_eq!(link_base("docs/roadmap.md", "docs/q.md"), "q.md");
        assert_eq!(link_base("", "TASK-QUEUE.md"), "TASK-QUEUE.md");
    }

    // spec: queue-kit/SPEC.md §The roadmap arm — the whitelist and the field grammar: a second
    // tag, an unparseable field, a three-field value and a missing or doubled declaration each
    // contribute nothing rather than a partial bullet
    #[test]
    fn only_a_single_tag_a_two_field_value_and_one_declaration_project() {
        let e = vec![
            entry(2, "soon/alpha", "two-tags", 1, "s"),
            entry(1, "soon", "no-slash", 1, "s"),
            entry(1, "soon/a/b", "three-fields", 1, "s"),
            entry(1, "soon/", "empty-track", 1, "s"),
            entry(1, "soon/alpha", "no-decl", 0, ""),
            entry(1, "soon/alpha", "two-decl", 2, "s"),
            entry(1, "elsewhere/alpha", "other-horizon", 1, "s"),
        ];
        let out = body(&e, &horizons(), "TASK-QUEUE.md");
        assert!(out.starts_with("### soon\n\n### someday\n"), "{}", out);
        for slug in [
            "two-tags",
            "no-slash",
            "three-fields",
            "empty-track",
            "no-decl",
            "two-decl",
            "other-horizon",
        ] {
            assert!(!out.contains(slug), "{} reached the page:\n{}", slug, out);
        }
    }
}
