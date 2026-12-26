#!/usr/bin/env bash
# Behavioral test of check-audit-roster — the scenarios the one-pair good/bad harness cannot hold.
# The fixture pair drives the gate through its hermetic file argument, which asserts the grammar,
# the cap and class uniqueness, because a fixture's iteration names nothing in the host's state
# file. This file covers the bare (configured-roster) mode in a sandbox: assertion D against a
# real queue header and state file, a past iteration's last left unchecked, the two inert
# shapes (an empty knob, a header-only roster), a set and absent roster, and the line cap at `off`,
# which the pair cannot set beside its own default. Assertion E runs in a sandbox repository,
# since a fixture's prompt and paths name nothing in the host's index.
#
# Run by the --run-gate-tests arm (any <tests-dir>/*.test.sh; must exit 0).
set -uo pipefail
source "$(dirname "${BASH_SOURCE[0]}")/../../gate-sdk/lib/test-hermetic.sh"

DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"   # lifecycle-kit/
SANDBOX="$(mktemp -d)"
trap 'rm -rf "$SANDBOX"' EXIT

fails=0

check_case() {  # $1=label  $2=dir  $3=roster knob value  $4=want-rc  $5=want-substring
    local out rc
    out="$(cd "$2" && LIFECYCLE_KIT_AUDIT_ROSTER_FILE="$3" gate_run check-audit-roster "$DIR/checks" 2>&1)"; rc=$?
    if [[ "$rc" -ne "$4" ]]; then
        echo "  FAIL [$1]: want exit $4, got $rc -- $out"; fails=$((fails + 1)); return
    fi
    if [[ -n "$5" ]] && ! grep -qF -- "$5" <<<"$out"; then
        echo "  FAIL [$1]: exit $rc OK but output lacks '$5':"; printf '    %s\n' "$out"
        fails=$((fails + 1))
    fi
}

seed_tree() {  # $1=dir  $2=stamped stage -> a queue naming iteration 'live-cut' and one stamp
    mkdir -p "$1/.workflow"
    printf '# queue\n\n## Iteration: live-cut\n' >"$1/TASK-QUEUE.md"
    printf 'header\n---\nlive-cut %s sid 2026-01-02 abcdef1\n' "$2" >"$1/.workflow/WORKFLOW-STATE.txt"
}

write_roster() {  # $1=dir  $2=last value
    cat >"$1/roster.txt" <<EOF
# contract: lifecycle-kit/SPEC.md §The audit roster

class: stale-identifier
scope: a path cited as live after it was deleted
due: an iteration that deletes a tracked path
last: $2
corpus: git grep -n retired
hits: 1
declined: none
EOF
}

# --- D holds: the current iteration's last names a stage the state file stamped ---
held="$SANDBOX/held"; mkdir -p "$held"
seed_tree "$held" close
write_roster "$held" "live-cut close"
check_case "stamp-holds" "$held" roster.txt 0 "1 current-iteration last stamp(s) checked"

# --- D reds: the named stage never ran this iteration (the pre-stamp claiming close) ---
claimed="$SANDBOX/claimed"; mkdir -p "$claimed"
seed_tree "$claimed" build
write_roster "$claimed" "live-cut close"
check_case "stamp-missing" "$claimed" roster.txt 1 "the named stage never ran this iteration"

# --- a non-close stage that did stamp is admitted: close reads it as a pre-stamp ---
pre="$SANDBOX/pre-stamp"; mkdir -p "$pre"
seed_tree "$pre" build
write_roster "$pre" "live-cut build"
check_case "pre-stamp-admitted" "$pre" roster.txt 0 "1 current-iteration last stamp(s) checked"

# --- a past iteration's last is not checked: the boundary truncated its stamps ---
past="$SANDBOX/past"; mkdir -p "$past"
seed_tree "$past" build
write_roster "$past" "earlier-cut close"
check_case "past-iteration" "$past" roster.txt 0 "0 current-iteration last stamp(s) checked"

# --- the inert shapes ---
inert="$SANDBOX/inert"; mkdir -p "$inert"
seed_tree "$inert" build
check_case "empty-knob" "$inert" "" 0 "no roster configured"
printf '# contract: lifecycle-kit/SPEC.md §The audit roster\n' >"$inert/header.txt"
check_case "header-only" "$inert" header.txt 0 "no class block"

