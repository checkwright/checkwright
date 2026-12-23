// spec: context-kit/SPEC.md §The load report — the instruction load each session role carries
// before it does any work. Two levels: `measure` produces the roles and `emit` renders them, so
// `check-context-load` reads the same figures as data.
use crate::emit::agent_tiers;
use crate::emit::always_loaded::{cp_of, hook_body, surface_bytes};
use crate::emit::footprint::{cell, Tally};
use crate::exit::Fault;
use crate::hook::agent_context::Element;
use crate::hook::carry::{self, Rule};
use crate::hook::{agent_context, binding, session_context, Registration};
use crate::walk;
use serde_json::Value;
use std::path::{Path, PathBuf};

pub const SETTINGS_KNOB: &str = "CONTEXT_KIT_SETTINGS_FILE";

pub const KNOBS: &[&str] = &[
    "CONTEXT_KIT_SURFACES",
    "CONTEXT_KIT_HOOK_CMD",
    "CONTEXT_KIT_AGENT_DIR",
    "CONTEXT_KIT_SKILLS_DIR",
    "CONTEXT_KIT_LOAD_LIMITS",
    SETTINGS_KNOB,
    carry::FILE_KNOB,
    carry::ROLES_KNOB,
    agent_context::COMMANDS_KNOB,
    agent_context::BUDGET_KNOB,
];

// spec: context-kit/SPEC.md §The load report — the hook body's piece name, a figure no file holds
pub const HOOK: &str = "hook body";
// spec: context-kit/SPEC.md §The load report — the agent brief's piece name, a carrier as the hook
// body is
pub const AGENT_BRIEF: &str = "agent brief";

#[derive(Clone)]
pub struct Piece {
    pub name: String,
    pub size: Tally,
    pub folded: String,
}

impl Piece {
    // spec: context-kit/SPEC.md §The load report — a carrier is no authored piece, so the reach test
    // never reads its text
    pub fn carrier(&self) -> bool {
        self.name == HOOK || self.name == AGENT_BRIEF
    }
}

// spec: context-kit/SPEC.md §The load report — `unread` holds the preloaded skills no file answers
pub struct Role {
    pub name: String,
    pub pieces: Vec<Piece>,
    pub unread: Vec<String>,
    pub undefined: bool,
}

impl Role {
    pub fn total(&self) -> Tally {
        Tally {
            cp: self.pieces.iter().map(|p| p.size.cp).sum(),
            bytes: self.pieces.iter().map(|p| p.size.bytes).sum(),
        }
    }

    // spec: context-kit/SPEC.md §The load limits — the class key a role falls back to
    pub fn class(&self) -> &str {
        self.name.split_once(':').map_or(self.name.as_str(), |(c, _)| c)
    }
}

// spec: context-kit/SPEC.md §The load report — what a member's registration on one event reaches:
// everything where a group's matcher names no word, else the words the matchers name
#[derive(Default)]
pub struct Reach {
    pub all: bool,
    pub types: Vec<String>,
}

impl Reach {
    pub fn any(&self) -> bool {
        self.all || !self.types.is_empty()
    }

    pub fn reaches(&self, word: &str) -> bool {
        self.all || self.types.iter().any(|t| t == word)
    }
}

// spec: context-kit/SPEC.md §The load report — one carried rule's line: each role it reaches with
// the pieces that carry it, then each declared role it does not
pub struct RuleReach {
    pub name: String,
    pub reached: Vec<(String, Vec<String>)>,
    pub missing: Vec<String>,
}

pub struct Load {
    pub roles: Vec<Role>,
    pub unread: Vec<String>,
    pub reach: Reach,
    pub hook_set: bool,
    pub rules: Vec<Rule>,
    pub keyed: Vec<(String, String)>,
    pub carry_file: String,
    pub reaches: Vec<RuleReach>,
}

