// spec: gate-sdk/SPEC.md §The adopt-arm contract — the shared half every adopt arm and its parity
// gate ride: the clause roster, the token render, the trim, and the block reads and writes over
// `marker`
use crate::exit::Fault;
use crate::marker;
use std::path::{Path, PathBuf};

pub struct Clause {
    pub name: String,
    pub body: String,
}

fn clause_name(s: &str) -> bool {
    !s.is_empty() && s.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
}

// spec: gate-sdk/SPEC.md §The adopt-arm contract — the roster is the source's `## <clause>`
// headings, each body the lines up to the next, its edge blank lines dropped
pub fn roster(source: &str, text: &str) -> Result<Vec<Clause>, String> {
    let mut out: Vec<Clause> = Vec::new();
    let mut lines: Vec<&str> = Vec::new();
    let mut open: Option<String> = None;
    let close = |name: Option<String>, lines: &mut Vec<&str>, out: &mut Vec<Clause>| -> Result<(), String> {
        if let Some(name) = name {
            let body = lines.join("\n").trim_matches('\n').to_string();
            if body.trim().is_empty() {
                return Err(format!("{}: clause '{}' has an empty body", source, name));
            }
            out.push(Clause { name, body });
        }
        lines.clear();
        Ok(())
    };
    for raw in crate::fresh::file_lines(text) {
        let line = marker::bare(raw);
        if let Some(name) = line.strip_prefix("## ") {
            let name = name.trim();
            if !clause_name(name) {
                return Err(format!("{}: clause heading '{}' is not a name in [a-z0-9-]", source, name));
            }
            if out.iter().any(|c| c.name == name) || open.as_deref() == Some(name) {
                return Err(format!("{}: clause '{}' is declared twice", source, name));
            }
            close(open.take(), &mut lines, &mut out)?;
            open = Some(name.to_string());
            continue;
        }
        if open.is_some() {
            lines.push(line);
        }
    }
    close(open.take(), &mut lines, &mut out)?;
    if out.is_empty() {
        return Err(format!("{}: no `## <clause>` heading, so the clause roster is empty", source));
    }
    Ok(out)
}

// spec: gate-sdk/SPEC.md §The adopt-arm contract — one render for the arm and the gate: each
// `@<KNOB>@` the declared roster names takes the knob's value, an undeclared one is input, and a
// knob resolving empty is refused, since its block would be missing its value
pub fn render(body: &str, values: &[(String, String)]) -> Result<String, Fault> {
    let mut out = String::new();
    let mut rest = body;
    while let Some(at) = rest.find('@') {
        out.push_str(&rest[..at]);
        let after = &rest[at + 1..];
        let token = after.find('@').map(|e| &after[..e]).filter(|t| {
            !t.is_empty() && t.bytes().all(|b| b.is_ascii_uppercase() || b.is_ascii_digit() || b == b'_')
        });
        match token {
            Some(t) => {
                let (_, v) = values
                    .iter()
                    .find(|(k, _)| k == t)
                    .ok_or_else(|| Fault::input(format!("token @{}@ names no knob the arm declares", t)))?;
                if v.is_empty() {
                    return Err(Fault::refused(format!("token @{0}@ cannot render: {0} is empty — set it in your knob file", t)));
                }
                out.push_str(v);
                rest = &after[t.len() + 1..];
            }
            None => {
                out.push('@');
                rest = after;
            }
        }
    }
    out.push_str(rest);
    Ok(out)
}

pub fn begin(kit: &str, clause: &str) -> String {
    format!("<!-- {}:{}:begin -->", kit, clause)
}

pub fn end(kit: &str, clause: &str) -> String {
    format!("<!-- {}:{}:end -->", kit, clause)
}

// spec: gate-sdk/SPEC.md §The adopt-arm contract — a trim is a block whose whole content is the one
// trim line; the reason is returned as written, empty included, for the caller to judge
pub fn trim_reason(kit: &str, content: &str) -> Option<String> {
    let line = content.trim_matches(['\n', '\r', ' ', '\t']);
    if line.contains('\n') {
        return None;
    }
    let inner = line.strip_prefix(&format!("<!-- {}-clause-trim:", kit))?.strip_suffix("-->")?;
    Some(inner.trim().to_string())
}

pub struct Block {
    pub name: String,
    pub line: usize,
    pub content: Option<String>,
}

// spec: gate-sdk/SPEC.md §The adopt-arm contract — every block of the kit in a file, whatever clause
// it names; a begin with no end before the next begin carries no content
pub fn blocks(kit: &str, text: &str) -> Vec<Block> {
    let prefix = format!("<!-- {}:", kit);
    let lines: Vec<&str> = crate::fresh::file_lines(text).into_iter().map(marker::bare).collect();
    let mut out: Vec<Block> = Vec::new();
    let mut i = 0;
    while i < lines.len() {
        let Some(name) = lines[i].strip_prefix(&prefix).and_then(|r| r.strip_suffix(":begin -->")) else {
            i += 1;
            continue;
        };
        let close = end(kit, name);
        let span = lines[i + 1..].iter().position(|l| *l == close || l.starts_with(&prefix));
        let content = span
            .filter(|&n| lines[i + 1 + n] == close)
            .map(|n| lines[i + 1..i + 1 + n].join("\n").trim_end_matches('\n').to_string());
        out.push(Block { name: name.to_string(), line: i + 1, content });
        i += 1;
    }
    out
}

// spec: gate-sdk/SPEC.md §The adopt-arm contract — the kit's clause source, read off its kit root,
// returned with the absolute root it was read from
pub fn source(kit: &str, rel: &str) -> Result<(String, String, String), Fault> {
    let root = crate::walk::kit_roots_abs()
        .map_err(Fault::refused)?
        .into_iter()
        .find(|r| r.rsplit('/').next() == Some(kit))
        .ok_or_else(|| {
            Fault::refused(format!(
                "the kit roots name no {} root, so the clause source cannot be found\n  help: the kit roots are GATE_SDK_KIT_DIRS's entries, else GATE_SDK_ROOT and the kits beside it, each read against the working directory; run from the tree's top level or through the run-gates.sh front end, which enters it, or name the kit's root in GATE_SDK_KIT_DIRS",
                kit
            ))
        })?;
    let path = format!("{}/{}", root, rel);
    let text = std::fs::read(&path).map_err(|e| Fault::input(format!("cannot read the clause source {}: {}", path, e)))?;
    Ok((format!("{}/{}", kit, rel), String::from_utf8_lossy(&text).into_owned(), root))
}

