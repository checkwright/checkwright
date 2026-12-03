#!/usr/bin/env bash
# spec: doctrine-kit/SPEC.md §stage-rules — the stage map through the arm: a phase mapped to two
# stages takes the pointer set of both, an unmapped phase routes as itself, and a malformed entry
# or a stage no craft trailer names refuses at exit 2 naming it
#
# Run by the --run-gate-tests arm (any <tests-dir>/*.test.sh; must exit 0).
set -uo pipefail
source "$(dirname "${BASH_SOURCE[0]}")/../../gate-sdk/lib/test-hermetic.sh"

SANDBOX="$(mktemp -d)"
trap 'rm -rf "$SANDBOX"' EXIT

fails=0

cat >"$SANDBOX/DOCTRINE.md" <<'EOF'
# DOCTRINE.md — fixture doctrine

## Engineering-craft rules

1. **Alpha rule.** Routed to build.
   *Stages:* build
2. **Beta rule.** Routed to validate and close.
   *Stages:* validate, close
3. **Gamma rule.** Routed to build and validate.
   *Stages:* build, validate
4. **Delta rule.** Routed to close.
   *Stages:* close
EOF

check_case() {  # $1=label  $2=knob-file body  $3=phase  $4=want-rc  $5=want-output
    local out rc
    printf '%s\n' "$2" >"$SANDBOX/doctrine-config.knobs"
    out="$(cd "$SANDBOX" && gate_env DOCTRINE_KIT_KNOB_FILE="$SANDBOX/doctrine-config.knobs" \
        && gate_arm_run --emit stage-rules "$3" DOCTRINE.md 2>&1)"; rc=$?
    if [[ "$rc" -ne "$4" ]]; then
        echo "  FAIL [$1]: want exit $4, got $rc -- $out"; fails=$((fails + 1)); return
    fi
    if [[ "$out" != "$5" ]]; then
        echo "  FAIL [$1]: exit $rc OK but output differs:"; printf '    %s\n' "$out"
        fails=$((fails + 1))
    fi
}

MAP='DOCTRINE_KIT_STAGE_MAP[] = implement=build, validate'

check_case "phase-to-two-stages" "$MAP" implement 0 "$(printf '%s\n' \
    '  • 1. Alpha rule — DOCTRINE.md' \
    '  • 2. Beta rule — DOCTRINE.md' \
    '  • 3. Gamma rule — DOCTRINE.md')"
check_case "unmapped-phase-routes-as-itself" "$MAP" close 0 "$(printf '%s\n' \
    '  • 2. Beta rule — DOCTRINE.md' \
    '  • 4. Delta rule — DOCTRINE.md')"
check_case "empty-map-is-the-identity" "" build 0 "$(printf '%s\n' \
    '  • 1. Alpha rule — DOCTRINE.md' \
    '  • 3. Gamma rule — DOCTRINE.md')"

out="$(printf '%s\n' 'DOCTRINE_KIT_STAGE_MAP[] = implement' >"$SANDBOX/doctrine-config.knobs" \
    && cd "$SANDBOX" && gate_env DOCTRINE_KIT_KNOB_FILE="$SANDBOX/doctrine-config.knobs" \
    && gate_arm_run --emit stage-rules implement DOCTRINE.md 2>&1)"; rc=$?
if [[ "$rc" -ne 2 ]] || ! grep -qF "DOCTRINE_KIT_STAGE_MAP[0] = 'implement' has no '='" <<<"$out"; then
    echo "  FAIL [malformed-entry-refused]: want exit 2 naming the entry, got $rc -- $out"
    fails=$((fails + 1))
fi

out="$(printf '%s\n' 'DOCTRINE_KIT_STAGE_MAP[] = implement=biuld' >"$SANDBOX/doctrine-config.knobs" \
    && cd "$SANDBOX" && gate_env DOCTRINE_KIT_KNOB_FILE="$SANDBOX/doctrine-config.knobs" \
    && gate_arm_run --emit stage-rules implement DOCTRINE.md 2>&1)"; rc=$?
if [[ "$rc" -ne 2 ]] || ! grep -qF "DOCTRINE_KIT_STAGE_MAP[0] = 'implement=biuld' maps the stage 'biuld'" <<<"$out" \
    || ! grep -qF "map the phase to one of: build, close, validate" <<<"$out"; then
    echo "  FAIL [unknown-stage-refused]: want exit 2 naming the entry and the known stages, got $rc -- $out"
    fails=$((fails + 1))
fi

if [[ "$fails" -gt 0 ]]; then
    echo "stage-rules-map.test.sh: $fails case(s) failed"
    exit 1
fi
echo "stage-rules-map.test.sh: clean (phase-to-two-stages + unmapped-phase + empty-map identity + malformed-entry refusal + unknown-stage refusal, 5 cases)"
exit 0
