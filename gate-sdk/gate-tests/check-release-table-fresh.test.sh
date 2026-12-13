#!/usr/bin/env bash
# Behavioral test of check-release-table-fresh: the empty-knob reads the one good/bad
# pair cannot hold, since each case passes both positionals. With either knob empty
# and no positional the gate prints a not-applicable clean line naming that knob
# (gate-sdk/SPEC.md §check-release-table-fresh).
#
# Run by the --run-gate-tests arm (any <tests-dir>/*.test.sh; must exit 0).
set -uo pipefail
source "$(dirname "${BASH_SOURCE[0]}")/../../gate-sdk/lib/test-hermetic.sh"

DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"   # gate-sdk/, whose checks/ declares the member

fails=0
tmp="$(mktemp -d)"
trap 'rm -rf "$tmp"' EXIT

out="$(cd "$tmp" && gate_run check-release-table-fresh "$DIR/checks" 2>&1)"; rc=$?
if [[ "$rc" -ne 0 ]] || ! grep -qF "RELEASE-TABLE-FRESH: clean (not applicable: GATE_SDK_RELEASE_POSTS_DIR is empty" <<<"$out"; then
    echo "  FAIL [posts-knob-empty]: want exit 0 and the not-applicable line, got $rc -- $out"; fails=$((fails + 1))
fi

mkdir -p "$tmp/posts"
out="$(cd "$tmp" && gate_run check-release-table-fresh "$DIR/checks" posts 2>&1)"; rc=$?
if [[ "$rc" -ne 0 ]] || ! grep -qF "RELEASE-TABLE-FRESH: clean (not applicable: GATE_SDK_RELEASES_PAGE is empty" <<<"$out"; then
    echo "  FAIL [page-knob-empty]: want exit 0 and the not-applicable line, got $rc -- $out"; fails=$((fails + 1))
fi

if [[ "$fails" -gt 0 ]]; then
    echo "check-release-table-fresh.test.sh: $fails case(s) failed"
    exit 1
fi
echo "check-release-table-fresh.test.sh: clean (an empty posts knob and an empty page knob each read not applicable, naming the knob; 2 cases)"
exit 0
