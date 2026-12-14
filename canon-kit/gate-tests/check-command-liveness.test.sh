#!/usr/bin/env bash
# Behavioral test of the arms the one-pair good/bad harness cannot hold: the
# PATH arm at all, the command knob as the verb source (good, an empty
# element passed as it stands, an argv of empty elements alone read as no
# source, non-zero, timed out, non-UTF-8 output), a
# source declaring no path, a line opening with a placeholder, an absent verb
# file, both sources set, a corpus with no resolver, the script arm alone
# and its directory refusals, the flag mode and the flag root under each
# mode, and an absolute glob reading a corpus outside the root.
#
# Run by the --run-gate-tests arm (any <tests-dir>/*.test.sh; must exit 0).
set -uo pipefail
source "$(dirname "${BASH_SOURCE[0]}")/../../gate-sdk/lib/test-hermetic.sh"

DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"   # canon-kit/
SANDBOX="$(mktemp -d)"
trap 'rm -rf "$SANDBOX"' EXIT

fails=0
covered=()

cat >"$SANDBOX/a.md" <<'EOF'
# A

Run `tool job` here, and `git` alone.
EOF
printf 'tool job\n' >"$SANDBOX/verbs.txt"
printf 'tool job\n<branch> land\n' >"$SANDBOX/verbs-placeholder.txt"
printf '%s\n' "printf 'tool job\\n'" >"$SANDBOX/gen-good.sh"
printf '%s\n' "printf 'tool item\\n'" >"$SANDBOX/gen-other.sh"
printf '%s\n' '[ "$#" -eq 2 ] && [ -z "$1" ] || exit 5' "printf 'tool job\\n'" >"$SANDBOX/gen-argc.sh"
printf '%s\n' 'exit 4' >"$SANDBOX/gen-fail.sh"
printf '%s\n' 'sleep 30' >"$SANDBOX/gen-slow.sh"
printf '%s\n' "printf 'tool \\377\\n'" >"$SANDBOX/gen-bytes.sh"
printf '%s\n' "printf '# nothing\\n'" >"$SANDBOX/gen-empty.sh"

knobs() {  # $@ = knob-file lines after the corpus line
    { printf '%s\n' 'CANON_KIT_COMMAND_LIVENESS_GLOBS[] = *.md'; printf '%s\n' "$@"; } >"$SANDBOX/gates.knobs"
}

cmd() {  # $1 = generator script; the knob lines spawning it through bash
    printf '%s\n' 'CANON_KIT_COMMAND_LIVENESS_VERBS_CMD[] = bash' "CANON_KIT_COMMAND_LIVENESS_VERBS_CMD[] = $1"
}

run() {  # $1..=extra env assignments; prints output, returns rc
    (cd "$SANDBOX" && gate_env CANON_KIT_KNOB_FILE="$SANDBOX/gates.knobs" "$@" \
        && gate_run check-command-liveness "$DIR/checks" 2>&1)
}

check_case() {  # $1=label  $2=want-rc  $3=want-substring  $4=output  $5=rc
    covered+=("$1")
    if [[ "$5" -ne "$2" ]]; then
        echo "  FAIL [$1]: want exit $2, got $5 -- $4"; fails=$((fails + 1)); return
    fi
    if [[ -n "$3" ]] && ! grep -qF -- "$3" <<<"$4"; then
        echo "  FAIL [$1]: exit $5 OK but output lacks '$3':"; printf '    %s\n' "$4"
        fails=$((fails + 1))
    fi
}

knobs 'CANON_KIT_COMMAND_LIVENESS_VERBS_FILE = verbs.txt' 'CANON_KIT_COMMAND_LIVENESS_PATH = multi'
out="$(run)"; rc=$?
check_case "multi-skips-one-token" 0 "1 span(s) read by the verb tree (list verbs.txt), 0 by the PATH arm (multi)" "$out" "$rc"

out="$(run CANON_KIT_COMMAND_LIVENESS_PATH=all)"; rc=$?
check_case "all-reads-one-token" 0 "1 by the PATH arm (all)" "$out" "$rc"

