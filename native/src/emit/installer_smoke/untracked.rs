// spec: installer/SPEC.md §The consumer smoke — the untracked arm
use super::consumer::{commits, digest_of, failed, find_line, git, git_out, head, is_file, out, path_set, porcelain, write, Lock, GATES_DIR};
use super::profiles::{battery_green, commit_all};
use super::{fail, merged_in, refuse, say, Outcome, Run, Step};
use crate::programs;
use std::collections::BTreeSet;

const BIN_DIR: &str = ".checkwright-bin";

fn untracked_bin(state: &Run) -> String {
    format!("{}/{}/{}", GATES_DIR, BIN_DIR, state.bin_name)
}

// spec: installer/SPEC.md §The binary mode — the targets the packed payload carries, each a
// directory holding a digest sidecar
fn payload_targets(state: &Run) -> Result<BTreeSet<String>, Outcome> {
    let root = crate::walk::child(std::path::Path::new(&state.pkg_root), "payload/artifact");
    let mut out = BTreeSet::new();
    for (name, is_dir) in crate::walk::list_dir(&root).map_err(refuse)? {
        let dir = root.join(&name);
        let sidecar = is_dir
            && crate::walk::list_dir(&dir)
                .map_err(refuse)?
                .iter()
                .any(|(f, sub)| !sub && f.ends_with(".sha256"));
        if sidecar {
            out.insert(name);
        }
    }
    Ok(out)
}

fn digests(lock: &Lock) -> Vec<(String, String)> {
    lock.value()
        .get("artifact")
        .and_then(|a| a.get("digests"))
        .and_then(|d| d.as_object())
        .map(|m| m.iter().map(|(k, v)| (k.clone(), v.as_str().unwrap_or_default().to_string())).collect())
        .unwrap_or_default()
}

// spec: installer/SPEC.md §The consumer smoke — a clone of the consumer's HEAD under its own
// identity, which a later commit in it needs
fn clone_of(state: &Run, c: &str, label: &str) -> Result<String, Outcome> {
    let dst = format!("{}-{}", c, label);
    git_out(&state.scratch, &["clone", "-q", c, &dst])?;
    for args in [&["config", "user.email", "smoke@example.invalid"][..], &["config", "user.name", "smoke"]] {
        git_out(&dst, args)?;
    }
    Ok(dst)
}

