#!/usr/bin/env bash
# Behavioral test of check-template-registry-parity's not-applicable line, which
# the good/bad pair cannot hold: the pair's one clean tree compares registries,
# and this line is the clean tree that compares none. The other cases start from
# that same tree, so each shows the line never stands over something to judge.
#
# Run by the --run-gate-tests arm (any <tests-dir>/*.test.sh; must exit 0).
set -uo pipefail
source "$(dirname "${BASH_SOURCE[0]}")/../../gate-sdk/lib/test-hermetic.sh"

DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"   # gate-sdk/
SANDBOX="$(mktemp -d)"
trap 'rm -rf "$SANDBOX"' EXIT

fails=0
git -C "$SANDBOX" init -q
mkdir -p "$SANDBOX/alpha-kit/templates" "$SANDBOX/alpha-kit/widgets" "$SANDBOX/beta-kit/templates" "$SANDBOX/drift-kit/templates"
printf 'a consumer rule row\n' >"$SANDBOX/beta-kit/templates/rules.list"
printf 'widget-one\n' >"$SANDBOX/alpha-kit/templates/widgets.list"
printf '#!/usr/bin/env bash\n' >"$SANDBOX/alpha-kit/widgets/widget-one.sh"
git -C "$SANDBOX" add -A

check_case() {  # $1=label  $2=want-rc  $3=want-substring  $4=kit roots
    local label="$1" want="$2" sub="$3" kits="$4" out rc
    out="$(cd "$SANDBOX" && gate_env GATE_SDK_KIT_DIRS="$kits" \
        && gate_run check-template-registry-parity "$DIR/checks" . 2>&1)"; rc=$?
    if [[ "$rc" -ne "$want" ]]; then
        echo "  FAIL [$label]: want exit $want, got $rc -- $out"; fails=$((fails + 1)); return
    fi
    if ! grep -qF -- "$sub" <<<"$out"; then
        echo "  FAIL [$label]: exit $rc OK but output lacks '$sub':"; printf '    %s\n' "$out"
        fails=$((fails + 1))
    fi
}

check_case "every-template-skipped-is-not-applicable" 0 "TEMPLATE-REGISTRY-PARITY: clean (not applicable: no shipped .list template has a sibling directory or native dispatch — 0 registry(ies) to compare, 1 skipped)" "beta-kit"
check_case "one-registry-in-parity-is-counted" 0 "clean (1 shipped registry template(s) in name-set parity" "beta-kit alpha-kit"
check_case "declaring-kit-without-its-template-reds" 1 "the binary declares native dispatch for a kpis.list registry" "beta-kit drift-kit"

printf '#!/usr/bin/env bash\n' >"$SANDBOX/alpha-kit/widgets/widget-two.sh"
git -C "$SANDBOX" add -A
check_case "one-registry-out-of-parity-reds" 1 "does not register shipped artifact: widget-two" "beta-kit alpha-kit"

if [[ "$fails" -gt 0 ]]; then
    echo "check-template-registry-parity.test.sh: $fails case(s) failed"
    exit 1
fi
echo "check-template-registry-parity.test.sh: clean (a tree of skipped templates is not applicable, and one registry beside them, or a declaring kit without its template, is still judged)"
exit 0
