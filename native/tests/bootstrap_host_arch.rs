// spec: installer/SPEC.md §The gate binary — the POSIX bootstrap's Darwin architecture read, driven end
// to end over a scratch package whose roster carries the arm64 triple and retires the x86_64 one, with
// `uname` and `sysctl` stubbed ahead of PATH, so no Mac is needed
#![cfg(unix)]

mod common;

use std::path::PathBuf;

const RETIRED: &str = "maps to x86_64-apple-darwin, which this release no longer publishes; 1.2.3 was the last release that carried it";

// spec: delegation-kit/SPEC.md §The turn-end liveness hook — every file the case spawns is written by
// this child, so no sibling test's fork holds its write descriptor into the spawn as ETXTBSY
const BUILD: &str = r##"set -eu
dir="$1" bootstrap="$2" sysctl="$3"
art="$dir/pkg/payload/artifact" arm="$dir/pkg/payload/artifact/aarch64-apple-darwin"
mkdir -p "$dir/pkg/bin" "$arm" "$dir/stubs"
cp "$bootstrap" "$dir/pkg/bin/checkwright.sh"
printf 'aarch64-apple-darwin\n# retired: x86_64-apple-darwin 1.2.3\n' > "$art/targets.list"
printf '%s\n' '#!/bin/sh' 'printf "ran %s\n" "$*"' > "$arm/gate"
if command -v sha256sum >/dev/null 2>&1; then sum=sha256sum; else sum='shasum -a 256'; fi
(cd "$arm" && $sum gate > gate.sha256)
printf '%s\n' '#!/bin/sh' 'case "$1" in -s) echo "$STUB_OS" ;; -m) echo "$STUB_ARCH" ;; esac' > "$dir/stubs/uname"
printf '%s\n' '#!/bin/sh' '[ "$*" = "-n hw.optional.arm64" ] || exit 9' "$sysctl" > "$dir/stubs/sysctl"
chmod 755 "$arm/gate" "$dir/stubs/uname" "$dir/stubs/sysctl"
"##;

const ARM64: &str = "echo 1";
const ZERO: &str = "echo 0";
const NO_KEY: &str = "echo \"sysctl: unknown oid 'hw.optional.arm64'\" >&2; exit 1";
const NO_PROGRAM: &str = "exit 127";

struct Dir(PathBuf);

impl Drop for Dir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn bootstrap(case: &str, os: &str, arch: &str, sysctl: &str) -> (Option<i32>, String, String) {
    let dir = Dir(std::env::temp_dir().join(format!("checkwright-host-arch-{}-{}", std::process::id(), case)));
    let source = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../installer/bin/checkwright.sh");
    let built = common::command("sh").arg("-c").arg(BUILD).arg("sh").arg(&dir.0).arg(&source).arg(sysctl).output().expect("sh did not spawn");
    assert!(built.status.success(), "the package was not built: {}", String::from_utf8_lossy(&built.stderr));
    let path = std::env::join_paths(
        std::iter::once(dir.0.join("stubs")).chain(std::env::split_paths(&std::env::var_os("PATH").unwrap_or_default())),
    )
    .expect("the stubbed PATH cannot be joined");
    let out = common::scrubbed("sh")
        .arg(dir.0.join("pkg/bin/checkwright.sh"))
        .args(["doctor", "a b"])
        .env("PATH", path)
        .env("STUB_OS", os)
        .env("STUB_ARCH", arch)
        .output()
        .expect("the bootstrap did not spawn");
    (
        out.status.code(),
        String::from_utf8_lossy(&out.stdout).into_owned(),
        String::from_utf8_lossy(&out.stderr).into_owned(),
    )
}

// spec: installer/SPEC.md §The gate binary — a shell translated by Rosetta answers x86_64 on hardware
// whose key reads 1, and takes the arm64 artifact a native shell takes
#[test]
fn a_translated_shell_on_apple_silicon_runs_the_arm64_artifact() {
    for (case, arch, sysctl) in [("translated", "x86_64", ARM64), ("native", "arm64", NO_PROGRAM)] {
        let (code, out, err) = bootstrap(case, "Darwin", arch, sysctl);
        assert_eq!((code, out.as_str(), err.as_str()), (Some(0), "ran --doctor a b\n", ""), "{}", case);
    }
}

// spec: installer/SPEC.md §Selection — the retired-platform refusal still meets an Intel Mac, whatever
// shape the key's absence takes, and sysctl's own words reach no one
#[test]
fn an_intel_mac_still_meets_the_retired_refusal() {
    for (case, sysctl) in [("no-key", NO_KEY), ("zero", ZERO), ("no-program", NO_PROGRAM)] {
        let (code, out, err) = bootstrap(case, "Darwin", "x86_64", sysctl);
        assert_eq!((code, out.as_str()), (Some(2), ""), "{}: {}", case, err);
        assert!(err.contains("detected as Darwin/x86_64") && err.contains(RETIRED), "{}: {}", case, err);
        assert!(err.contains("set CHECKWRIGHT_VERSION to 1.2.3"), "{}: {}", case, err);
        assert!(!err.contains("sysctl"), "{}: the key read's own error leaked: {}", case, err);
    }
}

// spec: installer/SPEC.md §The gate binary — the key is asked on Darwin alone
#[test]
fn the_key_moves_no_other_platform() {
    let (code, _, err) = bootstrap("linux", "Linux", "x86_64", ARM64);
    assert_eq!(code, Some(2), "{}", err);
    assert!(err.contains("detected as Linux/x86_64, maps to no target"), "{}", err);
}
