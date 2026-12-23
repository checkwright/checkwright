// spec: delegation-kit/SPEC.md §check-agent-tier-explicit — every agent definition under the
// scanned directory declares a `model:` field in its frontmatter (assertion A: an explicit
// `inherit` passes, only omission reds), and where the tier binding is set its `model:` is the
// bound model of the class its `tier:` declares, beside that class's effort where it binds one
// (assertion B), and where the context binding or a variant is set each definition holds its
// type's context keys and each variant file its generation (assertion C)
use crate::emit::agent_tiers::{self, Bindings, Def, CACHE_TTL, VARIANT_OF, WINDOW};
use crate::exit;
use std::path::Path;

// spec: delegation-kit/SPEC.md §check-agent-tier-explicit — the frontmatter is the first
// `---`-delimited block; a file that does not open one is unscannable and reds by
// construction, and the field is read only inside that first block, never past its close
pub(crate) fn has_explicit_model(text: &str) -> bool {
    agent_tiers::frontmatter(text).is_some_and(|mut lines| lines.any(is_model_line))
}

fn is_model_line(line: &str) -> bool {
    let Some(rest) = line.strip_prefix("model:") else {
        return false;
    };
    let trimmed = rest.trim_start_matches([' ', '\t', '\x0b', '\x0c', '\r']);
    !trimmed.is_empty()
}

pub fn run(args: &[String]) -> i32 {
    // spec: delegation-kit/SPEC.md §check-agent-tier-explicit — a directory the consumer named, by the
    // operand or by setting the knob, claims that definitions live there
    let (mut dir, named) = match args.first() {
        Some(a) => (a.clone(), true),
        None => match crate::knobs::resolve("DELEGATION_KIT_AGENT_DIR") {
            Ok((v, origin)) => (v.wire(), origin.is_set()),
            Err(e) => {
                eprintln!("check-agent-tier-explicit: {}", e);
                return exit::REFUSED;
            }
        },
    };
    if dir.ends_with('/') {
        dir = dir.trim_end_matches('/').to_string();
    }

    let bindings = match Bindings::read() {
        Ok(b) => b,
        Err(e) => {
            eprintln!("check-agent-tier-explicit: {}", e);
            return exit::REFUSED;
        }
    };

    let root = Path::new(&dir);
    if !root.is_dir() {
        return inert(&dir, &bindings, named, "no agent-definition directory");
    }

    let defs = match agent_tiers::definitions(&dir) {
        Ok(d) => d,
        Err(e) => {
            eprintln!("check-agent-tier-explicit: {}", e);
            return e.status();
        }
    };

    if defs.is_empty() {
        return inert(&dir, &bindings, named, "nothing to check");
    }
    let binding = &bindings.tier;

    let bare: Vec<&str> = defs.iter().filter(|d| !has_explicit_model(&d.text)).map(|d| d.path.as_str()).collect();
    let mut unbound: Vec<Finding> = Vec::new();
    for d in defs.iter().filter(|_| !binding.is_empty()) {
        let Some(f) = generated(&d.text, binding) else { continue };
        let bound = agent_tiers::field(&d.text, "tier").is_some_and(|class| crate::tier::bound(binding, &class).is_some());
        unbound.push(Finding::of(format!("{}: {}", d.path, f), bound.then_some(d.path.as_str())));
    }
    let mut context = context_findings(&dir, &defs, &bindings);
    if let Err(e) = place(unbound.iter_mut().chain(context.iter_mut())) {
        eprintln!("check-agent-tier-explicit: {}", e);
        return e.status();
    }

    if !bare.is_empty() || !unbound.is_empty() || !context.is_empty() {
        if !bare.is_empty() {
            println!("check-agent-tier-explicit: agent definition(s) whose frontmatter omits the model: field:");
            for f in &bare {
                println!("  {}: no 'model:' field in frontmatter", f);
            }
            println!("  help: state the tier in the definition's frontmatter — an omitted model: is not a neutral");
            println!("        default but the literal 'inherit' (the dispatcher's tier), so declare it even when");
            println!("        the answer is to inherit; 'model: inherit' passes.");
        }
        if !unbound.is_empty() {
            let Some(door) = super::door_or_report("check-agent-tier-explicit", "--emit agent-tiers --write") else {
                return exit::REFUSED;
            };
            println!("check-agent-tier-explicit: agent definition(s) whose model: or effort: is not what their tier class binds:");
            print_findings(&unbound);
            if unbound.iter().any(|f| f.out.is_none()) {
                println!("  help: {} — it regenerates each model:, and each effort: a class binds,", door);
                println!("        from the definition's tier: and DELEGATION_KIT_TIER_MODEL; a definition that should ride");
                println!("        its dispatcher's tier states 'model: inherit' and no tier:.");
            }
        }
        if !context.is_empty() && report_context(&context).is_none() {
            return exit::REFUSED;
        }
        return 1;
    }

    let state = if binding.is_empty() {
        "binding off".to_string()
    } else {
        let tiered = defs.iter().filter(|d| agent_tiers::field(&d.text, "tier").is_some()).count();
        format!("{} holding their tier class's bound model", tiered)
    };
    let context_state = if bindings.context.is_empty() {
        "context binding off".to_string()
    } else {
        format!("{} holding their type's context pair", defs.len())
    };
    println!(
        "AGENT-TIER-EXPLICIT: clean ({} agent definition(s) under {}, each declaring an explicit model:; {}; {})",
        defs.len(),
        dir,
        state,
        context_state
    );
    0
}

