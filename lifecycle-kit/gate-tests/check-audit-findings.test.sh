#!/usr/bin/env bash
# Behavioral test of check-audit-findings — the scenarios the one-pair good/bad harness cannot hold.
# The fixture pair drives the gate through its hermetic file arguments, which assert the shape and
# the verdict against the default set, because a fixture's rev names nothing in the host's tree.
# This file drives the tree assertion (C) through --tree in a sandbox repository: a real rev and
# line, an absent rev, a path absent at rev, a line past the file's end, a class the roster lacks
# and a class-declared verdict set; no repository, an unborn HEAD and a shallow clone lacking rev,
# each reading the working tree; a feature subject against a sandbox kit's roster; the paths that select the gate; a set severity list's word on each note; it also covers bare mode's inert shape and its tracked corpus.
#
# Run by the --run-gate-tests arm (any <tests-dir>/*.test.sh; must exit 0).
set -uo pipefail
source "$(dirname "${BASH_SOURCE[0]}")/../../gate-sdk/lib/test-hermetic.sh"

DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"   # lifecycle-kit/
SANDBOX="$(mktemp -d)"
trap 'rm -rf "$SANDBOX"' EXIT

fails=0

check_case() {  # $1=label  $2=want-rc  $3=want-substring  $4.. = NAME=VALUE env then -- then gate args
    local label="$1" want="$2" sub="$3" out rc
    shift 3
    local -a env=()
    while [[ $# -gt 0 && "$1" != "--" ]]; do env+=("$1"); shift; done
    shift
    out="$(cd "${at:-$repo}" && gate_env "${env[@]}" && gate_run check-audit-findings "$DIR/checks" "$@" 2>&1)"; rc=$?
    if [[ "$rc" -ne "$want" ]]; then
        echo "  FAIL [$label]: want exit $want, got $rc -- $out"; fails=$((fails + 1)); return
    fi
    if [[ -n "$sub" ]] && ! grep -qF -- "$sub" <<<"$out"; then
        echo "  FAIL [$label]: exit $rc OK but output lacks '$sub':"; printf '    %s\n' "$out"
        fails=$((fails + 1))
    fi
}

repo="$SANDBOX/repo"
mkdir -p "$repo/docs" "$repo/.workflow" "$repo/audits"
git init -q "$repo"
printf 'one\ntwo\nthree\n' >"$repo/docs/guide.md"
cat >"$repo/roster.txt" <<'EOF'
# contract: lifecycle-kit/SPEC.md §The audit roster

class: stale-identifier
scope: a path cited as live after it was deleted
due: 168h
last: never

class: declared-set
scope: a class declaring its own verdict words
due: event:release-prep
verdicts: pass fail
last: never
EOF
git -C "$repo" add docs/guide.md roster.txt
git -C "$repo" -c user.email=t@example.invalid -c user.name=t -c commit.gpgsign=false commit -q -m seed
rev="$(git -C "$repo" rev-parse HEAD)"
absent="0123456789abcdef0123456789abcdef01234567"

record() {  # $1=file  $2=class  $3=rev  $4=verdict  $5..=finding values
    local f="$1"
    printf '# audit-findings v1\nclass: %s\nrev: %s\nverdict: %s\n' "$2" "$3" "$4" >"${at:-$repo}/$f"
    shift 4
    local x
    for x in "$@"; do printf 'finding: %s\n' "$x" >>"${at:-$repo}/$f"; done
}

R=LIFECYCLE_KIT_AUDIT_ROSTER_FILE=roster.txt

record real.txt stale-identifier "$rev" findings "docs/guide.md:3 the last line"
check_case "c-real-rev-and-line" 0 "--tree, shape, verdict and tree: 1 record(s), 1 finding line(s)" "$R" -- --tree real.txt

record no-rev.txt stale-identifier "$absent" clear
check_case "c-absent-rev" 1 "rev names no commit in this repository" "$R" -- --tree no-rev.txt

record no-path.txt stale-identifier "$rev" findings "docs/gone.md:1 a path the rev never held"
check_case "c-path-absent-at-rev" 1 "docs/gone.md is no file in rev" "$R" -- --tree no-path.txt

record past-end.txt stale-identifier "$rev" findings "docs/guide.md:4 one past the end"
check_case "c-line-past-end" 1 "docs/guide.md:4 is past the file's end — it has 3 line(s)" "$R" -- --tree past-end.txt

record no-class.txt unrostered "$rev" clear
check_case "c-class-the-roster-lacks" 1 "class 'unrostered' names no block of the configured roster" "$R" -- --tree no-class.txt

record declared.txt declared-set "$rev" pass
check_case "c-declared-set-admits" 0 "1 record(s), 0 finding line(s)" "$R" -- --tree declared.txt
record declared-off.txt declared-set "$rev" clear
check_case "c-declared-set-replaces-the-default" 1 "verdict 'clear' is not in its class's verdicts set (pass, fail)" "$R" -- --tree declared-off.txt

# --- no history to hold rev: no repository, an unborn HEAD and a shallow clone read the working tree ---
seeded() {  # $1=dir — the guide and roster a judged run's tree carries
    mkdir -p "$1/docs"
    cp "$repo/docs/guide.md" "$1/docs/guide.md"
    cp "$repo/roster.txt" "$1/roster.txt"
}
at="$SANDBOX/no-repo"
seeded "$at"
record real.txt stale-identifier "$absent" findings "docs/guide.md:3 the last line"
check_case "c-no-repository" 0 "rev unchecked for 1 record(s): no git repository" "$R" -- --tree real.txt
record past-end.txt stale-identifier "$absent" findings "docs/guide.md:4 one past the end"
check_case "c-no-repository-line-past-end" 1 "docs/guide.md:4 is past the file's end — it has 3 line(s) in the working tree" "$R" -- --tree past-end.txt
record no-path.txt stale-identifier "$absent" findings "docs/gone.md:1 a path the tree never held"
check_case "c-no-repository-path-absent" 1 "docs/gone.md is no file in the working tree" "$R" -- --tree no-path.txt
at="$SANDBOX/unborn"
git init -q "$at"
seeded "$at"
record real.txt stale-identifier "$absent" findings "docs/guide.md:3 the last line"
check_case "c-unborn-head" 0 "rev unchecked for 1 record(s): HEAD is unborn" "$R" -- --tree real.txt
origin="$SANDBOX/origin"
git clone -q "$repo" "$origin"
printf 'four\n' >>"$origin/docs/guide.md"
git -C "$origin" -c user.email=t@example.invalid -c user.name=t -c commit.gpgsign=false commit -q -am grow
at="$SANDBOX/shallow"
git clone -q --depth 1 "file://$origin" "$at"
record real.txt stale-identifier "$rev" findings "docs/guide.md:4 the line the clone's HEAD added"
check_case "c-shallow-lacks-rev" 0 "rev unchecked for 1 record(s): the shallow history lacks it" "$R" -- --tree real.txt
record head.txt stale-identifier "$(git -C "$at" rev-parse HEAD)" findings "docs/guide.md:4 the last line"
check_case "c-shallow-holds-rev" 0 "1 record(s), 1 finding line(s) in 1 file(s))" "$R" -- --tree head.txt
unset at

check_case "tree-without-a-file" 2 "--tree takes exactly one record file" "$R" -- --tree
check_case "tree-empty-roster-knob" 2 "LIFECYCLE_KIT_AUDIT_ROSTER_FILE is empty" LIFECYCLE_KIT_AUDIT_ROSTER_FILE= -- --tree real.txt

# --- a feature subject: a row of the feature roster at the working tree, beside a location at rev ---
mkdir -p "$repo/kit/checks" "$repo/kit/templates" "$repo/scripts"
printf '# graph: couples=docs/guide.md dir=one valve=none tier=precommit\n# spec: kit/SPEC.md §check-sample — a sample\n' >"$repo/kit/checks/check-sample.gate"
printf 'A sample template, which does *<name: the binding>*.\n' >"$repo/kit/templates/sample.md"
printf 'check-sample\n' >"$repo/scripts/gates.list"
K="GATE_SDK_KIT_DIRS=kit"
record both.txt stale-identifier "$rev" findings "docs/guide.md:3 the last line" "feature:gate/check-sample unused" \
    "feature:arm/--emit%20audit-due unused" "feature:hook/shell-guard inert" "feature:skill/sample unused"
check_case "c-both-subjects" 0 "--tree, shape, verdict and tree: 1 record(s), 5 finding line(s)" "$R" "$K" -- --tree both.txt
record gone.txt stale-identifier "$rev" findings "feature:gate/check-gone unused"
check_case "c-feature-the-roster-lacks" 1 "gone.txt:5: feature:gate/check-gone is no row of the feature roster" "$R" "$K" -- --tree gone.txt
check_case "a-feature-hermetic" 0 "1 record(s), 1 finding line(s)" "$K" -- gone.txt
record other-class.txt stale-identifier "$rev" findings "feature:hook/check-sample unused"
check_case "c-feature-under-another-class" 1 "feature:hook/check-sample is no row of the feature roster" "$R" "$K" -- --tree other-class.txt
record split-blank.txt stale-identifier "$rev" findings "feature:arm/--emit audit-due unused"
check_case "c-feature-blank-unescaped" 1 "feature:arm/--emit is no row of the feature roster" "$R" "$K" -- --tree split-blank.txt
record like-path.txt stale-identifier "$rev" findings "feature:gate/check-sample:1 a path that opens as a feature does"
check_case "c-path-opening-as-a-feature" 1 "feature:gate/check-sample is no file in rev" "$R" "$K" -- --tree like-path.txt
record feature-no-rev.txt stale-identifier "$absent" findings "feature:gate/check-gone unused"
check_case "c-feature-read-without-rev" 1 "feature:gate/check-gone is no row of the feature roster" "$R" "$K" -- --tree feature-no-rev.txt
check_case "c-roster-unresolved" 2 "the feature roster could not be read" "$R" GATE_SDK_KIT_DIRS=no-such-kit -- --tree both.txt
check_case "c-roster-no-registry" 2 "no registry at " "$R" "$K" GATE_SDK_GATES_DIR=kit -- --tree both.txt
check_case "c-roster-unread-for-a-location" 0 "1 record(s), 1 finding line(s)" "$R" GATE_SDK_KIT_DIRS=no-such-kit -- --tree real.txt

# --- the trigger: a path that can move the feature roster selects the gate, and an unrelated one does not ---
cp "$DIR/checks/check-audit-findings.gate" "$repo/kit/checks/"
printf 'check-audit-findings\n' >"$repo/scripts/gates.list"
selects() {  # $1=label  $2=yes|no  $3=the changed path
    local out got=no
    out="$(cd "$repo" && gate_env "$K" "GATE_SDK_TMP_DIR=$SANDBOX/tmp" GATE_SDK_VERBOSE=1 \
        && gate_arm_run --run --gates-dir scripts --for "$3" 2>&1)"
    grep -qF 'AUDIT-FINDINGS: clean' <<<"$out" && got=yes
    [[ "$got" == "$2" ]] || { echo "  FAIL [$1]: want selected=$2 for $3, got $got -- $out"; fails=$((fails + 1)); }
}
selects "trigger-own-descriptor" yes scripts/check-own.gate
selects "trigger-kit-descriptor" yes kit/checks/check-sample.gate
selects "trigger-tracked-knob-file" yes scripts/gate-sdk-config.knobs
selects "trigger-unrelated" no docs/guide.md

# --- bare mode: inert at the empty default, and the tracked corpus only once the globs name it ---
check_case "bare-inert" 0 "LIFECYCLE_KIT_AUDIT_FINDINGS_GLOBS is empty" "$R" --
cp "$repo/real.txt" "$repo/audits/weekly.txt"
cp "$repo/past-end.txt" "$repo/audits/untracked.txt"
git -C "$repo" add audits/weekly.txt
printf 'LIFECYCLE_KIT_AUDIT_FINDINGS_GLOBS[] = audits/*.txt\n' >"$SANDBOX/globs.knobs"
check_case "bare-tracked-only" 0 "bare, shape, verdict and tree over LIFECYCLE_KIT_AUDIT_FINDINGS_GLOBS: 1 record(s)" "$R" "LIFECYCLE_KIT_KNOB_FILE=$SANDBOX/globs.knobs" --

# --- a set severity list: each note opens with one of its words, in every mode ---
printf 'LIFECYCLE_KIT_AUDIT_SEVERITIES[] = low\nLIFECYCLE_KIT_AUDIT_SEVERITIES[] = high\n' >"$SANDBOX/sev.knobs"
S="LIFECYCLE_KIT_KNOB_FILE=$SANDBOX/sev.knobs"
record sev-word.txt stale-identifier "$rev" findings "docs/guide.md:1 high the first line"
check_case "a-severity-word" 0 "1 record(s), 1 finding line(s)" "$S" -- sev-word.txt
record sev-none.txt stale-identifier "$rev" findings "docs/guide.md:1 the first line"
check_case "a-severity-missing" 1 "opens with 'the', no word of LIFECYCLE_KIT_AUDIT_SEVERITIES (low, high)" "$S" -- sev-none.txt
record sev-off.txt stale-identifier "$rev" findings "docs/guide.md:1 urgent the first line"
check_case "a-severity-off-the-set" 1 "opens with 'urgent'" "$S" -- sev-off.txt
check_case "a-severity-default-empty" 0 "1 record(s), 1 finding line(s)" -- sev-none.txt

if [[ "$fails" -gt 0 ]]; then
    echo "check-audit-findings.test.sh: $fails case(s) failed"
    exit 1
fi
echo "check-audit-findings.test.sh: clean (the tree assertion over a real rev and line, an absent rev, a path absent at rev, a line past the end, an unrostered class and a declared verdict set admitting and replacing the default; no repository, an unborn HEAD and a shallow clone lacking rev each reading the working tree with rev named unchecked, its line and path still held, and a shallow clone holding rev reading at it; --tree's two refusals; a feature of each class beside a location, a feature the roster lacks or holds under another class, one with a blank unescaped, a path opening as a feature does, a feature read without its rev, and the roster refusing unresolved kit roots only for a record that names a feature; a descriptor in the gates directory or a kit and the tracked knob file each selecting the gate, an unrelated file not; bare mode inert and reading tracked records only; a set severity list admitting a note opening with its word and refusing one with no word or a word off the set, unread at the empty default)"
exit 0
