#!/usr/bin/env bash
# spec: context-kit/SPEC.md §The session-context hook — a configured command is started as a program with no shell: a brief command's stdout is printed whatever status it exits, one that cannot be started is silent, the stage-rules command takes the stage as its last argument, and one that cannot be started is reported at 127 with the hook still exiting 0; a drift knob naming no arm prints one line naming it; a set path that names nothing prints one line naming its knob; a brief over its budget folds the env profile to its one line; under a project designation the cursor, the footer and the brief commands are the project's; a payload naming a dispatched child prints the compaction block and that child's brief, and none of the session's steps run
#
# Run by the --run-gate-tests arm (any <tests-dir>/*.test.sh; must exit 0).
set -uo pipefail
source "$(dirname "${BASH_SOURCE[0]}")/../../gate-sdk/lib/test-hermetic.sh"

SANDBOX="$(mktemp -d)"
trap 'rm -rf "$SANDBOX"' EXIT

fails=0
note() { echo "  FAIL [$1]: $2"; fails=$((fails + 1)); }

# spec: gate-sdk/SPEC.md §The path-dialect contract — every path the member reads is relative to the repository the front end enters, so no dialect of the sandbox's own path reaches it
repo="$SANDBOX/repo"
mkdir -p "$repo"
git -C "$repo" init -q
printf -- '---\nwitness-iteration build witness1 2000-01-01 0000000\n' >"$repo/state.txt"
knobs() {  # $1 = the stage-rules command
    {
        printf 'CONTEXT_KIT_STATE_FILE = state.txt\n'
        printf 'CONTEXT_KIT_BRIEF_COMMANDS[] = git rev-parse --sq-quote brief-command-ran\n'
        printf 'CONTEXT_KIT_BRIEF_COMMANDS[] = git rev-parse brief-nonzero-ran\n'
        printf 'CONTEXT_KIT_BRIEF_COMMANDS[] = no-such-brief-command\n'
        printf 'CONTEXT_KIT_STAGE_RULES = %s\n' "$1"
    } >"$repo/witness.knobs"
}
brief() {
    ( cd "$repo" && CONTEXT_KIT_KNOB_FILE=witness.knobs bash "$GATE_SDK_ROOT/bin/run-gates.sh" --hook session-context </dev/null 2>"$SANDBOX/stderr.txt" ) | tr -d '\r'
    return "${PIPESTATUS[0]}"
}

# 1. each configured program is started and its stdout lands in the brief
knobs 'git rev-parse --sq-quote stage-rules-ran'
out="$(brief)"; rc=$?
[[ "$rc" -eq 0 ]] || note started-status "want exit 0 from the hook, got $rc -- $out"
grep -qF "'brief-command-ran'" <<<"$out" || note brief-started "a brief command named as a program printed nothing: $out"
grep -qxF 'brief-nonzero-ran' <<<"$out" || note brief-nonzero "a brief command exiting non-zero lost its line: $out"
grep -qF 'no-such-brief-command' <<<"$out" && note brief-unstartable "a brief command that cannot be started was not silent: $out"
grep -qF 'Craft rules for the build stage' <<<"$out" || note rules-block "the stage-rules block is missing: $out"
grep -qF "'stage-rules-ran' 'build'" <<<"$out" || note rules-stage "the stage-rules program did not take the stage as its last argument: $out"

# 2. a stage-rules program that cannot be started is reported at 127 and the hook still exits 0
knobs 'no-such-stage-rules-command'
out="$(brief)"; rc=$?
[[ "$rc" -eq 0 ]] || note unstartable-status "want exit 0 from the hook, got $rc -- $out"
grep -qF 'the CONTEXT_KIT_STAGE_RULES command exited 127' <<<"$out" || note unstartable-text "the unstartable stage-rules command is not reported at 127: $out"
grep -qF "'brief-command-ran'" <<<"$out" || note unstartable-brief "the brief commands stopped printing beside a broken stage-rules knob: $out"

# 2b. a drift knob naming no arm prints one line naming the knob and the value, the hook still exits 0, and the drift line it stands for is not there
knobs 'git rev-parse --sq-quote stage-rules-ran'
printf 'CONTEXT_KIT_DRIFT_REPORT = drift-reprot\n' >>"$repo/witness.knobs"
out="$(brief)"; rc=$?
[[ "$rc" -eq 0 ]] || note drift-unknown-status "want exit 0 from the hook, got $rc -- $out"
grep -qF "(no drift line: CONTEXT_KIT_DRIFT_REPORT names 'drift-reprot'" <<<"$out" || note drift-unknown-line "the unknown drift arm is not named: $out"
knobs 'git rev-parse --sq-quote stage-rules-ran'
out="$(brief)"
grep -qF 'CONTEXT_KIT_DRIFT_REPORT' <<<"$out" && note drift-empty-silent "an empty drift knob printed a line: $out"

