// spec: installer/SPEC.md §impact — the upgrade to a target package previewed on the adopter's own
// `HEAD`, in a shared clone of its own: the reds the upgrade adds, each with its fix, and the notes'
// changes that reach this tree silently, with the verdict as the exit status and the last line.
use super::prove::{self, Cloned, Held, Refused, Words};
use super::{doctor, phase_a, Package, Refusal};
use crate::declaration;
use crate::gates::release_bump::{front_matter_release, parse_version, Version};
use crate::release_sections::{self, Section};
use crate::{exit, proc, programs};
use std::path::{Path, PathBuf};

const VERDICT: &str = "IMPACT";
const WORDS: Words = Words { verb: "impact", gerund: "previewing" };
const KNOB: &str = "GATE_SDK_IMPACT_DIR";
const NOTES_DIR: &str = "release-notes";
pub(super) const USAGE: &[&str] = &[
    "usage: checkwright impact [<version>] [--target <dir>]",
    "",
    "Previews upgrading this repository to a release: clones HEAD into a scratch",
    "repository, runs your battery, puts the target package's kits and gate binary",
    "in place there and runs it again, then reads the target's release notes. Each",
    "change that reaches this tree prints as red-until-fixed, with its fix, or as",
    "silent. It writes nothing here and fetches nothing. Without --target, the",
    "target is the package this binary sits in; <version> must match its stamp.",
    "Exit status: 0 nothing red-until-fixed, 1 something is; the last line states it.",
];

#[derive(Debug, Default)]
pub(super) struct Args {
    help: bool,
    version: Option<String>,
    target: Option<PathBuf>,
}

fn usage_refusal(message: String) -> Refusal {
    super::refuse(message, "", exit::USAGE)
}

// spec: installer/SPEC.md §impact — one optional `<version>` and one optional `--target <dir>`, in
// either spelling; any other word is a usage refusal
pub(super) fn parse(args: &[String]) -> Result<Args, Refusal> {
    let mut parsed = Args::default();
    let mut it = args.iter();
    while let Some(a) = it.next() {
        match a.as_str() {
            "-h" | "--help" => parsed.help = true,
            "--target" => match it.next() {
                Some(v) if !v.is_empty() => parsed.target = Some(PathBuf::from(v)),
                _ => return Err(usage_refusal("--target needs a directory".to_string())),
            },
            s if s.starts_with("--target=") => match s.strip_prefix("--target=").filter(|v| !v.is_empty()) {
                Some(v) => parsed.target = Some(PathBuf::from(v)),
                None => return Err(usage_refusal("--target needs a directory".to_string())),
            },
            s if s.starts_with('-') => return Err(usage_refusal(format!("unknown argument: {}", s))),
            s if parsed.version.is_none() => parsed.version = Some(s.to_string()),
            s => return Err(usage_refusal(format!("unknown argument: {}", s))),
        }
    }
    Ok(parsed)
}

pub fn run(args: &[String]) -> i32 {
    let parsed = match parse(args) {
        Ok(p) => p,
        Err(r) => {
            eprintln!("checkwright impact: {}", r.message);
            eprintln!("  {}", USAGE[0]);
            return r.code;
        }
    };
    if parsed.help {
        for line in USAGE {
            println!("{}", line);
        }
        return 0;
    }
    match preview(&parsed) {
        Ok(report) => {
            for line in &report.lines {
                println!("{}", line);
            }
            println!(
                "{}: {} red-until-fixed, {} silent — v{} → v{}",
                VERDICT, report.red, report.silent, report.from, report.to
            );
            i32::from(report.red > 0)
        }
        Err(r) => {
            eprintln!("\n{}: FAIL(env) — {}", VERDICT, r.cause);
            if !r.help.is_empty() {
                eprintln!("  help: {}", r.help);
            }
            exit::FAIL_ENV
        }
    }
}

fn refused(cause: impl Into<String>, help: impl Into<String>) -> Refused {
    Refused { cause: cause.into(), help: help.into() }
}

