#!/usr/bin/env bash
# spec: guard-kit/SPEC.md §The generic ruleset — rule `git_mutation_under_producer` by the tree a live record names, which the decision table's one record cannot vary
set -uo pipefail
source "$(dirname "${BASH_SOURCE[0]}")/../../gate-sdk/lib/test-hermetic.sh"

BIN="$GATE_SDK_NATIVE_BIN"
[[ -x "$BIN" ]] || { echo "git-mutation-under-producer.test: the gate binary $BIN is absent — build it first"; exit 2; }
BIN="$(cd "$(dirname "$BIN")" && pwd -P)/$(basename "$BIN")"

tmp="$(cd "$(mktemp -d)" && pwd -P)"
sleep 300 &
live=$!
trap 'kill "$live" 2>/dev/null; rm -rf "$tmp"' EXIT

main="$tmp/main" linked="$tmp/linked" other="$tmp/other"
for r in "$main" "$other"; do
    git init -q -b main "$r"
    printf '.tmp/\n' >"$r/.gitignore"
    printf 'a\n' >"$r/a.md"
    git -C "$r" add -A
    git -C "$r" -c user.name=t -c user.email=t@example.invalid commit -qm seed
done
git -C "$main" worktree add -q -b side "$linked"
mkdir -p "$main/.tmp" "$linked/.tmp"
printf 'GUARD_KIT_OFF_RULES[] = worktree_confinement\n' >"$tmp/row.knobs"

fails=0
checks=0
want() {  # $1=label $2=block|pass $3=directory $4=command [$5=text the block carries]
    checks=$((checks + 1))
    local got=pass
    (cd "$3" && printf '%s' "$4" | GUARD_KIT_KNOB_FILE="$tmp/row.knobs" GUARD_KIT_LOG="$tmp/log" "$BIN" --guard-verdict --stdin >"$tmp/out" 2>&1) \
        || { echo "  FAIL [$1]: the arm failed: $(cat "$tmp/out")"; fails=$((fails + 1)); return; }
    [[ "$(head -n 1 "$tmp/out")" == block ]] && got=block
    if [[ "$got" != "$2" ]] || { [[ "$2" == block ]] && ! grep -qF '[git_mutation_under_producer]' "$tmp/out"; } \
        || { [[ -n "${5:-}" ]] && ! grep -qF -- "$5" "$tmp/out"; }; then
        echo "  FAIL [$1]: '$4' in $3 — want $2 ${5:-}, got: $(cat "$tmp/out")"
        fails=$((fails + 1))
    fi
}
record() { printf '%b' "$1" >"$main/.tmp/build.run"; }  # the record's text, its own newlines escaped

commit='git commit -m x'
want none pass "$main" "$commit"
record 'pid=999999999 run=build\n'
want dead pass "$main" "$commit"
record 'no record at all\n'
want unparsed pass "$main" "$commit"

record "pid=$live run=build\n"
want whole-clone-main   block "$main"   "$commit" "build"
want whole-clone-linked block "$linked" "$commit"
want whole-clone-other  pass  "$other"  "$commit"
want whole-clone-into   block "$linked" "git -C $main commit -m x"
want unread-directory   block "$main"   'git -C "$D" commit -m x' "hides which work tree"
want named-by-option    block "$main"   "git --work-tree=$main commit -m x" "Name the directory with 'git -C <dir>' or a 'cd' to it"

record "pid=$live run=build\ntree=\n"
want empty-tree block "$linked" "$commit"
record "pid=$live run=build\ntree=none\n"
want no-tree pass "$main" "$commit"

record "pid=$live run=build\ntree=$linked\n"
want named-held  block "$linked" "$commit"
want named-free  pass  "$main"   "$commit"
want named-into  block "$main"   "git -C $linked commit -m x"
want named-away  pass  "$linked" "git -C $main commit -m x"
record "pid=$live run=build\ntree=$other\n"
want foreign-held block "$main"  "git -C $other commit -m x"
want foreign-free pass  "$main"  "$commit"

rm "$main/.tmp/build.run"
record "pid=999999999 run=build\n"
printf 'pid=%s run=second\ntree=%s\n' "$live" "$main" >"$main/.tmp/second.run"
want second-record block "$main" "$commit" "second"

if [[ "$fails" -gt 0 ]]; then
    echo "git-mutation-under-producer.test: $fails of $checks assertion(s) failed"
    exit 1
fi
echo "git-mutation-under-producer.test: ok ($checks assertions; a live record holds the tree it names, or its whole clone where it names none, from any directory; a dead or unparsed record and one that states no tree hold nothing)"
exit 0
