// spec: installer/SPEC.md §doctor — renders the toolchain floor as an exit status so `init` and a
// CI step can gate on the verdict without parsing a report. The roster is the crate's own
// (context-kit/SPEC.md §bin/env-probe), because at init time nothing is vendored in the tree yet.
use super::lock;
use crate::emit::hook_launcher::{self, Start};
use crate::toolfloor::{self, Owing, Selection, Verdict as Floor};
use crate::{proc, programs, sha256};
use std::fmt::Write as _;
use std::path::PathBuf;

pub(super) const USAGE: &[&str] = &[
    "usage: checkwright doctor",
    "",
    "Reports whether this machine meets the toolchain contract it needs as a",
    "consumer, and — when run inside a repository that has been vendored",
    "into — what is installed there.",
    "Exit status is the verdict: 0 meets the contract, 1 below it.",
];

// spec: installer/SPEC.md §doctor — the report is built whole so `init` can read the same
// rendering it prints, on the same three channels: what a caller shows, what it reports as a
// refusal, and the verdict itself.
pub struct Report {
    pub out: String,
    pub err: String,
    pub code: i32,
}

// spec: context-kit/SPEC.md §bin/env-probe — both version probes read from a closed stdin, and `-V`
// is only the fallback: a tool rejecting `--version` would otherwise reach a `-V` that reads
// inherited stdin and hangs.
fn probe_banner(tool: &str) -> String {
    // spec: gate-sdk/SPEC.md §The program roster — a name the roster cannot answer for renders as
    // absent, which fails the verdict; `by_name`'s unit test keeps it unreachable
    let Some(program) = programs::by_name(tool) else {
        return String::new();
    };
    if !proc::on_path(&program) {
        return String::new();
    }
    let resolved = proc::resolve_floor_tool(&program);
    for flag in ["--version", "-V"] {
        if let Ok(c) = proc::run_with_stdin(&resolved, &[flag], b"") {
            let raw = c
                .stdout()
                .map(|o| String::from_utf8_lossy(o).into_owned())
                .unwrap_or_default();
            if !raw.is_empty() {
                return raw;
            }
        }
    }
    "present".to_string()
}

// spec: installer/SPEC.md §doctor — doctor defines no floor of its own: it renders whatever
// verdict the roster's own predicate returns, so the contract has one owner and this is a display.
fn render_member(out: &mut String, element: &str, banner: &str) -> bool {
    let e = toolfloor::parse(element);
    let version = toolfloor::version(banner);
    let shown = |fallback: &str| {
        if version.is_empty() {
            fallback.to_string()
        } else {
            version.clone()
        }
    };
    match toolfloor::check(element, banner) {
        Floor::Ok => {
            let _ = writeln!(out, "  {:<12} {}", e.name, shown("present"));
            false
        }
        Floor::Absent => {
            let _ = writeln!(out, "  {:<12} NOT FOUND", e.name);
            true
        }
        Floor::Below { found, floor } => {
            let _ = writeln!(
                out,
                "  {:<12} {} (below the floor of {})",
                e.name, found, floor
            );
            true
        }
        Floor::WrongImpl { found } => {
            let _ = writeln!(
                out,
                "  {:<12} {} (not the {} implementation the contract requires)",
                e.name,
                shown(&found),
                e.imp
            );
            true
        }
        Floor::Uncomparable => {
            let _ = writeln!(
                out,
                "  {:<12} could not be compared against the floor of {}",
                e.name, e.min
            );
            true
        }
    }
}

// spec: installer/SPEC.md §The gate binary — the omitted-member record's reader. The two
// install-time reason tokens retired; the reason-agnostic class did not, so this reports whatever
// reason it finds and invents no remedy for it.
fn omitted_block(out: &mut String, list_text: &str) {
    let mut reasons: Vec<&str> = list_text
        .lines()
        .filter_map(|l| {
            let mut f = l.split_whitespace();
            match (f.next(), f.next(), f.next(), f.next()) {
                (Some("#"), Some("omitted:"), Some(_), Some(r)) => Some(r),
                _ => None,
            }
        })
        .collect();
    reasons.sort_unstable();
    let mut i = 0;
    while i < reasons.len() {
        let r = reasons[i];
        let n = reasons[i..].iter().take_while(|x| **x == r).count();
        let _ = writeln!(out, "  {:<12} {} gate(s), {}", "omitted", n, r);
        i += n;
    }
    // spec: installer/SPEC.md §The gate binary — the all-omitted registry's own line, said only
    // when no live member survives: the per-reason counts read identically at 24-of-26 and at
    // 26-of-26, and the second is the one where an adopter's battery cannot run at all.
    let live = list_text
        .lines()
        .filter(|l| {
            let t = l.trim_start();
            !t.is_empty() && !t.starts_with('#')
        })
        .count();
    if live == 0 {
        let _ = writeln!(
            out,
            "  {:<12} no gate survives here, so the battery cannot run at all",
            "battery"
        );
    }
}

// spec: installer/SPEC.md §doctor — one member's inert reading, the knob it waits on or the files
// it waits on, shared with gate-sdk/SPEC.md §The feature roster's `not-configured`; `None` arms it,
// and so does whatever refuses to resolve or read, since the battery reports that at its own run
pub(crate) enum WaitsOn {
    Knob(String),
    Content(Vec<String>),
}

pub(crate) fn waits_on(
    root: &std::path::Path,
    text: &str,
    resolve: &impl Fn(&str) -> Result<String, String>,
) -> Option<WaitsOn> {
    let arming = crate::registry::armed_by(text);
    let [value] = arming.as_slice() else {
        return None;
    };
    match crate::registry::arming_form(value) {
        crate::registry::Arming::Knob(knob) => {
            resolve(knob).is_ok_and(|v| v.is_empty()).then(|| WaitsOn::Knob(knob.to_string()))
        }
        crate::registry::Arming::Content(knobs) if !knobs.is_empty() => (content_empty(root, &knobs, resolve)
            == Some(true))
        .then(|| WaitsOn::Content(knobs.iter().map(|k| k.to_string()).collect())),
        crate::registry::Arming::Content(_) => None,
    }
}

