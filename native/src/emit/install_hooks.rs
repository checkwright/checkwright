// spec: gate-sdk/SPEC.md §install-hooks — the per-clone hook opt-in: place both hooks in the
// clone's git directory, point core.hooksPath at them, verify the git identity once, and report
// what was placed.
// spec: gate-sdk/SPEC.md §The non-gate arm — an `Arm::Run` because the contract is four-state and
// every code is load-bearing: `check-identity`'s 1 propagates through, and an emitting arm cannot
// carry it.
use super::hook_launcher;
use crate::exit::{self, Fault};
use crate::{proc, programs};
use crate::registry;
use crate::walk;
use std::path::{Path, PathBuf};

// spec: gate-sdk/SPEC.md §install-hooks — this arm's own names, then those its registry-resolved
// callee declares
pub const KNOBS: &[&str] = &[
    "GATE_SDK_GATES_DIR",
    "GATE_SDK_KIT_DIRS",
    "GATE_SDK_NATIVE_BIN",
    "GATE_SDK_POWERSHELL",
    "GATE_SDK_HOOKS_FOREIGN_PATH",
    "GATE_SDK_IDENTITY_FILE",
    "GATE_SDK_GIT_EMAIL_FILE",
    "GATE_SDK_GIT_REMOTES_FILE",
    "GATE_SDK_GIT_IDENTS_FILE",
    "GATE_SDK_GH_HOSTS_FILE",
    "GATE_SDK_GH_HOST",
];

const IDENTITY: &str = "check-identity";

const REFRESH: &str = "--refresh";

const FORCE: &str = "--force";

const FOREIGN_KNOB: &str = "GATE_SDK_HOOKS_FOREIGN_PATH";

// spec: gate-sdk/SPEC.md §The bin/-tool contract — the member takes two exclusive options, `--project`
// beside `--force`, and no positional, so any other token is a refusal before any knob resolves; usage
// itself lives on this arm's own front-end `case` arm, which the class gives every member holding one.
const USAGE: &str = "usage: --install-hooks [--refresh | [--force] [--project <absolute dir>]]
  --refresh re-places the hooks of a clone whose hooks directory holds a served hook and changes nothing else.
  --project places the hooks for the project in that directory, whose gates directory holds the registry, and
    names it in this clone's gate-project marker, so the clone's commits run that battery over this clone.
  --force chains the prior hooks directory whatever this arm reads there: one GATE_SDK_HOOKS_FOREIGN_PATH=refuse
    would refuse, one set after these hooks were placed, or one whose files name these hooks.
  Takes no other argument: the rest of the input is the GATE_SDK_* configuration.";

pub fn run(args: &[String]) -> i32 {
    finish(dispatch(args))
}

// spec: installer/SPEC.md §The project install — the project form hands the arm its directory, the
// pair already parsed by the one parser both callers read
pub fn run_project(dir: &str) -> i32 {
    finish(install(Some(dir.to_string()), &[]))
}

fn finish(done: Result<i32, Fault>) -> i32 {
    match done {
        Ok(code) => code,
        Err(e) => {
            eprintln!("install-hooks: {}", e);
            e.status()
        }
    }
}

// spec: gate-sdk/SPEC.md §install-hooks — the absent binary's refusal ends in the tree's own remedy,
// and under a designated project a relative path's names the absolute one the project owes
fn absent(bin: &str, project: Option<&str>) -> Fault {
    if let Some(project) = project.filter(|_| !walk::host_absolute(bin)) {
        return Fault::input(format!(
            "no gate binary at {} — GATE_SDK_NATIVE_BIN is relative, so it is read from this directory and not from the project {}; set it to the binary's absolute path in the project's gate-sdk knob file",
            bin, project
        ));
    }
    match walk::knob_scalar("GATE_SDK_NATIVE_CRATE") {
        Ok(crate_dir) => Fault::input(format!(
            "no gate binary at {} — {}",
            bin,
            crate::installer::lock::absent_bin_remedy(Path::new("."), &crate_dir)
        )),
        Err(e) => Fault::refused(e),
    }
}

// spec: gate-sdk/SPEC.md §install-hooks — the hooks directory `--refresh` re-places into: `None`
// off the work-tree top, where the binary's path and the directory would resolve against another
// tree, and where the directory holds no served hook, so a refresh never opts a clone in
fn refresh_target(here: &str) -> Result<Option<PathBuf>, Fault> {
    let Some(top) = walk::toplevel_in_opt(here).map_err(Fault::tool)? else {
        return Ok(None);
    };
    if !hook_launcher::same_dir(Path::new(&top), Path::new(here)) {
        return Ok(None);
    }
    match hook_launcher::hooks_dir(here).map_err(Fault::refused)? {
        Some(dir) if hook_launcher::holds_served(&dir) => Ok(Some(dir)),
        _ => Ok(None),
    }
}

// spec: gate-sdk/SPEC.md §install-hooks — the second line where the key names another directory or
// none, since the placed hooks then run only where another tool's hooks start them
fn held_key_line(here: &str, hooks_dir: &Path) -> Result<Option<String>, Fault> {
    if hook_launcher::opted_in(here, hooks_dir).map_err(Fault::refused)? {
        return Ok(None);
    }
    Ok(Some(match hook_launcher::hooks_path(here).map_err(Fault::refused)? {
        Some(v) => format!(
            "install-hooks: core.hooksPath names {}, so these hooks run only where that directory's hooks start them",
            v
        ),
        None => "install-hooks: core.hooksPath is unset, so these hooks run only where another tool's hooks start them"
            .to_string(),
    }))
}

// spec: gate-sdk/SPEC.md §install-hooks — the files re-placed and nothing else: no config write, no
// identity rung, no receipt
fn refresh() -> Result<i32, Fault> {
    let here = walk::cwd().map_err(Fault::tool)?;
    let Some(hooks_dir) = refresh_target(&here)? else {
        return Ok(0);
    };
    // spec: gate-sdk/SPEC.md §install-hooks — a linked worktree's build is not the binary the clone's
    // shared hooks are placed from
    if let Some(main) = walk::linked_checkout() {
        let main = main.unwrap_or_else(|| "the main checkout".to_string());
        println!("install-hooks: this linked worktree shares the clone's hooks, so they were left as placed; run --install-hooks --refresh in {} to re-place them", main);
        return Ok(0);
    }
    let designated = walk::designation().map_err(Fault::refused)?;
    let bin = walk::knob_scalar("GATE_SDK_NATIVE_BIN").map_err(Fault::refused)?;
    if !Path::new(&bin).is_file() {
        return Err(absent(&bin, designated.as_ref().map(|(root, _)| root.as_str())));
    }
    refresh_place(Path::new(&bin), &hooks_dir)?;
    println!("install-hooks: refreshed {}", hooks_dir.display());
    if let Some(line) = held_key_line(&here, &hooks_dir)? {
        println!("{}", line);
    }
    Ok(0)
}

fn refresh_place(bin: &Path, hooks_dir: &Path) -> Result<(), Fault> {
    let chain = hook_launcher::read_chain(hooks_dir).map_err(Fault::input)?;
    place(bin, hooks_dir, &recorded_forwards(chain.as_ref())?).map_err(Fault::tool)
}

// spec: gate-sdk/SPEC.md §install-hooks — a re-run and `--refresh` place a forwarding hook for each
// live hook the recorded directory holds now, so one added there since is reached
fn recorded_forwards(chain: Option<&hook_launcher::Chain>) -> Result<Vec<String>, Fault> {
    match chain {
        Some(c) => Ok(forwarded(&live_hooks(&c.dir).map_err(Fault::input)?)),
        None => Ok(Vec::new()),
    }
}

// spec: gate-sdk/SPEC.md §install-hooks — the hooks a forwarding hook serves: each live hook the
// gates do not serve, its suffix removed, once
fn forwarded(live: &[String]) -> Vec<String> {
    let mut out: Vec<String> = live
        .iter()
        .map(|n| hook_launcher::stem(n).to_string())
        .filter(|s| !hook_launcher::SERVED.contains(&s.as_str()))
        .collect();
    out.dedup();
    out
}

// spec: gate-sdk/SPEC.md §install-hooks — what a bare run writes beside the placed hooks
struct Plan {
    record: Option<String>,
    forwards: Vec<String>,
    chained: Option<(PathBuf, Vec<String>)>,
    replaced: Option<String>,
    restore: Option<hook_launcher::Chain>,
    keep: Option<Keep>,
    earlier: Option<String>,
}

impl Plan {
    fn keeping(keep: Keep, forwards: Vec<String>) -> Plan {
        Plan { record: None, forwards, chained: None, replaced: None, restore: None, keep: Some(keep), earlier: None }
    }
}

// spec: gate-sdk/SPEC.md §install-hooks — the directory that keeps the key and its file naming ours;
// `idle` is each served hook it holds no live hook for, `chain` what becomes of an earlier record, and
// `value` the key as configured, none for git's default directory
struct Keep {
    dir: PathBuf,
    file: String,
    idle: Vec<&'static str>,
    rekey: Option<Rekey>,
    chain: Earlier,
    value: Option<String>,
}

// spec: gate-sdk/SPEC.md §install-hooks — an earlier run's record: none, one this run removes, or
// one it leaves, naming a directory whose hooks still run behind ours or one that holds none
#[derive(Debug, PartialEq)]
enum Earlier {
    None,
    Removed,
    Behind(PathBuf),
    Idle,
}

// spec: gate-sdk/SPEC.md §install-hooks — the one restore this arm writes, the record's value
struct Rekey {
    top: String,
    restore: String,
}

fn keep_line(keep: &Keep, hooks_dir: &Path) -> String {
    let (what, at) = match &keep.value {
        Some(value) => ("core.hooksPath", value.clone()),
        None => ("git's default directory", keep.dir.display().to_string()),
    };
    format!(
        "install-hooks: {} stays at {}, whose {} names {}; git starts that directory's hooks first, and the gates run only where they start ours (--force chains it instead){}{}",
        what,
        at,
        keep.file,
        hooks_dir.display(),
        keep.idle.iter().map(|h| format!("; it holds no live {}, so no {} gate runs", h, h)).collect::<String>(),
        match &keep.chain {
            Earlier::None | Earlier::Idle => String::new(),
            Earlier::Removed => "; the earlier chain was removed".to_string(),
            Earlier::Behind(dir) => format!("; the hooks of {} still run behind ours", dir.display()),
        }
    )
}

// spec: gate-sdk/SPEC.md §install-hooks — where the hooks run: in every worktree once the key is ours,
// and under a kept key no claim past the directory, with a relative one's gap named
fn reach_line(keep: Option<&Keep>) -> String {
    const BARE: &str = "a worktree with no registry commits with no gate run (gate-sdk/SPEC.md §git-hook)";
    match keep.map(|k| k.value.as_deref().filter(|v| walk::path_root(v).is_none())) {
        None => format!("install-hooks: these hooks run in every worktree of this clone; {}", BARE),
        Some(None) => format!("install-hooks: {}", BARE),
        Some(Some(value)) => format!(
            "install-hooks: core.hooksPath is relative, so a worktree without {} runs no hooks, the gates included; {}",
            value, BARE
        ),
    }
}

// spec: gate-sdk/SPEC.md §install-hooks — a project named on the command line holds a registry under
// its gates directory, else nothing is placed
fn project_registry(dir: &str) -> Result<(), Fault> {
    let list = registry::list_path(&crate::knobs::gates_dir());
    if Path::new(&list).is_file() {
        return Ok(());
    }
    Err(Fault::refused(format!(
        "{} names {}, which holds no registry at {}, so its battery cannot run — nothing was placed\n  help: name the directory whose gates directory holds the registry",
        walk::PROJECT_FLAG, dir, list
    )))
}

// spec: gate-sdk/SPEC.md §install-hooks — the marker written before the hooks are wired, so a failed
// write leaves no hook running without the project it names
fn write_marker(here: &str, root: &str) -> Result<String, Fault> {
    let path = walk::marker_path(here)
        .ok_or_else(|| Fault::refused("not inside a git repository — there is no clone to write the marker in"))?;
    std::fs::write(&path, format!("{}\n", root))
        .map_err(|e| Fault::tool(format!("cannot write the marker {}: {} — nothing was placed", path, e)))?;
    Ok(path)
}

fn dispatch(args: &[String]) -> Result<i32, Fault> {
    if args.first().map(String::as_str) == Some(REFRESH) {
        return match args.get(1) {
            Some(a) => Err(Fault::usage(format!("{} takes no arguments (got: {})\n{}", REFRESH, a, USAGE))),
            None => refresh(),
        };
    }
    let (project, args) = walk::take_project_pair(args).map_err(|m| Fault::usage(format!("{}\n{}", m, USAGE)))?;
    install(project, &args)
}

fn install(project: Option<String>, args: &[String]) -> Result<i32, Fault> {
    walk::set_project_token(project.as_deref());
    let designated = walk::designation().map_err(Fault::refused)?;
    if let Some(dir) = &project {
        project_registry(dir)?;
    }
    let force = args.first().map(String::as_str) == Some(FORCE);
    let args = if force { &args[1..] } else { args };
    if force && args.first().map(String::as_str) == Some(REFRESH) {
        return Err(Fault::usage(format!("{} and {} are exclusive\n{}", FORCE, REFRESH, USAGE)));
    }
    let surplus = super::file_survey::positionals(args, "argument")
        .map_err(|e| Fault::usage(format!("{}\n{}", e, USAGE)))?;
    if let Some(a) = surplus.first() {
        return Err(Fault::usage(format!("takes no arguments (got: {})\n{}", a, USAGE)));
    }

    // spec: gate-sdk/SPEC.md §install-hooks — both knobs and the hooks directory are resolved
    // before any write, so a configuration failure refuses without half-installing.
    let bin = walk::knob_scalar("GATE_SDK_NATIVE_BIN").map_err(Fault::refused)?;
    let gates_dir = walk::knob_scalar("GATE_SDK_GATES_DIR").map_err(Fault::refused)?;
    let refuse = refuses_foreign(&walk::knob_scalar(FOREIGN_KNOB).map_err(Fault::refused)?, force)?;
    if !Path::new(&bin).is_file() {
        return Err(absent(&bin, designated.as_ref().map(|(root, _)| root.as_str())));
    }
    let here = walk::cwd().map_err(Fault::tool)?;
    let hooks_dir = hook_launcher::hooks_dir(&here).map_err(Fault::refused)?.ok_or_else(|| {
        Fault::refused("not inside a git repository — there is no clone to place the hooks in")
    })?;
    let mut plan = plan(&here, &hooks_dir, &bin, refuse, force)?;
    let marker = match (&project, &designated) {
        (Some(_), Some((root, _))) => Some(write_marker(&here, root)?),
        _ => walk::marker_in(&here).map_err(Fault::input)?.map(|(_, path)| path),
    };

    wire(Path::new(&bin), &hooks_dir, &mut plan)?;
    if let Some(keep) = &plan.keep {
        println!("{}", keep_line(keep, &hooks_dir));
    }
    if let Some((dir, names)) = &plan.chained {
        println!("{}", chain_line(dir, names, &hooks_dir));
    }
    if let Some(value) = &plan.replaced {
        println!(
            "install-hooks: core.hooksPath was {}, which holds no hook git runs; this clone now runs {}",
            value,
            hooks_dir.display()
        );
    }
    if let Some(line) = &plan.earlier {
        println!("{}", line);
    }
    // spec: gate-sdk/SPEC.md §install-hooks — an unwired clone is no opt-in: the refusal comes
    // ahead of the receipt, which would read as one
    if plan.keep.is_none() {
        config("core.hooksPath", &hooks_dir.display().to_string()).map_err(|e| {
            Fault::tool(format!(
                "{} — the hooks are placed in {} and git is not pointed at them, so no hook runs; clear the cause and re-run",
                e,
                hooks_dir.display()
            ))
        })?;
        if let Some(line) = unmoved_key(&here, &hooks_dir)? {
            return Err(Fault::tool(line));
        }
    }
    // spec: gate-sdk/SPEC.md §install-hooks — the blame guard stays a file-existence test, so a
    // consumer without the file gets the same one-line output it always got; its failed write is
    // reported and the status unmoved, since no hook depends on it.
    if Path::new(".git-blame-ignore-revs").is_file() {
        if let Err(e) = config("blame.ignoreRevsFile", ".git-blame-ignore-revs") {
            eprintln!("install-hooks: {}", e);
        }
    }

    // spec: gate-sdk/SPEC.md §install-hooks — the receipt prints whatever the rung returned: a
    // failed verification still tells the session which hooks the wiring enabled, and the status
    // is what carries the finding.
    let identity_rc = identity_rung(&gates_dir);

    println!("{}", reach_line(plan.keep.as_ref()));
    println!("Active hooks:");
    for (name, _) in walk::list_dir(&hooks_dir).unwrap_or_default() {
        println!("  {}", name);
    }
    println!();
    match &plan.keep {
        Some(keep) => println!("Disable with:  remove the path {} from {}", hooks_dir.display(), walk::child(&keep.dir, &keep.file).display()),
        None => println!("Disable with:  {}", hook_launcher::restore_line(plan.restore.as_ref())),
    }
    if another_key(&here, &plan) {
        println!("          then:  delete the hooks directory {}", hooks_dir.display());
    }
    if let Some(path) = marker {
        println!("          then:  delete the marker {}", path);
    }
    Ok(identity_rc)
}

