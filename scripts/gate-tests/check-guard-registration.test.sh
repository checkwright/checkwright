#!/usr/bin/env bash
# Behavioral test of check-guard-registration — its refusals at exit 3, which the
# good/bad pair cannot hold (guard-kit/SPEC.md §check-guard-registration).
#
# Run by the --run-gate-tests arm (any <tests-dir>/*.test.sh; must exit 0).
set -uo pipefail
source "$(dirname "${BASH_SOURCE[0]}")/../../gate-sdk/lib/test-hermetic.sh"

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
GATES_DIR="$ROOT/scripts"
GOOD="$ROOT/scripts/gate-tests/check-guard-registration/good"

fails=0
tmp="$(mktemp -d)"
trap 'rm -rf "$tmp"' EXIT

# $1=label $2=spec $3=cases $4=want-rc $5=want-substring
check_case() {
    local out rc
    out="$(cd "$GOOD" && gate_run check-guard-registration "$GATES_DIR" "$2" "$3" rules.txt 2>&1)"; rc=$?
    if [[ "$rc" -ne "$4" ]] || ! grep -qF -- "$5" <<<"$out"; then
        echo "  FAIL [$1]: want exit $4 naming '$5', got $rc -- $out"; fails=$((fails + 1))
    fi
}

check_case "baseline-clean" "SPEC.md" "cases.tsv" 0 "GUARD-REGISTRATION: clean (2 rule(s)"

printf '# Fixture\n\n## Some other section\n\n- **`alpha`** — x.\n' >"$tmp/no-section.md"
check_case "roster-absent" "$tmp/no-section.md" "cases.tsv" 3 'The rule roster'

printf '# Fixture\n\n### The rule roster\n\nProse only.\n' >"$tmp/no-items.md"
check_case "roster-without-items" "$tmp/no-items.md" "cases.tsv" 3 "$tmp/no-items.md"

printf '# rule `alpha`\nblock\tclean\n' >"$tmp/short.tsv"
check_case "table-line-short" "SPEC.md" "$tmp/short.tsv" 1 '`alpha` has no'
check_case "spec-unreadable" "$tmp/absent.md" "cases.tsv" 3 "cannot read"
check_case "table-unreadable" "SPEC.md" "$tmp/absent.tsv" 3 "$tmp/absent.tsv"

if [[ "$fails" -gt 0 ]]; then
    echo "check-guard-registration.test: $fails assertion(s) failed"
    exit 1
fi
echo "check-guard-registration.test: ok (an absent or empty roster and an unreadable spec or table each refuse at exit 3, and a short table line is no row)"
exit 0
