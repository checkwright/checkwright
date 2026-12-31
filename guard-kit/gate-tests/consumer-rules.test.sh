#!/usr/bin/env bash
# The shell guard's consumer stage, --guard-json, the toolkit a consumer rule command calls, the tool
# guard, and the consumer and tool lanes of --run-guard-tests. A scratch rule command's exit, stdout and
# stderr are each stage case's input, and the member's relay of them is what is asserted.
# case's input and the member's relay of them is what is asserted.
#
# Run by the --run-gate-tests arm (any <tests-dir>/*.test.sh; must exit 0).
set -uo pipefail
source "$(dirname "${BASH_SOURCE[0]}")/../../gate-sdk/lib/test-hermetic.sh"

BIN="$GATE_SDK_NATIVE_BIN"
[[ -x "$BIN" ]] || { echo "consumer-rules.test: the gate binary $BIN is absent — build it first"; exit 2; }
BIN="$(cd "$(dirname "$BIN")" && pwd -P)/$(basename "$BIN")"

fails=0
checks=0
tmp="$(cd "$(mktemp -d)" && pwd -P)"
trap 'rm -rf "$tmp"' EXIT
mkdir -p "$tmp/cwd"
git -C "$tmp/cwd" init -q

fail() {  # $1=label $2=what
    echo "  FAIL [$1]: $2"
    fails=$((fails + 1))
}

eq() {  # $1=label $2=got $3=want
    checks=$((checks + 1))
    [[ "$2" == "$3" ]] || fail "$1" "got '$2', want '$3'"
}

has() {  # $1=label $2=file $3=text it must carry
    checks=$((checks + 1))
    grep -qF -- "$3" "$2" || fail "$1" "$(basename "$2") lacks '$3': $(cat "$2")"
}

lacks() {  # $1=label $2=file $3=text it must not carry
    checks=$((checks + 1))
    ! grep -qF -- "$3" "$2" || fail "$1" "$(basename "$2") carries '$3': $(cat "$2")"
}

payload() {  # $1=command [$2=tool name]
    local c="$1"
    c="${c//\\/\\\\}"
    c="${c//\"/\\\"}"
    c="${c//$'\n'/\\n}"
    printf '{"tool_name":"%s","tool_input":{"command":"%s"}}' "${2:-Bash}" "$c"
}

# The scratch rule command: its first argument selects what it does with the call.
cat >"$tmp/rule.sh" <<'EOF'
#!/usr/bin/env bash
out="$2"
case "$1" in
    block) cat >"$out/seen"; echo "consumer: blocked by the project rule" >&2; exit 2 ;;
    allow) cat >"$out/seen"; "$3" --guard-json allow "consumer grant" ;;
    empty) cat >"$out/seen"; exit 0 ;;
    exit1) exit 1 ;;
    garbage) cat >/dev/null; echo "not json" ;;
    array) cat >/dev/null; echo "[1]" ;;
    note) cat >/dev/null; "$3" --guard-json note "consumer: mind the step" ;;
    note-beside) cat >/dev/null; echo '{"guardKitNote":"x","decision":"block"}' ;;
    note-empty) cat >/dev/null; echo '{"guardKitNote":""}' ;;
    env) cat >/dev/null; pwd -P >"$out/pwd"; printf '%s' "${CONSUMER_PROBE:-}" >"$out/env" ;;
esac
EOF

knobs() {  # $1=mode — a knob file naming the rule command in that mode
    printf 'GUARD_KIT_CONSUMER_RULES_CMD[] = bash\nGUARD_KIT_CONSUMER_RULES_CMD[] = %s\nGUARD_KIT_CONSUMER_RULES_CMD[] = %s\nGUARD_KIT_CONSUMER_RULES_CMD[] = %s\nGUARD_KIT_CONSUMER_RULES_CMD[] = %s\n' \
        "$tmp/rule.sh" "$1" "$tmp" "$BIN" >"$tmp/$1.knobs"
    printf '%s' "$tmp/$1.knobs"
}

# One member call under a knob file, from the scratch checkout: the payload as given, stdout to
# $tmp/out, stderr to $tmp/err, the exit status echoed.
member() {  # $1=knob file $2=payload
    rm -f "$tmp/seen" "$tmp/friction.log"
    (cd "$tmp/cwd" && printf '%s' "$2" | GUARD_KIT_KNOB_FILE="$1" GUARD_KIT_LOG="$tmp/friction.log" CLAUDE_PROJECT_DIR="$tmp/cwd" "$BIN" --hook shell-guard >"$tmp/out" 2>"$tmp/err")
    echo $?
}

generic_block="git push --force"
generic_allow="grep foo a.md | head -n 5"
fallthrough="make build"

# --- a block is relayed with the command's own stderr, verbatim, and the list never runs;
#     the command reads the payload bytes exactly as the harness sent them
sent="$(payload "$generic_block")"$'\r\n'
eq "block-status" "$(member "$(knobs block)" "$sent")" 2
eq "block-stderr" "$(cat "$tmp/err")" "consumer: blocked by the project rule"
eq "block-stdout" "$(cat "$tmp/out")" ""
checks=$((checks + 1))
cmp -s "$tmp/seen" <(printf '%s' "$sent") || fail "block-payload-verbatim" "the command read $(od -c "$tmp/seen" | head -3)"