printf '\nA one-token `checkwright-no-such-program` names no installed program.\n' >>"$SANDBOX/a.md"
out="$(run CANON_KIT_COMMAND_LIVENESS_PATH=all)"; rc=$?
check_case "all-reds-one-token" 1 "a.md:5: \`checkwright-no-such-program\`: no PATH directory holds \`checkwright-no-such-program\`" "$out" "$rc"

knobs "$(cmd gen-good.sh)"
out="$(run)"; rc=$?
check_case "command-source-good" 0 "1 span(s) read by the verb tree (command bash), 0 by the PATH arm (off)" "$out" "$rc"

knobs "$(cmd gen-other.sh)"
out="$(run)"; rc=$?
check_case "command-source-judges" 1 "a.md:3: \`tool job\`: \`tool\` has no verb \`job\` (its verbs: item)" "$out" "$rc"

knobs "$(cmd gen-argc.sh)" 'CANON_KIT_COMMAND_LIVENESS_VERBS_CMD[] =' 'CANON_KIT_COMMAND_LIVENESS_VERBS_CMD[] = x'
out="$(run)"; rc=$?
check_case "command-keeps-empty-element" 0 "1 span(s) read by the verb tree (command bash)" "$out" "$rc"

knobs 'CANON_KIT_COMMAND_LIVENESS_VERBS_CMD[] =' 'CANON_KIT_COMMAND_LIVENESS_VERBS_CMD[] =' 'CANON_KIT_COMMAND_LIVENESS_PATH = multi'
out="$(run)"; rc=$?
check_case "command-all-empty-is-no-source" 1 "a.md:3: \`tool job\`: no PATH directory holds \`tool\`" "$out" "$rc"

knobs "$(cmd gen-fail.sh)"
out="$(run)"; rc=$?
check_case "command-non-zero" 3 "exited 4" "$out" "$rc"

knobs "$(cmd gen-slow.sh)" 'CANON_KIT_COMMAND_LIVENESS_VERBS_TIMEOUT = 1'
out="$(run)"; rc=$?
check_case "command-timed-out" 3 "outlived its 1-second bound" "$out" "$rc"

knobs "$(cmd gen-bytes.sh)"
out="$(run)"; rc=$?
check_case "command-non-utf8" 3 "printed output that is not UTF-8" "$out" "$rc"

knobs "$(cmd gen-empty.sh)"
out="$(run)"; rc=$?
check_case "empty-verb-source" 3 "declares no verb path" "$out" "$rc"

knobs 'CANON_KIT_COMMAND_LIVENESS_VERBS_FILE = verbs-placeholder.txt'
out="$(run)"; rc=$?
check_case "placeholder-led-line" 3 'line 2 `<branch> land` opens with a placeholder' "$out" "$rc"

knobs 'CANON_KIT_COMMAND_LIVENESS_VERBS_FILE = missing.txt'
out="$(run)"; rc=$?
check_case "absent-verb-file" 3 "missing.txt" "$out" "$rc"

knobs 'CANON_KIT_COMMAND_LIVENESS_VERBS_FILE = verbs.txt' "$(cmd gen-good.sh)"
out="$(run)"; rc=$?
check_case "both-sources-refused" 2 "both set" "$out" "$rc"

knobs
out="$(run)"; rc=$?
check_case "no-resolver-refused" 2 "nothing would judge" "$out" "$rc"

