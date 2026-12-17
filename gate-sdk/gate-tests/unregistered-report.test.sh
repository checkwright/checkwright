#!/usr/bin/env bash
# spec: gate-sdk/SPEC.md §unregistered-report — the arm end to end through the front end: one
# declaration of each kind in registry order with exit 1 for the moved one, exit 0 once its reason
# holds, a name that is no gate moved whatever its reason, each moved gate's own help line, the one
# line where none is declared, exit 2 for an operand, exit 3 with no registry, and a
# tree, its git status and a named SARIF log unchanged by a run; the binary itself exits 3 outside a
# repository, where the front end refuses at 2 first. Run by the --run-gate-tests arm.
set -uo pipefail
source "$(dirname "${BASH_SOURCE[0]}")/../../gate-sdk/lib/test-hermetic.sh"

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
RUN="$ROOT/gate-sdk/bin/run-gates.sh"
[[ -x "$RUN" ]] || { echo "unregistered-report.test: runner not found: $RUN"; exit 2; }

scratch="$(cd -P "$(mktemp -d)" && pwd -P)"
trap 'rm -rf "$scratch"' EXIT

fails=0
fail() { echo "FAIL [$1]: $2"; [[ -n "${3:-}" ]] && printf '%s\n' "$3"; fails=$((fails + 1)); }

repo="$scratch/repo"
mkdir -p "$repo/scripts" "$scratch/outside"
git -C "$repo" init -q
printf 'A line.\n' | tee "$repo/a.md" >"$repo/a.md.orig"

declare_in() { printf '%s\n' "$@" >"$repo/scripts/gates.list"; git -C "$repo" add -A; }
listing() { (cd "$repo" && find . \( -path ./.git -o -path ./.tmp \) -prune -o -type f -exec cksum {} + | sort; git -C "$repo" status --porcelain); }

# expect <label> <exit> <expected output>
expect() {
    local before got rc
    before="$(listing)"
    got="$(cd "$repo" && GATE_SDK_KIT_DIRS="$ROOT/gate-sdk" GATE_SDK_SARIF_FILE="$scratch/log.sarif" \
        bash "$RUN" --unregistered-report 2>&1)"; rc=$?
    [[ "$rc" -eq "$2" ]] || fail "$1" "exit $rc, expected $2" "$got"
    [[ "$got" == "$3" ]] || fail "$1" "the report differs" "$got"
    [[ "$(listing)" == "$before" ]] || fail "$1" "the run changed the tree" "$(listing)"
    [[ ! -e "$scratch/log.sarif" ]] || fail "$1" "a measured member wrote the battery's SARIF log"
}

declare_in 'check-core-files' '# unregistered: check-text — measured at v1.0.0: notApplicable, exit 0' \
    '# unregistered: check-leftover-files — measured at v1.0.0: pass, exit 0' \
    '# unregistered: check-no-such-member — measured at v1.0.0: not measured: exit 2' \
    '# unregistered: check-append-only-rows — measured at v1.0.0: notApplicable, exit 0, and no ledger here'
expect "each kind" 1 "holds check-text — notApplicable, exit 0 — measured at v1.0.0: notApplicable, exit 0
moved check-leftover-files — fail, exit 1 — measured at v1.0.0: pass, exit 0
moved check-no-such-member — no such gate — measured at v1.0.0: not measured: exit 2
review check-append-only-rows — notApplicable, exit 0 — measured at v1.0.0: notApplicable, exit 0, and no ledger here
  help: check-leftover-files: register it in scripts/gates.list and fix what it reports, or leave it off for a reason that is not its result
  help: check-no-such-member: no gate of this name exists any more, so delete its line from scripts/gates.list
unregistered-report: 1 holds, 2 moved, 1 review"

declare_in 'check-core-files' '# unregistered: check-text — measured at v1.0.0: fail, exit 1'
expect "a moved gate that is clean" 1 "moved check-text — notApplicable, exit 0 — measured at v1.0.0: fail, exit 1
  help: check-text: register it in scripts/gates.list, or replace its reason with the one that now holds
unregistered-report: 0 holds, 1 moved, 0 review"

declare_in 'check-core-files' '# unregistered: check-leftover-files — measured at v1.0.0: fail, exit 1'
expect "the reason rewritten" 0 "holds check-leftover-files — fail, exit 1 — measured at v1.0.0: fail, exit 1
unregistered-report: 1 holds, 0 moved, 0 review"

declare_in 'check-text'
expect "none declared" 0 "unregistered-report: scripts/gates.list declares no member unregistered"

# refused <label> <exit> <text> <command...>, run in the current directory
refused() {
    local label="$1" want="$2" text="$3" got rc
    shift 3
    got="$("$@" 2>&1)"; rc=$?
    [[ "$rc" -eq "$want" && "$got" == *"$text"* ]] || fail "$label" "exit $rc, expected $want naming '$text'" "$got"
}
cd "$repo" || exit 2
refused "an operand" 2 "unexpected operand 'check-text'" bash "$RUN" --unregistered-report check-text
rm scripts/gates.list
refused "no registry" 3 "cannot read the registry scripts/gates.list" bash "$RUN" --unregistered-report
cd "$scratch/outside" || exit 2
refused "outside a repository, the front end" 2 "not inside a git repository" bash "$RUN" --unregistered-report
refused "outside a repository, the binary" 3 "not inside a git repository" "$GATE_SDK_NATIVE_BIN" --unregistered-report

if [[ "$fails" -gt 0 ]]; then
    echo "unregistered-report.test: $fails failure(s)"
    exit 1
fi
echo "unregistered-report.test: clean (holds, moved and review in registry order at exit 1, a name that is no gate moved, a help line for each moved gate, a held reason at 0, no declaration at 0, an operand at 2, an absent registry at 3, no repository at 2 through the front end and 3 from the binary, and nothing written)"
exit 0