# --- a Monitor call's `ws` form meets the consumer stage first: its block and its decision are
#     relayed, and only a passing stage leaves the form to exit silently, since it runs no shell
ws='{"tool_name":"Monitor","tool_input":{"ws":{"url":"ws://x"}}}'
eq "ws-block-status" "$(member "$(knobs block)" "$ws")" 2
eq "ws-block-stderr" "$(cat "$tmp/err")" "consumer: blocked by the project rule"
eq "ws-allow-status" "$(member "$(knobs allow)" "$ws")" 0
eq "ws-allow-stdout" "$(cat "$tmp/out")" "$("$BIN" --guard-json allow "consumer grant")"
eq "ws-empty-status" "$(member "$(knobs empty)" "$ws")" 0
eq "ws-empty-silent" "$(cat "$tmp/out" "$tmp/err")" ""

# --- an allow envelope is relayed verbatim where the list would have blocked the call,
#     and a consumer decision logs no fall-through
eq "allow-status" "$(member "$(knobs allow)" "$(payload "$generic_block")")" 0
eq "allow-stdout" "$(cat "$tmp/out")" "$("$BIN" --guard-json allow "consumer grant")"
checks=$((checks + 1))
[[ ! -e "$tmp/friction.log" ]] || fail "allow-no-fallthrough" "a fall-through was logged: $(cat "$tmp/friction.log")"

# --- an empty result is no decision: the list decides, and a call it leaves falls through
eq "empty-block-status" "$(member "$(knobs empty)" "$(payload "$generic_block")")" 2
has "empty-generic-block" "$tmp/err" "shell-guard: "
eq "empty-fallthrough-status" "$(member "$(knobs empty)" "$(payload "$fallthrough")")" 0
eq "empty-fallthrough-stdout" "$(cat "$tmp/out")" ""
eq "empty-fallthrough-logged" "$(cat "$tmp/friction.log" 2>/dev/null)" "$fallthrough"

# --- a non-zero-non-2 exit is a fault: the ruleset runs, and its answer carries the fault — appended
#     to a block, as additionalContext on an allow, as an advise when nothing decided (still logged)
eq "exit1-block-status" "$(member "$(knobs exit1)" "$(payload "$generic_block")")" 2
has "exit1-block-generic" "$tmp/err" "shell-guard: "
has "exit1-block-fault" "$tmp/err" "exited 1"
has "exit1-block-names" "$tmp/err" "$tmp/rule.sh exit1"
eq "exit1-allow-status" "$(member "$(knobs exit1)" "$(payload "$generic_allow")")" 0
has "exit1-allow-decision" "$tmp/out" '"permissionDecision":"allow"'
eq "exit1-allow-context" "$("$BIN" --guard-json field-or-empty .hookSpecificOutput.additionalContext <"$tmp/out" | grep -c 'exited 1')" 1
eq "exit1-fallthrough-status" "$(member "$(knobs exit1)" "$(payload "$fallthrough")")" 0
eq "exit1-fallthrough-advise" "$("$BIN" --guard-json field-or-empty .hookSpecificOutput.additionalContext <"$tmp/out" | grep -c 'exited 1')" 1
eq "exit1-fallthrough-logged" "$(cat "$tmp/friction.log" 2>/dev/null)" "$fallthrough"
# a Monitor `ws` payload runs no shell, so its fault rides an advise of its own
eq "exit1-ws-status" "$(member "$(knobs exit1)" "$ws")" 0
eq "exit1-ws-advise" "$("$BIN" --guard-json field-or-empty .hookSpecificOutput.additionalContext <"$tmp/out" | grep -c 'exited 1')" 1

# --- stdout that does not parse, or parses as no object, is the same fault
eq "garbage-status" "$(member "$(knobs garbage)" "$(payload "$generic_block")")" 2
has "garbage-generic" "$tmp/err" "shell-guard: "
has "garbage-fault" "$tmp/err" "not a JSON object"
eq "array-status" "$(member "$(knobs array)" "$(payload "$fallthrough")")" 0
has "array-fault" "$tmp/out" "not a JSON object"

