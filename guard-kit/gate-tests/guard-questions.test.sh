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
passed() {  # $1 = the call; judged over the repository as it stands
    checks=$((checks + 1))
    local out
    out="$(cd "$repo" && printf '%s' "$1" | HOME="$tmp/home" GUARD_KIT_LOG="$tmp/log" "$BIN" --guard-verdict --stdin 2>&1)"
    [[ "$(head -n 1 <<<"$out")" == fallthrough ]] || { echo "  FAIL: '$1' — want fallthrough, got: $out"; fails=$((fails + 1)); }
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

# a staged change, which a source named '-' or as a merge base replaces, '--' or none
for call in 'git checkout - .' 'git checkout - d' 'git checkout -f -' 'git checkout -f side...' 'git checkout side... .' 'git checkout side...main d' \
    'git checkout side... -- .' 'git checkout ... -- .' 'git restore --source=side... .' 'git restore -s side...main -- d'; do
    seed
    mkdir "$repo/d"
    printf 'd\n' >"$repo/d/d.md"
    gitc add d/d.md
    gitc commit -qm d
    gitc branch -qf side
    printf 'staged\n' | tee "$repo/a.md" >"$repo/d/d.md"
    gitc add a.md d/d.md
    refused "$call"
done

# a branch with no commit yet: what is staged is in no commit, whatever the repository hashes by. The temp
# dir is set apart, or the guard takes the other checkout for scratch
mkdir "$tmp/scratch"
for format in sha1 sha256; do
    for call in 'git reset --hard' 'git -C d reset --hard' 'git rm -f a.md' 'git -C d rm -f d.md' 'git rm -rf .' 'rm -rf ../other'; do
        rm -rf "$repo" "$tmp/other"
        git init -q -b main --object-format="$format" "$repo"
        mkdir "$repo/d"
        printf 'a\n' | tee "$repo/a.md" >"$repo/d/d.md"
        gitc add a.md d/d.md
        cp -R "$repo" "$tmp/other"
        TMPDIR="$tmp/scratch" refused "$call"
    done
    gitc rm -q -r --cached .
    passed 'git reset --hard'
    passed 'git rm -rf .'
done
rm -rf "$tmp/other"

# a new branch with no commit, beside one that has: what the last commit holds is safe, and an edited or a
# new staged file is not
for call in 'git reset --hard' 'git rm -rf .' 'git switch -f main' 'git checkout -f main' 'git checkout main -- .' 'git restore -s main .' \
    'git reset --hard main' 'git -C d rm -rf ..' 'git worktree remove -f ../linked'; do
    for start in 'checkout -q --orphan' 'switch -q --orphan'; do
        rm -rf "$tmp/linked"
        seed
        gitc checkout -q -- a.md
        mkdir "$repo/d"
        printf 'd\n' >"$repo/d/d.md"
        gitc add d/d.md
        gitc commit -qm d
        rm "$repo/untracked.txt"
        on="$repo"
        if [[ "$call" == *linked ]]; then
            gitc worktree add -q "$tmp/linked" side
            on="$tmp/linked"
        fi
        # shellcheck disable=SC2086 # the option is part of the verb
        git -C "$on" $start fresh
        mkdir -p "$repo/d"
        TMPDIR="$tmp/scratch" passed "$call"
        [[ "$start" != checkout* ]] || git -C "$on" rm -rfq .
        mkdir -p "$repo/d"
        TMPDIR="$tmp/scratch" passed "$call"
        printf 'page\n' >"$on/page.md"
        git -C "$on" add page.md
        TMPDIR="$tmp/scratch" refused "$call"
        printf 'edited\n' >"$on/a.md"
        git -C "$on" add a.md
        TMPDIR="$tmp/scratch" refused "$call"
    done
done
rm -rf "$tmp/linked"

# another repository on a branch with no commit: the commit it was left from, each branch and the stash are
# asked of the remote
for lost in none log-main log-detached branch stash; do
    for start in 'checkout -q --orphan' 'switch -q --orphan'; do
        rm -rf "$tmp/other"
        seed
        gitc checkout -q -- a.md
        git clone -q "$repo" "$tmp/other"
        other() { git -C "$tmp/other" -c user.name=t -c user.email=t@example.invalid "$@"; }
        [[ "$lost" != log-detached ]] || other checkout -q --detach
        case "$lost" in
            log-*) printf 'b\n' >"$tmp/other/b.md" && other add b.md && other commit -qm b ;;
            branch) other branch -q kept "$(other commit-tree -p main -m kept 'main^{tree}')" ;;
            stash) printf 'set aside\n' >"$tmp/other/a.md" && other stash push -q ;;
        esac
        # shellcheck disable=SC2086 # the option is part of the verb
        other $start pages
        [[ "$lost" != log-main ]] || other branch -q -D main
        case "$lost" in
            none) TMPDIR="$tmp/scratch" passed 'rm -rf ../other' ;;
            *) TMPDIR="$tmp/scratch" refused 'rm -rf ../other' ;;
        esac
    done
