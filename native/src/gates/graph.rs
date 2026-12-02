// spec: gate-sdk/SPEC.md §check-graph — the `# graph:` manifest on every gates.list member is
// well-formed and consistent, and the coupling-graph artifact is the faithful projection of those
// manifests.
use crate::emit::graph as proj;
use crate::exit::{self, Fault};
use crate::registry;
use crate::walk;
use std::path::Path;

pub fn run(args: &[String]) -> i32 {
    match rule(args) {
        Ok(rc) => rc,
        Err(e) => {
            eprintln!("check-graph: {}", e);
            e.status()
        }
    }
}

// spec: gate-sdk/SPEC.md §check-graph — the retired sourced-function theme file fails loudly. A
// consumer that quietly lost its theme emits an artifact the byte-compare cannot tell from a
// legitimate theme edit, so the failure would be invisible in a green battery.
fn retired_theme_seam(gates_dir: &str) -> Option<String> {
    let legacy = format!("{}/graph-theme.sh", gates_dir.trim_end_matches('/'));
    if Path::new(&legacy).is_file() {
        return Some(format!(
            "{} exists, but the sourced-function theme seam is retired",
            legacy
        ));
    }
    None
}

const MIGRATION: &str = "  help: the theme is now a directory of verbatim part files at \
GATE_SDK_GRAPH_THEME_DIR (default <gates-dir>/graph-theme/): move graph_theme_css's body to \
theme.css, graph_theme_header's to header.html and graph_theme_footer's to footer.html, then \
delete graph-theme.sh (gate-sdk/SPEC.md §check-graph)";

// spec: gate-sdk/SPEC.md §check-graph — the external-ref allowlist: the pinned-major mermaid ESM
// import the emitter itself emits (kit-seeded, always allowed) plus the consumer-sanctioned
// GATE_SDK_GRAPH_EXTERNAL_REFS prefixes (graph-vocab seam)
const MERMAID_SEED: &str = "https://cdn.jsdelivr.net/npm/mermaid@11";

fn ext_ref_allowed(reference: &str, allowed: &[String]) -> bool {
    if reference.starts_with(MERMAID_SEED) {
        return true;
    }
    allowed
        .iter()
        .any(|p| !p.is_empty() && reference.starts_with(p.as_str()))
}

// spec: gate-sdk/SPEC.md §check-graph — every `href`/`src` attribute value in the emitted HTML; F
// takes the artifact-relative ones and H the absolute (`://`-carrying) ones
fn attr_refs(emitted: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for attr in ["href=\"", "src=\""] {
        let mut rest = emitted;
        while let Some(at) = rest.find(attr) {
            rest = &rest[at + attr.len()..];
            match rest.find('"') {
                Some(end) => {
                    out.push(rest[..end].to_string());
                    rest = &rest[end + 1..];
                }
                None => break,
            }
        }
    }
    out
}

// spec: gate-sdk/SPEC.md §check-graph — the ESM import specifiers, the second half of the
// external-ref corpus: a quoted specifier on an `import … from '…'` or a bare `import '…'`
fn import_refs(emitted: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for line in emitted.lines() {
        let t = line.trim_start();
        if !t.starts_with("import ") && !t.starts_with("import'") {
            continue;
        }
        let stmt = match t.find(';') {
            Some(at) => &t[..at],
            None => t,
        };
        let mut rest = stmt;
        while let Some(a) = rest.find('\'') {
            rest = &rest[a + 1..];
            match rest.find('\'') {
                Some(b) => {
                    out.push(rest[..b].to_string());
                    rest = &rest[b + 1..];
                }
                None => break,
            }
        }
    }
    out
}

// spec: gate-sdk/SPEC.md §check-graph — each disallowed external reference in the emitted HTML: an
// absolute href/src value or ESM import specifier matching no allowed prefix, sorted and deduped
fn disallowed_external_refs(emitted: &str, allowed: &[String]) -> Vec<String> {
    let mut refs: Vec<String> = attr_refs(emitted)
        .into_iter()
        .filter(|r| r.contains("://"))
        .collect();
    refs.extend(import_refs(emitted));
    refs.sort();
    refs.dedup();
    refs.into_iter()
        .filter(|r| !r.is_empty() && !ext_ref_allowed(r, allowed))
        .collect()
}

// spec: gate-sdk/SPEC.md §check-graph — the emitted mermaid edge count (an arrow bearing a gate
// label)
fn edge_count(emitted: &str) -> usize {
    emitted
        .lines()
        .filter(|l| {
            l.split("<-->")
                .skip(1)
                .chain(l.split("-->").skip(1))
                .any(|r| r.starts_with('|') && r[1..].starts_with('"'))
        })
        .count()
}

