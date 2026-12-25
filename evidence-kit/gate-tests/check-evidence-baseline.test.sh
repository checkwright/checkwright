#!/usr/bin/env bash
# Behavioral test of check-evidence-baseline — the slug-liveness and
# scenario-coverage branches the one good/bad pair (grammar) cannot hold: a Done
# slug is stale-red under the configured finished section, an unknown slug is red, a permanent marker is accepted, a
# configured scenario glob asserts manifest↔disk set equality both ways, a row whose
# suite left a non-empty roster is red, and the
# flip assertion judges reproduces-at against a scratch repository's iteration start, and the
# task lookup command answers, fails and is not asked. A designated project, a second
# repository, is read here for check-test-control beside it, the other baseline reader.
#
# Run by the --run-gate-tests arm (any <tests-dir>/*.test.sh; must exit 0).
set -uo pipefail
source "$(dirname "${BASH_SOURCE[0]}")/../../gate-sdk/lib/test-hermetic.sh"

DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"   # evidence-kit/

fails=0
tmp="$(mktemp -d)"
trap 'rm -rf "$tmp"' EXIT

# case <name> <baseline-body> <queue-body> <want-exit> <expect-substring>
case_run() {
    local name="$1" base="$2" queue="$3" want="$4" expect="$5" out rc
    printf '# fixture\n%b' "$base" >"$tmp/base.txt"
    printf '%b' "$queue" >"$tmp/queue.md"
    out="$(gate_run check-evidence-baseline "$DIR/checks" "$tmp/base.txt" "$tmp/queue.md" "$tmp/no-state.txt" 2>&1)"; rc=$?
    if [[ "$rc" -ne "$want" ]]; then
        echo "  FAIL: $name expected exit $want, got $rc: $out"; fails=$((fails + 1)); return
    fi
    if ! grep -qF -- "$expect" <<<"$out"; then
        echo "  FAIL: $name exit OK but output lacks '$expect': $out"; fails=$((fails + 1))
    fi
}

# A — a fail slug that resolves to a live task is CLEAN.
case_run "live-slug-clean" \
    'u a fail live-one\n' '## New Features\n### live-one\n' \
    0 "clean"

# B — a fail slug that is a Done task is stale-red.
case_run "done-slug-stale" \
    'u a fail gone-task\n' '## Done\n- gone-task\n' \
    1 "is a task under '## Done'"

# B2 — the finished section is EVIDENCE_KIT_DONE_SECTION: a renamed one is stale-red, and a
#      section merely named Done is live.
_done_cfg() {
    local d="$tmp/done"; mkdir -p "$d/scripts"
    printf 'EVIDENCE_KIT_DONE_SECTION = Shipped\n' >"$d/scripts/evidence-config.knobs"
    printf '# fixture\nu a fail gone-task\nu b fail kept-task\n' >"$d/base.txt"
    printf '## Done\n- kept-task\n## Shipped\n- gone-task\n' >"$d/queue.md"
    ( cd "$d" && unset EVIDENCE_KIT_KNOB_FILE \
        && gate_env GATE_SDK_GATES_DIR=scripts \
        && gate_run check-evidence-baseline "$DIR/checks" base.txt queue.md 2>&1 )
}
out="$(_done_cfg)"
if ! grep -qF "'gone-task' is a task under '## Shipped'" <<<"$out" || grep -qF "kept-task" <<<"$out"; then
    echo "  FAIL: done-section knob not honoured: $out"; fails=$((fails + 1))
fi

# C — a fail slug that resolves nowhere is red.
case_run "unknown-slug" \
    'u a fail nowhere\n' '## New Features\n### other\n' \
    1 "resolves to no live task"

# D — a 'pass' line carrying a slug is red (a pass takes no blocking slug).
case_run "pass-with-slug" \
    'u a pass stray\n' '## New Features\n### stray\n' \
    1 "takes no blocking slug"

# E — a permanent marker satisfies liveness without a queue task.
_perm_cfg() {
    local d="$tmp/perm"; mkdir -p "$d/scripts"
    printf 'EVIDENCE_KIT_PERMANENT_SLUGS[] = forever\n' >"$d/scripts/evidence-config.knobs"
    printf '# fixture\nu a ignore forever\n' >"$d/base.txt"
    printf '## New Features\n### unrelated\n' >"$d/queue.md"
    ( cd "$d" && unset EVIDENCE_KIT_KNOB_FILE \
        && gate_env GATE_SDK_GATES_DIR=scripts \
        && gate_run check-evidence-baseline "$DIR/checks" base.txt queue.md 2>&1 )
}
if ! out="$(_perm_cfg)" || ! grep -qF "clean" <<<"$out"; then
    echo "  FAIL: permanent-marker not accepted: $out"; fails=$((fails + 1))
