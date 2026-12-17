// spec: installer/SPEC.md §The consumer smoke — the absent case: a release one platform's runner
// never reached, from the job listing through the packer to the bootstrap's refusal
use super::consumer::{consumer, entry_run, extract, failed, head, is_file, mkdir, out, porcelain, tree, write};
use super::masked::untouched;
use super::staging::{exe, one_tarball, pack_with, sidecar};
use super::{fail, refuse, say, Outcome, Run, Step};
use crate::emit::shipped_roster::{RUNNERS_KNOB, TARGETS_KNOB};
use crate::release_decl::{declarations, expand, DEFAULT_DOC, SIDECAR};
use std::path::Path;

const LAST: &str = "1.2.3";
const THIS: &str = "1.2.4";
const STALLED_AFTER: &str = "840";

fn declared(state: &Run) -> Result<Vec<String>, Outcome> {
    let text = std::fs::read_to_string(format!("{}/{}", state.root, DEFAULT_DOC)).map_err(|e| refuse(format!("cannot read {}: {}", DEFAULT_DOC, e)))?;
    Ok(declarations(&text).iter().flat_map(|(_, t)| t.iter().map(|t| t.to_string())).collect())
}

fn expanded(templates: &[String], version: &str, targets: &[String]) -> Vec<String> {
    let t: Vec<&str> = templates.iter().map(String::as_str).collect();
    expand(&t, version, targets).into_iter().collect()
}

// spec: gate-sdk/SPEC.md §The shipped roster — the arm run over a listing whose named target no
// runner took, its Releases listing holding one earlier release of every target
fn shipped(state: &Run, dir: &str, targets: &[String], stalled: &str) -> Result<String, Outcome> {
    let file = |leaf: &str| format!("{}/{}", dir, leaf);
    let legs: Vec<String> = targets
        .iter()
        .map(|t| {
            let (conclusion, end, steps) = if t == stalled { ("cancelled", "00:15:01", "") } else { ("success", "00:04:00", "{}") };
            format!(
                "{{\"name\":\"build ({}, r)\",\"status\":\"completed\",\"conclusion\":\"{}\",\"created_at\":\"2026-01-01T00:00:00Z\",\"completed_at\":\"2026-01-01T{}Z\",\"steps\":[{}]}}",
                t, conclusion, end, steps
            )
        })
        .collect();
    let assets: Vec<String> = expanded(&declared(state)?, LAST, targets).iter().map(|n| format!("{{\"name\":\"{}\"}}", n)).collect();
    write(&file("jobs.json"), &format!("{{\"jobs\":[{}]}}\n", legs.join(",")))?;
    write(&file("releases.json"), &format!("[{{\"tag_name\":\"v{}\",\"draft\":false,\"assets\":[{}]}}]\n", LAST, assets.join(",")))?;
    write(&file("tree.list"), &format!("{}\n", targets.join("\n")))?;
    write(&file("runners.list"), &targets.iter().map(|t| format!("{} r advisory\n", t)).collect::<String>())?;
    let (jobs, releases, to) = (file("jobs.json"), file("releases.json"), file(&format!("without-{}.list", stalled)));
    let args = ["--emit", "shipped-roster", "--jobs", &jobs, "--releases", &releases, "--version", THIS, "--stalled-after", STALLED_AFTER, "--out", &to];
    let env = [(TARGETS_KNOB.to_string(), file("tree.list")), (RUNNERS_KNOB.to_string(), file("runners.list"))];
    let m = own_arm(state, &args, &env)?;
    if !m.succeeded() {
        return Err(failed(&m, format!("the shipped-roster arm refused a run whose one missing build leg, {}, no runner took", stalled)));
    }
    let want: String = targets.iter().map(|t| if t == stalled { format!("# absent: {} {}\n", t, LAST) } else { format!("{}\n", t) }).collect();
    if std::fs::read_to_string(&to).unwrap_or_default() != want {
        return Err(failed(&m, format!("the shipped-roster arm wrote a roster other than the tree's with {} absent since {}", stalled, LAST)));
    }
    Ok(to)
}

fn own_arm(state: &Run, args: &[&str], env: &[(String, String)]) -> Result<crate::proc::Merged, Outcome> {
    crate::proc::run_merged_in(&crate::programs::CHECKWRIGHT_GATES.at(exe()?), args, env, Some(Path::new(&state.root))).map_err(refuse)
}

