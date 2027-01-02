#!/usr/bin/env bash
# spec: gate-sdk/SPEC.md §lib/gate.sh — the vendored set over one repository `init` would leave: the files `checkwright.lock` records under a recorded kit, and the placed binary, are judged by no content check while they match their rows, and every other file is; a lock that is absent or at another schema vendors nothing; the readers of a path the project wrote still reach a vendored file; `--diff` still names an edited one
set -uo pipefail
source "$(dirname "${BASH_SOURCE[0]}")/../../gate-sdk/lib/test-hermetic.sh"

HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
CHECKS="$HERE/gate-sdk/checks"
SANDBOX="$(mktemp -d)"
trap 'rm -rf "$SANDBOX"' EXIT

fails=0
expect() {  # expect <label> <want-rc> <substring> <got-rc> <output>
    if [[ "$4" -ne "$2" ]]; then
        echo "  FAIL [$1]: want exit $2, got $4 -- $5"; fails=$((fails + 1))
    elif ! grep -qF -- "$3" <<<"$5"; then
        echo "  FAIL [$1]: exit $2 but output lacks '$3': $5"; fails=$((fails + 1))
    fi
}

repo="$SANDBOX/repo"
mkdir -p "$repo/alpha-kit/bin" "$repo/alpha-kit/gate-tests" "$repo/alpha-kit/docs" "$repo/scripts" "$repo/tools"
git -C "$repo" init -q
term=zzbanned
pipe='#!/usr/bin/env bash
set -euo pipefail
members=(a b)
if printf "%s\n" "${members[@]}" | grep -qxF "$1"; then echo yes; fi'
unquoted='#!/usr/bin/env bash
unused=1
cd $1'
printf '%s\n' "$term" >"$repo/scripts/msg-patterns.list"
printf 'the kit says %s\n' "$term" >"$repo/alpha-kit/docs/guide.md"
printf '%s\n' "$pipe" >"$repo/alpha-kit/bin/piped.sh"
printf '%s\n' "$pipe" >"$repo/alpha-kit/gate-tests/piped.test.sh"
printf '%s\n' "$unquoted" >"$repo/alpha-kit/bin/linted.sh"
printf 'the binary says %s\n' "$term" >"$repo/tools/checkwright-gates"
printf 'the binary says %s\n' "$term" >"$repo/tools/checkwright-gates.exe"
printf '# Agent\n' >"$repo/AGENTS.md"
vendored=(alpha-kit/bin/linted.sh alpha-kit/bin/piped.sh alpha-kit/docs/guide.md alpha-kit/gate-tests/piped.test.sh tools/checkwright-gates tools/checkwright-gates.exe)

lock() {  # lock <schema> <path>... — the record `init` writes, over the files named
    local schema="$1" sep='' f
    shift
    {
        printf '{\n  "files": {'
        for f in "$@"; do
            printf '%s\n    "%s": "%s"' "$sep" "$f" "$(git -C "$repo" hash-object -- "$f")"
            sep=,
        done
        printf '\n  },\n  "kits": ["alpha-kit"],\n  "schema": "%s"\n}\n' "$schema"
    } >"$repo/checkwright.lock"
}
judge() {  # judge <gate> — from the repository's root, with the kit as its one root
    git -C "$repo" add -A
    out="$( cd "$repo" && gate_env GATE_SDK_KIT_DIRS=alpha-kit GATE_SDK_GATES_DIR=scripts "${with[@]}" \
        && gate_run "$1" "$CHECKS" 2>&1 )"; rc=$?
}
with=(GATE_SDK_MSG_PATTERN_FILES=scripts/msg-patterns.list)

# --- what init placed is judged by none of the three, and a check left with nothing says so.
lock 'checkwright-lock v1' AGENTS.md "${vendored[@]}"
judge check-tree-terms; expect vendored-terms 0 'clean' "$rc" "$out"
judge check-pipe-membership; expect vendored-pipes 0 'clean' "$rc" "$out"
judge check-shellcheck; expect vendored-scripts 0 'SHELLCHECK: clean (not applicable: every script here is vendored)' "$rc" "$out"

