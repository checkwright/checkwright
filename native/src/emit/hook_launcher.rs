// spec: gate-sdk/SPEC.md §git-hook — the binary under a served hook's name: it starts the binary
// `GATE_SDK_NATIVE_BIN` names on the `--git-hook` arm and returns its status, never judging itself
// spec: gate-sdk/SPEC.md §install-hooks — the hooks directory's one derivation, read by the arm that
// places it and by the installer verbs that report and remove it
use crate::exit::{self, Fault};
use crate::knobs::{self, gate_sdk};
use crate::{knobfile, proc, programs, walk};
use std::path::{Path, PathBuf};

pub const SERVED: &[&str] = &["pre-commit", "commit-msg"];

pub const DIR: &str = "gate-hooks";

// spec: gate-sdk/SPEC.md §install-hooks — githooks(5)'s roster at the git release this build read
pub const GIT_HOOKS: &[&str] = &[
    "applypatch-msg",
    "pre-applypatch",
    "post-applypatch",
    "pre-commit",
    "pre-merge-commit",
    "prepare-commit-msg",
    "commit-msg",
    "post-commit",
    "pre-rebase",
    "post-checkout",
    "post-merge",
    "pre-push",
    "pre-receive",
    "update",
    "proc-receive",
    "post-receive",
    "post-update",
    "reference-transaction",
    "push-to-checkout",
    "pre-auto-gc",
    "post-rewrite",
    "sendemail-validate",
    "fsmonitor-watchman",
    "p4-changelist",
    "p4-prepare-changelist",
    "p4-post-changelist",
    "p4-pre-submit",
    "post-index-change",
];

fn git_hook_under(name: &str, suffix: &str) -> bool {
    GIT_HOOKS.contains(&name) || GIT_HOOKS.contains(&strip_suffix_of(name, suffix))
}

pub fn git_hook_named(name: &str) -> bool {
    git_hook_under(name, std::env::consts::EXE_SUFFIX)
}

const BIN_KNOB: &str = "GATE_SDK_NATIVE_BIN";

fn strip_suffix_of<'a>(name: &'a str, suffix: &str) -> &'a str {
    if suffix.is_empty() || name.len() <= suffix.len() || !name.is_char_boundary(name.len() - suffix.len()) {
        return name;
    }
    let (stem, tail) = name.split_at(name.len() - suffix.len());
    if tail.eq_ignore_ascii_case(suffix) {
        stem
    } else {
        name
    }
}

fn served_under(started_as: &str, suffix: &str) -> Option<&'static str> {
    let name = Path::new(started_as).file_name()?.to_str()?;
    let stem = strip_suffix_of(name, suffix);
    SERVED.iter().copied().find(|h| *h == stem)
}

pub fn served(started_as: &str) -> Option<&'static str> {
    served_under(started_as, std::env::consts::EXE_SUFFIX)
}

// spec: gate-sdk/SPEC.md §install-hooks — a hook file's name with the host's executable suffix removed
pub fn stem(name: &str) -> &str {
    strip_suffix_of(name, std::env::consts::EXE_SUFFIX)
}

pub fn file_name(hook: &str) -> String {
    format!("{}{}", hook, std::env::consts::EXE_SUFFIX)
}

// spec: gate-sdk/SPEC.md §install-hooks — a common directory git spells outside UTF-8 is the named
// refusal; a git that cannot answer is no hooks directory
pub fn hooks_dir(root: &str) -> Result<Option<PathBuf>, String> {
    let Ok(out) = proc::run(&programs::GIT, &["-C", root, "rev-parse", "--git-common-dir"]) else { return Ok(None) };
    let Some(raw) = out.stdout() else { return Ok(None) };
    let dir = std::str::from_utf8(raw)
        .map_err(|_| walk::not_utf8("git's common directory", walk::escaped_bytes(raw).trim()))?
        .trim();
    if dir.is_empty() {
        return Ok(None);
    }
    Ok(Some(PathBuf::from(walk::abs_against(root, dir)).join(DIR)))
}

// spec: gate-sdk/SPEC.md §install-hooks — two directories are one where both resolve physically to
// one path, a part that does not exist yet kept as spelled
pub fn same_dir(a: &Path, b: &Path) -> bool {
    let physical = |p: &Path| walk::physical_against(".", &p.display().to_string());
    physical(a) == physical(b)
}

// spec: gate-sdk/SPEC.md §install-hooks — the held-key line names the key as git prints it
pub fn hooks_path(root: &str) -> Result<Option<String>, String> {
    let Ok(out) = proc::run(&programs::GIT, &["-C", root, "config", "--get", "core.hooksPath"]) else {
        return Ok(None);
    };
    let raw = out.stdout().unwrap_or_default();
    let value = std::str::from_utf8(raw)
        .map_err(|_| walk::not_utf8("core.hooksPath", walk::escaped_bytes(raw).trim()))?
        .trim();
    Ok((!value.is_empty()).then(|| value.to_string()))
}

// spec: gate-sdk/SPEC.md §install-hooks — opted in is `core.hooksPath` naming the hooks directory
pub fn opted_in(root: &str, dir: &Path) -> Result<bool, String> {
    Ok(hooks_path(root)?.is_some_and(|v| same_dir(Path::new(&walk::physical_against(root, &v)), dir)))
}

pub fn missing(dir: &Path) -> Vec<String> {
    SERVED.iter().map(|h| file_name(h)).filter(|f| !dir.join(f).is_file()).collect()
}

// spec: gate-sdk/SPEC.md §install-hooks — `--refresh`'s predicate: a served hook in the hooks directory
pub fn holds_served(dir: &Path) -> bool {
    missing(dir).len() < SERVED.len()
}

// spec: gate-sdk/SPEC.md §git-hook — under GATE_SDK_KNOB_OVERLAYS=off an unread overlay setting the
// binary's knob is named on a help line of its own
fn refusal(hook: &str, bin: &str, cause: &str, remedy: &str, skipped: Option<String>) -> String {
    let skipped = skipped.map_or_else(String::new, |p| {
        format!("\n  help: {}=off skips {}, which sets {}", knobs::OVERLAYS_VAR, p, BIN_KNOB)
    });
    format!(
        "{}: cannot start the gate binary at {} ({}) — the hook could not run; treating as failure (not clean)\n  help: {}, or bypass once with: git commit --no-verify\n  help: to retire the hooks, run checkwright uninstall where the installer placed them, else restore core.hooksPath before deleting the hooks directory (installer/SPEC.md §Reviewing the pre-commit hook){}",
        hook, bin, cause, remedy, skipped
    )
}

// spec: gate-sdk/SPEC.md §Layout and configuration — what a placed hook does in a worktree holding
// no install
pub const NO_INSTALL_KNOB: &str = "GATE_SDK_HOOKS_NO_INSTALL";

// spec: gate-sdk/SPEC.md §git-hook — the clone's carrier for the knob, read only where no knob layer
// carries it
pub const NO_INSTALL_KEY: &str = "gate-sdk.hooksNoInstall";

// spec: gate-sdk/SPEC.md §git-hook — whether a worktree holding no install refuses the commit, empty
// taking the default `pass`
pub fn no_install_refuses(value: &str) -> Result<bool, String> {
    refuses_as(value, NO_INSTALL_KNOB)
}

fn refuses_as(value: &str, carrier: &str) -> Result<bool, String> {
    match value {
        "" | "pass" => Ok(false),
        "refuse" => Ok(true),
        other => Err(format!("{} must be pass|refuse (got '{}')", carrier, control_escaped(other))),
    }
}

// spec: gate-sdk/SPEC.md §git-hook — a refused value is echoed with each control character escaped,
// so a refusal never moves the terminal
fn control_escaped(value: &str) -> String {
    value.chars().map(|c| if c.is_control() { c.escape_default().to_string() } else { c.to_string() }).collect()
}

// spec: gate-sdk/SPEC.md §git-hook — the key's value is git's stdout less the one line feed git ends
// it with, so a CR or a further newline the value holds is part of it
fn key_value(stdout: &[u8]) -> String {
    let text = String::from_utf8_lossy(stdout);
    text.strip_suffix('\n').unwrap_or(&text).to_string()
}

// spec: gate-sdk/SPEC.md §git-hook — the key through every scope git reads: exit 1 is unset, any other
// failure an unreadable config
fn key_read(root: &Path) -> Result<Option<String>, String> {
    let root = root.display().to_string();
    let done = proc::run(&programs::GIT, &["-C", &root, "config", "--get", NO_INSTALL_KEY])?;
    match done.stdout() {
        Some(out) => Ok(Some(key_value(out))),
        None if done.code() == Some(1) => Ok(None),
        None => Err(format!("cannot read git config {}: {}", NO_INSTALL_KEY, done.failure_report().unwrap_or_default())),
    }
}

// spec: gate-sdk/SPEC.md §git-hook — the no-install verdict and the carrier that gave it: a knob
// layer's value, empty included, answers before the clone's key does; the error carries its exit,
// and a mistyped key names the command that finds where it is set
fn no_install_verdict(
    layered: Result<Option<String>, String>,
    key: impl FnOnce() -> Result<Option<String>, String>,
) -> Result<(bool, &'static str), (i32, String)> {
    let failed = |code: i32| move |e: String| (code, format!("{} — the hook could not run; treating as failure (not clean)", e));
    match layered.map_err(failed(exit::REFUSED))? {
        Some(v) => no_install_refuses(&v).map(|r| (r, NO_INSTALL_KNOB)).map_err(failed(exit::REFUSED)),
        None => match key().map_err(failed(exit::TOOL))? {
            Some(v) => refuses_as(&v, NO_INSTALL_KEY).map(|r| (r, NO_INSTALL_KEY)).map_err(|e| {
                let (code, line) = failed(exit::REFUSED)(e);
                (code, format!("{}\n  help: find where it is set with: git config --show-origin --get {}", line, NO_INSTALL_KEY))
            }),
            None => Ok((false, NO_INSTALL_KEY)),
        },
    }
}

