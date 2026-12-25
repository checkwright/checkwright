#!/usr/bin/env bash
# Behavioral test of check-merge-attrs — the scenarios the one-pair
# good/bad harness cannot hold. The good/bad fixture pair (--run-gate-tests)
# covers the reverse-direction safety edge (a merge=iteration-scoped attribute
# on a path outside the derived set); this file covers the forward direction (a
# derived surface with no attribute), the missing-file case, the union set's
# forward-missing (a union surface with no merge=union line) and its deliberate
# absence of a reverse edge (a merge=union line outside the derived set is legit
# consumer usage), and the end-to-end proof that the keep-ours driver resolves an
# attributed surface to the arriving (checked-out) side across a real two-branch merge;
# and a designated project, whose surfaces another repository holds.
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
    out="$(cd "$2" && gate_run check-merge-attrs "$DIR/checks" 2>&1)"; rc=$?
    if [[ "$rc" -ne "$3" ]]; then
        echo "  FAIL [$1]: want exit $3, got $rc -- $out"; fails=$((fails + 1)); return
    fi
    if [[ -n "$4" ]] && ! grep -qF -- "$4" <<<"$out"; then
        echo "  FAIL [$1]: exit $rc OK but output lacks '$4':"; printf '    %s\n' "$out"
        fails=$((fails + 1))
    fi
}

# --- forward direction: a derived surface with no attribute (default config: the
#     state + lesson-evidence files are always in the set) ---
fwd="$SANDBOX/forward"
mkdir -p "$fwd"
cat >"$fwd/.gitattributes" <<'EOF'
.workflow/WORKFLOW-STATE.txt merge=iteration-scoped
EOF
check_case "forward-missing-lesson" "$fwd" 1 "no merge=iteration-scoped attribute"

# --- missing .gitattributes entirely: every derived surface is unattributed ---
none="$SANDBOX/none"
mkdir -p "$none"
check_case "missing-gitattributes" "$none" 1 "the merge-supersede rule is unmechanized"

# --- forward direction, union set: the iteration-scoped lines are complete but the
#     inboxes carry no merge=union line (a filed bullet would be silently dropped) ---
uf="$SANDBOX/union-forward"
mkdir -p "$uf"
cat >"$uf/.gitattributes" <<'EOF'
.workflow/WORKFLOW-STATE.txt merge=iteration-scoped
.workflow/lesson-evidence.txt merge=iteration-scoped
EOF
check_case "union-forward-missing" "$uf" 1 "no merge=union attribute"

# --- a merge=union line on a path outside the derived union set is NOT flagged:
#     the git-native union driver is legitimate consumer usage (no reverse edge) ---
uok="$SANDBOX/union-extra-ok"
mkdir -p "$uok"
cat >"$uok/.gitattributes" <<'EOF'
.workflow/WORKFLOW-STATE.txt merge=iteration-scoped
.workflow/lesson-evidence.txt merge=iteration-scoped
.workflow/survey-record.md merge=iteration-scoped
.workflow/gap-inbox.md merge=union
.workflow/consult-items.md merge=union
CHANGELOG.md merge=union
EOF
check_case "union-reverse-legit" "$uok" 0 "MERGE-ATTRS: clean"

# --- the keep-ours driver resolves an attributed surface to the arriving side ---
# A real two-branch merge in a sandbox git repo: the driver definition is `true`
# (writes nothing, so %A — the checked-out/ours version — survives).
repo="$SANDBOX/repo"
mkdir -p "$repo/.workflow"
git -C "$repo" init -q
git -C "$repo" config merge.iteration-scoped.driver true
cat >"$repo/.gitattributes" <<'EOF'
.workflow/WORKFLOW-STATE.txt merge=iteration-scoped
EOF
printf 'iter-base state\n' >"$repo/.workflow/WORKFLOW-STATE.txt"
printf 'shared line\n' >"$repo/shared.txt"
git -C "$repo" add -A
git -C "$repo" -c user.email=t@t.invalid -c user.name=t commit -q -m base

git -C "$repo" checkout -q -b feature
printf 'iter-feature state\n' >"$repo/.workflow/WORKFLOW-STATE.txt"
printf 'shared line\nfeature addition\n' >"$repo/shared.txt"
git -C "$repo" -c user.email=t@t.invalid -c user.name=t commit -qam feature

git -C "$repo" checkout -q main 2>/dev/null || git -C "$repo" checkout -q master
printf 'iter-main state\n' >"$repo/.workflow/WORKFLOW-STATE.txt"
git -C "$repo" -c user.email=t@t.invalid -c user.name=t commit -qam main

