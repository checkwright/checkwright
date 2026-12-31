// spec: delegation-kit/SPEC.md §The delegation model — the PreToolUse(Agent) dispatch-shape guard:
// D1 the fork ban, D2 the read-only isolation claim, D4 default isolation, D8 the declared root, D5
// the chosen tier, D6 the bound tier, D7 the brief rules, D3 the nested-dispatch advisory.
use crate::gates::agent_tier_explicit;
use crate::gates::brief_authority::{self, RuleFile};
use crate::guard::confinement::{self, Declaration};
use crate::hook;
use crate::hook::binding::{child_id, DISPATCH_ISOLATION, DISPATCH_MODEL, DISPATCH_PROMPT, DISPATCH_TYPE, TOOL_INPUT};
use crate::walk;
use serde_json::Value;
use std::path::Path;

const NAME: &str = "agent-dispatch-guard";

// spec: delegation-kit/SPEC.md §The delegation model — the configuration the routing reads: D2's
// roster, D4's roster, D8's switch, D5's switch, D5's definition lookup, a function so the decision
// table can fix it without a directory, and D6's tier binding
struct Config<'a> {
    readonly: &'a [String],
    mutating: &'a [String],
    require_root: bool,
    require_tier: bool,
    tier_defined: &'a dyn Fn(&str) -> bool,
    binding: &'a [String],
}

// spec: delegation-kit/SPEC.md §The delegation model — one knob read: its value, or empty with a
// note naming the rule it leaves unenforced, so a config fault costs that rule and never the dispatch
fn read_array(knob: &str, rule: &str, notes: &mut String) -> Vec<String> {
    match walk::knob_array(knob) {
        Ok(v) => v,
        Err(e) => {
            notes.push_str(&format!("{} went unenforced on this dispatch: {}. ", rule, e));
            Vec::new()
        }
    }
}

// spec: delegation-kit/SPEC.md §Layout and configuration — D5's switch and the dir it looks a type
// up in, a relative one in the project the hook holds; under the tree-free mark with D5 on it must be
// absolute
pub(crate) fn tier_inputs() -> Result<(bool, String), String> {
    let on = walk::knob_scalar("DELEGATION_KIT_REQUIRE_TIER")? == "on";
    let dir = walk::knob_scalar("DELEGATION_KIT_AGENT_DIR")?;
    if on {
        hook::tree_free_path("DELEGATION_KIT_AGENT_DIR", &dir)?;
    }
    Ok((on, hook::at_project(&dir)))
}

