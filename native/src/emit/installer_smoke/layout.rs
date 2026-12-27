// spec: installer/SPEC.md §The consumer smoke — the layout-knob arms: an install on a consumer whose
// knobs move a path init writes lands it where the battery reads it
use super::consumer::{all_passed, failed, git, head, is_file, out, porcelain, tree, write, Lock, GATES_DIR};
use super::profiles::{battery_green, commit_all};
use super::{fail, say, Run, Step};

const AGENTS: &str = ".instructions/AGENTS.md";
const GATES_KNOB: &str = "GATE_SDK_GATES_DIR";
const OWN_GATES: &str = "tools";

// spec: installer/SPEC.md §What init seeds — an agent file in a directory the consumer lacks gets
// the directory and the doctrine block, no `CLAUDE.md`, a green battery; a value naming no path
// inside the tree refuses at exit 2 writing nothing
pub(super) fn agent_file(state: &mut Run) -> Step {
    let min = state.profile_min.clone();
    let c = super::consumer::consumer(state, "agent-file")?;
    let knobs = format!("{}/{}/doctrine-config.knobs", c, GATES_DIR);
    write(&knobs, &format!("DOCTRINE_KIT_AGENT_FILE = {}\n", AGENTS))?;
    write(&format!("{}/{}/gate-sdk-config.knobs", c, GATES_DIR), &format!("GATE_SDK_AGENT_FILE = {}\n", AGENTS))?;
    commit_all(&c, "chore: name the agent file", "agent-file arm: committing the knob files failed")?;
    let m = state.verb(&c, &["init", "--profile", &min, "--with-kit", "doctrine-kit"])?;
    if !m.succeeded() {
        return Err(failed(&m, "agent-file arm: init on a consumer naming a nested agent file failed"));
    }
    let body = std::fs::read_to_string(format!("{}/{}", c, AGENTS)).unwrap_or_default();
    if !body.contains("<!-- doctrine-kit:begin -->") {
        return Err(failed(&m, format!("agent-file arm: {} carries no doctrine block after init", AGENTS)));
    }
    if is_file(&format!("{}/CLAUDE.md", c)) {
        return Err(failed(&m, "agent-file arm: init seeded CLAUDE.md on a consumer whose knob names another agent file"));
    }
    if !Lock::of(&c)?.has_file(AGENTS) {
        return Err(fail(format!("agent-file arm: the manifest does not record {}", AGENTS)));
    }
    battery_green(state, "agent-file", &c)?;
    say(&format!("agent file: the doctrine block landed in {}, no CLAUDE.md, the battery green", AGENTS));
    write(&knobs, "DOCTRINE_KIT_AGENT_FILE = ../outside.md\n")?;
    commit_all(&c, "chore: point the agent file outside", "agent-file arm: committing the escaping knob failed")?;
    let t = tree(&c)?;
    let m = state.verb(&c, &["init"])?;
    if m.code() != Some(crate::exit::REFUSED) || tree(&c)? != t || !porcelain(&c)?.is_empty() {
        return Err(failed(&m, format!(
            "agent-file arm: an agent-file knob climbing out of the tree exited {} or wrote, where it refuses at 2 writing nothing",
            m.reported_code()
        )));
    }
    say("agent file: a knob naming a path outside the tree refused at exit 2, nothing written");
    kept_through_uninstall(state, &min)
}

