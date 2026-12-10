#!/usr/bin/env bash
# Direct test of the shell guard's unread posture (guard-kit/SPEC.md §The unread posture) — a call
# that trips a rule its walk cannot read is refused, advised or let through by GUARD_KIT_UNREAD_POSTURE,
# and logged to GUARD_KIT_UNREAD_LOG. The decision table runs every row with no knob file, under the
# default `off`, so the knob's other values and the two selector-bound rules live here.
#
# Run by the --run-gate-tests arm (any <tests-dir>/*.test.sh; must exit 0).
set -uo pipefail
source "$(dirname "${BASH_SOURCE[0]}")/../../gate-sdk/lib/test-hermetic.sh"

BIN="$GATE_SDK_NATIVE_BIN"
[[ -x "$BIN" ]] || { echo "unread-posture.test: the gate binary $BIN is absent — build it first"; exit 2; }
BIN="$(cd "$(dirname "$BIN")" && pwd -P)/$(basename "$BIN")"

fails=0
checks=0
tmp="$(cd "$(mktemp -d)" && pwd -P)"
trap 'rm -rf "$tmp"' EXIT

mkdir -p "$tmp/cwd/.tmp"
git -C "$tmp/cwd" init -q
: >"$tmp/cwd/.tmp/x.py"
printf '#!/bin/sh\n' >"$tmp/cwd/tool"
chmod +x "$tmp/cwd/tool"
: >"$tmp/off.knobs"
printf 'GUARD_KIT_UNREAD_POSTURE = advise\n' >"$tmp/advise.knobs"
printf 'GUARD_KIT_UNREAD_POSTURE = refuse\n' >"$tmp/refuse.knobs"
printf 'GUARD_KIT_UNREAD_POSTURE = refuse\nGUARD_KIT_INLINE_EVAL = advise\nGUARD_KIT_EXEC_OVERWRITE = advise\n' >"$tmp/refuse-advise.knobs"
printf 'GUARD_KIT_UNREAD_POSTURE = refuse\nGUARD_KIT_INLINE_EVAL = off\nGUARD_KIT_EXEC_OVERWRITE = off\n' >"$tmp/refuse-off.knobs"
printf 'GUARD_KIT_UNREAD_POSTURE = block\n' >"$tmp/bad.knobs"
mkdir -p "$tmp/cwd/.claude"
printf '{"permissions":{"allow":["Bash(rm -rf .tmp/*)"]}}\n' >"$tmp/cwd/.claude/settings.json"
main="$tmp/main"
mkdir -p "$main/docs"
printf 'foo\n' >"$main/docs/a.md"
printf '.tmp/\n.claude/worktrees/\n' >"$main/.gitignore"
git -C "$main" init -q -b main
git -C "$main" -c user.email=t@example.invalid -c user.name=t add -A
git -C "$main" -c user.email=t@example.invalid -c user.name=t commit -qm seed
mkdir -p "$main/.tmp"
git -C "$main" worktree add -q -b agent "$main/.claude/worktrees/w" HEAD

extra=""
payload() {  # $1=command; $extra is spliced into tool_input after it
    local c="$1"
    c="${c//\\/\\\\}"
    c="${c//\"/\\\"}"
    c="${c//$'\n'/\\n}"
    printf '{"tool_name":"Bash","tool_input":{"command":"%s"%s}}' "$c" "$extra"
}

# block, advise or pass; the member runs in $where with $home as its HOME, its stdout lands in
# $tmp/out, its stderr in $tmp/err, and the unread log, emptied first, in $tmp/unread.log
where="$tmp/cwd"
home="$HOME"
verdict() {  # $1=knob file $2=command
    : >"$tmp/unread.log"
    (cd "$where" && payload "$2" | HOME="$home" GUARD_KIT_KNOB_FILE="$1" GUARD_KIT_LOG="$tmp/friction.log" GUARD_KIT_UNREAD_LOG="$tmp/unread.log" "$BIN" --hook shell-guard >"$tmp/out" 2>"$tmp/err")
    local rc=$?
    case $rc in
        2) echo block ;;
        0) if grep -qF "could not read this call" "$tmp/out"; then echo advise; else echo pass; fi ;;
        *) echo "exit $rc" ;;
    esac
}

