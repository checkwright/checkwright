#!/usr/bin/env bash
# spec: drift-kit/SPEC.md §Testing — advisory report smoke; the report is no gate, so the
# installer proves it inline (guard-kit's precedent). Also gate-sdk/SPEC.md §Consumer smoke.
# cwd = scratch-consumer root; SMOKE_KIT_ROOT = the vendored drift-kit copy.
# no-port: drift-kit/SPEC.md §Testing — leg 3 of gate-sdk/SPEC.md §Consumer smoke, The port disposition, reaching this file by ground; assertion B, leg 2's text reader, reads no kit shipping no checks/.
set -euo pipefail
: "${SMOKE_KIT_ROOT:?run via --run-consumer-smoke on the gate binary}"
# shellcheck source=../../gate-sdk/lib/gate.sh
source "$SMOKE_KIT_ROOT/../gate-sdk/lib/gate.sh"

mkdir -p scripts
cp "$SMOKE_KIT_ROOT/templates/drift-config.knobs" scripts/drift-config.knobs
cp "$SMOKE_KIT_ROOT/templates/kpis.list"       scripts/kpis.list
cat >> scripts/gates.list <<'EOF'
# drift-kit
check-drift-clauses
EOF

work="$(mktemp -d "${TMPDIR:-/tmp}/drift-smoke.XXXXXX")"
trepo="$(mktemp -d "${TMPDIR:-/tmp}/traj-smoke.XXXXXX")"
trap 'rm -rf "$work" "$trepo"' EXIT

cp "$SMOKE_KIT_ROOT/templates/kpis.list" "$work/kpis.list"
echo 'kpi-does-not-exist' >> "$work/kpis.list"   # a registry naming a missing plugin

cat > "$work/TASK-QUEUE.md" <<'EOF'
# TASK-QUEUE.md
## Iteration: smoke
## Deferred
### foo

a thing. Surfaced 2025-01-01.
## Done
EOF

registered="$(grep -cEv '^[[:space:]]*(#|$)' "$work/kpis.list")"

# spec: gate-sdk/SPEC.md §The non-gate arm — the collator is a compiled arm reached through the
# front-end, the shape the trajectory extractor below already has.
DRIFT_ARM="$SMOKE_KIT_ROOT/../gate-sdk/bin/run-gates.sh"

report() {
    DRIFT_KIT_KPIS_FILE="$work/kpis.list" \
    DRIFT_KIT_QUEUE_FILE="$work/TASK-QUEUE.md" \
    DRIFT_KIT_TMP_DIR="$work" \
    DRIFT_KIT_TIMINGS_FILE="$work/no-such-timings.txt" \
    bash "$DRIFT_ARM" --emit drift-report "$@"
}

fail() { echo "drift-kit/smoke/install.sh: $1" >&2; exit 1; }

# spec: drift-kit/SPEC.md §Testing — one member exercised in isolation *through* the collator
# rather than beside it: a one-name registry is the collator's own selector, so an isolated probe
# runs the real resolution and rendering path instead of a bypass the kit does not ship.
solo() {
    local name="$1"
    shift
    printf '%s\n' "$name" > "$work/solo.list"
    DRIFT_KIT_KPIS_FILE="$work/solo.list" \
    DRIFT_KIT_QUEUE_FILE="${DRIFT_KIT_QUEUE_FILE:-$work/TASK-QUEUE.md}" \
    DRIFT_KIT_TMP_DIR="$work" \
    DRIFT_KIT_TIMINGS_FILE="$work/no-such-timings.txt" \
    bash "$DRIFT_ARM" --emit drift-report "$@"
}

# spec: drift-kit/SPEC.md §The report skeleton — the rendered rows of one labelled section, which
# is where a member's rows land once the collator owns the frame and the member owns no printf.
rows() { awk -v b="^--- $1" '$0 ~ b {f=1;next} /^$/{f=0} f && /^  [^ ]/'; }
row_count() { rows "$1" | grep -c ''; }

# spec: drift-kit/SPEC.md §The report skeleton — the trend line is the joined fragments behind one
# `drift: ` lead, so a single-member probe reads its fragment back off that frame.
trend_frag() { local o; o="$(solo "$@" --trend)"; printf '%s' "${o#drift: }"; }

set +e
out="$(report)"; rc=$?
set -e
[[ "$rc" -eq 0 ]] || fail "full report exited $rc (advisory report must exit 0)"
grep -q '^=== Drift KPIs' <<<"$out" || fail "missing report header"
grep -q '^--- Lead'        <<<"$out" || fail "missing Lead section header"
grep -q '^--- Lag'         <<<"$out" || fail "missing Lag section header"
grep -q 'Read trend across sessions' <<<"$out" || fail "missing footer"

total_rows="$(awk '/^--- Lead/{f=1} /^Read trend/{f=0} f && /^  [^ ]/{c++} END{print c+0}' <<<"$out")"
[[ "$total_rows" -ge "$registered" ]] || fail "expected at least one row per registered KPI ($registered), got $total_rows"

grep -q 'kpi-does-not-exist.*n/a' <<<"$out" || fail "missing plugin did not yield a visible n/a row"

rows Lead <<<"$out" | grep -q 'deprecated surface.*n/a (no CANON_KIT_DEPRECATION_MARKERS roster)' \
    || fail "kpi-deprecated-surface did not render its n/a row in a consumer with no marker roster"

awk '/^--- Lag/{f=1;next} /^Read trend/{f=0} f' <<<"$out" | grep -q 'knowledge friction.*n/a' \
    || fail "kpi-knowledge-friction did not render an n/a row under the Lag section (log absent in the throwaway consumer)"

# spec: drift-kit/SPEC.md §The knowledge-friction loop — three log states, three lines. The
# absent arm above is one; without these two the empty state is indistinguishable from a
# measurement of zero, which is the reading the loop refuses.
kfric() { DRIFT_KIT_KNOWLEDGE_LOG="$1" solo kpi-knowledge-friction; }
kfric_trend() { DRIFT_KIT_KNOWLEDGE_LOG="$1" trend_frag kpi-knowledge-friction; }
: > "$work/kfric-empty.log"
printf '2026-01-01 a fact - a surface\n' > "$work/kfric-full.log"

kfric "$work/kfric-empty.log" | grep -q 'not evidence of zero friction' \
    || fail "an empty knowledge log did not carry its non-inference at the point of reading"
if kfric "$work/kfric-empty.log" | grep -q 'lower bound'; then
    fail "an empty knowledge log reported the non-empty sentence, which reads a count of nothing as a measurement of zero"
fi
kfric "$work/kfric-full.log" | grep -q '1 re-derivation(s) logged this iteration (lower bound)' \
    || fail "a non-empty knowledge log lost its lower-bound qualifier"

# spec: drift-kit/SPEC.md §The knowledge-friction loop — --trend's grammar does not move for the
# empty state; a series spanning a grammar change is two series, not one.
[[ "$(kfric_trend "$work/kfric-empty.log")" == 'kfric 0' ]] \
    || fail "--trend changed grammar for the empty log, breaking comparability across the change"
[[ "$(kfric_trend "$work/kfric-full.log")" == 'kfric 1' ]] \
    || fail "--trend did not report the non-empty count"

# spec: drift-kit/SPEC.md §Testing — the per-member contribution probe: the report's own
# 'n/a (plugin failed)' mask, read through the dispatch a session gets, since the row-count
# floor above cannot see a silent member.
if grep -q 'n/a (plugin failed)' <<<"$out"; then
    fail "a registered member produced nothing and the report masked it: $(grep 'n/a (plugin failed)' <<<"$out")"
fi

# spec: drift-kit/SPEC.md §Testing — and the control, so the assertion above is not vacuous: a
# member that *does* fail must reach that row rather than vanishing from the report.
mkdir -p "$work/failing"
printf '#!/usr/bin/env bash\nexit 3\n' > "$work/failing/kpi-deliberately-broken.sh"
chmod +x "$work/failing/kpi-deliberately-broken.sh"
printf 'DRIFT_KIT_KPI_DIRS[] = %s\n' "$work/failing" > "$work/failing-config.knobs"
broke="$(DRIFT_KIT_KNOB_FILE="$work/failing-config.knobs" solo kpi-deliberately-broken)"
grep -q 'n/a (plugin failed)' <<<"$broke" \
    || fail "a member exiting non-zero must reach the fail-visible row, or the assertion above passes vacuously: $broke"

# spec: drift-kit/SPEC.md §The extensibility contract — the extension point end to end: resolve,
# execute directly, shadow a built-in of its own name, read both handoffs, and receive a knob only
# the consumer's config declares. A port is where each of those is dropped silently.
mkdir -p "$work/consumer-kpis"
cat > "$work/consumer-kpis/kpi-knowledge-friction.sh" <<'SHADOW'
#!/usr/bin/env bash
[[ "${1:-}" == "--trend" ]] && exit 0
printf 'lead\tconsumer shadow\troots=%s start=%s custom=%s\n' \
    "$(printf '%s' "$DRIFT_KIT_KIT_ROOTS" | grep -c '')" \
    "${DRIFT_KIT_ITERATION_START+set}" \
    "$DRIFT_KIT_SMOKE_CUSTOM"
SHADOW
chmod +x "$work/consumer-kpis/kpi-knowledge-friction.sh"
printf 'DRIFT_KIT_KPI_DIRS[] = %s\nDRIFT_KIT_SMOKE_CUSTOM = reached\n' "$work/consumer-kpis" > "$work/consumer-config.knobs"
xp() { DRIFT_KIT_KNOB_FILE="$work/consumer-config.knobs" solo kpi-knowledge-friction; }

xpout="$(xp)"
grep -q 'consumer shadow' <<<"$xpout" \
    || fail "a consumer plugin did not shadow the bundled member of its own name: $xpout"
# spec: drift-kit/SPEC.md §The KPI plugin contract — the iteration-start handoff is asserted
# *present*, not non-empty: there is no iteration-start commit in a throwaway consumer, and the
# contract's promise there is the empty string rather than an absent variable.
grep -qE 'roots=[1-9][0-9]* start=set' <<<"$xpout" \
    || fail "the consumer plugin did not receive both driver handoffs (kit roots, iteration start): $xpout"
grep -q 'custom=reached' <<<"$xpout" \
    || fail "a knob only the consumer config declares did not reach the plugin — the export set is transcribed, not derived: $xpout"

# spec: drift-kit/SPEC.md §The KPI plugin contract — invoked directly, never under `bash`, so the
# execute bit still governs and a non-executable plugin degrades fail-visibly instead of running.
chmod -x "$work/consumer-kpis/kpi-knowledge-friction.sh"
grep -q 'n/a (plugin failed)' <<<"$(xp)" \
    || fail "a non-executable consumer plugin ran anyway — the collator is invoking it under an interpreter, so the execute bit no longer governs"
chmod +x "$work/consumer-kpis/kpi-knowledge-friction.sh"

# spec: drift-kit/SPEC.md §The external series form — a data member through the same consumer dir:
# its row and provenance mark, its trend fragment, the one-point and malformed reads, and the in-dir
# order that puts both plugin kinds ahead of it.
xs() { DRIFT_KIT_KNOB_FILE="$work/consumer-config.knobs" solo "$@"; }
printf 'label: velocity\nsection: lag\nsource: smoke board\nunit: pts\ntrend: vel\n2026-11-01\t21\n2026-11-15\t18.5\n' \
    > "$work/consumer-kpis/kpi-smoke-velocity.series"
sv="$(xs kpi-smoke-velocity)"
rows Lag <<<"$sv" | grep -qE 'velocity +18\.5 pts \(-2\.5 since 2026-11-01; external: smoke board, as of 2026-11-15, [0-9]+d old\)$' \
    || fail "a valid series did not render its latest point, delta and provenance mark in its declared section: $sv"
[[ "$(DRIFT_KIT_KNOB_FILE="$work/consumer-config.knobs" trend_frag kpi-smoke-velocity)" == 'vel 18.5' ]] \
    || fail "a series' trend: key did not volunteer its '<key> <latest>' fragment"
printf 'label: lessons\nsection: lead\nsource: retro log\n2026-11-20\t4\n' > "$work/consumer-kpis/kpi-smoke-lessons.series"
grep -qE 'lessons +4 \(external: retro log, as of 2026-11-20, [0-9]+d old\)$' <<<"$(xs kpi-smoke-lessons)" \
    || fail "a one-point series rendered a delta or lost its mark: $(xs kpi-smoke-lessons)"
printf 'label: broken\nsection: lead\nsource: s\n2026-11-01\t1\nunit: pts\n' > "$work/consumer-kpis/kpi-smoke-broken.series"
set +e
sb="$(xs kpi-smoke-broken)"; sbrc=$?
set -e
[[ "$sbrc" -eq 0 ]] || fail "a malformed series failed the report (exit $sbrc); validation fails visible, never closed"
rows Lead <<<"$sb" | grep -qE 'kpi-smoke-broken +n/a \(series line 5: header after a point\)$' \
    || fail "a malformed series did not render its defect row in the lead section: $sb"
printf 'label: order\nsection: lead\nsource: s\n2026-11-01\t1\n' > "$work/consumer-kpis/kpi-smoke-ps1.series"
cp "$work/consumer-kpis/kpi-smoke-ps1.series" "$work/consumer-kpis/kpi-smoke-sh.series"
printf "Write-Output \"lead\`tps1 won\`tyes\"\n" > "$work/consumer-kpis/kpi-smoke-ps1.ps1"
printf '#!/usr/bin/env bash\nprintf '"'"'lead\\tsh won\\tyes\\n'"'"'\n' > "$work/consumer-kpis/kpi-smoke-sh.sh"
chmod +x "$work/consumer-kpis/kpi-smoke-sh.sh"
sp="$(xs kpi-smoke-ps1)"
grep -qE 'ps1 won|PowerShell plugin' <<<"$sp" && ! grep -q 'external:' <<<"$sp" \
    || fail "a .series beside a .ps1 of the same name won the resolution: $sp"
ss="$(xs kpi-smoke-sh)"
grep -q 'sh won' <<<"$ss" && ! grep -q 'external:' <<<"$ss" \
    || fail "a .series beside a .sh of the same name won the resolution: $ss"

set +e
trend="$(DRIFT_KIT_KNOWLEDGE_LOG="$work/kfric-empty.log" report --trend)"; trc=$?
set -e
[[ "$trc" -eq 0 ]] || fail "--trend exited $trc"
trend_lines="$(printf '%s' "$trend" | grep -c '' || true)"
[[ "$trend_lines" -eq 1 ]] || fail "--trend must emit exactly one line, got $trend_lines"

# spec: drift-kit/SPEC.md §The published-evidence extractor — a hermetic fake-history
# repo with one closed, range-bounded iteration must emit exactly that iteration's row.
git -C "$trepo" init -q
mkdir -p "$trepo/.workflow"
tcommit() {
    git -C "$trepo" add -A
    git -C "$trepo" -c user.email=smoke@example.invalid -c user.name=smoke commit -q -m "$1"
}
printf 'alpha scope s1 2025-01-01 none\n' > "$trepo/.workflow/WORKFLOW-STATE.txt"; tcommit "feat: alpha scope"
printf 'alpha build s2 2025-01-01 none\n' >> "$trepo/.workflow/WORKFLOW-STATE.txt"; tcommit "feat: alpha build"
printf 'alpha close s3 2025-01-02 none\n' >> "$trepo/.workflow/WORKFLOW-STATE.txt"; tcommit "fix: alpha close"
printf 'beta scope s4 2025-01-03 none\n'  > "$trepo/.workflow/WORKFLOW-STATE.txt";  tcommit "feat: beta scope"

# spec: gate-sdk/SPEC.md §The non-gate arm — the extractor is a compiled arm reached through the
# front-end. The binary knob is absolutised because the run
# happens after a cd, where its repo-relative default would resolve to nothing.
TRAJ_BIN="$PWD/$(gate_native_bin)"
set +e
traj="$( cd "$trepo" && GATE_SDK_NATIVE_BIN="$TRAJ_BIN" \
    bash "$SMOKE_KIT_ROOT/../gate-sdk/bin/run-gates.sh" --emit trajectory )"; jrc=$?
set -e
[[ "$jrc" -eq 0 ]] || fail "the trajectory arm exited $jrc (advisory emission must exit 0)"
grep -q '^| iteration |' <<<"$traj" || fail "trajectory missing table header"
[[ "$(grep -c '^| alpha ' <<<"$traj")" -ge 1 ]] || fail "trajectory emitted no closed-iteration row (expected alpha)"
if grep -q '^| beta ' <<<"$traj"; then fail "trajectory emitted the in-flight (unclosed) beta row"; fi
# spec: drift-kit/SPEC.md §The published-evidence extractor — both limits precede the table on every path
limits_ahead() {  # $1=emission  $2=path label
    local head="${1%%| iteration |*}"
    grep -q '^No controlled ungoverned baseline exists' <<<"$head" \
        || fail "trajectory ($2) does not state the missing baseline ahead of its table"
    grep -q '^Knowledge-friction counts are excluded' <<<"$head" \
        || fail "trajectory ($2) does not state the knowledge-friction exclusion ahead of its table"
}
limits_ahead "$traj" "harvested"
git -C "$work" init -q traj-empty
traj="$( cd "$work/traj-empty" && GATE_SDK_NATIVE_BIN="$TRAJ_BIN" \
    bash "$SMOKE_KIT_ROOT/../gate-sdk/bin/run-gates.sh" --emit trajectory 2>&1 )" \
    || fail "the trajectory arm over a repository with no state file did not exit 0"
grep -q '^| n/a (no ' <<<"$traj" || fail "trajectory over no state file did not degrade to its n/a row: $traj"
limits_ahead "$traj" "degraded"

# spec: drift-kit/SPEC.md §The queue-flow arm — a hermetic history of three iteration starts over
# a queue whose pool moves between them: two closed windows, the in-flight third never one.
qrepo="$work/qflow-repo"
git -C "$work" init -q qflow-repo
mkdir -p "$qrepo/.workflow"
qcommit() {
    git -C "$qrepo" add -A
    git -C "$qrepo" -c user.email=smoke@example.invalid -c user.name=smoke commit -q -m "$1"
}
qhead() { git -C "$qrepo" rev-parse --short HEAD; }
qstamp() { printf '# hdr\n---\n\n%s scope %s 2025-01-01 %s\n' "$1" "$2" "$(qhead)" > "$qrepo/.workflow/WORKFLOW-STATE.txt"; qcommit "chore(scope): stamp $1"; }
qflow() { ( cd "$qrepo" && GATE_SDK_NATIVE_BIN="$TRAJ_BIN" \
    bash "$SMOKE_KIT_ROOT/../gate-sdk/bin/run-gates.sh" --emit queue-flow "$@" ); }
printf '# Q\n## Deferred\n### a\nx\n### b\nx\n## Done\n' > "$qrepo/TASK-QUEUE.md"; qcommit "queue"
qstamp one s1
[[ "$(qflow)" == 'n/a (fewer than two iteration-start commits in reach)' ]] \
    || fail "queue-flow over one iteration start did not degrade to its n/a line: $(qflow)"
printf '# Q\n## Deferred\n### b\nx\n### c\nx\n## Done\n- a\n' > "$qrepo/TASK-QUEUE.md"; qcommit "drain a, file c"
printf 'one build s1b 2025-01-01 %s\n' "$(qhead)" >> "$qrepo/.workflow/WORKFLOW-STATE.txt"; qcommit "chore(build): stamp one"
qstamp two s2
printf '# Q\n## Deferred\n### c\nx\n### d\nx\n### e\nx\n## Done\n' > "$qrepo/TASK-QUEUE.md"; qcommit "drain b, file d e"
qstamp three s3
set +e
qout="$(qflow)"; qrc=$?
set -e
[[ "$qrc" -eq 0 ]] || fail "the queue-flow arm exited $qrc (advisory emission must exit 0)"
[[ "$qout" == $'one filed 1 drained 1\ntwo filed 2 drained 1\nmean-filed 1.5' ]] \
    || fail "queue-flow rows or mean wrong (the in-flight iteration must not be a window): $qout"
[[ "$(qflow 1)" == $'two filed 2 drained 1\nmean-filed 2.0' ]] \
    || fail "queue-flow did not honour its trailing-window count: $(qflow 1)"
if qflow 0 >/dev/null 2>&1; then fail "queue-flow accepted a zero window count"; fi
[[ "$(DRIFT_KIT_STATE_FILE=.workflow/absent.txt qflow)" == 'n/a (no committed state file at .workflow/absent.txt)' ]] \
    || fail "queue-flow over a state file with no history did not degrade to its n/a line"

# spec: drift-kit/SPEC.md §The iteration-cost arm — the queue-flow windows over a purpose-built
# log: the unit stages split from the rest, fan-out folded to its stage, the in-flight third no row.
iclog="$work/iteration-cost-log.txt"
{
    echo "2025-01-01 one scope m in=1 out=1 cr=0 cw=0 cost=4.00"
    echo "2025-01-01 one build m in=1 out=1 cr=0 cw=0 cost=2.00"
    echo "2025-01-01 one supervision+fanout m in=1 out=1 cr=0 cw=0 cost=1.00"
    echo "2025-01-01 two build m in=1 out=1 cr=0 cw=0 cost=1.50"
    echo "2025-01-01 two align m in=1 out=1 cr=0 cw=0 cost=3.00"
    echo "2025-01-01 three build m in=1 out=1 cr=0 cw=0 cost=9.00"
} > "$iclog"
icost() { ( cd "$qrepo" && GATE_SDK_NATIVE_BIN="$TRAJ_BIN" DRIFT_KIT_STAGE_ECONOMICS_LOG="$iclog" \
    bash "$SMOKE_KIT_ROOT/../gate-sdk/bin/run-gates.sh" --emit iteration-cost "$@" ); }
set +e
icout="$(icost)"; icrc=$?
set -e
[[ "$icrc" -eq 0 ]] || fail "the iteration-cost arm exited $icrc (advisory emission must exit 0)"
[[ "$icout" == $'one fixed 5.00 unit 2.00 units 1 per-unit 2.00\ntwo fixed 3.00 unit 1.50 units 1 per-unit 1.50\nmean fixed 4.00 per-unit 1.75 break-even 3' ]] \
    || fail "iteration-cost rows or mean wrong: $icout"
[[ "$(DRIFT_KIT_UNIT_STAGES='build align' icost 1)" == $'two fixed 0.00 unit 4.50 units 1 per-unit 4.50\nmean fixed 0.00 per-unit 4.50 break-even 1' ]] \
    || fail "iteration-cost did not honour DRIFT_KIT_UNIT_STAGES and its window count: $(DRIFT_KIT_UNIT_STAGES='build align' icost 1)"
if icost 0 >/dev/null 2>&1; then fail "iteration-cost accepted a zero window count"; fi
[[ "$(iclog="$work/absent-log.txt" icost)" == "n/a (no stage-economics log at $work/absent-log.txt)" ]] \
    || fail "iteration-cost over an absent log did not degrade to its n/a line"

# spec: drift-kit/SPEC.md §The measure review — one measure bound from a series file and walked: due
# past its revert line, a refused record, a refused `none`, a decision, the record, waiting.
printf 'label: burn\nsection: lead\nsource: smoke board\n2026-11-01\t9\n2026-11-08\t5\n2026-11-15\t8\n' \
    > "$work/consumer-kpis/kpi-smoke-burn.series"
