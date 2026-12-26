#!/usr/bin/env bash
# Behavioral test of the refusal axis the good/bad pair cannot hold: the pair
# fixes the over-vs-under axis (exit 1 vs exit 0) and always supplies a
# well-formed ceiling file, so neither case can express an absent file or an
# unparsable row. An absent file is exit 2 (the surface the consumer has not
# written) and an unparsable row exit 3 — a ratchet with no readable ceilings is
# a broken machine, not a clean tree — which run-gate-tests reads as a harness
# error from a bad/ tree, so it lives here. The sandbox is outside any git
# repository, so every case leaves CONTEXT_KIT_RATCHET_PATHS empty; the git arm
# is what the pair exercises.
#
# Run by the --run-gate-tests arm (any <tests-dir>/*.test.sh; must exit 0).
set -uo pipefail
source "$(dirname "${BASH_SOURCE[0]}")/../../gate-sdk/lib/test-hermetic.sh"

DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"   # context-kit/
SANDBOX="$(mktemp -d)"
trap 'rm -rf "$SANDBOX"' EXIT

fails=0

printf 'one\ntwo\n' >"$SANDBOX/CLAUDE.md"

cfg() {  # $1=name  $2=ceiling-file body writer already run
    cat >"$SANDBOX/$1.knobs" <<EOF
CONTEXT_KIT_SURFACES[] = $SANDBOX/CLAUDE.md
CONTEXT_KIT_CEILING_FILE = $SANDBOX/$1.txt
EOF
}

cfg absent            # no .txt written at all
cfg unparsable && printf '# contract: x\nnot-a-number CLAUDE.md\n' >"$SANDBOX/unparsable.txt"
cfg sized && printf '# contract: x\n7cp %s\n' "$SANDBOX/CLAUDE.md" >"$SANDBOX/sized.txt"
cfg narrowed && printf '# contract: x\n7cp %s\n99cp %s/gone.md\n' "$SANDBOX/CLAUDE.md" "$SANDBOX" >"$SANDBOX/narrowed.txt"
cfg legacy && printf '# contract: x\n2 %s\n' "$SANDBOX/CLAUDE.md" >"$SANDBOX/legacy.txt"

check_case() {  # $1=label  $2=want-rc  $3=want-substring  $4=config-name
    local label="$1" want="$2" sub="$3" name="$4"
    local out rc
    # spec: gate-sdk/SPEC.md §lib/test-hermetic.sh — the override is exported rather than passed
    # through `env`, because `env` cannot invoke the gate_run shell function
    out="$(export CONTEXT_KIT_KNOB_FILE="$SANDBOX/$name.knobs"; gate_run check-surface-ratchet "$DIR/checks" 2>&1)"; rc=$?
    if [[ "$rc" -ne "$want" ]]; then
        echo "  FAIL [$label]: want exit $want, got $rc -- $out"; fails=$((fails + 1)); return
    fi
    if [[ -n "$sub" ]] && ! grep -qF -- "$sub" <<<"$out"; then
        echo "  FAIL [$label]: exit $rc OK but output lacks '$sub':"; printf '    %s\n' "$out"
        fails=$((fails + 1))
    fi
}

# A ceiling file that is not there disarms the ratchet entirely, so it refuses
# rather than reporting a governed set nothing was compared against.
check_case "absent-ceiling-file-fails-closed" 2 "cannot read the ceiling file" absent

# A row the reader cannot parse is refused for the same reason one row down:
# dropping it would leave exactly that surface silently ungoverned.
check_case "unparsable-row-fails-closed" 3 "unparsable ceiling row" unparsable

# A row in the retired line unit carries no code-point figure, so it is refused with the re-stamp
# named rather than compared as if its number were code points.
check_case "line-unit-row-fails-closed" 3 "--emit always-loaded --ceiling" legacy

# The floor the refusals sit on: a well-formed file over a surface at its
# ceiling is clean, so the refusals above are the grammar failing and not the rule.
check_case "well-formed-ceiling-is-clean" 0 "SURFACE-RATCHET: clean (1 governed file" sized

# A row whose file is gone is a narrowing, and a ratchet that redded on a
# deleted surface would add a violation by removing one.
check_case "row-for-an-absent-file-is-ignored" 0 "SURFACE-RATCHET: clean (1 governed file" narrowed

# A configured surface naming no file is refused, never counted as zero: the gate, the ceiling
# writer and the bare meter each exit 2, and the writer leaves the ceiling it would have rewritten.
cat >"$SANDBOX/missing.knobs" <<EOF
CONTEXT_KIT_SURFACES[] = $SANDBOX/AGENTS.md
CONTEXT_KIT_CEILING_FILE = $SANDBOX/missing.txt
EOF
printf '# contract: x\n7cp %s\n' "$SANDBOX/AGENTS.md" >"$SANDBOX/missing.txt"
cp "$SANDBOX/missing.txt" "$SANDBOX/missing.before"
check_case "missing-surface-is-refused" 2 "$SANDBOX/AGENTS.md" missing
check_arm() {  # $1=label  $2=want-rc  $3=want-substring  $4=config-name  $5.. = meter mode
    local label="$1" want="$2" sub="$3" name="$4" out rc
    shift 4
    out="$(export CONTEXT_KIT_KNOB_FILE="$SANDBOX/$name.knobs"; gate_arm_run --emit always-loaded "$@" 2>&1)"; rc=$?
    if [[ "$rc" -ne "$want" ]] || ! grep -qF -- "$sub" <<<"$out"; then
        echo "  FAIL [$label]: want exit $want naming '$sub', got $rc -- $out"; fails=$((fails + 1))
    fi
}
check_arm "missing-surface-ceiling-writer-is-refused" 2 "$SANDBOX/AGENTS.md" missing --ceiling
cmp -s "$SANDBOX/missing.txt" "$SANDBOX/missing.before" \
    || { echo "  FAIL [missing-surface-ceiling-writer-writes-nothing]: the ceiling file changed"; fails=$((fails + 1)); }