# The script arm alone: a tracked script directly under a named directory
# resolves, an untracked one reds naming the directories read, and a named
# directory that is absent, rooted or climbing out of the root is refused.
git -C "$SANDBOX" init -q
mkdir -p "$SANDBOX/bin"
printf 'true\n' >"$SANDBOX/bin/attach.sh"
printf 'true\n' >"$SANDBOX/bin/stray.sh"
git -C "$SANDBOX" add bin/attach.sh
printf '# S\n\nRun `attach.sh`, or `bash ./attach.sh --quiet`.\n' >"$SANDBOX/s.md"
knobs 'CANON_KIT_COMMAND_LIVENESS_SCRIPT_DIRS = bin'
out="$(run)"; rc=$?
check_case "script-arm-alone-green" 0 "0 by the PATH arm (off), 2 by the script arm (bin)" "$out" "$rc"
knobs 'CANON_KIT_COMMAND_LIVENESS_SCRIPT_DIRS = ././bin/. bin//'
out="$(run)"; rc=$?
check_case "script-dir-spelled-non-normally" 0 "2 by the script arm (bin bin)" "$out" "$rc"
knobs 'CANON_KIT_COMMAND_LIVENESS_SCRIPT_DIRS = bin'
printf '\nAn untracked `stray.sh` is no script.\n' >>"$SANDBOX/s.md"
out="$(run)"; rc=$?
check_case "script-arm-alone-red" 1 "s.md:5: \`stray.sh\`: no script directory holds \`stray.sh\` (read: bin)" "$out" "$rc"
rm "$SANDBOX/s.md"

knobs 'CANON_KIT_COMMAND_LIVENESS_SCRIPT_DIRS = bin tools'
out="$(run)"; rc=$?
check_case "script-dir-absent" 2 "CANON_KIT_COMMAND_LIVENESS_SCRIPT_DIRS names 'tools', which is not a directory" "$out" "$rc"

knobs 'CANON_KIT_COMMAND_LIVENESS_SCRIPT_DIRS = /bin'
out="$(run)"; rc=$?
check_case "script-dir-rooted" 2 "'/bin' is rooted or carries a '..' segment" "$out" "$rc"

knobs 'CANON_KIT_COMMAND_LIVENESS_SCRIPT_DIRS = bin/../..'
out="$(run)"; rc=$?
check_case "script-dir-parent" 2 "'bin/../..' is rooted or carries a '..' segment" "$out" "$rc"

# The flag mode: under closed a flag spelled at its path resolves, at a path,
# past a leaf, after a marked flag's operand and joined to its value, and a
# misspelt one reds at the deepest path; the same corpus under off stays clean.
cat >"$SANDBOX/verbs-flags.txt" <<'EOF'
tool job
tool job run --force
tool job run --mode <m>
tool job --dry-run
tool item close <id>
tool item close --force
tool --emit journal
tool --emit file-gap
tool --cache-ttl
EOF
cat >"$SANDBOX/f.md" <<'EOF'
# F

Run `tool job --dry-run run`, `tool job run --mode fast --force`,
`tool job run --mode=fast` and `tool item close <id> --force`.
EOF
knobs 'CANON_KIT_COMMAND_LIVENESS_VERBS_FILE = verbs-flags.txt'
out="$(run CANON_KIT_COMMAND_LIVENESS_FLAGS=closed)"; rc=$?
check_case "flags-closed-green" 0 "; flags closed)" "$out" "$rc"
printf '\nA misspelt `tool job run --forse`, and `tool item close 42 --forse`.\n' >>"$SANDBOX/f.md"
out="$(run CANON_KIT_COMMAND_LIVENESS_FLAGS=closed)"; rc=$?
check_case "flags-closed-red-past-leaf" 1 "f.md:6: \`tool job run --forse\`: \`tool job run\` takes no flag \`--forse\` (its flags: --force, --mode)" "$out" "$rc"
check_case "flags-closed-red-past-operand" 1 "f.md:6: \`tool item close 42 --forse\`: \`tool item close\` takes no flag \`--forse\` (its flags: --force)" "$out" "$rc"
out="$(run)"; rc=$?
check_case "flags-off-clean" 0 "; flags off)" "$out" "$rc"
out="$(run CANON_KIT_COMMAND_LIVENESS_FLAGS=open)"; rc=$?
check_case "flags-mode-refused" 2 "CANON_KIT_COMMAND_LIVENESS_FLAGS must be off|closed" "$out" "$rc"
rm "$SANDBOX/f.md"

