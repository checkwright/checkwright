#!/usr/bin/env bash
# Behavioral test of the config-driven paths the one-pair good/bad harness
# cannot hold with stock defaults. The deprecation-marker roster ships empty,
# so the default path is a clean skip — a fixture can never trip it, and only
# a config that names a marker vocabulary exercises resolution at all. The
# good/bad pair covers bound-live (clean) and a bad file carrying all three
# failure classes at once (stale done slug, absent slug, unbound marker); this
# unit pins the paths that pair cannot: the empty-roster clean skip, that each
# failure class is reported under its own heading with the right slug, and that
# an absent queue is not applicable while a non-file queue path is fail-closed.
#
# Run by the --run-gate-tests arm (any <tests-dir>/*.test.sh; must exit 0).
set -uo pipefail
source "$(dirname "${BASH_SOURCE[0]}")/../../gate-sdk/lib/test-hermetic.sh"

DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"   # canon-kit/
SANDBOX="$(mktemp -d)"
trap 'rm -rf "$SANDBOX"' EXIT

fails=0

cat >"$SANDBOX/TASK-QUEUE.md" <<'EOF'
# TASK-QUEUE.md — sandbox

## Iteration: fixture

---

## New Features

### live-teardown

a live decommission task.

## Technical Debt

## Deferred

## Done

- done-teardown

## Lessons Learned
EOF

cat >"$SANDBOX/src.sh" <<'EOF'
#!/usr/bin/env bash
# @deprecated task: live-teardown bound to a live task — resolves
# @deprecated task: done-teardown bound to a finished task — stale
# @deprecated task: ghost-teardown bound to a slug the queue never had
# @deprecated carrying no decommission binding at all
echo hi
EOF

cat >"$SANDBOX/cfg.knobs" <<'EOF'
CANON_KIT_DEPRECATION_MARKERS[] = @deprecated
CANON_KIT_COMMENT_SURFACE[] = *.sh
EOF

check_case() {  # $1=label  $2=want-rc  $3=want-substring  $4..=env assignments
    local label="$1" want="$2" sub="$3"; shift 3
    local out rc
    # spec: gate-sdk/SPEC.md §run-gate-tests — the gate is named, never spelled as a script
    #   path: gate_run resolves whichever substrate declares it, under this case's own env
    out="$(cd "$SANDBOX" && gate_env "$@" && gate_run check-deprecation-task "$DIR/checks" 2>&1)"; rc=$?
    if [[ "$rc" -ne "$want" ]]; then
        echo "  FAIL [$label]: want exit $want, got $rc -- $out"; fails=$((fails + 1)); return
    fi
    if [[ -n "$sub" ]] && ! grep -qF -- "$sub" <<<"$out"; then
        echo "  FAIL [$label]: exit $rc OK but output lacks '$sub':"; printf '    %s\n' "$out"
        fails=$((fails + 1))
    fi
}

# Empty roster (stock default): the gate clean-skips — the marker vocabulary is
# consumer config, so a repo that sets none is never reddened by this gate.
check_case "empty-roster-skip" 0 "no CANON_KIT_DEPRECATION_MARKERS configured"

# Configured roster: the live-bound marker resolves while all three failure
# classes trip, each named with its offending slug.
check_case "stale-done-slug"  1 "task: done-teardown is done"       CANON_KIT_KNOB_FILE="$SANDBOX/cfg.knobs"
check_case "absent-slug"      1 "no live task 'ghost-teardown'"     CANON_KIT_KNOB_FILE="$SANDBOX/cfg.knobs"
check_case "unbound-marker"   1 "no 'task: <slug>' binding"         CANON_KIT_KNOB_FILE="$SANDBOX/cfg.knobs"

# The live-bound marker never appears in the findings — a resolved slug is clean.
out="$(cd "$SANDBOX" && gate_env CANON_KIT_KNOB_FILE="$SANDBOX/cfg.knobs" && gate_run check-deprecation-task "$DIR/checks" 2>&1)"
if grep -qF -- "live-teardown" <<<"$out"; then
    echo "  FAIL [live-bound-clean]: a resolved marker was flagged:"; printf '    %s\n' "$out"
    fails=$((fails + 1))
fi

# An absent queue is an absent subject: not applicable even with markers on the surface.
check_case "queue-absent-not-applicable" 0 "clean (not applicable: no queue file at" \
    CANON_KIT_KNOB_FILE="$SANDBOX/cfg.knobs" CANON_KIT_QUEUE_FILE="$SANDBOX/nope.md"

# A queue path naming anything but a file is a fail-closed harness error (exit 3).
mkdir -p "$SANDBOX/dirqueue"
check_case "queue-non-file-fail-closed" 3 "not a file" \
    CANON_KIT_KNOB_FILE="$SANDBOX/cfg.knobs" CANON_KIT_QUEUE_FILE="$SANDBOX/dirqueue"

# Under the lookup command a closed answer is stale, the finding naming the class it answered.
printf '%s\n' 'case "$1" in done-*) echo "closed reusable" ;; *) echo "live once" ;; esac' >"$SANDBOX/lookup.sh"
{ cat "$SANDBOX/cfg.knobs"; printf '%s\n' 'CANON_KIT_TASK_LOOKUP_CMD[] = bash' 'CANON_KIT_TASK_LOOKUP_CMD[] = lookup.sh'; } >"$SANDBOX/cmd.knobs"
check_case "lookup-closed-reusable-stale" 1 "task: done-teardown is closed (reusable)" CANON_KIT_KNOB_FILE="$SANDBOX/cmd.knobs"

if [[ "$fails" -gt 0 ]]; then
    echo "check-deprecation-task.test.sh: $fails case(s) failed"
    exit 1
fi
echo "check-deprecation-task.test.sh: clean (empty-roster skip + stale/absent/unbound classes + live-bound clean + absent-queue not-applicable + non-file-queue fail-closed + lookup closed-reusable stale)"
exit 0