printf 'kpi-smoke-burn\n' > "$work/measure-kpis.list"
{
    echo "DRIFT_KIT_KPI_DIRS[] = $work/consumer-kpis"
    echo "DRIFT_KIT_KPIS_FILE = $work/measure-kpis.list"
    echo "DRIFT_KIT_KPI_TARGETS[kpi-smoke-burn] = baseline=9 target=2 revert=6 every=2 from=2026-11-01 objective=less burn"
} > "$work/measure-config.knobs"
measure() { ( cd "$qrepo" && GATE_SDK_NATIVE_BIN="$TRAJ_BIN" DRIFT_KIT_KNOB_FILE="$work/measure-config.knobs" \
    bash "$SMOKE_KIT_ROOT/../gate-sdk/bin/run-gates.sh" --emit "$@" 2>&1 ); }
measure_refused() {  # $1=text the refusal carries  $2…=the arm
    local want="$1" out rc
    shift
    set +e
    out="$(measure "$@")"; rc=$?
    set -e
    [[ "$rc" -eq 2 ]] && grep -qF "$want" <<<"$out" || fail "'$*' was not refused at exit 2 with '$want' (exit $rc): $out"
    [[ ! -e "$qrepo/.workflow/kpi-decisions.txt" ]] || fail "'$*' was refused and wrote the decisions file"
}
[[ "$(measure kpi-review)" == 'kpi-smoke-burn due past revert: 6.5 (baseline 9, target 2, revert 6), 2/2 events since 2026-11-01; less burn' ]] \
    || fail "a bound series did not read as due past its revert line: $(measure kpi-review)"
measure_refused 'kpi-smoke-burn is due' kpi-review --record
measure_refused 'open: changed, reverted, fault, retired' kpi-decide kpi-smoke-burn none "it holds"
measure kpi-decide kpi-smoke-burn changed "filed the cut" c >/dev/null || fail "kpi-decide refused a decision that names a live entry"
[[ "$(measure kpi-review --record)" == 'kpi-review: three reviewed kpi-smoke-burn=waiting' ]] \
    || fail "a settled review did not record its iteration's line"
[[ "$(tail -n 2 "$qrepo/.workflow/kpi-decisions.txt")" == $'decision: kpi-smoke-burn changed three 2026-11-15 6.5 c filed the cut\nthree reviewed kpi-smoke-burn=waiting' ]] \
    || fail "the decisions file does not hold the decision and the record: $(tail -n 2 "$qrepo/.workflow/kpi-decisions.txt")"
[[ "$(measure kpi-review)" == $'kpi-smoke-burn waiting: n/a (baseline 9, target 2, revert 6), 0/2 events since 2026-11-15; less burn\n  last decision: changed in three at 2026-11-15, reading 6.5, c: filed the cut' ]] \
    || fail "a decided measure did not go back to waiting under its last decision: $(measure kpi-review)"

# spec: drift-kit/SPEC.md §Testing — the synthetic-transcript classifier smoke:
# known category bytes in (smoke/overhead-fixture.jsonl), known percentages out.
fixture="$SMOKE_KIT_ROOT/smoke/overhead-fixture.jsonl"
ovlog="$work/ovh-log.txt"
meter() { DRIFT_KIT_OVERHEAD_LOG="$ovlog" bash "$DRIFT_ARM" --emit overhead-meter "$fixture"; }

set +e
mout="$(meter)"; mrc=$?
set -e
[[ "$mrc" -eq 0 ]] || fail "overhead-meter exited $mrc (advisory tool must exit 0)"
grep -q 'byte-proxy' <<<"$mout" || fail "meter stdout missing the byte-proxy caveat"
[[ -s "$ovlog" ]] || fail "meter wrote no log line"
[[ "$(grep -c '' "$ovlog")" -eq 1 ]] || fail "meter log has more than one line for one session"

logln="$(cat "$ovlog")"
grep -qE '^[0-9-]+ [0-9A-Za-z]+ total=[0-9]+ gov=[0-9]+ gate=[0-9]+ pct=[0-9]+$' <<<"$logln" \
    || fail "log line does not match the documented grammar: $logln"

tot=$(LC_ALL=C awk '{t+=length($0)} END{print t+0}' "$fixture")
taskb=$(LC_ALL=C awk '/ordinary task work/{t+=length($0)} END{print t+0}' "$fixture")
gtotal=$(sed -E 's/.* total=([0-9]+) .*/\1/' <<<"$logln")
ggov=$(sed -E 's/.* gov=([0-9]+) .*/\1/' <<<"$logln")
ggate=$(sed -E 's/.* gate=([0-9]+) .*/\1/' <<<"$logln")
gpct=$(sed -E 's/.* pct=([0-9]+)$/\1/' <<<"$logln")
[[ "$gtotal" -eq "$tot" ]] || fail "meter total ($gtotal) != fixture bytes ($tot)"
[[ "$ggov" -eq $(( tot - taskb )) ]] || fail "gov ($ggov) != total-taskline ($(( tot - taskb ))): task line miscounted"
(( ggate > 0 && ggate < ggov )) || fail "gate ($ggate) is not a positive proper subset of gov ($ggov)"
[[ "$gpct" -eq $(( (ggov * 100 + gtotal / 2) / gtotal )) ]] || fail "pct ($gpct) != round(100*gov/total)"

meter >/dev/null   # re-measure replaces the session's line, never doubles it
[[ "$(grep -c '' "$ovlog")" -eq 1 ]] || fail "re-measure double-counted the session (dedup broken)"

set +e
kout="$(DRIFT_KIT_OVERHEAD_LOG="$ovlog" solo kpi-overhead)"; krc=$?
set -e
[[ "$krc" -eq 0 ]] || fail "kpi-overhead exited $krc"
[[ "$(row_count Lead <<<"$kout")" -eq 2 ]] || fail "kpi-overhead did not emit its two lead rows over a live log"
grep -q 'byte-proxy' <<<"$kout" || fail "kpi-overhead rows missing the byte-proxy caveat"
ktrend="$(DRIFT_KIT_OVERHEAD_LOG="$ovlog" trend_frag kpi-overhead)"
grep -qE '^ovh [0-9]+%$' <<<"$ktrend" || fail "kpi-overhead --trend not 'ovh <n>%': $ktrend"

set +e
kna="$(DRIFT_KIT_OVERHEAD_LOG="$work/no-such-overhead.txt" solo kpi-overhead)"; knrc=$?
set -e
[[ "$knrc" -eq 0 ]] || fail "kpi-overhead (log absent) exited $knrc"
grep -q 'n/a' <<<"$kna" || fail "kpi-overhead did not degrade to a visible n/a row without a log"

# spec: drift-kit/SPEC.md §Testing — the writer/reader-divergence assertion: under one
# DRIFT_KIT_METRIC_DIR override (no explicit OVERHEAD_LOG), writer and reader must
# compute the same default log path, or a default drift splits them silently.
mdir="$work/metric"
DRIFT_KIT_METRIC_DIR="$mdir" bash "$DRIFT_ARM" --emit overhead-meter "$fixture" >/dev/null \
    || fail "overhead-meter failed under a DRIFT_KIT_METRIC_DIR-only override"
[[ -s "$mdir/overhead-log.txt" ]] || fail "writer did not resolve DRIFT_KIT_METRIC_DIR into its default log path"
set +e
kmd="$(DRIFT_KIT_METRIC_DIR="$mdir" solo kpi-overhead)"; kmrc=$?
set -e
[[ "$kmrc" -eq 0 ]] || fail "kpi-overhead exited $kmrc under the shared DRIFT_KIT_METRIC_DIR override"
if grep -q 'n/a' <<<"$kmd"; then fail "writer/reader default divergence: reader missed the log the writer wrote under one DRIFT_KIT_METRIC_DIR override"; fi
[[ "$(row_count Lead <<<"$kmd")" -eq 2 ]] || fail "kpi-overhead did not read the metric-dir log the meter wrote"

# spec: drift-kit/SPEC.md §Testing — kpi-price-table-age over purpose-built tables: the
# dated-header reads, each row's independent degradation, and the inversion the KPI
# exists for (fresh age, expired prices, in one report).
ptkpi() { DRIFT_KIT_PRICE_TABLE="$1" solo kpi-price-table-age; }
# spec: drift-kit/SPEC.md §Testing — each relative date anchors at 12:00, since GNU date's relative
# day keeps today's DST flag and so lands a day short across a fall-back from just after midnight
pttrend_of() { DRIFT_KIT_PRICE_TABLE="$1" trend_frag kpi-price-table-age; }

pt_both="$work/pt-both.tsv"
cat > "$pt_both" <<EOF
# priced-as-of: $(date -d '12:00 3 days ago' +%F) — trailing prose the reader must ignore
# prices-valid-through: $(date -d '12:00 10 days' +%F)
# model	input	output	cache_read	cache_write_5m	effective_from	cache_write_1h
test-model	0.000001	0.000002	0.0000001	0.00000125		0.000002
EOF
set +e
ptout="$(ptkpi "$pt_both")"; ptrc=$?
set -e
[[ "$ptrc" -eq 0 ]] || fail "kpi-price-table-age exited $ptrc (advisory plugins always exit 0)"
[[ "$(row_count Lead <<<"$ptout")" -eq 2 ]] || fail "kpi-price-table-age did not emit its two lead rows over a fully dated table"
grep -q 'priced 3d ago (as-of' <<<"$ptout" || fail "age row did not read the priced-as-of: header: $ptout"
grep -q 'expires in 10d (through' <<<"$ptout" || fail "expiry row did not read the prices-valid-through: header: $ptout"
pttrend="$(pttrend_of "$pt_both")"
[[ "$pttrend" == 'price 3d' ]] || fail "kpi-price-table-age --trend not 'price 3d': $pttrend"

pt_inv="$work/pt-inverted.tsv"
cat > "$pt_inv" <<EOF
# priced-as-of: $(date +%F)
# prices-valid-through: $(date -d '12:00 yesterday' +%F)
# model	input	output	cache_read	cache_write_5m	effective_from	cache_write_1h
test-model	0.000001	0.000002	0.0000001	0.00000125		0.000002
EOF
ptinv="$(ptkpi "$pt_inv")"
grep -q 'priced 0d ago' <<<"$ptinv" || fail "inversion fixture: age row should read fresh (0d), got: $ptinv"
grep -q 'EXPIRED 1d ago — re-verify (through' <<<"$ptinv" \
    || fail "inversion fixture: a lapsed prices-valid-through: must read EXPIRED even beside a fresh age row: $ptinv"
[[ "$(pttrend_of "$pt_inv")" == 'price 0d' ]] \
    || fail "inversion fixture: the trend fragment tracks age only, and must still emit"

pt_noexp="$work/pt-noexpiry.tsv"
printf '# priced-as-of: %s\ntest-model\t0.000001\t0.000002\t0.0000001\t0.00000125\t\t0.000002\n' "$(date -d '12:00 1 day ago' +%F)" > "$pt_noexp"
ptne="$(ptkpi "$pt_noexp")"
grep -q 'priced 1d ago' <<<"$ptne" || fail "age row must still report when the optional expiry header is absent: $ptne"
grep -q 'n/a (no prices-valid-through: header)' <<<"$ptne" \
    || fail "absent optional expiry header must degrade its own row visibly, not the age row: $ptne"

pt_noage="$work/pt-noage.tsv"
printf '# prices-valid-through: %s\ntest-model\t0.000001\t0.000002\t0.0000001\t0.00000125\t\t0.000002\n' "$(date -d '12:00 5 days' +%F)" > "$pt_noage"
ptna="$(ptkpi "$pt_noage")"
grep -q 'n/a (no priced-as-of: header)' <<<"$ptna" || fail "absent priced-as-of: must degrade the age row visibly: $ptna"
grep -q 'expires in 5d' <<<"$ptna" || fail "the expiry row degrades independently of the age row: $ptna"
[[ -z "$(pttrend_of "$pt_noage")" ]] || fail "--trend must emit nothing when the age value is n/a"

pt_bad="$work/pt-bad.tsv"
printf '# priced-as-of: not-a-date\n# prices-valid-through: 2026-13-45\ntest-model\t0.000001\t0.000002\t0.0000001\t0.00000125\t\t0.000002\n' > "$pt_bad"
ptbad="$(ptkpi "$pt_bad")"
grep -q 'n/a (unparseable priced-as-of date)' <<<"$ptbad" || fail "malformed priced-as-of must read as unparseable, not as absent: $ptbad"
grep -q 'n/a (unparseable prices-valid-through date)' <<<"$ptbad" || fail "malformed prices-valid-through must read as unparseable, not as absent: $ptbad"

ptmiss="$(ptkpi "$work/no-such-price-table.tsv")"
[[ "$(row_count Lead <<<"$ptmiss")" -eq 1 ]] || fail "with no table the KPI emits one row, not an expiry row for a table that is not there: $ptmiss"
grep -q 'n/a (no price table)' <<<"$ptmiss" || fail "absent price table must degrade fail-visibly: $ptmiss"

# spec: drift-kit/SPEC.md §Testing — kpi-incident-recurrence over purpose-built queues:
# the sum across [recurrence:] arrays, the highest-count slug, the trend fragment, and the two
# degradations. Fixture-stable, like kpi-price-table-age: it reads a file the fixture writes.
irkpi() { DRIFT_KIT_QUEUE_FILE="$1" solo kpi-incident-recurrence; }
irtrend_of() { DRIFT_KIT_QUEUE_FILE="$1" trend_frag kpi-incident-recurrence; }

ir_q="$work/recurrence-queue.md"
cat > "$ir_q" <<'EOF'
# TASK-QUEUE.md
## Iteration: smoke
## Deferred
### thrice

[recurrence: 2026-08-01, 2026-08-02, 2026-08-04]

a finding re-filed three times.

### once

[recurrence: 2026-08-04]

a finding re-filed once.
## Done
EOF
set +e
irout="$(irkpi "$ir_q")"; irrc=$?
set -e
[[ "$irrc" -eq 0 ]] || fail "kpi-incident-recurrence exited $irrc (advisory plugins always exit 0)"
[[ "$(row_count Lag <<<"$irout")" -eq 1 ]] || fail "kpi-incident-recurrence must emit exactly one lag row: $irout"
grep -q '4 re-filing(s) recorded' <<<"$irout" || fail "the count must sum dates across every array, not count tags: $irout"
grep -q 'highest thrice at 3' <<<"$irout" || fail "the highest-count slug row is missing or wrong: $irout"
[[ "$(irtrend_of "$ir_q")" == 'recur 4' ]] || fail "kpi-incident-recurrence --trend not 'recur 4': $(irtrend_of "$ir_q")"

irnone="$(irkpi "$work/TASK-QUEUE.md")"
grep -q 'n/a (no recurrence tag in the queue)' <<<"$irnone" \
    || fail "a queue with no recurrence tag must degrade fail-visibly rather than reporting 0: $irnone"
[[ -z "$(irtrend_of "$work/TASK-QUEUE.md")" ]] || fail "--trend must emit nothing when no recurrence tag exists"
grep -q 'n/a (no queue file)' <<<"$(irkpi "$work/no-such-queue.md")" \
    || fail "an absent queue file must degrade fail-visibly"

# spec: drift-kit/SPEC.md §Testing — the stage-economics join over a synthetic fixture set:
# a WORKFLOW-STATE stamp file, a transcript whose basename normalizes to the stamped
# session8, and a placeholder price table. Known tokens in, known trend line out.
sedir="$work/sessions"; mkdir -p "$sedir"
cat > "$sedir/agent-sess1234deadbeef.jsonl" <<'EOF'
{"type":"assistant","message":{"id":"m1","model":"test-model","usage":{"input_tokens":10,"output_tokens":5,"cache_read_input_tokens":100,"cache_creation_input_tokens":20,"cache_creation":{"ephemeral_5m_input_tokens":20,"ephemeral_1h_input_tokens":0}}}}
{"type":"assistant","message":{"id":"m1","model":"test-model","usage":{"input_tokens":10,"output_tokens":8,"cache_read_input_tokens":100,"cache_creation_input_tokens":20,"cache_creation":{"ephemeral_5m_input_tokens":20,"ephemeral_1h_input_tokens":0}}}}
{"type":"assistant","message":{"id":"m2","model":"test-model","usage":{"input_tokens":4,"output_tokens":3,"cache_read_input_tokens":50,"cache_creation_input_tokens":10,"cache_creation":{"ephemeral_5m_input_tokens":10,"ephemeral_1h_input_tokens":0}}}}
EOF
printf 'smoke build sess1234 2025-01-01 none\n' > "$work/se-state.txt"
printf 'model\tinput\toutput\tcache_read\tcache_write_5m\teffective_from\tcache_write_1h\ntest-model\t1\t2\t3\t4\t\t5\n' > "$work/se-prices.tsv"
selog="$work/se-log.txt"

econ() {   # $1 = price-table path (a missing path exercises the degradation)
    DRIFT_KIT_STATE_FILE="$work/se-state.txt" \
    DRIFT_KIT_SESSIONS_DIR="$sedir" \
    DRIFT_KIT_PRICE_TABLE="$1" \
    DRIFT_KIT_STAGE_ECONOMICS_LOG="$selog" \
    bash "$DRIFT_ARM" --emit stage-economics
}

set +e
econ "$work/se-prices.tsv" >/dev/null 2>&1; erc=$?
set -e
[[ "$erc" -eq 0 ]] || fail "stage-economics exited $erc (advisory tool must exit 0)"

[[ -s "$selog" ]] || fail "stage-economics wrote no trend line"
[[ "$(grep -c '' "$selog")" -eq 1 ]] || fail "stage-economics log has more than one line for one (iteration,stage,model) triple"
seln="$(cat "$selog")"
# spec: drift-kit/SPEC.md §The stage-economics meter — the trend log: the row's date is its stage's stamp date, never the run's.
grep -qE '^2025-01-01 smoke build test-model in=14 out=11 cr=150 cw=30 cost=606\.[0-9]+$' <<<"$seln" \
    || fail "trend line does not match the documented grammar/values (date = the stamp's): $seln"

cp "$selog" "$work/se-log.first"
econ "$work/se-prices.tsv" >/dev/null   # re-measure replaces the triple's line, never doubles it
[[ "$(grep -c '' "$selog")" -eq 1 ]] || fail "re-measure double-counted the triple (dedup broken)"
cmp -s "$work/se-log.first" "$selog" \
    || fail "a re-run over unchanged inputs was not byte-identical (the run re-dated or reordered): $(cat "$selog")"

# spec: drift-kit/SPEC.md §The stage-economics meter — the trend log: the heal: a logged line for the key carrying another date
# comes back with the stamp's date in its own position, behind a line the run never re-measures.
printf '2020-02-02 unrelated build test-model in=1 out=1 cr=1 cw=1 cost=1\n2099-09-09 smoke build test-model in=0 out=0 cr=0 cw=0 cost=0\n' > "$selog"
healout="$(econ "$work/se-prices.tsv")"
[[ "$(sed -n 1p "$selog")" == '2020-02-02 unrelated build test-model in=1 out=1 cr=1 cw=1 cost=1' ]] \
    || fail "the heal moved or rewrote a line no stamp dates: $(cat "$selog")"
grep -qE '^2025-01-01 smoke build test-model in=14 ' <<<"$(sed -n 2p "$selog")" \
    || fail "the heal did not re-date the logged row in its original position: $(cat "$selog")"
grep -q '1 row(s) dated by measurement' <<<"$healout" \
    || fail "a logged row no stamp dates was not counted: $healout"

# spec: drift-kit/SPEC.md §Testing — the sessions mode through the arm over the stamped tree: two agents
# in no row, the bare arm's output and the log's bytes unmoved around it, each usage error at 2
smdir="$work/sm-sessions"; mkdir -p "$smdir/smlead01/subagents"
cp "$sedir/agent-sess1234deadbeef.jsonl" "$smdir/"
printf '%s\n' '{"type":"assistant","timestamp":"2025-02-01T10:00:00Z","message":{"id":"sm1","model":"test-model","usage":{"input_tokens":10,"output_tokens":1}}}' \
    '{"type":"assistant","timestamp":"2025-02-02T10:00:00Z","message":{"id":"sm2","model":"other-model","usage":{"input_tokens":7}}}' \
    > "$smdir/smlead01.jsonl"
for smagent in agent-smkid1 agent-smkid2; do
    printf '%s\n' "{\"type\":\"assistant\",\"timestamp\":\"2025-02-01T11:00:00Z\",\"message\":{\"id\":\"$smagent\",\"model\":\"test-model\",\"usage\":{\"input_tokens\":900}}}" \
        > "$smdir/smlead01/subagents/$smagent.jsonl"
done
smlog="$work/sm-log.txt"
smecon() { DRIFT_KIT_STATE_FILE="$work/se-state.txt" DRIFT_KIT_SESSIONS_DIR="$smdir" DRIFT_KIT_PRICE_TABLE="$work/se-prices.tsv" \
    DRIFT_KIT_STAGE_ECONOMICS_LOG="$smlog" bash "$DRIFT_ARM" --emit stage-economics "$@"; }
