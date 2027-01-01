// spec: installer/SPEC.md §uninstall — reverses an install against the roster init recorded and
// nothing else: an entry still at what init wrote is removed, one edited since is kept and
// reported, and the manifest is narrowed over the survivors rather than deleted.
use super::{lock, refuse, Refusal};
use crate::exit;
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

pub(super) const USAGE: &[&str] = &[
    "usage: checkwright uninstall [--dry-run] [--force] [--no-commit] [--user]",
    "",
    "Removes the files init recorded in checkwright.lock and commits the removal.",
    "Nothing outside that roster is touched. A file of yours, edited since init",
    "wrote it or there before init wrote into it, is kept and reported, except the",
    "gate binary, which is never yours; --force removes it anyway.",
    "With no checkwright.lock, it removes a personal install's exclude lines once no path they list remains.",
];

pub(super) struct Flags {
    dry: bool,
    force: bool,
    commit: bool,
}

pub(super) fn parse(args: &[String]) -> Result<Option<Flags>, Refusal> {
    let mut f = Flags {
        dry: false,
        force: false,
        commit: true,
    };
    for a in args {
        match a.as_str() {
            "--dry-run" => f.dry = true,
            "--force" => f.force = true,
            "--no-commit" => f.commit = false,
            "-h" | "--help" => {
                for line in USAGE {
                    println!("{}", line);
                }
                return Ok(None);
            }
            other => return Err(refuse(format!("unknown argument: {}", other), "", exit::USAGE)),
        }
    }
    Ok(Some(f))
}

pub fn run(args: &[String]) -> i32 {
    if super::user::routes(args) {
        return super::user::run("uninstall", args);
    }
    super::finish(
        "uninstall",
        parse(args).and_then(|f| match f {
            None => Ok(0),
            Some(f) => remove(&f),
        }),
    )
}

// spec: installer/SPEC.md §uninstall — the plan groups by top-level directory, so a large removal
// reads as a shape rather than as a wall of paths.
fn by_top_dir(paths: &[String]) -> Vec<String> {
    let mut keys: Vec<String> = paths
        .iter()
        .map(|p| match p.split_once('/') {
            // path-dialect-exempt: a printed grouping key for the removal plan's per-directory
            // rollup, compared only against another key and never against a path
            Some((top, _)) => format!("{}/", top),
            None => p.clone(),
        })
        .collect();
    keys.sort();
    let mut out = Vec::new();
    let mut i = 0;
    while i < keys.len() {
        let k = &keys[i];
        let n = keys[i..].iter().take_while(|x| *x == k).count();
        out.push(format!("  {:<32} {} file(s)", k, n));
        i += n;
    }
    out
}

type Row = (String, String, Option<String>);

// spec: installer/SPEC.md §uninstall — a matching hash is init's to remove, a differing one yours
// to keep, a path off the tree a no-op, the gate binary's row removed whatever its hash, and a row
// judged by what the file holds disposed of by that judgment
fn partition(
    rows: Vec<Row>,
    artifact: Option<&str>,
    judged: &BTreeMap<String, bool>,
    force: bool,
) -> (Vec<String>, Vec<(String, String)>, Vec<String>) {
    let (mut remove, mut keep, mut gone) = (Vec::new(), Vec::new(), Vec::new());
    for (p, h, now) in rows {
        let Some(now) = now else {
            gone.push(p);
            continue;
        };
        let ours = judged.get(&p).copied().unwrap_or(now == h);
        if force || ours || artifact == Some(p.as_str()) {
            remove.push(p);
        } else {
            keep.push((p, h));
        }
    }
    (remove, keep, gone)
}

// spec: installer/SPEC.md §uninstall — the file is init's own creation where its block taken back
// leaves init's seed and nothing else; a link is the consumer's, whatever it names
fn seeded_alone(root: &Path, rel: &str, text: &[u8]) -> bool {
    let linked = std::fs::symlink_metadata(root.join(rel)).is_ok_and(|m| m.file_type().is_symlink());
    let left = crate::doctrine::before_block(rel, text).ok().flatten();
    !linked && left.is_some_and(|l| String::from_utf8_lossy(&l).replace("\r\n", "\n") == super::init::agent_seed(rel))
}

struct Judged {
    ours: BTreeMap<String, bool>,
    trims: Vec<String>,
}

// spec: installer/SPEC.md §uninstall — a file init writes into where one already stands is judged by
// what it holds, its recorded hash covering the consumer's text as well as init's. A kit directory
// is init's whole, and its fixtures carry the same markers.
fn judge(root: &Path, present: &[&str], kits: &[String], seam: &str, recipe: &[String]) -> Judged {
    let vendored = |p: &str| {
        p.split_once('/')
            .is_some_and(|(top, _)| top == super::init::DOCTRINE_KIT || kits.iter().any(|k| k == top))
    };
    let mut j = Judged { ours: BTreeMap::new(), trims: Vec::new() };
    for rel in present.iter().filter(|p| !vendored(p)) {
        let text = std::fs::read(root.join(rel)).unwrap_or_default();
        if *rel == seam {
            if crate::install::seam_holds_others(&String::from_utf8_lossy(&text), recipe) {
                j.ours.insert(rel.to_string(), false);
            }
            continue;
        }
        if crate::doctrine::opens_block(&text) {
            let ours = seeded_alone(root, rel, &text);
            j.ours.insert(rel.to_string(), ours);
            if !ours {
                j.trims.push(rel.to_string());
            }
        }
    }
    j
}

// spec: installer/SPEC.md §uninstall — a directory of this account's own, or one no account may
// write, whose mode denies the removal of an entry; the super-user writes past a mode, and a host
// without modes denies nothing here
#[cfg(unix)]
fn denies_removal(dir: &Path, account: u32) -> bool {
    use std::os::unix::fs::MetadataExt;
    let Ok(m) = std::fs::metadata(dir) else { return false };
    account != 0 && ((m.uid() == account && m.mode() & 0o300 != 0o300) || m.mode() & 0o222 == 0)
}

#[cfg(not(unix))]
fn denies_removal(_: &Path, _: u32) -> bool {
    false
}

