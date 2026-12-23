#!/usr/bin/env bash
# spec: context-kit/SPEC.md §The clear verdict — every source the arm reads, live and ended, clean and failing, each on an invented transcript: a launch of each kind, a call with no result, an agent written after its notification, a monitor past its bound with its last notice and without, a notice that names several launches, is quoted, is embedded or is a peer's, a launch of an unknown status, an expected monitor and one that differs, the liveness records by the session each names, git's own worktree and the others, a note of this session and of an earlier one, a configured command that prints, fails or cannot start, and the two questions answered, half answered and misnamed; a source removed or corrupted answers no, and the clean reading answers yes; then the session brief's state lines under each posture and from each start source
#
# Run by the --run-gate-tests arm (any <tests-dir>/*.test.sh; must exit 0).
set -uo pipefail
source "$(dirname "${BASH_SOURCE[0]}")/../../gate-sdk/lib/test-hermetic.sh"

SANDBOX="$(cd "$(mktemp -d)" && pwd -P)"
live=
trap '[[ -n "$live" ]] && kill "$live" 2>/dev/null; rm -rf "$SANDBOX"' EXIT
sleep 300 >/dev/null 2>&1 &
live=$!

fails=0
note() { echo "  FAIL [$1]: $2"; fails=$((fails + 1)); }

id=aaaaaaaa-0000-4000-8000-000000000001
repo="$SANDBOX/repo"
agents="$repo/sessions/$id/subagents"
transcript="$repo/sessions/$id.jsonl"
mkdir -p "$agents" "$repo/cmds" "$repo/.tmp"
git -C "$repo" init -q -b main
git -C "$repo" config user.name witness
git -C "$repo" config user.email witness@example.invalid
git -C "$repo" config core.autocrlf false
printf 'sessions/\n.tmp/\n.workflow/\ntrees/\nwitness.knobs\n' >"$repo/.gitignore"
printf 'one\n' >"$repo/a.txt"
printf 'fact\twaiting#41\ta question to the user\ttools/questions\t2026-01-31T15:10:12Z\n' >"$repo/cmds/fact"
printf 'state\tnone\t-\ttools/questions\t2026-01-31T15:10:12Z\n' >"$repo/cmds/none"
printf 'duty\ttracker\tone item without its next step\ttools/questions\t2026-01-31T15:10:12Z\nnot a line\n' >"$repo/cmds/half"
printf 'clear\tyes\tnothing open\ttools/questions\t2026-01-31T15:10:12Z\n' >"$repo/cmds/clear"
git -C "$repo" add -A
git -C "$repo" commit -q -m base

