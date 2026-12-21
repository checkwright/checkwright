#!/usr/bin/env bash
# spec: delegation-kit/SPEC.md §Testing — consumer-smoke install (README.md §Install)
# cwd = scratch-consumer root; SMOKE_KIT_ROOT = the vendored delegation-kit copy.
# no-port: delegation-kit/SPEC.md §Testing — legs 2 and 3 of gate-sdk/SPEC.md §Consumer smoke, The port disposition, reaching this file by ground.
set -euo pipefail
: "${SMOKE_KIT_ROOT:?run via --run-consumer-smoke on the gate binary}"
SDK="$SMOKE_KIT_ROOT/../gate-sdk"   # the vendored gate-sdk beside this kit

# spec: delegation-kit/SPEC.md §Testing — one hermetic env prelude for the whole file: strip the whole DELEGATION_KIT_* namespace, then pin the knobs with no per-call home, so no assertion below inherits the host's config or writes a sample through it
while IFS= read -r knob; do unset "$knob"; done < <(env | grep -o '^DELEGATION_KIT_[A-Za-z0-9_]*' || true)
export DELEGATION_KIT_USAGE_HISTORY=""
export DELEGATION_KIT_PAUSE_PCT=80
export DELEGATION_KIT_PAUSE_PCT_7D=95

cat >> scripts/gates.list <<'EOF'
# delegation-kit
check-gate-tamper
check-agent-tier-explicit
check-brief-authority
check-delegation-clauses
EOF

snap="$(mktemp)"
now="$(date +%s)"
{
    printf 'five_hour_used_pct=95\n'
    printf 'five_hour_resets_at=%s\n' "$(( now + 3600 ))"
    printf 'updated_at=%s\n' "$now"
} > "$snap"
# spec: delegation-kit/SPEC.md §Testing — the cred pin stays at the invocation (gate-sdk/SPEC.md §check-test-hermetic wants line-local evidence): an absent path zeroes login_at so no ambient auth event reroutes this verdict
DELEGATION_KIT_CRED_FILE="$snap.nocred" bash "$SDK/bin/run-gates.sh" --usage-verdict "$snap" >/dev/null 2>&1 && vrc=0 || vrc=$?
if [[ "$vrc" -ne 1 ]]; then
    echo "delegation-kit/smoke: usage-verdict on a live 95% reading: want exit 1 (PAUSE), got $vrc" >&2
    rm -f "$snap"; exit 1
fi
rm -f "$snap"

# spec: delegation-kit/SPEC.md §The usage.txt contract — the --usage-poll arm through its file:// stub seam: happy path writes a contract-valid snapshot, fetch failure leaves a pre-seeded one byte-identical
pp="$PWD/.tmp/poller-smoke"
rm -rf "$pp"; mkdir -p "$pp"
printf '{"claudeAiOauth":{"accessToken":"smoke-stub-token","subscriptionType":"stub"}}\n' > "$pp/creds.json"
now="$(date +%s)"
printf '{"five_hour":{"utilization":12.5,"resets_at":%s},"seven_day":{"utilization":7,"resets_at":%s}}\n' \
    "$(( now + 3600 ))" "$(( now + 86400 ))" > "$pp/stub.json"
poller() {
    DELEGATION_KIT_USAGE_FILE="$pp/usage.txt" \
    DELEGATION_KIT_CRED_FILE="$pp/creds.json" \
    DELEGATION_KIT_ACCOUNT_CONFIG="$pp/absent.json" \
    DELEGATION_KIT_USAGE_ENDPOINT="$1" \
    bash "$SDK/bin/run-gates.sh" --usage-poll
}
poller "file://$pp/stub.json" || { echo "delegation-kit/smoke: poller happy path failed" >&2; exit 1; }
# spec: delegation-kit/SPEC.md §Testing — same line-local cred pin as the 95% check above
DELEGATION_KIT_CRED_FILE="$pp/absent.json" bash "$SDK/bin/run-gates.sh" --usage-verdict "$pp/usage.txt" >/dev/null || {
    echo "delegation-kit/smoke: poller snapshot did not verdict OK" >&2; exit 1; }
cp "$pp/usage.txt" "$pp/usage.before"
if poller "file://$pp/nonexistent.json" 2>/dev/null; then
    echo "delegation-kit/smoke: poller fetch failure exited zero" >&2; exit 1
fi
cmp -s "$pp/usage.before" "$pp/usage.txt" || {
    echo "delegation-kit/smoke: poller fetch failure touched the snapshot" >&2; exit 1; }
