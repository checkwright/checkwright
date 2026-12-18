#!/usr/bin/env bash
# spec: gate-sdk/SPEC.md §The exemption-width policy — the config-load arms no good/+bad/ pair can hold,
# since a refusal exits 2 for every gate of the kit: a wide consumer value under each policy, bound
# either way, a malformed permanent: reason under each policy, an unowned value under bound, and an unknown policy.
# Run by the --run-gate-tests arm (any <tests-dir>/*.test.sh; must exit 0).
set -uo pipefail
source "$(dirname "${BASH_SOURCE[0]}")/../../gate-sdk/lib/test-hermetic.sh"

DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"   # gate-sdk/
CHECKS="$DIR/checks"
SANDBOX="$(mktemp -d)"
trap 'rm -rf "$SANDBOX"' EXIT
mkdir -p "$SANDBOX/scripts"
printf '# TASK-QUEUE\n\n## New Features\n\n### live-one\n\nlive.\n\n## Done\n' > "$SANDBOX/TASK-QUEUE.md"

fails=0

expect() {  # expect <label> <want-rc> <substring> <got-rc> <output>
    if [[ "$4" -ne "$2" ]]; then
        echo "  FAIL [$1]: want exit $2, got $4 -- $5"; fails=$((fails + 1))
    elif ! grep -qF -- "$3" <<<"$5"; then
        echo "  FAIL [$1]: exit $2 but output lacks '$3': $5"; fails=$((fails + 1))
    fi
}

run() {  # run <policy> <element> -> sets rc/out
    printf 'CANON_KIT_MDREF_EXCLUDE[] = %s\n' "$2" > "$SANDBOX/canon.knobs"
    out="$(cd "$SANDBOX" && gate_env GATE_SDK_EXEMPTION_WIDTH="$1" CANON_KIT_KNOB_FILE="$SANDBOX/canon.knobs" \
           && gate_run check-gate-exemption-tasks "$CHECKS" "$SANDBOX/TASK-QUEUE.md" "$SANDBOX/scripts" 2>&1)"; rc=$?
}

# --- under file a wide value is refused at config load, naming the knob, the value and the fix
run file 'docs/*'
expect wide-under-file 2 'CANON_KIT_MDREF_EXCLUDE: `docs/*` is wider than one file under GATE_SDK_EXEMPTION_WIDTH=file' "$rc" "$out"
expect wide-names-task 2 'task:<slug>' "$rc" "$out"
expect wide-names-permanent 2 'permanent:<reason>' "$rc" "$out"

# --- the same value bound either way is admitted, the task: binding read live by the arm
run file 'docs/* task:live-one'
expect task-bound 0 "1 'task:' bound knob value(s)" "$rc" "$out"
run file 'docs/* permanent:immutable'
expect permanent-bound 0 'GATE-EXEMPTION-TASKS: clean' "$rc" "$out"

# --- a permanent: binding with an empty or malformed reason is refused under every policy
for policy in file bound off; do
    run "$policy" 'docs/* permanent:'
    expect "empty-reason-$policy" 2 'carries no one-word reason' "$rc" "$out"
    run "$policy" 'docs/* permanent:a,b'
    expect "malformed-reason-$policy" 2 'carries no one-word reason' "$rc" "$out"
done

# --- a binding-shaped word anywhere in the value head is a second binding, not part of the value,
# and is refused where the last word binds nothing
for policy in file bound off; do
    run "$policy" 'docs/a.md task:closed junk permanent:structural'
    expect "interior-binding-$policy" 2 'it carries two bindings' "$rc" "$out"
    run "$policy" 'docs/a.md task:closed junk'
    expect "interior-unbound-$policy" 2 'a binding-shaped word sits before its last word' "$rc" "$out"
done

