// spec: canon-kit/SPEC.md §check-fence-run — every shell fence a doc marks runnable passes a
// narrowed static pass, then runs in a scratch copy of the tracked tree and exits as declared
use crate::bashscan::{self, Kind, Token};
use crate::emit::csmoke;
use crate::exit::Fault;
use crate::gates::fence_command_head::{self as fch, Ctx, Head};
use crate::walkthrough::Scratch;
use crate::{listing, proc, programs, spec, walk};
use std::collections::HashSet;
use std::path::{Path, PathBuf};

pub const NAME: &str = "check-fence-run";

// spec: canon-kit/SPEC.md §check-fence-run — the nesting marker, the depth of fence scratches a
// run sits inside, and the backstop depth that ends a doc naming itself
const NESTED: &str = "FENCE_RUN_NESTED";
const DEPTH_BACKSTOP: u32 = 3;

fn nesting_depth() -> u32 {
    std::env::var(NESTED)
        .ok()
        .and_then(|v| v.parse::<u32>().ok())
        .unwrap_or(0)
}

// spec: canon-kit/SPEC.md §check-fence-run — the finding carries this many trailing output lines
const TAIL: usize = 20;

// spec: canon-kit/SPEC.md §check-fence-run — the marker's two spellings
const MARKER: &str = "<!-- fence-runnable -->";
const MARKER_OPEN: &str = "<!-- fence-runnable: ";
const MARKER_CLOSE: &str = " -->";

// spec: canon-kit/SPEC.md §check-fence-run — the unroutable loopback port every proxy variable
// names, so a proxy-honoring program fails fast rather than dialing out
const DEAD_PROXY: &str = "http://127.0.0.1:9";

pub fn run(args: &[String]) -> i32 {
    crate::exit::finish(NAME, rule(args))
}

// spec: canon-kit/SPEC.md §check-fence-run — a marked fence: its opening line, the status it
// declares, and its body
pub struct Marked {
    pub open: usize,
    pub exit: i32,
    pub body: String,
}

// spec: canon-kit/SPEC.md §check-fence-run — the marker read strictly: `None` is a line that does
// not look like the marker at all, `Some(Err)` one that looks like it and misses the grammar
fn marker(line: &str) -> Option<Result<i32, String>> {
    let t = line.trim();
    let looks = t
        .strip_prefix("<!--")
        .is_some_and(|r| r.trim_start().starts_with("fence-run"));
    if !looks {
        return None;
    }
    if t == MARKER {
        return Some(Ok(0));
    }
    let operand = t.strip_prefix(MARKER_OPEN).and_then(|r| r.strip_suffix(MARKER_CLOSE));
    Some(match operand {
        Some(op) => match op.strip_prefix("exit=") {
            Some(n) if !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()) => n
                .parse::<u8>()
                .map(i32::from)
                .map_err(|_| format!("marker operand '{}' is not an exit status (0-255)", op)),
            _ => Err(format!("marker operand '{}' is not exit=<decimal>", op)),
        },
        None => Err(format!("'{}' is a misspelled fence-runnable marker", t)),
    })
}

// spec: canon-kit/SPEC.md §check-fence-run — one doc's marked fences and its marker findings; a
// marker-shaped line inside a fence is fence content and is not read
pub fn scan(text: &str) -> (Vec<Marked>, Vec<(usize, String)>) {
    let fences = fch::shell_fences(text);
    let lines: Vec<&str> = text.lines().collect();
    let mut marked = Vec::new();
    let mut bad = Vec::new();
    let mut in_fence = spec::Fence::default();
    for (idx, raw) in lines.iter().enumerate() {
        if in_fence.delimits(raw) {
            continue;
        }
        if in_fence.is_open() {
            continue;
        }
        let Some(verdict) = marker(raw) else { continue };
        let ln = idx + 1;
        match verdict {
            Err(why) => bad.push((ln, why)),
            Ok(exit) => match fences.iter().find(|(open, _)| *open == ln + 1) {
                Some((open, body)) => marked.push(Marked {
                    open: *open,
                    exit,
                    body: body.clone(),
                }),
                None => bad.push((
                    ln,
                    "marker is not immediately above a bash, sh or shell fence".to_string(),
                )),
            },
        }
    }
    (marked, bad)
}

// spec: canon-kit/SPEC.md §check-fence-run — whether a doc carries a fence this gate would run,
// the question the bash audience's third derived arm asks
pub fn carries_marked_fence(text: &str) -> bool {
    !scan(text).0.is_empty()
}

