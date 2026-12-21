// spec: gate-sdk/SPEC.md §upgrade-smoke — the two-phase upgrade proof, an `Arm::Run`
// member: its contract is the exit status (2 broken tag or environment, 1 upgrade finding, 0 clean
// with one verdict line on stdout), which `Arm::Emit` collapses to 0, 2 or 3
use crate::declaration::{self, SectionVerdict, TokenRule};
use crate::emit::csmoke;
use crate::ere::Ere;
use crate::exit;
use crate::installer::{phase_a, recipe, GATES_DIR};
use crate::proc::{self, Sink, Stderr};
use crate::programs;
use crate::release_sections;
use crate::walk;
use std::path::Path;

// spec: gate-sdk/SPEC.md §upgrade-smoke — the five knobs the resolve step reads, plus the binary
// path the in-process placement and the scratch `.gitignore` line read.
pub const KNOBS: &[&str] = &[
    "GATE_SDK_UPGRADE_REPO",
    "GATE_SDK_UPGRADE_FROM",
    "GATE_SDK_UPGRADE_TO",
    "GATE_SDK_TMP_DIR",
    "GATE_SDK_WORKFLOW_DIR",
    "GATE_SDK_NATIVE_BIN",
    "GATE_SDK_RELEASE_SECTIONS",
    "GATE_SDK_RELEASE_SECTION_ALIASES",
];

const NAME: &str = "upgrade-smoke";
const SURFACE: &str = "release-declarations.md";

// spec: gate-sdk/SPEC.md §upgrade-smoke — the exit-status contract as a type, so a finding cannot
// be raised on a broken environment's spelling or the reverse
#[derive(Debug)]
struct Fail {
    code: i32,
    report: Vec<String>,
}

fn broken(lines: Vec<String>) -> Fail {
    Fail {
        code: exit::FAIL_ENV,
        report: lines,
    }
}

fn finding(lines: Vec<String>) -> Fail {
    Fail {
        code: 1,
        report: lines,
    }
}

fn one(line: String) -> Vec<String> {
    vec![line]
}

// spec: gate-sdk/SPEC.md §upgrade-smoke — a knob that does not resolve is a broken
// environment, never an upgrade finding
fn knob(name: &str) -> Result<String, Fail> {
    walk::knob_scalar(name).map_err(|e| broken(one(format!("{}: {}", NAME, e))))
}

// spec: gate-sdk/SPEC.md §upgrade-smoke — the extracted trees, the per-ref clones and the
// scratch consumer all lie under `work` or `consumer`, so `Drop` removing those two removes
// everything a run wrote, a killed run's residue included
struct Scratch {
    repo: String,
    work: String,
    consumer: String,
}

impl Drop for Scratch {
    fn drop(&mut self) {
        if !self.work.is_empty() {
            let _ = std::fs::remove_dir_all(&self.work);
        }
        if !self.consumer.is_empty() {
            let _ = std::fs::remove_dir_all(&self.consumer);
        }
    }
}

pub fn run(args: &[String]) -> i32 {
    // spec: gate-sdk/SPEC.md §upgrade-smoke — the member takes no positional and no flag, so an
    // argument is a refusal rather than a silently ignored word
    if let Some(a) = args.first() {
        eprintln!("{}: takes no arguments (got: {})", NAME, a);
        return exit::USAGE;
    }
    match smoke() {
        Ok(line) => {
            println!("{}", line);
            0
        }
        Err(f) => {
            for l in &f.report {
                eprintln!("{}", l);
            }
            f.code
        }
    }
}

