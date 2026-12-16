#!/usr/bin/env bash
# spec: gate-sdk/SPEC.md §The adopt-arm contract — a clause whose `@KIT_ROOT@/<path>` is a `GATE_SDK_PAYLOAD_WITHHOLD` member, or lies under one, is refused at exit 3 naming the clause and the path; a pointer to a shipped file renders, and an empty knob refuses nothing. A crate unit test holds the matcher; this holds the arm a caller actually reaches.
#
# Run by the --run-gate-tests arm (any <tests-dir>/*.test.sh; must exit 0).
set -uo pipefail
source "$(dirname "${BASH_SOURCE[0]}")/../../gate-sdk/lib/test-hermetic.sh"

scratch="$(mktemp -d)"
trap 'rm -rf "$scratch"' EXIT

fails=0
note() { echo "  FAIL [$1]: $2"; fails=$((fails + 1)); }

mkdir -p "$scratch/delegation-kit/templates" "$scratch/scripts"
git -C "$scratch" init -q
printf 'DELEGATION_KIT_CLAUSE_TARGETS[] = AGENTS.md\n' >"$scratch/scripts/delegation-config.knobs"
printf 'seed\n' >"$scratch/AGENTS.md"

arm_args=()
# case <name> <clause body> <want-rc> <expect> [NAME=VALUE…] — the arm run over a one-clause roster
case_run() {
    local name="$1" body="$2" want="$3" expect="$4" out rc
    shift 4
    printf 'CLAUSES — a scratch roster.\n\n## probe\n\nSee (%s).\n' "$body" >"$scratch/delegation-kit/templates/clauses.md"
    out="$( cd "$scratch" && gate_env GATE_SDK_KIT_DIRS=delegation-kit \
        DELEGATION_KIT_KNOB_FILE="$scratch/scripts/delegation-config.knobs" "$@" \
        && gate_arm_run --install-delegation "${arm_args[@]}" 2>&1 )"; rc=$?
    [[ "$rc" -eq "$want" ]] || note "$name" "exited $rc rather than $want: $out"
    grep -qF -- "$expect" <<<"$out" || note "$name" "output lacks '$expect': $out"
}

case_run withheld-literal "@KIT_ROOT@/SPEC.md §x" 3 "clause 'probe' cites 'SPEC.md'"
case_run withheld-glob "@KIT_ROOT@/SPEC-merge.md" 3 "clause 'probe' cites 'SPEC-merge.md'"
case_run withheld-directory "@KIT_ROOT@/smoke/run.sh" 3 "clause 'probe' cites 'smoke/run.sh'"
case_run shipped-file "@KIT_ROOT@/templates/agent-execution.md, the protocol" 0 "wrote 1 clause block(s)"
case_run empty-knob "@KIT_ROOT@/SPEC.md §x" 0 "wrote 1 clause block(s)" GATE_SDK_PAYLOAD_WITHHOLD=
case_run narrowed-knob "@KIT_ROOT@/SPEC.md §x" 0 "wrote 1 clause block(s)" GATE_SDK_PAYLOAD_WITHHOLD=smoke
case_run dotdot-escape "@KIT_ROOT@/templates/../SPEC.md" 3 "clause 'probe' cites 'templates/../SPEC.md'" GATE_SDK_PAYLOAD_WITHHOLD=smoke
case_run dotdot-trailing "@KIT_ROOT@/templates/.." 3 "clause 'probe' cites 'templates/..'" GATE_SDK_PAYLOAD_WITHHOLD=smoke
case_run dotdot-under-an-empty-knob "@KIT_ROOT@/../README.md" 3 "clause 'probe' cites" GATE_SDK_PAYLOAD_WITHHOLD=

# a custom list covering a clause's target refuses install and parity, never the removal of what an install wrote
case_run install-installed "@KIT_ROOT@/templates/agent-execution.md, the protocol" 0 "wrote 1 clause block(s)"
case_run custom-list-refuses-install "@KIT_ROOT@/templates/agent-execution.md, the protocol" 3 "cites 'templates/agent-execution.md'" GATE_SDK_PAYLOAD_WITHHOLD=templates
arm_args=(--remove)
case_run custom-list-lets-remove-run "@KIT_ROOT@/templates/agent-execution.md, the protocol" 0 "removed 1 clause block(s)" GATE_SDK_PAYLOAD_WITHHOLD=templates
arm_args=()

[[ "$fails" -eq 0 ]] || exit 1
exit 0
