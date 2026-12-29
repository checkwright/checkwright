// spec: gate-sdk/SPEC.md §The since-base corpus — the merge base a since-base reader compares the
// working tree against, the base ref's own commit beside it, and every read it makes of either
use crate::exit::Fault;
use crate::{listing, proc, programs, walk};

pub const KNOB: &str = "GATE_SDK_BASE_REF";

// spec: gate-sdk/SPEC.md §The since-base corpus — git's tree mode for a symbolic link
pub const LINK: &str = "120000";

pub struct Base {
    pub top: String,
    pub commit: String,
    pub tip: String,
    pub head: Option<String>,
}

// spec: gate-sdk/SPEC.md §The since-base corpus — one changed path's hunks: the merge base's line
// ranges it removed and the working tree's it added, each `[first, past)`
#[derive(Debug, Default, PartialEq)]
pub struct Hunks {
    pub removed: Vec<(usize, usize)>,
    pub added: Vec<(usize, usize)>,
}

pub fn within(ranges: &[(usize, usize)], line: usize) -> bool {
    ranges.iter().any(|&(a, b)| line >= a && line < b)
}

fn git(top: &str, args: &[&str]) -> Result<proc::Completed, Fault> {
    let mut argv = vec!["-C", top];
    argv.extend(args);
    proc::run(&programs::GIT, &argv).map_err(Fault::tool)
}

fn failed(c: &proc::Completed, what: &str) -> Fault {
    Fault::tool(c.failure_report().map_or_else(|| what.to_string(), |r| format!("{}: {}", what, r)))
}

// spec: gate-sdk/SPEC.md §The since-base corpus — `rev-parse --verify --quiet` exits 1 on a name that
// resolves to no object, so only that exit is an absent object and every other failure is git's
pub(crate) fn object_of(top: &str, name: &str) -> Result<Option<String>, Fault> {
    let c = git(top, &["rev-parse", "--verify", "--quiet", name])?;
    match (c.stdout(), c.code()) {
        (Some(o), _) => Ok(Some(String::from_utf8_lossy(o).trim().to_string()).filter(|s| !s.is_empty())),
        (None, Some(1)) => Ok(None),
        (None, _) => Err(failed(&c, &format!("git rev-parse of '{}' failed", name))),
    }
}

pub(crate) fn commit_of(top: &str, rev: &str) -> Result<Option<String>, Fault> {
    object_of(top, &format!("{}^{{commit}}", rev))
}

// spec: gate-sdk/SPEC.md §The since-base corpus — `--base` else the knob; a ref naming no commit or
// sharing no history with the head is the caller's to fix, so both refuse. No head reads `HEAD`
// against the working tree; a head commit is read alone.
pub fn resolve(flag: Option<&str>, head: Option<&str>) -> Result<Base, Fault> {
    let top = walk::toplevel_opt()
        .map_err(Fault::tool)?
        .ok_or_else(|| Fault::refused("not a git repository — there is no merge base to compare the working tree against"))?;
    resolve_at(top, flag, head)
}

pub fn resolve_at(top: String, flag: Option<&str>, head: Option<&str>) -> Result<Base, Fault> {
    let rev = match flag {
        Some(r) => r.to_string(),
        None => walk::knob_scalar(KNOB).map_err(Fault::refused)?,
    };
    let refuse = |what: &str| Fault::refused(format!("base '{}' {} — pass --base <ref> or set {}", rev, what, KNOB));
    let named = if rev.is_empty() || rev.starts_with('-') { None } else { commit_of(&top, &rev)? };
    let Some(commit) = named else {
        return Err(refuse("names no commit"));
    };
    let against = head.unwrap_or("HEAD");
    let head_commit = if against.is_empty() || against.starts_with('-') { None } else { commit_of(&top, against)? };
    let Some(head_commit) = head_commit else {
        return Err(match head {
            Some(h) => Fault::refused(format!("head '{}' names no commit — pass --head <rev>", h)),
            None => refuse("shares no merge base with HEAD, which names no commit"),
        });
    };
    match merge_base(&top, &commit, &head_commit)? {
        Some(mb) => Ok(Base { commit: mb, tip: commit, top, head: head.map(|_| head_commit) }),
        None => Err(refuse(&format!("shares no merge base with {}", against))),
    }
}

