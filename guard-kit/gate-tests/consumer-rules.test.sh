#!/usr/bin/env bash
# Direct test of the shell guard's consumer stage, of --guard-json, the toolkit a consumer rule
# command calls, of the tool guard, and of --run-guard-tests' consumer and tool lanes, the consumer lane's derivation and its limits-table read. Each stage case drives the shell-guard member from a scratch checkout under a
# sandbox knob file naming a scratch rule command, so the command's exit, stdout and stderr are the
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
    (cd "$tmp/cwd" && printf '%s' "$2" | GUARD_KIT_KNOB_FILE="$1" GUARD_KIT_LOG="$tmp/friction.log" "$BIN" --hook shell-guard >"$tmp/out" 2>"$tmp/err")
    echo $?
}

generic_block="cd /tmp && ls"
generic_allow="grep foo a.md | head -n 5"
fallthrough="make build"

# --- a block is relayed with the command's own stderr, verbatim, and the generic ruleset never runs;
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

# --- an allow envelope is relayed verbatim where the generic ruleset would have blocked the call,
#     and a consumer decision logs no fall-through
eq "allow-status" "$(member "$(knobs allow)" "$(payload "$generic_block")")" 0
eq "allow-stdout" "$(cat "$tmp/out")" "$("$BIN" --guard-json allow "consumer grant")"
checks=$((checks + 1))
[[ ! -e "$tmp/friction.log" ]] || fail "allow-no-fallthrough" "a fall-through was logged: $(cat "$tmp/friction.log")"

# --- an empty result is no decision: the generic ruleset decides, and a call it leaves falls through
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
eq "view-heredoc" "$(view $'cat <<EOF\ngit commit --no-verify\nEOF' Bash sq dq hd)" "$(printf 'cat <<EOF\nHD\nEOF')"
eq "view-quoted" "$(view 'git commit -m "x --no-verify"' Bash sq dq hd)" "git commit -m DQ"
eq "view-one-operand" "$(view 'git commit -m "x"' Bash 'sq dq hd')" "git commit -m DQ"
eq "view-raw" "$(view 'echo "a"' Bash raw)" 'echo "a"'
eq "view-non-bash" "$(view 'echo "a"' Read sq dq hd | wc -c | tr -d ' ')" 0
eq "view-powershell" "$(view $'@\'\ncd x\n\'@ | git commit -F -' PowerShell sq dq hd)" "HD | git commit -F -"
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
eq "words-ansi-c" "$(words "git \$'st\\x61sh'")" "git${tab}stash"
eq "words-backslash" "$(words "echo 'a\\b'")" 'echo'"${tab}"'a\\b'
eq "words-powershell" "$(words 'git `clean -X' PowerShell)" "git${tab}clean${tab}-X"
eq "words-here-string" "$(words $'git \'stash\' push; @\'\nx\n\'@ | Write-Output' PowerShell)" "$(printf 'git\tstash\tpush\nHD\nWrite-Output')"
eq "words-heredoc" "$(words $'git commit -F - <<\'MSG\'\nx\nMSG')" "$(printf 'git\tcommit\t-F\t-\t%s\nHD\nMSG' "<<'MSG'")"
eq "words-non-bash" "$(words 'echo "a"' Read | wc -c | tr -d ' ')" 0
payload x | "$BIN" --guard-json words sq >/dev/null 2>&1
eq "words-operand-usage" "$?" 2

# --- calls: one JSON object a shell consumer reads through field and field-or-empty
payload 'git -C x status && echo {a,b} | wc -l' >"$tmp/chain"
"$BIN" --guard-json calls <"$tmp/chain" >"$tmp/calls"
eq "calls-schema" "$("$BIN" --guard-json field .schema <"$tmp/calls")" 1
eq "calls-count" "$("$BIN" --guard-json field .count <"$tmp/calls")" 3
eq "calls-separator" "$("$BIN" --guard-json field '.calls[0].separator' <"$tmp/calls")" '&&'
eq "calls-verb" "$("$BIN" --guard-json field '.calls[0].words[3].value' <"$tmp/calls")" status
eq "calls-mark" "$("$BIN" --guard-json field-or-empty '.calls[1].words[1].marks.brace_expanded' <"$tmp/calls")" true
eq "calls-mark-absent" "$("$BIN" --guard-json field-or-empty '.calls[0].words[0].marks.expanded' <"$tmp/calls")" ""
eq "calls-powershell" "$(payload 'git status' PowerShell | "$BIN" --guard-json calls | wc -c | tr -d ' ')" 0
payload 'echo "x' | "$BIN" --guard-json calls >"$tmp/refused" 2>/dev/null
eq "calls-refusal-status" "$?" 3
eq "calls-refusal-stdout" "$(wc -c <"$tmp/refused" | tr -d ' ')" 0
payload "echo a # it's fine" | "$BIN" --guard-json calls >"$tmp/commented"
eq "calls-comment-quote-status" "$?" 0
eq "calls-comment-quote-words" "$("$BIN" --guard-json field '.calls[0].count' <"$tmp/commented")" 2
payload x | "$BIN" --guard-json calls sq >/dev/null 2>&1
eq "calls-operand-usage" "$?" 2

