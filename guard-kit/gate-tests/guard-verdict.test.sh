#!/usr/bin/env bash
# spec: guard-kit/SPEC.md §guard-verdict — the arm prints the decision class and the hook's own streams for one command, asked in the decision table's sandbox or in the tree, of the running binary or the one --bin names, and files nothing as friction. Every case is a property of the seam — argv, stdin, a real child and the scratch dir — which the crate's unit tests cannot see; the grammar, the stdin trim and the rendering are pinned in the module's own tests.
set -uo pipefail
source "$(dirname "${BASH_SOURCE[0]}")/../../gate-sdk/lib/test-hermetic.sh"

fails=0
assert_rc()    { [[ "$2" -eq "$3" ]] || { echo "FAIL [$1]: expected exit $3, got $2"; fails=$((fails + 1)); }; }
assert_first() { [[ "$(head -n 1 <<<"$3")" == "$2" ]] || { echo "FAIL [$1]: expected first line '$2', got: $3"; fails=$((fails + 1)); }; }
assert_has()   { grep -qF -- "$2" <<<"$3" || { echo "FAIL [$1]: expected present: $2"; fails=$((fails + 1)); }; }

sandboxes=()
trap 'rm -rf "${sandboxes[@]}"' EXIT

# One case: a `git init` sandbox of its own, the scratch dir and the friction log pinned into it.
verdict() {  # $1=case  $2.. = the arm's argv; stdin passes through
    local sb; sb="$(mktemp -d)"; sandboxes+=("$sb")
    git -C "$sb" init -q
    mkdir -p "$sb/.tmp"
    printf 'seed\n' >"$sb/friction.log"
    SB="$sb"
    out="$(cd "$sb" && gate_env GATE_SDK_TMP_DIR="$sb/.tmp" GUARD_KIT_LOG="$sb/friction.log" && gate_arm_run --guard-verdict "${@:2}" 2>&1)"
    rc=$?
}

verdict sandbox-block --sandbox -- 'cd deploy && ls'
assert_rc sandbox-block "$rc" 0
assert_first sandbox-block block "$out"
assert_has sandbox-block "don't use 'cd' in a compound command" "$out"

verdict sandbox-allow --sandbox -- 'touch .tmp/a.txt'
assert_rc sandbox-allow "$rc" 0
assert_first sandbox-allow allow "$out"
assert_has sandbox-allow '"permissionDecision":"allow"' "$out"

verdict sandbox-fallthrough --sandbox -- 'git status'
assert_rc sandbox-fallthrough "$rc" 0
[[ "$out" == fallthrough ]] || { echo "FAIL [sandbox-fallthrough]: expected 'fallthrough' alone, got: $out"; fails=$((fails + 1)); }

verdict stdin --sandbox --stdin <<<'cd deploy && ls'
assert_rc stdin "$rc" 0
assert_first stdin block "$out"

verdict substitution --sandbox -- 'bash @ROOT@/scripts/check-foo.sh'
assert_rc substitution "$rc" 0
assert_first substitution rewrite "$out"

verdict bin --sandbox --bin "$GATE_SDK_NATIVE_BIN" -- 'cd deploy && ls'
assert_rc bin "$rc" 0
assert_first bin block "$out"
printf 'not a binary\n' >"$SB/plain"
verdict bin-not-executable --sandbox --bin "$SB/plain" -- 'git status'
assert_rc bin-not-executable "$rc" 2

verdict in-tree-no-friction -- 'git status'
assert_rc in-tree-no-friction "$rc" 0
assert_first in-tree-no-friction fallthrough "$out"
[[ "$(cat "$SB/friction.log")" == seed ]] || { echo "FAIL [in-tree-no-friction]: the pinned friction log changed"; fails=$((fails + 1)); }
left="$(find "$SB/.tmp" -mindepth 1 ! -name .gitignore 2>/dev/null)"
[[ -z "$left" ]] || { echo "FAIL [in-tree-no-friction]: the arm left a file beside the scratch dir's own ignore file: $left"; fails=$((fails + 1)); }

scoped="$(mktemp -d)"; sandboxes+=("$scoped")
printf 'GUARD_KIT_CHILD_ONLY_RULES[] = cd_compound\n' >"$scoped/scope.knobs"
export GUARD_KIT_KNOB_FILE="$scoped/scope.knobs"
verdict scoped-main -- 'cd deploy && ls'
assert_rc scoped-main "$rc" 0
assert_first scoped-main fallthrough "$out"
verdict scoped-child --child -- 'cd deploy && ls'
assert_rc scoped-child "$rc" 0
assert_first scoped-child block "$out"
unset GUARD_KIT_KNOB_FILE

printf 'GUARD_KIT_OFF_RULES[] = cd_compound\n' >"$scoped/off.knobs"
export GUARD_KIT_KNOB_FILE="$scoped/off.knobs"
verdict off-in-tree -- 'cd deploy && ls'
assert_rc off-in-tree "$rc" 0
assert_first off-in-tree fallthrough "$out"
verdict off-sandboxed --sandbox -- 'cd deploy && ls'
assert_rc off-sandboxed "$rc" 0
assert_first off-sandboxed block "$out"
unset GUARD_KIT_KNOB_FILE

