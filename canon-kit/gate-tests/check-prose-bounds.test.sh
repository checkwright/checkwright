#!/usr/bin/env bash
# Behavioral test of the ceiling arms the one-pair good/bad harness cannot hold:
# equal, above, below, a missing row, a stray row, a duplicate row and an absent
# ceiling file, plus the emptied-knob worklist and the section bound, off by default.
#
# Run by the --run-gate-tests arm (any <tests-dir>/*.test.sh; must exit 0).
set -uo pipefail
source "$(dirname "${BASH_SOURCE[0]}")/../../gate-sdk/lib/test-hermetic.sh"

DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"   # canon-kit/
SANDBOX="$(mktemp -d)"
trap 'rm -rf "$SANDBOX"' EXIT

fails=0

cat >"$SANDBOX/a.md" <<'EOF'
# A

This sentence runs on past the bound on purpose, because the ceiling cases below need one finding to count, and so it keeps going with more words than the gate allows for any single sentence in a governed file here.
EOF
cat >"$SANDBOX/b.md" <<'EOF'
# B

A short, bounded paragraph.
EOF
cat >"$SANDBOX/gates.knobs" <<'EOF'
CANON_KIT_PROSE_BOUND_GLOBS[] = a.md
CANON_KIT_PROSE_BOUND_GLOBS[] = b.md
CANON_KIT_PROSE_BOUND_CEILING_FILE = ceiling.txt
CANON_KIT_PROSE_BOUND_SENTENCE_MAX = 20
EOF

ceiling() {  # $@ = rows
    { echo "# contract: canon-kit/SPEC.md §check-prose-bounds — <findings> <path>"; printf '%s\n' "$@"; } >"$SANDBOX/ceiling.txt"
}