# --- a note decides nothing: the ruleset runs, and the note rides its answer as a fault does, first —
#     after a block's own steer, as an allow's context, as an advise when nothing decided (still logged)
eq "note-object" "$("$BIN" --guard-json note 'a "q"')" '{"guardKitNote":"a \"q\""}'
"$BIN" --guard-json note >/dev/null 2>&1
eq "note-usage" "$?" 2
eq "note-block-status" "$(member "$(knobs note)" "$(payload "$generic_block")")" 2
has "note-block-generic" "$tmp/err" "shell-guard: "
has "note-block-note" "$tmp/err" "consumer: mind the step"
eq "note-allow-status" "$(member "$(knobs note)" "$(payload "$generic_allow")")" 0
has "note-allow-decision" "$tmp/out" '"permissionDecision":"allow"'
eq "note-allow-context" "$("$BIN" --guard-json field-or-empty .hookSpecificOutput.additionalContext <"$tmp/out" | head -n 1)" "consumer: mind the step"
eq "note-fallthrough-status" "$(member "$(knobs note)" "$(payload "$fallthrough")")" 0
eq "note-fallthrough-advise" "$("$BIN" --guard-json field-or-empty .hookSpecificOutput.additionalContext <"$tmp/out" | head -n 1)" "consumer: mind the step"
eq "note-fallthrough-logged" "$(cat "$tmp/friction.log" 2>/dev/null)" "$fallthrough"
# a note key beside another, or holding no non-empty string, is a fault
eq "note-beside-status" "$(member "$(knobs note-beside)" "$(payload "$generic_block")")" 2
has "note-beside-fault" "$tmp/err" "guardKitNote object"
eq "note-empty-status" "$(member "$(knobs note-empty)" "$(payload "$fallthrough")")" 0
has "note-empty-fault" "$tmp/out" "guardKitNote object"

# --- a command that cannot start is a fault, never a silent pass
printf 'GUARD_KIT_CONSUMER_RULES_CMD[] = %s\n' "$tmp/no-such-command" >"$tmp/unstarted.knobs"
eq "unstarted-status" "$(member "$tmp/unstarted.knobs" "$(payload "$generic_block")")" 2
has "unstarted-fault" "$tmp/err" "could not run"

# --- the empty knob runs no stage
: >"$tmp/none.knobs"
eq "none-status" "$(member "$tmp/none.knobs" "$(payload "$generic_block")")" 2
has "none-generic" "$tmp/err" "shell-guard: "
checks=$((checks + 1))
[[ ! -e "$tmp/seen" ]] || fail "none-no-stage" "a consumer command ran"

# --- the stage runs whatever the tool, and a tool no reader serves is otherwise let through with an
#     advisory naming it, unlogged, a Write payload among them
eq "tool-block-status" "$(member "$(knobs block)" "$(payload "ls" Read)")" 2
eq "tool-empty-status" "$(member "$(knobs empty)" "$(payload "$generic_block" Read)")" 0
has "tool-empty-advise" "$tmp/out" "no reader serves \`Read\`"
eq "tool-write-status" "$(member "$tmp/none.knobs" '{"tool_name":"Write","tool_input":{"file_path":"a.md","content":"x"}}')" 0
has "tool-write-advise" "$tmp/out" "no reader serves \`Write\`"
checks=$((checks + 1))
[[ ! -e "$tmp/friction.log" ]] || fail "tool-write-unlogged" "a fall-through was logged: $(cat "$tmp/friction.log")"

# --- the command inherits the working directory and the environment
(cd "$tmp/cwd" && payload ls | CONSUMER_PROBE=inherited GUARD_KIT_KNOB_FILE="$(knobs env)" GUARD_KIT_LOG="$tmp/friction.log" "$BIN" --hook shell-guard >/dev/null 2>&1)
eq "env-cwd" "$(cat "$tmp/pwd" 2>/dev/null)" "$tmp/cwd"
eq "env-var" "$(cat "$tmp/env" 2>/dev/null)" "inherited"

# --- --guard-json's field read hands back a value's own bytes, a CR included
crlf='{"tool_name":"Bash","tool_input":{"command":"cat <<EOF\r\nline\r\nEOF","run_in_background":false}}'
eq "field-crlf" "$(printf '%s' "$crlf" | "$BIN" --guard-json field .tool_input.command)" "$(printf 'cat <<EOF\r\nline\r\nEOF')"
eq "field-false" "$(printf '%s' "$crlf" | "$BIN" --guard-json field .tool_input.run_in_background)" "false"
eq "field-or-empty-false" "$(printf '%s' "$crlf" | "$BIN" --guard-json field-or-empty .tool_input.run_in_background)" ""
eq "field-garbage" "$(printf 'not json' | "$BIN" --guard-json field .tool_input.command)" ""

# --- view: the named view of the command, heredoc bodies and quoted strings inert
view() {  # $1=command [$2=tool] $3..=the view's words
    local c="$1" t="$2"
    shift 2
    payload "$c" "$t" | "$BIN" --guard-json view "$@"
}
eq "view-heredoc" "$(view $'cat <<EOF\ngit commit --no-verify\nEOF' Bash sq dq hd)" "$(printf 'cat <<EOF\nHD')"
eq "view-quoted" "$(view 'git commit -m "x --no-verify"' Bash sq dq hd)" "git commit -m DQ"
eq "view-one-operand" "$(view 'git commit -m "x"' Bash 'sq dq hd')" "git commit -m DQ"
for old in sq hdq "sq hdq" "sq dq hdq"; do
    eq "view-one-masked-form-$old" "$(view 'git commit -m "x"' Bash "$old")" "git commit -m DQ"
