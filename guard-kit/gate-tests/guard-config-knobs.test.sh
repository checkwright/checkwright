#!/usr/bin/env bash
# spec: guard-kit/SPEC.md §Testing — the guard's knobs, whose values a decision-table row cannot vary: each
# case drives the shell-guard member under a knob file of its own, selected through GUARD_KIT_KNOB_FILE.
set -uo pipefail
source "$(dirname "${BASH_SOURCE[0]}")/../../gate-sdk/lib/test-hermetic.sh"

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
    printf '{"tool_name":"%s","tool_input":{"command":"%s"}}' "${TOOL:-Bash}" "$c"
}

# One member call under a knob file, from a scratch checkout: stdout to $tmp/out, stderr to
# $tmp/err, the exit status echoed — 2 = blocked, 0 = anything else.
member() {  # $1=config file $2=command
    (cd "$tmp/cwd" && payload "$2" | GUARD_KIT_KNOB_FILE="$1" GUARD_KIT_LOG="$tmp/friction.log" GUARD_KIT_PRIOR_ART_LOG="$tmp/hits.log" CLAUDE_PROJECT_DIR="$tmp/cwd" "$BIN" --hook shell-guard >"$tmp/out" 2>"$tmp/err")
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

knob() { printf '%b' "$2" >"$tmp/$1.knobs"; }  # $1=name $2=the file's lines, \n between them
knob defaults ''
d="$tmp/defaults.knobs"

# --- GUARD_KIT_RO_BINS and GUARD_KIT_RO_FORMS: an added member is granted once its forms are declared,
#     an empty declaration is none, and an entry for a default member replaces the kit's
knob ro-declared 'GUARD_KIT_RO_BINS[] = grep\nGUARD_KIT_RO_BINS[] = md5sum\nGUARD_KIT_RO_FORMS[md5sum] = none\n'
knob ro-undeclared 'GUARD_KIT_RO_BINS[] = grep\nGUARD_KIT_RO_BINS[] = md5sum\n'
knob ro-empty 'GUARD_KIT_RO_BINS[] = grep\nGUARD_KIT_RO_BINS[] = md5sum\nGUARD_KIT_RO_FORMS[md5sum] =\n'
knob ro-override 'GUARD_KIT_RO_FORMS[head] = -n\n'
grants "ro-declared"      "$tmp/ro-declared.knobs"   "grep foo a.md | md5sum" allow
grants "ro-undeclared"    "$tmp/ro-undeclared.knobs" "grep foo a.md | md5sum" withheld
grants "ro-empty"         "$tmp/ro-empty.knobs"      "grep foo a.md | md5sum" withheld
grants "ro-kit-head"      "$d"                       "grep foo a.md | head -n 5" allow
grants "ro-override-head" "$tmp/ro-override.knobs"   "grep foo a.md | head -n 5" withheld

# --- a refused configuration blocks every call with the refusal's own text
knob malformed 'GUARD_KIT_OFF_RULES\n'
knob ps-bad 'GUARD_KIT_SCRATCH_POWERSHELL = python3\n'
knob posture-bad 'GUARD_KIT_UNREAD_POSTURE = block\n'
knob ut-bad 'GUARD_KIT_UNTRUSTED_PREFIXES = a/b\n'
knob off-bad 'GUARD_KIT_OFF_RULES[] = no_such_rule\n'
want "missing-knob-file"   "$tmp/absent.knobs"      "git status" 2 "GUARD_KIT_KNOB_FILE names $tmp/absent.knobs"
want "malformed-knob-file" "$tmp/malformed.knobs"   "git status" 2 "malformed.knobs:1"
want "ps-host-refused"     "$tmp/ps-bad.knobs"      "git status" 2 "GUARD_KIT_SCRATCH_POWERSHELL must be empty, or name pwsh or powershell (got 'python3')"
want "posture-refused"     "$tmp/posture-bad.knobs" "git status" 2 "GUARD_KIT_UNREAD_POSTURE must be off|refuse"
want "ut-prefix-refused"   "$tmp/ut-bad.knobs"      "git status" 2 "hold no '/' (got 'a/b')"
want "off-refused"         "$tmp/off-bad.knobs"     "git status" 2 "(got 'no_such_rule')"

# --- GUARD_KIT_OFF_RULES: a listed rule refuses nothing and the others stand; a removed rule's name loads
knob off 'GUARD_KIT_OFF_RULES[] = force_push\nGUARD_KIT_OFF_RULES[] = cd_compound\n'
want "off-unset"    "$d"             "git push --force" 2 "[force_push]"
want "off-listed"   "$tmp/off.knobs" "git push --force" 0
want "off-unlisted" "$tmp/off.knobs" "git stash clear; git reflog expire --expire=now --all" 2 "[drop_recovery]"

# --- GUARD_KIT_UNREAD_POSTURE: refuse takes an act whose target the guard cannot read, off lets it pass
knob refuse 'GUARD_KIT_UNREAD_POSTURE = refuse\n'
# shellcheck disable=SC2016  # the parameter is the judged command's own text
want "unread-off"    "$d"                'rm -rf "$DIR"' 0
# shellcheck disable=SC2016
want "unread-refuse" "$tmp/refuse.knobs" 'rm -rf "$DIR"' 2 "[delete_root]"

# --- a knob or a rule the kit removed holds nothing up, and the primer says which line to take out
knob gone 'GUARD_KIT_MONITOR = background\nGUARD_KIT_OFF_RULES[] = expansion\n'
want "gone-loads" "$tmp/gone.knobs" "git status" 0
checks=$((checks + 1))
primer="$(cd "$tmp/cwd" && GUARD_KIT_KNOB_FILE="$tmp/gone.knobs" "$BIN" --emit guard-primer 2>&1)"
[[ "$primer" == *"GUARD_KIT_MONITOR is removed"* && "$primer" == *"'expansion', a removed rule"* ]] \
    || { echo "  FAIL [gone-notice]: $primer"; fails=$((fails + 1)); }

# --- rule `untrusted_bundle_read`: off until a root or a prefix is listed; a root resolves against HOME,
#     a prefix is a whole component's start, and only a handler takes a path under either
knob ut-root 'GUARD_KIT_UNTRUSTED_ROOTS[] = ~/Downloads\n'
knob ut-prefix 'GUARD_KIT_UNTRUSTED_PREFIXES = bundle- drop\n'
knob ut-handler 'GUARD_KIT_UNTRUSTED_ROOTS[] = ~/Downloads\nGUARD_KIT_UNTRUSTED_HANDLERS = ls curl\n'
export HOME="$tmp/home"
mkdir -p "$HOME/Downloads" "$tmp/bundle-7" "$tmp/rebundle-7"
: >"$HOME/Downloads/a.json"
: >"$tmp/bundle-7/a.json"
: >"$tmp/rebundle-7/a.json"
r="$tmp/ut-root.knobs"
want "ut-default-off"  "$d"                    "jq . ~/Downloads/a.json" 0
want "ut-tilde"        "$r"                    "jq . ~/Downloads/a.json" 2 "[untrusted_bundle_read]"
want "ut-absolute"     "$r"                    "jq . $HOME/Downloads/a.json" 2 "it lies under the untrusted root '~/Downloads'"
want "ut-absent"       "$r"                    "jq . ~/Downloads/none.json" 0
want "ut-handled"      "$r"                    "sha256sum ~/Downloads/a.json" 0
want "ut-prefix"       "$tmp/ut-prefix.knobs"  "jq . $tmp/bundle-7/a.json" 2 "[untrusted_bundle_read]"
want "ut-prefix-none"  "$tmp/ut-prefix.knobs"  "jq . $tmp/rebundle-7/a.json" 0
want "ut-handler"      "$tmp/ut-handler.knobs" "curl -o ~/Downloads/a.json https://example.invalid/a" 0
want "ut-handler-gone" "$tmp/ut-handler.knobs" "sha256sum ~/Downloads/a.json" 2 "'curl' may take it"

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
pa "pa-block"          'git push --force rel-runs/x release' block "$cmd_note"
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

if [[ "$fails" -gt 0 ]]; then
    echo "guard-config-knobs.test: $fails of $checks assertion(s) failed"
    exit 1
fi
echo "guard-config-knobs.test: ok ($checks assertions; the read-only roster, the refused configurations, the off list, the unread posture, the removed names, the untrusted downloads and the prior-art advisory)"
exit 0
