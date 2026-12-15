#!/usr/bin/env bash
# Behavioral test of check-direction-entries over sandbox trees — the cases the
# good/bad pair cannot spell. The pair asserts exit 0 and exit 1, so the inert
# default, the exit-2 half-binding in each direction, the exit-2 anchored
# pattern and the exit-3 pattern that does not compile live here.
#
# Run by the --run-gate-tests arm (any <tests-dir>/*.test.sh; must exit 0).
set -uo pipefail
source "$(dirname "${BASH_SOURCE[0]}")/../../gate-sdk/lib/test-hermetic.sh"

DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"   # doctrine-kit/
SANDBOX="$(mktemp -d)"
trap 'rm -rf "$SANDBOX"' EXIT

fails=0

check_case() {  # $1=label  $2=config  $3=want-rc  $4=want-substring
    local out rc
    out="$(cd "$SANDBOX/tree" && gate_env DOCTRINE_KIT_KNOB_FILE="$SANDBOX/$2" \
        && gate_run check-direction-entries "$DIR/checks" . 2>&1)"; rc=$?
    if [[ "$rc" -ne "$3" ]]; then
        echo "  FAIL [$1]: want exit $3, got $rc -- $out"; fails=$((fails + 1)); return
    fi
    if [[ -n "$4" ]] && ! grep -qF -- "$4" <<<"$out"; then
        echo "  FAIL [$1]: exit $rc OK but output lacks '$4':"; printf '    %s\n' "$out"
        fails=$((fails + 1))
    fi
}

mkdir -p "$SANDBOX/tree/notes"
printf '# Notes\n\nThe order follows operator direction and nothing dates it.\n' >"$SANDBOX/tree/notes/plan.md"

: >"$SANDBOX/inert.knobs"
printf 'DOCTRINE_KIT_DIRECTION_CLASS_RE[] = operator direction\n' >"$SANDBOX/class-only.knobs"
printf 'DOCTRINE_KIT_DIRECTION_GLOBS[] = notes/*.md\n' >"$SANDBOX/globs-only.knobs"
printf 'DOCTRINE_KIT_DIRECTION_GLOBS[] = notes/*.md\nDOCTRINE_KIT_DIRECTION_CLASS_RE[] = operator (direction\n' >"$SANDBOX/broken.knobs"
printf 'DOCTRINE_KIT_DIRECTION_GLOBS[] = notes/*.md\nDOCTRINE_KIT_DIRECTION_CLASS_RE[] = ^operator direction\n' >"$SANDBOX/anchored.knobs"

check_case "inert-default" inert.knobs 0 "not applicable: no direction surface bound"
check_case "class-without-globs" class-only.knobs 2 "DOCTRINE_KIT_DIRECTION_CLASS_RE and DOCTRINE_KIT_DIRECTION_GLOBS bind together"
check_case "globs-without-class" globs-only.knobs 2 "DOCTRINE_KIT_DIRECTION_CLASS_RE and DOCTRINE_KIT_DIRECTION_GLOBS bind together"
check_case "pattern-does-not-compile" broken.knobs 3 "does not compile"
check_case "anchored-pattern" anchored.knobs 2 "DOCTRINE_KIT_DIRECTION_CLASS_RE: pattern '^operator direction' holds a line anchor"

if [[ "$fails" -gt 0 ]]; then
    echo "check-direction-entries.test.sh: $fails failure(s)"
    exit 1
fi
echo "check-direction-entries.test.sh: all 5 cases passed"
