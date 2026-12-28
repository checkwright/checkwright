// spec: guard-kit/SPEC.md §The rule roster — rule `exec_in_place_write`: a `cp` or `install` whose
// target is an existing executable regular file, steered to a copy beside it renamed over it.
use super::{command_read, has_expansion, names_command, unread};
use crate::guard::engine::{Ctx, Decided, Outcome, Selector, Verdict};
use crate::guard::reader::View;
use crate::walk;
use std::path::Path;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Program {
    Cp,
    Mv,
    Install,
}

impl Program {
    fn name(self) -> &'static str {
        match self {
            Program::Cp => "cp",
            Program::Mv => "mv",
            Program::Install => "install",
        }
    }

    fn flags(self) -> &'static str {
        match self {
            Program::Cp => "abcdfHilLnPpRrsTuvxXZ",
            Program::Mv => "bfinTuvZ",
            Program::Install => "bcCdDpsTvZ",
        }
    }

    fn valued(self) -> &'static str {
        match self {
            Program::Cp | Program::Mv => "St",
            Program::Install => "Sgmot",
        }
    }

    fn long(self, name: &str) -> Option<Long> {
        let shared = match name {
            "backup" => Some(Long::Replaces),
            "target-directory" => Some(Long::Target),
            "no-target-directory" => Some(Long::NoTarget),
            "suffix" => Some(Long::Valued),
            "verbose" | "debug" | "context" => Some(Long::Flag),
            _ => None,
        };
        shared.or(match (self, name) {
            (Program::Cp, "remove-destination") => Some(Long::Replaces),
            (Program::Cp, "parents") => Some(Long::Parents),
            (Program::Cp, "no-preserve" | "sparse") => Some(Long::JoinedOnly),
            (
                Program::Cp,
                "archive" | "attributes-only" | "copy-contents" | "dereference" | "force" | "interactive" | "link"
                | "no-clobber" | "no-dereference" | "one-file-system" | "recursive" | "strip-trailing-slashes"
                | "symbolic-link" | "update" | "keep-directory-symlink" | "preserve" | "reflink",
            ) => Some(Long::Flag),
            (Program::Mv, "exchange" | "force" | "interactive" | "no-clobber" | "no-copy" | "strip-trailing-slashes" | "update") => Some(Long::Flag),
            (Program::Install, "directory") => Some(Long::Replaces),
            (Program::Install, "group" | "mode" | "owner" | "strip-program") => Some(Long::Valued),
            (Program::Install, "compare" | "preserve-timestamps" | "strip" | "preserve-context") => Some(Long::Flag),
            _ => None,
        })
    }
}

// spec: guard-kit/SPEC.md §The rule roster — what a long option is to the walk.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Long {
    Flag,
    Valued,
    JoinedOnly,
    Target,
    NoTarget,
    Parents,
    Replaces,
}

// spec: guard-kit/SPEC.md §The rule roster — one segment's write read: the target directory a `-t`
// names, the operands, the two options that move the targets, and whether it replaces the file.
#[derive(Default, Debug, PartialEq, Eq)]
struct Write {
    target_dir: Option<String>,
    operands: Vec<String>,
    no_target: bool,
    parents: bool,
    replaces: bool,
}

// spec: guard-kit/SPEC.md §The rule roster — the option walk: `Err` names an option it does not model.
fn walk_options(program: Program, args: &[String]) -> Result<Write, String> {
    let unread = |a: &str| format!("the {} option '{}'", program.name(), a);
    let mut w = Write::default();
    let mut it = args.iter();
    let mut ended = false;
    while let Some(a) = it.next() {
        if ended || a == "-" || !a.starts_with('-') {
            w.operands.push(a.clone());
        } else if a == "--" {
            ended = true;
        } else if let Some(long) = a.strip_prefix("--") {
            let (name, joined) = match long.split_once('=') {
                Some((n, v)) => (n, Some(v.to_string())),
                None => (long, None),
            };
            match program.long(name).ok_or_else(|| unread(a))? {
                Long::Replaces => w.replaces = true,
                Long::Flag => {}
                Long::NoTarget => w.no_target = true,
                Long::Parents => w.parents = true,
                Long::JoinedOnly => {
                    joined.ok_or_else(|| unread(a))?;
                }
                Long::Valued => {
                    if joined.is_none() {
                        it.next().ok_or_else(|| unread(a))?;
                    }
                }
                Long::Target => w.target_dir = Some(match joined {
                    Some(v) => v,
                    None => it.next().ok_or_else(|| unread(a))?.clone(),
                }),
            }
        } else {
            let letters = &a[1..];
            for (i, l) in letters.char_indices() {
                if program.valued().contains(l) {
                    let rest = &letters[i + l.len_utf8()..];
                    let value = if rest.is_empty() { it.next().ok_or_else(|| unread(a))?.clone() } else { rest.to_string() };
                    if l == 't' {
                        w.target_dir = Some(value);
                    }
                    break;
                }
                if !program.flags().contains(l) {
                    return Err(unread(a));
                }
                match (program, l) {
                    (_, 'b') | (Program::Install, 'd') => w.replaces = true,
                    (_, 'T') => w.no_target = true,
                    _ => {}
                }
            }
        }
    }
    Ok(w)
}