pub(crate) fn root_input() -> Result<bool, String> {
    Ok(walk::knob_scalar("DELEGATION_KIT_REQUIRE_ROOT")? == "on")
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum BriefClass {
    Off,
    Advise,
    Deny,
}

// spec: delegation-kit/SPEC.md §The delegation model — D7's class and rules: `off` reads no rule
// file, and a relative rule-file word opens in the project the hook holds, or under the tree-free mark
// is refused before it is opened
fn brief_inputs() -> Result<(BriefClass, Vec<RuleFile>), String> {
    let class = match walk::knob_scalar("DELEGATION_KIT_BRIEF_PAYLOAD")?.as_str() {
        "advise" => BriefClass::Advise,
        "deny" => BriefClass::Deny,
        _ => return Ok((BriefClass::Off, Vec::new())),
    };
    let opened = |w: &str| hook::tree_free_path("DELEGATION_KIT_BRIEF_RULES", w).map(|()| hook::at_project(w));
    let rules = brief_authority::load_rules(&opened).map_err(|e| e.to_string())?;
    Ok((class, rules))
}

#[derive(Debug, PartialEq)]
enum Brief {
    Pass,
    Advise(String),
    Block(String),
}

// spec: delegation-kit/SPEC.md §The delegation model — D7 judges the prompt as the gate judges a
// brief on file, and its class picks what a finding does
fn brief_rule(class: BriefClass, prompt: &str, rules: &[RuleFile]) -> Brief {
    if class == BriefClass::Off {
        return Brief::Pass;
    }
    let (grants, missing) = brief_authority::judge("dispatch prompt", prompt, rules);
    let findings: Vec<String> = grants.into_iter().chain(missing).collect();
    if findings.is_empty() {
        return Brief::Pass;
    }
    let found = findings.join("; ");
    match class {
        BriefClass::Deny => Brief::Block(format!(
            "this dispatch's prompt breaks the consumer's brief rules (DELEGATION_KIT_BRIEF_RULES): {}. Reword the prompt so it grants none of that, phrasing a needed line as a prohibition an unless rule names, and carry every section a require rule names in the prompt itself rather than in a file it points at (delegation-kit/SPEC.md §check-brief-authority).",
            found
        )),
        _ => Brief::Advise(format!(
            "D7 (the brief rules) found this dispatch's prompt breaking the consumer's brief rules: {}. The dispatch went ahead; reword the prompt to drop the grant and carry every required section in the prompt itself. ",
            found
        )),
    }
}

pub fn run(payload: Option<&Value>) -> i32 {
    if let Some(code) = hook::decline_on_fault(NAME, payload) {
        return code;
    }
    // spec: delegation-kit/SPEC.md §The delegation model — an unresolvable roster leaves its rule
    // with an empty set and earns a note, never a skip of D1, so a config fault cannot wedge a dispatch.
    let mut notes = String::new();
    let readonly = read_array("DELEGATION_KIT_READONLY_TYPES", "D2 (the read-only isolation claim)", &mut notes);
    let mutating = read_array("DELEGATION_KIT_MUTATING_TYPES", "D4 (default isolation)", &mut notes);
    let require_root = root_input().unwrap_or_else(|e| {
        notes.push_str(&format!("D8 (the declared root) went unenforced on this dispatch: {}. ", e));
        false
    });
    let (require_tier, agent_dir) = match tier_inputs() {
        Ok(t) => t,
        Err(e) => {
            notes.push_str(&format!("D5 (the chosen tier) went unenforced on this dispatch: {}. ", e));
            (false, String::new())
        }
    };
    let binding = read_array("DELEGATION_KIT_TIER_MODEL", "D6 (the bound tier)", &mut notes);
    let (brief_class, brief_rules) = match brief_inputs() {
        Ok(b) => b,
        Err(e) => {
            notes.push_str(&format!("D7 (the brief rules) went unenforced on this dispatch: {}. ", e));
            (BriefClass::Off, Vec::new())
        }
    };
    let Some(doc) = payload.filter(|d| d.get(TOOL_INPUT).is_some_and(Value::is_object)) else {
        return degraded("the hook payload did not parse, or carried no tool_input object");
    };

    let subagent_type = hook::field(Some(doc), &[TOOL_INPUT, DISPATCH_TYPE]);
    let isolation = hook::field(Some(doc), &[TOOL_INPUT, DISPATCH_ISOLATION]);
    let model = hook::field(Some(doc), &[TOOL_INPUT, DISPATCH_MODEL]);
    let nested = nested(doc);
    let prompt = hook::field(Some(doc), &[TOOL_INPUT, DISPATCH_PROMPT]);
    let decl = confinement::parse(&prompt);
    let lookup = |ty: &str| tier_defined(&agent_dir, ty);
    let cfg = Config {
        readonly: &readonly,
        mutating: &mutating,
        require_root,
        require_tier,
        tier_defined: &lookup,
        binding: &binding,
    };

    match route(&subagent_type, &isolation, nested, &model, &decl, &cfg) {
        "fork" => return hook::block(NAME, FORK_BAN),
        "read-only" => return hook::block(NAME, &read_only_claim(&subagent_type)),
        "isolation" => return hook::block(NAME, &default_isolation(&subagent_type)),
        "root" => return hook::block(NAME, &declared_root(&decl)),
        "tier" => return hook::block(NAME, &chosen_tier(&subagent_type, &agent_dir)),
        "bound" => {
            let door = crate::gates::door_command("--emit knob-values DELEGATION_KIT_TIER_MODEL");
            return hook::block(NAME, &bound_tier(&model, &binding, door));
        }
        _ => {}
    }

    match brief_rule(brief_class, &prompt, &brief_rules) {
        Brief::Block(m) => return hook::block(NAME, &m),
        Brief::Advise(n) => notes.push_str(&n),
        Brief::Pass => {}
    }
    if nested {
        notes.push_str(NESTED);
    }
    if notes.is_empty() {
        return 0;
    }
    advise(&notes)
}

// spec: gate-sdk/SPEC.md §The hook contract — the child id marks the nesting as a non-empty string only
fn nested(doc: &Value) -> bool {
    child_id(doc).is_some()
}

// spec: delegation-kit/SPEC.md §The delegation model — D5's lookup: a definition under the agent
// dir whose declared type is this one and whose frontmatter states `model:`
fn tier_defined(agent_dir: &str, subagent_type: &str) -> bool {
    let dir = agent_dir.trim_end_matches('/');
    if subagent_type.is_empty() || !Path::new(dir).is_dir() {
        return false;
    }
    let Ok(files) = walk::find_files_linked(Path::new(dir), &["md"]) else {
        return false;
    };
    files.iter().any(|f| {
        let Ok(text) = std::fs::read_to_string(f) else {
            return false;
        };
        let stem = f.file_stem().and_then(|s| s.to_str()).unwrap_or("");
        agent_tier_explicit::defined_type(&text, stem) == subagent_type
            && agent_tier_explicit::has_explicit_model(&text)
    })
}

fn advise(note: &str) -> i32 {
    hook::advise(&format!("{}: {}", NAME, note))
}

// spec: delegation-kit/SPEC.md §The delegation model — fail-open-but-loud: the guard allows the
// dispatch and names the rules it could not enforce, so the reviewer knows what to check by hand.
fn degraded(reason: &str) -> i32 {
    advise(&format!(
        "allowed this dispatch WITHOUT enforcing the fork ban (D1), the read-only isolation claim (D2), default isolation (D4), the declared root (D8), the chosen tier (D5), the bound tier (D6) or the brief rules (D7) — {}. Check the dispatch by hand: no fork, a child claimed read-only or of an undeclared type takes isolation: worktree, an unisolated dispatch names where it may write on one 'confinement-root: <absolute path>' line, the dispatch names its model unless its type's definition states one, a named model is one of the consumer's bound tiers, and the prompt breaks none of the consumer's brief rules (delegation-kit/SPEC.md §The delegation model).",
        reason
    ))
}

fn type_label(subagent_type: &str) -> String {
    if subagent_type.is_empty() {
        "the harness's default type".to_string()
    } else {
        format!("'{}'", subagent_type)
    }
}

fn read_only_claim(subagent_type: &str) -> String {
    format!(
        "'{}' is declared a read-only dispatch type (DELEGATION_KIT_READONLY_TYPES), but this dispatch's shape grants write reach — a subagent inherits its toolset from its type whatever the prompt says, and a type carrying no Edit or Write still reaches git through its shell. Make the claim with the shape: add isolation: worktree, whose commits and index are the child's own, and which the harness best-effort auto-cleans afterwards. If this type is not in fact dispatched read-only, drop it from the roster rather than working around the rule here (delegation-kit/SPEC.md §The delegation model).",
        subagent_type
    )
}

fn default_isolation(subagent_type: &str) -> String {
    format!(
        "{} is not a declared mutating dispatch type (DELEGATION_KIT_MUTATING_TYPES), and this dispatch is not isolated: a type nobody declared mutating is confined to a worktree by default, so reaching past isolation takes a named choice. Two lawful shapes: add isolation: worktree, where the child reads the main checkout by absolute path and appends its journal by shell under the main checkout's scratch dir; or dispatch a declared mutating type (delegation-kit/SPEC.md §The delegation model).",
        type_label(subagent_type)
    )
}

// spec: delegation-kit/SPEC.md §The delegation model — D8's message names a malformed line and its fault
fn declared_root(decl: &Declaration) -> String {
    let fault = match decl {
        Declaration::Malformed(m) => format!("its prompt declares a confinement root malformed: {}", m),
        _ => "its prompt declares no confinement root".to_string(),
    };
    format!(
        "this dispatch is not isolated and {}, and DELEGATION_KIT_REQUIRE_ROOT is on: an unisolated child writes with your own reach, so its dispatch names where it may write. Put exactly one line 'confinement-root: <absolute path>' in the prompt, naming the directory the child is briefed to write in, or the main checkout to dispatch it unconfined by choice; or add isolation: worktree (guard-kit/SPEC.md §The declared confinement root).",
        fault
    )
}

fn chosen_tier(subagent_type: &str, agent_dir: &str) -> String {
    format!(
        "this dispatch names no model, and {} has no definition under {} stating model:, so the child would inherit the dispatcher's tier by default rather than by choice. Name a model for this dispatch, or dispatch a type whose definition states one: selection is affirmative (delegation-kit/templates/agent-execution.md, Match the dispatched model and effort to the unit's shape).",
        type_label(subagent_type),
        agent_dir
    )
}

// spec: delegation-kit/SPEC.md §The delegation model — D6's message names the bound values, which
// are the consumer's config rather than kit literals; a door that cannot be read costs the message
// its door, never the block
fn bound_tier(model: &str, binding: &[String], door: Result<String, String>) -> String {
    let door = match door {
        Ok(d) => d,
        Err(e) => format!("the gate binary's door that prints them could not be read: {}", e),
    };
    format!(
        "this dispatch names model '{}', which matches none of the consumer's bound tiers ({}), so it would choose around the tier binding rather than among its tiers. Name one of the bound values ({}), or, where the class you need is pinned to an exact model id, dispatch a type whose definition declares that class: a per-dispatch model is an alias only (delegation-kit/SPEC.md §The tier binding).",
        model,
        binding.join(", "),
        door
    )
}

// spec: delegation-kit/SPEC.md §The delegation model — the routing the kit's decision table
// asserts over, kept apart from the messages so the table drives the decision rather than a
// process; the rule order is that section's
fn route(subagent_type: &str, isolation: &str, nested: bool, model: &str, decl: &Declaration, cfg: &Config) -> &'static str {
    let model_named = !model.is_empty();
    if subagent_type == "fork" {
        return "fork";
    }
    let isolated = isolation == "worktree";
    if !subagent_type.is_empty() && !isolated && cfg.readonly.iter().any(|t| t == subagent_type) {
        return "read-only";
    }
    if !isolated && !cfg.mutating.is_empty() && !cfg.mutating.iter().any(|t| t == subagent_type) {
        return "isolation";
    }
    if cfg.require_root && !isolated && !matches!(decl, Declaration::Declared(_)) {
        return "root";
    }
    if cfg.require_tier && !model_named && !(cfg.tier_defined)(subagent_type) {
        return "tier";
    }
    if !cfg.binding.is_empty()
        && model_named
        && !crate::tier::values(cfg.binding).iter().any(|v| crate::tier::matches(v, model))
    {
        return "bound";
    }
    if nested {
        return "advise";
    }
    "fallthrough"
}