fi

# F — a configured scenario glob asserts manifest↔disk equality; an on-disk
#     scenario with no baseline line is red.
_cov_cfg() {
    local d="$tmp/cov"; mkdir -p "$d/scripts" "$d/scen"
    printf 'EVIDENCE_KIT_SCENARIO_GLOBS[sx] = scen/*.txt\n' >"$d/scripts/evidence-config.knobs"
    : >"$d/scen/a.txt"; : >"$d/scen/b.txt"
    printf '# fixture\nsx a.txt pass\n' >"$d/base.txt"
    ( cd "$d" && unset EVIDENCE_KIT_KNOB_FILE \
        && gate_env GATE_SDK_GATES_DIR=scripts \
        && gate_run check-evidence-baseline "$DIR/checks" base.txt 2>&1 )
}
if out="$(_cov_cfg)"; then
    echo "  FAIL: coverage gap (extra on-disk scenario) did not redden: $out"; fails=$((fails + 1))
elif ! grep -qF "no baseline line" <<<"$out"; then
    echo "  FAIL: coverage gap wrong finding: $out"; fails=$((fails + 1))
fi

# G — a consumer configuring NO suites disarms the suite-coverage arm, both
#     directions, at a declared early-out: the row below names no configured suite.
_nosuites_cfg() {
    local d="$tmp/nosuites"; mkdir -p "$d/scripts"
    printf 'EVIDENCE_KIT_SUITES =\n' >"$d/scripts/evidence-config.knobs"
    printf '# fixture\nu a pass\n' >"$d/base.txt"
    ( cd "$d" && unset EVIDENCE_KIT_KNOB_FILE \
        && gate_env GATE_SDK_GATES_DIR=scripts \
        && gate_run check-evidence-baseline "$DIR/checks" base.txt 2>&1 )
}
if ! out="$(_nosuites_cfg)" || ! grep -qF "0 configured suite(s)" <<<"$out"; then
    echo "  FAIL: an empty suite roster did not disarm cleanly at the declared early-out: $out"; fails=$((fails + 1))
fi

# G2 — a suite dropped from a non-empty roster leaves its row naming no configured
#      suite, which is red alone, with every configured suite still covered.
_dropped_cfg() {
    local d="$tmp/dropped"; mkdir -p "$d/scripts"
    printf 'EVIDENCE_KIT_SUITES[] = gates\n' >"$d/scripts/evidence-config.knobs"
    printf '# fixture\ngates gates pass\ngone gone pass\n' >"$d/base.txt"
    ( cd "$d" && unset EVIDENCE_KIT_KNOB_FILE \
        && gate_env GATE_SDK_GATES_DIR=scripts \
        && gate_run check-evidence-baseline "$DIR/checks" base.txt 2>&1 )
}
out="$(_dropped_cfg)"; rc=$?
if [[ "$rc" -ne 1 ]]; then
    echo "  FAIL: a row whose suite left the roster exited $rc, want 1: $out"; fails=$((fails + 1))
elif ! grep -qF "suite 'gone', which is not a configured suite" <<<"$out" || grep -qF "carries no baseline row" <<<"$out"; then
    echo "  FAIL: the dropped-suite case reddened on the wrong finding: $out"; fails=$((fails + 1))
fi

# H — a suite roster the knob file cannot resolve is exit 2, never a clean run.
_unresolvable() {
    local d="$tmp/unres"; mkdir -p "$d/scripts"
    printf 'EVIDENCE_KIT_SUITES = gates\n' >"$d/scripts/evidence-config.knobs"
    printf '# fixture\ngates gates pass\n' >"$d/base.txt"
    ( cd "$d" && unset EVIDENCE_KIT_KNOB_FILE \
        && gate_env GATE_SDK_GATES_DIR=scripts \
        && gate_run check-evidence-baseline "$DIR/checks" base.txt 2>&1 )
}
out="$(_unresolvable)"; rc=$?
if [[ "$rc" -ne 2 ]]; then
    echo "  FAIL: an unresolvable suite roster exited $rc, want 2 (fail-closed): $out"; fails=$((fails + 1))
elif ! grep -qF "EVIDENCE_KIT_SUITES is declared indexed" <<<"$out"; then
    echo "  FAIL: the fail-closed refusal did not name the knob it could not resolve: $out"; fails=$((fails + 1))
fi