// spec: gate-sdk/SPEC.md §install-hooks — whether another value of the key answers once the off switch
// has run: the kept or restored one, or one a second scope sets
fn another_key(here: &str, plan: &Plan) -> bool {
    let kept = plan.keep.as_ref().is_some_and(|k| k.value.is_some());
    let restored = plan.restore.as_ref().is_some_and(|c| !c.restore.is_empty());
    let set = || proc::run(&programs::GIT, &["-C", here, "config", "--null", "--get-all", "core.hooksPath"]);
    let second = || set().is_ok_and(|got| got.stdout().is_some_and(|v| v.iter().filter(|b| **b == 0).count() > 1));
    kept || restored || (plan.keep.is_none() && second())
}

// spec: gate-sdk/SPEC.md §install-hooks — whether a directory keeps the key, read past under `--force`,
// where a file that cannot be read counts as naming ours
fn starts_ours(dir: &Path, live: &[String], hooks_dir: &Path) -> Result<Option<String>, Fault> {
    hook_launcher::starts_ours(dir, live, hooks_dir).map_err(|e| {
        Fault::input(format!("{} — nothing placed\n  help: make it readable, or re-run --install-hooks --force to chain that directory unread", e))
    })
}

fn forced_over(dir: &Path, hooks_dir: &Path) -> bool {
    hook_launcher::names_hooks(dir, hooks_dir).map_or(true, |named| named.is_some())
}

// spec: gate-sdk/SPEC.md §install-hooks — a re-run where the key names ours: a recorded directory that
// would keep the key is unchained, unless `--force` wrote the record, or writes it now
fn plan_rerun(top: &str, hooks_dir: &Path, force: bool) -> Result<Plan, Fault> {
    let chain = hook_launcher::read_chain(hooks_dir).map_err(Fault::input)?;
    let mut record = None;
    if let Some(c) = chain.as_ref().filter(|c| !c.forced) {
        if force {
            if forced_over(&c.dir, hooks_dir) {
                record = Some(record_text(&c.dir, &c.restore, true).map_err(Fault::refused)?);
            }
        } else {
            let live = live_hooks(&c.dir).map_err(Fault::input)?;
            if let Some(file) = starts_ours(&c.dir, &live, hooks_dir)? {
                let rekey = Some(Rekey { top: top.to_string(), restore: c.restore.clone() });
                let idle = hook_launcher::uncovered(&live);
                let keep = Keep { dir: c.dir.clone(), file, idle, rekey, chain: Earlier::Removed, value: None };
                return Ok(Plan::keeping(keep, Vec::new()));
            }
        }
    }
    let forwards = recorded_forwards(chain.as_ref())?;
    Ok(Plan { record, forwards, chained: None, replaced: None, restore: chain, keep: None, earlier: None })
}

// spec: gate-sdk/SPEC.md §install-hooks — the record goes where it names the kept directory or one
// that would keep the key; any other stays, so that tool's hooks still run behind ours
fn plan_keep(mut keep: Keep, hooks_dir: &Path) -> Result<Plan, Fault> {
    let Some(c) = hook_launcher::read_chain(hooks_dir).map_err(Fault::input)? else {
        return Ok(Plan::keeping(keep, Vec::new()));
    };
    let live = live_hooks(&c.dir).map_err(Fault::input)?;
    if !c.forced && (hook_launcher::same_dir(&c.dir, &keep.dir) || starts_ours(&c.dir, &live, hooks_dir)?.is_some()) {
        keep.chain = Earlier::Removed;
        return Ok(Plan::keeping(keep, Vec::new()));
    }
    keep.chain = if live.is_empty() { Earlier::Idle } else { Earlier::Behind(c.dir) };
    Ok(Plan::keeping(keep, forwarded(&live)))
}

// spec: gate-sdk/SPEC.md §install-hooks — the prior a run plans over: from a linked worktree, a relative
// key names the directory git starts in the main checkout, where that one holds a live hook
fn clone_prior(top: &str, hooks_dir: &Path) -> Result<Prior, Fault> {
    let here = prior_fault(top, hooks_dir)?;
    let value = match &here {
        Prior::Quiet { set: Some(v), .. } | Prior::Live { set: Some(v), .. } if walk::path_root(v).is_none() => v,
        _ => return Ok(here),
    };
    let main = walk::main_working_tree_in(top)
        .filter(|m| Path::new(m).is_dir() && !hook_launcher::same_dir(Path::new(m), Path::new(top)));
    let Some(main) = main else {
        return Ok(here);
    };
    match prior_fault(&main, hooks_dir)? {
        Prior::Live { dir, names, set } if set.as_ref() == Some(value) => Ok(Prior::Live { dir, names, set }),
        _ => Ok(here),
    }
}

// spec: gate-sdk/SPEC.md §install-hooks — an earlier record naming another directory whose hooks are live
fn recorded_elsewhere(dir: &Path, hooks_dir: &Path) -> Result<Option<(PathBuf, Vec<String>)>, Fault> {
    let Some(c) = hook_launcher::read_chain(hooks_dir).map_err(Fault::input)? else {
        return Ok(None);
    };
    if hook_launcher::same_dir(&c.dir, dir) {
        return Ok(None);
    }
    let live = live_hooks(&c.dir).map_err(Fault::input)?;
    Ok((!live.is_empty()).then_some((c.dir, live)))
}

// spec: gate-sdk/SPEC.md §install-hooks — the key read back after the write: a scope that answers ahead
// of the clone's own leaves git on another directory, which is no opt-in
fn unmoved_key(here: &str, hooks_dir: &Path) -> Result<Option<String>, Fault> {
    let top = walk::toplevel_in_opt(here).map_err(Fault::tool)?.unwrap_or_else(|| here.to_string());
    match prior_fault(&top, hooks_dir)? {
        Prior::Own => Ok(None),
        Prior::Quiet { dir, set } | Prior::Live { dir, set, .. } => Ok(Some(format!(
            "core.hooksPath still reads '{}' at {}, which answers ahead of the value written for this clone, so git starts no hook placed in {} from here\n  help: unset the key at that scope, then re-run --install-hooks; or call the gates from that directory's own hooks with --git-hook.",
            set.unwrap_or_else(|| dir.display().to_string()),
            origin(&top),
            hooks_dir.display()
        ))),
    }
}

// spec: gate-sdk/SPEC.md §install-hooks — a directory that starts ours keeps the key ahead of either
// refusal, and the foreign-path refusal speaks ahead of the unrecorded one
fn plan(here: &str, hooks_dir: &Path, bin: &str, refuse: bool, force: bool) -> Result<Plan, Fault> {
    let top = walk::toplevel_in_opt(here).map_err(Fault::tool)?.unwrap_or_else(|| here.to_string());
    let prior = clone_prior(&top, hooks_dir)?;
    if let Some(was) = strayed(&prior) {
        return plan_strayed(&top, was, hooks_dir, bin, force);
    }
    let (dir, set, names) = match prior {
        Prior::Own => return plan_rerun(&top, hooks_dir, force),
        Prior::Quiet { dir, set } => (dir, set, None),
        Prior::Live { dir, names, set } => (dir, set, Some(names)),
    };
    let recorded = hook_launcher::read_chain(hooks_dir).ok().flatten().filter(|c| hook_launcher::same_dir(&c.dir, &dir));
    let forced = if force { forced_over(&dir, hooks_dir) } else { recorded.as_ref().is_some_and(|c| c.forced) };
    if let Some(live) = names.as_ref().filter(|_| !force && !forced) {
        if let Some(file) = starts_ours(&dir, live, hooks_dir)? {
            let idle = hook_launcher::uncovered(live);
            return plan_keep(Keep { dir, file, idle, rekey: None, chain: Earlier::None, value: set }, hooks_dir);
        }
    }
    if let Some(value) = set.as_ref().filter(|_| refuse) {
        return Err(Fault::refused(foreign_refusal(value, &origin(&top), bin)));
    }
    if let (Some(value), Some(names)) = (&set, &names) {
        if !force && recorded.is_none() && hook_launcher::holds_served(hooks_dir) {
            return Err(Fault::refused(unrecorded_refusal(value, &origin(&top), names, bin)));
        }
    }
    // spec: gate-sdk/SPEC.md §install-hooks — a key on a directory with no live hook replaces no live
    // record: the run plans as one whose key names ours, and one that does replace a record names it
    let earlier = match (&names, recorded_elsewhere(&dir, hooks_dir)) {
        (None, Ok(Some((held, live)))) => {
            let mut plan = plan_rerun(&top, hooks_dir, force)?;
            if plan.keep.is_none() {
                plan.replaced = set;
                plan.earlier = Some(format!(
                    "install-hooks: the hooks of {} ({}), chained earlier, still run from {}",
                    held.display(),
                    live.join(", "),
                    hooks_dir.display()
                ));
            }
            return Ok(plan);
        }
        (_, Err(e)) => return Err(e),
        (Some(_), Ok(Some((held, live)))) => Some(format!(
            "install-hooks: the hooks of {} ({}), chained earlier, no longer run: the record now names {}",
            held.display(),
            live.join(", "),
            dir.display()
        )),
        _ => None,
    };
    let replaced = set.filter(|_| names.is_none());
    let plan = plan_record(hook_launcher::Chain { dir, restore: local_hooks_path(&top)?, forced }, names, bin)?;
    Ok(Plan { replaced, earlier, ..plan })
}

// spec: gate-sdk/SPEC.md §install-hooks — the directory a key names where it is another clone's hooks
// directory of ours, or this clone's own before it moved: an absolute path whose parent is a git
// directory or, gone, is spelled as one
fn strayed(prior: &Prior) -> Option<&Path> {
    let (Prior::Quiet { dir, set: Some(key) } | Prior::Live { dir, set: Some(key), .. }) = prior else {
        return None;
    };
    walk::path_root(key)?;
    let git = dir.parent().filter(|_| dir.file_name().is_some_and(|n| n == hook_launcher::DIR))?;
    let clone = if git.exists() {
        walk::child(git, "HEAD").is_file()
    } else {
        git.components().any(|c| c.as_os_str() == ".git") || git.to_string_lossy().ends_with(".git")
    };
    clone.then_some(dir)
}

// spec: gate-sdk/SPEC.md §install-hooks — such a key is re-pointed: this clone's own record is kept, a
// directory it names in the other clone read as the same one in this clone
fn plan_strayed(top: &str, was: &Path, hooks_dir: &Path, bin: &str, force: bool) -> Result<Plan, Fault> {
    let (git, other) = (hooks_dir.parent(), was.parent());
    let default = hook_launcher::Chain { dir: hooks_dir.with_file_name("hooks"), restore: String::new(), forced: false };
    let held = hook_launcher::read_chain(hooks_dir).map_err(Fault::input)?;
    let mut chain = held.filter(|c| c.dir != was).unwrap_or(default);
    for (from, to) in [(other, git), (other.and_then(Path::parent), git.and_then(Path::parent))] {
        if let (Some(Ok(rest)), Some(to)) = (from.map(|f| chain.dir.strip_prefix(f)), to) {
            chain.dir = to.join(rest);
            break;
        }
    }
    if force {
        chain.forced = forced_over(&chain.dir, hooks_dir);
    }
    let live = live_hooks(&chain.dir).map_err(Fault::input)?;
    if let Some(file) = if chain.forced { None } else { starts_ours(&chain.dir, &live, hooks_dir)? } {
        let rekey = Some(Rekey { top: top.to_string(), restore: chain.restore });
        let idle = hook_launcher::uncovered(&live);
        return Ok(Plan::keeping(Keep { dir: chain.dir, file, idle, rekey, chain: Earlier::Removed, value: None }, Vec::new()));
    }
    let plan = plan_record(chain, (!live.is_empty()).then_some(live), bin)?;
    let earlier = Some(format!(
        "install-hooks: core.hooksPath named {}, the hooks directory of another clone or of this one before it moved; it now names {}",
        was.display(),
        hooks_dir.display()
    ));
    Ok(Plan { earlier, ..plan })
}

pub(crate) enum Elsewhere {
    Empty,
    Started { dir: PathBuf, file: PathBuf, named: bool, idle: Vec<hook_launcher::Start> },
    PassedOver { value: String, strayed: bool },
}

// spec: installer/SPEC.md §doctor — the key that keeps git from the placed hooks, or the directory git
// starts hooks from instead where one of them calls ours, with each served hook no call was found for;
// `named` is a file holding our directory's path, `strayed` a key a bare run re-points
pub(crate) fn elsewhere(root: &str, hooks_dir: &Path) -> Option<Elsewhere> {
    let top = walk::toplevel_in_opt(root).ok()?.unwrap_or_else(|| root.to_string());
    let prior = match prior_fault(&top, hooks_dir) {
        Ok(prior) => prior,
        Err(e) => return (e.message == EMPTY_REFUSAL).then_some(Elsewhere::Empty),
    };
    let strayed = strayed(&prior).is_some();
    let (dir, names, set) = match prior {
        Prior::Live { dir, names, set } if !strayed => (dir, names, set),
        Prior::Live { set, .. } | Prior::Quiet { set, .. } => return set.map(|value| Elsewhere::PassedOver { value, strayed }),
        Prior::Own => return None,
    };
    let starts = hook_launcher::starts(Path::new(&top), &dir, &names);
    let Some(file) = starts.iter().find_map(|s| s.found.clone()) else {
        return set.map(|value| Elsewhere::PassedOver { value, strayed });
    };
    let named = hook_launcher::holds_path(&file, hooks_dir).unwrap_or(false);
    Some(Elsewhere::Started { dir, file, named, idle: starts.into_iter().filter(|s| s.found.is_none()).collect() })
}

fn plan_record(chain: hook_launcher::Chain, names: Option<Vec<String>>, bin: &str) -> Result<Plan, Fault> {
    let hook_launcher::Chain { dir, restore, forced } = chain;
    let chained = match names {
        None => None,
        Some(names) => {
            if !chain_probe() {
                return Err(Fault::refused(live_refusal(&dir, &names, bin)));
            }
            Some((dir.clone(), names))
        }
    };
    if hook_launcher::Shell::host() == hook_launcher::Shell::PowerShell {
        if let Some(refusal) = powershell_altered(&restore) {
            return Err(Fault::refused(refusal));
        }
    }
    let record = record_text(&dir, &restore, forced).map_err(Fault::refused)?;
    let forwards = chained.as_ref().map(|(_, names)| forwarded(names)).unwrap_or_default();
    Ok(Plan {
        record: Some(record),
        forwards,
        chained,
        replaced: None,
        restore: Some(hook_launcher::Chain { dir, restore, forced }),
        keep: None,
        earlier: None,
    })
}

fn set_local(top: &str, value: &str) -> Result<(), String> {
    let args: &[&str] = if value.is_empty() {
        &["-C", top, "config", "--local", "--unset", "core.hooksPath"]
    } else {
        &["-C", top, "config", "--local", "core.hooksPath", value]
    };
    let done = proc::run(&programs::GIT, args)?;
    // spec: gate-sdk/SPEC.md §install-hooks — git's status for a key the scope does not set, which is
    // the state asked for; a key it could not move is caught where the restored key is resolved
    const NOTHING_TO_UNSET: i32 = 5;
    match done.code() {
        Some(0) => Ok(()),
        Some(NOTHING_TO_UNSET) if value.is_empty() => Ok(()),
        _ => Err(format!("could not restore core.hooksPath ({})", done.failure_report().unwrap_or_default())),
    }
}

