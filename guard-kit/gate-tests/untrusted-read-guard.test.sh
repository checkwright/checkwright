#!/usr/bin/env bash
# spec: guard-kit/SPEC.md §Untrusted downloads — the untrusted-read-guard member driven with Read, Grep and Glob payloads under a sandbox HOME, which no decision-table row can carry: each read field under the root blocks, a read elsewhere passes, with no root and no prefix listed, the default, every call passes, and the tree-free reading holds outside a repository, a --knobs file the arm cannot use declining whatever it fails on
set -uo pipefail
source "$(dirname "${BASH_SOURCE[0]}")/../../gate-sdk/lib/test-hermetic.sh"

BIN="$GATE_SDK_NATIVE_BIN"
[[ -x "$BIN" ]] || { echo "untrusted-read-guard.test: the gate binary $BIN is absent — build it first"; exit 2; }
BIN="$(cd "$(dirname "$BIN")" && pwd -P)/$(basename "$BIN")"

SANDBOX="$(cd "$(mktemp -d)" && pwd -P)"
trap 'rm -rf "$SANDBOX"' EXIT

fails=0
checks=0

home="$SANDBOX/home"
repo="$SANDBOX/repo"
mkdir -p "$home/Downloads/b" "$repo"
git -C "$repo" init -q
: >"$SANDBOX/off.knobs"
printf 'GUARD_KIT_UNTRUSTED_ROOTS[] = ~/Downloads\n' >"$SANDBOX/root.knobs"

# $1=label $2=knob file $3=want rc $4=payload [$5=text the block carries]
want() {
    checks=$((checks + 1))
    local rc
    (cd "$repo" && printf '%s' "$4" | HOME="$home" GUARD_KIT_KNOB_FILE="$2" "$BIN" --hook untrusted-read-guard >"$SANDBOX/out" 2>"$SANDBOX/err")
    rc=$?
    if [[ "$rc" != "$3" ]]; then
        echo "  FAIL [$1]: rc=$rc, want $3 — $(cat "$SANDBOX/out" "$SANDBOX/err")"
        fails=$((fails + 1))
    elif [[ -n "${5:-}" ]] && ! grep -qF -- "$5" "$SANDBOX/err"; then
        echo "  FAIL [$1]: the block did not carry '$5': $(cat "$SANDBOX/err")"
        fails=$((fails + 1))
    fi
}

read_under="{\"tool_name\":\"Read\",\"tool_input\":{\"file_path\":\"$home/Downloads/a.json\"}}"
grep_under='{"tool_name":"Grep","tool_input":{"pattern":"x","path":"~/Downloads/b"}}'
glob_under="{\"tool_name\":\"Glob\",\"tool_input\":{\"pattern\":\"$home/Downloads/**/*.json\"}}"
grep_cwd="{\"tool_name\":\"Grep\",\"cwd\":\"$home/Downloads/b\",\"tool_input\":{\"pattern\":\"x\"}}"
read_else="{\"tool_name\":\"Read\",\"tool_input\":{\"file_path\":\"$repo/a.json\"}}"
note="lies under the untrusted root '~/Downloads'"

