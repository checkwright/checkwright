#!/usr/bin/env bash
# spec: delegation-kit/SPEC.md §check-agent-tier-explicit — an agent directory the consumer named, by the knob file, the environment or the operand, reds while it holds no definition, missing or empty; so does coverage on over none (§install-delegation), and a tree that set neither stays clean, a bound clause target included.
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

[[ "$fails" -eq 0 ]] || exit 1
echo "empty-agent-set: ok ($cases cases)"
