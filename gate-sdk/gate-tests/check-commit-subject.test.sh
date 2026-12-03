#!/usr/bin/env bash
# Direct unit test of check-commit-subject — the config path (a consumer-widened
# roster) and the git-generated carve-outs, neither of which a single good/bad
# fixture pair can exercise: the pair runs one subject each, while the roster is
# env-selected and the carve-outs are a set. The gate is named, never its
# substrate: gate_run resolves whatever the declaration path dispatches to.
#
# Run by the --run-gate-tests arm (any <tests-dir>/*.test.sh; must exit 0).
set -uo pipefail
source "$(dirname "${BASH_SOURCE[0]}")/../../gate-sdk/lib/test-hermetic.sh"

DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"   # gate-sdk/

fails=0
tmp="$(mktemp -d)"; trap 'rm -rf "$tmp"' EXIT

# Run the gate on a one-line subject; echo the exit code. The roster override, when
# one is given, is exported in a subshell so it never leaks into the next case.
run_subject() {  # $1=subject  $2..=NAME=VALUE
    printf '%s\n' "$1" > "$tmp/msg.txt"
    shift
    (
        gate_env "$@" || exit 2
        gate_run check-commit-subject "$DIR/checks" "$tmp/msg.txt" >/dev/null 2>&1
    )
    echo $?
}

# --- config path: a type valid only under a widened roster --------------------
rc="$(run_subject 'epic: land the milestone')"
[[ "$rc" -eq 1 ]] || { echo "  FAIL: 'epic:' should fail the default roster, exited $rc"; fails=$((fails + 1)); }

rc="$(run_subject 'epic: land the milestone' GATE_SDK_COMMIT_TYPES='feat fix epic')"
[[ "$rc" -eq 0 ]] || { echo "  FAIL: 'epic:' should pass a roster that includes it, exited $rc"; fails=$((fails + 1)); }

# A default-roster type must still fail against a narrowed roster that omits it.
rc="$(run_subject 'feat: add a thing' GATE_SDK_COMMIT_TYPES='fix')"
[[ "$rc" -eq 1 ]] || { echo "  FAIL: 'feat:' should fail a roster of just 'fix', exited $rc"; fails=$((fails + 1)); }

# --- git-generated carve-outs (all pass regardless of roster) -----------------
for sub in 'Merge branch feature into master' \
           'Revert "feat: add a thing"' \
           'fixup! feat: add a thing' \
           'squash! feat: add a thing'; do
    rc="$(run_subject "$sub")"
    [[ "$rc" -eq 0 ]] || { echo "  FAIL: carve-out '$sub' should pass, exited $rc"; fails=$((fails + 1)); }
done

# --- valid conventional shapes (scope token, break marker) --------------------
for sub in 'docs: fix a typo' \
           'feat(gate-sdk): add a gate' \
           'refactor(a.b/c-d): rename' \
           'fix!: breaking change'; do
    rc="$(run_subject "$sub")"
    [[ "$rc" -eq 0 ]] || { echo "  FAIL: valid subject '$sub' should pass, exited $rc"; fails=$((fails + 1)); }
done

# --- rejections: missing colon, empty summary, non-roster prefix --------------
for sub in 'feat add a thing' \
           'feat: ' \
           'chore(scope) no colon'; do
    rc="$(run_subject "$sub")"
    [[ "$rc" -eq 1 ]] || { echo "  FAIL: malformed subject '$sub' should fail, exited $rc"; fails=$((fails + 1)); }
done

# --- the spaceless setting: a body line holding no space, over the bound ------
spaceless=$'fix: a\n\nhttps://example.com/a/long/path/past/the/bound'
rc="$(run_subject "$spaceless" GATE_SDK_COMMIT_BODY_WIDTH=20)"
[[ "$rc" -eq 0 ]] || { echo "  FAIL: a spaceless body line should be skipped by default, exited $rc"; fails=$((fails + 1)); }

rc="$(run_subject "$spaceless" GATE_SDK_COMMIT_BODY_WIDTH=20 GATE_SDK_COMMIT_WIDTH_SPACELESS=judge)"
[[ "$rc" -eq 1 ]] || { echo "  FAIL: a spaceless body line should red under judge, exited $rc"; fails=$((fails + 1)); }