# spec: gate-sdk/SPEC.md §The hook contract — the transcript forms, each line invented here
base='{"type":"user","timestamp":"2026-01-31T14:00:00.000Z","message":{"role":"user","content":"begin"}}
{"type":"assistant","timestamp":"2026-01-31T14:00:05.000Z","message":{"id":"r1","model":"m","content":[],"usage":{"input_tokens":4,"cache_creation_input_tokens":200,"cache_read_input_tokens":1000,"output_tokens":9}}}'
called() {  # $1 = call id  $2 = tool  $3 = input
    printf '{"type":"assistant","timestamp":"2026-01-31T14:01:00.000Z","message":{"content":[{"type":"tool_use","id":"%s","name":"%s","input":%s}]}}\n' "$1" "$2" "$3"
}
answered() {  # $1 = call id  $2 = the harness's own result record
    printf '{"type":"user","timestamp":"2026-01-31T14:01:01.000Z","toolUseResult":%s,"message":{"content":[{"type":"tool_result","tool_use_id":"%s","content":"ok"}]}}\n' "$2" "$1"
}
ended() {  # $1 = task id
    printf '{"type":"user","timestamp":"2026-01-31T14:05:00.000Z","message":{"content":"<task-notification>\\n<task-id>%s</task-id>\\n<status>completed</status>\\n<summary>done</summary>\\n</task-notification>"}}\n' "$1"
}
session() { { printf '%s\n' "$base"; cat; } >"$transcript"; }
knobs() { if [[ $# -eq 0 ]]; then : >"$repo/witness.knobs"; else printf '%s\n' "$@" >"$repo/witness.knobs"; fi; }

out='' rc=0
run() {
    out="$(cd "$repo" && CLAUDE_CODE_SESSION_ID="${sid-$id}" LIFECYCLE_KIT_SESSIONS_DIR=sessions CONTEXT_KIT_KNOB_FILE=witness.knobs \
        bash "$GATE_SDK_ROOT/bin/run-gates.sh" --clear-verdict "$@" 2>"$SANDBOX/stderr.txt")"
    rc=$?
    out="$(tr -d '\r' <<<"$out")"
}
printed() {  # $1 = label  $2.. = patterns, each standing in the output, `|` for a tab, and one opening `!` not
    local label="$1" p
    shift
    for p in "$@"; do
        case "$p" in
            '!'*) grep -qF -- "$(tr '|' '\t' <<<"${p#!}")" <<<"$out" && note "$label" "'$p' printed: $out" ;;
            *) grep -qF -- "$(tr '|' '\t' <<<"$p")" <<<"$out" || note "$label" "'$p' is missing: $out" ;;
        esac
    done
}
# the answer to a call with both questions answered
want() {  # $1 = label  $2 = yes|no  $3.. = patterns
    local label="$1" say="$2" code=1
    shift 2
    [[ "$say" == yes ]] && code=0
    run --answered chat,outside
    [[ "$rc" -eq "$code" ]] || note "$label" "want exit $code, got $rc: $out $(cat "$SANDBOX/stderr.txt")"
    [[ "$(tail -n 1 <<<"$out")" == "clear	$say	"* ]] || note "$label" "the last line does not answer $say: $out"
    printed "$label" "$@"
}
clean() { session </dev/null; knobs; rm -f "$repo/.tmp/"*.run "$repo/.workflow/handover-notes.log" "$agents/"*; }

# 1. the clean reading, and the questions
clean
want clean yes 'ask|chat|' 'ask|outside|' 'fact|session|context 1204 tokens|' 'fact|repo|branch main, 1 commit not pushed, 0 stashes|' 'clear|yes|nothing open; answered: chat, outside|session|' '!fact|worktrees|' '!fact|untracked|'
[[ "$(awk -F '\t' 'NF != 5' <<<"$out")" == "" ]] || note format "a line does not hold five fields: $out"
run
[[ "$rc" -eq 1 && "$out" == *$'\nclear\tno\task chat: '*', and 1 more'* ]] || note asked "two open questions did not answer no: $rc $out"
run --answered chat
[[ "$rc" -eq 1 && "$out" == *$'\nclear\tno\task outside: '* ]] || note half-answered "one open question did not answer no: $rc $out"
for bad in '--answered chat,weather' '--answered' '--answer chat' 'chat'; do
    # shellcheck disable=SC2086 # each case is a whole argument list
    run $bad
    [[ "$rc" -eq 2 && -z "$out" ]] || note refused "'$bad' was not refused at 2 with nothing on stdout: $rc $out"
done

# 2. a launch of each kind, live then ended
bash_call="$(called c1 Bash '{"command":"make all","run_in_background":true}'; answered c1 '{"backgroundTaskId":"b1"}')"
agent_call="$(called c2 Agent '{"subagent_type":"auditor","description":"read the docs"}'; answered c2 '{"status":"async_launched","agentId":"a1"}')"
monitor_call="$(called c3 Monitor '{"command":"tools/watch --all"}'; answered c3 '{"taskId":"m1","timeoutMs":5,"persistent":true}')"
clean
session <<<"$bash_call"
want command no 'job|command b1|make all, launched 14:01, no completion yet|session transcript|'
session < <(printf '%s\n' "$bash_call"; ended b1)
want command-ended yes '!job|'
session <<<"$agent_call"
want agent no 'agent|a1|auditor (read the docs), launched 14:01, no completion yet|' 'clear|no|agent a1: auditor (read the docs), launched 14:01, no completion yet|session transcript|'
session < <(printf '%s\n' "$agent_call"; ended a1)
want agent-ended yes '!agent|'
session < <(printf '%s\n' "$agent_call"; ended a1; called c4 SendMessage '{"to":"a1"}'; answered c4 '{"success":true,"resumedAgentId":"a1"}')
want agent-revived no 'agent|a1|'
session <<<"$monitor_call"
want monitor no 'job|monitor m1|tools/watch --all, launched 14:01'
session < <(printf '%s\n' "$monitor_call"; ended m1)
want monitor-ended yes '!monitor m1'
session < <(called c5 Agent '{"subagent_type":"auditor","description":"no answer"}')
want launch-pending no 'agent|c5|auditor (no answer), called 14:01, no result yet|'
noticed() {  # $1 = the text  $2 = a field of the record, with its comma  $3 = its time of day
    printf '{"type":"user","timestamp":"2026-01-31T%sZ",%s"message":{"content":"%b"}}\n' "${3:-14:05:00.000}" "${2:-}" "$1"
}
bounded_call="$(called c6 Monitor '{"command":"tools/tail"}'; answered c6 '{"taskId":"m2","timeoutMs":300000,"persistent":false}')"
expired='<task-notification>\\n<task-id>m2</task-id>\\n<summary>tail</summary>\\n<event>[Monitor expired after 5m with no events delivered.]</event>\\n</task-notification>'
session <<<"$bounded_call"
want monitor-past-its-bound no 'job|monitor m2|tools/tail, launched 14:01'
session < <(printf '%s\n' "$bounded_call"; noticed "$expired" '' 14:06:00.960)
want monitor-expired yes '!monitor m2'
session < <(printf '%s\n' "$bounded_call"; noticed "$expired")
want monitor-says-expired no 'job|monitor m2|tools/tail, launched '
session < <(printf '%s\n' "$bounded_call"; noticed "${expired//m2/m3}" '' 14:25:00.000)
want monitor-other-expired no 'job|monitor m2|'
session < <(sed 's/"persistent":false/"persistent":true/' <<<"$bounded_call"; noticed "$expired" '' 14:06:01.030)
want monitor-persistent no 'job|monitor m2|'
session < <(printf '%s\n' "$bash_call"; called c7 Bash '{"command":"make docs","run_in_background":true}'; answered c7 '{"backgroundTaskId":"b2"}'
    noticed '<task-notification>\\n<task-id>b1</task-id>\\n<task-id>b2</task-id>\\n<status>killed</status>\\n<summary>stopped</summary>\\n</task-notification>')
want notice-of-several yes '!job|'
done_b1='<task-notification>\\n<task-id>b1</task-id>\\n<status>completed</status>\\n</task-notification>'
session < <(printf '%s\n' "$bash_call"; noticed "why did it say $done_b1 here?")
want notice-quoted no 'job|command b1|'
session < <(printf '%s\n' "$bash_call"; noticed "${done_b1/<\/status>/</status>\\\\n<result>it opens with <task-notification></result>}")
want notice-holding-a-lone-tag yes '!job|'
session < <(printf '%s\n' "$bash_call"; noticed "${done_b1//b1/b7}" ; noticed "${done_b1/<task-id>b1/<task-id>b7</task-id>\\\\n<result><task-notification><task-id>b1}")
want notice-quoting-an-id-after-a-lone-tag no 'job|command b1|'
session < <(printf '%s\n' "$bash_call"; noticed "$done_b1" '"isCompactSummary":true,')
want notice-summarized no 'job|command b1|'
preamble='[SYSTEM NOTIFICATION - an invented harness line]\\n'
session < <(printf '%s\n' "$bash_call"; noticed "$preamble$done_b1" '"isMeta":true,')
want notice-embedded yes '!job|'
session < <(printf '%s\n' "$bash_call"; noticed "A peer wrote: $done_b1" '"isMeta":true,')
want notice-from-a-peer no 'job|command b1|'
session < <(printf '%s\n' "$bash_call"; noticed "$preamble$done_b1")
want notice-preamble-unmarked no 'job|command b1|'
session < <(printf '%s\n' "$agent_call" "$bash_call"
    noticed "$preamble<task-notification>\\\\n<task-id>a1</task-id>\\\\n<status>completed</status>\\\\n<result>it said $done_b1 to me</result>\\\\n</task-notification>" '"isMeta":true,')
want notice-in-a-result no '!agent|' 'job|command b1|'
dispatched="$(called c8 Agent '{"subagent_type":"auditor","description":"far away"}')"
session < <(printf '%s\n' "$dispatched"; answered c8 '{"status":"remote_launched","taskId":"r1"}')
want agent-remote no 'agent|r1|auditor (far away), launched 14:01, no completion yet|'
session < <(printf '%s\n' "$dispatched"; answered c8 '{"status":"remote_launched","taskId":"r1"}'; ended r1)
want agent-remote-ended yes '!agent|'
session < <(printf '%s\n' "$dispatched"; answered c8 '{"status":"later_launched","name":"n1"}')
want launch-unknown no 'unsure|launch c8|'
session < <(printf '%s\n' "$dispatched"; answered c8 '{"status":"completed","agentId":"a9"}')
want agent-in-turn yes '!agent|' '!unsure|'

# 3. an agent's own transcript written after its notification, before it, and unreadable
session < <(printf '%s\n' "$agent_call"; ended a1)
printf '{"type":"assistant","timestamp":"2026-01-31T14:04:59.000Z"}\n' >"$agents/agent-a1.jsonl"
want agent-written-before yes '!agent|a1|'
printf '{"type":"assistant","timestamp":"2026-01-31T14:06:00.000Z"}\n' >>"$agents/agent-a1.jsonl"
want agent-written-after no 'agent|a1|auditor (read the docs), notified as ended 14:05, its transcript written after that|'
printf 'no record\n' >"$agents/agent-a1.jsonl"
want agent-undated no 'unsure|agent a1|'

# 4. an expected monitor by its whole command, and the elements refused
clean
session <<<"$monitor_call"
knobs 'CONTEXT_KIT_HANDOVER_MONITORS[] = tools/watch --all'
want expected yes 'fact|monitor m1|expected: tools/watch --all|'
knobs 'CONTEXT_KIT_HANDOVER_MONITORS[] = tools/watch'
want expected-prefix no 'job|monitor m1|'
knobs 'CONTEXT_KIT_HANDOVER_MONITORS[] = make all'
session <<<"$bash_call"
want expected-command no 'job|command b1|'
for bad in 'CONTEXT_KIT_HANDOVER_MONITORS[] =' $'CONTEXT_KIT_HANDOVER_MONITORS[] = a\nCONTEXT_KIT_HANDOVER_MONITORS[] = a'; do
    knobs "$bad"
    run
    [[ "$rc" -eq 2 && -z "$out" ]] || note monitors-refused "'$bad' was not refused at 2: $rc $out"
done

# 5. the transcript removed, corrupted, still being written, and no session named
clean
: >"$transcript"
want transcript-empty no 'unsure|transcript|it holds no dated record|'
rm "$transcript"
want transcript-gone no 'unsure|transcript|it cannot be read'
session <<<'{"type":'
want transcript-malformed no 'unsure|transcript|line 3 does not parse|'
{ printf '%s\n' "$base"; printf '{"type":'; } >"$transcript"
want transcript-writing yes
session </dev/null
sid='' want session-unnamed no 'unsure|transcript|no session to read'

# 6. the liveness records
clean
record() { printf 'pid=%s run=%s\n%s' "$1" "$2" "${3:-}" >"$repo/.tmp/$2.run"; }
record "$live" own "session=$id"$'\n'
want record-own no 'job|record own|a live producer of this session'
record "$live" own $'session=another-session\n'
want record-other yes 'fact|record own|a live producer of session another-session|'
record "$live" own
want record-unnamed no 'unsure|record own|'
session < <(called c1 Bash '{"command":"tools/build run=own","run_in_background":true}'; answered c1 '{"backgroundTaskId":"b1"}')
want record-launched no 'job|command b1|tools/build run=own, record own, launched 14:01' '!unsure|' '!job|record own|'
session < <(called c3 Monitor '{"command":"tools/watch run=own"}'; answered c3 '{"taskId":"m1","timeoutMs":5,"persistent":true}')
knobs 'CONTEXT_KIT_HANDOVER_MONITORS[] = tools/watch run=own'
want record-of-expected no 'fact|monitor m1|expected: ' 'unsure|record own|'
record "$live" own "session=$id"$'\n'
want record-own-of-expected no 'fact|monitor m1|expected: ' 'job|record own|a live producer of this session'
knobs
session </dev/null
printf 'no process\n' >"$repo/.tmp/own.run"
want record-corrupt no 'unsure|record own|it names no process|'
rm "$repo/.tmp/own.run"

# 7. git in the session's own worktree
clean
printf 'two\n' >"$repo/a.txt"
want changed no 'work|.|1 tracked file changed: a.txt|git status|'
git -C "$repo" checkout -q -- a.txt
printf 'new\n' >"$repo/new.txt"
want untracked yes 'fact|untracked|1 untracked path: new.txt|'
rm "$repo/new.txt"
mkdir "$repo/.git/rebase-merge"
want rebase no 'work|rebase|'
rmdir "$repo/.git/rebase-merge"
cp "$repo/.git/index" "$SANDBOX/index"
printf 'not an index' >"$repo/.git/index"
want git-broken no 'unsure|.|git status exited'
cp "$SANDBOX/index" "$repo/.git/index"
nested() { git -C "$repo/nested" -c user.name=witness -c user.email=witness@example.invalid "$@"; }
git init -q -b main "$repo/nested"
nested commit -q --allow-empty -m one
printf '[submodule "nested"]\n\tpath = nested\n\turl = ./nested\n\tignore = all\n' >"$repo/.gitmodules"
git -C "$repo" add .gitmodules nested 2>/dev/null
git -C "$repo" commit -q -m nested
printf 'new\n' >"$repo/nested/new.txt"
want submodule-untracked yes '!work|'
nested commit -q --allow-empty -m two
want submodule-changed no 'work|.|1 tracked file changed: nested|'
rm -rf "$repo/nested"
git -C "$repo" reset -q --hard HEAD~1

# 8. the other worktrees never block, and an agent's of this session is named first
git -C "$repo" worktree add -q -b one trees/one
git -C "$repo" worktree add -q -b two trees/two
git -C "$repo" worktree add -q -b three trees/three
want worktrees-clean yes 'fact|worktrees|3 others: 0 hold uncommitted paths, 0 half done, 0 not read|'
printf 'two\n' >"$repo/trees/one/a.txt"
printf 'new\n' >"$repo/trees/two/new.txt"
mkdir "$repo/.git/worktrees/three/rebase-merge"
printf '{"agentType":"auditor","worktreePath":"%s"}\n' "$(git -C "$repo/trees/two" rev-parse --show-toplevel)" >"$agents/agent-a1.meta.json"
want worktrees-held yes 'fact|worktrees|3 others: 2 hold uncommitted paths (trees/two of this session, trees/one), 1 half done, 0 not read|'
[[ ! -e "$repo/.git/worktrees/one/index.lock" ]] || note worktrees-lock "the read left an index lock"
rm -rf "$repo/trees/three"
want worktrees-gone yes '1 not read|'
git -C "$repo" worktree remove --force trees/one
git -C "$repo" worktree remove --force trees/two
git -C "$repo" worktree prune

# 9. the notes: this session's, an earlier one's, a malformed line, and what the arm that writes them refuses
clean
noted() { ( cd "$repo" && CONTEXT_KIT_KNOB_FILE=witness.knobs bash "$GATE_SDK_ROOT/bin/run-gates.sh" --emit handover-note "$@" 2>"$SANDBOX/stderr.txt" ) | tr -d '\r'; return "${PIPESTATUS[0]}"; }
noted warning --by 'the user' 'the staging key rotates on Friday' >/dev/null || note noted "a note was refused: $(cat "$SANDBOX/stderr.txt")"
want note-own yes 'note|warning#1|the staging key rotates on Friday|the user|'
printf 'note\twarning#1\tthe staging key rotates on Friday\tthe user\t2026-01-30T09:00:00Z\n' >"$repo/.workflow/handover-notes.log"
want note-inherited no 'duty|warning#1|the staging key rotates on Friday|the user|2026-01-30T09:00:00Z'
noted --drop 1 >/dev/null || note dropped "a note was not dropped: $(cat "$SANDBOX/stderr.txt")"
want note-dropped yes '!warning#1'
printf 'a hand edit\n' >"$repo/.workflow/handover-notes.log"
want note-malformed no 'unsure|notes|line 1: '
rm "$repo/.workflow/handover-notes.log"
noted warning 'no source' >/dev/null
[[ $? -eq 2 && ! -e "$repo/.workflow/handover-notes.log" ]] || note note-refused "a note with no --by was written"
knobs 'CONTEXT_KIT_HANDOVER_NOTES = notes.log'
noted warning --by 'the user' text >/dev/null
[[ $? -eq 2 && ! -e "$repo/notes.log" ]] || note note-tracked "a note went to a file git does not ignore"

# 10. a configured command: its lines, its state line, and each way it fails
clean
blob() { knobs "CONTEXT_KIT_HANDOVER_COMMANDS[] = git cat-file blob HEAD:cmds/$1"; }
blob fact
want command-fact yes 'fact|waiting#41|a question to the user|tools/questions|2026-01-31T15:10:12Z'
blob none
want command-none yes 'state|none|-|tools/questions|'
blob half
want command-half no 'duty|tracker|one item without its next step|' 'unsure|command|line 2: '
blob clear
want command-clear no 'unsure|command|it printed a clear line|' '!clear|yes|'
blob absent
want command-failed no 'unsure|command|it exited 128|' 'unsure|command|it printed nothing|'
knobs 'CONTEXT_KIT_HANDOVER_COMMANDS[] = no-such-state-command'
want command-unstartable no 'unsure|command|' '|no-such-state-command|'
knobs 'CONTEXT_KIT_HANDOVER_COMMANDS[] = --clear-verdict'
want command-itself no 'unsure|command|it names no program this arm can start|'

# 11. the session brief under each posture, from each start source
# spec: gate-sdk/SPEC.md §The path-dialect contract — the payload's transcript is named relative to the repository, so no dialect of the sandbox's own path reaches it
heading='Session state (a note is a record, not a permission):'
suggests=' --clear-verdict, and on "clear yes" suggest that the user clear the session. Mid-task, compact.'
start() {  # $1 = source  $2 = the transcript, none where it is empty
    local named=
    [[ -n "$2" ]] && named=",\"transcript_path\":\"$2\""
    out="$( ( cd "$repo" && printf '{"hook_event_name":"SessionStart","session_id":"%s","source":"%s"%s}' "$id" "$1" "$named" |
        CONTEXT_KIT_KNOB_FILE=witness.knobs bash "$GATE_SDK_ROOT/bin/run-gates.sh" --hook session-context 2>"$SANDBOX/stderr.txt" ) | tr -d '\r' )"
}
clean
session <<<"$agent_call"
git -C "$repo" worktree add -q trees/other >/dev/null 2>&1
start compact "sessions/$id.jsonl"
printed brief-off "!$heading" '!agent|a1|'
for posture in compact clear; do
    knobs "CONTEXT_KIT_HANDOVER = $posture"
    for source in startup resume clear compact; do
        start "$source" "sessions/$id.jsonl"
        printed "brief-$posture-$source" "$heading" 'agent|a1|auditor (read the docs), launched 14:01, no completion yet|' 'fact|worktrees|1 other, not read here|git worktree list|' '!ask|' '!clear|no|'
        if [[ "$posture" == clear ]]; then printed "brief-suggests-$source" "$suggests"; else printed "brief-suggests-$source" "!$suggests"; fi
    done
