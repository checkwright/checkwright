#!/usr/bin/env bash
# spec: gate-sdk/SPEC.md §The crate's crosser — under a placed hook git exports the commit's index, and in a linked worktree its git directory, so each case is a real commit in a tree whose project is a sibling repository: from the main worktree and from a linked one, a subject only the project's repository holds refuses the commit, a roster prompt and a queue surface tag it alone resolves pass, the hook's verdict is the battery's, and the committing tree is judged on the commit's own index
#
# Run by the --run-gate-tests arm (any <tests-dir>/*.test.sh; must exit 0).
set -uo pipefail
source "$(dirname "${BASH_SOURCE[0]}")/../../gate-sdk/lib/test-hermetic.sh"

HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd -P)"
# shellcheck source=../../gate-sdk/lib/gate.sh
source "$HERE/gate-sdk/lib/gate.sh"
BIN="$GATE_SDK_NATIVE_BIN"
[[ -x "$BIN" ]] || { echo "hook-second-repository.test: the gate binary $BIN is absent — build it first"; exit 2; }

SANDBOX="$(mktemp -d)"
trap 'rm -rf "$SANDBOX"' EXIT
fails=0
note() { echo "  FAIL [$1]: $2"; fails=$((fails + 1)); }

project="$SANDBOX/project"; work="$SANDBOX/work"; linked="$SANDBOX/linked"
mkdir -p "$project/scripts" "$project/.workflow" "$project/tools" "$project/held-kit"
printf 'check-supersession\ncheck-holder-names\n' >"$project/scripts/gates.list"
cat >"$project/scripts/check-holder-names.sh" <<'EOS'
#!/usr/bin/env bash
# graph: couples=* dir=one valve=none tier=precommit
rc=0
"$GATE_SDK_NATIVE_BIN" check-audit-roster || rc=1
"$GATE_SDK_NATIVE_BIN" check-deferred-board-tags || rc=1
exit "$rc"
EOS
chmod +x "$project/scripts/check-holder-names.sh"
cat >"$project/TASK-QUEUE.md" <<'EOS'
# TASK-QUEUE.md — sandbox

## Iteration: demo

## Technical Debt

## Deferred

### one-idea

[cost: iteration/high] [surface: held-kit]

its body.

## Done

- done-unit

## Lessons Learned
EOS
printf 'header\n---\ndemo build sid 2026-01-02 abcdef1\n' >"$project/.workflow/WORKFLOW-STATE.txt"
cat >"$project/.workflow/roster.txt" <<'EOS'
# contract: lifecycle-kit/SPEC.md §The audit roster

class: scheduled-sweep
scope: a class a scheduler runs from its own prompt
due: 168h, event:release-prep
prompt: tools/old.sh
paths: tools
last: demo - 2026-11-20T09:00:00Z
corpus: surfaces: src
hits: 0
declined: none
EOS
printf 'an old tool\n' >"$project/tools/old.sh"
printf 'x\n' >"$project/held-kit/README.md"
id=(-c user.email=t@example.invalid -c user.name=t)
git init -q -b main "$project"
git -C "$project" add -A
git -C "$project" "${id[@]}" commit -qm seed
git -C "$project" branch held-feature
git -C "$project" worktree add -q "$SANDBOX/held-wt" held-feature 2>/dev/null

git init -q -b main "$work"
printf 'x\n' >"$work/mine.txt"
git -C "$work" add mine.txt
git -C "$work" "${id[@]}" commit -qm seed
knobs=(
    GATE_SDK_NATIVE_BIN="$BIN"
    GATE_SDK_ROOT="$HERE/gate-sdk"
    GATE_SDK_KIT_DIRS="$HERE/gate-sdk $HERE/canon-kit $HERE/lifecycle-kit $HERE/queue-kit"
    CANON_KIT_SUPERSESSION_FILE=.workflow/gone.txt
    LIFECYCLE_KIT_AUDIT_ROSTER_FILE=.workflow/roster.txt
)
out="$(cd "$work" && env "${knobs[@]}" "$BIN" --install-hooks --project "$project" 2>&1)"; rc=$?
[[ "$rc" -eq 0 ]] || note install "want exit 0 from --install-hooks --project, got $rc -- $out"
git -C "$work" worktree add -q -b side "$linked" HEAD

