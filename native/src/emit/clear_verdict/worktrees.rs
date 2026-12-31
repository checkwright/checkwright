// spec: context-kit/SPEC.md §The clear verdict — git's half of the reading: the worktree the session
// works in, and every other one of the repository.
use super::{Others, Out, LATE};
use crate::guard::git as quiet;
use crate::hook::{self, binding};
use crate::listing::{self, Status};
use crate::session_state::{self as state, escape, Line};
use crate::{exit, proc, programs, sessions, walk};
use serde_json::Value;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;
use std::time::{Duration, Instant};

const SECS: u64 = 30;
const OTHERS_SECS: u64 = 10;
const AT_ONCE: usize = 8;
const NAMED: usize = 3;
const STATUS: &str = "git status";

// spec: context-kit/SPEC.md §The clear verdict — what git leaves in a worktree's own directory while an
// operation is open
const OPEN: &[(&str, &str)] = &[
    ("MERGE_HEAD", "merge"),
    ("rebase-merge", "rebase"),
    ("rebase-apply", "rebase"),
    ("CHERRY_PICK_HEAD", "cherry-pick"),
    ("REVERT_HEAD", "revert"),
    ("sequencer", "cherry-pick or revert sequence"),
    ("BISECT_LOG", "bisect"),
];

// spec: context-kit/SPEC.md §The clear verdict — one bounded git call that takes no index lock; every
// end but exit 0 and the statuses `also` names is why it failed, and no seconds is no start; in a repository
// that is not the session's project it runs no program that repository's config names
fn git(top: &str, args: &[&str], also: &[i32], secs: u64) -> Result<(i32, Vec<u8>), String> {
    git_with(top, &[], args, also, secs)
}

fn git_with(top: &str, set: &[String], args: &[&str], also: &[i32], secs: u64) -> Result<(i32, Vec<u8>), String> {
    if secs == 0 {
        return Err(LATE.to_string());
    }
    let (off, env) = if hook::other_project().is_some() { (quiet::QUIET, quiet::QUIET_ENV) } else { (&[][..], &[][..]) };
    let mut argv = vec!["--no-optional-locks", "-C", top];
    argv.extend(off);
    argv.extend(set.iter().map(String::as_str));
    argv.extend(args);
    match proc::run_bounded_capture(&programs::GIT, &argv, secs, env, None)? {
        None => Err(format!("git {} ran past {} seconds", args[0], secs)),
        Some((code, out)) if code == 0 || also.contains(&code) => Ok((code, out)),
        Some((code, _)) => Err(format!("git {} exited {}", args[0], code)),
    }
}

// spec: context-kit/SPEC.md §The clear verdict — what counts as changed is named here, so no setting of
// the repository's hides a submodule that moved, and untracked files inside one do not count; in another
// project's repository a submodule's files are not read, since its own config could name a program for that
fn status(top: &str, secs: u64) -> Result<Vec<Status>, String> {
    let (set, submodules) = match hook::other_project() {
        None => (Vec::new(), "--ignore-submodules=untracked"),
        Some(_) => {
            let (_, listed) = git(top, quiet::FILTERS, &[1], secs)?;
            let set = quiet::unfiltered(&listed).ok_or("a content filter of this repository cannot be turned off")?;
            (set, "--ignore-submodules=dirty")
        }
    };
    let argv = ["status", "--porcelain", "-z", "--untracked-files=normal", submodules];
    git_with(top, &set, &argv, &[], secs).map(|(_, out)| listing::status_shown(&out))
}

fn open_operations(git_dir: &Path) -> Result<Vec<&'static str>, String> {
    let mut open = Vec::new();
    for (mark, name) in OPEN {
        match std::fs::symlink_metadata(walk::child(git_dir, mark)) {
            Ok(_) => open.push(*name),
            Err(e) if exit::names_nothing(&e) => {}
            Err(e) => return Err(format!("the git directory cannot be read: {}", e)),
        }
    }
    Ok(open)
}

// spec: context-kit/SPEC.md §The clear verdict — a linked worktree's own git directory, off its `.git`
// entry, so no git is started for it
fn git_dir(top: &str) -> Option<PathBuf> {
    let mark = walk::child(Path::new(top), ".git");
    if mark.is_dir() {
        return Some(mark);
    }
    let text = std::fs::read_to_string(&mark).ok()?;
    Some(PathBuf::from(walk::abs_against(top, walk::gitfile_target(&text)?)))
}

fn counted(n: usize, one: &str) -> String {
    format!("{} {}{}", n, one, if n == 1 { "" } else { "s" })
}

