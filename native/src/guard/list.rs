// spec: guard-kit/SPEC.md §The generic ruleset — the nine listed acts, in order, each judged on the state it
// meets, with the primer's line for it
use super::git::{self, ask, differing, options, Git, Options};
use super::host::{home, marked_top, same_file, under, Held, Host, LiveRun};
use super::plain::{Call, Open, Segment, Shell, Word};
use super::prior_art::Anchors;
use super::untrusted::{self, Bundles};
use crate::evidence::RecordTree;
use crate::hook::{binding, launches};
use crate::walk;
use serde_json::Value;
use std::io::{BufRead, BufReader, Seek, SeekFrom};
use std::path::Path;

pub struct Ctx<'a> {
    pub host: &'a Host,
    pub call: &'a Call,
    pub shell: Shell,
    pub payload: &'a Value,
}

#[derive(Debug, PartialEq)]
pub enum Found {
    Block(String),
    // spec: guard-kit/SPEC.md §The unread posture — a listed act read, and the word that hid its target or
    // its state
    Unread(String),
    Advise(String),
}

pub struct Rule {
    pub name: &'static str,
    pub run: fn(&Ctx) -> Vec<Found>,
    pub act: &'static str,
    pub exit: &'static str,
}

pub const RULES: &[Rule] = &[
    Rule {
        name: "git_mutation_under_producer",
        run: under_producer,
        act: "a git change while a recorded job is live on that tree",
        exit: "wait for the job on its own artifact, or delete its record once it has ended",
    },
    Rule {
        name: "discard_uncommitted",
        run: discard,
        act: "`reset --hard`, `checkout`/`restore` over a directory or glob, `clean -f`, a forced switch, `git rm -f` or `worktree remove -f` over uncommitted work",
        exit: "commit it first, or `git stash push -u` where the project allows a stash; or name each file",
    },
    Rule {
        name: "delete_root",
        run: delete_root,
        act: "a recursive delete of `/`, home, this checkout, a git directory, or another tree holding unsaved work",
        exit: "name what is inside it, or save that work first",
    },
    Rule { name: "rm_tracked", run: rm_tracked, act: "`rm` of a tracked path", exit: "`git rm -q <path>`, `-r` for a directory" },
    Rule {
        name: "drop_recovery",
        run: drop_recovery,
        act: "`stash clear`, `reflog expire` or `gc --prune` of everything, `git prune`",
        exit: "`git stash drop <entry>`, plain `git gc`",
    },
    Rule {
        name: "force_push",
        run: force_push,
        act: "`git push` with `--force`, `--mirror` or a `+` refspec",
        exit: "`git push --force-with-lease`",
    },
    Rule {
        name: "commit_only_paths",
        run: commit_only_paths,
        act: "`git add` then a whole-index `git commit` in one call, over a sweep or another's staged path",
        exit: "`git commit -o <paths>`",
    },
    Rule {
        name: "worktree_confinement",
        run: confined,
        act: "a write into the main checkout from a session held to another root",
        exit: "write under the session's own root",
    },
    Rule {
        name: "untrusted_bundle_read",
        run: untrusted_read,
        act: "a read of a file the project lists as an untrusted download",
        exit: "a program GUARD_KIT_UNTRUSTED_HANDLERS lists",
    },
];

const SHELLS: &[&str] = &["bash", "sh", "zsh", "dash", "ksh"];
const INTERPRETERS: &[&str] = &["python", "python3", "node", "ruby", "perl", "php", "pwsh", "powershell"];
const EVALUATES: &[&str] = &["iex", "invoke-expression"];

// spec: guard-kit/SPEC.md §The unread posture — a program that arrives as text the guard cannot read
fn unread_program(seg: &Segment) -> Option<String> {
    let args = seg.args();
    let program = seg.program.as_str();
    if let Some(word) = &seg.opaque {
        return Some(word.clone());
    }
    if EVALUATES.contains(&program) {
        return args.iter().find(|w| !w.shut()).map(|w| w.raw.clone()).or_else(|| seg.piped.then(|| "the piped text".into()));
    }
    let shell = SHELLS.contains(&program);
    if shell || matches!(program, "source" | ".") {
        let inputs = seg.redirects.iter().filter(|r| !r.write).map(|r| &r.word);
        if let Some(w) = args.iter().chain(inputs).find(|w| w.process) {
            return Some(w.raw.clone());
        }
    }
    let reads = seg.piped && (shell || INTERPRETERS.contains(&program)) && reads_stdin(program, shell, args);
    reads.then(|| "the piped text".into())
}

// spec: guard-kit/SPEC.md §The unread posture — whether an interpreter takes its program from its input: no
// option names one, and no operand does; the options that take a value are stepped over
fn reads_stdin(program: &str, shell: bool, args: &[Word]) -> bool {
    let (names, valued) = match program {
        _ if shell => ("c", "oO"),
        "python" | "python3" => ("cm", "WX"),
        "node" => ("ep", "r"),
        "ruby" | "perl" => ("eE", ""),
        "php" => ("rf", "dc"),
        _ => ("", ""),
    };
    let mut words = args.iter().map(|w| w.value.as_str());
    while let Some(v) = words.next() {
        let short = v.strip_prefix(['-', '+']).filter(|s| !s.starts_with('-'));
        let letters = short.and_then(|s| s.split(|c| valued.contains(c) || matches!(c, 'M' | 'I')).next()).unwrap_or("");
        match short {
            _ if v == "--version" || v == "--help" => return false,
            _ if matches!(v, "/dev/stdin" | "/dev/fd/0") => return true,
            Some("") if !shell => return true,
            Some("") => return words.next().is_none(),
            Some(s) if names.is_empty() => match s.to_lowercase() {
                s if s == "ep" || s.starts_with("ex") || s.starts_with(['o', 'w']) => drop(words.next()),
                s if s.starts_with(['c', 'e', 'f']) => return words.next() == Some("-"),
                _ => {}
            },
            Some(_) if letters.contains(|c| names.contains(c)) => return false,
            Some(_) if shell && letters.contains('s') => return true,
            Some(s) if s.ends_with(|c| valued.contains(c)) => drop(words.next()),
            Some(_) => {}
            None if v == "--" => return words.next().is_none(),
            None if matches!(v, "--rcfile" | "--init-file" | "--require" | "--import") => drop(words.next()),
            None if matches!(v.split('=').next(), Some("--eval" | "--print")) || !v.starts_with('-') => return false,
            None => {}
        }
    }
    true
}