// spec: installer/SPEC.md §impact — the target package: its root, its payload, the binary for this
// host's target and its version stamp
struct Target {
    root: PathBuf,
    payload: PathBuf,
    binary: PathBuf,
    version: String,
}

const TARGET_HELP: &str =
    "name an unpacked package directory with --target: the tarball's root, or an npm install's package directory.";

fn target(at: Option<&Path>) -> Result<Target, Refused> {
    let (root, payload, host) = match at {
        Some(dir) => (dir.to_path_buf(), crate::walk::child(dir, "payload"), env!("CHECKWRIGHT_TARGET").to_string()),
        None => match super::package("impact previews") {
            Ok(p) => (p.root, p.payload, p.target),
            Err(_) => return Err(refused("this binary sits in no package, and no --target names one", TARGET_HELP)),
        },
    };
    if !payload.is_dir() {
        return Err(refused(format!("{} holds no payload/", root.display()), TARGET_HELP));
    }
    let pkg = Package { root: root.clone(), payload: payload.clone(), artifact: PathBuf::new(), target: host.clone() };
    let version = super::init::read_package_field(&pkg, &["version"]);
    if version.is_empty() {
        return Err(refused(format!("{} carries no version stamp", root.display()), TARGET_HELP));
    }
    let dir = payload.join(super::ARTIFACT_DIR).join(&host);
    let binaries: Vec<String> = crate::walk::list_dir(&dir)
        .unwrap_or_default()
        .into_iter()
        .filter(|(name, is_dir)| !is_dir && !name.ends_with(".sha256"))
        .map(|(name, _)| name)
        .collect();
    let [binary] = binaries.as_slice() else {
        return Err(refused(format!("{} carries no gate binary for this host's target, {}", root.display(), host), TARGET_HELP));
    };
    Ok(Target { binary: dir.join(binary), root, payload, version: bare(&version).to_string() })
}

fn bare(version: &str) -> &str {
    let v = version.trim();
    v.strip_prefix('v').unwrap_or(v)
}

fn version_of(raw: &str, source: &str) -> Result<Version, Refused> {
    parse_version(bare(raw), source).map_err(|e| refused(e, ""))
}

// spec: installer/SPEC.md §impact — the shared clone's directory, removed on every exit path that
// returns; a removal that fails names the directory for deletion
struct ScratchClone(PathBuf);

impl Drop for ScratchClone {
    fn drop(&mut self) {
        if let Err(e) = std::fs::remove_dir_all(&self.0) {
            if e.kind() != std::io::ErrorKind::NotFound {
                eprintln!("checkwright impact: could not remove the scratch clone {}: {}", self.0.display(), e);
                eprintln!("  help: delete {} by hand.", self.0.display());
            }
        }
    }
}

fn make_clone_dir(root: &Path, gates: &str) -> Result<ScratchClone, Refused> {
    let value = crate::knobs::wire_in(root, gates, KNOB).map_err(|e| refused(format!("{} does not resolve: {}", KNOB, e), ""))?;
    let base = if crate::walk::path_root(&value).is_some() { PathBuf::from(&value) } else { crate::walk::child(root, &value) };
    crate::walk::make_scratch(&base).map_err(|e| refused(format!("cannot make {} ({}): {}", base.display(), KNOB, e), ""))?;
    let stamp = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_nanos()).unwrap_or(0);
    for n in 0..64u32 {
        let dir = base.join(format!("checkwright-impact.{}.{}.{}", std::process::id(), stamp, n));
        match std::fs::create_dir(&dir) {
            Ok(()) => return Ok(ScratchClone(dir)),
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => continue,
            Err(e) => return Err(refused(format!("cannot create the scratch clone under {}: {}", base.display(), e), "")),
        }
    }
    Err(refused(format!("cannot create the scratch clone under {}: every candidate name was taken", base.display()), ""))
}

struct Report {
    lines: Vec<String>,
    red: usize,
    silent: usize,
    from: String,
    to: String,
}

