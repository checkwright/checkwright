// spec: guard-kit/SPEC.md §compare-settings-allow — the redundancy and breadth questions over one
// match core, `guard::allow_match` with its arguments swapped, the dead-path question over context-kit's
// extraction predicate, then five over the user-level file; an advisory, so every report path is 0.
use crate::emit::agent_tiers;
use crate::exit::Fault;
use crate::gates::settings_paths;
use crate::guard;
use crate::hook::{self, binding};
use crate::sessions;
use crate::walk;
use serde_json::Value;
use std::path::{Path, PathBuf};

// spec: guard-kit/SPEC.md §compare-settings-allow — the guard-kit rows the arm reads, and the
// delegation-kit one naming the agent definitions
pub const KNOBS: &[&str] = &[
    "GUARD_KIT_SETTINGS",
    "GUARD_KIT_SETTINGS_LOCAL",
    "GUARD_KIT_BREADTH_PROBES",
    "GUARD_KIT_BREADTH_DECLARED",
    "GUARD_KIT_SETTINGS_USER",
    "GUARD_KIT_RO_FORMS",
    "DELEGATION_KIT_AGENT_DIR",
];

// spec: gate-sdk/SPEC.md §The bin/-tool contract — the usage the operand refusal prints. An
// `--emit-` member gets no front-end `case` arm and so no named help line, which is why the usage
// lives at the member's own shape refusal rather than retiring to the substrate.
pub const USAGE: &str = "usage: --emit compare-settings-allow [--count]";

const REDUNDANCY_HEADER: &str =
    "=== settings allowlist redundancy (advisory \u{2014} prune candidates) ===";
const DEAD_PATH_HEADER: &str =
    "=== settings allowlist dead paths (advisory \u{2014} prune candidates) ===";
const BREADTH_HEADER: &str =
    "=== settings allowlist breadth (advisory \u{2014} narrowing candidates) ===";
const DECLARED_HEADER: &str =
    "=== settings allowlist breadth (advisory \u{2014} declared intended) ===";
const USER_HEADER: &str = "=== user-level settings (advisory \u{2014} review candidates) ===";
const USER_OFF: &str = "off";

// spec: guard-kit/SPEC.md §compare-settings-allow — the three readings of an allow list, kept
// apart because an unreadable file must not degrade into an empty one and print a clean line the
// document does not support.
pub(crate) enum AllowRead {
    Absent,
    Unparseable,
    Entries(Vec<String>),
}

// spec: guard-kit/SPEC.md §compare-settings-allow — `.permissions.allow[]?` read in-crate with
// `serde_json`: this member spawns no external program at all, so no machine that merely lacks a
// tool can turn a populated allowlist into an empty one.
pub(crate) fn read_allow(path: &str) -> AllowRead {
    let bytes = match std::fs::read(path) {
        Ok(b) => b,
        Err(_) => return AllowRead::Absent,
    };
    let doc: Value = match serde_json::from_str(&String::from_utf8_lossy(&bytes)) {
        Ok(d) => d,
        Err(_) => return AllowRead::Unparseable,
    };
    AllowRead::Entries(allow_entries(&doc))
}

fn allow_entries(doc: &Value) -> Vec<String> {
    binding::allow_array(doc)
        .map(|a| a.iter().filter_map(Value::as_str).map(String::from).collect())
        .unwrap_or_default()
}

// spec: guard-kit/SPEC.md §compare-settings-allow — `redundant` and `too_broad` are `--count`'s
// two integers; `declared` and `dead` (with its `checked` count) print in their own sections and
// deliberately reach neither.
struct Report {
    redundant: Vec<String>,
    too_broad: Vec<String>,
    declared: Vec<String>,
    dead: Vec<String>,
    checked: usize,
}

// spec: guard-kit/SPEC.md §compare-settings-allow — redundancy asks whether a committed glob
// already grants a local entry; breadth is the same predicate with the arguments swapped, then
// partitioned on an exact-string declaration lookup.
fn partition(
    local: &[String],
    committed: &[String],
    probes: &[String],
    declarations: &[(String, String)],
) -> Report {
    let mut r = Report {
        redundant: Vec::new(),
        too_broad: Vec::new(),
        declared: Vec::new(),
        dead: Vec::new(),
        checked: 0,
    };
    for entry in local.iter().filter(|e| !e.is_empty()) {
        if let Some(pat) = committed
            .iter()
            .filter(|p| !p.is_empty())
            .find(|p| guard::allow_match(entry, p))
        {
            r.redundant
                .push(format!("{}  \u{2286}  {}", entry, pat));
        }
    }
    for entry in local.iter().filter(|e| !e.is_empty()) {
        let Some(probe) = probes
            .iter()
            .filter(|p| !p.is_empty())
            .find(|p| guard::allow_match(p, entry))
        else {
            continue;
        };
        match declarations.iter().find(|(k, _)| k == entry) {
            Some((_, reason)) => r.declared.push(format!(
                "{}  \u{2287}  {}  \u{2014} {}",
                entry, probe, reason
            )),
            None => r
                .too_broad
                .push(format!("{}  \u{2287}  {}", entry, probe)),
        }
    }
    r
}