done
rm -rf "$tmp/other"

# no commit to hold it to: the last one is taken back, or its record is gone
for undo in 'update-ref -d HEAD' 'checkout -q --orphan fresh'; do
    seed
    gitc checkout -q -- a.md
    # shellcheck disable=SC2086 # the option is part of the verb
    gitc $undo
    [[ "$undo" == update-ref* ]] || rm "$repo/.git/logs/HEAD"
    refused 'git reset --hard'
done

# a repository whose comparisons cover the current directory alone: a change outside it is lost too
for call in 'git -C sub reset --hard' 'cd sub && git reset --hard' 'git -C sub switch -f side' 'cd sub && git checkout -f side' \
    'git -C sub rm -f ../a.md' 'git -C sub restore ..' 'cd sub && git add n.md && git commit -m x'; do
    seed
    mkdir "$repo/sub"
    printf 's\n' >"$repo/sub/s.md"
    gitc add sub/s.md
    gitc commit -qm sub -- sub/s.md
    printf 'n\n' >"$repo/sub/n.md"
    gitc config diff.relative true
    [[ "$call" != *commit* ]] || gitc add a.md
    refused "$call"
    gitc reset -q
    gitc checkout -q -- a.md
    passed "$call"
done

# a file whose time alone moved: no question writes the index, which would run a hook the repository's own
# config names, and the file counts as unchanged
canary="$tmp/canary"
hooked() {  # $1 = a repository; every file of it gets a time the index does not hold
    git -C "$1" config hook.canary.event post-index-change
    git -C "$1" config hook.canary.command "echo >'$canary'"
    touch -t 202001010000 "$1"/*.md
}
indexes() { find "$tmp/repo/.git" "$tmp/other/.git" -name index -exec cksum {} + | sort; }
timed() {  # $1 = the verdict, $2 = the call
    checks=$((checks + 1))
    local before out
    seed
    gitc checkout -q -- a.md
    rm -rf "$tmp/other" "$tmp/linked" "$canary" "$repo/untracked.txt"
    cp -R "$repo" "$tmp/other"
    git -C "$tmp/other" update-ref refs/remotes/origin/main main
    git -C "$tmp/other" update-ref refs/remotes/origin/side side
    gitc worktree add -q --detach "$tmp/linked"
    [[ "${3:-}" != split ]] || gitc update-index --split-index
    hooked "$repo"
    hooked "$tmp/other"
    touch -t 202001010000 "$tmp/linked/a.md"
    rm -f "$canary"
    before="$(indexes)"
    out="$(cd "$repo" && printf '%s' "$2" | HOME="$tmp/home" TMPDIR="$tmp/scratch" GUARD_KIT_LOG="$tmp/log" "$BIN" --guard-verdict --stdin 2>&1)"
    [[ "$(head -n 1 <<<"$out")" == "$1" ]] || { echo "  FAIL: '$2' over a file whose time alone moved — want $1, got: $out"; fails=$((fails + 1)); }
    [[ "$(indexes)" == "$before" && ! -e "$canary" ]] || { echo "  FAIL: judging '$2' wrote an index, hook $([[ -e "$canary" ]] && echo run || echo not run)"; fails=$((fails + 1)); }
}
for call in 'git reset --hard' 'git switch -f side' 'git checkout -f side' 'git checkout -- .' 'git checkout HEAD -- .' 'git checkout - -- .' \
    'git restore .' 'git restore -s side .' 'git restore -SW .' 'git rm -f a.md' 'git clean -fd' 'git worktree remove -f ../linked' \
    'rm -rf ../linked' 'rm -rf ../other' 'git add a.md && git commit -m x' 'git stash clear'; do
    timed fallthrough "$call"
done
timed fallthrough 'git reset --hard' split
timed block 'rm a.md'
[[ -z "$(find "$tmp/scratch" -type f)" ]] || { echo "  FAIL: a question left $(find "$tmp/scratch" -type f)"; fails=$((fails + 1)); }

[[ "$fails" -eq 0 ]] || { echo "guard-questions.test: $fails of $((checks * 2)) assertion(s) failed"; exit 1; }
echo "guard-questions.test: clean ($checks calls, each judged with every file and index left as it was)"
exit 0