# --- a script of the project's own is linted beside them, and a directory named outright is read.
printf '#!/usr/bin/env bash\necho ok\n' >"$repo/scripts/own.sh"
judge check-shellcheck; expect own-script 0 'SHELLCHECK: clean (1 scripts)' "$rc" "$out"
printf '%s\n' "$unquoted" >"$repo/scripts/own.sh"
judge check-shellcheck; expect own-script-red 1 'scripts/own.sh' "$rc" "$out"
rm "$repo/scripts/own.sh"
out="$( cd "$repo" && gate_run check-shellcheck "$CHECKS" alpha-kit/bin 2>&1 )"; rc=$?
expect positional-read 1 'alpha-kit/bin/linted.sh' "$rc" "$out"

# --- the PowerShell lint reads its emptied set alike, before its host is started.
printf 'Write-Host hi\n' >"$repo/alpha-kit/bin/linted.ps1"
mkdir "$SANDBOX/host"
printf '#!/bin/sh\nexit 9\n' >"$SANDBOX/host/pwsh"
chmod +x "$SANDBOX/host/pwsh"
lock 'checkwright-lock v1' AGENTS.md "${vendored[@]}" alpha-kit/bin/linted.ps1
with+=(GATE_SDK_POWERSHELL=pwsh "PATH=$SANDBOX/host:$PATH")
judge check-psscriptanalyzer; expect vendored-powershell 0 'PSSCRIPTANALYZER: clean (not applicable: every script here is vendored)' "$rc" "$out"
printf 'Write-Host bye\n' >"$repo/alpha-kit/bin/linted.ps1"
judge check-psscriptanalyzer; expect edited-powershell 3 'the check could not run' "$rc" "$out"
with=("${with[0]}")
rm "$repo/alpha-kit/bin/linted.ps1"
lock 'checkwright-lock v1' AGENTS.md "${vendored[@]}"

# --- an edited file, and one whose row cannot be compared, is the project's; the binary is left out by name.
judged() {
    judge check-tree-terms; expect "$1-terms" 1 'alpha-kit/docs/guide.md' "$rc" "$out"
    judge check-pipe-membership; expect "$1-pipes" 1 'alpha-kit/bin/piped.sh' "$rc" "$out"
    judge check-pipe-membership; expect "$1-suite" 1 'alpha-kit/gate-tests/piped.test.sh' "$rc" "$out"
    judge check-shellcheck; expect "$1-scripts" 1 'alpha-kit/bin/linted.sh' "$rc" "$out"
}
printf 'more\n' >>"$repo/tools/checkwright-gates"
judge check-tree-terms; expect edited-binary 0 'clean' "$rc" "$out"
cp -R "$repo/alpha-kit" "$SANDBOX/placed"
for f in "${vendored[@]:0:4}"; do printf '\n' >>"$repo/$f"; done
judged edited
rm -r "$repo/alpha-kit"
mv "$SANDBOX/placed" "$repo/alpha-kit"
judge check-tree-terms; expect put-back 0 'clean' "$rc" "$out"
sed 's/^\(    "[^"]*": \)"[0-9a-f]*"/\1""/' "$repo/checkwright.lock" >"$SANDBOX/rows"
cp "$SANDBOX/rows" "$repo/checkwright.lock"
judged no-row
lock 'checkwright-lock v1' AGENTS.md "${vendored[@]}"

# --- a recorded file the user owns, and a kit-directory file the record lacks, are the project's.
printf '# Agent: %s\n' "$term" >"$repo/AGENTS.md"
judge check-tree-terms; expect agent-file 1 'AGENTS.md' "$rc" "$out"
printf '# Agent\n' >"$repo/AGENTS.md"
printf 'mine: %s\n' "$term" >"$repo/alpha-kit/docs/mine.md"
judge check-tree-terms; expect unrecorded 1 'alpha-kit/docs/mine.md' "$rc" "$out"
rm "$repo/alpha-kit/docs/mine.md"

