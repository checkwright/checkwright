#!/usr/bin/env bash
# Direct test of the shell-guard member's rule `exec_in_place_write` — a `cp` or `install` onto an
# existing executable regular file is steered to a copy renamed over it. The verdict reads a
# file's mode on the host, which the decision table cannot hold on a host with no execute bit, so
# the firing cases and the knob's values live here, in a scratch working directory.
#
# Run by the --run-gate-tests arm (any <tests-dir>/*.test.sh; must exit 0).
set -uo pipefail
source "$(dirname "${BASH_SOURCE[0]}")/../../gate-sdk/lib/test-hermetic.sh"

BIN="$GATE_SDK_NATIVE_BIN"
[[ -x "$BIN" ]] || { echo "exec-overwrite.test: the gate binary $BIN is absent — build it first"; exit 2; }
BIN="$(cd "$(dirname "$BIN")" && pwd -P)/$(basename "$BIN")"

fails=0
checks=0
tmp="$(cd "$(mktemp -d)" && pwd -P)"
trap 'rm -rf "$tmp"' EXIT

mkdir -p "$tmp/cwd/bin" "$tmp/cwd/new"
git -C "$tmp/cwd" init -q
printf '#!/bin/sh\n' >"$tmp/cwd/bin/tool"
printf 'plain\n' >"$tmp/cwd/notes.txt"
chmod 755 "$tmp/cwd/bin/tool"
chmod 644 "$tmp/cwd/notes.txt"
if [[ ! -x "$tmp/cwd/bin/tool" || -x "$tmp/cwd/notes.txt" ]]; then
    echo "exec-overwrite.test: ok (0 assertions; skipped — this host carries no execute bit, where the rule declines)"
    exit 0
fi
ln -s tool "$tmp/cwd/bin/link"
: >"$tmp/default.knobs"
printf 'GUARD_KIT_EXEC_OVERWRITE = advise\n' >"$tmp/advise.knobs"
printf 'GUARD_KIT_EXEC_OVERWRITE = off\n' >"$tmp/off.knobs"
printf 'GUARD_KIT_EXEC_OVERWRITE = warn\n' >"$tmp/bad.knobs"

payload() {  # $1=command
    local c="$1"
    c="${c//\\/\\\\}"
    c="${c//\"/\\\"}"
    printf '{"tool_name":"Bash","tool_input":{"command":"%s"}}' "$c"
}

# block, advise or pass; the member's stdout lands in $tmp/out and its stderr in $tmp/err
verdict() {  # $1=knob file $2=command
    (cd "$tmp/cwd" && payload "$2" | GUARD_KIT_KNOB_FILE="$1" GUARD_KIT_LOG="$tmp/friction.log" "$BIN" --hook shell-guard >"$tmp/out" 2>"$tmp/err")
    local rc=$?
    case $rc in
        2) echo block ;;
        0) if grep -qF "onto the executable" "$tmp/out"; then echo advise; else echo pass; fi ;;
        *) echo "exit $rc" ;;
    esac
}

want() {  # $1=label $2=knob file $3=command $4=want (block|advise|pass) [$5=text stderr or stdout must carry]
    checks=$((checks + 1))
    local got; got="$(verdict "$2" "$3")"
    if [[ "$got" != "$4" ]]; then
        echo "  FAIL [$1]: '$3' gave $got, want $4 — $(cat "$tmp/err" "$tmp/out")"
        fails=$((fails + 1))
    elif [[ "$got" == block && -z "${5:-}" ]] && ! grep -qF "onto the executable" "$tmp/err"; then
        echo "  FAIL [$1]: the block is not rule exec_in_place_write's — $(cat "$tmp/err")"
        fails=$((fails + 1))
    elif [[ "$got" == pass ]] && grep -qF "onto the executable" "$tmp/err"; then
        echo "  FAIL [$1]: rule exec_in_place_write spoke on a passing call — $(cat "$tmp/err")"
        fails=$((fails + 1))
    elif [[ -n "${5:-}" ]] && ! grep -qF -- "$5" "$tmp/err" "$tmp/out"; then
        echo "  FAIL [$1]: '$3' did not carry '$5' — $(cat "$tmp/err" "$tmp/out")"
        fails=$((fails + 1))
    fi
}

d="$tmp/default.knobs"
# --- an in-place write onto the executable blocks, by its last operand, its directory join and -t
want "cp-onto"          "$d" "cp new-bin bin/tool" block "cp <src> bin/tool.new && mv bin/tool.new bin/tool"
want "cp-into-dir"      "$d" "cp new/tool bin" block "bin/tool"
want "cp-target-dir"    "$d" "cp -t bin tool" block
want "install-onto"     "$d" "install -m 755 new-bin bin/tool" block "install <src> bin/tool.new"
want "cp-through-link"  "$d" "cp new-bin bin/link" block
want "cp-quoted"        "$d" "cp new-bin 'bin/tool'" block
want "cp-compound"      "$d" "make; cp new-bin bin/tool" block

