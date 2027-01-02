// spec: context-kit/SPEC.md §bin/env-probe — the crate's holder of the probe roster's grammar and
// its floor predicate. Promoted here from check-install-toolchain rather than copied, so the
// roster keeps exactly one crate-side parser and the gate and the arm cannot disagree about it.
// spec: context-kit/SPEC.md §bin/env-probe — the roster itself, beside the predicate that reads it.
// It carries no knob and never did, on that section's own ground, so holding it here rather than in
// a sourceable file loses no affordance the kit ever offered.
pub const PROBE_SET: &[&str] = &[
    "bash:4.3::derived",
    "git:2.15",
    "jq:1.5::contributor",
    "curl:5.9::delegation-kit",
    "shellcheck:0.6::registered",
    "cargo:1.71::contributor",
];

use crate::provenance::kit_name;

// spec: context-kit/SPEC.md §bin/env-probe — the three spelled audience values that name no kit
pub const CONTRIBUTOR: &str = "contributor";
pub const REGISTERED: &str = "registered";
pub const DERIVED: &str = "derived";
// spec: context-kit/SPEC.md §bin/env-probe — a kit-list audience joins its kit names with this
pub const KIT_JOIN: char = '+';

// spec: context-kit/SPEC.md §bin/env-probe — the Needed cell of a `derived` audience whose kit
// list is empty: the predicate's two anchor arms, a marked fence and a registered shell gate
pub const ANCHOR_ARMS_NEEDED: &str =
    "optional: if your docs mark a fence runnable or you register a shell gate";

// spec: context-kit/SPEC.md §bin/env-probe — a kit-valued audience read as its kit names
pub fn audience_kits(audience: &str) -> Vec<&str> {
    audience.split(KIT_JOIN).collect()
}

// spec: context-kit/SPEC.md §bin/env-probe — a `derived` audience rendered as the kit list it
// resolves to, so every reader publishes the kits rather than the sentinel; any other value is
// itself. The empty answer is left empty rather than defaulted: its reader owes the undecided arm.
pub fn resolved_audience(audience: &str, derived: &[String]) -> String {
    if audience == DERIVED {
        return derived.join(&KIT_JOIN.to_string());
    }
    audience.to_string()
}

// spec: context-kit/SPEC.md §bin/env-probe — enough of a file to hold its shebang line, which is
// all the first arm reads; a kit root carries SPEC-sized files the predicate has no reason to load
const HEAD_BYTES: usize = 256;

fn head_of(path: &std::path::Path) -> String {
    use std::io::Read;
    let Ok(f) = std::fs::File::open(path) else {
        return String::new();
    };
    let mut buf = Vec::new();
    if f.take(HEAD_BYTES as u64).read_to_end(&mut buf).is_err() {
        return String::new();
    }
    String::from_utf8_lossy(&buf).into_owned()
}

// spec: context-kit/SPEC.md §bin/env-probe — the first arm: an interpreter line naming bash. The
// interpreter is read as a path component rather than as a substring, so `#!/usr/bin/env pwsh`
// does not qualify on the `sh` inside `pwsh` — the false positive a substring anchor hands you.
fn is_bash_shebang(head: &str) -> bool {
    let line = head.lines().next().unwrap_or("");
    line.starts_with("#!")
        && line
            .split(|c: char| c == '/' || c == '\\' || c.is_ascii_whitespace())
            .any(|w| w == "bash")
}

// spec: context-kit/SPEC.md §bin/env-probe — the second arm: a shipped settings template whose
// hook `command` is spawned with a bash word. It keys on the template and not on the script it
// names, that section's own reading, and `sh` is not bash.
fn spawns_bash_in_settings(text: &str) -> bool {
    const KEY: &str = "\"command\"";
    for (at, _) in text.match_indices(KEY) {
        let rest = &text[at + KEY.len()..];
        let Some(colon) = rest.find(':') else { continue };
        let after = &rest[colon + 1..];
        let Some(open) = after.find('"') else { continue };
        let value = &after[open + 1..];
        let Some(close) = value.find('"') else { continue };
        if value[..close].split_whitespace().next() == Some("bash") {
            return true;
        }
    }
    false
}

// spec: context-kit/SPEC.md §bin/env-probe — the predicate over one file: either arm, whichever
// answers first. The answer is *whether* a kit ships one, never how many.
fn is_bash_surface(p: &std::path::Path) -> bool {
    if is_bash_shebang(&head_of(p)) {
        return true;
    }
    p.extension().and_then(|e| e.to_str()) == Some("json")
        && std::fs::read(p)
            .map(|b| spawns_bash_in_settings(&String::from_utf8_lossy(&b)))
            .unwrap_or(false)
}

// spec: context-kit/SPEC.md §bin/env-probe — a root under the anchor, as the walk's own paths
// spell it; an absolute root passes through unaltered.
// spec: gate-sdk/SPEC.md §The path-dialect contract — joined as a path and never as a
// separator-joined string: a root can arrive backslash-separated, and a synthesized `/` then
// composes exactly the string no filesystem answers to that that section names.
fn under(anchor: &str, root: &str) -> std::path::PathBuf {
    let r = std::path::Path::new(root);
    if crate::walk::path_root(root).is_some() {
        return r.to_path_buf();
    }
    std::path::Path::new(anchor).join(r)
}

