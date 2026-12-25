#!/usr/bin/env bash
# Direct unit test of check-docs-render-fidelity's batch renderer contract
# (SITE_KIT_RENDERER_BATCH), which the good/bad pair cannot express on its own.
# The pair sets no renderer knob, so the kit's batch default fills and the pair
# already runs the batch path — what it leaves untested is everything that needs
# a second configuration: the kit's two defaults agreeing, the per-document
# fallback, and the two exit-3 refusals. The fill condition itself is a unit test
# on the crate's site-kit knob table (site-kit/SPEC.md §Knob defaults).
#
# Six assertions:
#   1. parity      — the corpus rendered per-document and batched is byte-identical,
#                    which is what makes the zero-config agreement claim an
#                    assertion rather than a hope.
#   2/3. verdicts  — the batch path and the per-document fallback return the SAME
#                    verdict on the same pages, so the speedup changed no finding.
#   4. count       — a batch renderer that passes the probe but returns the wrong
#                    document count exits 3 (fail-closed), never 1.
#   5. probe       — an unresolvable batch command exits 3 rather than silently
#                    falling back to a different parser.
#   6. no command  — a per-document renderer knob of empty elements alone exits 3
#                    naming the knob, never a program with an empty name.
# The gate enumerates tracked pages via git ls-files, so the fixture is a
# throwaway git repo.
#
# A case's renderer configuration crosses as SITE_KIT_KNOB_FILE, the knob file the
# gate reads its static knobs from (gate-sdk/SPEC.md §The knob file).
#
# Run by the --run-gate-tests arm (any <tests-dir>/*.test.sh; must exit 0).
set -uo pipefail
source "$(dirname "${BASH_SOURCE[0]}")/../../gate-sdk/lib/test-hermetic.sh"

DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"   # site-kit/
CHECKS="$DIR/checks"

fails=0
tmp="$(mktemp -d)"; trap 'rm -rf "$tmp"' EXIT

(
    cd "$tmp" || exit 1
    git init -q
    git config user.email fixture@example.invalid
    git config user.name fixture
    mkdir -p docs
) || { echo "  FAIL: could not init fixture repo"; exit 1; }

cat > "$tmp/docs/leak.md" <<'MD'
# Heading

The consequence clause appends after the ` -> <verdict>` arrow, leaving it
disjoint from the invariant below.
MD

cat > "$tmp/docs/ok.md" <<'MD'
# Heading

The consequence clause appends after the `` -> <verdict> `` arrow, leaving it
disjoint from the invariant below.

| knob | default |
| --- | --- |
| one | two |
MD

for n in 1 2 3; do printf '# Page %s\n\nBody.\n' "$n" > "$tmp/docs/p$n.md"; done

