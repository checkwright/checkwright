#!/usr/bin/env bash
# Behavioral test of check-install-pin — the newest-tag read of invariant B, which
# the good/bad pair skips by passing the version as an argument so that it stays
# stable against this repository's own tags. The sandbox is the good fixture, whose
# scripts pin 0.21.0, in a repository of its own.
#
# Run by the --run-gate-tests arm (any <tests-dir>/*.test.sh; must exit 0).
set -uo pipefail
source "$(dirname "${BASH_SOURCE[0]}")/../../gate-sdk/lib/test-hermetic.sh"

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
GATES_DIR="$ROOT/scripts"

fails=0
tmp="$(mktemp -d)"
trap 'rm -rf "$tmp"' EXIT

# $1=dir, then one `<tag>=<creator date>` per tag
write_case() {
    local dir="$1" tag
    shift
    mkdir -p "$dir"
    cp "$ROOT"/scripts/gate-tests/check-install-pin/good/{install.sh,install.ps1,install.md,pinned-SPEC.md} "$dir/"
    git -C "$dir" init -q 2>/dev/null
    git -C "$dir" config user.email t@example.invalid
    git -C "$dir" config user.name t
    git -C "$dir" add -A
    git -C "$dir" commit -qm seed
    for tag in "$@"; do
        GIT_COMMITTER_DATE="${tag#*=}T00:00:00Z" git -C "$dir" tag -a "${tag%%=*}" -m "${tag%%=*}"
    done
}

# $1=label $2=dir $3=want-rc $4=want-substring
check_case() {
    local out rc
    out="$(cd "$2" && gate_run check-install-pin "$GATES_DIR" install.sh install.ps1 install.md pinned-SPEC.md 2>&1)"; rc=$?
    if [[ "$rc" -ne "$3" ]]; then
        echo "  FAIL [$1]: want exit $3, got $rc -- $out"; fails=$((fails + 1)); return
    fi
    if ! grep -qF -- "$4" <<<"$out"; then
        echo "  FAIL [$1]: exit $rc OK but output lacks '$4': $out"; fails=$((fails + 1))
    fi
}

# No tags at all: B is dormant, the other invariants still assert, and the clean
# line says so rather than letting dormancy read as verification.
write_case "$tmp/notags"
check_case "no-tags-B-dormant" "$tmp/notags" 0 "invariant B dormant"

# A newer tag than the pin: the default path resolves it and B asserts for real.
write_case "$tmp/tagged" v0.22.0=2026-01-01
check_case "newest-tag-read-red" "$tmp/tagged" 1 "invariant B: install.sh pins 0.21.0, and the newest release is v0.22.0"

# Newest is by creator date: here every order by name or version, and the oldest
# date, answer another tag.
write_case "$tmp/dated" v0.30.0=2026-01-01 v0.21.0=2026-03-01 v0.3.0=2026-02-01
check_case "newest-by-creator-date" "$tmp/dated" 0 "the newest release v0.21.0"

if [[ "$fails" -gt 0 ]]; then
    echo "check-install-pin.test: $fails assertion(s) failed"
    exit 1
fi
echo "check-install-pin.test: ok (with no version given, the newest tag by creator date is what the pins are held to, a pin behind it is red, and a repository with no tag reports the comparison dormant)"
exit 0
