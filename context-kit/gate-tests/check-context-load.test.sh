#!/usr/bin/env bash
# spec: context-kit/SPEC.md §The load limits — the reds no limit binds, with no limit and no carry file bound, which the good/bad pair, binding both, cannot express: nothing to read is not applicable, the posture's primer, an unresolved import, a registered brief with no working bound, a session-start matcher that skips a restart or is a pattern, and a preloaded skill that refuses the load
#
# Run by the --run-gate-tests arm (any <tests-dir>/*.test.sh; must exit 0).
set -uo pipefail
source "$(dirname "${BASH_SOURCE[0]}")/../../gate-sdk/lib/test-hermetic.sh"

DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
SANDBOX="$(mktemp -d)"
trap 'rm -rf "$SANDBOX"' EXIT
git init -q "$SANDBOX" && cd "$SANDBOX" || exit 1
mkdir "$SANDBOX/agents" "$SANDBOX/commands"

fails=0
guard='{"hooks":{"PreToolUse":[{"matcher":"Bash","hooks":[{"type":"command","command":"checkwright-gates","args":["--hook","shell-guard"%s]}]}]}}\n'

check_case() {  # $1 = label  $2 = want-rc  $3 = want-substring  $4 = posture  $5 = settings body  $6 = one more knob line
    local label="$1" want="$2" sub="$3" out rc
    printf '%s\n' "$5" >"$SANDBOX/settings.json"
    printf 'CONTEXT_KIT_HANDOVER = %s\nCONTEXT_KIT_SURFACES[] = %s\nCONTEXT_KIT_AGENT_DIR = %s\nCONTEXT_KIT_SKILLS_DIR = %s\n%s\n' \
        "$4" PROJECT.md agents commands "${6-}" >"$SANDBOX/cfg.knobs"
    out="$(
        gate_env CONTEXT_KIT_KNOB_FILE="$SANDBOX/cfg.knobs" CONTEXT_KIT_SETTINGS_FILE="$SANDBOX/settings.json"
        gate_run check-context-load "$DIR/checks" 2>&1
    )"
    rc=$?
    if [[ "$rc" -ne "$want" ]] || ! grep -qF -- "$sub" <<<"$out"; then
        echo "  FAIL [$label]: want exit $want and '$sub', got $rc -- $out"
        fails=$((fails + 1))
    fi
}

# shellcheck disable=SC2059 # the settings body is the format, its one operand the registration's tail
enforced="$(printf "$guard" '')"
# shellcheck disable=SC2059
observed="$(printf "$guard" ',"--observe"')"
owed='registers --hook shell-guard and CONTEXT_KIT_HANDOVER is not off, and no CONTEXT_KIT_BRIEF_COMMANDS element runs --emit guard-primer'

check_case off 0 'not applicable' off "$enforced"
check_case compact-owed 1 "$owed" compact "$enforced"
check_case clear-owed 1 "$owed" clear "$enforced"
check_case other-element 1 "$owed" clear "$enforced" 'CONTEXT_KIT_BRIEF_COMMANDS[] = --emit env-probe'
check_case paid 0 'owes no guard primer' clear "$enforced" 'CONTEXT_KIT_BRIEF_COMMANDS[] = --emit guard-primer'
check_case unregistered 0 'owes no guard primer' clear '{}'
check_case observed 0 'owes no guard primer' clear "$observed"
check_case unparseable 2 'unparseable' clear 'not json'

start() {  # $1 = member  $2 = event  $3 = matcher
    printf '{"hooks":{"%s":[{"matcher":"%s","hooks":[{"type":"command","command":"checkwright-gates","args":["--hook","%s"]}]}]}}\n' "$2" "$3" "$1"
}
main="$(start session-context SessionStart '')"
agent="$(start agent-context SubagentStart '')"