// spec: canon-kit/SPEC.md §check-fence-run — the corpus: `check-md-refs`' governed doc set under
// `anchor`, and at the default `CANON_KIT_SCAN_KIT_ROOTS` nothing under the kit roots the caller
// names, so a reader anchored on a payload prunes the payload's kits as the gate prunes vendored ones
pub fn corpus_at(anchor: &str, kit_roots: &[String]) -> Result<Vec<String>, Fault> {
    let exclude = crate::walk::knob_array("CANON_KIT_MDREF_EXCLUDE").map_err(Fault::refused)?;
    let keep_kits = crate::walk::knob_scalar("CANON_KIT_SCAN_KIT_ROOTS").map_err(Fault::refused)? == "1";
    let here = walk::cwd().map_err(Fault::tool)?;
    let anchor_abs = walk::abs_against(&here, anchor);
    let roots: Vec<String> = kit_roots
        .iter()
        .filter(|r| !r.is_empty())
        .map(|r| walk::abs_against(&anchor_abs, r))
        .filter(|r| walk::under(&anchor_abs, r))
        .collect();
    Ok(spec::configured_manifest_files(anchor)?
        .into_iter()
        .map(|p| p.display().to_string())
        .filter(|f| {
            let fabs = walk::abs_against(&here, f);
            let rel = walk::rel_under(&anchor_abs, &fabs)
                .map(str::to_string)
                .unwrap_or_else(|| spec::strip_dot_slash(f));
            !exclude.iter().any(|g| walk::pattern_match(g, &rel))
                && (keep_kits || !roots.iter().any(|r| walk::under(r, &fabs)))
        })
        .collect())
}

// spec: canon-kit/SPEC.md §check-fence-run — a static-pass red: body line, head, rule
type Red = (usize, String, String);

struct Runnable {
    doc: String,
    fence: Marked,
    heads: usize,
}

fn rule(args: &[String]) -> Result<i32, Fault> {
    let depth = nesting_depth();
    if (depth > 0 && args.is_empty()) || depth >= DEPTH_BACKSTOP {
        println!(
            "FENCE-RUN: clean (not applicable: nested {} deep inside a fence scratch; 0 marked fence(s) executed)",
            depth
        );
        return Ok(0);
    }
    let top = walk::toplevel_opt()
        .map_err(Fault::tool)?
        .ok_or_else(|| Fault::refused("not a git repository — cannot resolve tracked paths"))?;
    let files: Vec<String> = if !args.is_empty() {
        args.to_vec()
    } else {
        corpus_at(".", &walk::kit_roots().map_err(Fault::refused)?)?
    };
    let ctx = Ctx {
        tracked: fch::tracked_files(&top).map_err(Fault::tool)?,
        cwd: walk::cwd().map_err(Fault::tool)?,
        top,
        programs: crate::walk::knob_array("CANON_KIT_FENCE_RUN_PROGRAMS")
            .map_err(Fault::refused)?
            .into_iter()
            .collect(),
    };
    let bin = walk::knob_scalar("GATE_SDK_NATIVE_BIN").map_err(Fault::refused)?;

    let mut bad: Vec<String> = Vec::new();
    let mut runnable: Vec<Runnable> = Vec::new();
    let mut nmarked = 0usize;
    for f in &files {
        if !Path::new(f).is_file() {
            continue;
        }
        let text = spec::read_text(Path::new(f)).map_err(Fault::input)?;
        let (marked, findings) = scan(&text);
        for (ln, why) in findings {
            bad.push(format!("{}:{}: {}", f, ln, why));
        }
        let docdir = fch::dirname(f);
        for fence in marked {
            nmarked += 1;
            let (reds, heads) = judge(&ctx, &docdir, &fence.body, &bin).map_err(Fault::input)?;
            if reds.is_empty() {
                runnable.push(Runnable {
                    doc: f.clone(),
                    fence,
                    heads,
                });
                continue;
            }
            for (ln, word, why) in reds {
                bad.push(format!("{}:{}: '{}' {}", f, fence.open + ln, word, why));
            }
        }
    }

    let nexec: usize = runnable.iter().map(|r| r.heads).sum();
    let (findings, nscratch) = execute(&runnable, &bin, &|| csmoke::tracked_scratch(&scratch_base()?, "fence-run")).map_err(Fault::tool)?;
    bad.extend(findings);

    if !bad.is_empty() {
        println!("{}: marked fence(s) that do not run as declared:", NAME);
        for b in &bad {
            println!("  {}", b);
        }
        println!("  help: fix the fence or its declared status (<!-- fence-runnable: exit=<n> -->); a head");
        println!("        outside the admitted set takes a builtin, a program named in");
        println!("        CANON_KIT_FENCE_RUN_PROGRAMS, or the gate binary under a fence-safe arm, and a");
        println!("        fence not meant to run drops its marker.");
        return Ok(1);
    }
    if nmarked == 0 {
        println!("FENCE-RUN: clean (not applicable: no marked fence across {} doc(s) — 0 command(s) to execute)", files.len());
        return Ok(0);
    }
    println!(
        "FENCE-RUN: clean ({} doc(s); {} marked fence(s); {} command(s) executed in {} scratch(es))",
        files.len(),
        nmarked,
        nexec,
        nscratch
    );
    Ok(0)
}