rc="$(run_subject 'fix: a' GATE_SDK_COMMIT_WIDTH_SPACELESS=x)"
[[ "$rc" -eq 2 ]] || { echo "  FAIL: GATE_SDK_COMMIT_WIDTH_SPACELESS=x should refuse (exit 2), exited $rc"; fails=$((fails + 1)); }

# --- the grammar setting: a path-prefixed subject, widths held without the parse ---
long_body="$(printf 'x %.0s' {1..37})"
rc="$(run_subject "$(printf 'ci.sh: x\n\n%s' "$long_body")" GATE_SDK_COMMIT_SUBJECT_GRAMMAR=off GATE_SDK_COMMIT_BODY_WIDTH=72)"
[[ "$rc" -eq 1 ]] || { echo "  FAIL: under off, a body line over 72 should red on width alone, exited $rc"; fails=$((fails + 1)); }

rc="$(run_subject "$(printf 'ci.sh: x\n\nwithin the bound')" GATE_SDK_COMMIT_SUBJECT_GRAMMAR=off GATE_SDK_COMMIT_BODY_WIDTH=72)"
[[ "$rc" -eq 0 ]] || { echo "  FAIL: under off, 'ci.sh: x' within the bounds should pass, exited $rc"; fails=$((fails + 1)); }

rc="$(run_subject 'ci.sh: x')"
[[ "$rc" -eq 1 ]] || { echo "  FAIL: under the default grammar, 'ci.sh: x' should fail the parse, exited $rc"; fails=$((fails + 1)); }

rc="$(run_subject 'fix: a' GATE_SDK_COMMIT_SUBJECT_GRAMMAR=x)"
[[ "$rc" -eq 2 ]] || { echo "  FAIL: GATE_SDK_COMMIT_SUBJECT_GRAMMAR=x should refuse (exit 2), exited $rc"; fails=$((fails + 1)); }

# --- the trailer setting: the final block as git reads it, never a middle paragraph ---
trailed=$'fix: a

Signed-off-by: A <a@example.com>
Reviewed-by: B <b@example.com>'
rc="$(run_subject "$trailed" GATE_SDK_COMMIT_TRAILERS=ban GATE_SDK_COMMIT_TRAILER_KEYS=Signed-off-by)"
[[ "$rc" -eq 1 ]] || { echo "  FAIL: under ban, Reviewed-by beside a permitted Signed-off-by should red, exited $rc"; fails=$((fails + 1)); }

rc="$(run_subject "$trailed")"
[[ "$rc" -eq 0 ]] || { echo "  FAIL: under the default any, a trailer block should pass, exited $rc"; fails=$((fails + 1)); }

rc="$(run_subject $'fix: a

Note: a middle paragraph
that goes on

the closing paragraph' GATE_SDK_COMMIT_TRAILERS=ban)"
[[ "$rc" -eq 0 ]] || { echo "  FAIL: under ban, a Note: line in a middle paragraph should pass, exited $rc"; fails=$((fails + 1)); }

rc="$(run_subject 'fix: a' GATE_SDK_COMMIT_TRAILERS=x)"
[[ "$rc" -eq 2 ]] || { echo "  FAIL: GATE_SDK_COMMIT_TRAILERS=x should refuse (exit 2), exited $rc"; fails=$((fails + 1)); }

# --- edge behavior mirroring check-commit-msg ---------------------------------
(gate_run check-commit-subject "$DIR/checks" >/dev/null 2>&1); rc=$?
[[ "$rc" -eq 0 ]] || { echo "  FAIL: no-arg run should clean-skip (exit 0), exited $rc"; fails=$((fails + 1)); }

(gate_run check-commit-subject "$DIR/checks" "$tmp/does-not-exist.txt" >/dev/null 2>&1); rc=$?
[[ "$rc" -eq 2 ]] || { echo "  FAIL: missing message file should fail-closed (exit 2), exited $rc"; fails=$((fails + 1)); }

if [[ "$fails" -gt 0 ]]; then
    echo "check-commit-subject.test: $fails assertion(s) failed"
    exit 1
fi
echo "check-commit-subject.test: ok (config roster; carve-outs; valid shapes; rejections; spaceless setting; grammar setting; trailer setting; edge behavior)"
exit 0
