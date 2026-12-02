#!/usr/bin/env bash
# spec: gate-sdk/SPEC.md §run-gates — `GATE_SDK_MEMBER_GIT_ENV` end to end through the front end: a
# run aimed from outside the tree with GIT_DIR and GIT_WORK_TREE keeps a member's own repository its
# own under `strip`, keeps today's leak under `inherit`, refuses a git directory discovery cannot
# find, and refuses an unknown value. Run by the --run-gate-tests arm.
set -uo pipefail
source "$(dirname "${BASH_SOURCE[0]}")/../../gate-sdk/lib/test-hermetic.sh"

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
RUN="$ROOT/gate-sdk/bin/run-gates.sh"
[[ -x "$RUN" ]] || { echo "run-locators.test: runner not found: $RUN"; exit 2; }

scratch="$(cd -P "$(mktemp -d)" && pwd -P)"
trap 'rm -rf "$scratch"' EXIT

fails=0
fail() { echo "FAIL [$1]: $2"; [[ -n "${3:-}" ]] && printf '%s\n' "$3"; fails=$((fails + 1)); }

repo="$scratch/repo" gates="$scratch/gates" away="$scratch/away"
mkdir -p "$repo" "$gates" "$away"
printf 'a\n' > "$repo/a.txt"
git -C "$repo" init -q
git -C "$repo" add -A
git -C "$repo" -c user.name=t -c user.email=t@e.invalid commit -qm base

{ printf '#!/usr/bin/env bash\n'
  printf '# graph: couples=a.txt dir=one valve=none tier=precommit\n'
  printf 'touch "%s/ran"\n' "$scratch"
  printf 'own="$TMPDIR/own"\n'
  printf 'git init -q "$own" || exit 3\n'
  printf 'git -C "$own" -c user.name=t -c user.email=t@e.invalid commit -q --allow-empty -m member-commit || exit 3\n'
  printf 'echo "own=$(git -C "$own" rev-parse --absolute-git-dir)"\n'
  printf 'echo "M: clean (committed)"\n'
} > "$gates/m.sh"
chmod +x "$gates/m.sh"
printf 'm\n' > "$gates/gates.list"

# spec: gate-sdk/SPEC.md §run-gates — the front end aimed from $away by the two locators, and its
# stdout+stderr in $out
aimed() {
    local dir="$1" tree="$2" value="$3"
    rm -f "$scratch/ran"
    out="$(cd "$away" && env GIT_DIR="$dir" GIT_WORK_TREE="$tree" GATE_SDK_MEMBER_GIT_ENV="$value" GATE_SDK_VERBOSE=1 \
        GATE_SDK_GATES_DIR="$gates" GATE_SDK_KIT_DIRS="$gates" GATE_SDK_TMP_DIR="$scratch/tmp" bash "$RUN" --run 2>&1)"
}

objects() { find "$repo/.git/objects" -type f | grep -c ''; }

before="$(objects)"
aimed "$repo/.git" "$repo" strip; rc=$?
[[ "$rc" -eq 0 ]] || fail "strip" "expected exit 0, got $rc" "$out"
[[ "$out" == *"own=$scratch/tmp/"*"/own/.git"* ]] || fail "strip" "the member's commit did not land in its own repository" "$out"
[[ "$(git -C "$repo" log -1 --format=%s)" == base ]] || fail "strip" "the aimed repository gained the member's commit"
[[ ! -e "$repo/.git/index.lock" ]] || fail "strip" "the aimed repository holds an index.lock"
[[ "$(objects)" -eq "$before" ]] || fail "strip" "the aimed repository gained an object"

aimed "$repo/.git" "$repo" inherit; rc=$?
[[ "$rc" -eq 0 ]] || fail "inherit" "expected exit 0, got $rc" "$out"
[[ "$(git -C "$repo" log -1 --format=%s)" == member-commit ]] \
    || fail "inherit" "the default no longer passes the locators through: the member's commit missed the aimed repository" "$out"

bare="$scratch/bare.git" wt="$scratch/wt"
mkdir -p "$wt"
printf 'a\n' > "$wt/a.txt"
git init -q --bare "$bare"
aimed "$bare" "$wt" strip; rc=$?
[[ "$rc" -eq 2 ]] || fail "bare" "expected exit 2, got $rc" "$out"
[[ "$out" == *"$bare"* && "$out" == *"finds none"* ]] || fail "bare" "the refusal does not name both directories" "$out"
[[ ! -e "$scratch/ran" ]] || fail "bare" "a member ran before the refusal"

aimed "$repo/.git" "$repo" strpi; rc=$?
[[ "$rc" -eq 2 ]] || fail "value" "expected exit 2, got $rc" "$out"
[[ "$out" == *"GATE_SDK_MEMBER_GIT_ENV must be inherit|strip (got 'strpi')"* ]] || fail "value" "the refusal does not name the knob" "$out"
[[ ! -e "$scratch/ran" ]] || fail "value" "a member ran before the refusal"

[[ "$fails" -eq 0 ]] || { echo "run-locators.test: $fails assertion(s) failed"; exit 1; }
echo "run-locators.test: clean (strip kept the member's commit in its own repository and the aimed one untouched, inherit passed the locators through, a bare git directory and an unknown value refused at exit 2 with no member run)"
exit 0
