// spec: guard-kit/SPEC.md §The plain read — a git call past its global options, and what the list asks git
use super::plain::{Segment, Word};
use crate::walk::{child, path_root};
use crate::{proc, programs};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};

pub struct Git<'a> {
    pub verb: &'a str,
    pub args: &'a [Word],
    // spec: guard-kit/SPEC.md §The plain read — the directory the call runs in, or the word that lost it
    pub dir: Result<String, String>,
    // spec: guard-kit/SPEC.md §The plain read — the call's own `-c` settings
    pub settings: Vec<&'a str>,
}

// spec: guard-kit/SPEC.md §The plain read — the options that leave the target where it was
const PLAIN: &[&str] = &[
    "-c",
    "--config-env",
    "--attr-source",
    "--shallow-file",
    "-p",
    "--paginate",
    "-P",
    "--no-pager",
    "--no-replace-objects",
    "--no-optional-locks",
    "--no-lazy-fetch",
    "--no-advice",
    "--literal-pathspecs",
    "--glob-pathspecs",
    "--noglob-pathspecs",
    "--icase-pathspecs",
];

// spec: guard-kit/SPEC.md §The plain read — the options that take a value, git's own and then each verb's
// whose options a rule reads; a closing `?` is a value only ever joined to its option, and a closing `!`
// an option without one that a shortened spelling may stand for, whose next word stays an operand
const VALUED: &[(&str, &[&str])] = &[
    ("", &["-c", "-C", "--git-dir", "--work-tree", "--namespace", "--attr-source", "--config-env", "--shallow-file"]),
    ("add", &["-U", "--unified", "--inter-hunk-context", "--chmod", "--pathspec-from-file", "--update!", "--interactive!", "--patch!"]),
    ("apply", &["-p", "-C", "--exclude", "--include", "--build-fake-ancestor", "--whitespace", "--directory"]),
    (
        "checkout",
        &["-b", "-B", "-U", "--orphan", "--conflict", "--unified", "--inter-hunk-context", "--pathspec-from-file", "--ours!", "--patch!"],
    ),
    ("clean", &["-e", "--exclude"]),
    (
        "commit",
        &[
            "-m", "-F", "-C", "-c", "-t", "-U", "-S?", "-u?", "--message", "--file", "--reuse-message", "--reedit-message", "--template",
            "--author", "--date", "--cleanup", "--fixup", "--squash", "--trailer", "--unified", "--inter-hunk-context", "--pathspec-from-file",
        ],
    ),
    ("gc", &["--max-cruft-size", "--expire-to"]),
    ("prune", &["--expire"]),
    ("push", &["-o", "--push-option", "--repo", "--receive-pack", "--exec", "--recurse-submodules"]),
    ("reflog", &["--expire", "--expire-unreachable"]),
    ("reset", &["-U", "--unified", "--inter-hunk-context", "--pathspec-from-file"]),
    (
        "restore",
        &["-s", "-U", "--source", "--conflict", "--unified", "--inter-hunk-context", "--pathspec-from-file", "--staged!", "--patch!"],
    ),
    ("rm", &["--pathspec-from-file"]),
    ("switch", &["-c", "-C", "--create", "--force-create", "--orphan", "--conflict"]),
];

fn valued(verb: &str) -> &'static [&'static str] {
    VALUED.iter().find(|(v, _)| *v == verb).map_or(&[], |(_, names)| names)
}

impl<'a> Git<'a> {
    pub fn options(&self) -> Options<'a> {
        options(self.args, valued(self.verb))
    }
}

pub fn read(seg: &Segment) -> Option<Git<'_>> {
    if seg.program != "git" || !seg.read {
        return None;
    }
    let args = seg.args();
    let mut dir = seg.dir.clone().ok_or_else(|| "the 'cd' ahead of it".to_string());
    let mut named = seg.env.iter().find(|n| proc::GIT_REPO_LOCATORS.contains(&n.as_str())).cloned();
    let mut settings = Vec::new();
    let mut i = 0;
    while let Some(w) = args.get(i).filter(|w| w.value.starts_with('-')) {
        let name = w.value.split('=').next().unwrap_or_default();
        i += usize::from(valued("").contains(&w.value.as_str()));
        match name {
            "-c" => settings.push(args.get(i)?.value.as_str()),
            "-C" => {
                let to = args.get(i)?;
                let here = Segment { dir: dir.as_ref().ok().cloned(), ..seg.clone() };
                dir = match here.resolve(&to.value).filter(|_| to.shut()) {
                    Some(d) => Ok(d),
                    None if to.shut() => dir,
                    None => Err(to.raw.clone()),
                };
            }
            _ if PLAIN.contains(&name) => {}
            _ => named = Some(w.raw.clone()),
        }
        i += 1;
    }
    let verb = args.get(i).filter(|w| w.shut())?;
    Some(Git { verb: &verb.value, args: &args[i + 1..], dir: named.map_or(dir, Err), settings })
}

