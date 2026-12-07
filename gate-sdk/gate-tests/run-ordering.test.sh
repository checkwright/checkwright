#!/usr/bin/env bash
# spec: gate-sdk/SPEC.md §run-gates — a member's `after=` and `exclusive=` start conditions end to end
# through the front end: a member after a failing one is skipped and named apart from the FAILED
# list, a member after a passing one starts once it ended, two members of one group never overlap
# under four workers, `--only` leaves a prerequisite out, and an `after=` naming a member below or
# none refuses at exit 2 with nothing run, as does a stall bound that is not a positive integer,
# while a set one runs the battery as before. Run by the --run-gate-tests arm.
set -uo pipefail
source "$(dirname "${BASH_SOURCE[0]}")/../../gate-sdk/lib/test-hermetic.sh"

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
RUN="$ROOT/gate-sdk/bin/run-gates.sh"
[[ -x "$RUN" ]] || { echo "run-ordering.test: runner not found: $RUN"; exit 2; }

scratch="$(cd -P "$(mktemp -d)" && pwd -P)"
trap 'rm -rf "$scratch"' EXIT

fails=0
fail() { echo "FAIL [$1]: $2"; [[ -n "${3:-}" ]] && printf '%s\n' "$3"; fails=$((fails + 1)); }

repo="$scratch/repo" gates="$scratch/gates" stamps="$scratch/stamps"
mkdir -p "$repo" "$gates" "$stamps"
printf 'a\n' > "$repo/a.txt"
git -C "$repo" init -q
git -C "$repo" add -A
git -C "$repo" -c user.name=t -c user.email=t@e.invalid commit -qm base

# spec: gate-sdk/SPEC.md §run-gates — one fixture member: its manifest's ordering fields, then its
# body, which records at its start what the stamps dir holds (`<name>.saw`), and marks itself
# running across a short sleep and done after it
member() {
    local name="$1" ordering="$2" verdict="$3"
    { printf '#!/usr/bin/env bash\n'
      printf '# graph: couples=a.txt dir=one valve=none tier=precommit%s\n' "$ordering"
      printf 'cd %q || exit 2\n' "$stamps"
      printf 'ls > %s.saw; touch %s.running; sleep 0.3; rm -f %s.running; touch %s.done\n' "$name" "$name" "$name" "$name"
      printf '%s\n' "$verdict"
    } > "$gates/$name.sh"
    chmod +x "$gates/$name.sh"
}
ran() { [[ -e "$stamps/$1.saw" ]]; }
saw() { grep -qx "$2" "$stamps/$1.saw" 2>/dev/null; }