// spec: guard-kit/SPEC.md §compare-settings-allow — the third question, over context-kit's
// extraction predicate called rather than copied; an absolute token resolves as written, any other
// against `root`. Returns the dead rows and the checked count.
fn dead_paths(local: &[String], root: &Path) -> (Vec<String>, usize) {
    let mut dead = Vec::new();
    let mut checked = 0usize;
    for entry in local {
        let Some(cand) = settings_paths::literal_script_path(entry) else {
            continue;
        };
        checked += 1;
        let target = if walk::path_root(cand).is_some() {
            Path::new(cand).to_path_buf()
        } else {
            root.join(cand)
        };
        if !target.is_file() {
            dead.push(format!("{} \u{2014} no such file: {}", entry, cand));
        }
    }
    (dead, checked)
}

fn dead_path_section(dead: &[String], checked: usize, local_path: &str, out: &mut String) {
    out.push_str(DEAD_PATH_HEADER);
    out.push('\n');
    if dead.is_empty() {
        out.push_str(&format!(
            "no dead-path local entries ({} literal .sh grant(s) in {} resolve)\n",
            checked, local_path
        ));
        return;
    }
    out.push_str(&format!(
        "{} local allow entr(ies) grant a script that does not exist \u{2014} safe to prune from {}:\n",
        dead.len(),
        local_path
    ));
    listing(dead, out);
    out.push_str("help: a script moved or deleted since the grant was taken strands it \u{2014}\n");
    out.push_str("      repoint each listed entry at its replacement, or remove it.\n");
}

fn listing(rows: &[String], out: &mut String) {
    out.push('\n');
    for row in rows {
        out.push_str(&format!("  {}\n", row));
    }
    out.push('\n');
}

// spec: guard-kit/SPEC.md §compare-settings-allow — a declared glob is not dropped from the
// report: it moves out of the narrowing set and prints with its reason, so the ruling has a reader.
fn declared_section(r: &Report, out: &mut String) {
    if r.declared.is_empty() {
        return;
    }
    if !r.too_broad.is_empty() {
        out.push('\n');
    }
    out.push_str(DECLARED_HEADER);
    out.push('\n');
    out.push_str(&format!(
        "{} over-broad local allow entr(ies) whose breadth was ruled intended:\n",
        r.declared.len()
    ));
    listing(&r.declared, out);
    out.push_str("help: no narrowing is owed \u{2014} each glob on the left auto-allows the probe beside\n");
    out.push_str("      it, and that breadth was ruled intended. The ruling lives with the probes\n");
    out.push_str("      in the committed guard-kit config, as a GUARD_KIT_BREADTH_DECLARED entry.\n");
    out.push_str("      A declaration is keyed on the exact glob string it ruled, so re-spelling\n");
    out.push_str("      or narrowing that glob returns the entry to the narrowing candidates.\n");
}

// spec: guard-kit/SPEC.md §compare-settings-allow — an over-broad set that is entirely declared
// prints the declared section and no narrowing section: the clean line would be false there.
fn breadth_section(r: &Report, local_path: &str, out: &mut String) {
    if r.too_broad.is_empty() && !r.declared.is_empty() {
        declared_section(r, out);
        return;
    }
    out.push_str(BREADTH_HEADER);
    out.push('\n');
    if r.too_broad.is_empty() {
        out.push_str(&format!(
            "no over-broad local entries (no configured probe is auto-allowed by a {} glob)\n",
            local_path
        ));
        return;
    }
    out.push_str(&format!(
        "{} local allow entr(ies) auto-allow a configured probe \u{2014} candidates to narrow in {}:\n",
        r.too_broad.len(),
        local_path
    ));
    listing(&r.too_broad, out);
    out.push_str("help: narrow each listed glob on the left, or record that the breadth is\n");
    out.push_str("      intended \u{2014} the probe on the right witnesses what it auto-allows.\n");
    out.push_str("      Probes are witnesses, not a roster: no completeness is claimed, so an\n");
    out.push_str("      empty report is not a proof that every local glob is narrow enough.\n");
    declared_section(r, out);
}

fn redundancy_section(r: &Report, local_path: &str, out: &mut String) {
    out.push_str(REDUNDANCY_HEADER);
    out.push('\n');
    if r.redundant.is_empty() {
        out.push_str(&format!(
            "no redundant local entries (every {} allow entry adds coverage)\n",
            local_path
        ));
        return;
    }
    out.push_str(&format!(
        "{} local allow entr(ies) already granted by a committed glob \u{2014} safe to prune from {}:\n",
        r.redundant.len(),
        local_path
    ));
    listing(&r.redundant, out);
    out.push_str(&format!(
        "help: remove each listed entry from {} \u{2014} the committed pattern on the\n",
        local_path
    ));
    out.push_str("      right already grants it (run at the close triage's prune step).\n");
}

