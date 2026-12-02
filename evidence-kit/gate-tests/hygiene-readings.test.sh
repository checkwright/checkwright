#!/usr/bin/env bash
# spec: evidence-kit/SPEC.md §bin/run-validate.sh — the time budget reads each scenario of the first run over it and a run carrying no time; the flake reading re-runs the suite and names each scenario whose status differs, never clearing the first run's verdict; the readings print under report and exit 1 under fail, and a malformed hygiene knob refuses at exit 2 before any suite runs.
#
# Run by the --run-gate-tests arm (any <tests-dir>/*.test.sh; must exit 0).
set -uo pipefail
source "$(dirname "${BASH_SOURCE[0]}")/../../gate-sdk/lib/test-hermetic.sh"

DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"   # evidence-kit/
FE="$(cd "$DIR/../gate-sdk/bin" && pwd)/run-gates.sh"

fails=0
tmp="$(mktemp -d)"
trap 'rm -rf "$tmp"' EXIT

# mk_tree <dir> <first-wobble> <knob-line>... — one suite, alpha, whose script prints parsed-form
# lines; a counter file makes `wobble` alternate run by run, starting at <first-wobble>, and the
# consumer parser reads the log back unchanged
mk_tree() {
    local d="$1" first="$2"; shift 2
    rm -rf "$d"; mkdir -p "$d/.workflow" "$d/scripts" "$d/.tmp"
    printf '# baseline\nalpha steady pass\nalpha quick pass\nalpha wobble pass\n' >"$d/.workflow/validate-baseline.txt"
    printf '# contract: evidence-manifest v2\n' >"$d/.workflow/validate-evidence.txt"
    local other=pass; [[ "$first" == pass ]] && other=fail
    cat >"$d/scripts/suite.sh" <<EOF
#!/usr/bin/env bash
n=\$(( \$(cat .tmp/count 2>/dev/null || echo 0) + 1 )); echo "\$n" >.tmp/count
printf 'steady pass time=2.5\nquick pass time=0.1\n'
if (( n % 2 )); then echo "wobble $first time=0.2"; else echo "wobble $other time=0.2"; fi
EOF
    printf '#!/usr/bin/env bash\nwhile read -r line; do printf "%%s\\n" "$line"; done <"$1"\n' >"$d/scripts/timed.sh"
    printf '#!/usr/bin/env bash\nwhile read -r s st _; do printf "%%s %%s\\n" "$s" "$st"; done <"$1"\n' >"$d/scripts/untimed.sh"
    {
        printf '%s\n' \
            "EVIDENCE_KIT_SUITES[] = alpha" \
            "EVIDENCE_KIT_RUN_ID = hyg-test" \
            "EVIDENCE_KIT_RUN_alpha = bash scripts/suite.sh" \
            "EVIDENCE_KIT_PARSER = bash scripts/timed.sh"
        printf '%s\n' "$@"
    } >"$d/scripts/evidence-config.knobs"
    ( cd "$d" && git init -q . && git -c user.name=t -c user.email=t@t commit -q --allow-empty -m base ) >/dev/null 2>&1
}
_rv() { ( cd "$1" && EVIDENCE_KIT_KNOB_FILE=scripts/evidence-config.knobs bash "$FE" --run-validate 2>&1 ); }
manifest_lines() { grep -v '^#' "$1/.workflow/validate-evidence.txt"; }

# A — report: the over-budget scenario alone is read, the wobble reads flaky across the three runs,
#     each re-run's log and parse sit beside the suite's, the manifest carries only the suite line,
#     and the exit is the diff's (0).
mk_tree "$tmp/a" pass "EVIDENCE_KIT_TIME_BUDGET_alpha = 1" "EVIDENCE_KIT_FLAKE_RUNS_alpha = 2"
out="$(_rv "$tmp/a")"; rc=$?
if [[ "$rc" -ne 0 ]]; then
    echo "  FAIL: hygiene readings under report must leave the exit at 0 (rc=$rc): $out"; fails=$((fails + 1))
fi
if ! grep -qx 'run-validate: alpha steady over budget: 2.5s > 1s' <<<"$out" || grep -q 'quick over budget' <<<"$out"; then
    echo "  FAIL: the budget must read the scenario over it and only that one: $out"; fails=$((fails + 1))
fi
if ! grep -qx 'run-validate: alpha wobble flaky: pass,fail,pass' <<<"$out" || grep -q 'steady flaky' <<<"$out"; then
    echo "  FAIL: the flake reading must name the scenario whose status differs, in run order: $out"; fails=$((fails + 1))