fn first(names: &[String]) -> String {
    let rest = names.len().saturating_sub(NAMED);
    let more = if rest == 0 { String::new() } else { format!(", and {} more", rest) };
    format!("{}{}", names[..names.len() - rest].join(", "), more)
}

// spec: context-kit/SPEC.md §The clear verdict — the session's own worktree, its `repo` fact handed
// back for its place among the facts
pub fn own(out: &mut Out) -> Option<Line> {
    if out.late() {
        out.say(state::UNSURE, ".", LATE, "git");
        return None;
    }
    let top = match toplevel(out) {
        Ok(Some(top)) => top,
        Ok(None) => {
            out.say(state::UNSURE, ".", "no git repository holds the working directory", "git");
            return None;
        }
        Err(why) => {
            out.say(state::UNSURE, ".", &why, "git");
            return None;
        }
    };
    match status(&top, out.secs(SECS)) {
        Err(why) => out.say(state::UNSURE, ".", &why, STATUS),
        Ok(entries) => {
            let (new, changed): (Vec<Status>, Vec<Status>) = entries.into_iter().partition(|s| s.code == "??");
            let paths = |of: Vec<Status>| of.into_iter().map(|s| s.path).collect::<Vec<_>>();
            let (new, changed) = (paths(new), paths(changed));
            if !changed.is_empty() {
                let value = format!("{} changed: {}", counted(changed.len(), "tracked file"), first(&changed));
                out.held(state::WORK, ".", &value, STATUS);
            }
            if !new.is_empty() {
                out.held(state::FACT, "untracked", &format!("{}: {}", counted(new.len(), "untracked path"), first(&new)), STATUS);
            }
        }
    }
    let open = if out.late() { Err(LATE.to_string()) } else { own_operations(&top, out.secs(SECS)) };
    match open {
        Err(why) => out.say(state::UNSURE, ".", &why, "git"),
        Ok(names) => names.iter().for_each(|n| out.say(state::WORK, n, "left open in this worktree", "git")),
    }
    match repo(out, &top) {
        Ok(value) => Some(Line::new(state::FACT, "repo", &value, "git", &out.time)),
        Err(why) => {
            out.say(state::UNSURE, "repo", &why, "git");
            None
        }
    }
}

fn toplevel(out: &Out) -> Result<Option<String>, String> {
    walk::toplevel_by(Instant::now() + Duration::from_secs(out.secs(SECS)))
}

fn own_operations(top: &str, secs: u64) -> Result<Vec<&'static str>, String> {
    let (_, named) = git(top, &["rev-parse", "--absolute-git-dir"], &[], secs)?;
    let dir = std::str::from_utf8(&named).map_err(|_| "git names its directory in no UTF-8 spelling")?;
    open_operations(Path::new(dir.trim_end_matches(['\n', '\r'])))
}

fn repo(out: &Out, top: &str) -> Result<String, String> {
    let git = |args: &[&str], also: &[i32]| git(top, args, also, out.secs(SECS));
    let line = |out: Vec<u8>| String::from_utf8_lossy(&out).trim().to_string();
    let (off, branch) = git(&["symbolic-ref", "--short", "-q", "HEAD"], &[1])?;
    let (unborn, commit) = git(&["rev-parse", "--short", "-q", "--verify", "HEAD"], &[1])?;
    let at = if off == 0 { format!("branch {}", line(branch)) } else { format!("detached at {}", line(commit)) };
    let ahead = if unborn == 0 {
        let count = line(git(&["rev-list", "--count", "HEAD", "--not", "--remotes"], &[])?.1);
        let n = count.parse().map_err(|_| format!("git rev-list printed '{}', not a count", count))?;
        format!("{} not pushed", counted(n, "commit"))
    } else {
        "no commit yet".to_string()
    };
    let stashes = git(&["stash", "list"], &[])?.1.iter().filter(|b| **b == b'\n').count();
    let stashes = if stashes == 1 { "1 stash".to_string() } else { format!("{} stashes", stashes) };
    Ok(format!("{}, {}, {}", at, ahead, stashes))
}

struct Worktree {
    path: String,
    ours: bool,
}

#[derive(Clone, Copy)]
struct Seen {
    changed: bool,
    open: bool,
}

