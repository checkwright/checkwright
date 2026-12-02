#!/usr/bin/env bash
# Behavioral test of the arms the one-pair good/bad harness cannot hold: the
# within-file switch turned on, the exclude knob dropping a file from the
# comparison, a symlink alias compared once, two links to distinct non-UTF-8
# targets compared as two files, an absolute glob reading a corpus outside the
# root, and the exit-3 refusal of an unreadable declared file.
#
# Run by the --run-gate-tests arm (any <tests-dir>/*.test.sh; must exit 0).
set -uo pipefail
source "$(dirname "${BASH_SOURCE[0]}")/../../gate-sdk/lib/test-hermetic.sh"

DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"   # canon-kit/
SANDBOX="$(mktemp -d)"
trap 'chmod -R u+rwx "$SANDBOX" 2>/dev/null; rm -rf "$SANDBOX"' EXIT

fails=0
covered=()
skipped=()

cat >"$SANDBOX/a.md" <<'EOF'
# A

The battery runs on every commit before it lands.

- The battery runs on every commit before it lands.
EOF
cat >"$SANDBOX/b.md" <<'EOF'
# B

A page of its own, with nothing in common.
EOF
cat >"$SANDBOX/gates.knobs" <<'EOF'
CANON_KIT_DUPLICATE_TEXT_GLOBS[] = *.md
CANON_KIT_DUPLICATE_TEXT_MIN_WORDS = 6
EOF

run() {  # $1..=extra env assignments; prints output, returns rc
    (cd "$SANDBOX" && gate_env CANON_KIT_KNOB_FILE="$SANDBOX/gates.knobs" "$@" \
        && gate_run check-duplicate-text "$DIR/checks" 2>&1)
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

out="$(run)"; rc=$?
check_case "within-file-off" 0 "no run of 6 words or more stated in two files" "$out" "$rc"

out="$(run CANON_KIT_DUPLICATE_TEXT_WITHIN_FILE=on)"; rc=$?
check_case "within-file-on" 1 "a.md:5: a run of 9 words first stated at a.md:3" "$out" "$rc"

cp "$SANDBOX/a.md" "$SANDBOX/c.md"
out="$(run)"; rc=$?
check_case "copy-compared" 1 "c.md:3: a run of 9 words first stated at a.md:3" "$out" "$rc"

printf '%s\n' 'CANON_KIT_DUPLICATE_TEXT_EXCLUDE[] = c.md' >>"$SANDBOX/gates.knobs"
out="$(run)"; rc=$?
check_case "exclude-drops-the-copy" 0 "DUPLICATE-TEXT: clean (2 file(s)" "$out" "$rc"

# A host whose ln copies rather than links proves nothing, so the alias is
# probed before it is asserted.
ln -s a.md "$SANDBOX/link.md" 2>/dev/null
if [[ ! -L "$SANDBOX/link.md" ]]; then
    echo "  SKIP [symlink-alias-compared-once]: this host made no symlink"
    skipped+=("symlink-alias-compared-once")
else
    out="$(run)"; rc=$?
    check_case "symlink-alias-compared-once" 0 "DUPLICATE-TEXT: clean (2 file(s)" "$out" "$rc"
fi
rm -f "$SANDBOX/link.md"

# Two links aimed at distinct targets whose names are not UTF-8 are two files.
# A host that refuses such a name, or makes no symlink, proves nothing, so both
# are probed before the case is asserted.
odd_a=$'\xff.txt' odd_b=$'\xfe.txt'
printf '# Odd\n\nA target behind a name that is not text keeps its own identity.\n' \
    >"$SANDBOX/$odd_a" 2>/dev/null && cp "$SANDBOX/$odd_a" "$SANDBOX/$odd_b" 2>/dev/null
ln -s "$odd_a" "$SANDBOX/odd-a.md" 2>/dev/null
ln -s "$odd_b" "$SANDBOX/odd-b.md" 2>/dev/null
if [[ ! -f "$SANDBOX/$odd_b" || ! -L "$SANDBOX/odd-a.md" || ! -L "$SANDBOX/odd-b.md" ]]; then
    echo "  SKIP [non-utf8-targets-are-two-files]: this host made no non-UTF-8 name or no symlink"
    skipped+=("non-utf8-targets-are-two-files")
else
    out="$(run)"; rc=$?
    check_case "non-utf8-targets-are-two-files" 1 "odd-b.md:3: a run of 13 words first stated at odd-a.md:3" "$out" "$rc"
fi
rm -f "$SANDBOX/odd-a.md" "$SANDBOX/odd-b.md" "$SANDBOX/$odd_a" "$SANDBOX/$odd_b"

# An absolute glob in the overlay reads a corpus outside the root, and a finding
# names each file by its absolute path. Under Git Bash the binary is a native
# Windows program, so the scratch path is spelled in the mixed dialect it reads.
spell() { if command -v cygpath >/dev/null 2>&1; then cygpath -m "$1"; else printf '%s' "$1"; fi; }
AWAY="$(spell "$(mktemp -d)")"
trap 'chmod -R u+rwx "$SANDBOX" 2>/dev/null; rm -rf "$SANDBOX" "$AWAY"' EXIT
printf '%s\n' "CANON_KIT_DUPLICATE_TEXT_GLOBS[] = $AWAY/*.md" >"$SANDBOX/away.local.knobs"
cp "$SANDBOX/a.md" "$AWAY/x.md"
cp "$SANDBOX/a.md" "$AWAY/y.md"
out="$(run CANON_KIT_LOCAL_KNOB_FILE="$SANDBOX/away.local.knobs")"; rc=$?
check_case "absolute-glob-red" 1 "$AWAY/y.md:3: a run of 9 words first stated at $AWAY/x.md:3" "$out" "$rc"
cp "$SANDBOX/b.md" "$AWAY/y.md"
out="$(run CANON_KIT_LOCAL_KNOB_FILE="$SANDBOX/away.local.knobs")"; rc=$?
check_case "absolute-glob-green" 0 "DUPLICATE-TEXT: clean (2 file(s)" "$out" "$rc"

# A tree where the sandbox owner can read what it just made unreadable proves
# nothing, so the refusal is probed before it is asserted.
chmod 000 "$SANDBOX/b.md"
if cat "$SANDBOX/b.md" >/dev/null 2>&1; then
    echo "  SKIP [unreadable-file-fails-closed]: this user reads a 0000 file"
    skipped+=("unreadable-file-fails-closed")
else
    out="$(run)"; rc=$?
    check_case "unreadable-file-fails-closed" 3 "b.md" "$out" "$rc"
fi

if [[ "$fails" -gt 0 ]]; then
    echo "check-duplicate-text.test.sh: $fails case(s) failed"
    exit 1
fi
ran="$(printf ' + %s' "${covered[@]}")"
skip=""
[[ "${#skipped[@]}" -gt 0 ]] && skip="; skipped: $(printf '%s ' "${skipped[@]}")"
echo "check-duplicate-text.test.sh: clean (${ran# + }${skip% })"
exit 0
