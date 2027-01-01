#!/usr/bin/env bash
# spec: lifecycle-kit/SPEC.md §bin/enter-stage.sh — --rename end-to-end through a sandboxed enter-stage: both surfaces rewritten in one motion, the columns-2-to-last witness proved rather than assumed, the half-landed hand-rename healed, every refusal writing nothing, the idempotent no-op, and --simulate --rename writing nothing while prefixing every line
set -uo pipefail
source "$(dirname "${BASH_SOURCE[0]}")/../../gate-sdk/lib/test-hermetic.sh"

# spec: lifecycle-kit/SPEC.md §bin/enter-stage.sh — the second sanctioned caller: this harness
# drives the arm from a non-git sandbox cwd, which bin/run-gates.sh refuses by design (it cds to
# the git toplevel and a `mktemp -d` is no repository), so it resolves the binary through
# gate_arm_run rather than through that front-end.
SANDBOX="$(mktemp -d)"
trap 'rm -rf "$SANDBOX"' EXIT

fails=0
note() { echo "  FAIL [$1]: $2"; fails=$((fails + 1)); }

seed() {  # $1=sandbox subdir  $2=header name  $3=stamp column-1 name
    local sb="$1" hdr="$2" col1="$3"
    mkdir -p "$sb/.workflow"
    cat >"$sb/TASK-QUEUE.md" <<EOF
# TASK-QUEUE.md

## Iteration: $hdr

## New Features

## Technical Debt

## Done
EOF
    cat >"$sb/.workflow/WORKFLOW-STATE.txt" <<EOF
# contract: lifecycle-kit/SPEC.md §check-stage-evidence

---

$col1 scope aaaaaaaa 2026-06-01 none
$col1 build bbbbbbbb 2026-06-02 none
$col1 validate cccccccc 2026-06-03 none
EOF
    cp "$sb/TASK-QUEUE.md" "$sb/queue.before"
    cp "$sb/.workflow/WORKFLOW-STATE.txt" "$sb/state.before"
}

run_rename() {  # $1=sandbox subdir, rest = argv after the tool name
    local sb="$1"; shift
    ( cd "$sb" && gate_env GATE_SDK_TMP_DIR="$sb/scratch" && gate_arm_run --enter-stage "$@" 2>&1 )
}

fields_2_to_nf() { awk '/^---[[:space:]]*$/ { f = 1; next } f && NF { s = ""; for (i = 2; i <= NF; i++) s = s (i > 2 ? " " : "") $i; print s }' "$1"; }

unchanged() {  # $1=sandbox subdir  $2=assertion label
    cmp -s "$1/queue.before" "$1/TASK-QUEUE.md" || note "$2" "the queue was written"
    cmp -s "$1/state.before" "$1/.workflow/WORKFLOW-STATE.txt" || note "$2" "the state file was written"
}

# --- both surfaces rewritten in one motion, columns 2 through NF intact ---
ok="$SANDBOX/ok"
seed "$ok" old-name old-name
pre="$(fields_2_to_nf "$ok/state.before")"
out="$(run_rename "$ok" --rename new-name)"; rc=$?
[[ "$rc" -eq 0 ]] || note write "want exit 0, got $rc -- $out"
grep -q '^## Iteration: new-name$' "$ok/TASK-QUEUE.md" || note write-header "the queue header was not renamed"
[[ "$(awk '/^---[[:space:]]*$/ { f = 1; next } f && NF && $1 != "new-name" { c++ } END { print c + 0 }' \
    "$ok/.workflow/WORKFLOW-STATE.txt")" == 0 ]] \
    || note write-stamps "a stamp's column 1 was left at the old name"
[[ "$pre" == "$(fields_2_to_nf "$ok/.workflow/WORKFLOW-STATE.txt")" ]] \
    || note witness "columns 2 through NF (stage, session id, date, head) moved under the rename"
[[ "$(wc -l <"$ok/state.before")" == "$(wc -l <"$ok/.workflow/WORKFLOW-STATE.txt")" ]] \
    || note witness-shape "the rename changed the state file's line count"
grep -qF 'commit' <<<"$out" || note report "the report does not tell the caller to commit both files: $out"
grep -qF 'TASK-QUEUE.md' <<<"$out" || note report-queue "the report does not name the queue: $out"
grep -qF 'WORKFLOW-STATE.txt' <<<"$out" || note report-state "the report does not name the state file: $out"