// spec: context-kit/SPEC.md §bin/env-probe — the derived audience over a caller's kit roots, in
// kit-name order, the floor-holding root narrowed past on that section's ground and named by the
// root the SDK occupies rather than by a literal, so a rename moves it.
// spec: gate-sdk/SPEC.md §check-reads-couples — ONE walk from the anchor, the per-kit corpus a
// filter over it, so the walked-root set is bounded at one whatever the kit roster holds
pub fn derived_audience_at(
    anchor: &str,
    roots: &[String],
    sdk_root: &str,
    gates_dir: Option<&str>,
) -> Result<Vec<String>, String> {
    let mut out = kit_arms_at(anchor, roots, sdk_root)?.unwrap_or_default();
    let floor = kit_name(sdk_root);
    let anchored = [
        fence_executor(anchor, roots, &floor)?,
        gates_dir.and_then(|g| registered_shell_gate(anchor, roots, &floor, g)),
    ];
    for owner in anchored.into_iter().flatten() {
        if !out.contains(&owner) {
            out.push(owner);
        }
    }
    out.sort();
    Ok(out)
}

// spec: context-kit/SPEC.md §bin/env-probe — the audience of a payload not yet in a tree: its kit roots
// alone, since the other arms read the configuration of the tree the process stands in
pub fn payload_audience_at(anchor: &str, roots: &[String], sdk_root: &str) -> Result<Vec<String>, String> {
    let mut out = kit_arms_at(anchor, roots, sdk_root)?.unwrap_or_default();
    out.sort();
    Ok(out)
}

// spec: context-kit/SPEC.md §bin/env-probe — the fourth arm, over the anchor's registry: a member
// resolving to a `.sh` in the gates dir owes `bash` through the floor-holder, whose runner spawns
// it. An unreadable registry contributes nothing, the fence arm's degrade for an unreadable doc.
fn registered_shell_gate(anchor: &str, roots: &[String], floor: &str, gates_dir: &str) -> Option<String> {
    if !roots.iter().any(|r| kit_name(r) == floor) {
        return None;
    }
    let gates = under(anchor, gates_dir).display().to_string();
    let text = std::fs::read_to_string(crate::registry::list_path(&gates)).ok()?;
    let kit_dirs: Vec<String> = roots.iter().map(|r| under(anchor, r).display().to_string()).collect();
    let dirs = crate::registry::resolve_dirs(&gates, &kit_dirs);
    crate::registry::members(&text)
        .iter()
        .map(|m| m.trim())
        .any(|m| crate::registry::resolve(m, &dirs).is_some_and(|p| p == format!("{}/{}.sh", gates, m)))
        .then(|| floor.to_string())
}

// spec: context-kit/SPEC.md §bin/env-probe — the two per-kit-root arms alone, the audience a
// payload carries before any adopter content exists. Kit roots read and none shipping a surface
// is an answer, the empty list; no kit root read beside the floor-holder is `None`, no answer.
fn kit_arms_at(anchor: &str, roots: &[String], sdk_root: &str) -> Result<Option<Vec<String>>, String> {
    let prune = crate::walk::prune_dirs()?.with_names(&["gate-tests", "smoke"]);
    let tree = crate::walk::find_pruned(std::path::Path::new(anchor), &prune)?;
    let floor = kit_name(sdk_root);
    let mut read = false;
    let mut out: Vec<String> = Vec::new();
    for r in roots {
        let name = kit_name(r);
        if name == floor || out.contains(&name) {
            continue;
        }
        // spec: context-kit/SPEC.md §bin/env-probe — a root outside the anchor's walk is refused
        // rather than answered `no`: an unreachable root reads exactly like a kit shipping nothing,
        // which is the fail-open the derivation exists to close. An absent one contributes nothing.
        let prefix = under(anchor, r);
        if prefix.strip_prefix(anchor).is_err() {
            return Err(format!(
                "kit root {} lies outside the walked anchor {}",
                r, anchor
            ));
        }
        if !prefix.is_dir() {
            continue;
        }
        read = true;
        if tree.iter().any(|p| p.starts_with(&prefix) && is_bash_surface(p)) {
            out.push(name);
        }
    }
    out.sort();
    Ok(read.then_some(out))
}

// spec: context-kit/SPEC.md §bin/env-probe — the third arm, over the anchor: the registry owner of
// the fence-executing gate, among the reader's roots, joins on a marked fence in its corpus
fn fence_executor(anchor: &str, roots: &[String], floor: &str) -> Result<Option<String>, String> {
    use crate::gates::fence_run;
    let Some(owner) = crate::gates::names_with_owners()
        .into_iter()
        .find(|(n, _)| *n == fence_run::NAME)
        .map(|(_, o)| o.to_string())
    else {
        return Ok(None);
    };
    if owner == floor || !roots.iter().any(|r| kit_name(r) == owner) {
        return Ok(None);
    }
    let marked = fence_run::corpus_at(anchor, roots).map_err(|e| e.to_string())?.iter().any(|d| {
        std::fs::read(d)
            .map(|b| fence_run::carries_marked_fence(&String::from_utf8_lossy(&b)))
            .unwrap_or(false)
    });
    Ok(marked.then_some(owner))
}

