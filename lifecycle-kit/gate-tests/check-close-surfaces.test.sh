#!/usr/bin/env bash
# Behavioral test of check-close-surfaces over real git repos — the
# three assertions the good/bad pair cannot reach. A fixture case dir cannot ship
# a gitignored member: `git check-ignore` never reports a tracked path, and a
# fixture file must be tracked to survive a clone. So the capture-tier half —
# assertion A (an undeclared capture surface), assertion C (a declared one
# with no reclaim command, inside or outside the workflow dir) and assertion D
# (a reclaim that truncates) — is exercised in sandbox repos here, the
# check-merge-attrs / check-exec-bit precedent. The pair covers assertion B.
# A designated project, a second repository, is exercised here too.
#
# Run by the --run-gate-tests arm (any <tests-dir>/*.test.sh; must exit 0).
set -uo pipefail
source "$(dirname "${BASH_SOURCE[0]}")/../../gate-sdk/lib/test-hermetic.sh"

DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"   # lifecycle-kit/
SANDBOX="$(mktemp -d)"
trap 'rm -rf "$SANDBOX"' EXIT

fails=0

check_case() {  # $1=label  $2=dir  $3=want-rc  $4=want-substring
    local out rc
    out="$(gate_run check-close-surfaces "$DIR/checks" "$2" 2>&1)"; rc=$?
    if [[ "$rc" -ne "$3" ]]; then
        echo "  FAIL [$1]: want exit $3, got $rc -- $out"; fails=$((fails + 1)); return
    fi
    if [[ -n "$4" ]] && ! grep -qF -- "$4" <<<"$out"; then
        echo "  FAIL [$1]: exit $rc OK but output lacks '$4':"; printf '    %s\n' "$out"
        fails=$((fails + 1))
    fi
}

# lib/test-hermetic.sh pins LIFECYCLE_KIT_KNOB_FILE to an empty file, so these
# cases run on the kit's default declaration glob; the good/bad pair is what
# exercises a consumer-set LIFECYCLE_KIT_CLOSE_SURFACE_GLOBS.
seed_repo() {  # $1=dir  $2=declaration body (may be empty)
    mkdir -p "$1/.workflow" "$1/owners"
    git -C "$1" init -q
    printf '.workflow/*.log\n' >"$1/.gitignore"
    printf 'a capture line\n' >"$1/.workflow/capture.log"
    printf '# The owner\n\n%s\n' "$2" >"$1/owners/SPEC.md"
    git -C "$1" add -A
    git -C "$1" -c user.email=t@t.invalid -c user.name=t commit -q -m base
}

# --- assertion A: a gitignored workflow member nobody declared ---
undecl="$SANDBOX/undeclared"
seed_repo "$undecl" ""
check_case "undeclared-capture" "$undecl" 1 "with no 'close-surface:' declaration"

# --- assertion C: the capture surface is declared, but names no reclaim ---
noreclaim="$SANDBOX/noreclaim"
seed_repo "$noreclaim" "close-surface: .workflow/capture.log advisory"
check_case "capture-without-reclaim" "$noreclaim" 1 "names no reclaim= command"

# --- assertion D: the reclaim is named, but truncates rather than rotates ---
truncating="$SANDBOX/truncating"
seed_repo "$truncating" "close-surface: .workflow/capture.log advisory reclaim=: > .workflow/capture.log"
check_case "capture-reclaimed-by-truncation" "$truncating" 1 "reclaim does not rotate the log"

# --- all satisfied: declared, moded, reclaimed by rotation ---
ok="$SANDBOX/ok"
seed_repo "$ok" "close-surface: .workflow/capture.log advisory reclaim=run-gates.sh --emit capture-drain .workflow/capture.log"
check_case "capture-declared-and-reclaimed" "$ok" 0 "CLOSE-SURFACES: clean"

# --- assertion C reads <tracking>: a gitignored declared path outside the workflow dir, no reclaim ---
outside="$SANDBOX/outside"
seed_repo "$outside" $'close-surface: .workflow/capture.log advisory reclaim=run-gates.sh --emit capture-drain .workflow/capture.log\nclose-surface: notes/scratch.log advisory'
printf 'notes/\n' >>"$outside/.gitignore"
mkdir -p "$outside/notes"; printf 'x\n' >"$outside/notes/scratch.log"
check_case "ignored-outside-workflow-without-reclaim" "$outside" 1 "'close-surface: notes/scratch.log' is capture-tier"