fn preview(args: &Args) -> Result<Report, Refused> {
    let target = target(args.target.as_deref())?;
    if let Some(v) = &args.version {
        if bare(v) != target.version {
            return Err(refused(
                format!("{} is not the target's version, v{}", v, target.version),
                "name the version the target package carries, or drop it.",
            ));
        }
    }
    let held = prove::preconditions(&WORDS)?;
    let from = bare(&held.manifest.field("version")).to_string();
    if from.is_empty() {
        return Err(refused(format!("the {} carries no version", super::lock::FILE), held.init_help.clone()));
    }
    let (lock_v, target_v) = (version_of(&from, super::lock::FILE)?, version_of(&target.version, "the target package")?);
    if target_v <= lock_v {
        return Err(refused(
            format!("the target, v{}, is not above the installed v{}; there is no upgrade to preview", target.version, from),
            "name a package newer than this install with --target.",
        ));
    }
    let gates_abs = crate::walk::onto(&held.root, &held.gates_dir).to_string_lossy().into_owned();
    let dir = make_clone_dir(&held.root, &gates_abs)?;
    let cloned = prove::clone_into(&WORDS, &held, dir.0.clone(), &["--shared"])?;
    let mut lines = Vec::new();
    let (red, silent) = upgrade(&held, &cloned, &target, &lock_v, &target_v, &mut lines)?;
    drop(dir);
    Ok(Report { lines, red, silent, from, to: target.version })
}

// spec: installer/SPEC.md §impact — the battery's red gates, off its own summary line
fn reds(which: &str, code: i32, out: &str) -> Result<Vec<String>, Refused> {
    let line = out.lines().rfind(|l| l.contains(" gates FAILED: ") && l.split(' ').next().is_some_and(|n| n.parse::<u32>().is_ok()));
    match line {
        Some(l) => Ok(l.split_once("FAILED: ").map(|(_, t)| t).unwrap_or("").split_whitespace().map(String::from).collect()),
        None if code == 0 => Ok(Vec::new()),
        None => Err(refused(format!("the {} battery exited {} and printed no summary line to read its reds from", which, code), "")),
    }
}

// spec: installer/SPEC.md §impact — a gate's first finding line, the first line its block prints
fn first_finding(out: &str, gate: &str) -> String {
    let head = format!("===== {} =====", gate);
    let verdict = format!("FAIL: {}", gate);
    let mut on = false;
    for line in out.lines() {
        if line.contains(&head) {
            on = true;
            continue;
        }
        if !on || line.trim().is_empty() {
            continue;
        }
        return line.trim().to_string();
    }
    verdict
}

fn battery(which: &str, cloned: &Cloned, env: &[(String, String)]) -> Result<(Vec<String>, String), Refused> {
    let (code, out) = prove::door_run(&cloned.clone, &cloned.bin, &["--run"], env)
        .map_err(|e| refused(format!("the {} gate binary could not be spawned: {}", which, e), ""))?;
    let out = String::from_utf8_lossy(&out).into_owned();
    Ok((reds(which, code, &out)?, out))
}

fn upgrade(
    held: &Held,
    cloned: &Cloned,
    target: &Target,
    lock_v: &Version,
    target_v: &Version,
    lines: &mut Vec<String>,
) -> Result<(usize, usize), Refused> {
    if phase_a::within(&cloned.clone, &cloned.bin).is_none() {
        return Err(refused(
            format!("GATE_SDK_NATIVE_BIN names {}, outside the clone, where impact cannot put the target's binary", cloned.bin),
            "",
        ));
    }
    let env: Vec<(String, String)> =
        cloned.carried.iter().map(|rel| ("GATE_SDK_NATIVE_BIN".to_string(), rel.clone())).collect();
    let knobs = crate::knobs::set_in(&cloned.clone, &cloned.gates);

    // spec: installer/SPEC.md §impact — step 1, the current battery's reds are the baseline
    let (baseline, _) = battery("current", cloned, &env)?;

    // spec: installer/SPEC.md §impact — step 2, phase A from the target's payload
    apply_phase_a(held, cloned, target, &env)?;

    // spec: installer/SPEC.md §impact — step 3, phase B's reds minus the baseline's
    let (after, out) = battery("target's", cloned, &env)?;
    let registry = registry(held, cloned);
    let mut upgrade_reds: Vec<String> = after.into_iter().filter(|g| !baseline.contains(g)).collect();
    upgrade_reds.sort_by_key(|g| (registry.iter().position(|r| r == g).unwrap_or(usize::MAX), g.clone()));

    let notes_dir = target.root.join(NOTES_DIR);
    let bullets = if notes_dir.is_dir() {
        let roster = release_sections::roster().map_err(|e| refused(e, ""))?;
        read_notes(&notes_dir, lock_v, target_v, &roster)?
    } else {
        Vec::new()
    };
    let silent = render(&upgrade_reds, &|g| first_finding(&out, g), &bullets, &registry, &knobs, lines);
    if !notes_dir.is_dir() {
        lines.push(format!("note: the target carries no {}/, so no silent change was read.", NOTES_DIR));
    }
    Ok((upgrade_reds.len(), silent))
}