// spec: context-kit/SPEC.md §bin/env-probe — the derivation against the tree the reader stands in,
// the form a contributor-side reader walking the roster whole takes. It takes `kit_roots()` and
// not `kit_roots_rel()`: it opens files, so it takes the repository-path spelling.
pub fn derived_audience_here() -> Result<Vec<String>, String> {
    let here = crate::walk::cwd()?;
    derived_audience_at(&here, &crate::walk::kit_roots()?, &crate::walk::sdk_root(), Some(&crate::knobs::gates_dir()))
}

// spec: context-kit/SPEC.md §bin/env-probe — the kit-root arms against the tree the reader stands
// in: the payload's floor, the one a page stating what an install owes is compared against; `None`
// where no kit root beside the floor-holder was read
pub fn derived_kit_audience_here() -> Result<Option<Vec<String>>, String> {
    let here = crate::walk::cwd()?;
    kit_arms_at(&here, &crate::walk::kit_roots()?, &crate::walk::sdk_root())
}

// spec: context-kit/SPEC.md §bin/env-probe — what a consumer-side reader has selected: the kit set
// and the registered gate set, each read by one arm of the owed-predicate, plus the derived
// audience the caller resolved, that section's rule on whose resolution it is
pub struct Selection {
    pub kits: Vec<String>,
    pub gates: Vec<String>,
    pub derived: Vec<String>,
}

// spec: context-kit/SPEC.md §bin/env-probe — the owed-predicate's closed answer set
#[derive(Debug, PartialEq, Eq)]
pub enum Owing {
    Owed,
    NotOwed,
    Undecided,
}

// spec: context-kit/SPEC.md §bin/env-probe — a registered name with no `REGISTRY` row is a
// consumer-declared shell gate and contributes nothing
pub fn owed(element: &str, selection: Option<&Selection>) -> Owing {
    let e = parse(element);
    let audience = e.audience.as_str();
    if audience.is_empty() {
        return Owing::Owed;
    }
    if audience == CONTRIBUTOR {
        return Owing::NotOwed;
    }
    let Some(sel) = selection else {
        return Owing::Undecided;
    };
    // spec: context-kit/SPEC.md §bin/env-probe — a `derived` audience that resolved to nothing is
    // undecided, never not-owed: an empty answer is a derivation that reached no kit root to read,
    // and reporting that as *you do not owe this* is the fail-open the derivation exists to close
    if audience == DERIVED && sel.derived.is_empty() {
        return Owing::Undecided;
    }
    let resolved = resolved_audience(audience, &sel.derived);
    let audience = resolved.as_str();
    let hit = if audience == REGISTERED {
        sel.gates.iter().any(|g| {
            crate::gates::needs(g).is_some_and(|reqs| reqs.iter().any(|(p, _)| *p == e.name))
        })
    } else {
        let owners = audience_kits(audience);
        sel.kits.iter().any(|k| owners.contains(&k.as_str()))
    };
    if hit {
        Owing::Owed
    } else {
        Owing::NotOwed
    }
}

// spec: context-kit/SPEC.md §bin/env-probe — the roster's home, named for the reports that cite
// where a verdict came from; a caller handed no override reads `PROBE_SET` above directly.
pub fn roster() -> Result<String, String> {
    let src = crate::walk::knob_scalar("GATE_SDK_NATIVE_SRC")?;
    Ok(format!("{}/toolfloor.rs", src.trim_end_matches('/')))
}

// spec: context-kit/SPEC.md §bin/env-probe — `<name>[:<min-version>[:<impl-token>[:<audience>]]]`,
// positional, an empty field meaning unconstrained on that axis exactly as an omitted trailing one
// does, so `jq`, `jq:`, `jq::` and `jq:::` parse to one member.
pub struct Element {
    pub name: String,
    pub min: String,
    pub imp: String,
    pub audience: String,
}

pub fn parse(element: &str) -> Element {
    let mut it = element.splitn(4, ':');
    let name = it.next().unwrap_or("").to_string();
    let min = it.next().unwrap_or("").to_string();
    let imp = it.next().unwrap_or("").to_string();
    // spec: context-kit/SPEC.md §bin/env-probe — the shell reader takes `${_rest%%:*}` at every
    // step, so a fifth field is dropped rather than folded into the audience
    let audience = it
        .next()
        .unwrap_or("")
        .split(':')
        .next()
        .unwrap_or("")
        .to_string();
    Element {
        name,
        min,
        imp,
        audience,
    }
}