// spec: canon-kit/SPEC.md §check-fence-run — the static pass: check-fence-command-head's order,
// narrowed to the fence-run program set, with the gate binary held to a fence-safe arm and every
// other tracked script refused, since its body is outside the pass
fn judge(
    ctx: &Ctx,
    docdir: &str,
    body: &str,
    bin: &str,
) -> Result<(Vec<Red>, usize), String> {
    let mut funcs = fch::defined_functions(body);
    let mut bad = Vec::new();
    let mut heads = 0usize;
    for t in bashscan::command_heads(body) {
        if matches!(t.kind, Kind::Guard) {
            continue;
        }
        heads += 1;
        if matches!(t.kind, Kind::Keyword) {
            continue;
        }
        if t.word == "." || t.word == "source" {
            if let Some(text) = fch::sourced_text(ctx, docdir, &t)? {
                funcs.extend(fch::defined_functions(&text));
            }
        }
        let word = if matches!(t.kind, Kind::Expansion) {
            format!("${}", t.word)
        } else {
            t.word.clone()
        };
        let why = if RUNS_OPERAND.contains(&t.word.as_str()) {
            Some(OPERAND_WHY.to_string())
        } else if matches!(t.kind, Kind::Expansion) || names_binary(ctx, &t.word, bin) {
            arm_verdict(&t)
        } else {
            match fch::classify(ctx, docdir, &funcs, &t.word) {
                Err(why) if why.starts_with("names no builtin") => Some(
                    "names no builtin, program in CANON_KIT_FENCE_RUN_PROGRAMS, or function"
                        .to_string(),
                ),
                Err(why) => Some(why.to_string()),
                Ok(Head::Expansion) => arm_verdict(&t),
                Ok(Head::TrackedPath) => Some(
                    "is a tracked script, whose body the static pass does not read".to_string(),
                ),
                Ok(_) => None,
            }
        };
        if let Some(why) = why {
            bad.push((t.line, word, why));
        }
    }
    for (ln, line) in body.lines().enumerate() {
        let words: Vec<String> = line
            .split_whitespace()
            .take_while(|w| !w.starts_with('#'))
            .map(fch::unquoted)
            .collect();
        for (i, w) in words.iter().enumerate() {
            let probe = words.get(i + 1).is_some_and(|n| n == "-v" || n == "-V");
            if w == "command" && !probe {
                bad.push((ln + 1, w.clone(), OPERAND_WHY.to_string()));
            }
        }
    }
    Ok((bad, heads))
}

// spec: canon-kit/SPEC.md §check-fence-run — the builtins that run an operand as a command, which
// the head scan never judges; `command` is read word by word, since the scanner emits no head for
// it, and only its `-v`/`-V` probe form passes
const RUNS_OPERAND: &[&str] = &["exec", "eval", "trap"];
const OPERAND_WHY: &str = "runs its operand as a command, which the static pass cannot judge";

fn names_binary(ctx: &Ctx, word: &str, bin: &str) -> bool {
    let w = fch::unquoted(word);
    w.contains('/') && walk::abs_against(&ctx.cwd, &w) == walk::abs_against(&ctx.cwd, bin)
}

// spec: canon-kit/SPEC.md §check-fence-run — an expansion head is read as the gate binary, so its
// first operand names the arm: a `-`-led one must be fence-safe, `--emit <name>` naming a member of
// that family, and a bare one a registered gate
fn arm_verdict(t: &Token) -> Option<String> {
    let ops: Vec<String> = t.operands.iter().map(|o| fch::unquoted(o)).collect();
    let Some(op) = ops.first() else {
        return Some("runs with no arm, which FENCE_SAFE_ARMS cannot admit".to_string());
    };
    if op == "--emit" {
        let arm = format!("--emit-{}", ops.get(1).map_or("", String::as_str));
        if crate::emit::fence_safe(&arm) {
            return None;
        }
        return Some(format!("runs '--emit {}', which names no --emit arm", ops.get(1).map_or("", String::as_str)));
    }
    if op.starts_with('-') {
        if crate::emit::fence_safe(op) {
            return None;
        }
        return Some(format!("runs arm '{}', which FENCE_SAFE_ARMS does not admit", op));
    }
    if crate::gates::lookup(op).is_some() {
        return None;
    }
    Some(format!("runs '{}', which names no registered gate", op))
}