// spec: delegation-kit/SPEC.md §check-agent-tier-explicit — counted inertness holds the definitions
// alone: assertion C's binding-side clauses still run over no definitions
fn inert(dir: &str, bindings: &Bindings, named: bool, why: &str) -> i32 {
    let mut context = context_findings(dir, &[], bindings);
    if let Err(e) = place(context.iter_mut()) {
        eprintln!("check-agent-tier-explicit: {}", e);
        return e.status();
    }
    if named {
        println!("check-agent-tier-explicit: an agent directory the consumer named holds no definition:");
        println!("  {}: 0 agent definitions, and the consumer named this directory", dir);
        println!("  help: point DELEGATION_KIT_AGENT_DIR at the definitions, or leave it unset where there are none.");
    }
    if context.is_empty() && named {
        return 1;
    }
    if context.is_empty() {
        println!(
            "AGENT-TIER-EXPLICIT: clean (not applicable: 0 agent definition(s) under {}; {})",
            dir, why
        );
        return 0;
    }
    match report_context(&context) {
        Some(()) => 1,
        None => exit::REFUSED,
    }
}

// spec: delegation-kit/SPEC.md §check-agent-tier-explicit — one red line, the file `--write` would
// write to clear it, and where that file leads when no write follows it
struct Finding {
    line: String,
    writes: Option<String>,
    out: Option<String>,
}

impl Finding {
    fn of(line: String, writes: Option<&str>) -> Finding {
        Finding { line, writes: writes.map(str::to_string), out: None }
    }
}

fn place<'a>(findings: impl Iterator<Item = &'a mut Finding>) -> Result<(), exit::Fault> {
    let mut top: Option<String> = None;
    for f in findings {
        let Some(path) = f.writes.as_deref() else { continue };
        let root = match top.take() {
            Some(t) => t,
            None => agent_tiers::tree()?,
        };
        f.out = agent_tiers::leads_out(&root, path);
        top = Some(root);
    }
    Ok(())
}

fn print_findings(findings: &[Finding]) {
    for f in findings {
        match &f.out {
            Some(there) => println!("  {}; it resolves to {}", f.line, there),
            None => println!("  {}", f.line),
        }
    }
    if findings.iter().any(|f| f.out.is_some()) {
        println!("  help: {}", agent_tiers::BY_HAND);
    }
}

