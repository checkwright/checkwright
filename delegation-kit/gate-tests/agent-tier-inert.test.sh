#!/usr/bin/env bash
# spec: delegation-kit/SPEC.md §check-agent-tier-explicit — counted inertness holds the definitions alone: over an absent and an empty agent directory a context key naming no definition and a variant whose base names none still red, and with no binding the gate reads clean as not applicable.
#
# Run by the --run-gate-tests arm (any <tests-dir>/*.test.sh; must exit 0).
set -uo pipefail
source "$(dirname "${BASH_SOURCE[0]}")/../../gate-sdk/lib/test-hermetic.sh"

DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"   # delegation-kit/
CHECKS="$DIR/checks"

fails=0
tmp="$(mktemp -d)"
trap 'rm -rf "$tmp"' EXIT

# new_repo <name> <knob line>… — a git repo whose delegation knob file holds the given lines
new_repo() {
    local d="$tmp/$1"
    shift
    mkdir -p "$d/scripts"
    git -C "$d" init -q
    printf '%s\n' "$@" >"$d/scripts/delegation-config.knobs"
    printf '%s\n' "$d"
}

# case_run <dir> <name> <want> <expect>… — the gate over <dir>/agents, every <expect> in its output
case_run() {
    local d="$1" name="$2" want="$3" out rc e
    shift 3
    out="$( cd "$d" && export DELEGATION_KIT_KNOB_FILE="$d/scripts/delegation-config.knobs" \
        && gate_run check-agent-tier-explicit "$CHECKS" agents 2>&1 )"; rc=$?
    if [[ "$rc" -ne "$want" ]]; then
        echo "  FAIL: $name expected exit $want, got $rc: $out"; fails=$((fails + 1)); return
    fi
    for e in "$@"; do
        if ! grep -qF -- "$e" <<<"$out"; then
            echo "  FAIL: $name exit OK but output lacks '$e': $out"; fails=$((fails + 1))
        fi
    done
}

bound=('DELEGATION_KIT_AGENT_CONTEXT[ghost] = 5m,200000' 'DELEGATION_KIT_AGENT_VARIANT[ghost-closing] = ghost')
key='DELEGATION_KIT_AGENT_CONTEXT[ghost]: names no definition, so it binds nothing'
base="variant 'ghost-closing': base 'ghost' names no definition"

d="$(new_repo absent "${bound[@]}")"
case_run "$d" bound-over-an-absent-directory 1 "$key" "$base"

d="$(new_repo empty "${bound[@]}")"
mkdir -p "$d/agents"
case_run "$d" bound-over-an-empty-directory 1 "$key" "$base"

d="$(new_repo unbound '# no binding')"
case_run "$d" unbound-over-an-absent-directory 0 "not applicable: 0 agent definition(s) under agents; no agent-definition directory"
mkdir -p "$d/agents"
case_run "$d" unbound-over-an-empty-directory 0 "not applicable: 0 agent definition(s) under agents; nothing to check"

[[ "$fails" -eq 0 ]] || exit 1
echo "agent-tier-inert: ok (4 cases)"
