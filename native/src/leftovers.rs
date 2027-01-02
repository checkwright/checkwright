// spec: gate-sdk/SPEC.md §run-gates — what an ended process left in the user's private temp dir,
// removed at another process's first use of it
use std::path::Path;
use std::time::{Duration, SystemTime};

const UNMOVED: Duration = Duration::from_secs(3600);

// spec: gate-sdk/SPEC.md §run-gates — the longest a call waits for its sweep
pub const PATIENCE: Duration = Duration::from_millis(200);

// spec: gate-sdk/SPEC.md §run-gates — every name shipped code makes there, its maker's process id at
// `{pid}`; a name of no such shape is never removed
const SHAPES: &[&str] = &[
    "checkwright-merged.{pid}.{n}",
    "checkwright-bounded.{pid}.{n}",
    "checkwright-bounded.err.{pid}.{n}",
    "checkwright-bounded.in.{pid}.{n}",
    "checkwright-in.{pid}.{n}",
    "checkwright-out.{pid}.{n}",
    "checkwright-commit-trace.{pid}.{n}",
    "checkwright-selection-probe.{pid}.{n}",
    "checkwright-runshell.{pid}",
    "checkwright-chain-{pid}.{hex}",
    "checkwright-chain-probe.{pid}.{hex}",
    "check-kit-roots-dialect-{pid}",
    "fence-run.{pid}.{n}",
    "fence-run.{pid}.{n}.seed",
    "checkwright-index.{pid}.{n}",
    "migration-base-index.{pid}",
    "projection-witness-{n}.{pid}.{n}",
];

fn maker(name: &str) -> Option<i32> {
    SHAPES.iter().find_map(|shape| maker_in(shape, name))
}

fn maker_in(shape: &str, name: &str) -> Option<i32> {
    let (mut shape, mut name, mut pid) = (shape, name, None);
    while let Some((literal, slot)) = shape.split_once('{') {
        let (slot, after) = slot.split_once('}')?;
        let rest = name.strip_prefix(literal)?;
        let digits = rest.find(|c: char| !c.is_ascii_digit()).unwrap_or(rest.len());
        let (value, left) = match slot {
            "hex" => (rest.get(..16)?, rest.get(16..)?),
            _ => rest.split_at(digits),
        };
        let canonical = !value.is_empty() && (value == "0" || !value.starts_with('0'));
        match slot {
            "pid" => pid = Some(value.parse::<i32>().ok().filter(|p| canonical && *p > 0)?),
            "n" if canonical => {}
            "hex" if value.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f')) => {}
            _ => return None,
        }
        (shape, name) = (after, left);
    }
    pid.filter(|_| shape == name)
}

// spec: gate-sdk/SPEC.md §run-gates — whether the entry is a directory, or `None` where it is neither
// a file nor a directory of the user's, a link among them, or moved within the hour
fn own_unmoved(at: &Path, uid: u32, now: SystemTime) -> Option<bool> {
    let meta = std::fs::symlink_metadata(at).ok()?;
    #[cfg(unix)]
    let own = std::os::unix::fs::MetadataExt::uid(&meta) == uid;
    #[cfg(not(unix))]
    let own = uid == crate::proc::owner();
    let unmoved = now.duration_since(meta.modified().ok()?).is_ok_and(|age| age > UNMOVED);
    (own && unmoved && (meta.is_dir() || meta.is_file())).then_some(meta.is_dir())
}

#[cfg(unix)]
fn gone(pid: i32) -> bool {
    unsafe { libc::kill(pid, 0) != 0 && std::io::Error::last_os_error().raw_os_error() == Some(libc::ESRCH) }
}

#[cfg(windows)]
fn gone(pid: i32) -> bool {
    !crate::evidence::windows_pid_held(&pid.to_string())
}

#[cfg(not(any(unix, windows)))]
fn gone(_: i32) -> bool {
    false
}

pub fn sweep_within(patience: Duration, dir: &Path, uid: u32, now: SystemTime) {
    let dir = dir.to_path_buf();
    wait_within(patience, move || sweep(&dir, uid, now));
}

// spec: gate-sdk/SPEC.md §run-gates — the work outlives the wait and ends with the process; a host
// that starts no thread skips it
fn wait_within(patience: Duration, work: impl FnOnce() + Send + 'static) {
    let (held, ended) = std::sync::mpsc::channel::<()>();
    let started = std::thread::Builder::new().spawn(move || {
        let _held = held;
        work();
    });
    if started.is_ok() {
        let _ = ended.recv_timeout(patience);
    }
}

