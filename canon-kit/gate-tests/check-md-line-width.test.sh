#!/usr/bin/env bash
# Behavioral test of the arms the one-pair good/bad harness cannot hold: the
# exit-2 refusals (two widths on one file, an overlap with the unwrapped set,
# an element whose width is no integer), the clean skip with no element, and
# the queue file held out of a glob that matches it, its path spelled plain,
# `././`-led, absolute, or absolute through a parent segment. Then the remedy
# arm, `--emit md-wrap`: a printed and a written re-fill the gate reads clean,
# a second run that changes nothing, and its exit-2 refusals (an ungoverned
# operand, a configuration the gate refuses, an unfillable line writing none
# of the operands).
#
# Run by the --run-gate-tests arm (any <tests-dir>/*.test.sh; must exit 0).
set -uo pipefail
source "$(dirname "${BASH_SOURCE[0]}")/../../gate-sdk/lib/test-hermetic.sh"

DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"   # canon-kit/
SANDBOX="$(mktemp -d)"
trap 'rm -rf "$SANDBOX"' EXIT

fails=0
covered=()

git -C "$SANDBOX" init -q
printf '# Doc\n\nThis line runs well past a twenty-column width.\n' >"$SANDBOX/doc.md"
printf '# Queue\n\nA queue line wider than twenty columns is check-queue-wrap'"'"'s.\n' >"$SANDBOX/TASK-QUEUE.md"
git -C "$SANDBOX" add doc.md TASK-QUEUE.md

run() {  # $1=knob-file body; prints output, returns rc
    printf '%s\n' "$1" >"$SANDBOX/gates.knobs"
    (cd "$SANDBOX" && gate_env CANON_KIT_KNOB_FILE="$SANDBOX/gates.knobs" \
        && gate_run check-md-line-width "$DIR/checks" 2>&1)
}

check_case() {  # $1=label  $2=want-rc  $3=want-substring  $4=output  $5=rc
    covered+=("$1")
    if [[ "$5" -ne "$2" ]]; then
        echo "  FAIL [$1]: want exit $2, got $5 -- $4"; fails=$((fails + 1)); return
    fi
    if [[ -n "$3" ]] && ! grep -qF -- "$3" <<<"$4"; then
        echo "  FAIL [$1]: exit $5 OK but output lacks '$3':"; printf '    %s\n' "$4"
        fails=$((fails + 1))
    fi
}

out="$(run '')"; rc=$?
check_case "no-element-skips" 0 "MD-LINE-WIDTH: clean (not applicable: CANON_KIT_LINE_WIDTH is unset" "$out" "$rc"

out="$(run 'CANON_KIT_LINE_WIDTH[] = 20 TASK-QUEUE.md')"; rc=$?
check_case "queue-file-held-out" 0 "MD-LINE-WIDTH: clean (0 file(s)" "$out" "$rc"

out="$(run 'CANON_KIT_LINE_WIDTH[] = 20 *.md')"; rc=$?
check_case "glob-over-queue-reads-the-rest" 1 "doc.md:3: 47 columns, over its width of 20" "$out" "$rc"

for spelled in '././TASK-QUEUE.md' "$SANDBOX/TASK-QUEUE.md" "$SANDBOX/../${SANDBOX##*/}/TASK-QUEUE.md"; do
    out="$(run "CANON_KIT_LINE_WIDTH[] = 20 *.md
CANON_KIT_QUEUE_FILE = $spelled")"; rc=$?
    check_case "queue-spelled-otherwise-held-out" 1 "check-md-line-width: 1 line(s) over" "$out" "$rc"
done

out="$(run 'CANON_KIT_LINE_WIDTH[] = 20 *.md
CANON_KIT_LINE_WIDTH[] = 80 doc.md')"; rc=$?
check_case "two-widths-one-file" 2 "doc.md is held to 20 by '*.md' and to 80 by 'doc.md'" "$out" "$rc"

out="$(run 'CANON_KIT_LINE_WIDTH[] = 80 *.md
CANON_KIT_LINE_WIDTH[] = 80 doc.md')"; rc=$?
check_case "two-elements-one-width" 0 "MD-LINE-WIDTH: clean (1 file(s)" "$out" "$rc"

out="$(run 'CANON_KIT_LINE_WIDTH[] = 80 *.md
CANON_KIT_UNWRAP_GLOBS[] = doc.md')"; rc=$?
check_case "unwrapped-overlap" 2 "CANON_KIT_UNWRAP_GLOBS both govern doc.md" "$out" "$rc"