// spec: installer/SPEC.md §uninstall — the refusals of the removal's own steps, read before its first
// deletion: each file the block is trimmed out of, then each directory an entry leaves or is
// rewritten in
fn preflight(root: &Path, trims: &[String], leaving: &[String], also: Vec<PathBuf>) -> Result<(), Refusal> {
    let mut dirs: BTreeSet<PathBuf> = also.into_iter().collect();
    for p in trims {
        let at = crate::walk::onto(root, p).to_string_lossy().into_owned();
        crate::doctrine::removable(&at).map_err(|e| {
            refuse(
                format!("the doctrine block could not be trimmed out of {}: {}", p, e),
                format!(
                    "nothing was removed. In {}, close the block with its end line, `{}`, or delete the block and its markers yourself; where that path is a link, point it at a file inside this repository. Then re-run.",
                    p,
                    crate::doctrine::END
                ),
                exit::INPUT,
            )
        })?;
        dirs.extend(crate::marker::target(&at).ok().and_then(|t| t.parent().map(Path::to_path_buf)));
    }
    dirs.extend(leaving.iter().filter_map(|p| root.join(p).parent().map(Path::to_path_buf)));
    writable(&dirs)
}

fn writable(dirs: &BTreeSet<PathBuf>) -> Result<(), Refusal> {
    let account = crate::proc::owner();
    match dirs.iter().find(|d| denies_removal(d, account)) {
        None => Ok(()),
        Some(d) => Err(refuse(
            format!("{} does not let this account remove or replace a file in it", d.display()),
            "nothing was removed. Make that directory writable, then re-run.",
            exit::TOOL,
        )),
    }
}

fn residual(keep: &[(String, String)]) -> String {
    let mut e = lock::Emit::new();
    for (p, h) in keep {
        e = e.file(p, h);
    }
    e.render()
}