// spec: gate-sdk/SPEC.md §The since-base corpus — `git merge-base` exits 1 for two commits sharing no
// history, so only that exit is an absent merge base and every other failure is git's
pub(crate) fn merge_base(top: &str, one: &str, other: &str) -> Result<Option<String>, Fault> {
    let c = git(top, &["merge-base", one, other])?;
    match (c.stdout(), c.code()) {
        (Some(o), _) => Ok(Some(String::from_utf8_lossy(o).trim().to_string())),
        (None, Some(1)) => Ok(None),
        (None, _) => Err(failed(&c, "git merge-base failed")),
    }
}

// spec: gate-sdk/SPEC.md §The since-base corpus — `git merge-base --is-ancestor` exits 1 where the
// first commit is not an ancestor of the second, so only that exit is a no and every other is git's
pub(crate) fn is_ancestor(top: &str, one: &str, other: &str) -> Result<bool, Fault> {
    let c = git(top, &["merge-base", "--is-ancestor", one, other])?;
    match c.code() {
        Some(0) => Ok(true),
        Some(1) => Ok(false),
        _ => Err(failed(&c, "git merge-base --is-ancestor failed")),
    }
}

impl Base {
    pub fn short(&self) -> &str {
        self.commit.get(..12).unwrap_or(&self.commit)
    }

    fn names(&self, args: &[&str]) -> Result<Vec<String>, Fault> {
        listing::names(Some(&self.top), args).map_err(|e| Fault::tool(e.text_or(|code| crate::fresh::fail_closed("git", code))))
    }

    // spec: gate-sdk/SPEC.md §The since-base corpus — the tracked paths whose working-tree content,
    // or the head commit's where one is set, differs from the merge base's, a rename read as a
    // delete and an add
    pub fn changed(&self, under: &[&str]) -> Result<Vec<String>, Fault> {
        let mut args = vec!["diff", "--name-only", "-z", "--no-renames", "--no-ext-diff", &self.commit];
        if let Some(h) = &self.head {
            args.push(h);
        }
        args.push("--");
        args.extend(under);
        self.names(&args)
    }

    // spec: gate-sdk/SPEC.md §The since-base corpus — the head commit's files under a directory,
    // `HEAD`'s where no head is set
    pub fn files_at_head(&self, dir: &str) -> Result<Vec<String>, Fault> {
        let rev = self.head.as_deref().unwrap_or("HEAD");
        self.names(&["ls-tree", "-r", "-z", "--name-only", rev, "--", dir])
    }

    // spec: gate-sdk/SPEC.md §check-migration-guard — the merge base's files under a directory
    pub fn files_at_base(&self, dir: &str) -> Result<Vec<String>, Fault> {
        self.names(&["ls-tree", "-r", "-z", "--name-only", &self.commit, "--", dir])
    }

    // spec: gate-sdk/SPEC.md §check-migration-guard — the base ref's own commit's files under a directory
    pub fn files_at_tip(&self, dir: &str) -> Result<Vec<String>, Fault> {
        self.names(&["ls-tree", "-r", "-z", "--name-only", &self.tip, "--", dir])
    }

    // spec: gate-sdk/SPEC.md §The since-base corpus — untracked files git does not ignore: the
    // working tree's, so a file not yet added counts
    pub fn untracked(&self) -> Result<Vec<String>, Fault> {
        self.names(&["ls-files", "-z", "-o", "--exclude-standard", "--"])
    }

    pub fn tracked(&self) -> Result<Vec<String>, Fault> {
        self.names(&["ls-files", "-z", "--"])
    }

