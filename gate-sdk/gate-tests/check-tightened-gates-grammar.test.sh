#!/usr/bin/env bash
# Behavioral test of check-tightened-gates-grammar: a release-section roster with no
# gates role, which the one good/bad pair cannot hold since each case runs under the
# repo's roster. Over the reject case's tree such a roster reads no note yet still
# reads the declaration surface's other sections, so its unreadable behavior bullet
# reds and its gates bullet, a section the roster no longer names, is not read.
# The field cases need real tags, which only a scratch repository holds.
#
# Run by the --run-gate-tests arm (any <tests-dir>/*.test.sh; must exit 0).
set -uo pipefail
source "$(dirname "${BASH_SOURCE[0]}")/../../gate-sdk/lib/test-hermetic.sh"

DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"   # gate-sdk/, whose checks/ declares the member
CASE="$DIR/gate-tests/check-tightened-gates-grammar/bad"

fails=0
tmp="$(mktemp -d)"
trap 'rm -rf "$tmp"' EXIT

roster() {
    printf '%s\n' "$@" >"$tmp/gate-sdk-config.knobs"
    out="$( cd "$CASE" && gate_env GATE_SDK_KNOB_FILE="$tmp/gate-sdk-config.knobs" && gate_run check-tightened-gates-grammar "$DIR/checks" posts release-declarations.md 2>&1 )"; rc=$?
}

roster 'GATE_SDK_RELEASE_SECTIONS[] = behavior: Behavior changes'
if [[ "$rc" -ne 1 ]]; then
    echo "  FAIL [behavior-only]: want exit 1 on the surface's unreadable behavior bullet, got $rc -- $out"; fails=$((fails + 1))
elif ! grep -qF "'Behavior changes' bullet's lead token is unreadable" <<<"$out"; then
    echo "  FAIL [behavior-only]: exit 1 but the behavior bullet is not named: $out"; fails=$((fails + 1))
elif grep -qF "New and tightened gates" <<<"$out"; then
    echo "  FAIL [behavior-only]: a section the roster does not name was read: $out"; fails=$((fails + 1))
fi

roster 'GATE_SDK_RELEASE_SECTIONS[] = platforms: Platforms'
if [[ "$rc" -ne 0 ]]; then
    echo "  FAIL [platforms-only]: want exit 0 with no section read, got $rc -- $out"; fails=$((fails + 1))
elif ! grep -qF "no release note read: the release-section roster carries no gates role" <<<"$out"; then
    echo "  FAIL [platforms-only]: exit 0 but the clean line does not say no note was read: $out"; fails=$((fails + 1))
fi

# The note under composition, an untagged note in a scratch repository, owes every
# declared bullet the problem-and-probe field; a tagged note is never read for it.
# $1=case  $2=bullet tail  $3=tag the note?  $4=want exit  $5=want text
compose_case() {
    local d="$tmp/$1"
    mkdir -p "$d/posts"
    git -C "$d" init -q 2>/dev/null
    git -C "$d" config user.email t@example.invalid
    git -C "$d" config user.name t
    cp "$DIR/gate-tests/check-tightened-gates-grammar/good/release-declarations.md" "$d/"
    local gates="${7:-- \`check-x\` — tightened.$2}"
    printf -- '---\nrelease: v99.1.0\n---\n\n## New and tightened gates\n\n%s\n\n## Behavior changes\n\n%s\n' "$gates" "${6:-None.}" >"$d/posts/note.md"
    git -C "$d" add . && git -C "$d" commit -qm seed
    [[ "$3" == tag ]] && git -C "$d" tag -a v99.1.0 -m v99.1.0
    printf '%s\n' 'GATE_SDK_RELEASE_SECTIONS[] = gates: New and tightened gates' 'GATE_SDK_RELEASE_SECTIONS[] = behavior: Behavior changes' >"$tmp/gate-sdk-config.knobs"
    out="$( cd "$d" && gate_env GATE_SDK_KNOB_FILE="$tmp/gate-sdk-config.knobs" && gate_run check-tightened-gates-grammar "$DIR/checks" posts release-declarations.md 2>&1 )"; rc=$?
    if [[ "$rc" -ne "$4" ]] || ! grep -qF "$5" <<<"$out"; then
        echo "  FAIL [$1]: want exit $4 naming '$5', got $rc -- $out"; fails=$((fails + 1))
    fi
}

compose_case untagged-without-field "" untagged 1 "posts/note.md: 'New and tightened gates' bullet lacks its problem-and-probe field"
compose_case untagged-with-field " Problem: a miss. Probe: none, every consumer meets it." untagged 0 "1 note(s) under composition carry the field"
compose_case tagged-without-field "" tag 0 "0 note(s) under composition carry the field"
compose_case probe-without-meaning " Problem: a miss. Probe: \`git log -1\`" untagged 1 "'New and tightened gates' bullet lacks its problem-and-probe field"
compose_case field-inside-lead " Problem: a miss. Probe: none, every consumer meets it." untagged 1 "'Behavior changes' bullet lacks its problem-and-probe field" "- **Problem: a miss. Probe: none, every consumer meets it.** — moved."
compose_case none-opening-skips-nothing "" untagged 1 "'New and tightened gates' bullet lacks its problem-and-probe field" "" $'None.\n\n- `check-x` — tightened.'

# With no posts positional and GATE_SDK_RELEASE_POSTS_DIR empty the gate is not applicable.
mkdir -p "$tmp/no-knob"
out="$(cd "$tmp/no-knob" && gate_run check-tightened-gates-grammar "$DIR/checks" 2>&1)"; rc=$?
if [[ "$rc" -ne 0 ]] || ! grep -qF "TIGHTENED-GATES-GRAMMAR: clean (not applicable: GATE_SDK_RELEASE_POSTS_DIR is empty" <<<"$out"; then
    echo "  FAIL [posts-knob-empty]: want exit 0 and the not-applicable line, got $rc -- $out"; fails=$((fails + 1))
fi

if [[ "$fails" -gt 0 ]]; then
    echo "check-tightened-gates-grammar.test.sh: $fails case(s) failed"
    exit 1
fi
echo "check-tightened-gates-grammar.test.sh: clean (a behavior-only roster reads the surface's behavior section and reds on it, a roster with no section the surface carries passes reading no note, and an untagged note reds without the problem-and-probe field and passes with it while a tagged one is never read for it; a probe command with no meaning, a field inside the lead token and a bullet under a None. opening each red; an empty posts knob reads not applicable; 9 cases)"
exit 0