// spec: guard-kit/SPEC.md §The rule roster — the file a `cp` or an `mv` writes, its last operand behind
// another where no option names a target directory; under an option the walk does not model, its last word.
pub(super) fn copy_destination(program: &str, args: &[String]) -> Option<String> {
    let program = match program.rsplit('/').next() {
        Some("cp") => Program::Cp,
        Some("mv") => Program::Mv,
        _ => return None,
    };
    match walk_options(program, args) {
        Ok(w) => w.operands.last().filter(|_| w.target_dir.is_none() && w.operands.len() > 1).cloned(),
        Err(_) => args.last().cloned(),
    }
}

// spec: guard-kit/SPEC.md §The rule roster — a source's name under a target directory: its last
// component, or under `--parents` the whole source less any leading `/`.
fn joined_name(src: &str, parents: bool) -> Option<&str> {
    let name = if parents {
        src.trim_start_matches('/').trim_end_matches('/')
    } else {
        src.trim_end_matches('/').rsplit('/').next().unwrap_or("")
    };
    (!matches!(name, "" | "." | "..")).then_some(name)
}

// spec: guard-kit/SPEC.md §The rule roster — the targets a write names as the call spells them,
// `dir` the filesystem's answer for an operand.
fn targets(w: &Write, dir: impl Fn(&str) -> bool) -> Vec<String> {
    let under = |d: &str, sources: &[String]| -> Vec<String> {
        sources
            .iter()
            .filter_map(|s| joined_name(s, w.parents))
            .map(|n| walk::child(Path::new(d), n).to_string_lossy().into_owned())
            .collect()
    };
    if let Some(d) = &w.target_dir {
        return under(d, &w.operands);
    }
    let Some((dest, sources)) = w.operands.split_last() else { return Vec::new() };
    if sources.is_empty() {
        return Vec::new();
    }
    if !w.no_target && dir(dest) {
        under(dest, sources)
    } else {
        vec![dest.clone()]
    }
}

// spec: guard-kit/SPEC.md §The rule roster — a target fires when it exists, is a regular file once
// symlinks are followed, and carries an execute bit; a host with no execute bit has none that fires.
#[cfg(unix)]
fn executable_file(p: &str) -> bool {
    use std::os::unix::fs::PermissionsExt;
    std::fs::metadata(p).is_ok_and(|m| m.is_file() && m.permissions().mode() & 0o111 != 0)
}

#[cfg(not(unix))]
fn executable_file(_: &str) -> bool {
    false
}

