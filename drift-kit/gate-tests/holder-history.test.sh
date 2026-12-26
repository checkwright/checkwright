#!/usr/bin/env bash
# The three drift-kit arms that read a lifecycle's history, over a designated project: `--emit
# queue-flow` reads the queue at each iteration start, `--emit trajectory` the state file's and the
# evidence file's versions, and `--emit statistics` the queue at each close, all of them commits of
# the repository holding those files, wherever it stands against the subject. The smoke covers each
# arm over one tree. The arms that read the queue also name a set queue path that names nothing.
#
# Run by the --run-gate-tests arm (any <tests-dir>/*.test.sh; must exit 0).
set -uo pipefail
source "$(dirname "${BASH_SOURCE[0]}")/../../gate-sdk/lib/test-hermetic.sh"

tmp="$(mktemp -d)"
trap 'chmod -R u+rwX "$tmp" 2>/dev/null; rm -rf "$tmp"' EXIT

fails=0
cases=0
work='' project=''
arm_case() {  # $1=label  $2=arm  $3=want-rc  $4=want-line, an extended regex  $5..=NAME=VALUE
    local label="$1" arm="$2" want="$3" line="$4" out rc; shift 4
    cases=$((cases + 1))
    out="$(cd "$work" && gate_env "$@" && gate_arm_run --emit "$arm" 2>&1)"; rc=$?
    if [[ "$rc" -ne "$want" ]] || ! grep -qE -- "$line" <<<"$out"; then
        echo "  FAIL [$label]: want exit $want and a line matching '$line', got $rc -- $out"; fails=$((fails + 1))
    fi
}
history_of() {  # $1=repository — two iterations: the first closed, filing two tasks and draining one
    local head
    mkdir -p "$1/.workflow"
    printf '# Q\n## Deferred\n### a\nx\n## Done\n' >"$1/TASK-QUEUE.md"; gate_pair_commit "$1"
    head="$(git -C "$1" rev-parse HEAD)"
    printf '# h\n---\nalpha scope s1 2026-01-01 %s\n' "$head" >"$1/.workflow/WORKFLOW-STATE.txt"; gate_pair_commit "$1"
    printf '# Q\n## Deferred\n### b\nFiled 2026-01-01.\n### c\nx\n## Done\n- a\n' >"$1/TASK-QUEUE.md"
    printf 'alpha suite_a sha256=00 pass=3 fail=0 1s 2026-01-02 none\n' >"$1/.workflow/validate-evidence.txt"
    printf 'alpha close s2 2026-01-02 %s\n' "$head" >>"$1/.workflow/WORKFLOW-STATE.txt"; gate_pair_commit "$1"
    head="$(git -C "$1" rev-parse HEAD)"
    printf '# h\n---\nbeta scope s3 2026-01-03 %s\n' "$head" >"$1/.workflow/WORKFLOW-STATE.txt"; gate_pair_commit "$1"
}

flow='^alpha filed 2 drained 1$'
row='^\| alpha \|.* 1s clean \|'
age='^  deferred age: charted$'
metric="DRIFT_KIT_METRIC_DIR=$tmp/metric"
gate_pair "$tmp/pair" outside-any-repository
history_of "$work"
arm_case "one tree: queue-flow" queue-flow 0 "$flow"
arm_case "one tree: trajectory" trajectory 0 "$row"
arm_case "one tree: statistics" statistics 0 "$age" "$metric"
for arm in queue-flow iteration-cost statistics drift-report; do
    arm_case "a set queue path that names nothing: $arm" "$arm" 0 '^drift-kit: DRIFT_KIT_QUEUE_FILE names nothing on disk: .*GONE\.md$' DRIFT_KIT_QUEUE_FILE=GONE.md "$metric"
done
for shape in sibling nested-project nested-worktree submodule-project nested-subject submodule-subject linked-worktree; do
    gate_pair "$tmp/pair" "$shape"
    history_of "$project"
    s="$project/.workflow/WORKFLOW-STATE.txt"
    arm_case "$shape: queue-flow" queue-flow 0 "$flow" GATE_SDK_PROJECT="$project"
    arm_case "$shape: trajectory" trajectory 0 "$row" GATE_SDK_PROJECT="$project"
    arm_case "$shape: statistics" statistics 0 "$age" GATE_SDK_PROJECT="$project" "$metric"
    arm_case "$shape: statistics, absolute rows" statistics 0 "$age" DRIFT_KIT_TRAJECTORY_SURFACES="$s" DRIFT_KIT_STATE_FILE="$s" DRIFT_KIT_QUEUE_FILE="$project/TASK-QUEUE.md" "$metric"
    arm_case "$shape: queue-flow, absolute rows" queue-flow 0 "$flow" DRIFT_KIT_STATE_FILE="$s" DRIFT_KIT_QUEUE_FILE="$project/TASK-QUEUE.md"
    arm_case "$shape: trajectory, absolute rows" trajectory 0 "$row" DRIFT_KIT_TRAJECTORY_SURFACES="$s $project/.workflow/validate-evidence.txt"
done

# A file a third repository holds has no history in the state file's, whose own file of that name is not it.
gate_pair "$tmp/pair" nested-project
history_of "$project"
git init -q "$tmp/third"; mkdir -p "$tmp/third/.workflow"; history_of "$tmp/third"
arm_case "a queue in a third repository" queue-flow 0 '^n/a \(queue absent at ' DRIFT_KIT_STATE_FILE="$project/.workflow/WORKFLOW-STATE.txt" DRIFT_KIT_QUEUE_FILE="$tmp/third/TASK-QUEUE.md"
arm_case "a queue in a third repository: statistics" statistics 0 '^  deferred age: n/a \(no charted close commit' DRIFT_KIT_TRAJECTORY_SURFACES="$project/.workflow/WORKFLOW-STATE.txt" DRIFT_KIT_STATE_FILE="$project/.workflow/WORKFLOW-STATE.txt" DRIFT_KIT_QUEUE_FILE="$tmp/third/TASK-QUEUE.md" "$metric"
arm_case "an evidence file in a third repository" trajectory 0 '^\| alpha \|.*\| n/a \(pre-evidence-kit\) \|' DRIFT_KIT_TRAJECTORY_SURFACES="$project/.workflow/WORKFLOW-STATE.txt $tmp/third/.workflow/validate-evidence.txt"

# With no repository holding the project each arm prints its own n/a, and one git cannot read is a tool error to queue-flow and a refusal to trajectory.
gate_pair "$tmp/pair" outside-any-repository
arm_case "outside any repository: queue-flow" queue-flow 0 '^n/a \(no committed state file' GATE_SDK_PROJECT="$project"
arm_case "outside any repository: trajectory" trajectory 0 'n/a \(no ' GATE_SDK_PROJECT="$project"
gate_pair "$tmp/pair" nested-project
rm -rf "$project/.git"; printf 'gitdir: %s/absent\n' "$tmp" >"$project/.git"
arm_case "nested, unreadable: queue-flow" queue-flow 3 'marks a repository' GATE_SDK_PROJECT="$project"
arm_case "nested, unreadable: trajectory" trajectory 2 'marks a repository' GATE_SDK_PROJECT="$project"

if [[ "$fails" -gt 0 ]]; then
    echo "holder-history.test.sh: $fails case(s) failed"
    exit 1
fi
echo "holder-history.test.sh: clean (queue-flow, trajectory and statistics read the history of the repository holding the project, a sibling, nested, submodule or linked-worktree one, designated or spelled absolute, and the queue's readers name a set queue path that names nothing, $cases cases)"
