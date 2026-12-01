// spec: installer/SPEC.md §The consumer smoke — the layout-knob arms: an install on a consumer whose
// knobs move a path init writes lands it where the battery reads it
use super::consumer::{failed, is_file, porcelain, tree, write, Lock, GATES_DIR};
use super::profiles::{battery_green, commit_all};
use super::{fail, say, Run, Step};

const AGENTS: &str = "AGENTS.md";

// spec: installer/SPEC.md §What init seeds — an `AGENTS.md` consumer: the doctrine block lands in
// the file its knob names, no `CLAUDE.md` appears, the battery is green, and a value naming no path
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
        return Err(failed(&m, "agent-file arm: init on an AGENTS.md consumer failed"));
    }
    let body = std::fs::read_to_string(format!("{}/{}", c, AGENTS)).unwrap_or_default();
    if !body.contains("<!-- doctrine-kit:begin -->") {
        return Err(failed(&m, format!("agent-file arm: {} carries no doctrine block after init", AGENTS)));
    }
    if is_file(&format!("{}/CLAUDE.md", c)) {
        return Err(failed(&m, "agent-file arm: init seeded CLAUDE.md on a consumer whose knob names AGENTS.md"));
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
    Ok(())
}