pub const KIT_ROOT: &str = "KIT_ROOT";

// spec: gate-sdk/SPEC.md §The adopt-arm contract — the reserved `@KIT_ROOT@` value: the root spelled
// from the working directory where it lies under it, else the kit's name
pub fn kit_root(here: &str, root: &str, kit: &str) -> String {
    let (here, root) = (crate::walk::normalize_abs(here), crate::walk::normalize_abs(root));
    if root == here {
        return ".".to_string();
    }
    match crate::walk::rel_under(&here, &root) {
        Some(rest) if !rest.is_empty() => rest.to_string(),
        _ => kit.to_string(),
    }
}

// spec: gate-sdk/SPEC.md §The adopt-arm contract — a body spelling `<kit>/` hand-roots its pointer
fn hand_rooted(kit: &str, body: &str) -> bool {
    body.match_indices(kit).any(|(at, _)| {
        body.as_bytes().get(at + kit.len()) == Some(&b'/')
            && !body[..at].chars().next_back().is_some_and(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
    })
}

// spec: gate-sdk/SPEC.md §The adopt-arm contract — the roster rendered through the reserved kit root
// and the arm's declared token knobs, the one reading the arm and the gate share
pub fn rendered(kit: &str, rel: &str, tokens: &[&str]) -> Result<Vec<Clause>, Fault> {
    let (name, text, root) = source(kit, rel)?;
    let here = crate::walk::cwd().map_err(Fault::refused)?;
    let mut values: Vec<(String, String)> = vec![(KIT_ROOT.to_string(), kit_root(&here, &root, kit))];
    for t in tokens {
        values.push((t.to_string(), crate::walk::knob_spelled(t).map_err(Fault::refused)?));
    }
    let withhold = crate::emit::pack_installer::withhold_members().map_err(Fault::refused)?;
    render_roster(kit, &name, &text, &values, &withhold)
}

// spec: gate-sdk/SPEC.md §The adopt-arm contract — the roster `--remove` reads for its names alone,
// its bodies unrendered
fn unrendered(kit: &str, rel: &str) -> Result<Vec<Clause>, Fault> {
    let (name, text, _) = source(kit, rel)?;
    roster(&name, &text).map_err(Fault::input)
}

// spec: gate-sdk/SPEC.md §The adopt-arm contract — a clause pointing under the reserved root at a
// member the payload withholds names a file an installed tree never holds, matched as the packer's
// members match
fn withheld_pointer<'a>(body: &'a str, withhold: &[String]) -> Option<&'a str> {
    let token = format!("@{}@/", KIT_ROOT);
    body.match_indices(&token).find_map(|(at, _)| {
        let rest = &body[at + token.len()..];
        let end = rest
            .find(|c: char| !(c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-' | '/')))
            .unwrap_or(rest.len());
        let span = &rest[..end];
        let path = span.trim_end_matches('.');
        let closes_on_dotdot = span.len() - path.len() >= 2 && (path.is_empty() || path.ends_with('/'));
        if closes_on_dotdot {
            return Some(span);
        }
        (path.split('/').any(|p| p == "..") || withhold.iter().any(|m| crate::emit::pack_installer::withholds(m, path)))
            .then_some(path)
    })
}

fn render_roster(
    kit: &str,
    name: &str,
    text: &str,
    values: &[(String, String)],
    withhold: &[String],
) -> Result<Vec<Clause>, Fault> {
    let mut out = roster(name, text).map_err(Fault::input)?;
    for c in &mut out {
        if hand_rooted(kit, &c.body) {
            return Err(Fault::input(format!(
                "{}: clause '{}' spells '{}/' — a clause's pointer is rendered from @{}@, never hand-rooted",
                name, c.name, kit, KIT_ROOT
            )));
        }
        if let Some(path) = withheld_pointer(&c.body, withhold) {
            return Err(Fault::input(format!(
                "{}: clause '{}' cites '{}', a path GATE_SDK_PAYLOAD_WITHHOLD withholds or one leaving the kit root, so an installed tree holds no such file",
                name, c.name, path
            )));
        }
        c.body = render(&c.body, values).map_err(|e| e.prefixed(&format!("{}: clause '{}'", name, c.name)))?;
    }
    Ok(out)
}

pub fn targets(knob: &str) -> Result<Vec<String>, Fault> {
    crate::walk::knob_array(knob).map_err(Fault::refused)
}

// spec: gate-sdk/SPEC.md §The adopt-arm contract — `--clauses a,b` narrows the roster; a name
// outside it is a usage error
pub fn select(roster: &[Clause], arg: Option<&str>) -> Result<Vec<String>, Fault> {
    let Some(arg) = arg else {
        return Ok(roster.iter().map(|c| c.name.clone()).collect());
    };
    let mut out: Vec<String> = Vec::new();
    for n in arg.split(',').map(str::trim).filter(|n| !n.is_empty()) {
        if !roster.iter().any(|c| c.name == n) {
            let names: Vec<&str> = roster.iter().map(|c| c.name.as_str()).collect();
            return Err(Fault::usage(format!("unknown clause '{}' (the roster: {})", n, names.join(", "))));
        }
        if !out.iter().any(|o| o == n) {
            out.push(n.to_string());
        }
    }
    if out.is_empty() {
        return Err(Fault::usage("--clauses names no clause"));
    }
    Ok(out)
}

// spec: gate-sdk/SPEC.md §The adopt-arm contract — a target's selection, keyed by the target
pub type Selection = Vec<(String, Vec<String>)>;

// spec: gate-sdk/SPEC.md §The adopt-arm contract — each key a target the targets knob spells, each
// value a non-empty list of roster clauses, else exit 2 naming the knob and the key
pub fn selection(
    knob: &str,
    pairs: &[(String, String)],
    targets_knob: &str,
    targets: &[String],
    roster: &[Clause],
) -> Result<Selection, Fault> {
    let mut out: Selection = Vec::new();
    for (key, value) in pairs {
        if !targets.iter().any(|t| t == key) {
            return Err(Fault::refused(format!(
                "{}[{}] names no target — spell the key as {} spells the path",
                knob, key, targets_knob
            )));
        }
        let mut names: Vec<String> = Vec::new();
        for n in value.split(',').map(str::trim).filter(|n| !n.is_empty()) {
            if !roster.iter().any(|c| c.name == n) {
                let all: Vec<&str> = roster.iter().map(|c| c.name.as_str()).collect();
                return Err(Fault::refused(format!(
                    "{}[{}] names clause '{}', which the clause roster lacks (the roster: {})",
                    knob,
                    key,
                    n,
                    all.join(", ")
                )));
            }
            if !names.iter().any(|o| o == n) {
                names.push(n.to_string());
            }
        }
        if names.is_empty() {
            return Err(Fault::refused(format!(
                "{}[{}] is empty — name the clauses the target takes, or drop the key so it takes every clause",
                knob, key
            )));
        }
        out.push((key.clone(), names));
    }
    Ok(out)
}

// spec: gate-sdk/SPEC.md §The adopt-arm contract — two existing targets resolving to one file take
// one selection, compared as sets, else exit 2 naming the knob and both spellings
pub fn aliases(knob: &str, targets_knob: &str, targets: &[String], sel: &Selection, roster: &[Clause]) -> Result<(), Fault> {
    let set = |t: &str| -> Vec<&str> {
        let mut names: Vec<&str> = roster.iter().map(|c| c.name.as_str()).filter(|n| takes(sel, t, n)).collect();
        names.sort_unstable();
        names
    };
    let mut seen: Vec<(PathBuf, &str)> = Vec::new();
    for t in targets {
        let Some(file) = crate::walk::canonical_path(t) else {
            continue;
        };
        if let Some((_, first)) = seen.iter().find(|(f, _)| *f == file) {
            if set(first) != set(t) {
                return Err(Fault::refused(format!(
                    "{} and {} name one file with different selections in {} — spell the file once in {}, or give both spellings one selection",
                    first, t, knob, targets_knob
                )));
            }
            continue;
        }
        seen.push((file, t));
    }
    Ok(())
}

// spec: gate-sdk/SPEC.md §The adopt-arm contract — whether a target's selection holds a clause
fn takes(sel: &Selection, target: &str, clause: &str) -> bool {
    sel.iter().find(|(t, _)| t == target).map_or(true, |(_, names)| names.iter().any(|n| n == clause))
}

fn read_target(path: &str) -> Result<(PathBuf, Vec<u8>), Fault> {
    let file = marker::target(path).map_err(Fault::input)?;
    if !Path::new(path).is_file() {
        return Err(Fault::input(format!("target not found: {} — the arm edits instruction surfaces and never mints one", path)));
    }
    let bytes = std::fs::read(&file).map_err(|e| Fault::input(format!("cannot read {}: {}", path, e)))?;
    Ok((file, bytes))
}

// spec: gate-sdk/SPEC.md §The adopt-arm contract — every target read before any text is computed,
// so a missing one refuses first
fn read_all(targets: &[String]) -> Result<Vec<(PathBuf, Vec<u8>)>, Fault> {
    targets.iter().map(|t| read_target(t)).collect()
}

pub struct Rewrite {
    pub target: String,
    pub file: PathBuf,
    pub before: Vec<u8>,
    pub after: Vec<u8>,
}

// spec: gate-sdk/SPEC.md §The adopt-arm contract — all or nothing: every changed target is staged
// before any is published, a staging failure removes what was staged, and a publish failure
// restores the targets already published from the bytes read
fn commit(
    plan: &[Rewrite],
    stage: &mut dyn FnMut(&Rewrite) -> Result<PathBuf, String>,
    publish: &mut dyn FnMut(&Path, &Path) -> std::io::Result<()>,
) -> Result<(), String> {
    let changed: Vec<&Rewrite> = plan.iter().filter(|r| r.after != r.before).collect();
    let mut staged: Vec<PathBuf> = Vec::new();
    for r in &changed {
        match stage(r) {
            Ok(tmp) => staged.push(tmp),
            Err(e) => {
                for tmp in &staged {
                    let _ = std::fs::remove_file(tmp);
                }
                return Err(format!("{} — no target was written", e));
            }
        }
    }
    for (i, (r, tmp)) in changed.iter().zip(&staged).enumerate() {
        let Err(e) = publish(tmp, &r.file) else {
            continue;
        };
        for tmp in &staged[i + 1..] {
            let _ = std::fs::remove_file(tmp);
        }
        let unrestored: Vec<&str> = changed[..i]
            .iter()
            .filter(|w| crate::install::rewrite_atomically(&w.file, &w.before).is_err())
            .map(|w| w.target.as_str())
            .collect();
        return Err(if unrestored.is_empty() {
            format!("cannot write {}: {} — no target was left written", r.target, e)
        } else {
            format!(
                "cannot write {}: {} — restoring {} failed too, so it carries the new text",
                r.target,
                e,
                unrestored.join(", ")
            )
        });
    }
    Ok(())
}

// spec: gate-sdk/SPEC.md §The adopt-arm contract — a changed target its mode denies refuses before
// anything is staged
pub fn ask_plan(plan: &[Rewrite]) -> Result<(), Fault> {
    crate::emit::rewrite::writable_all(plan.iter().filter(|r| r.after != r.before).map(|r| &r.target))
}

pub fn publish_plan(plan: &[Rewrite]) -> Result<(), Fault> {
    ask_plan(plan)?;
    commit(plan, &mut |r| crate::install::stage_rewrite(&r.file, &r.after), &mut crate::install::publish).map_err(Fault::input)
}

pub struct Written {
    pub target: String,
    pub blocks: usize,
    pub appended: usize,
    pub trims: usize,
    pub removed: usize,
}

// spec: gate-sdk/SPEC.md §The adopt-arm contract — each clause both the run and the target's
// selection hold rendered fresh into its block, a well-formed trim carried verbatim, a missing block
// appended in roster order, and a run-named block outside the selection removed
pub fn install(kit: &str, targets: &[String], clauses: &[Clause], names: &[String], sel: &Selection) -> Result<Vec<Written>, Fault> {
    let read = read_all(targets)?;
    let mut plan: Vec<Rewrite> = Vec::new();
    let mut out: Vec<Written> = Vec::new();
    for (t, (file, before)) in targets.iter().zip(read) {
        let present = blocks(kit, &String::from_utf8_lossy(&before));
        let mut after = before.clone();
        let (mut written, mut appended, mut trims, mut removed) = (0, 0, 0, 0);
        for c in clauses.iter().filter(|c| names.contains(&c.name) && takes(sel, t, &c.name)) {
            written += 1;
            let held = present.iter().find(|b| b.name == c.name).and_then(|b| b.content.as_deref().map(|h| (b.line, h)));
            let body = match held.and_then(|(line, h)| trim_reason(kit, h).map(|r| (line, r, h.trim().to_string()))) {
                Some((line, r, _)) if r.is_empty() => {
                    return Err(Fault::input(format!(
                        "{}:{}: clause '{}' is trimmed with an empty reason — give the trim its reason",
                        t, line, c.name
                    )));
                }
                Some((_, _, trim)) => {
                    trims += 1;
                    trim
                }
                None => c.body.clone(),
            };
            let (next, action) = marker::installed(t, &after, &begin(kit, &c.name), &end(kit, &c.name), &format!("{}\n", body))
                .map_err(Fault::input)?;
            after = next;
            if action == "appended" {
                appended += 1;
            }
        }
        let mut outside: Vec<&str> = Vec::new();
        for b in &present {
            if names.contains(&b.name) && !takes(sel, t, &b.name) && !outside.contains(&b.name.as_str()) {
                outside.push(&b.name);
            }
        }
        for name in outside {
            if let Some(next) = marker::uninstalled(t, &after, &begin(kit, name), &end(kit, name)).map_err(Fault::input)? {
                after = next;
                removed += 1;
            }
        }
        plan.push(Rewrite { target: t.clone(), file, before, after });
        out.push(Written { target: t.clone(), blocks: written, appended, trims, removed });
    }
    publish_plan(&plan)?;
    Ok(out)
}

// spec: gate-sdk/SPEC.md §The adopt-arm contract — `--remove`: every block of the kit, narrowed by
// the selection, through the installer's inverse; a target carrying none is a quiet no-op
pub fn remove(kit: &str, targets: &[String], names: Option<&[String]>) -> Result<Vec<(String, usize)>, Fault> {
    let read = read_all(targets)?;
    let mut plan: Vec<Rewrite> = Vec::new();
    let mut out: Vec<(String, usize)> = Vec::new();
    for (t, (file, before)) in targets.iter().zip(read) {
        let mut here: Vec<String> = Vec::new();
        for b in blocks(kit, &String::from_utf8_lossy(&before)) {
            if names.map_or(true, |n| n.contains(&b.name)) && !here.contains(&b.name) {
                here.push(b.name);
            }
        }
        let mut after = before.clone();
        let mut n = 0;
        for name in &here {
            if let Some(next) = marker::uninstalled(t, &after, &begin(kit, name), &end(kit, name)).map_err(Fault::input)? {
                after = next;
                n += 1;
            }
        }
        plan.push(Rewrite { target: t.clone(), file, before, after });
        out.push((t.clone(), n));
    }
    publish_plan(&plan)?;
    Ok(out)
}

// spec: gate-sdk/SPEC.md §The adopt-arm contract — an absolute target outside the working tree; a
// relative one is in it by construction
pub fn outside(path: &str) -> bool {
    if crate::walk::path_root(path).is_none() {
        return false;
    }
    let p = Path::new(path);
    match crate::walk::canonical_path(".") {
        Some(here) => !p.starts_with(&here) && !crate::walk::canonical_path(p).is_some_and(|r| r.starts_with(&here)),
        None => true,
    }
}

// spec: gate-sdk/SPEC.md §The adopt-arm contract — the parity reading of one target's text: an
// unknown clause, an empty-reason trim, an unpaired marker, a block outside the target's selection,
// a trim included, and a block differing from its rendering
pub fn parity(kit: &str, target: &str, text: &str, clauses: &[Clause], sel: &Selection, knob: &str) -> (Vec<String>, usize, usize) {
    let mut findings: Vec<String> = Vec::new();
    let (mut held, mut trims) = (0, 0);
    let found = blocks(kit, text);
    // spec: gate-sdk/SPEC.md §The adopt-arm contract — a selection key is the target's opt-in to
    // its clauses, so a selected clause holding no block was deleted by hand
    if let Some((_, names)) = sel.iter().find(|(t, _)| t == target) {
        for n in names.iter().filter(|n| !found.iter().any(|b| &b.name == *n)) {
            findings.push(format!("{}: clause '{}' is selected in {} and holds no block", target, n, knob));
        }
    }
    for b in found {
        let at = format!("{}:{}", target, b.line);
        let Some(c) = clauses.iter().find(|c| c.name == b.name) else {
            findings.push(format!("{}: block names clause '{}', which the clause roster lacks", at, b.name));
            continue;
        };
        let Some(content) = b.content else {
            findings.push(format!("{}: clause '{}' opens a block no end marker closes", at, b.name));
            continue;
        };
        if !takes(sel, target, &b.name) {
            findings.push(format!("{}: clause '{}' lies outside the target's selection in {}", at, b.name, knob));
            continue;
        }
        held += 1;
        match trim_reason(kit, &content) {
            Some(r) if r.is_empty() => findings.push(format!("{}: clause '{}' is trimmed with an empty reason", at, b.name)),
            Some(_) => trims += 1,
            None => {
                if content.trim_end() != c.body.trim_end() {
                    findings.push(format!("{}: clause '{}' differs from its rendering", at, b.name));
                }
            }
        }
    }
    (findings, held, trims)
}

// spec: gate-sdk/SPEC.md §The adopt-arm contract — one member's names, which its arm and its parity
// gate both read; a selection knob only while the roster holds more than one clause
pub struct Member {
    pub kit: &'static str,
    pub source: &'static str,
    pub targets: &'static str,
    pub tokens: &'static [&'static str],
    pub selection: Option<&'static str>,
}