pub(super) fn untracked(state: &mut Run) -> Step {
    let min = state.profile_min.clone();
    let bin = untracked_bin(state);
    let c = super::consumer::consumer(state, "untracked")?;
    let m = state.verb(&c, &["init", "--profile", &min, "--binary", "untracked"])?;
    if !m.succeeded() {
        return Err(failed(&m, format!("untracked arm: init --profile {} --binary untracked failed", min)));
    }
    let lock = Lock::of(&c)?;
    let listed = git_out(&c, &["ls-files", "--", &bin])?;
    let ignored = git(&c, &["check-ignore", "-q", "--", &bin])?.succeeded();
    if !is_file(&format!("{}/{}", c, bin)) || !listed.trim().is_empty() || !ignored || !porcelain(&c)?.is_empty() {
        return Err(failed(&m, format!("untracked arm: {} is absent, tracked or not ignored, or the porcelain is not empty", bin)));
    }
    let rows = digests(&lock);
    let targets: BTreeSet<String> = rows.iter().map(|(t, _)| t.clone()).collect();
    let want = payload_targets(state)?;
    let host_row = rows.iter().find(|(t, _)| *t == state.host).map(|(_, d)| d.clone()).unwrap_or_default();
    if lock.top("binary") != "untracked" || targets != want || host_row != digest_of(&format!("{}/{}", c, bin)) || lock.has_file(&bin) {
        return Err(fail(format!(
            "untracked arm: the lock records binary '{}', digests rows {:?} against the payload's {:?}, a host row off the placed binary's digest, or the binary in files",
            lock.top("binary"),
            targets,
            want
        )));
    }
    battery_green(state, "untracked", &c)?;
    say(&format!("install: {} untracked and ignored, porcelain empty, {} digests row(s) matching the payload's targets", bin, rows.len()));

    let version = lock.top("version");
    let fetch = format!("CHECKWRIGHT_VERSION={}", version);
    let cl = clone_of(state, &c, "clone")?;
    let door = state.front_end(&cl, &[])?;
    let said = out(&door);
    if door.code() != Some(crate::exit::TOOL) || find_line(&said, |l| l.contains("Fetch it: re-run init with ") && l.contains(&fetch)).is_none() {
        return Err(failed(&door, format!("untracked arm: the clone's battery door exited {} without naming the fetch at {}", door.reported_code(), fetch)));
    }
    let (head0, n0) = (head(&cl)?, commits(&cl)?);
    let m = state.verb(&cl, &["init"])?;
    let placed = format!("{}/{}", cl, bin);
    if !m.succeeded() || head(&cl)? != head0 || commits(&cl)? != n0 || !porcelain(&cl)?.is_empty() || digest_of(&placed) != host_row {
        return Err(failed(&m, "untracked arm: the fetch re-run failed, committed, dirtied the clone, or placed a binary off the lock's row"));
    }
    say(&format!("fetch: the clone's door named {}; init placed the binary at the lock's digest and committed nothing", fetch));
    host_path(state, &cl, &bin)?;

    let ed = clone_of(state, &c, "edited")?;
    let mut doc = Lock::of(&ed)?.value().clone();
    if let Some(row) = doc.pointer_mut(&format!("/artifact/digests/{}", state.host)) {
        *row = serde_json::Value::String("0".repeat(64));
    }
    let body = serde_json::to_string_pretty(&doc).map_err(|e| refuse(e.to_string()))?;
    write(&format!("{}/checkwright.lock", ed), &format!("{}\n", body))?;
    commit_all(&ed, "chore: edit the lock's digest", "untracked arm: committing the edited lock failed")?;
    let m = state.verb(&ed, &["init"])?;
    if m.code() != Some(crate::exit::INPUT) || is_file(&format!("{}/{}", ed, bin)) || !porcelain(&ed)?.is_empty() {
        return Err(failed(&m, format!("untracked arm: a fetch against an edited digest row exited {} or placed or wrote, where it refuses at 3 writing nothing", m.reported_code())));
    }
    say("refusal: a fetch against an edited digest row exit 3, nothing placed");
    lost_target(state, &c)?;

    let set = path_set(&state.run_path);
    let h = state.front_end(&cl, &["--install-hooks"])?;
    let hooks = crate::walk::child(std::path::Path::new(&cl), ".git").join(crate::emit::hook_launcher::DIR);
    let missing = crate::emit::hook_launcher::missing(&hooks);
    if !h.succeeded() || !missing.is_empty() {
        return Err(failed(&h, format!("untracked arm: --install-hooks after the fetch failed or left {:?} unplaced", missing)));
    }
    write(&format!("{}/README.md", cl), "# a project\n")?;
    git_out(&cl, &["add", "README.md"])?;
    let r = merged_in(&programs::GIT, &["commit", "-m", "docs: add a readme"], &set, &cl)?;
    let hooked = find_line(&out(&r), |l| l.starts_with("pre-commit: ") && l.ends_with(" gate(s) passed.")).is_some();
    if !r.succeeded() || !hooked {
        return Err(failed(&r, "untracked arm: a commit in the fetched clone did not run through the installed hooks"));
    }
    // spec: gate-sdk/SPEC.md §run-gates — a binary at the lock's own release owes no note, whatever
    // stamp the payload under test carries
    let agreeing = format!("{}{}, ", crate::installer::lock::BINARY_NOTE, version);
    if let Some(line) = find_line(&out(&r), |l| l.starts_with(&agreeing)) {
        return Err(failed(&r, format!("untracked arm: a commit whose binary is the lock's release printed '{}'", line)));
    }
    say("hooks: --install-hooks placed both hooks off the fetched binary, and a commit ran them");

    let n = commits(&c)?;
    let m = state.verb(&c, &["init", "--binary", "tracked"])?;
    let lock = Lock::of(&c)?;
    let tracked = seam_tracked(&c)?;
    let staged = !git_out(&c, &["ls-files", "--", &tracked])?.trim().is_empty();
    if !m.succeeded() || commits(&c)? != n + 1 || !staged || !lock.has_file(&tracked) || lock.has("binary") || is_file(&format!("{}/{}", c, bin)) {
        return Err(failed(&m, format!("untracked arm: init --binary tracked did not commit {} into the index and files, drop the mode, and remove the untracked copy", tracked)));
    }
    say(&format!("reversal: init --binary tracked committed {} again and removed the untracked directory", tracked));
    Ok(())
}

