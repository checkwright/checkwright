#!/usr/bin/env bash
# spec: queue-kit/SPEC.md §check-task-conservation — the repository answer no case dir can carry: outside a repository there is no HEAD baseline and the gate is clean, while a repository git refuses, a nested one git skips included, exits 3 rather than reading as none; and assertion C's hand move, which needs a HEAD a case dir cannot carry; and a designated project, which is a second repository.
#
# Run by the --run-gate-tests arm (any <tests-dir>/*.test.sh; must exit 0).
set -uo pipefail
source "$(dirname "${BASH_SOURCE[0]}")/../../gate-sdk/lib/test-hermetic.sh"

DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"   # queue-kit/
SANDBOX="$(mktemp -d)"
trap 'rm -rf "$SANDBOX"' EXIT

fails=0
expect() {  # $1=case $2=cwd $3=want-exit $4=want-line
    local out rc
    out="$(cd "$2" && gate_run check-task-conservation "$DIR/checks" 2>&1)"; rc=$?
    if [[ "$rc" -ne "$3" ]] || ! grep -qF -- "$4" <<<"$out"; then
        echo "  FAIL [$1]: want exit $3 carrying '$4', got $rc -- $out"; fails=$((fails + 1))
    fi
}

mkdir -p "$SANDBOX/none"
expect no-repository-clean "$SANDBOX/none" 0 "no git repository"

mkdir -p "$SANDBOX/refused"
printf 'gitdir: %s/absent\n' "$SANDBOX/refused" >"$SANDBOX/refused/.git"
expect refused-repository-exits-3 "$SANDBOX/refused" 3 "marks a repository"

git init -q "$SANDBOX/outer"
mkdir -p "$SANDBOX/outer/inner/.git"
printf 'garbage\n' >"$SANDBOX/outer/inner/.git/HEAD"
expect nested-skipped-exits-3 "$SANDBOX/outer/inner" 3 "marks a repository beneath it"

# Assertion C over a hand-made move the done verb never saw: HEAD's entry names an outcome check,
# and the worktree moves its slug to done, red with no result recorded at HEAD and clean with one.
outcome() {  # $1=case $2=HEAD's tag line $3=want-exit $4=want-line
    local repo="$SANDBOX/$1"
    git init -q "$repo"
    printf '## New Features\n\n### unit-a\n\n%s\n\nthe outcome unit.\n\n## Done\n' "$2" >"$repo/TASK-QUEUE.md"
    git -C "$repo" add TASK-QUEUE.md
    git -C "$repo" -c user.name=t -c user.email=t@example.invalid commit -q -m seed
    printf '## New Features\n\n## Done\n\n- unit-a\n' >"$repo/TASK-QUEUE.md"
    expect "$1" "$repo" "$3" "$4"
}
outcome hand-move-unmet-red '[outcome-check: oracle the run reads green]' 1 "unit-a [outcome-check: oracle the run reads green]"
outcome hand-move-recorded-clean '[outcome-check: oracle the run reads green] [outcome-result: run 42]' 0 "TASK-CONSERVATION: clean"

# A designated project's queue is judged against the HEAD of the repository holding it, wherever that
# repository stands: the subject's own HEAD holds a queue at the same relative path and is not read.
work='' project=''
live() { printf '## New Features\n\n### %s\n\n[outcome-check: oracle the run reads green]\n\nthe unit.\n\n## Done\n' "$1"; }
held() {  # $1=case $2=want-exit $3=want-line $4..=NAME=VALUE
    local label="$1" want="$2" line="$3" out rc; shift 3
    out="$(cd "$work" && gate_env "$@" && gate_run check-task-conservation "$DIR/checks" 2>&1)"; rc=$?
    if [[ "$rc" -ne "$want" ]] || ! grep -qF -- "$line" <<<"$out"; then
        echo "  FAIL [$label]: want exit $want carrying '$line', got $rc -- $out"; fails=$((fails + 1))
    fi
}
for shape in sibling nested-project nested-worktree submodule-project nested-subject submodule-subject linked-worktree; do
    gate_pair "$SANDBOX/pair" "$shape"
    if [[ "$project" == "$work"/* ]]; then
        printf 'state/\n' >"$work/.gitignore"
        live unit-subject >"$work/TASK-QUEUE.md"; gate_pair_commit "$work"
    fi
    live unit-held >"$project/TASK-QUEUE.md"; gate_pair_commit "$project"
    held "$shape: unmoved" 0 "TASK-CONSERVATION: clean (1 " GATE_SDK_PROJECT="$project"
    printf '## New Features\n\n## Done\n\n- unit-held\n' >"$project/TASK-QUEUE.md"
    held "$shape: a hand move" 1 "unit-held [outcome-check: oracle the run reads green]" GATE_SDK_PROJECT="$project"
    held "$shape: an absolute row, undesignated" 1 "unit-held [outcome-check: oracle the run reads green]" \
        QUEUE_KIT_QUEUE_FILE="$project/TASK-QUEUE.md"
done
gate_pair "$SANDBOX/pair" outside-any-repository
live unit-held >"$project/TASK-QUEUE.md"
held "outside any repository" 0 "no git repository" GATE_SDK_PROJECT="$project"
gate_pair "$SANDBOX/pair" nested-project
live unit-held >"$project/TASK-QUEUE.md"
rm -rf "$project/.git"; printf 'gitdir: %s/absent\n' "$SANDBOX" >"$project/.git"
held "nested project repository unreadable" 3 "marks a repository" GATE_SDK_PROJECT="$project"

if [[ "$fails" -gt 0 ]]; then
    echo "check-task-conservation.test.sh: $fails case(s) failed"
    exit 1
fi
echo "check-task-conservation.test.sh: clean (no repository clean, a refused and a nested skipped repository exit 3, a hand move past an unmet outcome check red and past a recorded one clean, 5 cases; a designated project judged at the HEAD of the repository holding it, a sibling, nested, submodule or linked-worktree one, and a nested one git cannot read refused)"
exit 0
