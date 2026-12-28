#!/usr/bin/env bash
# Direct test of the guard knobs whose effect a `decision <TAB> command` row cannot express. The
# decision table's runner feeds every row through one sandbox whose config it never varies, so a
# knob's non-default value has no row to live in; each case here drives the shell-guard member
# under a sandbox knob file selected through GUARD_KIT_KNOB_FILE, the consumer's own selector. Each
# case runs the whole ruleset, so a case another rule decides asserts the deciding rule's text.
#
# Run by the --run-gate-tests arm (any <tests-dir>/*.test.sh; must exit 0).
set -uo pipefail
source "$(dirname "${BASH_SOURCE[0]}")/../../gate-sdk/lib/test-hermetic.sh"

DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"   # guard-kit/
BIN="$GATE_SDK_NATIVE_BIN"
[[ -x "$BIN" ]] || { echo "guard-config-knobs.test: the gate binary $BIN is absent — build it first"; exit 2; }
BIN="$(cd "$(dirname "$BIN")" && pwd -P)/$(basename "$BIN")"

fails=0
checks=0
tmp="$(cd "$(mktemp -d)" && pwd -P)"
trap 'rm -rf "$tmp"' EXIT
mkdir -p "$tmp/cwd"
git -C "$tmp/cwd" init -q

payload() {
    local c="$1"
    c="${c//\\/\\\\}"
    c="${c//\"/\\\"}"
    printf '{"tool_name":"%s",%s"tool_input":{"command":"%s"}}' "${TOOL:-Bash}" "${CHILD:-}" "$c"
}

# One member call under a knob file, from a scratch checkout: stdout to $tmp/out, stderr to
# $tmp/err, the exit status echoed — 2 = blocked, 0 = anything else.
member() {  # $1=config file $2=command
    (cd "${CWD:-$tmp/cwd}" && payload "$2" | GUARD_KIT_KNOB_FILE="$1" GUARD_KIT_LOG="$tmp/friction.log" GUARD_KIT_PRIOR_ART_LOG="$tmp/hits.log" "$BIN" --hook shell-guard >"$tmp/out" 2>"$tmp/err")
    echo $?
}

want() {  # $1=label $2=config $3=command $4=want-rc [$5=text the block must carry]
    checks=$((checks + 1))
    local got; got="$(member "$2" "$3")"
    if [[ "$got" != "$4" ]]; then
        echo "  FAIL [$1]: '$3' under ${2##*/} gave rc=$got, want $4 — $(cat "$tmp/err")"
        fails=$((fails + 1))
    elif [[ -n "${5:-}" ]] && ! grep -qF -- "$5" "$tmp/err"; then
        echo "  FAIL [$1]: '$3' under ${2##*/} did not carry '$5': $(cat "$tmp/err")"
        fails=$((fails + 1))
    fi
}

grants() {  # $1=label $2=config $3=command $4=want (allow|withheld), the read-only pipeline grant
    checks=$((checks + 1))
    local got=withheld
    member "$2" "$3" >/dev/null
    grep -qF '"permissionDecision":"allow"' "$tmp/out" && got=allow
    [[ "$got" == "$4" ]] || {
        echo "  FAIL [$1]: '$3' under ${2##*/} was $got, want $4"
        fails=$((fails + 1))
    }
}

: >"$tmp/defaults.knobs"
printf 'GUARD_KIT_SEARCH_TOOLS =\n' >"$tmp/no-search-tools.knobs"
printf 'GUARD_KIT_SEARCH_TOOLS[] = Grep\n' >"$tmp/grep-only.knobs"
printf 'GUARD_KIT_RO_BINS[] = grep\nGUARD_KIT_RO_BINS[] = md5sum\nGUARD_KIT_RO_FORMS[md5sum] = none\n' >"$tmp/ro-declared.knobs"
printf 'GUARD_KIT_RO_BINS[] = grep\nGUARD_KIT_RO_BINS[] = md5sum\n' >"$tmp/ro-undeclared.knobs"
printf 'GUARD_KIT_RO_BINS[] = grep\nGUARD_KIT_RO_BINS[] = md5sum\nGUARD_KIT_RO_FORMS[md5sum] =\n' >"$tmp/ro-empty.knobs"
printf 'GUARD_KIT_RO_FORMS[head] = -n\n' >"$tmp/ro-override.knobs"

# --- GUARD_KIT_RO_FORMS: a roster member a consumer adds is granted only once it is declared, since
#     an undeclared member is withheld, and an empty declaration is undeclared rather than 'none'
grants "ro-declared"      "$tmp/ro-declared.knobs" "grep foo a.md | md5sum" allow
grants "ro-undeclared"    "$tmp/ro-undeclared.knobs" "grep foo a.md | md5sum" withheld
grants "ro-empty"         "$tmp/ro-empty.knobs"    "grep foo a.md | md5sum" withheld

