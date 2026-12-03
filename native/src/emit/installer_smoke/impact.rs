// spec: installer/SPEC.md §The consumer smoke — the impact arm: a consumer registering a doctrine-kit
// gate and setting one knob, previewed against a synthetic target package copied from this tree's
// package, once silent and once red, then the three refusals
use super::consumer::{consumer, copy_tree, failed, out, porcelain, tree, write, GATES_DIR};
use super::profiles::{commit_all, last};
use super::{fail, refuse, say, Run, Step};
use std::path::Path;

const GATE: &str = "check-doctrine-registration";
const UNREGISTERED: &str = "check-impact-unregistered";
const KNOB: &str = "GATE_SDK_IMPACT_DIR";
const BASE: &str = ".impact-scratch";

const GATES_BULLET: &str = "`check-impact-unregistered` — a gate this consumer does not register.";
const KNOB_BULLET: &str = "`GATE_SDK_IMPACT_DIR` — the knob this consumer sets.";
const SEEDING_BULLET: &str = "**Seeding** — `check-doctrine-registration` now reads a changed digest.";
const REMEDY_BULLET: &str = "**The remedy** — re-run `--install-doctrine`, so `check-doctrine-registration` is green.";

fn note(version: &str, behavior: bool) -> String {
    let mut body = format!("---\nrelease: v{}\n---\n\n# Impact arm\n\n## New and tightened gates\n\n- {}\n", version, GATES_BULLET);
    if behavior {
        body.push_str(&format!("\n## Behavior changes\n\n- {}\n- {}\n", SEEDING_BULLET, REMEDY_BULLET));
    } else {
        body.push_str(&format!("\n## Knob changes\n\n- {}\n", KNOB_BULLET));
    }
    body
}

fn entries(m: &crate::proc::Merged) -> Vec<String> {
    out(m)
        .lines()
        .filter(|l| l.starts_with("red-until-fixed ") || l.starts_with("  fix: ") || l.starts_with("silent "))
        .map(str::to_string)
        .collect()
}

// spec: installer/SPEC.md §The consumer smoke — the synthetic target: this tree's package copied,
// its version stamp bumped past the lock's and its release notes replaced with one note
fn target(state: &Run, up: &str) -> Result<String, super::Outcome> {
    let t = format!("{}/impact-target", state.scratch);
    copy_tree(Path::new(&state.pkg_root), Path::new(&t)).map_err(|e| refuse(format!("impact arm: {}", e)))?;
    let manifest = format!("{}/package.json", t);
    let mut pkg: serde_json::Value = std::fs::read_to_string(&manifest)
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .ok_or_else(|| refuse("impact arm: the packed package.json does not parse, so no version stamp can be bumped"))?;
    pkg["version"] = serde_json::Value::String(up.to_string());
    let body = serde_json::to_string_pretty(&pkg).map_err(|e| refuse(format!("impact arm: {}", e)))?;
    write(&manifest, &format!("{}\n", body))?;
    let _ = std::fs::remove_dir_all(format!("{}/release-notes", t));
    Ok(t)
}

