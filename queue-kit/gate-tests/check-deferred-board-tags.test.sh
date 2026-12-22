#!/usr/bin/env bash
# spec: queue-kit/SPEC.md §The tag algebra — a `[surface:]` value where another repository holds the
# queue: an entry of either root is valid to both tag-line gates, and one neither has reds
#
# Run by the --run-gate-tests arm (any <tests-dir>/*.test.sh; must exit 0).
set -uo pipefail
source "$(dirname "${BASH_SOURCE[0]}")/../../gate-sdk/lib/test-hermetic.sh"

CHECKS="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)/checks"
SANDBOX="$(mktemp -d)"
trap 'rm -rf "$SANDBOX"' EXIT

fails=0
project="$SANDBOX/project"; work="$SANDBOX/work"
mkdir -p "$project/held-kit" "$work/own-kit"
git init -q "$project"; git init -q "$work"

write_queue() {  # $1=dir  $2=surface
    cat >"$1/TASK-QUEUE.md" <<QUEUE
# TASK-QUEUE.md

## Iteration: demo

## Technical Debt

## Deferred

### one-idea

[cost: iteration/high] [surface: $2] [spec: a-file.md another-word]

its body.

## Done
QUEUE
}

check_case() {  # $1=label  $2=gate  $3=want-rc  $4=want-substring  $5..=env assignments
    local label="$1" gate="$2" want="$3" sub="$4" out rc; shift 4
    out="$(cd "$work" && gate_env "$@" && gate_run "$gate" "$CHECKS" 2>&1)"; rc=$?
    [[ "$rc" -eq "$want" && "$out" == *"$sub"* ]] \
        || { echo "  FAIL [$label]: want exit $want naming '$sub', got $rc -- $out"; fails=$((fails + 1)); }
}

designated=(GATE_SDK_PROJECT="$project" QUEUE_KIT_WRAP_BUDGET=40)
for entry in held-kit own-kit; do
    write_queue "$project" "$entry"
    check_case "tags-$entry" check-deferred-board-tags 0 "DEFERRED-BOARD-TAGS: clean" "${designated[@]}"
    check_case "wrap-$entry" check-queue-wrap 0 "QUEUE-WRAP: clean" "${designated[@]}"
done
write_queue "$project" no-such-kit
both="$(git -C "$project" rev-parse --show-toplevel)"
check_case "tags-neither" check-deferred-board-tags 1 \
    "names no top-level entry of the repository root (read: the subject's root and $both)" "${designated[@]}"
check_case "wrap-neither" check-queue-wrap 1 "over the 40-column budget" "${designated[@]}"

write_queue "$work" held-kit
check_case "tags-one-tree" check-deferred-board-tags 1 "names no top-level entry of the repository root"$'\n' QUEUE_KIT_WRAP_BUDGET=40

if [[ "$fails" -gt 0 ]]; then
    echo "check-deferred-board-tags.test.sh: $fails case(s) failed"
    exit 1
fi
echo "check-deferred-board-tags.test.sh: clean (a surface tag naming an entry of the subject's root or of the queue holder's passes both gates; one neither root has, and one tree judged alone, red)"
exit 0