// spec: installer/SPEC.md §doctor — the inert line, bare or content form
fn inert_block(
    out: &mut String,
    root: &std::path::Path,
    list_text: &str,
    decl_dirs: &[String],
    resolve: impl Fn(&str) -> Result<String, String>,
) {
    let members = crate::registry::members(list_text);
    let mut inert_n = 0usize;
    for member in &members {
        let member = member.trim();
        let Some(src) = crate::registry::resolve(member, decl_dirs) else {
            continue;
        };
        let Ok(text) = std::fs::read_to_string(&src) else {
            continue;
        };
        let line = match waits_on(root, &text, &resolve) {
            Some(WaitsOn::Knob(knob)) => format!("{} asserts nothing until {} is set", member, knob),
            Some(WaitsOn::Content(knobs)) => {
                format!("{} asserts nothing until a file {} names carries a live line", member, knobs.join(" or "))
            }
            None => continue,
        };
        inert_n += 1;
        let _ = writeln!(out, "  {:<12} {}", "inert", line);
    }
    // spec: installer/SPEC.md §doctor — the count line, under the inert lines and only after one
    if inert_n > 0 {
        let _ = writeln!(
            out,
            "  {:<12} {} of {} registered checks wait for a setting; --run also counts those with no file to read",
            "inert",
            inert_n,
            members.len()
        );
    }
}

// spec: installer/SPEC.md §doctor — `None` is "render nothing": a refusal, or no named file present
fn content_empty(
    root: &std::path::Path,
    knobs: &[&str],
    resolve: &impl Fn(&str) -> Result<String, String>,
) -> Option<bool> {
    let mut present = 0usize;
    for knob in knobs {
        let value = resolve(knob).ok()?;
        for f in value.split_whitespace() {
            let path = root.join(f);
            if !path.exists() {
                continue;
            }
            present += 1;
            let text = std::fs::read(&path).ok()?;
            if crate::fresh::file_lines(&String::from_utf8_lossy(&text)).into_iter().any(crate::fresh::live_line) {
                return Some(false);
            }
        }
    }
    (present > 0).then_some(true)
}

pub(super) fn tree_inert_block(out: &mut String, root: &std::path::Path, list_text: &str) {
    let Some((gates, dirs)) = tree_decl_dirs(root) else {
        return;
    };
    inert_block(out, root, list_text, &dirs, |k| crate::knobs::wire_in(root, &gates, k));
}

// spec: installer/SPEC.md §doctor — the tree's own resolution, anchored at its root as the battery
// run there anchors it: its gates directory first, then each kit root's `checks/`
pub(crate) fn tree_decl_dirs(root: &std::path::Path) -> Option<(String, Vec<String>)> {
    let (gates, kits) = tree_kit_roots(root);
    let dirs = crate::registry::resolve_dirs(&gates, &kits.ok()?);
    Some((gates, dirs))
}

// spec: installer/SPEC.md §doctor — the kit roots a battery run from the tree's root resolves, beside
// its gates directory; the resolver's refusal is kept for the `kit roots` line to name
fn tree_kit_roots(root: &std::path::Path) -> (String, Result<Vec<String>, String>) {
    let gates = crate::walk::onto(root, &crate::knobs::gates_dir()).display().to_string();
    let kits = crate::walk::kit_roots_abs_at(&root.display().to_string(), &gates);
    (gates, kits)
}

// spec: installer/SPEC.md §doctor — the toolchain block over the selection: an owed member is
// probed and sets the verdict, a not-owed one is skipped outright (showing an adopter a tool they do
// not need invites them to install it), and an undecided one is named unprobed and never fails.
fn toolchain_block(
    out: &mut String,
    derived: &[String],
    selection: Option<&Selection>,
    probe: impl Fn(&str) -> String,
) -> bool {
    let mut failed = false;
    out.push_str("toolchain\n");
    for element in toolfloor::PROBE_SET {
        let e = toolfloor::parse(element);
        match toolfloor::owed(element, selection) {
            Owing::NotOwed => {}
            Owing::Owed => failed |= render_member(out, element, &probe(&e.name)),
            Owing::Undecided => {
                // spec: installer/SPEC.md §doctor — an undecided member names its reach as kits, so
                // a derived audience resolves first, and one that resolved to nothing names the
                // predicate instead of an empty list, on that section's stated ground
                let audience = toolfloor::resolved_audience(&e.audience, derived);
                let kits = toolfloor::audience_kits(&audience);
                let reach = if e.audience == toolfloor::REGISTERED {
                    "a registered gate needs it".to_string()
                } else if audience.is_empty() {
                    "a kit that ships a bash surface is selected".to_string()
                } else if kits.len() > 1 {
                    format!("any of {} is selected", kits.join(", "))
                } else {
                    format!("{} is selected", audience)
                };
                let _ = writeln!(out, "  {:<12} not probed — owed where {}", e.name, reach);
            }
        }
    }
    failed
}

// spec: gate-sdk/SPEC.md §The crate's crosser — both producers go through the crosser, so a
// report run outside a work tree names the same dialect one run inside it does.
fn here() -> std::path::PathBuf {
    super::repo_root()
        .ok()
        .flatten()
        .or_else(|| crate::walk::cwd().ok().map(std::path::PathBuf::from))
        .unwrap_or_else(|| std::path::PathBuf::from("."))
}

// spec: installer/SPEC.md §The manifest — the registry a battery under `base` runs from: the recorded row, else `<gates-dir>/gates.list` on disk, an exact path and never a search; the flag is whether init recorded it
pub(super) fn registry_path(manifest: &lock::Manifest, base: &std::path::Path, gates_dir: &str) -> Option<(String, bool)> {
    let rel = format!("{}/gates.list", gates_dir);
    let list = manifest.own_file(&rel);
    if !list.is_empty() {
        return Some((list, true));
    }
    base.join(&rel).is_file().then_some((rel, false))
}

