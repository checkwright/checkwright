// spec: installer/SPEC.md §The dependency boundary — the served installer's refusal where `gh` holds a
// token and cannot verify the file: stubs stand for the download, the digest tool and `gh`
#![cfg(unix)]

mod common;

use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::process::Stdio;

const SAID: &str = "gh could not verify the build attestation of ";

fn docs(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join("docs").join(name)
}

fn program(dir: &Path, name: &str, body: &str) {
    let out = common::command("sh")
        .args(["-c", "printf '#!/bin/sh\\n%s\\n' \"$1\" > \"$2\" && chmod 755 \"$2\"", "sh", body])
        .arg(dir.join(name))
        .output()
        .expect("sh did not spawn");
    assert!(out.status.success(), "the stub was not written");
}

#[test]
fn a_gh_that_cannot_verify_refuses_and_is_named_as_the_cause() {
    let dir = common::scratch::temp(format!("checkwright-served-install-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let (stubs, home) = (dir.join("stubs"), dir.join("home"));
    for d in [&stubs, &home] {
        std::fs::create_dir_all(d).expect("the scratch tree");
    }
    program(&stubs, "curl", "echo served > \"$2\"");
    program(&stubs, "sha256sum", "exit 0");
    program(&stubs, "tar", "echo unpacked >&2; exit 1");
    program(&stubs, "gh", "case \"$*\" in *--help | 'auth token'*) exit 0 ;; esac\necho 'HTTP 403: rate limited' >&2\nexit 1");
    let mut path = OsString::from(&stubs);
    path.push(":");
    path.push(std::env::var_os("PATH").unwrap_or_default());
    let mut c = common::scrubbed("sh");
    c.arg(docs("install.sh")).current_dir(&home).stdin(Stdio::null());
    c.env("HOME", &home).env("TMPDIR", &*dir).env("PATH", path).env("CHECKWRIGHT_VERSION", "99.0.0");
    let out = c.output().expect("sh did not spawn");
    let err = String::from_utf8_lossy(&out.stderr).into_owned();
    assert_eq!(out.status.code(), Some(2), "{}", err);
    let at = |needle: &str| err.find(needle).unwrap_or_else(|| panic!("no '{}' in: {}", needle, err));
    assert!(at("HTTP 403: rate limited") < at(SAID), "gh's own message is not above the refusal: {}", err);
    assert!(err.contains("checkwright install: verify failed: ") && !err.contains("carries no build attestation"), "{}", err);
    assert!(!err.contains("unpacked"), "an unverified file was unpacked: {}", err);
}

#[test]
fn both_served_installers_name_the_same_cause() {
    for name in ["install.sh", "install.ps1"] {
        let text = std::fs::read_to_string(docs(name)).expect("the served installer");
        assert!(text.contains(SAID) && !text.contains("carries no build attestation"), "{}", name);
    }
}
