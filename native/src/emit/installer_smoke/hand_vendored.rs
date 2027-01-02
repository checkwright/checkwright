// spec: installer/SPEC.md §The consumer smoke — the hand-vendored arm: a tree vendored without the
// installer keeps the registry and config files it wrote on its first install, has the gate-sdk seam
// merged, and gives them up only to `--force`
use super::consumer::{consumer, failed, find_line, hash_in, head, out, porcelain, seam_of, tree, write, Lock, GATES_DIR, PROFILE_DERIVED};
use super::moves::{on_surface_members, page_gate};
use super::profiles::{commit_all, live_members};
use super::{fail, say, Run, Step};
use crate::toolfloor;
use std::path::Path;

const COMMENT: &str = "# written by the adopter before init\n";

fn read(c: &str, rel: &str) -> Vec<u8> {
    std::fs::read(format!("{}/{}", c, rel)).unwrap_or_default()
}

// spec: installer/SPEC.md §The consumer smoke — `init`'s `doctor` precondition owes the toolchain of
// every member the on-disk registry lists, so the hand-registered member names no `registered` one
fn owes_registered(gate: &str) -> bool {
    let registered: Vec<String> = toolfloor::PROBE_SET
        .iter()
        .map(|e| toolfloor::parse(e))
        .filter(|e| e.audience == toolfloor::REGISTERED)
        .map(|e| e.name)
        .collect();
    crate::gates::needs(gate).is_some_and(|reqs| reqs.iter().any(|(p, _)| registered.iter().any(|r| r == p)))
}

// spec: installer/SPEC.md §The consumer smoke — the paths listed under a heading, up to the next line
// that is not an indented path
fn listed_under(text: &str, heading: impl Fn(&str) -> bool) -> Vec<String> {
    text.lines()
        .skip_while(|l| !heading(l))
        .skip(1)
        .take_while(|l| l.starts_with("  ") && !l.trim_start().starts_with("help:"))
        .map(|l| l.trim().to_string())
        .collect()
}

fn block<'a>(text: &'a str, heading: &str) -> Vec<&'a str> {
    text.lines().skip_while(|l| *l != heading).take_while(|l| !l.is_empty()).collect()
}

