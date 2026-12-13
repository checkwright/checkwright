// spec: delegation-kit/SPEC.md §check-agent-tier-explicit — the generator of every key a
// definition's bindings determine: `model:` and a bound `effort:` from the tier binding,
// `cacheTtl:` and `autoCompactWindow:` from the context binding, and each variant's file whole
use crate::exit::Fault;
use crate::walk;
use std::path::Path;

pub const KNOBS: &[&str] = &[
    "DELEGATION_KIT_AGENT_DIR",
    "DELEGATION_KIT_TIER_MODEL",
    "DELEGATION_KIT_AGENT_CONTEXT",
    "DELEGATION_KIT_AGENT_VARIANT",
    "DELEGATION_KIT_AGENT_VARIANT_DESCRIPTION",
    "GATE_SDK_PRUNE_DIRS",
    "GATE_SDK_PRUNE_EXTRA_DIRS",
];

pub const CACHE_TTL: &str = "cacheTtl";
pub const WINDOW: &str = "autoCompactWindow";
pub const VARIANT_OF: &str = "variant-of";
const MAP: &str = "experimental";

// spec: delegation-kit/SPEC.md §The context binding — the three bindings the arm and assertion C
// read, each empty when off, and the variants' bound descriptions
pub struct Bindings {
    pub tier: Vec<String>,
    pub context: Vec<(String, String)>,
    pub variants: Vec<(String, String)>,
    pub descriptions: Vec<(String, String)>,
}

impl Bindings {
    pub fn read() -> Result<Bindings, String> {
        Ok(Bindings {
            tier: walk::knob_array("DELEGATION_KIT_TIER_MODEL")?,
            context: walk::knob_map("DELEGATION_KIT_AGENT_CONTEXT")?,
            variants: walk::knob_map("DELEGATION_KIT_AGENT_VARIANT")?,
            descriptions: walk::knob_map("DELEGATION_KIT_AGENT_VARIANT_DESCRIPTION")?,
        })
    }

    fn off(&self) -> bool {
        self.tier.is_empty() && self.context.is_empty() && self.variants.is_empty()
    }

    // spec: delegation-kit/SPEC.md §The context binding — a type's `<ttl>,<window>`, split at its
    // comma
    pub fn pair(&self, ty: &str) -> Option<(&str, &str)> {
        self.context.iter().find(|(k, _)| k == ty).and_then(|(_, v)| v.split_once(','))
    }

    fn is_variant(&self, ty: &str) -> bool {
        self.variants.iter().any(|(v, _)| v == ty)
    }

    fn description(&self, variant: &str) -> Option<&str> {
        self.descriptions.iter().find(|(k, _)| k == variant).map(|(_, v)| v.as_str())
    }
}

// spec: delegation-kit/SPEC.md §The delegation model — one definition as D5 finds it: its path,
// its text and the type it declares
pub struct Def {
    pub path: String,
    pub text: String,
    pub ty: String,
}

impl Def {
    pub fn is_variant_file(&self) -> bool {
        field(&self.text, VARIANT_OF).is_some()
    }
}

// spec: delegation-kit/SPEC.md §check-agent-tier-explicit — one file as `--write` would leave it,
// `before` none where the file does not exist yet
pub struct Planned {
    pub path: String,
    pub before: Option<String>,
    pub after: String,
}

impl Planned {
    pub fn current(&self) -> bool {
        self.before.as_deref() == Some(self.after.as_str())
    }
}

// spec: delegation-kit/SPEC.md §check-agent-tier-explicit — a field read inside the first
// frontmatter block only, the block `check-agent-tier-explicit` reads `model:` in
pub fn field(text: &str, key: &str) -> Option<String> {
    let mut lines = text.lines();
    if lines.next() != Some("---") {
        return None;
    }
    for line in lines {
        if line == "---" {
            return None;
        }
        if let Some(rest) = line.strip_prefix(key).and_then(|r| r.strip_prefix(':')) {
            return Some(rest.trim().to_string());
        }
    }
    None
}