# spec: gate-sdk/SPEC.md §run-gates — one `--run --json` through the front end over the fixture
# registry, extra environment first; stdout in $out, stderr in $err, status in $rc
run_json() {
    local -a extra=()
    while [[ "${1:-}" == *=* ]]; do extra+=("$1"); shift; done
    rm -f "$stamps"/*
    out="$(cd "$repo" && env GATE_SDK_GATES_DIR="$gates" GATE_SDK_KIT_DIRS="$gates" GATE_SDK_TMP_DIR="$scratch/tmp" \
        "${extra[@]}" bash "$RUN" --run --json "$@" 2>"$scratch/stderr")"; rc=$?
    err="$(cat "$scratch/stderr")"
}

member a '' 'echo "a.txt:1: red"; exit 1'
member b ' after=a' 'echo "B: clean (one file)"'
printf 'a\nb\n' > "$gates/gates.list"
run_json
[[ "$rc" -eq 1 ]] || fail "skip" "expected exit 1, got $rc" "$err"
[[ "$err" == *'  SKIP: b (after a)'* ]] || fail "skip" "stderr lacks b's SKIP line" "$err"
[[ "$err" == *$'1 of 2 gates FAILED: a\n1 skipped: b'* ]] || fail "skip" "the skipped line does not follow a FAILED line naming a alone" "$err"
[[ "$out" == *'{"after":"a","kind":"skipped","name":"b"}'* ]] || fail "skip" "the document lacks b skipped after a" "$out"
ran b && fail "skip" "the skipped member ran"

member a '' 'echo "A: clean (one file)"'
run_json GATE_SDK_JOBS=4
[[ "$rc" -eq 0 ]] || fail "after" "expected exit 0, got $rc" "$err"
ran a && ran b || fail "after" "a member did not run"
saw b a.done || fail "after" "b started before a ended"

run_json --only b
[[ "$rc" -eq 0 && "$out" == *'"members":[{"exit":0,"kind":"pass","name":"b"}]'* ]] \
    || fail "only" "--only b did not run b alone at exit 0 (exit $rc)" "$out"
ran a && fail "only" "the left-out prerequisite ran"

member b ' exclusive=heavy' 'echo "B: clean (one file)"'
member c ' exclusive=heavy' 'echo "C: clean (one file)"'
printf 'a\nb\nc\n' > "$gates/gates.list"
run_json GATE_SDK_JOBS=4
[[ "$rc" -eq 0 ]] || fail "exclusive" "expected exit 0, got $rc" "$err"
ran b && ran c || fail "exclusive" "a group member did not run"
saw b c.running || saw c b.running && fail "exclusive" "two members of one group overlapped"

run_json GATE_SDK_JOBS=4 GATE_SDK_STALL_MINUTES=5
[[ "$rc" -eq 0 ]] || fail "bounded" "expected exit 0 under a stall bound, got $rc" "$err"
ran a && ran b && ran c || fail "bounded" "a member did not run under the bound"

run_json GATE_SDK_STALL_MINUTES=0
[[ "$rc" -eq 2 ]] || fail "stall" "expected exit 2, got $rc" "$err"
[[ "$err" == *"GATE_SDK_STALL_MINUTES must be a positive integer"* ]] || fail "stall" "the refusal does not name the knob" "$err"
[[ -z "$(ls -A "$stamps")" ]] || fail "stall" "a member ran before the refusal"

run_json GATE_SDK_JOBS=4 GATE_SDK_CAP_MINUTES=5
[[ "$rc" -eq 0 ]] || fail "capped" "expected exit 0 under a cap, got $rc" "$err"
ran a && ran b && ran c || fail "capped" "a member did not run under the cap"

run_json GATE_SDK_CAP_MINUTES=0
[[ "$rc" -eq 2 ]] || fail "cap" "expected exit 2, got $rc" "$err"
[[ "$err" == *"GATE_SDK_CAP_MINUTES must be a positive integer"* ]] || fail "cap" "the refusal does not name the knob" "$err"
[[ -z "$(ls -A "$stamps")" ]] || fail "cap" "a member ran before the refusal"

member a ' after=b' 'echo "A: clean (one file)"'
run_json
[[ "$rc" -eq 2 ]] || fail "below" "expected exit 2, got $rc" "$err"
[[ "$err" == *"a's after= names b"* ]] || fail "below" "the refusal does not name both members" "$err"
[[ -z "$(ls -A "$stamps")" ]] || fail "below" "a member ran before the refusal"

member a ' after=nowhere' 'echo "A: clean (one file)"'
run_json
[[ "$rc" -eq 2 ]] || fail "unregistered" "expected exit 2, got $rc" "$err"
[[ "$err" == *"a's after= names nowhere"* ]] || fail "unregistered" "the refusal does not name both" "$err"
[[ -z "$(ls -A "$stamps")" ]] || fail "unregistered" "a member ran before the refusal"

[[ "$fails" -eq 0 ]] || { echo "run-ordering.test: $fails assertion(s) failed"; exit 1; }
echo "run-ordering.test: clean (a member after a failing one was skipped on its own line after FAILED and in the document, one after a passing one started once it ended, two members of one group never overlapped under four workers, --only left the prerequisite out, an after= naming a member below or none refused at exit 2 with nothing run, a stall bound of 5 and a cap of 5 each ran every member to exit 0, and either of 0 refused at exit 2 naming its knob with nothing run)"
exit 0