// spec: context-kit/SPEC.md §bin/env-probe — the grammar is parsed rather than sourced: a fixture
// path is untrusted input, so a reader of the array must not be made to execute the file. `None`
// is *no array at all*, which each caller reports against its own path.
pub fn probe_set(text: &str) -> Option<Vec<String>> {
    let line = text.lines().find(|l| l.starts_with("PROBE_SET=("))?;
    let inner = line
        .split_once('(')
        .map(|(_, r)| r)
        .unwrap_or("")
        .split(')')
        .next()
        .unwrap_or("");
    Some(inner.split_whitespace().map(String::from).collect())
}

// spec: context-kit/SPEC.md §bin/env-probe — the closed verdict set. `uncomparable` is the
// fail-closed arm and carries no field: its one cause is a banner or token the predicate cannot
// compare, whose remedy is to stop trusting the comparison.
pub enum Verdict {
    Ok,
    Absent,
    Below { found: String, floor: String },
    WrongImpl { found: String },
    Uncomparable,
}

impl Verdict {
    // spec: context-kit/SPEC.md §bin/env-probe — the shell predicate's stdout word-for-word, which
    // is what a caller reading it with `read -r _kind _found _floor` consumes.
    pub fn rendered(&self) -> String {
        match self {
            Verdict::Ok => "ok".to_string(),
            Verdict::Absent => "absent".to_string(),
            Verdict::Below { found, floor } => format!("below {} {}", found, floor),
            Verdict::WrongImpl { found } => format!("wrong-impl {}", found),
            Verdict::Uncomparable => "uncomparable".to_string(),
        }
    }
}

// spec: context-kit/SPEC.md §bin/env-probe — the banner's first dotted-version token, bash's
// `[[ $b =~ ([0-9]+(\.[0-9]+)+) ]]`; the crate's POSIX matcher reports the same leftmost-longest
// span, so the two holders agree on a banner carrying several candidates.
pub fn version(banner: &str) -> String {
    let re = match crate::ere::Ere::compile("[0-9]+(\\.[0-9]+)+") {
        Ok(r) => r,
        Err(_) => return String::new(),
    };
    match re.find(banner) {
        Some((s, e)) => banner[s..e].to_string(),
        None => String::new(),
    }
}

// spec: context-kit/SPEC.md §bin/env-probe — the first word of the banner, bash's
// `${banner%%[[:space:]]*}`: the implementation's own name, which is what a `wrong-impl` verdict
// reports back.
fn first_word(banner: &str) -> String {
    match banner.find(char::is_whitespace) {
        Some(i) => banner[..i].to_string(),
        None => banner.to_string(),
    }
}

// spec: context-kit/SPEC.md §bin/env-probe — field-wise numeric, the shorter token padded with
// zero fields; a field that is not an ASCII digit run, or overflows `u64`, answers `None`.
pub fn floor_met(min: &str, found: &str) -> Option<bool> {
    let fields = |t: &str| -> Option<Vec<u64>> {
        t.split('.')
            .map(|f| {
                if f.is_empty() || !f.bytes().all(|b| b.is_ascii_digit()) {
                    return None;
                }
                f.parse::<u64>().ok()
            })
            .collect()
    };
    let (m, f) = (fields(min)?, fields(found)?);
    for i in 0..m.len().max(f.len()) {
        let (a, b) = (m.get(i).copied().unwrap_or(0), f.get(i).copied().unwrap_or(0));
        if a != b {
            return Some(b > a);
        }
    }
    Some(true)
}