    // spec: gate-sdk/SPEC.md §The since-base corpus — the merge base's tree mode for one path, `None`
    // where it holds none
    pub fn mode(&self, path: &str) -> Result<Option<String>, Fault> {
        let c = git(&self.top, &["ls-tree", "-z", &self.commit, "--", path])?;
        let row = c.stdout().ok_or_else(|| failed(&c, &format!("cannot list {} at the merge base", path)))?;
        Ok(String::from_utf8_lossy(row).split_whitespace().next().map(str::to_string))
    }

    pub fn blob(&self, path: &str) -> Result<Vec<u8>, Fault> {
        let c = git(&self.top, &["cat-file", "blob", &format!("{}:{}", self.commit, path)])?;
        c.stdout().map(<[u8]>::to_vec).ok_or_else(|| failed(&c, &format!("cannot read {} at the merge base", path)))
    }

    pub fn hunks(&self, path: &str) -> Result<Hunks, Fault> {
        let c = git(
            &self.top,
            &["diff", "-U0", "--no-color", "--no-ext-diff", "--no-textconv", "--no-renames", &self.commit, "--", path],
        )?;
        let out = c.stdout().ok_or_else(|| failed(&c, &format!("git diff of {} failed", path)))?;
        parse_hunks(&String::from_utf8_lossy(out)).ok_or_else(|| Fault::tool(format!("git diff of {} printed a hunk header it cannot parse", path)))
    }

    pub fn path(&self, rel: &str) -> std::path::PathBuf {
        std::path::Path::new(&self.top).join(rel)
    }
}

fn range(spec: &str) -> Option<(usize, usize)> {
    let (first, n) = match spec.split_once(',') {
        Some((a, b)) => (a.parse().ok()?, b.parse().ok()?),
        None => (spec.parse().ok()?, 1),
    };
    Some((first, first + n))
}

// spec: gate-sdk/SPEC.md §The since-base corpus — a zero-context diff's `@@ -a,b +c,d @@` headers;
// a zero count is an empty range
pub fn parse_hunks(diff: &str) -> Option<Hunks> {
    let mut h = Hunks::default();
    for line in diff.lines().filter(|l| l.starts_with("@@ ")) {
        let mut words = line.split(' ').skip(1);
        let (old, new) = (words.next()?.strip_prefix('-')?, words.next()?.strip_prefix('+')?);
        let (old, new) = (range(old)?, range(new)?);
        if old.1 > old.0 {
            h.removed.push(old);
        }
        if new.1 > new.0 {
            h.added.push(new);
        }
    }
    Some(h)
}

#[cfg(test)]
mod tests {
    use super::*;

    // spec: gate-sdk/SPEC.md §The since-base corpus — a count of zero names no line, an absent
    // count names one
    #[test]
    fn a_hunk_header_reads_as_its_two_ranges() {
        let diff = "diff --git a/x b/x\n--- a/x\n+++ b/x\n@@ -3 +3,2 @@ fn x\n-a\n+b\n+c\n@@ -9,2 +10,0 @@\n-d\n-e\n@@ -20,0 +19 @@\n+f\n";
        let h = parse_hunks(diff).expect("parses");
        assert_eq!(h.removed, [(3, 4), (9, 11)]);
        assert_eq!(h.added, [(3, 5), (19, 20)]);
        assert!(within(&h.added, 4) && !within(&h.added, 5));
        assert!(parse_hunks("@@ -x +1 @@\n").is_none());
    }

    fn git_in(dir: &std::path::Path, args: &[&str]) -> String {
        let mut full = vec!["-C", dir.to_str().expect("a UTF-8 scratch path"), "-c", "user.name=t", "-c", "user.email=t@e.test", "-c", "commit.gpgsign=false"];
        full.extend_from_slice(args);
        let done = proc::run(&programs::GIT, &full).expect("git did not run");
        let out = done.stdout().unwrap_or_else(|| panic!("git {:?}: {:?}", args, done.failure_report()));
        String::from_utf8_lossy(out).trim().to_string()
    }