pub fn exec_in_place_write(ctx: &Ctx) -> Decided {
    let mode = ctx.host().selector(Selector::ExecOverwrite);
    let c = ctx.cmd();
    if ctx.expands(c, View::Raw, has_expansion)? {
        return Ok(None);
    }
    let mut unmodelled = None;
    for ws in command_read(ctx, c)? {
        let Some((head, rest)) = ws.split_first() else { continue };
        let program = if names_command(head, "cp") {
            Program::Cp
        } else if names_command(head, "install") {
            Program::Install
        } else {
            continue;
        };
        let args: Vec<String> = rest.iter().map(|w| w.value.clone()).collect();
        let at = |t: &str| match ctx.host().payload_cwd.as_deref() {
            Some(d) if crate::guard::host::rooted(d) => ctx.host().lexical(t),
            _ => t.to_string(),
        };
        let write = match walk_options(program, &args) {
            Ok(write) if write.replaces => continue,
            Ok(write) => write,
            Err(what) => {
                if unmodelled.is_none() && args.iter().any(|a| !a.starts_with('-') && executable_file(&at(a))) {
                    unmodelled = Some(what);
                }
                continue;
            }
        };
        let is_dir = |p: &str| std::fs::metadata(at(p)).is_ok_and(|m| m.is_dir());
        let Some(t) = targets(&write, is_dir).into_iter().find(|t| executable_file(&at(t))) else { continue };
        let swap = format!("{p} <src> {t}.new && mv {t}.new {t}", p = program.name(), t = t);
        return Ok(Some(Outcome::from(if mode == "advise" {
            Verdict::Advise(format!("this '{}' writes onto the executable '{}' in place. Write a temporary copy beside it, then rename it over the target: '{}'.", program.name(), t, swap))
        } else {
            Verdict::Block(format!("don't '{}' onto the executable '{}' in place — write a temporary copy beside it, then rename it over the target: '{}'. If you genuinely need the in-place write, run it yourself with !<command>.", program.name(), t, swap))
        })));
    }
    unmodelled.map_or(Ok(None), unread)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn walk(program: Program, args: &str) -> Option<Write> {
        walk_options(program, &args.split_whitespace().map(String::from).collect::<Vec<_>>()).ok().filter(|w| !w.replaces)
    }

    fn derived(program: Program, args: &str, dirs: &[&str]) -> Vec<String> {
        walk(program, args).map_or_else(Vec::new, |w| targets(&w, |p| dirs.contains(&p)))
    }

    // spec: guard-kit/SPEC.md §The rule roster — the `-t` forms join each source's last component
    #[test]
    fn a_target_directory_joins_each_source() {
        for args in ["-t bin new/tool", "-tbin new/tool", "--target-directory=bin new/tool", "--target-directory bin new/tool", "-vt bin new/tool"] {
            assert_eq!(derived(Program::Cp, args, &[]), vec!["bin/tool"], "{:?}", args);
        }
        assert_eq!(derived(Program::Install, "-m 755 -t bin a b/", &[]), vec!["bin/a", "bin/b"]);
        assert_eq!(derived(Program::Cp, "--parents -t bin a/tool", &[]), vec!["bin/a/tool"]);
    }

    // spec: guard-kit/SPEC.md §The rule roster — the last operand, joined where it is a directory and
    // `-T` is absent
    #[test]
    fn the_last_operand_is_the_target_or_its_directory() {
        assert_eq!(derived(Program::Cp, "new-bin bin/tool", &[]), vec!["bin/tool"]);
        assert_eq!(derived(Program::Cp, "tool bin", &["bin"]), vec!["bin/tool"]);
        assert_eq!(derived(Program::Cp, "a b bin", &["bin"]), vec!["bin/a", "bin/b"]);
        assert_eq!(derived(Program::Cp, "-T tool bin", &["bin"]), vec!["bin"]);
        assert_eq!(derived(Program::Cp, "--no-target-directory tool bin", &["bin"]), vec!["bin"]);
        assert_eq!(derived(Program::Install, "-m 755 -o root new-bin bin/tool", &[]), vec!["bin/tool"]);
        assert_eq!(derived(Program::Cp, "-- -x bin/tool", &[]), vec!["bin/tool"]);
        assert!(derived(Program::Cp, "bin/tool", &[]).is_empty());
    }

    // spec: guard-kit/SPEC.md §The rule roster — the spellings that replace the file pass, and an
    // option the walk does not model declines
    #[test]
    fn a_replacing_spelling_or_an_unmodelled_option_declines() {
        for args in ["--remove-destination a b", "-b a b", "-fb a b", "--backup a b", "--backup=numbered a b", "--remove a b", "-Q a b", "--sparse never a b", "-t"] {
            assert_eq!(walk(Program::Cp, args), None, "{:?}", args);
        }
        for args in ["-d bin", "--directory bin", "-B .old a b", "-f schg a b"] {
            assert_eq!(walk(Program::Install, args), None, "{:?}", args);
        }
        assert!(walk(Program::Cp, "--sparse=never a b").is_some());
        assert!(walk(Program::Cp, "-S .old a b").is_some());
    }

    // spec: guard-kit/SPEC.md §The rule roster — a copy's destination, whatever options stand beside it
    #[test]
    fn a_copys_destination_is_its_last_operand() {
        let of = |line: &str| {
            let words: Vec<String> = line.split_whitespace().map(String::from).collect();
            copy_destination(&words[0], &words[1..])
        };
        for line in ["cp a /d", "/bin/cp -r a b /d", "mv -f a /d", "cp a /d -S .old", "cp -b a /d", "mv --backup=t a /d", "cp --not-known a /d"] {
            assert_eq!(of(line).as_deref(), Some("/d"), "{line}");
        }
        for line in ["cp -t /s a /d", "cp /d", "mv --target-directory=/s a /d", "ln a /d", "cp"] {
            assert_eq!(of(line), None, "{line}");
        }
    }
}