fn remove(f: &Flags) -> Result<i32, Refusal> {
    // spec: installer/SPEC.md §init — every precondition refuses rather than warns and all of
    // them are checked before anything is removed, for init's own reason: a partial removal is the
    // outcome none of them may produce.
    let root = super::required_root(
        "uninstall stages and commits the removal the same way init committed the install, so it needs the repository it is reversing.",
    )?;
    let lock_path = lock::path(&root);
    if !lock_path.is_file() {
        let lockless = || {
            refuse(
                format!("no {} at {}", lock::FILE, root.display()),
                "init is the verb that makes an install, and the manifest it writes is the only record of which files are this installer's to remove. Without one there is nothing here to reverse.",
                exit::REFUSED,
            )
        };
        return match reap(&root, f.dry, &mut std::io::stdout())? {
            Some(true) => Ok(0),
            _ => Err(lockless()),
        };
    }
    let manifest = lock::Manifest::read(&lock_path)
        .filter(lock::Manifest::schema_ok)
        .ok_or_else(|| {
            refuse(
                format!("{} carries a schema this build does not know", lock::FILE),
                "this manifest was written by a different Checkwright release. Upgrade the installer rather than letting it guess at a shape it was not built for.",
                exit::INPUT,
            )
        })?;

    // spec: installer/SPEC.md §init — the clean-worktree precondition is init's, on the same
    // terms: one commit is made, and a dirty tree would fold your work into it; --no-commit is the
    // same valve, and a personal install, which commits nothing, waives it
    let personal = super::personal::is_personal(&root);
    if !f.dry && f.commit && !personal {
        let dirty = super::git_capture(&root, &["status", "--porcelain"]).unwrap_or_default();
        if !dirty.trim().is_empty() {
            return Err(refuse(
                "the worktree is not clean",
                "uninstall makes one commit, and a dirty tree would fold your work into it — so a reviewer's diff would no longer be the whole of what was removed. Commit or stash first, or pass --no-commit to stage the removal yourself.",
                1,
            ));
        }
        super::identity_or_refuse(&mut std::io::stderr(), &root, "the removal")?;
    }
    // spec: installer/SPEC.md §uninstall — the block step's half-open refusal, read before the
    // first removal
    if personal {
        super::personal::check(&root).map_err(|e| {
            refuse(
                format!("could not remove the personal install's exclude block: {}", e),
                "nothing was removed. Restore this worktree's end marker in the exclude file, or delete its begin line, or point a link at the exclude file to a file inside this repository, then re-run.",
                exit::INPUT,
            )
        })?;
    }

    let profile = manifest.field("profile");
    let version = manifest.field("version");
    let kits: Vec<String> = manifest
        .field("kits")
        .split_whitespace()
        .map(String::from)
        .collect();

    let entries: Vec<(String, String, bool)> = manifest
        .files()
        .into_iter()
        .map(|(p, h)| {
            let present = root.join(&p).is_file();
            (p, h, present)
        })
        .collect();
    let roster: BTreeSet<String> = entries.iter().map(|e| e.0.clone()).collect();
    let seam = manifest.own_file(&format!("{}/{}", super::gates_dir()?, super::payload_recipe::PLACEMENT_SEAM));
    let Judged { ours, mut trims } = if f.force {
        Judged { ours: BTreeMap::new(), trims: Vec::new() }
    } else {
        // spec: installer/SPEC.md §uninstall — the recorded recipes' lines read off the running
        // payload; one it cannot resolve leaves its line the consumer's, so the file is kept
        let names: Vec<String> = manifest.field("recipes").split_whitespace().map(String::from).collect();
        let recipes = super::package("uninstall reads the recorded recipes")
            .and_then(|pkg| super::payload_recipe::resolve(&pkg.root, &names))
            .unwrap_or_default();
        let there: Vec<&str> = entries.iter().filter(|e| e.2).map(|e| e.0.as_str()).collect();
        judge(&root, &there, &kits, &seam, &super::payload_recipe::lines_for(&recipes, super::payload_recipe::PLACEMENT_SEAM))
    };
    let present: Vec<_> = if f.force {
        Vec::new()
    } else {
        entries
            .iter()
            .filter(|e| e.2)
            .map(|e| root.join(&e.0))
            .collect()
    };
    let mut hashes = lock::hash_all(&present).into_iter();
    let rows: Vec<Row> = entries
        .into_iter()
        .map(|(p, h, present)| {
            let now = match (present, f.force) {
                (false, _) => None,
                (true, true) => Some(String::new()),
                (true, false) => Some(hashes.next().unwrap_or_default()),
            };
            (p, h, now)
        })
        .collect();
    let artifact = if manifest.artifact().0.is_empty() {
        None
    } else {
        super::seam_binary(&root, &seam)
    };
    let (remove_set, keep, gone) = partition(rows, artifact.as_deref(), &ours, f.force);
    // spec: installer/SPEC.md §The binary mode — no row of `files` names the untracked binary, so its
    // directory goes by the mode the lock records
    let bin_dir = format!("{}/{}", super::gates_dir()?, super::init::BIN_DIR);
    let bin_dir = Some(bin_dir).filter(|d| manifest.field("binary") == super::init::UNTRACKED && root.join(d).is_dir());

    // spec: installer/SPEC.md §uninstall — a kept file still owes the doctrine block a removal: that
    // block is prose you did not write, pointing at a doctrine file this verb just removed.
    // spec: installer/SPEC.md §uninstall — under the doctrine-reference install the agent file is no
    // row, so the profile name, not the roster, says init wrote its block
    let reference = profile == super::profile::DOCTRINE_REFERENCE;
    let agent = if reference { super::agent_file(&root)? } else { super::agent_file(&root).unwrap_or_default() };
    // spec: installer/SPEC.md §init — an agent file the project ignores holds no row, so its block says it
    let blocked = kits.iter().any(|k| k == super::init::DOCTRINE_KIT)
        && std::fs::read(root.join(&agent)).is_ok_and(|t| crate::doctrine::opens_block(&t));
    let unrostered = (reference || blocked) && !roster.contains(&agent) && root.join(&agent).is_file();
    if unrostered {
        trims.push(agent);
    }

    // spec: installer/SPEC.md §uninstall — the placed hooks directory is this tool's own and is
    // removed; the opt-in is reported, not rewritten, git config being outside the ownership roster
    // spec: installer/SPEC.md §uninstall — a common directory or `core.hooksPath` git spells outside
    // UTF-8 refuses here, before the first removal
    let unspelled = |cause: String| {
        refuse(
            cause.lines().next().unwrap_or_default().to_string(),
            "nothing was removed. Rename the directory to a UTF-8 name, or point core.hooksPath at a directory whose path is UTF-8, then re-run.",
            exit::REFUSED,
        )
    };
    let root_s = root.to_string_lossy();
    let hooks_dir = crate::emit::hook_launcher::hooks_dir(&root_s).map_err(unspelled)?.filter(|d| d.is_dir());
    let hooks_line = hooks_line(&root_s, hooks_dir.as_deref()).map_err(unspelled)?;
    let pointer = hooks_dir.as_deref().and_then(|d| pointer_line(&root_s, d));
    let held = hooks_dir.as_deref().and_then(|d| Some(kept_hooks(&other_install(&root)?, d, &hooks_line)));
    let (hooks_dir, hooks_line, pointer) = if held.is_some() { (None, None, None) } else { (hooks_dir, hooks_line, pointer) };

    // spec: installer/SPEC.md §uninstall — a run with nothing to remove says so and exits 0: the
    // install is still there, so narrowing the manifest here would disown an install that has not
    // ended.
    if remove_set.is_empty() && !unrostered {
        println!(
            "UNINSTALL: nothing to remove — of {} recorded file(s), {} are yours, edited since init wrote them or there before it, and {} are already gone.",
            keep.len() + gone.len(),
            keep.len(),
            gone.len()
        );
        if !keep.is_empty() {
            println!("  help: they are yours, so uninstall leaves them. Pass --force to remove them anyway.");
        }
        return Ok(0);
    }

    let mut also = vec![root.clone()];
    if let Some(d) = &bin_dir {
        also.extend([root.join(d), root.join(super::gates_dir()?)]);
    }
    if personal {
        also.extend(super::personal::exclude(&root).ok().and_then(|e| e.path.parent().map(Path::to_path_buf)));
    }
    preflight(&root, &trims, &remove_set, also)?;

    // spec: installer/SPEC.md §uninstall — a file you added inside a vendored directory is not on
    // the roster, so it is never removed; the plan names it because a directory left behind holding
    // only your own files is a surprise worth spending a line on before the run rather than after.
    let mut added: Vec<String> = Vec::new();
    for kit in &kits {
        if !root.join(kit).is_dir() {
            continue;
        }
        let found = super::files_under(&root.join(kit)).map_err(|e| refuse(e, "", exit::INPUT))?;
        added.extend(
            found
                .into_iter()
                .map(|p| format!("{}/{}", kit, p))
                .filter(|p| !roster.contains(p)),
        );
    }

    if f.dry {
        println!(
            "checkwright uninstall --dry-run (profile: {}, version: {})\n",
            profile, version
        );
        if !remove_set.is_empty() {
            println!("would remove {} file(s):", remove_set.len());
            for l in by_top_dir(&remove_set) {
                println!("{}", l);
            }
            println!("would then remove every directory those files empty.");
        }
        if let Some(d) = &bin_dir {
            println!("would remove {}, the untracked gate binary's directory.", d);
        }
        if !keep.is_empty() {
            println!(
                "\nwould keep {} file(s) that are yours, edited since init wrote them or there before it (--force to remove them anyway):",
                keep.len()
            );
            for (p, _) in &keep {
                println!("  {}", p);
            }
        }
        if !gone.is_empty() {
            println!(
                "\n{} recorded file(s) are already off the tree — nothing to do for them.",
                gone.len()
            );
        }
        if !added.is_empty() {
            println!(
                "\nwould leave {} file(s) you added inside a vendored directory:",
                added.len()
            );
            for p in &added {
                println!("  {}", p);
            }
        }
        for p in &trims {
            println!(
                "\nwould trim the doctrine block out of {}, which is being kept, and leave the rest of it alone.",
                p
            );
        }
        if keep.is_empty() {
            println!(
                "\nwould delete {} — nothing recorded would survive.",
                lock::FILE
            );
        } else {
            println!(
                "\nwould rewrite {} over the {} kept file(s), at the hashes init recorded:",
                lock::FILE,
                keep.len()
            );
            print!("{}", residual(&keep));
        }
        if crate::emit::update_notice::cache_path(&root).is_some_and(|c| c.is_file()) {
            println!(
                "\nwould delete the update check's cache, {} in this clone's git directory.",
                crate::emit::update_notice::CACHE_FILE
            );
        }
        if let Some(l) = &held {
            println!("\nwould keep {}", l);
        }
        if hooks_dir.is_some() {
            println!("\nwould remove the placed git hooks, {} in this clone's git directory.", crate::emit::hook_launcher::DIR);
        }
        match &hooks_line {
            Some(Ok(l)) => println!("\nwould print this for you to run yourself:\n  {}", l),
            Some(Err(cause)) => println!("\nwould report: {}", unknown_prior(cause)),
            None => {}
        }
        if let Some(l) = &pointer {
            println!("\nwould report: {}", l);
        }
        if personal {
            let shown = super::personal::exclude(&root).map(|e| e.shown).unwrap_or_default();
            if keep.is_empty() {
                println!("\nwould remove the personal install's block from {}.", shown);
            } else {
                println!(
                    "\nwould rewrite the personal install's block in {} over the {} kept file(s) and {}.",
                    shown,
                    keep.len(),
                    lock::FILE
                );
            }
        }
        println!("\nDRY RUN: nothing was written.");
        return Ok(0);
    }

    // spec: installer/SPEC.md §uninstall — the staged set is the removals and the manifest
    // disposition, never a kept file: staging one left for the adopter is the defect init's
    // written-set/roster split exists to prevent, and it stays one when the write is a removal.
    // spec: installer/SPEC.md §uninstall — the read is the index's, so its answer before the first
    // deletion is the one after it, and a failed one refuses with every file in place
    let mut stage: Vec<String> = Vec::new();
    let mut tracked_lock = false;
    if !personal {
        let unread = |why: &str| {
            refuse(
                format!("could not read which of the files to remove this repository tracks{}", why),
                "nothing was removed. The removal is committed by those paths, so make `git ls-files` work here, then re-run.",
                1,
            )
        };
        let listed = super::git_batched(&root, &["ls-files", "-z"], &remove_set).map_err(|_| unread(""))?;
        stage = crate::listing::decode(&listed).map_err(|e| unread(&format!(" — {}", e.text())))?;
        tracked_lock = super::git_code(&root, &["ls-files", "--error-unmatch", "--", lock::FILE]) == Some(0);
        index_free(&root)?;
    }

    for p in &remove_set {
        std::fs::remove_file(root.join(p))
            .map_err(|e| refuse(format!("could not remove {}: {}", p, e), "", exit::TOOL))?;
    }
    if let Some(d) = &bin_dir {
        std::fs::remove_dir_all(root.join(d)).map_err(|e| refuse(format!("could not remove {}: {}", d, e), "", exit::TOOL))?;
    }

    // spec: installer/SPEC.md §uninstall — pruning is bottom-up and only ever removes a directory
    // that is now empty: uninstall removes files it owns, never directories it merely emptied
    // around, so one left holding anything at all is left alone.
    let mut dirs: BTreeSet<String> = BTreeSet::new();
    for p in &remove_set {
        let mut d = p.as_str();
        while let Some((parent, _)) = d.rsplit_once('/') {
            dirs.insert(parent.to_string());
            d = parent;
        }
    }
    for d in dirs.iter().rev() {
        let _ = std::fs::remove_dir(root.join(d));
    }

    for p in &trims {
        // spec: doctrine-kit/SPEC.md §install-doctrine — the trim runs through the kit's own
        // installer, which after the relocation is this binary's own doctrine module, so the marker
        // strings keep their one writer and the removal works once the vendored kit is gone.
        crate::doctrine::remove(&crate::walk::onto(&root, p).to_string_lossy())
            .map_err(|e| refuse(
                format!("the doctrine block could not be trimmed out of {}: {}", p, e),
                "",
                exit::INPUT,
            ))?;
    }

    // spec: installer/SPEC.md §uninstall — either disposition leaves no `version`, so the update
    // notice's cache answers nothing here any more and is reclaimed; a sibling worktree's install
    // that shared it probes once to rewrite it
    if let Some(left) = crate::emit::update_notice::cache_path(&root).and_then(|c| reclaim_cache(&c)) {
        println!("\n{}", left);
    }
    if let Some(l) = &held {
        println!("\nkept {}", l);
    }
    if let Some(d) = &hooks_dir {
        match std::fs::remove_dir_all(d) {
            Ok(()) => {
                println!("\nremoved the placed git hooks, {} in this clone's git directory.", crate::emit::hook_launcher::DIR);
                if let Some(l) = &pointer {
                    println!("{}", l);
                }
            }
            Err(e) => println!("\nthe placed git hooks at {} could not be removed ({}) — delete that directory yourself.", d.display(), e),
        }
    }
    // spec: installer/SPEC.md §uninstall — the chain record is gone with the directory, so every exit
    // from here, a refusal included, reports the line read before it
    let outcome = (|| -> Result<i32, Refusal> {
        if keep.is_empty() {
            std::fs::remove_file(&lock_path)
                .map_err(|e| refuse(format!("could not remove {}: {}", lock::FILE, e), "", exit::TOOL))?;
        } else {
            crate::install::write_atomically(&lock_path, residual(&keep).as_bytes()).map_err(|e| {
                refuse(
                    format!("could not rewrite {} over the kept file(s): {}", lock::FILE, e),
                    "",
                    exit::TOOL,
                )
            })?;
        }

        // spec: installer/SPEC.md §The personal install — nothing was tracked, so nothing is staged or
        // committed; the block goes last, or is rewritten over what was kept so a protected path stays
        // excluded
        if personal {
            let kept: Vec<String> = keep.iter().map(|(p, _)| p.clone()).collect();
            let done = if kept.is_empty() {
                super::personal::remove(&root).map(|e| (format!("removed the personal install's block from {}", e.shown), e.said))
            } else {
                super::personal::write(&root, &kept, &kits).map(|e| {
                    (format!("rewrote the personal install's block in {} over the {} kept file(s)", e.shown, kept.len()), e.said)
                })
            };
            let (done, said) = done.map_err(|e| refuse(format!("the personal install's exclude block could not be updated: {}", e), "", exit::TOOL))?;
            for line in &said {
                println!("{}", line);
            }
            report_kept(&keep);
            for p in &trims {
                println!("\ntrimmed the doctrine block out of {}, which is being kept.", p);
            }
            println!("\n{}.", done);
            println!(
                "\nUNINSTALL: removed {} file(s), none of which this repository was tracking — nothing to commit.",
                remove_set.len()
            );
            return Ok(0);
        }

        if lock_path.is_file() || tracked_lock {
            stage.push(lock::FILE.to_string());
        }
        if !stage.is_empty() {
            super::stage_own(&root, &stage)
                .map_err(|e| refuse(format!("could not stage the removal: {}", e), "", exit::TOOL))?;
        }

        report_kept(&keep);
        for p in &trims {
            println!(
                "\ntrimmed the doctrine block out of {} and left the change unstaged — the rest of that file is yours to review.",
                p
            );
        }

        if super::git_code(&root, &["diff", "--cached", "--quiet"]) == Some(0) {
            println!(
                "\nUNINSTALL: removed {} file(s), none of which this repository was tracking — nothing to commit.",
                remove_set.len()
            );
        } else if f.commit {
            let message = format!("chore: remove Checkwright kits ({}, v{})", profile, version);
            super::commit_or_refuse(
                &root,
                &message,
                &super::Failed {
                    plain: "the commit failed — the removal is staged; commit it yourself to finish",
                    staged: "the removal is staged",
                    judged: "this removal stages",
                    valve: "",
                    kits: &kits,
                },
            )?;
            println!(
                "\nUNINSTALL: removed {} file(s), kept {}, and committed the removal.",
                remove_set.len(),
                keep.len()
            );
        } else {
            println!(
                "\nUNINSTALL: removed {} file(s), kept {} and staged the removal — --no-commit, so the commit is yours.",
                remove_set.len(),
                keep.len()
            );
        }

        Ok(0)
    })();
    report_hooks_line(&hooks_line);
    outcome
}