    // spec: gate-sdk/SPEC.md §The since-base corpus — a head commit's corpus is that commit's diff
    // from the merge base, so an uncommitted edit is not read; with no head it is
    #[test]
    fn a_head_commit_reads_its_own_tree_and_not_the_working_tree() {
        let _knobs = crate::knobenv::lock();
        let dir = crate::scratch::temp(format!("since-base-head-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("cannot make the scratch repo");
        git_in(&dir, &["init", "-q"]);
        std::fs::write(dir.join("a.txt"), "a\n").unwrap();
        std::fs::write(dir.join("b.txt"), "b\n").unwrap();
        git_in(&dir, &["add", "-A"]);
        git_in(&dir, &["commit", "-q", "-m", "base"]);
        let base = git_in(&dir, &["rev-parse", "HEAD"]);
        std::fs::write(dir.join("a.txt"), "a2\n").unwrap();
        git_in(&dir, &["commit", "-q", "-am", "head"]);
        let head = git_in(&dir, &["rev-parse", "HEAD"]);
        std::fs::write(dir.join("b.txt"), "b2\n").unwrap();
        let top = dir.display().to_string();

        let b = resolve_at(top.clone(), Some(&base), Some("HEAD")).expect("resolves");
        assert_eq!(b.head.as_deref(), Some(head.as_str()));
        assert_eq!(b.commit, base);
        assert_eq!(b.changed(&[]).unwrap(), ["a.txt"]);
        assert!(b.files_at_head(".").unwrap().contains(&"b.txt".to_string()));

        let w = resolve_at(top.clone(), Some(&base), None).expect("resolves");
        assert_eq!(w.head, None);
        assert_eq!(w.changed(&[]).unwrap(), ["a.txt", "b.txt"]);

        let e = resolve_at(top.clone(), Some(&base), Some("no-such-rev")).err().expect("a refusal");
        assert_eq!(e.kind, crate::exit::Kind::Refused);
        assert!(e.contains("head 'no-such-rev' names no commit"), "{}", e.message);
        git_in(&dir, &["checkout", "-q", "--orphan", "other"]);
        git_in(&dir, &["commit", "-q", "-m", "unrelated"]);
        let e = resolve_at(top, Some(&base), Some("other")).err().expect("a refusal");
        assert_eq!(e.kind, crate::exit::Kind::Refused);
        assert!(e.contains("shares no merge base with other"), "{}", e.message);
        let _ = std::fs::remove_dir_all(&dir);
    }

    // spec: gate-sdk/SPEC.md §The since-base corpus — a ref git fails to resolve is a tool failure,
    // never a ref that names no commit
    #[test]
    fn a_git_failure_resolving_a_ref_is_no_absent_commit() {
        let dir = crate::scratch::temp(format!("since-base-corrupt-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("cannot make the scratch repo");
        git_in(&dir, &["init", "-q"]);
        git_in(&dir, &["commit", "-q", "--allow-empty", "-m", "base"]);
        let head = git_in(&dir, &["rev-parse", "HEAD"]);
        let top = dir.display().to_string();
        let absent = commit_of(&top, "no-such-rev");
        let object = dir.join(".git/objects").join(&head[..2]).join(&head[2..]);
        let mut perms = std::fs::metadata(&object).expect("a loose commit object").permissions();
        #[allow(clippy::permissions_set_readonly_false)]
        perms.set_readonly(false);
        std::fs::set_permissions(&object, perms).unwrap();
        std::fs::write(&object, "not a zlib stream").unwrap();
        let corrupt = commit_of(&top, "HEAD");
        let _ = std::fs::remove_dir_all(&dir);
        assert_eq!(absent, Ok(None));
        assert_eq!(corrupt.map_err(|f| f.kind), Err(crate::exit::Kind::Tool));
    }
}