// spec: guard-kit/SPEC.md §The generic ruleset — the first listed act that would lose something, with the
// advice of the rules that block nothing
pub fn decide(ctx: &Ctx) -> (Option<String>, Vec<String>) {
    let strict = ctx.host.posture == "refuse";
    let (mut notes, mut unread) = (Vec::new(), None);
    for rule in RULES.iter().filter(|r| !ctx.host.off_rules.iter().any(|o| o == r.name)) {
        for found in (rule.run)(ctx) {
            match found {
                Found::Block(m) => return (Some(format!("{m} [{}]", rule.name)), notes),
                Found::Advise(m) => notes.push(format!("{m} [{}]", rule.name)),
                Found::Unread(word) => unread = unread.or(Some((rule.name, word))),
            }
        }
    }
    let ask = "GUARD_KIT_UNREAD_POSTURE is set to refuse what the guard cannot read, so spell the value literally and run it again.";
    let refused = unread.map(|(name, word)| format!("this act is on the guard's list, and {word} hides what it would reach. {ask} [{name}]"));
    let program = || ctx.call.segments.iter().find_map(unread_program);
    let refused = refused.or_else(|| program().filter(|_| strict).map(|w| format!("{w} would run as a program no one has read. {ask}")));
    (refused.filter(|_| strict), notes)
}

fn block(m: String) -> Vec<Found> {
    vec![Found::Block(m)]
}

fn gits<'a>(ctx: &Ctx<'a>) -> Vec<(&'a Segment, Git<'a>)> {
    ctx.call.segments.iter().filter_map(|s| Some((s, git::read(s)?))).collect()
}

fn listed(paths: &[String]) -> String {
    let first: Vec<String> = paths.iter().take(5).map(|p| format!("'{p}'")).collect();
    format!("{} ({} in all)", first.join(", "), paths.len())
}

fn cannot_say(why: &str) -> Vec<Found> {
    vec![Found::Unread(why.to_string())]
}

const NO_ANSWER: &str = "git gave no answer about the state";

// spec: guard-kit/SPEC.md §The generic ruleset — rule `git_mutation_under_producer`'s set, a dry run and
// `stash list` or `show` changing nothing
fn changes(g: &Git) -> bool {
    let o = g.options();
    match g.verb {
        "stash" => !matches!(g.args.first().map(|w| w.value.as_str()), Some("list" | "show")),
        "apply" => o.has(&["--apply"]) || !o.spares(&["--check", "--stat", "--numstat", "--summary"], &["--cached", "--no-add"]),
        "add" | "rm" | "mv" | "clean" => !o.spares(&["-n", "--dry-run"], &[]),
        "commit" => !o.spares(&["--dry-run"], &["--date"]),
        "restore" | "checkout" | "switch" | "reset" | "merge" | "rebase" | "cherry-pick" | "revert" | "am" => true,
        _ => false,
    }
}

fn throwaway(host: &Host, path: &str) -> bool {
    let temp = std::env::temp_dir().display().to_string();
    let homes = host.scratch_homes().into_iter().map(|h| host.anchored(&h));
    let roots: Vec<String> = homes.chain([temp]).flat_map(|r| super::host::spellings(&r)).collect();
    roots.iter().any(|r| under(path, r) && path != r)
}

fn under_producer(ctx: &Ctx) -> Vec<Found> {
    let acts: Vec<_> = gits(ctx).into_iter().filter(|(_, g)| changes(g)).collect();
    if acts.is_empty() {
        return Vec::new();
    }
    let runs = ctx.host.live_runs();
    let holding: Vec<&LiveRun> = runs.iter().filter(|r| !matches!(r.tree, RecordTree::Untouched)).collect();
    for (_, g) in acts.iter().filter(|_| !holding.is_empty()) {
        let exits = "Wait for it on its own artifact, delete the record once it has ended, or have its writer name the tree it reads on the record's second line ('tree=<root>', or 'tree=none').";
        let dir = match &g.dir {
            Ok(d) => d,
            Err(word) => {
                return block(format!(
                    "don't run 'git {}' while the job {} is live: {} hides which work tree it changes, so it may be the one the job reads. Name the directory with 'git -C <dir>' or a 'cd' to it, spelled literally. {}",
                    g.verb, holding[0].named(), word, exits
                ))
            }
        };
        let at = Path::new(dir).ancestors().find(|a| a.is_dir()).map(|a| a.display().to_string()).unwrap_or_default();
        if at != *dir && throwaway(ctx.host, dir) {
            continue;
        }
        let Some(tree) = walk::work_tree_at(&at, &[]) else { continue };
        let own = || walk::work_tree_at(&ctx.host.working_dir(), &[]).is_some_and(|w| w.common == tree.common);
        let held = holding.iter().find(|r| match &r.tree {
            RecordTree::Work(t) => same_file(t, &tree.top),
            _ => own(),
        });
        if let Some(run) = held {
            return block(format!(
                "don't run 'git {}' in {} while the job {} is live: it would read a tree that changes under it. {}",
                g.verb, tree.top, run.named(), exits
            ));
        }
    }
    unrecorded(ctx, &runs).map(Found::Advise).into_iter().collect()
}

const TAIL: u64 = 2 << 20;