// spec: installer/SPEC.md §The consumer smoke — the packer and the asset check over the shipped
// roster; an asset another packer writes stands in as bytes beside their sidecar, and the asset
// check, which reads an archive's unix mode, runs on a unix host
fn packed(state: &Run, dir: &str, roster: &str, gone: &str) -> Step {
    let to = format!("{}/dist", dir);
    mkdir(&to)?;
    let m = pack_with(state, &to, Some(roster), THIS, true)?;
    if !m.succeeded() {
        return Err(failed(&m, format!("the packer refused a shipped roster with {} absent", gone)));
    }
    let tarball = one_tarball(&m, &to, "absent-platform ")?;
    let carried = format!("{}/carried", dir);
    mkdir(&carried)?;
    extract(&tarball, &carried)?;
    let body = |p: &str| std::fs::read_to_string(p).unwrap_or_default();
    let list = body(&format!("{}/package/payload/artifact/targets.list", carried));
    if list.is_empty() || list != body(roster) {
        return Err(fail("the payload packed with a platform absent does not carry the shipped roster as its own"));
    }
    let templates = declared(state)?;
    let (per_target, whole): (Vec<String>, Vec<String>) = templates.into_iter().partition(|t| t.contains("{target}"));
    let missing = |names: Vec<String>| names.into_iter().filter(|n| !is_file(&format!("{}/{}", to, n))).collect::<Vec<String>>();
    let (lacks, extra) = (
        missing(expanded(&per_target, THIS, std::slice::from_ref(&state.host))),
        expanded(&per_target, THIS, &[gone.to_string()]).len() - missing(expanded(&per_target, THIS, &[gone.to_string()])).len(),
    );
    if !lacks.is_empty() || extra != 0 {
        return Err(fail(format!("the pack with {} absent lacks {:?} and holds {} asset(s) of the absent target", gone, lacks, extra)));
    }
    if !cfg!(unix) {
        say(&format!("absent platform: packed without {}, the payload carrying the shipped roster", gone));
        return Ok(());
    }
    for asset in missing(expanded(&whole, THIS, &[])).iter().filter(|n| !n.ends_with(SIDECAR)) {
        let path = format!("{}/{}", to, asset);
        write(&path, "a stand-in\n")?;
        sidecar(&path)?;
    }
    let env = [(TARGETS_KNOB.to_string(), roster.to_string())];
    let m = own_arm(state, &["--only", "check-release-assets", "--", "--dist", &to, THIS], &env)?;
    if !m.succeeded() {
        return Err(failed(&m, format!("check-release-assets refused the assets of a release with {} absent", gone)));
    }
    say(&format!("absent platform: packed without {}, the payload carrying the shipped roster, and check-release-assets passed the set", gone));
    Ok(())
}

pub(super) fn absent(state: &Run, art: &str, other: &str, installed: &str, refusals: &[&String]) -> Result<String, Outcome> {
    let dir = format!("{}/absent", state.scratch);
    mkdir(&dir)?;
    let gone = format!("other-{}", other);
    let targets = [state.host.clone(), gone.clone()];
    packed(state, &dir, &shipped(state, &dir, &targets, &gone)?, &gone)?;
    let roster = shipped(state, &dir, &targets, &state.host)?;
    std::fs::copy(&roster, format!("{}/targets.list", art)).map_err(|e| fail(format!("could not place the shipped roster: {}", e)))?;

    let c = consumer(state, "artifact-absent-platform")?;
    let seed = tree(&c)?;
    let m = entry_run(&state.entry, &c, &["init", "--profile", &state.profile_min], &[])?;
    let text = out(&m);
    if m.code() != Some(crate::exit::USAGE) {
        return Err(failed(&m, "init did not refuse at exit 2 on a host whose target this release shipped without"));
    }
    let named = format!(", maps to {}, which this release shipped without; {} is the last release that carries it", state.host, LAST);
    let ways = [
        named.as_str(),
        &format!("set CHECKWRIGHT_VERSION to {}", LAST),
        &format!("checkwright@{}", LAST),
        "A tree already installed is unchanged and keeps working",
        "the next release is expected to carry this platform again",
    ]
    .map(|w| text.contains(w));
    if ways != [true; 5] {
        return Err(failed(&m, "the absent host was refused without its triple, the last release that carries it, how to install that one, or what to expect next"));
    }
    if refusals.contains(&&text) || !untouched(&c, &seed)? {
        return Err(failed(&m, "the absent refusal printed another selection refusal's words, or wrote into the consumer"));
    }

    let at = || -> Result<(String, String, String, String), Outcome> {
        let lock = std::fs::read_to_string(format!("{}/checkwright.lock", installed)).map_err(|e| refuse(e.to_string()))?;
        Ok((head(installed)?, tree(installed)?, porcelain(installed)?, lock))
    };
    let before = at()?;
    let m = entry_run(&state.entry, installed, &["update"], &[])?;
    if m.code() != Some(crate::exit::USAGE) || !out(&m).contains(&named) || at()? != before {
        return Err(failed(&m, "update on an installed tree was not refused as init is, or it changed the tree"));
    }
    say("host absent from this release: init refused at 2 naming the last release that carries it, nothing written, and update left an installed tree as it was");
    Ok(text)
}