// spec: installer/SPEC.md §uninstall — an index another git process holds, or left held, refuses the
// staging, so it is read before the first deletion
fn index_free(root: &Path) -> Result<(), Refusal> {
    let shown = super::git_capture(root, &["rev-parse", "--git-path", "index.lock"]).unwrap_or_default();
    let shown = shown.trim();
    if shown.is_empty() {
        return Ok(());
    }
    let held = crate::walk::onto(root, shown);
    if !held.exists() {
        return writable(&held.parent().map(Path::to_path_buf).into_iter().collect());
    }
    Err(refuse(
        format!("git's index is locked: {} exists", shown),
        "nothing was removed. Let the git process holding it finish, or delete that file where none is running, then re-run.",
        exit::TOOL,
    ))
}

// spec: installer/SPEC.md §uninstall — with no lock, the personal blocks alone: `Some(true)` where a
// block was removed or dropped, every other outcome leaving the lock-less refusal to stand
fn reap(root: &std::path::Path, dry: bool, out: &mut dyn std::io::Write) -> Result<Option<bool>, Refusal> {
    let Some((e, plan)) = super::personal::lockless(root, dry).map_err(|e| {
        refuse(
            format!("could not remove the personal install's exclude block: {}", e),
            "nothing was removed. Restore this worktree's end marker in the exclude file, or delete its begin line, or point a link at the exclude file to a file inside this repository, or make the listed path it names readable, then re-run.",
            exit::INPUT,
        )
    })?
    else {
        report_kept_hooks_line(root, out);
        return Ok(None);
    };
    for r in &plan {
        let _ = writeln!(out, "{}", r.line(&e.shown, dry));
    }
    report_kept_hooks_line(root, out);
    let changed = plan.iter().any(super::personal::Reap::changes);
    if changed {
        let _ = writeln!(
            out,
            "\n{}",
            if dry {
                "DRY RUN: nothing was written."
            } else {
                "UNINSTALL: no checkwright.lock, so only the personal install's exclude blocks were removed — nothing to commit."
            }
        );
    }
    Ok(Some(changed))
}

