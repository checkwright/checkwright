// spec: doctrine-kit/SPEC.md §stage-rules — the craft-rule router: for a given stage, the pointers
// to every rule whose `*Stages:*` trailer routes to it, one line each, read from the doctrine file
// at run time so no rule content and no stage vocabulary is baked here
// spec: gate-sdk/SPEC.md §The non-gate arm — an `Arm::Emit` because the contract is a document and
// a missing `<stage>` is exit 2 and an unreadable doctrine file exit 3, which is exactly what that
// variant collapses to
use crate::emit;
use crate::exit::Fault;
use crate::walk;

// spec: gate-sdk/SPEC.md §The non-gate arm — the declared knobs: a hardcoded top-level flag would
// hide the read from the knob-file derivation
pub const KNOBS: &[&str] = &["DOCTRINE_KIT_DOCTRINE_FILE", "DOCTRINE_KIT_STAGE_MAP"];
const MAP_KNOB: &str = "DOCTRINE_KIT_STAGE_MAP";
pub const USAGE: &str = "usage: --emit stage-rules <stage> [doctrine-file]";

// spec: doctrine-kit/SPEC.md §stage-rules — kit mechanism (the kit ships `DOCTRINE.md`), never
// config: what crosses to a consumer is the rule content in that file, not this heading
const CRAFT_SECTION: &str = "## Engineering-craft rules";

// spec: doctrine-kit/SPEC.md §stage-rules — awk's `^#+[[:space:]]` heading level, so a line that
// is not a heading is level 0 and can never open or close the section
fn hlevel(line: &str) -> usize {
    let b = line.as_bytes();
    let n = b.iter().take_while(|c| **c == b'#').count();
    if n == 0 || !matches!(b.get(n), Some(b' ') | Some(b'\t')) {
        return 0;
    }
    n
}

// spec: doctrine-kit/SPEC.md §stage-rules — a numbered craft rule's number and bolded name, the
// shell form's four substitutions in order: they strip from the FIRST match, which is what keeps a
// name carrying a period or a second bold run from being truncated differently here
fn rule_head(line: &str) -> Option<(String, String)> {
    let b = line.as_bytes();
    let mut i = 0;
    while i < b.len() && b[i].is_ascii_digit() {
        i += 1;
    }
    if i == 0 {
        return None;
    }
    let num = &line[..i];
    let after = line.get(i..)?.strip_prefix('.')?;
    let trimmed = after.trim_start_matches([' ', '\t']);
    if trimmed.len() == after.len() {
        return None;
    }
    let name = trimmed.strip_prefix("**")?;
    let name = match name.find("**") {
        Some(j) => &name[..j],
        None => name,
    };
    Some((
        num.to_string(),
        name.strip_suffix('.').unwrap_or(name).to_string(),
    ))
}

// spec: doctrine-kit/SPEC.md §stage-rules — the `*Stages:*` trailer's tokens: split on a comma,
// then strip every space from the token, so a routing is matched on the bare stage name
fn stages_trailer(line: &str) -> Option<Vec<String>> {
    let t = line.trim_start_matches([' ', '\t']);
    let val = t.strip_prefix("*Stages:*")?;
    Some(
        val.split(',')
            .map(|s| s.chars().filter(|c| !c.is_whitespace()).collect())
            .collect(),
    )
}

// spec: doctrine-kit/SPEC.md §stage-rules — the map's entry grammar, one parse for the kit's table
// validator and the emitter: `<phase>=<stage>[,<stage>…]`, each side trimmed, every malformed
// entry named
pub(crate) fn parse_map(entries: &[String]) -> Result<Vec<(String, Vec<String>)>, Vec<String>> {
    let mut map: Vec<(String, Vec<String>)> = Vec::new();
    let mut errs = Vec::new();
    for (k, e) in entries.iter().enumerate() {
        let at = |why: &str| format!("{}[{}] = '{}' {}", MAP_KNOB, k, e, why);
        let Some((phase, list)) = e.split_once('=') else {
            errs.push(at("has no '=': an entry is <phase>=<stage>[,<stage>…]"));
            continue;
        };
        let phase = phase.trim();
        let stages: Vec<String> = list.split(',').map(|s| s.trim().to_string()).collect();
        if phase.is_empty() {
            errs.push(at("has an empty phase"));
        } else if list.trim().is_empty() {
            errs.push(at("has an empty stage list"));
        } else if stages.iter().any(String::is_empty) {
            errs.push(at("has an empty stage"));
        } else if map.iter().any(|(p, _)| p == phase) {
            errs.push(at(&format!("names the phase '{}' a second time", phase)));
        } else {
            map.push((phase.to_string(), stages));
        }
    }
    if errs.is_empty() {
        Ok(map)
    } else {
        Err(errs)
    }
}