// spec: installer/SPEC.md §doctor — bare doctor's selection is the install's own: the manifest's
// kit set and the members of its registry. No install, or a residue, selects nothing.
fn installed_selection(root: &std::path::Path, gates_dir: &str) -> Option<Selection> {
    let manifest = lock::Manifest::read(&lock::path(root)).filter(lock::Manifest::schema_ok)?;
    if manifest.field("version").is_empty() {
        return None;
    }
    let gates = match registry_path(&manifest, root, gates_dir) {
        None => Vec::new(),
        Some((list, _)) => std::fs::read_to_string(root.join(&list))
            .map(|t| crate::registry::members(&t).iter().map(|m| m.trim().to_string()).collect())
            .unwrap_or_default(),
    };
    // spec: context-kit/SPEC.md §bin/env-probe — the derived audience is read off the tree the
    // install put the kits in, which is the one place a consumer-side reader can evaluate the
    // predicate; an unreadable tree leaves it empty and the owed-predicate answers undecided
    let here = root.display().to_string();
    let gates_dir = crate::knobs::gates_dir();
    let derived = toolfloor::derived_audience_at(
        &here,
        &crate::walk::kit_roots_abs_at(&here, &gates_dir).unwrap_or_default(),
        &crate::walk::sdk_root(),
        Some(&gates_dir),
    )
    .unwrap_or_default();
    Some(Selection {
        kits: manifest.field("kits").split_whitespace().map(String::from).collect(),
        gates,
        derived,
    })
}

// spec: installer/SPEC.md §doctor — who asked: the bare verb renders the update reading, and init's
// precondition, which shares the installed selection's shape, renders none
#[derive(Clone, Copy, PartialEq)]
pub enum Caller {
    Bare,
    Init,
}

// spec: installer/SPEC.md §The update notice — doctor's rendering of every reading the arm can take
fn latest_line(r: &crate::emit::update_notice::Reading) -> String {
    use crate::emit::update_notice::Reading;
    match r {
        Reading::Newer { newest, .. } => format!("v{} available — run update", newest),
        Reading::Current { newest } => format!("v{}, current", newest),
        Reading::Off => "not checked — GATE_SDK_UPDATE_CHECK is off".to_string(),
        Reading::NoUpstream => "not checked — no upstream recorded".to_string(),
        Reading::NoSharedHost { host } => {
            format!("not checked — no remote of this repository is on {} (GATE_SDK_UPDATE_SCOPE is shared-host)", host)
        }
        Reading::NoInstall | Reading::Unknown => "unknown — the last check could not reach the upstream".to_string(),
    }
}

// spec: installer/SPEC.md §doctor — the hook state on one line, none of it a failure
pub(super) fn hooks_line(hooks: &Hooks) -> String {
    let (lead, state, idle) = match hooks {
        Hooks::Out => return "not opted in".to_string(),
        Hooks::Empty => return EMPTY.to_string(),
        Hooks::PassedOver { value, .. } => return format!("placed; {}", passed_over(value)),
        Hooks::Mentioned { dir, file, idle } => {
            return format!("{} mentions the gate hooks, so its directory is read as starting them{}", file.display(), unstarted(dir, idle));
        }
        Hooks::Keyed { state } => ("opted in".to_string(), state, String::new()),
        Hooks::Named { dir, file, state, idle } => {
            (format!("{} names the hooks directory in {}", dir.display(), file), state, unstarted(dir, idle))
        }
    };
    if !state.missing.is_empty() {
        format!("{}, {} missing — run --install-hooks{}", lead, state.missing.join(" and "), idle)
    } else if !state.inert.is_empty() {
        format!("{}, {}{}", lead, inert(&state.inert), idle)
    } else {
        format!("{}, both hooks present{}", lead, idle)
    }
}

const EMPTY: &str = "core.hooksPath is set to the empty string, so git runs no hook";

fn passed_over(value: &str) -> String {
    format!("git starts the hooks of {}, so no gate runs unless they start ours", value)
}

fn inert(files: &[String]) -> String {
    let (verb, them) = if files.len() == 1 { ("is", "it") } else { ("are", "them") };
    format!("{} {} not executable, so git passes over {}", files.join(" and "), verb, them)
}

// spec: installer/SPEC.md §doctor — each hook no call was found for: none to
// start, or one whose start `doctor` cannot tell
fn unstarted(dir: &std::path::Path, idle: &[Start]) -> String {
    let one = |s: &Start| {
        let (dir, hook) = (dir.display(), s.hook);
        if s.live {
            format!("; no call of ours was found in the {} of {}, so doctor cannot tell whether its gates run", hook, dir)
        } else {
            format!("; {} holds no live {}, so no {} gate runs", dir, hook, hook)
        }
    };
    idle.iter().map(one).collect()
}

fn call(bin: &str, hook: &str) -> String {
    format!("'{} --git-hook {}{}'", bin, hook, if hook == "commit-msg" { " \"$1\"" } else { "" })
}

#[derive(Default)]
pub(super) struct Placed {
    missing: Vec<String>,
    inert: Vec<String>,
}

// spec: installer/SPEC.md §doctor — how this clone reaches the placed hooks: not at all, by its own
// key, by a hook of the directory git starts hooks from that names or mentions them; or they are
// placed and the key passes them over, or the key is empty and git runs no hook
pub(super) enum Hooks {
    Out,
    Empty,
    PassedOver { value: String, strayed: bool },
    Mentioned { dir: PathBuf, file: PathBuf, idle: Vec<Start> },
    Keyed { state: Placed },
    Named { dir: PathBuf, file: String, state: Placed, idle: Vec<Start> },
}