# 2c. a set footer or nudge path that names nothing prints one line naming its knob, the footer above the built-in text, and the hook still exits 0
knobs 'git rev-parse --sq-quote stage-rules-ran'
printf 'CONTEXT_KIT_BRIEF_FOOTER_FILE = gone/footer.txt\nCONTEXT_KIT_BRIEF_NUDGES[build] = gone/nudge.txt\n' >>"$repo/witness.knobs"
out="$(brief)"; rc=$?
[[ "$rc" -eq 0 ]] || note dead-path-status "want exit 0 from the hook, got $rc -- $out"
grep -qxF 'context-kit: CONTEXT_KIT_BRIEF_FOOTER_FILE names nothing on disk: gone/footer.txt' <<<"$out" || note dead-footer-line "the dead footer path is not named: $out"
grep -qF 'Before opening source for a task' <<<"$out" || note dead-footer-built-in "a dead footer path lost the built-in footer: $out"
grep -qxF 'context-kit: CONTEXT_KIT_BRIEF_NUDGES names nothing on disk: gone/nudge.txt' <<<"$out" || note dead-nudge-line "the dead nudge path is not named: $out"
knobs 'git rev-parse --sq-quote stage-rules-ran'
out="$(brief)"
grep -qF 'names nothing on disk' <<<"$out" && note dead-path-silent "a brief with no path set named one: $out"

# 3. a brief over a low budget folds the env profile to the one line naming the file and its size
knobs 'git rev-parse --sq-quote stage-rules-ran'
printf 'CONTEXT_KIT_BRIEF_BUDGET = 1500\nCONTEXT_KIT_ENV_PROFILE_FILE = profile.md\n' >>"$repo/witness.knobs"
for i in $(seq 1 60); do printf -- '- profile-gotcha-line-%s about this box\n' "$i"; done >"$repo/profile.md"
out="$(brief)"; rc=$?
[[ "$rc" -eq 0 ]] || note fold-status "want exit 0 from the hook, got $rc -- $out"
size="$(wc -c <"$repo/profile.md" | tr -d ' ')"
grep -qF "Local env profile (profile.md, $size bytes) folded to fit the brief budget" <<<"$out" || note fold-line "the env profile did not fold to its one line: $out"
grep -qF 'profile-gotcha-line-1 ' <<<"$out" && note fold-body "the folded env profile still printed its body: $out"

# 4. a hook started in a work clone whose marker designates the project prints the project's cursor, footer and brief commands, each command run in the project
# spec: gate-sdk/SPEC.md §The path-dialect contract — the marker holds the project as git prints it, the host's own dialect
knobs 'git rev-parse --sq-quote stage-rules-ran'
printf 'CONTEXT_KIT_BRIEF_FOOTER_FILE = footer.txt\nCONTEXT_KIT_BRIEF_COMMANDS[] = git ls-files --others --exclude-standard footer.txt\n' >>"$repo/witness.knobs"
printf 'the-project-footer\n' >"$repo/footer.txt"
work="$SANDBOX/work"
git init -q "$work"
git -C "$repo" rev-parse --show-toplevel >"$work/.git/gate-project"
out="$( ( cd "$work" && CONTEXT_KIT_KNOB_FILE=witness.knobs bash "$GATE_SDK_ROOT/bin/run-gates.sh" --hook session-context </dev/null 2>"$SANDBOX/stderr.txt" ) | tr -d '\r' )"
grep -qF 'Craft rules for the build stage' <<<"$out" || note project-cursor "the brief did not read the project's cursor: $out"
grep -qxF 'the-project-footer' <<<"$out" || note project-footer "the brief did not print the project's footer: $out"
grep -qxF 'footer.txt' <<<"$out" || note project-command "a brief command did not run in the project: $out"

# 5. a compaction inside a dispatched agent prints the compaction block, then that agent's brief, and nothing of the session's
fed() {  # $1 = the payload's fields after the event name
    ( cd "$repo" && printf '{"hook_event_name":"SessionStart","session_id":"parent01-0000","source":"compact"%s}' "$1" |
        CONTEXT_KIT_KNOB_FILE=witness.knobs bash "$GATE_SDK_ROOT/bin/run-gates.sh" --hook session-context 2>"$SANDBOX/stderr.txt" ) | tr -d '\r'
}
live='After compaction: re-read live state'
queue='## Iteration: witness-iteration'
printf '## Main\n\nmain-only-rule\n\n## Every\n\nevery-agent-rule\n\n## Review\n\nreview-agent-rule\n' >"$repo/rules.md"
printf '## Iteration: witness-iteration\n\n## Deferred\n\n## Done\n' >"$repo/TASK-QUEUE.md"
knobs 'git rev-parse --sq-quote stage-rules-ran'
{
    printf 'CONTEXT_KIT_COMPACT_LIVE_STATE = on\n'
    printf 'CONTEXT_KIT_CARRY_FILE = rules.md\n'
    printf 'CONTEXT_KIT_CARRY_ROLES[Main] = main\nCONTEXT_KIT_CARRY_ROLES[Every] = agent\nCONTEXT_KIT_CARRY_ROLES[Review] = agent:review\n'
    printf 'CONTEXT_KIT_AGENT_COMMANDS[] = git rev-parse --sq-quote agent-command-ran\n'
    printf 'CONTEXT_KIT_SWEEP_HORIZON_HOURS = 1\n'
    printf 'CONTEXT_KIT_SWEEP_PRESERVE[] = nested/name\n'
} >>"$repo/witness.knobs"
mkdir -p "$repo/.tmp"
# spec: context-kit/SPEC.md §The session-context hook — a shell cannot age a file's arrival, so the sweep is witnessed by the keep-list line it alone prints; the crate's own tests hold what it removes
swept="sweep keep-list entry 'nested/name' spares nothing"