# $1=label $2=knob file $3=command $4=want (block|advise|pass) $5=the unread log's whole first
# field and rule, `<class><TAB><rule>`, or empty for a log left empty $6=text the verdict carries
want() {
    checks=$((checks + 1))
    local got logged; got="$(verdict "$2" "$3")"
    logged="$(cut -f1,2 "$tmp/unread.log")"
    if [[ "$got" != "$4" ]]; then
        echo "  FAIL [$1]: '$3' gave $got, want $4 — $(cat "$tmp/err" "$tmp/out")"
        fails=$((fails + 1))
    elif [[ "$logged" != "$5" ]]; then
        echo "  FAIL [$1]: '$3' logged '$logged', want '$5'"
        fails=$((fails + 1))
    elif [[ -n "$6" ]] && ! grep -qF -- "$6" "$tmp/err" "$tmp/out"; then
        echo "  FAIL [$1]: '$3' did not carry '$6' — $(cat "$tmp/err" "$tmp/out")"
        fails=$((fails + 1))
    fi
}

tab=$'\t'

# --- one tripped-but-unread call per deny-row family: refused under refuse, naming the rule and the
# simple form, and its simple form decided on the rule's merits (each one here blocks by its test)
stash='git -x stash'
interp='python3 -X dev .tmp/x.py'
wrapper='bash -x -c ls'
commit='git add a && git commit --frobnicate -m x'
want "stash-refuse"    "$tmp/refuse.knobs" "$stash"  block "refused${tab}git_stash" "the git global option '-x'"
want "stash-simple"    "$tmp/refuse.knobs" "git stash" block "" ""
want "interp-refuse"   "$tmp/refuse.knobs" "$interp" block "refused${tab}script_interpreter" "the simple form the rule reads"
want "interp-simple"   "$tmp/refuse.knobs" "python3 .tmp/x.py" block "" ""
want "wrapper-refuse"  "$tmp/refuse.knobs" "$wrapper" block "refused${tab}shell_wrapper" "rule \`shell_wrapper\` cannot read this call"
want "wrapper-simple"  "$tmp/refuse.knobs" "bash -c ls" block "" ""
want "commit-refuse"   "$tmp/refuse.knobs" "$commit" block "refused${tab}commit_only_paths" "the git commit option '--frobnicate'"
want "rm-refuse"       "$tmp/refuse.knobs" "git -x rm tool" block "refused${tab}rm_tracked" "the git global option '-x'"
want "commit-simple"   "$tmp/refuse.knobs" "git add a && git commit -m x" block "" ""

# --- under advise the deny rows advise and log, and the walk's verdict stands
want "stash-advise"    "$tmp/advise.knobs" "$stash"   advise "advised${tab}git_stash" "re-issue it in the simple form"
want "interp-advise"   "$tmp/advise.knobs" "$interp"  advise "advised${tab}script_interpreter" ""
want "wrapper-advise"  "$tmp/advise.knobs" "$wrapper" advise "advised${tab}shell_wrapper" ""

# --- under off, the default, each falls through and nothing is logged
want "stash-off"       "$tmp/off.knobs" "$stash"   pass "" ""
want "interp-off"      "$tmp/off.knobs" "$interp"  pass "" ""
want "wrapper-off"     "$tmp/off.knobs" "$wrapper" pass "" ""
want "commit-off"      "$tmp/off.knobs" "$commit"  pass "" ""

# --- the two selector-bound rules take their posture from the selector: block reads as deny, advise
# as an advise row (an advisory and an `advised` line under refuse), off gives no unread outcome
loader="python3 --frobnicate -c 'exec(open(\"x.py\").read())'"
copy='cp --frobnicate a tool'
want "inline-block"    "$tmp/refuse.knobs"        "$loader" block "refused${tab}inline_eval" "its walk does not model"
want "inline-advise"   "$tmp/refuse-advise.knobs" "$loader" advise "advised${tab}inline_eval" ""
want "inline-off"      "$tmp/refuse-off.knobs"    "$loader" pass "" ""
want "exec-block"      "$tmp/refuse.knobs"        "$copy" block "refused${tab}exec_in_place_write" "the cp option '--frobnicate'"
want "exec-advise"     "$tmp/refuse-advise.knobs" "$copy" advise "advised${tab}exec_in_place_write" ""
want "exec-off"        "$tmp/refuse-off.knobs"    "$copy" pass "" ""