# --- 1. parity: the kit's two defaults agree, document for document ------------
(
    SITE_KIT_RENDERER=()
    SITE_KIT_RENDERER_BATCH=()
    while IFS=$'\t' read -r name _ el; do
        case "$name" in
            SITE_KIT_RENDERER) SITE_KIT_RENDERER+=("$el") ;;
            SITE_KIT_RENDERER_BATCH) SITE_KIT_RENDERER_BATCH+=("$el") ;;
        esac
    done < <(gate_arm_run --emit-knob-roster)
    bodies=("$(cat "$tmp/docs/ok.md")" "$(cat "$tmp/docs/leak.md")")

    one=()
    for b in "${bodies[@]}"; do one+=("$(printf '%s\n' "$b" | "${SITE_KIT_RENDERER[@]}")"); done

    two=()
    while IFS= read -r -d '' h; do
        while [[ "$h" == *$'\n' ]]; do h="${h%$'\n'}"; done
        two+=("$h")
    done < <(printf '%s\n\000' "${bodies[@]}" | "${SITE_KIT_RENDERER_BATCH[@]}")

    [[ ${#two[@]} -eq ${#one[@]} ]] \
        || { echo "  FAIL: batch returned ${#two[@]} document(s) for ${#one[@]} page(s)"; exit 1; }
    for i in "${!one[@]}"; do
        [[ "${one[$i]}" == "${two[$i]}" ]] \
            || { echo "  FAIL: document $i diverges between the per-document and batch defaults"; exit 1; }
    done
    exit 0
) || fails=$((fails + 1))

# A config that declares the batch knob empty leaves the per-document path in
# force with the kit's own renderer — the fallback branch, with no second copy
# of the renderer literal to drift.
printf '%s\n' 'SITE_KIT_RENDERER_BATCH =' > "$tmp/batch-off.knobs"

# --- 2/3. both paths, same verdicts -------------------------------------------
git -C "$tmp" add docs/leak.md
for mode in batch per-document; do
    cfg=""; [[ "$mode" == per-document ]] && cfg="$tmp/batch-off.knobs"
    out="$( cd "$tmp" && gate_env SITE_KIT_KNOB_FILE="$cfg" \
        && gate_run check-docs-render-fidelity "$CHECKS" docs 2>&1 )"; rc=$?
    [[ "$rc" -eq 1 ]] \
        || { echo "  FAIL: $mode path: severed span expected exit 1, got $rc: $out"; fails=$((fails + 1)); }
    grep -qF -- "leaked into rendered text" <<<"$out" \
        || { echo "  FAIL: $mode path: red output lacks the span finding: $out"; fails=$((fails + 1)); }
done

git -C "$tmp" rm -q --cached docs/leak.md
git -C "$tmp" add docs/ok.md
for mode in batch per-document; do
    cfg=""; [[ "$mode" == per-document ]] && cfg="$tmp/batch-off.knobs"
    out="$( cd "$tmp" && gate_env SITE_KIT_KNOB_FILE="$cfg" \
        && gate_run check-docs-render-fidelity "$CHECKS" docs 2>&1 )"; rc=$?
    [[ "$rc" -eq 0 ]] \
        || { echo "  FAIL: $mode path: faithful page expected exit 0, got $rc: $out"; fails=$((fails + 1)); }
done

# --- 4. count mismatch is fail-closed (exit 3), not a finding -----------------
# The stub emits exactly two documents whatever it is fed, so it PASSES the
# two-document probe and only the corpus count catches it — which is the point:
# a stub the probe already rejected would never reach the count assertion.
printf '%s\n' 'SITE_KIT_RENDERER_BATCH[] = bash' 'SITE_KIT_RENDERER_BATCH[] = -c' \
    'SITE_KIT_RENDERER_BATCH[] = printf "<p>a</p>\000<p>b</p>\000"' > "$tmp/miscount.knobs"

git -C "$tmp" add docs/p1.md docs/p2.md docs/p3.md
out="$( cd "$tmp" && gate_env SITE_KIT_KNOB_FILE="$tmp/miscount.knobs" \
    && gate_run check-docs-render-fidelity "$CHECKS" docs 2>&1 )"; rc=$?
[[ "$rc" -eq 3 ]] \
    || { echo "  FAIL: batch count mismatch expected exit 3 (fail-closed), got $rc: $out"; fails=$((fails + 1)); }
grep -qF -- "document(s) for" <<<"$out" \
    || { echo "  FAIL: count-mismatch refusal does not name the counts: $out"; fails=$((fails + 1)); }

# --- 5. an unresolvable batch renderer refuses, and does not fall back ---------
printf '%s\n' 'SITE_KIT_RENDERER_BATCH[] = site-kit-no-such-batch-renderer' > "$tmp/unresolvable.knobs"

out="$( cd "$tmp" && gate_env SITE_KIT_KNOB_FILE="$tmp/unresolvable.knobs" \
    && gate_run check-docs-render-fidelity "$CHECKS" docs 2>&1 )"; rc=$?
[[ "$rc" -eq 3 ]] \
    || { echo "  FAIL: unresolvable batch renderer expected exit 3, got $rc: $out"; fails=$((fails + 1)); }
grep -qF -- "failed its probe" <<<"$out" \
    || { echo "  FAIL: batch probe refusal does not name the probe: $out"; fails=$((fails + 1)); }
grep -qF -- "DOCS-RENDER-FIDELITY: clean" <<<"$out" \
    && { echo "  FAIL: unresolvable batch renderer silently fell back to a clean verdict: $out"; fails=$((fails + 1)); }

# --- 6. a per-document renderer holding no command is named --------------------
printf '%s\n' 'SITE_KIT_RENDERER_BATCH =' 'SITE_KIT_RENDERER[] =' 'SITE_KIT_RENDERER[] =' > "$tmp/no-command.knobs"
out="$( cd "$tmp" && gate_env SITE_KIT_KNOB_FILE="$tmp/no-command.knobs" \
    && gate_run check-docs-render-fidelity "$CHECKS" docs 2>&1 )"; rc=$?
[[ "$rc" -eq 3 ]] \
    || { echo "  FAIL: a renderer knob holding no command expected exit 3, got $rc: $out"; fails=$((fails + 1)); }
grep -qF -- "SITE_KIT_RENDERER holds no command" <<<"$out" \
    || { echo "  FAIL: the refusal does not name the knob holding no command: $out"; fails=$((fails + 1)); }

if [[ "$fails" -gt 0 ]]; then
    echo "check-docs-render-fidelity-batch.test: $fails assertion(s) failed"
    exit 1
fi
echo "check-docs-render-fidelity-batch.test: ok (defaults agree byte-for-byte; both paths agree on verdicts; count mismatch, probe failure and a knob holding no command exit 3)"
exit 0
