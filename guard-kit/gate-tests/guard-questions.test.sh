#!/usr/bin/env bash
# spec: guard-kit/SPEC.md §The generic ruleset — the guard's questions change nothing, whatever the judged call spells: each case is judged in a repository of its own, and every file there outside its scratch directory is compared before and after
set -uo pipefail
source "$(dirname "${BASH_SOURCE[0]}")/../../gate-sdk/lib/test-hermetic.sh"

BIN="$GATE_SDK_NATIVE_BIN"
[[ -x "$BIN" ]] || { echo "guard-questions.test: the gate binary $BIN is absent — build it first"; exit 2; }
BIN="$(cd "$(dirname "$BIN")" && pwd -P)/$(basename "$BIN")"

tmp="$(cd "$(mktemp -d)" && pwd -P)"
trap 'rm -rf "$tmp"' EXIT
mkdir "$tmp/home"

repo="$tmp/repo"
fails=0
checks=0
gitc() { git -C "$repo" -c user.name=t -c user.email=t@example.invalid "$@"; }
seed() {  # a changed tracked file and an untracked one, over a branch left by 'git checkout -'
    rm -rf "$repo"
    git init -q -b main "$repo"
    printf 'a\n' >"$repo/a.md"
    gitc add a.md
    gitc commit -qm seed
    gitc checkout -q -b side
    gitc checkout -q main
    printf 'changed\n' >"$repo/a.md"
    printf 'mine\n' >"$repo/untracked.txt"
}
held() { (cd "$repo" && find . \( -path ./.git -o -path ./.tmp \) -prune -o -type f -exec cksum {} + | sort); }
refused() {  # $1 = the call; judged over the repository as it stands
    checks=$((checks + 1))
    local before out
    before="$(held)"
    out="$(cd "$repo" && printf '%s' "$1" | HOME="$tmp/home" GUARD_KIT_LOG="$tmp/log" "$BIN" --guard-verdict --stdin 2>&1)"
    [[ "$(head -n 1 <<<"$out")" == block ]] || { echo "  FAIL: '$1' — want block, got: $out"; fails=$((fails + 1)); }
    [[ "$(held)" == "$before" ]] || { echo "  FAIL: judging '$1' changed the files: $(diff <(echo "$before") <(held))"; fails=$((fails + 1)); }
}

for call in 'git clean -f --no-dry-run' 'git clean --forc --no-dry-run' 'git clean -f --no-dry' 'git clean -fd --no-dry-run --no-interactive' \
    'git clean -n --no-dry-run -fd' 'git clean -fd -e x --no-dry-run' 'git clean -f --end-of-options --no-dry-run -- .' \
    "git restore --source=--output=written ." "git restore -s --output=written ." 'git checkout --end-of-options --output=written -- .' \
    'git checkout - -- .'; do
    seed
    refused "$call"
done

for call in 'git clean -d --no-dry-run' 'git clean -d --no-dry' 'git clean --no-dry-run'; do
    seed
    gitc config clean.requireForce false
    refused "$call"
done

# a nested repository, which git's dry run names only under a doubled force
seed
rm "$repo/untracked.txt"
git init -q "$repo/nested"
printf 'n\n' >"$repo/nested/n.md"
refused 'git clean -ffd'
refused 'git clean -f -d --force --no-dry-run'

[[ "$fails" -eq 0 ]] || { echo "guard-questions.test: $fails of $((checks * 2)) assertion(s) failed"; exit 1; }
echo "guard-questions.test: clean ($checks calls, each refused with every file left as it was)"
exit 0