// spec: gate-sdk/SPEC.md §check-graph — the render cap the emitted page declares, or Mermaid's
// built-in default when the init call names none
fn render_cap(emitted: &str) -> u64 {
    for line in emitted.lines() {
        if let Some(at) = line.find("maxEdges:") {
            let digits: String = line[at + "maxEdges:".len()..]
                .trim_start()
                .chars()
                .take_while(|c| c.is_ascii_digit())
                .collect();
            if let Ok(n) = digits.parse::<u64>() {
                return n;
            }
        }
    }
    500
}

// spec: gate-sdk/SPEC.md §check-graph (assertion G) — a couples/trigger token's glob grammar: one
// optional prefix from `registry::COUPLES_PREFIXES` stripped, then the remainder validates as a glob
fn valid_glob_token(tok: &str) -> bool {
    let t = registry::COUPLES_PREFIXES
        .iter()
        .find_map(|p| tok.strip_prefix(p))
        .unwrap_or(tok);
    registry::literal_glob(t)
}

// spec: gate-sdk/SPEC.md §check-graph (assertion G) — the `# graph:` manifests in an amendment
// body: a fence's own line except under `proto`, and an inline span outside a fence whose first
// word is a valued `<key>=<value>`
fn extract_amend_manifests(text: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let mut fence = crate::spec::Fence::default();
    let mut flang = String::new();
    for line in text.lines() {
        let opener = if fence.is_open() { None } else { crate::spec::fence_opening(line) };
        if fence.delimits(line) {
            flang = opener
                .unwrap_or("")
                .trim_start_matches('`')
                .chars()
                .take_while(|c| c.is_ascii_alphanumeric() || *c == '_' || *c == '-')
                .collect();
            continue;
        }
        if fence.is_open() {
            if flang == "proto" {
                continue;
            }
            if let Some(span) = line.strip_prefix("# graph: ") {
                out.push(span.to_string());
            }
            continue;
        }
        let mut rest = line;
        while let Some(at) = rest.find("`# graph: ") {
            rest = &rest[at + "`# graph: ".len()..];
            match rest.find('`') {
                Some(end) => {
                    let span = &rest[..end];
                    if valued_first_word(span) {
                        out.push(span.to_string());
                    }
                    rest = &rest[end + 1..];
                }
                None => break,
            }
        }
    }
    out
}

fn valued_first_word(span: &str) -> bool {
    matches!(
        span.split_whitespace().next().and_then(|w| w.split_once('=')),
        Some((k, v)) if !k.is_empty() && !v.is_empty()
    )
}

fn validate_amend_manifest(file: &str, span: &str, errors: &mut Vec<String>) {
    let keyed = span.split_whitespace().any(|t| {
        matches!(
            t.split_once('='),
            Some((k, _)) if matches!(k, "couples" | "dir" | "valve" | "tier" | "mode" | "trigger" | "after" | "exclusive")
        )
    });
    if !keyed {
        return;
    }
    let (mut couples, mut dir, mut valve, mut tier) =
        (String::new(), String::new(), String::new(), String::new());
    let (mut mode, mut trigger) = (String::new(), String::new());
    let (mut have_couples, mut have_dir, mut have_valve, mut have_tier) = (false, false, false, false);
    let mut unknown: Vec<String> = Vec::new();
    let mut ordering: Vec<(&str, &str)> = Vec::new();
    for tok in span.split_whitespace() {
        match tok.split_once('=') {
            Some(("couples", v)) => {
                couples = v.to_string();
                have_couples = true;
            }
            Some(("dir", v)) => {
                dir = v.to_string();
                have_dir = true;
            }
            Some(("valve", v)) => {
                valve = v.to_string();
                have_valve = true;
            }
            Some(("tier", v)) => {
                tier = v.to_string();
                have_tier = true;
            }
            Some(("mode", v)) => mode = v.to_string(),
            Some(("trigger", v)) => trigger = v.to_string(),
            Some((k @ ("after" | "exclusive"), v)) => ordering.push((k, v)),
            _ => unknown.push(tok.to_string()),
        }
    }
    let where_ = format!("AMEND-MANIFEST: {}", file);
    if !have_couples {
        errors.push(format!("{}: missing required key 'couples='", where_));
    }
    if !have_dir {
        errors.push(format!("{}: missing required key 'dir='", where_));
    }
    if !have_valve {
        errors.push(format!("{}: missing required key 'valve='", where_));
    }
    if !have_tier {
        errors.push(format!("{}: missing required key 'tier='", where_));
    }
    for u in &unknown {
        errors.push(format!("{}: unknown manifest key/token '{}'", where_, u));
    }
    if have_dir && dir != "bi" && dir != "one" {
        errors.push(format!("{}: dir= must be bi|one (got '{}')", where_, dir));
    }
    if have_valve && valve != "none" && valve != "PROPOSED" {
        errors.push(format!(
            "{}: valve= must be none|PROPOSED (got '{}')",
            where_, valve
        ));
    }
    if have_tier && tier != "precommit" && tier != "align-only" && tier != "commit-msg" {
        errors.push(format!(
            "{}: tier= must be precommit|align-only|commit-msg (got '{}')",
            where_, tier
        ));
    }
    if !mode.is_empty() && mode != "staged" && mode != "whole-tree" {
        errors.push(format!(
            "{}: mode= must be staged|whole-tree (got '{}')",
            where_, mode
        ));
    }
    if have_couples && couples.is_empty() {
        errors.push(format!("{}: couples= is empty", where_));
    }
    if !couples.is_empty() {
        for s in couples.split(',') {
            if !valid_glob_token(s) {
                errors.push(format!(
                    "{}: couples token '{}' is not a syntactically valid glob/path",
                    where_, s
                ));
            }
        }
    }
    if !trigger.is_empty() {
        for s in trigger.split(',') {
            if s == "*" {
                continue;
            }
            if !valid_glob_token(s) {
                errors.push(format!(
                    "{}: trigger token '{}' is not a syntactically valid glob/path",
                    where_, s
                ));
            }
        }
    }
    for name in words_tokens(&couples).into_iter().chain(words_tokens(&trigger)) {
        errors.push(format!("{}: {}", where_, words_finding(name)));
    }
    for (token, why) in root_findings(&couples).into_iter().chain(root_findings(&trigger)) {
        errors.push(format!("{}: {}", where_, root_finding(token, &why)));
    }
    for (key, token) in repeated_tokens("couples", &couples).into_iter().chain(repeated_tokens("trigger", &trigger)) {
        errors.push(format!("{}: {}", where_, repeated_finding(key, token)));
    }
    for (key, value) in ordering {
        for f in ordering_findings(key, value) {
            errors.push(format!("{}: {}", where_, f));
        }
    }
}