// spec: guard-kit/SPEC.md §The rule roster — a background command the session launched, not ended and in no
// live record, read from a bounded tail of its own transcript; a failed read says nothing
fn unrecorded(ctx: &Ctx, runs: &[LiveRun]) -> Option<String> {
    let path = match binding::child_id(ctx.payload) {
        Some(child) => binding::child_transcript(ctx.payload, child)?,
        None => ctx.payload.get(binding::TRANSCRIPT_PATH)?.as_str()?.to_string(),
    };
    let mut file = std::fs::File::open(path).ok()?;
    let from = file.metadata().ok()?.len().saturating_sub(TAIL);
    file.seek(SeekFrom::Start(from)).ok()?;
    let mut tail = BufReader::new(file);
    if from > 0 {
        tail.read_until(b'\n', &mut Vec::new()).ok()?;
    }
    let read = launches::read(tail, true).ok()?;
    let waits = |what: &str| {
        let head = what.trim_start_matches(|c: char| c.is_whitespace() || c == '(');
        ["until", "while", "sleep"].iter().any(|w| head.strip_prefix(w).is_some_and(|r| r.starts_with(char::is_whitespace)))
    };
    let recorded = |what: &str| runs.iter().any(|r| what.contains(&format!("{}.run", r.key)));
    let live = read.launches.iter().rev().find(|l| {
        l.kind == launches::Kind::Command && !l.pending && l.end.is_none() && !waits(&l.what) && !recorded(&l.what)
    })?;
    let what: String = live.what.split_whitespace().collect::<Vec<_>>().join(" ").chars().take(80).collect();
    Some(format!(
        "a background command this session launched has not ended and no live record names it: '{what}'. If it reads this work tree, wait for it before the change; to have the guard hold changes for it, write its '<key>.run' record, with 'tree=none' where it reads no tree."
    ))
}

fn discard(ctx: &Ctx) -> Vec<Found> {
    for (seg, g) in gits(ctx) {
        let found = lost(seg, &g);
        let paths = match found {
            Lost::Nothing => continue,
            Lost::Hidden(w) => return cannot_say(&w),
            Lost::Paths(p) if p.is_empty() => continue,
            Lost::Paths(p) => p,
        };
        return block(format!(
            "'git {}' would destroy uncommitted work it does not name: {}. Commit it first ('git commit -o <paths>'), or set it aside with 'git stash push -u' where the project allows a stash; to discard some of it on purpose, name each file.",
            g.verb, listed(&paths)
        ));
    }
    Vec::new()
}

enum Lost {
    Nothing,
    Hidden(String),
    Paths(Vec<String>),
}

fn or_hidden(paths: Option<Vec<String>>) -> Lost {
    paths.map_or_else(|| Lost::Hidden(NO_ANSWER.into()), Lost::Paths)
}

// spec: guard-kit/SPEC.md §The unread posture — an operand of `git checkout` that can name a branch
fn branch_like(w: &Word) -> bool {
    w.open != Open::Glob && !w.value.starts_with(['.', ':']) && !w.value.ends_with('/') && !w.value.contains(['*', '?', '['])
}

// spec: guard-kit/SPEC.md §The generic ruleset — the paths an option names in a file, which the call does
// not name itself
fn from_file(seg: &Segment, o: &Options) -> Result<Vec<String>, String> {
    let Some(file) = o.value(FROM_FILE) else { return Ok(Vec::new()) };
    let text = seg.resolve(file).and_then(|p| std::fs::read_to_string(p).ok()).ok_or(file)?;
    Ok(text.split(['\n', '\0']).map(|l| l.trim_end_matches('\r')).filter(|l| !l.is_empty()).map(str::to_string).collect())
}

const FROM_FILE: &[&str] = &["--pathspec-from-file"];

fn lost(seg: &Segment, g: &Git) -> Lost {
    let o = g.options();
    let quiet = match g.verb {
        "clean" => o.spares(&["-n", "--dry-run", "-i", "--interactive"], &[]),
        "rm" => o.spares(&["-n", "--dry-run", "--cached"], &[]),
        _ => o.spares(&["-p", "--patch"], FROM_FILE),
    };
    let unforced = || {
        let ours = |s: &&&str| s.split('=').next().is_some_and(|key| key.eq_ignore_ascii_case("clean.requireForce"));
        let set: Vec<&str> = g.settings.iter().filter(ours).flat_map(|s| ["-c", s]).collect();
        let asked = [&set[..], &["config", "--bool", "--get", "clean.requireForce"]].concat();
        ask(g.dir.as_deref().unwrap_or("."), &asked).is_some_and(|said| said.trim() == "false")
    };
    let act = match g.verb {
        "reset" => o.has(&["--hard"]),
        "switch" => o.has(&["-f", "--force", "--discard-changes"]),
        "checkout" => !quiet,
        "restore" => !quiet && (!o.spares(&["-S", "--staged"], &["--source"]) || o.has(&["-W", "--worktree"])),
        "clean" => !quiet && (o.has(&["-f", "--force"]) || unforced()),
        "rm" => !quiet && o.has(&["-f", "--force"]),
        "worktree" => g.args.first().is_some_and(|w| w.value == "remove") && o.has(&["-f", "--force"]),
        _ => false,
    };
    if !act {
        return Lost::Nothing;
    }
    let dir = match &g.dir {
        Ok(d) => d.as_str(),
        Err(word) => {
            let switches = o.operands.len() < 2 && o.dashes != Some(0) && o.operands.iter().all(|w| branch_like(w)) && !o.has(FROM_FILE);
            return if g.verb == "checkout" && switches && !o.has(&["-f", "--force"]) { Lost::Nothing } else { Lost::Hidden(word.clone()) };
        }
    };
    let here = Segment { dir: Some(dir.to_string()), ..seg.clone() };
    match g.verb {
        "reset" | "switch" => or_hidden(differing(dir, Some("HEAD"), &[])),
        "worktree" => match o.operands.get(1).map(|w| (here.path(w), &w.raw)) {
            Some((Some(tree), _)) => or_hidden(git::uncommitted(&tree)),
            Some((None, raw)) => Lost::Hidden(raw.clone()),
            None => Lost::Nothing,
        },
        "clean" => {
            let top = walk::work_tree_at(dir, &[]).map(|w| w.top).unwrap_or_default();
            let whole = |w: &&Word| w.value.starts_with([':', '*']) || here.path(w).is_some_and(|p| same_file(p, &top));
            if !o.operands.is_empty() && !o.operands.iter().any(whole) {
                return o.operands.iter().find(|w| w.open == Open::Unread).map_or(Lost::Nothing, |w| Lost::Hidden(w.raw.clone()));
            }
            let mut args = vec!["-c", "core.quotepath=off", "clean", "-n"];
            args.extend(["-d", "-x", "-X"].into_iter().filter(|f| o.has(&[f])));
            args.extend(o.values(&["-e", "--exclude"]).into_iter().flatten().flat_map(|v| ["-e", v]));
            if o.values(&["-f", "--force"]).len() > 1 {
                args.push("-ff");
            }
            args.push("--");
            args.extend(o.operands.iter().map(|w| w.value.as_str()));
            let said = ask(dir, &args);
            or_hidden(said.map(|s| s.lines().filter_map(|l| l.strip_prefix("Would remove ")).map(str::to_string).collect()))
        }
        "rm" => match specs(&here, &o.operands).and_then(|(paths, _)| Ok([paths, from_file(&here, &o)?].concat())) {
            Ok(paths) if !paths.is_empty() => or_hidden(differing(dir, Some("HEAD"), &paths)),
            Ok(_) => Lost::Nothing,
            Err(raw) => Lost::Hidden(raw),
        },
        verb => {
            let mut paths = o.operands.clone();
            let mut from = o.value(&["-s", "--source"]).map(str::to_string);
            if verb == "checkout" {
                let first = paths.first().filter(|w| w.shut() && o.dashes != Some(0));
                let tree = |v: &str| !v.starts_with('-') && ask(dir, &["rev-parse", "--verify", "--quiet", &format!("{v}^{{tree}}")]).is_some();
                // spec: guard-kit/SPEC.md §The generic ruleset — git reads `a...b` as their merge base, `HEAD` on a side left empty
                let named = |v: &str| match v.split_once("...") {
                    Some((a, b)) => [a, b].iter().all(|side| side.is_empty() || tree(side)),
                    None => tree(v),
                };
                let is_path = |w: &Word| here.path(w).is_some_and(|p| Path::new(&p).exists());
                let is_ref = first.is_some_and(|w| o.dashes == Some(1) || w.value == "-" || !is_path(w) && named(&w.value));
                if is_ref {
                    from = Some(paths.remove(0).value.clone());
                }
                if paths.is_empty() && !o.has(FROM_FILE) {
                    let forced = o.has(&["-f", "--force"]);
                    return if forced { or_hidden(differing(dir, Some("HEAD"), &[])) } else { Lost::Nothing };
                }
            } else if from.is_none() && o.has(&["-S", "--staged"]) {
                from = Some("HEAD".into());
            }
            let swept = match specs(&here, &paths).and_then(|(_, swept)| Ok([swept, from_file(&here, &o)?].concat())) {
                Ok(swept) if swept.is_empty() => return Lost::Nothing,
                Ok(swept) => swept,
                Err(raw) => return Lost::Hidden(raw),
            };
            let Some(mut gone) = differing(dir, from.as_deref(), &swept) else { return Lost::Hidden(NO_ANSWER.into()) };
            if from.is_some() && !gone.is_empty() {
                let Some(edited) = differing(dir, Some("HEAD"), &swept) else { return Lost::Hidden(NO_ANSWER.into()) };
                gone.retain(|p| edited.contains(p));
            }
            Lost::Paths(gone)
        }
    }
}