fn registry(held: &Held, cloned: &Cloned) -> Vec<String> {
    doctor::registry_path(&held.manifest, &cloned.clone, &held.gates_dir)
        .and_then(|(list, _)| std::fs::read_to_string(cloned.clone.join(list)).ok())
        .map(|t| crate::registry::members(&t))
        .unwrap_or_default()
}

// spec: installer/SPEC.md §impact — the lock's kits replaced by the target's, the shell configs they
// replaced retired, the target's binary at the seam's path, and the regen run with it
fn apply_phase_a(held: &Held, cloned: &Cloned, target: &Target, env: &[(String, String)]) -> Result<(), Refused> {
    let clone = &cloned.clone;
    let fail = |what: String| refused(format!("phase A: {}", what), "");
    let kits: Vec<String> = held
        .manifest
        .field("kits")
        .split_whitespace()
        .filter(|k| target.payload.join(k).is_dir())
        .map(String::from)
        .collect();
    for kit in &kits {
        let from = target.payload.join(kit);
        let files = super::files_under(&from).map_err(fail)?;
        match std::fs::remove_dir_all(clone.join(kit)) {
            Err(e) if e.kind() != std::io::ErrorKind::NotFound => return Err(fail(format!("cannot remove {} in the clone: {}", kit, e))),
            _ => {}
        }
        for rel in files {
            let dest = clone.join(kit).join(&rel);
            if let Some(parent) = dest.parent() {
                std::fs::create_dir_all(parent).map_err(|e| fail(format!("cannot create {}: {}", parent.display(), e)))?;
            }
            crate::install::copy_atomically(&from.join(&rel), &dest, false).map_err(fail)?;
        }
    }
    let roots: Vec<PathBuf> = kits.iter().map(|k| target.payload.join(k)).collect();
    let roots: Vec<&Path> = roots.iter().map(PathBuf::as_path).collect();
    phase_a::retire_shell_configs(clone, &roots, &held.gates_dir)
        .map_err(|(legacy, e)| fail(format!("cannot retire {}: {}", legacy, e)))?;
    crate::install::copy_atomically(&target.binary, &clone.join(&cloned.bin), true).map_err(fail)?;

    let mut set = vec![("GIT_TERMINAL_PROMPT".to_string(), "0".to_string())];
    set.extend_from_slice(env);
    let unset: Vec<String> = proc::GIT_REPO_LOCATORS.iter().map(|s| s.to_string()).collect();
    let door = crate::walk::onto(clone, &cloned.bin).to_string_lossy().into_owned();
    let arm = |args: &[&str]| -> Result<(i32, Vec<u8>), String> {
        let child = proc::ChildEnv { set: &set, unset: &unset, cwd: Some(clone) };
        let done = proc::run_with_stdin_in(&programs::CHECKWRIGHT_GATES.at(door.clone()), args, b"", &child)?;
        Ok((done.reported_code(), done.streams().0.to_vec()))
    };
    phase_a::regenerate(clone, &arm).map_err(|f| {
        fail(match f {
            phase_a::RegenFail::Spawn(e) => format!("the target's gate binary could not be spawned: {}", e),
            phase_a::RegenFail::Unresolved => "the target's binary could not resolve GATE_SDK_GRAPH_ARTIFACT in the clone".to_string(),
            phase_a::RegenFail::Empty => "the target's binary resolved GATE_SDK_GRAPH_ARTIFACT to an empty path".to_string(),
            phase_a::RegenFail::Escapes => "the target's binary resolved GATE_SDK_GRAPH_ARTIFACT outside the clone, which the preview refuses to write".to_string(),
            phase_a::RegenFail::Emit => "the target's binary could not emit the graph in the clone".to_string(),
        })
    })
}

