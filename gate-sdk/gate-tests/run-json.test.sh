#!/usr/bin/env bash
# spec: gate-sdk/SPEC.md §run-gates — `--run --json` end to end through the front end: on a registry
# with a passing, a failing and a not-applicable member, stdout is the one run document whose verdict
# is fail, stderr carries the failing member's banner, and the status is 1. A named not-applicable
# member is an error under the requirement and green without it, and a `--for` run ignores the
# requirement. Run by the --run-gate-tests arm.
set -uo pipefail
source "$(dirname "${BASH_SOURCE[0]}")/../../gate-sdk/lib/test-hermetic.sh"

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
RUN="$ROOT/gate-sdk/bin/run-gates.sh"
[[ -x "$RUN" ]] || { echo "run-json.test: runner not found: $RUN"; exit 2; }

scratch="$(cd -P "$(mktemp -d)" && pwd -P)"
trap 'rm -rf "$scratch"' EXIT

fails=0
fail() { echo "FAIL [$1]: $2"; [[ -n "${3:-}" ]] && printf '%s\n' "$3"; fails=$((fails + 1)); }

repo="$scratch/repo" gates="$scratch/gates"
mkdir -p "$repo" "$gates"
printf 'a\n' > "$repo/a.txt"
printf 'n\n' > "$repo/n.txt"
git -C "$repo" init -q
git -C "$repo" add -A
git -C "$repo" -c user.name=t -c user.email=t@e.invalid commit -qm base

{ printf '#!/usr/bin/env bash\n'
  printf '# graph: couples=a.txt dir=one valve=none tier=precommit\n'
  printf 'echo "A: clean (one file)"\n'
} > "$gates/a.sh"
{ printf '#!/usr/bin/env bash\n'
  printf '# graph: couples=a.txt dir=one valve=none tier=precommit\n'
  printf 'echo "a.txt:1: red"; exit 1\n'
} > "$gates/b.sh"
{ printf '#!/usr/bin/env bash\n'
  printf '# graph: couples=n.txt dir=one valve=none tier=precommit\n'
  printf 'echo "N: clean (not applicable: N_GLOBS is unset)"\n'
} > "$gates/n.sh"
chmod +x "$gates/a.sh" "$gates/b.sh" "$gates/n.sh"
printf 'a\nb\nn\n' > "$gates/gates.list"

# spec: gate-sdk/SPEC.md §run-gates — one `--run --json` through the front end over the fixture
# registry, extra environment first; stdout in $out, stderr in $err, status in $rc
run_json() {
    local -a extra=()
    while [[ "${1:-}" == *=* ]]; do extra+=("$1"); shift; done
    out="$(cd "$repo" && env GATE_SDK_GATES_DIR="$gates" GATE_SDK_KIT_DIRS="$gates" GATE_SDK_TMP_DIR="$scratch/tmp" \
        "${extra[@]}" bash "$RUN" --run --json "$@" 2>"$scratch/stderr")"; rc=$?
    err="$(cat "$scratch/stderr")"
}

run_json
[[ "$rc" -eq 1 ]] || fail "status" "expected exit 1, got $rc" "$err"
lines="$(printf '%s\n' "$out" | grep -c '')"
[[ "$lines" -eq 1 ]] || fail "one document" "stdout holds $lines lines, not the document alone" "$out"
[[ "$out" == '{"contract":"1.3.0",'*'}' ]] || fail "one document" "stdout is not one contract 1.3.0 object" "$out"
[[ "$out" == *'"members":[{"exit":0,"kind":"pass","name":"a"},{"exit":1,"kind":"fail","name":"b"},{"exit":0,"kind":"notApplicable","name":"n"}],"omitted":[],'* ]] \
    || fail "members" "the members are not a pass, a fail and a notApplicable in gate-set order" "$out"
[[ "$out" == *'"scope":"registry","verdict":"fail"}' ]] || fail "verdict" "the verdict is not fail on a registry run" "$out"
[[ "$err" == *'===== b ====='* && "$err" == *'FAIL: b (exit 1)'* ]] || fail "stderr" "stderr lacks the failing member's banner" "$err"
[[ "$err" == *'1 of 3 gates FAILED: b'* ]] || fail "stderr" "stderr lacks the summary" "$err"

run_json --require-applicable --only n
[[ "$rc" -eq 3 ]] || fail "required" "expected exit 3, got $rc" "$err"
[[ "$out" == *'"members":[{"error":"notApplicable","exit":0,"kind":"error","name":"n"}],'* && "$out" == *'"scope":"only","verdict":"error"}' ]] \
    || fail "required" "the named not-applicable member is not an error at verdict error" "$out"
[[ "$err" == *'  FAIL: n (not applicable, required)'* ]] || fail "required" "stderr lacks the required verdict line" "$err"

run_json --only n
[[ "$rc" -eq 0 && "$out" == *'"members":[{"exit":0,"kind":"notApplicable","name":"n"}],'* ]] \
    || fail "unrequired" "without the option the named member is not notApplicable at exit 0 (exit $rc)" "$out"

run_json GATE_SDK_REQUIRE_APPLICABLE=on --for n.txt
[[ "$rc" -eq 0 && "$out" == *'"kind":"notApplicable","name":"n"}'* ]] \
    || fail "for" "the knob reached a --for run (exit $rc)" "$out"

# spec: gate-sdk/SPEC.md §Layout and configuration — a registry saved with CRLF line ends and a byte-order mark gates as its LF twin does
run_json; lf_out="$out" lf_rc="$rc"
printf '\xef\xbb\xbfa\r\nb\r\nn\r\n' > "$gates/gates.list"
run_json
[[ "$rc" -eq "$lf_rc" && "$out" == "$lf_out" && "$err" != *'malformed line'* ]] \
    || fail "crlf" "the CRLF registry did not run as its LF twin (exit $rc, want $lf_rc)" "$out
$err"
printf 'a\nb\nn\n' > "$gates/gates.list"

[[ "$fails" -eq 0 ]] || { echo "run-json.test: $fails assertion(s) failed"; exit 1; }
echo "run-json.test: clean (--run --json printed one contract 1.3.0 document with a pass, a fail and a notApplicable member at verdict fail and exit 1, the transcript on stderr; a required named member was an error at exit 3, unrequired it passed, and the knob left a --for run at exit 0)"
exit 0