// spec: context-kit/SPEC.md §The load report — how the agent brief is counted: the live run's text
// for the report, the budget for the gate, none where the budget is off
pub enum AgentBrief {
    Live,
    AtBudget(Option<usize>),
}

// spec: context-kit/SPEC.md §The load report — a piece holds its text whitespace-folded, the form the
// reach test compares
fn fold(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn piece(name: &str, b: &[u8]) -> Piece {
    Piece {
        name: name.to_string(),
        size: Tally { cp: cp_of(b) as usize, bytes: b.len() },
        folded: fold(&String::from_utf8_lossy(b)),
    }
}

// spec: context-kit/SPEC.md §The load limits — a carrier counted at its budget, a figure no text holds
pub fn at_budget(name: &str, n: usize) -> Piece {
    Piece { name: name.to_string(), size: Tally { cp: n, bytes: n }, folded: String::new() }
}

enum Matcher {
    Every,
    Words(Vec<String>),
    Unread,
}

// spec: context-kit/SPEC.md §The load report — a matcher as the harness reads it: empty or `*` is
// every value, a list of words separated by `|` or `,` those words, and any other character a
// pattern the report does not evaluate
fn matcher_of(raw: &str) -> Matcher {
    match raw {
        "" | "*" => Matcher::Every,
        _ if raw.chars().all(|c| agent_context::type_char(c) || matches!(c, '|' | ',' | ' ' | '\t')) => {
            Matcher::Words(raw.split(['|', ',']).map(str::trim).filter(|w| !w.is_empty()).map(String::from).collect())
        }
        _ => Matcher::Unread,
    }
}

// spec: context-kit/SPEC.md §The load report — the settings file's name and document: an absent file
// registers nothing, and an unparseable one is a knob fault
fn settings() -> Result<Option<(String, Value)>, Fault> {
    let file = walk::knob_scalar(SETTINGS_KNOB).map_err(Fault::refused)?;
    if file.is_empty() || !Path::new(&file).is_file() {
        return Ok(None);
    }
    let doc = serde_json::from_slice(&read(&file)?)
        .map_err(|e| Fault::refused(format!("{} unparseable: {}: {}", SETTINGS_KNOB, file, e)))?;
    Ok(Some((file, doc)))
}

// spec: gate-sdk/SPEC.md §The harness-integration arm — a group that runs the member, an observed
// registration, which decides nothing, aside
fn runs_member(group: &Value, member: &str) -> bool {
    let hooks = group.get(binding::WIRING_HOOKS).and_then(Value::as_array);
    hooks.into_iter().flatten().any(|h| {
        h.get(binding::WIRING_TYPE).and_then(Value::as_str) == Some("command")
            && matches!(
                crate::hook::registration(&crate::hook::command_tokens(h)),
                Registration::Member { name, observe: false, .. } if name == member
            )
    })
}

// spec: context-kit/SPEC.md §The load limits — the settings file where any of its events runs the member
pub fn registers(member: &str) -> Result<Option<String>, Fault> {
    Ok(settings()?.and_then(|(file, doc)| {
        let events = doc.get(binding::WIRING_HOOKS).and_then(Value::as_object);
        let mut groups = events.into_iter().flat_map(|e| e.values()).filter_map(Value::as_array).flatten();
        groups.any(|g| runs_member(g, member)).then_some(file)
    }))
}

// spec: context-kit/SPEC.md §The load report — what the member's groups on one event together
// reach, `None` where no group runs it, each matcher the report does not evaluate noted
fn reach_on(doc: &Value, event: &str, member: &str, unread: &mut Vec<String>) -> Option<Reach> {
    let groups = doc.get(binding::WIRING_HOOKS).and_then(|h| h.get(event)).and_then(Value::as_array);
    let mut reach: Option<Reach> = None;
    for g in groups.into_iter().flatten().filter(|g| runs_member(g, member)) {
        let reach = reach.get_or_insert_with(Reach::default);
        let raw = g.get(binding::WIRING_MATCHER).and_then(Value::as_str).unwrap_or("");
        match matcher_of(raw) {
            Matcher::Every => reach.all = true,
            Matcher::Words(words) => {
                for w in words {
                    if !reach.types.contains(&w) {
                        reach.types.push(w);
                    }
                }
            }
            Matcher::Unread => unread.push(format!("matcher '{}' unread ({})", raw, SETTINGS_KNOB)),
        }
    }
    reach
}

// spec: context-kit/SPEC.md §The load report — the agent brief's registration, read off the settings
pub fn registration(unread: &mut Vec<String>) -> Result<Reach, Fault> {
    let found = settings()?.and_then(|(_, doc)| reach_on(&doc, binding::EVENT_CHILD_START, agent_context::NAME, unread));
    Ok(found.unwrap_or_default())
}

// spec: context-kit/SPEC.md §The load limits — the settings file and the start sources its
// session-context groups reach, `None` where no group runs the member or a matcher is unread
pub fn start_reach(unread: &mut Vec<String>) -> Result<Option<(String, Reach)>, Fault> {
    let Some((file, doc)) = settings()? else { return Ok(None) };
    let before = unread.len();
    let reach = reach_on(&doc, binding::EVENT_SESSION_START, session_context::NAME, unread);
    Ok(reach.filter(|_| unread.len() == before).map(|r| (file, r)))
}

fn read(p: &str) -> Result<Vec<u8>, Fault> {
    std::fs::read(p).map_err(|e| Fault::input(format!("cannot read {}: {}", p, e)))
}

// spec: context-kit/SPEC.md §The load report — the hook piece as the live run prints it, the
// report's reading; none where the hook command is empty
pub fn live_hook() -> Result<Option<Piece>, Fault> {
    let argv = walk::knob_array("CONTEXT_KIT_HOOK_CMD").map_err(Fault::refused)?;
    Ok((!argv.is_empty()).then(|| piece(HOOK, &hook_body(&argv))))
}

// spec: context-kit/SPEC.md §The load report — a directory knob's files: none, with the note the
// first line carries, where the knob is empty or names no directory
fn listed(knob: &str, globs: &[&str], unread: &mut Vec<String>) -> Result<Vec<PathBuf>, Fault> {
    let dir = walk::knob_scalar(knob).map_err(Fault::refused)?;
    if dir.is_empty() {
        unread.push(format!("{} unset", knob));
        return Ok(Vec::new());
    }
    if !Path::new(&dir).is_dir() {
        unread.push(format!("{} absent ({})", dir, knob));
        return Ok(Vec::new());
    }
    let globs: Vec<String> = globs.iter().map(|g| g.to_string()).collect();
    let mut files = walk::glob_files(Path::new(&dir), &globs).map_err(Fault::input)?;
    files.sort();
    files.dedup();
    Ok(files)
}

fn file_name(p: &Path) -> String {
    p.file_name().map_or(String::new(), |n| n.to_string_lossy().into_owned())
}

// spec: context-kit/SPEC.md §The load report — a skill is named by its stem, a `SKILL.md` by its
// directory
fn skill_name(p: &Path) -> String {
    match p.file_name().is_some_and(|n| n == "SKILL.md") {
        true => p.parent().map_or(String::new(), file_name),
        false => p.file_stem().map_or(String::new(), |n| n.to_string_lossy().into_owned()),
    }
}

struct Skill {
    file: String,
    name: String,
    bytes: Vec<u8>,
}

impl Skill {
    fn text(&self) -> String {
        String::from_utf8_lossy(&self.bytes).into_owned()
    }

    // spec: context-kit/SPEC.md §The load report — the file, and the template its directive names; one
    // the tree lacks is a piece it cannot read, exit 3
    fn pieces(&self) -> Result<Vec<Piece>, Fault> {
        let mut out = vec![piece(&self.file, &self.bytes)];
        if let Some(t) = crate::gates::skill_binding::template_of(&self.text()) {
            out.push(piece(t, &read(t)?));
        }
        Ok(out)
    }
}

fn skills(unread: &mut Vec<String>) -> Result<Vec<Skill>, Fault> {
    let mut out: Vec<Skill> = Vec::new();
    for p in listed("CONTEXT_KIT_SKILLS_DIR", &["*.md", "*/SKILL.md"], unread)? {
        let file = p.display().to_string();
        out.push(Skill { bytes: read(&file)?, name: skill_name(&p), file });
    }
    Ok(out)
}

// spec: context-kit/SPEC.md §The load report — a definition: its file, its text, and the skills its
// front matter preloads
struct Definition {
    file: String,
    stem: String,
    text: String,
    preloads: Vec<String>,
}

fn definitions(unread: &mut Vec<String>) -> Result<Vec<Definition>, Fault> {
    let mut out: Vec<Definition> = Vec::new();
    for p in listed("CONTEXT_KIT_AGENT_DIR", &["*.md"], unread)? {
        let file = p.display().to_string();
        let text = String::from_utf8_lossy(&read(&file)?).into_owned();
        let stem = p.file_stem().map_or(String::new(), |n| n.to_string_lossy().into_owned());
        out.push(Definition { preloads: agent_tiers::names(&text, "skills"), file, stem, text });
    }
    Ok(out)
}

// spec: context-kit/SPEC.md §The load limits — a preloaded skill the harness skips, since the skill
// refuses a load the model asks for
pub fn blocked_preloads() -> Result<Vec<String>, Fault> {
    let mut notes: Vec<String> = Vec::new();
    let skills = skills(&mut notes)?;
    let blocked = |s: &&Skill| agent_tiers::names(&s.text(), "disable-model-invocation") == ["true"];
    let blocked: Vec<&Skill> = skills.iter().filter(blocked).collect();
    let mut out: Vec<String> = Vec::new();
    for d in definitions(&mut notes)? {
        for s in blocked.iter().filter(|s| d.preloads.contains(&s.name)) {
            out.push(format!("{} preloads the skill {}, and {} sets disable-model-invocation, so the harness skips it", d.file, s.name, s.file));
        }
    }
    Ok(out)
}

// spec: context-kit/SPEC.md §The load report — an agent's body is the text after the shared
// front-matter span
fn body(text: &str) -> String {
    let lines: Vec<&str> = text.split_inclusive('\n').collect();
    lines[crate::spec::front_matter_span(&lines)..].concat()
}

// spec: context-kit/SPEC.md §The load report — the agent brief for one type, as the member prints it
// or at its budget; none where the registration does not reach the type
fn agent_piece(brief: &AgentBrief, reach: &Reach, rules: &[Rule], commands: &[(Element, String)], budget: Option<usize>, child_type: &str) -> Option<Piece> {
    if !reach.reaches(child_type) {
        return None;
    }
    match brief {
        AgentBrief::Live => {
            let lines: String = commands.iter().filter(|(c, _)| c.serves(child_type)).map(|(_, text)| text.as_str()).collect();
            agent_context::brief("", &carry::print(&carry::for_agent(rules, child_type)), &lines, budget)
                .map(|b| Piece { folded: String::new(), ..piece(AGENT_BRIEF, b.as_bytes()) })
        }
        AgentBrief::AtBudget(n) => n.map(|n| at_budget(AGENT_BRIEF, n)),
    }
}

// spec: context-kit/SPEC.md §The load report — two pieces of one row with the same path count once
fn distinct(pieces: Vec<Piece>) -> Vec<Piece> {
    let path = |p: &Piece| p.name.strip_prefix("./").unwrap_or(&p.name).to_string();
    let mut out: Vec<Piece> = Vec::new();
    for p in pieces {
        if !out.iter().any(|q| path(q) == path(&p)) {
            out.push(p);
        }
    }
    out
}

// spec: context-kit/SPEC.md §The load report — `hook` is the caller's hook piece: the live body for
// the report, the budget for the gate, none where no hook body loads; `brief` counts the agent brief
// the same two ways
pub fn measure(hook: Option<Piece>, brief: AgentBrief) -> Result<Load, Fault> {
    let mut surfaces: Vec<Piece> = Vec::new();
    for p in walk::knob_array("CONTEXT_KIT_SURFACES").map_err(Fault::refused)?.iter().filter(|p| !p.is_empty()) {
        surfaces.push(piece(p, &surface_bytes(p)?));
    }
    let hook_set = !walk::knob_array("CONTEXT_KIT_HOOK_CMD").map_err(Fault::refused)?.is_empty();
    let carry_knobs = carry::knobs().map_err(Fault::refused)?;
    let rules = carry::load(&carry_knobs);
    let mut unread: Vec<String> = Vec::new();
    let reach = registration(&mut unread)?;
    let budget = session_context::budget_bytes(agent_context::BUDGET_KNOB, &walk::knob_scalar(agent_context::BUDGET_KNOB).map_err(Fault::refused)?)
        .map_err(Fault::refused)?;
    // spec: context-kit/SPEC.md §The load report — each command runs once for the live reading, whatever
    // number of types it serves, and none where the registration reaches no type it does
    let live = matches!(brief, AgentBrief::Live);
    let commands: Vec<(Element, String)> = agent_context::commands()
        .map_err(Fault::refused)?
        .into_iter()
        .map(|c| {
            let read = live && if c.types.is_empty() { reach.any() } else { c.types.iter().any(|t| reach.reaches(t)) };
            let text = if read { c.text() } else { String::new() };
            (c, text)
        })
        .collect();
    let role = |name: String, mut pieces: Vec<Piece>, unread: Vec<String>| {
        pieces.extend(surfaces.iter().cloned());
        if crate::knobs::context_kit::hook_bound(&name) {
            pieces.extend(hook.iter().cloned());
        }
        if let Some(t) = name.strip_prefix("agent:") {
            pieces.extend(agent_piece(&brief, &reach, &rules, &commands, budget, t));
        }
        Role { name, pieces: distinct(pieces), unread, undefined: false }
    };
    let mut roles = vec![role("main".to_string(), Vec::new(), Vec::new())];
    let mut others: Vec<Role> = Vec::new();
    let defined = definitions(&mut unread)?;
    let skills = skills(&mut unread)?;
    for d in &defined {
        let mut pieces = vec![piece(&d.file, body(&d.text).as_bytes())];
        let mut unanswered: Vec<String> = Vec::new();
        for name in &d.preloads {
            match skills.iter().find(|s| s.name == *name) {
                Some(s) => pieces.extend(s.pieces()?),
                None => unanswered.push(name.clone()),
            }
        }
        others.push(role(format!("agent:{}", crate::gates::agent_tier_explicit::defined_type(&d.text, &d.stem)), pieces, unanswered));
    }
    // spec: context-kit/SPEC.md §The load report — a type a matcher, a carry role or a command's
    // selector names with no definition still loads the surfaces and the agent brief
    let named = reach
        .types
        .iter()
        .cloned()
        .chain(rules.iter().flat_map(|r| r.roles.iter().filter_map(|x| x.strip_prefix("agent:").map(String::from))))
        .chain(commands.iter().flat_map(|(c, _)| c.types.iter().cloned()));
    let mut undefined: Vec<String> = Vec::new();
    for t in named {
        let name = format!("agent:{}", t);
        if !others.iter().any(|r| r.name == name) && !undefined.contains(&name) {
            undefined.push(name);
        }
    }
    for name in undefined {
        let mut r = role(name, Vec::new(), Vec::new());
        r.undefined = true;
        others.push(r);
    }
    for s in &skills {
        others.push(role(format!("skill:{}", s.name), s.pieces()?, Vec::new()));
    }
    others.sort_by(|a, b| b.total().cp.cmp(&a.total().cp).then_with(|| a.name.cmp(&b.name)));
    roles.extend(others);
    let reaches = rules.iter().map(|r| rule_reach(r, &roles, hook_set, &reach)).collect();
    Ok(Load { roles, unread, reach, hook_set, rules, keyed: carry_knobs.keyed, carry_file: carry_knobs.file, reaches })
}

// spec: context-kit/SPEC.md §The load report — the carriers a rule's declaration selects that reach
// a role: the session brief where the hook command is set, the agent brief by registration
fn carriers(rule: &Rule, role: &Role, hook_set: bool, reach: &Reach) -> Vec<String> {
    let one = std::slice::from_ref(rule);
    let mut out: Vec<String> = Vec::new();
    if hook_set && crate::knobs::context_kit::hook_bound(&role.name) && !carry::for_main(one).is_empty() {
        out.push(HOOK.to_string());
    }
    if let Some(t) = role.name.strip_prefix("agent:") {
        if reach.reaches(t) && !carry::for_agent(one, t).is_empty() {
            out.push(AGENT_BRIEF.to_string());
        }
    }
    out
}

// spec: context-kit/SPEC.md §The load report — a rule reaches a role through a carrier or through an
// authored piece holding its folded body; a declared role is missing where some row it names is not
// reached, or where it names no row
fn rule_reach(rule: &Rule, roles: &[Role], hook_set: bool, reach: &Reach) -> RuleReach {
    let body = fold(&rule.body);
    let mut reached: Vec<(String, Vec<String>)> = Vec::new();
    if !body.is_empty() {
        for role in roles {
            let mut pieces = carriers(rule, role, hook_set, reach);
            for p in role.pieces.iter().filter(|p| !p.carrier() && p.folded.contains(&body)) {
                pieces.push(p.name.clone());
            }
            if !pieces.is_empty() {
                reached.push((role.name.clone(), pieces));
            }
        }
    }
    let mut missing: Vec<String> = Vec::new();
    for d in &rule.roles {
        let named: Vec<&Role> = roles.iter().filter(|r| r.name == *d || (d == "agent" && r.class() == "agent")).collect();
        let gaps: Vec<String> = match named.is_empty() {
            true => vec![d.clone()],
            false => named.iter().filter(|r| !reached.iter().any(|(n, _)| *n == r.name)).map(|r| r.name.clone()).collect(),
        };
        for g in gaps {
            if !missing.contains(&g) {
                missing.push(g);
            }
        }
    }
    RuleReach { name: rule.name.clone(), reached, missing }
}

// spec: context-kit/SPEC.md §The load report — `rule <name>: <role> (<piece>, …) … missing: <role> …`
pub fn rule_line(r: &RuleReach) -> String {
    let mut out = format!("rule {}:", r.name);
    for (role, pieces) in &r.reached {
        out.push_str(&format!(" {} ({})", role, pieces.join(", ")));
    }
    if !r.missing.is_empty() {
        out.push_str(&format!(" missing: {}", r.missing.join(" ")));
    }
    out
}

// spec: context-kit/SPEC.md §The load limits — a role's limit: its own key ahead of its class key
pub fn limit<'a>(role: &Role, limits: &'a [(String, String)]) -> Option<(&'a str, usize)> {
    let at = |k: &str| limits.iter().find(|(q, _)| q == k).and_then(|(q, n)| Some((q.as_str(), n.parse().ok()?)));
    at(&role.name).or_else(|| at(role.class()))
}