// spec: guard-kit/SPEC.md §The generic ruleset — a git call's pathspecs, a shell glob expanded, and those of
// them that sweep: a directory, a glob or a magic pathspec; the first unread word is the fault
fn specs(seg: &Segment, words: &[&Word]) -> Result<(Vec<String>, Vec<String>), String> {
    let (mut all, mut swept) = (Vec::new(), Vec::new());
    for w in words {
        let found = match w.open {
            Open::Unread => return Err(w.raw.clone()),
            Open::Glob => expanded(seg, w),
            Open::Shut => Vec::new(),
        };
        let found = if found.is_empty() { vec![w.value.clone()] } else { found };
        let sweeps = w.open == Open::Glob
            || w.value.starts_with(':')
            || w.value.contains(['*', '?', '['])
            || seg.path(w).is_some_and(|p| Path::new(&p).is_dir());
        if sweeps {
            swept.extend(found.clone());
        }
        all.extend(found);
    }
    Ok((all, swept))
}

fn expanded(seg: &Segment, w: &Word) -> Vec<String> {
    let mut found = seg.path(w).map(|p| walk::glob_entries_soft(&p)).unwrap_or_default();
    found.truncate(2000);
    found
}

// spec: guard-kit/SPEC.md §The generic ruleset — a call's deletes: an `rm`, or a `find` that deletes with no
// test between its directories and its action
struct Delete<'a> {
    seg: &'a Segment,
    targets: Vec<Word>,
    recursive: bool,
    follow: bool,
}

impl Delete<'_> {
    // spec: guard-kit/SPEC.md §The generic ruleset — the paths a target names, a glob's read off the disk and
    // a link the program reads through as the directory it leads to
    fn paths(&self, w: &Word) -> Option<Vec<String>> {
        let at = self.seg.path(w)?;
        let all = if w.open == Open::Glob { expanded(self.seg, w) } else { vec![at] };
        let last = w.value.rsplit(['/', '\\']).next().unwrap_or_default();
        let dots = self.seg.program == "find" && matches!(last, "." | "..");
        Some(if self.follow || dots || last.is_empty() { all.into_iter().map(through).collect() } else { all })
    }
}

fn through(path: String) -> String {
    walk::canonicalize(&path).filter(|to| *to != on_disk(&path) && Path::new(to).is_dir()).unwrap_or(path)
}

fn deletes<'a>(ctx: &Ctx<'a>) -> Vec<Delete<'a>> {
    ctx.call.segments.iter().filter(|s| s.read).filter_map(|s| delete(s, ctx.shell)).collect()
}