// spec: context-kit/SPEC.md §The clear verdict — every other worktree in one `worktrees` line, an
// agent's of this session read and named first
pub fn others(out: &mut Out, how: Others, transcript: &str) {
    if out.late() {
        return out.say(state::UNSURE, "worktrees", LATE, "git worktree list");
    }
    let Ok(Some(top)) = toplevel(out) else { return };
    let listed = match git(&top, &["worktree", "list", "--porcelain"], &[], out.secs(SECS)) {
        Ok((_, listed)) => String::from_utf8_lossy(&listed).into_owned(),
        Err(why) => return out.say(state::UNSURE, "worktrees", &why, "git worktree list"),
    };
    let paths = other_paths(&listed, &top);
    if paths.is_empty() {
        return;
    }
    let total = format!("{} other{}", paths.len(), if paths.len() == 1 { "" } else { "s" });
    if how == Others::Counted {
        return out.say(state::FACT, "worktrees", &format!("{}, not read here", total), "git worktree list");
    }
    let left: Vec<PathBuf> = left_by_agents(transcript);
    let ours = |p: &str| left.contains(&walk::same_place(p));
    let mut trees: Vec<Worktree> = paths.into_iter().map(|path| Worktree { ours: ours(&path), path }).collect();
    trees.sort_by_key(|w| !w.ours);
    let seen = read_all(&trees);
    let count = |of: fn(&Seen) -> bool| seen.iter().flatten().filter(|s| of(s)).count();
    let changed: Vec<String> = trees
        .iter()
        .zip(&seen)
        .filter(|(_, s)| s.is_some_and(|s| s.changed))
        .map(|(w, _)| {
            let path = escape(walk::relative_to(&top, &w.path).as_bytes());
            format!("{}{}", path, if w.ours { " of this session" } else { "" })
        })
        .collect();
    let named = if changed.is_empty() { String::new() } else { format!(" ({})", first(&changed)) };
    let unread = seen.iter().filter(|s| s.is_none()).count();
    let value = format!(
        "{}: {} hold uncommitted paths{}, {} half done, {} not read",
        total,
        changed.len(),
        named,
        count(|s| s.open),
        unread
    );
    out.held(state::FACT, "worktrees", &value, STATUS);
}

fn other_paths(listed: &str, top: &str) -> Vec<String> {
    let own = walk::same_place(top);
    listed
        .split("\n\n")
        .filter(|entry| !entry.lines().any(|l| l == "bare"))
        .filter_map(|entry| entry.lines().find_map(|l| l.strip_prefix("worktree ")))
        .filter(|path| walk::same_place(path) != own)
        .map(str::to_string)
        .collect()
}

// spec: gate-sdk/SPEC.md §The hook contract — the worktrees the harness left for this session's
// agents, by the meta record beside each one's transcript
fn left_by_agents(transcript: &str) -> Vec<PathBuf> {
    let agents = sessions::subagents_dir(transcript);
    let metas = walk::list_dir(Path::new(&agents)).unwrap_or_default();
    metas
        .iter()
        .filter(|(name, is_dir)| !is_dir && name.ends_with(binding::META_SUFFIX))
        .filter_map(|(name, _)| std::fs::read(walk::child(Path::new(&agents), name)).ok())
        .filter_map(|body| serde_json::from_slice::<Value>(&body).ok())
        .filter_map(|meta| meta.get(binding::META_WORKTREE).and_then(Value::as_str).map(PathBuf::from))
        .map(walk::same_place)
        .collect()
}

// spec: context-kit/SPEC.md §The clear verdict — the bounded read: each worktree gets the whole seconds
// left, and one with none left is not read
fn read_all(trees: &[Worktree]) -> Vec<Option<Seen>> {
    let deadline = Instant::now() + Duration::from_secs(OTHERS_SECS);
    let (next, seen) = (AtomicUsize::new(0), Mutex::new(vec![None; trees.len()]));
    std::thread::scope(|scope| {
        for _ in 0..AT_ONCE.min(trees.len()) {
            scope.spawn(|| loop {
                let n = next.fetch_add(1, Ordering::Relaxed);
                let left = deadline.saturating_duration_since(Instant::now()).as_secs();
                let Some(tree) = trees.get(n).filter(|_| left > 0) else { return };
                let read = read_one(&tree.path, left);
                seen.lock().unwrap_or_else(|e| e.into_inner())[n] = read;
            });
        }
    });
    seen.into_inner().unwrap_or_else(|e| e.into_inner())
}

fn read_one(top: &str, secs: u64) -> Option<Seen> {
    let open = !open_operations(&git_dir(top)?).ok()?.is_empty();
    let changed = !status(top, secs).ok()?.is_empty();
    Some(Seen { changed, open })
}
