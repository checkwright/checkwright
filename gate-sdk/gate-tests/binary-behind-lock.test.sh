#!/usr/bin/env bash
# spec: gate-sdk/SPEC.md §run-gates — a run says when its binary is not the lock's release: in a scratch repository whose lock records an untracked binary at a version no build carries, `--run --json` and a commit through the placed hook each print the line once on stderr where the binary's stamp is exact, and neither prints it where it is not; either way the document and every status are those of the same run with the lock removed
set -uo pipefail
source "$(dirname "${BASH_SOURCE[0]}")/../../gate-sdk/lib/test-hermetic.sh"

HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd -P)"
# shellcheck source=../lib/gate.sh
source "$HERE/gate-sdk/lib/gate.sh"
PINNED="$GATE_SDK_NATIVE_BIN"
[[ -x "$PINNED" ]] || { echo "binary-behind-lock.test: the gate binary $PINNED is absent — build it first"; exit 2; }
unset GATE_SDK_NATIVE_BIN GATE_SDK_GATES_DIR GATE_SDK_KIT_DIRS GATE_SDK_ROOT GATE_SDK_VERBOSE

SANDBOX="$(mktemp -d)"
trap 'rm -rf "$SANDBOX"' EXIT

fails=0
fail() { echo "  FAIL [$1]: $2"; fails=$((fails + 1)); }

repo="$SANDBOX/repo"
bin_rel="native/target/release/checkwright-gates$(gate_exe_suffix)"
mkdir -p "$repo/gate-sdk" "$repo/scripts" "$repo/${bin_rel%/*}"
cp -R "$HERE/gate-sdk/bin" "$HERE/gate-sdk/lib" "$repo/gate-sdk/"
cp "$PINNED" "$repo/$bin_rel"
printf 'native/target/\ncheckwright.lock\n' >"$repo/.gitignore"
printf 'probe-ok\nprobe-red\nprobe-msg\n' >"$repo/scripts/gates.list"
member() {
    printf '#!/bin/sh\n# graph: couples=%s dir=one valve=none tier=%s\n%s\n' "$2" "$3" "$4" >"$repo/scripts/$1.sh"
    chmod +x "$repo/scripts/$1.sh"
}
member probe-ok 'ok*.txt' precommit 'echo "OK: clean"'
member probe-red 'red*.txt' precommit 'echo "red.txt:1: finding"; exit 1'
member probe-msg 'none.txt' commit-msg 'echo "MSG: clean"'
g() { git -C "$repo" -c user.email=t@example.invalid -c user.name=t "$@"; }
git -C "$repo" init -q -b main
g add -A
g commit -qm seed
( cd "$repo" && "./$bin_rel" --install-hooks ) >/dev/null 2>&1 || fail install "--install-hooks failed in the scratch repository"

VERSION=999.0.0
# spec: installer/SPEC.md §The manifest — an untracked lock, its one digests row the given target's
lock() {
    printf '{\n  "artifact": {"digests": {"%s": "0"}},\n  "binary": "untracked",\n  "files": {},\n  "schema": "checkwright-lock v1",\n  "version": "%s"\n}\n' \
        "$1" "$VERSION" >"$repo/checkwright.lock"
}
run() {
    out="$(cd "$repo" && GATE_SDK_SARIF_FILE="$SANDBOX/log.sarif" "./$bin_rel" --run --json --only "$1" 2>"$SANDBOX/err")"; rc=$?
    err="$(<"$SANDBOX/err")"
}
commit() {
    printf '%s\n' "$2" >>"$repo/$1"
    g add -- "$1"
    said="$(g commit -m "docs: change $1" 2>&1)"; rc=$?
    g reset -q -- "$1"
}
# spec: gate-sdk/SPEC.md §run-gates — a stream's count of note lines, and of the exact line owed
held() {
    local where="$1" text="$2" line="$3" any exact want=0
    any="$(grep -c '^note: this gate binary is release ' <<<"$text")"
    exact="$(grep -cxF -- "$line" <<<"$text")"
    [[ -n "$stamp" ]] && want=1
    [[ "$any" -eq "$want" && "$exact" -eq "$want" ]] || fail "$where" "want $want of the line, got $any note(s) and $exact exact -- $text"
}

commit ok.txt one; ok_commit="$rc"
commit red.txt one; red_commit="$rc"
run probe-ok
ok_out="$out" ok_rc="$rc"
stamp="$(grep -o '"semanticVersion": *"[^"]*"' "$SANDBOX/log.sarif" | head -n 1 | cut -d'"' -f4)"
target="$(grep -o '"target":"[^"]*"' <<<"$out" | head -n 1 | cut -d'"' -f4)"
[[ -n "$target" ]] || fail target "the run document names no target: $out"
[[ "$err" != *'note: this gate binary'* ]] || fail no-lock "a tree with no lock printed the line: $err"
run probe-red
red_out="$out" red_rc="$rc"
[[ "$ok_rc/$red_rc/$ok_commit/$red_commit" == 0/1/0/1 ]] || fail baseline "want 0/1/0/1 with no lock, got $ok_rc/$red_rc/$ok_commit/$red_commit"

head_line="note: this gate binary is release $stamp, and checkwright.lock records $VERSION"
fetch="$head_line; run the install line again here with CHECKWRIGHT_VERSION set to $VERSION"
lock "$target"
run probe-ok
[[ "$rc" -eq "$ok_rc" && "$out" == "$ok_out" ]] || fail run-ok "the lock changed the green run: exit $rc -- $out"
held run-ok "$err" "$fetch"
run probe-red
[[ "$rc" -eq "$red_rc" && "$out" == "$red_out" ]] || fail run-red "the lock changed the red run: exit $rc -- $out"
held run-red "$err" "$fetch"
lock "other-$target"
run probe-ok
[[ "$rc" -eq "$ok_rc" && "$out" == "$ok_out" ]] || fail run-unserved "the lock changed the run: exit $rc -- $out"
held run-unserved "$err" "$head_line, which has no binary for $target"

lock "$target"
commit ok.txt two
[[ "$rc" -eq "$ok_commit" ]] || fail commit-ok "want exit $ok_commit, got $rc -- $said"
grep -qxF 'commit-msg: 1 gate(s) passed.' <<<"$said" || fail commit-msg "the commit-msg hook did not run: $said"
held commit-ok "$said" "$fetch"
commit red.txt two
[[ "$rc" -eq "$red_commit" ]] || fail commit-red "want exit $red_commit, got $rc -- $said"
held commit-red "$said" "$fetch"

[[ "$fails" -eq 0 ]] || { echo "binary-behind-lock.test: $fails assertion(s) failed"; exit 1; }
if [[ -n "$stamp" ]]; then side="an exact stamp printed the line once a run and once a commit"; else side="no exact stamp, so neither a run nor a commit printed the line"; fi
echo "binary-behind-lock.test: clean ($side; the document and every status were those of the tree without the lock)"
exit 0