fn report_context(context: &[Finding]) -> Option<()> {
    let door = super::door_or_report("check-agent-tier-explicit", "--emit agent-tiers --write")?;
    println!("check-agent-tier-explicit: agent definition(s) or variant file(s) not what the context binding and the variants generate:");
    print_findings(context);
    if context.iter().any(|f| f.out.is_none()) {
        println!("  help: {} — it writes each cacheTtl: and autoCompactWindow: from", door);
        println!("        DELEGATION_KIT_AGENT_CONTEXT and each variant's file from DELEGATION_KIT_AGENT_VARIANT;");
        println!("        name every type in the binding, drop a key naming no definition, and delete a");
        println!("        variant-of: file no variant key names.");
    }
    Some(())
}

// spec: delegation-kit/SPEC.md §check-agent-tier-explicit — assertion C's findings: the pair clauses
// under a set context binding, the variant clauses wherever a variant or a `variant-of:` file is
fn context_findings(dir: &str, defs: &[Def], b: &Bindings) -> Vec<Finding> {
    let mut out = Vec::new();
    if !b.context.is_empty() {
        for d in defs.iter().filter(|d| !d.is_variant_file()) {
            match b.pair(&d.ty) {
                None => out.push(Finding::of(format!("{}: {}", d.path, Bindings::unnamed(&d.ty)), None)),
                Some((ttl, window)) if agent_tiers::contextualize(&d.text, ttl, window) != d.text => {
                    let line = format!(
                        "{}: stale context: {}: {}, {}: {} (type '{}' is bound to {},{})",
                        d.path,
                        CACHE_TTL,
                        agent_tiers::experimental(&d.text, CACHE_TTL).as_deref().unwrap_or("-"),
                        WINDOW,
                        agent_tiers::field(&d.text, WINDOW).as_deref().unwrap_or("-"),
                        d.ty,
                        ttl,
                        window
                    );
                    out.push(Finding::of(line, Some(&d.path)));
                }
                Some(_) => {}
            }
        }
        for (k, _) in &b.context {
            if !defs.iter().any(|d| d.ty == *k) && !b.variants.iter().any(|(v, _)| v == k) {
                let line = format!("DELEGATION_KIT_AGENT_CONTEXT[{}]: names no definition, so it binds nothing", k);
                out.push(Finding::of(line, None));
            }
        }
    }
    let (planned, faults) = agent_tiers::variants(dir, defs, b);
    out.extend(faults.into_iter().map(|f| Finding::of(f, None)));
    for p in planned.iter().filter(|p| !p.current()) {
        let state = if p.before.is_none() { "missing" } else { "differs from its generation" };
        out.push(Finding::of(format!("{}: variant file {}", p.path, state), Some(&p.path)));
    }
    let taken: Vec<String> = b.variants.iter().map(|(v, _)| agent_tiers::variant_path(dir, v)).collect();
    for d in defs.iter().filter(|d| d.is_variant_file() && !taken.contains(&d.path)) {
        let line = format!("{}: carries {}: but no DELEGATION_KIT_AGENT_VARIANT key names it", d.path, VARIANT_OF);
        out.push(Finding::of(line, None));
    }
    out
}

// spec: delegation-kit/SPEC.md §check-agent-tier-explicit — assertion B over one definition: an
// untiered one states `inherit`, and a tiered one names a bound class and holds, byte for byte,
// what `--emit agent-tiers --write` would write
fn generated(text: &str, binding: &[String]) -> Option<String> {
    let model = agent_tiers::field(text, "model");
    let Some(class) = agent_tiers::field(text, "tier") else {
        return match model.as_deref() {
            Some(m) if m != "inherit" => Some(format!("model: {} with no tier: field", m)),
            _ => None,
        };
    };
    let Some(expected) = crate::tier::bound(binding, &class) else {
        return Some(format!("tier '{}' names no bound class", class));
    };
    if agent_tiers::rewrite(text, expected, None) != text {
        return Some(format!(
            "stale model: {} (tier '{}' is bound to {})",
            model.as_deref().unwrap_or("-"),
            class,
            expected
        ));
    }
    let effort = crate::tier::effort(binding, &class)?;
    if agent_tiers::rewrite(text, expected, Some(effort)) != text {
        return Some(format!(
            "stale effort: {} (tier '{}' is bound to {},{})",
            agent_tiers::field(text, "effort").as_deref().unwrap_or("-"),
            class,
            expected,
            effort
        ));
    }
    None
}