# --- a path prune value names a directory, so under file it is wide until bound
mkdir -p "$SANDBOX/vendor/gate-sdk"
prune_run() {  # prune_run <value> -> sets rc/out
    out="$(cd "$SANDBOX" && gate_env GATE_SDK_EXEMPTION_WIDTH=file GATE_SDK_PRUNE_PATHS="$1" \
           && gate_run check-gate-exemption-tasks "$CHECKS" "$SANDBOX/TASK-QUEUE.md" "$SANDBOX/scripts" 2>&1)"; rc=$?
}
prune_run 'vendor/gate-sdk'
expect prune-path-unbound 2 'GATE_SDK_PRUNE_PATHS: `vendor/gate-sdk` is wider than one file' "$rc" "$out"
prune_run 'vendor/gate-sdk permanent:vendored'
expect prune-path-bound 0 'GATE-EXEMPTION-TASKS: clean' "$rc" "$out"

# --- under bound a value with no owner is refused whatever its width, the fix being the binding alone
for value in 'docs/a.md' 'docs/*'; do
    run bound "$value"
    expect "unowned $value" 2 "CANON_KIT_MDREF_EXCLUDE: \`$value\` names no owner under GATE_SDK_EXEMPTION_WIDTH=bound — bind it with task:<slug> or permanent:<reason> after it" "$rc" "$out"
    for binding in 'task:live-one' 'permanent:immutable'; do
        run bound "$value $binding"
        expect "owned $value $binding" 0 'GATE-EXEMPTION-TASKS: clean' "$rc" "$out"
    done
done
run file 'docs/a.md'
expect one-file-under-file 0 'GATE-EXEMPTION-TASKS: clean' "$rc" "$out"

# --- a row with a per-line valve offers it, and the value goes when the lines are marked
kit_run() {  # kit_run <kit knob-file variable> <knob line> -> sets rc/out
    printf '%s
' "$2" > "$SANDBOX/kit.knobs"
    out="$(cd "$SANDBOX" && gate_env GATE_SDK_EXEMPTION_WIDTH=bound "$1=$SANDBOX/kit.knobs" \
           && gate_run check-gate-exemption-tasks "$CHECKS" "$SANDBOX/TASK-QUEUE.md" "$SANDBOX/scripts" 2>&1)"; rc=$?
}
kit_run CANON_KIT_KNOB_FILE 'CANON_KIT_LINE_WIDTH_EXCLUDE[] = docs/a.md'
expect valve-offered 2 'or drop the value and mark each held line `line-width-exempt: <reason>`' "$rc" "$out"

# --- a kit default carried over is nobody's to bind, and an element added beside it is
kit_run SITE_KIT_KNOB_FILE 'SITE_KIT_EXEMPT_PATHS[] = */gate-tests/*'
expect default-unjudged 0 'GATE-EXEMPTION-TASKS: clean' "$rc" "$out"
kit_run SITE_KIT_KNOB_FILE 'SITE_KIT_EXEMPT_PATHS[] = */gate-tests/*
SITE_KIT_EXEMPT_PATHS[] = docs/a.md'
expect beside-a-default 2 'SITE_KIT_EXEMPT_PATHS: `docs/a.md` names no owner' "$rc" "$out"

# --- an unknown policy value is refused; under off the wide value passes
run wide 'docs/*'
expect unknown-value 2 "GATE_SDK_EXEMPTION_WIDTH must be off|file|bound (got 'wide')" "$rc" "$out"
run off 'docs/*'
expect wide-under-off 0 'GATE-EXEMPTION-TASKS: clean' "$rc" "$out"

if [[ "$fails" -gt 0 ]]; then
    echo "exemption-width.test.sh: $fails case(s) failed"
    exit 1
fi
echo "exemption-width.test.sh: clean (a wide value refused under file naming the fix, admitted bound by task: or permanent:, a malformed reason and a binding-shaped head word refused under every policy, a path prune value refused unbound and admitted bound under file, a value of any width refused unowned and admitted owned under bound with a kit default unjudged, an unknown policy value refused, and the wide value passing under off)"
exit 0
