#![cfg(test)]
// spec: gate-sdk/SPEC.md §check-crate-arms — a test's scratch path under its process's own parent in
// the system temp dir, removed when the guard drops, a failing test's included, and a killed run's
// parent removed by a later run
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

const PARENT: &str = "checkwright-crate-test.";

// spec: gate-sdk/SPEC.md §check-crate-arms — the guards alive, the parent they share while it stands,
// and the temp dir its first guard read and swept
struct Live {
    guards: usize,
    dir: Option<PathBuf>,
    top: Option<PathBuf>,
}

static LIVE: Mutex<Live> = Mutex::new(Live { guards: 0, dir: None, top: None });

pub struct Scratch(PathBuf);

pub fn temp(name: impl AsRef<Path>) -> Scratch {
    Scratch(enter().join(name))
}

// spec: gate-sdk/SPEC.md §Porting to Rust does not retire dialect exposure — the same guard for a
// test whose path the caller's speller joins rather than `Path::join`
pub fn temp_spelled(speller: fn(&Path, &str) -> PathBuf, name: &str) -> Scratch {
    Scratch(speller(&enter(), name))
}

// spec: guard-kit/SPEC.md §Testing — a second spelling of the directory `dir` that no text compare
// matches to the first: a link to it, and on Windows its short name, or its capitals on a volume that
// keeps no short names
#[cfg(unix)]
pub fn respelled(dir: &Path) -> String {
    let alias = dir.with_file_name("respelled");
    std::os::unix::fs::symlink(dir, &alias).expect("a link to the directory");
    alias.display().to_string()
}

#[cfg(windows)]
pub fn respelled(dir: &Path) -> String {
    #[link(name = "kernel32")]
    extern "system" {
        fn GetShortPathNameW(long: *const u16, short: *mut u16, length: u32) -> u32;
    }
    let long = dir.display().to_string().replace('/', "\\");
    let wide: Vec<u16> = long.encode_utf16().chain([0]).collect();
    let mut room = [0u16; 1024];
    let n = unsafe { GetShortPathNameW(wide.as_ptr(), room.as_mut_ptr(), room.len() as u32) } as usize;
    let short = String::from_utf16_lossy(room.get(..n).unwrap_or_default());
    if n == 0 || short == long { long.to_uppercase() } else { short }
}

// spec: guard-kit/SPEC.md §Testing — a drive's directory through the share Windows keeps on that drive;
// none off Windows. A share this host does not open is said past the harness's capture, which hides a
// passing test's output
pub fn shared(dir: &str) -> Option<String> {
    let (drive, rest) = dir.split_once(":/")?;
    let at = format!("//localhost/{}$/{}", drive, rest);
    if let Err(e) = std::fs::read_dir(&at) {
        let _ = writeln!(std::io::stderr(), "\nSKIP: {} does not open ({}) — no directory on a share was asked for", at, e);
        return None;
    }
    Some(at)
}

// spec: gate-sdk/SPEC.md §check-crate-arms — the parent stands while a guard lives, under one lock
// with the count, so no drop removes it between another test's path and its first write
fn enter() -> PathBuf {
    let mut live = LIVE.lock().unwrap_or_else(|e| e.into_inner());
    let dir = match live.dir.take() {
        Some(dir) => dir,
        None => {
            let top = live.top.get_or_insert_with(|| {
                let top = std::env::temp_dir();
                sweep(&top);
                top
            });
            parent(top)
        }
    };
    live.dir = Some(dir.clone());
    live.guards += 1;
    dir
}

// spec: gate-sdk/SPEC.md §check-crate-arms — a directory this process made and no other: a taken name
// may be a live run's from another process namespace, so it goes only once an hour unmoved, and until
// then the next name is tried
fn parent(top: &Path) -> PathBuf {
    let own = format!("{}{}", PARENT, std::process::id());
    let mut taken = 0u32;
    loop {
        let dir = top.join(if taken == 0 { own.clone() } else { format!("{}.{}", own, taken) });
        if own_directory(&dir) && old(&dir) {
            let _ = std::fs::remove_dir_all(&dir);
        }
        #[cfg(unix)]
        let made = std::os::unix::fs::DirBuilderExt::mode(&mut std::fs::DirBuilder::new(), 0o700).create(&dir);
        #[cfg(not(unix))]
        let made = std::fs::create_dir(&dir);
        match made {
            Ok(()) => return dir,
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => taken += 1,
            Err(e) => panic!("cannot make {}, so the tests write nothing there: {}", dir.display(), e),
        }
    }
}

fn old(dir: &Path) -> bool {
    let moved = std::fs::symlink_metadata(dir).and_then(|m| m.modified()).ok().and_then(|t| t.elapsed().ok());
    moved.is_some_and(|age| age > std::time::Duration::from_secs(3600))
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
    let number = |s: &str| !s.is_empty() && !s.starts_with('0') && s.bytes().all(|b| b.is_ascii_digit());
    let gone = |pid: i32| unsafe { libc::kill(pid, 0) } != 0 && std::io::Error::last_os_error().raw_os_error() == Some(libc::ESRCH);
    for entry in std::fs::read_dir(top).into_iter().flatten().flatten() {
        let name = entry.file_name();
        let Some(rest) = name.to_str().and_then(|n| n.strip_prefix(PARENT)) else { continue };
        let (pid, taken) = rest.split_once('.').unwrap_or((rest, "1"));
        let Some(pid) = Some(pid).filter(|p| number(p) && number(taken)).and_then(|p| p.parse::<i32>().ok()) else { continue };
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
        live.guards -= 1;
        if live.guards == 0 {
            let _ = live.dir.as_deref().map(std::fs::remove_dir);
            live.dir = live.dir.take().filter(|d| own_directory(d));
        }
    }
}