fn render(local_path: &str, r: &Report, probes: &[String], count_only: bool) -> String {
    if count_only {
        return format!("{} {}\n", r.redundant.len(), r.too_broad.len());
    }
    let mut out = String::new();
    redundancy_section(r, local_path, &mut out);
    out.push('\n');
    dead_path_section(&r.dead, r.checked, local_path, &mut out);
    // spec: guard-kit/SPEC.md §Layout and configuration — an empty probe set omits the whole
    // breadth section rather than printing a clean line, which is what keeps a consumer that
    // declared no vocabulary from reading silence as coverage.
    if probes.is_empty() {
        return out;
    }
    out.push('\n');
    breadth_section(r, local_path, &mut out);
    out
}

// spec: guard-kit/SPEC.md §compare-settings-allow — the no-overlay reading: the header and
// `no <path> — nothing to compare`, or `0 0` under `--count`. An overlay that exists but cannot be
// parsed takes this same path, because an unreadable overlay is not an overlay that grants nothing.
fn no_overlay(local_path: &str, count_only: bool) -> String {
    if count_only {
        return "0 0\n".to_string();
    }
    format!(
        "{}\nno {} \u{2014} nothing to compare\n",
        REDUNDANCY_HEADER, local_path
    )
}

// spec: guard-kit/SPEC.md §compare-settings-allow — the user-level file: `off` is no file, an empty knob
// the user-scope file; the path to open, `None` where its home is unset, beside the spelling to print
fn user_file(knob: &str, config_dir: &str, home: Option<&str>) -> Option<(Option<String>, String)> {
    let shown = match knob {
        USER_OFF => return None,
        "" if config_dir.is_empty() => format!("~/{}/{}", binding::CONFIG_HOME_DEFAULT, binding::SETTINGS_FILE),
        "" => format!("{}/{}", config_dir, binding::SETTINGS_FILE),
        named => named.to_string(),
    };
    let open = match shown.strip_prefix("~/") {
        Some(rest) => home.map(|h| format!("{}/{}", h, rest)),
        None => Some(shown.clone()),
    };
    let shown = open.clone().unwrap_or(shown);
    Some((open, shown))
}

// spec: guard-kit/SPEC.md §compare-settings-allow — a rule's path on this host, absolute or `~/`-led;
// `None` for a relative one
fn rooted(token: &str, home: Option<&str>) -> Option<String> {
    guard::prior_art::resolve(token, home, "", cfg!(windows))
}

#[derive(Default)]
struct UserReport {
    rules: usize,
    checked: usize,
    skipped: usize,
    dead: Vec<String>,
    write_form: Vec<String>,
    declared: Vec<String>,
    lost: Vec<String>,
    shadowed: Vec<String>,
    project: Vec<String>,
    unread: Option<String>,
}

fn user_dead_paths(rules: &[String], home: Option<&str>, r: &mut UserReport) {
    for rule in rules {
        let Some(cand) = settings_paths::literal_script_path(rule) else { continue };
        let Some(target) = rooted(cand, home) else {
            r.skipped += 1;
            continue;
        };
        r.checked += 1;
        if !Path::new(&target).is_file() {
            r.dead.push(format!("{} \u{2014} no such file: {}", rule, cand));
        }
    }
}

// spec: guard-kit/SPEC.md §compare-settings-allow — a wildcard shell rule's command word is a read-only
// tool with a write or execute form; the word ends at a wildcard glued to it, and a PowerShell rule's
// word is lower-cased, its match being case-insensitive
fn write_form(rule: &str, forms: &[(String, String)]) -> Option<String> {
    let folded = binding::powershell_rule_inner(rule).map(str::to_ascii_lowercase);
    let inner = folded.as_deref().or_else(|| binding::shell_rule_inner(rule))?;
    if !inner.contains('*') {
        return None;
    }
    let body = inner.strip_suffix(binding::PREFIX_IDIOM).unwrap_or(inner);
    let tokens: Vec<&str> = body.split_ascii_whitespace().collect();
    let word = tokens[hook::command_index(&tokens)?];
    guard::grant::write_forms(forms, word.split('*').next().unwrap_or(word))
}

fn user_write_forms(rules: &[String], forms: &[(String, String)], declared: &[(String, String)], r: &mut UserReport) {
    for rule in rules {
        let Some(grants) = write_form(rule, forms) else { continue };
        match declared.iter().find(|(k, _)| k == rule) {
            Some((_, reason)) => r.declared.push(format!("{} \u{2014} {}", rule, reason)),
            None => r.write_form.push(format!("{} \u{2014} also grants: {}", rule, grants)),
        }
    }
}