// spec: gate-sdk/SPEC.md §The `# graph:` manifest — the ordering fields' grammar: `after=` a
// comma-separated list of member names and `exclusive=` one group token
fn ordering_findings(key: &str, value: &str) -> Vec<String> {
    if value.is_empty() {
        return vec![format!("{}= is empty", key)];
    }
    if key == "exclusive" {
        return if registry::ordering_token(value) {
            Vec::new()
        } else {
            vec![format!("exclusive= must be one group token [A-Za-z0-9._-]+ (got '{}')", value)]
        };
    }
    let mut out: Vec<String> = value
        .split(',')
        .filter(|t| !registry::ordering_token(t))
        .map(|t| format!("after token '{}' is not a member name [A-Za-z0-9._-]+", t))
        .collect();
    out.extend(
        repeated_tokens("after", value)
            .into_iter()
            .map(|(k, t)| format!("{} token '{}' is repeated — a prerequisite is named once; drop the duplicate", k, t)),
    );
    out
}

// spec: gate-sdk/SPEC.md §The `# graph:` manifest — a token is authored once per field; each repeated
// token is reported once, read off the authored field before any expansion
fn repeated_tokens<'a>(key: &'a str, field: &'a str) -> Vec<(&'a str, &'a str)> {
    let mut seen: Vec<&str> = Vec::new();
    let mut out: Vec<(&str, &str)> = Vec::new();
    for t in field.split(',').filter(|t| !t.is_empty()) {
        if seen.contains(&t) {
            if !out.iter().any(|(_, o)| *o == t) {
                out.push((key, t));
            }
        } else {
            seen.push(t);
        }
    }
    out
}

fn repeated_finding(key: &str, token: &str) -> String {
    format!(
        "{} token '{}' is repeated — a repeated token couples nothing a single one does not, and reads \
         as a second coupling; drop the duplicate",
        key, token
    )
}

// spec: gate-sdk/SPEC.md §check-graph — a `knob:` token whose row is declared `.words()`, read off the
// row table alone, so the verdict is the same on every tree; a rooted token's shape is judged apart
fn words_tokens(field: &str) -> Vec<&str> {
    field
        .split(',')
        .filter_map(|t| t.strip_prefix("knob:"))
        .filter(|t| crate::knobs::rooted(t).is_none())
        .map(|t| crate::knobs::reference(t).0)
        .filter(|n| crate::knobs::is_words(n))
        .collect()
}

// spec: gate-sdk/SPEC.md §check-graph — a rooted token whose knob cannot root a glob, read off the
// row table alone
fn root_findings(field: &str) -> Vec<(&str, String)> {
    field
        .split(',')
        .filter_map(|t| t.strip_prefix("knob:"))
        .filter_map(|t| crate::knobs::rooted(t).and_then(|(n, _)| crate::knobs::root_refusal(n)).map(|w| (t, w)))
        .collect()
}

fn root_finding(token: &str, why: &str) -> String {
    format!(
        "couples token 'knob:{}' cannot root its glob: {} — a rooted token names a locator or a \
         declared scalar row holding a directory or a word list of them",
        token, why
    )
}

fn words_finding(name: &str) -> String {
    format!(
        "couples token 'knob:{}' names a row declared `.words()` — its members carry whitespace after \
         expansion, so the token is inert when unset and refused when set; name the corpus by literal \
         or by an indexed knob",
        name
    )
}