# I — the flip assertion, in a scratch repository whose iteration started at $start with
#     both rows passing; $inside is a commit the iteration made after that.
flip="$tmp/flip"; mkdir -p "$flip/scripts"
_git() { git -C "$flip" -c user.name=t -c user.email=t@t -c core.hooksPath=/dev/null "$@"; }
_git init -q .
printf '# fixture\nu a pass\nu b pass\n' >"$flip/base.txt"
_git add base.txt && _git commit -qm start
start="$(_git rev-parse HEAD)"
_git commit -qm inside --allow-empty
inside="$(_git rev-parse HEAD)"
printf '# state\n---\nit scope sid 2026-01-01 %s\n' "$start" >"$flip/state.txt"
printf '## New Features\n### live\n' >"$flip/queue.md"

# flip_case <name> <baseline-file> <baseline-body> <state> <want-exit> <expect-substring>
flip_case() {
    local name="$1" file="$2" body="$3" state="$4" want="$5" expect="$6" out rc
    printf '# fixture\n%b' "$body" >"$flip/$file"
    out="$( cd "$flip" && gate_run check-evidence-baseline "$DIR/checks" "$file" queue.md "$state" 2>&1 )"; rc=$?
    if [[ "$rc" -ne "$want" ]]; then
        echo "  FAIL: $name expected exit $want, got $rc: $out"; fails=$((fails + 1)); return
    fi
    if ! grep -qF -- "$expect" <<<"$out"; then
        echo "  FAIL: $name exit OK but output lacks '$expect': $out"; fails=$((fails + 1))
    fi
}

flip_case "flip-untokened" base.txt 'u a fail live\nu b pass\n' state.txt \
    1 "passed at the iteration start $start and is now fail"
flip_case "flip-at-start" base.txt "u a fail live reproduces-at=${start:0:12}\nu b pass\n" state.txt \
    0 "flip causation judged against the iteration start $start"
flip_case "flip-inside" base.txt "u a ignore live reproduces-at=$inside\nu b pass\n" state.txt \
    1 "names a commit inside the iteration"
flip_case "token-unresolvable" base.txt 'u a pass\nu b fail live reproduces-at=deadbeef00\n' state.txt \
    1 "resolves to no commit"
flip_case "token-on-pass" base.txt "u a pass live reproduces-at=$start\nu b pass\n" state.txt \
    1 "takes no reproduces-at token"
flip_case "token-malformed" base.txt 'u a fail live reproduces-at=XYZ\nu b pass\n' state.txt \
    1 "the only fifth field is reproduces-at=<rev>"
flip_case "new-scenario-not-a-flip" base.txt 'u a pass\nu b pass\nu c fail live\n' state.txt \
    0 "judged against the iteration start"
flip_case "prior-path-absent" later.txt 'u a fail live\nu b pass\n' state.txt \
    0 "judged against the iteration start"
flip_case "no-iteration-start" base.txt 'u a fail live\nu b pass\n' no-state.txt \
    0 "flip causation off: no iteration-start commit"

# J — the state file resolves through EVIDENCE_KIT_STATE_FILE when no third positional is given.
printf 'EVIDENCE_KIT_STATE_FILE = state.txt\n' >"$flip/scripts/evidence-config.knobs"
printf '# fixture\nu a fail live\nu b pass\n' >"$flip/base.txt"
out="$( cd "$flip" && unset EVIDENCE_KIT_KNOB_FILE && gate_env GATE_SDK_GATES_DIR=scripts \
    && gate_run check-evidence-baseline "$DIR/checks" base.txt queue.md 2>&1 )"; rc=$?
if [[ "$rc" -ne 1 ]] || ! grep -qF "passed at the iteration start" <<<"$out"; then
    echo "  FAIL: the knob-resolved state file did not arm the flip assertion (exit $rc): $out"; fails=$((fails + 1))
fi

# K — a scenario glob's `**` reaches a scenario under gate-tests/, a prune-set member,
#     so the set-equality arm reds on a scenario there that no baseline line names.
_prune_cfg() {
    local d="$tmp/prunereach"; mkdir -p "$d/scripts" "$d/kit/gate-tests"
    printf 'EVIDENCE_KIT_SCENARIO_GLOBS[sx] = **/*.test.sh\n' >"$d/scripts/evidence-config.knobs"
    : >"$d/kit/gate-tests/a.test.sh"; : >"$d/kit/gate-tests/b.test.sh"
    printf '# fixture\nsx a.test.sh pass\n' >"$d/base.txt"
    ( cd "$d" && unset EVIDENCE_KIT_KNOB_FILE \
        && gate_env GATE_SDK_GATES_DIR=scripts \
        && gate_run check-evidence-baseline "$DIR/checks" base.txt 2>&1 )
}
if out="$(_prune_cfg)"; then
    echo "  FAIL: a scenario under gate-tests/ was not reached by the scenario glob: $out"; fails=$((fails + 1))