// spec: guard-kit/SPEC.md §The plain read — an option is its name or, where it is long, any shortening of it
pub fn is(typed: &str, name: &str) -> bool {
    typed == name || typed.len() > 2 && typed.starts_with("--") && name.starts_with(typed)
}

// spec: guard-kit/SPEC.md §The plain read — one verb's options and operands, a cluster taken apart and the
// named value options consumed
pub struct Options<'a> {
    pub flags: Vec<(String, Option<String>)>,
    pub operands: Vec<&'a Word>,
    // spec: guard-kit/SPEC.md §The generic ruleset — how many operands stand ahead of `--`
    pub dashes: Option<usize>,
}

impl Options<'_> {
    pub fn has(&self, names: &[&str]) -> bool {
        !self.values(names).is_empty()
    }

    // spec: guard-kit/SPEC.md §The plain read — an option that spares the call: not one typed so short that it
    // may be a rival, nor one a later `--no-` form turns off. Each option is named by its long form, its
    // short one ahead of it
    pub fn spares(&self, names: &[&str], rivals: &[&str]) -> bool {
        names.split_inclusive(|n| n.starts_with("--")).any(|one| {
            let on = |f: &str| one.iter().any(|n| is(f, n)) && !rivals.iter().any(|r| is(f, r));
            let off = |f: &str| one.last().is_some_and(|n| is(f, &format!("--no-{}", n.trim_start_matches('-'))));
            self.flags.iter().rev().find(|(f, _)| on(f) || off(f)).is_some_and(|(f, _)| on(f))
        })
    }

    pub fn value(&self, names: &[&str]) -> Option<&str> {
        self.values(names).into_iter().rev().flatten().next()
    }

    pub fn values(&self, names: &[&str]) -> Vec<Option<&str>> {
        self.flags.iter().filter(|(f, _)| names.iter().any(|n| is(f, n))).map(|(_, v)| v.as_deref()).collect()
    }
}

pub fn options<'a>(args: &'a [Word], valued: &[&str]) -> Options<'a> {
    let mut o = Options { flags: Vec::new(), operands: Vec::new(), dashes: None };
    let mut words = args.iter();
    let mut ended = false;
    while let Some(w) = words.next() {
        let v = w.value.as_str();
        if v == "--" && o.dashes.is_none() {
            o.dashes = Some(o.operands.len());
            ended = true;
        } else if ended || !v.starts_with('-') || v.len() < 2 {
            o.operands.push(w);
        } else if v == "--end-of-options" {
            ended = true;
        } else if v.starts_with("--") {
            let (name, value) = v.split_once('=').map_or((v, None), |(n, v)| (n, Some(v.to_string())));
            let bare = valued.iter().any(|o| o.strip_suffix('!').is_some_and(|o| is(name, o)));
            let takes = !bare && valued.iter().any(|o| is(name, o));
            let value = value.or_else(|| takes.then(|| words.next().map(|w| w.value.clone()))?);
            o.flags.push((name.to_string(), value));
        } else {
            for (at, c) in v.char_indices().skip(1) {
                let name = format!("-{c}");
                let rest = &v[at + c.len_utf8()..];
                if valued.contains(&name.as_str()) {
                    let next = if rest.is_empty() { words.next().map(|w| w.value.clone()) } else { Some(rest.to_string()) };
                    o.flags.push((name, next));
                    break;
                }
                if !rest.is_empty() && valued.iter().any(|o| o.strip_suffix('?') == Some(&name)) {
                    o.flags.push((name, Some(rest.to_string())));
                    break;
                }
                o.flags.push((name, None));
            }
        }
    }
    o
}

// spec: guard-kit/SPEC.md §The generic ruleset — one read-only question; `None` where git gives no answer
pub fn ask(dir: &str, args: &[&str]) -> Option<String> {
    let done = asked(dir, args, &[])?;
    done.stdout().map(|out| String::from_utf8_lossy(out).into_owned())
}