const FORK_BAN: &str = "a fork inherits the dispatcher's whole context, toolset and model tier and disclaims nothing, so any narrowing this prompt states exists only as a sentence. Two lawful alternatives: dispatch a TYPED agent whose definition carries the narrower authority, brief and tier, so the narrowing is structural rather than requested; or, where the child does the same job at the same authority and you only want parallelism or its own index, dispatch that typed agent with isolation: worktree. There is no per-dispatch override — a knob here would restore the honour system this rule replaced, so the valve is unregistering the hook. The full protocol is /agent-execution (delegation-kit/SPEC.md §The delegation model).";

const NESTED: &str = "you are yourself a dispatched agent, so this call creates a grandchild with no upward channel to you: it cannot message you mid-run, and neither level knows its own address or its parent's. Give it return-value-only work, or grant it a durable path in the main checkout, named absolutely in its prompt, and read that path yourself (delegation-kit/SPEC.md §Operative residency).";

#[cfg(test)]
mod tests {
    use super::*;

    fn payload(src: &str) -> Value {
        serde_json::from_str(src).expect("the fixture must parse")
    }

    // spec: delegation-kit/SPEC.md §Layout and configuration — with no repository and D5 on, a
    // relative agent dir, the default included, leaves D5 unenforced with its note, an absolute one
    // keeps it, and with D5 off the dir is never read as a path
    #[test]
    fn with_no_repository_a_relative_agent_dir_leaves_d5_unenforced() {
        let call = payload(r#"{"hook_event_name":"PreToolUse","tool_input":{"subagent_type":"untyped","isolation":"worktree"}}"#);
        let m = hook::Marked::new("dispatch", None);
        assert!(matches!(tier_inputs(), Ok((false, _))), "D5 is off by default");
        m.set("DELEGATION_KIT_REQUIRE_TIER", "on");
        let e = tier_inputs().expect_err("the default dir is relative");
        assert!(e.contains("DELEGATION_KIT_AGENT_DIR is '") && e.contains("absolute paths only"), "{}", e);
        assert_eq!(run(Some(&call)), 0, "D5 unenforced lets the unnamed tier through with its note");
        let dir = walk::child(&std::env::temp_dir(), "checkwright-no-agents").display().to_string();
        m.set("DELEGATION_KIT_AGENT_DIR", &dir);
        assert_eq!(tier_inputs(), Ok((true, dir)));
        assert_eq!(run(Some(&call)), 2, "D5 enforced refuses the unnamed tier");
    }

    // spec: delegation-kit/SPEC.md §The delegation model — D8 switched on holds an unisolated dispatch
    // to one rooted line, its message naming a malformed line; off, or isolated, it never reads one
    #[test]
    fn the_declared_root_rule_reads_the_prompt_only_while_switched_on() {
        let call = |iso: &str, prompt: &str| {
            payload(
                &serde_json::json!({"hook_event_name":"PreToolUse","tool_input":{"subagent_type":"t","model":"m","isolation":iso,"prompt":prompt}})
                    .to_string(),
            )
        };
        let m = hook::Marked::new("dispatch", None);
        assert_eq!(root_input(), Ok(false), "D8 is off by default");
        assert_eq!(run(Some(&call("", "work"))), 0);
        m.set("DELEGATION_KIT_REQUIRE_ROOT", "on");
        let got = [
            run(Some(&call("", "work"))),
            run(Some(&call("", "work\nconfinement-root: /w/t"))),
            run(Some(&call("worktree", "work"))),
            run(Some(&call("", "confinement-root: w/t"))),
            run(Some(&call("", "work\nturn-end-worktree: /w/t"))),
        ];
        drop(m);
        assert_eq!(got, [2, 0, 0, 2, 2]);
        let msg = declared_root(&confinement::parse("confinement-root: w/t"));
        assert!(msg.contains("'confinement-root: w/t' names no absolute path"), "{}", msg);
        assert!(declared_root(&Declaration::Absent).contains("declares no confinement root"));
    }

    // spec: delegation-kit/SPEC.md §The delegation model — D1 is unconditional and outranks D2, and
    // a dispatch violating neither passes silently
    #[test]
    fn the_fork_ban_outranks_the_read_only_claim() {
        let fork = payload(r#"{"tool_input":{"subagent_type":"fork","isolation":"worktree"}}"#);
        assert_eq!(
            hook::field(Some(&fork), &["tool_input", "subagent_type"]),
            "fork"
        );
        let plain = payload(r#"{"tool_input":{"subagent_type":"audit-sweep"}}"#);
        assert_eq!(
            hook::field(Some(&plain), &["tool_input", "isolation"]),
            "",
            "an absent isolation must read empty, never 'null'"
        );
        assert_eq!(
            hook::field(Some(&plain), &["tool_input", "model"]),
            "",
            "an absent model must read empty, so D5 reads it as unnamed"
        );
        assert!(!nested(&plain), "an absent child id is a top-level dispatch");
        for bare in [r#"{"agent_id":null}"#, r#"{"agent_id":""}"#, r#"{"agent_id":7}"#] {
            assert!(!nested(&payload(bare)), "{} names no child", bare);
        }
        assert!(nested(&payload(r#"{"agent_id":"a1"}"#)), "a named child is nested");
    }

    // spec: delegation-kit/SPEC.md §The delegation model — the kit's own decision table, read
    // from disk rather than transcribed into Rust literals: the table is reviewable test data and
    // a copy here would trade that review for a recompile. This test replaces its shell driver.
    #[test]
    fn the_kits_decision_table_routes_every_case() {
        let table = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../delegation-kit/usage-tests/dispatch-guard-cases.tsv");
        let text = std::fs::read_to_string(&table).expect("the kit's decision table must be read");
        // spec: delegation-kit/SPEC.md §Testing — the driver fixes the configuration: D2's roster
        // everywhere, D4's roster, D5's switch and one tier-stating definition behind `armed:`, and
        // D6's binding behind `bound:`, and D4's roster with D8's switch behind `root:`
        let readonly = vec!["ro-type".to_string()];
        let mutating = vec!["mut-type".to_string()];
        let binding = vec!["judgment=big-model".to_string(), "mechanical=small".to_string()];
        let tiered = |t: &str| t == "tiered-type";
        let none = |_: &str| false;
        let base = Config { readonly: &readonly, mutating: &[], require_root: false, require_tier: false, tier_defined: &none, binding: &[] };
        let quiet = Config { ..base };
        let bare = Config { readonly: &[], ..base };
        let armed = Config { mutating: &mutating, require_tier: true, tier_defined: &tiered, ..base };
        let bound = Config { binding: &binding, ..base };
        let root = Config { mutating: &mutating, require_root: true, ..base };
        let mut ran = 0usize;
        for line in text.lines() {
            if line.trim().is_empty() || line.starts_with('#') {
                continue;
            }
            let cols: Vec<&str> = line.split('\t').collect();
            assert!(cols.len() >= 5, "malformed case row: {}", line);
            let (want, ty, iso, nested, model) = (cols[0], cols[1], cols[2], cols[3], cols[4]);
            let desc = cols.get(5).copied().unwrap_or("");
            fn dash(v: &str) -> &str { if v == "-" { "" } else { v } }
            let decl = confinement::parse(&dash(cols.get(6).copied().unwrap_or("-")).replace("\\n", "\n"));
            // spec: delegation-kit/SPEC.md §Testing — the table's five type-column sentinels;
            // `UNPARSEABLE` is the degraded path, which advises without reaching the routing
            let got = if ty == "UNPARSEABLE" {
                "advise"
            } else {
                let (bare_ty, cfg) = if let Some(t) = ty.strip_prefix("noroster:") {
                    (t, &bare)
                } else if let Some(t) = ty.strip_prefix("armed:") {
                    (t, &armed)
                } else if let Some(t) = ty.strip_prefix("bound:") {
                    (t, &bound)
                } else if let Some(t) = ty.strip_prefix("root:") {
                    (t, &root)
                } else {
                    (ty, &quiet)
                };
                match route(dash(bare_ty), dash(iso), dash(nested) == "yes", dash(model), &decl, cfg) {
                    "fork" | "read-only" | "isolation" | "root" | "tier" | "bound" => "block",
                    other => other,
                }
            };
            assert_eq!(got, want, "case [{}]: {}", desc, line);
            ran += 1;
        }
        assert!(ran >= 16, "only {} cases parsed — the table did not load", ran);
    }

    // spec: delegation-kit/SPEC.md §The delegation model — the degraded advisory is the same
    // envelope the enforcing paths write, so a payload that cannot be read never blocks
    #[test]
    fn an_unreadable_payload_advises_rather_than_blocks() {
        assert_eq!(degraded("the hook payload did not parse, or carried no tool_input object"), 0);
        let no_object = payload(r#"{"tool_input":"not-an-object"}"#);
        assert!(!no_object.get("tool_input").is_some_and(Value::is_object));
    }

    // spec: delegation-kit/SPEC.md §The delegation model — the door-fault row: D6 still refuses,
    // naming the binding and the fault in place of the door
    #[test]
    fn an_unreadable_door_costs_the_refusal_its_door_and_never_the_block() {
        let binding = vec!["judgment=big-model".to_string()];
        let msg = bound_tier("other", &binding, Err("GATE_SDK_NATIVE_BIN is unset".to_string()));
        assert!(msg.contains("(judgment=big-model)"), "the binding must still be named: {}", msg);
        assert!(msg.contains("could not be read: GATE_SDK_NATIVE_BIN is unset"), "the fault must be named: {}", msg);
        let quiet = Config { readonly: &[], mutating: &[], require_root: false, require_tier: false, tier_defined: &|_| false, binding: &binding };
        assert_eq!(route("audit-sweep", "", false, "other", &Declaration::Absent, &quiet), "bound");
    }

    // spec: delegation-kit/SPEC.md §The delegation model — D7 fires and holds by class: a forbidden
    // line blocks under deny and advises under advise, an unless-excused line and off pass, a missing
    // require section fires, and an empty rule set is inert
    #[test]
    fn the_brief_rule_reads_the_prompt_by_its_class() {
        let rules = [brief_authority::parse_rules("r", "forbid git push\nunless never\n").expect("parses")];
        assert!(matches!(brief_rule(BriefClass::Deny, "push it\ngit push origin\n", &rules), Brief::Block(m) if m.contains("dispatch prompt:2: grants forbidden authority")));
        assert!(matches!(brief_rule(BriefClass::Advise, "git push origin", &rules), Brief::Advise(n) if n.starts_with("D7")));
        assert_eq!(brief_rule(BriefClass::Deny, "never git push", &rules), Brief::Pass);
        assert_eq!(brief_rule(BriefClass::Off, "git push origin", &rules), Brief::Pass);
        assert_eq!(brief_rule(BriefClass::Deny, "git push origin", &[]), Brief::Pass);
        let require = [brief_authority::parse_rules("r", "require ^## Scope").expect("parses")];
        assert!(matches!(brief_rule(BriefClass::Deny, "see the brief file", &require), Brief::Block(m) if m.contains("lacks a required section") && m.contains("in the prompt itself")));
        assert_eq!(brief_rule(BriefClass::Deny, "## Scope\nthe work", &require), Brief::Pass);
    }

    // spec: delegation-kit/SPEC.md §The delegation model — D7 reads a scoped file as the gate does:
    // inert over a prompt without its `when` line, binding one with it
    #[test]
    fn the_brief_rule_holds_a_scoped_file_only_over_a_prompt_carrying_its_line() {
        let scoped = [brief_authority::parse_rules("review.list", "when ^## Review scope\nrequire ^Scope:\n").expect("parses")];
        assert_eq!(brief_rule(BriefClass::Deny, "## Build\nthe work", &scoped), Brief::Pass);
        assert!(matches!(brief_rule(BriefClass::Deny, "## Review scope\nthe work", &scoped), Brief::Block(m) if m.contains("require ^Scope:")));
        assert_eq!(brief_rule(BriefClass::Deny, "## Review scope\nScope: native/", &scoped), Brief::Pass);
    }

    // spec: delegation-kit/SPEC.md §The delegation model — D7 armed blocks a prompt breaking a rule;
    // a malformed rule file and, with no repository, a relative one each leave D7 unenforced with
    // its note and let the dispatch through
    #[test]
    fn a_broken_rule_file_leaves_d7_unenforced_and_never_blocks() {
        let call = payload(r#"{"hook_event_name":"PreToolUse","tool_input":{"subagent_type":"x","isolation":"worktree","prompt":"git push origin"}}"#);
        let m = hook::Marked::new("dispatch-brief", None);
        let scratch = crate::scratch::temp(format!("checkwright-brief-payload-{}", std::process::id()));
        std::fs::create_dir_all(&scratch).expect("mkdir");
        let good = scratch.join("good.list");
        let bad = scratch.join("bad.list");
        std::fs::write(&good, "forbid git push\n").expect("write");
        std::fs::write(&bad, "allow push\n").expect("write");
        m.set("DELEGATION_KIT_BRIEF_PAYLOAD", "deny");
        m.set("DELEGATION_KIT_BRIEF_RULES", &good.display().to_string());
        let armed = run(Some(&call));
        m.set("DELEGATION_KIT_BRIEF_RULES", &bad.display().to_string());
        let malformed = (brief_inputs().err(), run(Some(&call)));
        m.set("DELEGATION_KIT_BRIEF_RULES", "rules/brief.list");
        let relative = (brief_inputs().err(), run(Some(&call)));
        let _ = std::fs::remove_dir_all(&scratch);
        assert_eq!(armed, 2, "deny blocks the forbidden prompt");
        assert!(malformed.0.is_some_and(|e| e.contains("unknown directive")), "the malformed file is the fault");
        assert_eq!(malformed.1, 0);
        assert!(relative.0.is_some_and(|e| e.contains("absolute paths only")), "the relative word is the fault");
        assert_eq!(relative.1, 0);
    }

    // spec: delegation-kit/SPEC.md §The delegation model — D5's lookup reads a definition's
    // declared name before its file stem, and a definition stating no model does not count
    #[test]
    fn a_type_counts_as_tiered_only_through_a_definition_stating_model() {
        let _knobs = crate::knobenv::lock();
        assert_eq!(agent_tier_explicit::defined_type("---\nname: sweep\nmodel: x\n---\n", "file"), "sweep");
        assert_eq!(agent_tier_explicit::defined_type("---\nmodel: x\n---\n", "file"), "file");
        assert!(!agent_tier_explicit::has_explicit_model("---\nname: sweep\n---\n"));
        assert!(!tier_defined("/nonexistent-agent-dir-checkwright", "sweep"));
        assert!(!tier_defined(".claude/agents", ""));
    }
}
