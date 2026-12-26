#![cfg(test)]
// spec: gate-sdk/SPEC.md §check-crate-arms — a test's scratch path under its process's own parent in
// the system temp dir, removed when the guard drops, a failing test's included, and a killed run's
// parent removed by a later run
use std::path::{Path, PathBuf};
use std::sync::{Mutex, OnceLock};

const PARENT: &str = "checkwright-crate-test.";

static LIVE: Mutex<usize> = Mutex::new(0);

pub struct Scratch(PathBuf);

pub fn temp(name: impl AsRef<Path>) -> Scratch {
    Scratch(enter().join(name))
}

// spec: gate-sdk/SPEC.md §Porting to Rust does not retire dialect exposure — the same guard for a
// test whose path the caller's speller joins rather than `Path::join`
pub fn temp_spelled(speller: fn(&Path, &str) -> PathBuf, name: &str) -> Scratch {
    Scratch(speller(enter(), name))
}

fn parent() -> &'static Path {
    static DIR: OnceLock<PathBuf> = OnceLock::new();
    DIR.get_or_init(|| {
        let top = std::env::temp_dir();
        sweep(&top);
        let dir = top.join(format!("{}{}", PARENT, std::process::id()));
        if own_directory(&dir) {
            let _ = std::fs::remove_dir_all(&dir);
        }
        dir
    })
}

// spec: gate-sdk/SPEC.md §check-crate-arms — the parent stands while a guard lives, under one lock
// with the count, so no drop removes it between another test's path and its first write
fn enter() -> &'static Path {
    let mut live = LIVE.lock().unwrap_or_else(|e| e.into_inner());
    let dir = parent();
    #[cfg(unix)]
    let made = std::os::unix::fs::DirBuilderExt::mode(&mut std::fs::DirBuilder::new(), 0o700).create(dir);
    #[cfg(not(unix))]
    let made = std::fs::create_dir(dir);
    if let Err(e) = made {
        assert!(own_directory(dir), "cannot make {}, so the tests write nothing there: {}", dir.display(), e);
    }
    *live += 1;
    dir
}

fn own_directory(dir: &Path) -> bool {
    let Ok(meta) = std::fs::symlink_metadata(dir) else { return false };
    #[cfg(unix)]
    let own = std::os::unix::fs::MetadataExt::uid(&meta) == unsafe { libc::geteuid() };
    #[cfg(not(unix))]
    let own = true;
    own && meta.is_dir()
}

// spec: gate-sdk/SPEC.md §check-crate-arms — a parent goes only on every condition: the exact name,
// a directory of this user and no link, no process holding its pid, and an hour unmoved
#[cfg(unix)]
fn sweep(top: &Path) {
    let old = |dir: &Path| {
        let moved = std::fs::symlink_metadata(dir).and_then(|m| m.modified()).ok().and_then(|t| t.elapsed().ok());
        moved.is_some_and(|age| age > std::time::Duration::from_secs(3600))
    };
    let gone = |pid: i32| unsafe { libc::kill(pid, 0) } != 0 && std::io::Error::last_os_error().raw_os_error() == Some(libc::ESRCH);
    for entry in std::fs::read_dir(top).into_iter().flatten().flatten() {
        let name = entry.file_name();
        let digits = name.to_str().and_then(|n| n.strip_prefix(PARENT)).filter(|p| !p.starts_with('0') && p.bytes().all(|b| b.is_ascii_digit()));
        let Some(pid) = digits.and_then(|p| p.parse::<i32>().ok()) else { continue };
        let dir = entry.path();
        if own_directory(&dir) && old(&dir) && gone(pid) {
            let _ = std::fs::remove_dir_all(&dir);
        }
    }
}

#[cfg(not(unix))]
fn sweep(_: &Path) {}

impl std::ops::Deref for Scratch {
    type Target = Path;
    fn deref(&self) -> &Path {
        &self.0
    }
}

impl AsRef<Path> for Scratch {
    fn as_ref(&self) -> &Path {
        &self.0
    }
}

impl AsRef<std::ffi::OsStr> for Scratch {
    fn as_ref(&self) -> &std::ffi::OsStr {
        self.0.as_os_str()
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        if std::fs::symlink_metadata(&self.0).is_ok_and(|m| m.is_dir()) {
            let _ = std::fs::remove_dir_all(&self.0);
        } else {
            let _ = std::fs::remove_file(&self.0);
        }
        let mut live = LIVE.lock().unwrap_or_else(|e| e.into_inner());
        *live -= 1;
        if *live == 0 {
            let _ = std::fs::remove_dir(parent());
        }
    }
}
