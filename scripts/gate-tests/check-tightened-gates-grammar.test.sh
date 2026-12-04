#!/usr/bin/env bash
# Behavioral test of check-tightened-gates-grammar: a release-section roster with no
# gates role, which the one good/bad pair cannot hold since each case runs under the
# repo's roster. Over the reject case's tree such a roster reads no note yet still
# reads the declaration surface's other sections, so its unreadable behavior bullet
# reds and its gates bullet, a section the roster no longer names, is not read.
#
# Run by the --run-gate-tests arm (any <tests-dir>/*.test.sh; must exit 0).
set -uo pipefail
source "$(dirname "${BASH_SOURCE[0]}")/../../gate-sdk/lib/test-hermetic.sh"

DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"   # scripts/, the gates dir declaring the member
CASE="$DIR/gate-tests/check-tightened-gates-grammar/bad"

fails=0
tmp="$(mktemp -d)"
trap 'rm -rf "$tmp"' EXIT

roster() {
    printf '%s\n' "$@" >"$tmp/gate-sdk-config.knobs"
    out="$( cd "$CASE" && gate_env GATE_SDK_KNOB_FILE="$tmp/gate-sdk-config.knobs" && gate_run check-tightened-gates-grammar "$DIR" posts release-declarations.md 2>&1 )"; rc=$?
}

roster 'GATE_SDK_RELEASE_SECTIONS[] = behavior: Behavior changes'
if [[ "$rc" -ne 1 ]]; then
    echo "  FAIL [behavior-only]: want exit 1 on the surface's unreadable behavior bullet, got $rc -- $out"; fails=$((fails + 1))
elif ! grep -qF "'Behavior changes' bullet's lead token is unreadable" <<<"$out"; then
    echo "  FAIL [behavior-only]: exit 1 but the behavior bullet is not named: $out"; fails=$((fails + 1))
elif grep -qF "New and tightened gates" <<<"$out"; then
    echo "  FAIL [behavior-only]: a section the roster does not name was read: $out"; fails=$((fails + 1))
fi

roster 'GATE_SDK_RELEASE_SECTIONS[] = platforms: Platforms'
if [[ "$rc" -ne 0 ]]; then
    echo "  FAIL [platforms-only]: want exit 0 with no section read, got $rc -- $out"; fails=$((fails + 1))
elif ! grep -qF "no release note read: the release-section roster carries no gates role" <<<"$out"; then
    echo "  FAIL [platforms-only]: exit 0 but the clean line does not say no note was read: $out"; fails=$((fails + 1))
fi

if [[ "$fails" -gt 0 ]]; then
    echo "check-tightened-gates-grammar.test.sh: $fails case(s) failed"
    exit 1
fi
echo "check-tightened-gates-grammar.test.sh: clean (a behavior-only roster reads the surface's behavior section and reds on it, and a roster with no section the surface carries passes reading no note; 2 cases)"
exit 0
