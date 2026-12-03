#!/usr/bin/env bash
# spec: gate-sdk/SPEC.md §check-text — the arms the good/+bad/ pair cannot reach: the text on stdin,
# the listed-term title the pair's args leave out, and the exits beside 0 and 1.
# Run by the --run-gate-tests arm (any <tests-dir>/*.test.sh; must exit 0).
set -uo pipefail
source "$(dirname "${BASH_SOURCE[0]}")/../../gate-sdk/lib/test-hermetic.sh"

DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"   # gate-sdk/
CHECKS="$DIR/checks"
CASES="$DIR/gate-tests/check-text"
SANDBOX="$(mktemp -d)"
trap 'rm -rf "$SANDBOX"' EXIT

fails=0

expect() {  # expect <label> <want-rc> <substring> <got-rc> <output>
    if [[ "$4" -ne "$2" ]]; then
        echo "  FAIL [$1]: want exit $2, got $4 -- $5"; fails=$((fails + 1))
    elif ! grep -qF -- "$3" <<<"$5"; then
        echo "  FAIL [$1]: exit $2 but output lacks '$3': $5"; fails=$((fails + 1))
    fi
}

good="$CASES/good/shapes.list"
unlisted="$CASES/bad/shapes.list"

# --- the text on stdin, its one trailing line feed and a carriage return before it dropped
out="$(printf 'gate-sdk: a title\r\n' | gate_run check-text "$CHECKS" --shapes "$good" --id title-shape 2>&1)"; rc=$?
expect stdin 0 'TEXT: clean (' "$rc" "$out"

# --- the listed term after the colon passes; unlisted it is refused; inside a longer word it stays upper
out="$(gate_run check-text "$CHECKS" --shapes "$good" --id title-shape "$CASES/good/upper.txt" 2>&1)"; rc=$?
expect listed-term 0 'TEXT: clean (' "$rc" "$out"
out="$(gate_run check-text "$CHECKS" --shapes "$unlisted" --id title-shape "$CASES/good/upper.txt" 2>&1)"; rc=$?
expect unlisted-term 1 'title-shape: does not match ^[a-z0-9-]+: [a-z]' "$rc" "$out"
out="$(printf 'gate-sdk: Rustacean port\n' | gate_run check-text "$CHECKS" --shapes "$good" --id title-shape 2>&1)"; rc=$?
expect embedded-term 1 'does not match' "$rc" "$out"

# --- usage at 2: an id the list does not define, and a missing option
out="$(gate_run check-text "$CHECKS" --shapes "$good" --id body-shape "$CASES/good/title.txt" 2>&1)"; rc=$?
expect unknown-id 2 'defines no id body-shape' "$rc" "$out"
out="$(gate_run check-text "$CHECKS" --shapes "$good" "$CASES/good/title.txt" 2>&1)"; rc=$?
expect missing-option 2 '--id <id> is required' "$rc" "$out"

# --- a list at 3: unreadable, and malformed by an attribute before any id, an unknown key, a
# repeated max and an invalid ERE, each naming the file and line
out="$(gate_run check-text "$CHECKS" --shapes "$SANDBOX/absent.list" --id title-shape "$CASES/good/title.txt" 2>&1)"; rc=$?
expect unreadable-list 3 'cannot read the shape list' "$rc" "$out"
malformed() {  # malformed <label> <want-line> <list-text>
    printf '%b' "$3" > "$SANDBOX/$1.list"
    out="$(gate_run check-text "$CHECKS" --shapes "$SANDBOX/$1.list" --id t "$CASES/good/title.txt" 2>&1)"; rc=$?
    expect "$1" 3 "$1.list:$2:" "$rc" "$out"
}
malformed attribute-before-id 1 '# rule-max: 10\n# rule: t\n^g\n'
malformed unknown-key 2 '# rule: t\n# rule-min: 10\n^g\n'
malformed repeated-max 3 '# rule: t\n# rule-max: 10\n# rule-max: 20\n^g\n'
malformed invalid-ere 2 '# rule: t\n(g\n'

if [[ "$fails" -gt 0 ]]; then
    echo "check-text.test.sh: $fails case(s) failed"
    exit 1
fi
echo "check-text.test.sh: clean (the text on stdin with its line ending dropped, a listed uppercase term passing where its unlisted twin and an embedded one are refused, an undefined id and a missing option at 2, and at 3 an unreadable list and a list malformed four ways — 12 cases)"
exit 0
