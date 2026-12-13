#!/usr/bin/env bash
# spec: guard-kit/SPEC.md §guard-primer — reached through the shipped front end, the invocation a brief command makes: exit 0, the header line, then one row line per primer row. The rows' keying to live rules is pinned in the arm's own tests.
set -uo pipefail
source "$(dirname "${BASH_SOURCE[0]}")/../../gate-sdk/lib/test-hermetic.sh"
# shellcheck source=../../gate-sdk/lib/gate.sh
source "$GATE_SDK_TEST_LIB_DIR/gate.sh"

cd "$(git rev-parse --show-toplevel 2>/dev/null || pwd)" || exit 2

# spec: gate-sdk/SPEC.md §check-gate-binary-fresh — no binary on an uncovered platform makes an
# output assertion vacuous, so the suite skips there.
BIN="$(gate_native_bin)"
if [[ ! -x "$BIN" ]]; then
    echo "guard-primer.test: ok (0 assertions; skipped — no gate binary at $BIN, so nothing dispatches to the arm)"
    exit 0
fi

fails=0
out="$(bash gate-sdk/bin/run-gates.sh --emit guard-primer 2>&1)"
rc=$?
[[ "$rc" -eq 0 ]] || { echo "FAIL [exit]: expected 0, got $rc: $out"; fails=$((fails + 1)); }
[[ "$(head -n 1 <<<"$out")" == 'Shell guard — refused form → allowed form:' ]] \
    || { echo "FAIL [header]: got: $(head -n 1 <<<"$out")"; fails=$((fails + 1)); }
rows="$(grep -c '^  • .* → ' <<<"$out")"
lines="$(wc -l <<<"$out")"
[[ "$rows" -ge 1 && "$rows" -eq $((lines - 1)) ]] \
    || { echo "FAIL [rows]: expected every line after the header to be a row, got $rows row(s) over $lines line(s)"; fails=$((fails + 1)); }

[[ "$fails" -eq 0 ]] || { echo "guard-primer.test: $fails assertion(s) failed"; exit 1; }
echo "guard-primer.test: clean (exit 0, the header, and $rows row line(s) with nothing else, through the front end)"
exit 0
