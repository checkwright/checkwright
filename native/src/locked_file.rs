// spec: gate-sdk/SPEC.md §Output contract — the unreached file a unit or integration test locks: one
// file made unreadable for the run, `None` from `lock` where this account reads it anyway, the reason
// on a SKIP line; std-only, so the integration crate includes this file by path
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};

pub struct Locked {
    path: PathBuf,
    mode: u32,
}

impl Locked {
    pub fn lock(path: &Path, case: &str) -> Option<Locked> {
        let mode = match std::fs::metadata(path) {
            Ok(m) => m.permissions().mode() & 0o777,
            Err(e) => panic!("cannot stat the file to lock for {}: {}", case, e),
        };
        let held = Locked { path: path.to_path_buf(), mode };
        std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o000)).expect("cannot lock the file");
        if std::fs::read(path).is_ok() {
            eprintln!("SKIP: this account reads past a file's permissions, so no file is unreached — the case of {} does not run", case);
            return None;
        }
        Some(held)
    }
}

impl Drop for Locked {
    fn drop(&mut self) {
        let _ = std::fs::set_permissions(&self.path, std::fs::Permissions::from_mode(self.mode));
    }
}