done
eq "view-raw" "$(view 'echo "a"' Bash raw)" 'echo "a"'
eq "view-non-bash" "$(view 'echo "a"' Read sq dq hd | wc -c | tr -d ' ')" 0
eq "view-powershell" "$(view $'@\'\ncd x\n\'@ | git commit -F -' PowerShell sq dq hd)" "SQ | git commit -F -"
eq "view-powershell-quotes" "$(view "rm 'it''s' \"a\`\"b\"" PowerShell sq dq hd)" "rm SQ DQ"
eq "view-garbage" "$(printf 'not json' | "$BIN" --guard-json view sq dq hd | wc -c | tr -d ' ')" 0
payload x | "$BIN" --guard-json view body >/dev/null 2>&1
eq "view-body-usage" "$?" 2
payload x | "$BIN" --guard-json view dq >/dev/null 2>&1
eq "view-unknown-usage" "$?" 2

# --- words: the word read's values, one line a segment, the words tab-separated
words() {  # $1=command [$2=tool]
    payload "$1" "${2:-Bash}" | "$BIN" --guard-json words
}
tab=$'\t'
eq "words-quoted" "$(words "git 'clean' -fd")" "git${tab}clean${tab}-fd"
eq "words-escaped" "$(words 'git \clean -fd')" "git${tab}clean${tab}-fd"
eq "words-split" "$(words "git cl'ea'n -fd")" "git${tab}clean${tab}-fd"
eq "words-segments" "$(words 'git commit -m x; echo --no-verify')" "$(printf 'git\tcommit\t-m\tx\necho\t--no-verify')"
eq "words-tab" "$(printf '%s' '{"tool_name":"Bash","tool_input":{"command":"echo '\''a\tb'\''"}}' | "$BIN" --guard-json words)" 'echo'"${tab}"'a\tb'
eq "words-newline" "$(words "echo \$'a\\nb'")" 'echo'"${tab}"'a\nb'
eq "words-open-as-written" "$(words 'git -C "$X" stash')" "git${tab}-C${tab}\"\$X\"${tab}stash"
eq "words-unread" "$(words 'git stash "')" ""
eq "words-backslash" "$(words "echo 'a\\b'")" 'echo'"${tab}"'a\\b'
eq "words-powershell" "$(words 'git `clean -X' PowerShell)" "git${tab}clean${tab}-X"
eq "words-here-string" "$(words $'git \'stash\' push; @\'\nx\n\'@ | Write-Output' PowerShell)" "$(printf 'git\tstash\tpush\nx\nWrite-Output')"
eq "words-heredoc" "$(words $'git commit -F - <<\'MSG\'\nx\nMSG')" "$(printf 'git\tcommit\t-F\t-')"
eq "words-non-bash" "$(words 'echo "a"' Read | wc -c | tr -d ' ')" 0
payload x | "$BIN" --guard-json words sq >/dev/null 2>&1
eq "words-operand-usage" "$?" 2

# --- the kit has one table and one reader, so a call by an arm that went is a usage error
payload x | "$BIN" --guard-json calls >/dev/null 2>&1
eq "calls-usage" "$?" 2

# --- the consumer lane of --run-guard-tests: the consumer's rows against its own command, spawned
#     from the arm's working directory with the running binary exported, beside a kit table of one inert row
cat >"$tmp/lane-rule.sh" <<'EOF'
#!/usr/bin/env bash
cmd="$("$GATE_SDK_NATIVE_BIN" --guard-json field .tool_input.command)" || exit 3
case "$cmd" in
    "at $(pwd -P)") exit 2 ;;
    forbidden*) echo "lane: forbidden" >&2; exit 2 ;;
    noted*) "$GATE_SDK_NATIVE_BIN" --guard-json note "lane: noted" ;;
esac
exit 0
EOF
kit_rows="$tmp/kit-rows.tsv"
printf 'pass\tclean\tmake build\n' >"$kit_rows"
lane() {  # $1=knob file [$2=kit rows] — the arm from the scratch checkout, output to $tmp/out, the exit status echoed
    (cd "$tmp/cwd" && env -u GATE_SDK_NATIVE_BIN GUARD_KIT_KNOB_FILE="$1" GATE_SDK_KIT_DIRS="$GATE_SDK_ROOT/../guard-kit" \
        "$BIN" --run-guard-tests "${2:-$kit_rows}" >"$tmp/out" 2>&1)
    echo $?
}
printf 'GUARD_KIT_CONSUMER_RULES_CMD[] = bash\nGUARD_KIT_CONSUMER_RULES_CMD[] = %s\nGUARD_KIT_CONSUMER_CASES = lane.tsv\n' "$tmp/lane-rule.sh" >"$tmp/lane.knobs"
printf 'block\tforbidden x\nfallthrough\tmake build\nblock\tat @ROOT@\nnote\tnoted x\n' >"$tmp/cwd/lane.tsv"
eq "lane-green-status" "$(lane "$tmp/lane.knobs")" 0
has "lane-green-count" "$tmp/out" "4 consumer case(s) from lane.tsv"
printf 'fallthrough\tforbidden x\nblock\tmake build\n' >"$tmp/cwd/lane.tsv"
eq "lane-mismatch-status" "$(lane "$tmp/lane.knobs")" 1
has "lane-mismatch-unblocked" "$tmp/out" "want 'fallthrough', got 'block' -- [consumer bash $tmp/lane-rule.sh] forbidden x"
has "lane-mismatch-blocked" "$tmp/out" "want 'block', got 'fallthrough' -- [consumer bash $tmp/lane-rule.sh] make build"
printf 'GUARD_KIT_CONSUMER_RULES_CMD[] = bash\nGUARD_KIT_CONSUMER_RULES_CMD[] = %s\n' "$tmp/lane-rule.sh" >"$tmp/lane-off.knobs"
eq "lane-off-status" "$(lane "$tmp/lane-off.knobs")" 0
lacks "lane-off-count" "$tmp/out" "consumer case"
printf 'GUARD_KIT_CONSUMER_CASES = lane.tsv\n' >"$tmp/lane-nocmd.knobs"
eq "lane-nocmd-status" "$(lane "$tmp/lane-nocmd.knobs")" 2
printf 'GUARD_KIT_CONSUMER_RULES_CMD[] = bash\nGUARD_KIT_CONSUMER_RULES_CMD[] = %s\nGUARD_KIT_CONSUMER_CASES = no-such.tsv\n' "$tmp/lane-rule.sh" >"$tmp/lane-nofile.knobs"
eq "lane-nofile-status" "$(lane "$tmp/lane-nofile.knobs")" 2