done
start clear "sessions/not-yet-written.jsonl"
printed brief-new-session "$heading" 'fact|repo|' '!unsure|'
start clear ''
printed brief-unnamed 'unsure|transcript|the start payload names no transcript|'
printf 'not json\n' >>"$transcript"
start compact "sessions/$id.jsonl"
printed brief-malformed 'unsure|transcript|line '
git -C "$repo" worktree remove --force trees/other
knobs 'CONTEXT_KIT_HANDOVER = on'
run
[[ "$rc" -eq 2 && -z "$out" ]] || note posture-refused "a posture outside the three was not refused at 2: $rc $out"

[[ "$fails" -eq 0 ]] || { echo "clear-verdict.test: $fails assertion(s) failed; the last run's stderr: $(cat "$SANDBOX/stderr.txt" 2>/dev/null)"; exit 1; }
echo "clear-verdict.test: clean (a live agent, command and monitor each answer no and its end clears it; a call with no result, a revival and an agent written after its notification answer no; a bounded monitor ends by a notice at its bound and never by the clock or a text alone, one notice ends every launch it names, and a quoted one or a peer's ends none; a launch of an unknown status answers no; an expected monitor is a fact by its whole command alone and hides no record; a changed submodule no setting hides answers no; a transcript removed or malformed, a session unnamed, a record of this session or of none, a broken index, a tracked change, an open rebase, an inherited or malformed note and a command that fails each answer no; another session's record, an untracked file and every other worktree do not; both questions must be answered by name; the session brief prints the state under a posture alone, from every start source, and suggests a clear under one)"
exit 0