// spec: installer/SPEC.md §uninstall — a lock-less run leaves the placed hooks, so it prints the
// restore line on every outcome, the no-block refusal included
fn report_kept_hooks_line(root: &std::path::Path, out: &mut dyn std::io::Write) {
    let root_s = root.to_string_lossy();
    let dir = crate::emit::hook_launcher::hooks_dir(&root_s).ok().flatten().filter(|d| d.is_dir());
    match hooks_line(&root_s, dir.as_deref()) {
        Ok(Some(Ok(l))) => {
            let _ = writeln!(
                out,
                "\nthis clone's core.hooksPath names the placed hooks directory, which stays and refuses commits without the gate binary. Undo that yourself with:\n  {}",
                l
            );
        }
        Ok(Some(Err(cause))) => {
            let _ = writeln!(
                out,
                "\nthis clone's core.hooksPath names the placed hooks directory, which stays and refuses commits without the gate binary. {}",
                unknown_prior(&cause)
            );
        }
        _ => {}
    }
}

// spec: installer/SPEC.md §uninstall — read before the directory's removal: the line restoring the
// prior `core.hooksPath` from the chain record, or unsetting it where none was set; a record that
// cannot be read is its own outcome, since no line is known to restore what it held
type HooksLine = Option<Result<String, String>>;

fn hooks_line(root: &str, hooks_dir: Option<&std::path::Path>) -> Result<HooksLine, String> {
    use crate::emit::hook_launcher;
    match hooks_dir {
        Some(d) if hook_launcher::opted_in(root, d)? => {
            Ok(Some(hook_launcher::read_chain(d).map(|c| hook_launcher::restore_line(c.as_ref()))))
        }
        _ => Ok(None),
    }
}