# spec: delegation-kit/SPEC.md §The usage.txt contract — a source with no five-hour window writes the empty pair beside the weekly one, which the verdict judges; neither axis refuses and leaves the snapshot
printf '{"five_hour":null,"seven_day":{"utilization":7,"resets_at":%s}}\n' "$(( now + 86400 ))" > "$pp/weekly.json"
poller "file://$pp/weekly.json" || { echo "delegation-kit/smoke: poller weekly-only payload failed" >&2; exit 1; }
grep -qx 'five_hour_used_pct=' "$pp/usage.txt" || {
    echo "delegation-kit/smoke: poller weekly-only payload did not write the empty five-hour pair" >&2; exit 1; }
DELEGATION_KIT_CRED_FILE="$pp/absent.json" bash "$SDK/bin/run-gates.sh" --usage-verdict "$pp/usage.txt" >/dev/null || {
    echo "delegation-kit/smoke: poller weekly-only snapshot did not verdict OK" >&2; exit 1; }
cp "$pp/usage.txt" "$pp/usage.before"
printf '{"five_hour":null,"seven_day":null}\n' > "$pp/none.json"
if poller "file://$pp/none.json" 2>/dev/null; then
    echo "delegation-kit/smoke: poller axis-less payload exited zero" >&2; exit 1
fi
cmp -s "$pp/usage.before" "$pp/usage.txt" || {
    echo "delegation-kit/smoke: poller axis-less payload touched the snapshot" >&2; exit 1; }
rm -rf "$pp"

# spec: delegation-kit/SPEC.md §The turn-end liveness hook — the --hook subagent-stop-liveness arm is exercised with a crafted payload on its allowing arm: the knob is emptied, so the reader is the binary's own compiled gate, and over a record naming a dead pid it reads green and allows. The route to the allowing arm is a reading rather than the absence of one, which is what a vendored consumer tree buys by holding the default — it must exit 0 and append exactly one grammar-conformant line
sp="$PWD/.tmp/stop-probe-smoke"
rm -rf "$sp"; mkdir -p "$sp"
# comment-tier-exempt: a pid above every attested pid_max is dead without a spawn, the same idiom evidence-kit's own producer-lock test buys its dead-record arms with — a live pid here would read red and refuse, which is the arm this one is not
printf 'pid=2147483646 run=smoke\n' > "$sp/smoke.run"
printf 'DELEGATION_KIT_LIVENESS_CMD =\n' > "$sp/delegation.knobs"
printf '{"session_id":"smoke","hook_event_name":"SubagentStop"}' | \
    DELEGATION_KIT_STOP_LOG="$sp/probe.log" \
    DELEGATION_KIT_KNOB_FILE="$sp/delegation.knobs" \
    GATE_SDK_TMP_DIR="$sp" \
    bash "$SDK/bin/run-gates.sh" --hook subagent-stop-liveness || {
    echo "delegation-kit/smoke: the SubagentStop hook did not exit 0 on its allowing arm" >&2; exit 1; }
probe_line="$(cat "$sp/probe.log")"
case "$probe_line" in
    *"event=SubagentStop"*"session=smoke"*"live=no"*"verdict=green"*"records=1"*"runs=smoke"*"decision=allow"*"keys="*) ;;
    *) echo "delegation-kit/smoke: hook line off grammar: $probe_line" >&2; exit 1 ;;
esac
if [[ "$(grep -c . "$sp/probe.log")" -ne 1 ]]; then
    echo "delegation-kit/smoke: the hook wrote more than one line for one firing" >&2; exit 1
fi
rm -rf "$sp"