# --- a consumer entry for a default member replaces the kit's declaration rather than adding to it
grants "ro-kit-head"      "$tmp/defaults.knobs"    "grep foo a.md | head -n 5" allow
grants "ro-override-head" "$tmp/ro-override.knobs" "grep foo a.md | head -n 5" withheld

# --- GUARD_KIT_SEARCH_TOOLS: the kit default names both tools, so both steers fire
want "default-find"       "$tmp/defaults.knobs"        "find lib -type f" 2 "use the Glob tool"
want "default-git-grep"   "$tmp/defaults.knobs"        "git grep foo" 2 "use the Grep tool"

# --- an empty value leaves both rules inert: the tool a steer would name is not there to reach
want "empty-find"         "$tmp/no-search-tools.knobs" "find lib -type f" 0
want "empty-git-grep"     "$tmp/no-search-tools.knobs" "git grep foo" 0

# --- each rule reads its own member and never the other's
want "grep-only-find"     "$tmp/grep-only.knobs"       "find lib -type f" 0
want "grep-only-git-grep" "$tmp/grep-only.knobs"       "git grep foo" 2 "use the Grep tool"

# --- a firing corrective names the allowlisted bare fallback beside the tool, so a session whose
#     toolset lacks the tool is not steered at nothing
want "fallback-find"      "$tmp/defaults.knobs"        "find lib -type f" 2 "find <dir> -type f | sort"
want "fallback-git-grep"  "$tmp/defaults.knobs"        "git grep foo" 2 "grep -rn <pattern> <path>"

# --- rule `git_c_root`'s arm (d): a respelled path names the same file as the knob's resolved value and still
#     fires with the same steer; a differing file falls through
printf 'GUARD_KIT_SETTINGS = %s/settings.json\n' "$tmp" >"$tmp/settings-path.knobs"
: >"$tmp/settings.json"
: >"$tmp/other.json"
k="$tmp/settings-path.knobs"
want "knob-echo-verbatim"   "$k" "GUARD_KIT_SETTINGS=$tmp/settings.json make build" 2 "Run it without the prefix: make build"
want "knob-echo-same-file"  "$k" "GUARD_KIT_SETTINGS=$tmp/./settings.json make build" 2 "Run it without the prefix: make build"
want "knob-echo-other-file" "$k" "GUARD_KIT_SETTINGS=$tmp/other.json make build" 0
# a prefix standing in the command twice is not cut from it, since the first is not always the one matched
want "knob-echo-twice"      "$k" "echo GUARD_KIT_SETTINGS=$tmp/settings.json; FOO=x GUARD_KIT_SETTINGS=$tmp/settings.json make build" 2 "Run the same command without that prefix."
# a call that is the prefix alone leaves no command to spell back
want "knob-echo-alone"      "$k" "export GUARD_KIT_SETTINGS=$tmp/settings.json" 2 "Nothing is left without it, so drop the call."
want "knob-echo-alone-env"  "$k" "env GUARD_KIT_SETTINGS=$tmp/settings.json" 2 "Nothing is left without it, so drop the call."
want "knob-echo-alone-kept" "$k" "ls; export GUARD_KIT_SETTINGS=$tmp/settings.json" 2 "Run it without the prefix: ls"
# a value spelling a placeholder's letters is read as written, so it is steered like any other
mkdir -p "$tmp/SQ"
: >"$tmp/SQ/settings.json"
printf 'GUARD_KIT_SETTINGS = %s/SQ/settings.json\n' "$tmp" >"$tmp/letters-path.knobs"
want "knob-echo-letters"    "$tmp/letters-path.knobs" "GUARD_KIT_SETTINGS=$tmp/SQ/./settings.json make build" 2 "Run it without the prefix: make build"

# --- rules `ro_pipeline` and `allowlist_chain` read an entry whose only '*' is a closing ' *' as granting its bare head, which
#     the harness does: a decorated bare head takes rule `allowlist_chain`'s steer and a read-only tail rule `ro_pipeline`'s
#     grant, an argument-carrying lead and the ':*' and two-star forms are not widened, and a
#     redirected emitter head is left to rule `emitter_write`
printf '{"permissions":{"allow":["Bash(make build *)","Bash(echo *)","Bash(make:*)","Bash(cargo * --x *)"]}}\n' >"$tmp/star.json"
printf 'GUARD_KIT_SETTINGS = %s/star.json\n' "$tmp" >"$tmp/star.knobs"
s="$tmp/star.knobs"
steer="bare — it's a statically allowlisted command"
want   "star-redirect"      "$s" "make build > .tmp/b.log" 2 "run 'make build' $steer"
want   "star-chain"         "$s" "make build; touch x" 2 "run 'make build' $steer"
want   "star-bare"          "$s" "make build" 0
want   "star-args"          "$s" "make build --jobs 2 > .tmp/b.log" 0
want   "colon-not-widened"  "$s" "make > .tmp/b.log" 0
want   "two-star-not-widened" "$s" "cargo > .tmp/b.log" 0
want   "emitter-redirect"   "$s" "echo > notes.md" 2 "don't write 'notes.md' through a redirect"
want   "emitter-chain"      "$s" "echo; touch x" 2 "run 'echo' $steer"
grants "star-ro-tail"       "$s" "make build | head -3" allow
grants "star-args-ro-tail"  "$s" "make build --jobs 2 | head -3" withheld