fn delete(seg: &Segment, shell: Shell) -> Option<Delete<'_>> {
    let args = seg.args();
    if seg.program == "rm" {
        let powershell = |f: &str| f.len() > 1 && "-recurse".starts_with(&f.to_lowercase());
        let o = options(args, &[]);
        let recursive = o.has(&["-r", "-R", "--recursive"])
            || shell == Shell::PowerShell && args.iter().any(|w| powershell(&w.value));
        let targets = o.operands.into_iter().cloned().collect();
        return Some(Delete { seg, targets, recursive, follow: false });
    }
    if seg.program != "find" {
        return None;
    }
    let mut from = 0;
    let mut targets: Vec<Word> = Vec::new();
    let mut follow = false;
    while let Some(v) = args.get(from).map(|w| w.value.as_str()).filter(|v| v.starts_with('-')) {
        follow = v.chars().rfind(|c| "HLP".contains(*c)).map_or(follow, |c| c != 'P');
        let letters = v[1..].trim_start_matches(|c| "HLPEXdsx".contains(c));
        match letters.chars().next() {
            _ if v == "-D" || v == "-S" => from += 1,
            _ if v == "-f" => {
                from += 1;
                targets.extend(args.get(from).cloned());
            }
            None | Some('O' | 'j') => {}
            _ if v == "--" => {}
            _ => break,
        }
        from += 1;
    }
    let mut rest = args[from.min(args.len())..].iter();
    let deletes = loop {
        let word = rest.next()?;
        match word.value.as_str() {
            "-delete" | "-rm" => break true,
            "-exec" | "-execdir" => break rest.next().is_some_and(|p| p.value.rsplit('/').next() == Some("rm")),
            "-maxdepth" | "-mindepth" => drop(rest.next()),
            "-depth" | "-d" | "-xdev" | "-mount" | "-print" | "-print0" | "-follow" | "-noleaf" => {}
            v if v.starts_with(['-', '(', '!']) => return None,
            _ => targets.push(word.clone()),
        }
    };
    if targets.is_empty() {
        let raw = ".".to_string();
        targets.push(Word { value: raw.clone(), raw, open: Open::Shut, lead: None, bare: true, process: false });
    }
    follow |= args.iter().any(|w| w.value == "-follow");
    deletes.then_some(Delete { seg, targets, recursive: true, follow })
}

// spec: guard-kit/SPEC.md §The generic ruleset — a deleted path as spelled and as it lies on disk, a link
// itself left unfollowed
fn on_disk(path: &str) -> String {
    let p = Path::new(path);
    if std::fs::symlink_metadata(p).is_ok_and(|m| m.is_symlink()) {
        if let (Some(dir), Some(name)) = (p.parent().and_then(walk::canonicalize), p.file_name()) {
            return walk::child(Path::new(&dir), &name.to_string_lossy()).display().to_string();
        }
    }
    walk::canonicalize(p).unwrap_or_else(|| path.to_string())
}

fn delete_root(ctx: &Ctx) -> Vec<Found> {
    let mut hidden = Vec::new();
    for d in deletes(ctx).into_iter().filter(|d| d.recursive) {
        for w in &d.targets {
            let (Some(path), Some(mut paths)) = (d.seg.path(w), d.paths(w)) else {
                hidden.push(Found::Unread(w.raw.clone()));
                continue;
            };
            if let Some(dir) = path.strip_suffix("/*").or_else(|| path.strip_suffix("/.*")).filter(|_| w.open == Open::Glob) {
                paths.insert(0, through(holder(dir)));
            }
            for p in &paths {
                match root_loss(&ctx.host.working_dir(), p, |at| throwaway(ctx.host, at)) {
                    Ok(None) => {}
                    Ok(Some(why)) => {
                        return block(format!(
                            "'{} {}' would delete {}. Name the entries inside it that are to go, or save that work first; the path it reaches is {}.",
                            d.seg.program, w.raw, why, p
                        ))
                    }
                    Err(why) => hidden.push(Found::Unread(why)),
                }
            }
        }
    }
    hidden
}

// spec: guard-kit/SPEC.md §The generic ruleset — the directory a `<dir>/*` names, a root keeping its
// separator: a bare `C:` is where that drive last stood
fn holder(dir: &str) -> String {
    if dir.is_empty() || dir.ends_with(':') { format!("{dir}/") } else { dir.to_string() }
}

fn root_loss(here: &str, path: &str, throwaway: impl Fn(&str) -> bool) -> Result<Option<String>, String> {
    let real = on_disk(path);
    let holds = |p: &str| under(p, &real) || under(p, path);
    let home = home();
    if real.trim_end_matches(['/', '\\']).trim_end_matches(':').len() < 2 {
        return Ok(Some("the filesystem root".into()));
    }
    if home.as_deref().is_some_and(|h| holds(h) || holds(&on_disk(h)) || walk::canonicalize(h).is_some_and(|h| holds(&h))) {
        return Ok(Some("the home directory or a directory holding it".into()));
    }
    let real_dir = Path::new(&real);
    if !real_dir.is_dir() {
        return Ok(None);
    }
    let own = walk::work_tree_at(here, &[]);
    if own.as_ref().is_some_and(|w| holds(&w.top)) || marked_top(here).is_some_and(|t| holds(&t)) {
        return Ok(Some("the checkout this call runs in".into()));
    }
    let free = throwaway(path) || throwaway(&real);
    let is_git = |d: &Path| walk::child(d, "HEAD").is_file() && walk::child(d, "objects").is_dir() && walk::child(d, "refs").is_dir();
    let store = real_dir.file_name().is_some_and(|n| n == "objects" || n == "refs") && real_dir.parent().is_some_and(is_git);
    if store || is_git(real_dir) {
        let ours = own.as_ref().is_some_and(|w| under(&real, &w.common) || under(&w.common, &real));
        return Ok((ours || !free).then(|| "a repository's git directory, with every commit only it holds".into()));
    }
    let trees = own.iter().flat_map(|w| registered(&w.common));
    for tree in trees.filter(|t| holds(t) && walk::child(Path::new(t), ".git").exists() && !same_file(t, &real)) {
        let held = git::uncommitted(&tree).ok_or(NO_ANSWER)?;
        if !held.is_empty() {
            return Ok(Some(format!("the linked work tree {}, holding uncommitted work: {}", tree, listed(&held))));
        }
    }
    if !walk::child(real_dir, ".git").exists() {
        return Ok(None);
    }
    let Some(tree) = walk::work_tree_at(&real, &[]).filter(|w| same_file(&w.top, &real)) else {
        return Err(NO_ANSWER.into());
    };
    let linked = tree.git_dir != tree.common;
    if free && !linked {
        return Ok(None);
    }
    let held = git::uncommitted(&real).ok_or(NO_ANSWER)?;
    if !held.is_empty() {
        let kind = if linked { "a linked work tree" } else { "another repository's checkout" };
        return Ok(Some(format!("{} holding uncommitted work: {}", kind, listed(&held))));
    }
    Ok((!linked && git::unpushed(&real).ok_or(NO_ANSWER)?).then(|| "another repository's checkout holding a commit no remote has".into()))
}

