#!/usr/bin/env bash
# spec: gate-sdk/SPEC.md §run-gates — `GATE_SDK_MEMBER_GIT_ENV` and `GATE_SDK_MEMBER_TMP_ENV` end to
# end through the front end: a run aimed from outside the tree with GIT_DIR and GIT_WORK_TREE keeps a
# member's own repository its own under `strip`, keeps today's leak under `inherit`, drops every
# `GIT_` name under `prefix`, refuses a git directory discovery cannot find, and refuses an unknown
# value; a named temp variable lands under the run scratch and a `GIT_` one refuses. A
# `GATE_SDK_RUN_SCRATCH_DIR` apart from the tmp dir holds the run scratch alone, and a failed arm
# names the gates-dir locator where it is unset and its default is no directory. Run by the
# --run-gate-tests arm.
set -uo pipefail
source "$(dirname "${BASH_SOURCE[0]}")/../../gate-sdk/lib/test-hermetic.sh"

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
RUN="$ROOT/gate-sdk/bin/run-gates.sh"
[[ -x "$RUN" ]] || { echo "run-locators.test: runner not found: $RUN"; exit 2; }

scratch="$(cd -P "$(mktemp -d)" && pwd -P)"
trap 'rm -rf "$scratch"' EXIT

fails=0
fail() { echo "FAIL [$1]: $2"; [[ -n "${3:-}" ]] && printf '%s\n' "$3"; fails=$((fails + 1)); }

repo="$scratch/repo" gates="$scratch/gates" zgates="$scratch/zgates" away="$scratch/away"
mkdir -p "$repo" "$gates" "$zgates" "$away"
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
# spec: gate-sdk/SPEC.md §run-gates — the second member writes nothing to git, since `prefix` drops
# the suite's hermetic git configuration
{ printf '#!/usr/bin/env bash\n'
  printf '# graph: couples=a.txt dir=one valve=none tier=precommit\n'
  printf 'touch "%s/ran"\n' "$scratch"
  printf 'echo "zz=${GIT_ZZ-unset}"\n'
  printf 'echo "cache=${XDG_CACHE_HOME-unset}"\n'
  printf 'echo "Z: clean (printed)"\n'
} > "$zgates/z.sh"
cp "$zgates/z.sh" "$gates/z.sh"
chmod +x "$gates/m.sh" "$gates/z.sh" "$zgates/z.sh"
printf 'm\nz\n' > "$gates/gates.list"
printf 'z\n' > "$zgates/gates.list"

# spec: gate-sdk/SPEC.md §run-gates — the front end aimed from $away by the two locators with GIT_ZZ
# exported, over the registry in $4 (default $gates) under the temp list in $5, its stdout+stderr in $out
aimed() {
    local dir="$1" tree="$2" value="$3" reg="${4:-$gates}" tmp_env="${5:-}"
    rm -f "$scratch/ran"
    out="$(cd "$away" && env GIT_DIR="$dir" GIT_WORK_TREE="$tree" GIT_ZZ=1 GATE_SDK_MEMBER_GIT_ENV="$value" \
        GATE_SDK_MEMBER_TMP_ENV="$tmp_env" GATE_SDK_VERBOSE=1 \
        GATE_SDK_GATES_DIR="$reg" GATE_SDK_KIT_DIRS="$reg" GATE_SDK_TMP_DIR="$scratch/tmp" bash "$RUN" --run 2>&1)"
}

# spec: gate-sdk/SPEC.md §run-gates — a commit's detached `git maintenance` holds a lock there a while
objects() { find "$repo/.git/objects" -type f ! -name '*.lock' | grep -c ''; }

before="$(objects)"
aimed "$repo/.git" "$repo" strip; rc=$?
[[ "$rc" -eq 0 ]] || fail "strip" "expected exit 0, got $rc" "$out"
[[ "$out" == *"own=$scratch/tmp/"*"/own/.git"* ]] || fail "strip" "the member's commit did not land in its own repository" "$out"
[[ "$(git -C "$repo" log -1 --format=%s)" == base ]] || fail "strip" "the aimed repository gained the member's commit"
[[ ! -e "$repo/.git/index.lock" ]] || fail "strip" "the aimed repository holds an index.lock"
[[ "$(objects)" -eq "$before" ]] || fail "strip" "the aimed repository gained an object"
[[ "$out" == *"zz=1"* ]] || fail "strip" "strip removed a GIT_ name outside the locators" "$out"

aimed "$repo/.git" "$repo" prefix "$zgates"; rc=$?
[[ "$rc" -eq 0 ]] || fail "prefix" "expected exit 0, got $rc" "$out"
[[ "$out" == *"zz=unset"* ]] || fail "prefix" "an exported GIT_ZZ reached the member" "$out"
[[ "$(git -C "$repo" log -1 --format=%s)" == base && "$(objects)" -eq "$before" ]] \
    || fail "prefix" "the aimed repository moved" "$out"

aimed "$repo/.git" "$repo" inherit "$zgates" XDG_CACHE_HOME; rc=$?
[[ "$rc" -eq 0 ]] || fail "tmp-env" "expected exit 0, got $rc" "$out"
[[ "$out" == *"cache=$scratch/tmp/"* ]] || fail "tmp-env" "XDG_CACHE_HOME does not lie under the run scratch" "$out"

rm -rf "$scratch/tmp"
export GATE_SDK_RUN_SCRATCH_DIR="$scratch/ram"
aimed "$repo/.git" "$repo" inherit "$zgates" XDG_CACHE_HOME; rc=$?
[[ "$rc" -eq 0 ]] || fail "run-dir" "expected exit 0, got $rc" "$out"
[[ "$out" == *"cache=$scratch/ram/checkwright-run."* ]] || fail "run-dir" "a member's private directory does not lie in the named run-scratch dir" "$out"
[[ "$(ls -A "$scratch/ram")" == .gitignore ]] || fail "run-dir" "the run left something in the run-scratch dir" "$(ls -A "$scratch/ram")"
[[ -f "$scratch/tmp/gate-timings.txt" ]] || fail "run-dir" "the timings left the tmp dir" "$(ls -A "$scratch/tmp")"

