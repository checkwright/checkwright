#!/usr/bin/env bash
# Behavioral test of check-binary-strings over the arms the good/+bad/ pair cannot
# reach: a case names its outputs in its knob file and both of its outputs read,
# so a named output that is absent, an ELF header cut short, a GNU escape in a
# shape list, the record order across files and the toolchain knob's
# other arms live here. Each expect.txt line is
# an independent substring assertion, so record *order* is assertable only here.
#
# Run by the --run-gate-tests arm (any <tests-dir>/*.test.sh; must exit 0).
set -uo pipefail
source "$(dirname "${BASH_SOURCE[0]}")/../../gate-sdk/lib/test-hermetic.sh"

DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"   # gate-sdk/
CHECKS="$DIR/checks"
CASES="$DIR/gate-tests/check-binary-strings"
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

mkdir -p "$SANDBOX/repo"
git -C "$SANDBOX/repo" init -q

# --- a named output that is not there refuses at 2: the knob names it exactly, so
# its absence is a layout the consumer must fix, never an output with no strings.
out="$( cd "$SANDBOX/repo" && gate_env GATE_SDK_STRINGS_FILES=absent.bin \
    && gate_run check-binary-strings "$CHECKS" 2>&1 )"; rc=$?
expect absent-output 2 'no build output at absent.bin' "$rc" "$out"

# --- an ELF64 little-endian file whose header is cut short is unparseable input at 3.
printf '\177ELF\002\001 cut short' > "$SANDBOX/repo/short.elf"
out="$( cd "$SANDBOX/repo" && gate_env GATE_SDK_STRINGS_FILES=short.elf \
    && gate_run check-binary-strings "$CHECKS" 2>&1 )"; rc=$?
expect truncated-elf 3 'ELF header truncated' "$rc" "$out"

# --- a GNU escape in a shape list is refused at 2, never read as a clean output.
printf 'plain bytes here\n' > "$SANDBOX/repo/plain.bin"
printf '\\bplain\\b\n' > "$SANDBOX/repo/gnu.list"
out="$( cd "$SANDBOX/repo" && gate_env GATE_SDK_STRINGS_FILES=plain.bin GATE_SDK_STRINGS_SHAPES=gnu.list \
    && gate_run check-binary-strings "$CHECKS" 2>&1 )"; rc=$?
expect gnu-escape 2 'shape-compile' "$rc" "$out"

# --- record order over the bad pair's outputs, named in reverse of their path order:
# files in knob order, then offset within a file, whichever list the hit came from.
out="$( cd "$CASES/bad" \
    && gate_env GATE_SDK_STRINGS_FILES='out/notes.bin out/app.elf' GATE_SDK_STRINGS_SHAPES=shapes.list \
        GATE_SDK_DENY_TERMS=terms.list \
    && gate_run check-binary-strings "$CHECKS" 2>&1 )"; rc=$?
got="$(grep -E '^out/' <<<"$out")"
want="$(printf '%s\n' \
    'out/notes.bin@11: [CODENAME] term 1' \
    'out/app.elf@83: [HOME-PATH] shape 1' \
    'out/app.elf@115: [CODENAME] term 1')"
if [[ "$rc" -ne 1 ]]; then
    echo "  FAIL [record-order]: want exit 1, got $rc -- $out"; fails=$((fails + 1))
elif [[ "$got" != "$want" ]]; then
    echo "  FAIL [record-order]: record sequence is not knob-then-offset order:"
    printf '    %s\n' "$got"
    fails=$((fails + 1))
fi

# --- the floor knob over a non-ELF file holding a two-byte term alone in a NUL-bounded
# two-byte run (offset 1) and the same term as a token inside a longer run (offset 6).
printf '\000zq\000x zq y\000' > "$SANDBOX/repo/short.bin"
printf 'zq\n' > "$SANDBOX/repo/short.list"
for policy in derived strings; do
    out="$( cd "$SANDBOX/repo" && gate_env GATE_SDK_STRINGS_FILES=short.bin GATE_SDK_DENY_TERMS=short.list \
        GATE_SDK_STRINGS_FLOOR="$policy" && gate_run check-binary-strings "$CHECKS" 2>&1 )"; rc=$?
    got="$(grep -E '^short\.bin@' <<<"$out" | tr '\n' ' ')"
    case "$policy" in
        derived) want='short.bin@1: [STRINGS-DENIED] term 1 short.bin@6: [STRINGS-DENIED] term 1 ' ;;
        strings) want='short.bin@6: [STRINGS-DENIED] term 1 ' ;;
    esac
    if [[ "$rc" -ne 1 || "$got" != "$want" ]]; then
        echo "  FAIL [floor-$policy]: want exit 1 and '$want', got $rc '$got' -- $out"; fails=$((fails + 1))
    fi
done
out="$( cd "$SANDBOX/repo" && gate_env GATE_SDK_STRINGS_FILES=short.bin GATE_SDK_STRINGS_FLOOR=3 \
    && gate_run check-binary-strings "$CHECKS" 2>&1 )"; rc=$?