// spec: canon-kit/SPEC.md §check-fence-run — every runnable fence in document order in one scratch,
// restored before each doc after the first, a failed restore building a new one; the findings, and
// the scratches built
fn execute(runnable: &[Runnable], bin: &str, build: &dyn Fn() -> Result<Scratch, String>) -> Result<(Vec<String>, usize), String> {
    let mut findings = Vec::new();
    let mut built = 0usize;
    let mut held: Option<(&str, Stage)> = None;
    for r in runnable {
        let kept = match held.take() {
            Some((doc, stage)) if doc == r.doc || stage.restore().is_ok() => Some(stage),
            _ => None,
        };
        let stage = match kept {
            Some(stage) => stage,
            None => {
                built += 1;
                Stage::over(build()?, bin)?
            }
        };
        findings.extend(run_fence(r, &stage)?);
        held = Some((&r.doc, stage));
    }
    Ok((findings, built))
}

// spec: canon-kit/SPEC.md §check-fence-run — one fence, its own `bash -euo pipefail` under the fixed
// environment; a finding where its status is not the declared one
fn run_fence(r: &Runnable, stage: &Stage) -> Result<Option<String>, String> {
    let done = proc::run_merged_isolated(
        &programs::BASH,
        &["-euo", "pipefail", "-c", &r.fence.body],
        &stage.env,
        &stage.dir,
    )?;
    let rc = done.reported_code();
    if rc == r.fence.exit {
        return Ok(None);
    }
    let text = String::from_utf8_lossy(done.output()).into_owned();
    let lines: Vec<&str> = text.lines().collect();
    let tail = &lines[lines.len().saturating_sub(TAIL)..];
    let mut finding = format!(
        "{}:{}: fence exited {}, declared {}; last {} line(s) of its output:",
        r.doc,
        r.fence.open,
        rc,
        r.fence.exit,
        tail.len()
    );
    for l in tail {
        finding.push_str("\n      | ");
        finding.push_str(l);
    }
    Ok(Some(finding))
}

// spec: canon-kit/SPEC.md §check-fence-run — the kept git directory reads every file as its bytes,
// whatever the tree's own attributes convert
const RAW: &str = "* -text -ident -filter -working-tree-encoding\n";

// spec: canon-kit/SPEC.md §check-fence-run — the scratch and the seed's git directory kept beside it,
// each removed by its guard on every exit path
struct Stage {
    dir: PathBuf,
    kept: PathBuf,
    // spec: canon-kit/SPEC.md §check-fence-run — the seed commit, and the tree of the scratch's exact
    // bytes, which differs from the commit's where the source's attributes convert a file
    head: String,
    tree: String,
    files: HashSet<String>,
    dirs: HashSet<String>,
    placed: Option<PathBuf>,
    env: Vec<(String, String)>,
    _guards: [Scratch; 2],
}

impl Stage {
    fn over(guard: Scratch, bin: &str) -> Result<Stage, String> {
        let dir: PathBuf = guard.dir.clone().ok_or("the scratch was not created")?;
        let mut beside = dir.clone().into_os_string();
        beside.push(".seed");
        let kept = PathBuf::from(beside);
        remove_any(&kept)?;
        let held = walk::child(&dir, ".git");
        std::fs::rename(&held, &kept).map_err(|e| format!("cannot keep {} at {}: {}", held.display(), kept.display(), e))?;
        let guards = [guard, Scratch { dir: Some(kept.clone()) }];

        let root = dir.display().to_string();
        let target = walk::abs_against(&root, bin);
        let inside = walk::rel_under(&root, &target).map(|rel| rel.replace('\\', "/"));
        let home = walk::child(&dir, ".git/fence-home");
        let env = fixed_env(&home, &walk::child(&home, ".gitconfig"), &target);
        let mut stage = Stage {
            placed: inside.is_some().then(|| PathBuf::from(&target)),
            dir,
            kept,
            head: String::new(),
            tree: String::new(),
            files: HashSet::new(),
            dirs: HashSet::new(),
            env,
            _guards: guards,
        };

        stage.head = stage.kept_line(&["rev-parse", "HEAD"])?;
        write_under(&walk::child(&stage.kept, "info"), "attributes", RAW)?;
        remove_any(&walk::child(&stage.kept, "index"))?;
        stage.kept_git(&["add", "-A", "-f", "."])?;
        stage.tree = stage.kept_line(&["write-tree"])?;
        let listed = stage.kept_git(&["ls-files", "-z"])?;
        for name in listing::decode(&listed).map_err(|e| e.text())?.into_iter().chain(inside) {
            let mut at = name.as_str();
            while let Some((parent, _)) = at.rsplit_once('/') {
                stage.dirs.insert(parent.to_string());
                at = parent;
            }
            stage.files.insert(name);
        }
        stage.furnish()?;
        Ok(stage)
    }

