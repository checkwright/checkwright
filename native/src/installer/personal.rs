// spec: installer/SPEC.md §The personal install — the untracked per-clone overlay: the clone's
// exclude file, the block that names every recorded path in it, and the begin marker every verb
// reads as the install's mode
use super::{lock, PERSONAL_BEGIN, PERSONAL_END};
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

// spec: installer/SPEC.md §The personal install — git's own answer for the clone's exclude file,
// kept in the spelling git printed for the report and absolutized for the read and the write
pub struct Exclude {
    pub shown: String,
    pub path: PathBuf,
    pub said: Vec<String>,
}

pub fn exclude(root: &Path) -> Result<Exclude, String> {
    let shown = super::git_capture(root, &["rev-parse", "--git-path", "info/exclude"])?
        .trim()
        .to_string();
    if shown.is_empty() {
        return Err("git named no info/exclude path for this clone".to_string());
    }
    let path = if crate::walk::path_root(&shown).is_some() {
        PathBuf::from(&shown)
    } else {
        root.join(&shown)
    };
    Ok(Exclude { shown, path, said: Vec::new() })
}

// spec: installer/SPEC.md §The personal install — the running worktree's key: none for the main
// worktree, its git directory's path under the common directory for a linked one
pub struct Worktree {
    pub key: Option<String>,
    pub common: PathBuf,
}

pub fn worktree(root: &Path) -> Result<Worktree, String> {
    let said = super::git_capture(root, &["rev-parse", "--absolute-git-dir", "--git-common-dir"])?;
    let mut lines = said.lines().map(str::trim);
    let (Some(git_dir), Some(common)) = (lines.next(), lines.next()) else {
        return Err("git named no git directory and common directory for this worktree".to_string());
    };
    let here = root.to_string_lossy();
    let git_dir = PathBuf::from(crate::walk::abs_against(&here, git_dir));
    let common = PathBuf::from(crate::walk::abs_against(&here, common));
    if crate::emit::hook_launcher::same_dir(&git_dir, &common) {
        return Ok(Worktree { key: None, common });
    }
    let canon = |p: &Path| {
        crate::walk::canonicalize(p)
            .map(|c| crate::walk::cross_arg(crate::walk::strip_extended_prefix(&c)))
            .unwrap_or_else(|| crate::walk::cross_arg(&p.to_string_lossy()))
    };
    let (g, c) = (canon(&git_dir), canon(&common));
    let key = crate::walk::rel_under(&c, &g)
        .map(|k| k.trim_end_matches('/').to_string())
        .filter(|k| !k.is_empty())
        .ok_or_else(|| format!("this worktree's git directory {} lies outside the common directory {}", g, c))?;
    Ok(Worktree { key: Some(key), common })
}

// spec: installer/SPEC.md §The personal install — the bare pair is the main worktree's, a linked
// worktree's carries its key after one space
pub fn markers(key: Option<&str>) -> (String, String) {
    match key {
        None => (PERSONAL_BEGIN.to_string(), PERSONAL_END.to_string()),
        Some(k) => (format!("{} {}", PERSONAL_BEGIN, k), format!("{} {}", PERSONAL_END, k)),
    }
}

// spec: installer/SPEC.md §The personal install — any worktree's block is the mode, read over the
// file's bytes so a line that is not UTF-8 beside it hides nothing
pub fn is_personal(root: &Path) -> bool {
    let keyed = format!("{} ", PERSONAL_BEGIN);
    exclude(root)
        .ok()
        .and_then(|e| crate::fresh::read_captured(&e.path.to_string_lossy()).ok())
        .is_some_and(|t| {
            crate::fresh::file_lines(&t)
                .iter()
                .map(|l| crate::marker::bare(l))
                .any(|l| l == PERSONAL_BEGIN || l.starts_with(&keyed))
        })
}

// spec: installer/SPEC.md §The personal install — one block's disposition, read before any write so
// the dry run and the real run share it
pub enum Reap {
    Own,
    OwnLeft(String),
    Drop(String),
    Left(String, &'static str),
}

impl Reap {
    pub fn changes(&self) -> bool {
        matches!(self, Reap::Own | Reap::Drop(_))
    }

