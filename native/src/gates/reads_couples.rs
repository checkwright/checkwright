// spec: gate-sdk/SPEC.md §check-reads-couples — every statically resolvable recursive walk in a
// registered gate has its tracked read set covered by the gate's expanded couples; the
// undecidable remainder is skipped-and-counted
use crate::exit::Fault;
use crate::gates;
use crate::walk;
use std::path::Path;

pub fn run(args: &[String]) -> i32 {
    match rule(args) {
        Ok(rc) => rc,
        Err(e) => {
            eprintln!("check-reads-couples: {}", e);
            e.status()
        }
    }
}

fn lstrip(s: &str) -> &str {
    s.trim_start_matches([' ', '\t'])
}

// spec: gate-sdk/SPEC.md §check-reads-couples — one record per command-position recursive walk. A
// leading-comment or trailing marker sets the exempt flag, and a trailing one excuses only its own
// line rather than the next walk.
struct Walk {
    lno: usize,
    prune: bool,
    exempt: bool,
    raw: String,
}

fn command_position(line: &str, cmd: &str) -> bool {
    let b = line.as_bytes();
    let c = cmd.as_bytes();
    let mut i = 0usize;
    while i + c.len() < b.len() {
        let opener = i == 0 || matches!(b[i - 1], b'|' | b'&' | b';' | b'(' | b'{' | b'`');
        if !opener {
            i += 1;
            continue;
        }
        let mut j = i;
        while j < b.len() && (b[j] == b' ' || b[j] == b'\t') {
            j += 1;
        }
        if b[j..].starts_with(c)
            && j + c.len() < b.len()
            && (b[j + c.len()] == b' ' || b[j + c.len()] == b'\t')
        {
            return true;
        }
        i += 1;
    }
    false
}

fn extract_walks(text: &str) -> Vec<Walk> {
    let mut out = Vec::new();
    let mut prevmarker = false;
    for (idx, line) in text.lines().enumerate() {
        if lstrip(line).starts_with('#') {
            prevmarker = line.contains("reads-couples-exempt:");
            continue;
        }
        let prune = if command_position(line, "gate_find") {
            true
        } else if command_position(line, "find") {
            false
        } else {
            prevmarker = false;
            continue;
        };
        out.push(Walk {
            lno: idx + 1,
            prune,
            exempt: prevmarker || line.contains("reads-couples-exempt:"),
            raw: line.to_string(),
        });
        prevmarker = false;
    }
    out
}

// spec: gate-sdk/SPEC.md §check-reads-couples — the resolvable-root class; the three token shapes
// the shell parser resolves, and `None` for the undecidable remainder
fn resolve_root(cmd: &str, line: &str, src: &str) -> Option<String> {
    let needle = format!("{} ", cmd);
    let at = line.find(&needle)?;
    let rest = &line[at + needle.len()..];
    let tok = rest.split([' ', '\t']).next().unwrap_or("");
    if tok.len() >= 2 && tok.starts_with('"') && tok.ends_with('"') && !tok.contains('$') {
        let t = tok[1..tok.len() - 1]
            .trim_start_matches("./")
            .trim_end_matches('/');
        return Some(if t.is_empty() { ".".to_string() } else { t.to_string() });
    }
    if let Some(sub) = tok.strip_prefix("\"$KIT\"") {
        let sub = sub.trim_start_matches('/').trim_end_matches('/');
        let d1 = src.rsplit_once('/').map(|(a, _)| a).unwrap_or(src);
        let kit = d1.rsplit_once('/').map(|(a, _)| a).unwrap_or(d1);
        return Some(if sub.is_empty() {
            kit.to_string()
        } else {
            format!("{}/{}", kit, sub)
        });
    }
    if let Some(sub) = tok.strip_prefix("\"$REPO_ROOT\"") {
        let sub = sub.trim_start_matches('/').trim_end_matches('/');
        return Some(if sub.is_empty() {
            ".".to_string()
        } else {
            sub.to_string()
        });
    }
    None
}

// spec: gate-sdk/SPEC.md §check-reads-couples — the literal `-name <pat>` primary when one is
// extractable from the same invocation; a variable pattern is not
fn name_pattern(line: &str) -> String {
    if let Some(p) = quoted_after_name(line, '\'') {
        return p;
    }
    if let Some(p) = quoted_after_name(line, '"') {
        return if p.contains('$') { String::new() } else { p };
    }
    String::new()
}

