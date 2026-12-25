#!/usr/bin/env bash
# Behavioral test of check-scratch-citation over a designated project, which the one-pair good/bad
# harness cannot hold: a truncated surface another repository holds is no citation target in the
# subject tree, a repository nested in that tree included, and the subject's own surface stays one.
#
# Run by the --run-gate-tests arm (any <tests-dir>/*.test.sh; must exit 0).
set -uo pipefail
source "$(dirname "${BASH_SOURCE[0]}")/../../gate-sdk/lib/test-hermetic.sh"

DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"   # lifecycle-kit/
tmp="$(mktemp -d)"
trap 'rm -rf "$tmp"' EXIT

fails=0
cases=0
work='' project=''
cite_case() {  # $1=label  $2=cited path  $3=want-rc  $4=want-substring  $5..=NAME=VALUE
    local label="$1" cited="$2" want="$3" sub="$4" out rc; shift 4
    cases=$((cases + 1))
    printf '# notes\n\nThe grounds: `%s`.\n' "$cited" >"$work/notes.md"
    out="$(cd "$work" && gate_env "$@" && gate_run check-scratch-citation "$DIR/checks" notes.md 2>&1)"; rc=$?
    if [[ "$rc" -ne "$want" ]] || ! grep -qF -- "$sub" <<<"$out"; then
        echo "  FAIL [$label]: want exit $want carrying '$sub', got $rc -- $out"; fails=$((fails + 1))
    fi
}

state=.workflow/WORKFLOW-STATE.txt
for shape in sibling nested-project nested-worktree submodule-project nested-subject submodule-subject linked-worktree; do
    gate_pair "$tmp/pair" "$shape"
    cite_case "$shape: undesignated" "$state" 1 "into the boundary-truncated $state"
    cite_case "$shape: designated" "${project#"$work"/}/$state" 0 "not applicable: every boundary-truncated surface lies outside the subject tree" \
        GATE_SDK_PROJECT="$project"
    mkdir -p "$project/.workflow"
    cite_case "$shape: an absolute row, undesignated" "${project#"$work"/}/$state" 0 "SCRATCH-CITATION: clean (1 " \
        LIFECYCLE_KIT_STATE_FILE="$project/$state"
done
# An absent directory has no second repository with nothing designated: the file is the subject's.
gate_pair "$tmp/pair" nested-project
cite_case "nested-project: an absolute row in an absent directory, undesignated" "${project#"$work"/}/$state" 1 \
    "into the boundary-truncated ${project#"$work"/}/$state" LIFECYCLE_KIT_STATE_FILE="$project/$state"

if [[ "$fails" -gt 0 ]]; then
    echo "check-scratch-citation.test.sh: $fails case(s) failed"
    exit 1
fi
echo "check-scratch-citation.test.sh: clean (the subject's own truncated surface is a target, and one a sibling, nested, submodule or linked-worktree project holds is none, $cases cases)"