elif ! grep -qF "b.test.sh" <<<"$out"; then
    echo "  FAIL: the unreached-scenario case reddened on the wrong finding: $out"; fails=$((fails + 1))
fi

# L — the task lookup command: a stub answering by its last argument, with no queue file, and
#     each spawn logged.
lk="$tmp/lookup"; mkdir -p "$lk"
cat >"$lk/lookup.sh" <<'EOF'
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
printf 'GATE_SDK_TASK_LOOKUP_CMD[] = %s\n' bash lookup.sh >"$lk/cmd.knobs"
printf 'GATE_SDK_TASK_LOOKUP_CMD[] = checkwright-no-such-lookup\n' >"$lk/absent.knobs"
printf 'EVIDENCE_KIT_PERMANENT_SLUGS[] = forever\n' >"$lk/evidence.knobs"

# lookup_case <name> <knob-file> <want-exit> <want-spawns> <expect-substring> <baseline-body>
lookup_case() {
    local name="$1" knobs="$2" want="$3" spawns="$4" expect="$5" out rc got=0
    printf '# fixture\n%b' "$6" >"$lk/base.txt"
    rm -f "$lk/spawns.log"
    out="$( cd "$lk" && gate_env GATE_SDK_KNOB_FILE="$lk/$knobs" EVIDENCE_KIT_KNOB_FILE="$lk/evidence.knobs" GATE_SDK_TASK_LOOKUP_TIMEOUT=1 \
        && gate_run check-evidence-baseline "$DIR/checks" base.txt queue.md no-state.txt 2>&1 )"; rc=$?
    if [[ "$rc" -ne "$want" ]] || ! grep -qF -- "$expect" <<<"$out"; then
        echo "  FAIL: $name wanted exit $want with '$expect', got $rc: $out"; fails=$((fails + 1))
    fi
    if [[ "$want" -eq 3 ]] && grep -qF 'blocking slug' <<<"$out"; then
        echo "  FAIL: $name printed a finding beside a failed lookup: $out"; fails=$((fails + 1))
    fi
    [[ ! -f "$lk/spawns.log" ]] || got="$(grep -c . "$lk/spawns.log")"
    [[ "$got" -eq "$spawns" ]] || { echo "  FAIL: $name spawned $got lookup(s), want $spawns"; fails=$((fails + 1)); }
}
BY='GATE_SDK_TASK_LOOKUP_CMD (bash)'
lookup_case "lookup-live" cmd.knobs 0 1 "clean" 'u a fail live-a\nu b ignore live-a\n'
lookup_case "lookup-closed-is-stale" cmd.knobs 1 1 "blocking slug 'closed-a' is a closed task by $BY — stale" 'u a fail closed-a\n'
lookup_case "lookup-unknown" cmd.knobs 1 1 "blocking slug 'ghost-a' resolves to no live task in $BY" 'u a fail ghost-a\n'
lookup_case "lookup-off-grammar-unspawned" cmd.knobs 1 0 "the word is no task slug" 'u a fail Ticket_7\n'
lookup_case "lookup-permanent-unspawned" cmd.knobs 0 0 "clean" 'u a fail forever\n'
lookup_case "lookup-non-zero-exit" cmd.knobs 3 2 "GATE_SDK_TASK_LOOKUP_CMD: the lookup of 'fail-a' exited 4" 'u a fail closed-a\nu b fail fail-a\n'
lookup_case "lookup-timeout" cmd.knobs 3 2 "outlived its 1-second bound (GATE_SDK_TASK_LOOKUP_TIMEOUT)" 'u a fail closed-a\nu b fail slow-a\n'
lookup_case "lookup-prints-nothing" cmd.knobs 3 2 "not one line" 'u a fail closed-a\nu b fail none-a\n'
lookup_case "lookup-absent-program" absent.knobs 3 0 "GATE_SDK_TASK_LOOKUP_CMD: the lookup of 'closed-a' could not run" 'u a fail closed-a\n'
lookup_case "lookup-no-slug-unspawned" absent.knobs 0 0 "clean" 'u a pass\n'
printf '## New Features\n### closed-a\n## Done\n- live-a\n' >"$lk/queue.md"
lookup_case "lookup-over-the-queue-live" cmd.knobs 0 1 "clean" 'u a fail live-a\n'
lookup_case "lookup-over-the-queue-closed" cmd.knobs 1 1 "is a closed task by $BY" 'u a fail closed-a\n'