// spec: guard-kit/SPEC.md §The generic ruleset — the linked work trees a repository registers, each as it
// lies on disk, in a spelling the host opens: a folded share names a directory of the current drive
fn registered(common: &str) -> Vec<String> {
    let at = walk::child(Path::new(common), "worktrees");
    let tree = |name: String| {
        let admin = walk::child(&at, &name);
        let text = std::fs::read_to_string(walk::child(&admin, "gitdir")).ok()?;
        walk::onto(&admin, text.trim_end()).parent().and_then(walk::canonicalize)
    };
    walk::list_dir(&at).unwrap_or_default().into_iter().filter_map(|(name, _)| tree(name)).collect()
}

fn rm_tracked(ctx: &Ctx) -> Vec<Found> {
    let mut hidden = Vec::new();
    for d in deletes(ctx) {
        let mut paths = Vec::new();
        for w in &d.targets {
            match d.paths(w) {
                None if w.open != Open::Unread && d.seg.dir.is_some() => {}
                None => hidden.push(Found::Unread(w.raw.clone())),
                Some(named) => paths.extend(named),
            }
        }
        paths.retain(|p| std::fs::symlink_metadata(p).is_ok_and(|m| d.recursive || !m.is_dir()));
        let Some(dir) = d.seg.dir.as_ref().filter(|_| !paths.is_empty()) else { continue };
        let Some(tree) = walk::work_tree_at(dir, &[]) else { continue };
        let paths: Vec<String> = paths.iter().map(|p| on_disk(p)).filter(|p| under(p, &tree.top)).collect();
        if paths.is_empty() {
            continue;
        }
        match git::names(&tree.top, &["--literal-pathspecs", "ls-files", "-z"], &paths) {
            None => hidden.push(Found::Unread(NO_ANSWER.into())),
            Some(held) if held.is_empty() => {}
            Some(held) => {
                return block(format!(
                    "'{}' would delete tracked files outside git: {}. Use 'git rm -q <path>', with '-r' for a directory: it stages the deletion and refuses a file with local changes.",
                    d.seg.program, listed(&held)
                ))
            }
        }
    }
    hidden
}

fn drop_recovery(ctx: &Ctx) -> Vec<Found> {
    let exit = "Name what goes instead: 'git stash drop <entry>' prints the commit it drops, and plain 'git gc' keeps what is recent.";
    for (_, g) in gits(ctx) {
        let o = g.options();
        let first = g.args.first().map_or("", |w| w.value.as_str());
        let now = |names: &[&str]| o.values(names).iter().any(|v| matches!(v, Some("now" | "all")));
        let what = match g.verb {
            "stash" if first == "clear" => match g.dir.as_ref().map(|d| ask(d, &["stash", "list"])) {
                Ok(Some(held)) if held.trim().is_empty() => continue,
                Ok(Some(held)) => format!("every stash, {} in all", held.lines().count()),
                Ok(None) => return cannot_say(NO_ANSWER),
                Err(word) => return cannot_say(word),
            },
            "reflog" | "prune" if o.spares(&["-n", "--dry-run"], &[]) => continue,
            "reflog" if first == "expire" && (now(&["--expire", "--expire-unreachable"]) || o.has(&["--all"])) => {
                "the reflog, which every undone reset and rebase is recovered from".to_string()
            }
            "gc" if now(&["--prune"]) => "every unreachable commit, however recent".to_string(),
            "prune" => "every unreachable commit, however recent".to_string(),
            _ => continue,
        };
        return block(format!("'git {}{}' removes {}. {}", g.verb, if first.starts_with('-') || first.is_empty() { String::new() } else { format!(" {first}") }, what, exit));
    }
    Vec::new()
}

fn force_push(ctx: &Ctx) -> Vec<Found> {
    for (_, g) in gits(ctx).into_iter().filter(|(_, g)| g.verb == "push") {
        let o = g.options();
        let forced = o.has(&["-f", "--force", "--mirror"]) || o.operands.iter().any(|w| w.value.starts_with('+'));
        if forced && !o.spares(&["-n", "--dry-run"], &["--delete"]) {
            return block("a forced push overwrites a remote commit this clone may never have seen. Use 'git push --force-with-lease', which refuses when the remote moved past what you last fetched.".into());
        }
    }
    Vec::new()
}

fn commit_only_paths(ctx: &Ctx) -> Vec<Found> {
    let mut adds: Vec<(&Segment, Git)> = Vec::new();
    for (seg, g) in gits(ctx) {
        if g.verb == "add" {
            adds.push((seg, g));
            continue;
        }
        if g.verb != "commit" || adds.is_empty() {
            continue;
        }
        let o = g.options();
        let partial = o.spares(&["-o", "--only", "--pathspec-from-file"], &[]) || !o.operands.is_empty() && !o.has(&["-i", "--include"]);
        if partial || o.spares(&["--dry-run", "-p", "--patch", "--interactive"], &["--date", "--include"]) {
            continue;
        }
        let dir = match &g.dir {
            Ok(d) => d.as_str(),
            Err(word) => return cannot_say(word),
        };
        let mut named = Vec::new();
        let mut sweep = o.has(&["-a", "--all"]);
        for (seg, add) in &adds {
            let a = add.options();
            sweep |= a.has(&["-A", "--all", "-u", "--update"]);
            sweep |= a.operands.iter().any(|w| matches!(w.value.as_str(), "." | "./" | ":/" | "*"));
            let here = Segment { dir: add.dir.clone().ok(), ..(*seg).clone() };
            match specs(&here, &a.operands) {
                Ok((paths, _)) => named.extend(paths.iter().filter_map(|p| here.resolve(p))),
                Err(word) if !sweep => return cannot_say(&word),
                Err(_) => {}
            }
        }
        let Some(git_dir) = ask(dir, &["rev-parse", "--absolute-git-dir"]) else { return cannot_say(NO_ANSWER) };
        let git_dir = Path::new(git_dir.trim_end());
        if ["MERGE_HEAD", "CHERRY_PICK_HEAD"].iter().any(|h| git_dir.join(h).exists()) {
            continue;
        }
        let exit = "Commit your own paths alone with 'git commit -o <paths>', after a 'git add' of any new file.";
        if sweep {
            return block(format!("this call stages everything and commits the whole index, another session's changes with it. {exit}"));
        }
        let mut paths = vec![":/".to_string()];
        paths.extend(named.iter().map(|p| format!(":(exclude){p}")));
        match git::names(dir, &["diff", "--cached", "--name-only", "-z", "--no-renames"], &paths) {
            None => return cannot_say(NO_ANSWER),
            Some(held) if held.is_empty() => {}
            Some(held) => {
                return block(format!("this commit takes the whole index, which already holds paths the 'git add' does not name: {}. {exit}", listed(&held)))
            }
        }
    }
    Vec::new()
}