expect floor-refused 2 'GATE_SDK_STRINGS_FLOOR must be derived or strings' "$rc" "$out"

# --- the toolchain knob: the good pair's toolchain path hits its std-module term under
# `read`, a third value refuses at 2, and under `skip` a 39-digit hash or a path with
# no `.rs` is no recognised shape, so the term inside it still hits.
out="$( cd "$CASES/good" && gate_env GATE_SDK_STRINGS_FILES=out/rust.bin GATE_SDK_STRINGS_TOOLCHAIN=read GATE_SDK_DENY_TERMS=terms.list \
    && gate_run check-binary-strings "$CHECKS" 2>&1 )"; rc=$?
expect toolchain-read 1 'out/rust.bin@65: [STD-MODULE] term 3' "$rc" "$out"
out="$( cd "$CASES/good" && gate_env GATE_SDK_STRINGS_TOOLCHAIN=off \
    && gate_run check-binary-strings "$CHECKS" 2>&1 )"; rc=$?
expect toolchain-refused 2 'GATE_SDK_STRINGS_TOOLCHAIN must be read or skip' "$rc" "$out"
printf '/rustc/0123456789abcdef0123456789abcdef0123456/library/core/src/fmt/mod.rs\n' > "$SANDBOX/repo/hash39.bin"
printf '/rustc/0123456789abcdef0123456789abcdef01234567/library/core/src/fmt/mod\n' > "$SANDBOX/repo/nors.bin"
printf 'fmt\n' > "$SANDBOX/repo/fmt.list"
for shape in hash39 nors; do
    out="$( cd "$SANDBOX/repo" && gate_env GATE_SDK_STRINGS_FILES="$shape.bin" GATE_SDK_DENY_TERMS=fmt.list \
        GATE_SDK_STRINGS_TOOLCHAIN=skip && gate_run check-binary-strings "$CHECKS" 2>&1 )"; rc=$?
    expect "toolchain-unrecognised-$shape" 1 "$shape.bin@" "$rc" "$out"
done

# --- the term minimum: the two-byte term under a minimum of 3 hits neither alone in its
# run nor inside a longer one, and the output closes with the count, never the term or
# its position; a four-byte term under 4 is still read, `off` reads the two-byte term as
# today, and a value under 2 or not an integer refuses at 2.
out="$( cd "$SANDBOX/repo" && gate_env GATE_SDK_STRINGS_FILES=short.bin GATE_SDK_DENY_TERMS=short.list \
    GATE_SDK_STRINGS_TERM_MIN=3 && gate_run check-binary-strings "$CHECKS" 2>&1 )"; rc=$?
expect term-min-skips 0 '1 term(s) shorter than 3 skipped)' "$rc" "$out"
if grep -qE 'zq|term 1' <<<"$out"; then
    echo "  FAIL [term-min-names-nothing]: the skip named a term or its position: $out"; fails=$((fails + 1))
fi
printf '\000x zqxy y\000' > "$SANDBOX/repo/four.bin"
printf 'zqxy\n' > "$SANDBOX/repo/four.list"
out="$( cd "$SANDBOX/repo" && gate_env GATE_SDK_STRINGS_FILES=four.bin GATE_SDK_DENY_TERMS=four.list \
    GATE_SDK_STRINGS_TERM_MIN=4 && gate_run check-binary-strings "$CHECKS" 2>&1 )"; rc=$?
expect term-min-reads-four 1 'four.bin@3: [STRINGS-DENIED] term 1' "$rc" "$out"
if [[ "$(tail -n 1 <<<"$out")" != '  0 term(s) shorter than 4 skipped' ]]; then
    echo "  FAIL [term-min-closes-red]: a red run does not close with the count: $out"; fails=$((fails + 1))
fi
out="$( cd "$SANDBOX/repo" && gate_env GATE_SDK_STRINGS_FILES=short.bin GATE_SDK_DENY_TERMS=short.list \
    GATE_SDK_STRINGS_TERM_MIN=off && gate_run check-binary-strings "$CHECKS" 2>&1 )"; rc=$?
expect term-min-off 1 'short.bin@1: [STRINGS-DENIED] term 1' "$rc" "$out"
for value in 1 two; do
    out="$( cd "$SANDBOX/repo" && gate_env GATE_SDK_STRINGS_FILES=short.bin GATE_SDK_STRINGS_TERM_MIN="$value" \
        && gate_run check-binary-strings "$CHECKS" 2>&1 )"; rc=$?
    expect "term-min-refused-$value" 2 'GATE_SDK_STRINGS_TERM_MIN must be off or an integer of 2 or more' "$rc" "$out"
done

if [[ "$fails" -gt 0 ]]; then
    echo "check-binary-strings.test.sh: $fails case(s) failed"
    exit 1
fi
echo "check-binary-strings.test.sh: clean (the arms a case dir cannot reach: an absent named output, a truncated ELF header, a GNU escape in a shape list, the record order across outputs, and the string floor's two values and its refusal, and the toolchain knob's read value, refusal and two unrecognised shapes, and the term minimum's skip, its read of a term at the minimum, its off value and two refusals — 16 cases)"
exit 0