// spec: guard-kit/SPEC.md §The generic ruleset — with the programs a repository's own config names turned
// off, since the call judged may name any repository, and a comparison covering the whole work tree
pub const QUIET: &[&str] = &[
    "--no-optional-locks", "-c", "core.fsmonitor=false", "-c", "core.hooksPath=/dev/null", "-c", "log.showSignature=false",
    "-c", "diff.relative=false",
];
pub const QUIET_ENV: &[(&str, &str)] = &[("GIT_NO_LAZY_FETCH", "1"), ("GIT_ALLOW_PROTOCOL", "")];

fn asked(dir: &str, args: &[&str], with: &[(&str, &str)]) -> Option<proc::Completed> {
    let set: Vec<(String, String)> = QUIET_ENV.iter().chain(with).map(|(k, v)| (k.to_string(), v.to_string())).collect();
    let env = proc::ChildEnv { set: &set, unset: proc::GIT_REPO_LOCATORS, cwd: None };
    proc::run_with_stdin_in(&programs::GIT, &[&["-C", dir], QUIET, args].concat(), b"", &env).ok()
}

// spec: guard-kit/SPEC.md §The generic ruleset — the settings that blank each content filter the repository's
// own config names, which a comparison would run; `None` where one cannot be blanked
pub const FILTERS: &[&str] = &["config", "-z", "--show-scope", "--name-only", "--get-regexp", r"^filter\..*\.(clean|process)$"];

pub fn unfiltered(listed: &[u8]) -> Option<Vec<String>> {
    let mut out = Vec::new();
    for pair in crate::listing::decode(listed).ok()?.chunks(2) {
        let [scope, key] = pair else { return None };
        let driver = key.rsplit_once('.')?.0;
        if matches!(scope.as_str(), "local" | "worktree") {
            if driver.contains('=') {
                return None;
            }
            out.extend(["clean=", "process=", "required=false"].iter().flat_map(|v| ["-c".to_string(), format!("{driver}.{v}")]));
        }
    }
    Some(out)
}

// spec: guard-kit/SPEC.md §The generic ruleset — a question that compares the work tree's files, with those
// filters off
pub fn compared(dir: &str, args: &[&str]) -> Option<String> {
    compared_with(dir, args, &[])
}

fn compared_with(dir: &str, args: &[&str], with: &[(&str, &str)]) -> Option<String> {
    let listed = asked(dir, FILTERS, &[])?;
    let filters = if listed.code() == Some(1) { Vec::new() } else { unfiltered(listed.stdout()?)? };
    let done = asked(dir, &[&filters.iter().map(String::as_str).collect::<Vec<_>>(), args].concat(), with)?;
    done.stdout().map(|out| String::from_utf8_lossy(out).into_owned())
}

pub fn names(dir: &str, args: &[&str], paths: &[String]) -> Option<Vec<String>> {
    names_with(dir, args, paths, &[])
}

fn names_with(dir: &str, args: &[&str], paths: &[String], with: &[(&str, &str)]) -> Option<Vec<String>> {
    let paths: Vec<&str> = paths.iter().map(String::as_str).collect();
    crate::listing::decode(compared_with(dir, &[args, &["--"], &paths].concat(), with)?.as_bytes()).ok()
}

// spec: guard-kit/SPEC.md §The generic ruleset — a private copy of a repository's index, for `git diff`,
// which writes the index it reads whatever it is told. The lock beside it is taken, so git writes neither,
// and it keeps the index's own time, which git trusts an entry by
struct IndexCopy(PathBuf);

impl IndexCopy {
    fn of(dir: &str) -> Option<IndexCopy> {
        static SEQ: AtomicUsize = AtomicUsize::new(0);
        let said = ask(dir, &["rev-parse", "--git-path", "index"])?;
        let index = Path::new(dir).join(said.trim_end_matches(['\r', '\n']));
        let name = format!("checkwright-index.{}.{}", std::process::id(), SEQ.fetch_add(1, Ordering::Relaxed));
        let at = proc::temp_base().ok()?.join(name);
        path_root(at.to_str()?)?;
        proc::create_private(&at).ok()?;
        let copy = IndexCopy(at);
        copied(&index, &child(&copy.0, "index")).ok()?;
        std::fs::File::create(child(&copy.0, "index.lock")).ok()?;
        Some(copy)
    }
}