# --- a path the project wrote may name a vendored file.
printf '#!/usr/bin/env bash\necho listed\n' >"$repo/list.sh"
printf '<!-- kit:begin -->\nlisted\n<!-- kit:end -->\n' >"$repo/alpha-kit/docs/block.md"
printf '#!/usr/bin/env bash\n# a comment no tier admits\n' >"$repo/alpha-kit/bin/linted.sh"
lock 'checkwright-lock v1' AGENTS.md "${vendored[@]}" alpha-kit/docs/block.md
printf '%s\n' 'GATE_SDK_MARKED_BLOCKS[] = docs.md kit alpha-kit/docs/guide.md bash list.sh' \
    'GATE_SDK_MEMBER_CMD[] = true' 'GATE_SDK_MEMBER_GLOB[] = alpha-kit/docs/*.md' >"$repo/scripts/gate-sdk-config.knobs"
printf '<!-- kit:begin -->\nlisted\n<!-- kit:end -->\n' >"$repo/docs.md"
printf 'GUARD_KIT_DOOR_ROOTS[] = alpha-kit/docs\n' >"$repo/scripts/guard-config.knobs"
printf 'CANON_KIT_COMMENT_SURFACE[] = alpha-kit/bin/*.sh\n' >"$repo/scripts/canon-config.knobs"
with+=(GATE_SDK_KNOB_FILE=scripts/gate-sdk-config.knobs)
judge check-marked-block-fresh; expect block-source 0 'MARKED-BLOCK-FRESH: clean (1 block(s)' "$rc" "$out"
judge check-member-command; expect member-glob 0 'MEMBER-COMMAND: clean (2 member(s)' "$rc" "$out"
CHECKS="$HERE/guard-kit/checks"; with+=(GUARD_KIT_KNOB_FILE=scripts/guard-config.knobs)
judge check-door-binding; expect door-root 0 'DOOR-BINDING: clean' "$rc" "$out"
CHECKS="$HERE/canon-kit/checks"; with+=(CANON_KIT_KNOB_FILE=scripts/canon-config.knobs CANON_KIT_SCAN_KIT_ROOTS=1)
judge check-comment-tier; expect comment-surface 1 'alpha-kit/bin/linted.sh' "$rc" "$out"
CHECKS="$HERE/gate-sdk/checks"; with=("${with[0]}")

# --- an edited copy is still the install's to report.
printf '%s\n' "$unquoted" >"$repo/alpha-kit/bin/linted.sh"
out="$( cd "$repo" && gate_arm_run --diff 2>&1 )"; rc=$?
expect diff-edited 1 'alpha-kit/bin/linted.sh' "$rc" "$out"

# --- a lock this binary cannot read vendors nothing.
lock 'checkwright-lock v0' AGENTS.md "${vendored[@]}"
judged schema
judge check-tree-terms; expect schema-binary 1 'tools/checkwright-gates' "$rc" "$out"
rm "$repo/checkwright.lock"
judged no-lock
judge check-tree-terms; expect no-lock-binary 1 'tools/checkwright-gates' "$rc" "$out"

# --- a set with no script before the drop is a derivation that selected nothing.
lock 'checkwright-lock v1' AGENTS.md
rm -r "$repo/alpha-kit/bin" "$repo/alpha-kit/gate-tests"
judge check-shellcheck; expect no-script 2 'nothing to lint' "$rc" "$out"

if [[ "$fails" -gt 0 ]]; then
    echo "VENDORED-FILES-NOT-JUDGED: $fails failure(s)"
    exit 1
fi
echo "VENDORED-FILES-NOT-JUDGED: clean"
