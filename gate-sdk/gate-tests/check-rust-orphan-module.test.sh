#!/usr/bin/env bash
# Behavioral test of check-rust-orphan-module's exit-3 inputs and refusals, which a good/+bad/ pair
# cannot hold: a pair case exits 0 or 1. Each case runs in a sandbox repository.
#
# Run by the --run-gate-tests arm (any <tests-dir>/*.test.sh; must exit 0).
set -uo pipefail
source "$(dirname "${BASH_SOURCE[0]}")/../../gate-sdk/lib/test-hermetic.sh"

DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"   # gate-sdk/
CHECKS="$DIR/checks"
SANDBOX="$(mktemp -d)"
trap 'rm -rf "$SANDBOX"' EXIT

fails=0
cases=0

expect() {  # expect <label> <want-rc> <substring> <got-rc> <output>
    cases=$((cases + 1))
    if [[ "$4" -ne "$2" ]]; then
        echo "  FAIL [$1]: want exit $2, got $4 -- $5"; fails=$((fails + 1))
    elif ! grep -qF -- "$3" <<<"$5"; then
        echo "  FAIL [$1]: exit $2 but output lacks '$3': $5"; fails=$((fails + 1))
    fi
}

repo="$SANDBOX/repo"
mkdir -p "$repo/src"
git -C "$repo" init -q
printf '[package]\nname = "t"\n' > "$repo/Cargo.toml"
printf 'mod a;\n' > "$repo/src/lib.rs"
printf 'pub fn a() {}\n' > "$repo/src/a.rs"
git -C "$repo" add -A

guard() {  # guard [gate args…] — the gate in the sandbox over the whole tree
    ( cd "$repo" && gate_env GATE_SDK_RUST_ORPHAN_PATHS=. && gate_run check-rust-orphan-module "$CHECKS" "$@" 2>&1 )
}

# --- the paths knob empty: clean, not applicable; armed: clean; an operand: refused at 2.
out="$( cd "$repo" && gate_run check-rust-orphan-module "$CHECKS" 2>&1 )"; rc=$?
expect not-applicable 0 'not applicable: no Rust path configured' "$rc" "$out"
out="$(guard)"; rc=$?
expect clean 0 'clean (2 Rust file(s) reached across 1 crate(s))' "$rc" "$out"
out="$(guard src/lib.rs)"; rc=$?
expect usage 2 'takes no arguments' "$rc" "$out"

# --- a reached file that does not parse is a [LINT-PARSE] record at 3.
printf 'pub fn a() {\n    let s = r#"open";\n}\n' > "$repo/src/a.rs"
out="$(guard)"; rc=$?
expect reached-unparseable 3 'src/a.rs:2: [LINT-PARSE] unparseable span' "$rc" "$out"
printf 'pub fn a() {}\n' > "$repo/src/a.rs"

# --- a corpus file that is not UTF-8 is exit 3.
printf 'pub fn a() {}\n// \xff\n' > "$repo/src/a.rs"
out="$(guard)"; rc=$?
expect not-utf8 3 'src/a.rs is not UTF-8' "$rc" "$out"
printf 'pub fn a() {}\n' > "$repo/src/a.rs"

# --- a target key the line reader cannot see refuses at 3 naming the line.
printf 'bin = [{ name = "x", path = "src/x.rs" }]\n[package]\nname = "t"\n' > "$repo/Cargo.toml"
out="$(guard)"; rc=$?
expect inline-target-array 3 'Cargo.toml:1:' "$rc" "$out"
printf 'lib.path = "src/lib.rs"\n[package]\nname = "t"\n' > "$repo/Cargo.toml"
out="$(guard)"; rc=$?
expect dotted-key 3 'Cargo.toml:1:' "$rc" "$out"
printf '[package]\nname = "t"\n[lib]\npath = """\nsrc/lib.rs"""\n' > "$repo/Cargo.toml"
out="$(guard)"; rc=$?
expect multi-line-string 3 'Cargo.toml:4:' "$rc" "$out"
printf 'package.name = "t"\n' > "$repo/Cargo.toml"
out="$(guard)"; rc=$?
expect dotted-root-package 3 'Cargo.toml:1:' "$rc" "$out"

if [[ "$fails" -gt 0 ]]; then
    echo "check-rust-orphan-module.test.sh: $fails case(s) failed"
    exit 1
fi
echo "check-rust-orphan-module.test.sh: clean (the exit-3 inputs and the refusals — $cases cases)"
exit 0