// spec: gate-sdk/SPEC.md §run-gates — an entry goes only on every condition; one that cannot be read
// or removed stands, and nothing is said of it
fn sweep(dir: &Path, uid: u32, now: SystemTime) {
    for name in crate::walk::named_children(dir) {
        let at = crate::walk::child(dir, &name);
        let Some(pid) = maker(&name) else { continue };
        let Some(is_dir) = own_unmoved(&at, uid, now) else { continue };
        if gone(pid) {
            let _ = if is_dir { std::fs::remove_dir_all(&at) } else { std::fs::remove_file(&at) };
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use std::path::PathBuf;

    const DEAD: i32 = 2_000_000_000;

    fn hour_on() -> SystemTime {
        SystemTime::now() + UNMOVED + Duration::from_secs(60)
    }

    fn scratch(tag: &str) -> crate::scratch::Scratch {
        let dir = crate::scratch::temp(format!("leftovers-{}-{}", tag, std::process::id()));
        fs::create_dir_all(&dir).expect("cannot make the scratch dir");
        dir
    }

    fn file(dir: &Path, name: &str) -> PathBuf {
        let at = crate::walk::child(dir, name);
        fs::write(&at, "").expect("cannot plant a file");
        at
    }

    fn filled(dir: &Path, name: &str) -> PathBuf {
        let at = crate::walk::child(dir, name);
        fs::create_dir_all(at.join("deep")).expect("cannot plant a directory");
        fs::write(at.join("deep").join("kept"), "x").expect("cannot plant a file");
        at
    }

    fn planted(shape: &str, pid: i32) -> String {
        shape.replace("{pid}", &pid.to_string()).replace("{n}", "0").replace("{hex}", "00c0ffee00c0ffee")
    }

    // spec: gate-sdk/SPEC.md §run-gates — a dead process's entry goes under every shape, a file and a
    // filled directory alike
    #[test]
    fn a_dead_processs_file_and_directory_go_under_every_shape() {
        let d = scratch("shapes");
        for shape in SHAPES {
            for make in [file, filled] {
                let at = make(&d, &planted(shape, DEAD));
                sweep(&d, crate::proc::owner(), hour_on());
                assert!(!at.exists(), "{} stands", at.display());
            }
        }
    }

    // spec: gate-sdk/SPEC.md §run-gates — a name that is not exactly one of the shapes stands
    #[test]
    fn a_name_of_no_shape_stands() {
        let d = scratch("names");
        let near = [
            "test-empty.gitconfig",
            "checkwright-2000000000",
            "checkwright-merged.2000000000",
            "checkwright-merged.2000000000.",
            "checkwright-merged.2000000000.0.old",
            "checkwright-merged.2000000000.01",
            "checkwright-merged.02000000000.0",
            "checkwright-merged.0.0",
            "checkwright-merged.+2000000000.0",
            "checkwright-merged.99999999999.0",
            "checkwright-merged-2000000000.0",
            "my-checkwright-merged.2000000000.0",
            "checkwright-bounded.out.2000000000.0",
            "checkwright-runshell.2000000000.0",
            "checkwright-chain-2000000000.c0ffee",
            "checkwright-chain-2000000000.00C0FFEE00C0FFEE",
            "checkwright-chain-2000000000.00c0ffee00c0ffee0",
            "fence-run.2000000000.0.seeds",
            "projection-witness-.2000000000.0",
        ];
        for name in near {
            file(&d, name);
        }
        sweep(&d, crate::proc::owner(), hour_on());
        for name in near {
            assert!(crate::walk::child(&d, name).exists(), "{} was removed", name);
        }
    }

    // spec: gate-sdk/SPEC.md §run-gates — a live process's entry stands, and so does one moved within
    // the hour or stamped after now
    #[test]
    fn a_live_processs_entry_and_one_moved_within_the_hour_stand() {
        let d = scratch("live");
        let live = file(&d, &planted("checkwright-merged.{pid}.{n}", std::process::id() as i32));
        sweep(&d, crate::proc::owner(), hour_on());
        assert!(live.exists(), "a live process's capture was removed");
        let dead = file(&d, &planted("checkwright-merged.{pid}.{n}", DEAD));
        let now = SystemTime::now();
        for at in [now + UNMOVED - Duration::from_secs(60), now, now - UNMOVED] {
            sweep(&d, crate::proc::owner(), at);
            assert!(dead.exists(), "a capture moved within the hour was removed");
        }
        sweep(&d, crate::proc::owner(), hour_on());
        assert!(!dead.exists(), "the same capture stands past the hour");
    }

    #[cfg(unix)]
    #[test]
    fn another_users_entry_stands() {
        let d = scratch("owner");
        let at = file(&d, &planted("checkwright-merged.{pid}.{n}", DEAD));
        sweep(&d, crate::proc::owner() + 1, hour_on());
        assert!(at.exists(), "an entry another user owns was removed");
        sweep(&d, crate::proc::owner(), hour_on());
        assert!(!at.exists(), "the same entry stands for its owner");
    }

    // spec: gate-sdk/SPEC.md §run-gates — a link of a swept name stands, and a link inside a swept
    // directory goes without its target
    #[cfg(unix)]
    #[test]
    fn no_link_out_of_the_directory_is_followed() {
        use std::os::unix::fs::symlink;
        let (d, out) = (scratch("links"), scratch("links-out"));
        let victim = filled(&out, "victim");
        let named = crate::walk::child(&d, &planted("fence-run.{pid}.{n}", DEAD));
        symlink(&victim, &named).expect("cannot plant a link");
        let holder = filled(&d, &planted("fence-run.{pid}.{n}", DEAD + 1));
        symlink(&victim, holder.join("inside")).expect("cannot plant a link");
        sweep(&d, crate::proc::owner(), hour_on());
        assert!(fs::symlink_metadata(&named).is_ok(), "a link was removed");
        assert!(!holder.exists(), "a directory holding a link stands");
        assert!(victim.join("deep").join("kept").exists(), "a link was followed out of the directory");
    }

    // spec: gate-sdk/SPEC.md §run-gates — a sweep still at work past the wait holds nobody up, and one
    // that ends sooner is waited for no longer
    #[test]
    fn a_slow_sweep_is_not_waited_for() {
        let (release, blocked) = std::sync::mpsc::channel::<()>();
        let (tell, told) = std::sync::mpsc::channel::<()>();
        wait_within(Duration::from_millis(20), move || {
            let _ = blocked.recv();
            let _ = tell.send(());
        });
        assert!(told.try_recv().is_err(), "the wait outlasted the work it was to leave");
        release.send(()).expect("the work left behind still runs");
        told.recv_timeout(Duration::from_secs(60)).expect("the work left behind ends");
        let from = std::time::Instant::now();
        wait_within(Duration::from_secs(600), || {});
        assert!(from.elapsed() < Duration::from_secs(300), "ended work was waited for");
    }

    // spec: gate-sdk/SPEC.md §run-gates — a file another handle holds unshared cannot be removed on
    // Windows; it stands and the rest goes
    #[cfg(windows)]
    #[test]
    fn an_entry_held_open_stands_and_the_rest_goes() {
        use std::os::windows::fs::OpenOptionsExt;
        let d = scratch("held");
        let held = file(&d, &planted("checkwright-merged.{pid}.{n}", DEAD));
        let free = file(&d, &planted("checkwright-merged.{pid}.{n}", DEAD + 1));
        let handle = fs::OpenOptions::new().read(true).share_mode(0).open(&held).expect("cannot hold a file");
        sweep(&d, crate::proc::owner(), hour_on());
        drop(handle);
        assert!(held.exists() && !free.exists(), "a held file ended the sweep or went");
    }

    // spec: gate-sdk/SPEC.md §run-gates — the makers' roster: a shipped site that names an entry in
    // the private temp dir owes its shape to `SHAPES`, or a killed process leaves it for good
    #[test]
    fn every_shipped_maker_of_a_name_there_is_declared() {
        let _knobs = crate::knobenv::lock();
        let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
        let declared = [
            ("emit/hook_launcher.rs", 1),
            ("emit/install_hooks.rs", 1),
            ("emit/projection_witness.rs", 1),
            ("emit/selection_probe.rs", 1),
            ("gates/action_run_shell.rs", 1),
            ("gates/fence_run.rs", 1),
            ("gates/kit_roots_dialect.rs", 1),
            ("gates/migration_guard.rs", 1),
            ("guard/git.rs", 1),
            ("installer/mod.rs", 1),
            ("proc.rs", 5),
        ];
        let mut found: Vec<(String, usize)> = Vec::new();
        for f in crate::walk::find_files(&src, &["rs"]).expect("cannot enumerate the crate modules") {
            let text = fs::read_to_string(&f).unwrap_or_else(|e| panic!("cannot read {}: {}", f.display(), e));
            if text.lines().any(|l| l.trim() == "#![cfg(test)]") {
                continue;
            }
            let shipped = crate::proc::tests::shipped_scope(&text.replace("#[cfg(all(test, unix))]", "#[cfg(test)]"));
            let n = shipped.matches("temp_base()").count() + shipped.matches("fence_run::scratch_base()").count();
            if n > 0 {
                found.push((f.strip_prefix(&src).expect("under src").display().to_string().replace('\\', "/"), n));
            }
        }
        found.sort();
        let want: Vec<(String, usize)> = declared.iter().map(|(p, n)| (p.to_string(), *n)).collect();
        assert_eq!(found, want, "a site makes a name in the private temp dir: add its shape to SHAPES, then its count here");
    }
}