check_arm "missing-surface-meter-is-refused" 2 "$SANDBOX/AGENTS.md" missing

# A surface behind a directory the lookup cannot search is input, not absent.
locked=skipped
if [[ "$(id -u)" != 0 ]] && mkdir -p "$SANDBOX/locked" && : >"$SANDBOX/locked/CLAUDE.md" && chmod 000 "$SANDBOX/locked"; then
    locked=run
    cat >"$SANDBOX/unsearchable.knobs" <<EOF
CONTEXT_KIT_SURFACES[] = $SANDBOX/locked/CLAUDE.md
CONTEXT_KIT_CEILING_FILE = $SANDBOX/sized.txt
EOF
    check_case "unsearchable-surface-is-input" 3 "$SANDBOX/locked/CLAUDE.md" unsearchable
    chmod 700 "$SANDBOX/locked"
else
    echo "  SKIP [unsearchable-surface-is-input]: this account reads past a directory's permissions, so no surface is unreachable; the case declares the skip."
fi

# An indexed knob exported in the environment is refused naming the overlay that would set it,
# never dropped unread.
: >"$SANDBOX/overlay.local.knobs"
out="$(export CONTEXT_KIT_KNOB_FILE="$SANDBOX/sized.knobs" CONTEXT_KIT_LOCAL_KNOB_FILE="$SANDBOX/overlay.local.knobs" CONTEXT_KIT_SURFACES="$SANDBOX/CLAUDE.md"; gate_run check-surface-ratchet "$DIR/checks" 2>&1)"; rc=$?
if [[ "$rc" -ne 2 ]] || ! grep -qF -- "$SANDBOX/overlay.local.knobs" <<<"$out"; then
    echo "  FAIL [exported-indexed-knob-is-refused]: want exit 2 naming the overlay, got $rc -- $out"; fails=$((fails + 1))
fi

# A ceiling file a merge left conflicted is refused by the gate, and the writer, which reads no old
# row, re-stamps it to exactly what it writes over a well-formed one.
cfg conflicted
printf '# contract: x\n<<<<<<< ours\n7cp %s\n=======\n9cp %s\n>>>>>>> theirs\n' "$SANDBOX/CLAUDE.md" "$SANDBOX/CLAUDE.md" >"$SANDBOX/conflicted.txt"
check_case "conflicted-ceiling-file-fails-closed" 3 "unparsable ceiling row" conflicted
cfg wellformed && printf '# contract: x\n7cp %s\n' "$SANDBOX/CLAUDE.md" >"$SANDBOX/wellformed.txt"
check_arm "writer-over-a-conflicted-ceiling-file-succeeds" 0 "surface ceiling updated: 1 governed file(s)" conflicted --ceiling
check_arm "writer-over-a-well-formed-ceiling-file-succeeds" 0 "surface ceiling updated: 1 governed file(s)" wellformed --ceiling
cmp -s "$SANDBOX/conflicted.txt" "$SANDBOX/wellformed.txt" \
    || { echo "  FAIL [writer-ignores-the-old-ceiling-file]: the two re-stamps differ"; fails=$((fails + 1)); }
check_case "re-stamped-conflicted-ceiling-file-is-clean" 0 "SURFACE-RATCHET: clean (1 governed file" conflicted

# The hook command, whose output no ceiling row counts, runs for the bare meter and not for the writer.
printf 'echo ran >>"%s"\n' "$SANDBOX/hook.ran" >"$SANDBOX/hook.sh"
cfg hooked
printf 'CONTEXT_KIT_HOOK_CMD[] = %s\n' bash "$SANDBOX/hook.sh" >>"$SANDBOX/hooked.knobs"
check_arm "writer-under-a-hook-command" 0 "surface ceiling updated: 1 governed file(s)" hooked --ceiling
[[ ! -e "$SANDBOX/hook.ran" ]] || { echo "  FAIL [writer-runs-no-hook-command]: the writer ran it"; fails=$((fails + 1)); }
check_arm "meter-under-a-hook-command" 0 "always-loaded: " hooked
[[ -e "$SANDBOX/hook.ran" ]] || { echo "  FAIL [meter-runs-the-hook-command]: the meter ran nothing"; fails=$((fails + 1)); }

if [[ "$fails" -gt 0 ]]; then
    echo "check-surface-ratchet.test.sh: $fails case(s) failed"
    exit 1
fi
echo "check-surface-ratchet.test.sh: clean (absent file exit 2, unparsable row and line-unit row exit 3, well-formed file clean, stale row ignored, missing surface exit 2 in the gate, the writer and the meter, unsearchable surface $locked, exported indexed knob exit 2, the writer running no hook command)"
exit 0