    // spec: canon-kit/SPEC.md §check-fence-run — the restore: every path outside the seed removed,
    // then the seed read into a fresh index, whose empty times make git compare every content, and
    // what differs written again
    fn restore(&self) -> Result<(), String> {
        remove_any(&walk::child(&self.dir, ".git"))?;
        self.sweep(&self.dir, "")?;
        remove_any(&walk::child(&self.kept, "index"))?;
        self.kept_git(&["read-tree", &self.tree])?;
        self.refresh(Some(&self.kept))?;
        self.kept_git(&["checkout-index", "-a", "-f", "-q"])?;
        self.furnish()
    }

    // spec: canon-kit/SPEC.md §check-fence-run — what a doc meets beside the seed's files: a git
    // directory of its own over the kept one's objects, the placed binary, and an empty `HOME`
    fn furnish(&self) -> Result<(), String> {
        self.git(None, &["init", "-q"])?;
        let held = walk::child(&self.dir, ".git");
        let objects = walk::child(&self.kept, "objects").display().to_string();
        let objects = if cfg!(windows) { objects.replace('\\', "/") } else { objects };
        write_under(&walk::child(&held, "objects/info"), "alternates", &format!("{}\n", objects))?;
        self.git(None, &["update-ref", "HEAD", &self.head])?;
        self.git(None, &["read-tree", "HEAD"])?;
        self.refresh(None)?;
        if let Some(target) = &self.placed {
            let exe = proc::self_image().map_err(|e| format!("cannot locate the running binary: {}", e))?;
            if !same_binary(&exe, target)? {
                remove_any(target)?;
                csmoke::place_artifact(&exe.display().to_string(), &target.display().to_string())?;
            }
        }
        write_under(&walk::child(&held, "fence-home"), ".gitconfig", "")
    }

    fn sweep(&self, at: &Path, prefix: &str) -> Result<(), String> {
        for (name, is_dir) in walk::list_dir(at)? {
            let rel = walk::child(Path::new(prefix), &name).display().to_string();
            let path = walk::child(at, &name);
            if is_dir && self.dirs.contains(&rel) {
                self.sweep(&path, &rel)?;
            } else if is_dir || !self.files.contains(&rel) {
                remove_any(&path)?;
            }
        }
        Ok(())
    }

    // spec: canon-kit/SPEC.md §check-fence-run — git's exit 1 here says a file differs, which is what
    // the caller's next step reads
    fn refresh(&self, git_dir: Option<&Path>) -> Result<(), String> {
        let done = self.spawn(git_dir, &["update-index", "-q", "--refresh"])?;
        match done.code() {
            Some(0 | 1) => Ok(()),
            _ => Err(self.failed("update-index", &done)),
        }
    }

    fn kept_line(&self, args: &[&str]) -> Result<String, String> {
        Ok(String::from_utf8_lossy(&self.kept_git(args)?).trim().to_string())
    }

    fn kept_git(&self, args: &[&str]) -> Result<Vec<u8>, String> {
        self.git(Some(&self.kept), args)
    }

    fn git(&self, git_dir: Option<&Path>, args: &[&str]) -> Result<Vec<u8>, String> {
        let done = self.spawn(git_dir, args)?;
        match done.stdout() {
            Some(out) => Ok(out.to_vec()),
            None => Err(self.failed(args[0], &done)),
        }
    }

    fn failed(&self, verb: &str, done: &proc::Completed) -> String {
        format!("git {} failed over {} — {}", verb, self.dir.display(), done.failure_report().unwrap_or_default())
    }

    fn spawn(&self, git_dir: Option<&Path>, args: &[&str]) -> Result<proc::Completed, String> {
        let aim = git_dir.map(|d| [format!("--git-dir={}", d.display()), format!("--work-tree={}", self.dir.display())]);
        let argv: Vec<&str> = aim.iter().flatten().map(String::as_str).chain(args.iter().copied()).collect();
        let env = proc::ChildEnv { set: &[], unset: proc::GIT_REPO_LOCATORS, cwd: Some(&self.dir) };
        proc::run_with_stdin_in(&programs::GIT, &argv, b"", &env)
    }
}