fn quoted_after_name(line: &str, q: char) -> Option<String> {
    let b = line.as_bytes();
    let mut i = 0usize;
    while i + 6 <= b.len() {
        if !line[i..].starts_with("-name") {
            i += 1;
            continue;
        }
        let mut j = i + 5;
        let ws = j;
        while j < b.len() && (b[j] == b' ' || b[j] == b'\t') {
            j += 1;
        }
        if j == ws || j >= b.len() || b[j] != q as u8 {
            i += 1;
            continue;
        }
        let close = b[j + 1..].iter().position(|&c| c == q as u8)?;
        return Some(line[j + 1..j + 1 + close].to_string());
    }
    None
}

// spec: gate-sdk/SPEC.md §check-reads-couples — a declared root's filter, resolved: the field
// omitted is a *positive* declaration of an unfiltered walk, and a resolved-empty pattern set
// selects nothing rather than everything
enum Filter {
    Unfiltered,
    Patterns(Kind, Vec<String>),
}

// spec: gate-sdk/SPEC.md §check-reads-couples — the three matching disciplines the crate's walk entry
// points take, which is what the field's kind prefix names. No fourth, because there is no fourth
// entry-point shape for one to stand for.
enum Kind {
    Glob,
    Name,
    Ext,
}

// spec: gate-sdk/SPEC.md §check-reads-couples — one filter token put to a file exactly as the walker
// the kind names puts it: `glob_files`' root-relative component match, `find_named`/`-name`'s
// basename match, or `find_files`' extension test; a `name:` token carrying `/` is put as a glob
fn filter_token_selects(kind: &Kind, tok: &str, root: &str, path: &str) -> bool {
    match kind {
        Kind::Ext => path.contains('.') && path.rsplit('.').next() == Some(tok),
        Kind::Name if !tok.contains('/') => {
            walk::pattern_match(tok, path.rsplit('/').next().unwrap_or(path))
        }
        Kind::Name | Kind::Glob => {
            let rel = match root {
                "." => path,
                r => walk::rel_under(r, path).unwrap_or(path),
            };
            walk::dir_glob_match(tok, rel)
        }
    }
}

