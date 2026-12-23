#!/usr/bin/env bash
# spec: delegation-kit/SPEC.md §check-agent-tier-explicit — an agent directory the consumer named, by the knob file, the environment or the operand, reds while it holds no definition, missing or empty, a link to a file being one; so does coverage on over none (§install-delegation), and a tree that set neither stays clean, a bound clause target included.
#
# Run by the --run-gate-tests arm (any <tests-dir>/*.test.sh; must exit 0).
set -uo pipefail
source "$(dirname "${BASH_SOURCE[0]}")/../../gate-sdk/lib/test-hermetic.sh"

DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"   # delegation-kit/
CHECKS="$DIR/checks"

fails=0
cases=0
tmp="$(mktemp -d)"
trap 'rm -rf "$tmp"' EXIT

# case_run <name> <gate> <want> <expect> [--env <dir>] [--arg <dir>] [<knob line>…] — one gate over a fresh repo in both states of `agents` and of the default directory, missing and then empty
case_run() {
    local name="$1" gate="$2" want="$3" expect="$4" d state out rc
    local -a envs=() args=()
    shift 4
    while [[ $# -gt 0 ]]; do
        case "$1" in
            --env) envs=(DELEGATION_KIT_AGENT_DIR="$2"); shift 2 ;;
            --arg) args=("$2"); shift 2 ;;
            *) break ;;
        esac
    done
    d="$tmp/$name"
    mkdir -p "$d/scripts"
    git -C "$d" init -q
    printf '%s\n' '# the case' "$@" >"$d/scripts/delegation-config.knobs"
    printf 'A target.\n' >"$d/AGENTS.md"
    for state in missing empty; do
        cases=$((cases + 1))
        [[ "$state" == missing ]] || mkdir -p "$d/agents" "$d/.claude/agents"
        out="$( cd "$d" && gate_env DELEGATION_KIT_KNOB_FILE="$d/scripts/delegation-config.knobs" "${envs[@]}" \
            && gate_run "$gate" "$CHECKS" "${args[@]}" 2>&1 )"; rc=$?
        if [[ "$rc" -ne "$want" ]] || ! grep -qF -- "$expect" <<<"$out"; then
            echo "  FAIL: $name with $state directories: want exit $want and '$expect', got $rc: $out"
            fails=$((fails + 1))
        fi
    done
}

knob='DELEGATION_KIT_AGENT_DIR = agents'
on='DELEGATION_KIT_CLAUSE_COVERAGE = on'
target='DELEGATION_KIT_CLAUSE_TARGETS[] = AGENTS.md'
named='agents: 0 agent definitions, and the consumer named this directory'
covered='0 agent definitions, and DELEGATION_KIT_CLAUSE_COVERAGE is on'
clean='clean (not applicable: 0 agent definition(s) under .claude/agents'

case_run named-in-the-knob-file check-agent-tier-explicit 1 "$named" "$knob"
case_run named-as-the-default check-agent-tier-explicit 1 ".claude/$named" 'DELEGATION_KIT_AGENT_DIR = .claude/agents'
case_run named-in-the-environment check-agent-tier-explicit 1 "$named" --env agents
case_run named-by-operand check-agent-tier-explicit 1 "$named" --arg agents
case_run unnamed check-agent-tier-explicit 0 "$clean"
case_run unnamed-with-a-target check-agent-tier-explicit 0 "$clean" "$target"

case_run coverage-on check-delegation-clauses 1 "agents: $covered" "$knob" "$on"
case_run coverage-on-over-the-default check-delegation-clauses 1 ".claude/agents: $covered" "$on"
case_run coverage-off check-delegation-clauses 0 'coverage off' "$knob"