# --- a set roster that is absent is refused, never inert ---
check_case "absent-roster" "$inert" roster.txt 2 "LIFECYCLE_KIT_AUDIT_ROSTER_FILE names nothing on disk: roster.txt"

# --- the line cap at `off`: an over-long line reds at the default and is clean at off ---
long="$SANDBOX/long"; mkdir -p "$long"
seed_tree "$long" close
write_roster "$long" "live-cut close"
printf '\nclass: long-scope\nscope: %s\ndue: d\nlast: never\n' "$(printf '%1600s' '' | tr ' ' x)" >>"$long/roster.txt"
check_case "cap-default-reds" "$long" roster.txt 1 "over the 1500-byte cap"
out="$(cd "$long" && LIFECYCLE_KIT_AUDIT_ROSTER_FILE=roster.txt LIFECYCLE_KIT_AUDIT_ROSTER_LINE_CAP=off \
    gate_run check-audit-roster "$DIR/checks" 2>&1)"; rc=$?
if [[ "$rc" -ne 0 ]] || ! grep -qF "no line cap set" <<<"$out"; then
    echo "  FAIL [cap-off-clean]: want exit 0 naming no line cap, got $rc -- $out"; fails=$((fails + 1))
fi

# --- assertion E in a sandbox repository: a prompt and pathspecs resolved in the index, and a
# timed last with stage '-' that D skips ---
write_named() {  # $1=dir  $2=prompt  $3=paths
    cat >"$1/roster.txt" <<EOF
# contract: lifecycle-kit/SPEC.md §The audit roster

class: scheduled-sweep
scope: a class a scheduler runs from its own prompt
due: 168h, event:release-prep
prompt: $2
paths: $3
last: live-cut - 2026-11-20T09:00:00Z
corpus: surfaces: src
hits: 0
declined: none
EOF
}
named="$SANDBOX/named"; mkdir -p "$named/src" "$named/audits"
git init -q "$named"
seed_tree "$named" build
printf 'read the class block\n' >"$named/audits/sweep.md"
printf 'x\n' >"$named/src/a.txt"
git -C "$named" add audits/sweep.md src/a.txt
printf 'never added\n' >"$named/audits/untracked.md"
write_named "$named" audits/sweep.md "src 'src/*.txt'"
check_case "e-resolves" "$named" roster.txt 0 "0 current-iteration last stamp(s) checked against the state file, 3 prompt or pathspec name(s) resolved"
write_named "$named" audits/untracked.md src
check_case "e-untracked-prompt" "$named" roster.txt 1 "prompt names audits/untracked.md, which the index does not track"
write_named "$named" src src
check_case "e-directory-prompt" "$named" roster.txt 1 "prompt names src, which the index does not track as a file"
write_named "$named" audits/sweep.md "src lib"
check_case "e-pathspec-matches-nothing" "$named" roster.txt 1 "paths pathspec 'lib' matches no tracked path"
# spec: lifecycle-kit/SPEC.md §check-audit-roster — a name outside the repository is a finding, never a failed git read
outside="$(cd "$SANDBOX" && pwd -P)/nowhere"
write_named "$named" audits/sweep.md "src $outside"
check_case "e-path-outside" "$named" roster.txt 1 "roster.txt:7: paths pathspec '$outside' matches no tracked path"
write_named "$named" "$outside" src
check_case "e-prompt-outside" "$named" roster.txt 1 "roster.txt:6: prompt names $outside, which the index does not track as a file"
write_named "$named" audits/sweep.md "$(git -C "$named" rev-parse --show-toplevel)/src"
check_case "e-absolute-path-inside" "$named" roster.txt 0 "2 prompt or pathspec name(s) resolved"
git -C "$named" update-index --add --cacheinfo 160000,0123456789abcdef0123456789abcdef01234567,vendored
write_named "$named" vendored src
check_case "e-submodule-prompt" "$named" roster.txt 1 "prompt names vendored, which the index does not track as a file"