// spec: guard-kit/SPEC.md §The generic ruleset — what one call writes, each a word's value resolved: rule
// `worktree_confinement`'s write targets and no other word
fn writes(seg: &Segment) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let put = |ws: &[&Word], out: &mut Vec<String>| out.extend(ws.iter().filter_map(|w| seg.path(w)));
    let sinks: Vec<&Word> = seg.redirects.iter().filter(|r| r.write && r.word.value != "/dev/null").map(|r| &r.word).collect();
    put(&sinks, &mut out);
    let valued: &[&str] = match seg.program.as_str() {
        "mkdir" => &["-m", "--mode"],
        "touch" => &["-d", "-r", "-t", "--date", "--reference"],
        "chmod" | "chown" => &["--reference", "--from"],
        "truncate" => &["-s", "-r", "--size", "--reference"],
        "mv" | "cp" | "ln" => &["-t", "-S", "--target-directory", "--suffix"],
        "install" => &["-t", "-m", "-o", "-g", "-S", "--target-directory", "--mode"],
        "scp" => &["-P", "-i", "-o", "-c", "-F", "-J", "-l", "-S"],
        "rsync" => &["-e", "-f", "-T", "-B", "--exclude", "--include", "--rsh", "--files-from", "--exclude-from", "--filter"],
        "sed" | "perl" => &["-e", "-f", "-E", "-l", "-M", "-I", "--expression", "--file"],
        _ => &[],
    };
    let valued: Vec<&str> = valued.iter().copied().filter(|v| seg.program != "sed" || !matches!(*v, "-E" | "-l" | "-M" | "-I")).collect();
    let args: Vec<Word> = if matches!(seg.program.as_str(), "sed" | "perl") {
        seg.args().iter().filter(|w| !w.value.starts_with("-i")).cloned().collect()
    } else {
        seg.args().to_vec()
    };
    let o = options(&args, &valued);
    let ops = &o.operands;
    match seg.program.as_str() {
        "rm" | "rmdir" | "mkdir" | "touch" | "tee" | "truncate" => put(ops, &mut out),
        "mv" => {
            put(ops, &mut out);
            out.extend(o.value(&["-t", "--target-directory"]).and_then(|t| seg.resolve(t)));
        }
        "chmod" | "chown" => {
            let mode = |f: &str| seg.program == "chmod" && f.len() == 2 && f.ends_with(|c| "rwxXstugo01234567=".contains(c));
            let named = o.has(&["--reference"]) || o.flags.iter().any(|(f, _)| mode(f));
            put(ops.get(usize::from(!named)..).unwrap_or(&[]), &mut out);
        }
        "install" if o.has(&["-d", "--directory"]) => put(ops, &mut out),
        "cp" | "install" | "ln" | "rsync" | "scp" => match o.value(&["-t", "--target-directory"]) {
            Some(t) => out.extend(seg.resolve(t)),
            None if ops.len() > 1 => {
                let to = ops[ops.len() - 1];
                let remote = matches!(seg.program.as_str(), "rsync" | "scp") && to.value.split('/').next().is_some_and(|h| h.contains(':'));
                put(if remote { &[] } else { std::slice::from_ref(&ops[ops.len() - 1]) }, &mut out);
            }
            None => {}
        },
        "sed" | "perl" => {
            let script = usize::from(!o.has(&["-e", "-f", "-E", "--expression", "--file"]));
            let in_place = seg.args().iter().any(|w| {
                let v = w.value.as_str();
                v.starts_with("--in-place") || v.starts_with('-') && !v.starts_with("--") && v.split(['e', 'f', 'E']).next().is_some_and(|c| c.contains('i'))
            });
            if in_place {
                put(ops.get(script..).unwrap_or(&[]), &mut out);
            }
        }
        "dd" => out.extend(seg.args().iter().filter(|w| w.shut()).filter_map(|w| seg.resolve(w.value.strip_prefix("of=")?))),
        "git" => {
            if let Some(Git { dir: Ok(dir), .. }) = git::read(seg).filter(changes) {
                out.extend(walk::work_tree_at(&dir, &[]).map(|t| t.top));
            }
        }
        _ => {}
    }
    out
}

fn confined(ctx: &Ctx) -> Vec<Found> {
    let conf = ctx.host.confinement();
    if conf.main.is_empty() && conf.home.is_empty() {
        return Vec::new();
    }
    let homes: Vec<String> = ctx.host.scratch_homes().iter().map(|h| ctx.host.anchored(h)).collect();
    let held = Held::new(conf, &homes);
    for seg in ctx.call.segments.iter().filter(|s| s.read) {
        let unlinks = seg.program == "rm" && !seg.redirects.iter().any(|r| r.write && r.word.value != "/dev/null");
        for target in writes(seg) {
            let mut at = vec![target.clone()];
            let path = Path::new(&target);
            let unlinked = path.parent().zip(path.file_name()).filter(|_| unlinks);
            let followed = unlinked.map_or(target.clone(), |(dir, _)| dir.display().to_string());
            if let super::host::Landing::At(real) = super::host::landing(&followed) {
                at.push(unlinked.map_or(real.clone(), |(_, name)| walk::child(Path::new(&real), &name.to_string_lossy()).display().to_string()));
            }
            if let Some(main) = at.iter().find_map(|t| held.main_holding(t)) {
                return block(format!(
                    "'{}' writes to {}, in the main checkout {} and outside this session's own root. {}. Write under your own root, or under a scratch directory.",
                    seg.program, target, main, conf.whence("into the main checkout outside its scratch dir")
                ));
            }
        }
    }
    Vec::new()
}