fn write_under(dir: &Path, name: &str, text: &str) -> Result<(), String> {
    std::fs::create_dir_all(dir).map_err(|e| format!("cannot create {}: {}", dir.display(), e))?;
    let file = walk::child(dir, name);
    std::fs::write(&file, text).map_err(|e| format!("cannot write {}: {}", file.display(), e))
}

// spec: canon-kit/SPEC.md §check-fence-run — a path a fence may have left as anything: a link is
// removed itself, never what it names
fn remove_any(path: &Path) -> Result<(), String> {
    let gone = match std::fs::symlink_metadata(path) {
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(()),
        Err(e) => Err(e),
        Ok(m) if m.is_dir() => std::fs::remove_dir_all(path),
        Ok(_) => std::fs::remove_file(path).or_else(|e| std::fs::remove_dir(path).map_err(|_| e)),
    };
    gone.map_err(|e| format!("cannot remove {}: {}", path.display(), e))
}

fn same_binary(exe: &Path, target: &Path) -> Result<bool, String> {
    let Ok(there) = std::fs::symlink_metadata(target) else { return Ok(false) };
    let read = |p: &Path| std::fs::read(p).map_err(|e| format!("cannot read {}: {}", p.display(), e));
    if !there.is_file() || !proc::is_executable(target) {
        return Ok(false);
    }
    Ok(read(exe)? == read(target)?)
}

// spec: canon-kit/SPEC.md §check-fence-run — `DEMO_TMP_DIR`, then the process's temp base, the
// base §Consumer smoke's builder takes
pub(crate) fn scratch_base() -> Result<PathBuf, String> {
    match std::env::var_os("DEMO_TMP_DIR").filter(|v| !v.is_empty()) {
        Some(v) => Ok(PathBuf::from(v)),
        None => crate::proc::temp_base(),
    }
}

// spec: canon-kit/SPEC.md §check-fence-run — the fixed environment, inherited in nothing but the
// host's `PATH` value (and on Windows the system root a process cannot start without)
fn fixed_env(home: &Path, gitconfig: &Path, bin: &str) -> Vec<(String, String)> {
    let mut env: Vec<(String, String)> = vec![
        ("PATH".into(), std::env::var("PATH").unwrap_or_default()),
        ("LC_ALL".into(), "C".into()),
        ("HOME".into(), home.display().to_string()),
        ("GIT_CONFIG_NOSYSTEM".into(), "1".into()),
        ("GIT_CONFIG_GLOBAL".into(), gitconfig.display().to_string()),
        ("GIT_ALLOW_PROTOCOL".into(), "file".into()),
        ("GATE_SDK_NATIVE_BIN".into(), bin.to_string()),
        (NESTED.into(), (nesting_depth() + 1).to_string()),
    ];
    for v in ["http_proxy", "https_proxy", "all_proxy", "HTTP_PROXY", "HTTPS_PROXY", "ALL_PROXY"] {
        env.push((v.into(), DEAD_PROXY.into()));
    }
    if cfg!(windows) {
        if let Ok(v) = std::env::var("SystemRoot") {
            env.push(("SystemRoot".into(), v));
        }
    }
    env
}

#[cfg(test)]
mod tests {
    use super::*;

    // spec: canon-kit/SPEC.md §check-fence-run — the grammar is strict: the bare marker and an
    // exit operand pass, and a near miss reds rather than silently disarming
    #[test]
    fn the_marker_is_read_strictly() {
        assert_eq!(marker("<!-- fence-runnable -->"), Some(Ok(0)));
        assert_eq!(marker("   <!-- fence-runnable: exit=1 -->"), Some(Ok(1)));
        assert!(matches!(marker("<!-- fence-runable -->"), Some(Err(_))));
        assert!(matches!(marker("<!--fence-runnable-->"), Some(Err(_))));
        assert!(matches!(marker("<!-- fence-runnable: exit=x -->"), Some(Err(_))));
        assert!(matches!(marker("<!-- fence-runnable: exit=300 -->"), Some(Err(_))));
        assert!(matches!(marker("<!-- fence-runnable: status=1 -->"), Some(Err(_))));
        assert_eq!(marker("prose naming `<!-- fence-runnable -->` inline"), None);
        assert_eq!(marker("<!-- door-contributor: x -->"), None);
    }