// spec: gate-sdk/SPEC.md §check-reads-couples — the declared filter field resolved to its patterns:
// omitted is unfiltered, `lit:<list>` is the kit's own literal, and a knob name is that knob's
// members. An unsatisfied `else:` guard resolves to `None` — a walk this tree does not take.
fn resolve_filter(
    gname: &str,
    root: &str,
    spec: &str,
) -> Result<Option<(Filter, String)>, String> {
    if spec.is_empty() {
        return Ok(Some((
            Filter::Unfiltered,
            format!("declared read root '{}', unfiltered (--reads)", root),
        )));
    }
    // spec: gate-sdk/SPEC.md §check-reads-couples — the guard is evaluated against the *resolved*
    // selector, so which branch a consumer takes is read at run time and no descriptor carries it
    if let (Some(sel), _) = gates::filter_guard(spec) {
        let raw = crate::knobs::wire(sel).map_err(|e| {
            format!(
                "{} declares read root '{}' guarded by knob {}, which could not be resolved ({}) — \
                 the branch could not be decided; treating as failure (not clean)",
                gname, root, sel, e
            )
        })?;
        if !raw.is_empty() {
            return Ok(None);
        }
    }
    let rest = gates::filter_guard(spec).1;
    // spec: gate-sdk/SPEC.md §check-reads-couples — a field carrying no kind prefix is a basename
    // pattern, the meaning the field had before the prefix existed
    let kind = match rest.split_once(':').map(|(k, _)| k) {
        Some("glob") => Kind::Glob,
        Some("ext") => Kind::Ext,
        _ => Kind::Name,
    };
    let Some(knob) = gates::filter_knob(spec) else {
        let list = gates::filter_source(spec).trim_start_matches("lit:");
        let pats: Vec<String> =
            list.split(',').filter(|p| !p.is_empty()).map(String::from).collect();
        return Ok(Some((
            Filter::Patterns(kind, pats),
            format!(
                "declared read root '{}' filtered by the kit literal '{}' (--reads)",
                root, list
            ),
        )));
    };
    // spec: gate-sdk/SPEC.md §Fail-closed contract — a named knob that does not resolve is exit 2,
    // never an empty filter silently widening the demand to the whole root: "cannot resolve", "no
    // filter" and "resolved empty" must not share a verdict
    let raw = crate::knobs::wire(knob).map_err(|e| {
        format!(
            "{} declares read root '{}' filtered by knob {}, which could not be resolved ({}) — \
             the coverage assertion could not run; treating as failure (not clean)",
            gname, root, knob, e
        )
    })?;
    let unresolved = |e: String| {
        format!(
            "{} declares read root '{}' filtered by {}, which could not be resolved ({}) — the \
             coverage assertion could not run; treating as failure (not clean)",
            gname,
            root,
            gates::filter_reference(spec).unwrap_or(knob),
            e
        )
    };
    // spec: gate-sdk/SPEC.md §check-reads-couples — a packed knob is reached through a declared
    // field, read by the knob's one parser, and never whole
    if let (_, Some(field)) = crate::knobs::reference(gates::filter_reference(spec).unwrap_or(knob)) {
        let pats = crate::knobs::project(knob, field).map_err(unresolved)?;
        return Ok(Some((
            Filter::Patterns(kind, pats.clone()),
            format!(
                "declared read root '{}' filtered by {}.{}='{}' (--reads)",
                root,
                knob,
                field,
                pats.join(",")
            ),
        )));
    }
    crate::knobs::refuse_whole_packed(knob).map_err(unresolved)?;
    let mut pats: Vec<String> = Vec::new();
    if !raw.is_empty() {
        let els: Vec<&str> = raw.split('\t').collect();
        // spec: gate-sdk/SPEC.md §lib/gate.sh — the serialization's own discriminator for a keyed knob:
        // every element is `<key>=<value>`, and it is the value that bounds the walk
        let keyed = els.iter().all(|e| e.contains('='));
        for e in els {
            let v = if keyed { e.split_once('=').map(|(_, v)| v).unwrap_or(e) } else { e };
            pats.extend(v.split_whitespace().map(String::from));
        }
    }
    Ok(Some((
        Filter::Patterns(kind, pats),
        format!(
            "declared read root '{}' filtered by {}='{}' (--reads)",
            root, knob, raw
        ),
    )))
}

// spec: gate-sdk/SPEC.md §check-reads-couples — a member's declared prune field, each member a
// literal or a knob-path token resolved verbatim through the one resolver
pub(crate) fn declared_prune(pspec: &str) -> Result<Vec<String>, String> {
    let mut out: Vec<String> = Vec::new();
    for g in pspec.split(',').filter(|g| !g.is_empty()) {
        out.extend(crate::registry::knob_paths(g)?);
    }
    Ok(out)
}

// spec: gate-sdk/SPEC.md §check-reads-couples — a tracked file sits under a declared prune when any
// of its ancestor directories matches a prune glob, which is the same test the walk applies while
// descending (`walk::dir_prune_matches`), read against the path instead of the directory
fn under_declared_prune(root: &str, path: &str, prune_globs: &[String]) -> bool {
    let rel = match root {
        "." => path,
        r => walk::rel_under(r, path).unwrap_or(path),
    };
    let comps: Vec<&str> = rel.split('/').collect();
    (1..comps.len()).any(|n| {
        let dir = comps[..n].join("/");
        prune_globs.iter().any(|g| walk::dir_glob_match(g, &dir))
    })
}

// spec: gate-sdk/SPEC.md §check-reads-couples — a reported root is filtered by the prune its
// substrate's walk reads: a `.sh` member's `gate_find` the names alone, a `.gate` member's both halves
struct Ctx {
    names: walk::Prune,
    full: walk::Prune,
    findings: Vec<String>,
}

impl Ctx {
    fn new(full: walk::Prune) -> Ctx {
        Ctx { names: full.names_only(), full, findings: Vec::new() }
    }
}

#[derive(Clone, Copy)]
enum Pruned {
    Not,
    Names,
    Full,
}