# --- the swap, the spellings that replace the file, and a target that is no executable pass
want "swap"             "$d" "cp new-bin bin/tool.new && mv bin/tool.new bin/tool" pass
want "remove-dest"      "$d" "cp --remove-destination new-bin bin/tool" pass
want "backup"           "$d" "cp -b new-bin bin/tool" pass
want "plain-file"       "$d" "cp a notes.txt" pass
want "absent"           "$d" "cp a absent" pass
want "install-dir"      "$d" "install -d bin" pass
want "no-target-dir"    "$d" "cp -T new/tool bin" pass

# --- a relative target is read against the payload's working directory, not the member's own
checks=$((checks + 1))
mkdir -p "$tmp/elsewhere"
git -C "$tmp/elsewhere" init -q
printf '{"tool_name":"Bash","tool_input":{"command":"cp new-bin bin/tool"},"cwd":"%s/cwd"}' "$tmp" \
    | (cd "$tmp/elsewhere" && GUARD_KIT_KNOB_FILE="$d" GUARD_KIT_LOG="$tmp/friction.log" "$BIN" --hook shell-guard >"$tmp/out" 2>"$tmp/err")
[[ $? == 2 ]] && grep -qF "onto the executable" "$tmp/err" || {
    echo "  FAIL [payload-cwd]: a target relative to the payload's cwd did not block — $(cat "$tmp/err")"
    fails=$((fails + 1))
}
# off Windows a target led by a backslash is relative, a filename byte, and read there too
case "${OSTYPE:-}" in msys* | cygwin* | win32*) ;; *)
    checks=$((checks + 1))
    printf '#!/bin/sh\n' >"$tmp/cwd/\\x"
    chmod 755 "$tmp/cwd/\\x"
    printf '{"tool_name":"Bash","tool_input":{"command":"%s"},"cwd":"%s/cwd"}' "cp new-bin '\\\\x'" "$tmp" \
        | (cd "$tmp/elsewhere" && GUARD_KIT_KNOB_FILE="$d" GUARD_KIT_LOG="$tmp/friction.log" "$BIN" --hook shell-guard >"$tmp/out" 2>"$tmp/err")
    [[ $? == 2 ]] && grep -qF "onto the executable" "$tmp/err" || {
        echo "  FAIL [payload-cwd-backslash]: a backslash-led target relative to the payload's cwd did not block — $(cat "$tmp/err")"
        fails=$((fails + 1))
    }
    # and a backslashed `..` in the payload's working directory folds nothing, so the target is read
    # under a directory that does not exist and passes
    checks=$((checks + 1))
    printf '{"tool_name":"Bash","tool_input":{"command":"cp new-bin bin/tool"},"cwd":"%s"}' "$tmp/elsewhere/..\\\\cwd" \
        | (cd "$tmp/elsewhere" && GUARD_KIT_KNOB_FILE="$d" GUARD_KIT_LOG="$tmp/friction.log" "$BIN" --hook shell-guard >"$tmp/out" 2>"$tmp/err")
    [[ $? == 0 ]] && ! grep -qF "onto the executable" "$tmp/err" "$tmp/out" || {
        echo "  FAIL [payload-cwd-backslash-up]: a backslashed '..' in the payload's cwd was folded — $(cat "$tmp/err")"
        fails=$((fails + 1))
    }
    ;;
esac

# --- the knob: advise lets the call run with the corrective, off declines, any other value refuses
want "advise"           "$tmp/advise.knobs" "cp new-bin bin/tool" advise "mv bin/tool.new bin/tool"
want "off"              "$tmp/off.knobs"    "cp new-bin bin/tool" pass
want "refused-value"    "$tmp/bad.knobs"    "git status" block "GUARD_KIT_EXEC_OVERWRITE must be block|advise|off (got 'warn')"

if [[ "$fails" -gt 0 ]]; then
    echo "exec-overwrite.test: $fails of $checks assertion(s) failed"
    exit 1
fi
echo "exec-overwrite.test: ok ($checks assertions; a cp or install onto an existing executable blocks by its last operand, its directory join, -t and a followed symlink, a relative target read against the payload's working directory, the swap, a replacing spelling, a plain or absent target and install -d pass, and the knob's advise, off and a refused third value hold)"
exit 0