// spec: delegation-kit/SPEC.md §The delegation model — D5's lookup: the type a definition declares
// is its first frontmatter block's `name:`, else the file's stem, as the harness names a type
pub(crate) fn defined_type(text: &str, stem: &str) -> String {
    agent_tiers::frontmatter(text)
        .and_then(|mut lines| {
            lines.find_map(|l| l.strip_prefix("name:").map(|r| r.trim().trim_matches(['"', '\''])).filter(|n| !n.is_empty()))
        })
        .unwrap_or(stem)
        .to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn model_must_be_inside_the_first_frontmatter_block() {
        assert!(has_explicit_model("---\nmodel: inherit\n---\nbody\n"));
        assert!(has_explicit_model("---\nmodel: sonnet\n---\n"));
        assert!(!has_explicit_model("---\n---\nmodel: sonnet\n"));
        assert!(!has_explicit_model("no frontmatter\nmodel: sonnet\n"));
        assert!(!has_explicit_model("---\nno model here\n---\n"));
    }

    // spec: delegation-kit/SPEC.md §check-agent-tier-explicit — an unclosed block is no front matter,
    // so assertion A reds it for want of `model:` rather than reading body prose as fields
    #[test]
    fn an_unclosed_block_reds_assertion_a() {
        assert!(!has_explicit_model("---\nname: a\n\nmodel: sonnet\n"));
        assert!(has_explicit_model("--- \nmodel: sonnet\n... \n"));
    }

    // spec: delegation-kit/SPEC.md §check-agent-tier-explicit — assertion B's three findings and its
    // two passing shapes
    #[test]
    fn assertion_b_holds_the_generated_model_line() {
        let binding = vec!["judgment=big".to_string(), "mechanical=small".to_string()];
        assert_eq!(generated("---\ntier: judgment\nmodel: big\n---\n", &binding), None);
        assert_eq!(generated("---\nmodel: inherit\n---\n", &binding), None);
        let stale = generated("---\ntier: judgment\nmodel: small\n---\n", &binding).expect("stale");
        assert!(stale.starts_with("stale model: small"), "{}", stale);
        let unbound = generated("---\ntier: routing\nmodel: big\n---\n", &binding).expect("unbound");
        assert!(unbound.contains("names no bound class"), "{}", unbound);
        let untiered = generated("---\nmodel: big\n---\n", &binding).expect("untiered");
        assert!(untiered.contains("with no tier: field"), "{}", untiered);
        assert_eq!(generated("---\ntier: judgment\nmodel: big\neffort: any\n---\n", &binding), None, "an unbound effort is the definition's own");
        let paired = vec!["judgment=big,deep".to_string()];
        assert_eq!(generated("---\ntier: judgment\nmodel: big\neffort: deep\n---\n", &paired), None);
        let stale = generated("---\ntier: judgment\nmodel: big\neffort: low\n---\n", &paired).expect("a stale effort");
        assert_eq!(stale, "stale effort: low (tier 'judgment' is bound to big,deep)");
        let missing = generated("---\ntier: judgment\nmodel: big\n---\n", &paired).expect("a missing effort");
        assert!(missing.starts_with("stale effort: - "), "{}", missing);
    }

    #[test]
    fn a_model_line_needs_a_non_whitespace_value() {
        assert!(is_model_line("model: x"));
        assert!(is_model_line("model:x"));
        assert!(!is_model_line("model:"));
        assert!(!is_model_line("model:   "));
        assert!(!is_model_line("Model: x"));
    }
}
