#!/usr/bin/env bash
# spec: queue-kit/SPEC.md §check-task-conservation — the repository answer no case dir can carry: outside a repository there is no HEAD baseline and the gate is clean, while a repository git refuses, a nested one git skips included, exits 3 rather than reading as none; and assertion C's hand move, which needs a HEAD a case dir cannot carry.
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

if [[ "$fails" -gt 0 ]]; then
    echo "check-task-conservation.test.sh: $fails case(s) failed"
    exit 1
fi
echo "check-task-conservation.test.sh: clean (no repository clean, a refused and a nested skipped repository exit 3, a hand move past an unmet outcome check red and past a recorded one clean, 5 cases)"
exit 0