fi
if [[ "$(cat "$tmp/a/.tmp/count" 2>/dev/null)" != 3 ]] \
    || [[ ! -e "$tmp/a/.tmp/validate-alpha.rerun-2.log" ]] \
    || ! grep -q '^wobble fail' "$tmp/a/.tmp/validate-alpha.rerun-1.parsed" 2>/dev/null; then
    echo "  FAIL: two re-runs must follow the suite's run, each log and parse beside the suite's"; fails=$((fails + 1))
fi
if [[ "$(manifest_lines "$tmp/a" | wc -l)" -ne 1 ]] || ! manifest_lines "$tmp/a" | grep -q 'verdict=clean' \
    || manifest_lines "$tmp/a" | grep -q -e flaky -e budget; then
    echo "  FAIL: the readings must write no manifest line or field: $(manifest_lines "$tmp/a")"; fails=$((fails + 1))
fi

# B — fail: the same readings exit 1, and the suite's line is still written clean.
mk_tree "$tmp/b" pass "EVIDENCE_KIT_TIME_BUDGET_alpha = 1" "EVIDENCE_KIT_FLAKE_RUNS_alpha = 2" \
    "EVIDENCE_KIT_HYGIENE_ACTION = fail"
out="$(_rv "$tmp/b")"; rc=$?
if [[ "$rc" -ne 1 ]] || ! grep -q 'wobble flaky' <<<"$out" || ! manifest_lines "$tmp/b" | grep -q 'verdict=clean'; then
    echo "  FAIL: hygiene readings under fail must exit 1 beside a clean suite line (rc=$rc): $out"; fails=$((fails + 1))
fi

# C — a budget over a parser that emits no time reads no timing, never a silent pass, and exits 1 under fail.
mk_tree "$tmp/c" pass "EVIDENCE_KIT_PARSER_alpha = bash scripts/untimed.sh" "EVIDENCE_KIT_TIME_BUDGET_alpha = 1" \
    "EVIDENCE_KIT_HYGIENE_ACTION = fail"
out="$(_rv "$tmp/c")"; rc=$?
if [[ "$rc" -ne 1 ]] || ! grep -qx 'run-validate: alpha no timing under EVIDENCE_KIT_TIME_BUDGET_alpha' <<<"$out"; then
    echo "  FAIL: a budget over an untimed parse must read no timing (rc=$rc): $out"; fails=$((fails + 1))
fi

# D — a first run that fails is the verdict: the passing re-run reads flaky and clears nothing.
mk_tree "$tmp/d" fail "EVIDENCE_KIT_FLAKE_RUNS_alpha = 1"
out="$(_rv "$tmp/d")"; rc=$?
if [[ "$rc" -ne 1 ]] || ! grep -qx 'run-validate: alpha wobble flaky: fail,pass' <<<"$out" \
    || manifest_lines "$tmp/d" | grep -q 'verdict=clean'; then
    echo "  FAIL: a passing re-run must never clear the first run's red (rc=$rc): $out"; fails=$((fails + 1))
fi

# E — each malformed hygiene knob refuses at exit 2 naming itself, and no suite runs.
for bad in "EVIDENCE_KIT_TIME_BUDGET_alpha = 0|want a positive decimal" \
    "EVIDENCE_KIT_FLAKE_RUNS_alpha = 1.5|want a positive integer" \
    "EVIDENCE_KIT_HYGIENE_ACTION = off|want report or fail" \
    "EVIDENCE_KIT_TIME_BUDGET_alpah = 3|which EVIDENCE_KIT_SUITES does not"; do
    mk_tree "$tmp/e" pass "${bad%%|*}"
    out="$(_rv "$tmp/e")"; rc=$?
    if [[ "$rc" -ne 2 ]] || [[ "$out" != *"${bad#*|}"* ]] || [[ -e "$tmp/e/.tmp/count" ]]; then
        echo "  FAIL: '${bad%%|*}' must refuse at exit 2 before any suite runs (rc=$rc): $out"; fails=$((fails + 1))
    fi
done

if [[ "$fails" -gt 0 ]]; then
    echo "hygiene-readings.test: $fails assertion(s) failed"
    exit 1
fi
echo "hygiene-readings.test: ok (over-budget and no-timing readings; flaky in run order with re-run logs beside the suite's; first run's verdict kept; exit 0 under report, 1 under fail; malformed knobs refused at exit 2 before any run)"
exit 0
