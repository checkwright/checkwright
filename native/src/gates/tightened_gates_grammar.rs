// spec: installer/SPEC.md §The upgrade contract — every release note's gates section, under its
// roster heading or an alias, resolves to an explicit `None` or to a non-empty set of backticked bare gate names; a
// non-`none` section yielding no tokens is the silently-empty declaration the smoke cannot see
use crate::declaration;
use crate::declaration::{SectionVerdict, TokenRule};
use crate::exit::Fault;
use crate::gates::release_bump::read_text;
use crate::release_sections;
use crate::walk;
use std::path::Path;

// spec: gate-sdk/SPEC.md §lib/declaration.sh — `^release:[[:space:]]+v` inside the front-matter
// span, the gate's own literal shape, so it is matched directly rather than compiled
fn is_note(text: &str) -> bool {
    let lines: Vec<&str> = text.lines().collect();
    lines[..crate::spec::front_matter_span(&lines)].iter().any(|l| {
        l.strip_prefix("release:")
            .map(|r| {
                let t = r.trim_start_matches([' ', '\t', '\r', '\x0b', '\x0c']);
                t.len() < r.len() && t.starts_with('v')
            })
            .unwrap_or(false)
    })
}

pub fn run(args: &[String]) -> i32 {
    match rule(args) {
        Ok(rc) => rc,
        Err(e) => {
            eprintln!("check-tightened-gates-grammar: {}", e);
            e.status()
        }
    }
}

fn rule(args: &[String]) -> Result<i32, Fault> {
    let posts = crate::fresh::positional_or_knob(args, 0, "GATE_LOCAL_RELEASE_POSTS_DIR").map_err(Fault::refused)?;
    let posts = posts.as_str();
    if !Path::new(posts).is_dir() {
        return Err(Fault::refused(format!("posts dir not found: {}", posts)));
    }
    let roster = release_sections::roster().map_err(Fault::refused)?;
    let gates = release_sections::find(&roster, release_sections::Role::Gates);
    let names = gates.map(|g| g.names()).unwrap_or_default();
    let section = gates.map_or("", |g| g.heading.as_str());

    let mut errors: Vec<String> = Vec::new();
    let (mut notes, mut tokens, mut none) = (0usize, 0usize, 0usize);
    // spec: installer/SPEC.md §The upgrade contract — a roster with no gates role leaves the notes
    // unread, never the declaration surface's other sections
    let read_notes = if gates.is_some() { walk::glob_files(Path::new(posts), &["*.md".to_string()]).map_err(Fault::input)? } else { Vec::new() };
    for f in read_notes {
        let path = f.display().to_string();
        let text = read_text(&path).map_err(Fault::input)?;
        if !is_note(&text) {
            continue;
        }
        notes += 1;
        match declaration::section_tokens(&text, &names, TokenRule::GateName) {
            SectionVerdict::ExplicitNone => none += 1,
            SectionVerdict::Tokens(t) => tokens += t.len(),
            SectionVerdict::Unparsed(b) if b.is_empty() => errors.push(format!(
                "{}: '{}' is not `None` and yields no lead token at all — the parse resolves to an empty allowed-red set the note contradicts",
                path, section
            )),
            SectionVerdict::Unparsed(b) => {
                for line in b {
                    errors.push(format!(
                        "{}: '{}' bullet's lead token is unreadable: {}",
                        path,
                        section,
                        line.chars().take(72).collect::<String>()
                    ));
                }
            }
            SectionVerdict::Absent => errors.push(format!(
                "{}: no '{}' section — every release note carries the fixed sections its note grammar rosters",
                path, section
            )),
        }
    }

    // spec: installer/SPEC.md §The upgrade contract — the release declaration surface is held to the
    // same grammar at every commit; a surface not yet carrying the section, or carrying it empty, is
    // a declaration still accumulating, never a finding
    let surface = match args.get(1).filter(|a| !a.is_empty()) {
        Some(s) => s.clone(),
        None => format!(
            "{}/release-declarations.md",
            walk::knob_scalar("GATE_SDK_WORKFLOW_DIR").map_err(Fault::refused)?
        ),
    };
    let surface_read = Path::new(&surface).exists();
    let mut surface_sections = 0usize;
    if surface_read {
        let text = read_text(&surface).map_err(Fault::input)?;
        let (found, read) = surface_findings(&surface, &text, &roster);
        errors.extend(found);
        surface_sections = read;
    } else if args.get(1).is_some_and(|a| !a.is_empty()) {
        return Err(Fault::refused(format!("declaration surface not found: {}", surface)));
    }

    if !errors.is_empty() {
        println!(
            "check-tightened-gates-grammar: {} unreadable tightened-gates declaration(s):",
            errors.len()
        );
        for e in &errors {
            println!("  {}", e);
        }
        let gates_rule = if gates.is_some() { format!("a '{}' bullet's lead token is a backticked, unbolded bare gate name directly after the bullet marker (- `check-foo` — …); strip any bold emphasis and add the backticks. A release that landed or tightened no gate states a bare \"None.\" body instead. The surface's other sections take their own rule: ", section) } else { "each surface section takes its own rule: ".to_string() };
        println!("  help: {}{}. installer/SPEC.md §The upgrade contract owns the grammar; a mechanical consumer reads these tokens as the release's allowed-red set, so a section that parses to nothing disarms it silently.", gates_rule, surface_rules(&roster));
        return Ok(1);
    }
    let read = if gates.is_some() {
        format!("{} release note(s) under {}; {} declare `None`, the rest resolve {} lead token(s)", notes, posts, none, tokens)
    } else {
        "no release note read: the release-section roster carries no gates role".to_string()
    };
    println!(
        "TIGHTENED-GATES-GRAMMAR: clean ({}; declaration surface {} {})",
        read,
        surface,
        if surface_read { format!("read: {} section(s)", surface_sections) } else { "absent".to_string() }
    );
    Ok(0)
}

