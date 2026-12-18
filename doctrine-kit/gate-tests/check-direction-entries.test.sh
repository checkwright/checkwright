#!/usr/bin/env bash
# Behavioral test of check-direction-entries over sandbox trees — the cases the
# good/bad pair cannot spell. The pair asserts exit 0 and exit 1 at the default
# reach, so the inert default, the exit-2 half-binding in each direction, the
# exit-2 anchored pattern, the exit-3 pattern that does not compile, and the
# DOCTRINE_KIT_DIRECTION_REACH selector's dated, off and unknown values live here.
#
# Run by the --run-gate-tests arm (any <tests-dir>/*.test.sh; must exit 0).
set -uo pipefail
source "$(dirname "${BASH_SOURCE[0]}")/../../gate-sdk/lib/test-hermetic.sh"

DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"   # doctrine-kit/
SANDBOX="$(mktemp -d)"
trap 'rm -rf "$SANDBOX"' EXIT

fails=0

check_case() {  # $1=label  $2=config  $3=want-rc  $4=want-substring  [$5=refused-substring]
    local out rc
    out="$(cd "$SANDBOX/tree" && gate_env DOCTRINE_KIT_KNOB_FILE="$SANDBOX/$2" \
        && gate_run check-direction-entries "$DIR/checks" . 2>&1)"; rc=$?
    if [[ "$rc" -ne "$3" ]]; then
        echo "  FAIL [$1]: want exit $3, got $rc -- $out"; fails=$((fails + 1)); return
    fi
    if [[ -n "$4" ]] && ! grep -qF -- "$4" <<<"$out"; then
        echo "  FAIL [$1]: exit $rc OK but output lacks '$4':"; printf '    %s\n' "$out"
        fails=$((fails + 1)); return
    fi
    if [[ -n "${5:-}" ]] && grep -qF -- "$5" <<<"$out"; then
        echo "  FAIL [$1]: exit $rc OK but output carries '$5':"; printf '    %s\n' "$out"
        fails=$((fails + 1))
    fi
}

mkdir -p "$SANDBOX/tree/notes"
printf '# Notes\n\nThe order follows operator direction and nothing dates it.\n' >"$SANDBOX/tree/notes/plan.md"
printf '# Entries\n\n- **Release cadence** (operator direction, 2026-11-30): batch the work.\n- **Release Cadence** (operator direction, 2026-12-05): the same name again.\n\nThe floor holds, operator direction, 2026-12-06, outside any entry.\n' >"$SANDBOX/tree/notes/entries.md"

: >"$SANDBOX/inert.knobs"
printf 'DOCTRINE_KIT_DIRECTION_CLASS_RE[] = operator direction\n' >"$SANDBOX/class-only.knobs"
printf 'DOCTRINE_KIT_DIRECTION_GLOBS[] = notes/*.md\n' >"$SANDBOX/globs-only.knobs"
printf 'DOCTRINE_KIT_DIRECTION_GLOBS[] = notes/*.md\nDOCTRINE_KIT_DIRECTION_CLASS_RE[] = operator (direction\n' >"$SANDBOX/broken.knobs"
printf 'DOCTRINE_KIT_DIRECTION_GLOBS[] = notes/*.md\nDOCTRINE_KIT_DIRECTION_CLASS_RE[] = ^operator direction\n' >"$SANDBOX/anchored.knobs"
for reach in dated off sometimes; do
    printf 'DOCTRINE_KIT_DIRECTION_GLOBS[] = notes/*.md\nDOCTRINE_KIT_DIRECTION_CLASS_RE[] = operator direction\nDOCTRINE_KIT_DIRECTION_REACH = %s\n' "$reach" >"$SANDBOX/reach-$reach.knobs"
done

check_case "inert-default" inert.knobs 0 "not applicable: no direction surface bound"
check_case "class-without-globs" class-only.knobs 2 "DOCTRINE_KIT_DIRECTION_CLASS_RE and DOCTRINE_KIT_DIRECTION_GLOBS bind together"
check_case "globs-without-class" globs-only.knobs 2 "DOCTRINE_KIT_DIRECTION_CLASS_RE and DOCTRINE_KIT_DIRECTION_GLOBS bind together"
check_case "pattern-does-not-compile" broken.knobs 3 "does not compile"
check_case "anchored-pattern" anchored.knobs 2 "DOCTRINE_KIT_DIRECTION_CLASS_RE: pattern '^operator direction' holds a line anchor"
check_case "reach-dated" reach-dated.knobs 1 "notes/entries.md:6: [A] a direction stamp outside a named entry" "notes/plan.md"
check_case "reach-off" reach-off.knobs 1 "notes/entries.md:4: [C] a direction name another entry already names" "[A] a direction stamp"
check_case "reach-unknown" reach-sometimes.knobs 2 "DOCTRINE_KIT_DIRECTION_REACH must be every|dated|off"

if [[ "$fails" -gt 0 ]]; then
    echo "check-direction-entries.test.sh: $fails failure(s)"
    exit 1
fi
echo "check-direction-entries.test.sh: all 8 cases passed"
