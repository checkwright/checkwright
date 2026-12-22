#!/usr/bin/env bash
# Behavioral test of what the good/bad pair cannot spell: the branch and worktree
# kinds, the probe command's answers, failures and bound, an unknown slug arming,
# the lookup-command source, and each exit-2 refusal. Every case runs in a
# sandbox git repository; every indexed knob rides a knob file, never the environment.
#
# Run by the --run-gate-tests arm (any <tests-dir>/*.test.sh; must exit 0).
set -uo pipefail
source "$(dirname "${BASH_SOURCE[0]}")/../../gate-sdk/lib/test-hermetic.sh"

DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"   # canon-kit/
SANDBOX="$(mktemp -d)"
trap 'rm -rf "$SANDBOX"' EXIT
REPO="$SANDBOX/repo"
mkdir -p "$REPO"

fails=0
git -C "$REPO" init -q
git -C "$REPO" -c user.name=t -c user.email=t@example.invalid commit -q --allow-empty -m root

cat >"$REPO/TASK-QUEUE.md" <<'EOF'
# TASK-QUEUE.md — sandbox

## Iteration: fixture

---

## New Features

### live-unit

a unit in flight.

## Technical Debt

## Deferred

## Done

- done-unit

## Lessons Learned
EOF
git -C "$REPO" add TASK-QUEUE.md

record() {  # stdin = the record body; writes it and a knob file naming it, plus any extra knob lines given
    cat >"$REPO/supersessions.txt"
    { echo 'CANON_KIT_SUPERSESSION_FILE = supersessions.txt'; printf '%s\n' "$@"; } >"$SANDBOX/cfg.knobs"
}

check_case() {  # $1=label  $2=want-rc  $3=want-substring  $4..=env assignments
    local label="$1" want="$2" sub="$3"; shift 3
    local out rc
    out="$(cd "$REPO" && gate_env CANON_KIT_KNOB_FILE="$SANDBOX/cfg.knobs" "$@" && gate_run check-supersession "$DIR/checks" 2>&1)"; rc=$?
    if [[ "$rc" -ne "$want" ]]; then
        echo "  FAIL [$label]: want exit $want, got $rc -- $out"; fails=$((fails + 1)); return
    fi
    if [[ -n "$sub" ]] && ! grep -qF -- "$sub" <<<"$out"; then
        echo "  FAIL [$label]: exit $rc OK but output lacks '$sub':"; printf '    %s\n' "$out"
        fails=$((fails + 1))
    fi
}

# The empty knob is the disarmed state, named on the clean line.
: >"$SANDBOX/cfg.knobs"
check_case "empty-knob-disarmed" 0 "not applicable: CANON_KIT_SUPERSESSION_FILE is empty"

# A record knob naming no file is refused; so is a line off the grammar.
echo 'CANON_KIT_SUPERSESSION_FILE = missing.txt' >"$SANDBOX/cfg.knobs"
check_case "record-names-no-file" 2 "no supersession record at missing.txt"
printf '%s\n' 'task: done-unit' 'Path: x' | record
check_case "malformed-line" 2 "supersessions.txt:2: kind 'Path'"

# A consumer kind with no probe configured is refused, since it would read as gone.
printf '%s\n' 'task: done-unit' 'table: legacy_rows' | record
check_case "consumer-kind-unprobed" 2 "CANON_KIT_SUPERSESSION_PROBE_CMD is empty"

# A probe bound that is not a positive integer is refused at the knob table.
printf '%s\n' 'task: done-unit' 'path: gone.txt' | record 'CANON_KIT_SUPERSESSION_PROBE_TIMEOUT = 0'
check_case "non-positive-timeout" 2 "CANON_KIT_SUPERSESSION_PROBE_TIMEOUT must be a positive integer"

# The queue source with nothing at the queue path is no task source.
printf '%s\n' 'task: done-unit' 'path: gone.txt' | record
check_case "no-task-source" 2 "no task source" CANON_KIT_QUEUE_FILE="$SANDBOX/nope.md"

# An unknown slug arms its subjects, and the finding names it unresolved.
echo kept >"$REPO/kept.txt"
git -C "$REPO" add kept.txt
printf '%s\n' 'task: never-filed' 'path: kept.txt' | record
check_case "unknown-slug-arms" 1 "path kept.txt is still present — never-filed unresolved"

# A live binding leaves its subject pending.
printf '%s\n' 'task: live-unit' 'path: kept.txt' | record
check_case "live-pending" 0 "0 subject(s) armed and gone, 1 pending"

# The branch kind reads a local head and a remote-tracking ref of one remote.
git -C "$REPO" branch old-feature
git -C "$REPO" update-ref refs/remotes/origin/old-upstream HEAD
printf '%s\n' 'task: done-unit' 'branch: old-feature' 'branch: old-upstream' | record
check_case "branch-local-present" 1 "branch old-feature is still present — done-unit closed"
check_case "branch-remote-present" 1 "branch old-upstream is still present — done-unit closed"
git -C "$REPO" branch -q -D old-feature
git -C "$REPO" update-ref -d refs/remotes/origin/old-upstream
check_case "branch-gone" 0 "2 subject(s) armed and gone"