pub(super) fn hand_vendored(state: &mut Run) -> Step {
    let profile = PROFILE_DERIVED;
    let reference = consumer(state, "hand-vendored-reference")?;
    let (_, graph) = page_gate(state, &super::profiles::profile_kits(state, profile))?;
    let m = state.verb(&reference, &["init", "--profile", profile, "--with-gate", &graph])?;
    if !m.succeeded() {
        return Err(failed(&m, format!("hand-vendored arm: the reference init at {} failed", profile)));
    }
    let lock = Lock::of(&reference)?;
    let kits = lock.list("kits");
    let registry = format!("{}/gates.list", GATES_DIR);
    let gate_seam = format!("{}/gate-sdk-config.knobs", GATES_DIR);
    let page = format!("{}/CHECK-GRAPH.html", GATES_DIR);
    if !lock.has_file(&page) {
        return Err(fail(format!("hand-vendored arm: the {} install recorded no graph page at {}", profile, page)));
    }
    let in_gates_dir = |ext: &str| {
        lock.keys().into_iter().find(|p| {
            crate::walk::rel_under(GATES_DIR, p).is_some_and(|f| !f.contains('/') && f.ends_with(ext))
                && *p != registry
                && *p != gate_seam
        })
    };
    let (Some(kit_seam), Some(patterns)) = (in_gates_dir(".knobs"), in_gates_dir(".list")) else {
        return Err(fail(format!(
            "hand-vendored arm: the {} install recorded no kit config seam or no second list beside the registry in {}, so the arm has no file to hold",
            profile, GATES_DIR
        )));
    };
    let fresh = std::fs::read_to_string(format!("{}/{}", reference, registry)).unwrap_or_default();
    let Some(left_out) = fresh
        .lines()
        .find(|l| {
            let t = l.trim_start();
            !t.is_empty() && !t.starts_with('#') && *l != graph
        })
        .map(str::to_string)
    else {
        return Err(fail(format!("hand-vendored arm: the {} install's registry has no member to leave out", profile)));
    };
    let Some(mine) = kits
        .iter()
        .flat_map(|k| on_surface_members(state, k))
        .find(|g| !fresh.lines().any(|l| l == g) && !owes_registered(g))
    else {
        return Err(fail(format!(
            "hand-vendored arm: no kit of the {} profile ships an on-surface member outside its registry that owes no registered toolchain member",
            profile
        )));
    };

    let c = consumer(state, "hand-vendored")?;
    for kit in &kits {
        let tracked = crate::listing::tracked(Some(&state.root), &[kit.as_str()])
            .map_err(|e| super::refuse(format!("hand-vendored arm: could not list {} in the source tree: {}", kit, e.text())))?;
        for rel in &tracked {
            let dest = Path::new(&c).join(rel);
            if let Some(parent) = dest.parent() {
                let _ = std::fs::create_dir_all(parent);
            }
            std::fs::copy(Path::new(&state.root).join(rel), &dest)
                .map_err(|e| fail(format!("hand-vendored arm: could not copy {}: {}", rel, e)))?;
        }
    }
    let mut hand: Vec<&str> = fresh.lines().filter(|l| *l != left_out).collect();
    hand.push(mine.as_str());
    let held = [
        (registry.clone(), format!("{}\n", hand.join("\n")).into_bytes()),
        (kit_seam.clone(), [read(&reference, &kit_seam), COMMENT.as_bytes().to_vec()].concat()),
        (page.clone(), COMMENT.as_bytes().to_vec()),
    ];
    for (rel, bytes) in &held {
        write(&format!("{}/{}", c, rel), &String::from_utf8_lossy(bytes))?;
    }
    write(&format!("{}/{}", c, patterns), &String::from_utf8_lossy(&[read(&reference, &patterns), COMMENT.as_bytes().to_vec()].concat()))?;
    let stale = format!("{}/no-binary-here", GATES_DIR);
    write(&format!("{}/{}", c, gate_seam), &format!("{}GATE_SDK_NATIVE_BIN = {}\n", COMMENT, stale))?;
    commit_all(&c, "vendored by hand", "hand-vendored arm: committing the hand-vendored tree failed")?;
    let listed = read(&c, &patterns);
    let list_left = |o: &str| {
        let named = o.lines().filter(|l| !l.starts_with("to check your own work: ")).any(|l| l.contains(patterns.as_str()));
        read(&c, &patterns) == listed && !named
    };
    let held: Vec<(String, Vec<u8>)> = held.iter().map(|(rel, _)| (rel.clone(), read(&c, rel))).collect();
    let merged = format!("{} was not written by init, so init merges its own knobs into it and keeps every other line:", gate_seam);

    let (t0, p0, h0) = (tree(&c)?, porcelain(&c)?, head(&c)?);
    let m = state.verb(&c, &["init", "--dry-run", "--profile", profile, "--with-gate", &graph])?;
    let o = out(&m);
    if !m.succeeded() {
        return Err(failed(&m, "hand-vendored arm: init --dry-run failed on the hand-vendored tree"));
    }
    if tree(&c)? != t0 || porcelain(&c)? != p0 || head(&c)? != h0 {
        return Err(failed(&m, "hand-vendored arm: init --dry-run changed the tree, the porcelain or HEAD"));
    }
    let planned = listed_under(&o, |l| l.starts_with("would keep ") && l.contains("init did not write"));
    if let Some((rel, _)) = held.iter().find(|(rel, _)| !planned.contains(rel)) {
        return Err(failed(&m, format!("hand-vendored arm: init --dry-run did not name {} among the files init did not write", rel)));
    }
    if find_line(&o, |l| l == merged).is_none() {
        return Err(failed(&m, format!("hand-vendored arm: init --dry-run did not report {} as merged", gate_seam)));
    }
    let writes = listed_under(&o, |l| l.starts_with("would write ") && l.ends_with("including:"));
    if writes.contains(&registry) {
        return Err(failed(&m, format!("hand-vendored arm: init --dry-run planned {} as both written and kept", registry)));
    }
    say(&format!("dry run: exit 0, nothing changed, {} named once as files init did not write and {} as merged", planned.join(", "), gate_seam));

    let m = state.verb(&c, &["init", "--profile", profile, "--with-gate", &graph])?;
    let o = out(&m);
    if !m.succeeded() {
        return Err(failed(&m, "hand-vendored arm: init failed on the hand-vendored tree"));
    }
    let lock = Lock::of(&c)?;
    if !list_left(&o) || lock.has_file(&patterns) {
        return Err(failed(&m, format!("hand-vendored arm: init rewrote, recorded or named {}, which was there before it", patterns)));
    }
    for (rel, bytes) in &held {
        if read(&c, rel) != *bytes {
            return Err(failed(&m, format!("hand-vendored arm: init wrote {}, a file it never wrote", rel)));
        }
        if lock.has_file(rel) {
            return Err(failed(&m, format!("hand-vendored arm: init recorded a row for {}, which it kept", rel)));
        }
    }
    let seam_text = String::from_utf8_lossy(&read(&c, &gate_seam)).into_owned();
    let placed = seam_of(&c).filter(|b| *b != stale && crate::proc::is_executable(&Path::new(&c).join(b)));
    if !seam_text.contains(COMMENT) || placed.is_none() {
        return Err(failed(&m, format!("hand-vendored arm: {} lost the adopter's line or does not name the placed binary", gate_seam)));
    }
    let report = block(&o, &format!("{} is yours, so init's change is not placed there:", registry));
    let add = format!("add:  {}", left_out);
    let unlisted = format!("unlisted: {} ", mine);
    if !report.iter().any(|l| l.trim() == add)
        || !report.iter().any(|l| l.trim_start().starts_with(&unlisted))
        || !report.iter().any(|l| l.trim_start().starts_with("help:") && l.contains("--with-gate"))
    {
        return Err(failed(&m, format!(
            "hand-vendored arm: the kept registry's report lacks '{}', an unlisted line for {}, or --with-gate in its help",
            add, mine
        )));
    }
    for kit in &kits {
        for rel in ["SPEC.md", "smoke"] {
            if Path::new(&state.root).join(kit).join(rel).exists() && !Path::new(&c).join(kit).join(rel).exists() {
                return Err(failed(&m, format!("hand-vendored arm: init removed {}/{}, and init never deletes", kit, rel)));
            }
        }
    }
    say(&format!("init: {} kept byte-identical with no row, {} merged, {} reported as add: and {} as unlisted:", held.len(), gate_seam, left_out, mine));

    let m = state.verb(&c, &["doctor"])?;
    let named = format!("{} — a file init did not write", registry);
    if find_line(&out(&m), |l| l.trim_start().starts_with("registry") && l.ends_with(&named)).is_none() {
        return Err(failed(&m, format!("hand-vendored arm: doctor did not name {} as a file init did not write", registry)));
    }

    let t = tree(&c)?;
    let m = state.verb(&c, &["init"])?;
    if !m.succeeded() || tree(&c)? != t {
        return Err(failed(&m, "hand-vendored arm: a second init changed the tree"));
    }

    let m = state.verb(&c, &["init", "--force", "--with-gate", &graph, "--with-gate", &mine])?;
    if !m.succeeded() {
        return Err(failed(&m, format!("hand-vendored arm: init --force --with-gate {} failed", mine)));
    }
    let lock = Lock::of(&c)?;
    for (rel, _) in &held {
        if !lock.has_file(rel) || lock.file(rel) != hash_in(&c, rel)? {
            return Err(failed(&m, format!("hand-vendored arm: --force recorded no row for {} at its bytes", rel)));
        }
    }
    if read(&c, &kit_seam) != read(&reference, &kit_seam) {
        return Err(failed(&m, format!("hand-vendored arm: --force did not write init's bytes to {}", kit_seam)));
    }
    if !list_left(&out(&m)) {
        return Err(failed(&m, format!("hand-vendored arm: --force rewrote or named {}", patterns)));
    }
    if read(&c, &page) == COMMENT.as_bytes() {
        return Err(failed(&m, format!("hand-vendored arm: --force left {} at the adopter's bytes", page)));
    }
    if !live_members(&format!("{}/{}", c, registry)).contains(&mine) {
        return Err(failed(&m, format!("hand-vendored arm: the forced registry does not carry {}", mine)));
    }
    say(&format!("doctor names {} as not init's; a second init changes nothing; --force --with-gate {} takes each file and records its row", registry, mine));
    Ok(())
}