// spec: drift-kit/SPEC.md §The cache-TTL arm — a key of the `experimental:` map: the indented block
// under an `experimental:` line with no value of its own, inside the first frontmatter block; only a
// direct child, at the indent of the map's first entry, is the map's key
pub fn experimental(text: &str, key: &str) -> Option<String> {
    let mut lines = text.lines();
    if lines.next() != Some("---") {
        return None;
    }
    let mut inside = false;
    let mut child: Option<&str> = None;
    for line in lines {
        if line == "---" {
            return None;
        }
        if line.trim().is_empty() {
            continue;
        }
        if !line.starts_with([' ', '\t']) {
            inside = line.trim_end() == "experimental:";
            child = None;
            continue;
        }
        if !inside {
            continue;
        }
        let pad = indent(line);
        if *child.get_or_insert(pad) != pad {
            continue;
        }
        if let Some(rest) = line.trim_start().strip_prefix(key).and_then(|r| r.strip_prefix(':')) {
            return Some(rest.trim().trim_matches(['"', '\'']).to_string());
        }
    }
    None
}

fn indent(l: &str) -> &str {
    &l[..l.len() - l.trim_start().len()]
}

// spec: delegation-kit/SPEC.md §The delegation model — D5's lookup over a whole agent dir: each
// definition's path, text and declared type, an absent dir holding none
pub fn definitions(dir: &str) -> Result<Vec<Def>, Fault> {
    let root = Path::new(dir);
    if !root.is_dir() {
        return Ok(Vec::new());
    }
    let mut files = walk::find_files(root, &["md"]).map_err(Fault::input)?;
    files.sort();
    files
        .iter()
        .map(|f| {
            let text = std::fs::read_to_string(f).map_err(|e| Fault::input(format!("cannot read {}: {}", f.display(), e)))?;
            let stem = f.file_stem().and_then(|s| s.to_str()).unwrap_or("");
            let ty = crate::gates::agent_tier_explicit::defined_type(&text, stem);
            Ok(Def { path: f.display().to_string(), text, ty })
        })
        .collect()
}

pub fn variant_path(dir: &str, variant: &str) -> String {
    walk::child(Path::new(dir), &format!("{}.md", variant)).display().to_string()
}

fn bare(l: &str) -> &str {
    l.trim_end_matches(['\n', '\r'])
}

fn eol(l: &str) -> &'static str {
    if l.ends_with("\r\n") {
        "\r\n"
    } else {
        "\n"
    }
}

fn is_key(l: &str, key: &str) -> bool {
    l.strip_prefix(key).is_some_and(|r| r.starts_with(':'))
}

// spec: delegation-kit/SPEC.md §check-agent-tier-explicit — the first frontmatter block's lines and
// the index of its closing line, none where the file opens no block
fn block(text: &str) -> Option<(Vec<String>, usize)> {
    let lines: Vec<String> = text.split_inclusive('\n').map(str::to_string).collect();
    if lines.first().map(|l| bare(l)) != Some("---") {
        return None;
    }
    let close = lines.iter().skip(1).position(|l| bare(l) == "---")? + 1;
    Some((lines, close))
}

// spec: delegation-kit/SPEC.md §check-agent-tier-explicit — `--write`'s rewrite of the `model:` line
// and, under a bound effort, the `effort:` line: each replaced where it stands or inserted, and no
// other byte moves, line endings included.
pub fn rewrite(text: &str, expected: &str, effort: Option<&str>) -> String {
    let Some((mut out, mut close)) = block(text) else {
        return text.to_string();
    };
    let model = if let Some(i) = (1..close).find(|i| is_key(&out[*i], "model")) {
        out[i] = format!("model: {}{}", expected, eol(&out[i]));
        Some(i)
    } else if let Some(i) = (1..close).find(|i| is_key(&out[*i], "tier")) {
        let line = format!("model: {}{}", expected, eol(&out[i]));
        out.insert(i + 1, line);
        close += 1;
        Some(i + 1)
    } else {
        None
    };
    if let Some(effort) = effort {
        if let Some(i) = (1..close).find(|i| is_key(&out[*i], "effort")) {
            out[i] = format!("effort: {}{}", effort, eol(&out[i]));
        } else if let Some(i) = model {
            let line = format!("effort: {}{}", effort, eol(&out[i]));
            out.insert(i + 1, line);
        }
    }
    out.concat()
}