impl Member {
    // spec: gate-sdk/SPEC.md §The adopt-arm contract — the member's selection knob, validated
    // against the targets, the roster and the targets' aliases; a member declaring none selects nothing
    pub fn selection(&self, targets: &[String], clauses: &[Clause]) -> Result<Selection, Fault> {
        let Some(knob) = self.selection else {
            return Ok(Vec::new());
        };
        let pairs = crate::walk::knob_map(knob).map_err(Fault::refused)?;
        let sel = selection(knob, &pairs, self.targets, targets, clauses)?;
        aliases(knob, self.targets, targets, &sel, clauses)?;
        Ok(sel)
    }

    // spec: gate-sdk/SPEC.md §The adopt-arm contract — `--install-<kit> [--clauses <name>[,<name>…]]
    // [--remove]`
    pub fn arm(&self, args: &[String]) -> Result<Vec<String>, Fault> {
        let (mut removing, mut picked): (bool, Option<String>) = (false, None);
        let mut it = args.iter();
        while let Some(a) = it.next() {
            match a.as_str() {
                "--remove" => removing = true,
                "--clauses" => {
                    picked =
                        Some(it.next().cloned().ok_or_else(|| Fault::usage("--clauses takes a comma-separated clause list"))?)
                }
                other => return Err(Fault::usage(format!("unknown argument: {}", other))),
            }
        }
        let clauses = match removing {
            true => unrendered(self.kit, self.source)?,
            false => rendered(self.kit, self.source, self.tokens)?,
        };
        let names = select(&clauses, picked.as_deref())?;
        let targets = targets(self.targets)?;
        if targets.is_empty() {
            return Err(Fault::refused(format!("no target declared — set {} to the files the clauses go into", self.targets)));
        }
        let sel = self.selection(&targets, &clauses)?;
        if removing {
            let narrowed = picked.as_ref().map(|_| names.as_slice());
            return Ok(remove(self.kit, &targets, narrowed)?
                .into_iter()
                .filter(|(_, n)| *n > 0)
                .map(|(t, n)| format!("removed {} clause block(s) from {}", n, t))
                .collect());
        }
        Ok(install(self.kit, &targets, &clauses, &names, &sel)?
            .into_iter()
            .map(|w| {
                let removed = match w.removed {
                    0 => String::new(),
                    n => format!(", {} outside its selection removed", n),
                };
                format!(
                    "wrote {} clause block(s) into {} ({} appended, {} trim(s) carried{})",
                    w.blocks, w.target, w.appended, w.trims, removed
                )
            })
            .collect())
    }

