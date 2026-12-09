#!/usr/bin/env bash
# Behavioral test of the library's per-suite parser dispatch and its absent-from-baseline triple,
# neither of which any gate fixture pair can hold: both are adapters, not gates.
#
# spec: evidence-kit/SPEC.md §The evidence adapters — the adapters are compiled, so this suite drives
# them through the front end's `--diff-baseline` arm.
#
# Every scenario is read out of `--diff-baseline`'s FINDINGS rather than out of the parsed lines,
# which is what a caller can observe: a baseline row is the probe, and a scenario the parser failed
# to produce reds as an absent one.
#
# Run by the --run-gate-tests arm (any <tests-dir>/*.test.sh; must exit 0).
set -uo pipefail
source "$(dirname "${BASH_SOURCE[0]}")/../../gate-sdk/lib/test-hermetic.sh"

DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"   # evidence-kit/
FE="$(cd "$DIR/../gate-sdk/bin" && pwd)/run-gates.sh"

fails=0
tmp="$(mktemp -d)"
trap 'rm -rf "$tmp"' EXIT
mkdir -p "$tmp/empty" "$tmp/scratch"
: >"$tmp/log"

# The hermetic preamble pins every kit's config at an empty file; the empty gates dir keeps a
# consumer config off the lookup path too, and every knob below is the fixture's own.
_diff() {   # $1 = baseline file, $2.. = argv groups; extra knobs come from the caller's env
    env -u EVIDENCE_KIT_KNOB_FILE \
        GATE_SDK_GATES_DIR="$tmp/empty" \
        EVIDENCE_KIT_BASELINE_FILE="$1" \
        EVIDENCE_KIT_SKIP_FILE="$tmp/no-skips.txt" \
        EVIDENCE_KIT_TMP_DIR="$tmp/scratch" \
        bash "$FE" --diff-baseline "${@:2}" 2>&1
    printf 'rc=%s\n' "$?"
}

# A/B — an unset suite falls through to the global knob while an override wins for its own suite,
#       and the dispatch reaches the parser: `gates` runs the consumer command, `other` keeps the
#       built-in exit-code adapter. The baseline names the scenario ONLY the override can produce,
#       so a resolution that fell through would red it as absent instead of staying silent.
printf '#!/usr/bin/env bash\nprintf "from-override pass\\n"\n' >"$tmp/stub.sh"
printf '# fixture\ngates from-override pass\nother other pass\n' >"$tmp/ab.txt"
out="$(EVIDENCE_KIT_PARSER=exit-code EVIDENCE_KIT_PARSER_gates="bash $tmp/stub.sh" \
    _diff "$tmp/ab.txt" gates "$tmp/log" 0 other "$tmp/log" 1)"
if ! grep -qx 'new-failure other other' <<<"$out" \
    || grep -q 'new-failure gates' <<<"$out" \
    || ! grep -qx 'rc=1' <<<"$out"; then
    echo "  FAIL: per-suite parser dispatch wrong — the override must own 'gates' while 'other' keeps the global exit-code adapter: $out"; fails=$((fails + 1))
fi

# C/D/E — the absent-from-baseline triple. The baseline carries a row for a different scenario, so
#       'newcomer' is absent from it in every case and only its observed status decides.
printf '# fixture\ns known pass\n' >"$tmp/base.txt"
_absent() {
    printf '#!/usr/bin/env bash\nprintf "known pass\\nnewcomer %s\\n"\n' "$1" >"$tmp/triple.sh"
    EVIDENCE_KIT_PARSER=exit-code EVIDENCE_KIT_PARSER_s="bash $tmp/triple.sh" \
        _diff "$tmp/base.txt" s "$tmp/log" 0
}

# C — an observed failure absent from the baseline is a new failure (the §Baseline manifest
#     fail-closed sentence the diff converges on).
out="$(_absent fail)"
if ! grep -qx 'new-failure s newcomer' <<<"$out" || ! grep -qx 'rc=1' <<<"$out"; then
    echo "  FAIL: observed fail absent from the baseline is not a new-failure: $out"; fails=$((fails + 1))
fi

# D — an observed pass absent from the baseline is the SPEC's stated classification cost: no
#     finding, no red.
out="$(_absent pass)"
if grep -q '^new-failure' <<<"$out" || ! grep -qx 'rc=0' <<<"$out"; then
    echo "  FAIL: observed pass absent from the baseline must be silent (classification cost, not a red): $out"; fails=$((fails + 1))
fi

# E — the ruled edge. The rule is 'fail', never non-pass: an ignored test is a non-verdict with no
#     spec sentence to converge on, so an absent 'ignore' is silent. Widening to non-pass would red
#     a libtest consumer's new #[ignore] under a debt-convergence banner. 'non-pass' is the
#     intuitive misreading and was the amendment's own first wording, so the edge is pinned here.
out="$(_absent ignore)"
if grep -q '^new-failure' <<<"$out" || ! grep -qx 'rc=0' <<<"$out"; then
    echo "  FAIL: observed ignore absent from the baseline must stay silent — the rule is 'fail', not non-pass: $out"; fails=$((fails + 1))