impl Hooks {
    // spec: installer/SPEC.md §doctor — whether the battery's own hook is started
    pub(super) fn opted_in(&self) -> bool {
        match self {
            Hooks::Keyed { .. } => true,
            Hooks::Named { idle, .. } | Hooks::Mentioned { idle, .. } => idle.iter().all(|s| s.hook != "pre-commit"),
            _ => false,
        }
    }

    // spec: installer/SPEC.md §doctor — the finding and its remedy, `bin` the gate binary to run: a
    // call from the other directory's hooks comes ahead of taking the key from it
    fn finding(&self, bin: &str) -> Option<(String, String)> {
        let (state, dir, idle) = match self {
            Hooks::Out => return None,
            Hooks::Empty => {
                let unset = "run git config --unset core.hooksPath at the scope that set it, which git config --show-origin --get core.hooksPath names";
                return Some((EMPTY.to_string(), format!("{}, then {} --install-hooks", unset, bin)));
            }
            Hooks::PassedOver { value, strayed: true } => return Some((passed_over(value), format!("run {} --install-hooks", bin))),
            Hooks::PassedOver { value, strayed: false } => {
                let [commit, message] = ["pre-commit", "commit-msg"].map(|h| format!("{} from its {}", call(bin, h), h));
                let remedy = format!("where they do not, call {} and {}, or run {} --install-hooks --force", commit, message, bin);
                return Some((passed_over(value), remedy));
            }
            Hooks::Keyed { state } => (Some(state), None, &[][..]),
            Hooks::Named { dir, state, idle, .. } => (Some(state), Some(dir), &idle[..]),
            Hooks::Mentioned { dir, idle, .. } => (None, Some(dir), &idle[..]),
        };
        let mut found = Vec::new();
        if let Some(state) = state.filter(|s| !s.missing.is_empty()) {
            found.push((format!("{} missing from the hooks directory", state.missing.join(" and ")), format!("run {} --install-hooks", bin)));
        } else if let Some(state) = state.filter(|s| !s.inert.is_empty()) {
            found.push((inert(&state.inert), format!("run chmod +x {} && {} --install-hooks", bin, bin)));
        }
        if let Some(dir) = dir.filter(|_| !idle.is_empty()) {
            let calls: Vec<String> = idle.iter().map(|s| format!("{} from {}", call(bin, s.hook), s.at.display())).collect();
            let said = unstarted(dir, idle).trim_start_matches("; ").to_string();
            found.push((said, format!("call {}, or run {} --install-hooks --force", calls.join(" and "), bin)));
        }
        let (findings, remedies): (Vec<String>, Vec<String>) = found.into_iter().unzip();
        (!findings.is_empty()).then(|| (findings.join("; "), remedies.join("; ")))
    }
}

// spec: installer/SPEC.md §doctor — the hooks reading, or the cause the read refused on, which stays a
// finding
pub(super) fn hooks_reading(root: &std::path::Path) -> Result<Hooks, String> {
    use crate::emit::{install_hooks, install_hooks::Elsewhere};
    let root = root.to_string_lossy();
    let Some(ours) = hook_launcher::hooks_dir(&root)? else { return Ok(Hooks::Out) };
    let state = Placed { missing: hook_launcher::missing(&ours), inert: hook_launcher::inert(&ours) };
    if hook_launcher::opted_in(&root, &ours)? {
        return Ok(Hooks::Keyed { state });
    }
    let placed = hook_launcher::holds_served(&ours);
    Ok(match install_hooks::elsewhere(&root, &ours) {
        Some(Elsewhere::Empty) => Hooks::Empty,
        Some(Elsewhere::Started { dir, file, named: true, idle }) => {
            let file = file.strip_prefix(&dir).unwrap_or(&file).display().to_string();
            Hooks::Named { dir, file, state, idle }
        }
        Some(Elsewhere::Started { dir, file, idle, .. }) if placed => Hooks::Mentioned { dir, file, idle },
        Some(Elsewhere::PassedOver { value, strayed }) if placed => Hooks::PassedOver { value, strayed },
        _ => Hooks::Out,
    })
}

pub(super) fn hooks_finding(read: &Result<Hooks, String>) -> String {
    match read {
        Ok(hooks) => hooks_line(hooks),
        Err(cause) => format!("unread — {}", cause.lines().next().unwrap_or_default()),
    }
}