// spec: gate-sdk/SPEC.md §git-hook — the launcher's read of a knob: a scalar's precedence over the
// two knob files, each parsed only on the lines naming it, so a name this build's table lacks is the
// started build's to judge; unset or empty is `None`, each knob's default its caller's
fn knob_read(knob: &str) -> Result<Option<String>, String> {
    Ok(knob_layered(knob)?.filter(|v| !v.is_empty()))
}

// spec: gate-sdk/SPEC.md §git-hook — the same read keeping an empty layer apart from an unset one
fn knob_layered(knob: &str) -> Result<Option<String>, String> {
    let set = |var: String| std::env::var(var).ok().filter(|v| !v.is_empty());
    let named = set(gate_sdk::KIT.knob_file_var());
    let local = set(gate_sdk::KIT.local_knob_file_var());
    knob_from(knob, std::env::var(knob).ok(), &knobs::gates_dir(), named.as_deref(), local.as_deref(), overlays_read())
}

// spec: gate-sdk/SPEC.md §git-hook — the overlay is skipped where GATE_SDK_KNOB_OVERLAYS is exactly
// `off`; any other value is the started binary's to judge
fn overlays_read() -> bool {
    std::env::var(knobs::OVERLAYS_VAR).map_or(true, |v| v != "off")
}

// spec: gate-sdk/SPEC.md §git-hook — under `off`, the unread overlay that sets the binary's knob,
// named where the environment does not set it
fn skipped_overlay() -> Option<String> {
    if overlays_read() || std::env::var(BIN_KNOB).is_ok_and(|v| !v.is_empty()) {
        return None;
    }
    let path = std::env::var(gate_sdk::KIT.local_knob_file_var())
        .ok()
        .filter(|v| !v.is_empty())
        .unwrap_or_else(|| format!("{}/{}-config.local.knobs", knobs::gates_dir(), gate_sdk::KIT.stem()));
    overlay_sets_bin(&path).then_some(path)
}

fn overlay_sets_bin(path: &str) -> bool {
    matches!(in_file(BIN_KNOB, path, None), Ok(Some(v)) if !v.is_empty())
}

fn bin_knob() -> Result<String, String> {
    Ok(knob_read(BIN_KNOB)?.unwrap_or_else(gate_sdk::host_native_bin))
}

// spec: gate-sdk/SPEC.md §git-hook — a crate knob this read refuses is the started binary's to
// judge, so the remedy falls to the default
fn absent_remedy() -> String {
    let crate_dir = knob_read("GATE_SDK_NATIVE_CRATE").ok().flatten().unwrap_or_else(|| "native".to_string());
    match walk::designation() {
        Ok(Some((project, source))) if !same_dir(Path::new(&project), Path::new(".")) => elsewhere_remedy(&project, &source.named(), &crate_dir),
        _ => crate::installer::lock::absent_bin_remedy(Path::new("."), &crate_dir),
    }
}

// spec: gate-sdk/SPEC.md §git-hook — the remedy where another directory is the project: the directory,
// what names it, and what it lost
fn elsewhere_remedy(project: &str, source: &str, crate_dir: &str) -> String {
    use crate::installer::lock;
    let (root, gates_dir) = (Path::new(project), knobs::gates_dir());
    let knob_file = format!("{}/{}-config.knobs", gates_dir, gate_sdk::KIT.stem());
    let lost = [&gates_dir, &knob_file].into_iter().find(|p| !Path::new(p).exists());
    let whose = format!("the project {}, which {} names,", project, source);
    match lost.filter(|_| !matches!(knob_read(BIN_KNOB), Ok(Some(_)))) {
        Some(at) if lock::path(root).exists() => format!("restore {}: {} holds the gates this commit runs", at, whose),
        Some(at) => format!("check out or install the gates there: {} holds neither {} nor {}", whose, lock::FILE, at),
        None => format!("in {} {}", whose, lock::absent_bin_remedy(root, crate_dir)),
    }
}

fn knob_from(
    knob: &str,
    env: Option<String>,
    dir: &str,
    named: Option<&str>,
    local: Option<&str>,
    overlays: bool,
) -> Result<Option<String>, String> {
    let stem = gate_sdk::KIT.stem();
    let layer = |locator: Option<&str>, var: String, infix: &str| match locator {
        Some(f) => in_file(knob, f, Some(&var)),
        None => in_file(knob, &format!("{}/{}-config{}.knobs", dir, stem, infix), None),
    };
    let set = match env {
        Some(v) => Some(v),
        None => match if overlays { layer(local, gate_sdk::KIT.local_knob_file_var(), ".local")? } else { None } {
            Some(v) => Some(v),
            None => layer(named, gate_sdk::KIT.knob_file_var(), "")?,
        },
    };
    Ok(set)
}

fn in_file(knob: &str, path: &str, named_by: Option<&str>) -> Result<Option<String>, String> {
    if !Path::new(path).is_file() {
        if let Some(var) = named_by {
            return Err(format!("{} names {}, which does not exist, so {} cannot be read", var, path, knob));
        }
        return Ok(None);
    }
    let text = std::fs::read_to_string(path).map_err(|e| format!("cannot read {}: {}", path, e))?;
    let mut found: Option<String> = None;
    for (idx, line) in knobfile::lines(&text).enumerate().filter(|(_, l)| knobfile::names(l, knob)) {
        let lno = idx + 1;
        match knobfile::parse_line(line, path, lno)? {
            Some(e) if e.form == knobfile::Form::Scalar && found.is_none() => found = Some(e.value),
            Some(e) if e.form == knobfile::Form::Scalar => {
                return Err(format!("{}:{}: {} is given twice — keep one line for it", path, lno, knob));
            }
            _ => {
                return Err(format!(
                    "{}:{}: {} is a scalar and this line is not that form — write `{} = value`",
                    path, lno, knob, knob
                ));
            }
        }
    }
    Ok(found)
}

// spec: gate-sdk/SPEC.md §install-hooks — the chain record's file, beside the placed hooks
pub const CHAIN: &str = "chain";

pub const CHAIN_DIR_KEY: &str = "dir=";

pub const CHAIN_RESTORE_KEY: &str = "restore=";

// spec: gate-sdk/SPEC.md §install-hooks — the record's line saying `--force` chained a directory that
// names the hooks directory; a launcher that does not know it reads past it
pub const CHAIN_FORCED: &str = "forced=yes";

// spec: gate-sdk/SPEC.md §install-hooks — the prior hooks directory a placed hook chains, the local
// `core.hooksPath` value the restore line names, and whether `--force` wrote it over a pointer
#[derive(Debug, PartialEq)]
pub struct Chain {
    pub dir: PathBuf,
    pub restore: String,
    pub forced: bool,
}

// spec: gate-sdk/SPEC.md §install-hooks — the spellings a file may name a directory by, over the path
// string alone so each host's forms are tested on every host
pub fn spellings(path: &str, windows: bool) -> Vec<String> {
    let mut out = vec![path.to_string()];
    if windows {
        let forward = path.replace('\\', "/");
        let back = forward.replace('/', "\\");
        let mut drive = forward.chars();
        if let (Some(letter), Some(':'), Some('/')) = (drive.next(), drive.next(), drive.next()) {
            if letter.is_ascii_alphabetic() {
                out.push(format!("/{}/{}", letter.to_ascii_lowercase(), drive.as_str()));
            }
        }
        out.extend([back.replace('\\', "\\\\"), back, forward]);
    }
    out.sort();
    out.dedup();
    out
}

// spec: gate-sdk/SPEC.md §install-hooks — a spelling counts only as a whole path: one a longer path
// runs into, from either side, names another directory
fn holds_spelling(text: &str, spelled: &[String], windows: bool) -> bool {
    let holds = |text: &str, s: &str| {
        text.match_indices(s).any(|(at, _)| path_starts(&text[..at], windows) && path_ends(&text[at + s.len()..]))
    };
    if windows {
        let text = text.to_lowercase();
        return spelled.iter().any(|s| holds(&text, &s.to_lowercase()));
    }
    spelled.iter().any(|s| holds(text, s))
}

fn delimits(c: char) -> bool {
    c.is_whitespace() || c.is_control() || "\"'`=:,;<>|&".contains(c)
}

// spec: gate-sdk/SPEC.md §install-hooks — a closing bracket ends an expansion the path hangs off, so
// it opens none; the separators of a file URL and of Windows' `\\?\` are read past
fn path_starts(before: &str, windows: bool) -> bool {
    let before = before.trim_end_matches(['/', '\\']);
    match before.chars().next_back() {
        None => true,
        Some(c) => delimits(c) || "([{!\u{feff}".contains(c) || before.ends_with(":-") || (windows && c == '?'),
    }
}

fn path_ends(after: &str) -> bool {
    after.chars().next().map_or(true, |c| delimits(c) || ")]}/\\".contains(c))
}