# The flag root: a flag-led span walks under the named root, a misspelt verb
# under it reds in either mode and a bare misspelt flag under closed alone; a
# root the tree lacks is refused, and with the knob empty the span is unread.
printf '# R\n\nName `--emit file-gap` and `--cache-ttl` bare.\n' >"$SANDBOX/r.md"
out="$(run CANON_KIT_COMMAND_LIVENESS_FLAG_ROOT=tool)"; rc=$?
check_case "flag-root-green" 0 "2 by the flag-root arm (tool); flags off)" "$out" "$rc"
printf '\nA retired `--emit jornal`, and a bare `--cache-tty`.\n' >>"$SANDBOX/r.md"
out="$(run CANON_KIT_COMMAND_LIVENESS_FLAG_ROOT=tool)"; rc=$?
check_case "flag-root-verb-red-off" 1 "r.md:5: \`--emit jornal\`: \`tool --emit\` has no verb \`jornal\` (its verbs: file-gap, journal)" "$out" "$rc"
if grep -qF -- "--cache-tty" <<<"$out"; then
    echo "  FAIL [flag-root-bare-flag-off]: an unspelled flag reds under off -- $out"; fails=$((fails + 1))
fi
covered+=("flag-root-bare-flag-off")
out="$(run CANON_KIT_COMMAND_LIVENESS_FLAG_ROOT=tool CANON_KIT_COMMAND_LIVENESS_FLAGS=closed)"; rc=$?
check_case "flag-root-bare-flag-closed" 1 "r.md:5: \`--cache-tty\`: \`tool\` takes no flag \`--cache-tty\`" "$out" "$rc"
out="$(run CANON_KIT_COMMAND_LIVENESS_FLAG_ROOT=nope)"; rc=$?
check_case "flag-root-absent" 2 "CANON_KIT_COMMAND_LIVENESS_FLAG_ROOT names 'nope', which is no root" "$out" "$rc"
out="$(run)"; rc=$?
check_case "flag-root-empty-unread" 0 "0 by the flag-root arm (off); flags off)" "$out" "$rc"
rm "$SANDBOX/r.md"

# An absolute glob in the overlay reads a corpus outside the root, and a finding
# names the file by its absolute path. Under Git Bash the binary is a native
# Windows program, so the scratch path is spelled in the mixed dialect it reads.
spell() { if command -v cygpath >/dev/null 2>&1; then cygpath -m "$1"; else printf '%s' "$1"; fi; }
AWAY="$(spell "$(mktemp -d)")"
trap 'rm -rf "$SANDBOX" "$AWAY"' EXIT
printf '%s\n' "CANON_KIT_COMMAND_LIVENESS_GLOBS[] = $AWAY/*.md" >"$SANDBOX/away.local.knobs"
knobs 'CANON_KIT_COMMAND_LIVENESS_VERBS_FILE = verbs.txt' 'CANON_KIT_COMMAND_LIVENESS_PATH = all'
printf '# Away\n\nRun `checkwright-no-such-program` here.\n' >"$AWAY/far.md"
out="$(run CANON_KIT_LOCAL_KNOB_FILE="$SANDBOX/away.local.knobs")"; rc=$?
check_case "absolute-glob-red" 1 "$AWAY/far.md:3: \`checkwright-no-such-program\`: no PATH directory holds" "$out" "$rc"
printf '# Away\n\nRun `tool job` here.\n' >"$AWAY/far.md"
out="$(run CANON_KIT_LOCAL_KNOB_FILE="$SANDBOX/away.local.knobs")"; rc=$?
check_case "absolute-glob-green" 0 "1 span(s) read by the verb tree (list verbs.txt)" "$out" "$rc"

if [[ "$fails" -gt 0 ]]; then
    echo "check-command-liveness.test.sh: $fails case(s) failed"
    exit 1
fi
ran="$(printf ' + %s' "${covered[@]}")"
echo "check-command-liveness.test.sh: clean (${ran# + })"
exit 0