// spec: installer/SPEC.md §impact — one declaration-bearing bullet: its text, its lead token under
// its section's rule, and every name it carries before its `Problem:` label, the lead and each code span
#[derive(Debug, PartialEq)]
struct Bullet {
    text: String,
    lead: Option<String>,
    names: Vec<String>,
}

fn code_spans(text: &str) -> Vec<String> {
    let parts: Vec<&str> = text.split('`').collect();
    parts
        .iter()
        .enumerate()
        .filter(|(i, s)| i % 2 == 1 && *i + 1 < parts.len() && !s.trim().is_empty())
        .map(|(_, s)| s.trim().to_string())
        .collect()
}

// spec: installer/SPEC.md §impact — a note's declaration-bearing bullets in the note's own order,
// each section read under the running tree's roster
fn note_bullets(text: &str, roster: &[Section]) -> Vec<Bullet> {
    let mut at: Vec<(usize, Bullet)> = Vec::new();
    for section in roster {
        let Some(rule) = section.role.token_rule() else {
            continue;
        };
        for line in declaration::section_bullets(text, &section.names()).unwrap_or_default() {
            let offset = line.as_ptr() as usize - text.as_ptr() as usize;
            let body = line.trim_start();
            let body = body.strip_prefix(['-', '*']).unwrap_or(body).trim();
            let lead = declaration::bullet_token(line, rule).map(String::from);
            let mut names: Vec<String> = lead.iter().cloned().collect();
            names.extend(code_spans(declaration::declaration(body)));
            at.push((offset, Bullet { text: body.to_string(), lead, names }));
        }
    }
    at.sort_by_key(|(o, _)| *o);
    at.into_iter().map(|(_, b)| b).collect()
}

// spec: installer/SPEC.md §impact — the notes whose `release:` lies in (lock, target], newest first
fn read_notes(dir: &Path, above: &Version, upto: &Version, roster: &[Section]) -> Result<Vec<Bullet>, Refused> {
    let mut notes: Vec<(Version, String, String)> = Vec::new();
    for (name, is_dir) in crate::walk::list_dir(dir).map_err(|e| refused(e, ""))? {
        if is_dir {
            continue;
        }
        let text = std::fs::read(dir.join(&name))
            .map(|b| String::from_utf8_lossy(&b).into_owned())
            .map_err(|e| refused(format!("cannot read {}/{}: {}", NOTES_DIR, name, e), ""))?;
        let Some(release) = front_matter_release(&text).filter(|r| !r.trim().is_empty()) else {
            continue;
        };
        let v = version_of(&release, &format!("{}/{}", NOTES_DIR, name))?;
        if v > *above && v <= *upto {
            notes.push((v, name, text));
        }
    }
    notes.sort_by(|a, b| b.0.cmp(&a.0).then_with(|| a.1.cmp(&b.1)));
    Ok(notes.iter().flat_map(|(_, _, text)| note_bullets(text, roster)).collect())
}

fn absolute(s: &str) -> bool {
    // path-dialect-exempt: the anchor class of a glob's text, the spec's two opening characters, compared text to text and never opened
    s.starts_with('/') || s.starts_with('~')
}