const POINTER_READ: u64 = 1 << 20;

fn head(file: &Path) -> std::io::Result<Vec<u8>> {
    use std::io::Read;
    let mut bytes = Vec::new();
    std::fs::File::open(file).and_then(|f| f.take(POINTER_READ).read_to_end(&mut bytes))?;
    Ok(bytes)
}

// spec: gate-sdk/SPEC.md §install-hooks — whether a file holds the hooks directory's absolute path in
// its first 1 MiB
pub fn holds_path(file: &Path, hooks_dir: &Path) -> std::io::Result<bool> {
    let windows = cfg!(windows);
    let shown = hooks_dir.display().to_string();
    let mut spelled = spellings(&walk::physical_against(".", &shown), windows);
    spelled.extend(spellings(&shown, windows));
    Ok(holds_spelling(&String::from_utf8_lossy(&head(file)?), &spelled, windows))
}

// spec: gate-sdk/SPEC.md §install-hooks — the first file directly in `dir`, a symlink followed, that
// holds that path; a file that cannot be read is the error naming it, since it may be the one
pub fn names_hooks(dir: &Path, hooks_dir: &Path) -> Result<Option<String>, String> {
    if !dir.is_dir() {
        return Ok(None);
    }
    for (name, _) in walk::list_dir(dir)? {
        let file = dir.join(&name);
        let named = file.is_file() && holds_path(&file, hooks_dir)
            .map_err(|e| format!("cannot read {}, which may name {}: {}", file.display(), hooks_dir.display(), e))?;
        if named {
            return Ok(Some(name));
        }
    }
    Ok(None)
}

// spec: gate-sdk/SPEC.md §install-hooks — the served hooks a directory's live hooks do not cover; one
// that covers none starts no gate, whatever its files name
pub fn uncovered(live: &[String]) -> Vec<&'static str> {
    SERVED.iter().copied().filter(|h| !live.iter().any(|n| stem(n) == *h)).collect()
}

// spec: gate-sdk/SPEC.md §install-hooks — the one test a directory keeps the key by: a live served
// hook, then a file naming ours, the files read only where the first holds
pub fn starts_ours(dir: &Path, live: &[String], hooks_dir: &Path) -> Result<Option<String>, String> {
    if uncovered(live).len() == SERVED.len() {
        return Ok(None);
    }
    names_hooks(dir, hooks_dir)
}

// spec: installer/SPEC.md §doctor — one served hook of another directory: whether git starts one there,
// the file a call of ours was read in, and the file one would be added to
pub struct Start {
    pub hook: &'static str,
    pub live: bool,
    pub found: Option<PathBuf>,
    pub at: PathBuf,
}

// spec: installer/SPEC.md §doctor — one plain reading of each: the hook git starts, husky's file of that
// name above a `_`, and the files either names, which are not followed further
pub fn starts(top: &Path, dir: &Path, live: &[String]) -> Vec<Start> {
    let above = dir.parent().filter(|_| dir.file_name().is_some_and(|n| n == "_"));
    let start = |hook: &&'static str| {
        let name = live.iter().find(|n| stem(n) == *hook);
        let husky = above.map(|d| d.join(hook));
        let files = name.map(|n| dir.join(n)).into_iter().chain(name.and(husky.clone()));
        let found = files.filter_map(|f| code_lines(&f).map(|lines| (f, lines))).find_map(|(f, lines)| {
            if calls_ours(&lines) {
                return Some(f);
            }
            named_files(&lines, hook, top, [Some(dir), above]).find(|n| code_lines(n).is_some_and(|l| calls_ours(&l)))
        });
        let at = husky.unwrap_or_else(|| dir.join(name.map_or(*hook, |n| n.as_str())));
        Start { hook, live: name.is_some(), found, at }
    };
    SERVED.iter().map(start).collect()
}

// spec: installer/SPEC.md §doctor — a text file's lines less the comment lines, over its first 1 MiB; a
// file that is no regular one or no text, or cannot be read, has none to judge
fn code_lines(file: &Path) -> Option<String> {
    let bytes = file.is_file().then(|| head(file).ok()).flatten().filter(|b| !b.contains(&0))?;
    let text = String::from_utf8_lossy(&bytes);
    Some(text.lines().filter(|l| !["#", "//"].iter().any(|c| l.trim_start().starts_with(c))).collect::<Vec<_>>().join("\n"))
}

fn calls_ours(lines: &str) -> bool {
    lines.contains(DIR) || lines.contains("--git-hook")
}

// spec: installer/SPEC.md §doctor — the files a hook's words name: from the project's top, whole or past
// a leading expansion, or by their last part beside the hook; another served hook's file is that hook's
fn named_files<'a>(
    lines: &'a str,
    hook: &'a str,
    top: &'a Path,
    beside: [Option<&'a Path>; 2],
) -> impl Iterator<Item = PathBuf> + 'a {
    let words = lines.split(|c: char| delimits(c) || "()".contains(c)).filter(|w| !w.is_empty());
    words
        .flat_map(move |w| {
            let past = w.split_once('/').map(|(_, rest)| rest);
            let last = w.rsplit('/').next().unwrap_or(w);
            let here = beside.into_iter().flatten().map(move |d| d.join(last));
            [Some(w), past].into_iter().flatten().map(|p| top.join(p)).chain(here)
        })
        .filter(move |f| {
            let name = f.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
            served(&name).map_or(true, |h| h == hook) && f.is_file()
        })
}

// spec: installer/SPEC.md §doctor — the served hooks placed with no executable bit, which git passes
// over on a host that has the bit
pub fn inert(dir: &Path) -> Vec<String> {
    SERVED.iter().map(|h| file_name(h)).filter(|f| dir.join(f).is_file() && !proc::is_executable(&dir.join(f))).collect()
}