// spec: gate-sdk/SPEC.md §install-hooks — the restored key is resolved before the chain goes, and one
// that does not name the recorded directory is put back; the answer is the key as it ends, none
// where it ends unset
fn restore_key(rekey: &Rekey, dir: &Path, hooks_dir: &Path) -> Result<Option<String>, Fault> {
    let unmoved = format!("the hooks are placed in {}, and core.hooksPath and the chain are as they were", hooks_dir.display());
    let found = local_hooks_path(&rekey.top)?;
    set_local(&rekey.top, &rekey.restore)
        .map_err(|e| Fault::tool(format!("{} — {}; clear the cause and re-run to finish", e, unmoved)))?;
    let resolved = clone_prior(&rekey.top, hooks_dir);
    let gives = match &resolved {
        Ok(Prior::Quiet { dir: at, set } | Prior::Live { dir: at, set, .. }) if hook_launcher::same_dir(at, dir) => {
            return Ok(set.clone());
        }
        Ok(Prior::Quiet { dir: at, .. } | Prior::Live { dir: at, .. }) => at.display().to_string(),
        Ok(Prior::Own) => hooks_dir.display().to_string(),
        Err(e) => format!("no directory ({})", e.lines().next().unwrap_or_default()),
    };
    set_local(&rekey.top, &found).map_err(|e| Fault::tool(format!("{} — the hooks are placed in {} and the chain is as it was, and core.hooksPath was to go back to '{}'; set it yourself, then re-run", e, hooks_dir.display(), found)))?;
    Err(Fault::refused(format!(
        "the chained directory {} names these hooks, so the chain may be a loop, and restoring core.hooksPath to its recorded value names {} instead — {}\n  help: point core.hooksPath at {} yourself ('git config --show-origin --get core.hooksPath' names where it is set), then re-run --install-hooks to finish; or keep the chain with --install-hooks --force.",
        dir.display(),
        gives,
        unmoved,
        dir.display()
    )))
}

// spec: gate-sdk/SPEC.md §install-hooks — the forwarding hooks go before the record, since one with no
// record beside it parses arms
fn remove_chain(hooks_dir: &Path) -> Result<(), Fault> {
    let gone = |name: &str| {
        let file = hooks_dir.join(name);
        std::fs::remove_file(&file).map_err(|e| Fault::tool(format!("cannot remove {}: {}", file.display(), e)))
    };
    let held = walk::list_dir(hooks_dir).map_err(Fault::input)?;
    for (name, _) in &held {
        let hook = hook_launcher::stem(name);
        if hook_launcher::git_hook_named(name) && !hook_launcher::SERVED.contains(&hook) {
            gone(name)?;
        }
    }
    if held.iter().any(|(name, _)| name == hook_launcher::CHAIN) {
        gone(hook_launcher::CHAIN)?;
    }
    Ok(())
}

// spec: gate-sdk/SPEC.md §install-hooks — the record lands after the hooks and before git is
// pointed at them, so a failed write leaves no clone running hooks without it; a run that keeps the
// key restores it once its hooks are placed and drops the chain last, so no failed step silences a hook
fn wire(bin: &Path, hooks_dir: &Path, plan: &mut Plan) -> Result<(), Fault> {
    if let Some(keep) = &mut plan.keep {
        place(bin, hooks_dir, &plan.forwards).map_err(Fault::tool)?;
        if let Some(rekey) = &keep.rekey {
            keep.value = restore_key(rekey, &keep.dir, hooks_dir)?;
        }
        if matches!(keep.chain, Earlier::Behind(_) | Earlier::Idle) {
            return Ok(());
        }
        return remove_chain(hooks_dir).map_err(|e| Fault {
            message: format!(
                "{} — the hooks are placed in {} and git starts the hooks of {}, so only the earlier chain is left to remove; clear the cause and re-run to finish",
                e.message,
                hooks_dir.display(),
                keep.dir.display()
            ),
            ..e
        });
    }
    place(bin, hooks_dir, &plan.forwards).map_err(Fault::tool)?;
    let Some(text) = &plan.record else {
        return Ok(());
    };
    write_record(hooks_dir, text, &run_tag()).map_err(|e| {
        Fault::tool(format!(
            "{} — the hooks are placed in {} and core.hooksPath is as it was; clear the cause and re-run",
            e,
            hooks_dir.display()
        ))
    })
}

// spec: gate-sdk/SPEC.md §install-hooks — `core.hooksPath`'s local-scope value before the run, as
// git prints it, empty where that scope set none
fn local_hooks_path(top: &str) -> Result<String, Fault> {
    let got = proc::run(&programs::GIT, &["-C", top, "config", "--local", "--get", "core.hooksPath"])
        .map_err(Fault::tool)?;
    match (got.stdout(), got.code()) {
        (Some(out), _) => {
            let value = git_value(out);
            String::from_utf8(value.to_vec()).map_err(|_| {
                Fault::refused(not_utf8(
                    &format!("core.hooksPath is set locally to '{}'", walk::escaped_bytes(value)),
                    LOCAL_UNSET,
                ))
            })
        }
        (None, Some(1)) => Ok(String::new()),
        (None, _) => Err(Fault::tool(format!(
            "cannot read core.hooksPath ({})",
            got.failure_report().unwrap_or_default()
        ))),
    }
}

// spec: gate-sdk/SPEC.md §install-hooks — the record holds one value per line, so a value carrying a
// line break is refused before anything is placed
fn record_text(dir: &Path, restore: &str, forced: bool) -> Result<String, String> {
    let shown = dir.display().to_string();
    if let Some(v) = [shown.as_str(), restore].into_iter().find(|v| v.contains(['\n', '\r'])) {
        return Err(format!(
            "core.hooksPath names {:?}, which carries a line break the chain record cannot hold — nothing placed",
            v
        ));
    }
    let mut text = format!("{}{}\n{}{}\n", hook_launcher::CHAIN_DIR_KEY, shown, hook_launcher::CHAIN_RESTORE_KEY, restore);
    if forced {
        text.push_str(hook_launcher::CHAIN_FORCED);
        text.push('\n');
    }
    Ok(text)
}

// spec: gate-sdk/SPEC.md §install-hooks — on native Windows, the local values Windows PowerShell
// 5.1 hands git altered from the restore line, measured on the Windows leg: a double quote, and
// whitespace with a trailing backslash
fn powershell_altered(value: &str) -> Option<String> {
    let help = if value.contains('"') {
        "it carries a double quote, which Windows PowerShell 5.1 drops from the restore line's argument — nothing placed\n  help: respell it: Windows admits no double quote in a file name, so this value names no directory here; set core.hooksPath to the directory you mean, then re-run --install-hooks."
    } else if value.ends_with('\\') && value.contains(char::is_whitespace) {
        "it holds whitespace and ends in a backslash, which Windows PowerShell 5.1 turns into a double quote in the restore line's argument — nothing placed\n  help: respell it without the trailing backslash, which names the same directory, then re-run --install-hooks."
    } else {
        return None;
    };
    Some(format!("core.hooksPath is set locally to '{}', which the restore line cannot carry: {}", value, help))
}

// spec: gate-sdk/SPEC.md §install-hooks — the record is placed as a hook is: written under a sibling
// name and renamed over it, the sibling removed on every path
fn write_record(hooks_dir: &Path, text: &str, tag: &str) -> Result<(), String> {
    use std::io::Write;
    let dst = hooks_dir.join(hook_launcher::CHAIN);
    let staged = hooks_dir.join(format!("{}{}.{}", hook_launcher::CHAIN, STAGED_SUFFIX, tag));
    let written = std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&staged)
        .and_then(|mut f| f.write_all(text.as_bytes()))
        .map_err(|e| format!("cannot write the chain record {}: {}", staged.display(), e));
    let landed = written.and_then(|()| {
        std::fs::rename(&staged, &dst).map_err(|e| format!("cannot write the chain record {}: {}", dst.display(), e))
    });
    match (landed, remove_own(&staged)) {
        (Ok(()), None) => Ok(()),
        (Ok(()), Some(left)) => {
            eprintln!("install-hooks: {}", left);
            Ok(())
        }
        (Err(e), None) => Err(e),
        (Err(e), Some(left)) => Err(format!("{}; {}", e, left)),
    }
}

fn chain_line(dir: &Path, names: &[String], hooks_dir: &Path) -> String {
    format!(
        "install-hooks: this clone ran hooks from {} ({}); each now runs from {}, ahead of the gates where they share a hook; git now starts {} first",
        dir.display(),
        names.join(", "),
        hooks_dir.display(),
        hooks_dir.display()
    )
}

// spec: gate-sdk/SPEC.md §install-hooks — on native Windows a chained hook starts through `git hook
// run --to-stdin`, so a bare run over a live hook first asks this git to run one
#[cfg(windows)]
fn chain_probe() -> bool {
    let Ok(base) = proc::temp_base() else {
        return false;
    };
    let d = base.join(format!("checkwright-chain-probe.{}", run_tag()));
    let (empty, input) = (crate::walk::child(&d, "hooks"), crate::walk::child(&d, "stdin"));
    let ready = std::fs::create_dir_all(&empty).and_then(|()| std::fs::write(&input, ""));
    let ran = ready.is_ok()
        && proc::run(
            &programs::GIT,
            &[
                "-c",
                &format!("core.hooksPath={}", empty.display()),
                "hook",
                "run",
                "--ignore-missing",
                &format!("--to-stdin={}", input.display()),
                "pre-commit",
            ],
        )
        .is_ok_and(|c| c.code() == Some(0));
    let _ = std::fs::remove_dir_all(&d);
    ran
}

#[cfg(not(windows))]
fn chain_probe() -> bool {
    true
}

// spec: gate-sdk/SPEC.md §install-hooks — an empty value is set and names no hook, which the record's
// empty `restore=` cannot tell from no value, so it is refused rather than chained or recorded
const EMPTY_REFUSAL: &str = "core.hooksPath is set to the empty string, under which git finds no hook — nothing placed\n  help: unset it with 'git config --unset core.hooksPath' at the scope that set it ('git config --show-origin --get core.hooksPath' names it), or set it to the directory you meant, then re-run --install-hooks.";

// spec: gate-sdk/SPEC.md §install-hooks — git's value with the one line feed it appends stripped, so
// a line break the value keeps reaches the record's refusal
fn git_value(out: &[u8]) -> &[u8] {
    out.strip_suffix(b"\n").unwrap_or(out)
}

const EFFECTIVE_UNSET: &str = "unset it at the scope that set it ('git config --show-origin --get core.hooksPath' names it)";

const LOCAL_UNSET: &str = "unset it with 'git config --local --unset core.hooksPath'";

// spec: gate-sdk/SPEC.md §install-hooks — a value, or the prior directory it resolves to, that is not
// UTF-8 is refused: the record and the restore line carry UTF-8 alone
fn not_utf8(subject: &str, unset: &str) -> String {
    format!(
        "{}, which is not UTF-8, and the chain record and its restore line carry UTF-8 alone — nothing placed\n  help: rename the directory, or set core.hooksPath to a directory whose path is UTF-8, or {}, then re-run --install-hooks.",
        subject, unset
    )
}

// spec: gate-sdk/SPEC.md §install-hooks — the hooks directory git runs before this arm repoints it
// spec: installer/SPEC.md §init — also the directory a failed install commit's hook is named in
#[derive(Debug, PartialEq)]
pub(crate) enum Prior {
    Own,
    Quiet { dir: PathBuf, set: Option<String> },
    Live { dir: PathBuf, names: Vec<String>, set: Option<String> },
}

pub(crate) fn prior(here: &str, hooks_dir: &Path) -> Result<Prior, String> {
    prior_fault(here, hooks_dir).map_err(|f| f.message)
}

fn prior_fault(here: &str, hooks_dir: &Path) -> Result<Prior, Fault> {
    let top = walk::toplevel_in_opt(here).map_err(Fault::tool)?.unwrap_or_else(|| here.to_string());
    let got = proc::run(&programs::GIT, &["-C", &top, "config", "--path", "--get", "core.hooksPath"])
        .map_err(Fault::tool)?;
    let set = match (got.stdout(), got.code()) {
        (Some(out), _) => {
            let value = git_value(out);
            let value = String::from_utf8(value.to_vec()).map_err(|_| {
                Fault::refused(not_utf8(
                    &format!("core.hooksPath is set to '{}'", walk::escaped_bytes(value)),
                    EFFECTIVE_UNSET,
                ))
            })?;
            if value.is_empty() {
                return Err(Fault::refused(EMPTY_REFUSAL));
            }
            Some(value)
        }
        (None, Some(1)) => None,
        (None, _) => {
            return Err(Fault::tool(format!(
                "cannot read core.hooksPath ({})",
                got.failure_report().unwrap_or_default()
            )))
        }
    };
    let dir = match &set {
        Some(value) => PathBuf::from(walk::physical_against_strict(&top, value).map_err(|dir| {
            Fault::refused(not_utf8(
                &format!("core.hooksPath '{}' resolves to '{}'", value, walk::escaped_os(dir.as_os_str())),
                EFFECTIVE_UNSET,
            ))
        })?),
        None => {
            let out = proc::run(&programs::GIT, &["-C", &top, "rev-parse", "--git-path", "hooks"])
                .map_err(Fault::tool)?;
            let path = out.stdout().ok_or_else(|| {
                Fault::tool(format!(
                    "cannot resolve git's hooks directory ({})",
                    out.failure_report().unwrap_or_default()
                ))
            })?;
            // spec: gate-sdk/SPEC.md §install-hooks — an answer with no UTF-8 spelling names no prior
            // hooks directory, never a replaced spelling
            let path = std::str::from_utf8(path)
                .map_err(|_| Fault::refused(walk::not_utf8("git's hooks directory", &walk::escaped_bytes(path))))?;
            PathBuf::from(walk::physical_against(&top, path.trim()))
        }
    };
    if hook_launcher::same_dir(&dir, hooks_dir) {
        return Ok(Prior::Own);
    }
    let names = live_hooks(&dir).map_err(Fault::input)?;
    if names.is_empty() {
        Ok(Prior::Quiet { dir, set })
    } else {
        Ok(Prior::Live { dir, names, set })
    }
}

// spec: gate-sdk/SPEC.md §install-hooks — a live hook is a file git would run: a hook's name, a
// symlink followed, and the executable bit where the host has one
pub fn live_hooks(dir: &Path) -> Result<Vec<String>, String> {
    if !dir.is_dir() {
        return Ok(Vec::new());
    }
    let mut names: Vec<String> = walk::list_dir(dir)?
        .into_iter()
        .map(|(name, _)| name)
        .filter(|name| hook_launcher::git_hook_named(name) && proc::is_executable(&dir.join(name)))
        .collect();
    names.sort();
    Ok(names)
}

// spec: gate-sdk/SPEC.md §Layout and configuration — the knob takes its two values only, so a
// misspelt `refuse` refuses the run rather than reads as `chain`; `--force` lifts `refuse` alone
fn refuses_foreign(value: &str, force: bool) -> Result<bool, Fault> {
    match value {
        "chain" => Ok(false),
        "refuse" => Ok(!force),
        other => Err(Fault::refused(format!("{} must be chain|refuse (got '{}')", FOREIGN_KNOB, other))),
    }
}

// spec: gate-sdk/SPEC.md §install-hooks — the scope and file that set the effective value, as git
// names them
fn origin(top: &str) -> String {
    let got = proc::run(&programs::GIT, &["-C", top, "config", "--show-scope", "--show-origin", "--get", "core.hooksPath"]);
    let line = got.ok().and_then(|o| o.stdout().map(|s| String::from_utf8_lossy(s).into_owned())).unwrap_or_default();
    let mut fields = line.splitn(3, '\t');
    match (fields.next(), fields.next()) {
        (Some(scope), Some(file)) if !scope.is_empty() => format!("the {} scope, {}", scope, file),
        _ => "a scope git did not name".to_string(),
    }
}