// spec: installer/SPEC.md §impact — the reach filter: a registered gate named, a set knob named, or
// a glob-shaped span sharing an anchor class with an element of a set knob
fn reaches(b: &Bullet, registry: &[String], knobs: &[(&str, Vec<String>)]) -> bool {
    let gate = b.names.iter().any(|n| registry.contains(n));
    let knob = b.names.iter().any(|n| knobs.iter().any(|(k, _)| k == n));
    let glob = b.names.iter().filter(|n| n.contains(['*', '?', '['])).any(|g| {
        knobs.iter().flat_map(|(_, els)| els.iter()).any(|e| absolute(e) == absolute(g))
    });
    gate || knob || glob
}

// spec: installer/SPEC.md §impact — the entries: each upgrade red with every bullet naming it as a
// fix line, else its first finding line, then each reaching bullet naming no upgrade red as silent
fn render(
    upgrade_reds: &[String],
    finding: &dyn Fn(&str) -> String,
    bullets: &[Bullet],
    registry: &[String],
    knobs: &[(&str, Vec<String>)],
    lines: &mut Vec<String>,
) -> usize {
    for g in upgrade_reds {
        lines.push(format!("red-until-fixed {}", g));
        let fixes: Vec<&Bullet> = bullets.iter().filter(|b| b.names.contains(g)).collect();
        if fixes.is_empty() {
            lines.push(format!("  fix: {} (undeclared in the notes)", finding(g)));
        }
        for b in fixes {
            lines.push(format!("  fix: {}", b.text));
        }
    }
    let mut silent = 0;
    for b in bullets {
        if b.names.iter().any(|n| upgrade_reds.contains(n)) || !reaches(b, registry, knobs) {
            continue;
        }
        let lead = b.lead.clone().or_else(|| b.names.first().cloned()).unwrap_or_else(|| "-".to_string());
        lines.push(format!("silent {} — {}", lead, b.text));
        silent += 1;
    }
    silent
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::release_sections::Role;

    fn args(a: &[&str]) -> Vec<String> {
        a.iter().map(|s| s.to_string()).collect()
    }

    // spec: installer/SPEC.md §impact — a version and `--target` in either spelling parse; an
    // unknown flag, a second operand and a bare `--target` are usage refusals
    #[test]
    fn the_parser_takes_a_version_and_a_target() {
        let p = parse(&args(&["0.2.0", "--target", "pkg"])).expect("parses");
        assert_eq!((p.version.as_deref(), p.target), (Some("0.2.0"), Some(PathBuf::from("pkg"))));
        assert_eq!(parse(&args(&["--target=pkg"])).expect("parses").target, Some(PathBuf::from("pkg")));
        for bad in [&["--dry-run"][..], &["1", "2"], &["--target"], &["--target="]] {
            assert_eq!(parse(&args(bad)).err().map(|r| r.code), Some(exit::USAGE), "{:?}", bad);
        }
    }

    fn roster() -> Vec<Section> {
        let s = |role, h: &str| Section { role, heading: h.to_string(), aliases: Vec::new() };
        vec![s(Role::Brief, "In brief"), s(Role::Gates, "Gates"), s(Role::Knobs, "Knobs"), s(Role::Behavior, "Behavior")]
    }

    const NOTE: &str = "---\nrelease: v0.3.0\n---\n\n## In brief\n\n- `check-a` is mentioned here only\n\n\
                        ## Behavior\n\n- **Seeding** now writes `check-a`'s block\n\n## Gates\n\n- `check-b` tightened\n\n\
                        ## Knobs\n\n- `K_ONE` — new\n- `K_GLOB` matches `/abs/*.md`\n";

    // spec: installer/SPEC.md §impact — the brief is no declaration, and the bullets keep the note's
    // order across sections, each with its lead and its code spans
    #[test]
    fn a_notes_bullets_are_read_in_its_own_order() {
        let b = note_bullets(NOTE, &roster());
        let texts: Vec<&str> = b.iter().map(|b| b.text.as_str()).collect();
        assert_eq!(texts, ["**Seeding** now writes `check-a`'s block", "`check-b` tightened", "`K_ONE` — new", "`K_GLOB` matches `/abs/*.md`"]);
        assert_eq!(b[0].lead.as_deref(), Some("Seeding"));
        assert_eq!(b[0].names, ["Seeding", "check-a"]);
        assert_eq!(code_spans("a `b` c `d"), ["b"]);
    }

    // spec: installer/SPEC.md §impact — notes in (lock, target] only, newest first
    #[test]
    fn the_note_range_is_open_below_and_closed_above() {
        let d = std::env::temp_dir().join(format!("cw-impact-notes-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).expect("scratch");
        let note = |v: &str| format!("---\nrelease: v{}\n---\n\n## Gates\n\n- `check-{}` x\n", v, v.replace('.', ""));
        for v in ["0.1.0", "0.2.0", "0.3.0", "0.4.0"] {
            std::fs::write(d.join(format!("{}.md", v)), note(v)).expect("note");
        }
        std::fs::write(d.join("post.md"), "no front matter\n").expect("post");
        let v = |s: &str| parse_version(s, "t").expect("version");
        let got = read_notes(&d, &v("0.1.0"), &v("0.3.0"), &roster()).ok().expect("reads");
        let leads: Vec<&str> = got.iter().filter_map(|b| b.lead.as_deref()).collect();
        assert_eq!(leads, ["check-030", "check-020"]);
        let _ = std::fs::remove_dir_all(&d);
    }

    // spec: installer/SPEC.md §impact — a red gate takes every naming bullet as a fix line, in order;
    // an undeclared one its first finding; a reaching bullet naming no red prints silent
    #[test]
    fn the_entries_split_red_from_silent() {
        let b = note_bullets(NOTE, &roster());
        let registry = args(&["check-a", "check-c"]);
        let knobs: Vec<(&str, Vec<String>)> = vec![("K_ONE", args(&["docs/x.md"]))];
        let mut lines = Vec::new();
        let reds = args(&["check-a", "check-c"]);
        let silent = render(&reds, &|g| format!("{} found x", g), &b, &registry, &knobs, &mut lines);
        assert_eq!(
            lines,
            [
                "red-until-fixed check-a",
                "  fix: **Seeding** now writes `check-a`'s block",
                "red-until-fixed check-c",
                "  fix: check-c found x (undeclared in the notes)",
                "silent K_ONE — `K_ONE` — new",
            ]
        );
        assert_eq!(silent, 1);
    }

    // spec: installer/SPEC.md §impact — a glob reaches through its anchor class alone
    #[test]
    fn a_glob_reaches_through_its_anchor_class() {
        let b = Bullet { text: String::new(), lead: None, names: args(&["/abs/*.md"]) };
        assert!(!reaches(&b, &[], &[("K", args(&["rel/*.md"]))]));
        assert!(reaches(&b, &[], &[("K", args(&["~/x"]))]));
        assert!(!reaches(&b, &[], &[]));
    }

    // spec: installer/SPEC.md §impact — a probe's command is never read as a name, and a bullet
    // without the field reads every span
    #[test]
    fn a_probe_span_reaches_nothing() {
        let note = "## Gates\n\n- `check-b` tightened. Problem: x. Probe: `check-a --x 'docs/*'` — y.\n\n## Knobs\n\n- `K_ONE` — new\n";
        let b = note_bullets(note, &roster());
        assert_eq!(b[0].names, ["check-b", "check-b"]);
        assert!(!reaches(&b[0], &args(&["check-a"]), &[("K", args(&["rel/x"]))]));
        assert_eq!(b[1].names, ["K_ONE", "K_ONE"]);
    }

    // spec: installer/SPEC.md §impact — the reds off the summary line, a green run none, and a red run
    // with no summary a refusal
    #[test]
    fn the_reds_come_off_the_summary_line() {
        assert_eq!(reds("t", 1, "x\n2 of 9 gates FAILED: check-a check-b\n").ok(), Some(args(&["check-a", "check-b"])));
        assert_eq!(reds("t", 0, "All 9 gates passed\n").ok(), Some(Vec::new()));
        assert!(reds("t", 1, "boom\n").is_err());
        assert_eq!(first_finding("===== check-a =====\n\n  a finding\nFAIL: check-a (exit 1)\n", "check-a"), "a finding");
    }
}