pub fn diagnose(selection: Option<&Selection>, caller: Caller, gates_dir: &str) -> Report {
    let mut out = String::new();
    let mut err = String::new();
    let mut artifact_finding = String::new();
    let mut kit_root_finding = String::new();
    let (mut hooks_finding_text, mut hooks_help) = (String::new(), String::new());

    // spec: installer/SPEC.md §doctor — the reach a report renders comes from the selection where
    // there is one, since that is the tree the kits were resolved in; a bare report derives over
    // the tree it is standing in, which is the only kit set a reader without an install has
    let derived = match selection {
        Some(s) => s.derived.clone(),
        None => toolfloor::derived_audience_here().unwrap_or_default(),
    };
    let failed = toolchain_block(&mut out, &derived, selection, probe_banner);

    let root = here();
    let lock_path = lock::path(&root);

    if !lock_path.is_file() {
        let _ = writeln!(
            out,
            "\nNo {} here — nothing has been vendored into this directory.",
            lock::FILE
        );
    } else {
        let manifest = match lock::Manifest::held(&lock_path) {
            Ok(m) => m,
            Err(r) => {
                let _ = writeln!(err, "checkwright doctor: {}.", r.message);
                if !r.help.is_empty() {
                    let _ = writeln!(err, "  help: {}", r.help);
                }
                return Report { out, err, code: r.code };
            }
        };
        let version = manifest.field("version");
        // spec: installer/SPEC.md §doctor — a manifest carrying `files` and no `version` is a
        // residue rather than an install, `version` being the field an install always has and a
        // residue never does.
        // spec: installer/SPEC.md §doctor — it guards the whole installed block rather than
        // sitting beside it: every line below is a per-install reading, and printing them past a
        // residue is the mixed verdict doctor's exit-status carve-out already refuses.
        if version.is_empty() {
            let _ = writeln!(
                out,
                "\nno install here — {} file(s) remain that a previous install wrote and you have since edited. They are yours, and a future init will still protect them.",
                manifest.file_count()
            );
        } else {
            out.push_str("\ninstalled\n");
            let _ = writeln!(out, "  {:<12} {}", "version", version);
            if caller == Caller::Bare {
                let reading = match tree_decl_dirs(&root) {
                    Some((gates, _)) => {
                        let s = crate::emit::update_notice::Settings::resolve(|k| crate::knobs::wire_in(&root, &gates, k));
                        crate::emit::update_notice::reading(&root, &s, crate::emit::update_notice::now())
                    }
                    None => crate::emit::update_notice::Reading::Unknown,
                };
                let _ = writeln!(out, "  {:<12} {}", "latest", latest_line(&reading));
            }
            let _ = writeln!(out, "  {:<12} {}", "commit", manifest.field("commit"));
            let _ = writeln!(out, "  {:<12} {}", "profile", manifest.field("profile"));
            let _ = writeln!(out, "  {:<12} {}", "kits", manifest.field("kits"));
            // spec: installer/SPEC.md §doctor — the payload recipes applied, beside the profile
            let recipes = manifest.field("recipes");
            if !recipes.is_empty() {
                let _ = writeln!(out, "  {:<12} {}", "recipes", recipes);
            }
            // spec: installer/SPEC.md §doctor — the selection, beside the profile and recipes
            let chosen = super::selection::Selection::from_lists(|k| manifest.nested_list("selection", k));
            if !chosen.is_empty() {
                let _ = writeln!(out, "  {:<12} {}", "selection", chosen.summary());
            }

            // spec: installer/SPEC.md §doctor — the registry this tree's battery runs from is
            // named rather than left implicit: it is the one install fact the identity fields do
            // not carry, and a report resolving the wrong file would say nothing about which.
            let registry = registry_path(&manifest, &root, gates_dir);
            match &registry {
                None => {
                    let _ = writeln!(out, "  {:<12} none recorded — re-run init", "registry");
                }
                Some((list, false)) => {
                    let _ = writeln!(out, "  {:<12} {} — a file init did not write", "registry", list);
                }
                Some((list, true)) => {
                    let tail = if root.join(list).is_file() {
                        ""
                    } else {
                        " — recorded, but not on disk; re-run init"
                    };
                    let _ = writeln!(out, "  {:<12} {}{}", "registry", list, tail);
                }
            }

            // spec: installer/SPEC.md §The gate binary — the recorded digest's second reader:
            // re-verifying in place is all that stands between a consumer and a binary swapped
            // after install, and the path comes from the knob that owns it, not a stored copy.
            // spec: installer/SPEC.md §The binary mode — an untracked lock is re-verified against the
            // row for the target this host runs
            let untracked = manifest.field("binary") == super::init::UNTRACKED;
            // spec: installer/SPEC.md §doctor — the libc preference, reported beside the binary mode
            let libc = manifest.field("libc");
            if !libc.is_empty() {
                let _ = writeln!(out, "  {:<12} {}", "libc", libc);
            }
            let host = env!("CHECKWRIGHT_TARGET");
            let (target, digest) = if untracked {
                let rows = manifest.digests();
                let placed = crate::install::placed_target(host, manifest.musl(), &rows);
                let row = rows.get(&placed).cloned().unwrap_or_default();
                (placed, row)
            } else {
                manifest.artifact()
            };
            // spec: installer/SPEC.md §The libc preference — the honest limit's remedy, where an untracked
            // binary is verified against its sibling's row
            let auto = if untracked { crate::install::libc_remedy(host, &target) } else { "" };
            if untracked && digest.is_empty() {
                let _ = writeln!(out, "  {:<12} {} — {} records no digest for this host's target; re-run init", "artifact", target, lock::FILE);
                artifact_finding = "the lock records no gate binary digest for this host".to_string();
            } else if !target.is_empty() {
                let seam = manifest.own_file(&format!("{}/gate-sdk-config.knobs", gates_dir));
                let bin = if untracked { super::host_binary(&root, &seam) } else { super::seam_binary(&root, &seam) };
                // spec: installer/SPEC.md §doctor — an artifact finding reports without setting
                // the verdict, deliberately: the status is the toolchain contract init gates on, so
                // failing it here would block the re-run that is this finding's own remedy.
                match bin {
                    None => {
                        let _ = writeln!(out, "  {:<12} {} — recorded, but nothing at the path GATE_SDK_NATIVE_BIN names; re-run init", "artifact", target);
                        artifact_finding = "the recorded gate binary is not on disk".to_string();
                    }
                    Some(rel) if sha256::file_hex(&root.join(&rel)).ok().as_deref() == Some(digest.as_str()) => {
                        let _ = writeln!(out, "  {:<12} {} (verified in place)", "artifact", target);
                    }
                    Some(rel) => {
                        let _ = writeln!(out, "  {:<12} {} — DIGEST MISMATCH, {} differs from what init wrote; re-run init.{}", "artifact", target, rel, auto);
                        artifact_finding =
                            "the installed gate binary does not match its recorded digest".to_string();
                    }
                }
            }

            let hooks = hooks_reading(&root);
            let _ = writeln!(out, "  {:<12} {}", "hooks", hooks_finding(&hooks));
            let seam = manifest.own_file(&format!("{}/gate-sdk-config.knobs", gates_dir));
            let bin = super::host_binary(&root, &seam).unwrap_or_else(|| "<gate binary>".to_string());
            (hooks_finding_text, hooks_help) = hooks.ok().and_then(|h| h.finding(&bin)).unwrap_or_default();
            if caller == Caller::Bare {
                if let (_, Err(cause)) = tree_kit_roots(&root) {
                    let _ = writeln!(out, "  {:<12} refused — {}", "kit roots", cause);
                    kit_root_finding = cause;
                }
            }

            if let Some((list, _)) = &registry {
                if let Ok(text) = std::fs::read_to_string(root.join(list)) {
                    omitted_block(&mut out, &text);
                    tree_inert_block(&mut out, &root, &text);
                }
            }
            // spec: installer/SPEC.md §doctor — each set path that names nothing, none of it a failure
            for (label, text) in crate::knobs::dead_path::in_tree(&root, &tree_kit_roots(&root).0) {
                let _ = writeln!(out, "  {:<12} {}", label, text);
            }
        }

        // spec: installer/SPEC.md §doctor — the report stops at the toolchain and identity
        // fields; per-file divergence is a separate verb's question on both paths, so `DOCTOR:
        // clean` is never read as a claim about the tree's contents.
        out.push_str("\nrun checkwright diff to see which files, if any, have changed since.\n");
    }

    if failed {
        out.push_str("\nDOCTOR: below contract\n");
        out.push_str("  help: install or upgrade each tool reported above; the floors are the ones the gate battery needs to run, not preferences.\n");
        return Report { out, err, code: 1 };
    }
    // spec: installer/SPEC.md §doctor — the verdict line names an artifact finding rather than
    // swallowing it: the exit status stays the toolchain contract, but a run that reported a digest
    // mismatch must not sign off as plainly clean.
    let findings: Vec<(&str, &str, &str)> = [
        ("artifact", artifact_finding.as_str(), "re-run init; it re-verifies the published digest and rewrites the binary"),
        ("kit-root", kit_root_finding.as_str(), "restore the kit, or drop it from GATE_SDK_KIT_DIRS; the battery refuses until then"),
        ("hooks", hooks_finding_text.as_str(), hooks_help.as_str()),
    ]
    .into_iter()
    .filter(|(_, f, _)| !f.is_empty())
    .collect();
    out.push_str(&findings_verdict(&findings));
    Report { out, err, code: 0 }
}

