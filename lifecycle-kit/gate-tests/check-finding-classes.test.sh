#!/usr/bin/env bash
# Behavioral test of check-finding-classes over sandbox repos — the cases the
# good/bad pair cannot hold at once: each grammar fault in each file, an
# untracked rule file, a task slug resolving nowhere, a task lookup command
# that answers, fails and is not asked, a class outside a
# configured set, the count restarting after a disposition dated on a
# finding's own date, the window anchored to the ledger's newest date, advise
# passing with the hold printed, an empty ledger knob inert, and a missing
# ledger refused.
#
# Run by the --run-gate-tests arm (any <tests-dir>/*.test.sh; must exit 0).
set -uo pipefail
source "$(dirname "${BASH_SOURCE[0]}")/../../gate-sdk/lib/test-hermetic.sh"

DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"   # lifecycle-kit/
SANDBOX="$(mktemp -d)"
trap 'rm -rf "$SANDBOX"' EXIT

LEDGER_HEADER='# contract: lifecycle-kit/SPEC.md §The finding-class ledger — <YYYY-MM-DD> TAB <class> TAB <location> [TAB <note>]'
RECORD_HEADER='# contract: lifecycle-kit/SPEC.md §The finding-class ledger — <YYYY-MM-DD> <class> rule <file>|task <slug>|discard <reason> — <note>'

fails=0
n=0

# $1=label $2=dir $3=want-rc $4=want-substring; the caller's environment carries the knobs
check_case() {
    local out rc
    n=$((n + 1))
    out="$(cd "$2" && gate_run check-finding-classes "$DIR/checks" 2>&1)"; rc=$?
    if [[ "$rc" -ne "$3" ]]; then
        echo "  FAIL [$1]: want exit $3, got $rc -- $out"; fails=$((fails + 1)); return
    fi
    if [[ -n "$4" ]] && ! grep -qF -- "$4" <<<"$out"; then
        echo "  FAIL [$1]: exit $rc OK but output lacks '$4':"; printf '    %s\n' "$out"
        fails=$((fails + 1))
    fi
}

# $1=dir $2=ledger body (lines after the header) $3=record body, or '-' for no record file
seed_repo() {
    mkdir -p "$1/.workflow" "$1/rules"
    git -C "$1" init -q
    printf '%s\n%s' "$LEDGER_HEADER" "$2" >"$1/ledger.tsv"
    if [[ "$3" != - ]]; then
        printf '%s\n%s' "$RECORD_HEADER" "$3" >"$1/.workflow/finding-dispositions.txt"
    fi
    printf '# A rule\n' >"$1/rules/held.md"
    printf '# Task Queue\n\n## New Features\n\n### live-task\n\nA live entry.\n\n## Done\n\n- done-task\n' >"$1/TASK-QUEUE.md"
    git -C "$1" add -A
    git -C "$1" -c user.email=t@t.invalid -c user.name=t commit -q -m base
}

THREE=$'2026-03-01\tx\ta.md\n2026-03-02\tx\tb.md\n2026-03-03\tx\tc.md\n'

export LIFECYCLE_KIT_FINDING_LEDGER_FILE=ledger.tsv
export LIFECYCLE_KIT_FINDING_MODE=block

# --- each grammar fault in the ledger ---
i=0
for fault in $'2026-03-01\tx' $'2026-02-30\tx\ta.md' $'2026-03-01\tBad\ta.md' $'2026-03-01\tx\t ' $'2026-03-01\tx\ta.md\t'; do
    i=$((i + 1))
    d="$SANDBOX/ledger-fault-$i"
    seed_repo "$d" "$fault"$'\n' -
    check_case "ledger-fault-$i" "$d" 1 "ledger.tsv:2: ["
done
d="$SANDBOX/ledger-no-header"
mkdir -p "$d"; git -C "$d" init -q
printf '2026-03-01\tx\ta.md\n' >"$d/ledger.tsv"
check_case "ledger-no-header" "$d" 1 "ledger.tsv:1: [header]"

# --- each grammar fault in the disposition record ---
i=0
for fault in '2026-03-03 x rule rules/held.md' '2026-03-03 x rule rules/held.md — ' '2026-02-30 x discard r — n' '2026-03-03 X discard r — n' '2026-03-03 x adopt r — n' '2026-03-03 x discard — n'; do
    i=$((i + 1))
    d="$SANDBOX/record-fault-$i"
    seed_repo "$d" "$THREE" "$fault"$'\n'
    check_case "record-fault-$i" "$d" 1 ".workflow/finding-dispositions.txt:2: ["