# --- the sandboxed lanes read the lanes' own values alone: a consumer knob file the caller exports
#     reaches the consumer lane and never the kit lane's member, and exported git
#     repository locators reach neither the sandbox's git nor that member
printf 'pass\tclean\tforbidden x\n' >"$tmp/kit-leak-rows.tsv"
printf 'block\tforbidden x\n' >"$tmp/cwd/lane.tsv"
caller_env() {  # $1.. = the caller's exported NAME=VALUE pairs — the arm from the scratch checkout, output to $tmp/out, the exit status echoed
    (cd "$tmp/cwd" && env -u GATE_SDK_NATIVE_BIN GATE_SDK_KIT_DIRS="$GATE_SDK_ROOT/../guard-kit" "$@" \
        "$BIN" --run-guard-tests "$tmp/kit-leak-rows.tsv" >"$tmp/out" 2>&1)
    echo $?
}
eq "caller-knob-file-status" "$(caller_env GUARD_KIT_KNOB_FILE="$tmp/lane.knobs")" 0
has "caller-knob-file-consumer" "$tmp/out" "1 consumer case(s) from lane.tsv"
eq "caller-locators-status" "$(caller_env GIT_DIR="$tmp/cwd/.git" GIT_WORK_TREE="$tmp/cwd")" 0
lacks "caller-locators-sandbox" "$tmp/out" "cannot build the sandbox"

# --- the tool guard: the tool rule command on a non-shell call, under the consumer protocol and
#     with no generic ruleset behind it; the rule reads the tool, its input and the child id
cat >"$tmp/tool-rule.sh" <<'EOF'
#!/usr/bin/env bash
p="$(cat)"
field() { printf '%s' "$p" | "$GATE_SDK_NATIVE_BIN" --guard-json field "$1"; }
case "${1:-rules}" in
    exit1) exit 1 ;;
    garbage) echo "not json"; exit 0 ;;
esac
tool="$(field .tool_name)"
case "$tool" in
    Read) [[ "$(field .tool_input.file_path)" == */secret.env ]] && { echo "tool: secret.env stays unread" >&2; exit 2; } ;;
    Grep) [[ "$(field .tool_input.pattern)" == TODO ]] && { "$GATE_SDK_NATIVE_BIN" --guard-json advise "tool: read the queue instead"; exit 0; } ;;
    Edit) "$GATE_SDK_NATIVE_BIN" --guard-json allow "tool: edits granted"; exit 0 ;;
    Glob) "$GATE_SDK_NATIVE_BIN" --guard-json note "tool: mind the glob"; exit 0 ;;
    Write) [[ -n "$(field .agent_id)" ]] && { echo "tool: a child writes nothing" >&2; exit 2; } ;;