// spec: gate-sdk/SPEC.md §upgrade-smoke — the whole suite in the shell driver's order: resolve,
// archive both refs, seed and baseline at FROM, swap to TO, judge determinism, retire the replaced
// shell configs, regenerate, then contain the phase-B red set inside TO's declaration
fn smoke() -> Result<String, Fail> {
    let repo = resolve_repo()?;
    let from = resolve_from(&repo)?;
    let to = resolve_to(&repo)?;

    let base = scratch_base()?;
    let work = mktemp_dir(&base)?;
    let mut env = Scratch {
        repo: repo.clone(),
        work: work.clone(),
        consumer: String::new(),
    };

    let from_tree = format!("{}/from", work);
    let to_tree = format!("{}/to", work);
    for t in [&from_tree, &to_tree] {
        std::fs::create_dir_all(t)
            .map_err(|e| broken(one(format!("{}: cannot create {}: {}", NAME, t, e))))?;
    }
    extract(&repo, &from, &from_tree)?;
    extract(&repo, &to, &to_tree)?;

    let fromroots = kit_dirs_in(&from_tree)?;
    let toroots = kit_dirs_in(&to_tree)?;
    if fromroots.is_empty() {
        return Err(broken(one(format!(
            "{}: no vendorable kits at FROM ({})",
            NAME, from
        ))));
    }
    if toroots.is_empty() {
        return Err(broken(one(format!(
            "{}: no vendorable kits at TO ({})",
            NAME, to
        ))));
    }

    // spec: gate-sdk/SPEC.md §upgrade-smoke — step 1: FROM's kits paired with FROM's own binary, so
    // phase 1's claim is about FROM alone
    let mut from_bin = String::new();
    if csmoke::gate_descriptors(&fromroots) > 0 {
        from_bin = ref_binary_tree(&mut env, &from, "from", &work)?;
    }
    let consumer = vendor_and_install(&mut env, &base, &from_bin, &fromroots, &from)?;
    let seeded = seed_config_seam(Path::new(&consumer), &fromroots)?;
    if !seeded.is_empty() {
        amend_baseline(&consumer, &from)?;
    }

    let (rc, out) = run_battery(&consumer)?;
    if rc != 0 || !green(&out)? {
        let mut r = one(format!(
            "{}: FAIL(env) — the FROM baseline ({}) is not green under zero config; the tag itself is broken, not an upgrade finding",
            NAME, from
        ));
        r.push(out.trim_end().to_string());
        return Err(broken(r));
    }

    // spec: gate-sdk/SPEC.md §upgrade-smoke — phase A, step 1 of 3: the vendored kit directories are
    // replaced wholesale at TO, the contract's consumer step
    let mut seen: Vec<String> = Vec::new();
    for r in &fromroots {
        let k = basename(r);
        let _ = std::fs::remove_dir_all(format!("{}/{}", consumer, k));
    }
    for r in &toroots {
        let k = basename(r);
        copy_tree(r, &format!("{}/{}", consumer, k))?;
        seen.push(k);
    }
    for r in &fromroots {
        let k = basename(r);
        if !seen.contains(&k) {
            seen.push(k);
        }
    }

    // spec: gate-sdk/SPEC.md §upgrade-smoke — the binary is re-placed in the motion that swaps the
    // kit directories, because that swap *is* the upgrade transition
    if csmoke::gate_descriptors(&toroots) > 0 {
        let tree = ref_binary_tree(&mut env, &to, "to", &work)?;
        place_binary(&consumer, &tree, &toroots, &to)?;
    }

    determinism(&consumer, &seen)?;
    retire_shell_configs(Path::new(&consumer), &toroots)?;
    regenerate(&consumer, &to)?;
    commit_phase_a(&consumer, &to)?;

    let (decl_src, allowed) = declared_set(&repo, &to, &to_tree)?;
    let (rc, out) = run_battery(&consumer)?;
    let red = red_set(rc, &out)?;

    if !red.is_empty() && decl_src.is_empty() {
        return Err(no_declaration(&repo, &to, &red)?);
    }
    let undeclared: Vec<&String> = red.iter().filter(|g| !allowed.contains(g)).collect();
    if !undeclared.is_empty() {
        let mut r = one(format!(
            "{}: FAIL — gate(s) went red that TO's gates-section declaration does not name:",
            NAME
        ));
        for g in &undeclared {
            r.push(format!("  {}", g));
        }
        r.push(format!(
            "  each red must be named in {} — a bullet in the gates section of the note or of the release declaration surface — or the tree fixed (installer/SPEC.md §The upgrade contract).",
            decl_src
        ));
        return Err(finding(r));
    }

    Ok(format!(
        "UPGRADE-SMOKE: clean ({} → {}; {}→{} kits vendored, phase A deterministic, red set {} ⊆ {} declared by {})",
        from,
        to,
        fromroots.len(),
        toroots.len(),
        red.len(),
        allowed.len(),
        if decl_src.is_empty() {
            "no declaration".to_string()
        } else {
            decl_src
        }
    ))
}

// spec: gate-sdk/SPEC.md §upgrade-smoke — `GATE_SDK_UPGRADE_REPO` empty means *derive it*: the
// enclosing repo's toplevel, the value the deleted driver computed inline.
fn resolve_repo() -> Result<String, Fail> {
    let mut repo = knob("GATE_SDK_UPGRADE_REPO")?;
    if repo.is_empty() {
        repo = walk::toplevel_opt()
            .map_err(|e| broken(one(format!("{}: {}", NAME, e))))?
            .unwrap_or_default();
    }
    if repo.is_empty() || !is_toplevel(&repo) {
        let shown = if repo.is_empty() { "<unset>" } else { &repo };
        return Err(broken(one(format!(
            "{}: GATE_SDK_UPGRADE_REPO is not a git repository: {}",
            NAME, shown
        ))));
    }
    Ok(repo)
}

// spec: gate-sdk/SPEC.md §upgrade-smoke — the repo predicate is git's own answer, a work tree's
// toplevel, so a linked worktree, whose `.git` is a pointer file, is a repository like a main checkout
fn is_toplevel(repo: &str) -> bool {
    match proc::run(&programs::GIT, &["-C", repo, "rev-parse", "--show-cdup"]) {
        Ok(c) => c.stdout().map(|o| o.iter().all(u8::is_ascii_whitespace)).unwrap_or(false),
        Err(_) => false,
    }
}

// spec: gate-sdk/SPEC.md §upgrade-smoke — `GATE_SDK_UPGRADE_FROM` empty means *derive it*: the
// source repo's newest `v*` tag, and none resolvable is exit 2 rather than a skip
fn resolve_from(repo: &str) -> Result<String, Fail> {
    let mut from = knob("GATE_SDK_UPGRADE_FROM")?;
    if from.is_empty() {
        let c = proc::run(
            &programs::GIT,
            &["-C", repo, "tag", "--list", "v*", "--sort=-v:refname"],
        )
        .map_err(|e| broken(one(format!("{}: {}", NAME, e))))?;
        from = c
            .stdout()
            .map(|o| String::from_utf8_lossy(o).into_owned())
            .unwrap_or_default()
            .lines()
            .next()
            .unwrap_or("")
            .trim()
            .to_string();
    }
    if from.is_empty() {
        return Err(broken(one(format!(
            "{}: no FROM ref — GATE_SDK_UPGRADE_FROM unset and no v* tag in {}; the baseline is unresolvable",
            NAME, repo
        ))));
    }
    if !resolves(repo, &from) {
        return Err(broken(one(format!(
            "{}: FROM ref does not resolve to a commit: {}",
            NAME, from
        ))));
    }
    Ok(from)
}

fn resolve_to(repo: &str) -> Result<String, Fail> {
    let to = knob("GATE_SDK_UPGRADE_TO")?;
    if !resolves(repo, &to) {
        return Err(broken(one(format!(
            "{}: TO ref does not resolve to a commit: {}",
            NAME, to
        ))));
    }
    Ok(to)
}

fn resolves(repo: &str, git_ref: &str) -> bool {
    let spec = format!("{}^{{commit}}", git_ref);
    matches!(
        proc::run(&programs::GIT, &["-C", repo, "rev-parse", "--verify", "-q", &spec]),
        Ok(c) if c.stdout().is_some()
    )
}