child="$(fed ',"agent_id":"a1","agent_type":"review"')"
got="$(grep -oE "$live|every-agent-rule|review-agent-rule|agent-command-ran" <<<"$child" | tr '\n' '|')"
[[ "$got" == "$live|every-agent-rule|review-agent-rule|agent-command-ran|" ]] || note child-order "want the live-state line, both agent rules and the agent command in that order, got '$got' of: $child"
for absent in "$queue" main-only-rule brief-command-ran brief-nonzero-ran stage-rules-ran '───'; do
    grep -qF -- "$absent" <<<"$child" && note child-absent "a dispatched agent was given the session's '$absent': $child"
done
grep -qF "$swept" <<<"$child" && note child-sweep "a dispatched agent's compaction swept the session's scratch: $child"

printf 'lead parent01\n' >"$repo/.tmp/session-role"
[[ "$(fed ',"agent_id":"a1","agent_type":"review"')" == "$child" ]] || note child-role "a session-role marker naming the parent's session changed the agent's brief"
rm "$repo/.tmp/session-role"

printf 'CONTEXT_KIT_AGENT_COMMANDS[] = @review,ghost git rev-parse --sq-quote typed-command-ran\n' >>"$repo/witness.knobs"
child="$(fed ',"agent_id":"a1","agent_type":"review"')"
got="$(grep -oE "agent-command-ran|typed-command-ran" <<<"$child" | tr '\n' '|')"
[[ "$got" == "agent-command-ran|typed-command-ran|" ]] || note child-selector "the selected type wants both commands in order, got '$got' of: $child"

out="$(fed ',"agent_id":"a2","agent_type":"other"')"
grep -qF 'agent-command-ran' <<<"$out" || note child-other-command "another type lost the command with no selector: $out"
grep -qF 'typed-command-ran' <<<"$out" && note child-other-command "another type was given the selected command: $out"
grep -qF 'every-agent-rule' <<<"$out" || note child-other-type "another type lost the bare agent rule: $out"
grep -qF 'review-agent-rule' <<<"$out" && note child-other-type "another type was given the review rule: $out"

for main in ',"agent_type":"review"' ',"agent_id":null,"agent_type":"review"'; do
    out="$(fed "$main")"
    for want in "$queue" "$live" main-only-rule brief-command-ran stage-rules-ran; do
        grep -qF -- "$want" <<<"$out" || note main-brief "a payload naming no child ($main) lost the session brief's '$want': $out"
    done
    grep -qF 'every-agent-rule' <<<"$out" && note main-brief "a payload naming no child ($main) was given an agent rule: $out"
    grep -qF "$swept" <<<"$out" || note main-sweep "a payload naming no child ($main) did not sweep, so the agent's unswept scratch proves nothing: $out"
done

knobs 'git rev-parse --sq-quote stage-rules-ran'
out="$(fed ',"agent_id":"a1","agent_type":"review"')"
[[ -z "$out" ]] || note child-empty "an agent with no brief and no compaction piece configured was given: $out"