// spec: doctrine-kit/SPEC.md §stage-rules — the craft section's lines, a deeper heading inside it
// and a same-or-shallower heading closing it; `None` where the text opens no craft section
fn craft_lines(text: &str) -> Option<Vec<&str>> {
    let mut lines = Vec::new();
    let mut found = false;
    let mut insec = false;
    let mut start_lvl = 0usize;
    for line in text.lines() {
        let lvl = hlevel(line);
        if !insec {
            if lvl > 0 && line.starts_with(CRAFT_SECTION) {
                insec = true;
                found = true;
                start_lvl = lvl;
            }
            continue;
        }
        if lvl > 0 && lvl <= start_lvl {
            insec = false;
            continue;
        }
        lines.push(line);
    }
    found.then_some(lines)
}

// spec: doctrine-kit/SPEC.md §stage-rules — the known stages, every token a craft trailer names
// with `—` excluded; `None` where the text has no craft section, which skips the check
fn known_stages(text: &str) -> Option<Vec<String>> {
    let mut known: Vec<String> = craft_lines(text)?
        .into_iter()
        .filter_map(stages_trailer)
        .flatten()
        .filter(|t| !t.is_empty() && t != "—")
        .collect();
    known.sort();
    known.dedup();
    Some(known)
}

// spec: doctrine-kit/SPEC.md §stage-rules — each well-formed entry mapping a stage outside the known
// set, named by its index with the known stages listed
pub(crate) fn unknown_stages(entries: &[String], text: &str, path: &str) -> Vec<String> {
    let (Ok(map), Some(known)) = (parse_map(entries), known_stages(text)) else { return Vec::new() };
    let mut errs = Vec::new();
    for (k, (e, (_, stages))) in entries.iter().zip(&map).enumerate() {
        for s in stages.iter().filter(|s| !known.contains(s)) {
            errs.push(format!(
                "{}[{}] = '{}' maps the stage '{}', which no *Stages:* trailer in {} names — map the phase to one of: {}",
                MAP_KNOB,
                k,
                e,
                s,
                path,
                known.join(", ")
            ));
        }
    }
    errs
}

// spec: doctrine-kit/SPEC.md §stage-rules — the kit validator's half: the doctrine file the knob
// names, unread where it is missing, since the arm reading it owns that failure
pub(crate) fn unknown_in_file(entries: &[String], path: &str) -> Vec<String> {
    if entries.is_empty() {
        return Vec::new();
    }
    emit::read_text(path).map_or_else(|_| Vec::new(), |text| unknown_stages(entries, &text, path))
}

// spec: doctrine-kit/SPEC.md §stage-rules — a mapped phase stands for its entry's stages, an
// unmapped one for itself
fn resolve(map: &[(String, Vec<String>)], stage: &str) -> Vec<String> {
    map.iter()
        .find(|(p, _)| p == stage)
        .map(|(_, s)| s.clone())
        .unwrap_or_else(|| vec![stage.to_string()])
}

// spec: doctrine-kit/SPEC.md §stage-rules — an unknown stage and an absent craft section each yield
// **empty output at exit 0**, graceful by design; a rule any of the stages names is printed once,
// in doctrine order
pub fn render(text: &str, stages: &[String], path: &str) -> String {
    let mut out = String::new();
    let mut cur_num = String::new();
    let mut cur_name = String::new();
    for line in craft_lines(text).unwrap_or_default() {
        if let Some((num, name)) = rule_head(line) {
            cur_num = num;
            cur_name = name;
        } else if let Some(toks) = stages_trailer(line) {
            if toks.iter().any(|t| stages.contains(t)) {
                out.push_str(&format!("  • {}. {} — {}\n", cur_num, cur_name, path));
            }
        }
    }
    out
}