# The worktree kind reads git worktree list, the subject relative to the scan root.
git -C "$REPO" worktree add -q "$SANDBOX/old-wt" HEAD 2>/dev/null
printf '%s\n' 'task: done-unit' 'worktree: ../old-wt' | record
check_case "worktree-present" 1 "worktree ../old-wt is still present — done-unit closed"
git -C "$REPO" worktree remove --force "$SANDBOX/old-wt"
check_case "worktree-gone" 0 "1 subject(s) armed and gone"

# The probe command answers a consumer kind, spawned once per armed subject only.
printf '%s\n' 'case "$2" in present-*) echo present ;; gone-*) printf "gone\r\n" ;; slow-*) sleep 5; echo gone ;; noisy-*) echo maybe ;; *) exit 4 ;; esac' >"$REPO/probe.sh"
probe=('CANON_KIT_SUPERSESSION_PROBE_CMD[] = bash' 'CANON_KIT_SUPERSESSION_PROBE_CMD[] = probe.sh')
printf '%s\n' 'task: done-unit' 'table: present-rows' | record "${probe[@]}"
check_case "probe-present" 1 "table present-rows is still present — done-unit closed"
printf '%s\n' 'task: done-unit' 'table: gone-rows' '' 'task: live-unit' 'table: failing-rows' | record "${probe[@]}"
check_case "probe-gone-crlf-and-pending-unspawned" 0 "1 subject(s) armed and gone, 1 pending"
printf '%s\n' 'task: done-unit' 'table: failing-rows' | record "${probe[@]}"
check_case "probe-exits-non-zero" 3 "exited 4"
printf '%s\n' 'task: done-unit' 'table: noisy-rows' | record "${probe[@]}"
check_case "probe-unknown-word" 3 "not one line of 'present' or 'gone'"
printf '%s\n' 'task: done-unit' 'table: slow-rows' | record "${probe[@]}" 'CANON_KIT_SUPERSESSION_PROBE_TIMEOUT = 1'
check_case "probe-outlives-bound" 3 "outlived its 1-second bound"

# Under the lookup command a closed answer arms, the finding naming its class.
printf '%s\n' 'case "$1" in done-*) echo "closed once" ;; *) echo "live reusable" ;; esac' >"$REPO/lookup.sh"
printf '%s\n' 'task: done-unit' 'path: kept.txt' '' 'task: other-unit' 'path: kept.txt' \
    | record 'CANON_KIT_TASK_LOOKUP_CMD[] = bash' 'CANON_KIT_TASK_LOOKUP_CMD[] = lookup.sh'
check_case "lookup-closed-once" 1 "path kept.txt is still present — done-unit closed (once)"

# A record named by an absolute path is held out of the spelling corpus as a relative one is: its own
# spelling line is no hit.
printf '%s\n' 'task: done-unit' 'spelling: zzz-retired-word' | record
echo "CANON_KIT_SUPERSESSION_FILE = $(cd "$REPO" && pwd)/supersessions.txt" >"$SANDBOX/cfg.knobs"
git -C "$REPO" add supersessions.txt
check_case "absolute-record-held-out-of-corpus" 0 "1 subject(s) armed and gone"
printf '%s\n' 'task: done-unit' 'spelling: zzz-retired-word' | record
git -C "$REPO" add supersessions.txt
check_case "relative-record-held-out-of-corpus" 0 "1 subject(s) armed and gone"

# spec: gate-sdk/SPEC.md §Layout and configuration — a record named by a relative path is the designated
# repository's, its subjects probed in the tree as well: the tree holds no such record, the project one.
STATE="$SANDBOX/state"
mkdir -p "$STATE/.workflow"
git -C "$STATE" init -q
cp "$REPO/TASK-QUEUE.md" "$STATE/TASK-QUEUE.md"
printf '%s\n' 'task: done-unit' 'path: kept.txt' >"$STATE/.workflow/gone.txt"
echo 'CANON_KIT_SUPERSESSION_FILE = .workflow/gone.txt' >"$SANDBOX/cfg.knobs"
check_case "undesignated-record-is-the-trees" 2 "no supersession record at .workflow/gone.txt"
check_case "designated-record-is-the-projects" 1 "path kept.txt is still present — done-unit closed" GATE_SDK_PROJECT="$STATE"
printf '%s\n' 'task: done-unit' 'path: gone.txt' >"$STATE/.workflow/gone.txt"
check_case "designated-record-clean" 0 "1 subject(s) armed and gone" GATE_SDK_PROJECT="$STATE"