smbare="$(smecon)"; cp "$smlog" "$work/sm-log.first"
smout="$(smecon --sessions --since 2025-02-01 --until 2025-02-02)"
smzero='cr=0 cw=0 (5m=0 1h=0 unsplit=0)'
[[ "$(grep ' requests=' <<<"$smout")" == "  smlead01 test-model requests=1 in=10 out=1 $smzero cost=12.0000 wt=12
  smlead01 other-model requests=1 in=7 out=0 $smzero cost=n/a wt=n/a
  total requests=2 in=17 out=1 $smzero cost=≥12.0000 wt=≥12" ]] \
    || fail "the sessions mode's rows or total are wrong: $smout"
grep -q '^  2 request(s) with no readable time ' <<<"$smout" || fail "the sessions mode did not count the undated requests: $smout"
grep -q ' requests=1 in=10 ' <<<"$(smecon --sessions --until 2025-02-01 | grep '^  total ')" \
    || fail "the sessions mode's period did not cut the total"
cmp -s "$work/sm-log.first" "$smlog" || fail "the sessions mode wrote the trend log"
[[ "$(smecon)" == "$smbare" ]] || fail "the bare arm's output moved after a sessions run"
for smbad in '--since 2025-02-01' '--sessions --since tomorrow' '--sessions --until 2025-02-01 --since 2025-02-02' 'extra'; do
    set +e
    # shellcheck disable=SC2086
    smecon $smbad >/dev/null 2>&1; smrc=$?
    set -e
    [[ "$smrc" -eq 2 ]] || fail "stage-economics $smbad exited $smrc, not the usage error's 2"
done

# spec: drift-kit/SPEC.md §The stage-economics meter — the trend log: the undated fallback: a live stamp with no date field dates
# nothing, so the new row takes the run's date and the count names it.
printf 'smoke build sess1234\n' > "$work/se-state.txt"
: > "$selog"
undout="$(econ "$work/se-prices.tsv")"
grep -q '1 row(s) dated by measurement' <<<"$undout" \
    || fail "an undated stamp did not raise the dated-by-measurement count: $undout"
grep -qE "^$(date +%F) smoke build test-model " "$selog" \
    || fail "a row no stamp dates did not take the run's date: $(cat "$selog")"
printf 'smoke build sess1234 2025-01-01 none\n' > "$work/se-state.txt"

: > "$selog"
set +e
dout="$(econ "$work/no-such-price-table.tsv")"; drc=$?
set -e
[[ "$drc" -eq 0 ]] || fail "stage-economics (price table absent) exited $drc"
grep -q 'cost=n/a' "$selog" || fail "absent price table did not degrade the cost cell to n/a"
grep -q 'incomplete' <<<"$dout" || fail "degraded run did not carry the incomplete-pricing caveat"

# spec: drift-kit/SPEC.md §The stage-economics meter — input 3's effective_from and the zero-token
# rule, over their own sessions dir, state and log: the flat set's log is asserted one line.
dsdir="$work/dated-sessions"; mkdir -p "$dsdir"
cat > "$dsdir/agent-dated123abc.jsonl" <<'EOF'
{"type":"assistant","message":{"id":"d1","model":"dated-model","usage":{"input_tokens":3,"output_tokens":0,"cache_read_input_tokens":0,"cache_creation_input_tokens":0}}}
{"type":"assistant","message":{"id":"z1","model":"zero-model","usage":{"input_tokens":0,"output_tokens":0,"cache_read_input_tokens":0,"cache_creation_input_tokens":0}}}
EOF
printf 'smoke build dated123 %s none\n' "$(date +%F)" > "$work/dated-state.txt"
printf 'dated-model\t1\t0\t0\t0\t\t0\ndated-model\t2\t0\t0\t0\t%s\t0\n' "$(date +%F)" > "$work/dated-prices.tsv"
dlog="$work/dated-log.txt"
datedout="$(DRIFT_KIT_STATE_FILE="$work/dated-state.txt" DRIFT_KIT_SESSIONS_DIR="$dsdir" \
    DRIFT_KIT_PRICE_TABLE="$work/dated-prices.tsv" DRIFT_KIT_STAGE_ECONOMICS_LOG="$dlog" \
    bash "$DRIFT_ARM" --emit stage-economics)"
grep -qE ' smoke build dated-model in=3 .* cost=6\.0000$' "$dlog" \
    || fail "a row dated on its stamp's day did not price at the dated rate over the open start: $(cat "$dlog")"
grep -qE ' smoke build zero-model in=0 out=0 cr=0 cw=0 cost=0\.0000$' "$dlog" \
    || fail "a zero-usage model with no row did not price at 0.0000: $(cat "$dlog")"
if grep -q 'incomplete' <<<"$datedout"; then
    fail "a zero-usage cell raised the incomplete-pricing caveat: $datedout"
fi

# spec: drift-kit/SPEC.md §The stage-economics meter — the write classes over their own sessions
# dir, state and log: a split write prices each TTL at its own column, a write with no split at the
# lesser write price as a lower bound, and a 1-hour write against a six-column row reads n/a.
wcdir="$work/wc-sessions"; mkdir -p "$wcdir"
cat > "$wcdir/agent-wclass12abc.jsonl" <<'EOF'
{"type":"assistant","message":{"id":"w1","model":"split-model","usage":{"input_tokens":1,"cache_creation_input_tokens":4,"cache_creation":{"ephemeral_5m_input_tokens":2,"ephemeral_1h_input_tokens":2}}}}
{"type":"assistant","message":{"id":"w2","model":"unsplit-model","usage":{"cache_creation_input_tokens":5}}}
{"type":"assistant","message":{"id":"w3","model":"hour-model","usage":{"cache_creation_input_tokens":2,"cache_creation":{"ephemeral_5m_input_tokens":0,"ephemeral_1h_input_tokens":2}}}}
EOF
printf 'smoke build wclass12 2025-01-01 none\n' > "$work/wc-state.txt"
printf 'split-model\t2\t0\t0\t4\t\t9\nunsplit-model\t1\t0\t0\t4\t\t3\nhour-model\t1\t0\t0\t4\t2020-01-01\n' > "$work/wc-prices.tsv"
wclog="$work/wc-log.txt"
wcout="$(DRIFT_KIT_STATE_FILE="$work/wc-state.txt" DRIFT_KIT_SESSIONS_DIR="$wcdir" \
    DRIFT_KIT_PRICE_TABLE="$work/wc-prices.tsv" DRIFT_KIT_STAGE_ECONOMICS_LOG="$wclog" \
    bash "$DRIFT_ARM" --emit stage-economics)"
grep -qF '[split-model]: in=1 out=0 cr=0 cw=4 (5m=2 1h=2 unsplit=0) cost=28.0000 wt=14' <<<"$wcout" \
    || fail "a split write did not price each TTL at its own column, or wt is not the hand-computed sum: $wcout"
grep -qE ' smoke build unsplit-model in=0 out=0 cr=0 cw=5 cost=≥15\.0000$' "$wclog" \
    || fail "a write with no TTL split did not log the lesser write price as a ≥ bound: $(cat "$wclog")"
grep -qF '(5m=0 1h=0 unsplit=5) cost=≥15.0000 wt=≥15' <<<"$wcout" \
    || fail "the unsplit row's stdout split or weighted bound is off: $wcout"
grep -qE ' smoke build hour-model in=0 out=0 cr=0 cw=2 cost=n/a$' "$wclog" \
    || fail "a 1-hour write against a six-column row did not read n/a: $(cat "$wclog")"
grep -q '1 cost cell(s) degraded to n/a' <<<"$wcout" \
    || fail "the n/a cell did not raise the incomplete-pricing caveat: $wcout"
grep -q '1 cost cell(s) a lower bound' <<<"$wcout" \
    || fail "the ≥ cell was not counted on its own caveat line: $wcout"

# spec: drift-kit/SPEC.md §The price-coverage arm — the roster half over its own sessions dir and
# table, the page half over a fixture page a bash -c argv prints, each verdict by its own line.
pcdir="$work/pc-sessions"; mkdir -p "$pcdir"
cat > "$pcdir/pc1.jsonl" <<'EOF'
{"type":"assistant","message":{"id":"p1","model":"pc-unpriced","usage":{"input_tokens":5}}}
{"type":"assistant","message":{"id":"p2","model":"pc-zero","usage":{"input_tokens":0}}}
{"type":"assistant","message":{"id":"p3","model":"pc-open","usage":{"input_tokens":1}}}
{"type":"assistant","message":{"id":"p4","model":"pc-future","usage":{"input_tokens":1}}}
{"type":"assistant","message":{"id":"p5","model":"pc-hour","usage":{"cache_creation_input_tokens":1,"cache_creation":{"ephemeral_5m_input_tokens":0,"ephemeral_1h_input_tokens":1}}}}
EOF
printf 'pc-open\t1\t1\t1\t1\t\t1\npc-future\t1\t1\t1\t1\t%s\t1\npc-hour\t1\t1\t1\t1\t2020-01-01\n' "$(date -d '12:00 tomorrow' +%F)" > "$work/pc-prices.tsv"
pcov() { DRIFT_KIT_SESSIONS_DIR="${PC_SESSIONS:-$pcdir}" DRIFT_KIT_PRICE_TABLE="${PC_TABLE:-$work/pc-prices.tsv}" \
    bash "$DRIFT_ARM" --price-coverage; }
pcout="$(pcov)"
grep -q '^price-coverage: 4 model id(s) with usage in 1 transcript(s) of the last 7d$' <<<"$pcout" \
    || fail "the coverage head line did not count the four ids with usage (the zero-usage id excluded): $pcout"
grep -q '^  unpriced: pc-unpriced, pc-future, pc-hour (no 1h-write price) — no row in force today prices its usage in ' <<<"$pcout" \
    || fail "an id with no row, a row dated after today, or a six-column row under a 1-hour write did not read unpriced in first-seen order: $pcout"
grep -q '^price-page: off$' <<<"$pcout" || fail "the page half did not read off with its command knob empty: $pcout"
grep -q 'unpriced: pc-unpriced, pc-open, pc-future, pc-hour — no price table' <<<"$(PC_TABLE="$work/no-such-table.tsv" pcov)" \
    || fail "an absent table did not read every id unpriced"
grep -q '^  no sessions dir .* — set DRIFT_KIT_SESSIONS_DIR$' <<<"$(PC_SESSIONS="$work/no-such-sessions" pcov)" \
    || fail "a sessions dir that is not a directory did not say so in place of the coverage line"
grep -q 'unpriced row' <<<"$pcout" && fail "a table with no malformed row, a six-column one included, reported an unpriced row: $pcout"
printf 'pc-open\t1\t1\t1\t1\t\t1\npc-open 2\t2\t2\t2\t2020-01-01\t2\npc-open\t1\t1\t1\t1\t2020-01-02\tfree\n' > "$work/pc-fused.tsv"
pcfused="$(PC_TABLE="$work/pc-fused.tsv" pcov)"
grep -q "^  unpriced row(s): line 2, 3 of $work/pc-fused.tsv — " <<<"$pcfused" \
    || fail "a row whose id fused with its input column, or whose seventh cell is no price, its id still priced by another row, was not reported unpriced: $pcfused"

printf '# Pricing\nintro\n## Model pricing\n| m | $1 |\n### Note\nx\n## Other\ny\n' > "$work/pc-page.md"
pchash="$(printf '## Model pricing\n| m | $1 |\n### Note\nx\n' | git hash-object --stdin)"
printf '# priced-as-of: 2026-01-01\n# price-page-hash: %s\npc-open\t1\t1\t1\t1\t\t1\n' "$pchash" > "$work/pc-hashed.tsv"
printf 'DRIFT_KIT_PRICE_PAGE_CMD[] = bash\nDRIFT_KIT_PRICE_PAGE_CMD[] = -c\nDRIFT_KIT_PRICE_PAGE_CMD[] = cat %s\n' \
    "$work/pc-page.md" > "$work/pc-page.knobs"
ppage() { DRIFT_KIT_KNOB_FILE="${PC_KNOBS:-$work/pc-page.knobs}" DRIFT_KIT_PRICE_PAGE_SECTION="${PC_SECTION:-## Model pricing}" \
    PC_TABLE="$work/pc-hashed.tsv" pcov | grep '^price-page:'; }
[[ "$(ppage)" == 'price-page: unchanged since priced-as-of 2026-01-01' ]] \
    || fail "the page half did not read unchanged against the section's stored hash: $(ppage)"
printf '# Pricing\nintro\n## Model pricing\n| m | $2 |\n### Note\nx\n## Other\ny\n' > "$work/pc-page.md"
grep -q '^price-page: CHANGED since priced-as-of 2026-01-01 — re-verify the rows, then record: # price-page-hash: ' <<<"$(ppage)" \
    || fail "one price edited in the section did not read CHANGED: $(ppage)"
[[ "$(PC_SECTION='## Absent' ppage)" == 'price-page: n/a (section heading not found)' ]] \
    || fail "a heading the page lacks did not read not found: $(PC_SECTION='## Absent' ppage)"
printf 'DRIFT_KIT_PRICE_PAGE_CMD[] = bash\nDRIFT_KIT_PRICE_PAGE_CMD[] = -c\nDRIFT_KIT_PRICE_PAGE_CMD[] = sleep 5\nDRIFT_KIT_PRICE_PAGE_TIMEOUT = 1\n' \
    > "$work/pc-slow.knobs"
[[ "$(PC_KNOBS="$work/pc-slow.knobs" ppage)" == 'price-page: n/a (fetch failed: timed out after 1s)' ]] \
    || fail "a fetch outliving DRIFT_KIT_PRICE_PAGE_TIMEOUT did not read as a timed-out fetch"

# spec: drift-kit/SPEC.md §The price-refresh arm — a bash -c parser over the fixture page, which
# prints the candidate file only where the page arrived on its stdin; the coverage remedy under both
# knob states.
prdir="$work/pr-sessions"; mkdir -p "$prdir"
printf '{"type":"assistant","message":{"id":"r1","model":"pr-new","usage":{"input_tokens":3}}}\n' > "$prdir/pr1.jsonl"
printf 'pr-same\t1\t1\t1\t1\t\t2\npr-moved\t1\t1\t1\t1\t\t2\npr-dated\t1\t1\t1\t1\t2020-01-01\t2\n' > "$work/pr-base.tsv"
printf 'pr-same\t1\t1\t1\t1\t\t2\npr-moved\t2\t2\t2\t2\t\t3\npr-dated\t3\t3\t3\t3\t2021-06-01\t3\npr-new\t1\t1\t1\t1\npr-other\t9\t9\t9\t9\n' \
    > "$work/pr-rows.tsv"
prknobs() { # <file> <parser argv word>…
    local f=$1; shift
    printf 'DRIFT_KIT_PRICE_PAGE_CMD[] = bash\nDRIFT_KIT_PRICE_PAGE_CMD[] = -c\nDRIFT_KIT_PRICE_PAGE_CMD[] = cat %s\n' "$work/pc-page.md" > "$f"
    for w in "$@"; do printf 'DRIFT_KIT_PRICE_PARSE_CMD[] = %s\n' "$w" >> "$f"; done
}
prknobs "$work/pr.knobs" bash -c "grep -q '^## Model pricing\$' && cat $work/pr-rows.tsv"
prun() { DRIFT_KIT_KNOB_FILE="${PR_KNOBS:-$work/pr.knobs}" DRIFT_KIT_SESSIONS_DIR="$prdir" DRIFT_KIT_PRICE_TABLE="$work/pr-table.tsv" \
    DRIFT_KIT_PRICE_PAGE_SECTION='## Model pricing' DRIFT_KIT_PRICE_PAGE_TIMEOUT=1 bash "$DRIFT_ARM" --price-refresh "$@"; }
prtoday="$(date +%F)"
prhash="$(printf '## Model pricing\n| m | $2 |\n### Note\nx\n' | git hash-object --stdin)"
cp "$work/pr-base.tsv" "$work/pr-table.tsv"
prout="$(prun)" || fail "a dry run that refused nothing did not exit 0: $prout"
[[ "$prout" == "$(printf '+ pr-moved\t2\t2\t2\t2\t%s\t3\n+ pr-dated\t3\t3\t3\t3\t2021-06-01\t3\n+ pr-new\t1\t1\t1\t1\nskipped: 1 id(s) not in the table or the window\nprice-refresh: 3 appended, 1 unchanged, 1 skipped — dry run, nothing written' "$prtoday")" ]] \
    || fail "the dry run did not append the changed row dated (the parser's date kept) and the window-unpriced one with an open start, read the equal row unchanged and skip the unrostered id: $prout"
cmp -s "$work/pr-base.tsv" "$work/pr-table.tsv" || fail "a dry run wrote the table"
prout="$(prun --write)" || fail "a --write run that refused nothing did not exit 0: $prout"
grep -q "^price-refresh: 3 appended, 1 unchanged, 1 skipped — $work/pr-table.tsv priced-as-of $prtoday\$" <<<"$prout" \
    || fail "the --write tally did not name the table and its date: $prout"
[[ "$(cat "$work/pr-table.tsv")" == "$(printf '# priced-as-of: %s\n# price-page-hash: %s\n' "$prtoday" "$prhash"; cat "$work/pr-base.tsv"; printf 'pr-moved\t2\t2\t2\t2\t%s\t3\npr-dated\t3\t3\t3\t3\t2021-06-01\t3\npr-new\t1\t1\t1\t1\n' "$prtoday")" ]] \
    || fail "--write did not insert both headers and append the three rows, every existing row untouched: $(cat "$work/pr-table.tsv")"
grep -q "^price-page: unchanged since priced-as-of $prtoday\$" <<<"$(DRIFT_KIT_KNOB_FILE="$work/pr.knobs" DRIFT_KIT_PRICE_PAGE_SECTION='## Model pricing' PC_SESSIONS="$prdir" PC_TABLE="$work/pr-table.tsv" pcov)" \
    || fail "--price-coverage did not read the page unchanged after the refresh wrote its hash"
cp "$work/pr-table.tsv" "$work/pr-written.tsv"
prout="$(prun --write)"
grep -q '^price-refresh: 0 appended, 4 unchanged, 1 skipped' <<<"$prout" && cmp -s "$work/pr-written.tsv" "$work/pr-table.tsv" \
    || fail "a second refresh over an unmoved page did not read every rostered row unchanged and leave the table byte-identical: $prout"
for bad in 'pr-same\t1\t1\t1\n:line 1 prices nothing in the row grammar' \
    'pr-same\t1\t1\t1\t1\npr-same\t2\t2\t2\t2\n:line 2 is a second row for pr-same, after line 1' \
    'pr-dated\t1\t1\t1\t1\t2021-01-01\n:line 1 dates pr-dated at 2021-01-01, before the table'"'"'s latest dated row for it, 2021-06-01'; do
    printf "${bad%%:*}" > "$work/pr-rows.tsv"
    rc=0; prout="$(prun --write)" || rc=$?
    [[ $rc == 1 ]] && grep -qF "refused: ${bad#*:}" <<<"$prout" && grep -q '^price-refresh: 1 candidate line(s) refused — nothing written$' <<<"$prout" \
        && cmp -s "$work/pr-written.tsv" "$work/pr-table.tsv" \
        || fail "a refused candidate ($(printf "${bad%%:*}" | head -n 1)) did not exit 1 naming its line with the table unchanged (exit $rc): $prout"
done
printf 'pr-same\t1\t1\t1\t1\t\t2\n' > "$work/pr-rows.tsv"
rc=0; prout="$(prun --write)" || rc=$?
[[ $rc == 1 ]] && grep -qx 'refused: no candidate line for pr-moved, which the table prices in force today' <<<"$prout" \
    && grep -qx 'price-refresh: 3 priced id(s) without a candidate line — nothing written' <<<"$prout" \
    && cmp -s "$work/pr-written.tsv" "$work/pr-table.tsv" \
    || fail "a parser leaving priced ids uncovered did not exit 1 naming each with the table unchanged (exit $rc): $prout"
prknobs "$work/pr-fail.knobs" bash -c 'exit 4'
PR_KNOBS="$work/pr-fail.knobs" prun --write >/dev/null 2>&1 && rc=0 || rc=$?
[[ $rc == 3 ]] && cmp -s "$work/pr-written.tsv" "$work/pr-table.tsv" || fail "a parser exiting non-zero did not exit 3 with the table unchanged (exit $rc)"
prknobs "$work/pr-slow.knobs" bash -c 'sleep 5'
PR_KNOBS="$work/pr-slow.knobs" prun --write >/dev/null 2>&1 && rc=0 || rc=$?
[[ $rc == 3 ]] && cmp -s "$work/pr-written.tsv" "$work/pr-table.tsv" || fail "a parser outliving its bound did not exit 3 with the table unchanged (exit $rc)"
prknobs "$work/pr-off.knobs"
rc=0; prerr="$(PR_KNOBS="$work/pr-off.knobs" prun 2>&1 >/dev/null)" || rc=$?
[[ $rc == 2 ]] && grep -q 'DRIFT_KIT_PRICE_PARSE_CMD' <<<"$prerr" || fail "an empty parse knob did not exit 2 naming it (exit $rc): $prerr"
printf '# priced-as-of: 2026-01-01\n# price-page-hash: 0000\n' > "$work/pr-stale.tsv"
prcov="$(DRIFT_KIT_KNOB_FILE="$work/pr.knobs" DRIFT_KIT_PRICE_PAGE_SECTION='## Model pricing' PC_SESSIONS="$prdir" PC_TABLE="$work/pr-stale.tsv" pcov)"
grep -q '^price-page: CHANGED since priced-as-of 2026-01-01 — run --price-refresh$' <<<"$prcov" \
    && grep -q "^  unpriced: pr-new — no row in force today prices its usage in $work/pr-stale.tsv — run --price-refresh\$" <<<"$prcov" \
    || fail "with the parse knob set, the CHANGED and unpriced lines did not name the arm as their remedy: $prcov"
grep -q 'run --price-refresh' <<<"$pcout$(ppage)" && fail "with the parse knob empty, a coverage line named the arm"

# spec: drift-kit/SPEC.md §Testing — history ∪ live over the trajectory extractor's
# fake-history repo, whose live state file already carries only beta's stamp.
hdir="$work/hist-sessions"; mkdir -p "$hdir"
for sid in s2 s4; do
    cat > "$hdir/$sid.jsonl" <<'EOF'
{"type":"assistant","message":{"id":"m1","model":"test-model","usage":{"input_tokens":1,"output_tokens":1,"cache_read_input_tokens":1,"cache_creation_input_tokens":1}}}
EOF
done
hlog="$work/hist-log.txt"
set +e
# spec: gate-sdk/SPEC.md §The non-gate arm — the binary knob is absolutised for the same reason
# the trajectory arm's own fake-history run does: after the cd, a repo-relative default resolves
# to nothing in the throwaway repo.
( cd "$trepo" && GATE_SDK_NATIVE_BIN="$TRAJ_BIN" \
    DRIFT_KIT_STATE_FILE=".workflow/WORKFLOW-STATE.txt" \
    DRIFT_KIT_SESSIONS_DIR="$hdir" \
    DRIFT_KIT_PRICE_TABLE="$work/se-prices.tsv" \
    DRIFT_KIT_STAGE_ECONOMICS_LOG="$hlog" \
    bash "$DRIFT_ARM" --emit stage-economics >/dev/null 2>&1 ); hrc=$?
set -e
[[ "$hrc" -eq 0 ]] || fail "stage-economics over fake history exited $hrc (advisory tool must exit 0)"
grep -q '^alpha build s2 ' "$trepo/.workflow/WORKFLOW-STATE.txt" \
    && fail "fake-history premise broken: alpha's stamp is still in the live state file"
grep -q ' alpha build test-model ' "$hlog" \
    || fail "a stamp surviving only in committed history did not price (truncation immunity lost)"
grep -q ' beta scope test-model ' "$hlog" \
    || fail "the live file's stamp did not price (the union dropped its live arm)"

# spec: drift-kit/SPEC.md §Testing — kpi-stage-economics-lag over the same fake history, with a second
# close stamped live: alpha (history) is priced, beta (live) is not, so one close is unpriced.
printf 'beta close s5 2025-01-04 none\n' >> "$trepo/.workflow/WORKFLOW-STATE.txt"
printf '2025-01-02 alpha close test-model in=1 out=1 cr=1 cw=1 cost=1\n' > "$work/lag-log.txt"
lagkpi() {   # $1 = log path; the rest go to solo
    local l="$1"; shift
    ( cd "$trepo" && GATE_SDK_NATIVE_BIN="$TRAJ_BIN" \
        DRIFT_KIT_STATE_FILE=".workflow/WORKFLOW-STATE.txt" \
        DRIFT_KIT_STAGE_ECONOMICS_LOG="$l" solo kpi-stage-economics-lag "$@" )
}
lagout="$(lagkpi "$work/lag-log.txt")"
grep -q '1 close(s) unpriced since alpha' <<<"$lagout" \
    || fail "kpi-stage-economics-lag did not count the one unpriced close: $lagout"
[[ "$(lagkpi "$work/lag-log.txt" --trend)" == 'drift: econ 1' ]] \
    || fail "kpi-stage-economics-lag --trend not 'econ 1': $(lagkpi "$work/lag-log.txt" --trend)"
printf '2025-01-04 beta close test-model in=1 out=1 cr=1 cw=1 cost=1\n' >> "$work/lag-log.txt"
grep -q '0 — newest close priced (beta)' <<<"$(lagkpi "$work/lag-log.txt")" \
    || fail "kpi-stage-economics-lag did not read a priced newest close as 0"
grep -q 'n/a (no stage-economics log)' <<<"$(lagkpi "$work/no-such-lag-log.txt")" \
    || fail "an absent stage-economics log must degrade fail-visibly"
[[ -z "$(lagkpi "$work/no-such-lag-log.txt" --trend)" ]] || fail "--trend must emit nothing when the lag is n/a"
printf '2025-01-01 zeta build test-model in=1 out=1 cr=1 cw=1 cost=1\n' > "$work/lag-unpriced.txt"
grep -q 'n/a (no closed iteration priced)' <<<"$(lagkpi "$work/lag-unpriced.txt")" \
    || fail "a log naming no closed iteration must degrade rather than count every close"
printf 'DRIFT_KIT_STAGES =\n' > "$work/lag-noroster.knobs"
grep -q 'n/a (empty stage roster)' <<<"$(DRIFT_KIT_KNOB_FILE="$work/lag-noroster.knobs" lagkpi "$work/lag-log.txt")" \
    || fail "an empty stage roster must degrade fail-visibly"
grep -q 'n/a (no closed iteration)' <<<"$(DRIFT_KIT_STATE_FILE="$work/se-state.txt" DRIFT_KIT_STAGE_ECONOMICS_LOG="$work/lag-log.txt" solo kpi-stage-economics-lag)" \
    || fail "a stamp source with no terminal stamp must degrade fail-visibly"

# spec: drift-kit/SPEC.md §Testing — the statistics view over the same fake history, beta's close
# committed and gamma in flight, with a purpose-built trend log under a throwaway metric dir.
tcommit "fix: beta close"
printf 'gamma scope s6 2025-01-05 none\n' > "$trepo/.workflow/WORKFLOW-STATE.txt"; tcommit "feat: gamma scope"
smetric="$work/stat-metric"; mkdir -p "$smetric"
cat > "$smetric/stage-economics-log.txt" <<'EOF'
2025-01-02 alpha build test-model in=1 out=1 cr=100 cw=1 cost=1.5
2025-01-02 alpha supervision test-model in=1 out=1 cr=10 cw=1 cost=0.25
2025-01-02 alpha build+fanout test-model in=1 out=1 cr=1 cw=1 cost=0.5
2025-01-02 alpha build second-model in=1 out=1 cr=5 cw=1 cost=0.1
2025-01-04 beta close test-model in=1 out=1 cr=1 cw=1 cost=n/a
2025-01-05 gamma scope test-model in=1 out=1 cr=1 cw=1 cost=1
EOF
# spec: drift-kit/SPEC.md §Testing — one line keyed on alpha's close stamp's session, one on no stamp
printf '2025-01-02 s3 total=1000 gov=600 gate=100 pct=60\n2025-01-02 nostamp9 total=10 gov=1 gate=1 pct=10\n' \
    > "$smetric/overhead-log.txt"
stats() { ( cd "$trepo" && GATE_SDK_NATIVE_BIN="$TRAJ_BIN" DRIFT_KIT_METRIC_DIR="$smetric" \
    bash "$DRIFT_ARM" --emit statistics "$@" ); }
sdoc="$smetric/statistics.html"
set +e
sout="$(stats)"; src=$?
set -e
[[ "$src" -eq 0 ]] || fail "the statistics arm exited $src (advisory emission must exit 0)"
[[ "$(head -n 1 <<<"$sout")" == "statistics: wrote $sdoc — 2 closed iteration(s)" ]] \
    || fail "the statistics arm did not report its write at DRIFT_KIT_STATISTICS_FILE: $sout"
[[ -f "$sdoc" ]] || fail "the statistics view was not written under the metric dir"
[[ "$(grep -c '<section class="panel"' "$sdoc")" -eq 13 ]] || fail "the statistics view does not carry thirteen panels"
for fig in spend 'spend by model' cache-read 'cache-read by model' 'governance share' 'commit shape' \
    amendments validate 'gate roster'; do
    grep -qx "  $fig: charted" <<<"$sout" || fail "the statistics figure '$fig' was not charted: $sout"
done
for fig in 'fixed-cost share' 'queue flow'; do
    grep -q "^  $fig: n/a (" <<<"$sout" || fail "the figure '$fig' did not degrade over a history of no starts: $sout"
done
grep -qx '  1 iteration(s) with incomplete pricing' <<<"$sout" || fail "the incomplete-pricing count is not 1: $sout"
grep -qx '  1 overhead-log session(s) name no closed iteration' <<<"$sout" \
    || fail "the overhead-log session no stamp names was not counted: $sout"
grep -q 'alpha: governance 60% of volume (gate output 10%, rest 50%) over 1 measured session(s)' "$sdoc" \
    || fail "the governance share of alpha's close session was not charted"
for model in test-model second-model; do
    [[ "$(grep -o "</span>$model</span>" "$sdoc" | wc -l)" -eq 2 ]] \
        || fail "both by-model panels do not name '$model' in their legend"
done
# spec: drift-kit/SPEC.md §Testing — the kit roots are the vendored siblings of gate-sdk, so the
# union pass resolves context-kit's witness and the self-sufficiency pass does not
if [[ -f "$SMOKE_KIT_ROOT/../context-kit/templates/context-config.knobs" ]]; then aload='charted'
else aload='n/a (context-kit absent)'; fi
grep -qx "  always-loaded: $aload" <<<"$sout" \
    || fail "the always-loaded line did not read '$aload' as the vendored kit roots resolve context-kit's witness: $sout"
grep -qx '  deferred age: n/a (no charted close commit holds a defer date)' <<<"$sout" \
    || fail "the deferred age did not degrade over a history committing no queue file: $sout"
grep -q 'alpha: stage rows \$1.60' "$sdoc" || fail "the closed iteration alpha is not charted"
if grep -q 'gamma' "$sdoc"; then fail "the statistics view charted the in-flight iteration"; fi
for banned in '<script' 'src=' 'url(' 'href'; do
    if grep -qF "$banned" "$sdoc"; then fail "the statistics view references outside itself ($banned)"; fi
done
cp "$sdoc" "$work/stat-first.html"
stats >/dev/null
cmp -s "$sdoc" "$work/stat-first.html" || fail "two statistics emissions over unchanged inputs differ"
nolog="$(DRIFT_KIT_STAGE_ECONOMICS_LOG="$work/no-such-log.txt" stats)"
for fig in spend 'spend by model' cache-read 'cache-read by model' 'fixed-cost share'; do
    grep -qx "  $fig: n/a (no stage-economics log)" <<<"$nolog" || fail "a log-absent run did not degrade '$fig': $nolog"
done
for fig in 'governance share' 'commit shape' amendments validate 'gate roster'; do
    grep -qx "  $fig: charted" <<<"$nolog" || fail "a log-absent run dropped '$fig': $nolog"
done
noovh="$(DRIFT_KIT_OVERHEAD_LOG="$work/no-such-overhead-log.txt" stats)"
grep -qx '  governance share: n/a (no overhead log)' <<<"$noovh" \
    || fail "an overhead-log-absent run did not degrade governance share: $noovh"
grep -qx '  spend: charted' <<<"$noovh" || fail "an overhead-log-absent run dropped spend: $noovh"
[[ "$(stats 1 | head -n 1)" == "statistics: wrote $sdoc — 1 closed iteration(s)" ]] \
    || fail "the statistics arm did not honour its trailing-iteration count"
if grep -q 'alpha' "$sdoc"; then fail "a one-iteration statistics view still charts alpha"; fi
for bad in 0 x; do
    set +e
    stats "$bad" >/dev/null 2>&1; brc=$?
    set -e
    [[ "$brc" -eq 2 ]] || fail "the statistics arm took '$bad' with exit $brc, not 2"
done

# spec: drift-kit/SPEC.md §The stage-economics meter — the attribution invariant over its own fixture
# set: one session bearing two stamps bills once (its last), and a transcript matching no stamp is
# counted as the under-count bound. Its own sessions dir, state file, and log — the flat fixture set's
# log is asserted to hold exactly one line, so a second row there would red that assertion, not this one.
dbldir="$work/dbl-sessions"; mkdir -p "$dbldir"
cp "$sedir/agent-sess1234deadbeef.jsonl" "$dbldir/agent-sess1234deadbeef.jsonl"
cp "$sedir/agent-sess1234deadbeef.jsonl" "$dbldir/orphan9876.jsonl"
printf 'smoke scope sess1234 2025-01-01 none\nsmoke build sess1234 2025-01-01 none\n' > "$work/dbl-state.txt"
dbllog="$work/dbl-log.txt"
set +e
dblout="$( DRIFT_KIT_STATE_FILE="$work/dbl-state.txt" \
    DRIFT_KIT_SESSIONS_DIR="$dbldir" \
    DRIFT_KIT_PRICE_TABLE="$work/se-prices.tsv" \
    DRIFT_KIT_STAGE_ECONOMICS_LOG="$dbllog" \
    bash "$DRIFT_ARM" --emit stage-economics 2>&1 )"; dblrc=$?
set -e
[[ "$dblrc" -eq 0 ]] || fail "stage-economics over the two-stamp fixture exited $dblrc"
[[ "$(grep -c '' "$dbllog")" -eq 1 ]] \
    || fail "one session with two stamps billed more than one row (the over-count defect is back)"
grep -q ' smoke build test-model ' "$dbllog" \
    || fail "the two-stamp session was not attributed to its last stamp"
grep -q 'yielded (no row): smoke scope' <<<"$dblout" \
    || fail "the collapsed stamp was not named in the caveat (a silent collapse is not an honest one)"
grep -q '1 transcript(s) in the sessions dir match no stamp' <<<"$dblout" \
    || fail "the unstamped-transcript bound did not report the orphan transcript"

# spec: drift-kit/SPEC.md §The stage-economics meter — the supervision row, derived from the nested transcript
# tier: a dispatched stage session sits under <lead>/subagents/ while its lead sits flat beside it,
# so the lead is named by the path and needs no stamp. Its own dir/state/log, same reason as above.
supdir="$work/sup-sessions"; mkdir -p "$supdir/lead0001dead/subagents"
cp "$sedir/agent-sess1234deadbeef.jsonl" "$supdir/lead0001dead/subagents/agent-supa1234feed.jsonl"
cat > "$supdir/lead0001dead.jsonl" <<'EOF'
{"type":"assistant","message":{"id":"L1","model":"test-model","usage":{"input_tokens":2,"output_tokens":3,"cache_read_input_tokens":4,"cache_creation_input_tokens":5}}}
EOF
printf 'supiter build supa1234 2025-01-01 none\n' > "$work/sup-state.txt"
suplog="$work/sup-log.txt"
sup() {   # $1 = supervision label
    DRIFT_KIT_STATE_FILE="$work/sup-state.txt" \
    DRIFT_KIT_SESSIONS_DIR="$supdir" \
    DRIFT_KIT_PRICE_TABLE="$work/se-prices.tsv" \
    DRIFT_KIT_STAGE_ECONOMICS_LOG="$suplog" \
    DRIFT_KIT_SUPERVISION_LABEL="$1" \
    bash "$DRIFT_ARM" --emit stage-economics 2>&1
}
set +e
supout="$(sup supervision)"; suprc=$?
set -e
[[ "$suprc" -eq 0 ]] || fail "stage-economics over the nested-tier fixture exited $suprc"
[[ "$(grep -c ' supiter supervision test-model ' "$suplog")" -eq 1 ]] \
    || fail "the nested-tier fixture did not yield exactly one supervision row: $supout"
grep -qE ' supiter supervision test-model in=2 out=3 cr=4 cw=5 cost=≥40\.[0-9]+$' "$suplog" \
    || fail "the supervision row does not carry the lead transcript's own usage"
grep -q ' supiter build test-model ' "$suplog" \
    || fail "the dispatched stage session lost its own row to the supervision derivation"

: > "$suplog"
sup lead-burn >/dev/null
grep -q ' supiter lead-burn test-model ' "$suplog" \
    || fail "DRIFT_KIT_SUPERVISION_LABEL did not name the row (the label is not a literal)"

: > "$suplog"
printf 'supiter build supa1234 2025-01-01 none\nsupiter supervision nolead12 2025-01-01 none\n' > "$work/sup-state.txt"
set +e
colout="$(sup supervision)"
set -e
grep -q 'colliding with DRIFT_KIT_SUPERVISION_LABEL' <<<"$colout" \
    || fail "a stamp naming the label did not raise the collision notice"
[[ "$(grep -c ' supiter supervision ' "$suplog")" -eq 0 ]] \
    || fail "the collision did not suppress the supervision row"

# spec: drift-kit/SPEC.md §The stage-economics meter — a lead spanning two iterations is split by time:
# each lead message goes to the iteration whose window holds it, where the equal dispatch counts
# would split it evenly. Its own dir/state/log, same reason as above.
wdir="$work/win-sessions"; mkdir -p "$wdir/winlead01dead/subagents"
cat > "$wdir/winlead01dead/subagents/agent-wina1234feed.jsonl" <<'EOF'
{"type":"assistant","timestamp":"2025-01-01T00:00:00Z","message":{"id":"A1","model":"test-model","usage":{"input_tokens":1,"output_tokens":1}}}
EOF
cat > "$wdir/winlead01dead/subagents/agent-winb1234feed.jsonl" <<'EOF'
{"type":"assistant","timestamp":"2025-01-01T01:00:00Z","message":{"id":"B1","model":"test-model","usage":{"input_tokens":1,"output_tokens":1}}}
EOF
cat > "$wdir/winlead01dead.jsonl" <<'EOF'
{"type":"assistant","timestamp":"2025-01-01T00:10:00Z","message":{"id":"L1","model":"test-model","usage":{"input_tokens":1,"output_tokens":10}}}
{"type":"assistant","timestamp":"2025-01-01T00:50:00Z","message":{"id":"L2","model":"test-model","usage":{"input_tokens":1,"output_tokens":20}}}
{"type":"assistant","timestamp":"2025-01-01T01:30:00Z","message":{"id":"L3","model":"test-model","usage":{"input_tokens":1,"output_tokens":40}}}
{"type":"assistant","message":{"id":"L4","model":"test-model","usage":{"input_tokens":1,"output_tokens":4}}}
EOF
printf 'winta build wina1234 2025-01-01 none\nwintb build winb1234 2025-01-01 none\n' > "$work/win-state.txt"
winlog="$work/win-log.txt"
set +e
winout="$(DRIFT_KIT_STATE_FILE="$work/win-state.txt" DRIFT_KIT_SESSIONS_DIR="$wdir" \
    DRIFT_KIT_PRICE_TABLE="$work/se-prices.tsv" DRIFT_KIT_STAGE_ECONOMICS_LOG="$winlog" \
    bash "$DRIFT_ARM" --emit stage-economics 2>&1)"; winrc=$?
set -e
[[ "$winrc" -eq 0 ]] || fail "stage-economics over the two-iteration lead exited $winrc"
grep -qE ' winta supervision test-model in=[0-9]+ out=32 ' "$winlog" \
    || fail "the earlier iteration did not take the lead messages inside its window: $winout"
grep -qE ' wintb supervision test-model in=[0-9]+ out=42 ' "$winlog" \
    || fail "the later iteration did not take its window's messages, the unreadable one by count: $winout"
grep -q 'apportioned by time window' <<<"$winout" \
    || fail "the run's caveat did not name the time-window key"
grep -q '1 record(s) with no readable time by dispatch count' <<<"$winout" \
    || fail "the caveat did not name the record that fell back to the count key"

# spec: drift-kit/SPEC.md §Testing — the fan-out fixture: a three-level tree flat in one subagents dir,
# whose grandchild is what makes the walk testable. Its own dir/state/log, same reason as above.
fodir="$work/fo-sessions"; mkdir -p "$fodir/folead0001dead/subagents"
fosub="$fodir/folead0001dead/subagents"
cat > "$fodir/folead0001dead.jsonl" <<'EOF'
{"type":"assistant","message":{"id":"L1","model":"test-model","usage":{"input_tokens":2,"output_tokens":3,"cache_read_input_tokens":4,"cache_creation_input_tokens":5}}}
EOF
cat > "$fosub/agent-fostage1feed.jsonl" <<'EOF'
{"type":"assistant","message":{"id":"S1","model":"test-model","usage":{"input_tokens":10,"output_tokens":20,"cache_read_input_tokens":30,"cache_creation_input_tokens":40}}}
EOF
cat > "$fosub/agent-fochild2feed.jsonl" <<'EOF'
{"type":"assistant","message":{"id":"C1","model":"test-model","usage":{"input_tokens":1,"output_tokens":2,"cache_read_input_tokens":3,"cache_creation_input_tokens":4}}}
EOF
cat > "$fosub/agent-fogrand3feed.jsonl" <<'EOF'
{"type":"assistant","message":{"id":"G1","model":"test-model","usage":{"input_tokens":100,"output_tokens":200,"cache_read_input_tokens":300,"cache_creation_input_tokens":400}}}
EOF
# spec: drift-kit/SPEC.md §Testing — the fixture's second same-stage session, with usage of its own:
# it is the stage fold's regression witness, and its child is the fan-out fold's. Give it no usage and
# the stage-row assertion below goes green against a row that lost a whole session.
cat > "$fosub/agent-fostage4feed.jsonl" <<'EOF'
{"type":"assistant","message":{"id":"S4","model":"test-model","usage":{"input_tokens":5,"output_tokens":6,"cache_read_input_tokens":7,"cache_creation_input_tokens":8}}}
EOF
cat > "$fosub/agent-fochild5feed.jsonl" <<'EOF'
{"type":"assistant","message":{"id":"C5","model":"test-model","usage":{"input_tokens":1000,"output_tokens":2000,"cache_read_input_tokens":3000,"cache_creation_input_tokens":4000}}}
EOF
printf '{"agentType":"stage-session","spawnDepth":1}\n' > "$fosub/agent-fostage1feed.meta.json"
printf '{"agentType":"Explore","parentAgentId":"fostage1feed","spawnDepth":2}\n' > "$fosub/agent-fochild2feed.meta.json"
printf '{"agentType":"fork","isFork":true,"parentAgentId":"fochild2feed","spawnDepth":3}\n' > "$fosub/agent-fogrand3feed.meta.json"
printf '{"agentType":"stage-session","spawnDepth":1}\n' > "$fosub/agent-fostage4feed.meta.json"
printf '{"agentType":"Explore","parentAgentId":"fostage4feed","spawnDepth":2}\n' > "$fosub/agent-fochild5feed.meta.json"
printf 'foiter build fostage1 2025-01-01 none\nfoiter build fostage4 2025-01-01 none\n' > "$work/fo-state.txt"
folog="$work/fo-log.txt"
fan() {   # $1 = fan-out suffix
    DRIFT_KIT_STATE_FILE="$work/fo-state.txt" \
    DRIFT_KIT_SESSIONS_DIR="${FO_DIR:-$fodir}" \
    DRIFT_KIT_PRICE_TABLE="$work/se-prices.tsv" \
    DRIFT_KIT_STAGE_ECONOMICS_LOG="$folog" \
    DRIFT_KIT_FANOUT_SUFFIX="$1" \
    bash "$DRIFT_ARM" --emit stage-economics 2>&1
}
set +e
foout="$(fan '+fanout')"; forc=$?
set -e
[[ "$forc" -eq 0 ]] || fail "stage-economics over the fan-out fixture exited $forc"
[[ "$(grep -c ' foiter build+fanout test-model ' "$folog")" -eq 1 ]] \
    || fail "the three-level fixture did not yield exactly one fan-out row: $foout"
grep -qE ' foiter build\+fanout test-model in=1101 out=2202 cr=3303 cw=4404 cost=≥33030\.[0-9]+$' "$folog" \
    || fail "the fan-out row is not the sum over the whole subtree — a walk that stopped at depth 2, or two anchors racing under the dedup key instead of folding: $(cat "$folog")"
grep -q ' foiter build+fanout 2 anchors ' <<<"$foout" \
    || fail "two anchors sharing one (iteration, stage) did not fold into one row: $foout"
grep -qE ' foiter build test-model in=15 out=26 cr=37 cw=48 cost=≥370\.[0-9]+$' "$folog" \
    || fail "the stage row is not the sum over both same-stage sessions — either it lost its own usage to the subtree, or one session's append replaced the other's under the dedup key: $(cat "$folog")"
[[ "$(grep -c ' foiter build test-model ' "$folog")" -eq 1 ]] \
    || fail "two same-stage sessions did not fold into one stage row: $(cat "$folog")"
grep -q ' foiter build 2 sessions ' <<<"$foout" \
    || fail "the folded stage row does not name its contributing session count, so a two-session row reads as one session's: $foout"
grep -q 'resolved no anchor' <<<"$foout" \
    && fail "an intact meta layer must resolve every dispatched transcript: $foout"
grep -q 'match no stamp and resolved no anchor' <<<"$foout" \
    && fail "the unstamped bound still counts transcripts the fan-out pass attributed: $foout"

# spec: drift-kit/SPEC.md §Testing — copied agent transcripts: a second lead with a stage session of its
# own holds older copies of the fan-out fixture's five, which its supervision anchor would bill again
focp="$work/fo-copied"; cp -Rp "$fodir" "$focp"
mkdir -p "$focp/folead0002beef/subagents"
cp -p "$fosub"/* "$focp/folead0002beef/subagents/"
touch -t 202001010000 "$focp/folead0002beef/subagents"/*
sed 's/"L1"/"L2"/' "$fodir/folead0001dead.jsonl" > "$focp/folead0002beef.jsonl"
sed 's/"S1"/"S6"/' "$fosub/agent-fostage1feed.jsonl" > "$focp/folead0002beef/subagents/agent-fostage6feed.jsonl"
printf '{"agentType":"stage-session","spawnDepth":1}\n' > "$focp/folead0002beef/subagents/agent-fostage6feed.meta.json"
printf 'foiter align fostage6 2025-01-01 none\nfoiter build fostage1 2025-01-01 none\nfoiter build fostage4 2025-01-01 none\n' > "$work/fo-state.txt"
: > "$folog"
fotwice="$(FO_DIR="$focp" fan '+fanout')"
grep -qE ' foiter build\+fanout test-model in=1101 out=2202 cr=3303 cw=4404 cost=≥33030\.[0-9]+$' "$folog" \
    || fail "a copied subtree moved the fan-out row: $(cat "$folog")"
grep -q ' foiter supervision+fanout ' "$folog" \
    && fail "copied agents were billed again under the lead that holds the copies: $(cat "$folog")"
grep -q '^  5 copied agent transcript(s) left out — each has the bytes of one that was read$' <<<"$fotwice" \
    || fail "stage-economics did not count the copies it left out: $fotwice"
grep -q 'copied agent transcript' <<<"$foout" && fail "stage-economics printed a copy line where nothing was copied: $foout"
printf 'foiter build fostage1 2025-01-01 none\nfoiter build fostage4 2025-01-01 none\n' > "$work/fo-state.txt"

: > "$folog"
fan '-subtree' >/dev/null
grep -q ' foiter build-subtree test-model ' "$folog" \
    || fail "DRIFT_KIT_FANOUT_SUFFIX did not name the row (the suffix is not a literal)"

: > "$folog"
printf 'foiter build fostage1 2025-01-01 none\nfoiter build fostage4 2025-01-01 none\nfoiter build+fanout nostage1 2025-01-01 none\n' > "$work/fo-state.txt"
focol="$(fan '+fanout')"
grep -q 'colliding with DRIFT_KIT_FANOUT_SUFFIX' <<<"$focol" \
    || fail "a stamp whose stage ends in the suffix did not raise the collision notice"
[[ "$(grep -c 'build+fanout test-model' "$folog")" -eq 0 ]] \
    || fail "the collision did not suppress the fan-out row"
printf 'foiter build fostage1 2025-01-01 none\nfoiter build fostage4 2025-01-01 none\n' > "$work/fo-state.txt"

# spec: drift-kit/SPEC.md §Testing — the fan-out fixture's two degradation assertions, neither of
# which may be dropped for brevity: they are what make the coupling's bound testable, not asserted.
: > "$folog"; fan '+fanout' >/dev/null
grep -v 'build+fanout' "$folog" | sort > "$work/fo-intact.txt"
rm -f "$fosub/agent-fogrand3feed.meta.json"
: > "$folog"
fodeg="$(fan '+fanout')"
grep -q '1 dispatched transcript(s) resolved no anchor' <<<"$fodeg" \
    || fail "a missing meta record must raise the counted unresolved notice: $fodeg"
grep -q '1 transcript(s) in the sessions dir match no stamp and resolved no anchor' <<<"$fodeg" \
    || fail "an unresolved transcript must fall back into the unstamped bound: $fodeg"
grep -qE ' foiter build\+fanout test-model in=1001 out=2002 cr=3003 cw=4004 ' "$folog" \
    || fail "the degraded run must still price every resolvable transcript, never guess the unresolved one: $(cat "$folog")"
grep -v 'build+fanout' "$folog" | sort > "$work/fo-degraded.txt"
diff -q "$work/fo-intact.txt" "$work/fo-degraded.txt" >/dev/null \
    || fail "a degraded fan-out pass changed a row it does not own: $(diff "$work/fo-intact.txt" "$work/fo-degraded.txt")"

# spec: drift-kit/SPEC.md §Testing — the second arm: the whole meta layer gone.
rm -f "$fosub"/*.meta.json
: > "$folog"
fonone="$(fan '+fanout')"
grep -q 'no dispatch-attribution records beside the transcripts' <<<"$fonone" \
    || fail "an absent meta layer must emit its single notice: $fonone"
[[ "$(grep -c 'build+fanout' "$folog")" -eq 0 ]] \
    || fail "an absent meta layer must emit no fan-out row at all"
sort "$folog" > "$work/fo-nometa.txt"
diff -q "$work/fo-intact.txt" "$work/fo-nometa.txt" >/dev/null \
    || fail "losing the meta layer changed a row it does not own: $(diff "$work/fo-intact.txt" "$work/fo-nometa.txt")"

# spec: drift-kit/SPEC.md §The knowledge-friction loop — the discriminating half of the capture arm's argv contract, the seam a crate unit test cannot see: the front-end resolves --emit kfric, a leading-dash field is still exit 2 in EITHER slot through the front-end, and the knowledge log is byte-unchanged after the refusal (a test reading exit codes alone passes the bug). The grammar cases are pinned in the ported module's own #[cfg(test)] tests, where check-crate-arms runs them; the -h/--help cases retired with the port, the help half belonging to the substrate.
kflog="$work/kfric-argv.log"
printf '2026-01-01 a real fact ← a real surface\n' > "$kflog"
cp "$kflog" "$work/kfric-argv.before"
kf() { DRIFT_KIT_KNOWLEDGE_LOG="$kflog" bash "$DRIFT_ARM" --emit kfric "$@"; }

for a in "--list" "second"; do
    kfrc=0
    if [[ "$a" == "--list" ]]; then kf --list a >/dev/null 2>&1 || kfrc=$?
    else kf "$a" --list >/dev/null 2>&1 || kfrc=$?; fi
    [[ "$kfrc" -eq 2 ]] || fail "--emit kfric refused a flag with exit $kfrc, want 2 (slot: $a)"
done
kfso="$(kf a --list 2>/dev/null)" || true
[[ -z "$kfso" ]] || fail "--emit kfric wrote usage to stdout on a refusal: $kfso"
cmp -s "$work/kfric-argv.before" "$kflog" \
    || fail "--emit kfric wrote the knowledge log on a refusal path"

# spec: gate-sdk/SPEC.md §The bin/-tool contract — '--' ends option processing, so the refusal never
# makes a legitimate filing unfileable; and a SET consumer knob reaches the arm's write, which the
# refusal above cannot show.
kf -- "--list is captured at exit 0" "a surface" >/dev/null
grep -q -- '--list is captured at exit 0 ← a surface$' "$kflog" \
    || fail "--emit kfric -- did not file a fact beginning with a dash"

# spec: drift-kit/SPEC.md §Testing — the install-observation pair, both arms driven through the
# front-end over a throwaway record and a throwaway gates roster, the seam a crate unit test cannot
# see: the front-end's arm composition, the consumer knobs, and the record as a file on disk.
irec="$work/install-observations.log"
irec_author="$work/author-install-observations.log"
iroster="$work/install-gates.list"
printf '# a throwaway roster\ncheck-alpha\ncheck-zeta\n' > "$iroster"
fin() { DRIFT_KIT_INSTALL_RECORD="$irec" DRIFT_KIT_AUTHOR_INSTALL_RECORD="$irec_author" bash "$DRIFT_ARM" --emit file-install "$@"; }
iev() { DRIFT_KIT_INSTALL_RECORD="$irec" DRIFT_KIT_GATES_FILE="$iroster" bash "$DRIFT_ARM" --emit install-evidence; }
today="$(date +%F)"

# spec: drift-kit/SPEC.md §The install-evidence projection — an absent record and a record of zero
# observations are one reading, the counted zero: the committed page rests on that, so a degradation
# to a missing block would take the page's meaning with it.
set +e
iempty="$(iev)"; ircq=$?
set -e
[[ "$ircq" -eq 0 ]] || fail "the install-evidence arm exited $ircq over an absent record (advisory emission must exit 0)"
grep -q '^| 0 | 0 | n/a (no install reached a first green) | 0 | n/a (no install reached a held proof) |$' <<<"$iempty" \
    || fail "an absent record did not render the Installs block as a counted zero: $iempty"
grep -q 'n/a (no red observed)' <<<"$iempty" \
    || fail "an absent record did not degrade the Per-gate block to its named n/a: $iempty"
grep -q 'n/a (no check-in observed)' <<<"$iempty" \
    || fail "an absent record did not degrade the Retention block to its named n/a: $iempty"

# spec: drift-kit/SPEC.md §The install-observation record — the line grammar of each of the four
# kinds, the date stamped by the producer rather than by its caller.
fin install i1 a-profile a-floor 12 >/dev/null
fin -- install i2 b-profile b-floor - >/dev/null
fin red i1 check-zeta true-positive fixed changed >/dev/null
fin red i1 check-alpha false-positive bypassed unchanged >/dev/null
fin red i2 check-outside-this-roster unclear abandoned unchanged >/dev/null
fin checkin i1 7 gate-sdk yes >/dev/null
fin checkin i2 30 drift-kit no >/dev/null
fin proof i1 30 >/dev/null
fin proof ghost 5 >/dev/null
grep -q "^$today install i1 a-profile a-floor 12\$" "$irec" \
    || fail "the install line grammar moved: $(cat "$irec")"
grep -q "^$today install i2 b-profile b-floor -\$" "$irec" \
    || fail "a '-' ttfg did not file through the '--' separator: $(cat "$irec")"
grep -q "^$today red i1 check-zeta true-positive fixed changed\$" "$irec" \
    || fail "the red line grammar moved: $(cat "$irec")"
grep -q "^$today checkin i1 7 gate-sdk yes\$" "$irec" \
    || fail "the checkin line grammar moved: $(cat "$irec")"
grep -q "^$today proof i1 30\$" "$irec" \
    || fail "the proof line grammar moved: $(cat "$irec")"

# spec: drift-kit/SPEC.md §The install-observation record — one key rule per kind: install replaces
# on <id>, checkin on the <id> <day> <kit> triple, and red is pure append because a red event has no
# natural key and collapsing two would erase the recurrence the channel exists to measure.
ilines() { grep -c '' "$irec"; }
ibefore="$(ilines)"
fin install i1 a-profile a-floor 40 >/dev/null
[[ "$(ilines)" -eq "$ibefore" ]] || fail "a re-filed install added a line rather than replacing its <id>'s"
grep -q "^$today install i1 a-profile a-floor 40\$" "$irec" \
    || fail "a re-filed install did not correct the row it replaced: $(cat "$irec")"
[[ "$(grep -n 'install i1 ' "$irec" | cut -d: -f1)" -eq 1 ]] \
    || fail "the replace did not rewrite the key's line where it stood"
fin proof i1 20 >/dev/null
[[ "$(ilines)" -eq "$ibefore" ]] || fail "a re-filed proof added a line rather than replacing its <id>'s"
grep -q "^$today proof i1 20\$" "$irec" \
    || fail "a re-filed proof did not correct the row it replaced: $(cat "$irec")"
fin checkin i1 7 gate-sdk no >/dev/null
[[ "$(ilines)" -eq "$ibefore" ]] || fail "a re-filed checkin added a line rather than replacing its triple's"
fin checkin i1 30 gate-sdk yes >/dev/null
[[ "$(ilines)" -eq "$((ibefore + 1))" ]] || fail "a check-in at a second horizon must be its own row, not a replacement"
fin red i1 check-zeta true-positive fixed changed >/dev/null
[[ "$(ilines)" -eq "$((ibefore + 2))" ]] || fail "a re-filed red replaced rather than appending — two identical reds are two reds"

# spec: drift-kit/SPEC.md §The install-observation record — the refusals are the protocol, and each
# is asserted to leave the record byte-unchanged: a refusal that wrote is the failure an exit code
# alone would not show.
cp "$irec" "$work/install-record.before"
irefuse() {
    local what="$1"; shift
    local rc=0
    fin "$@" >/dev/null 2>&1 || rc=$?
    [[ "$rc" -eq 2 ]] || fail "--emit file-install took $what with exit $rc, want 2"
    cmp -s "$work/install-record.before" "$irec" \
        || fail "--emit file-install wrote the record on the $what refusal path"
}
irefuse "an unknown kind"                  deploy i1 a b c
irefuse "a short arity"                    install i1 a-profile a-floor
irefuse "a long arity"                     install i1 a-profile a-floor 12 extra
irefuse "an empty positional"              install i1 "" a-floor 12
irefuse "a verdict outside its set"        red i1 check-alpha probably fixed changed
irefuse "a disposition outside its set"    red i1 check-alpha unclear reverted changed
irefuse "a behaviour outside its set"      red i1 check-alpha unclear fixed maybe
irefuse "a day outside its set"            checkin i1 14 gate-sdk yes
irefuse "a retained value outside its set" checkin i1 7 gate-sdk maybe
irefuse "a malformed ttfg"                 install i1 a-profile a-floor 12m
irefuse "a malformed ttfp"                 proof i1 12m
irefuse "a no-green sentinel as a ttfp"    -- proof i1 -
irefuse "a short proof arity"              proof i1
irefuse "a flag in a positional slot"      install i1 --list a-floor 12

# spec: drift-kit/SPEC.md §The install-observation record — a leading --author files into the author
# record and leaves the non-author record, and so the projection over it, byte-unchanged; a misplaced
# --author is refused and writes neither record.
iauthor_before="$(iev)"
fin --author install rehearsal-0 full linux 5 >/dev/null
grep -q "^$today install rehearsal-0 full linux 5\$" "$irec_author" \
    || fail "--author did not file its line into the author record: $(cat "$irec_author" 2>&1)"
cmp -s "$work/install-record.before" "$irec" \
    || fail "--author wrote the non-author record"
[[ "$(iev)" == "$iauthor_before" ]] \
    || fail "the install-evidence projection read the author record"
cp "$irec_author" "$work/author-record.before"
irefuse "a misplaced --author"             install --author rehearsal-1 full linux 5
cmp -s "$work/author-record.before" "$irec_author" \
    || fail "a misplaced --author wrote the author record"

# spec: drift-kit/SPEC.md §The install-evidence projection — every published figure carries its
# denominator, the group-bys render in a fixed order with the unrostered aggregate last, and two
# emissions over one unchanged record are byte-identical — the property the freshness gate rests on.
ifull="$(iev)"
grep -q '^| 2 | 1 | 40 · 40 · 40 | 1 | 20 · 20 · 20 |$' <<<"$ifull" \
    || fail "the Installs block lost a denominator, counted the no-green sentinel as a zero, or counted a proof with no install line: $ifull"
grep -q '^| 4 | 2 | 1 | 1 |$' <<<"$ifull" \
    || fail "the Reds block lost its denominator or its verdict split: $ifull"
grep -q '^| 4 | 2 | 0 | 1 | 1 |$' <<<"$ifull" \
    || fail "the Dispositions block lost its denominator or its split: $ifull"
grep -q '^| check-alpha | 1 | 1 | 0 |$' <<<"$ifull" \
    || fail "the Per-gate block tallied a rostered gate's columns off the wrong fields: $ifull"
grep -q '^| check-zeta | 2 | 0 | 2 |$' <<<"$ifull" \
    || fail "the Per-gate block's changed-behaviour column does not read the <behaviour> field: $ifull"
grep -q '^| unrostered | 1 | 0 | 0 |$' <<<"$ifull" \
    || fail "a red naming a gate outside the roster was dropped rather than counted: $ifull"
gorder="$(grep -o '^| check-alpha \|^| check-zeta \|^| unrostered ' <<<"$ifull" | tr -d '| ' | tr '\n' ' ')"
[[ "$gorder" == "check-alpha check-zeta unrostered " ]] \
    || fail "the Per-gate group-by is not sorted with the unrostered aggregate last: $gorder"
grep -q '^| 7 | gate-sdk | 1 | 0 |$' <<<"$ifull" \
    || fail "the Retention block lost a horizon/kit row or its denominator: $ifull"
grep -q '^| 2 | 1 | 0 |$' <<<"$ifull" \
    || fail "the First-useful-red block lost its denominator or its median span: $ifull"
grep -q '^| 30 | drift-kit | 1 | 0 |$' <<<"$ifull" \
    || fail "the Retention block dropped a kit at the second horizon: $ifull"
for ileak in i1 i2 ghost a-profile b-profile a-floor b-floor; do
    if grep -q -- "$ileak" <<<"$ifull"; then
        fail "the projection published \"$ileak\" — <id>, <profile> and <floor> never reach it: $ifull"
    fi
done
[[ "$(iev)" == "$ifull" ]] \
    || fail "two emissions over one unchanged record differed, so a byte-comparing freshness gate would flap rather than assert"

# spec: drift-kit/SPEC.md §Testing — the manual-operation meter through its arm over its own
# sessions dir, state file and log: two stamped sessions, one the fixture's, whose keys tie on calls
# and differ on sessions, an edit off the repository and a command whose text must never be logged.
modir="$work/mo-sessions"; mkdir -p "$modir"
# spec: gate-sdk/SPEC.md §The path-dialect contract — recorded verdict: kept as git spells it, since
# the arm compares a made-up record's path with the work trees git names
moroot="$(git rev-parse --show-toplevel)"
sed "s|/mo-root|$moroot|g" "$SMOKE_KIT_ROOT/smoke/manual-ops-fixture.jsonl" > "$modir/agent-mopsaaaa1111.jsonl"
sed "s|/mo-root|$moroot|g" > "$modir/agent-mopsbbbb2222.jsonl" <<'EOF'
{"type":"assistant","cwd":"/mo-root","message":{"id":"b1","model":"test-model","content":[{"type":"tool_use","id":"u1","name":"Edit","input":{"file_path":"/mo-root/zeta.md"}}],"usage":{"input_tokens":1}}}
EOF
printf 'smoke spec mopsbbbb 2025-01-01 none\nsmoke build mopsaaaa 2025-01-02 none\n' > "$work/mo-state.txt"
molog="$work/mo-log.txt"
mops() { DRIFT_KIT_STATE_FILE="${MO_STATE:-$work/mo-state.txt}" DRIFT_KIT_SESSIONS_DIR="${MO_DIR:-$modir}" \
    DRIFT_KIT_MANUAL_OPS_LOG="$molog" bash "$DRIFT_ARM" --emit manual-ops; }

set +e
moout="$(mops)"; morc=$?
set -e
[[ "$morc" -eq 0 ]] || fail "manual-ops exited $morc (advisory tool must exit 0)"
mowant="  2 2 1 edit zeta.md [build,spec]
  2 1 1 shell git status [build]
  1 1 1 edit (outside) [build]
  1 1 1 shell echo [build]
  1 1 1 shell ls [build]"
[[ "$(grep -E '^  [0-9]+ ' <<<"$moout")" == "$mowant" ]] \
    || fail "manual-ops ranking lines or order wrong (calls, then sessions, then key): $moout"
grep -q '^manual-ops: smoke — 7 call(s) in 2 transcript(s)$' <<<"$moout" \
    || fail "manual-ops counted a repeated block id, an unparseable line or another tool: $moout"
[[ "$(cat "$molog")" == "$(printf 'smoke edit zeta.md\nsmoke shell git status\nsmoke edit (outside)\nsmoke shell echo\nsmoke shell ls')" ]] \
    || fail "the manual-ops log does not hold <iteration> <kind> <key> per printed key: $(cat "$molog")"
if grep -q 'SECRET-COMMAND-TEXT\|/elsewhere' "$molog" || grep -q 'SECRET-COMMAND-TEXT\|/elsewhere' <<<"$moout"; then
    fail "manual-ops printed or logged command text or an off-repository path"
fi
cp "$molog" "$work/mo-log.first"
mops >/dev/null
cmp -s "$work/mo-log.first" "$molog" || fail "a manual-ops re-run over unchanged inputs was not byte-identical: $(cat "$molog")"
printf 'older edit zeta.md\n' > "$molog"
grep -q '^  2 2 2 edit zeta.md ' <<<"$(mops)" \
    || fail "a key logged under another iteration did not raise <iterations> to 2"
[[ "$(sed -n 1p "$molog")" == 'older edit zeta.md' ]] || fail "the re-run moved another iteration's log line"

# spec: drift-kit/SPEC.md §The manual-operation meter — the ignore set through a knob file, since an
# indexed knob takes no environment override, and the top bound through the environment
printf 'DRIFT_KIT_MANUAL_OPS_IGNORE[] = git status\n' > "$work/mo.knobs"
moig="$(DRIFT_KIT_KNOB_FILE="$work/mo.knobs" mops)"
if grep -q ' shell git status ' <<<"$moig"; then fail "an ignored key was printed: $moig"; fi
grep -q ' edit zeta.md ' <<<"$moig" || fail "the ignore set dropped a key it does not name: $moig"
[[ "$(DRIFT_KIT_MANUAL_OPS_TOP=2 mops | grep -cE '^  [0-9]+ ')" -eq 2 ]] \
    || fail "DRIFT_KIT_MANUAL_OPS_TOP did not bound the ranking"

# spec: drift-kit/SPEC.md §Testing — a named session: a path alone and a session8 with its agent, a
# period that cuts by each call's day, the log's bytes unmoved, and each usage error at 2 by its message
mndir="$work/mn-sessions"; mkdir -p "$mndir/mnlead01/subagents"
mncall() { printf '{"type":"assistant",%s"cwd":"/mo-root","message":{"id":"%s","model":"test-model","content":[{"type":"tool_use","id":"%s","name":"Bash","input":{"command":"%s"}}],"usage":{"input_tokens":1}}}\n' "$1" "$2" "$2" "$3"; }
{ mncall '"timestamp":"2025-02-01T23:59:59Z",' n1 'git status'; mncall '"timestamp":"2025-02-02T00:00:00Z",' n2 'git status'
  mncall '' n3 'git status'; } > "$mndir/mnlead01.jsonl"
mncall '"timestamp":"2025-02-03T00:00:00Z",' n4 'git status' > "$mndir/mnlead01/subagents/agent-mnkid1.jsonl"
mops_named() { DRIFT_KIT_STATE_FILE="$work/mo-state.txt" DRIFT_KIT_SESSIONS_DIR="$mndir" \
    DRIFT_KIT_MANUAL_OPS_LOG="$molog" bash "$DRIFT_ARM" --emit manual-ops "$@"; }
cp "$molog" "$work/mo-log.named"
grep -qx '  3 1 shell git status' <<<"$(mops_named --session "$mndir/mnlead01.jsonl")" \
    || fail "manual-ops --session did not rank one transcript alone"
mnout="$(mops_named --session mnlead01)"
grep -qx '  4 2 shell git status' <<<"$mnout" || fail "manual-ops --session did not read a session8 with its agent: $mnout"
mnout="$(mops_named --session mnlead01 --since 2025-02-02)"
grep -qx '  2 2 shell git status' <<<"$mnout" && grep -q '^  1 call(s) with no readable time ' <<<"$mnout" \
    || fail "manual-ops --since did not cut by the call's day and count the undated: $mnout"
printf '%s\n' '{"type":"assistant","cwd":"/elsewhere","message":{"content":[{"type":"tool_use","id":"o1","name":"Edit","input":{"file_path":"/elsewhere/secret.txt"}}]}}' \
    > "$mndir/mnaway01.jsonl"
mnout="$(mops_named --session mnaway01)"
grep -qx '  1 1 edit (outside)' <<<"$mnout" && ! grep -q 'secret' <<<"$mnout" \
    || fail "manual-ops --session printed a path of another project's session: $mnout"
cmp -s "$work/mo-log.named" "$molog" || fail "manual-ops --session wrote the log"
mnbad() {   # $1 = the message, $2... = the arguments; MN_WANT = the exit status wanted, 2 unless set
    local want="$1" got rc due="${MN_WANT:-2}"; shift
    set +e; got="$(mops_named "$@" 2>&1)"; rc=$?; set -e
    [[ "$rc" -eq "$due" ]] || fail "manual-ops $* exited $rc, want $due: $got"
    grep -qF -- "$want" <<<"$got" || fail "manual-ops $* did not say \"$want\": $got"
}
: > "$work/mn-empty.jsonl"; printf 'a\tb\n1\t2\n' > "$work/mn-table.tsv"
for mnfile in mn-empty.jsonl mn-table.tsv; do
    MN_WANT=3 mnbad 'holds no transcript record' --session "$work/$mnfile"
done
mnbad 'no transcript to read: nosuch01' --session nosuch01
mnbad '--session takes a transcript path or a session8' --session
mnbad '--session takes a transcript path or a session8' --session --all
mnbad '--since reads with --session alone' --since 2025-02-02
mnbad "--session $mndir/mnlead01.jsonl" "$mndir/mnlead01.jsonl"
grep -q ' 0 call(s) in 0 transcript(s)$' <<<"$(mops_named -- "$mndir/mnlead01.jsonl")" \
    || fail "manual-ops did not read a name after -- as an iteration"

# spec: drift-kit/SPEC.md §The manual-operation meter — no stamp, or no sessions dir: a 0-exit
# notice and no log written
rm -f "$molog"; : > "$work/mo-empty-state.txt"
grep -q '^manual-ops: no stamp in ' <<<"$(MO_STATE="$work/mo-empty-state.txt" mops)" \
    || fail "manual-ops with no stamp did not print its notice"
grep -q '^manual-ops: no sessions dir ' <<<"$(MO_DIR="$work/no-such-sessions" mops)" \
    || fail "manual-ops with no sessions dir did not print its notice"
[[ ! -e "$molog" ]] || fail "a manual-ops notice run wrote the log"

# spec: drift-kit/SPEC.md §Testing — the compaction census through its arm over its sandbox
# sessions dir: a lead with two compactions, a child with one and a child with none.
cclog="$work/compaction-log.txt"
ccen() { DRIFT_KIT_SESSIONS_DIR="$SMOKE_KIT_ROOT/smoke/compaction-fixture" \
    DRIFT_KIT_COMPACTION_LOG="$cclog" bash "$DRIFT_ARM" --emit compaction-census "$@"; }
set +e
ccout="$(ccen 11112222)"; ccrc=$?
set -e
[[ "$ccrc" -eq 0 ]] || fail "compaction-census exited $ccrc (advisory tool must exit 0)"
[[ "$ccout" == "11112222 - compactions=2 auto=1 manual=1 pre=150000,90000
11112222 cccc3333 compactions=1 auto=1 manual=0 pre=160000
compaction-census: 3 compaction(s) in 2 of 3 transcript(s)" ]] \
    || fail "compaction-census stdout lost a transcript's counts or the summary: $ccout"
[[ "$(cat "$cclog")" == "2026-01-02 11112222 - 1 trigger=auto pre=150000 post=20000 summary=18 wait=4200 prepared=yes turns=2
2026-01-03 11112222 - 2 trigger=manual pre=90000 post=15000 summary=- wait=- prepared=- turns=0
2026-01-02 11112222 cccc3333 1 trigger=auto pre=160000 post=18000 summary=- wait=0 prepared=yes turns=1" ]] \
    || fail "the compaction log lost its grammar, the lead's '-' column, an ordinal or a reading: $(cat "$cclog")"
if grep -q 'synthetic' <<<"$ccout$(cat "$cclog")"; then fail "compaction-census wrote a summary's text out"; fi
cp "$cclog" "$work/compaction-log.first"
ccen 11112222 >/dev/null
cmp -s "$work/compaction-log.first" "$cclog" || fail "a compaction-census re-measure was not byte-identical: $(cat "$cclog")"
{ sed 's/ summary=.*//' "$work/compaction-log.first"; printf '2025-12-31 99998888 - 1 trigger=auto pre=5 post=1\n'; } > "$cclog"
ccen 11112222 >/dev/null
[[ "$(cat "$cclog")" == "$(cat "$work/compaction-log.first")
2025-12-31 99998888 - 1 trigger=auto pre=5 post=1" ]] \
    || fail "a log of lines without the readings was not re-measured in place, or lost the line no run measured: $(cat "$cclog")"
[[ "$(ccen --all)" == 'compaction-census: 3 compaction(s) in 2 of 3 transcript(s)' ]] \
    || fail "compaction-census --all printed more than its summary"
cp "$cclog" "$work/compaction-log.before-split"
[[ "$(ccen --split 2026-01-01,2026-01-03)" == "period=-..2026-01-01 kind=session compactions=1 measured=0 summary=- post-measured=1 post=1 wait-measured=0 wait=-
period=-..2026-01-01 kind=agent compactions=0 measured=0 summary=- post-measured=0 post=- wait-measured=0 wait=-
period=2026-01-01..2026-01-03 kind=session compactions=1 measured=1 summary=18 post-measured=1 post=20000 wait-measured=1 wait=4200
period=2026-01-01..2026-01-03 kind=agent compactions=1 measured=0 summary=- post-measured=1 post=18000 wait-measured=1 wait=0
period=2026-01-03..- kind=session compactions=1 measured=0 summary=- post-measured=1 post=15000 wait-measured=0 wait=-
period=2026-01-03..- kind=agent compactions=0 measured=0 summary=- post-measured=0 post=- wait-measured=0 wait=-
compaction-census: 4 row(s), 0 undated" ]] \
    || fail "compaction-census --split lost a period, a kind, a count or a median: $(ccen --split 2026-01-01,2026-01-03)"
cmp -s "$work/compaction-log.before-split" "$cclog" || fail "compaction-census --split wrote the log: $(cat "$cclog")"
[[ "$(cclog="$work/no-such-log.txt" ccen --split 2026-01-01)" == "compaction-census: no compaction logged in $work/no-such-log.txt
  help: fill the log with --emit compaction-census --all" ]] \
    || fail "compaction-census --split did not print its notice over an absent log"
[[ ! -e "$work/no-such-log.txt" ]] || fail "compaction-census --split created the log it found absent"
mkdir "$work/cc-dir-log"
set +e
cclog="$work/cc-dir-log" ccen --split 2026-01-01 >/dev/null 2>&1; ccdir=$?
ccen --split 2026-02-30 >/dev/null 2>&1; ccday=$?
set -e
[[ "$ccdir" -eq 3 ]] || fail "compaction-census --split over a log that is a directory exited $ccdir, want 3"
[[ "$ccday" -eq 2 ]] || fail "compaction-census --split took a day no calendar holds (exit $ccday, want 2)"
grep -q '^compaction-census: no transcript to read: eeeeffff$' <<<"$(ccen eeeeffff)" \
    || fail "compaction-census did not print the missing-transcript notice"
set +e
ccen 'not a key' >/dev/null 2>&1; ccbad=$?
set -e
[[ "$ccbad" -eq 2 ]] || fail "compaction-census took a malformed operand (exit $ccbad, want 2)"
if [[ "$(id -u)" != 0 ]] && mkdir "$work/cc-sealed" && chmod 000 "$work/cc-sealed" && ! ls "$work/cc-sealed" >/dev/null 2>&1; then
    set +e
    DRIFT_KIT_SESSIONS_DIR="$work/cc-sealed" DRIFT_KIT_COMPACTION_LOG="$cclog" \
        bash "$DRIFT_ARM" --emit compaction-census --all >/dev/null 2>&1; ccsealed=$?
    set -e
    chmod 755 "$work/cc-sealed"
    [[ "$ccsealed" -eq 3 ]] || fail "compaction-census --all over a sessions dir it cannot list exited $ccsealed, want 3"
fi

# spec: drift-kit/SPEC.md §Testing — copied agent transcripts: a second session holding the fixture's
# two. Named, it logs its copy; `--all` takes that line out again and counts the two copies
cccp="$work/cc-copied"; cp -Rp "$SMOKE_KIT_ROOT/smoke/compaction-fixture" "$cccp"; chmod -R u+w "$cccp"
mkdir "$cccp/55556666-aaaa-bbbb-cccc-000000000000"
cp -Rp "$cccp/11112222-aaaa-bbbb-cccc-000000000000/subagents" "$cccp/55556666-aaaa-bbbb-cccc-000000000000/subagents"
: > "$cccp/55556666-aaaa-bbbb-cccc-000000000000.jsonl"
cccplog="$work/cc-copied-log.txt"
cccopy() { DRIFT_KIT_SESSIONS_DIR="$cccp" DRIFT_KIT_COMPACTION_LOG="$cccplog" bash "$DRIFT_ARM" --emit "$@"; }
cccopy compaction-census 55556666 >/dev/null
grep -q '^2026-01-02 55556666 cccc3333 1 ' "$cccplog" || fail "a session named by its id did not read its copied agent: $(cat "$cccplog")"
ccout="$(cccopy compaction-census --all)"
[[ "$ccout" == 'compaction-census: 3 compaction(s) in 2 of 4 transcript(s)
compaction-census: 2 copied agent transcript(s) left out — each has the bytes of one that was read' ]] \
    || fail "compaction-census --all read a copied agent twice, or did not count it: $ccout"
[[ "$(sort "$cccplog")" == "$(sort "$work/compaction-log.first")" ]] \
    || fail "compaction-census --all left a copied agent's logged line: $(cat "$cccplog")"
ccout="$(cccopy failure-census --all)"
grep -q '^failure-census: [0-9]* call(s) in 4 transcript(s), ' <<<"$ccout" \
    && grep -q '^failure-census: 2 copied agent transcript(s) left out — ' <<<"$ccout" \
    || fail "failure-census --all read a copied agent twice, or did not count it: $ccout"

# spec: drift-kit/SPEC.md §Testing — a sessions dir that is not there: `--all` says so last, and not of an empty one
mkdir "$work/cc-empty"
ccall() { DRIFT_KIT_SESSIONS_DIR="$1" DRIFT_KIT_COMPACTION_LOG="$work/cc-absent-log.txt" bash "$DRIFT_ARM" --emit "${@:2}" --all; }
for ccarm in compaction-census failure-census 'failure-census --boundary'; do
    read -r -a ccargs <<<"$ccarm"
    ccout="$(ccall "$work/no-such-sessions" "${ccargs[@]}" | tail -n 1)"
    [[ "$ccout" == "${ccargs[0]}: no sessions dir $work/no-such-sessions — set DRIFT_KIT_SESSIONS_DIR" ]] \
        || fail "$ccarm --all over an absent sessions dir did not say so: $ccout"
    ccout="$(ccall "$work/cc-empty" "${ccargs[@]}")"
    if grep -q 'no sessions dir' <<<"$ccout"; then fail "$ccarm --all called an empty sessions dir absent: $ccout"; fi
done

# spec: drift-kit/SPEC.md §Testing — the docs reader's run through its arm: one reader that stayed in
# the corpus and one that left it, read by session8 over a sandbox sessions dir
git -C "$work" init -q reader
mkdir "$work/reader/corpus"
rrun() { (cd "$work/reader" && GATE_SDK_NATIVE_BIN="$TRAJ_BIN" DRIFT_KIT_SESSIONS_DIR="$SMOKE_KIT_ROOT/smoke/reader-fixture" \
    bash "$DRIFT_ARM" --emit reader-run "$@"); }
set +e
rrout="$(rrun corpus aaaa5555 cccc6666)"; rrrc=$?
set -e
[[ "$rrrc" -eq 0 ]] || fail "reader-run exited $rrrc over a strayed reader, want 0"
[[ "$rrout" == "aaaa5555 calls=4 strayed=0 pages=2 words=17
  read 14 index.md
  read 3 kit/SPEC.md
cccc6666 calls=4 strayed=3 pages=1 words=2
  read 2 index.md
  stray Read corpus/../TASK-QUEUE.md
  stray Grep starter corpus
  stray Bash ls corpus" ]] || fail "reader-run lost a count, a page or a stray: $rrout"
set +e
rrun no-such-dir aaaa5555 >/dev/null 2>&1; rrbad=$?
rrun corpus eeeeffff >/dev/null 2>&1; rrabsent=$?
set -e
[[ "$rrbad $rrabsent" == "2 3" ]] || fail "reader-run exited $rrbad on a corpus that is no directory and $rrabsent on an absent reader, want 2 and 3"

# spec: drift-kit/SPEC.md §The failure census — an agent's compaction beside its session's: `--boundary
# --all` counts the session's alone, and the session8 form reads both
bfdir="$work/boundary-sessions"; bflead="$bfdir/22223333-aaaa-bbbb-cccc-000000000000"
mkdir -p "$bflead/subagents"
bfwrite() { # $1 transcript, $2 context, $3 tool
    printf '%s\n' \
        '{"type":"system","subtype":"compact_boundary","timestamp":"2026-01-02T10:00:00Z","compactMetadata":{"trigger":"auto","preTokens":9,"postTokens":1}}' \
        "{\"type\":\"assistant\",\"timestamp\":\"2026-01-02T10:01:00Z\",\"message\":{\"id\":\"m1\",\"usage\":{\"input_tokens\":$2},\"content\":[{\"type\":\"tool_use\",\"id\":\"c1\",\"name\":\"$3\",\"input\":{}}]}}" > "$1"
}
bfwrite "$bflead.jsonl" 300 Edit
bfwrite "$bflead/subagents/agent-eeee5555aa.jsonl" 700 Bash
bcen() { DRIFT_KIT_SESSIONS_DIR="$bfdir" bash "$DRIFT_ARM" --emit failure-census --boundary "$@"; }
bfnone='boundary=clear windows=0 context=- before-work=- no-work=0 refusal=0 error=0 correction=0'
bfout="$(bcen --all)"
[[ "$bfout" == "boundary=compact windows=1 context=300 before-work=0 no-work=0 refusal=0 error=0 correction=0
$bfnone" ]] || fail "failure-census --boundary --all did not count the top-level session's compaction alone: $bfout"
bfout="$(bcen 22223333)"
[[ "$bfout" == "boundary=compact windows=2 context=300 before-work=0 no-work=1 refusal=0 error=0 correction=0
$bfnone" ]] || fail "failure-census --boundary over a named session did not read its agent's compaction too: $bfout"

# spec: drift-kit/SPEC.md §Testing — the typed-turn census: a marked turn placed and not quoted, the
# counts alone under `--all`, `-` over a transcript with no mark, and a refused operand
ttdir="$work/typed-sessions"; ttlead="$ttdir/44445555-aaaa-bbbb-cccc-000000000000"
mkdir -p "$ttlead/subagents"
printf '%s\n' \
    '{"type":"user","uuid":"u1","origin":{"kind":"human"},"timestamp":"2026-01-02T10:00:00.500Z","message":{"role":"user","content":"periwinkle"}}' \
    '{"type":"user","uuid":"u2","origin":{"kind":"peer"},"timestamp":"2026-01-02T10:01:00Z","message":{"role":"user","content":"x"}}' \
    '{"type":"user","uuid":"u3","timestamp":"2026-01-02T10:02:00Z","message":{"role":"user","content":"<bash-input>x</bash-input>"}}' \
    '{"type":"attachment","uuid":"u4","timestamp":"2026-01-03T10:00:00Z","attachment":{"type":"queued_command","prompt":"periwinkle","origin":{"kind":"human"}}}' > "$ttlead.jsonl"
printf '%s\n' '{"type":"user","uuid":"u5","timestamp":"2026-01-02T10:00:00Z","message":{"role":"user","content":"periwinkle"}}' \
    > "$ttlead/subagents/agent-ffff6666aa.jsonl"
tt() { DRIFT_KIT_SESSIONS_DIR="$ttdir" bash "$DRIFT_ARM" --emit typed-turns "$@"; }
ttun='typed-turns: 1 transcript(s) where the harness marked no origin, so a turn typed there is unknown'
ttout="$(tt 44445555)"
[[ "$ttout" == "44445555 - 2026-01-02T10:00:00Z line=1
44445555 - 2026-01-03T10:00:00Z line=4
typed-turns: 2 turn(s) in 2 transcript(s)
typed-turns: not counted: 1 of another origin, 1 slash or shell command(s), 1 with no origin mark
$ttun" ]] || fail "typed-turns over a named session lost a turn, a count or the unmarked transcript: $ttout"
ttout="$(tt --all --since 2026-01-03)"
[[ "$ttout" == "typed-turns: 1 turn(s) in 2 transcript(s)
typed-turns: not counted: 0 of another origin, 0 slash or shell command(s), 0 with no origin mark
$ttun" ]] || fail "typed-turns --all --since printed a line per turn or did not cut a count: $ttout"
ttout="$(tt "$ttlead/subagents/agent-ffff6666aa.jsonl")"
[[ "$ttout" == "typed-turns: - turn(s) in 1 transcript(s)
typed-turns: not counted: 0 of another origin, 0 slash or shell command(s), 1 with no origin mark
$ttun" ]] || fail "typed-turns answered a transcript with no mark as if it could tell: $ttout"
for ttn in 1 2 3; do
    printf '{"type":"user","uuid":"r%s","origin":{"kind":"renamed-human"},"timestamp":"2026-01-02T10:00:00Z","message":{"role":"user","content":"periwinkle"}}\n' "$ttn"
done > "$work/tt-renamed.jsonl"
ttout="$(tt "$work/tt-renamed.jsonl")"
[[ "$ttout" == 'typed-turns: - turn(s) in 1 transcript(s)'* ]] \
    && grep -q '^typed-turns: 3 record(s) of an origin kind this arm does not know, ' <<<"$ttout" \
    || fail "typed-turns answered a renamed mark as if nothing was typed: $ttout"
ttall() { DRIFT_KIT_SESSIONS_DIR="$1" bash "$DRIFT_ARM" --emit typed-turns --all; }
ttout="$(ttall "$work/no-such-sessions")"
[[ "$ttout" == 'typed-turns: - turn(s) in 0 transcript(s)'* ]] \
    && grep -q '^typed-turns: no sessions dir .* — set DRIFT_KIT_SESSIONS_DIR$' <<<"$ttout" \
    || fail "typed-turns --all over an absent sessions dir did not say so: $ttout"
mkdir -p "$work/tt-empty"; ttout="$(ttall "$work/tt-empty")"
if grep -q 'no sessions dir' <<<"$ttout"; then fail "typed-turns --all called an empty sessions dir absent: $ttout"; fi
ttbad=0; tt --since today>/dev/null 2>&1 || ttbad=$?
[[ "$ttbad" -eq 2 ]] || fail "typed-turns took a word that is no day (exit $ttbad, want 2)"

# spec: drift-kit/SPEC.md §Testing — the cache-TTL arm through its front end over its sandbox: the
# fixture copied so its window reads fresh mtimes, a stamp resolving `alpha` to a stage, and `alpha`
# declaring the TTL its costs read dearer
ctdir="$work/ct-sessions"; cp -R "$SMOKE_KIT_ROOT/smoke/cache-ttl-fixture" "$ctdir"
mkdir -p "$work/ct-agents"
printf -- '---\nname: alpha\nexperimental:\n  cacheTtl: 1h\n---\n' > "$work/ct-agents/alpha.md"
printf 'smoke build aaaa1111 2026-01-02 none\n' > "$work/ct-state.txt"
printf 'test-model\t1\t2\t0.5\t3\t\t6\n' > "$work/ct-prices.tsv"
printf 'test-model\t1\t2\t0.5\t3\n' > "$work/ct-prices-six.tsv"
: > "$work/ct-none.knobs"
cttl() { DRIFT_KIT_SESSIONS_DIR="${CT_DIR:-$ctdir}" DRIFT_KIT_STATE_FILE="$work/ct-state.txt" \
    DRIFT_KIT_AGENT_DIR="$work/ct-agents" DRIFT_KIT_PRICE_TABLE="${CT_TABLE:-$work/ct-prices.tsv}" \
    DRIFT_KIT_KNOB_FILE="${CT_KNOBS:-$work/ct-none.knobs}" bash "$DRIFT_ARM" --cache-ttl "$@"; }
ctout="$(cttl)"
[[ "$ctout" == "cache-ttl: 3 type(s), 3 agent transcript(s), 7 request(s) of the last 28d
- agents=1 requests=2 recorded=5m declared=- 5m=280.0000 1h=460.0000 suggest=5m
alpha agents=1 requests=3 recorded=5m declared=1h 5m=890.0000 1h=975.0000 suggest=5m dearer
  alpha/build agents=1 requests=3 recorded=5m declared=1h 5m=890.0000 1h=975.0000 suggest=5m dearer
beta agents=1 requests=2 recorded=1h declared=- 5m=3460.0000 1h=1320.0000 suggest=1h
recorded 5m where declared 1h: alpha
  1 request(s) untimed — it or the request before it carries no timestamp, so it is priced as recorded" ]] \
    || fail "cache-ttl lost a hand-computed cost, the carried or rewritten class, suggest, dearer, the stage sub-row, the '-' type, the override line or the untimed count: $ctout"
ctsix="$(CT_TABLE="$work/ct-prices-six.tsv" cttl)"
grep -q '^alpha agents=1 requests=3 recorded=5m declared=1h 5m=890.0000 1h=n/a(test-model) suggest=-$' <<<"$ctsix" \
    || fail "a six-column table did not price the 1h cost n/a naming its model, with no suggestion: $ctsix"
[[ "$(grep -c ' 1h=n/a(test-model) ' <<<"$ctsix")" -eq 4 ]] || fail "a six-column table left a 1h cost priced: $ctsix"
grep -q '^  total pricing incomplete — 4 cost cell(s) degraded to n/a' <<<"$ctsix" \
    || fail "a six-column table printed no incomplete-pricing caveat: $ctsix"
set +e
cttl stray >/dev/null 2>&1; ctbad=$?
set -e
[[ "$ctbad" -eq 2 ]] || fail "cache-ttl took an operand (exit $ctbad, want 2)"
grep -q "^  no sessions dir $work/ct-state.txt — set DRIFT_KIT_SESSIONS_DIR$" <<<"$(CT_DIR="$work/ct-state.txt" cttl)" \
    || fail "cache-ttl over a sessions dir that is not a directory did not print its line"
ctcopied="$work/ct-copied"; cp -Rp "$ctdir" "$ctcopied"
cp -Rp "$ctcopied/22223333-aaaa-bbbb-cccc-000000000000" "$ctcopied/77778888-aaaa-bbbb-cccc-000000000000"
ctcopy="$(CT_DIR="$ctcopied" cttl)"
[[ "$ctcopy" == "$ctout
  3 copied agent transcript(s) left out — each has the bytes of one that was read" ]] \
    || fail "cache-ttl priced a copied agent twice, or did not count it: $ctcopy"
ctcopy="$(PC_SESSIONS="$ctcopied" pcov)"
grep -q '^price-coverage: 1 model id(s) with usage in 4 transcript(s) ' <<<"$ctcopy" \
    && grep -q '^  3 copied agent transcript(s) left out — ' <<<"$ctcopy" \
    || fail "price-coverage read a copied agent twice, or did not count it: $ctcopy"

# spec: drift-kit/SPEC.md §Testing — the cache-TTL arm's pricing order: a table pricing none fails
# naming the ids, a second model unpriced names itself in its cells, a scripted fetch prices it for
# the run alone, and a failing fetch exits 3
printf 'other-model\t1\t2\t0.5\t3\t\t6\n' > "$work/ct-prices-other.tsv"
set +e
ctnone="$(CT_TABLE="$work/ct-prices-other.tsv" cttl)"; rc=$?
set -e
[[ $rc == 1 ]] && grep -qx "cache-ttl: no type priced — unpriced: test-model in $work/ct-prices-other.tsv" <<<"$ctnone" \
    && grep -q "^  help: price test-model in $work/ct-prices-other.tsv, or set DRIFT_KIT_PRICE_PAGE_CMD and DRIFT_KIT_PRICE_PARSE_CMD" <<<"$ctnone" \
    || fail "a table pricing none of the models did not exit 1 naming the ids and the repair (exit $rc): $ctnone"
grep -q '^alpha ' <<<"$ctnone" && fail "an all-unpriced report printed a type line: $ctnone"
cttwo="$work/ct-two"; cp -R "$SMOKE_KIT_ROOT/smoke/cache-ttl-fixture" "$cttwo"
ctb="$cttwo/22223333-aaaa-bbbb-cccc-000000000000/subagents/agent-bbbb2222bb.jsonl"
sed 's/"model":"test-model"/"model":"test-model-b"/' "$ctb" > "$work/ct-b.jsonl" && mv "$work/ct-b.jsonl" "$ctb"
ctpart="$(CT_DIR="$cttwo" cttl)"
grep -q '^alpha agents=1 requests=3 recorded=5m declared=1h 5m=890.0000 1h=975.0000 suggest=5m dearer$' <<<"$ctpart" \
    && grep -q '^beta agents=1 requests=2 recorded=1h declared=- 5m=n/a(test-model-b) 1h=n/a(test-model-b) suggest=-$' <<<"$ctpart" \
    || fail "a table pricing one of two models did not price it and name the other in its n/a cells: $ctpart"
printf 'test-model-b\t1\t2\t0.5\t3\t\t6\n' > "$work/ct-fetched.tsv"
printf 'DRIFT_KIT_PRICE_PAGE_CMD[] = bash\nDRIFT_KIT_PRICE_PAGE_CMD[] = -c\nDRIFT_KIT_PRICE_PAGE_CMD[] = printf page\n' > "$work/ct-fetch.knobs"
printf 'DRIFT_KIT_PRICE_PARSE_CMD[] = bash\nDRIFT_KIT_PRICE_PARSE_CMD[] = -c\nDRIFT_KIT_PRICE_PARSE_CMD[] = grep -q page && cat %s\n' \
    "$work/ct-fetched.tsv" >> "$work/ct-fetch.knobs"
cp "$work/ct-prices.tsv" "$work/ct-prices-before.tsv"
ctfetch="$(CT_DIR="$cttwo" CT_KNOBS="$work/ct-fetch.knobs" cttl)"
grep -qx 'fetched prices for test-model-b — this run only; keep them with --price-refresh --write' <<<"$ctfetch" \
    && grep -q '^beta agents=1 requests=2 recorded=1h declared=- 5m=3460.0000 1h=1320.0000 suggest=1h$' <<<"$ctfetch" \
    || fail "a scripted fetch did not price the absent model for the run: $ctfetch"
cmp -s "$work/ct-prices.tsv" "$work/ct-prices-before.tsv" || fail "a fetch wrote the price table"
printf 'DRIFT_KIT_PRICE_PAGE_CMD[] = bash\nDRIFT_KIT_PRICE_PAGE_CMD[] = -c\nDRIFT_KIT_PRICE_PAGE_CMD[] = exit 4\nDRIFT_KIT_PRICE_PARSE_CMD[] = cat\n' \
    > "$work/ct-fail.knobs"
set +e
ctfail="$(CT_DIR="$cttwo" CT_KNOBS="$work/ct-fail.knobs" cttl 2>&1)"; rc=$?
set -e
[[ $rc == 3 ]] && grep -q '^cache-ttl: price fetch failed: the page fetch failed' <<<"$ctfail" \
    && grep -q '^  help: fix DRIFT_KIT_PRICE_PAGE_CMD, or price test-model-b in ' <<<"$ctfail" \
    || fail "a failing fetch command did not exit 3 naming the knob (exit $rc): $ctfail"

# spec: drift-kit/SPEC.md §Testing — the task-keyed fixture set: a lead, two named agents, one with a
# child whose meta record names it and whose first record is a compaction, an unnamed agent, and a key
# source printing a malformed line.
tedir="$work/te-sessions"; tesub="$tedir/telead0001dead/subagents"; mkdir -p "$tesub"
cat > "$tedir/telead0001dead.jsonl" <<'EOF'
{"type":"assistant","timestamp":"2025-03-01T09:00:00Z","message":{"id":"L1","model":"test-model","usage":{"input_tokens":2,"output_tokens":3,"cache_read_input_tokens":4,"cache_creation_input_tokens":5}}}
EOF
sed "s|/te-root|$moroot|g" > "$tesub/agent-teaaaa1111.jsonl" <<'EOF'
{"type":"assistant","timestamp":"2025-03-01T10:00:00Z","cwd":"/te-root","message":{"id":"A1","model":"test-model","content":[{"type":"tool_use","id":"t1","name":"Edit","input":{"file_path":"/te-root/alpha.md"}}],"usage":{"input_tokens":4,"output_tokens":8,"cache_read_input_tokens":12,"cache_creation_input_tokens":16}}}
{"type":"assistant","timestamp":"2025-03-04T10:00:00Z","message":{"id":"A2","model":"test-model","usage":{"input_tokens":6,"output_tokens":12,"cache_read_input_tokens":18,"cache_creation_input_tokens":24}}}
EOF
cat > "$tesub/agent-tebbbb2222.jsonl" <<'EOF'
{"type":"assistant","timestamp":"2025-03-02T10:00:00Z","message":{"id":"B1","model":"test-model","usage":{"input_tokens":5,"output_tokens":6,"cache_read_input_tokens":7,"cache_creation_input_tokens":8}}}
EOF
cat > "$tesub/agent-tecccc3333.jsonl" <<'EOF'
{"type":"system","subtype":"compact_boundary","timestamp":"2025-03-05T09:00:00Z","compactMetadata":{"trigger":"auto"}}
{"type":"assistant","timestamp":"2025-03-05T10:00:00Z","message":{"id":"C1","model":"test-model","usage":{"input_tokens":1,"output_tokens":2,"cache_read_input_tokens":3,"cache_creation_input_tokens":4}}}
EOF
cat > "$tesub/agent-tedddd4444.jsonl" <<'EOF'
{"type":"assistant","timestamp":"2025-03-06T10:00:00Z","message":{"id":"D1","model":"test-model","usage":{"input_tokens":100,"output_tokens":100,"cache_read_input_tokens":100,"cache_creation_input_tokens":100}}}
EOF
printf '{"agentType":"worker","spawnDepth":1}\n' > "$tesub/agent-teaaaa1111.meta.json"
printf '{"agentType":"worker","spawnDepth":1}\n' > "$tesub/agent-tebbbb2222.meta.json"
printf '{"agentType":"Explore","parentAgentId":"teaaaa1111","spawnDepth":2}\n' > "$tesub/agent-tecccc3333.meta.json"
printf '{"agentType":"worker","spawnDepth":1}\n' > "$tesub/agent-tedddd4444.meta.json"
printf '#!/usr/bin/env bash\nprintf "agent-teaaaa1111 task-1\\ntebbbb2222 task-2\\nnot a key line\\n"\n' > "$work/te-keys.sh"
printf 'DRIFT_KIT_TASK_KEY_CMD[] = bash\nDRIFT_KIT_TASK_KEY_CMD[] = %s\n' "$work/te-keys.sh" > "$work/te.knobs"
printf '2025-01-01 smoke build test-model in=1 out=1 cr=1 cw=1 cost=1.0000\n' > "$work/te-stage-log.txt"
cp "$work/te-stage-log.txt" "$work/te-stage-log.first"
telog="$work/te-log.txt"; temolog="$work/te-mo-log.txt"
tecon() { DRIFT_KIT_KNOB_FILE="${TE_KNOBS:-$work/te.knobs}" DRIFT_KIT_SESSIONS_DIR="$tedir" \
    DRIFT_KIT_PRICE_TABLE="$work/se-prices.tsv" DRIFT_KIT_TASK_ECONOMICS_LOG="$telog" \
    DRIFT_KIT_MANUAL_OPS_TASK_LOG="$temolog" DRIFT_KIT_STAGE_ECONOMICS_LOG="$work/te-stage-log.txt" \
    bash "$DRIFT_ARM" --task-economics "$@"; }

set +e
teout="$(tecon)"; terc=$?
set -e
[[ "$terc" -eq 0 ]] || fail "task-economics exited $terc (advisory arm must exit 0): $teout"
[[ "$(cat "$telog")" == "$(printf '2025-03-05 task-1 test-model in=11 out=22 cr=33 cw=44 cwre=10 cwcp=4 cost=≥330.0000\n2025-03-02 task-2 test-model in=5 out=6 cr=7 cw=8 cwre=0 cwcp=0 cost=≥70.0000')" ]] \
    || fail "task-economics rows wrong — one per (key, model), the child folded into its parent's row, each dated by its latest timestamped turn and splitting its cache write: $(cat "$telog")"
grep -qF '  task-1 2 transcript(s) [test-model]: in=11 out=22 cr=33 cw=44 (5m=0 1h=0 unsplit=44) cwre=10 cwcp=4 cost=≥330.0000 wt=' <<<"$teout" \
    || fail "the measured stdout row does not carry the two counts between the split and the cost: $teout"
grep -q '^  1 key-source line(s) not `<agent-id> <key>` (skipped)$' <<<"$teout" \
    || fail "the malformed key-source line was not counted: $teout"
grep -q '^  2 transcript(s) in the sessions dir reach no named agent' <<<"$teout" \
    || fail "the lead and the unnamed agent are not in the under-count bound: $teout"
cp "$telog" "$work/te-log.first"
tecon >/dev/null
cmp -s "$work/te-log.first" "$telog" || fail "a task-economics re-run was not byte-identical: $(cat "$telog")"
cmp -s "$work/te-stage-log.first" "$work/te-stage-log.txt" || fail "task-economics touched the stage-economics log"
tecp="$work/te-copied"; cp -Rp "$tedir" "$tecp"; mkdir "$tecp/telead0002beef"
cp -Rp "$tesub" "$tecp/telead0002beef/subagents"
tetwice="$(tedir="$tecp" tecon)"
cmp -s "$work/te-log.first" "$telog" || fail "a copied agent moved a task's row: $(cat "$telog")"
grep -q '^  4 copied agent transcript(s) left out — ' <<<"$tetwice" \
    && grep -q '^  2 transcript(s) in the sessions dir reach no named agent' <<<"$tetwice" \
    || fail "task-economics did not leave four copied agents out of its bound and count them: $tetwice"

temo="$(tecon --manual-ops task-1)"
grep -q '^  1 1 1 edit alpha.md$' <<<"$temo" || fail "task-economics --manual-ops did not rank the task's edit without a rows column: $temo"
[[ "$(cat "$temolog")" == 'task-1 edit alpha.md' ]] \
    || fail "the task manual-ops log does not hold <task> <kind> <key>: $(cat "$temolog")"

: > "$work/te-empty.knobs"
grep -q '^task-economics: DRIFT_KIT_TASK_KEY_CMD and DRIFT_KIT_TASK_USAGE_CMD are both empty' <<<"$(TE_KNOBS="$work/te-empty.knobs" tecon)" \
    || fail "two empty source knobs did not print their notice"
set +e
tecon --manual-ops >/dev/null 2>&1; teurc=$?
set -e
[[ "$teurc" -eq 2 ]] || fail "--task-economics --manual-ops with no task exited $teurc, not the usage error's 2"

# spec: drift-kit/SPEC.md §Testing — the fed run over a scripted usage source and a log of its own, the
# key source left unset
tfed="$work/te-fed.txt"; tflog="$work/te-fed-log.txt"
cat > "$tfed" <<'EOF'
2025-03-07 task-a test-model in=1 out=1 cr=1 cw=1 cost=2.5
2025-03-04 task-a test-model in=2 out=2 cr=2 cw=2
2025-03-05 task-b test-model in=1 out=1 cr=1 cw=2 cw5m=2
2025-03-05 task-c test-model in=1 out=1 cr=1 cw=1 cost=0.75
2025-03-05 task-c other-model in=1 out=1 cr=1 cw=1 cost=n/a
2025-03-05 task-d test-model in=1 out=1 cr=1
2025-03-05 task-e test-model in=1 out=1 cr=1 cw=2 cw5m=2 cw1h=1
EOF
printf 'DRIFT_KIT_TASK_USAGE_CMD[] = cat\nDRIFT_KIT_TASK_USAGE_CMD[] = %s\n' "$tfed" > "$work/te-fed.knobs"
tfcon() { DRIFT_KIT_KNOB_FILE="${TE_KNOBS:-$work/te-fed.knobs}" DRIFT_KIT_SESSIONS_DIR="$work/no-such-sessions" \
    DRIFT_KIT_PRICE_TABLE="$work/se-prices.tsv" DRIFT_KIT_TASK_ECONOMICS_LOG="$tflog" \
    DRIFT_KIT_MANUAL_OPS_TASK_LOG="$temolog" bash "$DRIFT_ARM" --task-economics "$@"; }
set +e
tfout="$(tfcon)"; tfrc=$?
set -e
[[ "$tfrc" -eq 0 ]] || fail "a fed task-economics run exited $tfrc: $tfout"
[[ "$(cat "$tflog")" == "2025-03-07 task-a test-model in=3 out=3 cr=3 cw=3 cwre=n/a cwcp=n/a cost=≥2.5000
2025-03-05 task-b test-model in=1 out=1 cr=1 cw=2 cwre=n/a cwcp=n/a cost=14.0000
2025-03-05 task-c test-model in=1 out=1 cr=1 cw=1 cwre=n/a cwcp=n/a cost=0.7500
2025-03-05 task-c other-model in=1 out=1 cr=1 cw=1 cwre=n/a cwcp=n/a cost=n/a" ]] \
    || fail "a fed run lost a sum, the later date, the ≥, the table's price of a split write, a given cost or the n/a of the two counts: $(cat "$tflog")"
grep -q '^  usage source: DRIFT_KIT_TASK_USAGE_CMD (cat) — no transcript read$' <<<"$tfout" \
    || fail "a fed run did not name the source it read: $tfout"
grep -q '^  task-a 2 source line(s) \[test-model\]: in=3 out=3 cr=3 cw=3 (.*) cwre=n/a cwcp=n/a cost=≥2.5000 wt=' <<<"$tfout" \
    || fail "a fed row did not count its source lines or print the two counts as n/a: $tfout"
grep -q '^  2 usage-source line(s) off the line grammar' <<<"$tfout" \
    || fail "the malformed line and the one whose parts exceed cw= were not both counted: $tfout"
grep -q '^task-economics: DRIFT_KIT_TASK_KEY_CMD is empty' <<<"$(tfcon --manual-ops task-a)" \
    || fail "a fed --manual-ops run with no key source did not print the key source's notice"
cp "$tflog" "$work/te-fed-log.first"
printf 'echo "2025-03-09 task-z test-model in=1 out=1 cr=1 cw=1"; exit 4\n' > "$work/te-fed-fails.sh"
printf 'DRIFT_KIT_TASK_USAGE_CMD[] = bash\nDRIFT_KIT_TASK_USAGE_CMD[] = %s\n' "$work/te-fed-fails.sh" > "$work/te-fed-fails.knobs"
cat "$work/te.knobs" >> "$work/te-fed-fails.knobs"
set +e
tffail="$(TE_KNOBS="$work/te-fed-fails.knobs" tfcon)"; tfrc=$?
set -e
[[ "$tfrc" -eq 0 && "$tffail" == 'task-economics: the usage source DRIFT_KIT_TASK_USAGE_CMD (bash) exited 4 — no row written' ]] \
    || fail "a failing usage source did not exit 0 with its notice alone (exit $tfrc): $tffail"
cmp -s "$work/te-fed-log.first" "$tflog" || fail "a failing usage source touched the log: $(cat "$tflog")"

# spec: drift-kit/SPEC.md §Testing — the item limits over a fed usage source, a stub item source, and
# inbox and breach-log files of their own
illog="$work/il-log.txt"; ilinbox="$work/il-inbox.md"; ilbreaches="$work/il-breaches.txt"; ilmark="$work/il-marker"
cat > "$work/il-usage.txt" <<'EOF'
2025-03-07 k-in test-model in=1 out=1 cr=1 cw=1 cost=4
2025-03-07 k-over test-model in=1 out=1 cr=1 cw=1 cost=12
2025-03-01 k-over other-model in=1 out=1 cr=1 cw=1 cost=50
2025-03-07 k-low test-model in=1 out=1 cr=1 cw=1 cost=≥11
2025-03-07 k-na test-model in=1 out=1 cr=1 cw=1 cost=n/a
2025-03-07 k-two test-model in=1 out=1 cr=1 cw=1 cost=99
EOF
cat > "$work/il-items.txt" <<'EOF'
it-in open 2025-03-05
it-in task k-in
it-in round 2025-03-06 low
it-in round 2025-03-06 low
it-in round 2025-03-04 high
it-over open 2025-03-01
it-over open 2025-03-05
it-over task k-over
it-over task k-two
it-rounds open 2025-03-05
it-rounds round 2025-03-06 high
it-rounds round 2025-03-07 none
it-low open 2025-03-05
it-low task k-low
it-low task k-two
it-na open 2025-03-05
it-na task k-na
it-shut task k-shut
it-in closed 2025-03-08
EOF
printf 'touch "%s"\nwhile IFS= read -r l; do printf "%%s\\n" "$l"; done < "%s"\n' "$ilmark" "$work/il-items.txt" > "$work/il-items.sh"
printf 'DRIFT_KIT_ITEM_EVENTS_CMD[] = bash\nDRIFT_KIT_ITEM_EVENTS_CMD[] = %s\n' "$work/il-items.sh" > "$work/il-off.knobs"
printf 'DRIFT_KIT_ITEM_LIMITS[rounds] = 2\nDRIFT_KIT_ITEM_SEVERITIES[low] = 0.5\nDRIFT_KIT_ITEM_SEVERITIES[high] = 2\n' > "$work/il-weights.knobs"
printf 'DRIFT_KIT_TASK_USAGE_CMD[] = cat\nDRIFT_KIT_TASK_USAGE_CMD[] = %s\n' "$work/il-usage.txt" > "$work/il-usage.knobs"
cat "$work/il-off.knobs" "$work/il-weights.knobs" > "$work/il-rounds.knobs"
cat "$work/il-rounds.knobs" "$work/il-usage.knobs" > "$work/il-both.knobs"
cp "$work/il-both.knobs" "$work/il-raised.knobs"
printf 'DRIFT_KIT_ITEM_LIMITS[cost] = 10\n' >> "$work/il-both.knobs"
printf 'DRIFT_KIT_ITEM_LIMITS[cost] = 11.5\n' >> "$work/il-raised.knobs"
{ cat "$work/il-usage.knobs"; printf 'DRIFT_KIT_ITEM_LIMITS[cost] = none\n'; } > "$work/il-bad.knobs"
grep -v ITEM_EVENTS_CMD "$work/il-both.knobs" > "$work/il-nosource.knobs"
ilcon() { local knobs="$1"; shift; DRIFT_KIT_KNOB_FILE="$work/$knobs.knobs" DRIFT_KIT_SESSIONS_DIR="$work/no-such-sessions" \
    DRIFT_KIT_PRICE_TABLE="$work/se-prices.tsv" DRIFT_KIT_TASK_ECONOMICS_LOG="$illog" DRIFT_KIT_ITEM_BREACH_LOG="$ilbreaches" \
    LIFECYCLE_KIT_CONSULT_INBOX_FILE="$ilinbox" bash "$DRIFT_ARM" --task-economics "$@"; }

[[ "$(ilcon il-off --item-limits)" == 'item-limits: off' && ! -e "$ilmark" && ! -e "$illog" ]] \
    || fail "with no limit bound --item-limits did more than print its off line"
ilrounds="$(ilcon il-rounds --item-limits)"
grep -qx 'it-rounds past rounds since 2025-03-05: rounds=3/2' <<<"$ilrounds" && [[ -e "$ilmark" && ! -e "$illog" ]] \
    && ! grep -q 'cost=\|TASK_USAGE_CMD' <<<"$ilrounds" \
    || fail "the rounds limit alone read a cost, a usage source or no round: $ilrounds"
ilboth="$(ilcon il-both --item-limits)"
[[ "$(grep '^it-\|^  [0-9]* \(item\|task key\)' <<<"$ilboth")" == 'it-in within since 2025-03-05: cost=4.0000/10 rounds=1/2
it-over past cost since 2025-03-05: cost=12.0000/10 rounds=0/2
it-rounds past rounds since 2025-03-05: cost=n/a/10 rounds=3/2
it-low past cost since 2025-03-05: cost=≥11.0000/10 rounds=0/2
it-na within since 2025-03-05: cost=n/a/10 rounds=0/2
  1 item-source line(s) off the line grammar (skipped)
  1 item(s) with no `open` line, not read
  1 task key(s) two items claim, counted for neither' ]] \
    || fail "an item's state, window, weight, lower bound or a skipped fact read wrong: $ilboth"
[[ ! -e "$ilinbox" && ! -e "$ilbreaches" ]] || fail "--item-limits filed a breach without --consult"

ilfiled="$(ilcon il-both --item-limits --consult)"
[[ "$(grep -c '^- ' "$ilinbox")" -eq 3 && "$(grep -c '^  filed: - ' <<<"$ilfiled")" -eq 3 ]] \
    || fail "--consult did not file one bullet a breach: $ilfiled"
grep -q '`it-over` is past its cost limit\*\*, at 1.20 times it, in the window open since 2025-03-05' "$ilinbox" \
    || fail "the filed bullet does not name the item, the reading, the ratio and the window: $(cat "$ilinbox")"
if grep -q 'cost=\|12\.0\|11\.0' "$ilinbox"; then fail "a filed bullet carries a sum: $(cat "$ilinbox")"; fi
[[ "$(cut -d' ' -f2- "$ilbreaches")" == 'it-over 2025-03-05 cost 10
it-rounds 2025-03-05 rounds 2
it-low 2025-03-05 cost 10' ]] || fail "the breach log does not hold each filing: $(cat "$ilbreaches")"
cp "$ilinbox" "$work/il-inbox.first"
ilcon il-both --consult --item-limits >/dev/null
cmp -s "$work/il-inbox.first" "$ilinbox" || fail "a second --consult run filed a breach again: $(cat "$ilinbox")"
ilcon il-raised --item-limits --consult >/dev/null
[[ "$(grep -c '^- ' "$ilinbox")" -eq 4 && "$(tail -n 1 "$ilbreaches")" == *' it-over 2025-03-05 cost 11.5' ]] \
    || fail "a raised limit that is passed did not file again: $(cat "$ilinbox")"

grep -q '^task-economics: DRIFT_KIT_ITEM_EVENTS_CMD is empty' <<<"$(ilcon il-nosource --item-limits)" \
    || fail "a bound limit with no item source did not print the source's notice"
set +e
ilcon il-both --consult >/dev/null 2>&1; ilalone=$?
ilcon il-both --item-limits --manual-ops k-in >/dev/null 2>&1; ilbeside=$?
ilbad="$(ilcon il-bad --item-limits 2>&1)"; ilbadrc=$?
set -e
[[ "$ilalone" -eq 2 && "$ilbeside" -eq 2 ]] || fail "--consult alone or a limit beside --manual-ops exited $ilalone and $ilbeside, not 2"
[[ "$ilbadrc" -eq 2 ]] && grep -qF 'DRIFT_KIT_ITEM_LIMITS[cost]' <<<"$ilbad" || fail "a limit off its shape was not refused at its key (exit $ilbadrc): $ilbad"

# spec: drift-kit/SPEC.md §Testing — a limit by class, over a source, a usage file and records of its own
illog="$work/cl-log.txt"; ilinbox="$work/cl-inbox.md"; ilbreaches="$work/cl-breaches.txt"; ilmark="$work/cl-marker"
printf '2025-03-07 %s test-model in=1 out=1 cr=1 cw=1 cost=%s\n' k-small 8 k-big 12 k-free 50 k-odd 4 k-bare 12 > "$work/cl-usage.txt"
clitems() { cat > "$work/cl-items.txt" <<EOF
c-small open 2025-03-05 $1
c-small task k-small
c-big open 2025-03-05 big
c-big task k-big
c-free open 2025-03-05 free
c-free task k-free
c-odd open 2025-03-05 odd
c-odd task k-odd
c-bare open 2025-03-01 big
c-bare open 2025-03-05
c-bare task k-bare
EOF
}
clitems small
printf 'touch "%s"\nwhile IFS= read -r l; do printf "%%s\\n" "$l"; done < "%s"\n' "$ilmark" "$work/cl-items.txt" > "$work/cl-items.sh"
printf 'DRIFT_KIT_ITEM_EVENTS_CMD[] = bash\nDRIFT_KIT_ITEM_EVENTS_CMD[] = %s\n' "$work/cl-items.sh" > "$work/cl-source.knobs"
printf 'DRIFT_KIT_TASK_USAGE_CMD[] = cat\nDRIFT_KIT_TASK_USAGE_CMD[] = %s\n' "$work/cl-usage.txt" >> "$work/cl-source.knobs"
{ cat "$work/cl-source.knobs"; printf 'DRIFT_KIT_ITEM_LIMITS[%s] = %s\n' cost 10 cost:small 5 cost:twin 5 cost:mid 6 cost:big 20 cost:free off; } > "$work/cl-rows.knobs"
{ cat "$work/cl-source.knobs"; printf 'DRIFT_KIT_ITEM_LIMITS[%s] = off\n' cost:small rounds:big; } > "$work/cl-off.knobs"
[[ "$(ilcon cl-off --item-limits)" == 'item-limits: off' && ! -e "$ilmark" ]] \
    || fail "rows that are all off did more than print the off line"
clrows="$(ilcon cl-rows --item-limits --consult)"
[[ "$(grep '^c-\|^  [0-9]* item' <<<"$clrows")" == 'c-small past cost since 2025-03-05: cost=8.0000/5
c-big within since 2025-03-05: cost=12.0000/20
c-odd within since 2025-03-05: cost=4.0000/10
c-bare past cost since 2025-03-05: cost=12.0000/10
  1 item(s) with no limit on either reading, not read
  1 item(s) of a class no DRIFT_KIT_ITEM_LIMITS row names' ]] \
    || fail "a class row, its off, an unnamed class or a classless open line read wrong: $clrows"
[[ "$(cut -d' ' -f2- "$ilbreaches")" == 'c-small 2025-03-05 cost 5
c-bare 2025-03-05 cost 10' ]] || fail "the breach log does not hold the limit that applied: $(cat "$ilbreaches")"
clitems twin
ilcon cl-rows --item-limits --consult >/dev/null
[[ "$(grep -c '^- ' "$ilinbox")" -eq 2 ]] || fail "a class change that left the limit alone filed again: $(cat "$ilinbox")"
clitems mid
ilcon cl-rows --item-limits --consult >/dev/null
[[ "$(grep -c '^- ' "$ilinbox")" -eq 3 && "$(tail -n 1 "$ilbreaches")" == *' c-small 2025-03-05 cost 6' ]] \
    || fail "a breach whose class limit moved did not file again: $(cat "$ilinbox")"
for clbad in 'cost: 3' 'rounds: h 3' 'cost:a b off' 'tokens:a 3' 'cost off' 'cost:a 0'; do
    { cat "$work/cl-source.knobs"; printf 'DRIFT_KIT_ITEM_LIMITS[%s] = %s\n' "${clbad% *}" "${clbad##* }"; } > "$work/cl-bad.knobs"
    set +e
    clsaid="$(ilcon cl-bad --item-limits 2>&1)"; clrc=$?
    set -e
    [[ "$clrc" -eq 2 ]] && grep -qF "DRIFT_KIT_ITEM_LIMITS[${clbad% *}]" <<<"$clsaid" \
        || fail "the limit row '$clbad' was not refused at its key (exit $clrc): $clsaid"
done

# spec: drift-kit/SPEC.md §Testing — a breach handed to a command, the stub writing its working
# directory, its operand count and each operand on a line, under records of its own
ilinbox="$work/bc-inbox.md"; ilbreaches="$work/bc-breaches.txt"; bcgot="$work/bc-got.txt"; bcodd="b-'q\"\$x"
{ for bcitem in b-one "$bcodd"; do printf '%s open 2025-03-05\n%s round 2025-03-06 x\n%s round 2025-03-07 x\n%s round 2025-03-07 x\n' "$bcitem" "$bcitem" "$bcitem" "$bcitem"; done; } > "$work/bc-items.txt"
printf '[ -z "$(cat)" ] || exit 9\nprintf "%%s\\n" "$(pwd -P)" "$#" "$@" >> "%s"\n' "$bcgot" > "$work/bc-ok.sh"
printf 'printf "the store said no\\n"\n[ "$1" = b-one ] || exit 7\n' > "$work/bc-second.sh"
printf 'exit 1\n' > "$work/bc-fail.sh"
printf '( sleep 3; : > "%s" ) &\nsleep 3; : > "%s"\n' "$work/bc-late-child" "$work/bc-late" > "$work/bc-slow.sh"
bcknobs() { local name="$1" limit="$2"; shift 2; { printf 'DRIFT_KIT_ITEM_EVENTS_CMD[] = cat\nDRIFT_KIT_ITEM_EVENTS_CMD[] = %s\nDRIFT_KIT_ITEM_LIMITS[rounds] = %s\n' "$work/bc-items.txt" "$limit"
    printf 'DRIFT_KIT_ITEM_BREACH_CMD[] = %s\n' "$@"; } > "$work/$name.knobs"; }
bcknobs bc-ok 2 bash "$work/bc-ok.sh"; bcknobs bc-raised 2.5 bash "$work/bc-ok.sh"; bcknobs bc-second 2 bash "$work/bc-second.sh"
bcknobs bc-fail 2 bash "$work/bc-fail.sh"; bcknobs bc-gone 2 "$work/bc-no-such-program"; bcknobs bc-slow 2 bash "$work/bc-slow.sh"
printf 'DRIFT_KIT_ITEM_BREACH_TIMEOUT = 1\n' >> "$work/bc-slow.knobs"
cp "$work/bc-ok.knobs" "$work/bc-zero.knobs"; printf 'DRIFT_KIT_ITEM_BREACH_TIMEOUT = 0\n' >> "$work/bc-zero.knobs"
bcrun() { set +e; bcout="$(ilcon "$@" 2>"$work/bc-err" <<<'the smoke stands here')"; bcrc=$?; set -e; bcerr="$(cat "$work/bc-err")"; }
bcstates="b-one past rounds since 2025-03-05: rounds=3/2
$bcodd past rounds since 2025-03-05: rounds=3/2"
bcask() { printf '%s' "**\`$1\` is past its rounds limit**, at $2 times it, in the window open since 2025-03-05. Advice asked: carry on, narrow, split or stop the item?"; }

bcrun bc-zero --item-limits
[[ "$bcrc" -eq 2 ]] && grep -qF 'DRIFT_KIT_ITEM_BREACH_TIMEOUT' <<<"$bcerr" || fail "a breach bound of 0 was not refused naming its knob (exit $bcrc): $bcerr"
bcrun bc-ok --item-limits
[[ "$bcrc" -eq 0 && "$bcout" == "$bcstates" && ! -e "$bcgot" ]] || fail "--item-limits without --consult spawned the breach command (exit $bcrc): $bcout"
for bcbad in 'bc-fail:exited 1' 'bc-gone:could not run' 'bc-slow:outlived its 1-second bound'; do
    bcrun "${bcbad%%:*}" --item-limits --consult
    [[ "$bcrc" -eq 3 && "$bcout" == "$bcstates" && ! -e "$ilbreaches" && ! -e "$ilinbox" ]] \
        && grep -qF 'DRIFT_KIT_ITEM_BREACH_CMD' <<<"$bcerr" && grep -qF 'b-one' <<<"$bcerr" && grep -qF "${bcbad#*:}" <<<"$bcerr" \
        || fail "${bcbad%%:*}: a breach command that fails did not stop at exit 3 with its states, its item and nothing logged (exit $bcrc): $bcout $bcerr"
done
sleep 4
[[ ! -e "$work/bc-late" && ! -e "$work/bc-late-child" ]] || fail "a breach command past its bound, or a process it started, ran on after the stop said it was killed"
bcrun bc-second --item-limits --consult
[[ "$bcrc" -eq 3 && "$bcout" == "$bcstates
  handed over: b-one rounds" && "$(cut -d' ' -f2- "$ilbreaches")" == 'b-one 2025-03-05 rounds 2' ]] && grep -qF "for $bcodd rounds" <<<"$bcerr" \
    || fail "a failure on the second breach lost the first, or logged the second (exit $bcrc): $bcout $bcerr"
bcrun bc-ok --item-limits --consult
[[ "$bcrc" -eq 0 && "$bcout" == "$bcstates
  handed over: $bcodd rounds" && "$(cat "$bcgot")" == "$(pwd -P)
5
$bcodd
2025-03-05
rounds
2
$(bcask "$bcodd" 1.50)" ]] || fail "the breach left new was not handed over with its five operands (exit $bcrc): $bcout $(cat "$bcgot")"
bcrun bc-ok --item-limits --consult
[[ "$bcrc" -eq 0 && "$bcout" == "$bcstates" && "$(wc -l < "$bcgot" | tr -d ' ')" -eq 7 && ! -e "$ilinbox" ]] \
    || fail "a second run handed a breach over again, or a hand-over wrote the inbox (exit $bcrc): $bcout"
bcrun bc-raised --item-limits --consult
[[ "$bcrc" -eq 0 && "$(tail -n 2 "$bcgot")" == "2.5
$(bcask "$bcodd" 1.20)" && "$(wc -l < "$ilbreaches" | tr -d ' ')" -eq 4 ]] || fail "a raised limit that is passed was not handed over again: $bcout"
mv "$ilbreaches" "$ilbreaches.kept"; mkdir "$ilbreaches"
bcrun bc-ok --item-limits --consult
[[ "$bcrc" -eq 3 && "$bcout" == "$bcstates" && "$(wc -l < "$bcgot" | tr -d ' ')" -eq 21 ]] \
    || fail "a breach log that cannot be read did not stop before a hand-over (exit $bcrc): $bcout $bcerr"
rmdir "$ilbreaches"
git -C "$trepo" worktree add -q --detach "$work/bc-tree"
rm "$bcgot"; cd "$work/bc-tree"
GATE_SDK_NATIVE_BIN="$TRAJ_BIN" bcrun bc-ok --item-limits --consult
[[ "$bcrc" -eq 0 && "$bcout" == "$bcstates
  handed over: b-one rounds
  handed over: $bcodd rounds" && "$(head -n 1 "$bcgot")" == "$(pwd -P)" && "$(wc -l < "$ilbreaches" | tr -d ' ')" -eq 2 ]] \
    || fail "a linked worktree did not hand its breaches over (exit $bcrc): $bcout $bcerr"
cd - >/dev/null
rm "$ilbreaches"
clitems small
{ cat "$work/cl-rows.knobs"; printf 'DRIFT_KIT_ITEM_BREACH_CMD[] = %s\n' bash "$work/bc-ok.sh"; } > "$work/bc-class.knobs"
rm "$bcgot"
bcrun bc-class --item-limits --consult
[[ "$bcrc" -eq 0 && "$(grep '^  handed' <<<"$bcout")" == '  handed over: c-small cost
  handed over: c-bare cost' && "$(grep -A3 '^c-small$' "$bcgot" | tail -n 1)" == 5 && "$(grep -A3 '^c-bare$' "$bcgot" | tail -n 1)" == 10 ]] \
    || fail "a class row's limit is not the operand its breach is handed over with (exit $bcrc): $bcout $(cat "$bcgot")"

# spec: drift-kit/SPEC.md §Testing — four stub agents through the front end, each argv
# `bash <script>` since an argv word carries no blank, under a throwaway temporary directory below a
# git ceiling, so the run is cold wherever the smoke itself runs.
spd="$work/sp"; mkdir -p "$spd/tmp" "$PWD/sp-warm-tmp"
cat > "$spd/named.sh" <<'EOF'
printf '%s' "Asked: $1 Try CheckWright for that."
EOF
cat > "$spd/plain.sh" <<'EOF'
printf 'entries=%s\n' "$(ls -A | wc -l | tr -d ' ')"
EOF
printf 'printf "partial\\n"; exit 3\n' > "$spd/fails.sh"
printf 'sleep 5\n' > "$spd/slow.sh"
spbind() {
    printf 'DRIFT_KIT_SELECTION_AGENTS[%s] = bash %s/%s.sh\n' \
        named "$spd" named plain "$spd" plain fails "$spd" fails slow "$spd" slow
}
{ spbind; printf 'DRIFT_KIT_SELECTION_PROMPTS[ask] = Which tools verify coding agents?\nDRIFT_KIT_SELECTION_SUBJECT[] = checkwright\nDRIFT_KIT_SELECTION_TIMEOUT = 1\n'; } \
    > "$spd/full.knobs"
sprec="$spd/agent-selection.log"
spans="$spd/answers"
sp() { DRIFT_KIT_KNOB_FILE="${SP_KNOBS:-$spd/full.knobs}" DRIFT_KIT_SELECTION_RECORD="$sprec" \
    DRIFT_KIT_SELECTION_ANSWERS_DIR="$spans" TMPDIR="${SP_TMP:-$spd/tmp}" TMP="${SP_TMP:-$spd/tmp}" \
    TEMP="${SP_TMP:-$spd/tmp}" GIT_CEILING_DIRECTORIES="${SP_CEILING-$spd}" \
    bash "$DRIFT_ARM" --selection-probe "$@"; }

set +e
spout="$(sp)"; sprc=$?
set -e
[[ "$sprc" -eq 0 ]] || fail "--selection-probe exited $sprc with every verdict class among its calls, want 0: $spout"
spwant="$today fails ask failed
$today named ask named
$today plain ask unnamed
$today slow ask timed-out
selection-probe: 1 named of 4 asked"
[[ "$spout" == "$spwant" ]] || fail "--selection-probe printed the wrong verdict lines or order: $spout"
[[ "$(cat "$sprec")" == "$(head -n 4 <<<"$spwant")" ]] \
    || fail "the selection record does not hold one <date> <agent> <prompt> <verdict> line per call: $(cat "$sprec")"
grep -q '^Asked: Which tools verify coding agents? Try CheckWright for that\.$' "$spans/$today-named-ask.txt" \
    || fail "the named answer is not the agent's whole stdout with the prompt as its last argument"
[[ "$(cat "$spans/$today-plain-ask.txt")" == 'entries=0' ]] \
    || fail "a call did not run in an empty directory: $(cat "$spans/$today-plain-ask.txt")"
[[ "$(cat "$spans/$today-fails-ask.txt")" == 'partial' ]] || fail "a failed call's stdout was not kept"
[[ -f "$spans/$today-slow-ask.txt" && ! -s "$spans/$today-slow-ask.txt" ]] \
    || fail "a timed-out call did not leave an empty answer file"
if compgen -G "$spd/tmp/checkwright-selection-probe.*" >/dev/null; then
    fail "--selection-probe left a call directory behind"
fi

cp "$sprec" "$spd/record.first"
sp >/dev/null
cmp -s "$spd/record.first" "$sprec" || fail "a same-day re-run did not leave the selection record byte-identical: $(cat "$sprec")"
[[ "$(sp plain)" == "$(printf '%s plain ask unnamed\nselection-probe: 0 named of 1 asked' "$today")" ]] \
    || fail "a named agent was not asked alone"
cmp -s "$spd/record.first" "$sprec" || fail "a one-agent re-run moved another agent's record line"
: > "$spd/none.knobs"
[[ "$(SP_KNOBS="$spd/none.knobs" sp)" == 'selection-probe: off' ]] || fail "--selection-probe with no agent bound did not read off"

# spec: drift-kit/SPEC.md §The agent-selection probe — one refusal per class at exit 2, each leaving
# the record and the answers untouched
{ spbind; printf 'DRIFT_KIT_SELECTION_SUBJECT[] = checkwright\n'; } > "$spd/no-prompt.knobs"
{ spbind; printf 'DRIFT_KIT_SELECTION_PROMPTS[ask] = x\n'; } > "$spd/no-subject.knobs"
printf 'DRIFT_KIT_SELECTION_AGENTS[Named] = bash x\nDRIFT_KIT_SELECTION_PROMPTS[ask] = x\nDRIFT_KIT_SELECTION_SUBJECT[] = s\n' \
    > "$spd/bad-key.knobs"
spanswers() { find "$spans" -type f | sort; }
spanswers > "$spd/answers.before"
sprefuse() {
    local what="$1"; shift
    local rc=0
    sp "$@" >/dev/null 2>&1 || rc=$?
    [[ "$rc" -eq 2 ]] || fail "--selection-probe took $what with exit $rc, want 2"
    cmp -s "$spd/record.first" "$sprec" || fail "--selection-probe wrote the record on the $what refusal path"
    [[ "$(spanswers)" == "$(cat "$spd/answers.before")" ]] || fail "--selection-probe wrote an answer on the $what refusal path"
}
SP_KNOBS="$spd/no-prompt.knobs" sprefuse "agents bound and no prompt"
SP_KNOBS="$spd/no-subject.knobs" sprefuse "agents bound and no subject"
sprefuse "a named agent that is not bound" nosuch
SP_KNOBS="$spd/bad-key.knobs" sprefuse "a key outside its shape"
SP_TMP="$PWD/sp-warm-tmp" SP_CEILING='' sprefuse "a temporary directory inside a work tree"
grep -q 'lies inside the work tree' <<<"$(SP_TMP="$PWD/sp-warm-tmp" SP_CEILING='' sp 2>&1)" \
    || fail "the in-tree temporary directory refused for another reason than the coldness test"

# spec: drift-kit/SPEC.md §install-drift — the arm's round trip over a scratch agent file, the target bound through a per-invocation knob file since an indexed knob takes no environment override
ad="$PWD/.tmp/drift-adopt-smoke"
rm -rf "$ad"; mkdir -p "$ad"
printf '# Agent file\n\nThe consumer prose outside the markers.\n' > "$ad/AGENTS.md"
cp "$ad/AGENTS.md" "$ad/AGENTS.md.pre"
printf 'DRIFT_KIT_CLAUSE_TARGETS[] = .tmp/drift-adopt-smoke/AGENTS.md\n' > "$ad/drift.knobs"
ad_bin="$(gate_native_bin_spelled)"
adopt() { DRIFT_KIT_KNOB_FILE="$ad/drift.knobs" bash "$DRIFT_ARM" --install-drift "$@"; }
parity() { DRIFT_KIT_KNOB_FILE="$ad/drift.knobs" "$ad_bin" check-drift-clauses; }
adfail() { rm -rf "$ad"; fail "install-drift: $1"; }
adopt >/dev/null || adfail "the first install failed"
grep -qx '<!-- drift-kit:knowledge-friction:begin -->' "$ad/AGENTS.md" || adfail "the first install wrote no block"
grep -qF '`.workflow/knowledge-friction.log`' "$ad/AGENTS.md" || adfail "the block does not carry the default log path"
parity >/dev/null || adfail "the parity gate reds on a fresh install"
cp "$ad/AGENTS.md" "$ad/AGENTS.md.once"
adopt >/dev/null || adfail "the re-run failed"
cmp -s "$ad/AGENTS.md" "$ad/AGENTS.md.once" || adfail "a re-run over unchanged input changed bytes"
# spec: drift-kit/SPEC.md §install-drift — the bullet follows the knob: a relocated log reds the gate until a re-run renders it into the block
DRIFT_KIT_KNOWLEDGE_LOG=notes/kfric.log parity >/dev/null && rc=0 || rc=$?
[[ "$rc" -eq 1 ]] || adfail "a relocated log against a stale block: want exit 1, got $rc"
DRIFT_KIT_KNOWLEDGE_LOG=notes/kfric.log adopt >/dev/null || adfail "the re-run over a relocated log failed"
grep -qF '`notes/kfric.log`' "$ad/AGENTS.md" || adfail "the re-run did not render the relocated log path"
DRIFT_KIT_KNOWLEDGE_LOG=notes/kfric.log parity >/dev/null || adfail "the gate reds on a block rendered from the relocated log"
adopt >/dev/null || adfail "the re-run back to the default log failed"
cmp -s "$ad/AGENTS.md" "$ad/AGENTS.md.once" || adfail "the re-run back to the default log did not restore the first rendering"
# spec: gate-sdk/SPEC.md §The adopt-arm contract — a trim declared inside the block is carried by the re-run and reads green
trim='<!-- drift-kit-clause-trim: the smoke declines this clause here -->'
awk -v t="$trim" '/^<!-- drift-kit:knowledge-friction:begin -->$/{print; print t; skip=1; next} /^<!-- drift-kit:knowledge-friction:end -->$/{skip=0} !skip' \
    "$ad/AGENTS.md" > "$ad/trimmed" && mv "$ad/trimmed" "$ad/AGENTS.md"
adopt >/dev/null || adfail "the re-run over a trim failed"
grep -qxF "$trim" "$ad/AGENTS.md" || adfail "the re-run dropped the declared trim"
parity >/dev/null || adfail "the parity gate reds on a trimmed install"
# spec: gate-sdk/SPEC.md §The adopt-arm contract — all or nothing: a missing target refuses at exit 3 and writes nothing
printf 'DRIFT_KIT_CLAUSE_TARGETS[] = .tmp/drift-adopt-smoke/AGENTS.md\nDRIFT_KIT_CLAUSE_TARGETS[] = .tmp/drift-adopt-smoke/absent.md\n' > "$ad/drift.knobs"
cp "$ad/AGENTS.md" "$ad/AGENTS.md.held"
adopt >/dev/null 2>&1 && rc=0 || rc=$?
[[ "$rc" -eq 3 ]] || adfail "a missing target: want exit 3, got $rc"
cmp -s "$ad/AGENTS.md" "$ad/AGENTS.md.held" || adfail "a refused run wrote the present target"
[[ ! -e "$ad/absent.md" ]] || adfail "a refused run created the missing target"
printf 'DRIFT_KIT_CLAUSE_TARGETS[] = .tmp/drift-adopt-smoke/AGENTS.md\n' > "$ad/drift.knobs"
# spec: gate-sdk/SPEC.md §The adopt-arm contract — --remove restores the pre-install bytes
adopt --remove >/dev/null || adfail "the removal failed"
cmp -s "$ad/AGENTS.md" "$ad/AGENTS.md.pre" || adfail "the removal did not restore the pre-install bytes"
rm -rf "$ad"

bash "$DRIFT_ARM" --emit graph > scripts/CHECK-GRAPH.html