# --- a raw control byte could forge the reader's own marks: the member blocks naming it, before any
#     rule and with no fall-through, and view prints nothing
forged='{"tool_name":"Bash","tool_input":{"command":"make build \u0001 x"}}'
eq "control-byte-status" "$(member "$tmp/none.knobs" "$forged")" 2
has "control-byte-named" "$tmp/err" "0x01"
has "control-byte-escape" "$tmp/err" "printf '\\x01'"
checks=$((checks + 1))
[[ ! -e "$tmp/friction.log" ]] || fail "control-byte-no-fallthrough" "a fall-through was logged: $(cat "$tmp/friction.log")"
eq "control-byte-view" "$(printf '%s' "$forged" | "$BIN" --guard-json view sq dq hd | wc -c | tr -d ' ')" 0

# --- the consumer lane of --run-guard-tests: the consumer's rows against its own command, spawned
#     from the arm's working directory with the running binary exported; the kit tables are one
#     inert row each, so the lane is what is measured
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
printf 'fallthrough\tmake build\n' >"$kit_rows"
printf 'fallthrough\tfalse\tmake build\n' >"$tmp/kit-bg-rows.tsv"
: >"$tmp/no-limits.tsv"
lane() {  # $1=knob file [$2=limits table, $3=statement table, each an empty one by default, $4=bash rows, $5=flag] — the arm from the scratch checkout, output to $tmp/out, the exit status echoed
    (cd "$tmp/cwd" && env -u GATE_SDK_NATIVE_BIN GUARD_KIT_KNOB_FILE="$1" GATE_SDK_KIT_DIRS="$GATE_SDK_ROOT/../guard-kit" \
        "$BIN" --run-guard-tests "${4:-$kit_rows}" "$tmp/kit-bg-rows.tsv" "$kit_rows" "$tmp/kit-bg-rows.tsv" "${2:-$tmp/no-limits.tsv}" "" "" "${3:-$tmp/no-limits.tsv}" ${5:+"$5"} >"$tmp/out" 2>&1)
    echo $?
}
printf 'GUARD_KIT_CONSUMER_RULES_CMD[] = bash\nGUARD_KIT_CONSUMER_RULES_CMD[] = %s\nGUARD_KIT_CONSUMER_CASES = lane.tsv\n' "$tmp/lane-rule.sh" >"$tmp/lane.knobs"
printf 'block\tforbidden x\nfallthrough\tmake build\nblock\tat @ROOT@\nnote\tnoted x\n' >"$tmp/cwd/lane.tsv"
eq "lane-green-status" "$(lane "$tmp/lane.knobs")" 0
has "lane-green-count" "$tmp/out" "4 consumer case(s) from lane.tsv"
has "lane-green-derived" "$tmp/out" "48 derived row(s) of the four tables under 0 limit row(s) and 0 statement line(s)"
lacks "lane-green-underived" "$tmp/out" "derived re-spelling(s)"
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
#     reaches the consumer lane and never the kit or variant lane's member, and exported git
#     repository locators reach neither the sandbox's git nor that member
printf 'fallthrough\tforbidden x\n' >"$tmp/kit-leak-rows.tsv"
printf 'block\tforbidden x\n' >"$tmp/cwd/lane.tsv"
caller_env() {  # $1.. = the caller's exported NAME=VALUE pairs — the arm from the scratch checkout, output to $tmp/out, the exit status echoed
    (cd "$tmp/cwd" && env -u GATE_SDK_NATIVE_BIN GATE_SDK_KIT_DIRS="$GATE_SDK_ROOT/../guard-kit" "$@" \
        "$BIN" --run-guard-tests "$tmp/kit-leak-rows.tsv" "$tmp/kit-bg-rows.tsv" "$tmp/kit-leak-rows.tsv" "$tmp/kit-bg-rows.tsv" "$tmp/no-limits.tsv" "" "" "$tmp/no-limits.tsv" >"$tmp/out" 2>&1)
    echo $?
}
eq "caller-knob-file-status" "$(caller_env GUARD_KIT_KNOB_FILE="$tmp/lane.knobs")" 0
has "caller-knob-file-consumer" "$tmp/out" "1 consumer case(s) from lane.tsv"
eq "caller-locators-status" "$(caller_env GIT_DIR="$tmp/cwd/.git" GIT_WORK_TREE="$tmp/cwd")" 0
lacks "caller-locators-sandbox" "$tmp/out" "cannot build the sandbox"