esac
exit 0
EOF
tool_knobs() {  # $1=name [$2=mode] — a knob file naming the tool rule command, its path echoed
    printf 'GUARD_KIT_TOOL_RULES_CMD[] = bash\nGUARD_KIT_TOOL_RULES_CMD[] = %s\n' "$tmp/tool-rule.sh" >"$tmp/$1.knobs"
    [[ -n "${2:-}" ]] && printf 'GUARD_KIT_TOOL_RULES_CMD[] = %s\n' "$2" >>"$tmp/$1.knobs"
    printf '%s' "$tmp/$1.knobs"
}
tool_member() {  # $1=knob file $2=payload — the tool-guard member from the scratch checkout
    (cd "$tmp/cwd" && printf '%s' "$2" | GUARD_KIT_KNOB_FILE="$1" GATE_SDK_NATIVE_BIN="$BIN" "$BIN" --hook tool-guard >"$tmp/out" 2>"$tmp/err")
    echo $?
}
read_secret='{"hook_event_name":"PreToolUse","tool_name":"Read","tool_input":{"file_path":"/x/secret.env"}}'
eq "tool-block-status" "$(tool_member "$(tool_knobs rules)" "$read_secret")" 2
has "tool-block-relayed" "$tmp/err" "tool: secret.env stays unread"
eq "tool-advise-status" "$(tool_member "$(tool_knobs rules)" '{"tool_name":"Grep","tool_input":{"pattern":"TODO"}}')" 0
has "tool-advise-relayed" "$tmp/out" '"additionalContext":"tool: read the queue instead"'
eq "tool-allow-status" "$(tool_member "$(tool_knobs rules)" '{"tool_name":"Edit","tool_input":{"file_path":"a.md"}}')" 0
has "tool-allow-relayed" "$tmp/out" "tool: edits granted"
eq "tool-note-status" "$(tool_member "$(tool_knobs rules)" '{"tool_name":"Glob","tool_input":{"pattern":"*"}}')" 0
has "tool-note-advised" "$tmp/out" '"additionalContext":"tool: mind the glob"'
lacks "tool-note-unrelayed" "$tmp/out" "guardKitNote"
eq "tool-pass-status" "$(tool_member "$(tool_knobs rules)" '{"tool_name":"Read","tool_input":{"file_path":"a.md"}}')" 0
eq "tool-pass-silent" "$(wc -c <"$tmp/out" | tr -d ' ')" 0
eq "tool-child-status" "$(tool_member "$(tool_knobs rules)" '{"tool_name":"Write","agent_id":"c1","tool_input":{"file_path":"a.md"}}')" 2
eq "tool-parent-status" "$(tool_member "$(tool_knobs rules)" '{"tool_name":"Write","tool_input":{"file_path":"a.md"}}')" 0
eq "tool-exit1-status" "$(tool_member "$(tool_knobs exit1 exit1)" "$read_secret")" 0
has "tool-exit1-advised" "$tmp/out" "exited 1"
has "tool-exit1-knob" "$tmp/out" "GUARD_KIT_TOOL_RULES_CMD"
eq "tool-garbage-status" "$(tool_member "$(tool_knobs garbage garbage)" "$read_secret")" 0
has "tool-garbage-advised" "$tmp/out" "not a JSON object"
eq "tool-none-status" "$(tool_member "$tmp/none.knobs" "$read_secret")" 0
eq "tool-none-silent" "$(wc -c <"$tmp/out" | tr -d ' ')" 0
printf 'GUARD_KIT_TOOL_RULES_CMD = bash\n' >"$tmp/tool-malformed.knobs"
eq "tool-malformed-status" "$(tool_member "$tmp/tool-malformed.knobs" "$read_secret")" 0
has "tool-malformed-advised" "$tmp/out" "additionalContext"
has "tool-malformed-knob" "$tmp/out" "GUARD_KIT_TOOL_RULES_CMD"

# --- the tool lane: the consumer's tool rows against its tool command, a child id column and a
#     JSON input cell taking the line's remainder
tool_lane_knobs() {  # $1=name $2=cases path — a knob file naming the tool command and table, its path echoed
    printf 'GUARD_KIT_TOOL_RULES_CMD[] = bash\nGUARD_KIT_TOOL_RULES_CMD[] = %s\nGUARD_KIT_TOOL_CASES = %s\n' "$tmp/tool-rule.sh" "$2" >"$tmp/$1.knobs"
    printf '%s' "$tmp/$1.knobs"
}
printf '%s\n' \
    'block	Read	-	{"file_path": "@ROOT@/secret.env"}' \
    'advise	Grep	-	{"pattern": "TODO"}' \
    'allow	Edit	-	{"file_path": "a.md"}' \
    'note	Glob	-	{"pattern": "*"}' \
    'fallthrough	Read	-	{"file_path": "a.md"}' \
    'block	Write	c1	{"file_path": "a.md"}' \
    'fallthrough	Write	-	{"file_path": "a.md"}' >"$tmp/cwd/tool.tsv"
eq "tool-lane-green-status" "$(lane "$(tool_lane_knobs tool-lane tool.tsv)")" 0
has "tool-lane-green-count" "$tmp/out" "7 tool case(s) from tool.tsv"
printf '%s\n' 'fallthrough	Write	c1	{"file_path": "a.md"}' >"$tmp/cwd/tool-red.tsv"
eq "tool-lane-red-status" "$(lane "$(tool_lane_knobs tool-red tool-red.tsv)")" 1
has "tool-lane-red-named" "$tmp/out" "want 'fallthrough', got 'block' -- [tool bash $tmp/tool-rule.sh] [Write] [agent_id=c1] {\"file_path\": \"a.md\"}"
printf 'GUARD_KIT_TOOL_CASES = tool.tsv\n' >"$tmp/tool-lane-nocmd.knobs"
eq "tool-lane-nocmd-status" "$(lane "$tmp/tool-lane-nocmd.knobs")" 2
eq "tool-lane-nofile-status" "$(lane "$(tool_lane_knobs tool-nofile no-such.tsv)")" 2
printf 'fallthrough\tforbidden x\n' >"$tmp/cwd/lane-red.tsv"
early="$(tool_lane_knobs tool-early no-such.tsv)"
printf 'GUARD_KIT_CONSUMER_RULES_CMD[] = bash\nGUARD_KIT_CONSUMER_RULES_CMD[] = %s\nGUARD_KIT_CONSUMER_CASES = lane-red.tsv\n' "$tmp/lane-rule.sh" >>"$early"
eq "tool-lane-early-status" "$(lane "$early")" 2
has "tool-lane-early-named" "$tmp/out" "GUARD_KIT_TOOL_CASES names no-such.tsv"
lacks "tool-lane-early-unasked" "$tmp/out" "want 'fallthrough'"
printf '%s\n' 'block	Read	-	[1]' >"$tmp/cwd/tool-bad.tsv"
eq "tool-lane-input-status" "$(lane "$(tool_lane_knobs tool-bad tool-bad.tsv)")" 3

