#!/usr/bin/env bash
# Behavioral test of check-path-dialect: the absent crate half and the file the code view cannot
# read, which the good/bad pair cannot hold, since each case carries its own native/src and the
# second exits 3. With GATE_SDK_NATIVE_SRC naming
# no directory the clean line names the knob and the path, whether or not a shell file was
# read (gate-sdk/SPEC.md §check-path-dialect).
#
# Run by the --run-gate-tests arm (any <tests-dir>/*.test.sh; must exit 0).
set -uo pipefail
source "$(dirname "${BASH_SOURCE[0]}")/../../gate-sdk/lib/test-hermetic.sh"

DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"   # gate-sdk/, whose checks/ declares the member

fails=0
tmp="$(mktemp -d)"
trap 'rm -rf "$tmp"' EXIT
git -C "$tmp" init -q

out="$(cd "$tmp" && gate_run check-path-dialect "$DIR/checks" 2>&1)"; rc=$?
if [[ "$rc" -ne 0 ]] || ! grep -qF "PATH-DIALECT: clean (not applicable: no shell or Rust file in the corpus — 0 producer(s) to read; GATE_SDK_NATIVE_SRC names no directory (native/src))" <<<"$out"; then
    echo "  FAIL [no-corpus]: want exit 0 and the not-applicable line naming the knob, got $rc -- $out"; fails=$((fails + 1))
fi

printf '#!/usr/bin/env bash\necho hi\n' >"$tmp/a.sh"
git -C "$tmp" add a.sh
out="$(cd "$tmp" && gate_run check-path-dialect "$DIR/checks" 2>&1)"; rc=$?
if [[ "$rc" -ne 0 ]] || ! grep -qF "PATH-DIALECT: clean (1 shell file(s), 0 Rust file(s) scanned — the crate half read nothing: GATE_SDK_NATIVE_SRC names no directory (native/src); " <<<"$out"; then
    echo "  FAIL [shell-only]: want exit 0 and the clean line naming the unread crate half, got $rc -- $out"; fails=$((fails + 1))
fi

mkdir -p "$tmp/native/src"
printf 'fn held() {\n    let s = "open;\n}\n' >"$tmp/native/src/open.rs"
out="$(cd "$tmp" && gate_run check-path-dialect "$DIR/checks" 2>&1)"; rc=$?
if [[ "$rc" -ne 3 ]] || ! grep -qF "native/src/open.rs:2: [LINT-PARSE] unparseable span" <<<"$out"; then
    echo "  FAIL [unparseable]: want exit 3 and the file's own line, got $rc -- $out"; fails=$((fails + 1))
fi

if [[ "$fails" -gt 0 ]]; then
    echo "check-path-dialect.test.sh: $fails case(s) failed"
    exit 1
fi
echo "check-path-dialect.test.sh: clean (an absent crate directory is named on the not-applicable line and on a shell-only pass, and an unterminated literal refuses the run; 3 cases)"
exit 0