// spec: gate-sdk/SPEC.md §check-graph (assertion G) — the amendment corpus: every SPEC-*.md under
// the scan root, through the shared pruned walk rather than a second traversal of this crate's own
fn amendment_findings(root: &str, errors: &mut Vec<String>) -> Result<usize, String> {
    let mut files: Vec<String> = walk::find_files(Path::new(root), &["md"])?
        .into_iter()
        .filter(|p| {
            p.file_name()
                .and_then(|n| n.to_str())
                .map(|n| n.starts_with("SPEC-"))
                .unwrap_or(false)
        })
        .map(|p| p.display().to_string())
        .collect();
    files.sort();
    let mut read = 0;
    for f in files {
        let text = std::fs::read_to_string(&f).map_err(|e| format!("cannot read {}: {}", f, e))?;
        for span in extract_amend_manifests(&text) {
            validate_amend_manifest(&f, &span, errors);
            read += 1;
        }
    }
    Ok(read)
}

// spec: gate-sdk/SPEC.md §check-graph — `--amend-only` runs assertion G alone, so a root carrying
// no amendment-body manifest evaluated no instance of it (§Output contract)
fn amend_only(root: &str) -> Result<(i32, Vec<String>), String> {
    let mut errors: Vec<String> = Vec::new();
    let read = amendment_findings(root, &mut errors)?;
    if !errors.is_empty() {
        let mut out = vec![format!("CHECK-GRAPH: {} amendment-manifest violation(s):", errors.len())];
        out.extend(errors.iter().map(|e| format!("  {}", e)));
        out.push("  help: fix the malformed '# graph:' manifest in the SPEC-*.md amendment body (required keys couples/dir/valve/tier; dir=bi|one valve=none|PROPOSED tier=precommit|align-only; couples tokens must be syntactically valid globs)".to_string());
        return Ok((1, out));
    }
    if read == 0 {
        return Ok((
            0,
            vec![format!(
                "CHECK-GRAPH: clean ({}no SPEC-*.md under {} carries an amendment-body '# graph:' manifest)",
                crate::output::NOT_APPLICABLE,
                root
            )],
        ));
    }
    Ok((0, vec![format!("CHECK-GRAPH: clean (amendment-body '# graph:' manifests well-formed: {} read)", read)]))
}

// spec: gate-sdk/SPEC.md §The `# graph:` manifest — an expanded field's surfaces; a knob token a
// consumer left empty contributes none rather than an empty surface
fn members(field: &str) -> impl Iterator<Item = &str> {
    field.split(',').filter(|s| !s.is_empty())
}

// spec: gate-sdk/SPEC.md §check-graph — assertion B's four coverage branches, reproduced verbatim.
// The field's matcher is branch three alone, and substituting it or the filter matcher for the
// whole predicate flips verdicts on the live registry.
fn covered_by(s: &str, triggers: &[&str]) -> bool {
    for t in triggers {
        if *t == "*" || *t == s {
            return true;
        }
        if !s.contains('*') && !s.contains('?') && crate::registry::couple_matches(s, t) {
            return true;
        }
        if let Some(ext) = t.strip_prefix("*.") {
            if s.ends_with(&format!(".{}", ext)) {
                return true;
            }
        }
    }
    false
}

fn in_set(t: &str, set: &[String]) -> bool {
    set.iter().any(|v| v == t)
}

fn in_vocab(t: &str, vocab: &[String]) -> bool {
    vocab.is_empty() || in_set(t, vocab)
}

fn read_stripped(p: &str) -> Result<String, String> {
    std::fs::read_to_string(p).map_err(|e| format!("cannot read {}: {}", p, e))
}