fn lost_defaults(doc: &Value) -> Vec<String> {
    let Some(block) = doc.get(binding::AUTO_MODE) else { return Vec::new() };
    let held = |list: &&&str| {
        block.get(**list).and_then(Value::as_array).is_some_and(|l| l.iter().all(|e| e.as_str() != Some(binding::DEFAULTS_SPLICE)))
    };
    binding::AUTO_MODE_LISTS
        .iter()
        .filter(held)
        .map(|list| format!("{}.{} \u{2014} holds no {}", binding::AUTO_MODE, list, binding::DEFAULTS_SPLICE))
        .collect()
}

fn shadowed_rows(doc: &Value) -> Vec<String> {
    let mut out = Vec::new();
    for (model, row) in doc.get(binding::MODEL_MAP).and_then(Value::as_object).into_iter().flatten() {
        for key in binding::MODEL_KEYS {
            let (Some(top), Some(own)) = (doc.get(*key), row.get(*key)) else { continue };
            if top != own {
                out.push(format!("{} {} \u{2014} replaced for {} by {}[\"{}\"]: {}", key, top, model, binding::MODEL_MAP, model, own));
            }
        }
    }
    out
}

// spec: guard-kit/SPEC.md §compare-settings-allow — the subagent cache setting over each definition, its
// path and its declared lifetime, that declares another
fn shadowed_definitions(setting: &str, definitions: &[(String, String)]) -> Option<String> {
    let others: Vec<String> =
        definitions.iter().filter(|(_, own)| own != setting).map(|(path, own)| format!("{} ({})", path, own)).collect();
    (!others.is_empty()).then(|| {
        format!(
            "{} \u{2014} replaced by {}: {}",
            others.join(", "),
            binding::SUBAGENT_CACHE_TTL,
            setting
        )
    })
}

fn declared_lifetimes() -> Result<Vec<(String, String)>, String> {
    let dir = walk::knob_scalar("DELEGATION_KIT_AGENT_DIR")?;
    let definitions = agent_tiers::definitions(&dir).map_err(|f| f.message)?;
    Ok(definitions
        .into_iter()
        .filter_map(|d| agent_tiers::experimental(&d.text, agent_tiers::CACHE_TTL).map(|own| (d.path, own)))
        .collect())
}

// spec: guard-kit/SPEC.md §compare-settings-allow — the paths a rule carries: each word of what it wraps,
// an option's or an assignment's value included, the prefix idiom dropped
fn rule_paths(rule: &str, home: Option<&str>) -> Vec<String> {
    let inner = rule.split_once('(').map_or("", |(_, rest)| rest.strip_suffix(')').unwrap_or(rest));
    inner
        .strip_suffix(binding::PREFIX_IDIOM)
        .unwrap_or(inner)
        .split(|c: char| c.is_ascii_whitespace() || matches!(c, '"' | '\''))
        .filter_map(|word| rooted(word, home).or_else(|| rooted(word.split_once('=')?.1, home)))
        .collect()
}

// spec: guard-kit/SPEC.md §compare-settings-allow — the nearest repository a path stands in, none where
// that repository holds the config home itself
fn project_of(path: &str, config_home: &str) -> Option<PathBuf> {
    let root = Path::new(path).ancestors().find(|a| std::fs::symlink_metadata(walk::child(a, ".git")).is_ok())?;
    let config = Path::new(config_home);
    let holds = config.starts_with(root) || walk::same_place(config).starts_with(walk::same_place(root));
    (!holds).then(|| root.to_path_buf())
}

fn project_paths(rules: &[String], home: Option<&str>, config_home: &str) -> Vec<String> {
    let mut out = Vec::new();
    for rule in rules {
        let mut roots: Vec<String> = Vec::new();
        for path in rule_paths(rule, home) {
            let root = project_of(&path, config_home).map(|p| p.display().to_string());
            roots.extend(root.filter(|p| !roots.contains(p)));
        }
        if !roots.is_empty() {
            out.push(format!("{} \u{2014} inside the repository {}", rule, roots.join(", ")));
        }
    }
    out
}

// spec: guard-kit/SPEC.md §compare-settings-allow — one row per finding, grouped by class; the clean line
// carries the counts, and an unread definition file never leaves it standing
fn render_user(shown: &str, r: &UserReport, out: &mut String) {
    let counts = format!(
        "{} allow rule(s) read, {} script path(s) checked, {} relative one(s) skipped",
        r.rules, r.checked, r.skipped
    );
    let classes: [(&str, &[String]); 5] = [
        ("dead path \u{2014} the rule names a script that does not exist; repoint or remove it", &r.dead),
        ("write form \u{2014} the rule reads as a read and its wildcard also grants a write or a run; narrow it, or declare it in GUARD_KIT_BREADTH_DECLARED", &r.write_form),
        ("lost defaults \u{2014} the list replaces the built-in entries; add the splice unless that is meant", &r.lost),
        ("shadowed \u{2014} the value on the left does not take effect; keep the one that is meant", &r.shadowed),
        ("project path \u{2014} the rule names one project; move it to that project's own settings", &r.project),
    ];
    let found: usize = classes.iter().map(|(_, rows)| rows.len()).sum();
    if found > 0 {
        out.push_str(&format!("{} finding(s) in {} ({}):\n", found, shown, counts));
    } else if r.unread.is_none() {
        out.push_str(&format!("no findings in {} ({})\n", shown, counts));
    }
    if let Some(why) = &r.unread {
        out.push_str(&format!("cannot read the agent definitions, so their cache lifetimes are not compared: {}\n", why));
    }
    let declared = ("write form, declared intended \u{2014} no narrowing is owed", r.declared.as_slice());
    for (title, rows) in classes.into_iter().chain([declared]).filter(|(_, rows)| !rows.is_empty()) {
        out.push_str(&format!("\n{}:\n", title));
        for row in rows {
            out.push_str(&format!("  {}\n", row));
        }
    }
}