// spec: gate-sdk/SPEC.md §upgrade-smoke — the scratch base is `GATE_SDK_TMP_DIR`, absolutized the
// way the shell form's `cd && pwd` did, because every child below is spawned from another directory
fn scratch_base() -> Result<String, Fail> {
    let dir = knob("GATE_SDK_TMP_DIR")?;
    walk::make_scratch(&dir)
        .map_err(|e| broken(one(format!("{}: cannot create scratch base {}: {}", NAME, dir, e))))?;
    let here = walk::cwd().map_err(|e| broken(one(format!("{}: {}", NAME, e))))?;
    Ok(walk::abs_against(&here, &dir))
}

fn mktemp_dir(base: &str) -> Result<String, Fail> {
    let template = format!("{}/upgrade-smoke.XXXXXX", base);
    let c = proc::run(&programs::MKTEMP, &["-d", &template])
        .map_err(|e| broken(one(format!("{}: {}", NAME, e))))?;
    match c.stdout() {
        Some(o) => Ok(String::from_utf8_lossy(o).trim().to_string()),
        None => Err(broken(one(format!(
            "{}: cannot create a scratch directory under {}",
            NAME, base
        )))),
    }
}

// spec: gate-sdk/SPEC.md §upgrade-smoke — `git archive | tar -x`, the committed-content-only read
// the untagged-TO declaration arm depends on. The pipeline keeps its shell spelling because
// `pipefail` over an abandoned producer is the property being relied on.
fn extract(repo: &str, git_ref: &str, tree: &str) -> Result<(), Fail> {
    let script = r#"set -o pipefail; git -C "$1" archive "$2" | tar -x -C "$3""#;
    let done = bash(script, &[repo, git_ref, tree], Stderr::Inherit)?;
    if done.code() != 0 {
        return Err(broken(one(format!(
            "{}: git archive of {} failed",
            NAME, git_ref
        ))));
    }
    Ok(())
}

// spec: gate-sdk/SPEC.md §upgrade-smoke — a ref's vendorable kits are the dirs shipping
// `smoke/install.sh` (§Consumer smoke's per-kit contract), gate-sdk first
fn kit_dirs_in(tree: &str) -> Result<Vec<String>, Fail> {
    let mut out: Vec<String> = Vec::new();
    if Path::new(&format!("{}/gate-sdk/smoke/install.sh", tree)).is_file() {
        out.push(format!("{}/gate-sdk", tree));
    }
    let entries = walk::list_dir(Path::new(tree))
        .map_err(|e| broken(one(format!("{}: {}", NAME, e))))?;
    for (name, is_dir) in entries {
        if !is_dir || name.starts_with('.') || name == "gate-sdk" {
            continue;
        }
        if Path::new(&format!("{}/{}/smoke/install.sh", tree, name)).is_file() {
            out.push(format!("{}/{}", tree, name));
        }
    }
    Ok(out)
}

// spec: gate-sdk/SPEC.md §upgrade-smoke — `bash -c <script> bash <args…>`, wearing this arm's
// failure type: a spawn this member could not make is a broken environment, never an upgrade finding.
fn bash(script: &str, args: &[&str], stderr: Stderr) -> Result<proc::Streamed, Fail> {
    let mut argv: Vec<&str> = vec!["-c", script, "bash"];
    argv.extend_from_slice(args);
    proc::run_streamed_without(&programs::BASH, &argv, b"", stderr, csmoke::SCRATCH_UNSET)
        .map_err(|e| broken(one(format!("{}: {}", NAME, e))))
}

// spec: gate-sdk/SPEC.md §upgrade-smoke — the installers' output stays on stderr, where this arm's
// stdout keeps its one verdict line, and a failed build's directory still reaches the teardown.
fn vendor_and_install(
    env: &mut Scratch,
    base: &str,
    host: &str,
    roots: &[String],
    from: &str,
) -> Result<String, Fail> {
    match csmoke::vendor_and_install(host, roots, base, &Sink::Stderr) {
        Ok(built) => {
            env.consumer = built.dir.clone();
            Ok(built.dir)
        }
        Err(e) => {
            env.consumer = e.dir;
            Err(broken(vec![
                format!("{}: {}", NAME, e.message),
                format!(
                    "{}: vendoring the FROM baseline ({}) failed — a broken tag, not an upgrade finding",
                    NAME, from
                ),
            ]))
        }
    }
}

// spec: gate-sdk/SPEC.md §upgrade-smoke — the FROM consumer is seeded with the config seam `init`
// derives, through `recipe::config_seam_plan` and never a second derivation, and a copy lands only
// where nothing is, so a config a kit smoke wrote is kept
fn seed_config_seam(consumer: &Path, roots: &[String]) -> Result<Vec<String>, Fail> {
    let mut seeded: Vec<String> = Vec::new();
    for r in roots {
        let kit = consumer.join(basename(r));
        for (src, dest) in recipe::config_seam_plan(&kit, GATES_DIR) {
            let target = consumer.join(&dest);
            if target.symlink_metadata().is_ok() {
                continue;
            }
            if let Some(parent) = target.parent() {
                std::fs::create_dir_all(parent).map_err(|e| {
                    broken(one(format!("{}: cannot create {}: {}", NAME, parent.display(), e)))
                })?;
            }
            std::fs::copy(&src, &target).map_err(|e| {
                broken(one(format!("{}: cannot seed {}: {}", NAME, dest, e)))
            })?;
            seeded.push(dest);
        }
    }
    Ok(seeded)
}

fn retire_shell_configs(consumer: &Path, to_roots: &[String]) -> Result<Vec<String>, Fail> {
    let roots: Vec<&Path> = to_roots.iter().map(Path::new).collect();
    phase_a::retire_shell_configs(consumer, &roots, GATES_DIR)
        .map_err(|(legacy, e)| broken(one(format!("{}: cannot retire {}: {}", NAME, legacy, e))))
}

