// spec: delegation-kit/SPEC.md §The foreign-vendor run — **A named commit supplies no program** for a
// word that is a name, which only a process holding its own `PATH` can show, so the binary is driven

mod common;

use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::process::Stdio;

const BIN: &str = env!("CARGO_BIN_EXE_checkwright-gates");

struct Scratch(common::scratch::Scratch);

fn git(dir: &Path, args: &[&str]) {
    let ok = common::without_git_env("git").args(args).current_dir(dir).status().is_ok_and(|s| s.success());
    assert!(ok, "git {:?} failed in {}", args, dir.display());
}

impl Scratch {
    // spec: delegation-kit/SPEC.md §Testing — a source repository whose `HEAD` holds no program and
    // whose `reviewed` branch holds one of each name, at its root and under `tools`
    fn new(case: &str) -> Scratch {
        let dir = common::scratch::temp(format!("checkwright-foreign-commit-{}-{}", std::process::id(), case));
        let _ = std::fs::remove_dir_all(&dir);
        let src = dir.join("src");
        std::fs::create_dir_all(src.join("scripts")).expect("the source repository");
        std::fs::write(dir.join("prompt.md"), "audit the tree\n").expect("the prompt");
        common::git_init(&src);
        std::fs::write(src.join("a.txt"), "one\n").expect("a tracked file");
        let commit = |what: &str| {
            git(&src, &["add", "-A"]);
            git(&src, &["-c", "user.name=t", "-c", "user.email=t@example.invalid", "commit", "-q", "-m", what]);
        };
        commit("seed");
        git(&src, &["checkout", "-q", "-b", "reviewed"]);
        std::fs::create_dir_all(src.join("tools")).expect("the program directory");
        for name in ["git", "stub-adapter", "tools/git", "tools/stub-adapter"] {
            std::fs::write(src.join(name), "#!/bin/sh\necho reviewed\n").expect("a program");
            git(&src, &["add", name]);
            git(&src, &["update-index", "--chmod=+x", name]);
        }
        commit("programs");
        git(&src, &["checkout", "-q", "-"]);
        Scratch(dir)
    }

    // spec: gate-sdk/SPEC.md §lib/test-hermetic.sh — the run reads no knob or git setting of the
    // invoking environment, and its `PATH` is the test's own; the usage producer leaves a mark
    fn run(&self, adapter: &str, path: &[PathBuf]) -> (Option<i32>, String) {
        let src = self.0.join("src");
        let mark = self.0.join("mark").display().to_string();
        let knobs = [
            format!("DELEGATION_KIT_FOREIGN_ADAPTERS[] = ad={}", adapter),
            "DELEGATION_KIT_FOREIGN_ADAPTERS[] = ad=hash-object".to_string(),
            "DELEGATION_KIT_FOREIGN_ADAPTERS[] = ad=--stdin".to_string(),
            format!("DELEGATION_KIT_FOREIGN_USAGE[] = ad={}", self.0.join("usage.txt").display()),
            "DELEGATION_KIT_FOREIGN_USAGE_CMD[] = ad=git".to_string(),
            "DELEGATION_KIT_FOREIGN_USAGE_CMD[] = ad=init".to_string(),
            "DELEGATION_KIT_FOREIGN_USAGE_CMD[] = ad=-q".to_string(),
            format!("DELEGATION_KIT_FOREIGN_USAGE_CMD[] = ad={}", mark),
        ];
        std::fs::write(src.join("scripts/delegation-config.knobs"), knobs.join("\n") + "\n").expect("the consumer knob file");
        let path: OsString = std::env::join_paths(path).expect("a PATH");
        let out = common::scrubbed(BIN)
            .args(["--foreign-run", "ad", &self.0.join("prompt.md").display().to_string(), "--key", "k", "--commit", "reviewed"])
            .current_dir(&src)
            .stdin(Stdio::null())
            .env("GIT_CEILING_DIRECTORIES", &self.0)
            .env("GATE_SDK_TMP_DIR", src.join(".tmp"))
            .env("DELEGATION_KIT_FOREIGN_TIMEOUT", "60")
            .env("PATH", path)
            .output()
            .expect("cannot run the binary under test");
        (out.status.code(), format!("{}{}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr)))
    }

    fn marked(&self) -> bool {
        self.0.join("mark").exists()
    }
}

fn host_path() -> Vec<PathBuf> {
    let path = std::env::var_os("PATH").expect("a PATH");
    std::env::split_paths(&path).filter(|d| d.has_root()).collect()
}

// spec: delegation-kit/SPEC.md §Testing — a name behind a relative or an empty entry fails with
// neither the producer nor the adapter run, though only the reviewed commit holds its file
#[test]
fn a_name_behind_a_relative_entry_fails_unread() {
    let s = Scratch::new("behind");
    for (loose, adapter) in [("tools", "git"), ("", "git"), ("tools", "stub-adapter"), ("", "stub-adapter")] {
        let mut path = vec![PathBuf::from(loose)];
        path.extend(host_path());
        let (code, out) = s.run(adapter, &path);
        assert_eq!(code, Some(2), "{:?} {}: {}", loose, adapter, out);
        assert!(out.contains(" budget=- exit=- ") && out.contains(&format!(" commit=- -> FAILED (program: DELEGATION_KIT_FOREIGN_ADAPTERS names '{}'", adapter)), "{}", out);
        assert!(out.contains(&format!("in the PATH entry '{}'", loose)), "{}", out);
        assert!(!s.marked() && !s.0.join("src/.tmp").exists(), "{:?} {} went past the check", loose, adapter);
    }
    let mut path = host_path();
    path.push(PathBuf::from("tools"));
    let (code, out) = s.run("stub-adapter", &path);
    assert!(code == Some(2) && out.contains("FAILED (program: "), "a name no absolute entry holds: {}", out);
}

// spec: delegation-kit/SPEC.md §Testing — a name an absolute entry supplies ahead of a relative one
// runs, and it is that entry's program
#[test]
fn a_name_an_absolute_entry_supplies_first_runs() {
    let s = Scratch::new("ahead");
    let mut path = host_path();
    path.extend([PathBuf::from("tools"), PathBuf::from("")]);
    let (code, out) = s.run("git", &path);
    assert!(code == Some(0) && out.contains(" exit=0 ") && out.contains(" -> OK"), "{}", out);
    assert!(s.marked(), "the producer ran: {}", out);
    let report = std::fs::read_to_string(s.0.join("src/.tmp/foreign/k/report.txt")).expect("the report");
    assert!(!report.contains("reviewed") && report.trim().len() >= 40, "{}", report);
}