# --- GUARD_KIT_SCRATCH_POWERSHELL: set, rule `script_interpreter`'s arm (c) steers a PowerShell
#     scratch body to the runner's PowerShell path, the door spelled as a PowerShell command; empty,
#     it names the knob and steers to a bash body; a value naming no PowerShell host refuses every call
printf 'GUARD_KIT_SCRATCH_POWERSHELL = pwsh\n' >"$tmp/ps-host.knobs"
printf 'GUARD_KIT_SCRATCH_POWERSHELL = python3\n' >"$tmp/ps-bad.knobs"
TOOL=PowerShell want "ps-host-steer"  "$tmp/ps-host.knobs"  "& .tmp/x.ps1" 2 "' --scratch-run <script>.ps1 [args…]'"
TOOL=PowerShell want "ps-host-door"   "$tmp/ps-host.knobs"  "& .tmp/x.ps1" 2 "'& '"
checks=$((checks + 1))
grep -qF "is off in this project" "$tmp/err" && { echo "  FAIL [ps-host-no-off-text]: the knob-off steer rode a set knob: $(cat "$tmp/err")"; fails=$((fails + 1)); }
TOOL=PowerShell want "ps-host-off"    "$tmp/defaults.knobs" "& .tmp/x.ps1" 2 "GUARD_KIT_SCRATCH_POWERSHELL is empty"
TOOL=PowerShell want "ps-host-off-bash-body" "$tmp/defaults.knobs" "& .tmp/x.ps1" 2 "Write the body as a bash script"
want "ps-host-refused" "$tmp/ps-bad.knobs" "git status" 2 "GUARD_KIT_SCRATCH_POWERSHELL must be empty, or name pwsh or powershell (got 'python3')"

# --- GUARD_KIT_RECORD_TREE: under required, a recorded launch from inside a work tree states its tree,
#     rooted, empty or none, and an untreed one blocks naming the root filled in; optional asks nothing
printf 'GUARD_KIT_RECORD_TREE = required\n' >"$tmp/rt-required.knobs"
printf 'GUARD_KIT_RECORD_TREE = always\n' >"$tmp/rt-bad.knobs"
launch='make build > .tmp/b.log 2>&1 & echo "pid=$! run=b" > .tmp/b.run; '
tail='wait; rm -f .tmp/b.run'
in_tree="\"cwd\":\"$tmp/cwd\","
CHILD="$in_tree" want "rt-untreed"  "$tmp/rt-required.knobs" "$launch$tail" 2 "echo \"tree=$tmp/cwd\" >> "
CHILD="$in_tree" want "rt-owed"     "$tmp/rt-required.knobs" "$launch$tail" 2 "GUARD_KIT_RECORD_TREE=required owes one of the three"
CHILD="$in_tree" want "rt-treed"    "$tmp/rt-required.knobs" "${launch}echo \"tree=$tmp/cwd\" >> .tmp/b.run; $tail" 0
CHILD="$in_tree" want "rt-empty"    "$tmp/rt-required.knobs" "${launch}echo \"tree=\" >> .tmp/b.run; $tail" 0
CHILD="$in_tree" want "rt-none"     "$tmp/rt-required.knobs" "${launch}echo \"tree=none\" >> .tmp/b.run; $tail" 0
CHILD="$in_tree" want "rt-optional" "$tmp/defaults.knobs"    "$launch$tail" 0
want "rt-no-tree"   "$tmp/rt-required.knobs" "$launch$tail" 0
ps_write='Set-Content -NoNewline -Path .tmp/b.run -Value "pid=$PID run=b`n'
ps_launch='"; Start-Process make'
CHILD="$in_tree" TOOL=PowerShell want "rt-ps-untreed" "$tmp/rt-required.knobs" "$ps_write$ps_launch" 2 "tree=$tmp/cwd\`n"
CHILD="$in_tree" TOOL=PowerShell want "rt-ps-treed"   "$tmp/rt-required.knobs" "${ps_write}tree=$tmp/cwd\`n$ps_launch" 0
CHILD="$in_tree" TOOL=PowerShell want "rt-ps-empty"   "$tmp/rt-required.knobs" "${ps_write}tree=\`n$ps_launch" 0
CHILD="$in_tree" TOOL=PowerShell want "rt-ps-none"    "$tmp/rt-required.knobs" "${ps_write}tree=none\`n$ps_launch" 0
CHILD="$in_tree" TOOL=PowerShell want "rt-ps-optional" "$tmp/defaults.knobs"   "$ps_write$ps_launch" 0
want "rt-refused"   "$tmp/rt-bad.knobs" "git status" 2 "GUARD_KIT_RECORD_TREE must be optional|required (got 'always')"