// spec: installer/SPEC.md §uninstall — why the hooks stay: another worktree or local branch whose
// manifest records an install, the residue over kept files carrying no version, or one that cannot be
// read and may hold one
fn other_install(root: &std::path::Path) -> Option<String> {
    let holds = |who: String| format!("{} still holds an install, and uninstalling there removes them", who);
    let unread = |who: &str, why: String| format!("{} cannot be read ({}) and may hold an install", who, why);
    let trees = match git_read(root, &["worktree", "list", "--porcelain"]) {
        Ok(t) => t,
        Err(why) => return Some(unread("this clone's list of worktrees", why)),
    };
    let tree = trees.lines().filter_map(|l| l.strip_prefix("worktree ")).find(|t| {
        let at = std::path::Path::new(t);
        !crate::emit::hook_launcher::same_dir(at, root)
            && lock::Manifest::read(&lock::path(at)).is_some_and(|m| !m.field("version").is_empty())
    });
    if let Some(t) = tree {
        return Some(holds(format!("the worktree {}", t)));
    }
    let (out, mut left) = match git_streams(root, &["for-each-ref", "--format=%(HEAD)%(refname)", "refs/heads"]) {
        Ok((_, out, said)) => (out, (!said.is_empty()).then(|| unread("a branch", said))),
        Err(why) => return Some(unread("this clone's list of branches", why)),
    };
    let refs: Vec<String> = out.lines().filter_map(|l| l.strip_prefix(' ')).map(str::to_string).collect();
    for some in super::chunks(&refs) {
        let found = match installs_in(root, some) {
            Ok(found) => found,
            Err(_) => some.iter().find_map(|one| match installs_in(root, std::slice::from_ref(one)) {
                Ok(found) => found,
                Err(why) => {
                    left.get_or_insert_with(|| unread(&format!("the branch {}", one.trim_start_matches("refs/heads/")), why));
                    None
                }
            }),
        };
        if let Some(name) = found {
            return Some(holds(format!("the branch {}", name)));
        }
    }
    left
}

// spec: installer/SPEC.md §uninstall — the first of `refs` whose manifest records an install; a ref git
// cannot read ends the batch or is named on stderr, and either is the error
fn installs_in(root: &std::path::Path, refs: &[String]) -> Result<Option<String>, String> {
    let mut args = vec!["grep", "--no-color", "-z", "-l", "-F", "\"version\":"];
    args.extend(refs.iter().map(String::as_str));
    args.extend(["--", lock::FILE]);
    let (code, out, said) = git_streams(root, &args)?;
    let named = crate::listing::decode(out.as_bytes()).map_err(crate::listing::Refusal::text)?;
    let first = named.first().and_then(|f| f.strip_prefix("refs/heads/")?.rsplit_once(':'));
    match first {
        Some((name, _)) => Ok(Some(name.to_string())),
        None if code == 1 && said.is_empty() => Ok(None),
        None => Err(if said.is_empty() { format!("git grep exited {}", code) } else { said }),
    }
}

// spec: installer/SPEC.md §uninstall — a git read's status, its stdout and the first line of its stderr
fn git_streams(root: &std::path::Path, args: &[&str]) -> Result<(i32, String, String), String> {
    let root = root.to_string_lossy();
    let mut argv = vec!["-C", root.as_ref()];
    argv.extend_from_slice(args);
    let done = crate::proc::run(&crate::programs::GIT, &argv)?;
    let (out, err) = done.streams();
    let said = String::from_utf8_lossy(err).lines().map(str::trim).find(|l| !l.is_empty()).unwrap_or_default().to_string();
    Ok((done.reported_code(), String::from_utf8_lossy(out).into_owned(), said))
}

fn git_read(root: &std::path::Path, args: &[&str]) -> Result<String, String> {
    match git_streams(root, args)? {
        (0, out, _) => Ok(out),
        (code, _, said) => Err(if said.is_empty() { format!("git exited {}", code) } else { said }),
    }
}

fn kept_hooks(reason: &str, dir: &std::path::Path, line: &HooksLine) -> String {
    let undo = match line {
        Some(Ok(l)) => format!(" run: {}\n  then", l),
        _ => String::new(),
    };
    format!("the placed git hooks: {}. To stop them now,{} delete {}", reason, undo, dir.display())
}

// spec: installer/SPEC.md §uninstall — read before the directory's removal: the file of the directory
// git starts hooks from that names the one removed; the file is another tool's, so it is never edited,
// and a read that fails names none
fn pointer_line(root: &str, hooks_dir: &std::path::Path) -> Option<String> {
    let (dir, file) = crate::emit::hook_launcher::pointer(root, hooks_dir).ok().flatten()?;
    Some(format!(
        "{} names {}, which is removed, so that pointer now names nothing: take it out with the tool that owns the file.",
        crate::walk::child(&dir, &file).display(),
        hooks_dir.display()
    ))
}

fn unknown_prior(cause: &str) -> String {
    format!(
        "{}, so the value core.hooksPath had before the opt-in is unknown and no command is advised: set core.hooksPath back, or unset it, yourself.",
        cause
    )
}

fn report_hooks_line(line: &Option<Result<String, String>>) {
    match line {
        Some(Ok(l)) => println!(
            "\nthis clone's core.hooksPath still names the hooks directory that was just removed. Undo that yourself with:\n  {}",
            l
        ),
        Some(Err(cause)) => println!(
            "\nthis clone's core.hooksPath still names the hooks directory that was just removed. {}",
            unknown_prior(cause)
        ),
        None => {}
    }
}

fn report_kept(keep: &[(String, String)]) {
    if keep.is_empty() {
        return;
    }
    println!(
        "\n{} file(s) are yours, edited since init wrote them or there before it, and were kept:",
        keep.len()
    );
    for (p, _) in keep {
        println!("  {}", p);
    }
    println!(
        "  help: they are yours. {} now records those paths and nothing else, at the hashes init wrote, so a future init still protects them rather than writing through them.",
        lock::FILE
    );
}