# 6. a selector gives a command to its own types at child-start and in the load report, which rows a type only a selector names, and one with no command is declined
printf '{"hooks":{"SubagentStart":[{"hooks":[{"type":"command","command":"checkwright-gates","args":["--hook","agent-context"]}]}]}}\n' >"$repo/settings.json"
printf '# a surface\n' >"$repo/surface.md"
typed() {  # $1 = one CONTEXT_KIT_AGENT_COMMANDS element
    printf 'CONTEXT_KIT_SETTINGS_FILE = settings.json\nCONTEXT_KIT_SURFACES[] = surface.md\nCONTEXT_KIT_HOOK_CMD[] =\nCONTEXT_KIT_AGENT_COMMANDS[] = %s\n' "$1" >"$repo/witness.knobs"
}
start() {  # $1 = the agent type
    ( cd "$repo" && printf '{"hook_event_name":"SubagentStart","agent_id":"a1","agent_type":"%s"}' "$1" |
        CONTEXT_KIT_KNOB_FILE=witness.knobs bash "$GATE_SDK_ROOT/bin/run-gates.sh" --hook agent-context 2>"$SANDBOX/stderr.txt" ) | tr -d '\r'
}
typed '@ghost git rev-parse --sq-quote typed-command-ran'
grep -qF typed-command-ran <<<"$(start ghost)" || note start-selector "the selected type's child-start brief has no command line"
out="$(start other)"
[[ -z "$out" ]] || note start-other "another type's child-start was given: $out"
out="$( ( cd "$repo" && CONTEXT_KIT_KNOB_FILE=witness.knobs bash "$GATE_SDK_ROOT/bin/run-gates.sh" --emit context-load 2>&1 ) | tr -d '\r' )"
grep -E '^agent:ghost .*  no-definition .*agent brief [1-9]' <<<"$out" >/dev/null || note load-selector "the load report does not row the type a selector alone names, its command counted: $out"
typed '@ghost'
out="$(start ghost)"; rc=$?
[[ "$rc" -eq 0 && "$out" != *typed-command-ran* ]] || note start-declined "want exit 0 and no brief from a selector with no command, got $rc -- $out"
grep -qF 'a selector has no command after it' "$SANDBOX/stderr.txt" || grep -qF 'a selector has no command after it' <<<"$out" || note start-refusal "the selector with no command is not named: $out"

# 7. a scratch setting that names a project is named in one line
# spec: context-kit/SPEC.md §The session-context hook — every value is an absolute path inside this sandbox, so a build that does sweep reaches nothing else
held="$SANDBOX/held/project"
mkdir -p "$held"
git init -q "$held"
printf 'CONTEXT_KIT_STATE_FILE = state.txt\nCONTEXT_KIT_SWEEP_HORIZON_HOURS = 1\n' >"$held/witness.knobs"
for tmp in "$held" "${held%/*}" "$held/.git"; do
    out="$( ( cd "$held" && GATE_SDK_TMP_DIR="$tmp" CONTEXT_KIT_KNOB_FILE=witness.knobs bash "$GATE_SDK_ROOT/bin/run-gates.sh" --hook session-context </dev/null 2>"$SANDBOX/stderr.txt" ) | tr -d '\r' )"
    [[ "$(grep -cF 'scratch sweep skipped: GATE_SDK_TMP_DIR' <<<"$out")" -eq 1 ]] || note held-line "the setting ${tmp#"$SANDBOX"} is not named in one line: $out"
done

# 8. a tracked file the keep list names is no bar to the sweep, and one it does not name is named with the knob
mkdir -p "$held/scratch/kept"
printf 'x\n' | tee "$held/scratch/kept/a.txt" >"$held/scratch/b.txt"
printf 'CONTEXT_KIT_SWEEP_PRESERVE[] = kept\n' >>"$held/witness.knobs"
for f in kept/a.txt b.txt; do
    git -C "$held" add -f "scratch/$f"
    out="$( ( cd "$held" && GATE_SDK_TMP_DIR="$held/scratch" CONTEXT_KIT_KNOB_FILE=witness.knobs bash "$GATE_SDK_ROOT/bin/run-gates.sh" --hook session-context </dev/null 2>"$SANDBOX/stderr.txt" ) | tr -d '\r' )"
    got="$(grep -F 'scratch sweep skipped' <<<"$out")"
    if [[ "$f" == kept/* ]]; then
        [[ -z "$got" ]] || note kept-tracked "a tracked file the keep list names stopped the sweep: $got"
    else
        [[ "$got" == *"holds $f, a file git tracks — take $f out of git, or spare its top-level name in CONTEXT_KIT_SWEEP_PRESERVE" ]] || note loose-tracked "the file and the knob are not named: $out"
    fi
done

[[ "$fails" -eq 0 ]] || { echo "session-context-spawn.test: $fails assertion(s) failed; the last run's stderr: $(cat "$SANDBOX/stderr.txt" 2>/dev/null)"; exit 1; }
echo "session-context-spawn.test: clean (a configured program is started with no shell: a brief command prints whatever status it exits and is silent when it cannot be started, the stage-rules program takes the stage last, and one that cannot be started is reported at 127 with the hook exiting 0; a brief over its budget folds the env profile to one line; a work clone whose marker designates a project briefs the project's cursor and footer, its commands run there; a compaction inside a dispatched agent prints the live-state line and that agent's rules and commands alone, whatever the session-role marker names, sweeps nothing and prints nothing where nothing is configured, while a child type with no child id gets the session brief; a selector gives a command to the types it names alone, the load report rows the type only a selector names, and a selector with no command is declined)"
exit 0