    pub fn run(&self, verb: &str, args: &[String]) -> i32 {
        match self.arm(args) {
            Ok(lines) => {
                for l in &lines {
                    println!("{}: {}", verb, l);
                }
                0
            }
            Err(e) => {
                eprintln!("{}: {}", verb, e);
                e.status()
            }
        }
    }

    // spec: gate-sdk/SPEC.md §The adopt-arm contract — the parity gate's walk over declared targets:
    // an absent target outside the tree is held on the machine that has it, an absent one inside
    // names nothing
    pub fn parity(&self, targets: &[String]) -> Result<Parity, Fault> {
        let clauses = rendered(self.kit, self.source, self.tokens)?;
        let sel = self.selection(targets, &clauses)?;
        let knob = self.selection.unwrap_or_default();
        let mut p = Parity { findings: Vec::new(), read: 0, held: 0, trims: 0, unreachable: 0 };
        for t in targets {
            if !Path::new(t).is_file() {
                if outside(t) {
                    p.unreachable += 1;
                    continue;
                }
                return Err(Fault::refused(format!("target not found: {} ({} names nothing)", t, self.targets)));
            }
            let bytes = std::fs::read(t).map_err(|e| Fault::input(format!("cannot read {}: {}", t, e)))?;
            let (f, h, tr) = parity(self.kit, t, &String::from_utf8_lossy(&bytes), &clauses, &sel, knob);
            p.findings.extend(f);
            p.held += h;
            p.trims += tr;
            p.read += 1;
        }
        Ok(p)
    }
}