// spec: guard-kit/SPEC.md §compare-settings-allow — the user-level section, empty under `off`; a file that
// cannot be read is a line of the report and never a fault
fn user_section() -> Result<String, String> {
    let knob = walk::knob_scalar("GUARD_KIT_SETTINGS_USER")?;
    let home = std::env::var(sessions::HOME_VAR).ok().filter(|h| !h.is_empty());
    let config_dir = std::env::var(binding::CONFIG_DIR_VAR).unwrap_or_default();
    let Some((open, shown)) = user_file(&knob, &config_dir, home.as_deref()) else { return Ok(String::new()) };
    let mut out = format!("\n{}\n", USER_HEADER);
    let text = match open.map(std::fs::read) {
        Some(Err(e)) if e.kind() == std::io::ErrorKind::NotFound => {
            out.push_str(&format!("no {} \u{2014} nothing to read\n", shown));
            return Ok(out);
        }
        Some(Ok(bytes)) => bytes,
        Some(Err(_)) | None => Vec::new(),
    };
    let doc = match serde_json::from_slice::<Value>(&text) {
        Ok(d) if d.is_object() => d,
        _ => {
            out.push_str(&format!("cannot read {}\n", shown));
            return Ok(out);
        }
    };
    let forms = walk::knob_map("GUARD_KIT_RO_FORMS")?;
    let declared = walk::knob_map("GUARD_KIT_BREADTH_DECLARED")?;
    let config_home = sessions::config_home(&config_dir, home.as_deref().unwrap_or(""));
    let rules = allow_entries(&doc);
    let mut r = UserReport {
        rules: rules.len(),
        lost: lost_defaults(&doc),
        shadowed: shadowed_rows(&doc),
        project: project_paths(&rules, home.as_deref(), &config_home),
        ..UserReport::default()
    };
    user_dead_paths(&rules, home.as_deref(), &mut r);
    user_write_forms(&rules, &forms, &declared, &mut r);
    if let Some(setting) = doc.get(binding::SUBAGENT_CACHE_TTL).and_then(Value::as_str) {
        match declared_lifetimes() {
            Ok(definitions) => r.shadowed.extend(shadowed_definitions(setting, &definitions)),
            Err(why) => r.unread = Some(why),
        }
    }
    render_user(&shown, &r, &mut out);
    Ok(out)
}

// spec: gate-sdk/SPEC.md §The bin/-tool contract — the `*)` refusal crosses the port: the one
// operand is drawn from a closed set, so validating membership already validates shape.
fn parse(args: &[String]) -> Result<bool, String> {
    let mut count_only = false;
    for a in args {
        if a.is_empty() {
            continue;
        }
        if a != "--count" {
            return Err(format!("unrecognized operand: {}\n{}", a, USAGE));
        }
        count_only = true;
    }
    Ok(count_only)
}

// spec: guard-kit/SPEC.md §compare-settings-allow — `--count` prints its two integers alone; every other
// run, the no-overlay one included, closes on the user-level section
pub fn emit(args: &[String]) -> Result<String, Fault> {
    let count_only = parse(args).map_err(Fault::usage)?;
    let mut out = overlay_report(count_only)?;
    if !count_only {
        out.push_str(&user_section().map_err(Fault::refused)?);
    }
    Ok(out)
}