// spec: installer/SPEC.md §doctor — the directory git starts hooks from where it keeps the key, with
// its file naming ours; a hooks path that does not resolve names none
pub fn pointer(root: &str, hooks_dir: &Path) -> Result<Option<(PathBuf, String)>, String> {
    use super::install_hooks::{prior, Prior};
    match prior(root, hooks_dir) {
        Ok(Prior::Live { dir, names, .. }) => Ok(starts_ours(&dir, &names, hooks_dir)?.map(|file| (dir, file))),
        _ => Ok(None),
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Shell {
    Posix,
    PowerShell,
}

impl Shell {
    pub fn host() -> Shell {
        if cfg!(windows) { Shell::PowerShell } else { Shell::Posix }
    }
}

// spec: gate-sdk/SPEC.md §install-hooks — one single-quoted word in the shell form named, so the
// pasted restore sets the recorded value byte for byte
pub fn shell_quoted(value: &str, shell: Shell) -> String {
    let mut out = String::from("'");
    for c in value.chars() {
        match (shell, c) {
            (Shell::Posix, '\'') => out.push_str("'\\''"),
            (Shell::PowerShell, '\'' | '\u{2018}' | '\u{2019}' | '\u{201A}' | '\u{201B}') => {
                out.push(c);
                out.push(c);
            }
            _ => out.push(c),
        }
    }
    out.push('\'');
    out
}

// spec: gate-sdk/SPEC.md §install-hooks — the restore is printed, never written: the receipt's and
// `uninstall`'s command, the recorded local value where there is one
pub fn restore_line(chain: Option<&Chain>) -> String {
    restore_line_in(chain, Shell::host())
}

fn restore_line_in(chain: Option<&Chain>, shell: Shell) -> String {
    match chain.map(|c| c.restore.as_str()).filter(|r| !r.is_empty()) {
        Some(value) => format!("git config core.hooksPath {}", shell_quoted(value, shell)),
        None => "git config --unset core.hooksPath".to_string(),
    }
}

// spec: gate-sdk/SPEC.md §git-hook — a record that cannot be read refuses, since reading past it
// would drop the prior hooks silently; one naming the hooks directory itself is no record
pub fn read_chain(hooks_dir: &Path) -> Result<Option<Chain>, String> {
    let path = hooks_dir.join(CHAIN);
    if path.symlink_metadata().is_err() {
        return Ok(None);
    }
    let cannot = |cause: String| format!("cannot read the chain record {} ({})", path.display(), cause);
    let text = std::fs::read_to_string(&path).map_err(|e| cannot(e.to_string()))?;
    let field = |key: &str| text.lines().find_map(|l| l.trim_end_matches('\r').strip_prefix(key).map(str::to_string));
    let dir = field(CHAIN_DIR_KEY).filter(|d| !d.is_empty()).ok_or_else(|| cannot(format!("no {} line", CHAIN_DIR_KEY)))?;
    let forced = text.lines().any(|l| l.trim_end_matches('\r') == CHAIN_FORCED);
    let chain = Chain { dir: PathBuf::from(dir), restore: field(CHAIN_RESTORE_KEY).unwrap_or_default(), forced };
    Ok((!same_dir(&chain.dir, hooks_dir)).then_some(chain))
}

// spec: gate-sdk/SPEC.md §git-hook — the start name's directory, where the chain record sits
fn start_dir(started_as: &str) -> Option<&Path> {
    Path::new(started_as).parent().filter(|p| !p.as_os_str().is_empty())
}

// spec: gate-sdk/SPEC.md §git-hook — a forwarding hook is the binary under a git hook's name it
// does not serve, with the chain record beside it; any other such start name parses arms
pub fn forward(started_as: &str) -> Option<&'static str> {
    let name = Path::new(started_as).file_name()?.to_str()?;
    let hook = GIT_HOOKS.iter().copied().find(|h| *h == stem(name) && !SERVED.contains(h))?;
    start_dir(started_as)?.join(CHAIN).symlink_metadata().ok().map(|_| hook)
}

// spec: gate-sdk/SPEC.md §git-hook — the recorded directory's live hook of this name, bare ahead of
// suffixed as git looks it up
fn live_named(dir: &Path, hook: &str) -> Result<Option<PathBuf>, String> {
    let names = super::install_hooks::live_hooks(dir)?;
    Ok(names
        .iter()
        .find(|n| stem(n) == hook)
        .map(|n| dir.join(n)))
}

fn chain_refusal(hook: &str, cause: &str) -> String {
    format!("{}: {} — the hook could not run; treating as failure (not clean)", hook, cause)
}

// spec: gate-sdk/SPEC.md §git-hook — the chained start: `Ok(None)` is no record or no live hook of
// this name, `Ok(Some(_))` the prior hook's path and status, `Err` the refusal line
fn run_chained(hook: &str, started_as: &str, args: &[String]) -> Result<Option<(PathBuf, i32)>, Fault> {
    let Some(dir) = start_dir(started_as) else {
        return Ok(None);
    };
    let chain = read_chain(dir).map_err(|e| Fault::input(chain_refusal(hook, &e)))?;
    let Some(chain) = chain else {
        return Ok(None);
    };
    let Some(path) = live_named(&chain.dir, hook).map_err(|e| Fault::input(chain_refusal(hook, &e)))? else {
        return Ok(None);
    };
    let marker = [(CHAINED_VAR.to_string(), marker(hook, dir))];
    let code = start_prior(hook, &chain.dir, &path, args, &marker).map_err(|e| Fault::tool(format!("{}: {}", hook, e)))?;
    Ok(Some((path, code)))
}

// spec: gate-sdk/SPEC.md §git-hook — the marker a chained hook starts with: this hook's own name and
// its hooks directory
const CHAINED_VAR: &str = "CHECKWRIGHT_CHAINED_HOOK";

fn marker(hook: &str, hooks_dir: &Path) -> String {
    format!("{} {}", hook, walk::physical_against(".", &hooks_dir.display().to_string()))
}

fn marks(value: &str, hook: &str, hooks_dir: &Path) -> bool {
    value.split_once(' ').is_some_and(|(h, d)| h == hook && same_dir(Path::new(d), hooks_dir))
}

// spec: gate-sdk/SPEC.md §git-hook — a start made while the hook this one chained runs: it starts
// nothing and says so, with the case that is no loop and the way out of one, which a directory the
// opt-in would chain again has none of
fn started_again(hook: &str, started_as: &str) -> Option<String> {
    let dir = start_dir(started_as)?;
    if !std::env::var(CHAINED_VAR).is_ok_and(|v| marks(&v, hook, dir)) {
        return None;
    }
    let chain = read_chain(dir).ok().flatten();
    let chained_again = chain
        .as_ref()
        .is_some_and(|c| super::install_hooks::live_hooks(&c.dir).is_ok_and(|live| uncovered(&live).len() == SERVED.len()));
    let path = chain.map(|c| live_named(&c.dir, hook).ok().flatten().unwrap_or(c.dir));
    let lead = format!(
        "{}: started again while the hook it chained, {}, was running — no gate ran from this start",
        hook,
        path.unwrap_or_else(|| dir.to_path_buf()).display()
    );
    if chained_again {
        return Some(lead);
    }
    Some(format!(
        "{}; if that hook ran a git command of its own, such as a commit, there is nothing to undo; if it starts this hook itself, run --install-hooks to unchain it, and where it stays chained restore core.hooksPath and delete {} first",
        lead,
        walk::child(dir, CHAIN).display()
    ))
}

// spec: gate-sdk/SPEC.md §git-hook — on unix the prior hook starts as git starts it
#[cfg(not(windows))]
fn start_prior(_hook: &str, _dir: &Path, path: &Path, args: &[String], env: &[(String, String)]) -> Result<i32, String> {
    let argv: Vec<&str> = args.iter().map(String::as_str).collect();
    let prior = programs::Program::consumer(programs::CHAINED_HOOK, path.display().to_string());
    proc::run_prior_hook(&prior, &argv, env)
}

// spec: gate-sdk/SPEC.md §git-hook — on native Windows git's own lookup and shebang handling start
// it, with the standard input git gave the hook handed through a scratch file
#[cfg(windows)]
fn start_prior(hook: &str, dir: &Path, _path: &Path, args: &[String], env: &[(String, String)]) -> Result<i32, String> {
    use std::io::Read;
    let mut input = Vec::new();
    std::io::stdin().read_to_end(&mut input).map_err(|e| format!("cannot read the hook's standard input: {}", e))?;
    let file = scratch_input(&input)?;
    let hooks_path = format!("core.hooksPath={}", dir.display());
    let to_stdin = format!("--to-stdin={}", file.display());
    let mut argv: Vec<&str> = vec!["-c", hooks_path.as_str(), "hook", "run", "--ignore-missing", to_stdin.as_str(), hook, "--"];
    argv.extend(args.iter().map(String::as_str));
    let ran = proc::run_to_env(&programs::GIT, &argv, env, &proc::Sink::Inherit);
    let _ = std::fs::remove_file(&file);
    ran
}

// spec: gate-sdk/SPEC.md §git-hook — the scratch file under the system temp dir, created new
#[cfg(windows)]
fn scratch_input(bytes: &[u8]) -> Result<PathBuf, String> {
    use std::hash::{BuildHasher, Hasher};
    use std::io::Write;
    let drawn = std::collections::hash_map::RandomState::new().build_hasher().finish();
    let file = proc::temp_base()?.join(format!("checkwright-chain-{}.{:016x}", std::process::id(), drawn));
    let mut f = std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&file)
        .map_err(|e| format!("cannot create {}: {}", file.display(), e))?;
    let written = f.write_all(bytes);
    drop(f);
    if let Err(e) = written {
        let _ = std::fs::remove_file(&file);
        return Err(format!("cannot write {}: {}", file.display(), e));
    }
    Ok(file)
}

// spec: gate-sdk/SPEC.md §git-hook — the forwarding hook runs the prior hook and returns its
// status, reading no knob and starting no gate binary; with no live hook of its name it exits 0
pub fn forward_run(hook: &str, started_as: &str, args: &[String]) -> i32 {
    if let Some(line) = started_again(hook, started_as) {
        eprintln!("{}", line);
        return 0;
    }
    match run_chained(hook, started_as, args) {
        Ok(Some((_, code))) => code,
        Ok(None) => 0,
        Err(e) => {
            eprintln!("{}", e);
            e.status()
        }
    }
}

// spec: gate-sdk/SPEC.md §git-hook — whether `HEAD` tracks a path; a git that cannot answer reads as it does
fn tracked(root: &Path, path: &str) -> bool {
    let root = root.display().to_string();
    let rev = format!("HEAD:{}", path);
    proc::run(&programs::GIT, &["-C", &root, "cat-file", "-e", &rev]).map_or(true, |c| c.code() == Some(0))
}

// spec: gate-sdk/SPEC.md §git-hook — a worktree holds no install when its registry is absent from
// the work tree and `HEAD` does not track it, an unborn `HEAD` included; a rooted registry path
// takes no verdict
fn holds_no_install(root: &Path, list: &str) -> bool {
    walk::path_root(list).is_none() && !root.join(list).exists() && !tracked(root, list)
}

// spec: gate-sdk/SPEC.md §git-hook — a registry with no sign of an install beside it, in the work tree
// or at `HEAD`, and no knob layer naming a binary: a branch whose own registry predates the install
fn stands_alone(root: &Path, gates_dir: &str) -> bool {
    let knob_file = format!("{}/{}-config.knobs", gates_dir, gate_sdk::KIT.stem());
    let signs = [crate::installer::lock::FILE, &knob_file, "gate-sdk"];
    matches!(knob_read(BIN_KNOB), Ok(None)) && !signs.iter().any(|s| root.join(s).exists() || tracked(root, s))
}

// spec: gate-sdk/SPEC.md §git-hook — a worktree whose uninstall kept the hooks for another install: the
// binary is gone, and the manifest is the residue over kept files or its removal is staged
fn uninstalled(root: &Path, bin: &str) -> bool {
    use crate::installer::lock;
    if root.join(bin).exists() {
        return false;
    }
    let file = lock::path(root);
    if file.exists() {
        return lock::Manifest::read(&file).is_some_and(|m| m.schema_ok() && m.field("version").is_empty());
    }
    let root = root.display().to_string();
    let staged = ["-C", &root, "diff", "--cached", "--quiet", "--no-renames", "--diff-filter=D", "--", lock::FILE];
    proc::run(&programs::GIT, &staged).is_ok_and(|c| c.code() == Some(1))
}