// spec: context-kit/SPEC.md §bin/env-probe — `tool_floor_check <element> <banner>`, arm for arm
// and in its order: an empty banner is `absent`, the implementation token is a substring test on
// the banner, an unconstrained member is `ok`, and every comparison failure is `uncomparable`.
pub fn check(element: &str, banner: &str) -> Verdict {
    let e = parse(element);
    if banner.is_empty() {
        return Verdict::Absent;
    }
    if !e.imp.is_empty() && !banner.contains(&e.imp) {
        return Verdict::WrongImpl {
            found: first_word(banner),
        };
    }
    if e.min.is_empty() {
        return Verdict::Ok;
    }
    let found = version(banner);
    if found.is_empty() {
        return Verdict::Uncomparable;
    }
    match floor_met(&e.min, &found) {
        None => Verdict::Uncomparable,
        Some(true) => Verdict::Ok,
        Some(false) => Verdict::Below {
            found,
            floor: e.min,
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn selection(kits: &[&str], gates: &[&str]) -> Selection {
        derived_selection(kits, gates, &["context-kit", "drift-kit", "guard-kit"])
    }

    fn derived_selection(kits: &[&str], gates: &[&str], derived: &[&str]) -> Selection {
        Selection {
            kits: kits.iter().map(|s| s.to_string()).collect(),
            gates: gates.iter().map(|s| s.to_string()).collect(),
            derived: derived.iter().map(|s| s.to_string()).collect(),
        }
    }

    // spec: context-kit/SPEC.md §bin/env-probe — the authoring tree's kit names and the audience
    // derived over them, as absolute roots: the crate's own cwd is `native/`, so a root spelled
    // relative to the repo is not one this process can open
    fn authoring_tree() -> (Vec<String>, Vec<String>) {
        let repo = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .expect("the crate sits under the repo root");
        let sdk = crate::walk::child(repo, "gate-sdk").display().to_string();
        let kits: Vec<String> = crate::walk::kit_roots_rel_from(&sdk, "")
            .expect("cannot derive the kit roots")
            .iter()
            .map(|r| r.rsplit('/').next().unwrap_or(r).to_string())
            .collect();
        let roots: Vec<String> =
            kits.iter().map(|k| crate::walk::child(repo, k).display().to_string()).collect();
        let derived = derived_audience_at(&repo.display().to_string(), &roots, &sdk, None)
            .expect("the derivation could not run");
        (kits, derived)
    }

    fn owed_names(sel: Option<&Selection>, want: Owing) -> Vec<String> {
        PROBE_SET
            .iter()
            .filter(|e| owed(e, sel) == want)
            .map(|e| parse(e).name)
            .collect()
    }

    // spec: context-kit/SPEC.md §bin/env-probe — the owed-predicate over each arm: an unselected
    // kit and a gate set naming no requirement owe the unconditional members alone
    #[test]
    fn a_conditional_member_is_owed_only_where_the_selection_reaches_it() {
        let base = selection(&["gate-sdk"], &["check-core-files", "check-no-such-gate"]);
        assert_eq!(owed_names(Some(&base), Owing::Owed), vec!["git"]);
        let prose = selection(&["gate-sdk", "canon-kit"], &[]);
        assert_eq!(owed_names(Some(&prose), Owing::Owed), vec!["git"]);
        let guarded = selection(&["gate-sdk", "guard-kit"], &[]);
        assert_eq!(owed_names(Some(&guarded), Owing::Owed), vec!["bash", "git"]);
        // spec: context-kit/SPEC.md §bin/env-probe — the narrowing the derivation lands: a
        // selection carrying lifecycle-kit alone reached `bash` under the hand-held list and
        // reaches it under no derivation, lifecycle-kit shipping no file a host runs with bash
        let staged = selection(&["gate-sdk", "lifecycle-kit"], &[]);
        assert_eq!(owed_names(Some(&staged), Owing::Owed), vec!["git"]);
        let linted = selection(&["gate-sdk"], &["check-action-run-shell"]);
        assert_eq!(owed_names(Some(&linted), Owing::Owed), vec!["git", "shellcheck"]);
        assert_eq!(owed_names(None, Owing::Undecided), vec!["bash", "curl", "shellcheck"]);
        assert_eq!(owed_names(None, Owing::NotOwed), vec!["jq", "cargo"]);
    }

    // spec: context-kit/SPEC.md §bin/env-probe — a kit list is the union of its names, and a name
    // that is only a substring of a listed one owes nothing
    #[test]
    fn a_kit_list_audience_is_owed_where_any_listed_kit_is_selected() {
        let e = "tool:::alpha-kit+beta-kit";
        assert_eq!(owed(e, Some(&selection(&["beta-kit"], &[]))), Owing::Owed);
        assert_eq!(owed(e, Some(&selection(&["alpha-kit", "gamma-kit"], &[]))), Owing::Owed);
        assert_eq!(owed(e, Some(&selection(&["alpha", "beta-kit-x"], &[]))), Owing::NotOwed);
        assert_eq!(owed(e, None), Owing::Undecided);
    }

    // spec: context-kit/SPEC.md §bin/env-probe — the audience value set is closed: each kit name a
    // value lists names a kit root the authoring tree carries, so a misspelling cannot leave every floor
    #[test]
    fn every_audience_value_is_closed_over_the_kit_roots() {
        let _knobs = crate::knobenv::lock();
        let (kits, derived) = authoring_tree();
        assert!(kits.iter().any(|k| k == "guard-kit"), "the kit-root derivation found {:?}", kits);
        let offenders: Vec<String> = PROBE_SET
            .iter()
            .map(|e| parse(e).audience)
            .map(|a| resolved_audience(&a, &derived))
            .filter(|a| !a.is_empty() && a != CONTRIBUTOR && a != REGISTERED && a != DERIVED)
            .flat_map(|a| audience_kits(&a).into_iter().map(String::from).collect::<Vec<_>>())
            .filter(|k| !kits.contains(k))
            .collect();
        assert!(offenders.is_empty(), "audience values naming no kit root: {:?}", offenders);
    }

    // spec: context-kit/SPEC.md §bin/env-probe — the predicate is total over the kit roots and
    // answers from the tree rather than from a list: the authoring tree's own value, measured
    // here rather than spelled anywhere over the kit-root arms, and the floor-holder narrowed past
    #[test]
    fn the_bash_audience_derives_from_the_kit_roots_and_narrows_past_the_floor_holder() {
        let _knobs = crate::knobenv::lock();
        let repo = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .expect("the crate sits under the repo root");
        let sdk = crate::walk::child(repo, "gate-sdk").display().to_string();
        let (kits, _) = authoring_tree();
        let roots: Vec<String> = kits.iter().map(|k| crate::walk::child(repo, k).display().to_string()).collect();
        let derived = kit_arms_at(&repo.display().to_string(), &roots, &sdk)
            .expect("the derivation could not run");
        assert_eq!(
            derived,
            Some(Vec::new()),
            "a kit root ships a bash surface again, or none was read: name the kit on the page's row"
        );
        let floor_only = kit_arms_at(&repo.display().to_string(), std::slice::from_ref(&sdk), &sdk)
            .expect("the derivation could not run");
        assert_eq!(floor_only, None, "the floor-holder alone is no kit root read");
    }

    // spec: context-kit/SPEC.md §bin/env-probe — the two kit-root arms still fire: a kit shipping
    // a bash-led hook template or a bash script joins, and a kit shipping an exec-form one does not
    #[test]
    fn a_kit_root_shipping_a_bash_surface_joins_the_kit_arms() {
        let _knobs = crate::knobenv::lock();
        let anchor = crate::scratch::temp(format!("toolfloor-kit-arms.{}", std::process::id()));
        let sdk = crate::walk::child(&anchor, "gate-sdk").display().to_string();
        for (kit, file, body) in [
            ("a-kit", "templates/settings.json", "{\"hooks\":[{\"type\":\"command\",\"command\":\"bash x.sh\"}]}"),
            ("b-kit", "bin/tool.sh", "#!/usr/bin/env bash\ntrue\n"),
            ("c-kit", "templates/settings.json", "{\"hooks\":[{\"type\":\"command\",\"command\":\"${CLAUDE_PROJECT_DIR}/bin/gates\",\"args\":[\"--hook\",\"x\"]}]}"),
        ] {
            let path = anchor.join(kit).join(file);
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            std::fs::write(path, body).unwrap();
        }
        let a = anchor.display().to_string();
        let roots = |kits: &[&str]| -> Vec<String> {
            kits.iter().map(|k| crate::walk::child(&anchor, k).display().to_string()).collect()
        };
        assert_eq!(
            kit_arms_at(&a, &roots(&["a-kit", "b-kit", "c-kit"]), &sdk).unwrap(),
            Some(vec!["a-kit".to_string(), "b-kit".to_string()])
        );
        assert_eq!(kit_arms_at(&a, &roots(&["c-kit"]), &sdk).unwrap(), Some(Vec::new()));
        assert_eq!(kit_arms_at(&a, &roots(&["absent-kit"]), &sdk).unwrap(), None);
        let _ = std::fs::remove_dir_all(&anchor);
    }

    // spec: context-kit/SPEC.md §bin/env-probe — the third arm: the fence-executing gate's owner
    // joins exactly when the anchor's own docs carry a marked fence, and a marker inside a kit root
    // is pruned as the gate prunes it
    #[test]
    fn a_marked_fence_in_the_anchors_docs_brings_the_gates_owner_into_the_audience() {
        let _knobs = crate::knobenv::lock();
        let anchor = crate::scratch::temp(format!("toolfloor-fence.{}", std::process::id()));
        let kit = anchor.join("canon-kit");
        std::fs::create_dir_all(&kit).unwrap();
        let marked = "# x\n\n<!-- fence-runnable -->\n```bash\ntrue\n```\n";
        std::fs::write(kit.join("README.md"), marked).unwrap();
        std::fs::write(anchor.join("README.md"), "# x\n\n```bash\ntrue\n```\n").unwrap();
        let a = anchor.display().to_string();
        let roots = vec![kit.display().to_string()];
        let sdk = crate::walk::child(&anchor, "gate-sdk").display().to_string();
        assert!(derived_audience_at(&a, &roots, &sdk, None).unwrap().is_empty());
        std::fs::write(anchor.join("README.md"), marked).unwrap();
        assert_eq!(derived_audience_at(&a, &roots, &sdk, None).unwrap(), vec!["canon-kit"]);
        assert!(derived_audience_at(&a, &[], &sdk, None).unwrap().is_empty());
        let _ = std::fs::remove_dir_all(&anchor);
    }

    // spec: context-kit/SPEC.md §bin/env-probe — the fourth arm: a registered member resolving to a
    // `.sh` in the gates dir owes `bash` through the floor-holder, and nothing else here does
    #[test]
    fn a_registered_shell_gate_in_the_gates_dir_brings_the_floor_holder_into_the_audience() {
        let _knobs = crate::knobenv::lock();
        let anchor = crate::scratch::temp(format!("toolfloor-shell-gate.{}", std::process::id()));
        let gates = anchor.join("scripts");
        let sdk = anchor.join("gate-sdk");
        let kit = anchor.join("other-kit");
        std::fs::create_dir_all(&gates).unwrap();
        std::fs::create_dir_all(sdk.join("checks")).unwrap();
        std::fs::create_dir_all(kit.join("checks")).unwrap();
        let a = anchor.display().to_string();
        let s = sdk.display().to_string();
        let roots = vec![s.clone(), kit.display().to_string()];
        let derive = |g: Option<&str>| derived_audience_at(&a, &roots, &s, g).unwrap();
        let list = |body: &str| std::fs::write(gates.join("gates.list"), body).unwrap();

        list("check-x\n");
        std::fs::write(gates.join("check-x.sh"), "echo x\n").unwrap();
        assert_eq!(derive(Some("scripts")), vec!["gate-sdk"]);
        assert!(derive(None).is_empty(), "no gates dir passed");
        std::fs::remove_file(gates.join("check-x.sh")).unwrap();
        std::fs::write(gates.join("check-x.gate"), "argv: x\n").unwrap();
        assert!(derive(Some("scripts")).is_empty(), "a .gate declaration");

        list("");
        std::fs::write(gates.join("check-y.sh"), "echo y\n").unwrap();
        assert!(derive(Some("scripts")).is_empty(), "an unregistered .sh");

        list("check-z\n");
        std::fs::write(kit.join("checks").join("check-z.sh"), "echo z\n").unwrap();
        assert!(derive(Some("scripts")).is_empty(), "a member resolving into a kit's checks/");
        let _ = std::fs::remove_dir_all(&anchor);

        let sel = derived_selection(&["gate-sdk"], &[], &["gate-sdk"]);
        assert_eq!(owed("bash:4.3::derived", Some(&sel)), Owing::Owed);
    }

    // spec: context-kit/SPEC.md §bin/env-probe — `under` synthesizes no separator, the property
    // whose absence broke `init` on Windows. It pins the cause, not the symptom: no test on a
    // POSIX host reproduces that failure, and the commit landing this says so rather than implying.
    #[test]
    fn under_appends_no_separator_and_joins_as_a_path() {
        use std::path::PathBuf;
        let anchor = "/a/b";
        assert_eq!(under(anchor, "/x/y"), PathBuf::from("/x/y"));
        assert_eq!(under(anchor, "c-kit"), PathBuf::from("/a/b").join("c-kit"));
        assert!(under(anchor, "c-kit").strip_prefix(anchor).is_ok());
        assert!(under(anchor, "/x/y").strip_prefix(anchor).is_err());
        assert!(!PathBuf::from("/a/b/c-kit-extra/f").starts_with(under(anchor, "c-kit")));
    }

    // spec: context-kit/SPEC.md §bin/env-probe — the two arms read a spawn and not a substring: a
    // `pwsh` interpreter carries `sh` and does not qualify, and a settings template qualifies its
    // own kit on the interpreter word its hook command is spawned with
    #[test]
    fn each_arm_of_the_predicate_reads_a_spawn_rather_than_a_substring() {
        assert!(is_bash_shebang("#!/usr/bin/env bash\nset -eu\n"));
        assert!(is_bash_shebang("#!/bin/bash"));
        assert!(!is_bash_shebang("#!/usr/bin/env pwsh"));
        assert!(!is_bash_shebang("#!/bin/sh"));
        assert!(!is_bash_shebang("# bash is discussed here, not run"));
        assert!(spawns_bash_in_settings(
            "{\"hooks\":[{\"type\":\"command\",\"command\":\"bash scripts/guard.sh\"}]}"
        ));
        assert!(!spawns_bash_in_settings(
            "{\"hooks\":[{\"type\":\"command\",\"command\":\"scripts/checkwright-gates --hook x\"}]}"
        ));
        assert!(!spawns_bash_in_settings("{\"//\":\"run bash scripts/x.sh yourself\"}"));
    }

    // spec: context-kit/SPEC.md §bin/env-probe — a derived audience that resolved to nothing is
    // undecided rather than not-owed, which is the fail-open the derivation exists to close
    #[test]
    fn an_underived_audience_is_undecided_rather_than_not_owed() {
        let e = "bash:4.3::derived";
        let empty = derived_selection(&["gate-sdk", "guard-kit"], &[], &[]);
        assert_eq!(owed(e, Some(&empty)), Owing::Undecided);
        let full = derived_selection(&["gate-sdk", "guard-kit"], &[], &["guard-kit"]);
        assert_eq!(owed(e, Some(&full)), Owing::Owed);
        let other = derived_selection(&["gate-sdk", "canon-kit"], &[], &["guard-kit"]);
        assert_eq!(owed(e, Some(&other)), Owing::NotOwed);
        assert_eq!(resolved_audience(DERIVED, &["a-kit".into(), "b-kit".into()]), "a-kit+b-kit");
        assert_eq!(resolved_audience(CONTRIBUTOR, &["a-kit".into()]), CONTRIBUTOR);
    }

    // spec: context-kit/SPEC.md §bin/env-probe — the three spellings of an unconstrained member
    // are one member, and a fifth field is dropped rather than folded into the audience
    #[test]
    fn every_empty_trailing_field_parses_to_the_same_member() {
        for e in ["jq", "jq:", "jq::", "jq:::"] {
            let p = parse(e);
            assert_eq!((p.name.as_str(), p.min.as_str(), p.imp.as_str(), p.audience.as_str()), ("jq", "", "", ""));
        }
        let p = parse("cargo:1.71::contributor");
        assert_eq!((p.min.as_str(), p.imp.as_str(), p.audience.as_str()), ("1.71", "", "contributor"));
        let p = parse("sort::coreutils:contributor:extra");
        assert_eq!((p.imp.as_str(), p.audience.as_str()), ("coreutils", "contributor"));
    }

    // spec: context-kit/SPEC.md §bin/env-probe — the array is read out of the library as text, and
    // a file carrying no array at all is distinguishable from one carrying an empty one
    #[test]
    fn the_roster_reads_out_of_the_librarys_array_line() {
        assert_eq!(
            probe_set("x=1\nPROBE_SET=(bash:4.3 git sort::coreutils)\ny=2\n"),
            Some(vec!["bash:4.3".to_string(), "git".to_string(), "sort::coreutils".to_string()])
        );
        assert_eq!(probe_set("PROBE_SET=()\n"), Some(Vec::new()));
        assert_eq!(probe_set("nothing here\n"), None);
    }

    // spec: context-kit/SPEC.md §bin/env-probe — the version token is leftmost-longest, so a
    // banner whose first digit run carries no dot does not shadow the version further along it
    #[test]
    fn the_version_token_is_the_first_dotted_run() {
        assert_eq!(version("GNU Awk 5.3.1, API 4.0"), "5.3.1");
        assert_eq!(version("GNU bash, version 5.2.37(1)-release"), "5.2.37");
        assert_eq!(version("mawk 1.3.4 20240905"), "1.3.4");
        assert_eq!(version("GNU bash, no version here"), "");
        assert_eq!(version("12 items, 3.4 left"), "3.4");
    }

    // spec: context-kit/SPEC.md §bin/env-probe — numeric fields rather than a lexical comparison,
    // and a token outside the digit-run grammar is uncomparable rather than ordered
    #[test]
    fn the_floor_compares_numeric_fields_padded_with_zeros() {
        assert_eq!(floor_met("4.3", "5.2.21"), Some(true));
        assert_eq!(floor_met("4.3", "4.2.46"), Some(false));
        assert_eq!(check("bash:4.3", "GNU bash, version 4.2.46(1)-release").rendered(), "below 4.2.46 4.3");
        assert_eq!(floor_met("1.71", "1.71"), Some(true));
        assert_eq!(floor_met("4.3", "4.3.0"), Some(true));
        assert_eq!(floor_met("4.10", "4.9"), Some(false));
        assert_eq!(floor_met("4.3", "4.99999999999999999999999"), None);
        assert_eq!(floor_met("4.3", "4.3-rc1"), None);
    }

    // spec: context-kit/SPEC.md §bin/env-probe — the closed verdict set, each arm reached: the
    // fail-closed one on a banner the predicate cannot parse
    #[test]
    fn the_predicate_answers_from_the_closed_verdict_set() {
        assert_eq!(check("bash:4.3", "").rendered(), "absent");
        assert_eq!(check("sort::coreutils", "sort (GNU coreutils) 9.4").rendered(), "ok");
        assert_eq!(check("sort::coreutils", "BusyBox v1.36.1").rendered(), "wrong-impl BusyBox");
        assert_eq!(check("awk", "mawk 1.3.4").rendered(), "ok");
        assert_eq!(check("git", "git version 2.4").rendered(), "ok");
        assert_eq!(
            check("bash:4.3", "GNU bash, version 3.2.57(1)-release").rendered(),
            "below 3.2.57 4.3"
        );
        assert_eq!(check("bash:4.3", "GNU bash, no version").rendered(), "uncomparable");
    }

    // spec: context-kit/SPEC.md §bin/env-probe — each measured floor compares against the banner
    // its tool really prints, the version buried past a first line included
    #[test]
    fn each_measured_floor_reads_its_tools_own_banner() {
        let floor = |name: &str| {
            PROBE_SET
                .iter()
                .find(|e| parse(e).name == name)
                .expect("a floored member left the roster")
                .to_string()
        };
        assert_eq!(check(&floor("git"), "git version 2.7.4").rendered(), "below 2.7.4 2.15");
        assert_eq!(check(&floor("git"), "git version 2.43.0.windows.1").rendered(), "ok");
        assert_eq!(
            check(&floor("curl"), "curl 5.8 (i386-pc-linux) libcurl 5.8").rendered(),
            "below 5.8 5.9"
        );
        let sc = "ShellCheck - shell script analysis tool\nversion: 0.5.0\nlicense: GNU GPL v3\n";
        assert_eq!(check(&floor("shellcheck"), sc).rendered(), "below 0.5.0 0.6");
        assert_eq!(check(&floor("shellcheck"), &sc.replace("0.5.0", "0.6.0")).rendered(), "ok");
        assert_eq!(check(&floor("jq"), "jq-1.4").rendered(), "below 1.4 1.5");
    }
}
