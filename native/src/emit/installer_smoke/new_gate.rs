// spec: installer/SPEC.md §The consumer smoke — the new-gate arm: a member a re-run vendors onto an
// absent path is measured and reported, and the kept registry is left as it was and still passes
use super::consumer::{commits, consumer, failed, is_file, out, GATES_DIR};
use super::profiles::commit_all;
use super::{fail, say, Outcome, Run, Step};
use crate::installer::payload_recipe::is_record;
use crate::walk;
use std::path::Path;

// spec: gate-sdk/SPEC.md §check-gate-substrate-parity — the gate that joins the registry to the binary's roster
const PARITY: &str = "check-gate-substrate-parity";

pub(super) fn new_gate(state: &mut Run) -> Step {
    let min = state.profile_min.clone();
    let c = consumer(state, "new-gate")?;
    let m = state.verb(&c, &["init", "--profile", &min])?;
    if !m.succeeded() {
        return Err(failed(&m, format!("new-gate arm: init --profile {} failed", min)));
    }
    let list = format!("{}/{}/gates.list", c, GATES_DIR);
    let registry = std::fs::read_to_string(&list).map_err(|e| fail(format!("new-gate arm: cannot read {}: {}", list, e)))?;
    let registered: Vec<String> = crate::registry::members(&registry).iter().map(|l| l.trim().to_string()).collect();
    let mut members = vendored_members(&c, state)?;
    members.retain(|(_, g)| !registered.contains(g) && g != PARITY);
    let Some((path, gate)) = members.first().cloned() else {
        return Err(fail(format!("new-gate arm: the {} install vendors no member its registry leaves out", min)));
    };
    let edited = format!("{}{}\n# unregistered: {}\n", registry, PARITY, PARITY);
    std::fs::write(&list, &edited).map_err(|e| fail(format!("new-gate arm: cannot edit {}: {}", list, e)))?;
    std::fs::remove_file(&path).map_err(|e| fail(format!("new-gate arm: cannot delete {}: {}", path, e)))?;
    commit_all(&c, "chore: keep an edited registry", "new-gate arm: committing the edited registry failed")?;

    let before = commits(&c)?;
    let m = state.verb(&c, &["update"])?;
    let said = out(&m);
    let after = std::fs::read_to_string(&list).unwrap_or_default();
    let heading = format!("new gate(s) {}/gates.list does not register, measured on this tree:", GATES_DIR);
    let row = format!("  {} — ", gate);
    let listed = said
        .lines()
        .skip_while(|l| !l.ends_with(&heading))
        .skip(1)
        .take_while(|l| l.starts_with("  "))
        .find_map(|l| l.strip_prefix(&row).map(String::from));
    if !m.succeeded() || commits(&c)? != before + 1 || !is_file(&path) {
        return Err(failed(&m, format!("new-gate arm: update re-adding {} did not land its commit", gate)));
    }
    let Some(result) = listed else {
        return Err(failed(&m, format!("new-gate arm: update did not report {} under '{}'", gate, heading)));
    };
    if !is_record(&result) {
        return Err(failed(&m, format!("new-gate arm: update listed {} as '{}', which is no measured result", gate, result)));
    }
    if after != edited {
        return Err(failed(&m, format!("new-gate arm: update wrote into the kept registry, adding {}", gate)));
    }
    let m = state.front_end(&c, &["--run", "--only", PARITY])?;
    if !m.succeeded() {
        return Err(failed(&m, format!("new-gate arm: {} refuses a registry that leaves {} out", PARITY, gate)));
    }
    say(&format!("new gate: {} re-added, measured and reported, the registry unchanged and {} clean over it", gate, PARITY));
    Ok(())
}

// spec: installer/SPEC.md §The consumer smoke — every member declaration under the consumer's
// vendored kits' `checks/`, read off the tree the package wrote, with its path
fn vendored_members(c: &str, state: &Run) -> Result<Vec<(String, String)>, Outcome> {
    let mut out = Vec::new();
    for kit in &state.payload_kits {
        let checks = format!("{}/{}/checks", c, kit);
        if !Path::new(&checks).is_dir() {
            continue;
        }
        let names = walk::list_dir(Path::new(&checks)).map_err(|e| fail(format!("new-gate arm: cannot list {}: {}", checks, e)))?;
        let mut gates: Vec<String> = names.into_iter().filter(|(_, dir)| !dir).filter_map(|(n, _)| n.strip_suffix(".gate").map(String::from)).collect();
        gates.sort();
        out.extend(gates.into_iter().map(|g| (format!("{}/{}.gate", checks, g), g)));
    }
    Ok(out)
}