// spec: doctrine-kit/SPEC.md §stage-rules — `<stage>` required, `[doctrine-file]` optional and
// overriding the knob, the shell precedence unchanged; the optional positional is kept because the
// gate and the installer it matches still take theirs (gate-sdk/SPEC.md §The non-gate arm)
pub fn emit(args: &[String]) -> Result<String, Fault> {
    let args = super::file_survey::positionals(args, "stage")
        .map_err(|e| Fault::usage(format!("{}\n{}", e, USAGE)))?;
    let stage = match args.first().filter(|a| !a.is_empty()) {
        Some(s) => s.clone(),
        None => return Err(Fault::refused(USAGE)),
    };
    let path = match args.get(1).filter(|a| !a.is_empty()) {
        Some(p) => p.clone(),
        None => walk::knob_scalar("DOCTRINE_KIT_DOCTRINE_FILE").map_err(Fault::refused)?,
    };
    // spec: doctrine-kit/SPEC.md §stage-rules — the kit's table validator refuses a malformed entry
    // before this read, so a parse failure here is a validator bug
    let entries = walk::knob_array(MAP_KNOB).map_err(Fault::refused)?;
    let map = parse_map(&entries).map_err(|e| Fault::refused(e.join("\n")))?;
    let text = emit::read_text(&path)
        .map_err(|_| Fault::reading(&path, format!("doctrine file not found: {} — treating as failure", path)))?;
    let unknown = unknown_stages(&entries, &text, &path);
    if !unknown.is_empty() {
        return Err(Fault::refused(unknown.join("\n")));
    }
    Ok(render(&text, &resolve(&map, &stage), &path))
}

#[cfg(test)]
mod tests {
    use super::*;

    const DOC: &str = "\
# Doctrine

## Engineering-craft rules

1. **Alpha rule.** Body text.
   *Stages:* build, validate

2. **Beta rule** — a name with no trailing period.
   *Stages:* close

### A deeper heading does not close the section

3. **Gamma rule.**
   *Stages:* build

5. **Epsilon rule.** Routed to no stage.
   *Stages:* —

## A sibling heading does close it

4. **Delta rule.**
   *Stages:* build, deploy
";

    fn one(s: &str) -> Vec<String> {
        vec![s.to_string()]
    }

    fn entries(xs: &[&str]) -> Vec<String> {
        xs.iter().map(|s| s.to_string()).collect()
    }

    fn routed(map: &[&str], phase: &str) -> String {
        render(DOC, &resolve(&parse_map(&entries(map)).expect("parses"), phase), "DOCTRINE.md")
    }

    #[test]
    fn a_routed_stage_gets_one_pointer_line_per_rule_and_a_deeper_heading_does_not_close() {
        assert_eq!(
            render(DOC, &one("build"), "DOCTRINE.md"),
            "  • 1. Alpha rule — DOCTRINE.md\n  • 3. Gamma rule — DOCTRINE.md\n"
        );
        assert_eq!(
            render(DOC, &one("close"), "DOCTRINE.md"),
            "  • 2. Beta rule — DOCTRINE.md\n"
        );
    }

    // spec: doctrine-kit/SPEC.md §stage-rules — the two graceful limits, preserved verbatim because
    // an idiomatic rewrite would make either an error: both are empty output, never a diagnostic
    #[test]
    fn an_unknown_stage_and_an_absent_craft_section_are_both_empty_output() {
        assert_eq!(render(DOC, &one("no-such-stage"), "DOCTRINE.md"), "");
        assert_eq!(render("# Doctrine\n\n## Other\n\n1. **X.**\n   *Stages:* build\n", &one("build"), "d.md"), "");
        assert_eq!(render("", &one("build"), "d.md"), "");
    }

    // spec: doctrine-kit/SPEC.md §stage-rules — a phase mapped to several stages takes every rule
    // either names, each once and in doctrine order
    #[test]
    fn a_phase_mapped_to_two_stages_prints_each_rule_once_in_doctrine_order() {
        assert_eq!(
            routed(&["implement=close, build"], "implement"),
            "  • 1. Alpha rule — DOCTRINE.md\n  • 2. Beta rule — DOCTRINE.md\n  • 3. Gamma rule — DOCTRINE.md\n"
        );
        assert_eq!(routed(&["implement=build,validate"], "implement"), routed(&[], "build"));
    }