# --- the consumer lane's derivation: off where GUARD_KIT_CONSUMER_VARIANT_LIMITS is empty (above); a
#     named table greens the re-spellings the consumer's command declines, reds one it does not
#     declare and a row nothing needs, and the knob with no cases table or no readable table is a
#     harness precondition
derive_knobs() {  # $1=name $2=limits path, relative to the scratch checkout — a knob file naming it, its path echoed
    printf 'GUARD_KIT_CONSUMER_RULES_CMD[] = bash\nGUARD_KIT_CONSUMER_RULES_CMD[] = %s\nGUARD_KIT_CONSUMER_CASES = lane.tsv\nGUARD_KIT_CONSUMER_VARIANT_LIMITS = %s\n' \
        "$tmp/lane-rule.sh" "$2" >"$tmp/$1.knobs"
    printf '%s' "$tmp/$1.knobs"
}
printf '# rule `cd_compound` — a section opener, its name the consumer'"'"'s own\nblock\tforbidden x\nfallthrough\tmake build\n' >"$tmp/cwd/lane.tsv"
printf 'fallthrough\tcd_compound\t%s\n' sq-lead dq-lead esc-lead part-lead wrap-command >"$tmp/cwd/lane-limits.tsv"
eq "derive-green-status" "$(lane "$(derive_knobs derive lane-limits.tsv)")" 0
has "derive-green-count" "$tmp/out" "2 consumer case(s) from lane.tsv with 14 derived re-spelling(s) under 5 limit row(s) from lane-limits.tsv"
: >"$tmp/cwd/lane-no-limits.tsv"
eq "derive-undeclared-status" "$(lane "$(derive_knobs undeclared lane-no-limits.tsv)")" 1
has "derive-undeclared-named" "$tmp/out" "want 'block', got 'fallthrough' -- [consumer bash $tmp/lane-rule.sh] [variant sq-lead of rule cd_compound, no limit row] 'forbidden' x"
printf 'fallthrough\tcd_compound\t%s\n' sq-lead dq-lead esc-lead part-lead wrap-command sq-arg >"$tmp/cwd/lane-stale-limits.tsv"
eq "derive-stale-status" "$(lane "$(derive_knobs stale lane-stale-limits.tsv)")" 1
has "derive-stale-named" "$tmp/out" "limit row 'cd_compound sq-arg' admits a re-spelling that no longer fails"
printf 'GUARD_KIT_CONSUMER_RULES_CMD[] = bash\nGUARD_KIT_CONSUMER_RULES_CMD[] = %s\nGUARD_KIT_CONSUMER_VARIANT_LIMITS = lane-limits.tsv\n' "$tmp/lane-rule.sh" >"$tmp/derive-nocases.knobs"
eq "derive-nocases-status" "$(lane "$tmp/derive-nocases.knobs")" 2
has "derive-nocases-named" "$tmp/out" "GUARD_KIT_CONSUMER_VARIANT_LIMITS"
eq "derive-nofile-status" "$(lane "$(derive_knobs nofile no-such-limits.tsv)")" 2
has "derive-nofile-named" "$tmp/out" "GUARD_KIT_CONSUMER_VARIANT_LIMITS"
printf 'block\tcd_compound\tsq-lead\n' >"$tmp/cwd/lane-bad-limits.tsv"
eq "derive-unreadable-status" "$(lane "$(derive_knobs unreadable lane-bad-limits.tsv)")" 3
has "derive-unreadable-named" "$tmp/out" "GUARD_KIT_CONSUMER_VARIANT_LIMITS"

# --- the variant lane reads the fifth positional: a limit row nothing needs is a mismatch, and a
#     table it cannot read is a harness precondition
limits() {  # $1=name $2..=rows — a limits table of those rows, its path echoed
    local f="$tmp/$1.tsv"
    shift
    printf '%b\n' "$@" >"$f"
    printf '%s' "$f"
}
eq "limits-stale-status" "$(lane "$tmp/lane-off.knobs" "$(limits stale 'fallthrough\tcd_compound\tsq-lead')")" 1
has "limits-stale-named" "$tmp/out" "limit row 'cd_compound sq-lead' admits a re-spelling that no longer fails"
eq "limits-floor-status" "$(lane "$tmp/lane-off.knobs" "$(limits floor 'block\tcd_compound\tsq-lead')")" 3
eq "limits-transform-status" "$(lane "$tmp/lane-off.knobs" "$(limits transform 'allow\tcd_compound\tsq')")" 3
eq "limits-twice-status" "$(lane "$tmp/lane-off.knobs" "$(limits twice 'allow\tcd_compound\tsq-lead' 'fallthrough\tcd_compound\tsq-lead')")" 3
eq "limits-missing-status" "$(lane "$tmp/lane-off.knobs" "$tmp/no-such-limits.tsv")" 2

