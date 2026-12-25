#!/usr/bin/env bash
# The workflow directory's two gate-sdk readers over a designated project, which a one-tree fixture
# pair cannot hold: check-workflow-tiering reads the directory's members, and check-break-declared
# the declaration surface's index blob, through the repository holding the directory, wherever that
# repository stands against the subject.
#
# Run by the --run-gate-tests arm (any <tests-dir>/*.test.sh; must exit 0).
set -uo pipefail
source "$(dirname "${BASH_SOURCE[0]}")/../lib/test-hermetic.sh"

DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"   # gate-sdk/
tmp="$(mktemp -d)"
trap 'rm -rf "$tmp"' EXIT

fails=0
cases=0
work='' project=''
holder_case() {  # $1=label  $2=gate  $3=want-rc  $4=want-substring  $5..=NAME=VALUE
    local label="$1" gate="$2" want="$3" sub="$4" out rc; shift 4
    cases=$((cases + 1))
    out="$(cd "$work" && gate_env GATE_SDK_KNOB_FILE="$tmp/break.knobs" "$@" && gate_run "$gate" "$DIR/checks" 2>&1)"; rc=$?
    if [[ "$rc" -ne "$want" ]] || ! grep -qF -- "$sub" <<<"$out"; then
        echo "  FAIL [$label]: want exit $want carrying '$sub', got $rc -- $out"; fails=$((fails + 1))
    fi
}

printf 'GATE_SDK_BREAK_CMD[] = git\nGATE_SDK_BREAK_CMD[] = log\nGATE_SDK_BREAK_CMD[] = --format=tformat:gone::item removed\nGATE_SDK_BREAK_CMD[] = -1\n' >"$tmp/break.knobs"
# Each reader is asked with the row the designation makes absolute, then with the same row spelled
# absolute and no designation.
for shape in sibling nested-project nested-worktree submodule-project nested-subject submodule-subject linked-worktree; do
    gate_pair "$tmp/pair" "$shape"
    git -C "$work" -c user.name=t -c user.email=t@example.invalid tag -a v1.0.0 -m v1.0.0
    mkdir -p "$project/.workflow"
    printf '# contract: gate-sdk/SPEC.md §upgrade-smoke — scratch.\n\n## Behavior changes\n' >"$project/.workflow/release-declarations.md"
    git -C "$project" add .workflow
    for row in "GATE_SDK_PROJECT=$project" "GATE_SDK_WORKFLOW_DIR=$project/.workflow"; do
        rm -f "$project/.workflow/loose.md"
        holder_case "$shape, ${row%%=*}: every member tiered" check-workflow-tiering 0 "WORKFLOW-TIERING: clean (1 tracked" "$row"
        printf 'loose\n' >"$project/.workflow/loose.md"
        holder_case "$shape, ${row%%=*}: a member in no tier" check-workflow-tiering 1 "  .workflow/loose.md: neither tracked nor ignored" "$row"
        holder_case "$shape, ${row%%=*}: a break undeclared" check-break-declared 1 "undeclared break: gone::item" "$row"
    done
    printf -- '- `gone::item` is gone.\n' >>"$project/.workflow/release-declarations.md"
    git -C "$project" add .workflow/release-declarations.md
    for row in "GATE_SDK_PROJECT=$project" "GATE_SDK_WORKFLOW_DIR=$project/.workflow"; do
        holder_case "$shape, ${row%%=*}: the break declared in the holder's index" check-break-declared 0 "BREAK-DECLARED: clean (1 break(s) since v1.0.0" "$row"
    done
done

# The subject ignoring the nested directory says nothing of the tier the project gives a member.
gate_pair "$tmp/pair" nested-project
printf 'state/\n' >"$work/.gitignore"
mkdir -p "$project/.workflow"; printf 'loose\n' >"$project/.workflow/loose.md"
holder_case "nested and ignored: a member in no tier" check-workflow-tiering 1 "  .workflow/loose.md: neither tracked nor ignored" GATE_SDK_PROJECT="$project"

# No repository holds the directory: the partition cannot be read, and no index carries a declaration.
gate_pair "$tmp/pair" outside-any-repository
git -C "$work" -c user.name=t -c user.email=t@example.invalid tag -a v1.0.0 -m v1.0.0
mkdir -p "$project/.workflow"
printf '# contract: gate-sdk/SPEC.md §upgrade-smoke — scratch.\n\n## Behavior changes\n\n- `gone::item` is gone.\n' >"$project/.workflow/release-declarations.md"
holder_case "outside any repository: break-declared" check-break-declared 1 "undeclared break: gone::item" GATE_SDK_PROJECT="$project"
holder_case "outside any repository: workflow-tiering" check-workflow-tiering 2 "workflow directory not found" GATE_SDK_PROJECT="$project"

# A repository git cannot read is a refusal, never the subject's own answer.
gate_pair "$tmp/pair" nested-project
git -C "$work" -c user.name=t -c user.email=t@example.invalid tag -a v1.0.0 -m v1.0.0
mkdir -p "$project/.workflow"; rm -rf "$project/.git"; printf 'gitdir: %s/absent\n' "$tmp" >"$project/.git"
holder_case "nested, unreadable: workflow-tiering" check-workflow-tiering 3 "marks a repository" GATE_SDK_PROJECT="$project"
holder_case "nested, unreadable: break-declared" check-break-declared 3 "marks a repository" GATE_SDK_PROJECT="$project"

if [[ "$fails" -gt 0 ]]; then
    echo "workflow-holder.test.sh: $fails case(s) failed"
    exit 1
fi
echo "workflow-holder.test.sh: clean (the tier partition and the declaration surface read in the repository holding the workflow directory, a sibling, nested, submodule or linked-worktree one, designated or spelled absolute, $cases cases)"