    // spec: canon-kit/SPEC.md §check-fence-run — a marker binds the fence on the next line only, a
    // non-shell fence or a gap is an orphan, and a marker inside a fence is content
    #[test]
    fn a_marker_binds_only_the_shell_fence_directly_below() {
        let text = "<!-- fence-runnable -->\n```bash\ntrue\n```\n\n<!-- fence-runnable -->\n\n```bash\ntrue\n```\n<!-- fence-runnable -->\n```text\nx\n```\n```markdown\n<!-- fence-runable -->\n```\n";
        let (marked, bad) = scan(text);
        assert_eq!(marked.len(), 1);
        assert_eq!((marked[0].open, marked[0].exit, marked[0].body.as_str()), (2, 0, "true\n"));
        assert_eq!(bad.iter().map(|(l, _)| *l).collect::<Vec<_>>(), vec![6, 11]);
        assert!(carries_marked_fence(text));
        assert!(!carries_marked_fence("```bash\ntrue\n```\n"));
    }

    fn ctx(programs: &[&str]) -> Ctx {
        Ctx {
            top: "/r".into(),
            cwd: "/r".into(),
            tracked: ["lib/tool.sh".to_string(), "bin/run.sh".to_string()].into_iter().collect(),
            programs: programs.iter().map(|s| s.to_string()).collect(),
        }
    }

    fn reds(body: &str) -> Vec<String> {
        judge(&ctx(&["git"]), ".", body, "target/gates")
            .expect("the judge reads nothing from disk here")
            .0
            .into_iter()
            .map(|(_, w, _)| w)
            .collect()
    }

    // spec: canon-kit/SPEC.md §check-fence-run — the narrowing: only the fence-run program set, the
    // binary under a fence-safe arm, and no tracked script
    #[test]
    fn the_static_pass_narrows_the_command_head_rules() {
        assert!(reds("git status\ntrue\nf() { :; }\nf\n").is_empty());
        assert_eq!(reds("curl https://example.invalid\n"), vec!["curl"]);
        assert_eq!(reds("bin/run.sh\n"), vec!["bin/run.sh"]);
        assert!(reds("\"$gates\" --run-gate-tests a b\n\"$gates\" --emit knob-roster\n").is_empty());
        assert_eq!(reds("\"$gates\" --usage-poll\n"), vec!["$gates"]);
        assert_eq!(reds("\"$gates\" --emit no-such-arm\n"), vec!["$gates"]);
        assert_eq!(reds("\"$gates\"\n"), vec!["$gates"]);
        assert!(reds("\"$gates\" check-md-refs\n").is_empty());
        assert_eq!(reds("target/gates --pack-installer\n"), vec!["target/gates"]);
        assert!(reds("./target/gates --list\n").is_empty());
    }

    // spec: canon-kit/SPEC.md §check-fence-run — a builtin that runs its operand is refused, since
    // the operand is a command the head scan never sees; `command -v` stays a probe
    #[test]
    fn a_builtin_running_its_operand_is_refused() {
        assert_eq!(reds("exec curl x\n"), vec!["exec"]);
        assert_eq!(reds("eval \"curl x\"\n"), vec!["eval"]);
        assert_eq!(reds("command curl x\n"), vec!["command"]);
        assert!(reds("command -v git\ngit status  # command runs here\n").is_empty());
    }

    const CRLF: &str = "a\r\nb\r\n";

    // spec: canon-kit/SPEC.md §check-fence-run — a seeded repository of this test's own, standing in
    // for the tracked-tree scratch the gate builds over its working directory
    fn small_repo(base: &Path, seq: &std::cell::Cell<u32>) -> Result<Scratch, String> {
        seq.set(seq.get() + 1);
        let dir = base.join(format!("fence.{}", seq.get()));
        std::fs::create_dir_all(dir.join("lib")).map_err(|e| e.to_string())?;
        let guard = Scratch { dir: Some(dir.clone()) };
        for (name, text) in [
            ("a.txt", "one\n"),
            ("gone.txt", "x\n"),
            ("lib/deep.txt", "x\n"),
            ("crlf.txt", CRLF),
            (".gitattributes", "crlf.txt text eol=lf\n"),
            (".gitignore", "ignored.txt\ntarget/\n"),
        ] {
            std::fs::write(dir.join(name), text).map_err(|e| e.to_string())?;
        }
        let top = dir.display().to_string();
        for args in [
            &["init", "-q"][..],
            &["add", "-A"],
            &["-c", "user.name=t", "-c", "user.email=t@example.invalid", "commit", "-qm", "seed"],
        ] {
            let argv: Vec<&str> = ["-C", top.as_str()].iter().chain(args).copied().collect();
            if let Some(why) = proc::run(&programs::GIT, &argv)?.failure_report() {
                return Err(why);
            }
        }
        Ok(guard)
    }

    fn docs(fences: &[(&str, &str)]) -> Vec<Runnable> {
        let one = |(i, (doc, body)): (usize, &(&str, &str))| Runnable {
            doc: doc.to_string(),
            fence: Marked { open: i, exit: 0, body: body.to_string() },
            heads: 1,
        };
        fences.iter().enumerate().map(one).collect()
    }