n=0
# spec: gate-sdk/SPEC.md §git-hook — a plain commit from a main worktree exports a relative index path,
# which any repository resolves in itself, and `git commit -o` an absolute temporary one; so both forms
commit_case() {  # $1=label  $2=tree  $3=lands|refused  $4=want-substring  $5=armed subject line
    commit_form "$1" "$2" "$3" "$4" "$5"
    commit_form "$1-only" "$2" "$3" "$4" "$5" -o
}
commit_form() {  # commit_case's operands, then the commit's own form
    local label="$1" tree="$2" want="$3" sub="$4" out rc before run_rc
    printf '%s\n' 'task: done-unit' "$5" >"$project/.workflow/gone.txt"
    git -C "$project" add .workflow/gone.txt
    n=$((n + 1))
    printf '%s\n' "$n" >"$tree/note-$n.txt"
    git -C "$tree" add "note-$n.txt"
    (cd "$tree" && env "${knobs[@]}" "$BIN" --run >"$SANDBOX/run.out" 2>&1); run_rc=$?
    before="$(git -C "$tree" rev-parse HEAD)"
    out="$(env "${knobs[@]}" GATE_SDK_VERBOSE=1 git -C "$tree" "${id[@]}" commit -m "docs: note $n" ${6:+"$6" "note-$n.txt"} 2>&1)"; rc=$?
    if [[ "$want" == lands ]]; then
        [[ "$rc" -eq 0 && "$(git -C "$tree" rev-parse HEAD)" != "$before" ]] || note "$label" "the commit was refused ($rc): $out"
        [[ "$run_rc" -eq 0 ]] || note "$label-run" "the hook passed and the battery did not ($run_rc): $(<"$SANDBOX/run.out")"
    else
        [[ "$rc" -ne 0 && "$(git -C "$tree" rev-parse HEAD)" == "$before" ]] || note "$label" "the commit landed: $out"
        [[ "$run_rc" -eq 1 ]] || note "$label-run" "the hook refused and the battery exited $run_rc: $(<"$SANDBOX/run.out")"
        git -C "$tree" rm -q -f --cached "note-$n.txt"
        rm -f "$tree/note-$n.txt"
    fi
    [[ "$out" == *"$sub"* ]] || note "$label" "the hook's output lacks '$sub': $out"
}

held="held by $(git -C "$project" rev-parse --show-toplevel)"
for tree in "$work" "$linked"; do
    at="${tree##*/}"
    commit_case "$at-path" "$tree" refused "path tools/old.sh is still present — done-unit closed; $held" 'path: tools/old.sh'
    commit_case "$at-spelling" "$tree" refused "spelling an old tool is still present" 'spelling: an old tool'
    commit_case "$at-branch" "$tree" refused "branch held-feature is still present — done-unit closed; $held" 'branch: held-feature'
    commit_case "$at-worktree" "$tree" refused "worktree ../held-wt is still present — done-unit closed; $held" 'worktree: ../held-wt'
    commit_case "$at-names" "$tree" lands "2 prompt or pathspec name(s) resolved" 'path: no-such.txt'
    commit_case "$at-gone" "$tree" lands "1 subject(s) armed and gone" 'path: no-such.txt'
done

# spec: gate-sdk/SPEC.md §git-hook — `git commit -o` judges HEAD plus the named paths, so a removal
# staged and left out of the commit is still in the index the committing tree is read through
printf '%s\n' 'task: done-unit' 'path: mine.txt' >"$project/.workflow/gone.txt"
for tree in "$work" "$linked"; do
    git -C "$tree" rm -q --cached mine.txt
    printf 'x\n' >"$tree/only.txt"
    git -C "$tree" add only.txt
    out="$(env "${knobs[@]}" git -C "$tree" "${id[@]}" commit -o only.txt -m "docs: only" 2>&1)"; rc=$?
    [[ "$rc" -ne 0 && "$out" == *"path mine.txt is still present — done-unit closed"* ]] \
        || note "${tree##*/}-own-index" "the commit's own index was not read ($rc): $out"
done

[[ "$fails" -eq 0 ]] || { echo "hook-second-repository.test: $fails assertion(s) failed"; exit 1; }
echo "hook-second-repository.test: clean (a real commit through placed hooks, from the main worktree and a linked one, reads the project's sibling repository as the battery does: a path, spelling, branch and worktree it alone holds refuse the commit, a roster prompt, pathspec and surface tag it alone resolves pass, and the committing tree is still judged on the commit's own index)"
exit 0