pub struct Parity {
    pub findings: Vec<String>,
    pub read: usize,
    pub held: usize,
    pub trims: usize,
    pub unreachable: usize,
}

#[cfg(test)]
mod tests {
    use super::*;

    const SOURCE: &str = "\
The preamble is no clause.

## first-one

Wait in-turn.

## second

Journal to `@TMP_DIR@/` here.
Keep going.

";

    #[test]
    fn the_roster_is_the_headings_in_order_each_body_its_lines_trimmed_at_the_edges() {
        let r = roster("c.md", SOURCE).expect("parses");
        let got: Vec<(&str, &str)> = r.iter().map(|c| (c.name.as_str(), c.body.as_str())).collect();
        assert_eq!(got, [("first-one", "Wait in-turn."), ("second", "Journal to `@TMP_DIR@/` here.\nKeep going.")]);
    }

    #[test]
    fn the_roster_refuses_a_bad_name_a_twin_an_empty_body_and_no_heading() {
        let err = |t: &str| roster("c.md", t).err().expect("refused");
        assert!(err("## Upper\n\nx\n").contains("not a name in [a-z0-9-]"));
        assert!(err("## a\n\nx\n\n## a\n\ny\n").contains("declared twice"));
        assert!(err("## a\n\n\n## b\n\ny\n").contains("clause 'a' has an empty body"));
        assert!(err("just prose\n").contains("roster is empty"));
    }

    #[test]
    fn a_declared_token_renders_an_undeclared_one_refuses_and_a_bare_at_stays() {
        let v = vec![("TMP_DIR".to_string(), "scratch".to_string())];
        assert_eq!(render("to `@TMP_DIR@/` and a@b", &v).expect("renders"), "to `scratch/` and a@b");
        let undeclared = render("@OTHER_KNOB@", &v).expect_err("refused");
        assert!(undeclared.to_string().contains("@OTHER_KNOB@") && undeclared.status() == 3);
        assert_eq!(render("mail me @ noon @", &v).expect("renders"), "mail me @ noon @");
    }

    #[test]
    fn the_kit_root_renders_under_a_prefix_as_its_path_and_outside_the_tree_as_the_bare_name() {
        assert_eq!(kit_root("/w/repo", "/w/repo/vendor/kits/delegation-kit", "delegation-kit"), "vendor/kits/delegation-kit");
        assert_eq!(kit_root("/w/repo/", "/w/repo/delegation-kit", "delegation-kit"), "delegation-kit");
        assert_eq!(kit_root("C:\\w\\repo", "C:\\w\\repo\\vendor\\drift-kit", "drift-kit"), "vendor/drift-kit");
        assert_eq!(kit_root("/w/repo", "/srv/kits/drift-kit", "drift-kit"), "drift-kit");
        assert_eq!(kit_root("/w/repo", "/w/repository/drift-kit", "drift-kit"), "drift-kit");
    }

    #[test]
    fn a_body_hand_rooting_its_own_kit_is_refused_at_exit_3_and_the_preamble_is_not_read() {
        let v = vec![(KIT_ROOT.to_string(), "vendor/delegation-kit".to_string())];
        let src = "Owned by delegation-kit/SPEC.md §x.\n\n## a\n\nSee (@KIT_ROOT@/templates/t.md, the rule).\n";
        let got = render_roster("delegation-kit", "delegation-kit/c.md", src, &v, &[]).expect("renders");
        assert_eq!(got[0].body, "See (vendor/delegation-kit/templates/t.md, the rule).");
        let bad = format!("{}\n## b\n\nSee (delegation-kit/templates/t.md).\n", src);
        let e = render_roster("delegation-kit", "delegation-kit/c.md", &bad, &v, &[]).err().expect("refused");
        assert_eq!(e.status(), 3, "{}", e);
        assert!(e.to_string().contains("clause 'b'") && e.to_string().contains("'delegation-kit/'"), "{}", e);
        let other = "## c\n\nSee my-delegation-kit/x and other-kit/y.\n";
        assert!(render_roster("delegation-kit", "delegation-kit/c.md", other, &v, &[]).is_ok());
    }

