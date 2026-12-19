#!/usr/bin/env bash
# Direct test of the shell guard's ignored-target test on a target outside the session's own
# repository: which repository is asked, what its answer grants, and the reason a block states. The
# decision table's one sandbox holds no second repository.
#
# Run by the --run-gate-tests arm (any <tests-dir>/*.test.sh; must exit 0).
set -uo pipefail
source "$(dirname "${BASH_SOURCE[0]}")/../../gate-sdk/lib/test-hermetic.sh"

BIN="$GATE_SDK_NATIVE_BIN"
[[ -x "$BIN" ]] || { echo "ignored-target.test: the gate binary $BIN is absent — build it first"; exit 2; }
BIN="$(cd "$(dirname "$BIN")" && pwd -P)/$(basename "$BIN")"

fails=0
checks=0
tmp="$(cd "$(mktemp -d)" && pwd -P)"
trap 'rm -rf "$tmp"' EXIT

git_t() { git -c user.email=t@example.invalid -c user.name=t -c protocol.file.allow=always "$@"; }

repo() {  # $1=checkout: `.tmp/` ignored, `a.md` tracked, `.tmp/kept` force-added
    mkdir -p "$1/.tmp"
    git -C "$1" init -q
    printf '.tmp/\n' >"$1/.gitignore"
    printf 'x\n' >"$1/a.md"
    printf 'x\n' >"$1/.tmp/kept"
    git -C "$1" add -A
    git -C "$1" add -f .tmp/kept
    git_t -C "$1" commit -qm seed
}

own="$tmp/own"
other="$tmp/other"
repo "$own"
repo "$other"
git_t -C "$own" submodule --quiet add "$other" sub 2>/dev/null
mkdir -p "$own/sub/.tmp"
repo "$own/nested"
mkdir -p "$own/nested/work"
printf 'work/\n' >>"$own/nested/.git/info/exclude"
git -C "$own" worktree add -q "$tmp/wt" 2>/dev/null
mkdir -p "$tmp/wt/.tmp"
mkdir -p "$tmp/none/.tmp" "$tmp/away" "$tmp/home/.tmp" "$tmp/broken/.git" "$tmp/broken/.tmp"
git -C "$tmp/home" init -q
printf '*\n' >"$tmp/home/.gitignore"
ln -s "$tmp/away" "$other/.tmp/into"
ln -s ../a.md "$other/.tmp/final"
mkdir -p "$other/.tmp/real"
ln -s real "$other/.tmp/near"

: >"$tmp/default.knobs"
{
    printf 'GUARD_KIT_SCRATCH_DIRS[] = .tmp\n'
    for d in other/.tmp none/.tmp broken/.tmp own/nested/work own/sub/.tmp; do
        printf 'GUARD_KIT_SCRATCH_DIRS[] = %s/%s\n' "$tmp" "$d"
    done
} >"$tmp/member.knobs"
printf '{"permissions":{"allow":["Bash(make build)"]}}\n' >"$tmp/settings.json"

esc() { local c="$1"; c="${c//\\/\\\\}"; c="${c//\"/\\\"}"; c="${c//$'\n'/\\n}"; printf '%s' "$c"; }

# allow, block or fallthrough; the member runs at the session's directory
verdict() {  # $1=knobs $2=cwd $3=command
    (cd "$2" && printf '{"tool_name":"Bash","cwd":"%s","tool_input":{"command":"%s"}}' "$(esc "$2")" "$(esc "$3")" \
        | GUARD_KIT_KNOB_FILE="$tmp/$1.knobs" GUARD_KIT_SETTINGS="$tmp/settings.json" GUARD_KIT_LOG="$tmp/friction.log" \
            "$BIN" --hook shell-guard >"$tmp/out" 2>"$tmp/err")
    local rc=$?
    case $rc in
        2) echo block ;;
        0) if grep -qF '"permissionDecision":"allow"' "$tmp/out"; then echo allow; else echo fallthrough; fi ;;
        *) echo "exit $rc" ;;
    esac
}

want() {  # $1=label $2=knobs $3=cwd $4=command $5=want (allow|block|fallthrough) [$6=text the block carries]
    checks=$((checks + 1))
    local got; got="$(verdict "$2" "$3" "$4")"
    if [[ "$got" != "$5" ]]; then
        echo "  FAIL [$1]: '$4' under $2 gave $got, want $5 — $(cat "$tmp/err")"
        fails=$((fails + 1))
    elif [[ -n "${6:-}" ]] && ! grep -qF -- "$6" "$tmp/err"; then
        echo "  FAIL [$1]: '$4' under $2 did not carry '$6' — $(cat "$tmp/err")"
        fails=$((fails + 1))
    fi
}

unignored="git does not ignore it"
elsewhere="it is in another repository and under no absolute GUARD_KIT_SCRATCH_DIRS member"
nowhere="it is in no repository"