    // spec: canon-kit/SPEC.md §check-fence-run — what one doc's fences did to a file, to the
    // repository or to the placed binary is gone for the next doc, in the one scratch both ran in
    #[test]
    fn a_doc_meets_the_seed_whatever_the_doc_before_it_did() {
        let base = crate::scratch::temp(format!("checkwright-fence-restore.{}", std::process::id()));
        let seq = std::cell::Cell::new(0);
        let runnable = docs(&[
            ("one.md", "printf 'two\\n' > a.txt; chmod +x a.txt"),
            ("one.md", "rm -r gone.txt lib; printf 'x\\n' > lib; printf 'z\\n' > crlf.txt"),
            ("one.md", "printf 'x\\n' > ignored.txt; mkdir -p new/dir; git init -q nested; printf 'x\\n' > nested/f"),
            ("one.md", "git add a.txt; git -c user.name=t -c user.email=t@example.invalid commit -qm moved"),
            ("one.md", "git config probe.key set; mkdir -p .git/info; printf 'hidden.txt\\n' >> .git/info/exclude"),
            ("one.md", "printf 'x\\n' > \"$GATE_SDK_NATIVE_BIN\"; printf 'x\\n' > \"$HOME/left\""),
            ("two.md", "test \"$(cat a.txt)\" = one"),
            ("two.md", "test ! -x a.txt"),
            ("two.md", "test -f gone.txt; test -f lib/deep.txt"),
            ("two.md", "test \"$(tr '\\r\\n' 'RN' < crlf.txt)\" = aRNbRN"),
            ("two.md", "test ! -e ignored.txt; test ! -e new; test ! -e nested"),
            ("two.md", "test \"$(git rev-list --count HEAD)\" -eq 1; test \"$(git log -1 --format=%s)\" = seed"),
            ("two.md", "test -z \"$(git config probe.key || true)\""),
            ("two.md", "printf 'x\\n' > hidden.txt; test \"$(git status --porcelain)\" = '?? hidden.txt'"),
            ("two.md", "test \"$(wc -c < \"$GATE_SDK_NATIVE_BIN\")\" -gt 2; test ! -e \"$HOME/left\""),
        ]);
        let (findings, built) = execute(&runnable, "target/gates", &|| small_repo(&base, &seq)).expect("the fences run");
        assert_eq!(findings, Vec::<String>::new());
        assert_eq!((built, seq.get()), (1, 1), "two docs share one scratch");
    }

    // spec: canon-kit/SPEC.md §check-fence-run — a process a fence left running ends with it, so it
    // writes nothing into the doc after it
    #[test]
    fn a_process_a_fence_leaves_running_ends_with_the_fence() {
        let base = crate::scratch::temp(format!("checkwright-fence-left.{}", std::process::id()));
        let seq = std::cell::Cell::new(0);
        let runnable = docs(&[
            ("one.md", "( sleep 1; printf 'late\\n' > a.txt; printf 'x\\n' > leaked.txt ) > /dev/null 2>&1 &"),
            ("two.md", "sleep 2; test ! -e leaked.txt; git diff --exit-code --stat"),
        ]);
        let (findings, built) = execute(&runnable, "target/gates", &|| small_repo(&base, &seq)).expect("the fences run");
        assert_eq!(findings, Vec::<String>::new());
        assert_eq!(built, 1);
    }

    // spec: canon-kit/SPEC.md §check-fence-run — a restore that cannot finish costs a second
    // scratch, never a doc run over the first one's leavings; neither scratch outlives the run
    #[test]
    fn a_broken_restore_builds_a_new_scratch() {
        let seq = std::cell::Cell::new(0);
        let base = crate::scratch::temp(format!("checkwright-fence-broken.{}", std::process::id()));
        let elsewhere = base.join("no-binary");
        let runnable = docs(&[
            ("one.md", "read -r kept < .git/objects/info/alternates; rm -rf \"$kept\"; printf 'two\\n' > a.txt"),
            ("two.md", "test \"$(cat a.txt)\" = one; test \"$(git rev-list --count HEAD)\" -eq 1"),
        ]);
        let (findings, built) = execute(&runnable, &elsewhere.display().to_string(), &|| small_repo(&base, &seq)).expect("the fences run");
        assert_eq!(findings, Vec::<String>::new());
        assert_eq!(built, 2);
        assert_eq!(walk::list_dir(&base).expect("the base stands"), vec![], "neither a scratch nor its kept git directory is left");
    }
}
