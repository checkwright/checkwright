// spec: guard-kit/SPEC.md §The plain read — a git call past its global options, and what the list asks git
use super::plain::{Segment, Word};
use crate::{proc, programs};

pub struct Git<'a> {
    pub verb: &'a str,
    pub args: &'a [Word],
    // spec: guard-kit/SPEC.md §The plain read — the directory the call runs in, or the word that lost it
    pub dir: Result<String, String>,
}

const PLAIN: &[&str] = &[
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

pub fn read(seg: &Segment) -> Option<Git<'_>> {
    if seg.program != "git" || !seg.read {
        return None;
    }
    let args = seg.args();
    let mut dir = seg.dir.clone().ok_or_else(|| "the 'cd' ahead of it".to_string());
    let mut named = seg.env.iter().find(|n| proc::GIT_REPO_LOCATORS.contains(&n.as_str())).cloned();
    let mut i = 0;
    while let Some(w) = args.get(i).filter(|w| w.value.starts_with('-')) {
        match w.value.as_str() {
            "-c" => i += 1,
            "-C" => {
                i += 1;
                let to = args.get(i)?;
                let here = Segment { dir: dir.as_ref().ok().cloned(), ..seg.clone() };
                dir = match here.resolve(&to.value).filter(|_| to.shut()) {
                    Some(d) => Ok(d),
                    None if to.shut() => dir,
                    None => Err(to.raw.clone()),
                };
            }
            v if PLAIN.contains(&v) || v.starts_with("-c") || v.starts_with("--config-env=") => {}
            v => {
                i += usize::from(matches!(v, "--git-dir" | "--work-tree" | "--namespace"));
                named = Some(w.raw.clone());
            }
        }
        i += 1;
    }
    let verb = args.get(i).filter(|w| w.shut())?;
    Some(Git { verb: &verb.value, args: &args[i + 1..], dir: named.map_or(dir, Err) })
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
        self.flags.iter().any(|(f, _)| names.contains(&f.as_str()))
    }

    pub fn value(&self, names: &[&str]) -> Option<&str> {
        self.flags.iter().find(|(f, _)| names.contains(&f.as_str())).and_then(|(_, v)| v.as_deref())
    }
}

pub fn options<'a>(args: &'a [Word], valued: &[&str]) -> Options<'a> {
    let mut o = Options { flags: Vec::new(), operands: Vec::new(), dashes: None };
    let mut words = args.iter();
    while let Some(w) = words.next() {
        let v = w.value.as_str();
        if o.dashes.is_some() || !v.starts_with('-') || v.len() < 2 {
            o.operands.push(w);
        } else if v == "--" {
            o.dashes = Some(o.operands.len());
        } else if v.starts_with("--") {
            let (name, value) = v.split_once('=').map_or((v, None), |(n, v)| (n, Some(v.to_string())));
            let value = value.or_else(|| valued.contains(&name).then(|| words.next().map(|w| w.value.clone()))?);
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
                o.flags.push((name, None));
            }
        }
    }
    o
}

// spec: guard-kit/SPEC.md §The generic ruleset — one read-only question; `None` where git gives no answer
pub fn ask(dir: &str, args: &[&str]) -> Option<String> {
    let done = asked(dir, args)?;
    done.stdout().map(|out| String::from_utf8_lossy(out).into_owned())
}

// spec: guard-kit/SPEC.md §The generic ruleset — with the programs a repository's own config names turned
// off, since the call judged may name any repository
pub const QUIET: &[&str] = &[
    "--no-optional-locks", "-c", "core.fsmonitor=false", "-c", "core.hooksPath=/dev/null", "-c", "log.showSignature=false",
];
pub const QUIET_ENV: &[(&str, &str)] = &[("GIT_NO_LAZY_FETCH", "1"), ("GIT_ALLOW_PROTOCOL", "")];

fn asked(dir: &str, args: &[&str]) -> Option<proc::Completed> {
    let set: Vec<(String, String)> = QUIET_ENV.iter().map(|(k, v)| (k.to_string(), v.to_string())).collect();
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
    let listed = asked(dir, FILTERS)?;
    let filters = if listed.code() == Some(1) { Vec::new() } else { unfiltered(listed.stdout()?)? };
    ask(dir, &[&filters.iter().map(String::as_str).collect::<Vec<_>>(), args].concat())
}

pub fn names(dir: &str, args: &[&str], paths: &[String]) -> Option<Vec<String>> {
    let paths: Vec<&str> = paths.iter().map(String::as_str).collect();
    crate::listing::decode(compared(dir, &[args, &["--"], &paths].concat())?.as_bytes()).ok()
}

// spec: guard-kit/SPEC.md §The generic ruleset — the tracked paths that differ from a source, the index
// where none is named
pub fn differing(dir: &str, from: Option<&str>, paths: &[String]) -> Option<Vec<String>> {
    let mut args = vec!["diff", "--name-only", "-z", "--no-renames", "--ignore-submodules=all", "--no-ext-diff", "--no-textconv"];
    args.extend(from);
    names(dir, &args, paths)
}

// spec: guard-kit/SPEC.md §The generic ruleset — what a work tree holds that no commit does: a changed
// tracked file, or an untracked one no ignore rule matches
pub fn uncommitted(dir: &str) -> Option<Vec<String>> {
    let mut held = differing(dir, Some("HEAD"), &[])?;
    held.extend(names(dir, &["ls-files", "-o", "-z", "--exclude-standard", "--directory", "--no-empty-directory"], &[])?);
    Some(held)
}

// spec: guard-kit/SPEC.md §The generic ruleset — whether a branch, a stash or the head holds a commit no
// remote-tracking ref reaches
pub fn unpushed(dir: &str) -> Option<bool> {
    let ask = |head: &[&str]| {
        ask(dir, &[&["rev-list", "-n1", "--branches", "--glob=refs/stash"][..], head, &["--not", "--remotes"]].concat())
    };
    ask(&["HEAD"]).or_else(|| ask(&[])).map(|out| !out.trim().is_empty())
}

#[cfg(test)]
mod tests {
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