    pub fn line(&self, shown: &str, dry: bool) -> String {
        match (self, dry) {
            (Reap::Own, false) => format!("personal: removed this worktree's exclude block from {}", shown),
            (Reap::Own, true) => format!("personal: would remove this worktree's exclude block from {}", shown),
            (Reap::OwnLeft(p), false) => format!("personal: left this worktree's exclude block in {}: {} still exists", shown, p),
            (Reap::OwnLeft(p), true) => format!("personal: would leave this worktree's exclude block in {}: {} still exists", shown, p),
            (Reap::Drop(k), false) => format!("personal: dropped the exclude block of {}, a worktree git no longer records", k),
            (Reap::Drop(k), true) => format!("personal: would drop the exclude block of {}, a worktree git no longer records", k),
            (Reap::Left(k, why), false) => format!("personal: left the exclude block of {} in {}, {}", k, shown, why),
            (Reap::Left(k, why), true) => format!("personal: would leave the exclude block of {} in {}, {}", k, shown, why),
        }
    }
}

// spec: installer/SPEC.md §The personal install — a keyed block whose key names no directory under
// the common directory is a worktree git no longer records, and goes; one whose end marker is
// missing is named and left
fn plan_gone(e: &Exclude, wt: &Worktree) -> Result<Vec<Reap>, String> {
    let text = crate::fresh::read_captured(&e.path.to_string_lossy())?;
    let lines = crate::fresh::file_lines(&text);
    let keyed = format!("{} ", PERSONAL_BEGIN);
    let mut plan = Vec::new();
    for key in lines
        .iter()
        .filter_map(|l| crate::marker::bare(l).strip_prefix(&keyed))
        .filter(|k| !k.is_empty() && !wt.common.join(k).is_dir())
    {
        let (begin, end) = markers(Some(key));
        plan.push(if !crate::marker::has(&lines, &end) {
            Reap::Left(key.to_string(), "its end marker missing")
        } else if crate::marker::installable(&e.path.to_string_lossy(), &begin, &end).is_err() {
            Reap::Left(key.to_string(), "its markers out of order")
        } else {
            Reap::Drop(key.to_string())
        });
    }
    Ok(plan)
}

fn act(e: &Exclude, wt: &Worktree, plan: &[Reap]) -> Result<(), String> {
    for r in plan {
        let (begin, end) = match r {
            Reap::Own => markers(wt.key.as_deref()),
            Reap::Drop(k) => markers(Some(k)),
            _ => continue,
        };
        crate::marker::uninstall_block(&e.path.to_string_lossy(), &begin, &end)?;
    }
    Ok(())
}

fn prune(e: &Exclude, wt: &Worktree) -> Result<Vec<String>, String> {
    let plan = plan_gone(e, wt)?;
    act(e, wt, &plan)?;
    Ok(plan.iter().map(|r| r.line(&e.shown, false)).collect())
}

// spec: installer/SPEC.md §uninstall — the path a block line names, its anchor, directory slash and
// escapes undone
fn listed(line: &str) -> String {
    let p = line.strip_prefix('/').unwrap_or(line);
    let p = p.strip_suffix('/').unwrap_or(p);
    let mut out = String::with_capacity(p.len());
    let mut chars = p.chars();
    while let Some(c) = chars.next() {
        out.push(if c == '\\' { chars.next().unwrap_or(c) } else { c });
    }
    out
}

// spec: installer/SPEC.md §uninstall — the lock-less reap: this worktree's block when every path
// it lists is absent, then every gone worktree's; `None` where the file holds no personal block
pub fn lockless(root: &Path, dry: bool) -> Result<Option<(Exclude, Vec<Reap>)>, String> {
    if !is_personal(root) {
        return Ok(None);
    }
    check(root)?;
    let e = exclude(root)?;
    let wt = worktree(root)?;
    let text = crate::fresh::read_captured(&e.path.to_string_lossy())?;
    let (begin, end) = markers(wt.key.as_deref());
    let mut plan = Vec::new();
    if crate::marker::has(&crate::fresh::file_lines(&text), &begin) {
        let block = crate::marker::read_block(&text, &begin, &end);
        let mut present = None;
        for p in block.lines().map(crate::marker::bare).filter(|l| !l.is_empty()).map(listed) {
            match std::fs::symlink_metadata(root.join(&p)) {
                Ok(_) => {
                    present = Some(p);
                    break;
                }
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
                Err(e) => return Err(format!("cannot read whether {} is present: {}", p, e)),
            }
        }
        plan.push(match present {
            Some(p) => Reap::OwnLeft(p),
            None => Reap::Own,
        });
    }
    plan.extend(plan_gone(&e, &wt)?);
    if !dry {
        act(&e, &wt, &plan)?;
    }
    Ok(Some((e, plan)))
}

// spec: installer/SPEC.md §The personal install — each of git's pattern metacharacters is escaped,
// so a line matches the one path it names
fn escaped(p: &str) -> String {
    let mut out = String::with_capacity(p.len());
    for c in p.chars() {
        if matches!(c, '\\' | '*' | '?' | '[') {
            out.push('\\');
        }
        out.push(c);
    }
    out
}

// spec: installer/SPEC.md §The personal install — one anchored line per recorded path and the
// manifest, a kit directory the index holds nothing beneath collapsed to one directory line
pub fn body(root: &Path, recorded: &[String], kits: &[String]) -> Result<String, String> {
    let mut paths: Vec<String> = recorded.to_vec();
    paths.push(lock::FILE.to_string());
    let tops: Vec<String> = paths
        .iter()
        .filter_map(|p| p.split_once('/').map(|(c, _)| c.to_string()))
        .filter(|c| kits.contains(c))
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect();
    let listed = super::git_batched(root, &["--literal-pathspecs", "ls-files", "-z"], &tops)?;
    let held: BTreeSet<String> = crate::listing::decode(&listed)
        .map_err(|e| e.text())?
        .into_iter()
        .filter_map(|p| p.split_once('/').map(|(c, _)| c.to_string()))
        .collect();
    let lines: BTreeSet<String> = paths
        .iter()
        .map(|p| match p.split_once('/') {
            Some((top, _)) if tops.iter().any(|t| t == top) && !held.contains(top) => format!("/{}/", escaped(top)),
            _ => format!("/{}", escaped(p)),
        })
        .collect();
    Ok(lines.into_iter().map(|l| l + "\n").collect())
}

// spec: installer/SPEC.md §The personal install — this worktree's block is recomputed whole on
// every write, through the installer writer, into a file and directory made when absent
pub fn write(root: &Path, recorded: &[String], kits: &[String]) -> Result<Exclude, String> {
    let mut e = exclude(root)?;
    let wt = worktree(root)?;
    let text = body(root, recorded, kits)?;
    // spec: gate-sdk/SPEC.md §lib/inject.sh — the target resolves before the directory and the seed
    // are made, so a link that refuses is never followed
    crate::marker::target(&e.path.to_string_lossy())?;
    if let Some(dir) = e.path.parent() {
        std::fs::create_dir_all(dir).map_err(|err| format!("cannot create {}: {}", dir.display(), err))?;
    }
    crate::marker::seed(&e.path, b"").map_err(|err| format!("cannot create {}: {}", e.shown, err))?;
    let (begin, end) = markers(wt.key.as_deref());
    crate::marker::install_block(&e.path.to_string_lossy(), &begin, &end, &text)?;
    e.said = prune(&e, &wt)?;
    Ok(e)
}

// spec: installer/SPEC.md §The personal install — the writer's refusals, of a link and of a begin
// without its end, read over this worktree's pair before the run's first write
pub fn check(root: &Path) -> Result<(), String> {
    let e = exclude(root)?;
    crate::marker::target(&e.path.to_string_lossy())?;
    if !e.path.is_file() {
        return Ok(());
    }
    let (begin, end) = markers(worktree(root)?.key.as_deref());
    crate::marker::installable(&e.path.to_string_lossy(), &begin, &end)
}

// spec: installer/SPEC.md §uninstall — this worktree's block goes with the separator its append wrote
pub fn remove(root: &Path) -> Result<Exclude, String> {
    let mut e = exclude(root)?;
    let wt = worktree(root)?;
    let (begin, end) = markers(wt.key.as_deref());
    crate::marker::uninstall_block(&e.path.to_string_lossy(), &begin, &end)?;
    e.said = prune(&e, &wt)?;
    Ok(e)
}

// spec: installer/SPEC.md §The personal install — the planned paths the index tracks, asked in one
// batched listing
pub fn tracked(root: &Path, planned: &[String]) -> Result<Vec<String>, String> {
    let listed = super::git_batched(root, &["--literal-pathspecs", "ls-files", "-z"], planned)?;
    let mut out = crate::listing::decode(&listed).map_err(|e| e.text())?;
    out.sort();
    out.dedup();
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::programs;

    // spec: installer/SPEC.md §The personal install — a root file, a kit directory with and one
    // without tracked content beneath, and shared directories holding only untracked files
    #[test]
    fn the_block_collapses_only_an_untracked_kit_directory_and_anchors_every_line() {
        let dir = std::env::temp_dir().join(format!("cw-personal-{}", std::process::id()));
        std::fs::remove_dir_all(&dir).ok();
        for d in ["scripts", "docs", "vendored"] {
            std::fs::create_dir_all(dir.join(d)).expect("cannot make the scratch repo");
        }
        let git = |args: &[&str]| {
            let d = dir.to_string_lossy().into_owned();
            let mut argv = vec!["-C", d.as_str()];
            argv.extend_from_slice(args);
            crate::proc::run(&programs::GIT, &argv).expect("git did not spawn");
        };
        git(&["init", "-q"]);
        std::fs::write(dir.join("vendored/own.txt"), "x\n").expect("cannot write the tracked file");
        git(&["add", "vendored/own.txt"]);
        let recorded = vec![
            "gate-sdk/a.sh".to_string(),
            "gate-sdk/b/c.sh".to_string(),
            "vendored/x.sh".to_string(),
            "scripts/gates.list".to_string(),
            "docs/graph.html".to_string(),
            "odd[1]*.md".to_string(),
        ];
        let kits = vec!["gate-sdk".to_string(), "vendored".to_string()];
        let text = body(&dir, &recorded, &kits).expect("the body was not derived");
        assert_eq!(
            text,
            format!(
                "/{}\n/docs/graph.html\n/gate-sdk/\n/odd\\[1]\\*.md\n/scripts/gates.list\n/vendored/x.sh\n",
                lock::FILE
            ),
            "the block's lines"
        );
        let e = write(&dir, &recorded, &kits).expect("the block was not written");
        assert!(is_personal(&dir), "the written block was not read as the mode");
        let ignored = |p: &str| super::super::git_code(&dir, &["check-ignore", "-q", p]) == Some(0);
        assert!(ignored("scripts/gates.list"), "the excluded gates-directory file is not ignored");
        assert!(ignored("gate-sdk/new.sh"), "a file under the collapsed kit root is not ignored");
        assert!(!ignored("scripts/other.sh"), "an untracked project file under the gates directory was hidden");
        assert!(!ignored("docs/other.md"), "an untracked project file under a shared directory was hidden");
        assert!(!ignored("vendored/new.sh"), "a file under a kit directory the index tracks was hidden");
        let mut raw = std::fs::read(&e.path).expect("cannot read the exclude file");
        raw.extend_from_slice(b"/caf\xe9\n");
        std::fs::write(&e.path, &raw).expect("cannot plant a non-UTF-8 line");
        assert!(is_personal(&dir), "a non-UTF-8 line beside the block hid the mode");
        remove(&dir).expect("the block was not removed");
        assert!(!is_personal(&dir), "the removed block was still read as the mode");
        assert!(e.path.is_file());
        assert_eq!(tracked(&dir, &["vendored/own.txt".to_string(), "scripts/gates.list".to_string()]), Ok(vec!["vendored/own.txt".to_string()]));
        std::fs::remove_dir_all(&dir).ok();
    }

    // spec: installer/SPEC.md §The personal install — one block per worktree over a scratch
    // repository with one linked worktree: the key, the bare block adopted, each removal taking its
    // own block, and the prune of a worktree git no longer records
    #[test]
    fn each_worktree_keeps_its_own_block_and_a_gone_worktrees_block_is_pruned() {
        let main = std::env::temp_dir().join(format!("cw-personal-wt-{}", std::process::id()));
        let linked = std::env::temp_dir().join(format!("cw-personal-wt-{}-linked", std::process::id()));
        for d in [&main, &linked] {
            std::fs::remove_dir_all(d).ok();
        }
        std::fs::create_dir_all(&main).expect("cannot make the scratch repo");
        let git = |args: &[&str]| {
            let d = main.to_string_lossy().into_owned();
            let mut argv = vec!["-C", d.as_str(), "-c", "user.name=t", "-c", "user.email=t@example.invalid"];
            argv.extend_from_slice(args);
            crate::proc::run(&programs::GIT, &argv).expect("git did not spawn");
        };
        git(&["init", "-q"]);
        // comment-tier-exempt: auto maintenance stays off, since the seed commit's detached run
        // prunes the worktree admin dir below while it is still half-written
        git(&["config", "maintenance.auto", "false"]);
        git(&["commit", "-q", "--allow-empty", "-m", "seed"]);
        let linked_s = linked.to_string_lossy().into_owned();
        let name = linked.file_name().expect("a named worktree").to_string_lossy().into_owned();
        // spec: gate-sdk/SPEC.md §upgrade-smoke — the linked worktree is laid out by hand, git's
        // own admin-directory shape, since crate source never adds one through git
        let admin = main.join(".git/worktrees").join(&name);
        std::fs::create_dir_all(&admin).expect("cannot make the admin directory");
        std::fs::create_dir_all(&linked).expect("cannot make the linked worktree");
        let head = super::super::git_capture(&main, &["rev-parse", "HEAD"]).expect("no seed commit");
        for (file, body) in [
            ("HEAD", head),
            ("commondir", "../..\n".to_string()),
            ("gitdir", format!("{}/.git\n", linked_s)),
        ] {
            std::fs::write(admin.join(file), body).expect("cannot write the admin directory");
        }
        std::fs::write(linked.join(".git"), format!("gitdir: {}\n", admin.display())).expect("cannot link the worktree");
        let key = format!("worktrees/{}", name);
        assert_eq!(worktree(&main).expect("no main key").key, None, "the main worktree's key");
        assert_eq!(worktree(&linked).expect("no linked key").key, Some(key.clone()), "the linked worktree's key");

        let e = exclude(&main).expect("no exclude file");
        std::fs::create_dir_all(e.path.parent().expect("an info dir")).expect("cannot make info/");
        std::fs::write(&e.path, "").expect("cannot seed the exclude file");
        crate::marker::install_block(&e.path.to_string_lossy(), PERSONAL_BEGIN, PERSONAL_END, "/stale\n")
            .expect("cannot seed a bare block");
        let one = |p: &str| vec![p.to_string()];
        write(&main, &one("main-only.txt"), &[]).expect("the main block was not written");
        let read = || std::fs::read_to_string(&e.path).expect("cannot read the exclude file");
        let bare = read().lines().filter(|l| *l == PERSONAL_BEGIN).count();
        assert_eq!(bare, 1, "the bare block was duplicated rather than replaced");
        assert!(!read().contains("/stale"), "the bare block was not replaced");

        write(&linked, &one("linked-only.txt"), &[]).expect("the linked block was not written");
        let ignored = |at: &Path, p: &str| super::super::git_code(at, &["check-ignore", "-q", p]) == Some(0);
        for at in [&main, &linked] {
            for p in ["main-only.txt", "linked-only.txt", lock::FILE] {
                assert!(ignored(at, p), "{} does not read ignored from {}", p, at.display());
            }
        }
        let main_block = crate::marker::read_block(&read(), PERSONAL_BEGIN, PERSONAL_END);
        remove(&linked).expect("the linked block was not removed");
        assert_eq!(crate::marker::read_block(&read(), PERSONAL_BEGIN, PERSONAL_END), main_block, "the main block moved");
        assert!(ignored(&linked, "main-only.txt"), "the main worktree's path stopped reading ignored");
        assert!(!ignored(&main, "linked-only.txt"), "the removed block's path still reads ignored");
        assert!(is_personal(&linked), "a worktree without its own block lost the mode");

        write(&linked, &one("linked-only.txt"), &[]).expect("the linked block was not rewritten");
        // spec: installer/SPEC.md §The personal install — a CRLF-converted exclude file keeps both
        // blocks: the mode reads, the bare block is replaced, and the live key is not pruned
        std::fs::write(&e.path, read().replace('\n', "\r\n")).expect("cannot convert the exclude file");
        assert!(is_personal(&main), "a CRLF bare block was not read as the mode");
        let said = write(&main, &one("main-only.txt"), &[]).expect("the CRLF main block was not rewritten").said;
        assert!(said.is_empty(), "a live worktree's CRLF block was pruned: {:?}", said);
        assert_eq!(read().matches(PERSONAL_BEGIN).count(), 2, "a CRLF block was duplicated or dropped");
        assert!(ignored(&main, "linked-only.txt"), "the linked block stopped reading ignored");
        git(&["worktree", "remove", "--force", &linked_s]);
        let mut grown = read();
        grown.push_str(&format!("{} worktrees/ghost\n/ghost\n", PERSONAL_BEGIN));
        std::fs::write(&e.path, grown).expect("cannot plant a half-open block");
        let said = write(&main, &one("main-only.txt"), &[]).expect("the main block was not rewritten").said;
        assert_eq!(
            said,
            vec![
                format!("personal: dropped the exclude block of {}, a worktree git no longer records", key),
                format!("personal: left the exclude block of worktrees/ghost in {}, its end marker missing", e.shown),
            ],
            "the prune's report"
        );
        assert!(!read().contains(&key), "the gone worktree's block was not pruned");
        // spec: installer/SPEC.md §The personal install — a stray end ahead of a gone worktree's
        // begin is named and left, never pruned through to the end of the file
        let stray = format!("{} worktrees/stray\n{} worktrees/stray\n/stray\n{} worktrees/stray\n", PERSONAL_END, PERSONAL_BEGIN, PERSONAL_END);
        let mut grown = read();
        grown.push_str(&stray);
        std::fs::write(&e.path, grown).expect("cannot plant an out-of-order block");
        let said = write(&main, &one("main-only.txt"), &[]).expect("the main block was not rewritten").said;
        assert_eq!(
            said.last(),
            Some(&format!("personal: left the exclude block of worktrees/stray in {}, its markers out of order", e.shown)),
            "the prune's report: {:?}",
            said
        );
        assert!(read().ends_with(&stray), "the out-of-order block was rewritten");
        std::fs::remove_dir_all(&main).ok();
    }

    // spec: installer/SPEC.md §uninstall — the lock-less reap over the main block and two keyed
    // blocks, one live and one gone: a listed path still present leaves this worktree's block, the
    // gone block alone is dropped, the dry run writes nothing, and the live block is never touched
    #[test]
    fn a_lockless_reap_drops_gone_blocks_and_leaves_a_block_over_a_present_path() {
        #[cfg(not(windows))]
        const KEPT: (&str, &str) = ("odd[1]*.md", "/odd\\[1]\\*.md");
        #[cfg(windows)]
        const KEPT: (&str, &str) = ("odd[1].md", "/odd\\[1].md");
        let dir = std::env::temp_dir().join(format!("cw-personal-reap-{}", std::process::id()));
        std::fs::remove_dir_all(&dir).ok();
        std::fs::create_dir_all(&dir).expect("cannot make the scratch repo");
        crate::proc::run(&programs::GIT, &["-C", &dir.to_string_lossy(), "init", "-q"]).expect("git did not spawn");
        let e = exclude(&dir).expect("no exclude file");
        std::fs::create_dir_all(e.path.parent().expect("an info dir")).expect("cannot make info/");
        std::fs::create_dir_all(dir.join(".git/worktrees/live")).expect("cannot make the live admin dir");
        let keyed = |k: &str, body: &str| format!("{b} {k}\n{body}{e} {k}\n", b = PERSONAL_BEGIN, e = PERSONAL_END);
        let seeded = format!(
            "{}\n/{}\n{}\n{}\n{}{}",
            PERSONAL_BEGIN,
            lock::FILE,
            KEPT.1,
            PERSONAL_END,
            keyed("worktrees/live", "/x\n"),
            keyed("worktrees/gone", "/y\n")
        );
        std::fs::write(&e.path, &seeded).expect("cannot seed the exclude file");
        std::fs::write(dir.join(KEPT.0), "kept\n").expect("cannot write the kept file");
        let read = || std::fs::read_to_string(&e.path).expect("cannot read the exclude file");
        let lines = |dry: bool| {
            let (e, plan) = lockless(&dir, dry).expect("the reap failed").expect("no personal block read");
            plan.iter().map(|r| r.line(&e.shown, dry)).collect::<Vec<_>>()
        };
        let left = format!("personal: left this worktree's exclude block in {}: {} still exists", e.shown, KEPT.0);
        let dropped = "personal: dropped the exclude block of worktrees/gone, a worktree git no longer records";
        assert_eq!(
            lines(true),
            vec![left.replacen("left", "would leave", 1), dropped.replacen("dropped", "would drop", 1)],
            "the dry run's plan"
        );
        assert_eq!(read(), seeded, "the dry run wrote");
        assert_eq!(lines(false), vec![left, dropped.to_string()], "the reap's report");
        assert!(!read().contains("worktrees/gone"), "the gone worktree's block was not dropped");
        assert!(read().starts_with(&format!("{}\n", PERSONAL_BEGIN)), "the block over a present path moved");
        std::fs::remove_file(dir.join(KEPT.0)).expect("cannot delete the kept file");
        assert_eq!(lines(false), vec![format!("personal: removed this worktree's exclude block from {}", e.shown)]);
        assert_eq!(read().trim_end(), keyed("worktrees/live", "/x\n").trim_end(), "the live worktree's block was touched");
        assert!(lines(false).is_empty(), "a live worktree's block alone was reaped");
        std::fs::remove_dir_all(&dir).ok();
    }

    // spec: installer/SPEC.md §uninstall — a listed path whose read fails other than not-found
    // refuses the reap naming it, and the block stays
    #[cfg(unix)]
    #[test]
    fn a_lockless_reap_refuses_over_an_unreadable_listed_path() {
        use std::os::unix::fs::PermissionsExt;
        let dir = std::env::temp_dir().join(format!("cw-personal-unreadable-{}", std::process::id()));
        std::fs::remove_dir_all(&dir).ok();
        std::fs::create_dir_all(dir.join("locked")).expect("cannot make the scratch repo");
        crate::proc::run(&programs::GIT, &["-C", &dir.to_string_lossy(), "init", "-q"]).expect("git did not spawn");
        let e = exclude(&dir).expect("no exclude file");
        std::fs::create_dir_all(e.path.parent().expect("an info dir")).expect("cannot make info/");
        let seeded = format!("{}\n/locked/gates.list\n{}\n", PERSONAL_BEGIN, PERSONAL_END);
        std::fs::write(&e.path, &seeded).expect("cannot seed the exclude file");
        std::fs::write(dir.join("locked/gates.list"), "kept\n").expect("cannot write the listed file");
        std::fs::set_permissions(dir.join("locked"), std::fs::Permissions::from_mode(0o000)).expect("cannot lock the directory");
        let privileged = std::fs::symlink_metadata(dir.join("locked/gates.list")).is_ok();
        let got = lockless(&dir, false).map(|r| r.map(|(_, plan)| plan.len()));
        std::fs::set_permissions(dir.join("locked"), std::fs::Permissions::from_mode(0o755)).expect("cannot unlock the directory");
        if !privileged {
            let err = got.expect_err("an unreadable listed path read as absent");
            assert!(err.contains("locked/gates.list"), "the refusal names no path: {}", err);
            assert_eq!(std::fs::read_to_string(&e.path).expect("cannot read the exclude file"), seeded, "the block moved");
        }
        std::fs::remove_dir_all(&dir).ok();
    }

    // spec: gate-sdk/SPEC.md §lib/inject.sh — an exclude-file link to an absent path outside the
    // repository refuses at the check and at the write, and the seed never creates the external file
    #[cfg(unix)]
    #[test]
    fn an_escaping_exclude_link_refuses_before_the_seed() {
        let dir = std::env::temp_dir().join(format!("cw-personal-seed-{}", std::process::id()));
        std::fs::remove_dir_all(&dir).ok();
        let repo = dir.join("repo");
        std::fs::create_dir_all(&repo).expect("cannot make the scratch repo");
        crate::proc::run(&programs::GIT, &["-C", &repo.to_string_lossy(), "init", "-q"]).expect("git did not spawn");
        let e = exclude(&repo).expect("no exclude file");
        std::fs::create_dir_all(e.path.parent().expect("an info dir")).expect("cannot make info/");
        std::fs::remove_file(&e.path).ok();
        std::os::unix::fs::symlink(dir.join("outside"), &e.path).expect("cannot link");
        let checked = check(&repo);
        let wrote = write(&repo, &["x.txt".to_string()], &[]).map(|_| ());
        let outside = dir.join("outside").exists();
        std::fs::remove_dir_all(&dir).ok();
        for (name, got) in [("check", checked), ("write", wrote)] {
            assert!(got.is_err_and(|m| m.contains("refusing to write through it")), "{} did not refuse the escaping link", name);
        }
        assert!(!outside, "the seed created the file outside the repository");
    }
}