impl Drop for IndexCopy {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

#[cfg(unix)]
fn copied(from: &Path, to: &Path) -> std::io::Result<()> {
    use std::os::unix::{fs::MetadataExt, io::AsRawFd};
    let mut source = std::fs::File::open(from)?;
    let meta = source.metadata()?;
    let mut copy = std::fs::File::create(to)?;
    std::io::copy(&mut source, &mut copy)?;
    let at = libc::timespec { tv_sec: meta.mtime() as _, tv_nsec: meta.mtime_nsec() as _ };
    match unsafe { libc::futimens(copy.as_raw_fd(), [at, at].as_ptr()) } {
        0 => Ok(()),
        _ => Err(std::io::Error::last_os_error()),
    }
}

#[cfg(not(unix))]
fn copied(from: &Path, to: &Path) -> std::io::Result<()> {
    std::fs::copy(from, to).map(|_| ())
}

// spec: guard-kit/SPEC.md §The generic ruleset — the tracked paths that differ from a source: the index
// where none is named, and `HEAD` where `git diff` would read its name as an option or as two commits.
// Where `HEAD` names no commit, a file there counts against the one it named last, or against nothing
pub fn differing(dir: &str, from: Option<&str>, paths: &[String]) -> Option<Vec<String>> {
    let from = from.map(|f| if f.starts_with('-') || f.contains("..") { "HEAD" } else { f });
    against(dir, &from.into_iter().collect::<Vec<_>>(), paths).or_else(|| {
        if from != Some("HEAD") || ask(dir, &["rev-parse", "--verify", "--quiet", "HEAD"]).is_some() {
            return None;
        }
        let present = |tree: &str| against(dir, &["--diff-filter=d", tree], paths);
        last_head(dir).and_then(|c| present(&c)).or_else(|| present(ask(dir, &["hash-object", "-t", "tree", "--stdin"])?.trim()))
    })
}

fn against(dir: &str, source: &[&str], paths: &[String]) -> Option<Vec<String>> {
    let copy = IndexCopy::of(dir);
    let index = copy.as_ref().map(|c| child(&c.0, "index").display().to_string());
    let with: Vec<(&str, &str)> = index.iter().map(|at| ("GIT_INDEX_FILE", at.as_str())).collect();
    let mut args = if copy.is_some() { vec![] } else { vec!["-c", "diff.autoRefreshIndex=false"] };
    args.extend(["diff", "--name-only", "-z", "--no-renames", "--ignore-submodules=all", "--no-ext-diff", "--no-textconv"]);
    args.extend(source);
    names_with(dir, &args, paths, &with)
}

// spec: guard-kit/SPEC.md §The generic ruleset — read from the log's own file, since git resolves no
// `HEAD@{n}` while `HEAD` names no commit
fn last_head(dir: &str) -> Option<String> {
    let said = ask(dir, &["rev-parse", "--git-path", "logs/HEAD"])?;
    let log = std::fs::read(Path::new(dir).join(said.trim_end_matches(['\r', '\n']))).ok()?;
    let log = String::from_utf8_lossy(&log);
    let commit = log.lines().last()?.split(' ').nth(1)?;
    commit.bytes().all(|b| b.is_ascii_hexdigit()).then(|| commit.to_string())
}

// spec: guard-kit/SPEC.md §The generic ruleset — what a work tree holds that no commit does: a changed
// tracked file, or an untracked one no ignore rule matches
pub fn uncommitted(dir: &str) -> Option<Vec<String>> {
    let mut held = differing(dir, Some("HEAD"), &[])?;
    held.extend(names(dir, &["ls-files", "-o", "-z", "--exclude-standard", "--directory", "--no-empty-directory"], &[])?);
    Some(held)
}

// spec: guard-kit/SPEC.md §The generic ruleset — whether a branch, a stash or the head holds a commit no
// remote-tracking ref reaches. The bracket is for git, which reads a pattern without one as a directory
pub fn unpushed(dir: &str) -> Option<bool> {
    let ask = |head: &[&str]| {
        ask(dir, &[&["rev-list", "-n1", "--branches", "--glob=refs/stas[h]"][..], head, &["--not", "--remotes"]].concat())
    };
    let last = || ask(&[&last_head(dir)?]);
    ask(&["HEAD"]).or_else(last).or_else(|| ask(&[])).map(|out| !out.trim().is_empty())
}

#[cfg(test)]
mod tests {
    // spec: guard-kit/SPEC.md §The plain read — every option of the table consumes its value, a long one
    // shortened too, and leaves the operand; one without a value leaves both
    #[test]
    fn a_valued_option_takes_its_value_and_leaves_the_operand() {
        use super::super::plain::{Open, Word};
        let word = |v: &str| Word { value: v.to_string(), raw: v.to_string(), open: Open::Shut, lead: None, bare: true, process: false };
        for (verb, names) in super::VALUED {
            for name in *names {
                let joined = name.strip_suffix(['?', '!']);
                let short = name.get(..name.len() - 1).filter(|n| n.len() > 3 && joined.is_none() && !verb.is_empty());
                for typed in [Some(joined.unwrap_or(name)), short].into_iter().flatten() {
                    let args = [word(typed), word("value"), word("operand")];
                    let o = super::options(&args, super::valued(verb));
                    let left: Vec<&str> = o.operands.iter().map(|w| w.value.as_str()).collect();
                    assert_eq!(left, if joined.is_some() { vec!["value", "operand"] } else { vec!["operand"] }, "git {verb} {typed}");
                    assert_eq!(o.value(&[typed]), joined.is_none().then_some("value"), "git {verb} {typed}");
                }
            }
        }
    }