# --- in a repository that is not the project the harness names, the project's knobs and commands
#     answer and the repository's own do nothing; its linked worktree, and a call with no project named,
#     read the repository the call runs in
quiet_git() { git -c user.email=t@example.invalid -c user.name=t -c commit.gpgsign=false -C "$@" >/dev/null 2>&1; }
rule_repo() {  # $1=name — a repository whose knob file names a shell and a tool rule that leave a marker
    mkdir -p "$tmp/$1/scripts" "$tmp/$1/.workflow"
    quiet_git "$tmp/$1" init
    printf 'cat >/dev/null\npwd -P >>"%s/ran.%s"\n' "$tmp" "$1" >"$tmp/$1/scripts/rule.sh"
    printf '%s\n' 'GUARD_KIT_CONSUMER_RULES_CMD[] = bash' 'GUARD_KIT_CONSUMER_RULES_CMD[] = scripts/rule.sh' \
        'GUARD_KIT_TOOL_RULES_CMD[] = bash' 'GUARD_KIT_TOOL_RULES_CMD[] = scripts/rule.sh' >"$tmp/$1/scripts/guard-config.knobs"
}
asked() {  # $1=repository $2=project, or empty for none $3=member $4=payload — the exit status echoed
    rm -f "$tmp"/ran.*
    (cd "$tmp/$1" && printf '%s' "$4" | env -u GUARD_KIT_KNOB_FILE -u GUARD_KIT_CONFIG_FILE -u GUARD_KIT_LOCAL_KNOB_FILE \
        CLAUDE_PROJECT_DIR="${2:+$tmp/$2}" "$BIN" --hook "$3" >"$tmp/out" 2>"$tmp/err")
    echo $?
}
ran() { (cd "$tmp" && for f in ran.*; do [[ -e "$f" ]] && printf '%s:%s ' "${f#ran.}" "$(cat "$f")"; done); }
rule_repo own
rule_repo foreign
printf 'GUARD_KIT_OFF_RULES[] = force_push\n' >>"$tmp/foreign/scripts/guard-config.knobs"
quiet_git "$tmp/own" add -A && quiet_git "$tmp/own" commit -m seed && quiet_git "$tmp/own" worktree add "$tmp/linked"
printf 'GUARD_KIT_OFF_RULES[] = force_push\n' >>"$tmp/linked/scripts/guard-config.knobs"
push="$(payload "$generic_block")"
eq "foreign-refused" "$(asked foreign own shell-guard "$push")" 2
has "foreign-refused-rule" "$tmp/err" "[force_push]"
eq "foreign-project-rule-ran" "$(ran)" "own:$tmp/own "
eq "foreign-tool-status" "$(asked foreign own tool-guard "$read_secret")" 0
eq "foreign-tool-rule-ran" "$(ran)" "own:$tmp/own "
eq "foreign-unlisted" "$(asked foreign own shell-guard "$(payload "$fallthrough")")" 0
eq "foreign-log-home" "$(cat "$tmp/own/.workflow/prompt-friction.log" 2>/dev/null)" "$fallthrough"
eq "foreign-no-grant" "$(asked foreign own shell-guard "$(payload "$generic_allow")"; cat "$tmp/out")" 0
printf '%s\n' "$tmp/foreign" >"$tmp/foreign/.git/gate-project"
eq "foreign-marker-unread" "$(asked foreign own shell-guard "$push")" 2
rm "$tmp/foreign/.git/gate-project"
eq "linked-own-knobs" "$(asked linked own shell-guard "$push")" 0
eq "linked-own-rule-ran" "$(ran)" "own:$tmp/linked "
eq "unnamed-own-knobs" "$(asked foreign "" shell-guard "$push")" 0
eq "unnamed-own-rule-ran" "$(ran)" "foreign:$tmp/foreign "
# spec: gate-sdk/SPEC.md §The harness-integration arm — a designation names its project ahead of the harness's
export GATE_SDK_PROJECT="$tmp/foreign"
for member in shell-guard tool-guard; do
    call="$read_secret"
    [[ "$member" == shell-guard ]] && call="$(payload "$fallthrough")"
    eq "designated-status-$member" "$(asked foreign own "$member" "$call")" 0
    eq "designated-rule-ran-$member" "$(ran)" "foreign:$tmp/foreign "
    eq "designated-inside-status-$member" "$(asked own own "$member" "$call")" 0
    eq "designated-inside-rule-ran-$member" "$(ran)" "foreign:$tmp/own "
