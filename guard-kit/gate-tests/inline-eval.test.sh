#!/usr/bin/env bash
# Direct test of the shell-guard member's rule `inline_eval` — an interpreter's inline code argument
# that evaluates code it reads at run time is steered to running the file as a named script. The
# decision table runs every row under the default selector, so the knob's other values live here.
#
# Run by the --run-gate-tests arm (any <tests-dir>/*.test.sh; must exit 0).
set -uo pipefail
source "$(dirname "${BASH_SOURCE[0]}")/../../gate-sdk/lib/test-hermetic.sh"

BIN="$GATE_SDK_NATIVE_BIN"
[[ -x "$BIN" ]] || { echo "inline-eval.test: the gate binary $BIN is absent — build it first"; exit 2; }
BIN="$(cd "$(dirname "$BIN")" && pwd -P)/$(basename "$BIN")"

fails=0
checks=0
tmp="$(cd "$(mktemp -d)" && pwd -P)"
trap 'rm -rf "$tmp"' EXIT

mkdir -p "$tmp/cwd"
git -C "$tmp/cwd" init -q
: >"$tmp/default.knobs"
printf 'GUARD_KIT_INLINE_EVAL = advise\n' >"$tmp/advise.knobs"
printf 'GUARD_KIT_INLINE_EVAL = off\n' >"$tmp/off.knobs"
printf 'GUARD_KIT_INLINE_EVAL = warn\n' >"$tmp/bad.knobs"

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
        0) if grep -qF "reads at run time" "$tmp/out"; then echo advise; else echo pass; fi ;;
        *) echo "exit $rc" ;;
    esac
}

want() {  # $1=label $2=knob file $3=command $4=want (block|advise|pass) $5=text stderr or stdout must carry
    checks=$((checks + 1))
    local got; got="$(verdict "$2" "$3")"
    if [[ "$got" != "$4" ]]; then
        echo "  FAIL [$1]: '$3' gave $got, want $4 — $(cat "$tmp/err" "$tmp/out")"
        fails=$((fails + 1))
    elif [[ "$got" == pass ]] && grep -qF "reads at run time" "$tmp/err"; then
        echo "  FAIL [$1]: rule inline_eval spoke on a passing call — $(cat "$tmp/err")"
        fails=$((fails + 1))
    elif [[ -n "$5" ]] && ! grep -qF -- "$5" "$tmp/err" "$tmp/out"; then
        echo "  FAIL [$1]: '$3' did not carry '$5' — $(cat "$tmp/err" "$tmp/out")"
        fails=$((fails + 1))
    fi
}

loader="python3 -c 'exec(open(\"x.py\").read())'"

# --- the knob: the default blocks, advise lets the call run with the corrective, off declines, and any other value refuses
want "default"       "$tmp/default.knobs" "$loader" block "'python3 <file>'"
want "advise"        "$tmp/advise.knobs"  "$loader" advise "'python3 <file>'"
want "off"           "$tmp/off.knobs"     "$loader" pass ""
want "refused-value" "$tmp/bad.knobs"     "git status" block "GUARD_KIT_INLINE_EVAL must be block|advise|off (got 'warn')"

if [[ "$fails" -gt 0 ]]; then
    echo "inline-eval.test: $fails of $checks assertion(s) failed"
    exit 1
fi
echo "inline-eval.test: ok ($checks assertions; the python firing row blocks under the default selector, advises with the named-script steer under advise and passes under off, and a refused value blocks with the validator's message)"
exit 0