    #[test]
    fn a_clause_citing_a_withheld_path_is_refused_at_exit_3_naming_the_clause_and_the_path() {
        let v = vec![(KIT_ROOT.to_string(), "vendor/delegation-kit".to_string())];
        let withhold: Vec<String> = ["SPEC.md", "SPEC-*.md", "smoke"].iter().map(|s| s.to_string()).collect();
        let render = |body: &str, w: &[String]| {
            let src = format!("## a\n\nSee {}\n", body);
            render_roster("delegation-kit", "delegation-kit/c.md", &src, &v, w)
        };
        for bad in [
            "(@KIT_ROOT@/SPEC.md §x).",
            "@KIT_ROOT@/SPEC-merge.md.",
            "`@KIT_ROOT@/smoke/run.sh`",
            "@KIT_ROOT@/templates/../SPEC.md",
            "@KIT_ROOT@/../README.md",
            "@KIT_ROOT@/templates/..",
            "@KIT_ROOT@/templates/...",
            "(@KIT_ROOT@/..).",
        ] {
            let e = render(bad, &withhold).err().expect("refused");
            assert_eq!(e.status(), 3, "{}", e);
            assert!(e.to_string().contains("clause 'a'") && e.to_string().contains("WITHHOLD"), "{}", e);
        }
        let e = render("(@KIT_ROOT@/SPEC.md §x).", &withhold).err().expect("refused");
        assert!(e.to_string().contains("'SPEC.md'"), "{}", e);
        let e = render("See @KIT_ROOT@/templates/..", &[]).err().expect("refused under an empty list too");
        assert!(e.to_string().contains("'templates/..'"), "{}", e);
        for ok in ["@KIT_ROOT@/templates/agent-execution.md.", "@KIT_ROOT@/templates/.", "@KIT_ROOT@/README.md..", "@KIT_ROOT@/README.md#loop", "@KIT_ROOT@/templates/SPEC.md"] {
            assert!(render(ok, &withhold).is_ok(), "{}", ok);
        }
        assert!(render("(@KIT_ROOT@/SPEC.md §x).", &[]).is_ok());
        assert!(render("@KIT_ROOT@/templates/../SPEC.md", &[]).is_err());
    }