// spec: delegation-kit/SPEC.md §check-agent-tier-explicit — `--write`'s context keys, `cacheTtl:`
// inside the `experimental:` map and `autoCompactWindow:` at top level, each rewritten where it
// stands or inserted, the map at its head and the rest before the block's close
pub fn contextualize(text: &str, ttl: &str, window: &str) -> String {
    let Some((mut out, mut close)) = block(text) else {
        return text.to_string();
    };
    let nl = eol(&out[0]);
    match (1..close).find(|i| bare(&out[*i]).trim_end() == format!("{}:", MAP)) {
        Some(m) => {
            let entries: Vec<usize> = (m + 1..close)
                .take_while(|j| bare(&out[*j]).trim().is_empty() || out[*j].starts_with([' ', '\t']))
                .filter(|j| !bare(&out[*j]).trim().is_empty())
                .collect();
            let pad_of = |j: usize| indent(bare(&out[j])).to_string();
            let child = entries.first().map(|j| pad_of(*j));
            let mut direct = entries.iter().copied().filter(|j| Some(pad_of(*j)) == child);
            match direct.find(|j| is_key(bare(&out[*j]).trim_start(), CACHE_TTL)) {
                Some(j) => out[j] = format!("{}{}: {}{}", pad_of(j), CACHE_TTL, ttl, eol(&out[j])),
                None => {
                    let pad = child.clone().unwrap_or_else(|| "  ".to_string());
                    let line = format!("{}{}: {}{}", pad, CACHE_TTL, ttl, eol(&out[m]));
                    out.insert(m + 1, line);
                    close += 1;
                }
            }
        }
        None => {
            out.insert(close, format!("{}:{}", MAP, nl));
            out.insert(close + 1, format!("  {}: {}{}", CACHE_TTL, ttl, nl));
            close += 2;
        }
    }
    match (1..close).find(|i| is_key(&out[*i], WINDOW)) {
        Some(i) => out[i] = format!("{}: {}{}", WINDOW, window, eol(&out[i])),
        None => out.insert(close, format!("{}: {}{}", WINDOW, window, nl)),
    }
    out.concat()
}

// spec: delegation-kit/SPEC.md §The context binding — a variant's text: the base's generation with
// `name:` set to the variant, a `variant-of:` line after it, and a bound description written where
// the base's stands or after `variant-of:`
pub fn rename(text: &str, variant: &str, base: &str, description: Option<&str>) -> String {
    let Some((mut out, mut close)) = block(text) else {
        return text.to_string();
    };
    let nl = eol(&out[0]);
    let at = match (1..close).find(|i| is_key(&out[*i], "name")) {
        Some(i) => {
            out[i] = format!("name: {}{}", variant, eol(&out[i]));
            i
        }
        None => {
            out.insert(1, format!("name: {}{}", variant, nl));
            close += 1;
            1
        }
    };
    let line = format!("{}: {}{}", VARIANT_OF, base, eol(&out[at]));
    out.insert(at + 1, line);
    close += 1;
    if let Some(text) = description {
        match (1..close).find(|i| is_key(&out[*i], "description")) {
            Some(i) => out[i] = format!("description: {}{}", text, eol(&out[i])),
            None => {
                let line = format!("description: {}{}", text, eol(&out[at + 1]));
                out.insert(at + 2, line);
            }
        }
    }
    out.concat()
}

// spec: delegation-kit/SPEC.md §check-agent-tier-explicit — one non-variant definition's generation,
// none where no binding reaches it, else the fault naming the binding it cannot resolve
pub fn own(d: &Def, b: &Bindings) -> Result<Option<String>, String> {
    let mut text = d.text.clone();
    let mut reached = false;
    if let Some(class) = field(&d.text, "tier").filter(|_| !b.tier.is_empty()) {
        let Some(model) = crate::tier::bound(&b.tier, &class) else {
            return Err(format!("tier '{}' names no bound class", class));
        };
        text = rewrite(&text, model, crate::tier::effort(&b.tier, &class));
        reached = true;
    }
    if !b.context.is_empty() {
        let Some((ttl, window)) = b.pair(&d.ty) else {
            return Err(format!("type '{}' is not named by DELEGATION_KIT_AGENT_CONTEXT", d.ty));
        };
        text = contextualize(&text, ttl, window);
        reached = true;
    }
    Ok(reached.then_some(text))
}