fn untrusted_read(ctx: &Ctx) -> Vec<Found> {
    let cfg = &ctx.host.untrusted;
    if cfg.off() {
        return Vec::new();
    }
    let (home, cwd) = (home(), ctx.host.working_dir());
    let bundles = Bundles::new(cfg, Anchors { home: home.as_deref(), top: &ctx.host.top, cwd: &cwd });
    for seg in ctx.call.segments.iter().filter(|s| s.read && !cfg.handler(&s.program)) {
        let inputs = seg.redirects.iter().filter(|r| !r.write).map(|r| &r.word);
        for w in seg.words[seg.at..].iter().chain(inputs) {
            let Some(value) = (if w.shut() { Some(&w.value) } else { w.lead.as_ref() }).filter(|v| !v.is_empty()) else { continue };
            if seg.dir.is_none() && !super::host::rooted(value) {
                continue;
            }
            let named = seg.native(value);
            if let Some(hit) = bundles.path(named.as_ref().unwrap_or(value), seg.dir.as_deref().unwrap_or(&cwd)).filter(|h| std::fs::symlink_metadata(&h.at).is_ok()) {
                return block(untrusted::message(value, &hit, cfg));
            }
        }
    }
    Vec::new()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{emit::run_guard_tests::{build, reregister}, proc::GIT_REPO_LOCATORS, scratch};

    // spec: guard-kit/SPEC.md §Testing — each directory the rule keeps, asked for in both spellings while
    // the registry holds the first and then the second, and on a share while it holds that. A failure names
    // what the rule read: an answer on disk under a verbatim prefix, or a registered tree as first spelled
    #[test]
    fn a_kept_directory_is_refused_in_each_spelling_of_its_path() {
        let env = crate::knobenv::lock();
        let inherited: Vec<(&str, Option<String>)> = GIT_REPO_LOCATORS.iter().map(|n| (*n, std::env::var(n).ok())).collect();
        inherited.iter().for_each(|(n, _)| env.remove(n));
        let held = scratch::temp(format!("guard-list-{}", std::process::id()));
        let made = build(&held, "dirty").unwrap_or_else(|f| panic!("{}", f));
        let (first, second) = (made.base.clone(), walk::normalize_abs(&scratch::respelled(Path::new(&made.base))));
        assert_ne!(first, second);
        let admin = Path::new(&made.root).join(".git/worktrees");
        let mut wrong = Vec::new();
        let shared = scratch::shared(&first);
        let mut was = first.as_str();
        for registry in [&first, &second].into_iter().chain(&shared) {
            reregister(&admin, std::mem::replace(&mut was, registry), registry);
            let own = walk::work_tree_at(&made.root, &[]).expect("the sandbox's repository");
            for (path, kept) in [
                ("repo", true),
                ("repo/.git", true),
                ("repo/.git/objects", true),
                ("repo/.git/refs", true),
                ("repo/.git/worktrees", false),
                ("repo/build", false),
                ("repo/.tmp/notes", false),
                ("repo/.tmp/trees", true),
                ("repo/.tmp/trees/nested", true),
                ("linked", true),
                ("other", true),
                ("other/.git", true),
                ("downloads", false),
            ] {
                let bases = if shared.as_ref() == Some(registry) { vec![registry] } else { vec![&first, &second] };
                for base in bases {
                    let asked = format!("{}/{}", base, path);
                    let said = root_loss(&made.root, &asked, |_| false);
                    if !matches!(&said, Ok(why) if why.is_some() == kept) {
                        let real = on_disk(&asked);
                        let seen = [".git", "HEAD", "objects"].map(|n| (n, walk::child(Path::new(&real), n).exists()));
                        wrong.push(format!(
                            "{asked}: kept should be {kept}, said {said:?}\n  on disk {real}, holding {seen:?}\n  own {}, {}, {}\n  registered {:?}",
                            own.top, own.git_dir, own.common, registered(&own.common)
                        ));
                    }
                }
            }
        }
        let home = std::env::var(crate::sessions::HOME_VAR).ok();
        env.set(crate::sessions::HOME_VAR, &format!("{first}/links/up"));
        let said = root_loss(&made.root, &first, |_| false);
        home.iter().for_each(|h| env.set(crate::sessions::HOME_VAR, h));
        inherited.iter().for_each(|(n, v)| if let Some(v) = v { env.set(n, v) });
        assert!(wrong.is_empty(), "{}", wrong.join("\n"));
        assert!(matches!(&said, Ok(Some(why)) if why.contains("home")), "the directory a linked home leads to: {said:?}");
    }

    // spec: guard-kit/SPEC.md §The generic ruleset — what `<dir>/*` names, a drive root with its separator
    #[test]
    fn a_root_glob_names_the_root() {
        for (dir, want) in [("", "/"), ("C:", "C:/"), ("/a", "/a"), ("C:/a", "C:/a")] {
            assert_eq!(holder(dir), want);
        }
    }

    // spec: guard-kit/SPEC.md §Testing — the rule asked whole for each spelling a Windows shell reads as a
    // drive's root or as a share, a directory like any other elsewhere
    #[test]
    fn a_bare_drive_is_the_filesystem_root_on_windows_alone() {
        let _knobs = crate::knobenv::lock();
        let host = Host::load().expect("the guard's knobs load");
        let drives = ["rm -rf /c", "rm -rf /C", "rm -rf /c/", "rm -rf /c/.", "rm -rf /./c", "rm -rf /c/*", "rm -rf /c/.*"];
        let moved = ["cd /c && rm -rf .", "cd /c && rm -rf *", "cd / && rm -rf c", "find /c -delete"];
        let others = ["rm -rf /cc", "rm -rf /c/no-such-entry", "rm -rf //c", "rm -rf //host/share/x"];
        for cmd in drives.iter().chain(&moved).chain(&others) {
            let call = Call::read(cmd, Shell::Bash, &host.working_dir(), None);
            let found = delete_root(&Ctx { host: &host, call: &call, shell: Shell::Bash, payload: &Value::Null });
            let root = found.iter().any(|f| matches!(f, Found::Block(m) if m.contains("delete the filesystem root")));
            let unread = matches!(found.as_slice(), [Found::Unread(_)]);
            assert_eq!((root, unread), (cfg!(windows) && !others.contains(cmd), cfg!(windows) && cmd.contains("//host")), "{cmd}: {found:?}");
        }
    }
}
