// spec: installer/SPEC.md §The doctrine installs — the doctrine-reference arm: the block alone,
// linking the payload's doctrine at the stamped commit, staged and never committed, re-applied by a
// bare re-run, refused by the other mode, and trimmed by uninstall
use super::consumer::{failed, head, out, packed_repository, porcelain, Lock};
use super::profiles::{commit_all, last};
use super::{fail, say, Run, Step};

const MODE: &str = "doctrine-reference";
const AGENT: &str = "CLAUDE.md";
const LOCK: &str = "checkwright.lock";
const REFERENCED: &str = "doctrine-kit/DOCTRINE.md";
const CLOSING: &str = "init: doctrine-reference — staged, not committed; commit it under your own message.";

// spec: installer/SPEC.md §The doctrine installs — exactly the agent file and the manifest staged,
// each with an untouched worktree column
fn staged_pair(porcelain: &str) -> Result<(), String> {
    let mut seen = [false; 2];
    for line in porcelain.lines() {
        let (state, path) = line.split_at(line.len().min(3));
        if !state.starts_with('A') || state.as_bytes().get(1) != Some(&b' ') {
            return Err(format!("{} is not staged alone: {:?}", path, state));
        }
        match [AGENT, LOCK].iter().position(|p| *p == path) {
            Some(g) => seen[g] = true,
            None => return Err(format!("{} lies outside the doctrine-reference install", path)),
        }
    }
    match seen.iter().position(|s| !s) {
        Some(g) => Err(format!("nothing staged at {}", [AGENT, LOCK][g])),
        None => Ok(()),
    }
}

// spec: installer/SPEC.md §The doctrine installs — the block the package owes: the payload's own
// digest under the link to its published copy at the stamped commit, written into an empty scratch
// agent file by the same installer
fn owed_block(state: &Run) -> Result<(String, String), String> {
    let pkg: serde_json::Value = std::fs::read_to_string(format!("{}/package.json", state.pkg_root))
        .ok()
        .and_then(|t| serde_json::from_str(&t).ok())
        .unwrap_or_default();
    let commit = pkg.pointer("/checkwright/commit").and_then(|v| v.as_str()).unwrap_or_default();
    let repo = packed_repository(state);
    let repo = repo.strip_suffix(".git").unwrap_or(&repo).trim_end_matches('/');
    if commit.is_empty() || repo.is_empty() {
        return Err("the packed package.json carries no commit stamp or repository.url".to_string());
    }
    let link = format!("{}/blob/{}/{}", repo, commit, REFERENCED);
    let scratch = crate::walk::child(std::path::Path::new(&state.scratch), "doctrine-reference-owed");
    std::fs::create_dir_all(&scratch).map_err(|e| format!("cannot create {}: {}", scratch.display(), e))?;
    std::fs::write(scratch.join(AGENT), "").map_err(|e| format!("cannot write the scratch agent file: {}", e))?;
    let doctrine = format!("{}/payload/{}", state.pkg_root, REFERENCED);
    crate::doctrine::install_in(&scratch, AGENT, &doctrine, Some(&link))?;
    let block = std::fs::read_to_string(scratch.join(AGENT)).map_err(|e| format!("cannot read the scratch block: {}", e))?;
    Ok((link, block.trim().to_string()))
}

pub(super) fn doctrine_reference(state: &mut Run) -> Step {
    let (link, block) = owed_block(state).map_err(|why| fail(format!("doctrine-reference arm: {}", why)))?;
    let c = super::consumer::consumer(state, "doctrine-reference")?;
    let before = head(&c)?;
    let m = state.verb(&c, &["init", "--doctrine-reference"])?;
    if !m.succeeded() || last(&m) != CLOSING {
        return Err(failed(&m, "doctrine-reference arm: init --doctrine-reference failed or closed on another line"));
    }
    staged_pair(&porcelain(&c)?).map_err(|why| fail(format!("doctrine-reference arm: {}", why)))?;
    let lock = Lock::of(&c)?;
    if head(&c)? != before || lock.top("profile") != MODE || !lock.keys().is_empty() {
        return Err(fail("doctrine-reference arm: the install committed, named another profile, or recorded a file"));
    }
    let agent = std::fs::read_to_string(format!("{}/{}", c, AGENT)).unwrap_or_default();
    if std::path::Path::new(&format!("{}/doctrine-kit", c)).exists() || !agent.contains(&block) {
        return Err(fail(format!(
            "doctrine-reference arm: doctrine-kit/ was written, or {} holds another block than the payload's digest linking {}",
            AGENT, link
        )));
    }
    say("doctrine reference: the agent file and the manifest staged, no doctrine-kit/, HEAD unchanged, the block linking the stamped commit");
    let staged = porcelain(&c)?;
    let m = state.verb(&c, &["init"])?;
    if !m.succeeded() || !out(&m).contains("nothing to change") || porcelain(&c)? != staged {
        return Err(failed(&m, "doctrine-reference arm: a bare re-run did not re-apply the mode with nothing to change"));
    }
    let m = state.verb(&c, &["init", "--doctrine-only"])?;
    let vendored = std::path::Path::new(&format!("{}/doctrine-kit", c)).exists();
    if m.code() != Some(crate::exit::REFUSED) || porcelain(&c)? != staged || vendored {
        return Err(failed(&m, format!(
            "doctrine-reference arm: --doctrine-only over the install exited {} or wrote, where it refuses at 2 writing nothing",
            m.reported_code()
        )));
    }
    say("doctrine reference: a bare re-run changed nothing, and --doctrine-only over it refused at exit 2");
    commit_all(&c, "chore: adopt the doctrine", "doctrine-reference arm: committing the staged install failed")?;
    let m = state.verb(&c, &["uninstall"])?;
    let agent = std::fs::read_to_string(format!("{}/{}", c, AGENT)).unwrap_or_default();
    let lock_left = std::path::Path::new(&format!("{}/{}", c, LOCK)).exists();
    if !m.succeeded() || lock_left || agent.contains(&link) {
        return Err(failed(&m, "doctrine-reference arm: uninstall left the manifest or the block"));
    }
    say("doctrine reference: uninstall trimmed the block and removed the manifest");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    // spec: installer/SPEC.md §The doctrine installs — the porcelain predicate takes the agent file
    // and the manifest and refuses an unstaged, an outside or a missing one
    #[test]
    fn the_staged_pair_is_the_agent_file_and_the_manifest() {
        let ok = "A  CLAUDE.md\nA  checkwright.lock\n";
        assert!(staged_pair(ok).is_ok());
        assert!(staged_pair("AM CLAUDE.md\nA  checkwright.lock\n").is_err());
        assert!(staged_pair(&format!("{}A  doctrine-kit/DOCTRINE.md\n", ok)).is_err());
        assert!(staged_pair("A  checkwright.lock\n").is_err());
    }
}