// spec: context-kit/SPEC.md §The load report — one row: name, total as a footprint tier, the
// bound limit, the preloaded skills no file answers and the three largest pieces
pub fn row(role: &Role, limits: &[(String, String)]) -> String {
    let mut out = format!("{}  {}", role.name, cell(&role.total()));
    if let Some((_, n)) = limit(role, limits) {
        out.push_str(&format!("  limit {}cp", n));
    }
    if !role.unread.is_empty() {
        out.push_str(&format!("  +skills unread: {}", role.unread.join(", ")));
    }
    if role.undefined {
        out.push_str("  no-definition");
    }
    let mut top: Vec<&Piece> = role.pieces.iter().collect();
    top.sort_by(|a, b| b.size.cp.cmp(&a.size.cp).then_with(|| a.name.cmp(&b.name)));
    let named: Vec<String> = top.iter().take(3).map(|p| format!("{} {}cp", p.name, p.size.cp)).collect();
    if !named.is_empty() {
        out.push_str(&format!("  \u{2014} {}", named.join(", ")));
    }
    out
}

pub fn render(load: &Load, limits: &[(String, String)]) -> String {
    let count = |c: &str| load.roles.iter().filter(|r| r.class() == c).count();
    let mut out = format!(
        "context-load: {} roles (main, {} agent types, {} skills)",
        load.roles.len(),
        count("agent"),
        count("skill")
    );
    for u in &load.unread {
        out.push_str(&format!("; {}", u));
    }
    out.push('\n');
    for r in &load.roles {
        out.push_str(&row(r, limits));
        out.push('\n');
    }
    for r in &load.reaches {
        out.push_str(&rule_line(r));
        out.push('\n');
    }
    out
}

