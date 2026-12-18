#!/usr/bin/env bash
# Behavioral test of check-enforcement-fresh — the refusal the one good/bad pair
# cannot hold, since a case dir's rejection arm is exit 1 and a refusal is exit 2:
# a page that lacks the emitter's generated line is the adopter's own, so the gate
# refuses it naming the page and GATE_SDK_ENFORCEMENT_FILE and never prints the
# regeneration that would overwrite it (gate-sdk/SPEC.md §check-enforcement-fresh).
#
# Run by the --run-gate-tests arm (any <tests-dir>/*.test.sh; must exit 0).
set -uo pipefail
source "$(dirname "${BASH_SOURCE[0]}")/../../gate-sdk/lib/test-hermetic.sh"

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
GATES_DIR="$ROOT/gate-sdk/checks"

fails=0
tmp="$(mktemp -d)"
trap 'rm -rf "$tmp"' EXIT

printf '# Our enforcement policy\n\nHand-written by the adopter.\n' >"$tmp/enforcement.md"
printf '# Enforcement map\n' >"$tmp/emit.txt"
out="$(cd "$tmp" && gate_run check-enforcement-fresh "$GATES_DIR" enforcement.md emit.txt 2>&1)"; rc=$?
[[ "$rc" -eq 2 ]] || { echo "FAIL [foreign-page]: expected exit 2, got $rc"; fails=$((fails + 1)); }
grep -qF 'enforcement.md carries no enforcement-map generated line' <<<"$out" \
    || { echo "FAIL [foreign-page]: the refusal does not name the page"; fails=$((fails + 1)); }
grep -qF 'GATE_SDK_ENFORCEMENT_FILE' <<<"$out" \
    || { echo "FAIL [foreign-page]: the refusal does not name GATE_SDK_ENFORCEMENT_FILE"; fails=$((fails + 1)); }
grep -qF -- '--emit enforcement-map' <<<"$out" \
    && { echo "FAIL [foreign-page]: the refusal prints the overwriting regeneration"; fails=$((fails + 1)); }

[[ "$fails" -eq 0 ]] || { echo "check-enforcement-fresh.test: $fails assertion(s) failed"; echo "$out"; exit 1; }
echo "check-enforcement-fresh.test: ok (a page lacking the generated line refuses at exit 2 naming the page and GATE_SDK_ENFORCEMENT_FILE, never the regeneration)"
exit 0