# merge feature into the arriving (checked-out) main; the driver keeps ours on
# the attributed state file, ordinary three-way merge folds shared.txt.
git -C "$repo" -c user.email=t@t.invalid -c user.name=t merge -q --no-edit feature >/dev/null 2>&1
merged_state="$(cat "$repo/.workflow/WORKFLOW-STATE.txt")"
if [[ "$merged_state" != "iter-main state" ]]; then
    echo "  FAIL [driver-keeps-ours]: attributed state file resolved to '$merged_state', want 'iter-main state' (the arriving/ours side)"
    fails=$((fails + 1))
fi
if ! grep -qF 'feature addition' "$repo/shared.txt"; then
    echo "  FAIL [driver-keeps-ours]: the non-attributed shared.txt lost the feature-side three-way merge"
    fails=$((fails + 1))
fi

# --- a designated project's surfaces are attributed in the repository holding them, wherever it
#     stands, and --install-lifecycle writes them there: the subject's file carries none ---
work='' project='' top=''
split_case() {  # $1=label  $2=want-rc  $3=want-substring  $4..=NAME=VALUE
    local label="$1" want="$2" sub="$3" out rc; shift 3
    out="$(cd "$work" && gate_env "$@" && gate_run check-merge-attrs "$DIR/checks" 2>&1)"; rc=$?
    if [[ "$rc" -ne "$want" ]] || ! grep -qF -- "$sub" <<<"$out"; then
        echo "  FAIL [$label]: want exit $want carrying '$sub', got $rc -- $out"; fails=$((fails + 1))
    fi
}
for shape in sibling nested-project nested-worktree submodule-project nested-subject submodule-subject linked-worktree; do
    gate_pair "$SANDBOX/pair" "$shape"
    split_case "$shape: unattributed" 1 "$top/.gitattributes merge attributes are out of parity" GATE_SDK_PROJECT="$project"
    printf '# agents\n' >"$work/CLAUDE.md"
    out="$(cd "$work" && gate_env GATE_SDK_PROJECT="$project" && gate_arm_run --install-lifecycle CLAUDE.md 2>&1)" \
        || { echo "  FAIL [$shape: install]: $out"; fails=$((fails + 1)); }
    if grep -qs 'merge=' "$work/.gitattributes" || ! grep -qx '\.workflow/WORKFLOW-STATE.txt merge=iteration-scoped' "$project/.gitattributes"; then
        echo "  FAIL [$shape: install]: the attributes landed outside the holder's own file: $out"; fails=$((fails + 1))
    fi
    split_case "$shape: attributed in the holder" 0 "$top/.gitattributes" GATE_SDK_PROJECT="$project"
    grep -v WORKFLOW-STATE "$project/.gitattributes" >"$SANDBOX/attrs"; cp "$SANDBOX/attrs" "$project/.gitattributes"
    split_case "$shape: one line gone" 1 "no merge=iteration-scoped attribute (the merge-supersede rule is unmechanized for it): .workflow/WORKFLOW-STATE.txt" \
        GATE_SDK_PROJECT="$project"
done
# A row spelled absolute moves its one surface to the holder with no designation; the relative rows stay.
# Its directory must stand: an absent one has no second repository, so the file is the subject's.
gate_pair "$SANDBOX/pair" nested-project
grep -v WORKFLOW-STATE "$uok/.gitattributes" >"$work/.gitattributes"
printf '.workflow/WORKFLOW-STATE.txt merge=iteration-scoped\n' >"$project/.gitattributes"
split_case "an absolute row in an absent directory, undesignated" 1 "${project#"$work"/}/.workflow/WORKFLOW-STATE.txt" \
    LIFECYCLE_KIT_STATE_FILE="$project/.workflow/WORKFLOW-STATE.txt"
mkdir "$project/.workflow"
split_case "an absolute row, undesignated" 0 "$top/.gitattributes" LIFECYCLE_KIT_STATE_FILE="$project/.workflow/WORKFLOW-STATE.txt"
gate_pair "$SANDBOX/pair" outside-any-repository
split_case "outside any repository" 2 "the derived iteration-scoped supersede set is empty" GATE_SDK_PROJECT="$project"
gate_pair "$SANDBOX/pair" nested-project
rm -rf "$project/.git"; printf 'gitdir: %s/absent\n' "$SANDBOX" >"$project/.git"
split_case "nested project repository unreadable" 2 "marks a repository" GATE_SDK_PROJECT="$project"

if [[ "$fails" -gt 0 ]]; then
    echo "check-merge-attrs.test.sh: $fails case(s) failed"
    exit 1
fi
echo "check-merge-attrs.test.sh: clean (forward-missing + missing-file findings + union forward-missing + union reverse-legit + real two-branch keep-ours driver resolution, 5 cases, and a designated project attributed and judged in the repository holding it, wherever that repository stands)"
exit 0