# --- a declared log's drain companions fold into its row; a drain beside no declared log does not ---
drained="$SANDBOX/drained"
seed_repo "$drained" "close-surface: .workflow/capture.log advisory reclaim=run-gates.sh --emit capture-drain .workflow/capture.log"
printf '.workflow/*.drain\n.workflow/*.drain.part\n' >>"$drained/.gitignore"
printf 'a drained line\n' >"$drained/.workflow/capture.log.drain"
printf 'a crashed line\n' >"$drained/.workflow/capture.log.drain.part"
check_case "declared-log-with-drain" "$drained" 0 "CLOSE-SURFACES: clean"
printf 'x\n' >"$drained/.workflow/stray.log.drain"
check_case "drain-of-undeclared-log" "$drained" 1 ".workflow/stray.log.drain"

# --- a vendored kit root: no SPEC.md, its declarations carried beside it ---
vendored="$SANDBOX/vendored"
seed_repo "$vendored" ""
rm "$vendored/owners/SPEC.md"
mkdir -p "$vendored/vendored-kit"
printf '# carried\nclose-surface: .workflow/capture.log advisory reclaim=run-gates.sh --emit capture-drain .workflow/capture.log\n' >"$vendored/vendored-kit/close-surfaces.txt"
# run from the tree's root, as the battery runs: the override's relative entry resolves against
# the working directory, and an entry naming nothing there is refused
pushd "$vendored" >/dev/null || exit 2
GATE_SDK_KIT_DIRS=vendored-kit check_case "vendored-root-carried" "$vendored" 0 "CLOSE-SURFACES: clean"
rm "$vendored/vendored-kit/close-surfaces.txt"
GATE_SDK_KIT_DIRS=vendored-kit check_case "vendored-root-without-carry" "$vendored" 1 ".workflow/capture.log: capture-tier workflow member with no 'close-surface:' declaration"
popd >/dev/null || exit 2

# --- an ignore line names a workflow member no run has written: undeclared reds, declared is clean;
#     a glob line and a bare name in the root ignore file name no member ---
unwritten="$SANDBOX/unwritten"
seed_repo "$unwritten" "close-surface: .workflow/capture.log advisory reclaim=run-gates.sh --emit capture-drain .workflow/capture.log"
printf '.workflow/pending.log\n.workflow/*.pending\nbare-root.log\n' >>"$unwritten/.gitignore"
check_case "ignore-line-member-undeclared" "$unwritten" 1 ".workflow/pending.log: capture-tier workflow member with no 'close-surface:' declaration"
row="$(gate_arm_run --emit close-surfaces "$unwritten" 2>&1)"
if ! grep -qF -- $'.workflow/pending.log\t(undeclared)\t-\t-\tabsent\tignored' <<<"$row"; then
    echo "  FAIL [ignore-line-member-row]: the unwritten member's row is not absent and ignored:"; printf '    %s\n' "$row"
    fails=$((fails + 1))
fi
if grep -qE -- 'pending$|bare-root' <<<"$row"; then
    echo "  FAIL [ignore-line-filter]: a glob line or a root bare name was read as a member:"; printf '    %s\n' "$row"
    fails=$((fails + 1))
fi
printf 'close-surface: .workflow/pending.log advisory reclaim=run-gates.sh --emit capture-drain .workflow/pending.log\n' >>"$unwritten/owners/SPEC.md"
check_case "ignore-line-member-declared" "$unwritten" 0 "CLOSE-SURFACES: clean"

# --- a designated project's capture file, ignored by the repository holding it, is that repository's
#     member wherever it stands: undeclared it is a finding under the path the holder gives it ---
work='' project=''
for shape in sibling nested-project nested-worktree submodule-project nested-subject submodule-subject linked-worktree; do
    gate_pair "$SANDBOX/pair" "$shape"
    mkdir -p "$project/.workflow"
    printf '.workflow/held.log\n' >"$project/.gitignore"
    printf 'x\n' >"$project/.workflow/held.log"
    out="$(cd "$work" && gate_env GATE_SDK_PROJECT="$project" && gate_run check-close-surfaces "$DIR/checks" 2>&1)"; rc=$?
    if [[ "$rc" -ne 1 ]] || ! grep -qE '(^|[^/])\.workflow/held\.log' <<<"$out"; then
        echo "  FAIL [$shape: the holder's capture file]: want exit 1 naming .workflow/held.log, got $rc -- $out"; fails=$((fails + 1))
    fi
done

if [[ "$fails" -gt 0 ]]; then
    echo "check-close-surfaces.test.sh: $fails case(s) failed"
    exit 1
fi
echo "check-close-surfaces.test.sh: clean (undeclared capture, declared-without-reclaim, a truncating reclaim, the satisfied case, a gitignored declared path outside the workflow dir, a declared log's drain folded into its row, a drain beside no declared log reported, a vendored kit root read clean through its carried declarations and undeclared without them, and an unwritten ignore-line member undeclared and declared with its glob and root-bare-name neighbours read as no member, 13 cases, and a designated project's member named as the repository holding it names it)"
exit 0