fn foreign_refusal(value: &str, origin: &str, bin: &str) -> String {
    format!(
        "core.hooksPath is set to '{}' at {}, and {}=refuse leaves a foreign hooks path alone — nothing placed\n  help: call the gates from that directory's own hooks — '{} --git-hook pre-commit' from its pre-commit and '{} --git-hook commit-msg \"$1\"' from its commit-msg — so the tool managing it keeps the path; or re-run --install-hooks --force to chain it this once; or unset core.hooksPath at that scope, then re-run --install-hooks.",
        value, origin, FOREIGN_KNOB, bin, bin
    )
}

// spec: gate-sdk/SPEC.md §install-hooks — the refusal over a directory that took the key after our
// hooks were placed and that no record names
fn unrecorded_refusal(value: &str, origin: &str, names: &[String], bin: &str) -> String {
    format!(
        "core.hooksPath is set to '{}' at {}, after these hooks were placed, and that directory's hooks ({}) may start them by a pointer this arm cannot read, so chaining it could build a loop — nothing placed\n  help: call the gates from that directory's own hooks — '{} --git-hook pre-commit' from its pre-commit and '{} --git-hook commit-msg \"$1\"' from its commit-msg; or re-run --install-hooks --force to chain it where it does not start these hooks.",
        value,
        origin,
        names.join(", "),
        bin,
        bin
    )
}

// spec: gate-sdk/SPEC.md §install-hooks — the native Windows capability refusal: the directory, the
// hooks and the cause, then the routes
fn live_refusal(dir: &Path, names: &[String], bin: &str) -> String {
    format!(
        "this clone runs hooks from {} ({}), which this git cannot chain ('git hook run --to-stdin' is not available) — nothing placed\n  help: upgrade git, or call the gates from your hook manager — '{} --git-hook pre-commit' from its pre-commit and '{} --git-hook commit-msg <message-file>' from its commit-msg — or move those hooks aside or unset core.hooksPath, then re-run --install-hooks.",
        dir.display(),
        names.join(", "),
        bin,
        bin
    )
}

// spec: gate-sdk/SPEC.md §install-hooks — each served and forwarding hook is a hard link to the
// binary under the hook's name, else a copy, written under a sibling name and renamed over the
// hook, so a placement that fails leaves the hook already there in place
fn place(bin: &Path, dir: &Path, forwards: &[String]) -> Result<(), String> {
    place_as(bin, dir, forwards, &run_tag())
}

fn place_as(bin: &Path, dir: &Path, forwards: &[String], tag: &str) -> Result<(), String> {
    std::fs::create_dir_all(dir).map_err(|e| format!("cannot create {}: {}", dir.display(), e))?;
    for hook in hook_launcher::SERVED.iter().copied().chain(forwards.iter().map(String::as_str)) {
        let dst = dir.join(hook_launcher::file_name(hook));
        let staged = dir.join(staged_name(hook, tag));
        stage(bin, &staged)?;
        let renamed =
            std::fs::rename(&staged, &dst).map_err(|e| format!("cannot replace {}: {}", dst.display(), e));
        // spec: gate-sdk/SPEC.md §install-hooks — a rename between two links to one file succeeds
        // and moves nothing, so the sibling is removed on every path; a removal that fails is
        // reported, and moves the status only where the rename already had
        match (renamed, remove_own(&staged)) {
            (Ok(()), None) => {}
            (Ok(()), Some(left)) => eprintln!("install-hooks: {}", left),
            (Err(e), None) => return Err(e),
            (Err(e), Some(left)) => return Err(format!("{}; {}", e, left)),
        }
    }
    Ok(())
}

const STAGED_SUFFIX: &str = ".new";

// spec: gate-sdk/SPEC.md §install-hooks — the sibling's name carries the placing process's id and
// a value drawn at random per run, so a placement in another process-id namespace draws another
fn run_tag() -> String {
    use std::hash::{BuildHasher, Hasher};
    let drawn = std::collections::hash_map::RandomState::new().build_hasher().finish();
    format!("{}.{:016x}", std::process::id(), drawn)
}

fn staged_name(hook: &str, tag: &str) -> String {
    format!("{}{}.{}", hook_launcher::file_name(hook), STAGED_SUFFIX, tag)
}

// spec: gate-sdk/SPEC.md §install-hooks — the sibling is created, never opened or removed first: a
// name already there is another placement's, and the link and the copy both refuse it. A stage
// that fails leaves nothing of its own behind
fn stage(bin: &Path, staged: &Path) -> Result<(), String> {
    if std::fs::hard_link(bin, staged).is_err() {
        copy_new(bin, staged)
            .map_err(|e| format!("cannot place {} from {}: {}", staged.display(), bin.display(), e))?;
    }
    crate::install::make_executable(staged).map_err(|e| match remove_own(staged) {
        Some(left) => format!("{}; {}", e, left),
        None => e,
    })
}

fn remove_own(staged: &Path) -> Option<String> {
    match std::fs::remove_file(staged) {
        Ok(()) => None,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => None,
        Err(e) => Some(format!(
            "cannot remove {}: {} — it serves no hook; delete it by hand",
            staged.display(),
            e
        )),
    }
}

// spec: gate-sdk/SPEC.md §install-hooks — the copy creates its file and never opens a name already
// there: a sibling there may be a link to the file the placed hooks serve, and a write through it
// would replace or truncate them. A copy cut short removes its file or names it in the refusal
fn copy_new(bin: &Path, staged: &Path) -> std::io::Result<()> {
    copy_from(&mut std::fs::File::open(bin)?, staged)
}

fn copy_from(src: &mut impl std::io::Read, staged: &Path) -> std::io::Result<()> {
    let mut dst = std::fs::OpenOptions::new().write(true).create_new(true).open(staged)?;
    let copied = std::io::copy(src, &mut dst).map(|_| ());
    drop(dst);
    copied.map_err(|e| match remove_own(staged) {
        Some(left) => std::io::Error::new(e.kind(), format!("{}; {}", e, left)),
        None => e,
    })
}

fn config(key: &str, value: &str) -> Result<(), String> {
    let c = proc::run(&programs::GIT, &["config", key, value])?;
    if c.stdout().is_none() {
        return Err(format!("could not set {} ({})", key, c.failure_report().unwrap_or_default()));
    }
    println!("Installed: {} = {}", key, value);
    Ok(())
}

