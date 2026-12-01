#!/usr/bin/env bash
# Behavioral test of check-authority-claim over sandbox trees — the cases the
# good/bad pair cannot spell. A pair is a plain directory, never a repository
# with history, so arm A's existence test over the record's history needs a
# sandbox repo: a ruling declared and then retired still discharges a claim
# naming it, and the same tree with no history reds. The pair asserts one exit
# code per case, so the exit-2 contradiction and the inert default live here,
# beside a reasonless valve standing alone.
#
# Run by the --run-gate-tests arm (any <tests-dir>/*.test.sh; must exit 0).
set -uo pipefail
source "$(dirname "${BASH_SOURCE[0]}")/../../gate-sdk/lib/test-hermetic.sh"

DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"   # lifecycle-kit/
SANDBOX="$(mktemp -d)"
trap 'rm -rf "$SANDBOX"' EXIT

fails=0

check_case() {  # $1=label  $2=tree  $3=config  $4=want-rc  $5=want-substring
    local out rc
    out="$(cd "$2" && gate_env LIFECYCLE_KIT_KNOB_FILE="$SANDBOX/$3" \
        && gate_run check-authority-claim "$DIR/checks" . 2>&1)"; rc=$?
    if [[ "$rc" -ne "$4" ]]; then
        echo "  FAIL [$1]: want exit $4, got $rc -- $out"; fails=$((fails + 1)); return
    fi
    if [[ -n "$5" ]] && ! grep -qF -- "$5" <<<"$out"; then
        echo "  FAIL [$1]: exit $rc OK but output lacks '$5':"; printf '    %s\n' "$out"
        fails=$((fails + 1))
    fi
}

cat >"$SANDBOX/bound.knobs" <<'EOF'
LIFECYCLE_KIT_AUTHORITY_CLAIM_GLOBS[] = notes/*.md
LIFECYCLE_KIT_RULING_RECORD = ledger.md
LIFECYCLE_KIT_RULING_CLAIM_RE[] = operator[- ]ruled
EOF

cat >"$SANDBOX/no-record.knobs" <<'EOF'
LIFECYCLE_KIT_AUTHORITY_CLAIM_GLOBS[] = notes/*.md
LIFECYCLE_KIT_RULING_CLAIM_RE[] = operator[- ]ruled
EOF

: >"$SANDBOX/inert.knobs"

seed_tree() {  # $1=dir
    mkdir -p "$1/notes"
    printf '# Ledger\n\nThe freeze holds.\n\nruling: release freeze\n' >"$1/ledger.md"
    printf '# Notes\n\nThe operator ruled the release freeze, which shaped the order.\n' >"$1/notes/history.md"
}

commit_all() {  # $1=dir  $2=message
    git -C "$1" add -A
    git -C "$1" -c user.email=t@t.invalid -c user.name=t commit -q -m "$2"
}

# --- arm A: a ruling declared and then retired in history still discharges ---
retired="$SANDBOX/retired"
seed_tree "$retired"
git -C "$retired" init -q
commit_all "$retired" declare
printf '# Ledger\n\nNo ruling stands.\n' >"$retired/ledger.md"
commit_all "$retired" retire
check_case "retired-ruling-discharges" "$retired" bound.knobs 0 "AUTHORITY-CLAIM: clean"

# --- arm A: the same tree with no history: the live record never held it ---
nohistory="$SANDBOX/nohistory"
seed_tree "$nohistory"
printf '# Ledger\n\nNo ruling stands.\n' >"$nohistory/ledger.md"
check_case "never-held-ruling-reds" "$nohistory" bound.knobs 1 "[A] a ruling claimed that the ruling record never held"

# --- fail-closed: a bound ruling pattern with no record contradicts itself ---
check_case "claim-without-record" "$retired" no-record.knobs 2 "LIFECYCLE_KIT_RULING_RECORD is empty"

# --- the valve: a reasonless one is itself a finding and holds nothing ---
reasonless="$SANDBOX/reasonless"
seed_tree "$reasonless"
printf '# Notes\n\n<!-- authority-claim-exempt: -->\nThe transcript says the operator ruled it.\n' >"$reasonless/notes/history.md"
check_case "reasonless-valve" "$reasonless" bound.knobs 1 "'authority-claim-exempt:' carries no reason"

# --- the inert default: no pattern bound asserts nothing ---
check_case "inert-default" "$nohistory" inert.knobs 0 "not applicable: no claim pattern bound"

if [[ "$fails" -gt 0 ]]; then
    echo "check-authority-claim.test.sh: $fails failure(s)"
    exit 1
fi
echo "check-authority-claim.test.sh: all 5 cases passed"
