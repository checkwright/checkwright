#!/usr/bin/env bash
# spec: gate-sdk/SPEC.md §The non-gate arm — `--run-annotations` end to end through the front end
# against a stub `gh` first on PATH: a two-job run prints in job order and counts, a run with no
# annotations prints the count line alone, a `gh` exiting 1 or replying off shape exits 3 naming the
# call, a hanging one is killed at a one-second bound, the knob naming a stub by path spawns it with
# `api` first, a knob naming no program exits 2 naming it and the knob, and a bad operand exits 2.
# Run by the --run-gate-tests arm.
set -uo pipefail
source "$(dirname "${BASH_SOURCE[0]}")/../../gate-sdk/lib/test-hermetic.sh"

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
RUN="$ROOT/gate-sdk/bin/run-gates.sh"
[[ -x "$RUN" ]] || { echo "run-annotations.test: runner not found: $RUN"; exit 2; }
# shellcheck source=../lib/gate.sh
source "$ROOT/gate-sdk/lib/gate.sh"
if [[ -n "$(gate_exe_suffix)" ]]; then
    echo "run-annotations.test: clean (skipped — its stub gh is an sh script, which a host with an executable suffix cannot start)"
    exit 0
fi

scratch="$(cd -P "$(mktemp -d)" && pwd -P)"
trap 'rm -rf "$scratch"' EXIT

fails=0
fail() { echo "FAIL [$1]: $2"; [[ -n "${3:-}" ]] && printf '%s\n' "$3"; fails=$((fails + 1)); }

repo="$scratch/repo" bin="$scratch/bin" other="$scratch/other"
mkdir -p "$repo" "$bin" "$other"
git -C "$repo" init -q

# spec: gate-sdk/SPEC.md §The non-gate arm — the stub: it logs its argv, then answers per the mode
# file — the job list for an endpoint ending in /jobs, else the annotations of the job id it names
stub() {
    cat >"$1" <<EOF
#!/bin/sh
printf '%s\n' "\$*" >>"$scratch/argv"
mode=\$(cat "$scratch/mode")
case "\$mode" in
    fail) echo "HTTP 404: Not Found" >&2; exit 1 ;;
    hang) sleep 30 ;;
    malformed) echo 'not json'; exit 0 ;;
esac
case "\$3" in
    */jobs*)
        if [ "\$mode" = none ]; then echo '{"total_count":1,"jobs":[{"id":7,"name":"lint"}]}'; exit 0; fi
        echo '{"total_count":2,"jobs":[{"id":7,"name":"lint"}]}'
        echo '{"total_count":2,"jobs":[{"id":8,"name":"build"}]}' ;;
    */check-runs/7/*)
        if [ "\$mode" = none ]; then echo '[]'; exit 0; fi
        printf '%s\n' '[{"annotation_level":"warning","path":"a.sh","start_line":3,"message":"first\\nline"}]' ;;
    */check-runs/8/*)
        echo '[{"annotation_level":"notice","path":".github","start_line":1,"message":"image"},{"annotation_level":"failure","path":"b.rs","start_line":9,"message":"red"}]' ;;
esac
EOF
    chmod +x "$1"
}
stub "$bin/gh"
stub "$other/my-gh"

# spec: gate-sdk/SPEC.md §The non-gate arm — one arm run from the fixture repo, extra environment
# first; stdout in $out, stderr in $err, status in $rc
run() {
    local -a extra=()
    while [[ "${1:-}" == *=* ]]; do extra+=("$1"); shift; done
    : >"$scratch/argv"
    out="$(cd "$repo" && env PATH="$bin:$PATH" "${extra[@]}" bash "$RUN" --run-annotations "$@" 2>"$scratch/stderr")"; rc=$?
    err="$(cat "$scratch/stderr")"
}

echo two >"$scratch/mode"
run 42
want='warning lint: a.sh:3 first line
notice build: .github:1 image
failure build: b.rs:9 red
RUN-ANNOTATIONS: 3 annotation(s) across 2 job(s)'
[[ "$rc" -eq 0 && "$out" == "$want" ]] || fail "two-job" "expected the three lines in job order at exit 0 (exit $rc)" "$out$err"
[[ "$(head -1 "$scratch/argv")" == "api --paginate repos/{owner}/{repo}/actions/runs/42/jobs"* ]] \
    || fail "two-job" "the first call is not the run's job list" "$(cat "$scratch/argv")"
[[ "$(wc -l <"$scratch/argv")" -eq 3 ]] || fail "two-job" "expected 1 plus 2 calls" "$(cat "$scratch/argv")"

echo none >"$scratch/mode"
run 42
[[ "$rc" -eq 0 && "$out" == 'RUN-ANNOTATIONS: 0 annotation(s) across 1 job(s)' ]] \
    || fail "none" "expected the count line alone at exit 0 (exit $rc)" "$out$err"

echo fail >"$scratch/mode"
run 42
[[ "$rc" -eq 3 && "$err" == *"api --paginate repos/{owner}/{repo}/actions/runs/42/jobs"*"exited 1: HTTP 404: Not Found"* ]] \
    || fail "gh-exit" "expected exit 3 naming the call and relaying gh's stderr (exit $rc)" "$err"

echo hang >"$scratch/mode"
start=$SECONDS
run GATE_SDK_RUN_ANNOTATIONS_TIMEOUT=1 42
[[ "$rc" -eq 3 && "$err" == *"outlived its 1-second bound (GATE_SDK_RUN_ANNOTATIONS_TIMEOUT)"* ]] \
    || fail "hang" "expected exit 3 naming the bound (exit $rc)" "$err"
(( SECONDS - start < 20 )) || fail "hang" "the bound did not stop the hanging call"

echo malformed >"$scratch/mode"
run 42
[[ "$rc" -eq 3 && "$err" == *"job list reply of run 42 is not the JSON it names"* ]] \
    || fail "malformed" "expected exit 3 naming the reply (exit $rc)" "$err"

echo two >"$scratch/mode"
run GATE_SDK_GH="$other/my-gh" 42
[[ "$rc" -eq 0 && "$(head -1 "$scratch/argv")" == "api "* && "$out" == *"across 2 job(s)" ]] \
    || fail "by-path" "the stub the knob names by path did not receive api first (exit $rc)" "$(cat "$scratch/argv")$err"

run GATE_SDK_GH=no-such-gh-anywhere 42
[[ "$rc" -eq 2 && "$err" == *"GATE_SDK_GH"*"no-such-gh-anywhere"* ]] \
    || fail "unresolved" "expected exit 2 naming the program and the knob (exit $rc)" "$err"
[[ ! -s "$scratch/argv" ]] || fail "unresolved" "a gh ran"

for bad in 0 x -1 "42 43" --json; do
    # shellcheck disable=SC2086 # the two-operand case splits on purpose
    run $bad
    [[ "$rc" -eq 2 ]] || fail "operand" "'$bad' did not refuse at exit 2 (exit $rc)" "$err"
done
[[ ! -s "$scratch/argv" ]] || fail "operand" "a gh ran for a bad operand"

[[ "$fails" -eq 0 ]] || { echo "run-annotations.test: $fails assertion(s) failed"; exit 1; }
echo "run-annotations.test: clean (a two-job run printed three lines in job order from 1 plus 2 calls, a run with none printed the count alone, a gh exiting 1, hanging past a 1-second bound or replying off shape exited 3 naming the call, a stub named by path received api first, a knob naming no program and five bad operands each exited 2 with no gh run)"
exit 0