# spec: gate-sdk/SPEC.md §Layout and configuration — a designated project's roster is judged from a tree
# holding none: its findings arrive with the designation, and the tree alone is refused.
work="$SANDBOX/work"; mkdir -p "$work"
git init -q "$work"
printf 'LIFECYCLE_KIT_AUDIT_ROSTER_FILE = roster.txt\n' >"$SANDBOX/named.knobs"
split_case() {  # $1=label  $2=want-rc  $3=want-substring  $4..=env assignments
    local label="$1" want="$2" sub="$3" out rc; shift 3
    out="$(cd "$work" && gate_env LIFECYCLE_KIT_KNOB_FILE="$SANDBOX/named.knobs" "$@" && gate_run check-audit-roster "$DIR/checks" 2>&1)"; rc=$?
    [[ "$rc" -eq "$want" && "$out" == *"$sub"* ]] \
        || { echo "  FAIL [$label]: want exit $want naming '$sub', got $rc -- $out"; fails=$((fails + 1)); }
}
split_case "split-undesignated-refused" 2 "LIFECYCLE_KIT_AUDIT_ROSTER_FILE names nothing on disk: roster.txt"
split_case "split-designated-judged" 1 "named/roster.txt:6: prompt names vendored" GATE_SDK_PROJECT="$named"
# spec: lifecycle-kit/SPEC.md §check-audit-roster — assertion E's two indexes: a name either tracks passes
write_named "$named" audits/sweep.md "src 'src/*.txt'"
split_case "split-holder-tracks" 0 "3 prompt or pathspec name(s) resolved" GATE_SDK_PROJECT="$named"
mkdir -p "$work/briefs" "$work/lib"
printf 'x\n' >"$work/briefs/run.md"; printf 'x\n' >"$work/lib/a.txt"
git -C "$work" add briefs/run.md lib/a.txt
write_named "$named" briefs/run.md "lib 'lib/*.txt'"
split_case "split-subject-tracks" 0 "3 prompt or pathspec name(s) resolved" GATE_SDK_PROJECT="$named"
write_named "$named" audits/sweep.md "src 'src/*.txt'"
cp -R "$named" "$work/nested"
split_case "split-holder-nested-in-the-subject" 0 "3 prompt or pathspec name(s) resolved" GATE_SDK_PROJECT="$work/nested"
write_named "$named" audits/untracked.md "src lib gone"
read_both="(read: the subject's index and that of $(git -C "$named" rev-parse --show-toplevel))"
split_case "split-neither-tracks-prompt" 1 "prompt names audits/untracked.md, which the index does not track as a file $read_both" GATE_SDK_PROJECT="$named"
split_case "split-neither-tracks-path" 1 "2 finding(s)" GATE_SDK_PROJECT="$named"
split_case "split-neither-tracks-path-text" 1 "paths pathspec 'gone' matches no tracked path $read_both" GATE_SDK_PROJECT="$named"
work_top="$(git -C "$work" rev-parse --show-toplevel)"
write_named "$named" audits/sweep.md "$work_top/lib"
split_case "split-absolute-in-the-subject" 0 "2 prompt or pathspec name(s) resolved" GATE_SDK_PROJECT="$named"
write_named "$named" audits/sweep.md "$work_top/gone"
split_case "split-absolute-in-the-subject-untracked" 1 "paths pathspec '$work_top/gone' matches no tracked path $read_both" GATE_SDK_PROJECT="$named"

if [[ "$fails" -gt 0 ]]; then
    echo "check-audit-roster.test.sh: $fails case(s) failed"
    exit 1
fi
echo "check-audit-roster.test.sh: clean (assertion D held, missing, admitting a stamped pre-stamp and skipping a past iteration and a '-' stage; the empty-knob and header-only inert shapes, and a set roster that is absent refused; the line cap reds at its default and is skipped at off; assertion E resolving a prompt and pathspecs, red on an untracked prompt, on a tracked directory and a submodule root named as the prompt and on a pathspec matching nothing or a name outside the repository; a designated project's roster judged from a tree holding none, its names resolved in either index, a holder nested in the subject included, an absolute pathspec asked only of the tree it stands in, and red in neither, 27 cases)"
exit 0