pub fn emit(_args: &[String]) -> Result<String, Fault> {
    let limits = walk::knob_map("CONTEXT_KIT_LOAD_LIMITS").map_err(Fault::refused)?;
    let transcript = super::session_id::inputs().and_then(|i| crate::sessions::own_transcript(&i));
    Ok(render(&measure(live_hook()?, AgentBrief::Live)?, &limits) + &super::start_delivery::block(transcript))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn role(name: &str, sizes: &[(&str, usize)]) -> Role {
        Role {
            name: name.to_string(),
            pieces: sizes.iter().map(|(n, c)| at_budget(n, *c)).collect(),
            unread: Vec::new(),
            undefined: false,
        }
    }

    fn rule(name: &str, body: &str, roles: &[&str]) -> Rule {
        Rule { name: name.to_string(), body: body.to_string(), roles: roles.iter().map(|r| r.to_string()).collect() }
    }

    fn carrying(name: &str, text: &str) -> Role {
        Role { name: name.to_string(), pieces: vec![piece("f.md", text.as_bytes())], unread: Vec::new(), undefined: false }
    }

    // spec: context-kit/SPEC.md §The load report — each registering group adds what its matcher reaches,
    // and a pattern is noted and reaches nothing
    #[test]
    fn a_registration_reaches_what_its_matchers_name() {
        let doc = |matchers: &[&str]| {
            let args = serde_json::json!([{"type": "command", "command": "checkwright-gates", "args": ["--hook", "agent-context"]}]);
            let groups: Vec<Value> = matchers.iter().map(|m| serde_json::json!({"matcher": m, "hooks": args})).collect();
            serde_json::json!({"hooks": {"SubagentStart": groups}})
        };
        let read = |matchers: &[&str]| {
            let mut unread = Vec::new();
            let reach = reach_on(&doc(matchers), binding::EVENT_CHILD_START, agent_context::NAME, &mut unread);
            (reach.map(|r| (r.all, r.types)), unread.len())
        };
        let words = |w: &[&str]| Some((false, w.iter().map(|s| s.to_string()).collect::<Vec<_>>()));
        assert_eq!(read(&["reviewer|plugin:x-y_z"]), (words(&["reviewer", "plugin:x-y_z"]), 0));
        assert_eq!(read(&["a, b | c", "a"]), (words(&["a", "b", "c"]), 0));
        assert_eq!(read(&["*"]), (Some((true, vec![])), 0));
        assert_eq!(read(&[""]), (Some((true, vec![])), 0));
        assert_eq!(read(&["review.*"]), (words(&[]), 1));
        assert_eq!(read(&[]), (None, 0));
    }

    // spec: context-kit/SPEC.md §The load report — a path two pieces share counts once, and a row
    // names the preloaded skills no file answers
    #[test]
    fn a_shared_path_counts_once_and_an_unanswered_skill_is_named() {
        let pieces = distinct(["a.md", "./a.md", "b.md"].iter().map(|n| at_budget(n, 4)).collect());
        let r = Role { name: "agent:x".to_string(), pieces, unread: vec!["p:one".to_string(), "two".to_string()], undefined: false };
        assert_eq!(row(&r, &[]), "agent:x  8cp \u{b7} ~2t  +skills unread: p:one, two  \u{2014} a.md 4cp, b.md 4cp");
    }

    // spec: context-kit/SPEC.md §The load report — a rule reaches a role through the carrier its
    // declaration selects or through an authored piece holding its folded body, both shown
    #[test]
    fn a_rule_reaches_through_its_carrier_and_any_piece_holding_its_body() {
        let roles = vec![
            carrying("main", "intro\nkeep   the\n  rule here"),
            carrying("agent:a", "nothing"),
            carrying("agent:b", "nothing"),
        ];
        let reach = Reach { all: false, types: vec!["a".to_string()] };
        let r = rule_reach(&rule("r", "keep the rule", &["main", "agent"]), &roles, true, &reach);
        assert_eq!(rule_line(&r), "rule r: main (hook body, f.md) agent:a (agent brief) missing: agent:b");
        let off = rule_reach(&rule("r", "keep the rule", &["main"]), &roles, false, &Reach::default());
        assert_eq!(rule_line(&off), "rule r: main (f.md)");
    }

    // spec: context-kit/SPEC.md §The load report — a declared role naming no row is missing as
    // declared, and an empty body reaches nothing
    #[test]
    fn a_role_naming_no_row_and_an_empty_body_are_missing() {
        let roles = vec![carrying("main", "text")];
        let r = rule_reach(&rule("r", "text", &["skill:gone"]), &roles, true, &Reach::default());
        assert_eq!(rule_line(&r), "rule r: main (f.md) missing: skill:gone");
        let e = rule_reach(&rule("e", "  \n", &["main"]), &roles, true, &Reach::default());
        assert_eq!(rule_line(&e), "rule e: missing: main");
    }

    fn keys(pairs: &[(&str, &str)]) -> Vec<(String, String)> {
        pairs.iter().map(|(k, n)| (k.to_string(), n.to_string())).collect()
    }

    // spec: context-kit/SPEC.md §The load limits — a role's own key binds ahead of its class key
    #[test]
    fn a_role_key_binds_ahead_of_its_class_key() {
        let r = role("agent:x", &[("a", 1)]);
        assert_eq!(limit(&r, &keys(&[("agent", "9"), ("agent:x", "5")])), Some(("agent:x", 5)));
        assert_eq!(limit(&r, &keys(&[("agent", "9")])), Some(("agent", 9)));
        assert_eq!(limit(&r, &keys(&[("skill", "9"), ("agent:y", "5")])), None);
    }

    // spec: context-kit/SPEC.md §The load report — a row names its total, its limit and its three
    // largest pieces, largest first
    #[test]
    fn a_row_names_its_three_largest_pieces_largest_first() {
        let r = role("main", &[("a", 1), ("b", 40), ("c", 8), ("d", 20)]);
        assert_eq!(row(&r, &keys(&[("main", "100")])), "main  69cp \u{b7} ~17t  limit 100cp  \u{2014} b 40cp, d 20cp, c 8cp");
    }

    // spec: context-kit/SPEC.md §The load report — an agent's body is the text after the front matter
    #[test]
    fn an_agent_body_drops_its_front_matter() {
        assert_eq!(body("---\nname: x\n---\nbody\n"), "body\n");
        assert_eq!(body("no matter\n"), "no matter\n");
    }
}
