#!/usr/bin/env bash
# spec: context-kit/SPEC.md §The load limits — the posture's red with no limit and no carry file bound, which the good/bad pair, binding both, cannot express: off is not applicable, a posture reads the settings file alone, an observed or absent registration owes no primer, and a brief command running the primer pays it
#
# Run by the --run-gate-tests arm (any <tests-dir>/*.test.sh; must exit 0).
set -uo pipefail
source "$(dirname "${BASH_SOURCE[0]}")/../../gate-sdk/lib/test-hermetic.sh"

DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
SANDBOX="$(mktemp -d)"
trap 'rm -rf "$SANDBOX"' EXIT

fails=0
guard='{"hooks":{"PreToolUse":[{"matcher":"Bash","hooks":[{"type":"command","command":"checkwright-gates","args":["--hook","shell-guard"%s]}]}]}}\n'

check_case() {  # $1 = label  $2 = want-rc  $3 = want-substring  $4 = posture  $5 = settings body  $6 = one more knob line
    local label="$1" want="$2" sub="$3" out rc
    printf '%s\n' "$5" >"$SANDBOX/settings.json"
    printf 'CONTEXT_KIT_HANDOVER = %s\n%s\n' "$4" "${6-}" >"$SANDBOX/cfg.knobs"
    out="$(
        gate_env CONTEXT_KIT_KNOB_FILE="$SANDBOX/cfg.knobs" CONTEXT_KIT_SETTINGS_FILE="$SANDBOX/settings.json"
        gate_run check-context-load "$DIR/checks" 2>&1
    )"
    rc=$?
    if [[ "$rc" -ne "$want" ]] || ! grep -qF -- "$sub" <<<"$out"; then
        echo "  FAIL [$label]: want exit $want and '$sub', got $rc -- $out"
        fails=$((fails + 1))
    fi
}

# shellcheck disable=SC2059 # the settings body is the format, its one operand the registration's tail
enforced="$(printf "$guard" '')"
# shellcheck disable=SC2059
observed="$(printf "$guard" ',"--observe"')"
owed='registers --hook shell-guard and CONTEXT_KIT_HANDOVER is not off, and no CONTEXT_KIT_BRIEF_COMMANDS element runs --emit guard-primer'

check_case off 0 'not applicable' off "$enforced"
check_case compact-owed 1 "$owed" compact "$enforced"
check_case clear-owed 1 "$owed" clear "$enforced"
check_case other-element 1 "$owed" clear "$enforced" 'CONTEXT_KIT_BRIEF_COMMANDS[] = --emit env-probe'
check_case paid 0 'owes no guard primer' clear "$enforced" 'CONTEXT_KIT_BRIEF_COMMANDS[] = --emit guard-primer'
check_case unregistered 0 'owes no guard primer' clear '{}'
check_case observed 0 'owes no guard primer' clear "$observed"
check_case unparseable 2 'unparseable' clear 'not json'

[[ "$fails" -eq 0 ]] || { echo "check-context-load.test: $fails assertion(s) failed"; exit 1; }
echo "check-context-load.test: clean (with nothing else bound, off is not applicable, either posture reds a registered shell guard no brief command primes, and a primer in the brief, no registration or an observed one owes nothing; an unparseable settings file is refused)"
exit 0
