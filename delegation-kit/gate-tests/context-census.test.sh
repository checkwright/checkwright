#!/usr/bin/env bash
# spec: delegation-kit/SPEC.md §The context-size check — the census over a sandbox sessions dir holding three top-level sessions and their agents: bare reads the resolved session's agents, --all every agent, a session8 its agents, a .jsonl as given; an agent copied under a second session is read once and counted; the summary counts the agents compacted short of the size and its peak, and advises above zero; an empty size dashes the flag columns; a window past every record drops every agent; a malformed operand, a malformed or repeated --since, an unresolvable session and a missing .jsonl exit 2, an absent, unlistable or unsearchable sessions dir 3.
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
S="$tmp/sessions"
A=1111aaaa-0000-0000-0000-000000000000
B=2222bbbb-0000-0000-0000-000000000000
mkdir -p "$S/$A/subagents" "$S/$B/subagents"

rec() { printf '{"type":"assistant","timestamp":"%s","message":{"id":"%s","model":"m","usage":{"input_tokens":%s,"cache_creation_input_tokens":%s,"cache_read_input_tokens":%s,"output_tokens":1}}}\n' "$1" "$2" "$3" "${5:-0}" "$4"; }
compact() { printf '{"type":"system","subtype":"compact_boundary","timestamp":"%s","compactMetadata":{"trigger":"auto","preTokens":150}}\n' "$1"; }

: >"$S/$A.jsonl"
: >"$S/$B.jsonl"
{ rec 2026-01-02T03:00:00.000Z m1 10 50; rec 2026-01-02T03:01:00.000Z m2 10 110; rec 2026-01-02T03:02:00.000Z m3 10 130; compact 2026-01-02T03:03:00.000Z; rec 2026-01-02T03:04:00.000Z m4 5 20 3; } >"$S/$A/subagents/agent-a1111111111.jsonl"
printf '{"agentType":"worker"}' >"$S/$A/subagents/agent-a1111111111.meta.json"
{ rec 2026-01-02T04:00:00.000Z m5 10 20; rec 2026-01-02T04:00:30.000Z m6 10 30; } >"$S/$A/subagents/agent-a2222222222.jsonl"
{ rec 2026-01-02T02:00:00.000Z m7 10 200; rec 2026-01-02T02:00:10.000Z m8 10 210; } >"$S/$B/subagents/agent-b3333333333.jsonl"
C=3333cccc-0000-0000-0000-000000000000
mkdir -p "$S/$C/subagents"
: >"$S/$C.jsonl"
{ rec 2026-01-02T05:00:00.000Z m9 10 60; compact 2026-01-02T05:01:00.000Z; rec 2026-01-02T05:02:00.000Z m10 10 20; } >"$S/$C/subagents/agent-c4444444444.jsonl"

_fe() { ( cd "$t" && DELEGATION_KIT_SESSIONS_DIR="${SDIR-$S}" DELEGATION_KIT_CONTEXT_HANDOFF="${SIZE-100}" CLAUDE_CODE_SESSION_ID="$A" CLAUDE_CODE_CHILD_SESSION='' bash "$FE" --emit context-census "$@" 2>"$tmp/err" ); }

L1="1111aaaa a1111111 worker peak=140 in=35 out=4 cr=310 cw=3 wall=240 past=yes after=2 compacted=1 no-handoff"
L2="1111aaaa a2222222 - peak=40 in=20 out=2 cr=50 cw=0 wall=30 past=no after=0 compacted=0 ok"
L3="2222bbbb b3333333 - peak=220 in=20 out=2 cr=410 cw=0 wall=10 past=yes after=1 compacted=0 ok"
L4="3333cccc c4444444 - peak=70 in=20 out=2 cr=80 cw=0 wall=120 past=no after=0 compacted=0 ok"
ADVISE="context-census: advisory: 1 agent(s) compacted before reaching 100; a hand-off size at or above the context where the harness compacts never fires."