# spec: delegation-kit/SPEC.md §install-delegation — the arm's round trip over an agent file, an agent definition and an absolute target outside the scratch repository, the targets bound through a per-invocation knob file since an indexed knob takes no environment override
ad="$PWD/.tmp/adopt-smoke"
rm -rf "$ad"; mkdir -p "$ad/agents"
outside="$(mktemp -d)"
case "$outside/" in
    "$PWD"/*) echo "delegation-kit/smoke: the outside target landed inside the scratch repository" >&2; exit 1 ;;
esac
printf '# Agent file\n\nThe consumer prose outside the markers.\n' > "$ad/AGENTS.md"
printf -- '---\nname: worker\n---\n\nA dispatched worker.\n' > "$ad/agents/worker.md"
printf 'A user-level agent definition.\n' > "$outside/worker.md"
targets=("$ad/AGENTS.md" "$ad/agents/worker.md" "$outside/worker.md")
{
    printf 'DELEGATION_KIT_CLAUSE_TARGETS[] = .tmp/adopt-smoke/AGENTS.md\n'
    printf 'DELEGATION_KIT_CLAUSE_TARGETS[] = .tmp/adopt-smoke/agents/worker.md\n'
    printf 'DELEGATION_KIT_CLAUSE_TARGETS[] = %s/worker.md\n' "$outside"
} > "$ad/delegation.knobs"
# shellcheck source=../../gate-sdk/lib/gate.sh
source "$SDK/lib/gate.sh"
gate_bin="$(gate_native_bin_spelled)"
adopt() { DELEGATION_KIT_KNOB_FILE="$ad/delegation.knobs" bash "$SDK/bin/run-gates.sh" "$@"; }
parity() { DELEGATION_KIT_KNOB_FILE="$ad/delegation.knobs" "$gate_bin" check-delegation-clauses; }
snap() { for f in "${targets[@]}"; do cp "$f" "$f.$1"; done; }
same() { for f in "${targets[@]}"; do cmp -s "$f" "$f.$1" || return 1; done; }
fail() { echo "delegation-kit/smoke: install-delegation: $1" >&2; rm -rf "$ad" "$outside"; exit 1; }
snap pre
adopt --install-delegation >/dev/null || fail "the first install failed"
grep -qx '<!-- delegation-kit:child-return:begin -->' "$outside/worker.md" || fail "the outside target was not written"
grep -qx '<!-- delegation-kit:producer-record:begin -->' "$ad/agents/worker.md" || fail "the producer-record clause was not written"
grep -qx '<!-- delegation-kit:scratch-owner:begin -->' "$ad/agents/worker.md" || fail "the scratch-owner clause was not written"
grep -qx '<!-- delegation-kit:wait-owes-producer:begin -->' "$ad/agents/worker.md" || fail "the wait-owes-producer clause was not written"
grep -qx '<!-- delegation-kit:denied-step:begin -->' "$ad/agents/worker.md" || fail "the denied-step clause was not written"
grep -qx '<!-- delegation-kit:protocol-pointer:begin -->' "$ad/AGENTS.md" || fail "the protocol pointer was not written into the agent file"
snap once
adopt --install-delegation >/dev/null || fail "the re-run failed"
same once || fail "a re-run over unchanged input changed bytes"
# spec: delegation-kit/SPEC.md §install-delegation — a trim declared inside one block is carried by the re-run and reads green
trim='<!-- delegation-kit-clause-trim: the smoke declines this clause here -->'
awk -v t="$trim" '/^<!-- delegation-kit:resume-journal:begin -->$/{print; print t; skip=1; next} /^<!-- delegation-kit:resume-journal:end -->$/{skip=0} !skip' \
    "$ad/AGENTS.md" > "$ad/trimmed" && mv "$ad/trimmed" "$ad/AGENTS.md"
adopt --install-delegation >/dev/null || fail "the re-run over a trim failed"
grep -qxF "$trim" "$ad/AGENTS.md" || fail "the re-run dropped the declared trim"
parity >/dev/null || fail "the parity gate reds on a trimmed install"
# spec: delegation-kit/SPEC.md §install-delegation — an outside target that is absent is unreachable, never red
mv "$outside/worker.md" "$outside/held"
parity | grep -q '1 unreachable' || fail "an absent outside target did not read unreachable"
# spec: gate-sdk/SPEC.md §The adopt-arm contract — all or nothing: a missing target refuses at exit 3 and no target is touched
for f in "$ad/AGENTS.md" "$ad/agents/worker.md"; do cp "$f" "$f.held"; done
adopt --install-delegation >/dev/null 2>&1 && rc=0 || rc=$?
[[ "$rc" -eq 3 ]] || fail "a missing target: want exit 3, got $rc"
for f in "$ad/AGENTS.md" "$ad/agents/worker.md"; do cmp -s "$f" "$f.held" || fail "a refused run wrote $f"; done
mv "$outside/held" "$outside/worker.md"
adopt --install-delegation --clauses no-such-clause >/dev/null 2>&1 && rc=0 || rc=$?
[[ "$rc" -eq 2 ]] || fail "an unknown --clauses name: want exit 2, got $rc"
# spec: gate-sdk/SPEC.md §The adopt-arm contract — the binary started below the top level, no kit root resolving from there, refuses at exit 2 with a help line naming the kit-root knobs
mkdir -p "$ad/below"
abs_bin="$gate_bin"
gate_path_rooted "$abs_bin" || abs_bin="$PWD/${gate_bin#./}"
below="$( { cd "$ad/below" && env -u GATE_SDK_ROOT -u GATE_SDK_KIT_DIRS DELEGATION_KIT_KNOB_FILE="$ad/delegation.knobs" "$abs_bin" --install-delegation; } 2>&1 )" && rc=0 || rc=$?
[[ "$rc" -eq 2 ]] || fail "a run below the top level with no kit root: want exit 2, got $rc"
grep -q 'help: .*GATE_SDK_KIT_DIRS.*GATE_SDK_ROOT' <<<"$below" || fail "the kit-root refusal carries no help line naming GATE_SDK_KIT_DIRS and GATE_SDK_ROOT"
# spec: delegation-kit/SPEC.md §install-delegation — the reviewer's and the builder's clauses install by name through --clauses, each block reading back as its rendering
adopt --install-delegation --clauses whole-slice-review,brief-adopts >/dev/null || fail "the reviewer and builder clauses did not install by name"
for c in whole-slice-review brief-adopts; do
    grep -qx "<!-- delegation-kit:$c:begin -->" "$ad/agents/worker.md" || fail "the $c clause was not written"
done
parity >/dev/null || fail "the parity gate reds on the reviewer and builder clauses"
# spec: gate-sdk/SPEC.md §The adopt-arm contract — a selection key naming no target refuses the arm and the gate at exit 2 and writes nothing; keyed right, the target holds its selected blocks alone and the gate reads green
cp "$ad/delegation.knobs" "$ad/full.knobs"
printf 'DELEGATION_KIT_TARGET_CLAUSES[.tmp/adopt-smoke/agents/nobody.md] = child-return\n' >> "$ad/delegation.knobs"
snap sel
adopt --install-delegation >/dev/null 2>&1 && rc=0 || rc=$?
[[ "$rc" -eq 2 ]] || fail "a selection key naming no target: want exit 2 from the arm, got $rc"
same sel || fail "a refused selection wrote a target"
parity >/dev/null 2>&1 && rc=0 || rc=$?
[[ "$rc" -eq 2 ]] || fail "a selection key naming no target: want exit 2 from the gate, got $rc"
cp "$ad/full.knobs" "$ad/delegation.knobs"
printf 'DELEGATION_KIT_TARGET_CLAUSES[.tmp/adopt-smoke/agents/worker.md] = wait-in-turn,child-return\n' >> "$ad/delegation.knobs"
adopt --install-delegation >/dev/null || fail "the selected run failed"
held="$(grep -x '<!-- delegation-kit:[a-z-]*:begin -->' "$ad/agents/worker.md" | tr '\n' ' ')"
[[ "$held" == '<!-- delegation-kit:wait-in-turn:begin --> <!-- delegation-kit:child-return:begin --> ' ]] ||
    fail "the selected target holds other than its two blocks: $held"
parity >/dev/null || fail "the parity gate reds on a selected install"
# spec: gate-sdk/SPEC.md §The adopt-arm contract — one file spelled twice with different selections refuses the arm and the gate at exit 2 and writes nothing
cp "$ad/delegation.knobs" "$ad/selected.knobs"
{
    printf 'DELEGATION_KIT_CLAUSE_TARGETS[] = ./.tmp/adopt-smoke/agents/worker.md\n'
    printf 'DELEGATION_KIT_TARGET_CLAUSES[./.tmp/adopt-smoke/agents/worker.md] = child-return\n'
} >> "$ad/delegation.knobs"
snap alias
adopt --install-delegation >/dev/null 2>&1 && rc=0 || rc=$?
[[ "$rc" -eq 2 ]] || fail "one file spelled twice with different selections: want exit 2 from the arm, got $rc"
same alias || fail "a refused alias wrote a target"
parity >/dev/null 2>&1 && rc=0 || rc=$?
[[ "$rc" -eq 2 ]] || fail "one file spelled twice with different selections: want exit 2 from the gate, got $rc"
cp "$ad/selected.knobs" "$ad/delegation.knobs"
# spec: gate-sdk/SPEC.md §The adopt-arm contract — --remove restores the pre-install bytes, and a second one is a quiet no-op
adopt --install-delegation --remove >/dev/null || fail "the removal failed"
same pre || fail "the removal did not restore the pre-install bytes"
[[ -z "$(adopt --install-delegation --remove)" ]] || fail "a second removal was not quiet"
rm -rf "$ad" "$outside"

# spec: delegation-kit/SPEC.md §The turn-end liveness hook — the template's worked POSIX reader, cut out of the vendored template as an adopter copies it, over a CI record whose stub `gh` answers each mapped status and an unmapped one
lr="$PWD/.tmp/liveness-reader-smoke"
rm -rf "$lr"; mkdir -p "$lr/bin" "$lr/runs"
awk '/^```sh$/{f=1; next} f && /^```$/{exit} f' "$SMOKE_KIT_ROOT/templates/liveness-reader.md" > "$lr/reader.sh"
[[ -s "$lr/reader.sh" ]] || { echo "delegation-kit/smoke: templates/liveness-reader.md carries no sh reader" >&2; exit 1; }
# spec: delegation-kit/SPEC.md §The turn-end liveness hook — the worked PowerShell reader takes every case below beside the POSIX one where `pwsh` resolves, which `--with-foreign-shells` provides a Linux host lacking it
awk '/^```powershell$/{f=1; next} f && /^```$/{exit} f' "$SMOKE_KIT_ROOT/templates/liveness-reader.md" > "$lr/reader.ps1"
[[ -s "$lr/reader.ps1" ]] || { echo "delegation-kit/smoke: templates/liveness-reader.md carries no PowerShell reader" >&2; exit 1; }
readers=(sh)
if command -v pwsh >/dev/null 2>&1; then readers+=(pwsh); fi
read_liveness() {
    case $1 in
        sh) PATH="$lr/bin:$PATH" sh "$lr/reader.sh" "$gate_bin" "$lr/runs" ;;
        pwsh) PATH="$lr/bin:$PATH" pwsh -NoProfile -File "$lr/reader.ps1" "$gate_bin" "$lr/runs" ;;
    esac
}
# spec: delegation-kit/SPEC.md §The turn-end liveness hook — each case's reader must exit as wanted inside the hook's ten-second bound
want_reader() {
    local want=$1 what=$2 rd started took rc
    for rd in "${readers[@]}"; do
        started=$SECONDS
        read_liveness "$rd" && rc=0 || rc=$?
        took=$(( SECONDS - started ))
        [[ "$rc" -eq "$want" && "$took" -lt 10 ]] || {
            echo "delegation-kit/smoke: the $rd liveness reader on $what: want exit $want inside 10s, got $rc after ${took}s" >&2; exit 1; }
    done
}
printf '#!/bin/sh\ncat "%s/status"\n' "$lr" > "$lr/bin/gh"
chmod +x "$lr/bin/gh"
printf 'kind=ci id=101\n' > "$lr/runs/ci.job"
for pair in queued=1 in_progress=1 waiting=1 requested=1 pending=1 completed=0 unmapped=3; do
    printf '%s\n' "${pair%=*}" > "$lr/status"
    want_reader "${pair#*=}" "a '${pair%=*}' run"
done
# spec: delegation-kit/SPEC.md §The turn-end liveness hook — a sample ignoring its stop is killed inside the hook's ten-second bound, and the reader exits 3
printf '#!/bin/sh\ntrap "" TERM\nsleep 30 >/dev/null\n' > "$lr/bin/gh"
want_reader 3 "a sample ignoring TERM"
# spec: delegation-kit/SPEC.md §The turn-end liveness hook — a sample stopped at the deadline fails whatever it exits with, so one answering its stop with a mapped status and exit 0 still exits 3
printf '#!/bin/sh\ntrap "echo completed; exit 0" TERM\nsleep 30 >/dev/null & wait\n' > "$lr/bin/gh"
want_reader 3 "a sample answering its stop with exit 0"
# spec: delegation-kit/SPEC.md §The turn-end liveness hook — a descendant still holding the sample's stdout, past its kill or past its exit, holds the reader no longer
printf '#!/bin/sh\ntrap "" TERM\nsleep 30\n' > "$lr/bin/gh"
want_reader 3 "a killed sample whose child holds stdout"
printf '#!/bin/sh\necho completed\nsleep 30 &\n' > "$lr/bin/gh"
want_reader 0 "an exited sample whose child holds stdout"
rm -rf "$lr"

bash "$SDK/bin/run-gates.sh" --emit graph > scripts/CHECK-GRAPH.html