run() {  # $1..=extra env assignments; prints output, returns rc
    (cd "$SANDBOX" && gate_env CANON_KIT_KNOB_FILE="$SANDBOX/gates.knobs" "$@" \
        && gate_run check-prose-bounds "$DIR/checks" 2>&1)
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

ceiling "1 a.md"
out="$(run)"; rc=$?
check_case "equal" 0 "1 finding(s) held at the ceiling rows of 1 file(s)" "$out" "$rc"

ceiling "1 a.md" "4 gone.md"
out="$(run)"; rc=$?
check_case "stray-row" 0 "PROSE-BOUNDS: clean" "$out" "$rc"

cat >>"$SANDBOX/b.md" <<'EOF'

This second sentence also runs on past the bound on purpose, so that the file without a row now carries a finding of its own and the gate must name the file it has no ceiling row for at all.
EOF
out="$(run)"; rc=$?
check_case "missing-row" 1 "b.md: 1 finding(s) and no ceiling row" "$out" "$rc"

ceiling "1 a.md" "1 b.md"
out="$(run)"; rc=$?
check_case "equal-two" 0 "held at the ceiling rows of 2 file(s)" "$out" "$rc"

cat >>"$SANDBOX/a.md" <<'EOF'

A third sentence runs on past the bound on purpose as well, so that the first file carries two findings against its row of one and the gate reads that as a regression the author must shorten rather than absorb.
EOF
out="$(run)"; rc=$?
check_case "above" 1 "a.md: 2 finding(s) against a ceiling row of 1 — shorten the prose" "$out" "$rc"

ceiling "3 a.md" "1 b.md"
out="$(run)"; rc=$?
check_case "below" 1 "lower the row to '2 a.md'" "$out" "$rc"

ceiling "2 a.md" "1 b.md" "1 b.md"
out="$(run)"; rc=$?
check_case "duplicate-row" 3 "a second row for 'b.md'" "$out" "$rc"

rm -f "$SANDBOX/ceiling.txt"
out="$(run)"; rc=$?
check_case "absent-file" 2 "cannot be read" "$out" "$rc"

out="$(run CANON_KIT_PROSE_BOUND_CEILING_FILE=)"; rc=$?
check_case "worklist" 1 "3 finding(s) across 2 governed file(s)" "$out" "$rc"

# The section bound: one finding per section at its heading, a sub-heading opening its
# own, a list marker counting as a word and held-out blocks counting nothing. Unset, the
# gate's lines never name it.
cat >"$SANDBOX/s.md" <<'EOF'
Text above any heading.

# Long

One two three four five six.

- eight
- ten

| a table | row |
| --- | --- |

```sh
# eleven twelve thirteen fourteen
```

## Below

One two three.
EOF
cat >"$SANDBOX/section.knobs" <<'EOF'
CANON_KIT_PROSE_BOUND_GLOBS[] = s.md
CANON_KIT_PROSE_BOUND_SECTION_MAX = 9
EOF
section() { run CANON_KIT_KNOB_FILE="$SANDBOX/section.knobs" "$@"; }

out="$(section)"; rc=$?
check_case "section-over" 1 "s.md:3: [D] section of 10 words > 9 (§Long)" "$out" "$rc"
check_case "section-alone" 1 "1 finding(s) across 1 governed file(s)" "$out" "$rc"
check_case "section-help" 1 "cut the long section, or divide it under headings of its own" "$out" "$rc"

out="$(section CANON_KIT_PROSE_BOUND_SECTION_MAX=10)"; rc=$?
check_case "section-at-the-bound" 0 "no sentence, section, unit or repeated phrase over its bound" "$out" "$rc"

out="$(section CANON_KIT_PROSE_BOUND_SECTION_MAX=3)"; rc=$?
check_case "section-headless" 1 "s.md:1: [D] section of 4 words > 3 (before the first heading)" "$out" "$rc"

out="$(section CANON_KIT_PROSE_BOUND_SECTION_MAX=off)"; rc=$?
check_case "section-off" 0 "PROSE-BOUNDS: clean (1 governed file(s); no sentence, unit or repeated phrase over its bound)" "$out" "$rc"

out="$(section CANON_KIT_PROSE_BOUND_SECTION_MAX=0)"; rc=$?
check_case "section-zero" 2 "CANON_KIT_PROSE_BOUND_SECTION_MAX must be an integer >= 1 or off" "$out" "$rc"

# A section finding counts toward the file's ceiling row like any other.
ceiling "1 s.md"
out="$(section CANON_KIT_PROSE_BOUND_CEILING_FILE=ceiling.txt)"; rc=$?
check_case "section-under-a-ceiling" 0 "1 finding(s) held at the ceiling rows of 1 file(s)" "$out" "$rc"

# A valved unit leaves the sum, and a valve above the heading frees the section.
cat >"$SANDBOX/s.md" <<'EOF'
# Long

One two three four five six.

<!-- prose-bound-exempt: kept for the test -->
Seven eight nine ten eleven.
EOF
out="$(section)"; rc=$?
check_case "section-valved-unit" 0 "PROSE-BOUNDS: clean" "$out" "$rc"
cat >"$SANDBOX/s.md" <<'EOF'
<!-- prose-bound-exempt: kept for the test -->
# Long

One two three four five six seven eight nine ten.
EOF
out="$(section)"; rc=$?
check_case "section-valved-heading" 0 "PROSE-BOUNDS: clean" "$out" "$rc"

# The valve frees each wrapped line of its paragraph, and neither a comment over several lines
# nor a thematic break adds a word, so the ten words left are at the bound.
cat >"$SANDBOX/s.md" <<'EOF'
# Long

One two three four five six.

<!-- prose-bound-exempt: kept for the test -->
Seven eight nine
ten eleven twelve
thirteen.

<!--
fourteen fifteen

# sixteen
-->

---

Seventeen eighteen nineteen twenty.
EOF
out="$(section CANON_KIT_PROSE_BOUND_SECTION_MAX=10)"; rc=$?
check_case "section-uncounted" 0 "PROSE-BOUNDS: clean" "$out" "$rc"
out="$(section)"; rc=$?
check_case "section-counted" 1 "s.md:1: [D] section of 10 words > 9 (§Long)" "$out" "$rc"

# A comment opened inside a generated region ends at the region's end marker, which still ends
# the region, so the section after it is counted.
cat >"$SANDBOX/s.md" <<'EOF'
<!-- sample:begin -->
<!--
<!-- sample:end -->

# Long

One two three four five six seven eight nine ten.
EOF
out="$(section)"; rc=$?
check_case "section-after-a-region" 1 "s.md:5: [D] section of 10 words > 9 (§Long)" "$out" "$rc"

if [[ "$fails" -gt 0 ]]; then
    echo "check-prose-bounds.test.sh: $fails case(s) failed"
    exit 1
fi
echo "check-prose-bounds.test.sh: clean (ceiling equal + stray row + missing row + above + below + duplicate row + absent file + emptied-knob worklist; section over, at the bound, headless, off, refused, under a ceiling, valved at a unit, at a wrapped one and at a heading, counting no comment or thematic break, and after a region whose end marker closes a comment)"
exit 0