// spec: installer/SPEC.md §The upgrade contract — the surface carries every declaration-bearing section
// but Platforms, which composition derives, so a section the roster gives no rule or gives Platforms is not read
fn surface_roles(roster: &[release_sections::Section]) -> impl Iterator<Item = (&release_sections::Section, TokenRule)> {
    roster
        .iter()
        .filter(|s| s.role != release_sections::Role::Platforms)
        .filter_map(|s| s.role.token_rule().map(|r| (s, r)))
}

fn rule_words(rule: TokenRule) -> &'static str {
    match rule {
        TokenRule::GateName => "a backticked bare gate name",
        TokenRule::Backticked => "a backticked token",
        TokenRule::Bolded => "a bolded token",
    }
}

fn surface_rules(roster: &[release_sections::Section]) -> String {
    surface_roles(roster).map(|(s, r)| format!("'{}' takes {}", s.heading, rule_words(r))).collect::<Vec<_>>().join("; ")
}

// spec: installer/SPEC.md §The upgrade contract — each surface section's bullets, read by its role's
// lead-token rule; an absent or empty section is accumulation. Returns the findings and the sections read.
fn surface_findings(surface: &str, text: &str, roster: &[release_sections::Section]) -> (Vec<String>, usize) {
    let mut errors = Vec::new();
    let mut read = 0usize;
    for (s, rule) in surface_roles(roster) {
        match declaration::section_tokens(text, &s.names(), rule) {
            SectionVerdict::Absent => {}
            SectionVerdict::Unparsed(b) => {
                read += 1;
                for line in b.iter().filter(|l| l.trim_start().starts_with(['-', '*'])) {
                    errors.push(format!(
                        "{}: '{}' bullet's lead token is unreadable: {} (takes {})",
                        surface,
                        s.heading,
                        line.chars().take(72).collect::<String>(),
                        rule_words(rule)
                    ));
                }
            }
            SectionVerdict::ExplicitNone | SectionVerdict::Tokens(_) => read += 1,
        }
    }
    (errors, read)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_note_is_a_file_whose_release_key_carries_a_v_prefixed_value() {
        assert!(is_note("---\nrelease: v1.2.3\n---\n"));
        assert!(!is_note("---\nrelease:v1.2.3\n---\n"));
        assert!(!is_note("---\nrelease: 1.2.3\n---\n"));
        assert!(!is_note("# an announcement post with no front matter\n"));
        assert!(is_note("---\nrelease: v1.2.3\n...\n"));
        assert!(!is_note("---\ntitle: x\n...\nrelease: v1.2.3\n---\n"));
        assert!(!is_note("---\ntitle: x\n---\n\nrelease: v1.2.3\n"));
    }

    // spec: installer/SPEC.md §The upgrade contract — each surface section, under its heading or an
    // alias, is read by its role's rule; Platforms is not read and an absent section is accumulation
    #[test]
    fn a_surface_section_is_read_by_its_roles_rule_under_an_alias_heading() {
        let roster = release_sections::parse(
            &["gates: G", "knobs: K", "authoring: A", "platforms: P", "behavior: B"].map(String::from),
            &["behavior: Old B".to_string()],
        )
        .expect("roster");
        let text = "## G\n\n- `check-ok` — fine.\n\n## K\n\n- unticked — bad.\n\n## Old B\n\n- **lead** — fine.\n- no lead — bad.\n\n## P\n\n- bare — never read.\n";
        let (found, read) = surface_findings("s.md", text, &roster);
        assert_eq!(read, 3, "{:?}", found);
        assert_eq!(found.len(), 2, "{:?}", found);
        assert!(found[0].contains("'K'") && found[0].contains("a backticked token"), "{:?}", found);
        assert!(found[1].contains("'B'") && found[1].contains("no lead") && found[1].contains("a bolded token"), "{:?}", found);
    }
}