fn overlay_report(count_only: bool) -> Result<String, Fault> {
    let committed_path = walk::knob_scalar("GUARD_KIT_SETTINGS").map_err(Fault::refused)?;
    let local_path = walk::knob_scalar("GUARD_KIT_SETTINGS_LOCAL").map_err(Fault::refused)?;
    let local = match read_allow(&local_path) {
        AllowRead::Entries(e) => e,
        AllowRead::Absent | AllowRead::Unparseable => {
            return Ok(no_overlay(&local_path, count_only))
        }
    };
    let committed = match read_allow(&committed_path) {
        AllowRead::Entries(e) => e,
        AllowRead::Absent => Vec::new(),
        // spec: guard-kit/SPEC.md §compare-settings-allow — a committed allowlist that exists and
        // no parser can read is a refusal with the path named, never zero entries: every local
        // entry would otherwise report as adding coverage it may already have.
        AllowRead::Unparseable => {
            return Err(Fault::input(format!(
                "cannot parse {} as JSON — the committed allowlist could not be read, and reading \
                 it as empty would report every local entry as adding coverage",
                committed_path
            )))
        }
    };
    let probes = walk::knob_array("GUARD_KIT_BREADTH_PROBES").map_err(Fault::refused)?;
    let declarations = walk::knob_map("GUARD_KIT_BREADTH_DECLARED").map_err(Fault::refused)?;
    let mut r = partition(&local, &committed, &probes, &declarations);
    // spec: guard-kit/SPEC.md §compare-settings-allow — a relative token resolves against the
    // working directory, which the front-end sets to the repository root
    (r.dead, r.checked) = dead_paths(&local, Path::new("."));
    Ok(render(&local_path, &r, &probes, count_only))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn argv(a: &[&str]) -> Vec<String> {
        a.iter().map(|s| s.to_string()).collect()
    }

    // spec: gate-sdk/SPEC.md §The bin/-tool contract — the `*)` refusal crosses the port, and
    // `--help` lands at it rather than at a front-end arm this member does not have
    #[test]
    fn an_operand_outside_the_closed_set_is_refused_and_help_lands_at_the_refusal() {
        assert!(!parse(&argv(&[])).expect("an empty argv was refused"));
        assert!(parse(&argv(&["--count"])).expect("a legitimate operand was refused"));
        for bad in ["--help", "-h", "--counts", "count"] {
            let err = parse(&argv(&[bad])).expect_err("an unrecognized operand was absorbed");
            assert!(err.contains(bad), "the refusal named no offender: {}", err);
            assert!(
                err.contains("--emit compare-settings-allow"),
                "the refusal printed the holder's old spelling: {}",
                err
            );
        }
    }

    // spec: guard-kit/SPEC.md §compare-settings-allow — the breadth question is the redundancy
    // question's predicate with the arguments swapped, and the declaration lookup is on the exact
    // glob string, so a declaration one character off silences nothing
    #[test]
    fn the_partition_swaps_the_arguments_and_looks_the_declaration_up_exactly() {
        let local = vec!["Bash(git *)".to_string(), "Bash(gh *)".to_string()];
        let committed = vec!["Bash(git status)".to_string()];
        let probes = vec![
            "Bash(git reset --hard)".to_string(),
            "Bash(gh repo delete)".to_string(),
        ];
        let declared = vec![("Bash(git *)".to_string(), "sandbox repo".to_string())];
        let r = partition(&local, &committed, &probes, &declared);
        assert!(r.redundant.is_empty(), "a committed literal granted a local glob");
        assert_eq!(r.too_broad, vec!["Bash(gh *)  \u{2287}  Bash(gh repo delete)"]);
        assert_eq!(
            r.declared,
            vec!["Bash(git *)  \u{2287}  Bash(git reset --hard)  \u{2014} sandbox repo"]
        );
        let off = vec![("Bash(git*)".to_string(), "one character off".to_string())];
        let r = partition(&local, &committed, &probes, &off);
        assert!(r.declared.is_empty(), "an inexact declaration silenced an entry");
        assert_eq!(r.too_broad.len(), 2);
    }

    // spec: guard-kit/SPEC.md §compare-settings-allow — an unreadable allowlist never reads as an
    // empty one: an unparseable overlay takes the no-overlay path and an unparseable committed
    // file is a refusal, while an absent one is honestly empty
    #[test]
    fn an_unparseable_allowlist_is_distinguished_from_an_absent_one() {
        let dir = crate::scratch::temp(format!("cw-csa-{}", std::process::id()));
        std::fs::create_dir_all(&dir).expect("cannot make the fixture dir");
        let bad = dir.join("bad.json");
        std::fs::write(&bad, "{not json").expect("cannot write the fixture");
        assert!(matches!(
            read_allow(&bad.display().to_string()),
            AllowRead::Unparseable
        ));
        let good = dir.join("good.json");
        std::fs::write(&good, r#"{"permissions":{"allow":["Bash(ls)","Read(x)"]}}"#)
            .expect("cannot write the fixture");
        match read_allow(&good.display().to_string()) {
            AllowRead::Entries(e) => assert_eq!(e, vec!["Bash(ls)", "Read(x)"]),
            _ => panic!("a readable allowlist did not parse"),
        }
        assert!(matches!(
            read_allow(&walk::child(&dir, "nothing.json").display().to_string()),
            AllowRead::Absent
        ));
        std::fs::remove_dir_all(&dir).ok();
    }

    // spec: guard-kit/SPEC.md §compare-settings-allow — the dead-path set is exactly the literal
    // .sh grants that do not resolve, an absolute one as written and a relative one against the
    // root, and the checked count excludes a `*` pattern and a non-script command
    #[test]
    fn the_dead_path_set_is_the_unresolved_literal_script_grants() {
        let dir = crate::scratch::temp(format!("cw-csa-dead-{}", std::process::id()));
        std::fs::create_dir_all(dir.join("scripts")).expect("cannot make the fixture dir");
        std::fs::write(dir.join("scripts/live.sh"), "").expect("cannot write the fixture");
        let dead_abs = walk::child(&dir, "gone/abs.sh").display().to_string();
        let local = vec![
            "Bash(bash scripts/live.sh)".to_string(),
            "Bash(bash scripts/gone.sh)".to_string(),
            format!("Bash(bash {})", dead_abs),
            "Bash(bash scripts/*.sh)".to_string(),
            "Bash(git status)".to_string(),
        ];
        let (dead, checked) = dead_paths(&local, &dir);
        assert_eq!(checked, 3);
        assert_eq!(
            dead,
            vec![
                "Bash(bash scripts/gone.sh) \u{2014} no such file: scripts/gone.sh".to_string(),
                format!("Bash(bash {}) \u{2014} no such file: {}", dead_abs, dead_abs),
            ]
        );
        std::fs::remove_dir_all(&dir).ok();
    }

    // spec: guard-kit/SPEC.md §Layout and configuration — an empty probe set omits the whole
    // breadth section, and `--count` still answers two integers
    #[test]
    fn an_empty_probe_set_omits_the_breadth_section_entirely() {
        let r = partition(
            &["Bash(git *)".to_string()],
            &["Bash(git *)".to_string()],
            &[],
            &[],
        );
        let out = render(".claude/settings.local.json", &r, &[], false);
        assert!(out.contains("settings allowlist redundancy"));
        assert!(
            !out.contains("settings allowlist breadth"),
            "an empty probe set printed a breadth section: {}",
            out
        );
        assert_eq!(render(".claude/settings.local.json", &r, &[], true), "1 0\n");
    }

    fn json(body: &str) -> Value {
        serde_json::from_str(body).expect("the fixture parses")
    }

    // spec: guard-kit/SPEC.md §compare-settings-allow — the knob's three readings, a `~/`-led value and
    // the default both off the home, and an unset home leaving no path to open
    #[test]
    fn the_user_file_is_the_default_a_path_or_off() {
        let open = |knob, dir, home| user_file(knob, dir, home).map(|(open, _)| open);
        assert_eq!(open("off", "", Some("/h")), None);
        assert_eq!(open("", "", Some("/h")), Some(Some("/h/.claude/settings.json".to_string())));
        assert_eq!(open("", "/cfg", Some("/h")), Some(Some("/cfg/settings.json".to_string())));
        assert_eq!(open("~/s.json", "", Some("/h")), Some(Some("/h/s.json".to_string())));
        assert_eq!(open("conf/s.json", "", None), Some(Some("conf/s.json".to_string())));
        assert_eq!(user_file("", "", None), Some((None, "~/.claude/settings.json".to_string())));
    }

    // spec: guard-kit/SPEC.md §compare-settings-allow — a wildcard admits the declared form and an exact
    // rule does not; the lookup takes the consumer's entry first; a program-bearing tool has a form by
    // construction and `find` is excepted
    #[test]
    fn a_write_form_needs_a_wildcard_and_a_declared_form() {
        let listed = |rule: &str, forms: &[(String, String)]| write_form(rule, forms).is_some();
        for rule in ["Bash(sed -n *)", "Bash(sort:*)", "Bash(sort*)", "Bash(LC_ALL=C sort *)", "Bash(uniq *)", "Bash(rg *)", "Bash(awk *)", "Bash(xargs *)"] {
            assert!(listed(rule, &[]), "{} was not listed", rule);
        }
        for rule in ["Bash(sort a.txt)", "Bash(grep *)", "Bash(find *)", "Bash(git *)", "Bash(*)", "Bash", "Read(sort *)"] {
            assert!(!listed(rule, &[]), "{} was listed", rule);
        }
        for rule in ["PowerShell(rg *)", "PowerShell(RG:*)", "PowerShell(sed -n *)", "PowerShell(xargs *)"] {
            assert!(listed(rule, &[]), "{} was not listed", rule);
        }
        for rule in ["PowerShell(rg x a.txt)", "PowerShell(Get-Content *)", "PowerShell(grep *)", "PowerShell(find *)", "PowerShell(*)", "PowerShell", "Bash(RG *)"] {
            assert!(!listed(rule, &[]), "{} was listed", rule);
        }
        let own = |bin: &str, forms: &str| vec![(bin.to_string(), forms.to_string())];
        assert!(!listed("PowerShell(sort *)", &own("sort", "none")));
        assert!(!listed("Bash(sort *)", &own("sort", "none")));
        assert!(listed("Bash(awk *)", &own("awk", "none")));
        assert!(listed("Bash(mytool *)", &own("mytool", "-w")));
        assert!(!listed("Bash(find *)", &own("find", "-delete")));
    }

    #[test]
    fn a_declared_write_form_leaves_the_findings_with_its_reason() {
        let rules = vec!["Bash(sort *)".to_string(), "Bash(uniq *)".to_string()];
        let mut r = UserReport::default();
        user_write_forms(&rules, &[], &[("Bash(sort *)".to_string(), "meant".to_string())], &mut r);
        assert_eq!(r.declared, vec!["Bash(sort *) \u{2014} meant"]);
        assert_eq!(r.write_form, vec!["Bash(uniq *) \u{2014} also grants: an output file as operand 2"]);
    }

    // spec: guard-kit/SPEC.md §compare-settings-allow — each list is judged alone, and an unset one is none
    #[test]
    fn a_list_without_the_splice_has_lost_the_defaults() {
        let doc = json(r#"{"autoMode":{"allow":["$defaults","a"],"soft_deny":["b"],"hard_deny":[]}}"#);
        assert_eq!(
            lost_defaults(&doc),
            vec!["autoMode.soft_deny \u{2014} holds no $defaults", "autoMode.hard_deny \u{2014} holds no $defaults"]
        );
        assert!(lost_defaults(&json(r#"{"permissions":{}}"#)).is_empty());
    }

    // spec: guard-kit/SPEC.md §compare-settings-allow — a per-model row shadows a differing top-level key
    // alone, and the subagent cache setting each definition declaring another lifetime
    #[test]
    fn a_shadowed_value_is_one_that_differs() {
        let doc = json(
            r#"{"effortLevel":"low","autoCompactWindow":9,"modelSettings":{"m1":{"effortLevel":"high","autoCompactWindow":9,"maxEffortLevel":"max"},"m2":{"effortLevel":"low"}}}"#,
        );
        assert_eq!(
            shadowed_rows(&doc),
            vec!["effortLevel \"low\" \u{2014} replaced for m1 by modelSettings[\"m1\"]: \"high\""]
        );
        let defs = [("a.md".to_string(), "5m".to_string()), ("b.md".to_string(), "1h".to_string())];
        assert_eq!(
            shadowed_definitions("1h", &defs).as_deref(),
            Some("a.md (5m) \u{2014} replaced by subagentPromptCacheTtl: 1h")
        );
        assert_eq!(shadowed_definitions("1h", &defs[1..]), None);
    }

    // spec: guard-kit/SPEC.md §compare-settings-allow — a path in a repository is a finding, one outside
    // any is not, and neither is one whose repository holds the config home
    #[test]
    fn a_project_path_stands_in_a_repository_that_is_not_the_home() {
        let home = crate::scratch::temp(format!("cw-csa-proj-{}", std::process::id()));
        for d in ["user/.git", "user/.claude", "user/work/proj/.git"] {
            std::fs::create_dir_all(home.join(d)).expect("cannot make the fixture dir");
        }
        let base = home.display().to_string();
        let (h, config) = (format!("{}/user", base), format!("{}/user/.claude", base));
        let rows = |rule: String| project_paths(&[rule], Some(&h), &config).len();
        for rule in [
            "Bash(cat ~/work/proj/a.txt)".to_string(),
            "Bash(git -C ~/work/proj:*)".to_string(),
            "Read(~/work/proj/**)".to_string(),
            format!("Read({}{}/work/proj/src/*)", if cfg!(unix) { "/" } else { "" }, h),
            format!("Bash(tool --file=\"{}/work/proj/x\" *)", h),
        ] {
            assert_eq!(rows(rule.clone()), 1, "{} was not listed", rule);
        }
        for rule in [
            "Bash(~/bin/tool *)".to_string(),
            "Bash(cat ~/.claude/x)".to_string(),
            "Bash(cat work/proj/a.txt)".to_string(),
            "Bash(cat /no-such-root/x)".to_string(),
        ] {
            assert_eq!(rows(rule.clone()), 0, "{} was listed", rule);
        }
        std::fs::remove_dir_all(&home).ok();
    }

    #[test]
    fn a_user_level_script_is_checked_only_where_its_path_is_rooted() {
        let dir = crate::scratch::temp(format!("cw-csa-user-{}", std::process::id()));
        std::fs::create_dir_all(&dir).expect("cannot make the fixture dir");
        std::fs::write(dir.join("live.sh"), "").expect("cannot write the fixture");
        let home = dir.display().to_string();
        let rules: Vec<String> = ["Bash(bash ~/live.sh)", "Bash(~/gone.sh *)", "Bash(bash scripts/x.sh)", "Bash(ls)"].map(String::from).to_vec();
        let mut r = UserReport::default();
        user_dead_paths(&rules, Some(&home), &mut r);
        assert_eq!((r.checked, r.skipped), (2, 1));
        assert_eq!(r.dead, vec!["Bash(~/gone.sh *) \u{2014} no such file: ~/gone.sh"]);
        std::fs::remove_dir_all(&dir).ok();
    }
}
