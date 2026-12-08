#!/usr/bin/env bash
# spec: delegation-kit/SPEC.md §The context-size check — the hook fed as the harness feeds it: silent on a top-level payload, with the size empty, below the size and between bands; an advisory naming the context, the size and the knob at the crossing and a quarter past; under two bands the quarter step is silent and the step to a half past advises; the operator notice, exit 0, on an absent transcript, a refused size and a refused bands count.
#
# Run by the --run-gate-tests arm (any <tests-dir>/*.test.sh; must exit 0).
set -uo pipefail
source "$(dirname "${BASH_SOURCE[0]}")/../../gate-sdk/lib/test-hermetic.sh"

DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"   # delegation-kit/
FE="$(cd "$DIR/../gate-sdk/bin" && pwd)/run-gates.sh"

fails=0
tmp="$(mktemp -d)"
trap 'rm -rf "$tmp"' EXIT
fail() { echo "  FAIL: $*"; fails=$((fails + 1)); }

t="$tmp/repo"
mkdir -p "$t"
( cd "$t" && git init -q . ) >/dev/null 2>&1

rec() { printf '{"type":"assistant","message":{"id":"%s","model":"m","usage":{"input_tokens":0,"cache_creation_input_tokens":0,"cache_read_input_tokens":%s,"output_tokens":1}}}\n' "$1" "$2"; }
tool() { printf '{"type":"user","message":{"content":"x"}}\n'; }
transcript() { local f="$tmp/$1.jsonl"; shift; : >"$f"; for c in "$@"; do rec "m$RANDOM$c" "$c" >>"$f"; tool >>"$f"; done; printf '%s' "$f"; }
payload() { printf '{"hook_event_name":"PreToolUse","tool_name":"Bash"%s,"transcript_path":"%s"}' "$1" "$2"; }

_hook() { ( cd "$t" && DELEGATION_KIT_CONTEXT_HANDOFF="${SIZE-100}" DELEGATION_KIT_CONTEXT_HANDOFF_BANDS="${BANDS-4}" bash "$FE" --hook context-size-advisory 2>"$tmp/err" ); }
AGENT=',"agent_id":"abc","agent_type":"worker"'

silent() {
    local name="$1" out rc; out="$(_hook <"$2")"; rc=$?
    [[ "$rc" -eq 0 && -z "$out" ]] || fail "$name must be silent (rc=$rc): $out $(<"$tmp/err")"
}
advised() {
    local name="$1" out rc; out="$(_hook <"$2")"; rc=$?
    [[ "$rc" -eq 0 && "$out" == *"context is $3 tokens, past the hand-off size of 100 that DELEGATION_KIT_CONTEXT_HANDOFF sets"*"hand back"* ]] || fail "$name must advise at $3 (rc=$rc): $out $(<"$tmp/err")"
}
notice() {
    local name="$1" out rc; out="$(_hook <"$2")"; rc=$?
    [[ "$rc" -eq 0 && "$out" == *"$3"*"the call was allowed"* ]] || fail "$name must give the operator notice naming '$3' (rc=$rc): $out $(<"$tmp/err")"
}

payload "$AGENT" "$(transcript crossing 50 110)" >"$tmp/crossing"
payload "" "$(transcript crossing-top 50 110)" >"$tmp/top"
payload "$AGENT" "$(transcript below 50 90)" >"$tmp/below"
payload "$AGENT" "$(transcript between 110 120)" >"$tmp/between"
payload "$AGENT" "$(transcript quarter 120 130)" >"$tmp/quarter"
payload "$AGENT" "$tmp/nope.jsonl" >"$tmp/absent"
payload "$AGENT" "$(transcript half 140 155)" >"$tmp/half"

advised "the crossing" "$tmp/crossing" 110
advised "a quarter past" "$tmp/quarter" 130
silent "a top-level payload" "$tmp/top"
silent "below the size" "$tmp/below"
silent "between bands" "$tmp/between"
SIZE='' silent "an empty size" "$tmp/crossing"
notice "an absent transcript" "$tmp/absent" "cannot read the transcript"
SIZE=1.5 notice "a refused size" "$tmp/crossing" "DELEGATION_KIT_CONTEXT_HANDOFF"
BANDS=2 silent "the quarter step under two bands" "$tmp/quarter"
BANDS=2 advised "a half past under two bands" "$tmp/half" 155
for bad in 0 "" 1.5; do
    BANDS="$bad" notice "a refused bands count '$bad'" "$tmp/crossing" "DELEGATION_KIT_CONTEXT_HANDOFF_BANDS"
done

[[ "$fails" -eq 0 ]] && { echo "context-size-advisory.test.sh: all cases passed"; exit 0; }
echo "context-size-advisory.test.sh: $fails failure(s)"
exit 1
