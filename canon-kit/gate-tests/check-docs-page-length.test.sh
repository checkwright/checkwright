#!/usr/bin/env bash
# Behavioral test of the ceiling arms the one-pair good/bad harness cannot hold:
# a page equal to its row, above it, below it, with no row, with a row it no longer
# needs, at the bound as below it, and a row whose page the corpus does not hold, plus a
# page whose name holds a blank, the refusals, the bound off, the emptied-knob worklist,
# the output with the knob unset and the arm that lowers a row.
#
# Run by the --run-gate-tests arm (any <tests-dir>/*.test.sh; must exit 0).
set -uo pipefail
source "$(dirname "${BASH_SOURCE[0]}")/../../gate-sdk/lib/test-hermetic.sh"

DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"   # canon-kit/
SANDBOX="$(mktemp -d)"
trap 'rm -rf "$SANDBOX"' EXIT

fails=0

mkdir -p "$SANDBOX/site"
page() {  # $1=name  $2=words
    local i
    { for ((i = 0; i < $2; i++)); do printf 'word '; done; echo; } >"$SANDBOX/site/$1.md"
}
cat >"$SANDBOX/gates.knobs" <<'EOF'
CANON_KIT_PAGE_LENGTH_PAGES[] = site/*.md
CANON_KIT_PAGE_LENGTH_EXCLUDE[] = site/generated.md
CANON_KIT_PAGE_LENGTH_MAX_WORDS = 10
CANON_KIT_PAGE_LENGTH_CEILING_FILE = ceiling.txt
EOF

ceiling() {  # $@ = rows
    { echo "# contract: canon-kit/SPEC.md §check-docs-page-length — <words> <path>"; printf '%s\n' "$@"; } >"$SANDBOX/ceiling.txt"
}

run() {  # $1..=extra env assignments; prints output, returns rc
    (cd "$SANDBOX" && gate_env CANON_KIT_KNOB_FILE="$SANDBOX/gates.knobs" "$@" \
        && gate_run check-docs-page-length "$DIR/checks" 2>&1)
}

check_case() {  # $1=label  $2=want-rc  $3=want-substring  $4=output  $5=rc
    if [[ "$5" -ne "$2" ]]; then
        echo "  FAIL [$1]: want exit $2, got $5 -- $4"; fails=$((fails + 1)); return
    fi
    if [[ -n "$3" ]] && ! grep -qF -- "$3" <<<"$4"; then
        echo "  FAIL [$1]: exit $5 OK but output lacks '$3':"; printf '    %s\n' "$4"
        fails=$((fails + 1))
    fi
}

page long 14
page short 4
page generated 40

ceiling "14 site/long.md"
out="$(run)"; rc=$?
check_case "equal" 0 "DOCS-PAGE-LENGTH: clean (2 page(s), 1 held at a ceiling row in ceiling.txt, no other past 10 word(s), the longest site/long.md at 14)" "$out" "$rc"

ceiling "14 ./site/long.md" "9 site/gone.md" "3 site/generated.md"
out="$(run)"; rc=$?
check_case "row-outside-corpus" 0 "1 held at a ceiling row" "$out" "$rc"

ceiling "12 site/long.md"
out="$(run)"; rc=$?
check_case "grew" 1 "site/long.md: 14 word(s) against a ceiling row of 12 at ceiling.txt:2 — shorten the page" "$out" "$rc"
check_case "grew-help" 1 "help: shorten a page that grew, or split it" "$out" "$rc"

ceiling "20 site/long.md"
out="$(run)"; rc=$?
check_case "shrank" 1 "site/long.md: 14 word(s) against a ceiling row of 20 — lower the row at ceiling.txt:2 to '14 site/long.md'" "$out" "$rc"

ceiling
out="$(run)"; rc=$?
check_case "no-row" 1 "site/long.md: 14 word(s) and no ceiling row, the bound is 10 — shorten or split the page, or hold it at its present length with the row '14 site/long.md'" "$out" "$rc"

ceiling "14 site/long.md" "12 site/short.md"
out="$(run)"; rc=$?
check_case "within-the-bound" 1 "site/short.md: 4 word(s), within the bound of 10 — delete its row '12 site/short.md' at ceiling.txt:3" "$out" "$rc"
check_case "one-disagrees" 1 "1 page(s) disagree with the ceiling in ceiling.txt" "$out" "$rc"

# A row equal to the count of a page within the bound is stale too: the bound holds it.
ceiling "14 site/long.md" "4 site/short.md"
out="$(run)"; rc=$?
check_case "equal-within-the-bound" 1 "delete its row '4 site/short.md'" "$out" "$rc"

# A page exactly at the bound is within it: no row is owed, and one that stands is stale.
page edge 10
ceiling "14 site/long.md"
out="$(run)"; rc=$?
check_case "at-the-bound" 0 "DOCS-PAGE-LENGTH: clean (3 page(s), 1 held at a ceiling row" "$out" "$rc"
ceiling "14 site/long.md" "10 site/edge.md"
out="$(run)"; rc=$?
check_case "at-the-bound-with-a-row" 1 "site/edge.md: 10 word(s), within the bound of 10 — delete its row '10 site/edge.md' at ceiling.txt:3" "$out" "$rc"
rm "$SANDBOX/site/edge.md"

# The row the gate prints for a page whose name holds a blank is a row the gate takes.
page "my  page" 14
ceiling "14 site/long.md"
out="$(run)"; rc=$?
check_case "blank-in-the-name-no-row" 1 "with the row '14 site/my  page.md'" "$out" "$rc"
ceiling "14 site/long.md" "14 site/my  page.md"
out="$(run)"; rc=$?
check_case "blank-in-the-name" 0 "2 held at a ceiling row" "$out" "$rc"
rm "$SANDBOX/site/my  page.md"

ceiling "14 site/long.md" "14 ./site/long.md"
out="$(run)"; rc=$?
check_case "duplicate-row" 3 "ceiling.txt:3: a second row for 'site/long.md'" "$out" "$rc"

for bad in "14cp site/long.md" "0 site/long.md" "many site/long.md" "14"; do
    ceiling "$bad"
    out="$(run)"; rc=$?
    check_case "malformed: $bad" 3 "ceiling.txt:2: '$bad' is not a '<n> <path>' row" "$out" "$rc"
done

rm -f "$SANDBOX/ceiling.txt"
out="$(run)"; rc=$?
check_case "absent-file" 2 "CANON_KIT_PAGE_LENGTH_CEILING_FILE names 'ceiling.txt', which cannot be read" "$out" "$rc"

printf '14 \377\n' >"$SANDBOX/ceiling.txt"
out="$(run)"; rc=$?
check_case "unreadable-file" 3 "which cannot be read" "$out" "$rc"
rm -f "$SANDBOX/ceiling.txt"

# With the bound off the ceiling file is not read, so its absence refuses nothing.
out="$(run CANON_KIT_PAGE_LENGTH_MAX_WORDS=off)"; rc=$?
check_case "bound-off" 0 "nothing asserted: CANON_KIT_PAGE_LENGTH_MAX_WORDS is off" "$out" "$rc"

# The emptied knob is the worklist, and its output is the gate's with no ceiling at all.
out="$(run CANON_KIT_PAGE_LENGTH_CEILING_FILE=)"; rc=$?
check_case "worklist" 1 "" "$out" "$rc"
want="check-docs-page-length: 1 page(s) past 10 word(s):
  site/long.md: 14 word(s), the bound is 10
  help: shorten the page, or split it into a parent and sub-pages."
if [[ "$out" != "$want" ]]; then
    echo "  FAIL [worklist-text]: the output with no ceiling moved:"; printf '    %s\n' "$out"
    fails=$((fails + 1))
fi

# The writer, `--emit lower-ceiling`, over the page's own measure: site/long.md holds 14
# words and site/edge.md exactly the bound's 10.
page edge 10
lower() {  # $1=the bound  $2..=the arm's argv; prints output, returns rc
    local bound="$1"
    shift
    sed "s/MAX_WORDS = 10/MAX_WORDS = $bound/" "$SANDBOX/gates.knobs" >"$SANDBOX/lower.knobs"
    (cd "$SANDBOX" && gate_env CANON_KIT_KNOB_FILE="$SANDBOX/lower.knobs" \
        && gate_arm_run --emit-lower-ceiling "$@" 2>&1)
}
holds() {  # $1=label  $2..=the ceiling file's whole body
    local label="$1"
    shift
    if ! printf '%s\n' "$@" | cmp -s - "$SANDBOX/ceiling.txt"; then
        echo "  FAIL [$label]: the ceiling file holds:"; sed 's/^/    /' "$SANDBOX/ceiling.txt"
        fails=$((fails + 1))
    fi
}
printf '%s\n' "12 site/edge.md" "40 site/generated.md" "20 site/long.md" >"$SANDBOX/ceiling.txt"
out="$(run)"; rc=$?
check_case "shrank-names-the-writer" 1 "--emit lower-ceiling --write check-docs-page-length" "$out" "$rc"
out="$(lower 10 check-docs-page-length)"; rc=$?
check_case "lower-prints" 0 "14 site/long.md" "$out" "$rc"
holds "lower-print-writes-nothing" "12 site/edge.md" "40 site/generated.md" "20 site/long.md"
out="$(lower off --write check-docs-page-length)"; rc=$?
check_case "lower-bound-off" 2 "CANON_KIT_PAGE_LENGTH_MAX_WORDS is off" "$out" "$rc"
holds "lower-bound-off-writes-nothing" "12 site/edge.md" "40 site/generated.md" "20 site/long.md"
out="$(lower 10 --write check-docs-page-length)"; rc=$?
check_case "lower-writes" 0 "" "$out" "$rc"
holds "lower-row-lowered-and-dropped-at-the-bound" "40 site/generated.md" "14 site/long.md"
out="$(run)"; rc=$?
check_case "lower-leaves-the-gate-clean" 0 "1 held at a ceiling row" "$out" "$rc"
printf '%s\n' "<<<<<<< ours" "11 site/edge.md" "14 site/long.md" "=======" "16 site/long.md" ">>>>>>> theirs" >"$SANDBOX/ceiling.txt"
out="$(lower 10 --write check-docs-page-length)"; rc=$?
check_case "lower-conflict" 0 "" "$out" "$rc"
holds "lower-conflict-takes-the-smaller" "14 site/long.md"
printf '%s\n' "12 site/long.md" >"$SANDBOX/ceiling.txt"
out="$(lower 10 --write check-docs-page-length)"; rc=$?
check_case "lower-below-the-count" 0 "" "$out" "$rc"
holds "lower-raises-no-row" "12 site/long.md"

if [[ "$fails" -gt 0 ]]; then
    echo "check-docs-page-length.test.sh: $fails case(s) failed"
    exit 1
fi
echo "check-docs-page-length.test.sh: clean (ceiling equal + row outside the corpus + grew + shrank + no row + row within the bound and exactly at it + a blank in the page's name + duplicate, malformed, absent and unreadable refused + bound off + emptied-knob worklist + the writer lowering a row, dropping one at the bound, raising none, settling two conflicted sides and refusing the bound off)"
exit 0