    #[cfg(unix)]
    #[test]
    fn a_question_runs_no_program_the_repository_names() {
        use super::{ask, uncommitted, unpushed};
        use std::os::unix::fs::PermissionsExt;
        let d = crate::scratch::temp(format!("checkwright-guard-ask.{}", std::process::id()));
        std::fs::create_dir_all(&d).expect("mkdir");
        let at = |p: &str| crate::walk::child(&d, p).display().to_string();
        let dir = d.display().to_string();
        std::fs::write(at("mark.sh"), format!("#!/bin/sh\necho ran >> '{}'\ncat\n", at("ran"))).expect("write");
        std::fs::set_permissions(at("mark.sh"), PermissionsExt::from_mode(0o755)).expect("mode");
        std::fs::write(at(".gitattributes"), "*.txt filter=mark diff=mark\n").expect("write");
        std::fs::write(at("a.txt"), "a\n").expect("write");
        let git = |args: &[&str]| assert!(ask(&dir, args).is_some(), "{args:?}");
        git(&["init", "-q"]);
        git(&["add", "a.txt", ".gitattributes"]);
        git(&["-c", "user.name=t", "-c", "user.email=t@example.invalid", "-c", "commit.gpgsign=false", "commit", "-q", "-m", "c"]);
        for key in ["filter.mark.clean", "diff.mark.textconv", "diff.external", "core.fsmonitor", "gpg.program"] {
            git(&["config", key, &at("mark.sh")]);
        }
        std::fs::write(at("a.txt"), "b\n").expect("write");
        assert_eq!(uncommitted(&dir), Some(vec!["a.txt".to_string(), "mark.sh".to_string()]));
        assert_eq!(unpushed(&dir), Some(true));
        assert!(ask(&dir, &["clean", "-n"]).is_some() && ask(&dir, &["stash", "list"]).is_some());
        std::fs::write(at("carry.sh"), format!("#!/bin/sh\necho ran >> '{}'\n", at("ran"))).expect("write");
        std::fs::set_permissions(at("carry.sh"), PermissionsExt::from_mode(0o755)).expect("mode");
        let tree = ask(&dir, &["rev-parse", "HEAD^{tree}"]).expect("tree");
        std::fs::remove_file(at(&format!(".git/objects/{}/{}", &tree[..2], tree[2..].trim()))).expect("drop the tree");
        for (key, value) in [
            ("core.repositoryFormatVersion", "1"),
            ("extensions.partialClone", "far"),
            ("protocol.ext.allow", "always"),
            ("remote.far.promisor", "true"),
            ("remote.far.url", &format!("ext::{} %S", at("carry.sh"))),
        ] {
            git(&["config", key, value]);
        }
        assert_eq!(uncommitted(&dir), None);
        assert!(!std::path::Path::new(&at("ran")).exists());
        let loud = [("GIT_NO_LAZY_FETCH".to_string(), "0".to_string())];
        let _ = crate::proc::run_with_env(&crate::programs::GIT, &["-C", &dir, "diff", "HEAD"], &loud);
        assert!(std::path::Path::new(&at("ran")).exists());
    }
}