// spec: gate-sdk/SPEC.md §install-hooks — the apply-and-verify rung. The gate is resolved through
// the registry so a consumer shadow wins; an in-process call by name would resolve the *crate's*
// member and silently stop honouring it, which narrows a consumer-facing seam.
fn identity_rung(gates_dir: &str) -> i32 {
    let roots = match walk::kit_roots_abs() {
        Ok(r) => r,
        Err(e) => {
            eprintln!("install-hooks: {}", e);
            return exit::REFUSED;
        }
    };
    let dirs = registry::resolve_dirs(gates_dir, &roots);
    // spec: gate-sdk/SPEC.md §install-hooks — resolving nowhere is a silent skip at the wiring's
    // own status, which a consumer shipping no such gate is entitled to; anything else that
    // cannot be dispatched fails the opt-in rather than being waved through.
    let Some(src) = registry::resolve(IDENTITY, &dirs) else {
        return 0;
    };
    println!();
    println!("Verifying git identity ({})…", IDENTITY);
    // spec: gate-sdk/SPEC.md §run-gates — a descriptor re-execs this binary as a child rather than
    // calling the member in process, on that section's fault-isolation ground
    // spec: gate-sdk/SPEC.md §install-hooks — a consumer shadow is that consumer's rule and this arm
    // is not entitled to substitute its own, so it is started as the battery starts it, with its two
    // streams in the caller's terminal and its status propagated.
    let exe = match crate::proc::self_image() {
        Ok(p) => p.display().to_string(),
        Err(e) => {
            eprintln!("install-hooks: cannot resolve this binary's own path: {}", e);
            return exit::TOOL;
        }
    };
    let inv = match registry::invocation(IDENTITY, &src, &exe) {
        Ok(i) => i,
        Err(e) => {
            eprintln!("install-hooks: {} at {} — {}", IDENTITY, src, e);
            return exit::TOOL;
        }
    };
    let args: Vec<&str> = inv.args.iter().map(String::as_str).collect();
    let env: Vec<(String, String)> = match inv.substrate {
        registry::Substrate::Compiled => Vec::new(),
        _ => vec![("GATE_SDK_NATIVE_BIN".to_string(), exe.clone())],
    };
    match proc::run_to_env(&inv.program, &args, &env, &proc::Sink::Inherit) {
        Ok(code) => code,
        Err(e) => {
            eprintln!("install-hooks: {}", e);
            exit::TOOL
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // spec: gate-sdk/SPEC.md §The bin/-tool contract — the option half refuses before either knob
    // resolves, so a stray flag wires nothing
    #[test]
    fn a_flag_refuses_with_the_usage_before_any_wiring() {
        let _knobs = crate::knobenv::lock();
        let err = dispatch(&["--help".to_string()]).expect_err("--help must refuse");
        assert!(err.contains("--help") && err.contains(USAGE), "{}", err);
    }

    // spec: gate-sdk/SPEC.md §The bin/-tool contract — a surplus positional, bare or after `--`,
    // refuses before any wiring rather than reading as a successful opt-in
    #[test]
    fn a_bare_positional_refuses_with_the_usage_before_any_wiring() {
        let _knobs = crate::knobenv::lock();
        for argv in [vec!["foo"], vec!["--", "foo"]] {
            let args: Vec<String> = argv.iter().map(|s| s.to_string()).collect();
            let err = dispatch(&args).expect_err("a positional must refuse");
            assert!(err.contains("got: foo") && err.contains(USAGE), "{}", err);
        }
    }

    // spec: gate-sdk/SPEC.md §install-hooks — `--refresh` is the arm's one option and takes no
    // operand, so a token after it refuses before anything is placed
    #[test]
    fn refresh_refuses_a_trailing_token_with_the_usage() {
        let _knobs = crate::knobenv::lock();
        for extra in ["foo", "--force"] {
            let err = dispatch(&[REFRESH.to_string(), extra.to_string()]).expect_err("an operand must refuse");
            assert!(err.contains(&format!("got: {}", extra)) && err.contains(USAGE), "{}", err);
        }
    }

    // spec: gate-sdk/SPEC.md §install-hooks — a malformed `--project` pair refuses at the usage
    // exit before any wiring, in either spelling
    #[test]
    fn a_malformed_project_pair_refuses_with_the_usage_before_any_wiring() {
        let _knobs = crate::knobenv::lock();
        let shapes = [
            vec!["--project"],
            vec!["--project="],
            vec!["--project", "--force"],
            vec!["--project", "/p", "--project=/q"],
        ];
        for shape in &shapes {
            let args: Vec<String> = shape.iter().map(|s| s.to_string()).collect();
            let err = dispatch(&args).expect_err("a malformed pair must refuse");
            assert!(err.contains(USAGE) && err.contains(walk::PROJECT_FLAG), "{:?}: {}", shape, err);
        }
    }

    // spec: gate-sdk/SPEC.md §install-hooks — a project whose gates directory holds no registry
    // refuses at exit 2, naming the registry path, before anything is placed
    #[test]
    fn a_project_holding_no_registry_refuses_before_any_placement() {
        let _knobs = crate::knobenv::lock();
        let d = crate::scratch::temp(format!("checkwright-install-hooks-project.{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).expect("scratch");
        let dir = walk::normalize_abs(&d.display().to_string());
        walk::set_project_token(Some(&dir));
        let bare = project_registry(&dir);
        std::fs::create_dir_all(d.join("scripts")).expect("gates dir");
        std::fs::write(d.join("scripts").join("gates.list"), "").expect("registry");
        let held = project_registry(&dir);
        walk::set_project_token(None);
        let _ = std::fs::remove_dir_all(&d);
        let err = bare.expect_err("a project holding no registry must refuse");
        assert_eq!(err.status(), exit::REFUSED, "{}", err);
        assert!(err.contains("holds no registry") && err.contains("nothing was placed"), "{}", err);
        assert!(held.is_ok(), "{:?}", held.err());
    }

    // spec: gate-sdk/SPEC.md §install-hooks — the marker is written under the common git directory,
    // where the designation's read finds it
    #[test]
    fn the_written_marker_is_the_one_the_designation_reads() {
        let _knobs = crate::knobenv::lock();
        let (d, top, _) = scratch_repo("marker");
        let path = write_marker(&top, "/a/project").expect("the marker writes");
        let read = walk::marker_in(&top);
        let _ = std::fs::remove_dir_all(&d);
        assert_eq!(read, Ok(Some(("/a/project".to_string(), path))));
    }

    // spec: gate-sdk/SPEC.md §install-hooks — a refresh has a target only at the work-tree top of a
    // clone whose hooks directory holds a served hook, whoever holds the key, so its caller never
    // opts a clone in
    #[test]
    fn refresh_targets_only_the_top_of_a_clone_holding_a_served_hook() {
        let _knobs = crate::knobenv::lock();
        let d = crate::scratch::temp(format!("checkwright-install-hooks-refresh.{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(d.join("repo/sub")).expect("scratch");
        let top = walk::normalize_abs(&walk::child(&d, "repo").display().to_string());
        let sub = format!("{}/sub", top);
        proc::run(&programs::GIT, &["-C", &top, "init", "-q"]).expect("git init");
        let hooks = hook_launcher::hooks_dir(&top).expect("a hooks directory read").expect("a hooks directory");
        let absent = refresh_target(&top);
        std::fs::create_dir_all(&hooks).expect("hooks dir");
        let empty_unset = refresh_target(&top);
        proc::run(&programs::GIT, &["-C", &top, "config", "core.hooksPath", &hooks.display().to_string()]).expect("git config");
        let empty_keyed = refresh_target(&top);
        let keyed_line = held_key_line(&top, &hooks);
        std::fs::write(hooks.join(hook_launcher::file_name("pre-commit")), "placed\n").expect("hook");
        let keyed = refresh_target(&top);
        let elsewhere = walk::child(&d, "elsewhere").display().to_string();
        proc::run(&programs::GIT, &["-C", &top, "config", "core.hooksPath", &elsewhere]).expect("git config");
        let held = refresh_target(&top);
        let held_line = held_key_line(&top, &hooks);
        proc::run(&programs::GIT, &["-C", &top, "config", "--unset", "core.hooksPath"]).expect("git config");
        let unset_line = held_key_line(&top, &hooks);
        let below = refresh_target(&sub);
        let _ = std::fs::remove_dir_all(&d);
        assert_eq!(absent, Ok(None));
        assert_eq!(empty_unset, Ok(None));
        assert_eq!(empty_keyed, Ok(None));
        assert_eq!(keyed_line, Ok(None));
        assert_eq!(keyed, Ok(Some(hooks.clone())));
        assert_eq!(held, Ok(Some(hooks)));
        assert_eq!(
            held_line,
            Ok(Some(format!(
                "install-hooks: core.hooksPath names {}, so these hooks run only where that directory's hooks start them",
                elsewhere
            )))
        );
        assert!(matches!(unset_line, Ok(Some(ref l)) if l.contains("core.hooksPath is unset")), "{:?}", unset_line);
        assert_eq!(below, Ok(None));
    }

    fn scratch_repo(tag: &str) -> (crate::scratch::Scratch, String, PathBuf) {
        let d = crate::scratch::temp(format!("checkwright-install-hooks-prior-{}.{}", tag, std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(d.join("repo")).expect("scratch");
        let top = walk::normalize_abs(&walk::child(&d, "repo").display().to_string());
        proc::run(&programs::GIT, &["-C", &top, "init", "-q"]).expect("git init");
        let hooks = hook_launcher::hooks_dir(&top).expect("a hooks directory read").expect("a hooks directory");
        (d, top, hooks)
    }

    fn plant(dir: &Path, name: &str, executable: bool) {
        std::fs::create_dir_all(dir).expect("hooks dir");
        let file = dir.join(name);
        std::fs::write(&file, "#!/bin/sh\nexit 0\n").expect("hook");
        if executable {
            crate::install::make_executable(&file).expect("chmod");
        }
    }

    fn listed(dir: &Path) -> Vec<String> {
        walk::list_dir(dir).expect("lists").into_iter().map(|(n, _)| n).collect()
    }

    // spec: gate-sdk/SPEC.md §install-hooks — a bare run's placement, record and config write
    fn bare_run(top: &str, hooks: &Path, bin: &Path) -> Result<Plan, Fault> {
        bare_run_as(top, hooks, bin, false)
    }

    fn bare_run_as(top: &str, hooks: &Path, bin: &Path, refuse: bool) -> Result<Plan, Fault> {
        run_as(top, hooks, bin, refuse, false)
    }

    fn forced_run(top: &str, hooks: &Path, bin: &Path) -> Result<Plan, Fault> {
        run_as(top, hooks, bin, false, true)
    }

    fn run_as(top: &str, hooks: &Path, bin: &Path, refuse: bool, force: bool) -> Result<Plan, Fault> {
        let mut plan = plan(top, hooks, &bin.display().to_string(), refuse, force)?;
        wire(bin, hooks, &mut plan)?;
        if plan.keep.is_none() {
            set_key(top, &hooks.display().to_string());
        }
        Ok(plan)
    }

    fn set_key(top: &str, value: &str) {
        proc::run(&programs::GIT, &["-C", top, "config", "core.hooksPath", value]).expect("git config");
    }

    // spec: gate-sdk/SPEC.md §install-hooks — another tool's hooks directory: live pre-commit and
    // pre-push, and where `names` is given a data file beside them holding that path
    fn foreign(d: &Path, name: &str, names: Option<&Path>) -> PathBuf {
        let dir = walk::child(d, name);
        plant(&dir, "pre-commit", true);
        plant(&dir, "pre-push", true);
        let dir = PathBuf::from(walk::physical_against(".", &dir.display().to_string()));
        if let Some(hooks) = names {
            std::fs::write(dir.join("downstream.txt"), format!("{}\n", hooks.display())).expect("data file");
        }
        dir
    }

    fn record(hooks: &Path) -> Option<String> {
        std::fs::read_to_string(hooks.join(hook_launcher::CHAIN)).ok()
    }

    fn kept(ran: &Result<Plan, Fault>) -> Option<(String, &Earlier, bool)> {
        ran.as_ref().ok().and_then(|p| p.keep.as_ref()).map(|k| (k.file.clone(), &k.chain, k.value.is_none()))
    }

    fn served_alone() -> Vec<String> {
        vec![hook_launcher::file_name("commit-msg"), hook_launcher::file_name("pre-commit")]
    }

    // spec: gate-sdk/SPEC.md §install-hooks — a directory whose data file names ours keeps the key
    // under both knob values, with the served hooks placed, no record and no forwarding hook, and the
    // receipt naming the file
    #[test]
    fn a_directory_that_names_ours_keeps_the_key_under_both_knob_values() {
        let _knobs = crate::knobenv::lock();
        for refuse in [false, true] {
            let (d, top, hooks) = scratch_repo("names-ours");
            let theirs = foreign(&d, "managed", Some(&hooks));
            set_key(&top, &theirs.display().to_string());
            let ran = bare_run_as(&top, &hooks, &binary(&d), refuse);
            let again = bare_run_as(&top, &hooks, &binary(&d), refuse);
            let (key, files) = (hooks_path(&top), listed(&hooks));
            let _ = std::fs::remove_dir_all(&d);
            for r in [&ran, &again] {
                assert_eq!(kept(r), Some(("downstream.txt".to_string(), &Earlier::None, false)));
            }
            assert_eq!(key, theirs.display().to_string());
            assert_eq!(files, served_alone());
            let said = keep_line(ran.expect("ran").keep.as_ref().expect("kept"), &hooks);
            let want = format!("core.hooksPath stays at {}, whose downstream.txt names {}; git starts", theirs.display(), hooks.display());
            assert!(said.contains(&want) && said.ends_with("(--force chains it instead); it holds no live commit-msg, so no commit-msg gate runs"), "{}", said);
        }
    }

    // spec: gate-sdk/SPEC.md §install-hooks — the receipt of a kept key claims no worktree, shows a
    // relative key as configured and says where it finds no hooks, and one of ours claims them all
    #[test]
    fn the_receipt_of_a_kept_key_claims_no_worktree_and_names_a_relative_gap() {
        let _knobs = crate::knobenv::lock();
        let (d, top, hooks) = scratch_repo("kept-relative");
        let theirs = foreign(Path::new(&top), "managed", Some(&hooks));
        plant(&theirs, "commit-msg", true);
        set_key(&top, "managed");
        let ran = bare_run(&top, &hooks, &binary(&d));
        let key = hooks_path(&top);
        set_key(&top, &theirs.display().to_string());
        let rooted = bare_run(&top, &hooks, &binary(&d));
        let _ = std::fs::remove_dir_all(&d);
        assert_eq!(key, "managed");
        let keep = ran.expect("ran").keep.expect("kept");
        let said = keep_line(&keep, &hooks);
        assert!(said.contains("core.hooksPath stays at managed, whose downstream.txt names ") && said.ends_with("(--force chains it instead)"), "{}", said);
        let said = reach_line(Some(&keep));
        assert!(said.contains("a worktree without managed runs no hooks, the gates included") && !said.contains("every worktree"), "{}", said);
        let said = reach_line(rooted.expect("ran").keep.as_ref());
        assert!(said.contains("no registry") && !said.contains("every worktree") && !said.contains("relative"), "{}", said);
        assert!(reach_line(None).contains("run in every worktree of this clone; "));
    }

    // spec: gate-sdk/SPEC.md §install-hooks — a directory that names ours and whose live hooks the
    // gates do not serve is chained as any other, and a re-run leaves the chain
    #[test]
    fn a_directory_that_names_ours_with_no_live_served_hook_is_chained() {
        let _knobs = crate::knobenv::lock();
        let (d, top, hooks) = scratch_repo("names-ours-unserved");
        let theirs = walk::child(&d, "managed");
        plant(&theirs, "post-checkout", true);
        std::fs::write(theirs.join("downstream.txt"), format!("{}\n", hooks.display())).expect("data file");
        set_key(&top, &theirs.display().to_string());
        let first = bare_run(&top, &hooks, &binary(&d)).map(|p| (p.keep.is_none(), p.forwards));
        let wrote = record(&hooks);
        let again = bare_run(&top, &hooks, &binary(&d)).map(|p| (p.keep.is_none(), p.forwards));
        let (key, after) = (hooks_path(&top), record(&hooks));
        let _ = std::fs::remove_dir_all(&d);
        assert_eq!(first, Ok((true, vec!["post-checkout".to_string()])));
        assert_eq!(again, first);
        assert_eq!(key, hooks.display().to_string());
        assert!(wrote.is_some() && after == wrote, "{:?}", after);
    }

    // spec: gate-sdk/SPEC.md §install-hooks — an unchaining cut short at its placement, its key or its
    // chain leaves the record beside a key on ours and none silenced under the restored key; past the
    // placement the error says what is done, and a re-run finishes it
    #[test]
    fn an_unchaining_cut_short_says_what_is_done_and_a_re_run_finishes_it() {
        let _knobs = crate::knobenv::lock();
        let (d, top, hooks) = scratch_repo("half-unchained");
        let bin = binary(&d);
        let theirs = foreign(&d, "managed", None);
        set_key(&top, &theirs.display().to_string());
        bare_run(&top, &hooks, &bin).expect("the first opt-in");
        foreign(&d, "managed", Some(&hooks));
        let ours = hooks.display().to_string();
        let forward = hooks.join(hook_launcher::file_name("pre-push"));
        let state = || (hooks_path(&top), record(&hooks).is_some(), forward.exists());

        let absent = bare_run(&top, &hooks, &d.join("no-binary")).map(|p| p.forwards);
        let unplaced = state();
        let lock = format!("{}/.git/config.lock", top);
        std::fs::write(&lock, "").expect("lock");
        let locked = bare_run(&top, &hooks, &bin).map(|p| p.forwards);
        std::fs::remove_file(&lock).expect("unlock");
        let unkeyed = state();
        std::fs::create_dir_all(hooks.join("post-merge/held")).expect("a name no file removal takes");
        let held = bare_run(&top, &hooks, &bin).map(|p| p.forwards);
        let (key, recorded, _) = state();
        std::fs::remove_dir_all(hooks.join("post-merge")).expect("clear the cause");
        let finished = bare_run(&top, &hooks, &bin);
        let (last, files) = (hooks_path(&top), listed(&hooks));
        let _ = std::fs::remove_dir_all(&d);

        assert!(absent.is_err());
        assert_eq!(unplaced, (ours.clone(), true, true));
        let said = locked.expect_err("a locked config was written");
        assert!(said.contains("the hooks are placed in ") && said.contains("are as they were") && said.contains("re-run to finish"), "{}", said);
        assert_eq!(unkeyed, (ours, true, true));
        let said = held.expect_err("a directory was removed as a file");
        assert!(said.contains("cannot remove ") && said.contains("git starts the hooks of ") && said.contains("re-run to finish"), "{}", said);
        assert_eq!((key, recorded), (theirs.display().to_string(), true));
        assert_eq!(kept(&finished), Some(("downstream.txt".to_string(), &Earlier::Removed, false)));
        assert_eq!(last, theirs.display().to_string());
        assert_eq!(files, served_alone());
    }

    // spec: gate-sdk/SPEC.md §install-hooks — a directory that names ours and holds no live hook gives
    // up the key and a re-run leaves it with ours, under `refuse` it is refused as any foreign one, and
    // once it gains a live served hook a re-run unchains it
    #[test]
    fn a_directory_that_names_ours_with_no_live_hook_gives_up_the_key() {
        let _knobs = crate::knobenv::lock();
        for default in [false, true] {
            let (d, top, hooks) = scratch_repo("names-ours-quiet");
            let bin = binary(&d);
            let theirs = if default { PathBuf::from(format!("{}/.git/hooks", top)) } else { walk::child(&d, "managed") };
            std::fs::create_dir_all(&theirs).expect("theirs");
            std::fs::write(theirs.join("downstream.txt"), format!("{}\n", hooks.display())).expect("data file");
            let refused = if default {
                None
            } else {
                set_key(&top, &theirs.display().to_string());
                Some(bare_run_as(&top, &hooks, &bin, true).map(|p| p.forwards))
            };
            let first = bare_run(&top, &hooks, &bin).map(|p| (p.keep.is_none(), p.replaced));
            let wrote = record(&hooks);
            let again = bare_run(&top, &hooks, &bin).map(|p| (p.keep.is_none(), p.record));
            let (key, after) = (hooks_path(&top), record(&hooks));
            plant(&theirs, "commit-msg", true);
            let gained = bare_run(&top, &hooks, &bin);
            let restored = hooks_path(&top);
            let _ = std::fs::remove_dir_all(&d);
            let was = if default { String::new() } else { theirs.display().to_string() };
            if let Some(refused) = refused {
                assert!(refused.is_err_and(|e| e.contains(&format!("{}=refuse", FOREIGN_KNOB))));
            }
            assert_eq!(first, Ok((true, (!default).then(|| was.clone()))));
            assert_eq!(again, Ok((true, None)));
            assert_eq!(key, hooks.display().to_string());
            assert!(wrote.as_ref().is_some_and(|t| !t.contains(hook_launcher::CHAIN_FORCED)) && after == wrote, "{:?}", after);
            assert_eq!(kept(&gained), Some(("downstream.txt".to_string(), &Earlier::Removed, default)));
            assert_eq!(restored, was);
        }
    }

    // spec: gate-sdk/SPEC.md §install-hooks — git's default directory naming ours, the key unset, is
    // kept the same way, and the key stays unset
    #[test]
    fn the_default_directory_naming_ours_is_kept_with_the_key_unset() {
        let _knobs = crate::knobenv::lock();
        let (d, top, hooks) = scratch_repo("default-names-ours");
        let default = PathBuf::from(format!("{}/.git/hooks", top));
        plant(&default, "pre-commit", true);
        std::fs::write(default.join("downstream.txt"), format!("{}\n", hooks.display())).expect("data file");
        let ran = bare_run(&top, &hooks, &binary(&d));
        let (key, files) = (hooks_path(&top), listed(&hooks));
        let _ = std::fs::remove_dir_all(&d);
        assert_eq!(kept(&ran), Some(("downstream.txt".to_string(), &Earlier::None, true)));
        assert_eq!(key, "");
        assert_eq!(files, served_alone());
        let said = keep_line(ran.expect("ran").keep.as_ref().expect("kept"), &hooks);
        assert!(said.contains("git's default directory stays at "), "{}", said);
    }

    // spec: gate-sdk/SPEC.md §install-hooks — with the key on a directory that names ours, a record
    // naming it or naming another that names ours goes with its forwarding hooks, and one naming a
    // directory that does not stays with them
    #[test]
    fn a_kept_key_drops_only_a_record_that_is_part_of_the_loop() {
        let _knobs = crate::knobenv::lock();
        for case in ["same", "names-ours", "another"] {
            let (d, top, hooks) = scratch_repo("kept-record");
            let first = foreign(&d, "first", None);
            set_key(&top, &first.display().to_string());
            bare_run(&top, &hooks, &binary(&d)).expect("the first opt-in");
            let before = record(&hooks);
            if case != "another" {
                foreign(&d, "first", Some(&hooks));
            }
            let at = if case == "same" { first.clone() } else { foreign(&d, "later", Some(&hooks)) };
            set_key(&top, &at.display().to_string());
            let ran = bare_run(&top, &hooks, &binary(&d));
            let (key, after, files) = (hooks_path(&top), record(&hooks), listed(&hooks));
            let _ = std::fs::remove_dir_all(&d);
            assert_eq!(key, at.display().to_string(), "{}", case);
            if case == "another" {
                assert_eq!(kept(&ran), Some(("downstream.txt".to_string(), &Earlier::Behind(first.clone()), false)), "{}", case);
                assert!(before.is_some() && after == before, "{}: {:?}", case, after);
                assert!(files.contains(&hook_launcher::file_name("pre-push")), "{}: {:?}", case, files);
            } else {
                assert_eq!(kept(&ran), Some(("downstream.txt".to_string(), &Earlier::Removed, false)), "{}", case);
                assert_eq!(files, served_alone(), "{}", case);
            }
        }
    }

    // spec: gate-sdk/SPEC.md §install-hooks — a set key on a live directory the record does not name
    // is refused at 2 once our hooks are placed, with nothing written; `--force` chains it unforced,
    // a directory with no live hook passes, and under `refuse` the foreign-path refusal speaks
    #[test]
    fn a_directory_that_took_the_key_after_the_opt_in_is_refused() {
        let _knobs = crate::knobenv::lock();
        let (d, top, hooks) = scratch_repo("later");
        let bin = binary(&d);
        bare_run(&top, &hooks, &bin).expect("the first opt-in");
        let before = (record(&hooks), listed(&hooks));
        let later = foreign(&d, "later", None);
        set_key(&top, &later.display().to_string());
        let refused = bare_run(&top, &hooks, &bin).map(|p| p.forwards);
        let both = bare_run_as(&top, &hooks, &bin, true).map(|p| p.forwards);
        let (key, after) = (hooks_path(&top), (record(&hooks), listed(&hooks)));
        let forced = forced_run(&top, &hooks, &bin).map(|p| p.forwards);
        let chain = hook_launcher::read_chain(&hooks);
        let quiet = walk::child(&d, "quiet").display().to_string();
        set_key(&top, &quiet);
        let passed = bare_run(&top, &hooks, &bin).map(|p| p.replaced);
        let _ = std::fs::remove_dir_all(&d);
        let said = refused.expect_err("a directory no record names was chained");
        assert_eq!(said.status(), exit::USAGE, "{}", said);
        assert!(said.contains("after these hooks were placed") && said.contains("(pre-commit, pre-push)") && said.contains("nothing placed"), "{}", said);
        assert!(said.contains("--git-hook pre-commit") && said.contains("--force"), "{}", said);
        let said = both.expect_err("refuse let a foreign directory through");
        assert!(said.contains(&format!("{}=refuse", FOREIGN_KNOB)), "{}", said);
        assert_eq!(key, later.display().to_string());
        assert_eq!(after, before);
        assert_eq!(forced, Ok(vec!["pre-push".to_string()]));
        assert!(matches!(&chain, Ok(Some(c)) if !c.forced && hook_launcher::same_dir(&c.dir, &later)), "{:?}", chain);
        assert_eq!(passed, Ok(Some(quiet)));
    }

    // spec: gate-sdk/SPEC.md §install-hooks — a key moved to a directory with no live hook, or unset
    // over a default directory with none, leaves a live record, and one whose directory went quiet or
    // came to name ours does not stand; a live directory taking the record's place names the dropped one
    #[test]
    fn a_key_moved_to_a_quiet_directory_keeps_a_live_record() {
        let _knobs = crate::knobenv::lock();
        for case in ["moved", "unset", "gone", "names-ours"] {
            let (d, top, hooks) = scratch_repo("moved-quiet");
            let bin = binary(&d);
            let first = foreign(&d, "first", None);
            set_key(&top, &first.display().to_string());
            bare_run(&top, &hooks, &bin).expect("the first opt-in");
            let before = record(&hooks);
            let quiet = walk::child(&d, "quiet").display().to_string();
            match case {
                "unset" => set_local(&top, "").expect("unset"),
                _ => set_key(&top, &quiet),
            }
            match case {
                "gone" => std::fs::remove_dir_all(&first).expect("remove"),
                "names-ours" => drop(foreign(&d, "first", Some(&hooks))),
                _ => {}
            }
            let refused = bare_run_as(&top, &hooks, &bin, true).map(|p| p.forwards);
            if case == "unset" {
                set_local(&top, "").expect("unset");
            }
            let ran = bare_run(&top, &hooks, &bin);
            let (key, after, files) = (hooks_path(&top), record(&hooks), listed(&hooks));
            let _ = std::fs::remove_dir_all(&d);
            assert_eq!(refused.is_err(), case != "unset", "{}", case);
            if case == "names-ours" {
                assert_eq!(kept(&ran), Some(("downstream.txt".to_string(), &Earlier::Removed, false)));
                assert_eq!((key, files), (first.display().to_string(), served_alone()));
                continue;
            }
            let ran = ran.expect("ran");
            assert_eq!(key, hooks.display().to_string(), "{}", case);
            assert_eq!(ran.replaced, (case != "unset").then_some(quiet), "{}", case);
            assert_eq!(ran.earlier.is_some_and(|l| l.contains("(pre-commit, pre-push), chained earlier, still run")), case != "gone", "{}", case);
            assert_eq!(after == before, case != "gone", "{}: {:?}", case, after);
            assert!(files.contains(&hook_launcher::file_name("pre-push")), "{}", case);
        }
    }

    // spec: gate-sdk/SPEC.md §install-hooks — a live directory that takes a live record's place under
    // `--force` names the directory whose hooks stop
    #[test]
    fn a_replaced_live_record_is_named() {
        let _knobs = crate::knobenv::lock();
        let (d, top, hooks) = scratch_repo("replaced-record");
        let bin = binary(&d);
        let first = foreign(&d, "first", None);
        set_key(&top, &first.display().to_string());
        let opted = bare_run(&top, &hooks, &bin).map(|p| p.earlier);
        let later = foreign(&d, "later", None);
        set_key(&top, &later.display().to_string());
        let forced = forced_run(&top, &hooks, &bin).map(|p| p.earlier);
        let _ = std::fs::remove_dir_all(&d);
        assert_eq!(opted, Ok(None));
        let said = forced.expect("ran").expect("a dropped directory unnamed");
        assert!(said.contains(&format!("the hooks of {} (", first.display())) && said.ends_with(&format!("the record now names {}", later.display())), "{}", said);
    }

    fn link(d: &Path, top: &str) -> String {
        let linked = walk::child(d, "linked");
        walk::link_worktree(Path::new(top), "linked", &linked, "ref: refs/heads/linked", walk::Slashes::Forward, false).expect("the linked worktree");
        walk::normalize_abs(&linked.display().to_string())
    }

    // spec: gate-sdk/SPEC.md §install-hooks — from a linked worktree lacking a relative key's directory,
    // the main checkout's live one is chained, keeps the key or is refused as from there, and one with
    // no live hook in either gives up the key
    #[test]
    fn a_relative_key_is_read_in_the_main_checkout_from_a_linked_worktree() {
        let _knobs = crate::knobenv::lock();
        for case in ["chained", "names-ours", "quiet"] {
            let (d, top, hooks) = scratch_repo("linked-relative");
            let bin = binary(&d);
            let linked = link(&d, &top);
            if case != "quiet" {
                foreign(Path::new(&top), "managed", (case == "names-ours").then_some(hooks.as_path()));
            }
            set_key(&top, "managed");
            let refused = bare_run_as(&linked, &hooks, &bin, true).map(|p| p.forwards);
            set_key(&top, "managed");
            let ran = bare_run(&linked, &hooks, &bin);
            let (key, chain) = (hooks_path(&top), hook_launcher::read_chain(&hooks));
            let theirs = PathBuf::from(&top).join("managed");
            let at_theirs = matches!(&chain, Ok(Some(c)) if hook_launcher::same_dir(&c.dir, &theirs) && c.restore == "managed");
            let _ = std::fs::remove_dir_all(&d);
            match case {
                "names-ours" => {
                    assert!(refused.is_ok());
                    assert_eq!(kept(&ran), Some(("downstream.txt".to_string(), &Earlier::None, false)));
                    assert_eq!(key, "managed");
                }
                "chained" => {
                    assert!(refused.is_err() && at_theirs, "{:?}", chain);
                    assert_eq!(ran.map(|p| p.forwards), Ok(vec!["pre-push".to_string()]));
                    assert_eq!(key, hooks.display().to_string());
                }
                _ => {
                    assert_eq!(ran.map(|p| p.replaced), Ok(Some("managed".to_string())));
                    assert_eq!(key, hooks.display().to_string());
                }
            }
        }
    }

    // spec: gate-sdk/SPEC.md §install-hooks — a worktree-scope value answering ahead of the written key
    // is named with its scope, and a key that took is silent
    #[test]
    fn a_key_another_scope_overrides_is_named() {
        let _knobs = crate::knobenv::lock();
        let (d, top, hooks) = scratch_repo("overridden");
        bare_run(&top, &hooks, &binary(&d)).expect("the opt-in");
        let took = unmoved_key(&top, &hooks);
        let other = walk::child(&d, "other").display().to_string();
        for args in [
            ["-C", top.as_str(), "config", "extensions.worktreeConfig", "true", ""],
            ["-C", top.as_str(), "config", "--worktree", "core.hooksPath", other.as_str()],
        ] {
            let args: Vec<&str> = args.into_iter().filter(|a| !a.is_empty()).collect();
            assert_eq!(proc::run(&programs::GIT, &args).expect("git config").code(), Some(0), "{:?}", args);
        }
        let held = unmoved_key(&top, &hooks);
        let _ = std::fs::remove_dir_all(&d);
        assert_eq!(took, Ok(None));
        let said = held.expect("read").expect("an overridden key passed");
        assert!(said.contains(&format!("still reads '{}'", other)) && said.contains("worktree") && said.contains("unset the key at that scope"), "{}", said);
    }

    // spec: gate-sdk/SPEC.md §install-hooks — a directory the record names that takes the key back is
    // chained again, unread pointer or none
    #[test]
    fn a_recorded_directory_that_takes_the_key_back_is_chained_again() {
        let _knobs = crate::knobenv::lock();
        let (d, top, hooks) = scratch_repo("takes-back");
        let theirs = foreign(&d, "managed", None);
        set_key(&top, &theirs.display().to_string());
        bare_run(&top, &hooks, &binary(&d)).expect("the first opt-in");
        set_key(&top, &theirs.display().to_string());
        let again = bare_run(&top, &hooks, &binary(&d)).map(|p| (p.forwards, p.keep.is_none()));
        let key = hooks_path(&top);
        let _ = std::fs::remove_dir_all(&d);
        assert_eq!(again, Ok((vec!["pre-push".to_string()], true)));
        assert_eq!(key, hooks.display().to_string());
    }

    // spec: gate-sdk/SPEC.md §install-hooks — a looped clone gets its key back, the recorded value or
    // none where git's default directory was chained, and the chain goes
    #[test]
    fn a_looped_clone_is_unchained_and_its_key_restored() {
        let _knobs = crate::knobenv::lock();
        for default in [false, true] {
            let (d, top, hooks) = scratch_repo("looped");
            let theirs = if default {
                let dir = PathBuf::from(format!("{}/.git/hooks", top));
                plant(&dir, "pre-commit", true);
                plant(&dir, "pre-push", true);
                dir
            } else {
                let dir = foreign(&d, "managed", None);
                set_key(&top, &dir.display().to_string());
                dir
            };
            bare_run(&top, &hooks, &binary(&d)).expect("the first opt-in");
            std::fs::write(theirs.join("downstream.txt"), format!("{}\n", hooks.display())).expect("data file");
            let ran = bare_run(&top, &hooks, &binary(&d));
            let (key, files) = (hooks_path(&top), listed(&hooks));
            let _ = std::fs::remove_dir_all(&d);
            assert_eq!(kept(&ran), Some(("downstream.txt".to_string(), &Earlier::Removed, default)));
            assert_eq!(key, if default { String::new() } else { theirs.display().to_string() });
            assert_eq!(files, served_alone());
        }
    }

    // spec: gate-sdk/SPEC.md §install-hooks — a restored key that names another directory is put back
    // as it was found, and the run refuses at 2 naming both with the chain in place
    #[test]
    fn a_restore_that_resolves_elsewhere_is_put_back_and_refused() {
        let _knobs = crate::knobenv::lock();
        let (d, top, hooks) = scratch_repo("restore-elsewhere");
        let theirs = foreign(&d, "managed", Some(&hooks));
        bare_run(&top, &hooks, &binary(&d)).expect("the first opt-in");
        let text = record_text(&theirs, "", false).expect("a record");
        std::fs::write(hooks.join(hook_launcher::CHAIN), &text).expect("the record");
        let ran = bare_run(&top, &hooks, &binary(&d)).map(|p| p.forwards);
        let (key, after) = (hooks_path(&top), record(&hooks));
        let _ = std::fs::remove_dir_all(&d);
        let said = ran.expect_err("a restore that names another directory passed");
        assert_eq!(said.status(), exit::USAGE, "{}", said);
        assert!(said.contains(&theirs.display().to_string()) && said.contains(".git/hooks instead"), "{}", said);
        assert_eq!(key, hooks.display().to_string());
        assert_eq!(after, Some(text));
    }

    // spec: gate-sdk/SPEC.md §install-hooks — `--force` over a directory that names ours chains it and
    // says so in the record; a bare run leaves that record, whether the key names ours or the
    // directory took it back, and `--force` over the opted-in clone never unchains
    #[test]
    fn a_forced_record_is_left_by_every_later_run() {
        let _knobs = crate::knobenv::lock();
        let (d, top, hooks) = scratch_repo("forced");
        let bin = binary(&d);
        let theirs = foreign(&d, "managed", Some(&hooks));
        set_key(&top, &theirs.display().to_string());
        let first = forced_run(&top, &hooks, &bin).map(|p| (p.forwards, p.keep.is_none()));
        let wrote = record(&hooks);
        let bare = bare_run(&top, &hooks, &bin).map(|p| (p.record, p.keep.is_none()));
        let after_bare = (record(&hooks), hooks_path(&top));
        let forced_again = forced_run(&top, &hooks, &bin).map(|p| (p.record, p.keep.is_none()));
        set_key(&top, &theirs.display().to_string());
        let taken_back = bare_run(&top, &hooks, &bin).map(|p| p.keep.is_none());
        let after_taken = (record(&hooks), hooks_path(&top));
        let _ = std::fs::remove_dir_all(&d);
        assert_eq!(first, Ok((vec!["pre-push".to_string()], true)));
        assert!(wrote.as_ref().is_some_and(|t| t.ends_with(&format!("\n{}\n", hook_launcher::CHAIN_FORCED))), "{:?}", wrote);
        assert_eq!(bare, Ok((None, true)));
        assert_eq!(after_bare, (wrote.clone(), hooks.display().to_string()));
        assert_eq!(forced_again, Ok((None, true)));
        assert_eq!(taken_back, Ok(true));
        assert_eq!(after_taken, (wrote, hooks.display().to_string()));
    }

    // spec: gate-sdk/SPEC.md §install-hooks — `--force` over an opted-in clone whose recorded
    // directory has come to name ours marks that record, its two values unmoved
    #[test]
    fn force_marks_a_record_whose_directory_came_to_name_ours() {
        let _knobs = crate::knobenv::lock();
        let (d, top, hooks) = scratch_repo("force-marks");
        let theirs = foreign(&d, "managed", None);
        set_key(&top, &theirs.display().to_string());
        bare_run(&top, &hooks, &binary(&d)).expect("the first opt-in");
        let before = record(&hooks).expect("a record");
        foreign(&d, "managed", Some(&hooks));
        let ran = forced_run(&top, &hooks, &binary(&d)).map(|p| p.keep.is_none());
        let after = record(&hooks);
        let _ = std::fs::remove_dir_all(&d);
        assert_eq!(ran, Ok(true));
        assert_eq!(after, Some(format!("{}{}\n", before, hook_launcher::CHAIN_FORCED)));
    }

    // spec: gate-sdk/SPEC.md §install-hooks — a record that cannot be read refuses a run that would
    // keep the key or chain a live directory, since it may name hooks still to run behind ours
    #[test]
    fn a_run_refuses_over_a_record_it_cannot_read() {
        let _knobs = crate::knobenv::lock();
        for keeps in [true, false] {
            let (d, top, hooks) = scratch_repo("unread-record");
            if keeps {
                set_key(&top, &foreign(&d, "managed", Some(&hooks)).display().to_string());
            } else {
                plant(&PathBuf::from(format!("{}/.git/hooks", top)), "pre-commit", true);
            }
            std::fs::create_dir_all(&hooks).expect("hooks dir");
            std::fs::write(hooks.join(hook_launcher::CHAIN), "no directory\n").expect("the record");
            let ran = bare_run(&top, &hooks, &binary(&d)).map(|p| p.forwards);
            let files = listed(&hooks);
            let _ = std::fs::remove_dir_all(&d);
            let said = ran.expect_err("an unreadable record was dropped");
            assert!(said.status() == exit::INPUT && said.contains("cannot read the chain record"), "{}: {}", keeps, said);
            assert_eq!(files, vec![hook_launcher::CHAIN.to_string()], "{}", keeps);
        }
    }

    fn binary(d: &Path) -> PathBuf {
        let bin = d.join("bin");
        std::fs::write(&bin, "gates").expect("binary");
        bin
    }

    // spec: gate-sdk/SPEC.md §install-hooks — a live pre-commit in git's default directory is
    // chained: the record names that directory with an empty restore and no forwarding hook is
    // placed, the gates serving pre-commit; a directory of samples alone records and forwards nothing
    #[test]
    fn a_live_hook_in_the_default_directory_is_chained_and_samples_forward_nothing() {
        let _knobs = crate::knobenv::lock();
        let (d, top, hooks) = scratch_repo("default");
        let default = PathBuf::from(format!("{}/.git/hooks", top));
        let samples = prior(&top, &hooks);
        let (sd, stop, shooks) = scratch_repo("samples");
        let quiet = bare_run(&stop, &shooks, &binary(&sd)).map(|p| (p.forwards, p.chained));
        let quiet_record = hook_launcher::read_chain(&shooks);
        let quiet_files = listed(&shooks);
        plant(&default, "pre-commit", true);
        let live = prior(&top, &hooks);
        let ran = bare_run(&top, &hooks, &binary(&d)).map(|p| (p.forwards, p.chained.map(|(_, n)| n)));
        let record = hook_launcher::read_chain(&hooks);
        let files = listed(&hooks);
        let default_named = record.as_ref().is_ok_and(|r| r.as_ref().is_some_and(|c| hook_launcher::same_dir(&c.dir, &default)));
        let samples_named = matches!(&quiet_record, Ok(Some(c)) if hook_launcher::same_dir(&c.dir, &PathBuf::from(format!("{}/.git/hooks", stop))));
        let _ = std::fs::remove_dir_all(&d);
        let _ = std::fs::remove_dir_all(&sd);
        assert!(matches!(&samples, Ok(Prior::Quiet { set: None, .. })), "git's template hooks are samples: {:?}", samples);
        assert!(matches!(&live, Ok(Prior::Live { names, .. }) if names == &vec!["pre-commit".to_string()]), "{:?}", live);
        assert_eq!(ran, Ok((Vec::new(), Some(vec!["pre-commit".to_string()]))));
        assert!(default_named, "{:?}", record);
        assert_eq!(record.map(|r| r.map(|c| c.restore)), Ok(Some(String::new())));
        let served_and_record = vec![hook_launcher::CHAIN.to_string(), hook_launcher::file_name("commit-msg"), hook_launcher::file_name("pre-commit")];
        assert_eq!(files, served_and_record);
        assert_eq!(quiet, Ok((Vec::new(), None)));
        assert!(samples_named, "{:?}", quiet_record);
        assert_eq!(quiet_files, served_and_record);
    }

    // spec: gate-sdk/SPEC.md §install-hooks — a local core.hooksPath naming a directory with a live
    // pre-push records that value to restore and places a forwarding pre-push; one holding no hook
    // is replaced with a note
    #[test]
    fn a_local_hooks_path_with_a_live_hook_is_recorded_and_forwarded() {
        let _knobs = crate::knobenv::lock();
        let (d, top, hooks) = scratch_repo("set");
        let theirs = walk::child(&d, "husky").display().to_string();
        proc::run(&programs::GIT, &["-C", &top, "config", "core.hooksPath", &theirs]).expect("git config");
        let quiet = prior(&top, &hooks);
        plant(Path::new(&theirs), "pre-push", true);
        let ran = bare_run(&top, &hooks, &binary(&d)).map(|p| (p.forwards, p.replaced));
        let record = hook_launcher::read_chain(&hooks).map(|r| r.map(|c| c.restore));
        let forwarding = proc::is_executable(&hooks.join(hook_launcher::file_name("pre-push")));
        let _ = std::fs::remove_dir_all(&d);
        assert!(matches!(&quiet, Ok(Prior::Quiet { set: Some(v), .. }) if v == &theirs), "{:?}", quiet);
        assert_eq!(ran, Ok((vec!["pre-push".to_string()], None)));
        assert_eq!(record, Ok(Some(theirs)));
        assert!(forwarding, "no forwarding pre-push was placed");
    }

    fn hooks_path(top: &str) -> String {
        let got = proc::run(&programs::GIT, &["-C", top, "config", "--get", "core.hooksPath"]).expect("git config");
        String::from_utf8_lossy(got.stdout().unwrap_or_default()).trim_end().to_string()
    }

    // spec: gate-sdk/SPEC.md §install-hooks — under `refuse` a local core.hooksPath naming a
    // directory with a live pre-push is refused at 2 naming the local scope, the key unchanged and
    // nothing placed; lifted, the same repository chains as today
    #[test]
    fn a_foreign_hooks_path_is_refused_under_refuse_and_chained_when_lifted() {
        let _knobs = crate::knobenv::lock();
        let (d, top, hooks) = scratch_repo("foreign");
        let theirs = walk::child(&d, "managed").display().to_string();
        proc::run(&programs::GIT, &["-C", &top, "config", "core.hooksPath", &theirs]).expect("git config");
        plant(Path::new(&theirs), "pre-push", true);
        let refused = bare_run_as(&top, &hooks, &binary(&d), true).map(|p| p.forwards);
        let (key, placed) = (hooks_path(&top), hooks.exists());
        let lifted = bare_run_as(&top, &hooks, &binary(&d), false).map(|p| p.forwards);
        let record = hook_launcher::read_chain(&hooks).map(|r| r.map(|c| c.restore));
        let _ = std::fs::remove_dir_all(&d);
        let said = refused.expect_err("a foreign core.hooksPath was not refused under refuse");
        assert_eq!(said.status(), exit::USAGE, "{}", said);
        let lines: Vec<&str> = said.lines().collect();
        assert!(lines[0].contains(&format!("'{}' at the local scope", theirs)) && lines[0].ends_with("nothing placed"), "{}", said);
        assert!(lines[1].contains("--git-hook pre-commit") && lines[1].contains("--force") && lines[1].contains("unset core.hooksPath"), "{}", said);
        assert_eq!(key, theirs);
        assert!(!placed, "the hooks directory was created under a refusal");
        assert_eq!(lifted, Ok(vec!["pre-push".to_string()]));
        assert_eq!(record, Ok(Some(theirs)));
    }

    // spec: gate-sdk/SPEC.md §install-hooks — git's default directory is never foreign, and a key
    // already naming the hooks directory re-runs as today, so `refuse` chains the one and keeps the
    // other's record
    #[test]
    fn refuse_chains_the_default_directory_and_re_runs_an_opted_in_clone() {
        let _knobs = crate::knobenv::lock();
        let (d, top, hooks) = scratch_repo("refuse-default");
        plant(&PathBuf::from(format!("{}/.git/hooks", top)), "pre-commit", true);
        let first = bare_run_as(&top, &hooks, &binary(&d), true).map(|p| p.chained.map(|(_, n)| n));
        let before = std::fs::read(hooks.join(hook_launcher::CHAIN)).ok();
        let again = bare_run_as(&top, &hooks, &binary(&d), true).map(|p| p.record);
        let after = std::fs::read(hooks.join(hook_launcher::CHAIN)).ok();
        let _ = std::fs::remove_dir_all(&d);
        assert_eq!(first, Ok(Some(vec!["pre-commit".to_string()])));
        assert_eq!(again, Ok(None));
        assert!(before.is_some() && before == after, "the re-run moved the record");
    }

    // spec: gate-sdk/SPEC.md §Layout and configuration — the knob takes chain|refuse, `--force`
    // lifts `refuse` alone, any other value refuses at 2 naming the knob, and `--force` beside
    // `--refresh` refuses with the usage
    #[test]
    fn the_foreign_path_knob_takes_two_values_and_force_lifts_refuse_alone() {
        let _knobs = crate::knobenv::lock();
        assert_eq!(refuses_foreign("chain", false).ok(), Some(false));
        assert_eq!(refuses_foreign("chain", true).ok(), Some(false));
        assert_eq!(refuses_foreign("refuse", false).ok(), Some(true));
        assert_eq!(refuses_foreign("refuse", true).ok(), Some(false));
        let bad = refuses_foreign("Refuse", false).expect_err("an unknown value must refuse");
        assert!(bad.status() == exit::USAGE && bad.contains(FOREIGN_KNOB) && bad.contains("got 'Refuse'"), "{}", bad);
        let err = dispatch(&[FORCE.to_string(), REFRESH.to_string()]).expect_err("--force --refresh must refuse");
        assert!(err.status() == exit::USAGE && err.contains("exclusive") && err.contains(USAGE), "{}", err);
    }

    // spec: gate-sdk/SPEC.md §install-hooks — an effective value set to the empty string is refused
    // with nothing placed, its help naming the remedy
    #[test]
    fn an_empty_hooks_path_is_refused_with_nothing_placed() {
        let _knobs = crate::knobenv::lock();
        let (d, top, hooks) = scratch_repo("empty");
        proc::run(&programs::GIT, &["-C", &top, "config", "core.hooksPath", ""]).expect("git config");
        let ran = bare_run(&top, &hooks, &binary(&d)).map(|p| p.record);
        let placed = hooks.exists();
        let _ = std::fs::remove_dir_all(&d);
        let said = ran.expect_err("an empty core.hooksPath was not refused");
        let lines: Vec<&str> = said.lines().collect();
        assert_eq!(lines.len(), 2, "{}", said);
        assert!(lines[0].contains("set to the empty string") && lines[0].ends_with("nothing placed"), "{}", said);
        assert!(lines[1].starts_with("  help: unset it with 'git config --unset core.hooksPath'"), "{}", said);
        assert!(!placed, "the hooks directory was created");
    }

    fn append_config(top: &str, bytes: &[u8]) {
        use std::io::Write;
        let mut f = std::fs::OpenOptions::new().append(true).open(Path::new(top).join(".git/config")).expect("config");
        f.write_all(bytes).expect("appends");
    }

    // spec: gate-sdk/SPEC.md §install-hooks — a value that is not UTF-8, written into the config file
    // as bytes so the case runs on every host, is refused with nothing placed
    #[test]
    fn a_value_that_is_not_utf8_is_refused_with_nothing_placed() {
        let _knobs = crate::knobenv::lock();
        let (d, top, hooks) = scratch_repo("not-utf8");
        append_config(&top, b"[core]\n\thooksPath = h\xffk\n");
        let ran = bare_run(&top, &hooks, &binary(&d)).map(|p| p.record);
        let placed = hooks.exists();
        let _ = std::fs::remove_dir_all(&d);
        let said = ran.expect_err("a core.hooksPath that is not UTF-8 was not refused");
        let lines: Vec<&str> = said.lines().collect();
        assert_eq!(lines.len(), 2, "{}", said);
        assert!(lines[0].starts_with("core.hooksPath is set to 'h\\xffk', which is not UTF-8"), "{}", said);
        assert!(lines[0].ends_with("nothing placed") && lines[1].contains(EFFECTIVE_UNSET), "{}", said);
        assert!(!placed, "the hooks directory was created");
    }

    // spec: gate-sdk/SPEC.md §install-hooks — a local value that is not UTF-8 under a UTF-8
    // worktree-scope value reaches the local read alone, and is refused there
    #[test]
    fn a_local_value_that_is_not_utf8_under_a_worktree_value_is_refused() {
        let _knobs = crate::knobenv::lock();
        let (d, top, hooks) = scratch_repo("local-not-utf8");
        append_config(&top, b"[core]\n\thooksPath = h\xffk\n");
        proc::run(&programs::GIT, &["-C", &top, "config", "extensions.worktreeConfig", "true"]).expect("git config");
        let theirs = walk::child(&d, "theirs").display().to_string();
        proc::run(&programs::GIT, &["-C", &top, "config", "--worktree", "core.hooksPath", &theirs]).expect("git config");
        let ran = bare_run(&top, &hooks, &binary(&d)).map(|p| p.record);
        let placed = hooks.exists();
        let _ = std::fs::remove_dir_all(&d);
        let said = ran.expect_err("a local core.hooksPath that is not UTF-8 was not refused");
        assert!(said.starts_with("core.hooksPath is set locally to 'h\\xffk', which is not UTF-8"), "{}", said);
        assert!(said.contains(LOCAL_UNSET), "{}", said);
        assert!(!placed, "the hooks directory was created");
    }

    // spec: gate-sdk/SPEC.md §install-hooks — a UTF-8 value naming a link to a directory whose name
    // is not UTF-8 is refused naming the resolved directory
    #[cfg(target_os = "linux")]
    #[test]
    fn a_value_resolving_to_a_directory_that_is_not_utf8_is_refused() {
        let _knobs = crate::knobenv::lock();
        use std::os::unix::ffi::OsStrExt;
        let (d, top, hooks) = scratch_repo("resolves-not-utf8");
        let odd = d.join(std::ffi::OsStr::from_bytes(b"h\xffk"));
        plant(&odd, "pre-commit", true);
        let link = d.join("link");
        std::os::unix::fs::symlink(&odd, &link).expect("symlink");
        let value = link.display().to_string();
        proc::run(&programs::GIT, &["-C", &top, "config", "core.hooksPath", &value]).expect("git config");
        let ran = bare_run(&top, &hooks, &binary(&d)).map(|p| p.record);
        let placed = hooks.exists();
        let _ = std::fs::remove_dir_all(&d);
        let said = ran.expect_err("a link to a directory that is not UTF-8 was not refused");
        assert!(said.starts_with(&format!("core.hooksPath '{}' resolves to '", value)), "{}", said);
        assert!(said.contains("/h\\xffk', which is not UTF-8"), "{}", said);
        assert!(!placed, "the hooks directory was created");
    }

    // spec: gate-sdk/SPEC.md §install-hooks — a value ending in a line break keeps it past the one
    // line feed git appends, so the line-break refusal sees it
    #[test]
    fn a_value_ending_in_a_line_break_is_refused() {
        let _knobs = crate::knobenv::lock();
        let (d, top, hooks) = scratch_repo("trailing-break");
        proc::run(&programs::GIT, &["-C", &top, "config", "core.hooksPath", "hk\n"]).expect("git config");
        let ran = bare_run(&top, &hooks, &binary(&d)).map(|p| p.record);
        let placed = hooks.exists();
        let _ = std::fs::remove_dir_all(&d);
        assert!(ran.is_err_and(|e| e.contains("line break")), "a trailing line break was trimmed away");
        assert!(!placed, "the hooks directory was created");
        assert_eq!(git_value(b"hk\n\n"), b"hk\n");
        assert_eq!(git_value(b"hk\r\n"), b"hk\r");
    }

    // spec: gate-sdk/SPEC.md §install-hooks — each byte that is not UTF-8 is escaped as `\xNN` and
    // the rest kept, a replacement character a real name holds included
    #[test]
    fn a_byte_that_is_not_utf8_is_escaped_and_the_rest_kept() {
        assert_eq!(walk::escaped_bytes(b"h\xffk"), "h\\xffk");
        assert_eq!(walk::escaped_bytes(b"\xe2\x82"), "\\xe2\\x82");
        assert_eq!(walk::escaped_bytes("a\u{fffd}é".as_bytes()), "a\u{fffd}é");
    }

    // spec: gate-sdk/SPEC.md §install-hooks — on Windows each unpaired UTF-16 surrogate is escaped
    // as `\u{XXXX}` and a pair, which spells a character, is kept
    #[cfg(windows)]
    #[test]
    fn an_unpaired_surrogate_is_escaped_and_a_pair_kept() {
        use std::os::windows::ffi::OsStringExt;
        let lone = std::ffi::OsString::from_wide(&[0x68, 0xd800, 0x6b]);
        assert_eq!(walk::escaped_os(&lone), "h\\u{d800}k");
        let trailing = std::ffi::OsString::from_wide(&[0xdc00, 0x68]);
        assert_eq!(walk::escaped_os(&trailing), "\\u{dc00}h");
        let pair = std::ffi::OsString::from_wide(&[0xd83d, 0xde00]);
        assert_eq!(walk::escaped_os(&pair), "\u{1f600}");
    }

    // spec: gate-sdk/SPEC.md §install-hooks — a value the local scope does not itself set, here an
    // included file's, records an empty restore
    #[test]
    fn a_hooks_path_set_outside_the_local_scope_records_an_empty_restore() {
        let _knobs = crate::knobenv::lock();
        let (d, top, hooks) = scratch_repo("global");
        let theirs = d.join("global-hooks");
        plant(&theirs, "pre-push", true);
        let included = d.join("gitconfig");
        let value = theirs.display().to_string().replace('\\', "/");
        std::fs::write(&included, format!("[core]\n\thooksPath = {}\n", value)).expect("included config");
        proc::run(&programs::GIT, &["-C", &top, "config", "include.path", &included.display().to_string()]).expect("git config");
        let ran = bare_run(&top, &hooks, &binary(&d)).map(|p| p.forwards);
        let record = hook_launcher::read_chain(&hooks);
        let named = matches!(&record, Ok(Some(c)) if hook_launcher::same_dir(&c.dir, &theirs));
        let _ = std::fs::remove_dir_all(&d);
        assert_eq!(ran, Ok(vec!["pre-push".to_string()]));
        assert!(named, "{:?}", record);
        assert_eq!(record.map(|r| r.map(|c| c.restore)), Ok(Some(String::new())));
    }

    // spec: gate-sdk/SPEC.md §install-hooks — a re-run keeps the record byte-identical and, as a
    // refresh does, forwards a hook the recorded directory gained since the first run
    #[test]
    fn a_rerun_keeps_the_record_and_forwards_a_hook_added_since() {
        let _knobs = crate::knobenv::lock();
        let (d, top, hooks) = scratch_repo("rechain");
        let theirs = d.join("husky");
        proc::run(&programs::GIT, &["-C", &top, "config", "core.hooksPath", &theirs.display().to_string()]).expect("git config");
        plant(&theirs, "pre-push", true);
        let bin = binary(&d);
        bare_run(&top, &hooks, &bin).expect("first run");
        let first = std::fs::read(hooks.join(hook_launcher::CHAIN)).expect("the record");
        plant(&theirs, "post-merge", true);
        let rerun = bare_run(&top, &hooks, &bin).map(|p| (p.record, p.forwards));
        let kept = std::fs::read(hooks.join(hook_launcher::CHAIN)).expect("the record");
        let after_rerun = listed(&hooks);
        std::fs::remove_file(hooks.join(hook_launcher::file_name("post-merge"))).expect("remove");
        let target = refresh_target(&top);
        let refreshed = refresh_place(&bin, &hooks);
        let after_refresh = listed(&hooks);
        let _ = std::fs::remove_dir_all(&d);
        assert_eq!(rerun, Ok((None, vec!["post-merge".to_string(), "pre-push".to_string()])));
        assert_eq!(kept, first, "a re-run rewrote the record");
        let every = vec![
            hook_launcher::CHAIN.to_string(),
            hook_launcher::file_name("commit-msg"),
            hook_launcher::file_name("post-merge"),
            hook_launcher::file_name("pre-commit"),
            hook_launcher::file_name("pre-push"),
        ];
        assert_eq!(after_rerun, every);
        assert_eq!(target, Ok(Some(hooks)));
        assert_eq!(refreshed, Ok(()));
        assert_eq!(after_refresh, every);
    }

    // spec: gate-sdk/SPEC.md §install-hooks — the native Windows refusal names the directory, the
    // hooks and the cause, and its help names the routes
    #[test]
    fn the_capability_refusal_names_the_directory_the_hooks_and_the_routes() {
        let said = live_refusal(Path::new("/r/.husky"), &["pre-commit".to_string(), "pre-push".to_string()], "bin/gates");
        let lines: Vec<&str> = said.lines().collect();
        assert_eq!(lines.len(), 2, "{}", said);
        assert!(lines[0].starts_with("this clone runs hooks from /r/.husky (pre-commit, pre-push)"), "{}", said);
        assert!(lines[0].contains("'git hook run --to-stdin' is not available") && lines[0].ends_with("nothing placed"), "{}", said);
        assert!(lines[1].starts_with("  help: upgrade git") && lines[1].contains("'bin/gates --git-hook pre-commit'"), "{}", said);
    }

    // spec: gate-sdk/SPEC.md §install-hooks — the leg's git runs `git hook run --to-stdin`
    #[cfg(windows)]
    #[test]
    fn the_chain_probe_passes_on_this_git() {
        assert!(chain_probe(), "this git cannot run 'git hook run --to-stdin'");
    }

    // spec: gate-sdk/SPEC.md §install-hooks — a value carrying a line break is refused before
    // anything is placed, the record holding one value per line
    #[test]
    fn a_value_with_a_line_break_is_refused() {
        assert!(record_text(Path::new("/r/hooks"), "a\nb", false).is_err_and(|e| e.contains("line break")));
        assert_eq!(record_text(Path::new("/r/hooks"), "", false).as_deref(), Ok("dir=/r/hooks\nrestore=\n"));
    }

    // spec: gate-sdk/SPEC.md §install-hooks — the two classes Windows PowerShell 5.1 alters are
    // refused naming the value, the class and the respelling, and the control value passes
    #[test]
    fn the_values_windows_powershell_alters_are_refused_naming_the_class() {
        let quote = powershell_altered("a\"b").expect("a double quote was not refused");
        let lines: Vec<&str> = quote.lines().collect();
        assert_eq!(lines.len(), 2, "{}", quote);
        assert!(lines[0].starts_with("core.hooksPath is set locally to 'a\"b'") && lines[0].contains("carries a double quote"), "{}", quote);
        assert!(lines[0].ends_with("nothing placed") && lines[1].contains("admits no double quote in a file name"), "{}", quote);
        let slash = powershell_altered("C:\\probe dir\\").expect("a trailing backslash after whitespace was not refused");
        assert!(slash.contains("'C:\\probe dir\\'") && slash.contains("ends in a backslash"), "{}", slash);
        assert!(slash.contains("without the trailing backslash, which names the same directory"), "{}", slash);
        for passes in ["a b'c", "C:\\hooks\\", "C:\\probe dir", ""] {
            assert_eq!(powershell_altered(passes), None, "{:?}", passes);
        }
    }

    // spec: gate-sdk/SPEC.md §install-hooks — a relative core.hooksPath resolves physically, as git
    // resolves it: `alias/../hooks` with `alias` a link reads the link target's sibling, never the
    // lexical `<top>/hooks`
    #[cfg(unix)]
    #[test]
    fn a_hooks_path_through_a_link_and_dotdot_reads_the_directory_git_runs() {
        let _knobs = crate::knobenv::lock();
        let (d, top, hooks) = scratch_repo("physical");
        let outside = d.join("outside");
        std::fs::create_dir_all(outside.join("sub")).expect("scratch");
        std::os::unix::fs::symlink(outside.join("sub"), Path::new(&top).join("alias")).expect("symlink");
        plant(&outside.join("hooks"), "pre-commit", true);
        std::fs::create_dir_all(Path::new(&top).join("hooks")).expect("the lexical reading's directory");
        proc::run(&programs::GIT, &["-C", &top, "config", "core.hooksPath", "alias/../hooks"]).expect("git config");
        let got = prior(&top, &hooks);
        let runs = outside.join("hooks");
        let same = matches!(&got, Ok(Prior::Live { dir, .. }) if hook_launcher::same_dir(dir, &runs));
        let _ = std::fs::remove_dir_all(&d);
        assert!(matches!(&got, Ok(Prior::Live { names, .. }) if names == &vec!["pre-commit".to_string()]), "{:?}", got);
        assert!(same, "{:?} is not {}", got, runs.display());
    }

    // spec: gate-sdk/SPEC.md §install-hooks — on a host with an executable bit, a hook without it is
    // one git skips, so it proceeds
    #[cfg(unix)]
    #[test]
    fn a_hook_without_the_executable_bit_proceeds() {
        let _knobs = crate::knobenv::lock();
        let (d, top, hooks) = scratch_repo("bit");
        plant(&PathBuf::from(format!("{}/.git/hooks", top)), "pre-commit", false);
        let got = prior(&top, &hooks);
        let _ = std::fs::remove_dir_all(&d);
        assert!(matches!(&got, Ok(Prior::Quiet { set: None, .. })), "{:?}", got);
    }

    // spec: gate-sdk/SPEC.md §install-hooks — a core.hooksPath already naming the hooks directory is
    // a re-run, whatever the default directory holds
    #[test]
    fn a_rerun_proceeds_past_a_live_hook_in_the_default_directory() {
        let _knobs = crate::knobenv::lock();
        let (d, top, hooks) = scratch_repo("rerun");
        plant(&PathBuf::from(format!("{}/.git/hooks", top)), "pre-commit", true);
        proc::run(&programs::GIT, &["-C", &top, "config", "core.hooksPath", &hooks.display().to_string()]).expect("git config");
        let got = prior(&top, &hooks);
        let _ = std::fs::remove_dir_all(&d);
        assert_eq!(got, Ok(Prior::Own));
    }

    // spec: gate-sdk/SPEC.md §install-hooks — both served hooks are placed whatever the registry
    // holds, each the binary's bytes, and a re-run replaces a file already there
    #[test]
    fn both_hooks_are_placed_and_a_rerun_replaces_them() {
        let d = crate::scratch::temp(format!("checkwright-install-hooks.{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).expect("scratch");
        let (bin, hooks) = (d.join("bin"), d.join("git/gate-hooks"));
        std::fs::write(&bin, "one").expect("binary");
        place(&bin, &hooks, &[]).expect("first placement");
        let names: Vec<String> = walk::list_dir(&hooks).expect("lists").into_iter().map(|(n, _)| n).collect();
        std::fs::remove_file(&bin).expect("the update's unlink");
        std::fs::write(&bin, "two").expect("the updated binary");
        let stale = std::fs::read_to_string(hooks.join(hook_launcher::file_name("pre-commit"))).expect("reads");
        place(&bin, &hooks, &[]).expect("second placement");
        let fresh: Vec<String> = hook_launcher::SERVED
            .iter()
            .map(|h| std::fs::read_to_string(hooks.join(hook_launcher::file_name(h))).expect("reads"))
            .collect();
        let executable = crate::proc::is_executable(&hooks.join(hook_launcher::file_name("commit-msg")));
        let _ = std::fs::remove_dir_all(&d);
        assert_eq!(names, vec![hook_launcher::file_name("commit-msg"), hook_launcher::file_name("pre-commit")]);
        assert_eq!(stale, "one", "a replaced binary must leave the placed hook as it was");
        assert_eq!(fresh, vec!["two".to_string(), "two".to_string()]);
        assert!(executable);
    }

    // spec: gate-sdk/SPEC.md §install-hooks — a replacement that cannot be written leaves both
    // hooks as they were and no sibling behind, and so does a re-run over an unchanged binary
    #[test]
    fn a_replacement_that_cannot_be_written_leaves_the_placed_hooks() {
        let d = crate::scratch::temp(format!("checkwright-install-hooks-kept.{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).expect("scratch");
        let (bin, hooks) = (d.join("bin"), d.join("git/gate-hooks"));
        std::fs::write(&bin, "one").expect("binary");
        place(&bin, &hooks, &[]).expect("first placement");
        place(&bin, &hooks, &[]).expect("a re-run over the same file");
        let listed = |dir: &Path| -> Vec<String> { walk::list_dir(dir).expect("lists").into_iter().map(|(n, _)| n).collect() };
        let rerun = listed(&hooks);
        let refused = place(&d.join("no-such-binary"), &hooks, &[]);
        let after = listed(&hooks);
        let kept: Vec<String> = hook_launcher::SERVED
            .iter()
            .map(|h| std::fs::read_to_string(hooks.join(hook_launcher::file_name(h))).expect("the hook is still there"))
            .collect();
        let _ = std::fs::remove_dir_all(&d);
        let both = vec![hook_launcher::file_name("commit-msg"), hook_launcher::file_name("pre-commit")];
        assert_eq!(rerun, both, "a re-run left a sibling behind");
        assert!(refused.is_err_and(|e| e.contains("cannot place")), "an absent source must refuse");
        assert_eq!(after, both, "a refused placement left a sibling behind or removed a hook");
        assert_eq!(kept, vec!["one".to_string(), "one".to_string()]);
    }

    // spec: gate-sdk/SPEC.md §install-hooks — two placements forced onto one sibling name: the
    // second refuses, writes nothing through the first's sibling and leaves it there, and a
    // placement under a name of its own replaces both hooks
    #[test]
    fn a_placement_drawing_a_name_already_there_refuses_and_leaves_it() {
        let d = crate::scratch::temp(format!("checkwright-install-hooks-survivor.{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).expect("scratch");
        let (bin, hooks) = (d.join("bin"), d.join("git/gate-hooks"));
        std::fs::write(&bin, "one").expect("binary");
        place(&bin, &hooks, &[]).expect("first placement");
        std::fs::remove_file(&bin).expect("the update's unlink");
        std::fs::write(&bin, "two").expect("the updated binary");
        let served = hooks.join(hook_launcher::file_name("pre-commit"));
        let theirs = hooks.join(staged_name("pre-commit", "7.drawn"));
        std::fs::hard_link(&served, &theirs).expect("another placement's sibling");
        let copied = copy_new(&bin, &theirs);
        let second = place_as(&bin, &hooks, &[], "7.drawn");
        let through = std::fs::read_to_string(&served).expect("reads");
        let kept = std::fs::read_to_string(&theirs).unwrap_or_default();
        let replaced = place(&bin, &hooks, &[]);
        let fresh = std::fs::read_to_string(&served).expect("reads");
        let left: Vec<String> = walk::list_dir(&hooks).expect("lists").into_iter().map(|(n, _)| n).collect();
        let _ = std::fs::remove_dir_all(&d);
        assert!(copied.is_err_and(|e| e.kind() == std::io::ErrorKind::AlreadyExists), "the copy opened a name already there");
        assert!(second.is_err_and(|e| e.contains("cannot place")), "a second placement on one name must refuse");
        assert_eq!(through, "one", "the refused placement wrote through the sibling into the placed hook");
        assert_eq!(kept, "one", "the refused placement removed or replaced the other's sibling");
        assert_eq!(replaced, Ok(()));
        assert_eq!(fresh, "two");
        assert_eq!(
            left,
            vec![
                hook_launcher::file_name("commit-msg"),
                hook_launcher::file_name("pre-commit"),
                staged_name("pre-commit", "7.drawn")
            ],
            "a placement left its own sibling behind or removed another's"
        );
    }

    // spec: gate-sdk/SPEC.md §install-hooks — two runs of one process draw two names, and a
    // sibling that cannot be removed is reported with its path where an absent one is not
    #[test]
    fn a_run_draws_its_own_name_and_a_failed_removal_is_reported() {
        let d = crate::scratch::temp(format!("checkwright-install-hooks-removal.{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(d.join("held")).expect("scratch");
        let (first, second) = (run_tag(), run_tag());
        let held = remove_own(&d.join("held"));
        let absent = remove_own(&d.join("absent"));
        let _ = std::fs::remove_dir_all(&d);
        assert_ne!(first, second, "two runs drew one sibling name");
        assert!(first.starts_with(&format!("{}.", std::process::id())), "{}", first);
        assert!(held.is_some_and(|r| r.contains("cannot remove") && r.contains("held")), "a failed removal went unreported");
        assert_eq!(absent, None);
    }

    struct CutShort<F: FnMut()>(F);

    impl<F: FnMut()> std::io::Read for CutShort<F> {
        fn read(&mut self, _: &mut [u8]) -> std::io::Result<usize> {
            (self.0)();
            Err(std::io::Error::other("the source went away"))
        }
    }

    // spec: gate-sdk/SPEC.md §install-hooks — a copy cut short removes the file it created, and a
    // sibling it cannot remove is named in the refusal
    #[test]
    fn a_copy_cut_short_removes_its_file_or_names_it() {
        let d = crate::scratch::temp(format!("checkwright-install-hooks-cut.{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).expect("scratch");
        let (gone, held) = (d.join("gone"), d.join("held"));
        let removed = copy_from(&mut CutShort(|| {}), &gone);
        let left = gone.exists();
        let swap = || {
            if cfg!(unix) {
                std::fs::remove_file(&held).expect("unlinks the open sibling");
                std::fs::create_dir(&held).expect("a name the removal cannot take");
            }
        };
        let kept = copy_from(&mut CutShort(swap), &held);
        let _ = std::fs::remove_dir_all(&d);
        assert!(removed.is_err_and(|e| !e.to_string().contains("cannot remove")), "a removal that worked was reported");
        assert!(!left, "a copy cut short left its file behind");
        let named = kept.is_err_and(|e| {
            let said = e.to_string();
            said.contains("the source went away") && said.contains("cannot remove") && said.contains("held")
        });
        assert_eq!(named, cfg!(unix), "a failed removal must join the refusal");
    }

    // spec: gate-sdk/SPEC.md §install-hooks — another run's sibling is neither removed nor renamed
    #[test]
    fn another_runs_sibling_is_left_alone() {
        let d = crate::scratch::temp(format!("checkwright-install-hooks-foreign.{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(d.join("git/gate-hooks")).expect("scratch");
        let (bin, hooks) = (d.join("bin"), d.join("git/gate-hooks"));
        std::fs::write(&bin, "one").expect("binary");
        let foreign: Vec<PathBuf> = hook_launcher::SERVED
            .iter()
            .map(|h| hooks.join(format!("{}{}.0", hook_launcher::file_name(h), STAGED_SUFFIX)))
            .collect();
        for f in &foreign {
            std::fs::write(f, "theirs").expect("another run's sibling");
        }
        let placed = place(&bin, &hooks, &[]);
        let kept: Vec<String> = foreign.iter().map(|f| std::fs::read_to_string(f).unwrap_or_default()).collect();
        let _ = std::fs::remove_dir_all(&d);
        assert_eq!(placed, Ok(()));
        assert_eq!(kept, vec!["theirs".to_string(), "theirs".to_string()]);
    }
}