done
d="$SANDBOX/record-no-header"
seed_repo "$d" "$THREE" -
printf '2026-03-03 x discard r — n\n' >"$d/.workflow/finding-dispositions.txt"
check_case "record-no-header" "$d" 1 "finding-dispositions.txt:1: [header]"
d="$SANDBOX/ledger-wrong-citation"
seed_repo "$d" "$THREE" -
printf '%s\n%s' "${LEDGER_HEADER/lifecycle-kit\/SPEC.md/unrelated.md}" "$THREE" >"$d/ledger.tsv"
check_case "ledger-wrong-citation" "$d" 1 "ledger.tsv:1: [header] no '# contract:' header citing lifecycle-kit/SPEC.md §The finding-class ledger"
d="$SANDBOX/record-wrong-citation"
seed_repo "$d" "$THREE" -
printf '%s\n%s' "${RECORD_HEADER/lifecycle-kit\/SPEC.md/unrelated.md}" $'2026-03-03 x discard r — n\n' >"$d/.workflow/finding-dispositions.txt"
check_case "record-wrong-citation" "$d" 1 "finding-dispositions.txt:1: [header] the disposition record opens with $RECORD_HEADER"

# --- an untracked rule file, and a task slug resolving nowhere ---
d="$SANDBOX/untracked-rule"
seed_repo "$d" "$THREE" $'2026-03-03 x rule rules/new.md — the rule is not committed\n'
printf '# new\n' >"$d/rules/new.md"
check_case "untracked-rule" "$d" 1 "[rule] 'rules/new.md' is not a tracked file"
d="$SANDBOX/orphan-task"
seed_repo "$d" "$THREE" $'2026-03-03 x task gone-task — filed and lost\n'
check_case "orphan-task" "$d" 1 "[task] 'gone-task' names no live or done entry"
d="$SANDBOX/tasks-resolve"
seed_repo "$d" "$THREE" $'2026-03-02 x task live-task — filed\n2026-03-03 x task done-task — landed\n'
check_case "live-and-done-tasks-resolve" "$d" 0 "FINDING-CLASSES: clean (3 finding(s)"

# --- the task lookup command: a stub answering by its last argument, each spawn logged, no queue file ---
printf 'GATE_SDK_TASK_LOOKUP_CMD[] = %s\n' bash lookup.sh >"$SANDBOX/cmd.knobs"
printf 'GATE_SDK_TASK_LOOKUP_CMD[] = checkwright-no-such-lookup\n' >"$SANDBOX/absent.knobs"
# $1=label $2=slugs, one record each $3=want-rc $4=want-substring $5=knob file $6=want-spawns [$7=queue text]
lookup_case() {
    local d="$SANDBOX/lookup-$1" slug record='' got=0
    for slug in $2; do record+="2026-03-03 x task $slug — filed"$'\n'; done
    seed_repo "$d" "$THREE" "$record"
    rm -f "$d/TASK-QUEUE.md"
    [[ -z "${7:-}" ]] || printf '%b' "$7" >"$d/TASK-QUEUE.md"
    cat >"$d/lookup.sh" <<'EOF'
printf '%s\n' "$1" >>spawns.log
case "$1" in
    live-*) printf 'live once\n' ;;
    closed-*) printf 'closed reusable\r\n' ;;
    fail-*) printf 'live once\n'; exit 4 ;;
    slow-*) sleep 30 ;;
    none-*) : ;;
    *) printf 'unknown\n' ;;
esac
EOF
    GATE_SDK_KNOB_FILE="$SANDBOX/$5" GATE_SDK_TASK_LOOKUP_TIMEOUT=1 check_case "lookup-$1" "$d" "$3" "$4"
    [[ ! -f "$d/spawns.log" ]] || got="$(grep -c . "$d/spawns.log")"
    [[ "$got" -eq "$6" ]] || { echo "  FAIL [lookup-$1]: $got spawn(s), want $6"; fails=$((fails + 1)); }
    if [[ "$3" -eq 3 ]] && (cd "$d" && GATE_SDK_KNOB_FILE="$SANDBOX/$5" GATE_SDK_TASK_LOOKUP_TIMEOUT=1 \
        gate_run check-finding-classes "$DIR/checks" 2>&1) | grep -F '[task]' >/dev/null; then
        echo "  FAIL [lookup-$1]: a failed lookup printed a finding"; fails=$((fails + 1))
    fi
}
BY='GATE_SDK_TASK_LOOKUP_CMD (bash)'
lookup_case live "live-a" 0 "FINDING-CLASSES: clean" cmd.knobs 1
lookup_case closed "closed-a" 0 "FINDING-CLASSES: clean" cmd.knobs 1
lookup_case unknown "ghost-a" 1 "[task] 'ghost-a' names no live or done entry in $BY" cmd.knobs 1
lookup_case off-grammar "Ticket_7" 1 "the word is no task slug" cmd.knobs 0
lookup_case non-zero-exit "ghost-a fail-a" 3 "GATE_SDK_TASK_LOOKUP_CMD: the lookup of 'fail-a' exited 4" cmd.knobs 2
lookup_case timeout "ghost-a slow-a" 3 "outlived its 1-second bound (GATE_SDK_TASK_LOOKUP_TIMEOUT)" cmd.knobs 2
lookup_case prints-nothing "ghost-a none-a" 3 "not one line" cmd.knobs 2
lookup_case absent-program "ghost-a" 3 "GATE_SDK_TASK_LOOKUP_CMD: the lookup of 'ghost-a' could not run" absent.knobs 0
lookup_case over-the-queue-live "live-a" 0 "FINDING-CLASSES: clean" cmd.knobs 1 '## New Features\n\n### ghost-a\n'
lookup_case over-the-queue-unknown "ghost-a" 1 "[task] 'ghost-a'" cmd.knobs 1 '## New Features\n\n### ghost-a\n'
d="$SANDBOX/lookup-no-task"
seed_repo "$d" "$THREE" $'2026-03-03 x discard r — n\n'
GATE_SDK_KNOB_FILE="$SANDBOX/absent.knobs" check_case "no-task-record-spawns-nothing" "$d" 0 "FINDING-CLASSES: clean"
d="$SANDBOX/no-queue-no-command"
seed_repo "$d" "$THREE" $'2026-03-03 x task live-a — filed\n'
rm -f "$d/TASK-QUEUE.md"
check_case "no-queue-no-command" "$d" 2 "queue file (LIFECYCLE_KIT_QUEUE_FILE)"

