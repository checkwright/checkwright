// spec: installer/SPEC.md §The doctrine-only install — the doctrine-only arm: doctrine-kit alone,
// staged and never committed, re-applied by a bare re-run, refused beside a profile, and left by one
use super::consumer::{commits, failed, head, out, porcelain, Lock};
use super::profiles::{commit_all, commits_since, last};
use super::{fail, say, Run, Step};

const MODE: &str = "doctrine-only";
const KIT_ROOT: &str = "doctrine-kit/";
const AGENT: &str = "CLAUDE.md";
const LOCK: &str = "checkwright.lock";
const CLOSING: &str = "init: doctrine-only — staged, not committed; commit it under your own message.";

// spec: installer/SPEC.md §The doctrine-only install — every porcelain line staged with an
// untouched worktree column, each under the kit root or the agent file or the manifest, and all
// three groups present
fn staged_groups(porcelain: &str) -> Result<(), String> {
    let mut seen = [false; 3];
    for line in porcelain.lines() {
        let (state, path) = line.split_at(line.len().min(3));
        if !state.starts_with('A') || state.as_bytes().get(1) != Some(&b' ') {
            return Err(format!("{} is not staged alone: {:?}", path, state));
        }
        let group = [path.starts_with(KIT_ROOT), path == AGENT, path == LOCK].iter().position(|g| *g);
        match group {
            Some(g) => seen[g] = true,
            None => return Err(format!("{} lies outside the doctrine-only install", path)),
        }
    }
    match seen.iter().position(|s| !s) {
        Some(g) => Err(format!("nothing staged under {}", [KIT_ROOT, AGENT, LOCK][g])),
        None => Ok(()),
    }
}

pub(super) fn doctrine_only(state: &mut Run) -> Step {
    let min = state.profile_min.clone();
    let c = super::consumer::consumer(state, "doctrine-only")?;
    let before = head(&c)?;
    let plan = state.verb(&c, &["init", "--doctrine-only", "--dry-run"])?;
    let planned = out(&plan);
    let groups = [format!("  {}", KIT_ROOT), format!("  {}", AGENT), format!("  {}", LOCK)];
    if !plan.succeeded() || !groups.iter().all(|g| planned.contains(g.as_str())) || !porcelain(&c)?.is_empty() {
        return Err(failed(&plan, "doctrine-only arm: the dry plan did not list the kit, the agent file and the manifest, or wrote"));
    }
    let m = state.verb(&c, &["init", "--doctrine-only"])?;
    if !m.succeeded() || last(&m) != CLOSING {
        return Err(failed(&m, "doctrine-only arm: init --doctrine-only failed or closed on another line"));
    }
    staged_groups(&porcelain(&c)?).map_err(|why| fail(format!("doctrine-only arm: {}", why)))?;
    if head(&c)? != before || Lock::of(&c)?.top("profile") != MODE {
        return Err(fail("doctrine-only arm: the install committed, or its manifest names another profile"));
    }
    say("doctrine only: the kit, the agent file and the manifest staged, HEAD unchanged, the plan listing the same three");
    let m = state.verb(&c, &["init"])?;
    if !m.succeeded() || !out(&m).contains("nothing to change") || Lock::of(&c)?.top("profile") != MODE {
        return Err(failed(&m, "doctrine-only arm: a bare re-run did not re-apply the mode with nothing to change"));
    }
    let staged = porcelain(&c)?;
    let m = state.verb(&c, &["init", "--doctrine-only", "--profile", "starter"])?;
    if m.code() != Some(crate::exit::REFUSED) || porcelain(&c)? != staged || head(&c)? != before {
        return Err(failed(&m, format!(
            "doctrine-only arm: the mode beside --profile exited {} or wrote, where it refuses at 2 writing nothing",
            m.reported_code()
        )));
    }
    say("doctrine only: a bare re-run changed nothing, and the mode beside --profile refused at exit 2");
    commit_all(&c, "chore: adopt the doctrine", "doctrine-only arm: committing the staged install failed")?;
    let n = commits(&c)?;
    let m = state.verb(&c, &["init", "--profile", &min])?;
    let lock = Lock::of(&c)?;
    let vendored = lock.keys().iter().any(|k| k.starts_with("gate-sdk/"));
    if !m.succeeded() || !commits_since(&c, n)? || !vendored || lock.top("profile") != min {
        return Err(failed(&m, format!("doctrine-only arm: init --profile {} did not leave the mode and commit gate-sdk", min)));
    }
    say(&format!("doctrine only: init --profile {} left the mode, vendored gate-sdk and committed", min));
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    // spec: installer/SPEC.md §The doctrine-only install — the porcelain predicate takes the three
    // staged groups and refuses an unstaged, an outside or a missing one
    #[test]
    fn the_staged_groups_are_the_kit_the_agent_file_and_the_manifest() {
        let ok = "A  doctrine-kit/SPEC.md\nA  CLAUDE.md\nA  checkwright.lock\n";
        assert!(staged_groups(ok).is_ok());
        assert!(staged_groups("AM doctrine-kit/SPEC.md\nA  CLAUDE.md\nA  checkwright.lock\n").is_err());
        assert!(staged_groups(&format!("{}A  scripts/gates.list\n", ok)).is_err());
        assert!(staged_groups("A  doctrine-kit/SPEC.md\nA  checkwright.lock\n").is_err());
    }
}