# --- a definition that is a link to a file is a definition; a link to nothing is none ---
linked="$tmp/linked"
mkdir -p "$linked/agents" "$linked/held"
git -C "$linked" init -q
printf -- '---\nname: a\nmodel: small\n---\nBody.\n' >"$linked/held/a.md"
link_case() {  # $1 = label  $2 = the link's target  $3 = want exit  $4 = expect
    local out rc
    cases=$((cases + 1))
    ln -sfn "$2" "$linked/agents/a.md"
    out="$( cd "$linked" && gate_env DELEGATION_KIT_AGENT_DIR=agents && gate_run check-agent-tier-explicit "$CHECKS" 2>&1 )"; rc=$?
    if [[ "$rc" -ne "$3" ]] || ! grep -qF -- "$4" <<<"$out"; then
        echo "  FAIL: $1: want exit $3 and '$4', got $rc: $out"
        fails=$((fails + 1))
    fi
}
if ln -s ../held/a.md "$linked/agents/a.md" 2>/dev/null && [[ -L "$linked/agents/a.md" ]]; then
    link_case a-linked-definition ../held/a.md 0 '1 agent definition(s)'
    link_case a-dangling-link ../held/gone.md 1 "$named"
fi

# --- --write follows a link inside the repository and leaves one that leads out of it; the gate's red says which ---
written="$tmp/written"
outside="$tmp/outside"
stale='---\nname: %s\ntier: judgment\nmodel: small\n---\nBody.\n'
mkdir -p "$written/agents" "$written/held" "$outside"
git -C "$written" init -q
printf '%s\n' 'DELEGATION_KIT_AGENT_DIR = agents' 'DELEGATION_KIT_TIER_MODEL[] = judgment=big' >"$written/cfg.knobs"
tiers() {  # $1 = label  $2 = want exit  $3 = expect  $4… = the arm, or the gate for none
    local label="$1" want="$2" expect="$3" out rc
    shift 3
    cases=$((cases + 1))
    if [[ $# -gt 0 ]]; then
        out="$( cd "$written" && DELEGATION_KIT_KNOB_FILE="$written/cfg.knobs" bash "$DIR/../gate-sdk/bin/run-gates.sh" --emit agent-tiers "$@" 2>&1 )"; rc=$?
    else
        out="$( cd "$written" && gate_env DELEGATION_KIT_KNOB_FILE="$written/cfg.knobs" && gate_run check-agent-tier-explicit "$CHECKS" 2>&1 )"; rc=$?
    fi
    if [[ "$rc" -ne "$want" ]] || ! grep -qF -- "$expect" <<<"$out"; then
        echo "  FAIL: $label: want exit $want and '$expect', got $rc: $out"
        fails=$((fails + 1))
    fi
    last="$out"
}
model_is() {  # $1 = label  $2 = file  $3 = model
    cases=$((cases + 1))
    grep -qx "model: $3" "$2" || { echo "  FAIL: $1: $2 does not hold model: $3"; fails=$((fails + 1)); }
}
# shellcheck disable=SC2059 # the definition is the format, its one operand the name
if ln -s "$outside/out.md" "$written/agents/out.md" 2>/dev/null && [[ -L "$written/agents/out.md" ]]; then
    printf -- "$stale" out >"$outside/out.md"
    tiers red-names-the-linked-file 1 'agents/out.md: stale model: small (tier '"'judgment'"' is bound to big); it resolves to '
    cases=$((cases + 1))
    [[ "$last" != *'--emit agent-tiers --write'* ]] || { echo "  FAIL: a red over a linked-out definition alone points at the write: $last"; fails=$((fails + 1)); }
    ln -s ../held/in.md "$written/agents/in.md"
    printf -- "$stale" in >"$written/held/in.md"
    tiers red-names-the-write 1 '--emit agent-tiers --write'
    tiers write-skips-a-link-out 2 'agents/out.md: not written' --write
    model_is outside-is-untouched "$outside/out.md" small
    model_is inside-is-written "$written/held/in.md" big
    tiers write-with-nothing-else-stale 2 'agents/out.md: not written' --write
fi

[[ "$fails" -eq 0 ]] || exit 1
echo "empty-agent-set: ok ($cases cases)"
