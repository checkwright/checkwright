#!/usr/bin/env bash
# Behavioral test of check-audit-findings — the scenarios the one-pair good/bad harness cannot hold.
# The fixture pair drives the gate through its hermetic file arguments, which assert the shape and
# the verdict against the default set, because a fixture's rev names nothing in the host's tree.
# This file drives the tree assertion (C) through --tree in a sandbox repository: a real rev and
# line, an absent rev, a path absent at rev, a line past the file's end, a class the roster lacks
# and a class-declared verdict set; a set severity list's word on each note; it also covers bare mode's inert shape and its tracked corpus.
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
    out="$(cd "$repo" && gate_env "${env[@]}" && gate_run check-audit-findings "$DIR/checks" "$@" 2>&1)"; rc=$?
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
    printf '# audit-findings v1\nclass: %s\nrev: %s\nverdict: %s\n' "$2" "$3" "$4" >"$repo/$f"
    shift 4
    local x
    for x in "$@"; do printf 'finding: %s\n' "$x" >>"$repo/$f"; done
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

check_case "tree-without-a-file" 2 "--tree takes exactly one record file" "$R" -- --tree
check_case "tree-empty-roster-knob" 2 "LIFECYCLE_KIT_AUDIT_ROSTER_FILE is empty" LIFECYCLE_KIT_AUDIT_ROSTER_FILE= -- --tree real.txt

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
echo "check-audit-findings.test.sh: clean (the tree assertion over a real rev and line, an absent rev, a path absent at rev, a line past the end, an unrostered class and a declared verdict set admitting and replacing the default; --tree's two refusals; bare mode inert and reading tracked records only; a set severity list admitting a note opening with its word and refusing one with no word or a word off the set, unread at the empty default, 15 cases)"
exit 0