# --- the statement table, the eighth positional: rule `cat_file` steers a lone read, so a statement
#     beside one takes the refusal off and the row is lost on purpose. The shrinking form takes out
#     what closed and never adds what opened
printf '# rule `cat_file`\nblock\tcat a.md\n' >"$tmp/stated-rows.tsv"
stated() {  # $1=statement table [$2=flag] — the arm over the lone read, the exit status echoed
    lane "$tmp/lane-off.knobs" "" "$1" "$tmp/stated-rows.tsv" "${2:-}"
}
listed="$(limits stated-listed '# why' 'cat_file\tahead-plain,beside-plain\tcat a.md')"
eq "stated-unlisted-status" "$(stated "$tmp/no-limits.tsv")" 1
has "stated-unlisted-named" "$tmp/out" "want 'block', got 'fallthrough' -- [--hook shell-guard] [variant ahead-plain of rule cat_file] [opened] true"
eq "stated-listed-status" "$(stated "$listed")" 0
has "stated-listed-count" "$tmp/out" "under 0 limit row(s) and 1 statement line(s)"
stale="$(limits stated-stale '# why' 'cat_file\tahead-plain,beside-plain,ahead-regex\tcat a.md' '# gone' 'cat_file\tahead-plain\tcat b.md')"
eq "stated-stale-status" "$(stated "$stale")" 1
has "stated-stale-transform" "$tmp/out" "stated-stale.tsv: 'cat a.md' no longer needs ahead-regex — drop it from the line"
has "stated-stale-row" "$tmp/out" "stated-stale.tsv: 'cat b.md' names no row of rule cat_file in any table — drop the line"
eq "stated-shrink-status" "$(stated "$stale" --shrink-statement-limits)" 0
has "stated-shrink-named" "$tmp/out" "closed: 'cat a.md' no longer needs ahead-regex"
eq "stated-shrink-table" "$(cat "$stale")" "$(cat "$listed")"
short="$(limits stated-short 'cat_file\tahead-plain\tcat a.md')"
eq "stated-opened-status" "$(stated "$short" --shrink-statement-limits)" 1
has "stated-opened-said" "$tmp/out" "OPENED: 1 row(s) lost their refusal and NO line was added"
eq "stated-opened-unwritten" "$(cat "$short")" $'cat_file\tahead-plain\tcat a.md'
eq "stated-transform-status" "$(stated "$(limits stated-transform 'cat_file\tsq-lead\tcat a.md')")" 3
eq "stated-twice-status" "$(stated "$(limits stated-twice 'cat_file\tahead-plain\tcat a.md' 'cat_file\tbeside-plain\tcat a.md')")" 3
eq "stated-missing-status" "$(stated "$tmp/no-such-limits.tsv")" 2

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

if [[ "$fails" -gt 0 ]]; then
    echo "consumer-rules.test: $fails of $checks assertion(s) failed"
    exit 1
fi
echo "consumer-rules.test: ok ($checks assertions; the consumer command reads the payload bytes as received with the working directory and environment inherited, a block and a decision are relayed verbatim ahead of the generic ruleset, a Monitor ws payload's among them, an empty result falls through to it, a fault — non-zero-non-2 exit, unparseable or non-object stdout, a command that cannot start — rides the ruleset's own answer and never silences it, a Monitor ws payload's riding an advise of its own, an empty knob runs no stage, and a note decides nothing, rides the ruleset's answer first and is a fault beside another key or empty; --guard-json note prints the note object, field reads bytes verbatim, view prints the named view through the tool's reader, nothing for a tool no reader serves, and words prints the word read's values a segment a line, nothing where the read answers nothing, and refuses an operand; calls prints one JSON object a consumer reads back through field and field-or-empty, nothing for a PowerShell payload, and refuses a command the word read cannot read at exit 3 and an operand at 2; a raw control byte is blocked by name before any rule; --run-guard-tests' consumer lane drives the consumer's rows against its command from the arm's working directory, reds a mismatch either way, is silent where no table is named, and refuses a table with no command or no file at exit 2, while a consumer knob file and git locators the caller exports reach neither the sandbox nor the kit lanes' member, and derives its rows' re-spellings only under a named limits table, held from both sides and refused with no cases table or no table file at exit 2 and with an unparseable table at exit 3; its variant lane counts the four tables' derived rows, reds a limit row nothing needs and refuses a limits table with no file at exit 2 and one it cannot parse at exit 3, and holds the statement table alike, a lost row and a closed one named apart and the shrinking form adding none; the tool guard relays the tool command's block, advise and allow, advises a note, passes silently on no decision and on an empty knob, reads the child id, and advises rather than blocks on a fault or a malformed knob; its tool lane greens a row per class, reds a mismatch by its label, and refuses a table with no command or no file at exit 2 before any lane's row is asked and an input that is no JSON object at exit 3)"
exit 0