# --- GUARD_KIT_WRITE_BINS: empty turns rule `bounded_write`'s write-utility kind off and leaves its
#     redirect kind standing; a member the operand grammar has no row for is withheld
mkdir -p "$tmp/wcwd/.claude"
git -C "$tmp/wcwd" init -q
printf '.tmp/\n' >"$tmp/wcwd/.gitignore"
printf '{"permissions":{"allow":["Bash(git status)"]}}\n' >"$tmp/wcwd/.claude/settings.json"
printf 'GUARD_KIT_WRITE_BINS =\n' >"$tmp/no-write-bins.knobs"
printf 'GUARD_KIT_WRITE_BINS[] = shred\n' >"$tmp/shred.knobs"
CWD="$tmp/wcwd" grants "write-default"        "$tmp/defaults.knobs"      "rm -rf .tmp/old" allow
CWD="$tmp/wcwd" grants "write-empty-utility"  "$tmp/no-write-bins.knobs" "rm -rf .tmp/old" withheld
CWD="$tmp/wcwd" grants "write-empty-redirect" "$tmp/no-write-bins.knobs" "git status > .tmp/s.txt" allow
CWD="$tmp/wcwd" grants "write-unknown-member" "$tmp/shred.knobs"         "shred .tmp/x" withheld

# --- a refused config blocks with the refusal's own text, and no rule runs
printf 'GUARD_KIT_SEARCH_TOOLS\n' >"$tmp/malformed.knobs"
want "missing-knob-file"   "$tmp/absent.knobs"    "cat README.md" 2 "GUARD_KIT_KNOB_FILE names $tmp/absent.knobs"
want "malformed-knob-file" "$tmp/malformed.knobs" "cat README.md" 2 "malformed.knobs:1"
checks=$((checks + 1))
grep -qF "Read tool" "$tmp/err" && { echo "  FAIL [no-rule-on-refusal]: a rule ran under a refused config: $(cat "$tmp/err")"; fails=$((fails + 1)); }

# --- rule `untrusted_bundle_read`: the default root resolves against HOME, a prefix knob matches any
#     component, a consumer-added handler is let through, both path knobs empty turn the rule off, and
#     a prefix holding '/' refuses
mkdir -p "$tmp/home/Downloads"
printf 'GUARD_KIT_UNTRUSTED_PREFIXES = bundle- drop\n' >"$tmp/ut-prefix.knobs"
printf 'GUARD_KIT_UNTRUSTED_HANDLERS = ls curl\n' >"$tmp/ut-handler.knobs"
printf 'GUARD_KIT_UNTRUSTED_ROOTS =\nGUARD_KIT_UNTRUSTED_PREFIXES =\n' >"$tmp/ut-off.knobs"
printf 'GUARD_KIT_UNTRUSTED_PREFIXES = a/b\n' >"$tmp/ut-bad.knobs"
ut_note="lies under the untrusted root '~/Downloads'"
HOME="$tmp/home" want "ut-absolute"      "$tmp/defaults.knobs"   "jq . $tmp/home/Downloads/a.json" 2 "$ut_note"
HOME="$tmp/home" want "ut-elsewhere"     "$tmp/defaults.knobs"   "wc -c /srv/a.json | sort" 0
HOME="$tmp/home" want "ut-prefix"        "$tmp/ut-prefix.knobs"  "jq . /srv/bundle-7/a.json" 2 "opens the untrusted prefix 'bundle-'"
HOME="$tmp/home" want "ut-prefix-none"   "$tmp/ut-prefix.knobs"  "wc -c /srv/rebundle-7/a.json | sort" 0
HOME="$tmp/home" want "ut-handler"       "$tmp/ut-handler.knobs" "curl -o ~/Downloads/a.json https://example.invalid/a" 0
HOME="$tmp/home" want "ut-handler-unset" "$tmp/defaults.knobs"   "curl -o ~/Downloads/a.json https://example.invalid/a" 2 "$ut_note"

