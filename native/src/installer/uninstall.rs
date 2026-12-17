// spec: installer/SPEC.md §uninstall — reverses an install against the roster init recorded and
// nothing else: an entry still at what init wrote is removed, one edited since is kept and
// reported, and the manifest is narrowed over the survivors rather than deleted.
use super::{lock, refuse, Refusal};
use crate::exit;
use std::collections::BTreeSet;

pub(super) const USAGE: &[&str] = &[
    "usage: checkwright uninstall [--dry-run] [--force] [--no-commit] [--user]",
    "",
    "Removes the files init recorded in checkwright.lock and commits the removal.",
    "Nothing outside that roster is touched. A file you have edited since",
    "init wrote it is kept and reported, except the gate binary, which is never yours; --force removes it anyway.",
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
// to keep, a path off the tree a no-op, and the gate binary's row removed whatever its hash.
fn partition(
    rows: Vec<Row>,
    artifact: Option<&str>,
    force: bool,
) -> (Vec<String>, Vec<(String, String)>, Vec<String>) {
    let (mut remove, mut keep, mut gone) = (Vec::new(), Vec::new(), Vec::new());
    for (p, h, now) in rows {
        match now {
            None => gone.push(p),
            Some(now) if force || now == h || artifact == Some(p.as_str()) => remove.push(p),
            Some(_) => keep.push((p, h)),
        }
    }
    (remove, keep, gone)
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
        super::seam_binary(
            &root,
            &manifest.own_file(&format!("{}/gate-sdk-config.knobs", super::gates_dir()?)),
        )
    };
    let (remove_set, keep, gone) = partition(rows, artifact.as_deref(), f.force);
    // spec: installer/SPEC.md §The binary mode — no row of `files` names the untracked binary, so its
    // directory goes by the mode the lock records
    let bin_dir = format!("{}/{}", super::gates_dir()?, super::init::BIN_DIR);
    let bin_dir = Some(bin_dir).filter(|d| manifest.field("binary") == super::init::UNTRACKED && root.join(d).is_dir());

    // spec: installer/SPEC.md §uninstall — the agent file is the one entry that is a span rather
    // than a file, so the branch keeping it still owes the doctrine block a removal: that block is
    // prose you did not write, pointing at a doctrine file this verb just removed.
    // spec: installer/SPEC.md §uninstall — the block is trimmed out of the file the consumer's
    // agent-file knob names, the one init wrote it into
    // spec: installer/SPEC.md §uninstall — under the doctrine-reference install the agent file is no
    // row, so the profile name, not the roster, says init wrote its block
    let reference = profile == super::profile::DOCTRINE_REFERENCE;
    let doctrine = reference || kits.iter().any(|k| k == "doctrine-kit");
    let agent = if doctrine { super::agent_file(&root)? } else { String::new() };
    let unrostered = reference && !roster.contains(&agent) && root.join(&agent).is_file();
    let trim_agent = doctrine && (unrostered || keep.iter().any(|(p, _)| *p == agent));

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

    // spec: installer/SPEC.md §uninstall — a run with nothing to remove says so and exits 0: the
    // install is still there, so narrowing the manifest here would disown an install that has not
    // ended.
    if remove_set.is_empty() && !unrostered {
        println!(
            "UNINSTALL: nothing to remove — of {} recorded file(s), {} have changed since init wrote them and {} are already gone.",
            keep.len() + gone.len(),
            keep.len(),
            gone.len()
        );
        if !keep.is_empty() {
            println!("  help: they are yours, so uninstall leaves them. Pass --force to remove them anyway.");
        }
        return Ok(0);
    }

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
                "\nwould keep {} file(s) you have changed since init wrote them (--force to remove them anyway):",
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
        if trim_agent {
            println!(
                "\nwould trim the doctrine block out of {}, which is being kept, and leave the rest of it alone.",
                agent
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

    let mut trimmed = false;
    if trim_agent {
        // spec: doctrine-kit/SPEC.md §install-doctrine — the trim runs through the kit's own
        // installer, which after the relocation is this binary's own doctrine module, so the marker
        // strings keep their one writer and the removal works once the vendored kit is gone.
        crate::doctrine::remove(&crate::walk::onto(&root, &agent).to_string_lossy())
            .map_err(|e| refuse(
                format!("the doctrine block could not be trimmed out of {}: {}", agent, e),
                "",
                exit::INPUT,
            ))?;
        trimmed = true;
    }

    // spec: installer/SPEC.md §uninstall — either disposition leaves no `version`, so the update
    // notice's cache answers nothing here any more and is reclaimed; a sibling worktree's install
    // that shared it probes once to rewrite it
    if let Some(left) = crate::emit::update_notice::cache_path(&root).and_then(|c| reclaim_cache(&c)) {
        println!("\n{}", left);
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
            if trimmed {
                println!("\ntrimmed the doctrine block out of {}, which is being kept.", agent);
            }
            println!("\n{}.", done);
            println!(
                "\nUNINSTALL: removed {} file(s), none of which this repository was tracking — nothing to commit.",
                remove_set.len()
            );
            return Ok(0);
        }

        // spec: installer/SPEC.md §uninstall — the staged set is the removals and the manifest
        // disposition, never a kept file: staging one left for the adopter is the defect init's
        // written-set/roster split exists to prevent, and it stays one when the write is a removal.
        // spec: installer/SPEC.md §init — the read's status must survive: every file above is already
        // deleted, so a read that failed and returned nothing would stage the manifest alone and commit
        // it under a message claiming the removal.
        let unread = |why: &str| {
            refuse(
                format!("could not read which of the removed files this repository tracks{}", why),
                "nothing was staged and the removal is not committed; the files are gone from the worktree and 'git status' shows them, so stage and commit that yourself, or 'git restore' them to undo.",
                1,
            )
        };
        let listed = super::git_batched(&root, &["ls-files", "-z"], &remove_set).map_err(|_| unread(""))?;
        let mut stage: Vec<String> =
            crate::listing::decode(&listed).map_err(|e| unread(&format!(" — {}", e.text())))?;
        let tracked_lock = super::git_code(&root, &["ls-files", "--error-unmatch", "--", lock::FILE])
            == Some(0);
        if lock_path.is_file() || tracked_lock {
            stage.push(lock::FILE.to_string());
        }
        if !stage.is_empty() {
            super::git_batched(&root, &["add"], &stage)
                .map_err(|e| refuse(format!("could not stage the removal: {}", e), "", exit::TOOL))?;
        }

        report_kept(&keep);
        if trimmed {
            println!(
                "\ntrimmed the doctrine block out of {} and left the change unstaged — the rest of that file is yours to review.",
                agent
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
        "\n{} file(s) have changed since init wrote them and were kept:",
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
        let dir = std::env::temp_dir().join(format!("cw-uninstall-cache-{}", std::process::id()));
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
        let rows = || {
            vec![
                row(bin, "aaa", Some("bbb")),
                row("gate-sdk/edited.sh", "ccc", Some("ddd")),
                row("gate-sdk/intact.sh", "eee", Some("eee")),
                row("gate-sdk/gone.sh", "fff", None),
            ]
        };
        let (remove, keep, gone) = partition(rows(), Some(bin), false);
        assert_eq!(remove, vec![bin.to_string(), "gate-sdk/intact.sh".to_string()]);
        assert_eq!(keep, vec![("gate-sdk/edited.sh".to_string(), "ccc".to_string())]);
        assert_eq!(gone, vec!["gate-sdk/gone.sh".to_string()]);

        let (remove, keep, _) = partition(rows(), None, false);
        assert_eq!(remove, vec!["gate-sdk/intact.sh".to_string()]);
        assert_eq!(keep.len(), 2);
        assert_eq!(keep[0].0, bin);
    }

    // spec: installer/SPEC.md §uninstall — an opted-in clone whose chain record carries a value
    // prints the line restoring it, one with no record prints the unset line, and one whose record
    // cannot be read advises no command
    #[test]
    fn the_hooks_line_restores_the_recorded_value() {
        let _knobs = crate::knobenv::lock();
        use crate::emit::hook_launcher;
        use crate::{proc, programs, walk};
        let d = std::env::temp_dir().join(format!("cw-uninstall-restore-{}", std::process::id()));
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
        let d = std::env::temp_dir().join(format!("cw-uninstall-reap-{}", std::process::id()));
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