pub(super) fn impact(state: &mut Run) -> Step {
    let c = consumer(state, "impact")?;
    write(&format!("{}/{}/gate-sdk-config.knobs", c, GATES_DIR), &format!("{} = {}\n", KNOB, BASE))?;
    commit_all(&c, "chore: name the impact scratch", "impact arm: committing the knob file failed")?;
    let m = state.verb(&c, &["init", "--profile", &state.profile_min, "--with-kit", "doctrine-kit"])?;
    if !m.succeeded() {
        return Err(failed(&m, format!("impact arm: init --profile {} --with-kit doctrine-kit failed", state.profile_min)));
    }
    let registry = std::fs::read_to_string(format!("{}/{}/gates.list", c, GATES_DIR)).unwrap_or_default();
    if !registry.lines().any(|l| l.trim() == GATE) {
        return Err(fail(format!("impact arm: init --with-kit doctrine-kit registered no {}", GATE)));
    }
    let from = state.version.trim_start_matches('v').to_string();
    let up = super::upgrade::next_patch(&from);
    let t = target(state, &up)?;
    let verdict = |red: usize, silent: usize| format!("IMPACT: {} red-until-fixed, {} silent — v{} → v{}", red, silent, from, up);
    let run = |args: &[&str], what: &str| -> Result<crate::proc::Merged, super::Outcome> {
        let (before, status) = (tree(&c)?, porcelain(&c)?);
        let m = state.verb(&c, args)?;
        if tree(&c)? != before || porcelain(&c)? != status {
            return Err(failed(&m, format!("impact arm: {} changed the consumer's tree or worktree", what)));
        }
        let left: Vec<String> = crate::walk::list_dir(Path::new(&format!("{}/{}", c, BASE)))
            .unwrap_or_default()
            .into_iter()
            .map(|(n, _)| n)
            .filter(|n| n != ".gitignore")
            .collect();
        if !left.is_empty() {
            return Err(failed(&m, format!("impact arm: {} left its scratch behind in {}: {}", what, KNOB, left.join(" "))));
        }
        Ok(m)
    };

    write(&format!("{}/release-notes/impact.md", t), &note(&up, false))?;
    let m = run(&["impact", &up, "--target", &t], "the silent preview")?;
    let want = vec![format!("silent {} — {}", KNOB, KNOB_BULLET)];
    if m.code() != Some(0) || entries(&m) != want || last(&m) != verdict(0, 1) {
        return Err(failed(&m, format!(
            "impact arm: the silent target exited {}, where it exits 0 printing only '{}' and '{}'",
            m.reported_code(),
            want[0],
            verdict(0, 1)
        )));
    }
    say(&format!("impact silent: exit 0, the set knob's bullet silent and the unregistered gate's bullet unprinted, {}", last(&m)));

    let doctrine = format!("{}/payload/doctrine-kit/DOCTRINE.md", t);
    let text = std::fs::read_to_string(&doctrine)
        .map_err(|_| refuse("impact arm: the packed payload carries no doctrine-kit/DOCTRINE.md to change"))?;
    let Some(digest) = text.lines().find(|l| l.trim_start().starts_with("*Digest:*")) else {
        return Err(refuse("impact arm: the packed DOCTRINE.md carries no *Digest:* trailer to change"));
    };
    write(&doctrine, &text.replacen(digest, "    *Digest:* a digest the installed block does not carry.", 1))?;
    write(&format!("{}/release-notes/impact.md", t), &note(&up, true))?;
    let m = run(&["impact", "--target", &t], "the red preview")?;
    let want = vec![
        format!("red-until-fixed {}", GATE),
        format!("  fix: {}", SEEDING_BULLET),
        format!("  fix: {}", REMEDY_BULLET),
    ];
    if m.code() != Some(1) || entries(&m) != want || last(&m) != verdict(1, 0) {
        return Err(failed(&m, format!(
            "impact arm: the red target exited {}, where it exits 1 printing only the {} entry with its two fix lines in the note's order and '{}'",
            m.reported_code(),
            GATE,
            verdict(1, 0)
        )));
    }
    say(&format!("impact red: exit 1, {} with both Behavior bullets as fix lines in order, {} unprinted", GATE, UNREGISTERED));

    let empty = format!("{}/impact-empty", state.scratch);
    std::fs::create_dir_all(&empty).map_err(|_| refuse("impact arm: could not make the payload-less target directory"))?;
    for (args, what) in [
        (vec!["impact", "0.0.1", "--target", t.as_str()], "a version unequal to the target's stamp"),
        (vec!["impact", "--target", state.pkg_root.as_str()], "a target at the lock's version"),
        (vec!["impact", "--target", empty.as_str()], "a target directory with no payload"),
    ] {
        let m = run(&args, what)?;
        if m.code() != Some(crate::exit::REFUSED) || !out(&m).contains("IMPACT: FAIL(env) — ") {
            return Err(failed(&m, format!(
                "impact arm: {} exited {}, not the refusal's 2 with its IMPACT: FAIL(env) line",
                what,
                m.reported_code()
            )));
        }
    }
    say("impact refusals: a mismatched version, a target at the lock's version and a payload-less directory each refused at exit 2; the consumer unchanged and the scratch torn down by every run");
    Ok(())
}
