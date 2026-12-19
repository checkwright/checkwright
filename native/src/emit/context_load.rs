// spec: context-kit/SPEC.md §The load report — the instruction load each session role carries
// before it does any work. Two levels: `measure` produces the roles and `emit` renders them, so
// `check-context-load` reads the same figures as data.
use crate::emit::always_loaded::{cp_of, hook_body, surface_bytes};
use crate::emit::footprint::{cell, Tally};
use crate::exit::Fault;
use crate::walk;
use std::path::{Path, PathBuf};

pub const KNOBS: &[&str] = &[
    "CONTEXT_KIT_SURFACES",
    "CONTEXT_KIT_HOOK_CMD",
    "CONTEXT_KIT_AGENT_DIR",
    "CONTEXT_KIT_SKILLS_DIR",
    "CONTEXT_KIT_LOAD_LIMITS",
];

// spec: context-kit/SPEC.md §The load report — the hook body's piece name, a figure no file holds
pub const HOOK: &str = "hook body";

#[derive(Clone)]
pub struct Piece {
    pub name: String,
    pub size: Tally,
}

pub struct Role {
    pub name: String,
    pub pieces: Vec<Piece>,
    pub skills: bool,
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

pub struct Load {
    pub roles: Vec<Role>,
    pub unread: Vec<String>,
}

fn piece(name: &str, b: &[u8]) -> Piece {
    Piece { name: name.to_string(), size: Tally { cp: cp_of(b) as usize, bytes: b.len() } }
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

// spec: context-kit/SPEC.md §The load report — an agent's body is the text after the shared
// front-matter span
fn body(text: &str) -> String {
    let lines: Vec<&str> = text.split_inclusive('\n').collect();
    lines[crate::spec::front_matter_span(&lines)..].concat()
}

// spec: context-kit/SPEC.md §The load report — `hook` is the caller's hook piece: the live body for
// the report, the budget for the gate, none where no hook body loads
pub fn measure(hook: Option<Piece>) -> Result<Load, Fault> {
    let mut surfaces: Vec<Piece> = Vec::new();
    for p in walk::knob_array("CONTEXT_KIT_SURFACES").map_err(Fault::refused)?.iter().filter(|p| !p.is_empty()) {
        surfaces.push(piece(p, &surface_bytes(p)?));
    }
    let hooked = |mut v: Vec<Piece>| {
        v.extend(surfaces.iter().cloned());
        v.extend(hook.iter().cloned());
        v
    };
    let mut unread: Vec<String> = Vec::new();
    let mut roles = vec![Role { name: "main".to_string(), pieces: hooked(Vec::new()), skills: false }];
    let mut others: Vec<Role> = Vec::new();
    for p in listed("CONTEXT_KIT_AGENT_DIR", &["*.md"], &mut unread)? {
        let f = p.display().to_string();
        let text = String::from_utf8_lossy(&read(&f)?).into_owned();
        let mut pieces = vec![piece(&f, body(&text).as_bytes())];
        pieces.extend(surfaces.iter().cloned());
        let stem = p.file_stem().map_or(String::new(), |n| n.to_string_lossy().into_owned());
        others.push(Role {
            name: format!("agent:{}", crate::gates::agent_tier_explicit::defined_type(&text, &stem)),
            pieces,
            skills: crate::emit::agent_tiers::field(&text, "skills").is_some(),
        });
    }
    for p in listed("CONTEXT_KIT_SKILLS_DIR", &["*.md", "*/SKILL.md"], &mut unread)? {
        let f = p.display().to_string();
        let b = read(&f)?;
        let text = String::from_utf8_lossy(&b).into_owned();
        let mut pieces = vec![piece(&f, &b)];
        // spec: context-kit/SPEC.md §The load report — a template the directive names but the
        // tree lacks is a piece it cannot read, exit 3
        if let Some(t) = crate::gates::skill_binding::template_of(&text) {
            pieces.push(piece(t, &read(t)?));
        }
        others.push(Role { name: format!("skill:{}", skill_name(&p)), pieces: hooked(pieces), skills: false });
    }
    others.sort_by(|a, b| b.total().cp.cmp(&a.total().cp).then_with(|| a.name.cmp(&b.name)));
    roles.extend(others);
    Ok(Load { roles, unread })
}

// spec: context-kit/SPEC.md §The load limits — a role's limit: its own key ahead of its class key
pub fn limit<'a>(role: &Role, limits: &'a [(String, String)]) -> Option<(&'a str, usize)> {
    let at = |k: &str| limits.iter().find(|(q, _)| q == k).and_then(|(q, n)| Some((q.as_str(), n.parse().ok()?)));
    at(&role.name).or_else(|| at(role.class()))
}

// spec: context-kit/SPEC.md §The load report — one row: name, total as a footprint tier, the
// bound limit, the preloaded-skills mark and the three largest pieces
pub fn row(role: &Role, limits: &[(String, String)]) -> String {
    let mut out = format!("{}  {}", role.name, cell(&role.total()));
    if let Some((_, n)) = limit(role, limits) {
        out.push_str(&format!("  limit {}cp", n));
    }
    if role.skills {
        out.push_str("  +skills");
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
    out
}

pub fn emit(_args: &[String]) -> Result<String, Fault> {
    let limits = walk::knob_map("CONTEXT_KIT_LOAD_LIMITS").map_err(Fault::refused)?;
    Ok(render(&measure(live_hook()?)?, &limits))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn role(name: &str, sizes: &[(&str, usize)]) -> Role {
        Role {
            name: name.to_string(),
            pieces: sizes.iter().map(|(n, c)| Piece { name: n.to_string(), size: Tally { cp: *c, bytes: *c } }).collect(),
            skills: false,
        }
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