// spec: gate-sdk/SPEC.md §check-reads-couples — one root's demand: what it selects and what the
// member's expanded couples offer against it
struct Demand<'a> {
    root: &'a str,
    prune: Pruned,
    filter: &'a Filter,
    declared_prune: &'a [String],
    gname: &'a str,
    where_: &'a str,
    globs: &'a [String],
    couples: &'a str,
}

impl Ctx {
    // spec: gate-sdk/SPEC.md §check-reads-couples — the per-root coverage assertion, shared by both
    // substrates: a root the parse resolved and a root the registry reported land here identically
    fn cover_root(&mut self, d: &Demand) -> Result<(), String> {
        let listing = tracked_under(None, d.root)?;
        self.cover_listing(d, &listing);
        Ok(())
    }

    fn cover_listing(&mut self, d: &Demand, listed: &[String]) {
        let (root, prune, gname, where_, globs, couples) =
            (d.root, d.prune, d.gname, d.where_, d.globs, d.couples);
        for f in listed.iter().map(String::as_str) {
            let pruned = match prune {
                Pruned::Not => false,
                Pruned::Names => walk::path_pruned(f, &self.names),
                Pruned::Full => walk::path_pruned(f, &self.full),
            };
            if pruned {
                continue;
            }
            // spec: gate-sdk/SPEC.md §check-reads-couples — a file under a declared-pruned directory
            // is one the walk never reached, so it is not part of the demand
            if !d.declared_prune.is_empty() && under_declared_prune(root, f, d.declared_prune) {
                continue;
            }
            if let Filter::Patterns(kind, pats) = d.filter {
                if !pats.iter().any(|t| filter_token_selects(kind, t, root, f)) {
                    continue;
                }
            }
            if globs.iter().any(|g| crate::registry::couple_matches(f, g)) {
                continue;
            }
            self.findings.push(format!(
                "{}: {} reads tracked '{}' — no couple covers it (couples: {})",
                gname, where_, f, couples
            ));
        }
    }
}

// spec: gate-sdk/SPEC.md §check-reads-couples — a root's tracked files, listed in the working
// directory's repository unless the caller names another
fn tracked_under(repo: Option<&str>, root: &str) -> Result<Vec<String>, String> {
    let specs: &[&str] = if root == "." { &[] } else { &[root] };
    crate::listing::tracked(repo, specs).map_err(|e| e.text_or(|_| format!("git ls-files failed for root '{}'", root)))
}

fn manifest_field(text: &str, key: &str) -> String {
    for line in text.lines() {
        if let Some(man) = line.strip_prefix("# graph: ") {
            for kv in man.split_whitespace() {
                if let Some(v) = kv.strip_prefix(&format!("{}=", key)) {
                    return v.to_string();
                }
            }
            return String::new();
        }
    }
    String::new()
}