out="$(run 'CANON_KIT_LINE_WIDTH[] = 80 *.md
CANON_KIT_UNWRAP_GLOBS[] = doc.md
CANON_KIT_UNWRAP_EXCLUDE[] = doc.md')"; rc=$?
check_case "unwrapped-exclude-clears-overlap" 0 "MD-LINE-WIDTH: clean (1 file(s)" "$out" "$rc"

out="$(run 'CANON_KIT_LINE_WIDTH[] = 80 *.md
CANON_KIT_LINE_WIDTH_EXCLUDE[] = doc.md')"; rc=$?
check_case "exclude-drops-the-file" 0 "MD-LINE-WIDTH: clean (0 file(s)" "$out" "$rc"

out="$(run 'CANON_KIT_LINE_WIDTH[] = wide *.md')"; rc=$?
check_case "width-not-an-integer" 2 "CANON_KIT_LINE_WIDTH[0] = 'wide *.md' must open with a width" "$out" "$rc"

out="$(run 'CANON_KIT_LINE_WIDTH[] = 80')"; rc=$?
check_case "element-without-glob" 2 "CANON_KIT_LINE_WIDTH[0] = '80' names no glob" "$out" "$rc"

wrap() {  # $1=knob-file body  $2.. = --emit md-wrap's argv; prints output, returns rc
    printf '%s\n' "$1" >"$SANDBOX/gates.knobs"
    shift
    (cd "$SANDBOX" && gate_env CANON_KIT_KNOB_FILE="$SANDBOX/gates.knobs" \
        && gate_arm_run --emit-md-wrap "$@" 2>&1)
}

out="$(wrap 'CANON_KIT_LINE_WIDTH[] = 20 *.md' ./doc.md)"; rc=$?
check_case "wrap-prints-the-refill" 0 "past a twenty-column" "$out" "$rc"

out="$(wrap 'CANON_KIT_LINE_WIDTH[] = 20 *.md' --write doc.md)"; rc=$?
check_case "wrap-writes-in-place" 0 "" "$out" "$rc"
out="$(run 'CANON_KIT_LINE_WIDTH[] = 20 *.md')"; rc=$?
check_case "wrap-leaves-the-gate-clean" 0 "MD-LINE-WIDTH: clean (1 file(s)" "$out" "$rc"
cp "$SANDBOX/doc.md" "$SANDBOX/doc.before"
out="$(wrap 'CANON_KIT_LINE_WIDTH[] = 20 *.md' --write doc.md)"; rc=$?
cmp -s "$SANDBOX/doc.md" "$SANDBOX/doc.before"
check_case "wrap-second-run-changes-nothing" 0 "" "$out" "$((rc + $?))"

out="$(wrap 'CANON_KIT_LINE_WIDTH[] = 20 TASK-QUEUE.md' TASK-QUEUE.md)"; rc=$?
check_case "wrap-ungoverned-operand" 2 "TASK-QUEUE.md: no CANON_KIT_LINE_WIDTH element governs it" "$out" "$rc"

out="$(wrap 'CANON_KIT_LINE_WIDTH[] = 20 *.md
CANON_KIT_LINE_WIDTH[] = 80 doc.md' doc.md)"; rc=$?
check_case "wrap-refuses-what-the-gate-refuses" 2 "doc.md is held to 20 by '*.md' and to 80 by 'doc.md'" "$out" "$rc"

printf '# Span\n\n`a b c d e f g h i j k`\n' >"$SANDBOX/span.md"
printf 'Over the width of twenty columns here.\n' >"$SANDBOX/fine.md"
git -C "$SANDBOX" add span.md fine.md
cp "$SANDBOX/fine.md" "$SANDBOX/fine.before"
out="$(wrap 'CANON_KIT_LINE_WIDTH[] = 20 *.md' --write fine.md span.md)"; rc=$?
cmp -s "$SANDBOX/fine.md" "$SANDBOX/fine.before"
check_case "wrap-unfillable-writes-nothing" 2 "span.md:3: " "$out" "$((rc + $?))"

if [[ "$fails" -gt 0 ]]; then
    echo "check-md-line-width.test.sh: $fails case(s) failed"
    exit 1
fi
echo "check-md-line-width.test.sh: clean ($(printf '%s ' "${covered[@]}" | sed 's/ $//; s/ / + /g'))"
exit 0
