#!/usr/bin/env bash
# spec: evidence-kit/SPEC.md §The test-function plan — the lister gets the merge base and the head, the plan's bytes under each form match the published goldens, a duplicate name collapses, an empty knob refuses at 2, a failing lister or a name holding a space is 3; the verdict over that plan is 0 every name present, 1 a name absent, 0 a name only ignored, 3 a plan at another major, and stdin reads as the file.
#
# Run by the --run-gate-tests arm (any <tests-dir>/*.test.sh; must exit 0).
set -uo pipefail
source "$(dirname "${BASH_SOURCE[0]}")/../../gate-sdk/lib/test-hermetic.sh"

DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"   # evidence-kit/
FE="$(cd "$DIR/../gate-sdk/bin" && pwd)/run-gates.sh"
GOLD="$(cd "$DIR/../docs/contracts/test-function-plan/v1" && pwd)"

fails=0
tmp="$(mktemp -d)"
trap 'rm -rf "$tmp"' EXIT
fail() { echo "  FAIL: $*"; fails=$((fails + 1)); }

t="$tmp/repo"
mkdir -p "$t/scripts"
( cd "$t" && git init -q . && git config user.name t && git config user.email t@t ) >/dev/null 2>&1
cat >"$t/lister.sh" <<'EOF'
printf 'lister got %s %s\n' "$1" "$2" >&2
case "${LISTER_MODE:-names}" in
    names) printf 'parse::reads_a_line\ncli::refuses_empty\nconfig::v1.2_loads\nparse::reads_a_line\n' ;;
    fail) exit 1 ;;
    space) printf 'a::one\nb two\n' ;;
esac
EOF
printf '%s\n' 'EVIDENCE_KIT_TEST_FUNCTIONS_CMD[] = bash' 'EVIDENCE_KIT_TEST_FUNCTIONS_CMD[] = lister.sh' >"$t/scripts/evidence-config.knobs"
: >"$t/scripts/empty.knobs"
( cd "$t" && git add -A && git commit -q -m base ) >/dev/null 2>&1
base="$(git -C "$t" rev-parse HEAD)"
( cd "$t" && echo x >x && git add x && git commit -q -m head ) >/dev/null 2>&1
head="$(git -C "$t" rev-parse HEAD)"

_fe() { ( cd "$t" && EVIDENCE_KIT_KNOB_FILE="${KNOBS:-scripts/evidence-config.knobs}" bash "$FE" "$@" 2>"$tmp/err" ); }
golden() { local g; g="$(<"$GOLD/$1")"; g="${g//1111111111111111111111111111111111111111/$base}"; printf '%s' "${g//2222222222222222222222222222222222222222/$head}"; }

# The plan: the lister's operands, then each form's bytes against its golden, the duplicate collapsed.
for form in none libtest regex; do
    case "$form" in none) gold=plan.json; args=() ;; *) gold="$form.json"; args=(--filter "$form") ;; esac
    out="$(_fe --test-function-plan --base "$base" "${args[@]}")"; rc=$?
    [[ "$rc" -eq 0 && "$out" == "$(golden "$gold")" ]] || fail "--filter $form must print $gold's bytes (rc=$rc): $out"
    grep -qx "lister got $base $head" "$tmp/err" || fail "the lister must get the merge base and the head: $(<"$tmp/err")"
done
_fe --test-function-plan --base "$base" >"$tmp/plan.json"

out="$(KNOBS=scripts/empty.knobs _fe --test-function-plan --base "$base")"; rc=$?
[[ "$rc" -eq 2 ]] && grep -q 'EVIDENCE_KIT_TEST_FUNCTIONS_CMD' "$tmp/err" || fail "an empty knob must refuse at exit 2 naming it (rc=$rc): $(<"$tmp/err")"
out="$(LISTER_MODE=fail _fe --test-function-plan --base "$base")"; rc=$?
[[ "$rc" -eq 3 && "$out" == "$(<"$GOLD/error.json")" ]] || fail "a lister exiting 1 must give exit 3 and the error document (rc=$rc): $out"
out="$(LISTER_MODE=space _fe --test-function-plan --base "$base")"; rc=$?
[[ "$rc" -eq 3 ]] && grep -q 'line 2' "$tmp/err" || fail "a name holding a space must give exit 3 naming its line (rc=$rc): $(<"$tmp/err")"

# The verdict over that plan.
printf 'cli::refuses_empty pass time=0.1\nconfig::v1.2_loads fail\nparse::reads_a_line pass\n' >"$tmp/all"
out="$(_fe --test-function-verdict "$tmp/plan.json" "$tmp/all")"; rc=$?
[[ "$rc" -eq 0 && "$out" == "test-function-verdict: 3 name(s), 3 ran, 0 ignored, 0 unrun" ]] || fail "every name present must give exit 0 (rc=$rc): $out"
printf 'cli::refuses_empty pass\nparse::reads_a_line pass\n' >"$tmp/absent"
out="$(_fe --test-function-verdict "$tmp/plan.json" "$tmp/absent")"; rc=$?
[[ "$rc" -eq 1 && "$out" == "unrun: config::v1.2_loads"$'\n'* ]] || fail "an absent name must give exit 1 and its unrun: line (rc=$rc): $out"
via_stdin="$(_fe --test-function-verdict "$tmp/plan.json" - <"$tmp/absent")"; rc=$?
[[ "$rc" -eq 1 && "$via_stdin" == "$out" ]] || fail "scenarios from - must give the file's verdict (rc=$rc): $via_stdin"
printf 'cli::refuses_empty pass\nconfig::v1.2_loads ignore\nparse::reads_a_line pass\n' >"$tmp/ignored"
out="$(_fe --test-function-verdict "$tmp/plan.json" "$tmp/ignored")"; rc=$?
[[ "$rc" -eq 0 && "$out" == "ignored: config::v1.2_loads"$'\n'* ]] || fail "a name only ignored must give exit 0 and its ignored: line (rc=$rc): $out"
plan="$(<"$tmp/plan.json")"
printf '%s\n' "${plan/\"contract\":\"1.0.0\"/\"contract\":\"2.0.0\"}" >"$tmp/plan2.json"
out="$(_fe --test-function-verdict "$tmp/plan2.json" "$tmp/all")"; rc=$?
[[ "$rc" -eq 3 ]] || fail "a plan at contract 2.0.0 must give exit 3 (rc=$rc): $out $(<"$tmp/err")"

if [[ "$fails" -eq 0 ]]; then echo "test-function-plan: all cases passed"; else echo "test-function-plan: $fails case(s) failed"; exit 1; fi