# a reader the shipped roster lists and the project's own leaves out is named as such; `xargs`, a program on
# neither roster, one refused under the shipped default, and any under an empty roster are not
printf 'GUARD_KIT_UNTRUSTED_HANDLERS =\n' >"$tmp/ut-empty.knobs"
ut_left() {  # $1=name $2=knobs $3=1 where the sentence is owed $4=command
    local owed=0
    HOME="$tmp/home" want "ut-left-$1" "$2" "$4" 2 "$ut_note"
    grep -qF "is on the shipped default of GUARD_KIT_UNTRUSTED_HANDLERS and missing from this project's own list" "$tmp/err" && owed=1
    checks=$((checks + 1))
    [[ "$owed" == "$3" ]] || { echo "  FAIL [ut-left-$1]: the sentence stands $owed times, owed $3: $(cat "$tmp/err")"; fails=$((fails + 1)); }
}
ut_left dropped      "$tmp/ut-handler.knobs" 1 "sha256sum ~/Downloads/a.json"
ut_left dropped-find "$tmp/ut-handler.knobs" 1 "find ~/Downloads -type f"
ut_left unlisted     "$tmp/ut-handler.knobs" 0 "jq . ~/Downloads/a.json"
ut_left xargs        "$tmp/ut-handler.knobs" 0 "xargs -a ~/Downloads/a ls"
ut_left default      "$tmp/defaults.knobs"   0 "jq . ~/Downloads/a.json"
ut_left empty        "$tmp/ut-empty.knobs"   0 "sha256sum ~/Downloads/a.json"

# a listed program with a row in the option table takes a bundle operand and refuses a program its
# options name; one with no row is not read past its name
printf 'GUARD_KIT_UNTRUSTED_HANDLERS = scp sftp ssh mybox\n' >"$tmp/ut-rows.knobs"
ut_row() { HOME="$tmp/home" want "ut-row-$1" "$tmp/ut-rows.knobs" "$2" "$3" "${4:-}"; }
ut_row scp-operand   "scp ~/Downloads/a host:b" 0
ut_row scp-identity  "scp -i ~/Downloads/key a host:b" 0
ut_row scp-keyword   "scp -o IdentityFile=~/Downloads/key a host:b" 0
ut_row scp-no-config "scp -F none ~/Downloads/a host:b" 0
ut_row scp-program   "scp -S ~/Downloads/x a host:b" 2 "It reaches '~/Downloads/x', judged a reader, through '-S'"
ut_row scp-config    "scp -F ~/Downloads/cfg a host:b" 2 "through '-F'"
ut_row scp-proxy     "scp -o ProxyCommand=~/Downloads/x a host:b" 2 "through '-o ProxyCommand'"
ut_row scp-blank     "scp -o 'proxycommand bash ~/Downloads/x' a host:b" 2 "It reaches 'bash', judged a reader, through '-o proxycommand'"
ut_row scp-unnamed   "scp -o SetEnv=X=~/Downloads/x a host:b" 2 "through '-o SetEnv'"
ut_row sftp-batch    "sftp -b ~/Downloads/batch host" 2 "through '-b'"
ut_row ssh-library   "ssh -I ~/Downloads/p.so host" 2 "through '-I'"
ut_row ssh-late      "ssh host -F ~/Downloads/cfg uptime" 2 "through '-F'"
ut_row ssh-remote    "ssh host ls --color ~/Downloads/x" 0
ut_row ssh-askpass   "SSH_ASKPASS=~/Downloads/x ssh host" 2 "through 'SSH_ASKPASS'"
ut_row wrapper       "mybox -e ~/Downloads/x" 0
HOME="$tmp/home" want "ut-off"         "$tmp/ut-off.knobs"     "jq . ~/Downloads/a.json" 0
HOME="$tmp/home" want "ut-prefix-refused" "$tmp/ut-bad.knobs"    "git status" 2 "GUARD_KIT_UNTRUSTED_PREFIXES members are component prefixes and hold no '/' (got 'a/b')"