check_case registered 0 'registrations read: session-context' off "$main"
check_case budget-at-limit 0 'registrations read: session-context' off "$main" 'CONTEXT_KIT_BRIEF_BUDGET = 10000'
check_case budget-over 1 'CONTEXT_KIT_BRIEF_BUDGET is 10001, above' off "$main" 'CONTEXT_KIT_BRIEF_BUDGET = 10001'
check_case budget-off 1 'CONTEXT_KIT_BRIEF_BUDGET is off, and the harness cuts' off "$main" 'CONTEXT_KIT_BRIEF_BUDGET = off'
check_case budget-off-unregistered 0 'not applicable' off '{}' 'CONTEXT_KIT_BRIEF_BUDGET = off'
behind_cd='{"hooks":{"SessionStart":[{"matcher":"","hooks":[{"type":"command","command":"cd \"$CLAUDE_PROJECT_DIR\" && A=1 bin/checkwright-gates --hook session-context"}]}]}}'
check_case behind-cd 0 'registrations read: session-context' off "$behind_cd"
check_case behind-cd-budget-off 1 'CONTEXT_KIT_BRIEF_BUDGET is off, and the harness cuts' off "$behind_cd" 'CONTEXT_KIT_BRIEF_BUDGET = off'
check_case agent-budget-off 1 'CONTEXT_KIT_AGENT_BUDGET is off, and the harness cuts' off "$agent" 'CONTEXT_KIT_AGENT_BUDGET = off'
check_case agent-budget-over 1 'CONTEXT_KIT_AGENT_BUDGET is 10001, above' off "$agent" 'CONTEXT_KIT_AGENT_BUDGET = 10001'
check_case start-every 0 'registrations read: session-context' off "$(start session-context SessionStart '*')"
check_case start-listed 0 'registrations read: session-context' off "$(start session-context SessionStart 'compact, clear')"
check_case start-one 1 'reaches no clear start' off "$(start session-context SessionStart 'startup|compact')"
check_case start-none 1 'reaches no compact and no clear start' off "$(start session-context SessionStart startup)"
check_case start-pattern 0 "matcher 'c.*' unread" off "$(start session-context SessionStart 'c.*')"

printf 'Read @rules.md here.\n' >"$SANDBOX/PROJECT.md"
check_case import-gone 1 'PROJECT.md:1: the import @rules.md names no file' off '{}'
printf 'Commit each task.\n' >"$SANDBOX/rules.md"
check_case import-read 0 '1 import(s) resolved' off '{}'
printf 'Pinned @v4.1 and @4.17.21\nby @jane.doe\n\n> ```\n> @gone.md\n> ```\n\n    @gone.md\n\na `span @gone.md\nover two` lines, a bare <!-- and\n@rules.md\n' >"$SANDBOX/PROJECT.md"
check_case import-none 0 '1 import(s) resolved' off '{}'
printf 'a bare <!-- here\n@gone.md\n' >"$SANDBOX/PROJECT.md"
check_case import-past-a-comment 1 'PROJECT.md:2: the import @gone.md names no file' off '{}'
printf '<!-- a note -->\n    @gone.md\n\n- item\n# Head\n\n    @gone.md\n\n* * *\n\n    @gone.md\n\n@rules.md\n' >"$SANDBOX/PROJECT.md"
check_case import-in-code-after-a-block 0 '1 import(s) resolved' off '{}'
printf 'a \\` tick and\n@gone.md with \\` one more\n' >"$SANDBOX/PROJECT.md"
check_case import-past-an-escaped-tick 1 'PROJECT.md:2: the import @gone.md names no file' off '{}'
rm "$SANDBOX/PROJECT.md"
printf -- '---\nname: a\nskills: [quiet]\n---\nReview.\n' >"$SANDBOX/agents/a.md"
printf -- '---\ndisable-model-invocation: true\n---\nPublish.\n' >"$SANDBOX/commands/quiet.md"
check_case preload-refused 1 'preloads the skill quiet, and' off '{}'
printf 'Publish.\n' >"$SANDBOX/commands/quiet.md"
check_case preload-read 0 'not applicable' off '{}'

[[ "$fails" -eq 0 ]] || { echo "check-context-load.test: $fails assertion(s) failed"; exit 1; }
echo "check-context-load.test: clean (with nothing else bound, each rule that would not load reds and its clean twin passes: a posture's primer, an import, a brief with no working bound, a start matcher and a preloaded skill; nothing to read is not applicable, and an unparseable settings file is refused)"
exit 0
