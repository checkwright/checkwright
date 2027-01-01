#!/usr/bin/env bash
# spec: guard-kit/SPEC.md §The generic ruleset — a relative word is read against the payload's working directory, never the toplevel the hook runs at: each case below has a same-named file at the toplevel that answers the other way; and under §Untrusted downloads and §The prior-art advisory a word is read where its links lead, which no decision-table row can carry
set -uo pipefail
source "$(dirname "${BASH_SOURCE[0]}")/../../gate-sdk/lib/test-hermetic.sh"

BIN="$GATE_SDK_NATIVE_BIN"
[[ -x "$BIN" ]] || { echo "payload-cwd-readers.test: the gate binary $BIN is absent — build it first"; exit 2; }
BIN="$(cd "$(dirname "$BIN")" && pwd -P)/$(basename "$BIN")"

tmp="$(cd "$(mktemp -d)" && pwd -P)"
trap 'rm -rf "$tmp"' EXIT
r="$tmp/r"
git init -q -b main "$r"
mkdir -p "$r/sub/d" "$r/d" "$r/drop"
printf 'x\n' | tee "$r/top.md" "$r/sub/below.md" "$r/sub/d/f.md" "$r/drop/a.json" >/dev/null
git -C "$r" add -A
git -C "$r" -c user.name=t -c user.email=t@example.invalid commit -qm seed
printf 'y\n' | tee "$r/below.md" "$r/sub/top.md" "$r/d/f.md" "$r/sub/d/f.md" >/dev/null
printf 'GUARD_KIT_UNTRUSTED_ROOTS[] = %s/drop\n' "$r" >"$tmp/row.knobs"

fails=0
checks=0
here="$r"
project="$r"
want() {  # $1=label $2=the rule that blocks, or pass $3=payload cwd $4=command
    checks=$((checks + 1))
    local got=pass
    (cd "$here" && printf '{"tool_name":"Bash","cwd":"%s","tool_input":{"command":"%s"}}' "$3" "$4" \
        | CLAUDE_PROJECT_DIR="$project" GUARD_KIT_KNOB_FILE="$tmp/row.knobs" GUARD_KIT_LOG="$tmp/log" "$BIN" --hook shell-guard >"$tmp/out" 2>"$tmp/err")
    [[ $? == 2 ]] && got="$(grep -oE '\[[a-z_]+\]' "$tmp/err" | tail -n 1 | tr -d '[]')"
    [[ "$got" == "$2" ]] || { echo "  FAIL [$1]: '$4' from $3 — want $2, got $got: $(cat "$tmp/err")"; fails=$((fails + 1)); }
}
want tracked-below    rm_tracked            "$r/sub" "rm below.md"
want untracked-top    pass                  "$r"     "rm below.md"
want untracked-below  pass                  "$r/sub" "rm top.md"
want tracked-top      rm_tracked            "$r"     "rm top.md"
want tracked-up       rm_tracked            "$r/sub" "rm ../top.md"
want discard-below    discard_uncommitted   "$r/sub" "git checkout -- d"
want discard-top      pass                  "$r"     "git checkout -- sub/below.md"
want untrusted-below  pass                  "$r/sub" "jq . drop/a.json"
want untrusted-top    untrusted_bundle_read "$r"     "jq . drop/a.json"
want untrusted-inside untrusted_bundle_read "$r/drop" "jq . a.json"

noted() {  # $1=label $2=yes or no $3=command
    want "$1" pass "$r" "$3"
    local got=no
    grep -qF 'prior-art advisory' "$tmp/out" && got=yes
    [[ "$got" == "$2" ]] || { echo "  FAIL [$1]: '$3' — want a prior-art note $2, got $got: $(cat "$tmp/out")"; fails=$((fails + 1)); }
}
# Git Bash's `ln -s` copies, so a link case holds on no Windows host
case "${OSTYPE:-}" in msys* | cygwin* | win32*) echo "payload-cwd-readers.test: link cases skipped (this shell's ln -s makes copies)" ;; *)
    l="$tmp/l"
    ln -s "$r" "$l"
    ln -s "$r/drop" "$r/to-root"
    ln -s "$r/drop/a.json" "$r/to-file"
    ln -s "$r/drop/gone" "$r/to-none"
    ln -s "$r/sub" "$r/to-sub"
    printf 'GUARD_KIT_UNTRUSTED_ROOTS[] = drop\n' >"$tmp/row.knobs"
    want link-absolute    untrusted_bundle_read "$r" "jq . $l/drop/a.json"
    want link-to-root     untrusted_bundle_read "$r" "cat to-root/."
    want link-to-file     untrusted_bundle_read "$r" "jq . <to-file"
    want link-elsewhere   pass                  "$r" "cat to-sub/top.md"
    want link-to-none     pass                  "$r" "cat to-none"
    want link-moved       pass                  "$r" "cp to-file /dev/null"
    here="$l" project="$l"
    want link-opened      untrusted_bundle_read "$l" "jq . drop/a.json"
    want link-opened-real untrusted_bundle_read "$l" "jq . $r/drop/a.json"
    project="$r"
    want link-designated  untrusted_bundle_read "$l" "jq . drop/a.json"
    want link-designated-else pass              "$l" "jq . sub/below.md"
    here="$r"
    printf 'GUARD_KIT_UNTRUSTED_PREFIXES = dro\n' >"$tmp/row.knobs"
    want link-prefix      untrusted_bundle_read "$r" "cat to-file"
    printf 'GUARD_KIT_PRIOR_ART_ROOTS[] = drop\nGUARD_KIT_PRIOR_ART_MAP[release] = top.md§None\nGUARD_KIT_PRIOR_ART_LOG = %s/hits\n' "$tmp" >"$tmp/row.knobs"
    noted link-noted yes "grep release to-root/a.json"
    noted link-unnoted no "grep release to-sub/top.md"
    ;;
esac

if [[ "$fails" -gt 0 ]]; then
    echo "payload-cwd-readers.test: $fails of $checks assertion(s) failed"
    exit 1
fi
echo "payload-cwd-readers.test: ok ($checks assertions; the tracked, uncommitted and untrusted tests each read a relative word from the payload's working directory, and the untrusted rule and the prior-art note follow a link, where the host makes one)"
exit 0