// spec: delegation-kit/SPEC.md §The context binding — every declared variant's file as `--write`
// writes it, each from its base's generation, beside the faults that block one
pub fn variants(dir: &str, defs: &[Def], b: &Bindings) -> (Vec<Planned>, Vec<String>) {
    let mut out = Vec::new();
    let mut faults = Vec::new();
    for (variant, base) in &b.variants {
        let path = variant_path(dir, variant);
        let found = defs.iter().find(|d| d.ty == *base && !d.is_variant_file());
        if b.is_variant(base) || defs.iter().any(|d| d.ty == *base && d.is_variant_file()) {
            faults.push(format!("variant '{}': base '{}' is itself a variant", variant, base));
            continue;
        }
        let Some(base_def) = found else {
            faults.push(format!("variant '{}': base '{}' names no definition", variant, base));
            continue;
        };
        let generated = match own(base_def, b) {
            Ok(t) => t.unwrap_or_else(|| base_def.text.clone()),
            Err(_) => continue,
        };
        let mut after = rename(&generated, variant, base, b.description(variant));
        if !b.context.is_empty() {
            let Some((ttl, window)) = b.pair(variant) else {
                faults.push(format!("{}: type '{}' is not named by DELEGATION_KIT_AGENT_CONTEXT", path, variant));
                continue;
            };
            after = contextualize(&after, ttl, window);
        }
        let before = defs.iter().find(|d| d.path == path).map(|d| d.text.clone());
        out.push(Planned { path, before, after });
    }
    (out, faults)
}

// spec: delegation-kit/SPEC.md §check-agent-tier-explicit — every file a binding reaches, resolved
// before anything is written, else every fault the arm's exit 2 names
pub fn plan(dir: &str, b: &Bindings) -> Result<Vec<Planned>, Fault> {
    let defs = definitions(dir)?;
    let taken: Vec<String> = b.variants.iter().map(|(v, _)| variant_path(dir, v)).collect();
    let mut out = Vec::new();
    let mut faults = Vec::new();
    for d in defs.iter().filter(|d| !d.is_variant_file()) {
        if taken.contains(&d.path) {
            faults.push(format!("{}: holds a definition with no {}: line, so no variant is written there", d.path, VARIANT_OF));
            continue;
        }
        match own(d, b) {
            Ok(Some(after)) => out.push(Planned { path: d.path.clone(), before: Some(d.text.clone()), after }),
            Ok(None) => {}
            Err(e) => faults.push(format!("{}: {}", d.path, e)),
        }
    }
    let (planned, variant_faults) = variants(dir, &defs, b);
    faults.extend(variant_faults);
    if !faults.is_empty() {
        return Err(Fault::refused(format!(
            "{}\n  help: bind each class in DELEGATION_KIT_TIER_MODEL and each type in DELEGATION_KIT_AGENT_CONTEXT, point each DELEGATION_KIT_AGENT_VARIANT at a definition that is no variant, and move a definition off a variant's path",
            faults.join("\n")
        )));
    }
    out.extend(planned);
    Ok(out)
}

pub fn emit(args: &[String]) -> Result<String, Fault> {
    let write = args.iter().any(|a| a == "--write");
    let b = Bindings::read().map_err(Fault::refused)?;
    let dir = walk::knob_scalar("DELEGATION_KIT_AGENT_DIR").map_err(Fault::refused)?;
    generate(dir.trim_end_matches('/'), &b, write)
}

// spec: delegation-kit/SPEC.md §check-agent-tier-explicit — all three bindings empty is off:
// nothing is read or written
fn generate(dir: &str, b: &Bindings, write: bool) -> Result<String, Fault> {
    if b.off() {
        return Ok("binding off\n".to_string());
    }
    report(&plan(dir, b)?, write)
}

// spec: delegation-kit/SPEC.md §check-agent-tier-explicit — the fields that move, `<key>: <current|->
// -> <expected>` joined by `, `, a variant whose fields hold and whose body does not reading `body`
pub fn moves(before: &str, after: &str) -> String {
    let read = |t: &str, k: &str| if k == CACHE_TTL { experimental(t, k) } else { field(t, k) };
    let mut out: Vec<String> = Vec::new();
    for k in ["name", VARIANT_OF, "model", "effort", CACHE_TTL, WINDOW] {
        let (was, will) = (read(before, k), read(after, k));
        if was != will {
            out.push(format!("{}: {} -> {}", k, was.as_deref().unwrap_or("-"), will.as_deref().unwrap_or("-")));
        }
    }
    if out.is_empty() {
        out.push("body: stale -> regenerated".to_string());
    }
    out.join(", ")
}