# --- the half-landed hand-rename heals from either side ---
for half in header stamps; do
    hb="$SANDBOX/half-$half"
    if [[ "$half" == header ]]; then seed "$hb" new-name old-name; else seed "$hb" old-name new-name; fi
    out="$(run_rename "$hb" --rename new-name)"; rc=$?
    [[ "$rc" -eq 0 ]] || note "heal-$half" "want exit 0, got $rc -- $out"
    grep -q '^## Iteration: new-name$' "$hb/TASK-QUEUE.md" || note "heal-$half-header" "header not healed"
    [[ "$(awk '/^---[[:space:]]*$/ { f = 1; next } f && NF && $1 != "new-name" { c++ } END { print c + 0 }' \
        "$hb/.workflow/WORKFLOW-STATE.txt")" == 0 ]] || note "heal-$half-stamps" "stamps not healed"
done

# --- the idempotent no-op ---
idem="$SANDBOX/idempotent"
seed "$idem" same-name same-name
out="$(run_rename "$idem" --rename same-name)"; rc=$?
[[ "$rc" -eq 0 ]] || note idempotent "want exit 0, got $rc -- $out"
grep -qF 'idempotent no-op' <<<"$out" || note idempotent-report "the no-op was not reported as one: $out"
unchanged "$idem" idempotent-write

# --- every refusal writes nothing ---
ref="$SANDBOX/refusals"
for bad in "" "two words" "—" "Upper-Case" "-leading-dash"; do
    rm -rf "$ref"; seed "$ref" old-name old-name
    out="$(run_rename "$ref" --rename "$bad")"; rc=$?
    [[ "$rc" -eq 2 ]] || note "refuse[$bad]" "want exit 2, got $rc -- $out"
    unchanged "$ref" "refuse-write[$bad]"
done
rm -rf "$ref"; seed "$ref" old-name old-name
out="$(run_rename "$ref" --rename a b)"; rc=$?
[[ "$rc" -eq 2 ]] || note refuse-arity "--rename with two names: want exit 2, got $rc -- $out"
unchanged "$ref" refuse-arity-write

# spec: lifecycle-kit/SPEC.md §bin/enter-stage.sh — the placeholder refusal precedes the slug grammar so its message names the writer that owns the value, not a malformed name
rm -rf "$ref"; seed "$ref" old-name old-name
out="$(run_rename "$ref" --rename "—")"
grep -qF 'boundary reset' <<<"$out" \
    || note refuse-placeholder-message "the placeholder refusal did not name the boundary reset: $out"

# --- a pre-flight refusal writes nothing: a stamp naming a stage the machine does not know ---
pf="$SANDBOX/preflight"
seed "$pf" old-name old-name
printf 'old-name notastage eeeeeeee 2026-06-05 none\n' >>"$pf/.workflow/WORKFLOW-STATE.txt"
cp "$pf/.workflow/WORKFLOW-STATE.txt" "$pf/state.before"
out="$(run_rename "$pf" --rename new-name)"; rc=$?
[[ "$rc" -eq 1 ]] || note preflight "a check-stage-evidence refusal: want exit 1, got $rc -- $out"
grep -qF 'STAGE-EVIDENCE' <<<"$out" || note preflight-relay "the gate's output was not relayed: $out"
unchanged "$pf" preflight-write

# --- --simulate --rename writes nothing and prefixes every line ---
sim="$SANDBOX/simulate"
seed "$sim" old-name old-name
out="$(run_rename "$sim" --simulate --rename new-name)"; rc=$?
[[ "$rc" -eq 0 ]] || note simulate "want exit 0, got $rc -- $out"
unchanged "$sim" simulate-write
if grep -qv '^enter-stage (simulate): ' <<<"$out"; then
    note simulate-prefix "an unprefixed line escaped --simulate: $out"
fi
grep -qF 'new-name' <<<"$out" || note simulate-relay "the simulate report does not name the new name: $out"

simn="$SANDBOX/simulate-noop"
seed "$simn" same-name same-name
out="$(run_rename "$simn" --simulate --rename same-name)"; rc=$?
[[ "$rc" -eq 0 ]] || note simulate-noop "want exit 0, got $rc -- $out"
grep -qF 'idempotent no-op' <<<"$out" || note simulate-noop-report "the would-be no-op was not reported: $out"
if grep -qv '^enter-stage (simulate): ' <<<"$out"; then
    note simulate-noop-prefix "the would-be no-op line is unprefixed: $out"
fi
unchanged "$simn" simulate-noop-write