out="$(_fe)"; rc=$?
[[ "$rc" -eq 0 && "$out" == "$L1"$'\n'"$L2"$'\n'"context-census: 2 agent(s), 1 past 100, 1 no-handoff, 0 short of 100, peak 140" ]] || fail "bare must read the resolved session's two agents (rc=$rc): $out $(<"$tmp/err")"
out="$(_fe --all)"; rc=$?
[[ "$rc" -eq 0 && "$out" == "$L3"$'\n'"$L1"$'\n'"$L2"$'\n'"$L4"$'\n'"context-census: 4 agent(s), 2 past 100, 1 no-handoff, 1 short of 100, peak 220"$'\n'"$ADVISE" ]] || fail "--all must read every agent, oldest first, and advise on the one compacted short of the size (rc=$rc): $out $(<"$tmp/err")"
out="$(_fe 2222bbbb)"; rc=$?
[[ "$rc" -eq 0 && "$out" == "$L3"$'\n'"context-census: 1 agent(s), 1 past 100, 0 no-handoff, 0 short of 100, peak 220" ]] || fail "a session8 must read its agents (rc=$rc): $out $(<"$tmp/err")"
out="$(_fe 3333cccc)"; rc=$?
[[ "$rc" -eq 0 && "$out" == "$L4"$'\n'"context-census: 1 agent(s), 0 past 100, 0 no-handoff, 1 short of 100, peak 70"$'\n'"$ADVISE" ]] || fail "an agent compacted before the size must count short of it and advise (rc=$rc): $out $(<"$tmp/err")"
out="$(_fe "$S/$A/subagents/agent-a2222222222.jsonl")"; rc=$?
[[ "$rc" -eq 0 && "$out" == "$L2"$'\n'"context-census: 1 agent(s), 0 past 100, 0 no-handoff, 0 short of 100, peak 40" ]] || fail "a .jsonl must be read as given (rc=$rc): $out $(<"$tmp/err")"
out="$(SIZE='' _fe 2222bbbb)"; rc=$?
[[ "$rc" -eq 0 && "$out" == "2222bbbb b3333333 - peak=220 in=20 out=2 cr=410 cw=0 wall=10 past=- after=- compacted=- -"$'\n'"context-census: 1 agent(s), - past -, - no-handoff, - short of -, peak 220" ]] || fail "an empty size must dash the flag columns (rc=$rc): $out"
out="$(_fe --all --since 1d)"; rc=$?
[[ "$rc" -eq 0 && "$out" == "context-census: 0 agent(s), 0 past 100, 0 no-handoff, 0 short of 100, peak -" ]] || fail "a window past every record must drop every agent (rc=$rc): $out $(<"$tmp/err")"
for bad in "--since" "--since 0h" "--since 01d" "--since 1w" "--since 1h --since 2h"; do
    # shellcheck disable=SC2086
    _fe --all $bad >/dev/null; rc=$?
    [[ "$rc" -eq 2 ]] && grep -q 'usage: --emit context-census' "$tmp/err" || fail "'$bad' must refuse at exit 2 naming the usage (rc=$rc): $(<"$tmp/err")"
done

D=4444dddd-0000-0000-0000-000000000000
mkdir -p "$S/$D"
cp -Rp "$S/$A/subagents" "$S/$D/subagents"
out="$(_fe --all)"; rc=$?
[[ "$rc" -eq 0 && "$out" == "$L3"$'\n'"$L1"$'\n'"$L2"$'\n'"$L4"$'\n'"context-census: 4 agent(s), 2 past 100, 1 no-handoff, 1 short of 100, peak 220"$'\n'"$ADVISE"$'\n'"context-census: 2 copied agent transcript(s) left out — each has the bytes of one that was read" ]] || fail "--all must read a copied agent once and count the copies (rc=$rc): $out $(<"$tmp/err")"

for bad in not-a-key --every "x.json"; do
    _fe "$bad" >/dev/null; rc=$?
    [[ "$rc" -eq 2 ]] && grep -q 'neither a transcript path' "$tmp/err" || fail "operand '$bad' must refuse at exit 2 (rc=$rc): $(<"$tmp/err")"
done
_fe 9999zzzz >/dev/null; rc=$?
[[ "$rc" -eq 2 ]] && grep -q 'no session resolves for 9999zzzz' "$tmp/err" || fail "an unresolvable session must refuse at exit 2 (rc=$rc): $(<"$tmp/err")"
_fe "$tmp/nope.jsonl" >/dev/null; rc=$?
[[ "$rc" -eq 2 ]] && grep -q 'no transcript at' "$tmp/err" || fail "a missing .jsonl must refuse at exit 2 (rc=$rc): $(<"$tmp/err")"
SIZE=0 _fe --all >/dev/null; rc=$?
[[ "$rc" -eq 2 ]] && grep -q 'DELEGATION_KIT_CONTEXT_HANDOFF' "$tmp/err" || fail "a zero size must refuse at exit 2 naming the knob (rc=$rc): $(<"$tmp/err")"
SDIR="$tmp/absent" _fe --all >/dev/null; rc=$?
[[ "$rc" -eq 3 ]] && grep -q 'cannot read the sessions dir' "$tmp/err" || fail "an absent sessions dir must exit 3 (rc=$rc): $(<"$tmp/err")"
if [[ "$(id -u)" != 0 ]] && mkdir "$tmp/sealed" && chmod 000 "$tmp/sealed" && ! ls "$tmp/sealed" >/dev/null 2>&1; then
    SDIR="$tmp/sealed" _fe 9999zzzz >/dev/null; rc=$?
    [[ "$rc" -eq 3 ]] && grep -q 'cannot list the sessions dir' "$tmp/err" || fail "a session8 sought in a sessions dir that cannot be listed must exit 3, never read as no session (rc=$rc): $(<"$tmp/err")"
    SDIR="$tmp/sealed" _fe --all >/dev/null; rc=$?
    chmod 755 "$tmp/sealed"
    [[ "$rc" -eq 3 ]] && grep -q 'cannot list the sessions dir' "$tmp/err" || fail "a sessions dir that cannot be listed must exit 3, never an empty census (rc=$rc): $(<"$tmp/err")"
fi
if [[ "$(id -u)" != 0 ]] && mkdir "$tmp/listable" && : >"$tmp/listable/agent-x.jsonl" && chmod 444 "$tmp/listable" && ! [[ -e "$tmp/listable/agent-x.jsonl" ]]; then
    SDIR="$tmp/listable" _fe --all >/dev/null; rc=$?
    chmod 755 "$tmp/listable"
    [[ "$rc" -eq 3 ]] && grep -q 'cannot list the sessions dir' "$tmp/err" || fail "a sessions dir readable but not searchable must exit 3, never an empty census (rc=$rc): $(<"$tmp/err")"
fi

[[ "$fails" -eq 0 ]] && { echo "context-census.test.sh: all cases passed"; exit 0; }
echo "context-census.test.sh: $fails failure(s)"
exit 1
