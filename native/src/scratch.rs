#![cfg(test)]
// spec: gate-sdk/SPEC.md §check-crate-arms — a test's scratch path under the system temp dir, and
// whatever the test left at it removed when the guard drops, a failing test's included
use std::path::{Path, PathBuf};

pub struct Scratch(PathBuf);

pub fn temp(name: impl AsRef<Path>) -> Scratch {
    Scratch(std::env::temp_dir().join(name))
}

// spec: gate-sdk/SPEC.md §Porting to Rust does not retire dialect exposure — the same guard for a
// test whose path the caller's speller joins rather than `Path::join`
pub fn temp_spelled(speller: fn(&Path, &str) -> PathBuf, name: &str) -> Scratch {
    Scratch(speller(&std::env::temp_dir(), name))
}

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
    }
}
