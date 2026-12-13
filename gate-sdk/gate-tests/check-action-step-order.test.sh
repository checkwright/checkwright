#!/usr/bin/env bash
# Behavioral test of check-action-step-order: the two empty-knob cleans, which a
# one-verdict case cannot hold. Each runs over the reject case's tree, so a skip
# that still read a job would red, and each clean line must name its own knob.
#
# Run by the --run-gate-tests arm (any <tests-dir>/*.test.sh; must exit 0).
set -uo pipefail
source "$(dirname "${BASH_SOURCE[0]}")/../lib/test-hermetic.sh"

CHECKS="$(cd "$(dirname "${BASH_SOURCE[0]}")/../checks" && pwd)"
CASE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)/check-action-step-order/bad"
BOUND="$CASE/scripts/gate-sdk-config.knobs"

tmp="$(mktemp -d)"
trap 'rm -rf "$tmp"' EXIT
grep -v '^GATE_SDK_STEP_ORDER_PROGRAMS' "$BOUND" >"$tmp/no-programs.knobs"
grep -v '^GATE_SDK_STEP_ORDER_ACTION' "$BOUND" >"$tmp/no-action.knobs"

fails=0
for knob in GATE_SDK_STEP_ORDER_ACTION GATE_SDK_STEP_ORDER_PROGRAMS; do
    case "$knob" in
        GATE_SDK_STEP_ORDER_ACTION) unbound="$tmp/no-action.knobs" ;;
        *) unbound="$tmp/no-programs.knobs" ;;
    esac
    out="$( cd "$CASE" && gate_env GATE_SDK_KNOB_FILE="$unbound" && gate_run check-action-step-order "$CHECKS" tree 2>&1 )"; rc=$?
    if [[ "$rc" -ne 0 ]]; then
        echo "  FAIL [$knob]: want exit 0 under an empty knob, got $rc -- $out"; fails=$((fails + 1))
    elif ! grep -qF "ACTION-STEP-ORDER: clean (not applicable: $knob is empty" <<<"$out"; then
        echo "  FAIL [$knob]: exit 0 but the clean line does not name the empty knob: $out"; fails=$((fails + 1))
    fi
done

out="$( cd "$CASE" && gate_env GATE_SDK_KNOB_FILE="$BOUND" && gate_run check-action-step-order "$CHECKS" tree 2>&1 )"; rc=$?
[[ "$rc" -eq 1 ]] || { echo "  FAIL [control]: the same tree under both knobs set exited $rc, not 1 -- $out"; fails=$((fails + 1)); }

if [[ "$fails" -gt 0 ]]; then
    echo "check-action-step-order.test.sh: $fails case(s) failed"
    exit 1
fi
echo "check-action-step-order.test.sh: clean (an empty action and an empty program set each skip clean naming their own knob, and the same tree reds with both set; 3 cases)"
exit 0