// spec: installer/SPEC.md §uninstall — a cache already gone is no failure; one that cannot be
// deleted is reported, never a refusal, since the removal it trails has already run
fn reclaim_cache(cache: &std::path::Path) -> Option<String> {
    match std::fs::remove_file(cache) {
        Ok(()) => None,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => None,
        Err(e) => Some(format!(
            "could not delete the update check's cache, {}: {}\n  help: it is untracked and answers nothing here any more, so delete it yourself.",
            cache.display(),
            e
        )),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // spec: installer/SPEC.md §uninstall — the plan's shape summary counts by top-level directory,
    // and a bare file at the root is its own key.
    #[test]
    fn the_plan_groups_by_top_level_directory() {
        let lines = by_top_dir(&[
            "gate-sdk/a.sh".to_string(),
            "gate-sdk/b/c.sh".to_string(),
            "checkwright.lock".to_string(),
        ]);
        assert_eq!(lines.len(), 2);
        assert!(lines[0].contains("checkwright.lock") && lines[0].ends_with("1 file(s)"));
        assert!(lines[1].contains("gate-sdk/") && lines[1].ends_with("2 file(s)"));
    }

    // spec: installer/SPEC.md §uninstall — a deleted or absent cache is silent, and one that cannot
    // be deleted is reported with its path
    #[test]
    fn a_cache_that_cannot_be_deleted_is_reported() {
        let dir = crate::scratch::temp(format!("cw-uninstall-cache-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("scratch");
        let cache = dir.join(crate::emit::update_notice::CACHE_FILE);
        std::fs::write(&cache, "1 1.0.0 u\n").expect("cache");
        assert_eq!(reclaim_cache(&cache), None);
        assert!(!cache.exists(), "the cache survived its deletion");
        assert_eq!(reclaim_cache(&cache), None, "an absent cache was reported");
        std::fs::create_dir_all(cache.join("held")).expect("an undeletable cache");
        let left = reclaim_cache(&cache).expect("a failed deletion was not reported");
        assert!(left.starts_with("could not delete the update check's cache, "), "{}", left);
        assert!(left.contains(&cache.display().to_string()), "{}", left);
        let _ = std::fs::remove_dir_all(&dir);
    }

    fn row(p: &str, recorded: &str, now: Option<&str>) -> Row {
        (p.to_string(), recorded.to_string(), now.map(String::from))
    }

    // spec: installer/SPEC.md §uninstall — the gate binary is removed whatever its hash, and the
    // exemption rests on a resolved artifact path alone: with none, its row meets the hash rule.
    #[test]
    fn the_artifact_row_is_removed_whatever_its_hash() {
        let bin = "scripts/checkwright-gates";
        let none = BTreeMap::new();
        let rows = || {
            vec![
                row(bin, "aaa", Some("bbb")),
                row("gate-sdk/edited.sh", "ccc", Some("ddd")),
                row("gate-sdk/intact.sh", "eee", Some("eee")),
                row("gate-sdk/gone.sh", "fff", None),
            ]
        };
        let (remove, keep, gone) = partition(rows(), Some(bin), &none, false);
        assert_eq!(remove, vec![bin.to_string(), "gate-sdk/intact.sh".to_string()]);
        assert_eq!(keep, vec![("gate-sdk/edited.sh".to_string(), "ccc".to_string())]);
        assert_eq!(gone, vec!["gate-sdk/gone.sh".to_string()]);

        let (remove, keep, _) = partition(rows(), None, &none, false);
        assert_eq!(remove, vec!["gate-sdk/intact.sh".to_string()]);
        assert_eq!(keep.len(), 2);
        assert_eq!(keep[0].0, bin);
    }

    // spec: installer/SPEC.md §uninstall — a judged row goes by its judgment over either hash
    // reading, and --force over both
    #[test]
    fn a_judged_row_outranks_its_hash() {
        let rows = || vec![row("CLAUDE.md", "aaa", Some("aaa")), row("AGENTS.md", "bbb", Some("ccc"))];
        let judged = BTreeMap::from([("CLAUDE.md".to_string(), false), ("AGENTS.md".to_string(), true)]);
        let (remove, keep, _) = partition(rows(), None, &judged, false);
        assert_eq!(remove, vec!["AGENTS.md".to_string()]);
        assert_eq!(keep, vec![("CLAUDE.md".to_string(), "aaa".to_string())]);
        let (remove, keep, _) = partition(rows(), None, &judged, true);
        assert_eq!((remove.len(), keep.len()), (2, 0));
    }

    // spec: installer/SPEC.md §uninstall — what the block's removal leaves decides the agent file:
    // init's seed alone is init's, in either line ending, and any text beside it is the consumer's
    #[test]
    fn the_agent_file_is_judged_by_what_its_block_leaves() {
        let dir = crate::scratch::temp(format!("cw-uninstall-judge-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("doctrine-kit")).expect("scratch");
        let block = "<!-- doctrine-kit:begin -->\n## Delivery doctrine\n<!-- doctrine-kit:end -->\n";
        let seed = |rel: &str| super::super::init::agent_seed(rel);
        let created = format!("{}\n{}", seed("CLAUDE.md"), block);
        let of = |rel: &str, text: &str| -> (Option<bool>, usize) {
            std::fs::write(dir.join(rel), text).expect("an agent file");
            let j = judge(&dir, &[rel], &[], "scripts/gate-sdk-config.knobs", &[]);
            (j.ours.get(rel).copied(), j.trims.len())
        };
        assert_eq!(of("CLAUDE.md", &created), (Some(true), 0));
        assert_eq!(of("CLAUDE.md", &created.replace('\n', "\r\n")), (Some(true), 0));
        assert_eq!(of("AGENTS.md", &format!("{}\n{}", seed("AGENTS.md"), block)), (Some(true), 0));
        for yours in [
            format!("# Mine\n\n{}", block),
            format!("no newline\n{}", block),
            format!("\n{}", block),
            format!("{}\nOurs.\n", created),
            created.replace("- **Terse:**", "- **Ours:** x\n- **Terse:**"),
            created.replace("<!-- doctrine-kit:end -->\n", ""),
            format!("{}\n{}", created, block),
        ] {
            assert_eq!(of("CLAUDE.md", &yours), (Some(false), 1), "{:?}", yours);
        }
        assert_eq!(of("CLAUDE.md", &seed("CLAUDE.md")), (None, 0), "a file with no block left the hash rule");
        assert_eq!(of("doctrine-kit/AGENT.md", &format!("# Mine\n\n{}", block)), (None, 0), "a kit's own file was judged");
        #[cfg(unix)]
        {
            std::os::unix::fs::symlink("CLAUDE.md", dir.join("LINK.md")).expect("a link");
            assert_eq!(of("LINK.md", &format!("{}\n{}", seed("LINK.md"), block)), (Some(false), 1), "a link was taken for init's");
        }
        let _ = std::fs::remove_dir_all(&dir);
    }

    // spec: installer/SPEC.md §uninstall — the gate-sdk seam is init's where every line is one init
    // writes, a recorded recipe's among them, and the consumer's where any other stands
    #[test]
    fn a_seam_init_merged_into_is_judged_by_its_other_lines() {
        let dir = crate::scratch::temp(format!("cw-uninstall-seam-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("scratch");
        let seam = "gate-sdk-config.knobs";
        let of = |text: &str, recipe: &[String]| {
            std::fs::write(dir.join(seam), text).expect("a seam");
            judge(&dir, &[seam], &[], seam, recipe).ours.get(seam).copied()
        };
        let own = "GATE_SDK_NATIVE_BIN = scripts/checkwright-gates\nGATE_SDK_KIT_DIRS = gate-sdk\n";
        let line = "GATE_SDK_PRUNE_EXTRA_DIRS = .specify";
        assert_eq!(of(own, &[]), None);
        assert_eq!(of(&format!("# mine\n{}", own), &[]), Some(false));
        assert_eq!(of(&format!("{}{}\n", own, line), &[]), Some(false));
        assert_eq!(of(&format!("{}{}\n", own, line), &[line.to_string()]), None);
        let _ = std::fs::remove_dir_all(&dir);
    }

    // spec: installer/SPEC.md §uninstall — an opted-in clone whose chain record carries a value
    // prints the line restoring it, one with no record prints the unset line, and one whose record
    // cannot be read advises no command
    #[test]
    fn the_hooks_line_restores_the_recorded_value() {
        let _knobs = crate::knobenv::lock();
        use crate::emit::hook_launcher;
        use crate::{proc, programs, walk};
        let d = crate::scratch::temp(format!("cw-uninstall-restore-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(d.join("repo")).expect("scratch");
        let top = walk::normalize_abs(&walk::child(&d, "repo").display().to_string());
        let root = top.as_str();
        proc::run(&programs::GIT, &["-C", &top, "init", "-q"]).expect("git init");
        let hooks = hook_launcher::hooks_dir(root).expect("a hooks directory read").expect("a hooks directory");
        std::fs::create_dir_all(&hooks).expect("hooks dir");
        let unopted = hooks_line(root, Some(&hooks)).expect("a hooks reading");
        proc::run(&programs::GIT, &["-C", &top, "config", "core.hooksPath", &hooks.display().to_string()]).expect("git config");
        let bare = hooks_line(root, Some(&hooks)).expect("a hooks reading");
        let theirs = walk::child(&d, "husky").display().to_string();
        std::fs::write(hooks.join(hook_launcher::CHAIN), format!("dir={}\nrestore=.husky\n", theirs)).expect("record");
        let restored = hooks_line(root, Some(&hooks)).expect("a hooks reading");
        std::fs::write(hooks.join(hook_launcher::CHAIN), "restore=.husky\n").expect("record");
        let unread = hooks_line(root, Some(&hooks)).expect("a hooks reading");
        let own = pointer_line(root, &hooks);
        std::fs::create_dir_all(&theirs).expect("their hooks");
        let hook = std::path::Path::new(&theirs).join("pre-commit");
        std::fs::write(&hook, "#!/bin/sh\n").expect("hook");
        crate::install::make_executable(&hook).expect("executable");
        proc::run(&programs::GIT, &["-C", &top, "config", "core.hooksPath", &theirs]).expect("git config");
        let unnamed = pointer_line(root, &hooks);
        std::fs::write(std::path::Path::new(&theirs).join("downstream.txt"), hooks.display().to_string()).expect("data file");
        let named = pointer_line(root, &hooks);
        let _ = std::fs::remove_dir_all(&d);
        assert_eq!((own, unnamed), (None, None));
        assert!(named.is_some_and(|l| l.contains("downstream.txt names ") && l.contains("that pointer now names nothing")));
        assert_eq!(unopted, None);
        assert_eq!(bare, Some(Ok("git config --unset core.hooksPath".to_string())));
        assert_eq!(restored, Some(Ok("git config core.hooksPath '.husky'".to_string())));
        let cause = unread.expect("an opted-in clone").expect_err("an unreadable record read as one");
        assert!(cause.starts_with("cannot read the chain record "), "{}", cause);
        let said = unknown_prior(&cause);
        assert!(said.contains("is unknown and no command is advised"), "{}", said);
        assert!(!said.contains("git config"), "{}", said);
    }

    // spec: installer/SPEC.md §uninstall — a lock-less run holding no personal block still prints the
    // hooks restore line before the refusal stands
    #[test]
    fn a_lockless_run_with_no_block_prints_the_restore_line() {
        use crate::emit::hook_launcher;
        use crate::{proc, programs, walk};
        let d = crate::scratch::temp(format!("cw-uninstall-reap-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(d.join("repo")).expect("scratch");
        let top = walk::normalize_abs(&walk::child(&d, "repo").display().to_string());
        proc::run(&programs::GIT, &["-C", &top, "init", "-q"]).expect("git init");
        let hooks = hook_launcher::hooks_dir(&top).expect("a hooks directory read").expect("a hooks directory");
        std::fs::create_dir_all(&hooks).expect("hooks dir");
        proc::run(&programs::GIT, &["-C", &top, "config", "core.hooksPath", &hooks.display().to_string()]).expect("git config");
        let mut said = Vec::new();
        let outcome = reap(std::path::Path::new(&top), false, &mut said).unwrap_or_else(|_| panic!("a refusal"));
        let _ = std::fs::remove_dir_all(&d);
        assert_eq!(outcome, None);
        let said = String::from_utf8_lossy(&said).to_string();
        assert!(said.contains("Undo that yourself with:\n  git config --unset core.hooksPath"), "{}", said);
    }

    // spec: installer/SPEC.md §The verbs — `--help` answers on its own and an unknown argument is
    // a usage refusal rather than an ignored token.
    #[test]
    fn help_answers_and_an_unknown_argument_refuses() {
        let _knobs = crate::knobenv::lock();
        assert_eq!(run(&["--help".to_string()]), 0);
        assert_eq!(run(&["--nope".to_string()]), exit::USAGE);
    }
}