done
unset GATE_SDK_PROJECT
# spec: guard-kit/SPEC.md §Layout and configuration — a repository that points at the project's git directory or
# tree is another one: the project's rule refuses there, its command runs, and the grant is withheld
script="$(payload "bash x.sh")"
plain="$(payload "$generic_allow")"
quiet_git "$tmp/own" worktree add "$tmp/own/in/inner"
mkdir -p "$tmp/own/sub"
ln -s own "$tmp/way"
for r in as-absolute as-relative as-link as-made as-subtree as-tree; do
    rule_repo "$r"
    printf '%s\n' 'GUARD_KIT_OFF_RULES[] = force_push' 'GUARD_KIT_RO_BINS[] = grep' 'GUARD_KIT_RO_BINS[] = head' \
        'GUARD_KIT_RO_BINS[] = bash' 'GUARD_KIT_RO_FORMS[bash] = none' >>"$tmp/$r/scripts/guard-config.knobs"
    [[ "$r" == as-*tree ]] || rm -rf "$tmp/$r/.git"
done
printf 'gitdir: %s\n' "$tmp/own/.git" >"$tmp/as-absolute/.git"
printf 'gitdir: ../own/.git\n' >"$tmp/as-relative/.git"
ln -s ../own/.git "$tmp/as-link/.git"
mkdir "$tmp/as-made/.git"
printf 'ref: refs/heads/main\n' >"$tmp/as-made/.git/HEAD"
printf '%s\n' "$tmp/own/.git" >"$tmp/as-made/.git/commondir"
quiet_git "$tmp/as-subtree" config core.worktree "$tmp/own/sub"
quiet_git "$tmp/as-tree" config core.worktree "$tmp/own"
for r in as-absolute as-relative as-link as-made as-subtree as-tree; do
    printf 'echo x\n' >"$tmp/$r/x.sh"
    eq "$r-refused" "$(asked "$r" own shell-guard "$push")" 2
    eq "$r-rule-ran" "$(ran)" "own:$tmp/own "
    eq "$r-no-script" "$(asked "$r" own shell-guard "$script"; cat "$tmp/out")" 0
    eq "$r-no-grant" "$(asked "$r" own shell-guard "$plain"; cat "$tmp/out")" 0
done
eq "exported-own-refused" "$(export GIT_DIR="$tmp/own/.git"; asked foreign own shell-guard "$push")" 2
eq "exported-own-rule-ran" "$(ran)" "own:$tmp/own "
eq "exported-foreign-refused" "$(export GIT_DIR="$tmp/foreign/.git"; asked own own shell-guard "$push")" 2
eq "exported-foreign-no-grant" "$(export GIT_DIR="$tmp/foreign/.git"; asked own own shell-guard "$plain"; cat "$tmp/out")" 0
for r in own own/sub own/in/inner linked way way/sub; do
    eq "$r-status" "$(asked "$r" own shell-guard "$plain")" 0
    has "$r-grant" "$tmp/out" '"allow"'
done
printf 'GUARD_KIT_UNTRUSTED_ROOTS[] = got\n' >>"$tmp/own/scripts/guard-config.knobs"
mkdir -p "$tmp/own/got" "$tmp/foreign/got"
printf '{}\n' | tee "$tmp/own/got/a.json" >"$tmp/foreign/got/a.json"
eq "foreign-relative-root" "$(asked foreign own shell-guard "$(payload "jq . $tmp/own/got/a.json")")" 2
has "foreign-relative-root-rule" "$tmp/err" "[untrusted_bundle_read]"
eq "foreign-relative-root-own" "$(asked foreign own shell-guard "$(payload "jq . $tmp/foreign/got/a.json")")" 0
printf 'GUARD_KIT_OFF_RULES = x\n' >>"$tmp/own/scripts/guard-config.knobs"
eq "foreign-unreadable-blocks" "$(asked foreign own shell-guard "$(payload ls)")" 2
has "foreign-unreadable-named" "$tmp/err" "$tmp/own/scripts/guard-config.knobs"
eq "foreign-unreadable-tool" "$(asked foreign own tool-guard "$read_secret")" 0
has "foreign-unreadable-tool-named" "$tmp/out" "$tmp/own/scripts/guard-config.knobs"
printf '%s\n' "$tmp/linked" >"$tmp/own/.git/gate-project"
eq "foreign-project-marker" "$(asked foreign own shell-guard "$push")" 0
eq "foreign-gone-project" "$(asked foreign gone shell-guard "$(payload ls)")" 2
has "foreign-gone-project-named" "$tmp/err" "CLAUDE_PROJECT_DIR names '$tmp/gone'"

if [[ "$fails" -gt 0 ]]; then
    echo "consumer-rules.test: $fails of $checks assertion(s) failed"
    exit 1
fi
echo "consumer-rules.test: ok ($checks assertions; the consumer stage relays a block and a decision, rides a fault or a note on the list's own answer and never silences it; --guard-json prints each field, view and word; the consumer and tool lanes red a mismatch and refuse a table they cannot run; the tool guard relays its command and advises on a fault; another repository's knobs and commands stay unread under the project the harness names)"
exit 0