// spec: installer/SPEC.md §The consumer smoke — an agent file and a gate-sdk seam committed before
// the install, neither edited after it, outlive the uninstall: the agent file at its own bytes, the
// seam with its own line, both named as kept, under the manifest as written and under one narrowed to
// its identity fields and `files`
fn kept_through_uninstall(state: &Run, min: &str) -> Step {
    const MINE: &str = "# Ours\n\nA line of our own, unterminated.";
    const LINE: &str = "GATE_SDK_PRUNE_EXTRA_DIRS = third_party";
    let c = super::consumer::consumer(state, "agent-file-kept")?;
    let agent = format!("{}/CLAUDE.md", c);
    let seam = format!("{}/gate-sdk-config.knobs", GATES_DIR);
    write(&agent, MINE)?;
    write(&format!("{}/{}", c, seam), &format!("{}\n", LINE))?;
    commit_all(&c, "docs: our own agent file and seam", "agent-file arm: committing the consumer's own files failed")?;
    let m = state.verb(&c, &["init", "--profile", min, "--with-kit", "doctrine-kit"])?;
    if !m.succeeded() {
        return Err(failed(&m, "agent-file arm: init beside a committed agent file and seam failed"));
    }
    let installed = head(&c)?;
    for earliest in [false, true] {
        if earliest {
            if !git(&c, &["reset", "-q", "--hard", &installed])?.succeeded() {
                return Err(fail("agent-file arm: the installed tree could not be restored"));
            }
            let lock = format!("{}/checkwright.lock", c);
            let mut doc = Lock::read(&lock)?.value().clone();
            if let Some(o) = doc.as_object_mut() {
                o.retain(|k, _| ["schema", "version", "profile", "kits", "files"].contains(&k.as_str()));
            }
            let text = serde_json::to_string_pretty(&doc).map_err(|e| fail(format!("agent-file arm: could not narrow the manifest: {}", e)))?;
            write(&lock, &format!("{}\n", text))?;
            commit_all(&c, "chore: an early manifest", "agent-file arm: committing the narrowed manifest failed")?;
        }
        let t = tree(&c)?;
        for args in [&["uninstall", "--dry-run"][..], &["uninstall"][..]] {
            let m = state.verb(&c, args)?;
            let o = out(&m);
            if !m.succeeded() || !["CLAUDE.md", seam.as_str()].iter().all(|p| o.lines().any(|l| l == format!("  {}", p))) {
                return Err(failed(&m, format!("agent-file arm: {} failed or did not name CLAUDE.md and {} as kept", args.join(" "), seam)));
            }
            if args.len() == 2 && (tree(&c)? != t || !porcelain(&c)?.is_empty()) {
                return Err(failed(&m, "agent-file arm: uninstall --dry-run changed the tree"));
            }
        }
        let left = std::fs::read_to_string(&agent).unwrap_or_default();
        let held = std::fs::read_to_string(format!("{}/{}", c, seam)).unwrap_or_default();
        if left != MINE || !held.lines().any(|l| l == LINE) || is_file(&format!("{}/{}/gates.list", c, GATES_DIR)) {
            return Err(fail(format!("agent-file arm: uninstall left CLAUDE.md off its pre-install bytes, {} without its own line, or init's registry on disk", seam)));
        }
    }
    say(&format!("agent file: a committed CLAUDE.md read its own bytes again after uninstall and {} kept its own line, under the manifest as written and an early one", seam));
    Ok(())
}

// spec: installer/SPEC.md §What init seeds — a consumer exporting its own gates directory: the
// registry lands there and none under the default, the battery run under that export is green, and
// a rooted value refuses at exit 2 writing nothing
pub(super) fn gates_dir(state: &mut Run) -> Step {
    let min = state.profile_min.clone();
    let c = super::consumer::consumer(state, "gates-dir")?;
    let own = vec![(GATES_KNOB.to_string(), OWN_GATES.to_string())];
    let m = state.verb_with(&c, &["init", "--profile", &min], &own)?;
    if !m.succeeded() {
        return Err(failed(&m, format!("gates-dir arm: init under {}={} failed", GATES_KNOB, OWN_GATES)));
    }
    let registry = format!("{}/gates.list", OWN_GATES);
    if !is_file(&format!("{}/{}", c, registry)) || !Lock::of(&c)?.has_file(&registry) {
        return Err(failed(&m, format!("gates-dir arm: init wrote or recorded no {}", registry)));
    }
    if is_file(&format!("{}/{}/gates.list", c, GATES_DIR)) {
        return Err(failed(&m, format!("gates-dir arm: init wrote a second registry under {}/", GATES_DIR)));
    }
    let b = state.front_end_with(&c, &["--run"], &own)?;
    if !b.succeeded() || all_passed(&out(&b)).is_none() {
        println!("{}", out(&b));
        return Err(fail(format!("gates-dir arm: the battery under {}={} is not green", GATES_KNOB, OWN_GATES)));
    }
    if !porcelain(&c)?.is_empty() {
        return Err(fail("gates-dir arm: the battery left the worktree dirty"));
    }
    say(&format!("gates dir: init wrote {} and nothing under {}/, the battery under that export green", registry, GATES_DIR));
    let t = tree(&c)?;
    let rooted = vec![(GATES_KNOB.to_string(), "/outside".to_string())];
    let m = state.verb_with(&c, &["init"], &rooted)?;
    if m.code() != Some(crate::exit::REFUSED) || tree(&c)? != t || !porcelain(&c)?.is_empty() {
        return Err(failed(&m, format!(
            "gates-dir arm: a rooted {} exited {} or wrote, where it refuses at 2 writing nothing",
            GATES_KNOB,
            m.reported_code()
        )));
    }
    say("gates dir: a rooted value refused at exit 2, nothing written");
    Ok(())
}
