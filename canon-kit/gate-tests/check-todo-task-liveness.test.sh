#!/usr/bin/env bash
# spec: canon-kit/SPEC.md §check-todo-task-liveness — the absent-queue clean, with a marker on the
# surface, the wrong-kind refusal and the lookup command's cases: arms the pair cannot spell, since
# its good/ holds a queue and exit 2 has no pair spelling
#
# Run by the --run-gate-tests arm (any <tests-dir>/*.test.sh; must exit 0).
set -uo pipefail
source "$(dirname "${BASH_SOURCE[0]}")/../../gate-sdk/lib/test-hermetic.sh"

DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
SANDBOX="$(mktemp -d)"
trap 'rm -rf "$SANDBOX"' EXIT

fails=0

marked() {  # $@ = the slugs src.sh carries a marker for, one line each
    { printf '#!/usr/bin/env bash\n'; printf '# TODO(task: %s) a marker\n' "$@"; printf 'echo hi\n'; } >"$SANDBOX/src.sh"
}

check_case() {  # $1=label  $2=want-rc  $3=want-substring  $4=queue path  $5..=env assignments
    local label="$1" want="$2" sub="$3" queue="$4"; shift 4
    local out rc
    out="$(cd "$SANDBOX" && gate_env "$@" && gate_run check-todo-task-liveness "$DIR/checks" "$SANDBOX" "$queue" 2>&1)"
    rc=$?
    if [[ "$rc" -ne "$want" ]]; then
        echo "  FAIL [$label]: want exit $want, got $rc -- $out"; fails=$((fails + 1)); return
    fi
    if ! grep -qF -- "$sub" <<<"$out"; then
        echo "  FAIL [$label]: exit $rc OK but output lacks '$sub':"; printf '    %s\n' "$out"
        fails=$((fails + 1))
    fi
}

marked ghost-task
check_case "absent-queue-is-not-applicable" 0 "clean (not applicable: no queue file at" "$SANDBOX/TASK-QUEUE.md"

mkdir -p "$SANDBOX/dirqueue"
check_case "non-file-queue-fails-closed" 3 "not a file" "$SANDBOX/dirqueue"

# The lookup command answers by its last argument and logs each spawn; the slow arm sleeps far past
# its one-second bound, so the kill, not a race, decides the case.
cat >"$SANDBOX/lookup.sh" <<'EOF'
printf '%s\n' "$1" >>spawns.log
case "$1" in
    live-*) printf 'live once\n' ;;
    closed-*) printf 'closed once\r\n' ;;
    fail-*) printf 'live once\n'; exit 4 ;;
    two-*) printf 'live once\nlive once\n' ;;
    word-*) printf 'live\n' ;;
    slow-*) sleep 30 ;;
    *) printf 'unknown\n' ;;
esac
EOF
knobs() {  # $1 = knob file name, $2.. = its lines
    local f="$SANDBOX/$1"; shift
    printf '%s\n' "$@" >"$f"
}
knobs cmd.knobs 'CANON_KIT_TASK_LOOKUP_CMD[] = bash' 'CANON_KIT_TASK_LOOKUP_CMD[] = lookup.sh'
knobs slow.knobs 'CANON_KIT_TASK_LOOKUP_CMD[] = bash' 'CANON_KIT_TASK_LOOKUP_CMD[] = lookup.sh' 'CANON_KIT_TASK_LOOKUP_TIMEOUT = 1'
knobs empty.knobs 'CANON_KIT_TASK_LOOKUP_CMD[] =' 'CANON_KIT_TASK_LOOKUP_CMD[] ='
knobs zero.knobs 'CANON_KIT_TASK_LOOKUP_CMD[] = bash' 'CANON_KIT_TASK_LOOKUP_CMD[] = lookup.sh' 'CANON_KIT_TASK_LOOKUP_TIMEOUT = 0'
CMD="CANON_KIT_KNOB_FILE=$SANDBOX/cmd.knobs"
NOQ="$SANDBOX/TASK-QUEUE.md"

marked live-a
check_case "lookup-live-passes-with-no-queue" 0 "through CANON_KIT_TASK_LOOKUP_CMD (bash)" "$NOQ" "$CMD"
marked closed-a
check_case "lookup-closed-is-stale-naming-the-class" 1 "task 'closed-a' is closed (once)" "$NOQ" "$CMD"
marked ghost-a
check_case "lookup-unknown-is-unresolved" 1 "no live task 'ghost-a' in CANON_KIT_TASK_LOOKUP_CMD" "$NOQ" "$CMD"

rm -f "$SANDBOX/spawns.log"
marked live-b live-b
check_case "lookup-one-slug-two-markers" 0 "clean" "$NOQ" "$CMD"
if [[ "$(grep -c . "$SANDBOX/spawns.log" 2>/dev/null)" != 1 ]]; then
    echo "  FAIL [lookup-spawns-once-per-slug]: $(grep -c . "$SANDBOX/spawns.log" 2>/dev/null) spawn(s) logged"
    fails=$((fails + 1))
fi

marked fail-a
check_case "lookup-non-zero-exit" 3 "the lookup of 'fail-a' exited 4" "$NOQ" "$CMD"
marked two-a
check_case "lookup-two-lines" 3 "not one line" "$NOQ" "$CMD"
marked word-a
check_case "lookup-one-word-live" 3 "not one line" "$NOQ" "$CMD"
marked slow-a
check_case "lookup-timeout" 3 "outlived its 1-second bound" "$NOQ" "CANON_KIT_KNOB_FILE=$SANDBOX/slow.knobs"

marked live-a
check_case "all-empty-argv-is-the-queue-source" 0 "clean (not applicable: no queue file at" "$NOQ" "CANON_KIT_KNOB_FILE=$SANDBOX/empty.knobs"
check_case "zero-timeout-refuses" 2 "CANON_KIT_TASK_LOOKUP_TIMEOUT must be a positive integer" "$NOQ" "CANON_KIT_KNOB_FILE=$SANDBOX/zero.knobs"

if [[ "$fails" -gt 0 ]]; then
    echo "check-todo-task-liveness.test.sh: $fails case(s) failed"
    exit 1
fi
echo "check-todo-task-liveness.test.sh: clean (absent queue not applicable; non-file queue refuses; the lookup command's live, closed, unknown, once-per-slug, no-queue, failure, timeout, empty-argv and bound-refusal arms)"
exit 0
