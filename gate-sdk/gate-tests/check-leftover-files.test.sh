#!/usr/bin/env bash
# Behavioral test of check-leftover-files over what the good/+bad/ pair cannot reach: the
# tracked-tree mode in a repository of its own, a gitlink in it, the roots knob, the refusals at exit 2, the class
# selection, a consumer glob, the allow valve and the empty selection that is the gate off.
#
# Run by the --run-gate-tests arm (any <tests-dir>/*.test.sh; must exit 0).
set -uo pipefail
source "$(dirname "${BASH_SOURCE[0]}")/../../gate-sdk/lib/test-hermetic.sh"

DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"   # gate-sdk/
CHECKS="$DIR/checks"
SANDBOX="$(mktemp -d)"
trap 'rm -rf "$SANDBOX"' EXIT

fails=0
cases=0

expect() {  # expect <label> <want-rc> <substring> <got-rc> <output>
    cases=$((cases + 1))
    if [[ "$4" -ne "$2" ]]; then
        echo "  FAIL [$1]: want exit $2, got $4 -- $5"; fails=$((fails + 1))
    elif ! grep -qF -- "$3" <<<"$5"; then
        echo "  FAIL [$1]: exit $2 but output lacks '$3': $5"; fails=$((fails + 1))
    fi
}

repo="$SANDBOX/repo"
mkdir -p "$repo/docs"
git -C "$repo" init -q
printf '# Docs\n' >"$repo/docs/guide.md"
printf '# Docs\n' >"$repo/docs/guide.md.orig"
git -C "$repo" add docs/guide.md
git -C "$repo" -c user.name=t -c user.email=t@t commit -qm init

# --- an untracked leftover beside a developer's edit is no commit's content: the tracked mode passes.
out="$( cd "$repo" && gate_run check-leftover-files "$CHECKS" 2>&1 )"; rc=$?
expect untracked-passes 0 'LEFTOVER-FILES: clean (1 file(s) judged in the tracked tree' "$rc" "$out"

# --- the same file committed reds, toplevel-relative, from a subdirectory too.
git -C "$repo" add docs/guide.md.orig
git -C "$repo" -c user.name=t -c user.email=t@t commit -qm leftover
out="$( cd "$repo/docs" && gate_run check-leftover-files "$CHECKS" 2>&1 )"; rc=$?
expect tracked-red 1 "docs/guide.md.orig: [PATCH] leftover file matching '*.orig'" "$rc" "$out"

# --- a submodule is a directory, never a finding: a gitlink named by a leftover pattern is no file judged.
sha="$(git -C "$repo" rev-parse HEAD)"
git -C "$repo" update-index --add --cacheinfo "160000,$sha,deps/vendored.orig"
out="$( cd "$repo" && gate_env 'GATE_SDK_LEFTOVER_ALLOW=*/guide.md.orig' \
    && gate_run check-leftover-files "$CHECKS" 2>&1 )"; rc=$?
expect gitlink-skipped 0 'LEFTOVER-FILES: clean (2 file(s) judged in the tracked tree' "$rc" "$out"
git -C "$repo" rm -q --cached deps/vendored.orig

# --- the allow valve: a path glob, '*' spanning '/', names a leftover meant to ship.
out="$( cd "$repo" && gate_env 'GATE_SDK_LEFTOVER_ALLOW=*/guide.md.orig' \
    && gate_run check-leftover-files "$CHECKS" 2>&1 )"; rc=$?
expect allow-valve 0 'LEFTOVER-FILES: clean (2 file(s) judged in the tracked tree' "$rc" "$out"

# --- a root names an untracked stage, walked on disk in place of the tracked tree.
mkdir -p "$repo/stage/lib"
printf 'x\n' >"$repo/stage/lib/app_REMOTE_99.c"
out="$( cd "$repo" && gate_env GATE_SDK_LEFTOVER_ROOTS=stage \
    && gate_run check-leftover-files "$CHECKS" 2>&1 )"; rc=$?
expect roots-knob 1 "stage/lib/app_REMOTE_99.c: [MERGE] leftover file matching '*_REMOTE_[0-9]*'" "$rc" "$out"

# --- a root naming no directory is refused.
out="$( cd "$repo" && gate_env GATE_SDK_LEFTOVER_ROOTS=gone \
    && gate_run check-leftover-files "$CHECKS" 2>&1 )"; rc=$?
expect absent-root 2 'no directory at gone' "$rc" "$out"

# --- a narrower class selection passes what it no longer names.
mkdir -p "$SANDBOX/swap"
printf 'x\n' >"$SANDBOX/swap/.notes.md.swp"
out="$( cd "$SANDBOX" && gate_env GATE_SDK_LEFTOVER_CLASSES=patch \
    && gate_run check-leftover-files "$CHECKS" swap 2>&1 )"; rc=$?
expect patch-only 0 'LEFTOVER-FILES: clean (1 file(s) judged in swap' "$rc" "$out"

# --- a consumer glob fires under its own class token.
mkdir -p "$SANDBOX/bak"
printf 'x\n' >"$SANDBOX/bak/notes.md.bak"
out="$( cd "$SANDBOX" && gate_env 'GATE_SDK_LEFTOVER_GLOBS=*.bak' \
    && gate_run check-leftover-files "$CHECKS" bak 2>&1 )"; rc=$?
expect consumer-glob 1 "bak/notes.md.bak: [GLOB] leftover file matching '*.bak'" "$rc" "$out"

# --- a class word outside the three is refused.
out="$( cd "$SANDBOX" && gate_env 'GATE_SDK_LEFTOVER_CLASSES=patch swap' \
    && gate_run check-leftover-files "$CHECKS" bak 2>&1 )"; rc=$?
expect unknown-class 2 "unknown class 'swap'" "$rc" "$out"

# --- an empty selection is the gate off, its globs unread.
out="$( cd "$SANDBOX" && gate_env GATE_SDK_LEFTOVER_CLASSES= 'GATE_SDK_LEFTOVER_GLOBS=*.bak' \
    && gate_run check-leftover-files "$CHECKS" bak 2>&1 )"; rc=$?
expect off 0 'LEFTOVER-FILES: clean (not applicable: GATE_SDK_LEFTOVER_CLASSES selects no class' "$rc" "$out"

# --- a non-repository cwd with no root has no corpus to name.
out="$( cd "$SANDBOX/bak" && gate_run check-leftover-files "$CHECKS" 2>&1 )"; rc=$?
expect non-repo 2 'not a git repository and no root named' "$rc" "$out"

if [[ "$fails" -gt 0 ]]; then
    echo "check-leftover-files.test.sh: $fails of $cases case(s) failed"
    exit 1
fi
echo "check-leftover-files.test.sh: clean ($cases cases: tracked and walked corpora, a gitlink, the refusals, the selection, the glob, the valve and off)"
exit 0