// spec: gate-sdk/SPEC.md §upgrade-smoke — the seeded copies ride the baseline commit itself, so the
// FROM baseline is one commit an init-seeded consumer would hold
fn amend_baseline(consumer: &str, from: &str) -> Result<(), Fail> {
    stage_all(consumer)?;
    let amended = proc::run(
        &programs::GIT,
        &[
            "-C", consumer, "-c", "user.email=smoke@example.invalid", "-c", "user.name=smoke",
            "commit", "-q", "--no-verify", "--amend", "--no-edit",
        ],
    )
    .map_err(|e| broken(one(format!("{}: {}", NAME, e))))?;
    if amended.stdout().is_none() {
        return Err(broken(one(format!(
            "{}: FAIL(env) — could not commit the seeded config seam into the FROM baseline ({})",
            NAME, from
        ))));
    }
    Ok(())
}

// spec: gate-sdk/SPEC.md §upgrade-smoke — a placement this arm could not make is a broken
// environment and never an upgrade finding.
fn place_binary(consumer: &str, host: &str, roots: &[String], to: &str) -> Result<(), Fail> {
    csmoke::place_binary(consumer, host, roots).map_err(|e| {
        let mut r = e.lines();
        r[0] = format!("{}: {}", NAME, r[0]);
        r.push(format!(
            "{}: FAIL(env) — could not place TO ({})'s gate binary in the scratch consumer",
            NAME, to
        ));
        broken(r)
    })
}