// spec: installer/SPEC.md §The binary mode — a lock holding a target this payload lacks: the dry run
// and the real one each name it once, and the run still lands
fn lost_target(state: &Run, c: &str) -> Step {
    let dst = clone_of(state, c, "lost")?;
    let gone = format!("other-{}", state.host);
    let lock = Lock::of(&dst)?;
    let version = lock.top("version");
    let mut doc = lock.value().clone();
    let rows = doc
        .pointer_mut("/artifact/digests")
        .and_then(|d| d.as_object_mut())
        .ok_or_else(|| refuse("untracked arm: the lock holds no digests object to add a target to".to_string()))?;
    rows.insert(gone.clone(), serde_json::Value::String("0".repeat(64)));
    let body = serde_json::to_string_pretty(&doc).map_err(|e| refuse(e.to_string()))?;
    write(&format!("{}/checkwright.lock", dst), &format!("{}\n", body))?;
    commit_all(&dst, "chore: record a target the payload lacks", "untracked arm: committing the widened lock failed")?;
    let head = format!("init: {} has no gate binary at {}, ", gone, version);
    let named = |text: &str| text.lines().filter(|l| l.contains("has no gate binary at")).map(|l| l.starts_with(&head)).collect::<Vec<bool>>();
    let dry = state.verb(&dst, &["init", "--dry-run"])?;
    if !dry.succeeded() || named(&out(&dry)) != [true] || !porcelain(&dst)?.is_empty() {
        return Err(failed(&dry, format!("untracked arm: init --dry-run did not name {} once as lost, or wrote", gone)));
    }
    let m = state.verb(&dst, &["init"])?;
    if !m.succeeded() || named(&out(&m)) != [true] || digests(&Lock::of(&dst)?).iter().any(|(t, _)| *t == gone) {
        return Err(failed(&m, format!("untracked arm: init did not name {} once as lost and move the lock off it", gone)));
    }
    say(&format!("lost target: the dry run and init each named {} as carried by the lock and not by this release", gone));
    Ok(())
}

// spec: installer/SPEC.md §The binary mode — a host whose binary sits off the seam's path, named in
// the local overlay: doctor verifies it in place and prove carries it into its battery
fn host_path(state: &Run, cl: &str, bin: &str) -> Step {
    let moved = format!("{}/{}/host/{}", GATES_DIR, BIN_DIR, state.bin_name);
    let overlay = format!("{}/{}/gate-sdk-config.local.knobs", cl, GATES_DIR);
    let (at, to) = (format!("{}/{}", cl, bin), format!("{}/{}", cl, moved));
    std::fs::create_dir_all(format!("{}/{}/{}/host", cl, GATES_DIR, BIN_DIR))
        .and_then(|_| std::fs::rename(&at, &to))
        .map_err(|e| refuse(format!("untracked arm: could not move the fetched binary: {}", e)))?;
    write(&overlay, &format!("GATE_SDK_NATIVE_BIN = {}\n", moved))?;
    let d = state.verb(cl, &["doctor"])?;
    if find_line(&out(&d), |l| l.starts_with("  artifact") && l.ends_with("(verified in place)")).is_none() {
        return Err(failed(&d, format!("untracked arm: doctor did not verify the binary the local overlay names at {}", moved)));
    }
    let scratch = format!("{}/untracked-prove", state.scratch);
    std::fs::create_dir_all(&scratch).map_err(|e| refuse(format!("untracked arm: could not make the prove scratch: {}", e)))?;
    let p = state.verb_with(cl, &["prove"], &[("DEMO_TMP_DIR".to_string(), scratch)])?;
    if p.code() != Some(1) || find_line(&out(&p), |l| l == "battery at HEAD").is_none() {
        return Err(failed(&p, format!("untracked arm: prove exited {} without running its battery off the binary the local overlay names", p.reported_code())));
    }
    std::fs::rename(&to, &at).map_err(|e| refuse(format!("untracked arm: could not restore the fetched binary: {}", e)))?;
    std::fs::remove_file(&overlay).map_err(|e| refuse(format!("untracked arm: could not remove the overlay: {}", e)))?;
    say(&format!("host path: with the binary at {} and the local overlay naming it, doctor verified it in place and prove ran its battery", moved));
    Ok(())
}

// spec: installer/SPEC.md §The libc preference — under `untracked` the placed sibling sits at its own
// row's digest, and doctor verifies it against that row
pub(super) fn libc_verified(state: &Run, c: &str, sibling: &str) -> Step {
    let bin = untracked_bin(state);
    let lock = Lock::of(c)?;
    let row = digests(&lock).into_iter().find(|(t, _)| t == sibling).map(|(_, d)| d).unwrap_or_default();
    if row.is_empty() || digest_of(&format!("{}/{}", c, bin)) != row || lock.top("libc") != crate::installer::lock::MUSL {
        return Err(fail(format!("libc case: the untracked install placed {} off the lock's {} row, or recorded no libc", bin, sibling)));
    }
    let d = state.verb(c, &["doctor"])?;
    let verified = format!("{} (verified in place)", sibling);
    if find_line(&out(&d), |l| l.starts_with("  artifact") && l.ends_with(&verified)).is_none() {
        return Err(failed(&d, format!("libc case: doctor did not verify the untracked binary against the {} row", sibling)));
    }
    Ok(())
}

fn seam_tracked(c: &str) -> Result<String, Outcome> {
    super::consumer::seam_of(c).ok_or_else(|| fail("untracked arm: the seam names no GATE_SDK_NATIVE_BIN after init --binary tracked"))
}