// spec: installer/SPEC.md §doctor — a clean toolchain's verdict line names each report-only finding
// and its remedy, two or more joined on the one line
fn findings_verdict(findings: &[(&str, &str, &str)]) -> String {
    match findings {
        [] => "\nDOCTOR: clean\n".to_string(),
        [(class, finding, help)] => format!("\nDOCTOR: toolchain clean, 1 {} finding — {}\n  help: {}.\n", class, finding, help),
        many => {
            let text: Vec<&str> = many.iter().map(|(_, f, _)| *f).collect();
            let helps: Vec<&str> = many.iter().map(|(_, _, h)| *h).collect();
            format!(
                "\nDOCTOR: toolchain clean, {} findings — {}\n  help: {}.\n",
                many.len(),
                text.join("; "),
                helps.join("; ")
            )
        }
    }
}

pub fn run(args: &[String]) -> i32 {
    if let Some(outcome) = super::help_only(args, USAGE) {
        return super::finish("doctor", outcome);
    }
    let gates_dir = match super::gates_dir() {
        Ok(g) => g,
        Err(r) => return super::finish("doctor", Err(r)),
    };
    let r = diagnose(installed_selection(&here(), &gates_dir).as_ref(), Caller::Bare, &gates_dir);
    print!("{}", r.out);
    if !r.err.is_empty() {
        eprint!("{}", r.err);
    }
    r.code
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::exit;

    // spec: installer/SPEC.md §doctor — every arm of the closed verdict set renders, and only the
    // clean arm leaves the verdict alone.
    #[test]
    fn each_verdict_renders_and_only_the_clean_one_passes() {
        let mut out = String::new();
        assert!(!render_member(&mut out, "git", "git version 2.44.0"));
        assert!(render_member(&mut out, "git", ""));
        assert!(render_member(&mut out, "bash:9.9", "GNU bash, version 5.2.37"));
        assert!(render_member(&mut out, "sort::coreutils", "2.3-Apple (190.100.2)"));
        assert!(render_member(&mut out, "bash:4.3", "GNU bash, no version"));
        assert!(out.contains("git          2.44.0"));
        assert!(out.contains("git          NOT FOUND"));
        assert!(out.contains("bash         5.2.37 (below the floor of 9.9)"));
        assert!(out.contains("sort         2.3 (not the coreutils implementation the contract requires)"));
        assert!(out.contains("bash         could not be compared against the floor of 4.3"));
    }

    // spec: installer/SPEC.md §doctor — the block renders the selection's floor: a probe that
    // answers nothing fails only an owed member, and no selection names the conditional members
    // unprobed and leaves the verdict to the unconditional ones.
    #[test]
    fn the_toolchain_block_renders_the_floor_the_selection_owes() {
        // spec: context-kit/SPEC.md §bin/env-probe — the derived audience is an input to the
        // block, not a fact it re-derives, so these cases author it as the authoring tree measures
        let derived: Vec<String> =
            ["context-kit", "drift-kit", "guard-kit"].iter().map(|s| s.to_string()).collect();
        let sel = |kits: &[&str], gates: &[&str]| Selection {
            kits: kits.iter().map(|s| s.to_string()).collect(),
            gates: gates.iter().map(|s| s.to_string()).collect(),
            derived: derived.clone(),
        };
        let present = |t: &str| format!("{} version 9.9.9", t);
        let only_floor = |t: &str| {
            if t == "bash" || t == "git" {
                format!("{} version 9.9.9", t)
            } else {
                String::new()
            }
        };

        let mut out = String::new();
        assert!(!toolchain_block(&mut out, &derived, Some(&sel(&["gate-sdk"], &["check-core-files"])), only_floor));
        assert!(out.contains("git "));
        assert!(!out.contains("bash") && !out.contains("jq") && !out.contains("curl") && !out.contains("shellcheck"));
        assert!(!out.contains("cargo"));

        let mut out = String::new();
        assert!(!toolchain_block(&mut out, &derived, Some(&sel(&["gate-sdk", "canon-kit"], &[])), |t: &str| {
            if t == "git" { "git version 9.9.9".to_string() } else { String::new() }
        }));
        assert!(!out.contains("bash"), "a prose selection reaches no bash:\n{}", out);

        let mut out = String::new();
        assert!(!toolchain_block(&mut out, &derived, Some(&sel(&["gate-sdk", "guard-kit"], &[])), only_floor));
        assert!(out.contains("bash ") && !out.contains("jq"), "a guard-kit selection owes no jq:\n{}", out);

        let mut out = String::new();
        assert!(toolchain_block(&mut out, &derived, Some(&sel(&["gate-sdk"], &["check-action-run-shell"])), only_floor));
        assert!(out.contains("shellcheck   NOT FOUND"));

        let mut out = String::new();
        assert!(!toolchain_block(&mut out, &derived, None, only_floor));
        // spec: context-kit/SPEC.md §bin/env-probe — the undecided line names the DERIVED kits,
        // never the `derived` sentinel, so a reader with no install learns whose floor it is
        assert!(out.contains(
            "bash         not probed — owed where any of context-kit, drift-kit, guard-kit is selected"
        ));
        assert!(!out.contains("jq"), "jq is a contributor member, never rendered:\n{}", out);
        assert!(out.contains("curl         not probed — owed where delegation-kit is selected"));
        assert!(out.contains("shellcheck   not probed — owed where a registered gate needs it"));

        let mut out = String::new();
        assert!(!toolchain_block(&mut out, &derived, Some(&sel(&["guard-kit", "delegation-kit"], &["check-shellcheck"])), present));
        assert!(!out.contains("jq") && out.contains("shellcheck   9.9.9"));
    }

    // spec: installer/SPEC.md §The gate binary — the omitted block reports whatever reason it
    // finds, invents no remedy for a retired one, and says the all-omitted line only when no live
    // member survives.
    #[test]
    fn the_omitted_block_is_reason_agnostic_and_names_an_empty_battery() {
        let mut out = String::new();
        omitted_block(
            &mut out,
            "# gate-sdk\ncheck-a\n# omitted: check-b local-policy\n# omitted: check-c local-policy\n",
        );
        assert!(out.contains("omitted      2 gate(s), local-policy"));
        assert!(!out.contains("battery"), "a live member reported an empty battery");

        let mut empty = String::new();
        omitted_block(&mut empty, "# gate-sdk\n# omitted: check-b local-policy\n");
        assert!(empty.contains("battery      no gate survives here"));
    }

    // spec: installer/SPEC.md §doctor — the inert line renders for a declaring member whose knob
    // resolves empty, and for nothing else; the block writes the report alone, so no case moves the
    // verdict
    #[test]
    fn a_registered_member_whose_arming_knob_is_empty_is_named_disarmed() {
        let d = crate::scratch::temp(format!("checkwright-doctor-armed.{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).expect("scratch");
        std::fs::write(d.join("check-alpha.gate"), "# install: zero-config\n# armed-by: PROBE_KNOB\n").expect("write");
        std::fs::write(d.join("check-beta.gate"), "# install: zero-config\n").expect("write");
        let dirs = vec![d.display().to_string()];
        let list = "# probe-kit\ncheck-alpha\ncheck-beta\ncheck-absent\n";

        let mut unset = String::new();
        inert_block(&mut unset, &d, list, &dirs, |_| Ok(String::new()));
        let mut set = String::new();
        inert_block(&mut set, &d, list, &dirs, |_| Ok("install.sh".to_string()));
        let mut refused = String::new();
        inert_block(&mut refused, &d, list, &dirs, |_| Err("malformed".to_string()));
        let _ = std::fs::remove_dir_all(&d);

        assert_eq!(
            unset,
            "  inert        check-alpha asserts nothing until PROBE_KNOB is set\n  inert        1 of 3 registered checks wait for a setting; --run also counts those with no file to read\n"
        );
        assert_eq!(set, "", "an armed member was named");
        assert_eq!(refused, "", "a knob that refuses is the battery's to report");
    }

    // spec: installer/SPEC.md §doctor — the content form renders inert when a named file is
    // present and none carries a live line, stays silent when the local file alone carries one,
    // and stays silent when the required file is absent, which is the battery's non-zero exit
    #[test]
    fn a_content_declared_member_is_disarmed_only_by_present_files_with_no_live_line() {
        let d = crate::scratch::temp(format!("checkwright-doctor-content.{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(d.join("checks")).expect("scratch");
        std::fs::write(
            d.join("checks/check-alpha.gate"),
            "# install: zero-config\n# armed-by: content PROBE_REQ PROBE_LOCAL\n",
        )
        .expect("write");
        let dirs = vec![crate::walk::child(&d, "checks").display().to_string()];
        let list = "check-alpha\n";
        let resolve = |k: &str| -> Result<String, String> {
            Ok(match k {
                "PROBE_REQ" => "req.list".to_string(),
                _ => "local.list".to_string(),
            })
        };
        let render = || {
            let mut out = String::new();
            inert_block(&mut out, &d, list, &dirs, resolve);
            out
        };

        std::fs::write(d.join("req.list"), "# only a comment\n\n   \t\n  # indented\n").expect("write");
        let comments_only = render();
        std::fs::write(d.join("local.list"), "# local\nleak-term\n").expect("write");
        let local_live = render();
        std::fs::remove_file(d.join("req.list")).expect("rm");
        std::fs::remove_file(d.join("local.list")).expect("rm");
        let required_absent = render();
        let _ = std::fs::remove_dir_all(&d);

        assert_eq!(
            comments_only,
            "  inert        check-alpha asserts nothing until a file PROBE_REQ or PROBE_LOCAL names carries a live line\n  inert        1 of 1 registered checks wait for a setting; --run also counts those with no file to read\n"
        );
        assert_eq!(local_live, "", "the local file's live line arms the member");
        assert_eq!(required_absent, "", "an absent required file is the battery's to report");
    }

    // spec: installer/SPEC.md §doctor — a report-only finding is named on the verdict line with its
    // remedy, two joined on the one line, and none leaves the plain clean verdict
    #[test]
    fn the_verdict_names_each_report_only_finding_and_joins_two() {
        assert_eq!(findings_verdict(&[]), "\nDOCTOR: clean\n");
        let one = findings_verdict(&[("kit-root", "a root names nothing", "restore it")]);
        assert_eq!(one, "\nDOCTOR: toolchain clean, 1 kit-root finding — a root names nothing\n  help: restore it.\n");
        let two = findings_verdict(&[("artifact", "digest differs", "re-run init"), ("kit-root", "a root names nothing", "restore it")]);
        assert_eq!(two, "\nDOCTOR: toolchain clean, 2 findings — digest differs; a root names nothing\n  help: re-run init; restore it.\n");
    }

    // spec: installer/SPEC.md §The verbs — `--help` answers on its own and an unknown argument is
    // a usage refusal rather than an ignored token.
    // spec: installer/SPEC.md §doctor — each hook state, a missing hook naming its remedy
    #[test]
    fn the_hook_line_names_each_state_and_the_remedy_for_a_missing_hook() {
        let placed = |missing: Vec<String>| Placed { missing, inert: Vec::new() };
        let named = |missing| Hooks::Named { dir: "/r/managed".into(), file: "downstream.txt".into(), state: placed(missing), idle: Vec::new() };
        assert_eq!(hooks_line(&Hooks::Out), "not opted in");
        assert_eq!(hooks_line(&Hooks::Keyed { state: Placed::default() }), "opted in, both hooks present");
        assert_eq!(
            hooks_line(&Hooks::Keyed { state: placed(vec!["commit-msg".to_string()]) }),
            "opted in, commit-msg missing — run --install-hooks"
        );
        assert_eq!(hooks_line(&named(Vec::new())), "/r/managed names the hooks directory in downstream.txt, both hooks present");
        assert_eq!(
            hooks_line(&named(vec!["commit-msg".to_string()])),
            "/r/managed names the hooks directory in downstream.txt, commit-msg missing — run --install-hooks"
        );
        assert!(!Hooks::Out.opted_in() && named(Vec::new()).opted_in());
    }

    // spec: installer/SPEC.md §doctor — a directory holding a live served hook and a file naming the
    // hooks directory reads as opted in, through the key and git's default; one with no live hook or
    // another alone does not, nor does a worktree where a relative key finds no directory
    #[test]
    fn a_live_directory_that_names_the_hooks_directory_reads_as_opted_in() {
        use crate::emit::hook_launcher;
        use crate::{proc, programs, walk};
        let d = crate::scratch::temp(format!("checkwright-doctor-named.{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(d.join("managed")).expect("scratch");
        let top = walk::normalize_abs(&d.display().to_string());
        let git = |args: &[&str]| {
            let mut argv = vec!["-C", top.as_str()];
            argv.extend(args);
            proc::run(&programs::GIT, &argv).expect("git")
        };
        git(&["init", "-q"]);
        let hooks = hook_launcher::hooks_dir(&top).expect("a hooks directory read").expect("a hooks directory");
        let managed = walk::child(&d, "managed").display().to_string();
        std::fs::write(d.join("managed/downstream.txt"), hooks.display().to_string()).expect("data file");
        git(&["config", "core.hooksPath", &managed]);
        let quiet = hooks_reading(&d).map(|h| h.opted_in());
        let plant = |name: &str| {
            let hook = d.join("managed").join(name);
            std::fs::write(&hook, "#!/bin/sh\n. \"${0%/*}/downstream.txt\"\n").expect("hook");
            crate::install::make_executable(&hook).expect("executable");
        };
        plant("post-checkout");
        let unserved = hooks_reading(&d).map(|h| h.opted_in());
        plant("pre-commit");
        plant("commit-msg");
        let keyed = hooks_finding(&hooks_reading(&d));
        let linked = walk::child(&d, "linked");
        walk::link_worktree(&d, "linked", &linked, "ref: refs/heads/linked", walk::Slashes::Native, false).expect("a linked worktree");
        git(&["config", "core.hooksPath", "managed"]);
        let relative = hooks_finding(&hooks_reading(&d));
        let beside = hooks_finding(&hooks_reading(&linked));
        let shared = hook_launcher::hooks_dir(&linked.display().to_string()).ok().flatten().is_some_and(|h| hook_launcher::same_dir(&h, &hooks));
        git(&["config", "--unset", "core.hooksPath"]);
        let default = std::path::PathBuf::from(format!("{}/.git/hooks", top));
        std::fs::create_dir_all(&default).expect("hooks");
        for name in ["downstream.txt", "pre-commit", "commit-msg"] {
            std::fs::copy(d.join("managed").join(name), default.join(name)).expect("copied");
        }
        for name in ["pre-commit", "commit-msg"] {
            crate::install::make_executable(&default.join(name)).expect("executable");
        }
        let unset = hooks_finding(&hooks_reading(&d));
        let _ = std::fs::remove_dir_all(&d);
        assert_eq!((quiet, unserved), (Ok(false), Ok(false)));
        assert!(shared, "the linked worktree does not share the hooks directory");
        assert!(beside.starts_with("not opted in"), "{}", beside);
        let [first, second] = ["pre-commit", "commit-msg"].map(hook_launcher::file_name);
        let tail = format!("names the hooks directory in downstream.txt, {} and {} missing — run --install-hooks", first, second);
        for said in [&keyed, &relative, &unset] {
            assert!(said.ends_with(&tail), "{}", said);
        }
    }

    #[test]
    fn help_answers_and_an_unknown_argument_refuses() {
        let _knobs = crate::knobenv::lock();
        assert_eq!(run(&["--help".to_string()]), 0);
        assert_eq!(run(&["--nope".to_string()]), exit::USAGE);
    }
}