# --- one tripped-but-unread call per advise-row site: an advisory and an `advised` line under refuse,
# the walk's verdict standing, and nothing logged under off
want "gitc-refuse"     "$tmp/refuse.knobs" "git -x -c a=b log" advise "advised${tab}git_c_root" "the git global option '-x'"
want "gitgrep-refuse"  "$tmp/refuse.knobs" "git -x grep foo" advise "advised${tab}git_grep" ""
want "rewrite-refuse"  "$tmp/refuse.knobs" "git -x commit --amend" advise "advised${tab}git_rewrite" ""
want "sed-refuse"      "$tmp/refuse.knobs" "sed --follow-symlinks -n 1p tool" advise "advised${tab}sed_file" "the sed option '--follow-symlinks'"
want "pgrep-refuse"    "$tmp/refuse.knobs" "pgrep --frob -f foo" advise "advised${tab}pgrep_self_match" "the option '--frob' ahead of a '-f' pattern"
want "sleep-refuse"    "$tmp/refuse.knobs" "sleep 1; echo a; done" advise "advised${tab}bare_sleep" ""
want "find-refuse"     "$tmp/refuse.knobs" "find . -exec ls ';' # '" advise "advised${tab}find_exec" ""
want "emitter-refuse"  "$tmp/refuse.knobs" "echo x >> .tmp/a\\'b" advise "advised${tab}emitter_write" "carries a quote"
want "sed-off"         "$tmp/off.knobs"    "sed --follow-symlinks -n 1p tool" pass "" ""

# --- a backgrounded loop the walk cannot balance: rule `background_no_record`, ahead of rule
# `wait_no_producer`, refuses it naming the record spelling; that spelling passes its record check
# and meets rule `wait_no_producer`'s advisory
extra=',"run_in_background":true'
loop='until [ -f x ]; do echo; done; done'
want "loop-refuse"     "$tmp/refuse.knobs" "$loop" block "refused${tab}background_no_record" "echo \"pid=\$! run=<key>\""
want "loop-recorded"   "$tmp/refuse.knobs" "$loop & echo \"pid=\$! run=k\" > .tmp/k.run; wait; rm -f .tmp/k.run" advise "advised${tab}wait_no_producer" ""
want "loop-off"        "$tmp/off.knobs"    "$loop" pass "" ""
extra=""

# --- the constructs the deny rows read rather than mark: each is decided under every posture with
# nothing logged — a `command` lead's options, a linked worktree's `~` word, and a heredoc-fed call
# under a committed slot grant
want "command-p"       "$tmp/refuse.knobs" "command -p bash -c x" block "" "don't wrap a command in 'bash -c'"
want "command-p-off"   "$tmp/off.knobs"    "command -p -- bash -c x" block "" "don't wrap a command in 'bash -c'"
want "command-v"       "$tmp/refuse.knobs" "command -v bash" pass "" ""
want "command-x"       "$tmp/refuse.knobs" "command -x bash -c x" pass "" ""
where="$main/.claude/worktrees/w"
home="$main"
want "tilde-main"      "$tmp/off.knobs"    "head ~/docs/a.md > ~/docs/b.md" block "" "$main/docs/a.md' reaches the main checkout"
want "tilde-scratch"   "$tmp/refuse.knobs" "head docs/a.md > ~/.tmp/b.md" pass "" ""
want "tilde-user"      "$tmp/refuse.knobs" "head docs/a.md > ~nobody/docs/b.md" pass "" ""
where="$tmp/cwd"
home="$HOME"
want "heredoc-hit"     "$tmp/off.knobs"    "rm -rf .tmp/../x <<'EOF'"$'\n'"y"$'\n'"EOF" block "" "carries a '..' component"
want "heredoc-clean"   "$tmp/refuse.knobs" "rm -rf .tmp/x <<EOF"$'\n'"y"$'\n'"EOF"$'\n'"make build" pass "" ""

# --- a call no rule trips passes under refuse with nothing logged, and a refused knob value blocks
want "untripped"       "$tmp/refuse.knobs" "git -x status" pass "" ""
want "refused-value"   "$tmp/bad.knobs"    "git status" block "" "GUARD_KIT_UNREAD_POSTURE must be off|advise|refuse (got 'block')"

if [[ "$fails" -gt 0 ]]; then
    echo "unread-posture.test: $fails of $checks assertion(s) failed"
    exit 1
fi
echo "unread-posture.test: ok ($checks assertions; a tripped-but-unread call to a deny row blocks under refuse with a refused line and its simple form is decided on its merits, advises with an advised line under advise and passes unlogged under off; each advise-row site advises with an advised line under refuse; the two selector-bound rules follow their selectors; an unbalanced backgrounded loop is refused naming its record spelling, while a `command` lead's options, a linked worktree's `~` word and a heredoc-fed slot grant are decided with nothing logged; an untripped call passes, and a refused knob value blocks)"
exit 0