fn rule(args: &[String]) -> Result<i32, Fault> {
    let cfg = proj::Config::resolve().map_err(Fault::refused)?;

    if let Some(what) = retired_theme_seam(&cfg.gates_dir) {
        println!("CHECK-GRAPH: 1 retired-seam violation(s):");
        println!("  RETIRED-SEAM: {}", what);
        println!("{}", MIGRATION);
        return Ok(exit::REFUSED);
    }

    let mode = args.first().map(String::as_str).unwrap_or("");

    if mode == "--amend-only" {
        let (code, out) = amend_only(args.get(1).map(String::as_str).unwrap_or(".")).map_err(Fault::input)?;
        for l in &out {
            println!("{}", l);
        }
        return Ok(code);
    }

    if mode == "--refs-only" {
        let allowed = walk::knob_words("GATE_SDK_GRAPH_EXTERNAL_REFS").map_err(Fault::refused)?;
        let members = proj::projected_members(&cfg).map_err(Fault::input)?;
        let emitted = proj::render(&cfg, &members);
        let bad = disallowed_external_refs(&emitted, &allowed);
        if !bad.is_empty() {
            println!("CHECK-GRAPH: {} external-ref violation(s):", bad.len());
            for r in &bad {
                println!("  EXTERNAL-REF: emitted artifact references '{}', neither the seeded mermaid import nor a GATE_SDK_GRAPH_EXTERNAL_REFS prefix; add its prefix to the knob or drop the reference", r);
            }
            println!("  help: an emitted external reference must prefix-match the seeded mermaid import or a GATE_SDK_GRAPH_EXTERNAL_REFS prefix");
            return Ok(1);
        }
        println!("CHECK-GRAPH: clean (emitted external refs allowlisted)");
        return Ok(0);
    }

    if mode == "--cap-only" {
        let members = proj::projected_members(&cfg).map_err(Fault::input)?;
        let emitted = proj::render(&cfg, &members);
        let (n, cap) = (edge_count(&emitted), render_cap(&emitted));
        if n as u64 > cap {
            println!("CHECK-GRAPH: 1 render-cap violation(s):");
            println!("  RENDER-CAP: emitted graph has {} edges but the page declares maxEdges={}; Mermaid refuses a flowchart with more edges than the cap and paints an error graphic — raise GATE_SDK_GRAPH_MAX_EDGES above {}", n, cap, n);
            return Ok(1);
        }
        println!(
            "CHECK-GRAPH: clean (emitted graph within the render cap: {} edges <= maxEdges={})",
            n, cap
        );
        return Ok(0);
    }

    let list = cfg.list_path();
    if !Path::new(&list).is_file() {
        return Err(Fault::refused(format!("no registry at {}", list)));
    }
    let checks = registry::members(&read_stripped(&list).map_err(Fault::input)?);
    if checks.is_empty() {
        return Err(Fault::input(format!("no members parsed from {}", list)));
    }

    let vocab = cfg.vocab.vocab.clone();
    let leading = cfg.vocab.leading.clone();
    let lagging = cfg.vocab.lagging.clone();
    let allowed = walk::knob_words("GATE_SDK_GRAPH_EXTERNAL_REFS").map_err(Fault::refused)?;

    let mut errors: Vec<String> = Vec::new();
    let mut unresolved = 0usize;

    for c in &checks {
        let Some(script) = registry::resolve(c, &cfg.resolve_dirs) else {
            unresolved += 1;
            continue;
        };
        let body = read_stripped(&script).map_err(Fault::input)?;
        let man = match registry::manifest_line(&body) {
            Some(m) => m.to_string(),
            None => {
                errors.push(format!(
                    "MANIFEST: {} has no '# graph:' manifest line",
                    script
                ));
                continue;
            }
        };
        let (mut couples, mut dir, mut valve, mut tier) =
            (String::new(), String::new(), String::new(), String::new());
        let (mut mode_f, mut trigger) = (String::new(), String::new());
        for kv in man.trim_start_matches("# graph: ").split_whitespace() {
            match kv.split_once('=') {
                Some(("couples", v)) => couples = v.to_string(),
                Some(("dir", v)) => dir = v.to_string(),
                Some(("valve", v)) => valve = v.to_string(),
                Some(("tier", v)) => tier = v.to_string(),
                Some(("mode", v)) => mode_f = v.to_string(),
                Some(("trigger", v)) => trigger = v.to_string(),
                Some((k @ ("after" | "exclusive"), v)) => {
                    for f in ordering_findings(k, v) {
                        errors.push(format!("MANIFEST: {} {}", script, f));
                    }
                }
                Some(("gen", _)) => errors.push(format!(
                    "MANIFEST: {} carries gen=, which is retired — a hand-written hook region becomes a \
                     trigger=* shell gate that reads the staged set itself",
                    script
                )),
                _ => errors.push(format!(
                    "MANIFEST: {} unknown manifest key '{}'",
                    script, kv
                )),
            }
        }
        // spec: gate-sdk/SPEC.md §The `# graph:` manifest — emptiness is the authored field's; a
        // declared knob a consumer left empty expands to nothing and is never a finding
        if couples.is_empty() {
            errors.push(format!("MANIFEST: {} couples= is empty", script));
            continue;
        }
        // spec: gate-sdk/SPEC.md §check-graph — the `knob:` token's admissibility rule, read against
        // the member's declared set, static names included: a token naming a knob the member does
        // not declare is a finding, never a wider trigger
        let mut unrootable = false;
        for field in [&couples, &trigger] {
            for token in field.split(',').filter_map(|t| t.strip_prefix("knob:")) {
                let declared = crate::gates::declared(c).unwrap_or(&[]);
                if let Some((name, _)) = crate::knobs::rooted(token) {
                    // spec: gate-sdk/SPEC.md §check-graph — a rooted token is admissible on the bare
                    // token's test or as a locator, and its knob must hold a directory or a word
                    // list of them
                    if !crate::knobs::is_locator(name) && !declared.contains(&name) {
                        errors.push(format!(
                            "MANIFEST: {} carries couples token 'knob:{}', but {} declares no knob \
                             {} — a knob token is admissible only for a knob the gate reads",
                            script, token, c, name
                        ));
                        unrootable = true;
                    } else if let Some(why) = crate::knobs::root_refusal(name) {
                        errors.push(format!("MANIFEST: {} {}", script, root_finding(token, &why)));
                        unrootable = true;
                    }
                    continue;
                }
                let (name, projected) = crate::knobs::reference(token);
                if !declared.contains(&name) {
                    errors.push(format!(
                        "MANIFEST: {} carries couples token 'knob:{}', but {} declares no such \
                         knob — a knob token is admissible only for a knob the gate reads",
                        script, token, c
                    ));
                } else if let Some(f) = projected.filter(|f| !crate::knobs::declares_field(name, f)) {
                    errors.push(format!(
                        "MANIFEST: {} carries couples token 'knob:{}', but {}'s row declares no \
                         field '{}' — a projection names a field the knob's element packing declares",
                        script, token, name, f
                    ));
                } else if crate::knobs::is_words(name) {
                    errors.push(format!("MANIFEST: {} {}", script, words_finding(name)));
                }
            }
        }
        for (key, token) in repeated_tokens("couples", &couples).into_iter().chain(repeated_tokens("trigger", &trigger)) {
            errors.push(format!("MANIFEST: {} {}", script, repeated_finding(key, token)));
        }
        if unrootable {
            continue;
        }
        couples = registry::expand_couples(&couples, &cfg.kit_roots_rel).map_err(Fault::refused)?;
        if !trigger.is_empty() {
            trigger = registry::expand_couples(&trigger, &cfg.kit_roots_rel).map_err(Fault::refused)?;
        }
        if dir != "bi" && dir != "one" {
            errors.push(format!(
                "MANIFEST: {} dir= must be bi|one (got '{}')",
                script, dir
            ));
        }
        if valve != "none" && valve != "PROPOSED" {
            errors.push(format!(
                "MANIFEST: {} valve= must be none|PROPOSED (got '{}')",
                script, valve
            ));
        }
        if tier != "precommit" && tier != "align-only" && tier != "commit-msg" {
            errors.push(format!(
                "MANIFEST: {} tier= must be precommit|align-only|commit-msg (got '{}')",
                script, tier
            ));
        }
        if !mode_f.is_empty() && mode_f != "staged" && mode_f != "whole-tree" {
            errors.push(format!(
                "MANIFEST: {} mode= must be staged|whole-tree (got '{}')",
                script, mode_f
            ));
        }
        for s in members(&couples) {
            if !in_vocab(s, &vocab) {
                errors.push(format!(
                    "MANIFEST: {} couples surface '{}' not in the declared GRAPH_VOCAB",
                    script, s
                ));
            }
        }
        let authored_trigger = if trigger.is_empty() { &couples } else { &trigger };
        for s in members(authored_trigger) {
            if s == "*" {
                continue;
            }
            if !in_vocab(s, &vocab) {
                errors.push(format!(
                    "MANIFEST: {} trigger surface '{}' not in the declared GRAPH_VOCAB",
                    script, s
                ));
            }
        }

        // spec: gate-sdk/SPEC.md §The `# graph:` manifest — the derived knob and module files join both fields
        // after the vocabulary check, which reads the authored field alone
        let derived = registry::derived_couples(c, &cfg.resolve_dirs).map_err(Fault::refused)?;
        let append = |field: &str| -> String {
            members(field).chain(derived.iter().map(String::as_str)).collect::<Vec<_>>().join(",")
        };
        couples = append(&couples);
        if !trigger.is_empty() && trigger != "*" {
            trigger = append(&trigger);
        }
        let surf: Vec<&str> = members(&couples).collect();

        // assertion B: couples⊆trigger parity
        let trig_set = if trigger.is_empty() {
            couples.clone()
        } else {
            trigger.clone()
        };
        let trigsurf: Vec<&str> = trig_set.split(',').collect();
        for s in &surf {
            if !covered_by(s, &trigsurf) {
                errors.push(format!(
                    "PARITY: {} couples '{}' but its trigger ({}) would not fire on it",
                    c, s, trig_set
                ));
            }
        }

        // assertion C: dir=bi cycle valve rule (PROPOSED vs none)
        if dir == "bi" {
            let has_leading = surf.iter().any(|s| in_set(s, &leading));
            let has_lagging = surf.iter().any(|s| in_set(s, &lagging));
            if has_leading && has_lagging {
                if valve != "PROPOSED" {
                    errors.push(format!("CYCLE-VALVE: {} is a design<->code bi cycle (couples a leading AND a lagging surface) but valve={}; it must be valve=PROPOSED so the leading surface can run ahead via a queue-tracked marker", c, valve));
                }
            } else if has_leading {
                if valve != "none" && valve != "PROPOSED" {
                    errors.push(format!("CYCLE-VALVE: {} couples a leading design surface (dir=bi) with no lagging surface, so valve= must be none|PROPOSED (got '{}')", c, valve));
                }
            } else if valve != "none" {
                errors.push(format!("CYCLE-VALVE: {} is a dir=bi bijection with no leading design surface but valve={}; it must agree now, so valve=none", c, valve));
            }
        }
    }

    // assertion E: the coupling-graph artifact matches the emitter
    let members = proj::projected_members(&cfg).map_err(Fault::input)?;
    let emitted = proj::render(&cfg, &members);
    let artifact = cfg.artifact.clone();
    let artifact_dir = match artifact.rfind('/') {
        Some(at) => artifact[..at].to_string(),
        None => ".".to_string(),
    };
    let graph_door = super::door_command("--emit graph").map_err(Fault::refused)?;
    if !Path::new(&artifact).is_file() {
        errors.push(format!(
            "ARTIFACT: {} does not exist; regenerate: {} > {}",
            artifact, graph_door, artifact
        ));
    } else if emitted.trim_end_matches('\n') != read_stripped(&artifact).map_err(Fault::input)?.trim_end_matches('\n') {
        errors.push(format!(
            "ARTIFACT: {} is stale vs the '# graph:' manifests; regenerate: {} > {}",
            artifact, graph_door, artifact
        ));
    }

    // assertion F: every emitted asset href resolves under the artifact dir
    for href in attr_refs(&emitted) {
        if href.is_empty() || href.contains("://") {
            continue;
        }
        if !Path::new(&format!("{}/{}", artifact_dir, href)).is_file() {
            errors.push(format!("ASSET-HREF: emitted asset '{}' does not resolve to a file under {}/ (artifact-relative); fix the href in the theme part or the emitter", href, artifact_dir));
        }
    }

    // assertion H: every emitted external reference is allowlisted
    for r in disallowed_external_refs(&emitted, &allowed) {
        errors.push(format!("EXTERNAL-REF: emitted artifact references '{}', neither the seeded mermaid import nor a GATE_SDK_GRAPH_EXTERNAL_REFS prefix; add its prefix to the knob or drop the reference", r));
    }

    // assertion I: the emitted edge count fits the render cap the page declares
    let (n, cap) = (edge_count(&emitted), render_cap(&emitted));
    if n as u64 > cap {
        errors.push(format!("RENDER-CAP: emitted graph has {} edges but the page declares maxEdges={}; Mermaid would paint an error graphic instead of the diagram — raise GATE_SDK_GRAPH_MAX_EDGES above {}", n, cap, n));
    }

    // assertion G: every `# graph:` manifest in a SPEC-*.md amendment body is well-formed
    amendment_findings(".", &mut errors).map_err(Fault::input)?;

    let skipped = registry::unresolved_skipped(unresolved);
    if !errors.is_empty() {
        println!("CHECK-GRAPH: {} violation(s){}:", errors.len(), skipped);
        for e in &errors {
            println!("  {}", e);
        }
        println!("  help: fix the '# graph:' manifest / gates.list-membership / hook-trigger mismatch (or the malformed amendment-body manifest), then regenerate the graph artifact");
        return Ok(1);
    }
    println!("CHECK-GRAPH: clean ({} gates{}; manifests well-formed, couples<->trigger parity, cycle valves, the CHECK-GRAPH.html artifact fresh, emitted asset hrefs resolve, external refs allowlisted, edge count within the render cap, and amendment-body manifests valid)", checks.len() - unresolved, skipped);
    Ok(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    // spec: gate-sdk/SPEC.md §The `# graph:` manifest — a knob token a stock consumer left empty
    // expands to no surface, never to an empty one a vocabulary or parity check could red
    #[test]
    fn an_empty_expansion_contributes_no_surface() {
        assert_eq!(members("").count(), 0);
        assert_eq!(members("a,,b").collect::<Vec<_>>(), vec!["a", "b"]);
    }

    // spec: gate-sdk/SPEC.md §The `# graph:` manifest — a token repeated any number of times is
    // reported once, and distinct tokens sharing a prefix are not repeats
    #[test]
    fn a_repeated_token_is_reported_once() {
        assert_eq!(repeated_tokens("couples", "a,b,a,a,c"), vec![("couples", "a")]);
        assert!(repeated_tokens("couples", "a,a/*,kit:a").is_empty());
        assert!(repeated_tokens("trigger", "").is_empty());
    }

    // spec: gate-sdk/SPEC.md §check-graph — each coverage branch on its own, with a near miss
    // beside it, so a branch that stops firing reds rather than passing vacuously
    #[test]
    fn each_coverage_branch_fires_on_its_own_case() {
        assert!(covered_by("scripts/gates.list", &["*"]));
        assert!(covered_by("scripts/gates.list", &["scripts/gates.list"]));
        assert!(covered_by("docs/site.md", &["docs/*.md"]));
        assert!(covered_by("scripts/*.sh", &["*.sh"]));
        assert!(!covered_by("scripts/*.sh", &["scripts/*"]));
        assert!(!covered_by("docs/site.md", &["scripts/*.sh"]));
        assert!(!covered_by("docs/site.md", &["*.sh"]));
    }

    // spec: gate-sdk/SPEC.md §check-graph — the cap falls back to Mermaid's own default
    #[test]
    fn an_emission_naming_no_cap_falls_back_to_mermaids_default() {
        assert_eq!(render_cap("mermaid.initialize({ startOnLoad: false });"), 500);
        assert_eq!(render_cap("  maxEdges: 4200 });"), 4200);
    }

    // spec: gate-sdk/SPEC.md §check-graph — only an arrow bearing a gate label counts as an edge
    #[test]
    fn the_edge_counter_takes_only_labelled_arrows() {
        let g = "graph LR\n  subgraph a[\"a\"]\n    n0[\"x\"]\n  end\n  n0 -->|\"check-a\"| n1\n  n0 <-->|\"check-b\"| n1\n";
        assert_eq!(edge_count(g), 2);
    }

    // spec: gate-sdk/SPEC.md §check-graph — the seeded import is allowed under an empty knob
    #[test]
    fn the_seeded_import_is_always_allowed_and_the_knob_adds() {
        let page = "<script type=\"module\">\n    import mermaid from 'https://cdn.jsdelivr.net/npm/mermaid@11/dist/mermaid.esm.min.mjs';\n</script>\n<a href=\"https://third-party.example/w.js\">x</a>\n";
        assert_eq!(
            disallowed_external_refs(page, &[]),
            vec!["https://third-party.example/w.js".to_string()]
        );
        assert!(disallowed_external_refs(page, &["https://third-party.example".to_string()]).is_empty());
    }

    // spec: gate-sdk/SPEC.md §check-graph (assertion G) — a `proto` fence is excluded and an
    // inline span outside a fence is taken
    #[test]
    fn the_amendment_extractor_skips_proto_fences_and_takes_inline_spans() {
        let text = "```proto\n# graph: couples=x dir=one valve=none tier=precommit\n```\n\nsee `# graph: couples=y dir=one valve=none tier=precommit` above\n\n```bash\n# graph: couples=z dir=one valve=none tier=precommit\n```\n";
        let got = extract_amend_manifests(text);
        assert_eq!(got.len(), 2);
        assert!(got[0].starts_with("couples=y"));
        assert!(got[1].starts_with("couples=z"));
    }

    // spec: gate-sdk/SPEC.md §Output contract — `--amend-only` over a root holding no SPEC-*.md, or
    // none carrying a manifest, says not applicable; a root carrying one counts what it read
    #[test]
    fn amend_only_over_no_manifest_is_not_applicable() {
        let _knobs = crate::knobenv::lock();
        let dir = std::env::temp_dir().join(format!("cw-graph-amend-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let root = dir.to_str().unwrap();
        let verdict = |want: &str| {
            let (code, out) = amend_only(root).unwrap();
            assert_eq!(code, 0, "{:?}", out);
            assert_eq!(out.len(), 1, "{:?}", out);
            assert!(out[0].contains(want), "want '{}' in {:?}", want, out);
            crate::output::not_applicable(&out[0])
        };
        assert!(verdict("no SPEC-*.md"), "an empty root");
        std::fs::write(dir.join("SPEC-plain.md"), "prose naming `# graph: couples=` mid-sentence\n").unwrap();
        assert!(verdict("no SPEC-*.md"), "a SPEC-*.md carrying no manifest");
        std::fs::write(dir.join("SPEC-gate.md"), "```bash\n# graph: couples=a/*.md dir=one valve=none tier=precommit\n```\n").unwrap();
        assert!(!verdict("well-formed: 1 read"), "a root carrying one manifest");
        let _ = std::fs::remove_dir_all(&dir);
    }

    // spec: gate-sdk/SPEC.md §check-graph (Which amendment-body spans are manifests)
    #[test]
    fn the_amendment_extractor_keeps_an_inline_span_only_with_a_valued_first_word() {
        let cases: &[(&str, &[&str])] = &[
            ("names `# graph: couples=` mid-sentence\n", &[]),
            ("the `# graph: dir= key` sets the tier\n", &[]),
            ("the `# graph: header` opens a span\n", &[]),
            (
                "it carries `# graph: couples=a/*.md dir=one valve=none tier=precommit` today\n",
                &["couples=a/*.md dir=one valve=none tier=precommit"],
            ),
            ("as `# graph: mode=partial bogus=1` shows\n", &["mode=partial bogus=1"]),
            (
                "`# graph: couples=` then `# graph: tier=precommit dir=one`\n",
                &["tier=precommit dir=one"],
            ),
            ("```bash\n# graph: couples= dir=one\n```\n", &["couples= dir=one"]),
        ];
        for (text, want) in cases {
            assert_eq!(extract_amend_manifests(text), *want, "{text}");
        }
    }
}