    // spec: gate-sdk/SPEC.md §The adopt-arm contract — `--remove` renders no body, so neither an
    // empty token knob nor a withheld pointer stops it, and `--clauses` still narrows it
    #[test]
    fn a_removal_runs_under_an_empty_token_knob_and_a_withheld_pointer() {
        let knobs = crate::knobenv::lock();
        let own = "own text\n";
        let wrap = |names: &[&str]| {
            let held: String = names.iter().map(|n| format!("{0}\nx\n{1}\n", begin("gate-sdk", n), end("gate-sdk", n))).collect();
            format!("{}{}", own, held)
        };
        let (dir, targets) = scratch("remove-empty", &[("t.md", wrap(&["a", "b"]).as_str())]);
        let kit = crate::walk::child(&dir, "gate-sdk");
        let templates = crate::walk::child(&kit, "templates");
        std::fs::create_dir_all(&templates).expect("mkdir");
        let clauses = "## a\n\nRead `@GATE_SDK_PRACTICES_FILE@`.\n\n## b\n\nSee @KIT_ROOT@/SPEC.md.\n";
        std::fs::write(crate::walk::child(&templates, "clauses.md"), clauses).expect("seed");
        let file = crate::walk::child(&dir, "g.knobs");
        std::fs::write(&file, format!("GATE_SDK_CLAUSE_TARGETS[] = {}\nGATE_SDK_PRACTICES_FILE =\n", targets[0])).expect("seed");
        knobs.set_os("GATE_SDK_KNOB_FILE", file.as_os_str());
        knobs.set_os("GATE_SDK_KIT_DIRS", kit.as_os_str());
        let arm = |args: &[&str]| crate::emit::install_gate_sdk::MEMBER.arm(&owned(args));
        let install = arm(&[]);
        let unknown = arm(&["--remove", "--clauses", "zz"]);
        let first = arm(&["--remove", "--clauses", "a"]);
        let narrowed = std::fs::read_to_string(&targets[0]).expect("read");
        let rest = arm(&["--remove"]);
        let emptied = std::fs::read_to_string(&targets[0]).expect("read");
        knobs.remove("GATE_SDK_KNOB_FILE");
        knobs.remove("GATE_SDK_KIT_DIRS");
        let e = install.expect_err("an install renders, so it refuses");
        assert!(e.status() == 2 && e.to_string().contains("GATE_SDK_PRACTICES_FILE is empty"), "{}", e);
        assert_eq!(unknown.expect_err("refused").status(), 2);
        assert_eq!(first.expect("removes"), [format!("removed 1 clause block(s) from {}", targets[0])]);
        assert_eq!(narrowed, wrap(&["b"]));
        assert_eq!(rest.expect("removes"), [format!("removed 1 clause block(s) from {}", targets[0])]);
        assert_eq!(emptied.trim_end(), own.trim_end());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_token_whose_knob_resolves_empty_is_refused_at_exit_2_naming_the_knob() {
        let v = vec![("PRACTICES_FILE".to_string(), String::new()), ("TMP_DIR".to_string(), "scratch".to_string())];
        let empty = render("read @PRACTICES_FILE@ first", &v).expect_err("refused");
        assert_eq!(empty.status(), 2);
        assert!(empty.to_string().contains("PRACTICES_FILE is empty"), "{}", empty);
        assert_eq!(render("to `@TMP_DIR@/`", &v).expect("an unused empty knob refuses nothing"), "to `scratch/`");
    }

    #[test]
    fn a_trim_is_the_whole_content_and_its_reason_is_returned_empty_or_not() {
        assert_eq!(trim_reason("k", "<!-- k-clause-trim: not here -->").as_deref(), Some("not here"));
        assert_eq!(trim_reason("k", "\n<!-- k-clause-trim: -->\n").as_deref(), Some(""));
        assert_eq!(trim_reason("k", "<!-- k-clause-trim: x -->\nmore"), None);
        assert_eq!(trim_reason("k", "<!-- other-clause-trim: x -->"), None);
    }

    #[test]
    fn parity_names_each_finding_and_counts_held_blocks_and_trims() {
        let clauses = roster("c.md", "## a\n\nbody a\n\n## b\n\nbody b\n\n## c\n\nbody c\n").expect("parses");
        let text = "\
x
<!-- k:a:begin -->
body a
<!-- k:a:end -->
<!-- k:b:begin -->
<!-- k-clause-trim: elsewhere -->
<!-- k:b:end -->
<!-- k:c:begin -->
body c, edited
<!-- k:c:end -->
<!-- k:zz:begin -->
y
<!-- k:zz:end -->
";
        let (f, held, trims) = parity("k", "t.md", text, &clauses, &Vec::new(), "K_SEL");
        assert_eq!(
            f,
            ["t.md:8: clause 'c' differs from its rendering", "t.md:11: block names clause 'zz', which the clause roster lacks"]
        );
        assert_eq!((held, trims), (3, 1));
        let only_a: Selection = vec![("t.md".to_string(), vec!["a".to_string()])];
        let (f, _, _) = parity("k", "t.md", text, &clauses, &only_a, "K_SEL");
        assert_eq!(
            f,
            [
                "t.md:5: clause 'b' lies outside the target's selection in K_SEL",
                "t.md:8: clause 'c' lies outside the target's selection in K_SEL",
                "t.md:11: block names clause 'zz', which the clause roster lacks",
            ]
        );
        let a_and_absent: Selection = vec![("t.md".to_string(), vec!["a".to_string(), "absent".to_string()])];
        let (f, _, _) = parity("k", "t.md", "<!-- k:a:begin -->\nbody a\n<!-- k:a:end -->\n", &clauses, &a_and_absent, "K_SEL");
        assert_eq!(f, ["t.md: clause 'absent' is selected in K_SEL and holds no block"]);
    }

    fn abc() -> Vec<Clause> {
        roster("c.md", "## a\n\nbody a\n\n## b\n\nbody b\n\n## c\n\nbody c\n").expect("parses")
    }

    fn pairs(p: &[(&str, &str)]) -> Vec<(String, String)> {
        p.iter().map(|(k, v)| (k.to_string(), v.to_string())).collect()
    }

    // spec: gate-sdk/SPEC.md §The adopt-arm contract — a key naming no target, a clause outside the
    // roster and an empty value refuse at exit 2 naming the knob and the key
    #[test]
    fn a_bad_key_an_unknown_clause_and_an_empty_value_refuse_at_exit_2() {
        let targets = vec!["t.md".to_string(), "u.md".to_string()];
        let refused = |p: &[(&str, &str)]| selection("K_SEL", &pairs(p), "K_TARGETS", &targets, &abc()).expect_err("refused");
        for (p, want) in [
            (("v.md", "a"), "K_SEL[v.md] names no target"),
            (("t.md", "a,zz"), "K_SEL[t.md] names clause 'zz'"),
            (("t.md", ""), "K_SEL[t.md] is empty"),
            (("t.md", " , "), "K_SEL[t.md] is empty"),
        ] {
            let e = refused(&[p]);
            assert_eq!(e.status(), 2, "{}", e);
            assert!(e.to_string().contains(want), "{}", e);
        }
        let ok = selection("K_SEL", &pairs(&[("t.md", "b, a,b")]), "K_TARGETS", &targets, &abc()).expect("valid");
        assert_eq!(ok, [("t.md".to_string(), vec!["b".to_string(), "a".to_string()])]);
        assert!(takes(&ok, "u.md", "c"), "a target with no key takes every clause");
        assert!(!takes(&ok, "t.md", "c"));
    }

    fn scratch(tag: &str, files: &[(&str, &str)]) -> (crate::scratch::Scratch, Vec<String>) {
        let dir = crate::scratch::temp(format!("cw-adopt-select-{}-{}", tag, std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("mkdir");
        let targets = files
            .iter()
            .map(|(n, text)| {
                let file = dir.join(n);
                std::fs::write(&file, text).expect("seed");
                file.to_string_lossy().into_owned()
            })
            .collect();
        (dir, targets)
    }

    // spec: gate-sdk/SPEC.md §The bin/-tool contract — an adopt arm's refusal of a link gives the way out
    #[cfg(unix)]
    #[test]
    fn a_linked_target_is_refused_with_the_way_out() {
        let (dir, files) = scratch("linked", &[("t.md", "text\n")]);
        std::fs::create_dir(dir.join(".git")).expect("the repository");
        let gone = crate::walk::child(&dir, "gone-link.md");
        std::os::unix::fs::symlink("gone.md", &gone).expect("linked");
        let e = read_all(&[files[0].clone(), gone.display().to_string()]).expect_err("the link was read");
        assert!(e.to_string().contains("name the real path in the knob"), "{}", e);
    }

    // spec: gate-sdk/SPEC.md §The adopt-arm contract — two spellings of one file with differing
    // selections refuse naming both and the knob; one selection, compared as a set, is admitted
    #[test]
    fn two_spellings_of_one_file_refuse_only_where_their_selections_differ() {
        let (dir, files) = scratch("alias", &[("t.md", "text\n")]);
        let dotted = crate::walk::child(&dir, "./t.md").to_string_lossy().into_owned();
        let targets = vec![files[0].clone(), dotted.clone(), crate::walk::child(&dir, "absent.md").to_string_lossy().into_owned()];
        let check = |p: &[(&str, &str)]| {
            let sel = selection("K_SEL", &pairs(p), "K_TARGETS", &targets, &abc()).expect("valid keys");
            aliases("K_SEL", "K_TARGETS", &targets, &sel, &abc())
        };
        let e = check(&[(files[0].as_str(), "a"), (dotted.as_str(), "b")]).expect_err("refused");
        assert_eq!(e.status(), 2, "{}", e);
        for want in [files[0].as_str(), dotted.as_str(), "K_SEL", "K_TARGETS"] {
            assert!(e.to_string().contains(want), "{} lacks {}", e, want);
        }
        assert!(check(&[(files[0].as_str(), "a")]).is_err(), "a key beside no key differs");
        for p in [
            vec![(files[0].as_str(), "a,b"), (dotted.as_str(), "a,b")],
            vec![],
            vec![(files[0].as_str(), "a,b"), (dotted.as_str(), "b,a")],
            vec![(files[0].as_str(), "a,b,c")],
        ] {
            check(&p).unwrap_or_else(|e| panic!("{:?} refused: {}", p, e));
        }
        let _ = std::fs::remove_dir_all(&dir);
    }

    fn block(name: &str, content: &str) -> String {
        format!("{}\n{}\n{}\n", begin("k", name), content, end("k", name))
    }

    fn held(text: &str) -> Vec<(String, String)> {
        blocks("k", text).into_iter().map(|b| (b.name, b.content.unwrap_or_default())).collect()
    }

    fn owned(names: &[&str]) -> Vec<String> {
        names.iter().map(|n| n.to_string()).collect()
    }

    // spec: gate-sdk/SPEC.md §The adopt-arm contract — a full run writes the selection alone and
    // removes an outside-selection block and trim; a target with no key takes every clause
    #[test]
    fn a_full_run_writes_the_selection_and_removes_what_lies_outside_it() {
        let seeded = format!("own text\n{}{}", block("b", "stale b"), block("c", "<!-- k-clause-trim: not here -->"));
        let (dir, targets) = scratch("full", &[("t.md", &seeded), ("u.md", "other\n")]);
        let sel: Selection = vec![(targets[0].clone(), owned(&["a"]))];
        let w = install("k", &targets, &abc(), &owned(&["a", "b", "c"]), &sel).expect("written");
        assert_eq!((w[0].blocks, w[0].appended, w[0].removed), (1, 1, 2));
        assert_eq!((w[1].blocks, w[1].appended, w[1].removed), (3, 3, 0));
        let t = std::fs::read_to_string(&targets[0]).expect("read");
        assert!(t.starts_with("own text\n"), "{}", t);
        assert_eq!(held(&t), [("a".to_string(), "body a".to_string())]);
        let u = std::fs::read_to_string(&targets[1]).expect("read");
        assert_eq!(held(&u).iter().map(|(n, _)| n.as_str()).collect::<Vec<_>>(), ["a", "b", "c"]);
        let _ = std::fs::remove_dir_all(&dir);
    }

    // spec: gate-sdk/SPEC.md §The adopt-arm contract — `--clauses` intersects the selection, and a
    // run naming one clause leaves another clause's outside-selection block where it stands
    #[test]
    fn a_clauses_run_intersects_the_selection_and_touches_no_other_clause() {
        let seeded = format!("{}{}", block("b", "stale b"), block("c", "stale c"));
        let (dir, targets) = scratch("narrow", &[("t.md", &seeded)]);
        let sel: Selection = vec![(targets[0].clone(), owned(&["a", "b"]))];
        let w = install("k", &targets, &abc(), &owned(&["a"]), &sel).expect("written");
        assert_eq!((w[0].blocks, w[0].removed), (1, 0));
        let t = std::fs::read_to_string(&targets[0]).expect("read");
        assert_eq!(
            held(&t),
            [
                ("b".to_string(), "stale b".to_string()),
                ("c".to_string(), "stale c".to_string()),
                ("a".to_string(), "body a".to_string())
            ]
        );
        let w = install("k", &targets, &abc(), &owned(&["c"]), &sel).expect("written");
        assert_eq!((w[0].blocks, w[0].removed), (0, 1));
        let t = std::fs::read_to_string(&targets[0]).expect("read");
        assert_eq!(held(&t).iter().map(|(n, _)| n.as_str()).collect::<Vec<_>>(), ["b", "a"]);
        let _ = std::fs::remove_dir_all(&dir);
    }

    fn three_targets(tag: &str) -> (crate::scratch::Scratch, Vec<Rewrite>) {
        let dir = crate::scratch::temp(format!("cw-adopt-commit-{}-{}", tag, std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("mkdir");
        let plan = ["a.md", "b.md", "c.md"]
            .iter()
            .map(|n| {
                let file = dir.join(n);
                std::fs::write(&file, format!("{} before\n", n)).expect("seed");
                Rewrite {
                    target: n.to_string(),
                    file,
                    before: format!("{} before\n", n).into_bytes(),
                    after: format!("{} after\n", n).into_bytes(),
                }
            })
            .collect();
        (dir, plan)
    }

    fn settled(dir: &Path) -> Vec<String> {
        let left = crate::walk::find_files(dir, &["tmp"]).expect("walk");
        assert!(left.is_empty(), "a temporary was left behind: {:?}", left);
        ["a.md", "b.md", "c.md"]
            .iter()
            .map(|n| format!("{}={}", n, std::fs::read_to_string(dir.join(n)).expect("read").trim()))
            .collect()
    }

    // spec: gate-sdk/SPEC.md §The adopt-arm contract — a staging failure on a later target leaves
    // every target as it was read and no temporary behind
    #[test]
    fn a_staging_failure_writes_no_target() {
        let _knobs = crate::knobenv::lock();
        let (dir, plan) = three_targets("stage");
        let err = commit(
            &plan,
            &mut |r| {
                if r.target == "b.md" {
                    return Err("cannot write b.md.tmp: disk full".to_string());
                }
                crate::install::stage_rewrite(&r.file, &r.after)
            },
            &mut crate::install::publish,
        )
        .expect_err("refused");
        assert!(err.ends_with("no target was written"), "{}", err);
        assert_eq!(settled(&dir), ["a.md=a.md before", "b.md=b.md before", "c.md=c.md before"]);
        let _ = std::fs::remove_dir_all(&dir);
    }

    // spec: gate-sdk/SPEC.md §The adopt-arm contract — a publish failure restores the targets
    // already published and removes the temporaries still staged
    #[test]
    fn a_publish_failure_restores_the_targets_already_published() {
        let _knobs = crate::knobenv::lock();
        let (dir, plan) = three_targets("publish");
        let err = commit(&plan, &mut |r| crate::install::stage_rewrite(&r.file, &r.after), &mut |tmp, file| {
            if file.ends_with("b.md") {
                let _ = std::fs::remove_file(tmp);
                return Err(std::io::Error::other("sharing violation"));
            }
            crate::install::publish(tmp, file)
        })
        .expect_err("refused");
        assert!(err.starts_with("cannot write b.md: sharing violation"), "{}", err);
        assert!(err.ends_with("no target was left written"), "{}", err);
        assert_eq!(settled(&dir), ["a.md=a.md before", "b.md=b.md before", "c.md=c.md before"]);
        let _ = std::fs::remove_dir_all(&dir);
    }

    // spec: gate-sdk/SPEC.md §The adopt-arm contract — a clean run publishes every changed target and
    // leaves an unchanged one untouched
    #[test]
    fn a_clean_commit_publishes_every_changed_target() {
        let _knobs = crate::knobenv::lock();
        let (dir, mut plan) = three_targets("clean");
        plan[2].after = plan[2].before.clone();
        commit(&plan, &mut |r| crate::install::stage_rewrite(&r.file, &r.after), &mut crate::install::publish)
            .expect("published");
        assert_eq!(settled(&dir), ["a.md=a.md after", "b.md=b.md after", "c.md=c.md before"]);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