// spec: gate-sdk/SPEC.md §upgrade-smoke — a ref's binary is a shared local clone under the
// scratch base checked out at that ref, never a linked worktree: a clone registers nothing
// outside scratch for a killed run to leave behind
fn ref_binary_tree(
    env: &mut Scratch,
    git_ref: &str,
    label: &str,
    work: &str,
) -> Result<String, Fail> {
    if !proc::on_path(&programs::CARGO) {
        return Err(broken(one(format!(
            "{}: FAIL(env) — the {} ref ({}) dispatches gate(s) to the binary and cargo is not on PATH; this suite builds one binary per ref",
            NAME, label, git_ref
        ))));
    }
    let wt = format!("{}/checkout-{}", work, label);
    let commit_spec = format!("{}^{{commit}}", git_ref);
    let commit = proc::run(
        &programs::GIT,
        &["-C", &env.repo, "rev-parse", "--verify", "-q", &commit_spec],
    )
    .ok()
    .and_then(|c| c.stdout().map(|o| String::from_utf8_lossy(o).trim().to_string()));
    let checked_out = match &commit {
        Some(commit) => {
            let cloned = proc::run(
                &programs::GIT,
                &["clone", "-q", "--shared", "--no-checkout", &env.repo, &wt],
            )
            .map(|c| c.stdout().is_some())
            .unwrap_or(false);
            cloned
                && proc::run(
                    &programs::GIT,
                    &["-C", &wt, "checkout", "-q", "--detach", commit],
                )
                .map(|c| c.stdout().is_some())
                .unwrap_or(false)
        }
        None => false,
    };
    if !checked_out {
        return Err(broken(one(format!(
            "{}: FAIL(env) — could not check out the {} ref ({})",
            NAME, label, git_ref
        ))));
    }
    // spec: gate-sdk/SPEC.md §upgrade-smoke — a ref that dispatches and carries no crate is a tag
    // fact; the one thing this must not do is fall back to the host's binary
    if !Path::new(&format!("{}/native", wt)).is_dir() {
        return Err(broken(one(format!(
            "{}: FAIL(env) — the {} ref ({}) dispatches gate(s) to the binary and carries no crate to build one from; a broken tag, not an upgrade finding",
            NAME, label, git_ref
        ))));
    }
    let built = proc::run_merged(
        &programs::BASH,
        &["-c", r#"cd "$1/native" && exec cargo build --release"#, "bash", &wt],
    )
    .map_err(|e| broken(one(format!("{}: {}", NAME, e))))?;
    if !built.succeeded() {
        return Err(broken(vec![
            format!(
                "{}: FAIL(env) — the {} ref ({}) will not build its gate binary under this toolchain; an environment or tag fact, never an upgrade finding",
                NAME, label, git_ref
            ),
            String::from_utf8_lossy(built.output()).into_owned(),
        ]));
    }
    Ok(wt)
}

// spec: gate-sdk/SPEC.md §upgrade-smoke — the scratch consumer's battery, run at its own ref
// against its own ref's binary, with the two streams merged as the shell form's `2>&1` merged them
fn run_battery(consumer: &str) -> Result<(i32, String), Fail> {
    let m = proc::run_merged_scrubbed(
        &programs::BASH,
        &[
            "-c",
            // door-contributor: a source-clone smoke drives the vendored front end on purpose; executed, never printed
            r#"cd "$1" && export GATE_SDK_ROOT="$1/gate-sdk" && exec bash gate-sdk/bin/run-gates.sh"#,
            "bash",
            consumer,
        ],
        &[],
        Path::new(consumer),
        csmoke::SCRATCH_UNSET,
    )
    .map_err(|e| broken(one(format!("{}: {}", NAME, e))))?;
    Ok((
        m.reported_code(),
        String::from_utf8_lossy(m.output()).into_owned(),
    ))
}

// spec: gate-sdk/SPEC.md §upgrade-smoke — the battery summary is read out of the *scratch
// consumer's* stdout, a producer at a different ref: the two literals are the recorded cross-ref
// coupling, and calling the runner in process would destroy the pairing the suite asserts.
fn green(out: &str) -> Result<bool, Fail> {
    Ok(compiled("All [0-9]+ gates passed")?.is_match(out))
}

fn compiled(pattern: &str) -> Result<Ere, Fail> {
    Ere::compile(pattern).map_err(|e| {
        broken(one(format!(
            "{}: cannot compile the battery-summary pattern {}: {}",
            NAME, pattern, e
        )))
    })
}

fn basename(p: &str) -> String {
    p.trim_end_matches('/')
        .rsplit('/')
        .next()
        .unwrap_or(p)
        .to_string()
}

// spec: gate-sdk/SPEC.md §upgrade-smoke — `cp -R` rather than a crate-side tree walk: the kit trees
// carry executable bits the installer runs off, and `cp` is on `GATE_SDK_PROGRAM_FLOOR`
fn copy_tree(src: &str, dest: &str) -> Result<(), Fail> {
    let done = bash(r#"cp -R "$1" "$2""#, &[src, dest], Stderr::Inherit)?;
    if done.code() != 0 {
        return Err(broken(one(format!(
            "{}: cannot place the TO kit {} in the scratch consumer",
            NAME,
            basename(src)
        ))));
    }
    Ok(())
}

// spec: gate-sdk/SPEC.md §upgrade-smoke — determinism is measured on the **sync alone**, before any
// regen step has run, so the claim stays exactly the sync's: it loses nothing a consumer owns
fn determinism(consumer: &str, seen: &[String]) -> Result<(), Fail> {
    stage_all(consumer)?;
    let listed = crate::listing::names(Some(consumer), &["diff", "--cached", "-z", "--name-only"]).map_err(|e| {
        broken(one(format!(
            "{}: {}",
            NAME,
            e.text_or(|_| "cannot read the scratch consumer's staged set".to_string())
        )))
    })?;
    let stray: Vec<&str> = listed
        .iter()
        .map(String::as_str)
        .filter(|p| {
            let top = p.split('/').next().unwrap_or(p);
            !seen.iter().any(|k| k == top)
        })
        .collect();
    if stray.is_empty() {
        return Ok(());
    }
    let mut r = one(format!(
        "{}: FAIL — the phase-A kit sync is non-deterministic: it changed consumer files outside the kit roots:",
        NAME
    ));
    for p in stray {
        r.push(format!("  {}", p));
    }
    r.push(
        "  the wholesale kit-sync must lose nothing a consumer owns (installer/SPEC.md §The upgrade contract).".to_string(),
    );
    Err(finding(r))
}

fn stage_all(consumer: &str) -> Result<(), Fail> {
    proc::run(&programs::GIT, &["-C", consumer, "add", "-A"])
        .map_err(|e| broken(one(format!("{}: {}", NAME, e))))?;
    Ok(())
}

// spec: gate-sdk/SPEC.md §upgrade-smoke — phase A, step 3 of 3: the regen runs *after* the sync has
// been judged, through the vendored front end, and the installers re-run after it
fn regenerate(consumer: &str, to: &str) -> Result<(), Fail> {
    let arm = |args: &[&str]| -> Result<(i32, Vec<u8>), String> {
        let mut argv: Vec<&str> = vec![
            "-c",
            // door-contributor: a source-clone smoke drives the vendored front end on purpose; executed, never printed
            r#"d="$1"; shift; cd "$d" && export GATE_SDK_ROOT="$d/gate-sdk" && exec bash gate-sdk/bin/run-gates.sh "$@""#,
            "bash",
            consumer,
        ];
        argv.extend_from_slice(args);
        let done = proc::run_streamed_without(&programs::BASH, &argv, b"", Stderr::Inherit, csmoke::SCRATCH_UNSET)?;
        Ok((done.code(), done.stdout().to_vec()))
    };
    phase_a::regenerate(Path::new(consumer), &arm).map_err(|f| {
        broken(one(match f {
            phase_a::RegenFail::Spawn(e) => format!("{}: {}", NAME, e),
            phase_a::RegenFail::Unresolved => format!("{}: could not resolve the graph artifact path at TO ({})", NAME, to),
            phase_a::RegenFail::Empty => {
                format!("{}: the consumer's knob files resolved an empty graph artifact path at TO ({})", NAME, to)
            }
            phase_a::RegenFail::Escapes => {
                format!("{}: the consumer's knob files resolved a graph artifact path outside the consumer at TO ({})", NAME, to)
            }
            phase_a::RegenFail::Emit => format!("{}: phase A graph emit failed at TO ({})", NAME, to),
        }))
    })?;

    // spec: doctrine-kit/SPEC.md §install-doctrine — the guard asks whether the *kit* is vendored
    // rather than whether a shell entry point is on disk: one naming the relocated script would go
    // quietly false and drop this step out of phase A altogether.
    if Path::new(&format!("{}/doctrine-kit/DOCTRINE.md", consumer)).is_file() {
        let doctrine = bash(
            // door-contributor: a source-clone smoke drives the vendored front end on purpose; executed, never printed
            r#"cd "$1" && export GATE_SDK_ROOT="$1/gate-sdk" && exec bash gate-sdk/bin/run-gates.sh --install-doctrine >/dev/null"#,
            &[consumer],
            Stderr::Inherit,
        )?;
        if doctrine.code() != 0 {
            return Err(broken(one(format!(
                "{}: phase A install-doctrine failed at TO ({})",
                NAME, to
            ))));
        }
    }
    Ok(())
}

fn commit_phase_a(consumer: &str, to: &str) -> Result<(), Fail> {
    stage_all(consumer)?;
    let msg = format!("phase A: kits at {}", to);
    proc::run(
        &programs::GIT,
        &[
            "-C", consumer, "-c", "user.email=smoke@example.invalid", "-c", "user.name=smoke",
            "commit", "-q", "--no-verify", "--allow-empty", "-m", &msg,
        ],
    )
    .map_err(|e| broken(one(format!("{}: {}", NAME, e))))?;
    Ok(())
}

// spec: gate-sdk/SPEC.md §upgrade-smoke — the declaration resolves on two arms, read **in crate**
// through `native/src/declaration.rs`: a tagged TO from its note, an untagged TO from the release
// declaration surface in TO's own tree.
// spec: gate-sdk/SPEC.md §upgrade-smoke — the gates role's name set resolves in the invoking tree,
// so an archived note is read under today's heading and aliases; a roster without the role
// declares nothing
fn gates_section() -> Result<Option<release_sections::Section>, Fail> {
    let roster = release_sections::roster().map_err(|e| broken(one(format!("{}: {}", NAME, e))))?;
    Ok(roster.into_iter().find(|s| s.role == release_sections::Role::Gates))
}

fn declared_set(repo: &str, to: &str, to_tree: &str) -> Result<(String, Vec<String>), Fail> {
    let ver = points_at(repo, to);
    let workflow = knob("GATE_SDK_WORKFLOW_DIR")?;
    let decl_file = format!("{}/{}/{}", to_tree, workflow, SURFACE);
    let Some(section) = gates_section()? else {
        return Ok((String::new(), Vec::new()));
    };
    let names = section.names();

    let mut tokens: Vec<String> = Vec::new();
    let mut src = String::new();
    if !ver.is_empty() {
        if let Some(note) = release_note(to_tree, &ver)? {
            src = note.clone();
            match declaration::section_tokens(&read(&note)?, &names, TokenRule::GateName) {
                SectionVerdict::Absent => {
                    return Err(finding(vec![
                        format!(
                            "{}: FAIL — TO ({}) resolves note {}, which carries no '{}' section:",
                            NAME, ver, note, section.heading
                        ),
                        "  every release note carries the fixed sections its note grammar rosters (installer/SPEC.md §The upgrade contract).".to_string(),
                    ]))
                }
                SectionVerdict::Unparsed(bad) => {
                    return Err(unparsed(&ver, &src, &bad));
                }
                SectionVerdict::ExplicitNone => {}
                SectionVerdict::Tokens(t) => tokens = t,
            }
        }
    } else if Path::new(&decl_file).is_file() {
        src = decl_file.clone();
        // spec: gate-sdk/SPEC.md §lib/declaration.sh — the surface verdict: an absent, `None` or
        // bullet-less section is the empty set, and only an unreadable bullet is a finding
        match declaration::section_tokens(&read(&decl_file)?, &names, TokenRule::GateName) {
            SectionVerdict::Tokens(t) => tokens = t,
            SectionVerdict::Unparsed(bad) if !bad.is_empty() => {
                return Err(unparsed(to, &src, &bad))
            }
            _ => {}
        }
    }

    tokens.retain(|t| !t.trim().is_empty());
    tokens.sort();
    tokens.dedup();
    Ok((src, tokens))
}

fn unparsed(named: &str, src: &str, bad: &[String]) -> Fail {
    let mut r = one(format!(
        "{}: FAIL — TO ({})'s gates-section declaration does not parse, so it would resolve to a silently empty allowed-red set — {}:",
        NAME, named, src
    ));
    // spec: gate-sdk/SPEC.md §upgrade-smoke — the finding list is printed as the shell holder
    // printed it: one indented block, not one indent per line, so the two forms agree byte for byte
    if !bad.is_empty() {
        r.push(format!("  {}", bad.join("\n")));
    }
    r.push(
        "  a declaration is either an explicit 'None' or a non-empty set of bare gate names; in a note each is the backticked, unbolded lead token of a bullet (installer/SPEC.md §The upgrade contract).".to_string(),
    );
    finding(r)
}

fn read(path: &str) -> Result<String, Fail> {
    std::fs::read(path)
        .map(|b| String::from_utf8_lossy(&b).into_owned())
        .map_err(|e| broken(one(format!("{}: cannot read {}: {}", NAME, path, e))))
}

fn points_at(repo: &str, to: &str) -> String {
    match proc::run(
        &programs::GIT,
        &["-C", repo, "tag", "--points-at", to, "--list", "v*"],
    ) {
        Ok(c) => c
            .stdout()
            .map(|o| String::from_utf8_lossy(o).into_owned())
            .unwrap_or_default()
            .lines()
            .next()
            .unwrap_or("")
            .trim()
            .to_string(),
        Err(_) => String::new(),
    }
}

// spec: gate-sdk/SPEC.md §upgrade-smoke — the note is the one under TO's `docs/posts/` whose front
// matter's `release:` names the tag, taken in glob order as the shell form took it
fn release_note(to_tree: &str, ver: &str) -> Result<Option<String>, Fail> {
    let dir = format!("{}/docs/posts", to_tree);
    if !Path::new(&dir).is_dir() {
        return Ok(None);
    }
    let entries = walk::list_dir(Path::new(&dir))
        .map_err(|e| broken(one(format!("{}: {}", NAME, e))))?;
    let re = compiled(&format!("^release:[[:space:]]+{}[[:space:]]*$", ver))?;
    for (name, is_dir) in entries {
        if is_dir || !name.ends_with(".md") {
            continue;
        }
        let path = format!("{}/{}", dir, name);
        let text = read(&path)?;
        let lines: Vec<&str> = text.lines().collect();
        if lines[..crate::spec::front_matter_span(&lines)].iter().any(|l| re.is_match(l)) {
            return Ok(Some(path));
        }
    }
    Ok(None)
}

// spec: gate-sdk/SPEC.md §upgrade-smoke — the phase-B red set, read off the summary line's own
// grammar: a red battery that printed no summary line is a finding rather than an empty red set
fn red_set(rc: i32, out: &str) -> Result<Vec<String>, Fail> {
    if rc == 0 && green(out)? {
        return Ok(Vec::new());
    }
    let re = compiled("^[0-9]+ of [0-9]+ gates FAILED:")?;
    let line = out.lines().rfind(|l| re.is_match(l));
    let Some(line) = line else {
        return Err(finding(vec![
            format!(
                "{}: FAIL — the phase-B battery is red but printed no 'FAILED:' summary line to read the red set from",
                NAME
            ),
            out.trim_end().to_string(),
        ]));
    };
    let tail = match line.split_once("FAILED: ") {
        Some((_, t)) => t,
        None => "",
    };
    Ok(tail.split_whitespace().map(String::from).collect())
}

fn no_declaration(repo: &str, to: &str, red: &[String]) -> Result<Fail, Fail> {
    let ver = points_at(repo, to);
    let named = if ver.is_empty() { to } else { &ver };
    let mut r = one(format!(
        "{}: FAIL — TO ({}) reddened gate(s) but declares no gates-section set anywhere:",
        NAME, named
    ));
    for g in red {
        r.push(format!("  {}", g));
    }
    if !ver.is_empty() {
        r.push(format!(
            "  no docs/posts note carries 'release: {}'; a red gate needs a note bullet (installer/SPEC.md §The upgrade contract).",
            ver
        ));
    } else {
        let workflow = knob("GATE_SDK_WORKFLOW_DIR")?;
        r.push(format!(
            "  an untagged TO reads the gates section of {}/{}, which TO's tree does not carry; the session that lands or tightens a gate appends its bullet there (gate-sdk/SPEC.md §upgrade-smoke).",
            workflow, SURFACE
        ));
    }
    Ok(finding(r))
}

#[cfg(test)]
mod tests {
    use super::*;

    // spec: gate-sdk/SPEC.md §upgrade-smoke — the two battery-summary literals are a cross-ref
    // coupling with a producer at another ref, so they are asserted rather than assumed
    #[test]
    fn the_summary_literals_read_the_producers_own_grammar() {
        assert!(green("All 108 gates passed.").expect("uncompilable"));
        assert!(!green("All gates passed").expect("uncompilable"));
        let red = red_set(1, "2 of 108 gates FAILED: check-a check-b\n")
            .expect("the summary line was unreadable");
        assert_eq!(red, vec!["check-a".to_string(), "check-b".to_string()]);
    }

    // spec: gate-sdk/SPEC.md §upgrade-smoke — the note is the one under TO's `docs/posts/` whose front
    // matter's `release:` names the tag, taken in glob order as the shell form took it
    #[test]
    fn a_release_key_below_the_front_matter_selects_no_note() {
        let dir = crate::scratch::temp(format!("cw-upgrade-note-{}", std::process::id()));
        std::fs::remove_dir_all(&dir).ok();
        let posts = dir.join("docs/posts");
        std::fs::create_dir_all(&posts).expect("the scratch posts dir must be creatable");
        std::fs::write(posts.join("a-dotted.md"), "---\ntitle: x\n...\n\nrelease: v1.0.0\n").expect("w");
        std::fs::write(posts.join("b-note.md"), "---\nrelease: v1.0.0\n...\n").expect("w");
        let tree = dir.to_string_lossy().into_owned();
        let note = release_note(&tree, "v1.0.0").map_err(|e| e.code).expect("the note did not resolve");
        assert_eq!(note, Some(format!("{}/docs/posts/b-note.md", tree)));
        std::fs::remove_dir_all(&dir).ok();
    }

    // spec: gate-sdk/SPEC.md §upgrade-smoke — a red battery with no summary line is a finding, not
    // a silently empty red set that would contain inside any declaration
    #[test]
    fn a_red_battery_with_no_summary_line_is_a_finding() {
        let e = red_set(1, "the runner died\n").expect_err("an unreadable red set resolved");
        assert_eq!(e.code, 1);
    }

    // spec: gate-sdk/SPEC.md §upgrade-smoke — the scratch consumer's battery and its scripted steps
    // run with the invoker's project designation stripped, so they read the consumer alone
    #[cfg(unix)]
    #[test]
    fn a_scratch_consumers_spawns_never_inherit_the_project_designation() {
        let knobs = crate::knobenv::lock();
        let dir = crate::scratch::temp(format!("cw-upgrade-designation-{}", std::process::id()));
        std::fs::remove_dir_all(&dir).ok();
        std::fs::create_dir_all(dir.join("gate-sdk/bin")).unwrap();
        std::fs::write(
            dir.join("gate-sdk/bin/run-gates.sh"),
            "printf 'designation=%s\\n' \"${GATE_SDK_PROJECT-unset}\"\n",
        )
        .unwrap();
        let consumer = dir.display().to_string();
        knobs.set(walk::PROJECT_VAR, &consumer);
        let battery = run_battery(&consumer);
        let scripted = bash(r#"printf '%s' "${GATE_SDK_PROJECT-unset}""#, &[], Stderr::Inherit);
        knobs.remove(walk::PROJECT_VAR);
        std::fs::remove_dir_all(&dir).ok();
        let (rc, out) = battery.unwrap_or_else(|_| panic!("the stub battery did not run"));
        assert_eq!((rc, out.as_str()), (0, "designation=unset\n"), "the battery saw the invoker's project designation");
        let scripted = scripted.unwrap_or_else(|_| panic!("the scripted step did not run"));
        assert_eq!(scripted.stdout(), b"unset", "a scripted step saw the invoker's project designation");
    }

    // spec: gate-sdk/SPEC.md §upgrade-smoke — the argv question binds zero times: the member takes
    // no positional and no flag, so anything is a refusal
    // spec: gate-sdk/SPEC.md §upgrade-smoke — the worktree fixture: a linked worktree's toplevel is
    // a repository, and a subdirectory of either checkout is not
    #[test]
    fn a_linked_worktree_is_a_repository_and_a_subdirectory_is_not() {
        let dir = crate::scratch::temp(format!("cw-upgrade-wt-{}", std::process::id()));
        std::fs::remove_dir_all(&dir).ok();
        let main = dir.join("main");
        std::fs::create_dir_all(main.join("sub")).expect("the scratch checkout must be creatable");
        let m = main.to_string_lossy().into_owned();
        let wt = walk::child(&dir, "linked").to_string_lossy().into_owned();
        let git = |args: &[&str]| {
            let c = proc::run(&programs::GIT, args).expect("git must be spawnable");
            c.stdout().map(|o| String::from_utf8_lossy(o).trim().to_string())
                .unwrap_or_else(|| panic!("git {:?} failed", args))
        };
        git(&["init", "-q", &m]);
        // comment-tier-exempt: auto maintenance stays off, since the seed commit's detached run
        // prunes the worktree admin dir below while it is still half-written
        git(&["-C", &m, "config", "maintenance.auto", "false"]);
        git(&["-C", &m, "-c", "user.name=t", "-c", "user.email=t@t", "commit", "-q", "--allow-empty", "-m", "seed"]);
        // spec: gate-sdk/SPEC.md §upgrade-smoke — the linked worktree is written as the three files
        // git reads, registering it in the scratch repository alone, never through a spawned add
        let admin = main.join(".git/worktrees/linked");
        std::fs::create_dir_all(&admin).expect("the worktree admin dir must be creatable");
        std::fs::create_dir_all(&wt).expect("the worktree dir must be creatable");
        let head = git(&["-C", &m, "rev-parse", "HEAD"]);
        std::fs::write(admin.join("HEAD"), format!("{}\n", head)).expect("w");
        std::fs::write(admin.join("commondir"), "../..\n").expect("w");
        std::fs::write(admin.join("gitdir"), format!("{}/.git\n", wt)).expect("w");
        std::fs::write(format!("{}/.git", wt), format!("gitdir: {}\n", admin.display())).expect("w");
        assert_eq!(git(&["-C", &wt, "rev-parse", "HEAD"]), head, "the fixture is no linked worktree");
        assert!(is_toplevel(&m), "the main checkout was refused");
        assert!(is_toplevel(&wt), "the linked worktree was refused");
        assert!(!is_toplevel(&walk::child(&main, "sub").to_string_lossy()), "a subdirectory was taken for a toplevel");
        assert!(!is_toplevel(&dir.to_string_lossy()), "a directory outside any repository was accepted");
        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn the_member_takes_no_arguments() {
        let _knobs = crate::knobenv::lock();
        assert_eq!(run(&["--anything".to_string()]), 2);
    }

    // spec: gate-sdk/SPEC.md §upgrade-smoke — both template shapes are seeded into the gates
    // directory, and a destination already on disk is left as the kit smoke wrote it
    #[test]
    fn the_seeding_step_copies_only_absent_config_seam_destinations() {
        let dir = crate::scratch::temp(format!("cw-upgrade-seed-{}", std::process::id()));
        std::fs::remove_dir_all(&dir).ok();
        let templates = dir.join("demo/templates");
        std::fs::create_dir_all(&templates).expect("cannot make the scratch kit");
        std::fs::create_dir_all(dir.join(GATES_DIR)).expect("cannot make the gates directory");
        std::fs::write(templates.join("demo-config.sh"), "# shell template\n")
            .expect("cannot write the shell template");
        std::fs::write(templates.join("demo-config.knobs"), "# knob template\n")
            .expect("cannot write the knob template");
        std::fs::write(templates.join("other.md"), "# not a config\n")
            .expect("cannot write the non-config template");
        let roots = vec!["/from/demo".to_string()];

        let seeded = seed_config_seam(&dir, &roots).expect("the seeding step failed");
        let sh = format!("{}/demo-config.sh", GATES_DIR);
        let knobs = format!("{}/demo-config.knobs", GATES_DIR);
        let mut sorted = seeded.clone();
        sorted.sort();
        assert_eq!(sorted, vec![knobs.clone(), sh.clone()]);
        assert_eq!(
            std::fs::read_to_string(dir.join(&sh)).expect("the shell copy is absent"),
            "# shell template\n"
        );
        assert_eq!(
            std::fs::read_to_string(dir.join(&knobs)).expect("the knob copy is absent"),
            "# knob template\n"
        );

        std::fs::write(dir.join(&sh), "# the kit smoke's own config\n")
            .expect("cannot overwrite the shell copy");
        std::fs::remove_file(dir.join(&knobs)).expect("cannot remove the knob copy");
        let again = seed_config_seam(&dir, &roots).expect("the second seeding step failed");
        assert_eq!(again, vec![knobs.clone()]);
        assert_eq!(
            std::fs::read_to_string(dir.join(&sh)).expect("the shell config is absent"),
            "# the kit smoke's own config\n"
        );
        std::fs::remove_dir_all(&dir).ok();
    }

    // spec: gate-sdk/SPEC.md §upgrade-smoke — only a stem a TO kit templates as `.knobs` alone is
    // retired, both shell spellings of it, and a kit still shipping its shell template keeps its copy
    #[test]
    fn the_retirement_step_deletes_only_shell_configs_a_knob_template_replaced() {
        let dir = crate::scratch::temp(format!("cw-upgrade-retire-{}", std::process::id()));
        std::fs::remove_dir_all(&dir).ok();
        let moved = dir.join("to/moved/templates");
        let kept = dir.join("to/kept/templates");
        let consumer = dir.join("consumer");
        for d in [&moved, &kept, &consumer.join(GATES_DIR)] {
            std::fs::create_dir_all(d).expect("cannot make the scratch tree");
        }
        std::fs::write(moved.join("moved-config.knobs"), "#\n").expect("cannot write a template");
        std::fs::write(kept.join("kept-config.sh"), "#\n").expect("cannot write a template");
        let put = |name: &str| {
            std::fs::write(consumer.join(GATES_DIR).join(name), "x=1\n")
                .expect("cannot write a consumer config")
        };
        for name in [
            "moved-config.sh",
            "moved-config.local.sh",
            "kept-config.sh",
            "orphan-config.sh",
        ] {
            put(name);
        }
        let roots = vec![
            walk::child(&dir, "to/moved").to_string_lossy().into_owned(),
            walk::child(&dir, "to/kept").to_string_lossy().into_owned(),
        ];

        let retired = retire_shell_configs(&consumer, &roots).expect("the retirement step failed");
        assert_eq!(
            retired,
            vec![
                format!("{}/moved-config.sh", GATES_DIR),
                format!("{}/moved-config.local.sh", GATES_DIR),
            ]
        );
        let on_disk = |name: &str| consumer.join(GATES_DIR).join(name).is_file();
        assert!(!on_disk("moved-config.sh"));
        assert!(!on_disk("moved-config.local.sh"));
        assert!(on_disk("kept-config.sh"));
        assert!(on_disk("orphan-config.sh"));
        std::fs::remove_dir_all(&dir).ok();
    }
}