    // spec: doctrine-kit/SPEC.md §stage-rules — an unmapped phase routes as itself, and the empty map
    // is the identity
    #[test]
    fn an_unmapped_phase_routes_as_itself_and_the_empty_map_is_the_identity() {
        assert_eq!(routed(&["implement=build"], "close"), "  • 2. Beta rule — DOCTRINE.md\n");
        for stage in ["build", "close", "validate", "no-such-stage"] {
            assert_eq!(routed(&[], stage), render(DOC, &one(stage), "DOCTRINE.md"));
        }
    }

    // spec: doctrine-kit/SPEC.md §stage-rules — a mapped stage no craft trailer names is refused, by
    // its entry's index with the known stages listed: one outside the section, one named only by a
    // `—` trailer, a misspelling; a missing craft section skips the check
    #[test]
    fn a_mapped_stage_no_craft_trailer_names_is_refused() {
        let unknown = |map: &[&str]| unknown_stages(&entries(map), DOC, "DOCTRINE.md");
        assert!(unknown(&["implement=build, validate", "wrap=close"]).is_empty());
        assert_eq!(
            unknown(&["implement=build", "ship=deploy"]),
            vec!["DOCTRINE_KIT_STAGE_MAP[1] = 'ship=deploy' maps the stage 'deploy', which no *Stages:* trailer in DOCTRINE.md names — map the phase to one of: build, close, validate"]
        );
        assert_eq!(unknown(&["none=—"]).len(), 1);
        assert_eq!(unknown(&["code=biuld, validate"]).len(), 1);
        assert!(unknown(&["implement"]).is_empty());
        assert!(unknown_stages(&entries(&["code=biuld"]), "# Doctrine\n\n## Other\n", "d.md").is_empty());
    }

    // spec: doctrine-kit/SPEC.md §stage-rules — each malformed entry form is refused, named by its
    // index
    #[test]
    fn a_malformed_map_entry_is_refused_by_its_index() {
        for (bad, why) in [
            ("implement", "has no '='"),
            ("=build", "has an empty phase"),
            ("implement=", "has an empty stage list"),
            ("implement=build,,validate", "has an empty stage"),
            ("implement=build, ", "has an empty stage"),
        ] {
            let e = parse_map(&entries(&["ok=build", bad])).expect_err(bad);
            assert_eq!(e.len(), 1, "{:?}", e);
            assert!(e[0].starts_with(&format!("DOCTRINE_KIT_STAGE_MAP[1] = '{}' {}", bad, why)), "{:?}", e);
        }
        let e = parse_map(&entries(&["implement=build", "implement=validate"])).expect_err("twice");
        assert_eq!(e, vec!["DOCTRINE_KIT_STAGE_MAP[1] = 'implement=validate' names the phase 'implement' a second time"]);
    }

    // spec: doctrine-kit/SPEC.md §stage-rules — the arm bakes no stage vocabulary: the token is
    // compared against the caller's argument, so a consumer's renamed set routes nothing
    #[test]
    fn the_trailer_is_matched_on_the_bare_token_after_whitespace_is_stripped() {
        assert_eq!(
            stages_trailer("   *Stages:* build , validate"),
            Some(vec!["build".to_string(), "validate".to_string()])
        );
        assert_eq!(stages_trailer("not a trailer"), None);
        assert_eq!(
            rule_head("12. **Named thing.** rest"),
            Some(("12".to_string(), "Named thing".to_string()))
        );
        assert_eq!(rule_head("- **not numbered**"), None);
        assert_eq!(rule_head("3.**no space**"), None);
    }

    // spec: doctrine-kit/SPEC.md §stage-rules — a missing `<stage>` is exit 2
    #[test]
    fn a_missing_stage_argument_refuses() {
        let _knobs = crate::knobenv::lock();
        assert_eq!(emit(&[]).err().map(|f| f.status()), Some(crate::exit::USAGE));
        assert_eq!(emit(&["".to_string()]).err().map(|f| f.status()), Some(crate::exit::USAGE));
    }
}