fi

# F — a parsed line carrying `time=` diffs as one without it: the scenario is the first field, so a
#     timed pass stays silent and a timed fail reds under its bare name.
printf '#!/usr/bin/env bash\nprintf "known pass time=1.5\\nlate fail time=0.25\\n"\n' >"$tmp/timed.sh"
printf '# fixture\ns known pass\ns late pass\n' >"$tmp/timed.txt"
out="$(EVIDENCE_KIT_PARSER=exit-code EVIDENCE_KIT_PARSER_s="bash $tmp/timed.sh" _diff "$tmp/timed.txt" s "$tmp/log" 0)"
if [[ "$(grep -c '^new-failure' <<<"$out")" -ne 1 ]] || ! grep -qx 'new-failure s late' <<<"$out" || ! grep -qx 'rc=1' <<<"$out"; then
    echo "  FAIL: a timed line must diff as an untimed one — only 'late' reds, under its bare name: $out"; fails=$((fails + 1))
fi

# G — a records suite through `parse-status-records`: a green log matching the baseline's pass and
#     fail rows is silent, and a red log whose pass scenario's verdict class maps to `fail` reds it.
printf '# fixture\nrec a/build pass\nrec b/build fail some-slug\n' >"$tmp/rec.txt"
printf 'harness: start\nrc=0 arm=a stage=build verdict=PASS\nrc=1 arm=b stage=build verdict=FAIL:assert\n' >"$tmp/rec-green.log"
printf 'rc=0 arm=a stage=build verdict=FAIL:regressed\nrc=1 arm=b stage=build verdict=FAIL:assert\n' >"$tmp/rec-red.log"
_records() {
    EVIDENCE_KIT_PARSER=exit-code \
        EVIDENCE_KIT_PARSER_rec="bash $FE --emit parse-status-records --scenario arm,stage --verdict verdict --map PASS=pass,FAIL=fail --rc rc --rc-map 0=pass,1=fail" \
        _diff "$tmp/rec.txt" rec "$1" 0
}
out="$(_records "$tmp/rec-green.log")"
if grep -q '^new-failure' <<<"$out" || ! grep -qx 'rc=0' <<<"$out"; then
    echo "  FAIL: a records log matching its baseline must be silent: $out"; fails=$((fails + 1))
fi
out="$(_records "$tmp/rec-red.log")"
if [[ "$(grep -c '^new-failure' <<<"$out")" -ne 1 ]] || ! grep -qx 'new-failure rec a/build' <<<"$out" || ! grep -qx 'rc=1' <<<"$out"; then
    echo "  FAIL: a records log whose pass scenario reads FAIL:<class> must red that scenario alone: $out"; fails=$((fails + 1))
fi

# H — a JUnit suite through `parse-junit`: a green report matching the baseline's pass and fail rows
#     is silent, and a red one whose passing testcase now carries a failure reds it alone.
printf '# fixture\nju k::t/a pass\nju k::t/b fail some-slug\n' >"$tmp/ju.txt"
_junit_log() {   # $1 = testcase a's body
    printf '   Compiling k v0.1.0\n<?xml version="1.0" encoding="UTF-8"?>\n<testsuites name="nextest-run">\n<testsuite name="k::t">\n<testcase name="a" classname="k::t" time="0.01">%s</testcase>\n<testcase name="b" classname="k::t" time="0.02"><failure type="test failure">boom</failure></testcase>\n</testsuite>\n</testsuites>\n' "$1"
}
_junit_log '' >"$tmp/ju-green.log"
_junit_log '<failure type="test failure">regressed</failure>' >"$tmp/ju-red.log"
_junit() {
    EVIDENCE_KIT_PARSER=exit-code EVIDENCE_KIT_PARSER_ju="bash $FE --emit parse-junit" _diff "$tmp/ju.txt" ju "$1" 0
}
out="$(_junit "$tmp/ju-green.log")"
if grep -q '^new-failure' <<<"$out" || ! grep -qx 'rc=0' <<<"$out"; then
    echo "  FAIL: a JUnit report matching its baseline must be silent: $out"; fails=$((fails + 1))
fi
out="$(_junit "$tmp/ju-red.log")"
if [[ "$(grep -c '^new-failure' <<<"$out")" -ne 1 ]] || ! grep -qx 'new-failure ju k::t/a' <<<"$out" || ! grep -qx 'rc=1' <<<"$out"; then
    echo "  FAIL: a JUnit report whose passing testcase now fails must red that scenario alone: $out"; fails=$((fails + 1))
fi

if [[ "$fails" -gt 0 ]]; then
    echo "evidence-lib.test: $fails assertion(s) failed"
    exit 1
fi
echo "evidence-lib.test: ok (per-suite parser dispatch with global fall-through; absent-from-baseline fail reds while pass and ignore stay silent; a timed line diffs as an untimed one; a status-records suite diffs per record; a JUnit suite diffs per testcase)"
exit 0
