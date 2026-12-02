// spec: gate-sdk/SPEC.md §The adopt-arm contract — the shared half every adopt arm and its parity
// gate ride: the clause roster, the token render, the trim, and the block reads and writes over
// `marker`
use crate::exit::Fault;
use crate::marker;
use std::path::Path;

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
// `@<KNOB>@` the declared roster names takes the knob's value, and any other is refused
pub fn render(body: &str, values: &[(String, String)]) -> Result<String, String> {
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
                    .ok_or_else(|| format!("token @{}@ names no knob the arm declares", t))?;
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

// spec: gate-sdk/SPEC.md §The adopt-arm contract — the kit's clause source, read off its kit root
pub fn source(kit: &str, rel: &str) -> Result<(String, String), Fault> {
    let root = crate::walk::kit_roots_abs()
        .map_err(Fault::refused)?
        .into_iter()
        .find(|r| r.rsplit('/').next() == Some(kit))
        .ok_or_else(|| Fault::refused(format!("the kit roots name no {} root, so the clause source cannot be found", kit)))?;
    let path = format!("{}/{}", root, rel);
    let text = std::fs::read(&path).map_err(|e| Fault::input(format!("cannot read the clause source {}: {}", path, e)))?;
    Ok((format!("{}/{}", kit, rel), String::from_utf8_lossy(&text).into_owned()))
}

// spec: gate-sdk/SPEC.md §The adopt-arm contract — the roster rendered through the arm's declared
// token knobs, the one reading the arm and the gate share
pub fn rendered(kit: &str, rel: &str, tokens: &[&str]) -> Result<Vec<Clause>, Fault> {
    let (name, text) = source(kit, rel)?;
    let mut values: Vec<(String, String)> = Vec::new();
    for t in tokens {
        values.push((t.to_string(), crate::walk::knob_scalar(t).map_err(Fault::refused)?));
    }
    let mut out = roster(&name, &text).map_err(Fault::input)?;
    for c in &mut out {
        c.body = render(&c.body, &values).map_err(|e| Fault::input(format!("{}: clause '{}': {}", name, c.name, e)))?;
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

fn read_target(path: &str) -> Result<String, Fault> {
    marker::target(path).map_err(Fault::input)?;
    if !Path::new(path).is_file() {
        return Err(Fault::input(format!("target not found: {} — the arm edits instruction surfaces and never mints one", path)));
    }
    let bytes = std::fs::read(path).map_err(|e| Fault::input(format!("cannot read {}: {}", path, e)))?;
    Ok(String::from_utf8_lossy(&bytes).into_owned())
}

// spec: gate-sdk/SPEC.md §The adopt-arm contract — all or nothing: every target is read and every
// block it would write checked well-formed before the first write
fn preflight(kit: &str, targets: &[String], names: &[String]) -> Result<Vec<String>, Fault> {
    let mut texts: Vec<String> = Vec::new();
    for t in targets {
        let text = read_target(t)?;
        for n in names {
            marker::installable(t, &begin(kit, n), &end(kit, n)).map_err(Fault::input)?;
        }
        for b in blocks(kit, &text) {
            if !names.contains(&b.name) {
                continue;
            }
            if let Some(r) = b.content.as_deref().and_then(|c| trim_reason(kit, c)) {
                if r.is_empty() {
                    return Err(Fault::input(format!(
                        "{}:{}: clause '{}' is trimmed with an empty reason — give the trim its reason",
                        t, b.line, b.name
                    )));
                }
            }
        }
        texts.push(text);
    }
    Ok(texts)
}

pub struct Written {
    pub target: String,
    pub blocks: usize,
    pub appended: usize,
    pub trims: usize,
}

// spec: gate-sdk/SPEC.md §The adopt-arm contract — each selected clause rendered fresh into its
// block, a well-formed trim carried verbatim, a missing block appended in roster order
pub fn install(kit: &str, targets: &[String], clauses: &[Clause], names: &[String]) -> Result<Vec<Written>, Fault> {
    let texts = preflight(kit, targets, names)?;
    let mut out: Vec<Written> = Vec::new();
    for (t, text) in targets.iter().zip(&texts) {
        let present = blocks(kit, text);
        let (mut appended, mut trims) = (0, 0);
        for c in clauses.iter().filter(|c| names.contains(&c.name)) {
            let held = present.iter().find(|b| b.name == c.name).and_then(|b| b.content.clone());
            let body = match held.as_deref().and_then(|h| trim_reason(kit, h).map(|_| h.trim().to_string())) {
                Some(trim) => {
                    trims += 1;
                    trim
                }
                None => c.body.clone(),
            };
            let action = marker::install_block(t, &begin(kit, &c.name), &end(kit, &c.name), &format!("{}\n", body))
                .map_err(Fault::input)?;
            if action == "appended" {
                appended += 1;
            }
        }
        out.push(Written { target: t.clone(), blocks: names.len(), appended, trims });
    }
    Ok(out)
}

// spec: gate-sdk/SPEC.md §The adopt-arm contract — `--remove`: every block of the kit, narrowed by
// the selection, through the installer's inverse; a target carrying none is a quiet no-op
pub fn remove(kit: &str, targets: &[String], names: Option<&[String]>) -> Result<Vec<(String, usize)>, Fault> {
    let mut plan: Vec<Vec<String>> = Vec::new();
    for t in targets {
        let text = read_target(t)?;
        let mut here: Vec<String> = Vec::new();
        for b in blocks(kit, &text) {
            if names.map_or(true, |n| n.contains(&b.name)) && !here.contains(&b.name) {
                here.push(b.name);
            }
        }
        for n in &here {
            marker::installable(t, &begin(kit, n), &end(kit, n)).map_err(Fault::input)?;
        }
        plan.push(here);
    }
    let mut out: Vec<(String, usize)> = Vec::new();
    for (t, here) in targets.iter().zip(plan) {
        let mut n = 0;
        for name in &here {
            if marker::uninstall_block(t, &begin(kit, name), &end(kit, name)).map_err(Fault::input)? {
                n += 1;
            }
        }
        out.push((t.clone(), n));
    }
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
// unknown clause, an empty-reason trim, an unpaired marker and a block differing from its rendering
pub fn parity(kit: &str, target: &str, text: &str, clauses: &[Clause]) -> (Vec<String>, usize, usize) {
    let mut findings: Vec<String> = Vec::new();
    let (mut held, mut trims) = (0, 0);
    for b in blocks(kit, text) {
        let at = format!("{}:{}", target, b.line);
        let Some(c) = clauses.iter().find(|c| c.name == b.name) else {
            findings.push(format!("{}: block names clause '{}', which the clause roster lacks", at, b.name));
            continue;
        };
        let Some(content) = b.content else {
            findings.push(format!("{}: clause '{}' opens a block no end marker closes", at, b.name));
            continue;
        };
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
        assert!(render("@OTHER_KNOB@", &v).expect_err("refused").contains("@OTHER_KNOB@"));
        assert_eq!(render("mail me @ noon @", &v).expect("renders"), "mail me @ noon @");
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
        let (f, held, trims) = parity("k", "t.md", text, &clauses);
        assert_eq!(
            f,
            ["t.md:8: clause 'c' differs from its rendering", "t.md:11: block names clause 'zz', which the clause roster lacks"]
        );
        assert_eq!((held, trims), (3, 1));
    }
}