outer="$(mktemp -d)"; sandboxes+=("$outer")
git -C "$outer" init -q
export GIT_DIR="$outer/.git" GIT_WORK_TREE="$outer"
verdict locators-sandboxed --sandbox -- 'cd deploy && ls'
unset GIT_DIR GIT_WORK_TREE
assert_rc locators-sandboxed "$rc" 0
assert_first locators-sandboxed block "$out"

poll='while true; do gh api repos/o/r/issues/1/comments --jq .[].body; sleep 30; done'
verdict monitor-foreground --sandbox --monitor -- "$poll"
assert_first monitor-foreground fallthrough "$out"
export GUARD_KIT_MONITOR=background
verdict monitor-background --sandbox --monitor -- "$poll"
unset GUARD_KIT_MONITOR
assert_first monitor-background block "$out"

export GATE_SDK_RUN_SCRATCH_DIR="$outer/ram"
verdict run-scratch-apart --sandbox -- 'touch .tmp/a.txt'
unset GATE_SDK_RUN_SCRATCH_DIR
assert_rc run-scratch-apart "$rc" 0
assert_first run-scratch-apart allow "$out"
[[ "$(<"$SB/.tmp/.gitignore")" == '*' ]] || { echo "FAIL [run-scratch-apart]: the tmp dir does not ignore itself"; fails=$((fails + 1)); }

# a declared child, asked from a main checkout holding a linked worktree; the redirect's target is
# ignored there, so an undeclared child is let through and only the declared root refuses it
rooted="$(cd "$(mktemp -d)" && pwd -P)"; sandboxes+=("$rooted")
git -C "$rooted" init -q -b main
printf '.tmp/\nwt/\ncache/\n' >"$rooted/.gitignore"
mkdir -p "$rooted/.tmp" "$rooted/docs"
printf 'x\n' >"$rooted/docs/a.md"
git -C "$rooted" -c user.email=t@example.invalid -c user.name=t add -A
git -C "$rooted" -c user.email=t@example.invalid -c user.name=t commit -qm seed
git -C "$rooted" worktree add -q -b wt-branch "$rooted/wt" HEAD
as_child() {  # $1 = the command  $2.. = the flags beside --child
    out="$(cd "$rooted" && gate_env GATE_SDK_TMP_DIR="$rooted/.tmp" GUARD_KIT_LOG="$rooted/.tmp/friction.log" && gate_arm_run --guard-verdict --child "${@:2}" -- "$1" 2>&1)"
    rc=$?
}
passes() { [[ "$(head -n 1 <<<"$2")" != block ]] || { echo "FAIL [$1]: blocked: $2"; fails=$((fails + 1)); }; }
as_child 'echo x > cache/new.md'
assert_rc undeclared-into-main "$rc" 0
passes undeclared-into-main "$out"
as_child 'echo x > cache/new.md' --confinement-root "$rooted/wt"
assert_rc declared-into-main "$rc" 0
assert_first declared-into-main block "$out"
assert_has declared-into-main "outside the root this session's dispatch declared ($rooted/wt)" "$out"
as_child 'echo x > cache/new.md' --confinement-root "@ROOT@/wt"
assert_first declared-substituted block "$out"
assert_has declared-substituted "outside the root this session's dispatch declared ($rooted/wt)" "$out"
as_child 'echo x > wt/cache/new.md' --confinement-root "$rooted/wt"
assert_rc declared-under-root "$rc" 0
passes declared-under-root "$out"
as_child 'echo x > cache/new.md' --confinement-root wt
assert_first declared-relative block "$out"
assert_has declared-relative "declares its confinement root malformed" "$out"
left="$(find "$rooted/.tmp" -name '*.jsonl')"
[[ -z "$left" ]] || { echo "FAIL [declared-transcript]: the arm left a transcript: $left"; fails=$((fails + 1)); }

verdict root-without-child --confinement-root /w -- 'git status'
assert_rc root-without-child "$rc" 2
assert_has root-without-child "--confinement-root without --child" "$out"

for refused in none surplus dash stdin-operand; do
    case "$refused" in
        none) verdict "refuse-$refused" ;;
        surplus) verdict "refuse-$refused" a b ;;
        dash) verdict "refuse-$refused" -x -- a ;;
        stdin-operand) verdict "refuse-$refused" --stdin a </dev/null ;;
    esac
    assert_rc "refuse-$refused" "$rc" 2
    assert_has "refuse-$refused" "usage: checkwright-gates --guard-verdict" "$out"
done

[[ "$fails" -eq 0 ]] || { echo "guard-verdict.test: $fails assertion(s) failed"; exit 1; }
echo "guard-verdict.test: clean (block, allow, fall-through and rewrite answered in the sandbox, from an operand and from stdin; --bin asks the named binary and refuses a non-executable; an in-tree fall-through leaves the friction log untouched and nothing in the scratch dir but its ignore file; a child-only rule falls through as the main session and blocks under --child; a knob file the caller exports configures the in-tree ask and never the sandboxed one, and exported git locators reach neither the sandbox nor its ask, while an exported Monitor selector still reaches the sandboxed ask; the tmp dir ignores itself with the run scratch named apart; a child under --confinement-root blocks on a redirect into the main checkout and not on one under its root, the value takes @ROOT@, a relative one is malformed, no transcript stays behind, and the flag without --child exits 2; four grammar refusals print the usage at exit 2)"
exit 0