# A designated project's baseline and state file are read through the repository holding them, wherever it
# stands: the iteration start is a commit of that repository, and the baseline at it is that commit's.
work='' project=''
for shape in sibling nested-project nested-worktree submodule-project nested-subject submodule-subject linked-worktree; do
    gate_pair "$tmp/pair" "$shape"
    mkdir -p "$project/.workflow"
    printf '# fixture\nunit t_a pass\n' >"$project/.workflow/validate-baseline.txt"
    printf '## New Features\n\n### live-a\n\nbody.\n\n## Done\n' >"$project/TASK-QUEUE.md"
    gate_pair_commit "$project"; start="$(git -C "$project" rev-parse HEAD)"
    printf '# state\n---\nit scope sid 2026-01-01 %s\n' "$start" >"$project/.workflow/WORKFLOW-STATE.txt"
    printf '# fixture\nunit t_a fail live-a\n' >"$project/.workflow/validate-baseline.txt"
    out="$( cd "$work" && gate_env GATE_SDK_PROJECT="$project" && gate_run check-evidence-baseline "$DIR/checks" 2>&1 )"; rc=$?
    if [[ "$rc" -ne 1 ]] || ! grep -qF "unit t_a passed at the iteration start $start and is now fail" <<<"$out"; then
        echo "  FAIL: holder-baseline $shape wanted the flip at the holder's own start, got $rc: $out"; fails=$((fails + 1))
    fi
    printf 'EVIDENCE_KIT_SUITES[] = unit\nEVIDENCE_KIT_CONTROLS[] = other\nEVIDENCE_KIT_CONTROL_other = unit t_other X=1\n' >"$tmp/control.knobs"
    printf '# fixture\nunit t_a pass\nunit t_new pass\n' >"$project/.workflow/validate-baseline.txt"
    out="$( cd "$work" && gate_env GATE_SDK_PROJECT="$project" EVIDENCE_KIT_KNOB_FILE="$tmp/control.knobs" \
        && gate_run check-test-control "$DIR/checks" 2>&1 )"; rc=$?
    if [[ "$rc" -ne 1 ]] || ! grep -qF "'unit t_new' (baselined pass since the iteration start $start)" <<<"$out" \
        || grep -qF "'unit t_a'" <<<"$out"; then
        echo "  FAIL: holder-control $shape wanted the one new test since the holder's own start, got $rc: $out"; fails=$((fails + 1))
    fi
done
# A nested project git cannot read refuses, where the subject's own repository would answer for it.
gate_pair "$tmp/pair" nested-project
mkdir -p "$project/.workflow"
printf '# fixture\nunit t_a pass\n' >"$project/.workflow/validate-baseline.txt"
printf '## Done\n' >"$project/TASK-QUEUE.md"
printf '# state\n---\nit scope sid 2026-01-01 %s\n' "$(git -C "$work" rev-parse HEAD)" >"$project/.workflow/WORKFLOW-STATE.txt"
rm -rf "$project/.git"; printf 'gitdir: %s/absent\n' "$tmp" >"$project/.git"
for gate in check-evidence-baseline check-test-control; do
    out="$( cd "$work" && gate_env GATE_SDK_PROJECT="$project" EVIDENCE_KIT_KNOB_FILE="$tmp/control.knobs" \
        && gate_run "$gate" "$DIR/checks" 2>&1 )"; rc=$?
    if [[ "$rc" -ne 3 ]] || ! grep -qF 'marks a repository' <<<"$out"; then
        echo "  FAIL: holder-unreadable $gate wanted exit 3 naming the repository, got $rc: $out"; fails=$((fails + 1))
    fi
done

if [[ "$fails" -gt 0 ]]; then
    echo "check-evidence-baseline.test: $fails assertion(s) failed"
    exit 1
fi
echo "check-evidence-baseline.test: ok (done-stale + unknown + pass-with-slug + coverage-gap rejected; live-slug + permanent-marker accepted; no-suites disarms, a dropped suite's row rejected, unresolvable suites fail closed; a scenario under a pruned directory reached; flip assertion over positional and knob state; the task lookup command's live, closed, unknown and off-grammar answers with no queue file, its four failures at exit 3 with no finding, a permanent marker never looked up, and the command deciding over a queue; a designated project's iteration start and baseline read in the repository holding it, a sibling, nested, submodule or linked-worktree one)"
exit 0