fn rule(args: &[String]) -> Result<i32, Fault> {
    let gates_dir = walk::knob_scalar("GATE_SDK_GATES_DIR").map_err(Fault::refused)?;
    let list = format!("{}/gates.list", gates_dir);

    let mut sources: Vec<String> = Vec::new();
    if !args.is_empty() {
        sources = args.to_vec();
    } else {
        if !Path::new(&list).is_file() {
            return Err(Fault::refused(format!("no registry at {}", list)));
        }
        // spec: gate-sdk/SPEC.md §lib/gate.sh — `gate_check_dirs`' own spelling: the gates dir as
        // configured, then each kit root absolutised, because the resolved source path travels
        // into every finding
        let mut resolve_dirs = vec![gates_dir.clone()];
        for k in walk::kit_roots_abs().map_err(Fault::refused)? {
            if k.is_empty() {
                continue;
            }
            resolve_dirs.push(format!("{}/checks", k.trim_end_matches('/')));
        }
        let listing = std::fs::read(&list)
            .map_err(|e| Fault::input(format!("cannot read {}: {}", list, e)))?;
        for line in String::from_utf8_lossy(&listing).lines() {
            let t = lstrip(line);
            if t.is_empty() || t.starts_with('#') {
                continue;
            }
            for d in &resolve_dirs {
                let sh = format!("{}/{}.sh", d, line);
                if Path::new(&sh).is_file() {
                    sources.push(sh);
                    break;
                }
                let g = format!("{}/{}.gate", d, line);
                if Path::new(&g).is_file() {
                    sources.push(g);
                    break;
                }
            }
        }
    }

    // spec: gate-sdk/SPEC.md §Layout and configuration — the working-directory spelling, the one the
    // `git ls-files` corpus these globs are compared with is spelled in
    let kit_roots_here = walk::kit_roots().map_err(Fault::refused)?;
    let mut ctx = Ctx::new(walk::prune_dirs().map_err(Fault::refused)?);
    let mut analyzed = 0usize;
    let mut skipped = 0usize;
    let mut exempt = 0usize;
    let mut exec_members = 0usize;

    for src in &sources {
        if !Path::new(src).is_file() {
            continue;
        }
        let base = src.rsplit('/').next().unwrap_or(src);
        let gname = base
            .strip_suffix(".sh")
            .or_else(|| base.strip_suffix(".gate"))
            .unwrap_or(base)
            .to_string();
        let text = std::fs::read(Path::new(src))
            .map(|b| String::from_utf8_lossy(&b).into_owned())
            .map_err(|e| Fault::input(format!("cannot read {}: {}", src, e)))?;
        // spec: gate-sdk/SPEC.md §check-reads-couples — one expansion, shared with every trigger
        // reader rather than copied here: a token form one reader knows and the other does not
        // diverges the coverage reader from the selector silently
        let couples =
            crate::registry::expand_couples(&manifest_field(&text, "couples"), &kit_roots_here).map_err(Fault::input)?;
        let globs: Vec<String> = couples.split(',').map(String::from).collect();

        // spec: gate-sdk/SPEC.md §check-reads-couples — a `.gate` member's walks are unreadable to
        // a shell parse, so the registry answers instead. Compiled, that answer is an in-process
        // call rather than a spawn of the arm, which is what dissolves this member's own `c7`.
        // spec: gate-sdk/SPEC.md §check-reads-couples — an exec member's reads are undecidable to
        // any reader here, so it is counted and skipped, never asked to answer by argv
        let substrate = crate::registry::substrate(src).map_err(|e| Fault::reading(src, e))?;
        if let crate::registry::Substrate::Exec(_) = substrate {
            exec_members += 1;
            continue;
        }
        if substrate == crate::registry::Substrate::Compiled {
            let roots = gates::roots(&gname).ok_or_else(|| {
                Fault::refused(format!(
                    "{} dispatches to the binary, but no registered subcommand answers for '{}' — \
                     the gate's own read set is unavailable, so this check could not run; treating \
                     as failure (not clean).\n  help: every descriptor must name a subcommand the \
                     binary carries. There is deliberately no descriptor-level exemption: a port \
                     that could opt out of this in a sentence would end the assertion it must \
                     replace.",
                    src, gname
                ))
            })?;
            for (root, fspec, pspec, _) in roots {
                // spec: gate-sdk/SPEC.md §check-reads-couples — '?' is the substrate's own honesty
                // marker, counted by the same skip counter the shell arm's unresolvable roots use
                if *root == "?" {
                    skipped += 1;
                    continue;
                }
                // spec: gate-sdk/SPEC.md §check-reads-couples — a guarded branch the consumer's
                // configuration does not select is not a walk this tree performs, so it is neither
                // analyzed nor skipped-and-counted: there is nothing undecided about it
                let Some((filter, where_)) = resolve_filter(&gname, root, fspec).map_err(Fault::refused)? else {
                    continue;
                };
                // spec: gate-sdk/SPEC.md §check-reads-couples — the member's own declared prune,
                // honoured exactly as the global set is: a walk's third dimension is where it refuses
                // to descend, and a demand over a subtree its own walk skips is that same failure
                let declared_prune: Vec<String> = declared_prune(pspec).map_err(Fault::refused)?;
                analyzed += 1;
                ctx.cover_root(&Demand {
                    root,
                    prune: Pruned::Full,
                    filter: &filter,
                    declared_prune: &declared_prune,
                    gname: &gname,
                    where_: &where_,
                    globs: &globs,
                    couples: &couples,
                }).map_err(Fault::tool)?;
            }
            continue;
        }

        for w in extract_walks(&text) {
            if w.exempt {
                exempt += 1;
                continue;
            }
            let cmd = if w.prune { "gate_find" } else { "find" };
            let Some(root) = resolve_root(cmd, &w.raw, src) else {
                skipped += 1;
                continue;
            };
            analyzed += 1;
            let namepat = name_pattern(&w.raw);
            // spec: gate-sdk/SPEC.md §check-reads-couples — the shell arm's extracted `-name` primary
            // is one pattern where the registry arm's field is a set; both reach one matcher
            let filter = if namepat.is_empty() {
                Filter::Unfiltered
            } else {
                Filter::Patterns(Kind::Name, vec![namepat])
            };
            let where_ = format!("recursive walk over '{}' (line {})", root, w.lno);
            ctx.cover_root(&Demand {
                root: &root,
                prune: if w.prune { Pruned::Names } else { Pruned::Not },
                filter: &filter,
                // spec: gate-sdk/SPEC.md §check-reads-couples — the shell arm parses a walk rather
                // than reading a declaration, so there is no declared prune to honour for it
                declared_prune: &[],
                gname: &gname,
                where_: &where_,
                globs: &globs,
                couples: &couples,
            }).map_err(Fault::tool)?;
        }
    }

    if !ctx.findings.is_empty() {
        println!("check-reads-couples: a resolvable recursive walk reads a tracked path its '# graph: couples=' does not cover:");
        for f in &ctx.findings {
            println!("  {}", f);
        }
        println!("  help: add the covering pattern to the gate's '# graph: couples=' — a glob whose string reach contains the uncovered path, such as '<dir>/*.ext' for a walk under '<dir>' — then regenerate the hook + graph artifacts; or mark the walk '# reads-couples-exempt: <reason>' (same line, or the line directly above) when the uncoupled read is deliberate. The field's one matcher: gate-sdk/SPEC.md §Reading a `couples=` field's reach.");
        return Ok(1);
    }
    println!(
        "READS-COUPLES: clean ({} resolvable walk(s) covered; {} undecidable walk(s) skipped-and-counted; {} exempt; {} exec member(s) declaring no reads; across {} gate(s))",
        analyzed,
        skipped,
        exempt,
        exec_members,
        sources.len()
    );
    Ok(0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{proc, programs};

    // spec: gate-sdk/SPEC.md §check-reads-couples — a `name:` token with no `/` keeps the basename
    // match, and one carrying `/` is put to the root-relative path component-wise, as `glob:` is
    #[test]
    fn a_name_token_carrying_a_slash_selects_by_path() {
        let n = Kind::Name;
        assert!(filter_token_selects(&n, "SPEC-*.md", ".", "a/b/SPEC-x.md"));
        assert!(!filter_token_selects(&n, "SPEC-*.md", ".", "a/b/spec.md"));
        let tok = "changes/*/specs/*/delta.md";
        assert!(filter_token_selects(&n, tok, ".", "changes/c1/specs/cap/delta.md"));
        assert!(!filter_token_selects(&n, tok, ".", "changes/archive/c1/specs/cap/delta.md"));
        assert!(!filter_token_selects(&n, tok, ".", "specs/cap/delta.md"));
        assert!(filter_token_selects(&n, "**/delta.md", "x", "x/changes/c/delta.md"));
    }

    // spec: gate-sdk/SPEC.md §check-reads-couples — a configured tree never analyzes a guarded branch,
    // so every guarded root's coverage runs here with its selector resolved empty over the kit's own
    // tracked tree, and reds on an uncovered read or on analyzing none
    #[test]
    fn every_guarded_root_is_covered_by_its_members_couples_over_this_tree() {
        let knobs = crate::knobenv::lock();
        let repo = walk::normalize_abs(
            &walk::child(Path::new(env!("CARGO_MANIFEST_DIR")), "..").display().to_string(),
        );
        let guarded: Vec<(&str, &str, &gates::RootDecl)> = gates::REGISTRY
            .iter()
            .flat_map(|(n, _, roots, _, o, _)| roots.iter().map(move |r| (*n, *o, r)))
            .filter(|(_, _, (_, f, _, _))| gates::filter_guard(f).0.is_some())
            .collect();
        assert!(!guarded.is_empty(), "no guarded root to analyze — the assertion held over nothing");

        let scratch = std::env::temp_dir()
            .join(format!("checkwright-guarded-roots.{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&scratch);
        std::fs::create_dir_all(&scratch).expect("scratch");
        let mut bodies: std::collections::BTreeMap<String, String> = Default::default();
        for (_, _, (_, f, _, _)) in &guarded {
            let sel = gates::filter_guard(f).0.expect("a guarded root names its selector");
            let kit = crate::knobs::owner(sel).expect("a guard's selector is a static kit's knob");
            let body = bodies.entry(kit.knob_file_var()).or_default();
            let line = format!("{} =\n", sel);
            if !body.contains(&line) {
                body.push_str(&line);
            }
        }
        for (var, body) in &bodies {
            let file = scratch.join(format!("{}.knobs", var));
            std::fs::write(&file, body).expect("write");
            knobs.set(var, &file.display().to_string());
        }
        crate::knobs::reset(&knobs);

        let kit_roots =
            walk::kit_roots_rel_from(&format!("{}/gate-sdk", repo), "").expect("the kit roots derive");
        let mut ctx =
            Ctx::new(walk::prune_dirs().expect("the prune set resolves"));
        let mut analyzed = 0usize;
        let mut failures: Vec<String> = Vec::new();
        for (name, owner, (root, fspec, pspec, _)) in &guarded {
            let dir = if *owner == "-" {
                crate::knobs::GATES_DIR_DEFAULT.to_string()
            } else {
                format!("{}/checks", owner)
            };
            let descriptor = format!("{}/{}/{}.gate", repo, dir, name);
            let mut run = || -> Result<(), String> {
                let text = std::fs::read_to_string(&descriptor)
                    .map_err(|e| format!("cannot read {}: {}", descriptor, e))?;
                let couples =
                    crate::registry::expand_couples(&manifest_field(&text, "couples"), &kit_roots)?;
                let globs: Vec<String> = couples.split(',').map(String::from).collect();
                let (filter, where_) = resolve_filter(name, root, gates::filter_guard(fspec).1)?
                    .ok_or_else(|| format!("{}'s unguarded filter '{}' did not resolve", name, fspec))?;
                let declared_prune: Vec<String> = declared_prune(pspec)?;
                let listing = tracked_under(Some(&repo), root)?;
                ctx.cover_listing(
                    &Demand {
                        root,
                        prune: Pruned::Full,
                        filter: &filter,
                        declared_prune: &declared_prune,
                        gname: name,
                        where_: &where_,
                        globs: &globs,
                        couples: &couples,
                    },
                    &listing,
                );
                Ok(())
            };
            match run() {
                Ok(()) => analyzed += 1,
                Err(e) => failures.push(e),
            }
        }
        for var in bodies.keys() {
            knobs.remove(var);
        }
        crate::knobs::reset(&knobs);
        let _ = std::fs::remove_dir_all(&scratch);

        assert!(failures.is_empty(), "a guarded root could not be analyzed:\n  {}", failures.join("\n  "));
        assert!(analyzed > 0, "no guarded root was analyzed — the assertion held over nothing");
        assert!(
            ctx.findings.is_empty(),
            "a kit literal couples= misses a read its guarded fallback branch takes on a tree that \
             leaves the selector empty (gate-sdk/SPEC.md §check-reads-couples):\n  {}",
            ctx.findings.join("\n  ")
        );
    }

    // spec: gate-sdk/SPEC.md §Layout and configuration — under a subdirectory vendoring the hook arm,
    // `--for` and this gate expand a `kit:` couple to the repository path, and the kit-parent
    // spelling is the control proving the scratch tree tells the two spellings apart
    #[test]
    fn a_subdirectory_vendoring_expands_kit_couples_to_repository_paths_for_every_path_reader() {
        let knobs = crate::knobenv::lock();
        let scratch = std::env::temp_dir()
            .join(format!("checkwright-subdir-vendoring.{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&scratch);
        let repo = walk::normalize_abs(&scratch.display().to_string());
        let put = |rel: &str, body: &str| {
            let p = scratch.join(rel);
            std::fs::create_dir_all(p.parent().expect("a parent")).expect("mkdir");
            std::fs::write(&p, body).expect("write");
        };
        let lib = Path::new(env!("CARGO_MANIFEST_DIR")).join("../gate-sdk/lib/gate.sh");
        put("tools/gate-sdk/lib/gate.sh", &std::fs::read_to_string(&lib).expect("the shell library"));
        put("tools/gate-sdk/checks/.keep", "");
        let descriptor = "#!/usr/bin/env bash\n# graph: couples=kit:SPEC.md dir=one valve=none tier=precommit\n";
        put("tools/alpha/checks/check-alpha.sh", descriptor);
        put("tools/alpha/SPEC.md", "# alpha\n");
        put("scripts/gates.list", "check-alpha\n");
        for args in [&["-C", &repo, "init", "-q"][..], &["-C", &repo, "add", "-A"][..]] {
            proc::run(&programs::GIT, args).expect("git runs").stdout().expect("git succeeds");
        }
        let gates_dir = format!("{}/scripts", repo);
        knobs.set("GATE_SDK_ROOT", &format!("{}/tools/gate-sdk", repo));
        knobs.set("GATE_SDK_GATES_DIR", &gates_dir);
        knobs.remove("GATE_SDK_KIT_DIRS");
        crate::knobs::reset(&knobs);

        type Seen = (Vec<String>, Vec<String>, Vec<String>, Vec<String>, Vec<String>);
        let run = || -> Result<Seen, String> {
            let here = walk::kit_roots_at(&repo)?;
            let parent = walk::kit_roots_rel()?;
            let resolve_dirs = crate::registry::resolve_dirs(&gates_dir, &walk::kit_roots_abs()?);
            let spec = vec!["tools/alpha/SPEC.md".to_string()];
            let alpha = vec!["check-alpha".to_string()];
            let names = |s: Vec<crate::runner::Selected>| -> Vec<String> { s.into_iter().map(|s| s.name).collect() };
            let hook = names(crate::emit::git_hook::precommit_selection(&alpha, &resolve_dirs, &here, &spec, Path::new(&repo)).map_err(|f| f.message)?);
            let select = |roots: &[String]| -> Result<Vec<String>, String> {
                Ok(names(crate::runner::select(&alpha, &resolve_dirs, roots, &spec, None).map_err(|f| f.message)?.run))
            };
            let (selected, selected_parent) = (select(&here)?, select(&parent)?);
            Ok((hook, here, parent, selected, selected_parent))
        };
        let result = run();
        for var in ["GATE_SDK_ROOT", "GATE_SDK_GATES_DIR"] {
            knobs.remove(var);
        }
        crate::knobs::reset(&knobs);
        let listing = tracked_under(Some(&repo), "tools/alpha/SPEC.md");
        let _ = std::fs::remove_dir_all(&scratch);
        let (hook, here, parent, selected, selected_parent) = result.expect("the scratch tree resolves");
        let listing = listing.expect("the scratch tree lists");

        assert_eq!(hook, vec!["check-alpha".to_string()], "the hook arm did not select the member on its repository path");
        assert_eq!(selected, vec!["check-alpha".to_string()], "--for did not select the member the hook runs");
        assert!(
            selected_parent.is_empty(),
            "--for selected through the kit-parent spelling too, so the scratch tree does not tell the \
             two spellings apart"
        );

        let coverage = |roots: &[String]| -> Vec<String> {
            let couples = crate::registry::expand_couples(&manifest_field(descriptor, "couples"), roots)
                .expect("the couple expands");
            let globs: Vec<String> = couples.split(',').map(String::from).collect();
            let mut ctx = Ctx::new(walk::Prune::default());
            ctx.cover_listing(
                &Demand {
                    root: "tools/alpha/SPEC.md",
                    prune: Pruned::Not,
                    filter: &Filter::Unfiltered,
                    declared_prune: &[],
                    gname: "check-alpha",
                    where_: "its spec read",
                    globs: &globs,
                    couples: &couples,
                },
                &listing,
            );
            ctx.findings
        };
        assert!(listing.iter().any(|l| l == "tools/alpha/SPEC.md"), "the scratch index lists no SPEC.md: {:?}", listing);
        let found = coverage(&here);
        assert!(found.is_empty(), "the repository spelling leaves the read uncovered: {:?}", found);
        assert!(
            !coverage(&parent).is_empty(),
            "the kit-parent spelling {:?} covered the read too, so the scratch tree does not tell the \
             two spellings apart",
            parent
        );
    }
}