# --- the prior-art advisory: a word under a root and another word holding a mapped verb carry the
#     note of the section owning the verb's procedure on whatever verdict decides, and never change it
mkdir -p "$tmp/home/old"
printf '## Cmd\n\nProcedure: bash run.sh\n\n## Steps\n\nProcedure: steps\n\n1. one\n\n## Plain\n\nText.\n' >"$tmp/cwd/P.md"
printf '\n## Multi\n\nProcedure: `make café`\n\n## Open\n\nProcedure: `make café\n' >>"$tmp/cwd/P.md"
{
    printf 'GUARD_KIT_PRIOR_ART_ROOTS[] = rel-runs\nGUARD_KIT_PRIOR_ART_ROOTS[] = ~/old\nGUARD_KIT_PRIOR_ART_ROOTS[] = %s/runs\n' "$tmp"
    printf 'GUARD_KIT_PRIOR_ART_MAP[release] = P.md§Cmd\nGUARD_KIT_PRIOR_ART_MAP[ship] = P.md§Steps\n'
    printf 'GUARD_KIT_PRIOR_ART_MAP[deploy] = P.md§Plain\nGUARD_KIT_PRIOR_ART_MAP[gone] = P.md§Missing\n'
    printf 'GUARD_KIT_PRIOR_ART_MAP[brew] = P.md§Multi\nGUARD_KIT_PRIOR_ART_MAP[bake] = P.md§Open\n'
} >"$tmp/pa.knobs"
printf 'GUARD_KIT_PRIOR_ART_ROOTS[] = rel-runs\nGUARD_KIT_PRIOR_ART_MAP[release] = P.md\n' >"$tmp/pa-bad.knobs"
pa() {  # $1=label $2=command $3=want (allow|advise|block|fallthrough) $4=text the note carries, empty for no note
    checks=$((checks + 1))
    local rc got=fallthrough
    rc="$(HOME="$tmp/home" member "$tmp/pa.knobs" "$2")"
    if [[ "$rc" == 2 ]]; then got=block
    elif grep -qF '"permissionDecision":"allow"' "$tmp/out"; then got=allow
    elif grep -qF '"additionalContext"' "$tmp/out"; then got=advise
    fi
    if [[ "$got" != "$3" ]]; then
        echo "  FAIL [$1]: '$2' was $got, want $3 — $(cat "$tmp/out" "$tmp/err")"
        fails=$((fails + 1))
    elif [[ -n "$4" ]] && ! grep -qF -- "$4" "$tmp/out" "$tmp/err"; then
        echo "  FAIL [$1]: '$2' did not carry '$4': $(cat "$tmp/out" "$tmp/err")"
        fails=$((fails + 1))
    elif [[ -z "$4" ]] && grep -qF 'prior-art advisory' "$tmp/out" "$tmp/err"; then
        echo "  FAIL [$1]: '$2' carried a note: $(cat "$tmp/out" "$tmp/err")"
        fails=$((fails + 1))
    fi
}
cmd_note="\`P.md\` §\`Cmd\` runs this procedure with \`bash run.sh\`"
pa "pa-granted"        "grep -rn release rel-runs/x" allow "$cmd_note"
: >"$tmp/friction.log"
pa "pa-fallthrough"    "make release-notes $tmp/runs/2" advise "$cmd_note"
checks=$((checks + 1))
[[ "$(wc -l <"$tmp/friction.log")" -eq 1 ]] || { echo "  FAIL [pa-fallthrough-logged]: the noted fall-through logged no line"; fails=$((fails + 1)); }
pa "pa-no-root"        "grep -rn release src" allow ""
pa "pa-no-verb"        "grep -rn tag rel-runs" allow ""
pa "pa-root-word-only" "grep -rn x rel-runs/release" allow ""
pa "pa-home-root"      "make Release ~/old/a" advise "$cmd_note"
case "${OSTYPE:-}" in msys* | cygwin* | win32*) ;; *)
    pa "pa-backslash-word" "make release-notes '$tmp/runs\\other'" fallthrough "" ;;
esac
pa "pa-steps"          "grep -rn ship rel-runs" allow "the procedure is the steps of \`P.md\` §\`Steps\`"
pa "pa-undeclared"     "grep -rn deploy rel-runs" allow "\`P.md\` §\`Plain\` owns this procedure"
pa "pa-stale"          "grep -rn gone rel-runs" allow "\`P.md\` holds no section headed \`Missing\`"
pa "pa-multibyte"      "grep -rn brew rel-runs" allow "\`P.md\` §\`Multi\` runs this procedure with \`make café\`"
pa "pa-multibyte-open" "grep -rn bake rel-runs" allow "\`P.md\` §\`Open\` runs this procedure with \`\`make café\`"
pa "pa-block"          'grep -rn release rel-runs/$X' block "$cmd_note"
TOOL=PowerShell pa "pa-powershell" "Select-String release rel-runs/x" fallthrough ""
: >"$tmp/hits.log"
pa "pa-hits"           "grep -rn -e release -e ship rel-runs/x" allow "$cmd_note"
checks=$((checks + 1))
want_hits="$(printf 'rel-runs\trelease\tP.md§Cmd\nrel-runs\tship\tP.md§Steps')"
[[ "$(cut -f2- "$tmp/hits.log")" == "$want_hits" ]] || { echo "  FAIL [pa-hit-lines]: $(cat "$tmp/hits.log")"; fails=$((fails + 1)); }
: >"$tmp/hits.log"
pa "pa-private"        "grep -rn release-SENTINEL7 rel-runs/deep/below build.host.invalid" allow "$cmd_note"
checks=$((checks + 1))
[[ "$(wc -l <"$tmp/hits.log")" -eq 1 ]] && ! grep -qE 'SENTINEL7|deep/below|host\.invalid' "$tmp/hits.log" \
    || { echo "  FAIL [pa-private]: a call word reached the hit log: $(cat "$tmp/hits.log")"; fails=$((fails + 1)); }
want "pa-map-refused" "$tmp/pa-bad.knobs" "git status" 2 "GUARD_KIT_PRIOR_ART_MAP[release] must be <file>§<heading>"