want "read-under"    "$SANDBOX/root.knobs" 2 "$read_under" "$note"
want "grep-under"    "$SANDBOX/root.knobs" 2 "$grep_under" "$note"
want "glob-under"    "$SANDBOX/root.knobs" 2 "$glob_under" "$note"
want "grep-cwd"      "$SANDBOX/root.knobs" 2 "$grep_cwd" "$note"
want "read-else"     "$SANDBOX/root.knobs" 0 "$read_else"
# a backslash roots a working directory on a Windows host alone; elsewhere the tree's top stands in
slashed="${home//\//\\\\}"
case "${OSTYPE:-}" in
    msys*|cygwin*|win32*) ;;
    *)
        want "grep-backslash-cwd" "$SANDBOX/root.knobs" 0 "{\"tool_name\":\"Grep\",\"cwd\":\"$slashed\\\\Downloads\\\\b\",\"tool_input\":{\"pattern\":\"x\"}}"
        want "grep-backslash-path" "$SANDBOX/root.knobs" 2 "{\"tool_name\":\"Grep\",\"tool_input\":{\"pattern\":\"x\",\"path\":\"$slashed\\\\Downloads\\\\b\"}}" "$note"
        ln -s "$home/Downloads" "$repo/linked"
        ln -s "$repo" "$SANDBOX/relinked"
        want "read-linked"   "$SANDBOX/root.knobs" 2 "{\"tool_name\":\"Read\",\"tool_input\":{\"file_path\":\"$repo/linked/a.json\"}}" "$note"
        want "grep-linked"   "$SANDBOX/root.knobs" 2 '{"tool_name":"Grep","tool_input":{"pattern":"x","path":"linked/b"}}' "$note"
        want "read-relinked" "$SANDBOX/root.knobs" 0 "{\"tool_name\":\"Read\",\"tool_input\":{\"file_path\":\"$SANDBOX/relinked/a.json\"}}"
        ;;
esac
for p in "$read_under" "$grep_under" "$glob_under" "$grep_cwd" "$read_else"; do
    want "off" "$SANDBOX/off.knobs" 0 "$p"
done

# $1=label $2=knob file text $3=want rc $4=payload $5=text stderr carries [$6=HOME, default the sandbox's]
tree_free() {
    checks=$((checks + 1))
    local rc
    printf '%s' "$2" >"$SANDBOX/user.knobs"
    (cd "$outside" && printf '%s' "$4" | env -u GUARD_KIT_KNOB_FILE HOME="${6-$home}" "$BIN" --hook untrusted-read-guard --knobs "$SANDBOX/user.knobs" >"$SANDBOX/out" 2>"$SANDBOX/err")
    rc=$?
    if [[ "$rc" != "$3" ]]; then
        echo "  FAIL [$1]: rc=$rc, want $3 — $(cat "$SANDBOX/out" "$SANDBOX/err")"
        fails=$((fails + 1))
    elif ! grep -qF -- "$5" "$SANDBOX/out" "$SANDBOX/err"; then
        echo "  FAIL [$1]: the output did not carry '$5': $(cat "$SANDBOX/out" "$SANDBOX/err")"
        fails=$((fails + 1))
    fi
}

outside="$SANDBOX/outside"
mkdir -p "$outside"
root='GUARD_KIT_UNTRUSTED_ROOTS[] = ~/Downloads'
tree_free "tree-free-listed"    "$root" 2 "$read_under" "$note"
tree_free "tree-free-relative"  "GUARD_KIT_UNTRUSTED_ROOTS[] = drop" 0 "$read_under" "GUARD_KIT_UNTRUSTED_ROOTS is 'drop'"
tree_free "tree-free-no-home"   "$root" 0 "$read_under" "is unset" ""
tree_free "tree-free-malformed" $'GATE_SDK_TMP_DIR = /x\nno equals sign here\n' 0 "$read_under" "$SANDBOX/user.knobs:2:"
tree_free "tree-free-unowned"   $'GATE_SDK_TMP_DIR = /x\nNO_SUCH_THING = 1\n' 0 "$read_under" "$SANDBOX/user.knobs:2:"

if [[ "$fails" -gt 0 ]]; then
    echo "untrusted-read-guard.test: $fails of $checks assertion(s) failed"
    exit 1
fi
echo "untrusted-read-guard.test: ok ($checks assertions; a Read, a Grep path, a Glob pattern and a pathless Grep from a working directory under the root block, a Read elsewhere passes, and with no root and no prefix listed, the default, every call passes; outside a repository under --knobs a read under the home's root blocks, and a relative root, an unset home or a --knobs file the arm cannot use declines naming the fault)"
exit 0