# --- a name an earlier iteration of the history carries, refused only where a measure is bound ---
held="$SANDBOX/held"
stamped() { sed -i "s/^\(.* 2026-06-0[123]\) .*/\1 $2/" "$1/.workflow/WORKFLOW-STATE.txt"; }  # $1=sandbox  $2=the start's head
landed() { git -C "$1" add -A && git -C "$1" -c user.name=t -c user.email=t@e.test commit -q -m "$2"; }
git init -q "$held"
seed "$held" first first
stamped "$held" aaaaaaa1; landed "$held" first
seed "$held" second second
stamped "$held" bbbbbbb2; landed "$held" second
seed "$held" third third
stamped "$held" ccccccc3
cp "$held/.workflow/WORKFLOW-STATE.txt" "$held/state.before"
mkdir -p "$held/scripts"
export DRIFT_KIT_KNOB_FILE="$held/scripts/drift-config.knobs"
bind='DRIFT_KIT_KPI_TARGETS[kpi-overhead] = baseline=3 target=1 revert=5 every=2 from=first objective=o'
for sim in '' --simulate; do
    printf '%s\n' "$bind" >"$held/scripts/drift-config.knobs"
    out="$(run_rename "$held" ${sim:+"$sim"} --rename first)"; rc=$?
    [[ "$rc" -eq 2 ]] || note "held[$sim]" "a name the history holds: want exit 2, got $rc -- $out"
    grep -qF 'DRIFT_KIT_KPI_TARGETS' <<<"$out" || note "held-message[$sim]" "the refusal does not name what binds it: $out"
    unchanged "$held" "held-write[$sim]"
done
out="$(run_rename "$held" --simulate --rename fourth)"; rc=$?
[[ "$rc" -eq 0 ]] || note held-new "a new name: want exit 0, got $rc -- $out"
: >"$held/scripts/drift-config.knobs"
out="$(run_rename "$held" --rename first)"; rc=$?
[[ "$rc" -eq 0 ]] || note held-unbound "a held name with nothing bound: want exit 0, got $rc -- $out"
landed "$held" third
printf '%s\n' "$bind" >"$held/scripts/drift-config.knobs"
cp "$held/TASK-QUEUE.md" "$held/queue.before"; cp "$held/.workflow/WORKFLOW-STATE.txt" "$held/state.before"
out="$(run_rename "$held" --rename first)"; rc=$?
[[ "$rc" -eq 0 ]] && grep -qF 'idempotent no-op' <<<"$out" || note held-noop "the name it has already: want a no-op, got $rc -- $out"
out="$(run_rename "$held" --rename third)"; rc=$?
[[ "$rc" -eq 0 ]] || note held-own "a name only this iteration carried: want exit 0, got $rc -- $out"

# --- a CRLF pair comes back CRLF from every writer, and says what its LF twin says ---
all_crlf() { [[ -s "$1" && "$(tr -dc '\r' <"$1" | wc -c)" -eq "$(tr -dc '\n' <"$1" | wc -c)" ]]; }
for act in '--rename new-name' build scope; do
    label="crlf[$act]"
    rm -rf "$SANDBOX/twin-lf" "$SANDBOX/twin-crlf"
    for eol in lf crlf; do
        tw="$SANDBOX/twin-$eol"
        seed "$tw" old-name old-name
        printf 'old-name close dddddddd 2026-06-04 none\n' >>"$tw/.workflow/WORKFLOW-STATE.txt"
        printf '# the gap inbox\n\n- a gap\n' >"$tw/inbox.md"
        printf 'LIFECYCLE_KIT_BOUNDARY_TRUNCATE[] = inbox.md\n' >"$tw/twin.knobs"
        if [[ "$eol" == crlf ]]; then
            for f in TASK-QUEUE.md .workflow/WORKFLOW-STATE.txt inbox.md; do
                sed $'s/$/\r/' "$tw/$f" >"$tw/converted" && cat "$tw/converted" >"$tw/$f"
            done
        fi
        # shellcheck disable=SC2086 # the act is a word list on purpose
        out="$(LIFECYCLE_KIT_SESSION_ID=deadbeef01 LIFECYCLE_KIT_KNOB_FILE="$tw/twin.knobs" run_rename "$tw" $act)"; rc=$?
        [[ "$rc" -eq 0 ]] || note "$label-$eol" "want exit 0, got $rc -- $out"
    done
    for f in TASK-QUEUE.md .workflow/WORKFLOW-STATE.txt inbox.md; do
        all_crlf "$SANDBOX/twin-crlf/$f" || note "$label-ends" "$f lost its line ends: $(od -c "$SANDBOX/twin-crlf/$f" | tail -4)"
        cmp -s "$SANDBOX/twin-lf/$f" <(tr -d '\r' <"$SANDBOX/twin-crlf/$f") || note "$label-text" "$f reads otherwise than its LF twin: $(cat "$SANDBOX/twin-crlf/$f")"
    done
done

[[ "$fails" -eq 0 ]] || { echo "rename-iteration.test: $fails assertion(s) failed"; exit 1; }
echo "rename-iteration.test: clean (--rename writes both surfaces with columns 2 through NF proved unchanged, heals a half-landed rename from either side, no-ops idempotently, refuses empty/non-slug/placeholder/arity, a name its history holds where a measure is bound, and a red pre-flight with nothing written, and simulates read-only under its prefix)"
exit 0