pub fn launch(hook: &str, started_as: &str, args: &[String]) -> i32 {
    if let Some(line) = started_again(hook, started_as) {
        eprintln!("{}", line);
        return 0;
    }
    // spec: gate-sdk/SPEC.md §git-hook — the launcher reads the marker at each start, so a designation
    // that no longer names a directory refuses the commit rather than running another battery
    if let Err(e) = walk::designation() {
        eprintln!("{}: {} — the hook could not run; treating as failure (not clean)", hook, e);
        return exit::REFUSED;
    }
    let bin = match bin_knob() {
        Ok(b) => b,
        Err(e) => {
            eprintln!("{}: {} — the hook could not run; treating as failure (not clean)", hook, e);
            return exit::REFUSED;
        }
    };
    if served(&bin).is_some() {
        eprintln!(
            "{}: {} names {}, itself a hook's name, so the launcher would start itself — the hook could not run; treating as failure (not clean)\n  help: point {} at the gate binary",
            hook, BIN_KNOB, bin, BIN_KNOB
        );
        return exit::REFUSED;
    }
    match run_chained(hook, started_as, args) {
        Ok(None) | Ok(Some((_, 0))) => {}
        Ok(Some((path, code))) => {
            eprintln!("{}: the chained hook {} exited {} — the gates did not run", hook, path.display(), code);
            return code;
        }
        Err(e) => {
            eprintln!("{}", e);
            return e.status();
        }
    }
    let gates_dir = knobs::gates_dir();
    let list = crate::registry::list_path(&gates_dir);
    let here = Path::new(".");
    // spec: gate-sdk/SPEC.md §git-hook — a rooted gates directory, a project elsewhere among them, takes
    // no verdict, for what this worktree holds says nothing of it
    let lacks = if walk::path_root(&gates_dir).is_some() {
        None
    } else if holds_no_install(here, &list) {
        Some(format!("no registry at {}", list))
    } else {
        let alone = || !here.join(&bin).exists() && stands_alone(here, &gates_dir);
        (uninstalled(here, &bin) || alone()).then(|| "no install".to_string())
    };
    if let Some(lacks) = lacks {
        return match no_install_verdict(knob_layered(NO_INSTALL_KNOB), || key_read(here)) {
            Ok((false, _)) => {
                eprintln!("{}: {} in this worktree — no gate ran (the hooks serve every worktree of this clone)", hook, lacks);
                0
            }
            Ok((true, carrier)) => {
                eprintln!(
                    "{}: {} in this worktree, and {} is refuse — the commit is refused\n  help: install in this worktree, or bypass once with: git commit --no-verify",
                    hook, lacks, carrier
                );
                exit::REFUSED
            }
            Err((code, e)) => {
                eprintln!("{}: {}", hook, e);
                code
            }
        };
    }
    let mut argv: Vec<&str> = vec!["--git-hook", hook];
    argv.extend(args.iter().map(String::as_str));
    match proc::run_to(&programs::CHECKWRIGHT_GATES.at(bin.clone()), &argv, &proc::Sink::Inherit) {
        Ok(code) => code,
        Err(e) => {
            eprintln!("{}", refusal(hook, &bin, &e, &absent_remedy(), skipped_overlay()));
            exit::TOOL
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // spec: gate-sdk/SPEC.md §install-hooks — a directory not placed yet, reached through a link,
    // is the one its physical spelling names, as on a host whose temp dir sits behind one
    #[cfg(unix)]
    #[test]
    fn an_absent_directory_through_a_link_is_its_physical_spelling() {
        let d = crate::scratch::temp(format!("checkwright-same-dir.{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(d.join("real/.git")).expect("scratch");
        std::os::unix::fs::symlink(d.join("real"), d.join("alias")).expect("symlink");
        let logical = d.join("alias/.git/gate-hooks");
        let physical = PathBuf::from(walk::canonicalize(d.join("real")).expect("resolves")).join(".git/gate-hooks");
        let same = same_dir(&logical, &physical);
        let other = same_dir(&logical, &d.join("real/.git/hooks"));
        let _ = std::fs::remove_dir_all(&d);
        assert!(same, "{} and {} name one directory", logical.display(), physical.display());
        assert!(!other, "a sibling read as the same directory");
    }

    // spec: gate-sdk/SPEC.md §git-hook — the served set is closed, read off the start name's stem
    // with the host's executable suffix removed
    #[test]
    fn only_a_served_hook_name_under_the_host_suffix_is_a_launcher() {
        assert_eq!(served_under("/r/.git/gate-hooks/pre-commit", ""), Some("pre-commit"));
        assert_eq!(served_under("commit-msg", ""), Some("commit-msg"));
        assert_eq!(served_under("C:/r/.git/gate-hooks/pre-commit.exe", ".exe"), Some("pre-commit"));
        assert_eq!(served_under("commit-msg.EXE", ".exe"), Some("commit-msg"));
        assert_eq!(served_under("pre-commit", ".exe"), Some("pre-commit"));
        for other in ["pre-commit.exe", "pre-push", "checkwright-gates", "scripts/pre-commit.sh", ""] {
            assert_eq!(served_under(other, ""), None, "{}", other);
        }
        assert_eq!(served_under("pre-push.exe", ".exe"), None);
        assert_eq!(served_under(".exe", ".exe"), None);
    }

    // spec: gate-sdk/SPEC.md §install-hooks — a git hook's name, bare or under the host suffix, and
    // never a sample
    #[test]
    fn a_git_hook_name_is_read_bare_or_under_the_host_suffix() {
        assert!(git_hook_under("pre-push", ""));
        assert!(git_hook_under("pre-push", ".exe"));
        assert!(git_hook_under("pre-push.EXE", ".exe"));
        for other in ["pre-commit.sample", "pre-push.exe", "husky.sh", "gate-hooks", ""] {
            assert!(!git_hook_under(other, ""), "{}", other);
        }
        assert!(!git_hook_under("pre-commit.sample", ".exe"));
    }

    // spec: gate-sdk/SPEC.md §git-hook — a binary that cannot be started is refused naming the
    // resolved path and both remedies
    #[test]
    fn the_refusal_names_the_path_and_both_remedies() {
        let r = refusal("pre-commit", "scripts/absent", "no such file", "build it: here", None);
        assert!(r.starts_with("pre-commit: cannot start the gate binary at scripts/absent"), "{}", r);
        assert!(r.contains("help: build it: here, or bypass once"), "{}", r);
        assert!(r.contains("git commit --no-verify"), "{}", r);
        assert!(
            r.contains("run checkwright uninstall where the installer placed them, else restore core.hooksPath before deleting the hooks directory"),
            "{}",
            r
        );
    }

    // spec: gate-sdk/SPEC.md §git-hook — under GATE_SDK_KNOB_OVERLAYS=off the refusal names the unread
    // overlay setting the binary's knob, and without one it is unchanged
    #[test]
    fn the_refusal_names_an_overlay_the_switch_skipped() {
        let d = scratch("skipped");
        let overlay = walk::child(&d, "gate-sdk-config.local.knobs").display().to_string();
        let absent = overlay_sets_bin(&overlay);
        std::fs::write(&overlay, "GATE_SDK_NATIVE_BIN =\n").expect("write");
        let empty = overlay_sets_bin(&overlay);
        std::fs::write(&overlay, "GATE_SDK_NATIVE_BIN = bin/local\n").expect("write");
        let set = overlay_sets_bin(&overlay);
        let _ = std::fs::remove_dir_all(&d);
        assert!(!absent && !empty && set);
        let r = refusal("pre-commit", "scripts/absent", "no such file", "build it: here", Some(overlay.clone()));
        assert!(
            r.ends_with(&format!("\n  help: GATE_SDK_KNOB_OVERLAYS=off skips {}, which sets GATE_SDK_NATIVE_BIN", overlay)),
            "{}",
            r
        );
        assert!(!refusal("pre-commit", "scripts/absent", "no such file", "build it: here", None).contains(knobs::OVERLAYS_VAR));
    }

    fn scratch(tag: &str) -> crate::scratch::Scratch {
        let d = crate::scratch::temp(format!("checkwright-hook-launcher-{}.{}", tag, std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).expect("scratch");
        d
    }

    fn git_in(d: &Path, args: &[&str]) -> bool {
        let base = d.display().to_string();
        let mut v = vec!["-C", base.as_str(), "-c", "user.email=t@example.invalid", "-c", "user.name=t"];
        v.extend_from_slice(args);
        proc::run(&programs::GIT, &v).expect("git").stdout().is_some()
    }

    // spec: gate-sdk/SPEC.md §git-hook — an unborn `HEAD` tracks no registry, so an absent one is no
    // install, and a registry present in the work tree is one whatever `HEAD` holds
    #[test]
    fn an_unborn_head_with_no_registry_holds_no_install() {
        let d = scratch("unborn");
        assert!(git_in(&d, &["init", "-q"]));
        assert!(holds_no_install(&d, "scripts/gates.list"));
        std::fs::create_dir_all(d.join("scripts")).expect("mk");
        std::fs::write(d.join("scripts/gates.list"), "check-x\n").expect("w");
        assert!(!holds_no_install(&d, "scripts/gates.list"));
        let _ = std::fs::remove_dir_all(&d);
    }

    // spec: gate-sdk/SPEC.md §git-hook — a registry `HEAD` tracks and the work tree lacks is a
    // deletion, not an absence, so the binary still starts; a rooted path takes no verdict
    #[test]
    fn a_tracked_and_deleted_registry_is_no_absence() {
        let d = scratch("deleted");
        assert!(git_in(&d, &["init", "-q"]));
        std::fs::create_dir_all(d.join("scripts")).expect("mk");
        std::fs::write(d.join("scripts/gates.list"), "check-x\n").expect("w");
        assert!(git_in(&d, &["add", "scripts/gates.list"]));
        assert!(git_in(&d, &["commit", "-q", "-m", "add the registry"]));
        std::fs::remove_file(d.join("scripts/gates.list")).expect("rm");
        assert!(!holds_no_install(&d, "scripts/gates.list"));
        assert!(holds_no_install(&d, "other/gates.list"));
        assert!(!holds_no_install(&d, "/absent/gates.list"));
        let _ = std::fs::remove_dir_all(&d);
    }

    // spec: gate-sdk/SPEC.md §git-hook — the binary's knob as `bin_knob` reads it, its computed default
    // where unset
    fn bin_from(env: Option<String>, dir: &str, named: Option<&str>, local: Option<&str>) -> Result<String, String> {
        knob_from(BIN_KNOB, env, dir, named, local, true).map(|v| v.filter(|v| !v.is_empty()).unwrap_or_else(gate_sdk::host_native_bin))
    }

    // spec: gate-sdk/SPEC.md §git-hook — the no-install knob reads past a line naming the binary's,
    // under the same precedence, and its value is `pass`, `refuse` or a refusal naming it
    #[test]
    fn the_no_install_knob_reads_past_the_binary_line_and_takes_two_values() {
        let d = scratch("no-install");
        let dir = d.display().to_string();
        let read = |env: Option<&str>| knob_from(NO_INSTALL_KNOB, env.map(str::to_string), &dir, None, None, true);
        let unset = read(None);
        std::fs::write(
            d.join("gate-sdk-config.knobs"),
            format!("{} = bin/tracked\n{} = refuse\n", BIN_KNOB, NO_INSTALL_KNOB),
        )
        .expect("write");
        let tracked = read(None);
        let from_bin = bin_from(None, &dir, None, None);
        std::fs::write(d.join("gate-sdk-config.local.knobs"), format!("{} = pass\n", NO_INSTALL_KNOB)).expect("write");
        let local = read(None);
        let env = read(Some("refsue"));
        let _ = std::fs::remove_dir_all(&d);
        assert_eq!(unset, Ok(None));
        assert_eq!(tracked, Ok(Some("refuse".to_string())));
        assert_eq!(from_bin, Ok("bin/tracked".to_string()));
        assert_eq!(local, Ok(Some("pass".to_string())));
        assert_eq!(env, Ok(Some("refsue".to_string())));
        assert_eq!(no_install_refuses(""), Ok(false));
        assert_eq!(no_install_refuses("pass"), Ok(false));
        assert_eq!(no_install_refuses("refuse"), Ok(true));
        let e = no_install_refuses("refsue").expect_err("an unknown value");
        assert!(e.contains(NO_INSTALL_KNOB) && e.contains("pass|refuse") && e.contains("refsue"), "{}", e);
    }

    // spec: gate-sdk/SPEC.md §git-hook — an empty layer answers and an unset one falls through to the
    // clone's key, whose value parses as the knob's with the key and its origin command named
    #[test]
    fn an_unset_knob_falls_through_to_the_clone_key_and_an_empty_one_does_not() {
        let d = scratch("no-install-key");
        let dir = d.display().to_string();
        std::fs::write(d.join("gate-sdk-config.knobs"), format!("{} =\n", NO_INSTALL_KNOB)).expect("write");
        let empty_layer = knob_from(NO_INSTALL_KNOB, None, &dir, None, None, true);
        let _ = std::fs::remove_dir_all(&d);
        assert_eq!(empty_layer, Ok(Some(String::new())));
        let key = |v: &'static str| move || Ok(Some(v.to_string()));
        assert_eq!(no_install_verdict(empty_layer, key("refuse")), Ok((false, NO_INSTALL_KNOB)));
        assert_eq!(no_install_verdict(Ok(Some("pass".into())), key("refuse")), Ok((false, NO_INSTALL_KNOB)));
        assert_eq!(no_install_verdict(Ok(None), key("refuse")), Ok((true, NO_INSTALL_KEY)));
        assert_eq!(no_install_verdict(Ok(None), key("")), Ok((false, NO_INSTALL_KEY)));
        assert_eq!(no_install_verdict(Ok(None), || Ok(None)), Ok((false, NO_INSTALL_KEY)));
        let (code, e) = no_install_verdict(Ok(None), key("refsue")).expect_err("an unknown key value");
        assert_eq!(code, exit::REFUSED);
        assert!(e.contains(NO_INSTALL_KEY) && e.contains("refsue") && !e.contains(NO_INSTALL_KNOB), "{}", e);
        assert!(e.contains(&format!("git config --show-origin --get {}", NO_INSTALL_KEY)), "{}", e);
        let (code, _) = no_install_verdict(Ok(None), || Err("unreadable".into())).expect_err("an unreadable config");
        assert_eq!(code, exit::TOOL);
        let (code, _) = no_install_verdict(Err("bad knob file".into()), key("pass")).expect_err("a bad layer");
        assert_eq!(code, exit::REFUSED);
    }

    // spec: gate-sdk/SPEC.md §git-hook — the key's value is git's stdout less one line feed, and a
    // CR or a further newline in it is refused with each control character escaped
    #[test]
    fn the_key_value_is_git_output_less_one_line_feed() {
        let verdict = |out: &[u8]| refuses_as(&key_value(out), NO_INSTALL_KEY);
        assert_eq!(key_value(b"pass\n"), "pass");
        assert_eq!(verdict(b"pass\n"), Ok(false));
        assert_eq!(key_value(b"pass\n\n"), "pass\n");
        assert_eq!(key_value(b"\r\n"), "\r");
        assert_eq!(key_value(b"pass\r\n"), "pass\r");
        assert_eq!(key_value(b"\n"), "");
        assert_eq!(verdict(b"\n"), Ok(false));
        for (out, shown) in [(&b"pass\n\n"[..], "pass\\n"), (b"\r\n", "\\r"), (b"pass\r\n", "pass\\r")] {
            let e = verdict(out).expect_err("a value holding a control character");
            assert!(e.contains(NO_INSTALL_KEY) && e.contains(&format!("(got '{}')", shown)), "{}", e);
            assert!(!e.contains('\r') && !e.contains('\n'), "{:?}", e);
        }
    }

    // spec: gate-sdk/SPEC.md §git-hook — the launcher reads its knobs by name: a line naming any
    // other knob, a name no table holds and a line no grammar admits among them, is skipped unread
    #[test]
    fn the_read_returns_the_named_binary_past_lines_no_table_holds() {
        let d = scratch("read");
        let dir = d.display().to_string();
        let tracked = d.join("gate-sdk-config.knobs");
        let unheld = format!("{}MINTED_AFTER_THIS_BUILD", gate_sdk::KIT.prefix());
        std::fs::write(
            &tracked,
            format!("{} = x\nnot a knob line at all\n{}_OTHER[] = y\n  {} = bin/tracked\n", unheld, BIN_KNOB, BIN_KNOB),
        )
        .expect("write");
        let from_tracked = bin_from(None, &dir, None, None);
        let from_env = bin_from(Some("bin/env".to_string()), &dir, None, None);
        let empty_env = bin_from(Some(String::new()), &dir, None, None);
        std::fs::write(d.join("gate-sdk-config.local.knobs"), format!("{}[k] = 1\n{} = bin/local\n", unheld, BIN_KNOB)).expect("write");
        let from_local = bin_from(None, &dir, None, None);
        let named = d.join("elsewhere.knobs");
        std::fs::write(&named, "GATE_SDK_NATIVE_BIN = bin/named\n").expect("write");
        let overlay = d.join("elsewhere.local.knobs");
        std::fs::write(&overlay, "").expect("write");
        let past_named_overlay = bin_from(None, &dir, None, Some(&overlay.display().to_string()));
        std::fs::write(&overlay, "GATE_SDK_NATIVE_BIN = bin/named-local\n").expect("write");
        let from_named_overlay = bin_from(None, &dir, Some(&named.display().to_string()), Some(&overlay.display().to_string()));
        let local_past_named = bin_from(None, &dir, Some(&named.display().to_string()), None);
        std::fs::write(d.join("gate-sdk-config.local.knobs"), "GATE_SDK_NATIVE_BIN =\n").expect("write");
        let empty_local = bin_from(None, &dir, None, None);
        std::fs::remove_file(d.join("gate-sdk-config.local.knobs")).expect("remove");
        let from_named = bin_from(None, &dir, Some(&named.display().to_string()), None);
        std::fs::remove_file(&tracked).expect("remove");
        let from_default = bin_from(None, &dir, None, None);
        let _ = std::fs::remove_dir_all(&d);
        assert_eq!(past_named_overlay, Ok("bin/tracked".to_string()));
        assert_eq!(from_named_overlay, Ok("bin/named-local".to_string()));
        assert_eq!(local_past_named, Ok("bin/local".to_string()));
        assert_eq!(from_tracked, Ok("bin/tracked".to_string()));
        assert_eq!(from_env, Ok("bin/env".to_string()));
        assert_eq!(empty_env, Ok(gate_sdk::host_native_bin()));
        assert_eq!(from_local, Ok("bin/local".to_string()));
        assert_eq!(empty_local, Ok(gate_sdk::host_native_bin()));
        assert_eq!(from_named, Ok("bin/named".to_string()));
        assert_eq!(from_default, Ok(gate_sdk::host_native_bin()));
    }

    // spec: gate-sdk/SPEC.md §git-hook — under GATE_SDK_KNOB_OVERLAYS=off the read skips the default
    // and the named overlay, a named one that is absent included, and takes the tracked file's value
    #[test]
    fn the_read_skips_the_overlay_under_off() {
        let d = scratch("off");
        let dir = d.display().to_string();
        std::fs::write(d.join("gate-sdk-config.knobs"), "GATE_SDK_NATIVE_BIN = bin/tracked\n").expect("write");
        std::fs::write(d.join("gate-sdk-config.local.knobs"), "GATE_SDK_NATIVE_BIN = bin/local\n").expect("write");
        let read = |local: Option<&str>, overlays: bool| knob_from(BIN_KNOB, None, &dir, None, local, overlays);
        let on = read(None, true);
        let off = read(None, false);
        let absent = walk::child(&d, "absent.local.knobs").display().to_string();
        let named_absent = read(Some(&absent), false);
        let _ = std::fs::remove_dir_all(&d);
        assert_eq!(on, Ok(Some("bin/local".to_string())));
        assert_eq!(off, Ok(Some("bin/tracked".to_string())));
        assert_eq!(named_absent, Ok(Some("bin/tracked".to_string())));
    }

    // spec: gate-sdk/SPEC.md §git-hook — a line setting the knob that is no scalar, the knob given
    // twice, and a named knob file or overlay that is absent each leave no binary to start, so each refuses
    // naming its file
    #[test]
    fn a_line_setting_the_knob_that_is_no_scalar_refuses_with_its_file_and_line() {
        let d = scratch("refuse");
        let dir = d.display().to_string();
        let tracked = d.join("gate-sdk-config.knobs");
        let mut got: Vec<(String, String)> = Vec::new();
        for bad in [
            "GATE_SDK_NATIVE_BIN[] = a",
            "GATE_SDK_NATIVE_BIN[k] = a",
            "GATE_SDK_NATIVE_BIN",
            "GATE_SDK_NATIVE_BIN = a\tb",
            "GATE_SDK_NATIVE_BIN = a\n# c\nGATE_SDK_NATIVE_BIN = b",
        ] {
            std::fs::write(&tracked, format!("# lead\n{}\n", bad)).expect("write");
            got.push((bad.to_string(), bin_from(None, &dir, None, None).expect_err(bad)));
        }
        let absent = walk::child(&d, "absent.knobs").display().to_string();
        let missing = bin_from(None, &dir, Some(&absent), None).expect_err("a named file that is absent");
        let no_overlay = bin_from(None, &dir, None, Some(&absent)).expect_err("a named overlay that is absent");
        assert!(no_overlay.contains(&absent) && no_overlay.contains("GATE_SDK_LOCAL_KNOB_FILE"), "{}", no_overlay);
        let _ = std::fs::remove_dir_all(&d);
        let at = format!("{}/gate-sdk-config.knobs:", dir);
        for (bad, e) in &got {
            let lno = if bad.contains('#') { 4 } else { 2 };
            assert!(e.starts_with(&format!("{}{}: ", at, lno)), "{:?} gave {}", bad, e);
        }
        assert!(missing.contains(&absent) && missing.contains("GATE_SDK_KNOB_FILE"), "{}", missing);
    }

    // spec: gate-sdk/SPEC.md §git-hook — a well-formed record reads, one with no `dir=` line or that
    // cannot be read refuses naming its path, and one naming its own directory is no record
    #[test]
    fn the_chain_record_reads_refuses_or_is_none() {
        let d = scratch("chain");
        let (hooks, theirs) = (d.join("gate-hooks"), d.join("husky"));
        std::fs::create_dir_all(&hooks).expect("hooks");
        std::fs::create_dir_all(&theirs).expect("theirs");
        let absent = read_chain(&hooks);
        let record = hooks.join(CHAIN);
        std::fs::write(&record, format!("dir={}\r\nrestore=.husky\r\n", theirs.display())).expect("write");
        let formed = read_chain(&hooks);
        std::fs::write(&record, format!("dir={}\nrestore=.husky\n{}\n", theirs.display(), CHAIN_FORCED)).expect("write");
        let forced = read_chain(&hooks).map(|r| r.map(|c| (c.restore, c.forced)));
        std::fs::write(&record, format!("dir={}\nrestore={}\n", theirs.display(), CHAIN_FORCED)).expect("write");
        let in_a_value = read_chain(&hooks).map(|r| r.map(|c| c.forced));
        std::fs::write(&record, "restore=.husky\n").expect("write");
        let no_dir = read_chain(&hooks);
        std::fs::write(&record, format!("dir={}\n", hooks.display())).expect("write");
        let own = read_chain(&hooks);
        std::fs::remove_file(&record).expect("remove");
        std::fs::create_dir(&record).expect("a record that cannot be read");
        let unreadable = read_chain(&hooks);
        let _ = std::fs::remove_dir_all(&d);
        assert_eq!(absent, Ok(None));
        assert_eq!(formed, Ok(Some(Chain { dir: theirs, restore: ".husky".to_string(), forced: false })));
        let at = format!("cannot read the chain record {}", record.display());
        for refused in [&no_dir, &unreadable] {
            // path-dialect-exempt: read_chain composes the record it names with `Path::join`, as this test does
            assert!(refused.as_ref().is_err_and(|e| e.starts_with(&at)), "{:?}", refused);
        }
        assert!(no_dir.as_ref().is_err_and(|e| e.contains("no dir= line")), "{:?}", no_dir);
        assert_eq!(own, Ok(None));
        assert_eq!(forced, Ok(Some((".husky".to_string(), true))));
        assert_eq!(in_a_value, Ok(Some(false)));
    }

    // spec: gate-sdk/SPEC.md §install-hooks — a Windows path is matched in its own spelling, with
    // forward slashes, with each backslash doubled and as Git for Windows' shell prints it, without
    // regard to case; elsewhere the one spelling is matched as it is
    #[test]
    fn a_windows_path_is_matched_in_each_spelling_and_elsewhere_in_one() {
        for path in ["C:\\src\\r\\.git\\gate-hooks", "C:/src/r/.git/gate-hooks"] {
            let spelled = spellings(path, true);
            for written in [
                "C:\\src\\r\\.git\\gate-hooks",
                "C:/src/r/.git/gate-hooks",
                "\"C:\\\\src\\\\r\\\\.git\\\\gate-hooks\"",
                "/c/src/r/.git/gate-hooks/pre-commit",
                "c:\\SRC\\r\\.git\\gate-hooks",
            ] {
                assert!(holds_spelling(written, &spelled, true), "{} in {}", path, written);
            }
            assert!(!holds_spelling("C:\\src\\other\\.git\\gate-hooks", &spelled, true));
        }
        let unc = spellings("\\\\host\\share\\gate-hooks", true);
        assert!(holds_spelling("//host/share/gate-hooks", &unc, true) && unc.len() == 3, "{:?}", unc);
        assert_eq!(spellings("/r/.git/gate-hooks", false), vec!["/r/.git/gate-hooks".to_string()]);
        assert!(!holds_spelling("/R/.git/gate-hooks", &spellings("/r/.git/gate-hooks", false), false));
    }

    // spec: gate-sdk/SPEC.md §install-hooks — the path is matched between boundaries alone: a longer
    // path that ends in it or goes on past it names another directory
    #[test]
    fn a_path_is_matched_only_between_path_boundaries() {
        let spelled = spellings("/tmp/x/.git/gate-hooks", false);
        for written in [
            "/tmp/x/.git/gate-hooks",
            "hooks=/tmp/x/.git/gate-hooks\n",
            "hooks: /tmp/x/.git/gate-hooks\r\n",
            "PATH=/bin:/tmp/x/.git/gate-hooks:/usr/bin",
            "exec \"/tmp/x/.git/gate-hooks/pre-commit\" \"$@\"",
            "'/tmp/x/.git/gate-hooks'",
            "${HOOKS:-/tmp/x/.git/gate-hooks}",
            "{\"dir\":\"/tmp/x/.git/gate-hooks\"}",
            "\\\"/tmp/x/.git/gate-hooks\\\"",
            "file:///tmp/x/.git/gate-hooks/",
            "[/tmp/x/.git/gate-hooks]",
            "<dir>/tmp/x/.git/gate-hooks</dir>",
            "/srv/tmp/x/.git/gate-hooks /tmp/x/.git/gate-hooks",
        ] {
            assert!(holds_spelling(written, &spelled, false), "{}", written);
        }
        for written in [
            "/srv/tmp/x/.git/gate-hooks",
            "/srv//tmp/x/.git/gate-hooks",
            "/srv/caf\u{e9}/tmp/x/.git/gate-hooks",
            "${ROOT}/tmp/x/.git/gate-hooks",
            "$(pwd)/tmp/x/.git/gate-hooks",
            "./tmp/x/.git/gate-hooks",
            "/tmp/x/.git/gate-hooks-old",
            "/tmp/x/.git/gate-hooks.bak/pre-commit",
            "/tmp/x/.git/gate-hooks2",
        ] {
            assert!(!holds_spelling(written, &spelled, false), "{}", written);
        }
        let spelled = spellings("C:\\src\\r\\.git\\gate-hooks", true);
        for written in [
            "set \"HOOKS=C:\\src\\r\\.git\\gate-hooks\"",
            "\\\\?\\C:\\src\\r\\.git\\gate-hooks\\pre-commit.exe",
            "{\"dir\":\"C:\\\\src\\\\r\\\\.git\\\\gate-hooks\\\\pre-commit.exe\"}",
            "file:///c:/src/r/.git/gate-hooks",
            "exec /c/src/r/.git/gate-hooks/pre-commit",
        ] {
            assert!(holds_spelling(written, &spelled, true), "{}", written);
        }
        for written in [
            "/srv/c/src/r/.git/gate-hooks",
            "C:\\src\\r\\.git\\gate-hooks-old",
            "D:\\c\\src\\r\\.git\\gate-hooks",
            "C:/src/r/.git/gate-hooks.bak/pre-commit",
        ] {
            assert!(!holds_spelling(written, &spelled, true), "{}", written);
        }
    }

    // spec: gate-sdk/SPEC.md §install-hooks — a directory starts ours by a live hook of a served name
    // and a file naming ours, and covers each served hook it holds live
    #[test]
    fn a_directory_starts_ours_only_past_a_live_served_hook() {
        let d = crate::scratch::temp(format!("checkwright-starts-ours.{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        let (theirs, hooks) = (d.join("theirs"), d.join("r/.git/gate-hooks"));
        std::fs::create_dir_all(&theirs).expect("theirs");
        std::fs::write(theirs.join("data"), hooks.display().to_string()).expect("data");
        let live = |names: &[&str]| names.iter().map(|n| n.to_string()).collect::<Vec<_>>();
        let unserved = starts_ours(&theirs, &live(&["post-checkout", "pre-push"]), &hooks);
        let served = starts_ours(&theirs, &live(&["pre-push", "commit-msg"]), &hooks);
        let _ = std::fs::remove_dir_all(&d);
        assert_eq!(unserved, Ok(None));
        assert_eq!(served, Ok(Some("data".to_string())));
        assert_eq!(uncovered(&live(&["pre-push", "commit-msg"])), vec!["pre-commit"]);
        assert!(uncovered(&live(&["commit-msg", "pre-commit"])).is_empty());
    }

    // spec: gate-sdk/SPEC.md §install-hooks — the first regular file directly in the directory that
    // holds the path is named, past bytes that are not UTF-8 and to 1 MiB; a nested one is not read
    #[test]
    fn a_directory_names_the_hooks_directory_by_a_file_directly_in_it() {
        let d = scratch("names");
        let (theirs, hooks) = (d.join("theirs"), d.join("r/.git/gate-hooks"));
        std::fs::create_dir_all(theirs.join("nested")).expect("theirs");
        let absent = names_hooks(&d.join("absent"), &hooks);
        std::fs::write(theirs.join("pre-push"), "#!/bin/sh\nexec ./dispatch pre-push\n").expect("hook");
        std::fs::write(theirs.join("nested/data"), hooks.display().to_string()).expect("nested");
        let none = names_hooks(&theirs, &hooks);
        let far = format!("{}{}", " ".repeat(POINTER_READ as usize), hooks.display());
        std::fs::write(theirs.join("big"), far).expect("big");
        let past_the_bound = names_hooks(&theirs, &hooks);
        let mut bytes = b"\xff\xfe\n".to_vec();
        bytes.extend(walk::child(&hooks, "pre-commit").display().to_string().bytes());
        std::fs::write(theirs.join("downstream.dat"), bytes).expect("data");
        let named = names_hooks(&theirs, &hooks);
        let _ = std::fs::remove_dir_all(&d);
        assert_eq!((absent, none, past_the_bound), (Ok(None), Ok(None), Ok(None)));
        assert_eq!(named, Ok(Some("downstream.dat".to_string())));
    }

    // spec: gate-sdk/SPEC.md §install-hooks — a symlinked file is followed, a path written as it
    // resolves physically is matched, and a file that cannot be read is the error naming it
    #[cfg(unix)]
    #[test]
    fn the_reading_follows_links_and_names_a_file_it_cannot_read() {
        let d = scratch("names-unix");
        let physical = PathBuf::from(walk::physical_against(".", &d.display().to_string()));
        std::fs::create_dir_all(d.join("real/gate-hooks")).expect("hooks");
        std::os::unix::fs::symlink(d.join("real"), d.join("link")).expect("symlink");
        let hooks = d.join("link/gate-hooks");
        let theirs = d.join("theirs");
        std::fs::create_dir_all(&theirs).expect("theirs");
        std::fs::write(d.join("data"), walk::child(&physical, "real/gate-hooks").display().to_string()).expect("data");
        std::os::unix::fs::symlink(d.join("data"), theirs.join("linked")).expect("symlink");
        let named = names_hooks(&theirs, &hooks);
        std::fs::remove_file(theirs.join("linked")).expect("remove");
        std::os::unix::fs::symlink("/proc/self/mem", theirs.join("unreadable")).expect("symlink");
        let unread = names_hooks(&theirs, &hooks);
        let _ = std::fs::remove_dir_all(&d);
        assert_eq!(named, Ok(Some("linked".to_string())));
        if cfg!(target_os = "linux") {
            assert!(unread.is_err_and(|e| e.contains("theirs/unreadable, which may name ")));
        }
    }

    // spec: gate-sdk/SPEC.md §git-hook — the marker stops its own hook at its own directory alone
    #[test]
    fn the_marker_names_one_hook_at_one_directory() {
        let d = scratch("marks");
        let (hooks, other) = (d.join("a b/gate-hooks"), d.join("other"));
        std::fs::create_dir_all(&hooks).expect("hooks");
        std::fs::create_dir_all(&other).expect("other");
        let value = marker("pre-commit", &hooks);
        let read = [
            marks(&value, "pre-commit", &hooks),
            marks(&value, "commit-msg", &hooks),
            marks(&value, "pre-commit", &other),
            marks("pre-commit", "pre-commit", &hooks),
            marks("", "pre-commit", &hooks),
        ];
        let _ = std::fs::remove_dir_all(&d);
        assert_eq!(read, [true, false, false, false, false]);
    }

    // spec: gate-sdk/SPEC.md §git-hook — a git hook's name the gates do not serve is a forwarding
    // hook only with the record beside it; a served name and a name that is no hook never are
    #[test]
    fn a_forwarding_hook_is_a_non_served_hook_name_beside_the_record() {
        let d = scratch("forward");
        let at = |name: &str| walk::child(&d, &file_name(name)).display().to_string();
        let without = forward(&at("post-merge"));
        std::fs::write(d.join(CHAIN), "dir=/elsewhere\n").expect("record");
        let beside = forward(&at("post-merge"));
        let served_name = forward(&at("pre-commit"));
        let no_hook = forward(&at("checkwright-gates"));
        let bare = forward("post-merge");
        let _ = std::fs::remove_dir_all(&d);
        assert_eq!(without, None);
        assert_eq!(beside, Some("post-merge"));
        assert_eq!(served_name, None);
        assert_eq!(no_hook, None);
        assert_eq!(bare, None);
    }

    // spec: gate-sdk/SPEC.md §install-hooks — the restore line names the recorded value, else unsets
    #[test]
    fn the_restore_line_names_the_recorded_value_or_unsets() {
        let with = Chain { dir: PathBuf::from("/r"), restore: ".husky".to_string(), forced: false };
        let without = Chain { dir: PathBuf::from("/r"), restore: String::new(), forced: false };
        assert_eq!(restore_line(Some(&with)), "git config core.hooksPath '.husky'");
        assert_eq!(restore_line(Some(&without)), "git config --unset core.hooksPath");
        assert_eq!(restore_line(None), "git config --unset core.hooksPath");
        for shell in [Shell::Posix, Shell::PowerShell] {
            assert_eq!(restore_line_in(Some(&with), shell), "git config core.hooksPath '.husky'");
            assert_eq!(restore_line_in(None, shell), "git config --unset core.hooksPath");
        }
    }

    // spec: gate-sdk/SPEC.md §install-hooks — a space, a metacharacter and a quote stay inside one
    // word in either shell form
    #[test]
    fn the_restore_value_is_one_single_quoted_word_in_either_shell_form() {
        let value = "/opt/team hooks;$(rm -rf x)`y`\"it's\"\u{2019}";
        assert_eq!(shell_quoted(value, Shell::Posix), "'/opt/team hooks;$(rm -rf x)`y`\"it'\\''s\"\u{2019}'");
        assert_eq!(shell_quoted(value, Shell::PowerShell), "'/opt/team hooks;$(rm -rf x)`y`\"it''s\"\u{2019}\u{2019}'");
        assert_eq!(shell_quoted("", Shell::Posix), "''");
        assert_eq!(shell_quoted("C:\\hooks", Shell::PowerShell), "'C:\\hooks'");
        assert_eq!(Shell::host() == Shell::PowerShell, cfg!(windows));
    }

    // spec: gate-sdk/SPEC.md §install-hooks — the Windows leg's restore-line step pastes these
    // spellings, so a change here is a change to what that step measures
    #[test]
    fn the_windows_probe_values_spell_as_the_restore_step_pastes_them() {
        assert_eq!(shell_quoted("a\"b", Shell::PowerShell), "'a\"b'");
        assert_eq!(shell_quoted("C:\\probe dir\\", Shell::PowerShell), "'C:\\probe dir\\'");
        assert_eq!(shell_quoted("a b'c", Shell::PowerShell), "'a b''c'");
    }

    #[test]
    fn a_hooks_directory_missing_a_served_file_names_it() {
        let d = crate::scratch::temp(format!("checkwright-hook-launcher.{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).expect("scratch");
        std::fs::write(d.join(file_name("pre-commit")), "").expect("write");
        let gone = missing(&d);
        let _ = std::fs::remove_dir_all(&d);
        assert_eq!(gone, vec![file_name("commit-msg")]);
    }
}