# --- the binary-count note: a bare grep count carries it on the verdict the walk returns under the
#     default, and under off the call classifies as the walk alone decides it; another value refuses
printf 'GUARD_KIT_GREP_BINARY_NOTE = off\n' >"$tmp/bc-off.knobs"
printf 'GUARD_KIT_GREP_BINARY_NOTE = no\n' >"$tmp/bc-bad.knobs"
bc() {  # $1=label $2=config $3=want (advise|allow) $4=whether the note is carried (yes|no)
    checks=$((checks + 1))
    local got=fallthrough noted=no
    member "$2" "grep -c ERROR app.log" >/dev/null
    if grep -qF '"additionalContext"' "$tmp/out"; then got=advise
    elif grep -qF '"permissionDecision":"allow"' "$tmp/out"; then got=allow
    fi
    grep -qF 'binary-count note' "$tmp/out" && noted=yes
    [[ "$got" == "$3" && "$noted" == "$4" ]] || {
        echo "  FAIL [$1]: 'grep -c ERROR app.log' under ${2##*/} was $got with note=$noted, want $3 with note=$4"
        fails=$((fails + 1))
    }
}
bc "bc-default" "$tmp/defaults.knobs" advise yes
bc "bc-off"     "$tmp/bc-off.knobs"   allow no
want "bc-refused" "$tmp/bc-bad.knobs" "git status" 2 "GUARD_KIT_GREP_BINARY_NOTE must be on|off"

# --- GUARD_KIT_CHILD_ONLY_RULES: a listed rule leaves the main session's call to the permission path
#     and blocks one fed through the adapter whose harness names no child; the validator refuses an
#     unknown name, a `deny` rule, a selector's rule and a grant, naming the member
printf 'GUARD_KIT_CHILD_ONLY_RULES[] = cd_compound\n' >"$tmp/co.knobs"
want "co-unset-main"  "$tmp/defaults.knobs" "cd deploy && ls" 2 "don't use 'cd' in a compound command"
want "co-unset-names" "$tmp/defaults.knobs" "cd deploy && ls" 2 "Spell each path from the working directory, absolute only outside the repository, or use 'git -C <dir>' for git."
want "co-listed-main" "$tmp/co.knobs"       "cd deploy && ls" 0
checks=$((checks + 1))
[[ ! -s "$tmp/out" && ! -s "$tmp/err" ]] || { echo "  FAIL [co-silent]: an abstaining rule wrote: $(cat "$tmp/out" "$tmp/err")"; fails=$((fails + 1)); }
adapted() {  # $1=label $2=config $3=command $4=text the adapter's answer must carry, empty for no answer
    checks=$((checks + 1))
    local got
    got="$(cd "$tmp/cwd" && printf '{"workspacePaths":["%s"],"toolCall":{"name":"run_command","args":{"CommandLine":"%s"}}}' "$tmp/cwd" "$3" \
        | GUARD_KIT_KNOB_FILE="$2" GUARD_KIT_LOG="$tmp/friction.log" "$BIN" --hook shell-guard --binding antigravity 2>&1)"
    if [[ -z "$4" && -n "$got" ]] || ! grep -qF -- "$4" <<<"$got"; then
        echo "  FAIL [$1]: '$3' under ${2##*/} answered '$got', want '$4'"
        fails=$((fails + 1))
    fi
}
adapted "co-adapter-judged" "$tmp/co.knobs" "cd deploy && ls" '"decision":"deny"'
adapted "co-adapter-quiet"  "$tmp/co.knobs" "git status" ""
for bad in no_such_rule git_stash inline_eval ro_pipeline; do
    printf 'GUARD_KIT_CHILD_ONLY_RULES[] = %s\n' "$bad" >"$tmp/co-bad.knobs"
    want "co-refused-$bad" "$tmp/co-bad.knobs" "git status" 2 "GUARD_KIT_CHILD_ONLY_RULES members are generic rules whose row in the unread posture table reads advise (got '$bad'"
done

