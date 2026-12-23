#!/usr/bin/env bash
# spec: canon-kit/SPEC.md §check-fence-run — under the repository locators a linked worktree's hook exports, the gate builds and commits its scratch and leaves the clone's config, its refs and the worktree's index as they were
set -uo pipefail
source "$(dirname "${BASH_SOURCE[0]}")/../../gate-sdk/lib/test-hermetic.sh"

DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"   # canon-kit/
SANDBOX="$(cd "$(mktemp -d)" && pwd -P)"
trap 'rm -rf "$SANDBOX"' EXIT

fails=0
note() { echo "  FAIL [$1]: $2"; fails=$((fails + 1)); }

main="$SANDBOX/main"
wt="$SANDBOX/linked"
mkdir -p "$main" "$SANDBOX/tmp"
cat >"$main/doc.md" <<'DOC'
# Doc

<!-- fence-runnable -->
```bash
test "$(git rev-list --count HEAD)" -eq 1
test "$(git log -1 --format=%s)" = seed
test -f doc.md
```
DOC
git -C "$main" init -q -b main
git -C "$main" -c user.email=t@example.invalid -c user.name=t add -A
git -C "$main" -c user.email=t@example.invalid -c user.name=t commit -qm base
git -C "$main" worktree add -q -b linked "$wt" HEAD
gitdir="$(git -C "$wt" rev-parse --absolute-git-dir)"

state() {  # every fact a leaked locator moves, read with none exported
    cat "$main/.git/config"
    git -C "$main" for-each-ref
    git -C "$main" status --porcelain 2>&1
    git -C "$wt" status --porcelain 2>&1
    cksum <"$gitdir/index"
}

before="$(state)"
under() {  # $1=label  $2..=the exported locators; the gate on the one doc, from the linked worktree
    local label="$1" out rc after
    shift
    out="$(cd "$wt" && gate_env DEMO_TMP_DIR="$SANDBOX/tmp" "$@" \
        && gate_run check-fence-run "$DIR/checks" doc.md 2>&1)"; rc=$?
    [[ "$rc" -eq 0 && "$out" == "FENCE-RUN: clean"* ]] || note "$label-verdict" "want a clean run, got $rc -- $out"
    after="$(state)"
    [[ "$after" == "$before" ]] || note "$label-state" "the clone moved: $(diff <(echo "$before") <(echo "$after"))"
}
under index GIT_INDEX_FILE="$gitdir/index"
under dir GIT_DIR="$gitdir"
under dir-and-tree GIT_DIR="$gitdir" GIT_WORK_TREE="$wt"

if [[ "$fails" -gt 0 ]]; then
    echo "check-fence-run.test.sh: $fails failure(s)"
    exit 1
fi
echo "CHECK-FENCE-RUN-TEST: clean (an exported GIT_INDEX_FILE, GIT_DIR, and GIT_DIR with GIT_WORK_TREE of a linked worktree each left the clone's config, refs and trees unmoved)"