# --- a class outside a configured set ---
d="$SANDBOX/closed-set"
seed_repo "$d" $'2026-03-01\ty\ta.md\n' -
printf 'LIFECYCLE_KIT_FINDING_CLASSES[] = x\n' >"$SANDBOX/closed.knobs"
LIFECYCLE_KIT_KNOB_FILE="$SANDBOX/closed.knobs" check_case "class-outside-set" "$d" 1 "'y' is not in LIFECYCLE_KIT_FINDING_CLASSES"

# --- a disposition covers a finding dated on its own day; the count restarts after it ---
d="$SANDBOX/restart"
seed_repo "$d" "$THREE"$'2026-03-04\tx\td.md\n' $'2026-03-02 x rule rules/held.md — covers the first two\n'
check_case "restart-below-threshold" "$d" 0 "0 class(es) held"
LIFECYCLE_KIT_FINDING_THRESHOLD=2 check_case "restart-counts-after" "$d" 1 "counts 2 finding(s) after the disposition of 2026-03-02"

# --- the window runs back from the ledger's newest date, never the clock ---
d="$SANDBOX/window"
seed_repo "$d" $'2020-01-01\tx\ta.md\n2020-01-20\tx\tb.md\n2020-01-21\tx\tc.md\n2020-02-01\ty\td.md\n' -
LIFECYCLE_KIT_FINDING_WINDOW_DAYS=31 check_case "window-holds-from-newest" "$d" 1 "window 31 days to 2020-02-01"
LIFECYCLE_KIT_FINDING_WINDOW_DAYS=12 check_case "window-drops-older" "$d" 0 "0 class(es) held"

# --- advise prints the hold and passes; block reds on it ---
d="$SANDBOX/advise"
seed_repo "$d" "$THREE" -
check_case "block-reds" "$d" 1 "[held] class 'x' counts 3 finding(s) with no disposition"
LIFECYCLE_KIT_FINDING_MODE=advise check_case "advise-passes" "$d" 0 "advisory: ledger.tsv: [held] class 'x'"
LIFECYCLE_KIT_FINDING_MODE=advise check_case "advise-clean-line" "$d" 0 "1 class(es) held, mode advise"
LIFECYCLE_KIT_FINDING_THRESHOLD=off check_case "threshold-off" "$d" 0 "0 class(es) held, mode block"
d="$SANDBOX/advise-grammar"
seed_repo "$d" $'2026-02-30\tx\ta.md\n' -
LIFECYCLE_KIT_FINDING_MODE=advise check_case "advise-grammar-reds" "$d" 1 "[date] '2026-02-30'"

# --- an empty ledger knob is inert; a set path naming nothing is refused ---
d="$SANDBOX/inert"
mkdir -p "$d"
LIFECYCLE_KIT_FINDING_LEDGER_FILE='' check_case "empty-knob-inert" "$d" 0 "not applicable: LIFECYCLE_KIT_FINDING_LEDGER_FILE is empty"
check_case "missing-ledger" "$d" 2 "finding-class ledger (LIFECYCLE_KIT_FINDING_LEDGER_FILE)"

if [[ "$fails" -gt 0 ]]; then
    echo "check-finding-classes.test.sh: $fails of $n case(s) failed"
    exit 1
fi
echo "check-finding-classes.test.sh: clean (every grammar fault in each file, a header citing another document on either file, an untracked rule, an orphan and two resolving task slugs, the task lookup command's answers with no queue file, its four failures at exit 3 with no finding and its decision over a queue, a closed class set, a disposition restarting its count from its own date, a window anchored to the ledger's newest date, block, advise and off, an empty knob inert and a missing ledger refused, $n cases)"
exit 0