# another repository: both conditions hold, then each alone
want append           member  "$own" "echo x >> $other/.tmp/j.md" allow
want truncate         member  "$own" ": > $other/.tmp/j.md" allow
want relative-up      member  "$own" "echo x >> ../other/.tmp/j.md" allow
want missing-parents  member  "$own" "echo x >> $other/.tmp/new/deep/j.md" allow
want not-a-member     default "$own" "echo x >> $other/.tmp/j.md" block "$elsewhere"
want not-a-member-cut default "$own" ": > $other/.tmp/j.md" fallthrough
want not-a-member-new default "$own" "echo x >> $other/.tmp/new/deep/j.md" block "$elsewhere"
want ignores-all      member  "$own" "echo x >> $tmp/home/.profile" block "$elsewhere"
want ignores-all-tmp  member  "$own" "echo x >> $tmp/home/.tmp/j.md" block "$elsewhere"
want not-ignored      member  "$own" "echo x >> $other/a.md" block "$unignored"
want tracked-inside   member  "$own" "echo x >> $other/.tmp/kept" block "$unignored"
want dots-out         member  "$own" "echo x >> $other/.tmp/../a.md" block "$unignored"
# a home-relative word is asked as written, so the block claims nothing of the file it names
want home-word        member  "$own" "echo x >> ~/notes.md" block "starts with '~'"
# no repository, and a repository git cannot read
want none             default "$own" "echo x >> $tmp/none/j.md" block "$nowhere and under no absolute GUARD_KIT_SCRATCH_DIRS member"
want none-member      member  "$own" "echo x >> $tmp/none/.tmp/j.md" block "$nowhere, where no ignore rule covers it"
want unanswered       member  "$own" "echo x >> $tmp/broken/.tmp/j.md" block "git could not say whether it is ignored (not a git repository"
# the compounded arm: the grantable write's own call, else the same reasons, per target where they differ
want compound         member  "$own" "echo x >> $other/.tmp/j.md; make build" block "as its own call, and the rest of this command"
want compound-foreign default "$own" "echo x >> $other/.tmp/j.md; make build" block "$elsewhere"
want compound-none    member  "$own" "echo x >> $tmp/none/.tmp/j.md; make build" block "$nowhere"
want compound-mixed   default "$own" "echo x > a.md > $other/.tmp/j.md; make build" block "'a.md': $unignored; '$other/.tmp/j.md': $elsewhere"
# a quoted operand keeps the call off the grant and is no longer blocked
want quoted-operand   member  "$own" "echo 'a b' >> $other/.tmp/j.md" fallthrough
# a link at the target, in a parent below the member, folded away by '..', and at the member itself
if [[ -L "$other/.tmp/final" && -L "$other/.tmp/into" && -L "$other/.tmp/near" ]]; then
    want link-final   member  "$own" "echo x >> $other/.tmp/final" block "its path goes through a link"
    want link-within  member  "$own" "echo x >> $other/.tmp/near/j.md" block "its path goes through a link"
    want link-dots    member  "$own" "echo x >> $other/.tmp/into/../j.md" block "its path goes through a link"
    want link-out     member  "$own" "echo x >> $other/.tmp/into/j.md" block
    want link-cut     member  "$own" ": > $other/.tmp/final" fallthrough
else
    echo "ignored-target.test: skip [link-*]: this host made no symlink"
fi
# a repository inside the session's own is another one, unless git asked in the session's own answers
# for it: it reads the `.gitignore` files on the way down and never the nested repository's exclude file
want nested           member  "$own" "echo x >> nested/work/j.md" allow
want nested-alone     default "$own" "echo x >> nested/work/j.md" block "$elsewhere"
want nested-own       default "$own" "echo x >> nested/.tmp/j.md" allow
want submodule        member  "$own" "echo x >> sub/.tmp/j.md" allow
want submodule-alone  default "$own" "echo x >> sub/.tmp/j.md" block "$elsewhere"
# the session's own repository: the toplevel, a linked worktree, its main checkout, a sibling
want own              default "$own" "echo x >> .tmp/j.md" allow
want own-unignored    default "$own" "echo x >> a.md" block "$unignored"
want worktree-own     default "$tmp/wt" "echo x >> .tmp/j.md" allow
want worktree-main    default "$tmp/wt" "echo x >> $own/.tmp/j.md" allow
want worktree-foreign member  "$tmp/wt" "echo x >> $other/.tmp/j.md" allow
want sibling          default "$own" "echo x >> $tmp/wt/.tmp/j.md" block "it is in another checkout of this repository"
# a git hook's environment names the session's repository, and the other one is still the one asked
export GIT_DIR="$own/.git"
want git-dir          member  "$own" "echo x >> $other/.tmp/j.md" allow
want git-dir-alone    default "$own" "echo x >> $other/.tmp/j.md" block "$elsewhere"
want git-dir-tracked  member  "$own" "echo x >> $other/a.md" block "$unignored"
want git-dir-own      member  "$own" "echo x >> .tmp/j.md" allow
unset GIT_DIR
# rules `bounded_write` and `bounded_wait` read the session's own repository's answer alone
want bounded          member  "$own" "touch $other/.tmp/j" fallthrough
checks=$((checks + 1))
launch="make build > $other/.tmp/log 2>&1 & echo \"pid=\$! run=k\" > .tmp/k.run; wait"
got="$(verdict member "$own" "$launch")"
[[ "$got" != allow ]] || { echo "  FAIL [recorded-launch]: a launch writing to another repository was granted"; fails=$((fails + 1)); }
checks=$((checks + 1))
got="$(verdict member "$own" "${launch/"$other/"/}")"
[[ "$got" == allow ]] || { echo "  FAIL [recorded-launch-own]: gave $got, want allow — $(cat "$tmp/err")"; fails=$((fails + 1)); }

if [[ $fails -gt 0 ]]; then
    echo "ignored-target.test: $fails of $checks assertion(s) FAILED"
    exit 1
fi
echo "ignored-target.test: ok ($checks assertions)"