for spelled in . ./ sub/.. "$repo"; do
    export GATE_SDK_RUN_SCRATCH_DIR="$spelled"
    mkdir -p "$repo/sub"
    out="$(cd "$repo" && env GATE_SDK_GATES_DIR="$zgates" GATE_SDK_KIT_DIRS="$zgates" GATE_SDK_TMP_DIR="$scratch/tmp" bash "$RUN" --run 2>&1)"; rc=$?
    [[ "$rc" -eq 3 ]] || fail "run-dir-root" "'$spelled': expected exit 3, got $rc" "$out"
    [[ "$out" == *"is the root of the work tree"* ]] || fail "run-dir-root" "'$spelled': the refusal does not say why" "$out"
    [[ ! -e "$repo/.gitignore" ]] || fail "run-dir-root" "'$spelled': the work tree's root was made to ignore itself"
    rm -f "$repo/.gitignore"
done

export GATE_SDK_RUN_SCRATCH_DIR=""
aimed "$repo/.git" "$repo" inherit "$zgates" XDG_CACHE_HOME; rc=$?
[[ "$rc" -eq 0 && "$out" == *"cache=$scratch/tmp/checkwright-run."* ]] || fail "run-dir-empty" "an empty knob did not take the tmp dir (exit $rc)" "$out"

ln -s "$scratch/nowhere" "$scratch/dangling"
export GATE_SDK_RUN_SCRATCH_DIR="$scratch/dangling"
aimed "$repo/.git" "$repo" inherit "$zgates"; rc=$?
[[ "$rc" -eq 3 && "$out" == *"$scratch/dangling is a link to $scratch/nowhere, which does not exist"* ]] || fail "run-dir-dangling" "the refusal does not name the missing target (exit $rc)" "$out"
[[ ! -e "$scratch/nowhere" ]] || fail "run-dir-dangling" "the directory was made through the link"
unset GATE_SDK_RUN_SCRATCH_DIR

out="$(cd "$repo" && env GATE_SDK_GATES_DIR="$zgates" GATE_SDK_KIT_DIRS="$zgates" GATE_SDK_TMP_DIR="$repo" bash "$RUN" --run 2>&1)"; rc=$?
[[ "$rc" -eq 0 ]] || fail "tmp-dir-root" "expected exit 0, got $rc" "$out"
[[ ! -e "$repo/.gitignore" ]] || fail "tmp-dir-root" "the work tree's root was made to ignore itself"
rm -f "$repo/.gitignore" "$repo/gate-timings.txt"

aimed "$repo/.git" "$repo" inherit "$zgates" GIT_DIR; rc=$?
[[ "$rc" -eq 2 ]] || fail "tmp-env-git" "expected exit 2, got $rc" "$out"
[[ "$out" == *"GATE_SDK_MEMBER_TMP_ENV names GIT_DIR"* ]] || fail "tmp-env-git" "the refusal does not name the knob" "$out"
[[ ! -e "$scratch/ran" ]] || fail "tmp-env-git" "a member ran before the refusal"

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
[[ "$out" == *"GATE_SDK_MEMBER_GIT_ENV must be inherit|strip|prefix (got 'strpi')"* ]] || fail "value" "the refusal does not name the knob" "$out"
[[ ! -e "$scratch/ran" ]] || fail "value" "a member ran before the refusal"

# spec: gate-sdk/SPEC.md §The knob file — a failed arm names the unset gates-dir locator where its
# default is no directory, and says nothing once either is mended
elsewhere="$scratch/elsewhere"
mkdir -p "$elsewhere"
git init -q "$elsewhere"
ceiling() { out="$(cd "$elsewhere" && env -u GATE_SDK_GATES_DIR "$@" bash "$RUN" --emit always-loaded --ceiling 2>&1)"; }
ceiling; rc=$?
[[ "$rc" -ne 0 && "$out" == *"help: GATE_SDK_GATES_DIR is unset and "*"scripts, where the knob files are looked for, is no directory"* ]] \
    || fail "gates-dir-help" "a failure on defaults alone does not name the locator (rc=$rc)" "$out"
mkdir -p "$elsewhere/tools"
ceiling GATE_SDK_GATES_DIR=tools; rc=$?
[[ "$rc" -ne 0 && "$out" != *"GATE_SDK_GATES_DIR is unset"* ]] || fail "gates-dir-set" "a set locator is still called unset (rc=$rc)" "$out"
mkdir -p "$elsewhere/scripts"
ceiling; rc=$?
[[ "$rc" -ne 0 && "$out" != *"GATE_SDK_GATES_DIR is unset"* ]] || fail "gates-dir-there" "a default that is there is still called missing (rc=$rc)" "$out"

[[ "$fails" -eq 0 ]] || { echo "run-locators.test: $fails assertion(s) failed"; exit 1; }
echo "run-locators.test: clean (strip kept the member's commit in its own repository and the aimed one untouched and let GIT_ZZ through, prefix dropped it, a named temp variable landed under the run scratch and a GIT_ one refused, a run-scratch dir named apart held the run scratch and nothing else, one naming the work tree's root or a link to nothing was refused at exit 3 and an empty one took the tmp dir, a tmp dir at that root wrote no ignore file, inherit passed the locators through, a bare git directory and an unknown value refused at exit 2 with no member run, and a failed arm named the unset gates-dir locator only where its default was no directory)"
exit 0
