#!/usr/bin/env bash
# spec: guard-kit/SPEC.md §Testing — a verdict a word's path dialect moves by host, asked in the decision table's sandbox through the guard-verdict arm, since a row of that table runs on every host and holds one verdict
set -uo pipefail
source "$(dirname "${BASH_SOURCE[0]}")/../../gate-sdk/lib/test-hermetic.sh"

fails=0
checks=0
sb="$(mktemp -d)"
trap 'rm -rf "$sb"' EXIT
git -C "$sb" init -q
mkdir -p "$sb/.tmp"

want() {  # $1=label $2=want decision $3=command
    checks=$((checks + 1))
    local out got
    out="$(cd "$sb" && gate_env GATE_SDK_TMP_DIR="$sb/.tmp" GUARD_KIT_LOG="$sb/friction.log" && gate_arm_run --guard-verdict --sandbox -- "$3" 2>&1)"
    got="$(head -n 1 <<<"$out")"
    if [[ "$got" != "$2" ]]; then
        echo "  FAIL [$1]: '$3' gave $got, want $2 — $out"
        fails=$((fails + 1))
    fi
}

# rule `grant_path_slot` on the sandbox's '*/checks/check-*.sh' runner glob: a drive-rooted word
# reaches past the slot on a Windows host, and elsewhere is a relative word inside it
case "${OSTYPE:-}" in msys* | cygwin* | win32*) drive=block ;; *) drive=fallthrough ;; esac
want grant-drive "$drive" "bash C:/elsewhere/checks/check-x.sh"
want grant-slash block "bash /elsewhere/checks/check-x.sh"

if [[ "$fails" -gt 0 ]]; then
    echo "host-dialect.test: $fails of $checks assertion(s) failed"
    exit 1
fi
echo "host-dialect.test: ok ($checks assertions; rule grant_path_slot reads a drive-rooted runner word as reaching past its slot on a Windows host alone, and a slash-rooted one on every host)"
exit 0