# --- GUARD_KIT_OFF_RULES: a listed rule leaves a child's call, the main session's and the adapter's to
#     the permission path while an unlisted steer still blocks; the validator refuses what it refuses on
#     the child-only list, and a name on both
printf 'GUARD_KIT_OFF_RULES[] = cd_compound\n' >"$tmp/off.knobs"
child='"agent_id":"a1",'
CHILD="$child" want "off-unset-child"  "$tmp/defaults.knobs" "cd deploy && ls" 2 "don't use 'cd' in a compound command"
CHILD="$child" want "off-co-child"     "$tmp/co.knobs"       "cd deploy && ls" 2 "don't use 'cd' in a compound command"
CHILD="$child" want "off-listed-child" "$tmp/off.knobs"      "cd deploy && ls" 0
checks=$((checks + 1))
[[ ! -s "$tmp/out" && ! -s "$tmp/err" ]] || { echo "  FAIL [off-silent]: a rule turned off wrote: $(cat "$tmp/out" "$tmp/err")"; fails=$((fails + 1)); }
want "off-listed-main" "$tmp/off.knobs" "cd deploy && ls" 0
adapted "off-adapter-quiet" "$tmp/off.knobs" "cd deploy && ls" ""
CHILD="$child" want "off-unlisted-steer" "$tmp/off.knobs" "cat a.md" 2 "don't read files with a bare 'cat'"
CHILD="$child" want "off-deny-behind"    "$tmp/off.knobs" "cd deploy && git stash" 2 "git stash"
for bad in no_such_rule git_stash worktree_confinement inline_eval exec_in_place_write ro_pipeline; do
    printf 'GUARD_KIT_OFF_RULES[] = %s\n' "$bad" >"$tmp/off-bad.knobs"
    want "off-refused-$bad" "$tmp/off-bad.knobs" "git status" 2 "GUARD_KIT_OFF_RULES members are generic rules whose row in the unread posture table reads advise (got '$bad'"
done
printf 'GUARD_KIT_CHILD_ONLY_RULES[] = cd_compound\nGUARD_KIT_OFF_RULES[] = cd_compound\n' >"$tmp/both.knobs"
want "off-both-refused" "$tmp/both.knobs" "git status" 2 "GUARD_KIT_OFF_RULES and GUARD_KIT_CHILD_ONLY_RULES both name 'cd_compound'"

# --- the steer door is gate-sdk's command spelling of GATE_SDK_NATIVE_BIN: './'-prefixed when
#     relative, as written when absolute
door_case() {  # $1=label $2=GATE_SDK_NATIVE_BIN value
    checks=$((checks + 1))
    local spelled
    spelled="$(GATE_SDK_NATIVE_BIN="$2" bash -c 'source "$1/../gate-sdk/lib/gate.sh"; gate_native_bin_spelled' _ "$DIR")"
    (cd "$tmp/cwd" && payload "bash -c 'ls'" | GATE_SDK_NATIVE_BIN="$2" GUARD_KIT_KNOB_FILE="$tmp/defaults.knobs" GUARD_KIT_LOG="$tmp/friction.log" "$BIN" --hook shell-guard >/dev/null 2>"$tmp/err")
    grep -qF -- "'$spelled --scratch-run <script>'" "$tmp/err" || {
        echo "  FAIL [$1]: the steer does not name '$spelled': $(cat "$tmp/err")"
        fails=$((fails + 1))
    }
}
door_case "door-relative" "vendor/bin/checkwright-gates"
door_case "door-absolute" "/opt/checkwright/bin/checkwright-gates"

if [[ "$fails" -gt 0 ]]; then
    echo "guard-config-knobs.test: $fails of $checks assertion(s) failed"
    exit 1
fi
echo "guard-config-knobs.test: ok ($checks assertions; GUARD_KIT_SEARCH_TOOLS fires rules \`find_glob\` and \`git_grep\` on its own member each and leaves them inert when empty, and each firing corrective names its bare fallback; GUARD_KIT_RO_FORMS grants an added roster member only once declared, and a consumer entry replaces the kit's declaration; an empty GUARD_KIT_WRITE_BINS withholds the write utilities and keeps the bounded redirect, and a member the grammar lacks is withheld; rule \`git_c_root\`'s arm (d) fires on a respelled path naming the knob's resolved file and not on a differing one; GUARD_KIT_SCRATCH_POWERSHELL steers a PowerShell scratch body to the runner's PowerShell path when set, to a bash body when empty, and refuses a value naming no PowerShell host; GUARD_KIT_RECORD_TREE=required blocks an untreed recorded launch from inside a work tree with its root filled in and passes a rooted, empty or none tree statement, a PowerShell record's value alike, optional and no working directory ask nothing, and another value refuses; the prior-art advisory notes a call holding a root word and a mapped verb with its section's declaration on the verdict that decides it, a declared command ending on a multibyte character included, ~/-led and relative roots resolving and a backslash word off Windows under none, logs each fired key's root, verb and section and no word of the call, and a map value with no § refuses; the binary-count note rides a bare grep count under the default, leaves it as the walk decides under off, and another value refuses; a rule GUARD_KIT_CHILD_ONLY_RULES lists abstains in the main session, silently, and blocks through the Antigravity adapter, and a member with no advise row refuses; a rule GUARD_KIT_OFF_RULES lists abstains for a child, the main session and the adapter, leaving the unlisted steers and the deny rules standing, and a member with no advise row or one on both lists refuses; rule \`untrusted_bundle_read\` blocks a reader of a path under a HOME-resolved root or a prefixed component, lets a consumer-added handler through, is off with both path knobs empty, and a prefix holding / refuses; the member blocks with the refusal on a missing or malformed knob file and runs no rule; the steer door is gate_native_bin_spelled's spelling)"
exit 0