# spec: canon-kit/SPEC.md §check-supersession — a subject only the record's repository still has is
# present, per built-in kind, and one neither repository has is gone.
git -C "$STATE" -c user.name=t -c user.email=t@example.invalid commit -q --allow-empty -m root
mkdir -p "$STATE/tools"
echo 'reads the zzz-held-word table' >"$STATE/tools/old.sh"
git -C "$STATE" add tools/old.sh
git -C "$STATE" branch held-feature
git -C "$STATE" worktree add -q "$STATE/held-wt" held-feature 2>/dev/null
state_top="$(git -C "$STATE" rev-parse --show-toplevel)"
held_case() {  # $1=label  $2=want-rc  $3=want-substring  $4=subject line
    printf '%s\n' 'task: done-unit' "$4" >"$STATE/.workflow/gone.txt"
    git -C "$STATE" add .workflow/gone.txt
    check_case "$1" "$2" "$3" GATE_SDK_PROJECT="$STATE"
}
held_case "holder-only-path" 1 "path tools/old.sh is still present — done-unit closed; held by $state_top" 'path: tools/old.sh'
held_case "holder-only-spelling" 1 "closed; first at $state_top/tools/old.sh:1" 'spelling: zzz-held-word'
held_case "holder-only-branch" 1 "branch held-feature is still present — done-unit closed; held by $state_top" 'branch: held-feature'
held_case "holder-only-worktree" 1 "worktree held-wt is still present — done-unit closed; held by $state_top" 'worktree: held-wt'
git -C "$STATE" worktree remove --force "$STATE/held-wt"
git -C "$STATE" branch -q -D held-feature
git -C "$STATE" rm -q --cached tools/old.sh
echo 'retires the zzz-held-word table' >"$STATE/tools/SPEC-retire.md"
git -C "$STATE" add tools/SPEC-retire.md
held_case "neither-path" 0 "1 subject(s) armed and gone" 'path: tools/old.sh'
held_case "neither-spelling" 0 "1 subject(s) armed and gone" 'spelling: zzz-held-word'
held_case "neither-branch" 0 "1 subject(s) armed and gone" 'branch: held-feature'
held_case "neither-worktree" 0 "1 subject(s) armed and gone" 'worktree: held-wt'

# spec: canon-kit/SPEC.md §check-supersession — a path is asked only of a tree that can hold it, so an
# absolute one is judged by the tree it stands in, and one outside every tree is a finding naming it.
repo_top="$(git -C "$REPO" rev-parse --show-toplevel)"
outside="$(cd "$SANDBOX" && pwd -P)/outside.txt"
held_case "absolute-in-the-subject-gone" 0 "1 subject(s) armed and gone" "path: $repo_top/gone.txt"
held_case "absolute-in-the-subject-present" 1 "path $repo_top/kept.txt is still present — done-unit closed" "path: $repo_top/kept.txt"
held_case "absolute-in-the-holder-gone" 0 "1 subject(s) armed and gone" "path: $state_top/gone.txt"
held_case "absolute-in-the-holder-present" 1 "path $state_top/tools/SPEC-retire.md is still present — done-unit closed; held by $state_top" "path: $state_top/tools/SPEC-retire.md"
held_case "absolute-in-neither" 1 "path $outside lies outside every repository this run reads" "path: $outside"
held_case "climbing-out-of-both" 1 "path ../outside.txt lies outside every repository this run reads" 'path: ../outside.txt'
# A path climbing out of its tree and back in is that tree's, read as the plain spelling is.
repo_name="$(basename "$repo_top")"
held_case "climbing-back-in-present" 1 "path ../$repo_name/kept.txt is still present — done-unit closed" "path: ../$repo_name/kept.txt"
held_case "climbing-back-in-gone" 0 "1 subject(s) armed and gone" "path: ../$repo_name/gone.txt"
held_case "climbing-back-into-the-holder" 1 "is still present — done-unit closed; held by $state_top" "path: ../$(basename "$state_top")/tools/SPEC-retire.md"
printf '%s\n' 'task: done-unit' "path: ../$repo_name/kept.txt" >"$REPO/lone.txt"
echo 'CANON_KIT_SUPERSESSION_FILE = lone.txt' >"$SANDBOX/cfg.knobs"
check_case "climbing-back-in-one-repository" 1 "path ../$repo_name/kept.txt is still present — done-unit closed"
printf '%s\n' 'task: done-unit' "path: $outside" >"$REPO/lone.txt"
echo 'CANON_KIT_SUPERSESSION_FILE = lone.txt' >"$SANDBOX/cfg.knobs"
check_case "absolute-outside-one-repository" 1 "path $outside lies outside every repository this run reads"
rm "$REPO/lone.txt"
echo 'CANON_KIT_SUPERSESSION_FILE = .workflow/gone.txt' >"$SANDBOX/cfg.knobs"

# A record's repository git cannot read is a failure, never a subject gone.
rm "$STATE/.git/HEAD"
check_case "holder-unreadable" 3 "marks a repository" GATE_SDK_PROJECT="$STATE"

if [[ "$fails" -gt 0 ]]; then
    echo "check-supersession.test.sh: $fails case(s) failed"
    exit 1
fi
echo "check-supersession.test.sh: clean (disarmed + record/grammar/unprobed/timeout/no-source refusals + unknown arms + live pending + branch and worktree kinds + a record named absolute, and one a second repository holds, its subjects present where either repository has them and gone where neither does, a path asked only of a tree that can hold it, one climbing back in included, its repository unreadable refused + probe answers, failures and bound + lookup closed-once)"
exit 0