fn report(planned: &[Planned], write: bool) -> Result<String, Fault> {
    let mut out = String::new();
    for p in planned {
        if p.current() {
            out.push_str(&format!("{}: current\n", p.path));
        } else {
            out.push_str(&format!("{}: {}\n", p.path, moves(p.before.as_deref().unwrap_or(""), &p.after)));
        }
    }
    if write {
        for p in planned.iter().filter(|p| !p.current()) {
            std::fs::write(&p.path, &p.after).map_err(|e| Fault::tool(format!("cannot write {}: {}", p.path, e)))?;
        }
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn scratch(tag: &str) -> String {
        let dir = std::env::temp_dir().join(format!("checkwright-agent-tiers.{}.{}", tag, std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("the scratch agent dir must be creatable");
        dir.display().to_string()
    }

    fn tiers(tier: &[&str]) -> Bindings {
        Bindings {
            tier: tier.iter().map(|s| s.to_string()).collect(),
            context: Vec::new(),
            variants: Vec::new(),
            descriptions: Vec::new(),
        }
    }

    fn binding() -> Bindings {
        tiers(&["judgment=big", "mechanical=small"])
    }

    fn pairs(v: &[(&str, &str)]) -> Vec<(String, String)> {
        v.iter().map(|(a, b)| (a.to_string(), b.to_string())).collect()
    }

    // spec: delegation-kit/SPEC.md §check-agent-tier-explicit — the rewrite replaces a stale model,
    // inserts a missing one after tier:, and moves no other byte
    #[test]
    fn the_rewrite_touches_the_model_line_alone() {
        let stale = "---\nname: a\ntier: judgment\nmodel: small\n---\nbody model: x\n";
        assert_eq!(rewrite(stale, "big", None), "---\nname: a\ntier: judgment\nmodel: big\n---\nbody model: x\n");
        let missing = "---\nname: a\ntier: judgment\ndescription: d\n---\n";
        assert_eq!(rewrite(missing, "big", None), "---\nname: a\ntier: judgment\nmodel: big\ndescription: d\n---\n");
        let crlf = "---\r\ntier: judgment\r\nmodel: small\r\n---\r\n";
        assert_eq!(rewrite(crlf, "big", None), "---\r\ntier: judgment\r\nmodel: big\r\n---\r\n");
        assert_eq!(rewrite("no frontmatter\n", "big", None), "no frontmatter\n");
    }

    // spec: delegation-kit/SPEC.md §check-agent-tier-explicit — a bound effort replaces the effort
    // line where it stands, is inserted after model: where none exists, and an unbound one leaves
    // the line as written
    #[test]
    fn the_rewrite_holds_the_effort_line_where_the_class_binds_one() {
        let _knobs = crate::knobenv::lock();
        let deep = Some("deep");
        let stale = "---\ntier: judgment\nmodel: big\neffort: low\n---\nbody effort: x\n";
        assert_eq!(rewrite(stale, "big", deep), "---\ntier: judgment\nmodel: big\neffort: deep\n---\nbody effort: x\n");
        let apart = "---\neffort: low\ntier: judgment\nmodel: big\n---\n";
        assert_eq!(rewrite(apart, "big", deep), "---\neffort: deep\ntier: judgment\nmodel: big\n---\n");
        let missing = "---\ntier: judgment\nmodel: small\nname: a\n---\n";
        assert_eq!(rewrite(missing, "big", deep), "---\ntier: judgment\nmodel: big\neffort: deep\nname: a\n---\n");
        let bare = "---\r\ntier: judgment\r\n---\r\n";
        assert_eq!(rewrite(bare, "big", deep), "---\r\ntier: judgment\r\nmodel: big\r\neffort: deep\r\n---\r\n");
        assert_eq!(rewrite(stale, "big", None), stale, "an unbound effort leaves the line as written");
        assert_eq!(rewrite(&rewrite(missing, "big", deep), "big", deep), rewrite(missing, "big", deep));
        let dir = scratch("effort");
        std::fs::write(format!("{}/a.md", dir), missing).unwrap();
        std::fs::write(format!("{}/b.md", dir), "---\ntier: mechanical\nmodel: small\neffort: any\n---\n").unwrap();
        let defs = plan(&dir, &tiers(&["judgment=big,deep", "mechanical=small"])).expect("a plan");
        let bare = report(&defs, false).expect("the bare report");
        assert!(bare.contains(&format!("{}/a.md: model: small -> big, effort: - -> deep\n", dir)), "{}", bare);
        assert!(bare.contains(&format!("{}/b.md: current\n", dir)), "{}", bare);
        let _ = std::fs::remove_dir_all(&dir);
    }

    // spec: delegation-kit/SPEC.md §check-agent-tier-explicit — the bare report's two line shapes,
    // `--write` leaving the current definition's bytes alone, and an untiered definition left out
    #[test]
    fn the_report_and_the_write_agree() {
        let _knobs = crate::knobenv::lock();
        let dir = scratch("write");
        std::fs::write(format!("{}/a.md", dir), "---\ntier: judgment\nmodel: small\n---\n").unwrap();
        std::fs::write(format!("{}/b.md", dir), "---\ntier: mechanical\nmodel: small\n---\n").unwrap();
        std::fs::write(format!("{}/c.md", dir), "---\nmodel: inherit\n---\n").unwrap();
        let defs = plan(&dir, &binding()).expect("a bound plan resolves");
        assert_eq!(defs.len(), 2, "the untiered definition is left out");
        let bare = report(&defs, false).expect("the bare report");
        assert!(bare.contains(&format!("{}/a.md: model: small -> big\n", dir)), "{}", bare);
        assert!(bare.contains(&format!("{}/b.md: current\n", dir)), "{}", bare);
        assert_eq!(std::fs::read_to_string(format!("{}/a.md", dir)).unwrap(), "---\ntier: judgment\nmodel: small\n---\n");
        report(&defs, true).expect("the write");
        assert_eq!(std::fs::read_to_string(format!("{}/a.md", dir)).unwrap(), "---\ntier: judgment\nmodel: big\n---\n");
        assert_eq!(std::fs::read_to_string(format!("{}/c.md", dir)).unwrap(), "---\nmodel: inherit\n---\n");
        let again = plan(&dir, &binding()).expect("a second plan");
        assert!(again.iter().all(Planned::current), "the write is idempotent");
        let stale = "---\ntier: judgment\nmodel: small\n---\n";
        std::fs::write(format!("{}/a.md", dir), stale).unwrap();
        assert_eq!(generate(&dir, &tiers(&[]), true).expect("an empty binding"), "binding off\n");
        assert_eq!(std::fs::read_to_string(format!("{}/a.md", dir)).unwrap(), stale, "an empty binding writes nothing");
        let _ = std::fs::remove_dir_all(&dir);
    }

    // spec: delegation-kit/SPEC.md §check-agent-tier-explicit — an unbound class leaves the tree
    // untouched and names the definition
    #[test]
    fn an_unbound_class_writes_nothing() {
        let _knobs = crate::knobenv::lock();
        let dir = scratch("unbound");
        let stale = "---\ntier: judgment\nmodel: small\n---\n";
        std::fs::write(format!("{}/a.md", dir), stale).unwrap();
        std::fs::write(format!("{}/z.md", dir), "---\ntier: routing\n---\n").unwrap();
        let err = plan(&dir, &binding()).err().expect("an unbound class refuses");
        assert!(err.contains("z.md: tier 'routing' names no bound class"), "{}", err);
        assert_eq!(err.status(), 2);
        assert_eq!(std::fs::read_to_string(format!("{}/a.md", dir)).unwrap(), stale);
        let _ = std::fs::remove_dir_all(&dir);
    }

    // spec: delegation-kit/SPEC.md §check-agent-tier-explicit — the field is read inside the first
    // frontmatter block and nowhere past its close
    #[test]
    fn a_field_is_read_inside_the_first_block_only() {
        assert_eq!(field("---\ntier: judgment\n---\n", "tier").as_deref(), Some("judgment"));
        assert_eq!(field("---\n---\ntier: judgment\n", "tier"), None);
        assert_eq!(field("---\ntiers: x\n---\n", "tier"), None);
        assert_eq!(field("tier: judgment\n", "tier"), None);
    }

    #[test]
    fn an_experimental_key_is_read_inside_its_map_only() {
        let text = "---\nname: a\nexperimental:\n  cacheTtl: 1h\n\n  other: x\nmodel: big\n---\n";
        assert_eq!(experimental(text, "cacheTtl").as_deref(), Some("1h"));
        assert_eq!(experimental(text, "other").as_deref(), Some("x"));
        assert_eq!(experimental("---\nexperimental:\n  cacheTtl: \"5m\"\n---\n", "cacheTtl").as_deref(), Some("5m"));
        assert_eq!(experimental("---\ncacheTtl: 1h\n---\n", "cacheTtl"), None);
        assert_eq!(experimental("---\nother:\n  cacheTtl: 1h\n---\n", "cacheTtl"), None);
        assert_eq!(experimental("---\nexperimental: {}\n  cacheTtl: 1h\n---\n", "cacheTtl"), None);
        assert_eq!(experimental("---\n---\nexperimental:\n  cacheTtl: 1h\n", "cacheTtl"), None);
        assert_eq!(experimental("---\nexperimental:\n  nested:\n    cacheTtl: 1h\n---\n", "cacheTtl"), None);
        assert_eq!(
            experimental("---\nexperimental:\n  nested:\n    cacheTtl: 1h\n  cacheTtl: 5m\n---\n", "cacheTtl").as_deref(),
            Some("5m")
        );
    }

    // spec: delegation-kit/SPEC.md §The context binding — the rewrite takes the map's direct children
    // only: a nested `cacheTtl:` is left, and the map's own key inserted at the children's indent
    #[test]
    fn a_nested_cache_ttl_is_not_the_maps_key() {
        let nested = "---\nexperimental:\n  nested:\n    cacheTtl: 1h\nautoCompactWindow: 7\n---\n";
        let written = contextualize(nested, "5m", "7");
        assert_eq!(written, "---\nexperimental:\n  cacheTtl: 5m\n  nested:\n    cacheTtl: 1h\nautoCompactWindow: 7\n---\n");
        assert_eq!(experimental(&written, CACHE_TTL).as_deref(), Some("5m"));
        assert_eq!(contextualize(&written, "5m", "7"), written);
    }

    // spec: delegation-kit/SPEC.md §check-agent-tier-explicit — the map inserted before the close
    // where absent, its key inserted or rewritten where present, the window rewritten where it stands
    // or inserted before the close, line endings kept, and the write idempotent
    #[test]
    fn the_context_keys_are_inserted_or_rewritten_in_place() {
        let absent = "---\nname: a\nmodel: big\n---\nbody\n";
        let written = "---\nname: a\nmodel: big\nexperimental:\n  cacheTtl: 5m\nautoCompactWindow: 200000\n---\nbody\n";
        assert_eq!(contextualize(absent, "5m", "200000"), written);
        assert_eq!(contextualize(written, "5m", "200000"), written);
        let stale = "---\nexperimental:\n    other: x\n    cacheTtl: 1h\nautoCompactWindow: 9\nname: a\n---\n";
        assert_eq!(
            contextualize(stale, "5m", "200000"),
            "---\nexperimental:\n    other: x\n    cacheTtl: 5m\nautoCompactWindow: 200000\nname: a\n---\n"
        );
        let other = "---\nexperimental:\n    other: x\nname: a\n---\n";
        assert_eq!(
            contextualize(other, "1h", "7"),
            "---\nexperimental:\n    cacheTtl: 1h\n    other: x\nname: a\nautoCompactWindow: 7\n---\n"
        );
        let crlf = "---\r\nname: a\r\n---\r\n";
        assert_eq!(contextualize(crlf, "1h", "7"), "---\r\nname: a\r\nexperimental:\r\n  cacheTtl: 1h\r\nautoCompactWindow: 7\r\n---\r\n");
        assert_eq!(contextualize("no frontmatter\n", "1h", "7"), "no frontmatter\n");
        assert_eq!(experimental(&contextualize(absent, "1h", "7"), CACHE_TTL).as_deref(), Some("1h"));
    }

    // spec: delegation-kit/SPEC.md §The context binding — a variant is its base's generation renamed,
    // `variant-of:` after `name:`, with its own pair; its base's edit reaches it at the next write
    #[test]
    fn a_variant_is_generated_whole_from_its_base() {
        let _knobs = crate::knobenv::lock();
        let dir = scratch("variant");
        std::fs::write(format!("{}/base.md", dir), "---\nname: base\ntier: judgment\nmodel: small\n---\nbody\n").unwrap();
        let b = Bindings {
            tier: vec!["judgment=big".to_string()],
            context: pairs(&[("base", "5m,100"), ("closing", "1h,100")]),
            variants: pairs(&[("closing", "base")]),
            descriptions: Vec::new(),
        };
        let planned = plan(&dir, &b).expect("a plan");
        let bare = report(&planned, false).expect("the bare report");
        assert!(
            bare.contains(&format!("{}/closing.md: name: - -> closing, variant-of: - -> base, model: - -> big, cacheTtl: - -> 1h, autoCompactWindow: - -> 100\n", dir)),
            "{}",
            bare
        );
        report(&planned, true).expect("the write");
        assert_eq!(
            std::fs::read_to_string(format!("{}/closing.md", dir)).unwrap(),
            "---\nname: closing\nvariant-of: base\ntier: judgment\nmodel: big\nexperimental:\n  cacheTtl: 1h\nautoCompactWindow: 100\n---\nbody\n"
        );
        assert!(plan(&dir, &b).expect("a second plan").iter().all(Planned::current), "the write is idempotent");
        std::fs::write(format!("{}/base.md", dir), "---\nname: base\ntier: judgment\nmodel: big\nexperimental:\n  cacheTtl: 5m\nautoCompactWindow: 100\n---\nnew body\n").unwrap();
        let moved = report(&plan(&dir, &b).expect("a plan"), false).expect("the report");
        assert!(moved.contains(&format!("{}/closing.md: body: stale -> regenerated\n", dir)), "{}", moved);
        let _ = std::fs::remove_dir_all(&dir);
    }

    // spec: delegation-kit/SPEC.md §check-agent-tier-explicit — the arm's new refusals: an unnamed
    // type, a base naming no definition, a base that is a variant, and a variant path holding a
    // definition of its own, each leaving the tree untouched
    #[test]
    fn the_context_and_variant_faults_write_nothing() {
        let _knobs = crate::knobenv::lock();
        let dir = scratch("faults");
        let own = "---\nname: closing\nmodel: inherit\n---\n";
        std::fs::write(format!("{}/base.md", dir), "---\nname: base\nmodel: inherit\n---\n").unwrap();
        std::fs::write(format!("{}/closing.md", dir), own).unwrap();
        std::fs::write(format!("{}/loose.md", dir), "---\nname: loose\nmodel: inherit\n---\n").unwrap();
        let b = Bindings {
            tier: Vec::new(),
            context: pairs(&[("base", "5m,1"), ("closing", "5m,1"), ("orphan", "5m,1")]),
            variants: pairs(&[("closing", "base"), ("orphan", "nowhere"), ("chained", "closing")]),
            descriptions: Vec::new(),
        };
        let err = plan(&dir, &b).err().expect("the faults refuse");
        assert_eq!(err.status(), 2);
        for want in [
            "loose.md: type 'loose' is not named by DELEGATION_KIT_AGENT_CONTEXT",
            "closing.md: holds a definition with no variant-of: line",
            "variant 'orphan': base 'nowhere' names no definition",
            "variant 'chained': base 'closing' is itself a variant",
        ] {
            assert!(err.contains(want), "{} missing from {}", want, err);
        }
        assert_eq!(std::fs::read_to_string(format!("{}/closing.md", dir)).unwrap(), own);
        let _ = std::fs::remove_dir_all(&dir);
    }

    // spec: delegation-kit/SPEC.md §The context binding — a bound description replaces the base's
    // line where it stands, is inserted after `variant-of:` where the base has none, and an unbound
    // variant keeps its base's line
    #[test]
    fn a_bound_description_is_the_variants_own_line() {
        let based = "---\nname: base\ndescription: the base's role\nmodel: inherit\n---\nbody\n";
        assert_eq!(
            rename(based, "long", "base", Some("the long role")),
            "---\nname: long\nvariant-of: base\ndescription: the long role\nmodel: inherit\n---\nbody\n"
        );
        assert_eq!(
            rename(based, "long", "base", None),
            "---\nname: long\nvariant-of: base\ndescription: the base's role\nmodel: inherit\n---\nbody\n"
        );
        let bare = "---\r\nmodel: inherit\r\n---\r\nbody description: x\r\n";
        assert_eq!(
            rename(bare, "long", "base", Some("the long role")),
            "---\r\nname: long\r\nvariant-of: base\r\ndescription: the long role\r\nmodel: inherit\r\n---\r\nbody description: x\r\n"
        );
        let late = "---\nname: base\nmodel: inherit\ndescription: d\n---\n";
        assert_eq!(
            rename(late, "long", "base", Some("e")),
            "---\nname: long\nvariant-of: base\nmodel: inherit\ndescription: e\n---\n"
        );
    }
}
