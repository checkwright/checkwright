#!/usr/bin/env bash
# spec: evidence-kit/SPEC.md §bin/run-validate.sh — *Suites side by side*: at either knob's default the run and its output are the serial run's; with both set, named neighbours overlap up to the count, everything else runs alone, the lines keep roster order, a pooled suite's tree is read at both ends, and an error that ends the run waits for what runs.
#
# Run by the --run-gate-tests arm (any <tests-dir>/*.test.sh; must exit 0).
set -uo pipefail
source "$(dirname "${BASH_SOURCE[0]}")/../../gate-sdk/lib/test-hermetic.sh"

DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"   # evidence-kit/
FE="$(cd "$DIR/../gate-sdk/bin" && pwd)/run-gates.sh"

fails=0
tmp="$(mktemp -d)"
trap 'rm -rf "$tmp"' EXIT
bad() { echo "  FAIL: $1"; fails=$((fails + 1)); }

# mk_tree <dir> <suites> <knob-line>... — one script serves every suite. It marks its start and end
# under .tmp, runs the case's plan for it in between, and prints one scenario with the plan's status
mk_tree() {
    local d="$1" suites="$2" s; shift 2
    rm -rf "$d"; mkdir -p "$d/.workflow" "$d/scripts" "$d/.tmp"
    printf '# contract: evidence-manifest v2\n' >"$d/.workflow/validate-evidence.txt"
    printf '# baseline\n' >"$d/.workflow/validate-baseline.txt"
    printf 'base\n' >"$d/src.txt"
    cat >"$d/scripts/suite.sh" <<'SUITE'
#!/usr/bin/env bash
n="$1" status=pass
echo "start $n" >>.tmp/order
: >".tmp/up.$n"
# held <file> [<n>] — wait for a file another suite writes, at most <n> twentieths of a second; the
# default is a minute, so a loaded host slows a wait that is met and never fails it
held() { local i; for ((i = 0; i < ${2:-1200}; i++)); do [[ -e "$1" ]] && return 0; sleep 0.05; done; return 1; }
[[ -f "scripts/$n.plan" ]] && source "scripts/$n.plan"
echo "end $n" >>.tmp/order
: >".tmp/down.$n"
[[ -z "$status" ]] || printf 'one %s time=0.1\n' "$status"
[[ "$status" != fail ]]
SUITE
    printf '#!/usr/bin/env bash\nwhile read -r line; do printf "%%s\\n" "$line"; done <"$1"\n' >"$d/scripts/parse.sh"
    {
        printf '%s\n' "EVIDENCE_KIT_RUN_ID = pool-test" "EVIDENCE_KIT_PARSER = bash scripts/parse.sh"
        for s in $suites; do
            printf '%s\n' "EVIDENCE_KIT_SUITES[] = $s" "EVIDENCE_KIT_RUN_$s = bash scripts/suite.sh $s"
            printf '%s one pass\n' "$s" >>"$d/.workflow/validate-baseline.txt"
        done
        [[ $# -eq 0 ]] || printf '%s\n' "$@"
    } >"$d/scripts/evidence-config.knobs"
    ( cd "$d" && printf '.tmp/\n.workflow/\n' >.gitignore && git init -q . && commit_all ) >/dev/null 2>&1
}
commit_all() { git add -A && git -c user.name=t -c user.email=t@t commit -q -m base; }
plan() { printf '%s\n' "$3" >"$1/scripts/$2.plan"; }
# planned <dir> — commit the case's plans, so every suite starts on a clean tree
planned() { ( cd "$1" && commit_all ) >/dev/null 2>&1; }
_rv() { ( cd "$1" && EVIDENCE_KIT_KNOB_FILE=scripts/evidence-config.knobs bash "$FE" --run-validate 2>&1 ); }
order() { tr '\n' ';' <"$1/.tmp/order"; }
field() { grep "^pool-test $2 " "$1/.workflow/validate-evidence.txt" | grep -o "$3=[^ ]*"; }
named() { local s; for s in "$@"; do printf 'EVIDENCE_KIT_PARALLEL_SUITES[] = %s\n' "$s"; done; }
# each suite looks half a second for the others, so two that overlap meet and two that do not never can
apart='for o in alpha beta mid; do [[ "$o" == "$n" ]] || [[ -e ".tmp/down.$o" ]] || { held ".tmp/up.$o" 10 && echo "$n saw $o" >>.tmp/met; }; done'

# A — each knob at its default, or either set alone: nothing overlaps, and the whole output is the
#     serial run's, line for line, a failing suite's stderr line in its place.
serial_out="run-validate: alpha -> clean (pass=1 fail=0 ignore=0)
run-validate: suite 'beta' exited 1 (log: .tmp/validate-beta.log)
run-validate: beta -> new-failures (pass=0 fail=1 ignore=0)"
for knobs in "" "$(named alpha beta)" "EVIDENCE_KIT_JOBS = 4" "$(named alpha beta)
EVIDENCE_KIT_PRE_HOOK = true"; do
    mk_tree "$tmp/a" "alpha beta" "$knobs"
    plan "$tmp/a" alpha "$apart"
    plan "$tmp/a" beta "$apart
status=fail"
    planned "$tmp/a"
    out="$(_rv "$tmp/a")"; rc=$?
    [[ "$rc" -eq 1 && "$out" == "$serial_out" ]] || bad "with '${knobs//$'\n'/, }' the output must be the serial run's (rc=$rc): $out"
    [[ "$(order "$tmp/a")" == "start alpha;end alpha;start beta;end beta;" && ! -e "$tmp/a/.tmp/met" ]] \
        || bad "with '${knobs//$'\n'/, }' no two suites may overlap: $(order "$tmp/a")"
    [[ "$(field "$tmp/a" alpha tree) $(field "$tmp/a" beta tree)" == "tree=clean tree=clean" ]] || bad "a serial suite must read its clean tree"
done

# A2 — a blank command is no command, for a suite alone and for one in a group: the run is refused
#      at its turn, and an earlier run's log becomes no evidence line.
for knobs in "" "$(named alpha beta)
EVIDENCE_KIT_JOBS = 2"; do
    mk_tree "$tmp/a2" "alpha beta" "$knobs"
    printf 'one pass time=0.1\n' >"$tmp/a2/.tmp/validate-alpha.log"
    out="$(EVIDENCE_KIT_RUN_alpha=' ' _rv "$tmp/a2")"; rc=$?
    [[ "$rc" -eq 2 && "$out" == *"suite 'alpha' has no EVIDENCE_KIT_RUN_alpha command configured"* && ! -e "$tmp/a2/.tmp/order" ]] \
        || bad "with '${knobs//$'\n'/, }' a blank command must be refused (rc=$rc): $out"
    [[ -z "$(field "$tmp/a2" alpha tree)" ]] || bad "a refused suite must leave no evidence line"
done

# B — both set: two named neighbours are up at once, each waiting for the other; of three, the third
#     waits for a place; and an unnamed suite between two named ones overlaps neither.
mk_tree "$tmp/b" "alpha beta" "$(named beta alpha)" "EVIDENCE_KIT_JOBS = 2"
plan "$tmp/b" alpha 'held .tmp/up.beta || status=fail'
plan "$tmp/b" beta 'held .tmp/up.alpha || status=fail'
planned "$tmp/b"
out="$(_rv "$tmp/b")"; rc=$?
[[ "$rc" -eq 0 && "$out" == "run-validate: alpha, beta run side by side, at most 2 at once
run-validate: alpha -> clean (pass=1 fail=0 ignore=0)
run-validate: beta -> clean (pass=1 fail=0 ignore=0)" ]] || bad "two named neighbours must overlap (rc=$rc): $out"
[[ "$(field "$tmp/b" alpha tree) $(field "$tmp/b" beta tree)" == "tree=clean tree=clean" ]] || bad "pooled suites on a still tree must read it clean"

mk_tree "$tmp/b3" "alpha beta gamma" "$(named alpha beta gamma)" "EVIDENCE_KIT_JOBS = 2"
plan "$tmp/b3" alpha 'held .tmp/up.beta && held .tmp/up.gamma || status=fail'
plan "$tmp/b3" beta 'held .tmp/up.alpha || status=fail; held .tmp/up.gamma 10 && status=fail'
plan "$tmp/b3" gamma '[[ -e .tmp/down.beta ]] || status=fail'
out="$(_rv "$tmp/b3")"; rc=$?
[[ "$rc" -eq 0 && "$out" == *"alpha, beta, gamma run side by side, at most 2 at once"* ]] || bad "a third suite must wait for a place (rc=$rc): $out"

mk_tree "$tmp/bm" "alpha mid beta" "$(named alpha beta)" "EVIDENCE_KIT_JOBS = 3"
for s in alpha mid beta; do plan "$tmp/bm" "$s" "$apart"; done
out="$(_rv "$tmp/bm")"; rc=$?
[[ "$rc" -eq 0 && "$out" != *"side by side"* && ! -e "$tmp/bm/.tmp/met" \
    && "$(order "$tmp/bm")" == "start alpha;end alpha;start mid;end mid;start beta;end beta;" ]] \
    || bad "an unnamed suite must overlap neither neighbour (rc=$rc): $out $(order "$tmp/bm")"

# C — the second suite ends first and still prints, folds and attests second.
mk_tree "$tmp/c" "alpha beta" "$(named alpha beta)" "EVIDENCE_KIT_JOBS = 2" "EVIDENCE_KIT_STATEMENT_FILE = .tmp/statement.json"
plan "$tmp/c" alpha 'held .tmp/down.beta || status=fail'
out="$(_rv "$tmp/c")"; rc=$?
[[ "$rc" -eq 0 && "$(order "$tmp/c")" == *"end beta;end alpha;" ]] || bad "the second suite must end first (rc=$rc): $(order "$tmp/c")"
[[ "$(grep -o '^run-validate: [a-z]* ->' <<<"$out" | tr -d '\n')" == "run-validate: alpha ->run-validate: beta ->" ]] || bad "verdict lines must keep roster order: $out"
[[ "$(grep -v '^#' "$tmp/c/.workflow/validate-evidence.txt" | cut -d' ' -f2 | tr '\n' ' ')" == "alpha beta " ]] || bad "the fold must keep roster order"
[[ "$(grep -o -e '"alpha"' -e '"beta"' "$tmp/c/.tmp/statement.json" | tr -d '\n')" == '"alpha""beta"' ]] || bad "the Statement must keep roster order: $(<"$tmp/c/.tmp/statement.json")"

# D — a control, a budget or a flake member keeps its suite alone though named, and a pre-hook keeps
#     every one alone, saying so.
notice='run-validate: EVIDENCE_KIT_PRE_HOOK is set — every suite runs alone'
for member in "EVIDENCE_KIT_CONTROLS[] = red
EVIDENCE_KIT_CONTROL_red = beta one RED=1" "EVIDENCE_KIT_TIME_BUDGET_beta = 5" "EVIDENCE_KIT_FLAKE_RUNS_beta = 1" "EVIDENCE_KIT_PRE_HOOK = true"; do
    mk_tree "$tmp/d" "alpha beta" "$(named alpha beta)" "EVIDENCE_KIT_JOBS = 2" "$member"
    plan "$tmp/d" alpha "$apart"
    plan "$tmp/d" beta "$apart
[[ -z \"\${RED:-}\" ]] || status=fail"
    out="$(_rv "$tmp/d")"; rc=$?
    [[ "$rc" -eq 0 && "$out" != *"side by side"* && ! -e "$tmp/d/.tmp/met" && "$(order "$tmp/d")" == "start alpha;end alpha;start beta;end beta;"* ]] \
        || bad "'${member//$'\n'/, }' must keep the suites apart (rc=$rc): $out $(order "$tmp/d")"
    if [[ "$member" == *PRE_HOOK* ]]; then
        [[ "$(grep -cxF "$notice" <<<"$out")" -eq 1 ]] || bad "the pre-hook notice must print once: $out"
    elif grep -qF "$notice" <<<"$out"; then
        bad "with no pre-hook there is no notice: $out"
    fi
done

# E — a sibling that rewrites a tracked file, or commits one, costs a suite that started clean its claim.
for act in 'echo moved >src.txt' 'echo moved >src.txt; git -c user.name=t -c user.email=t@t commit -q -am moved'; do
    mk_tree "$tmp/e" "alpha beta" "$(named alpha beta)" "EVIDENCE_KIT_JOBS = 2"
    plan "$tmp/e" alpha 'held .tmp/down.beta || status=fail'
    plan "$tmp/e" beta "held .tmp/up.alpha || status=fail; $act"
    planned "$tmp/e"
    base="$(git -C "$tmp/e" rev-parse HEAD)"
    out="$(_rv "$tmp/e")"; rc=$?
    [[ "$rc" -eq 0 && "$(field "$tmp/e" alpha tree)" == tree=modified && "$(field "$tmp/e" alpha commit)" == "commit=$base" ]] \
        || bad "after '$act' the running suite must read modified at its first commit (rc=$rc): $out $(field "$tmp/e" alpha tree)"
done

# F — an empty parse ends the run at 1: the running suite is waited for, the waiting one never starts,
#     nothing folds and the lock is released.
mk_tree "$tmp/f" "alpha beta gamma" "$(named alpha beta gamma)" "EVIDENCE_KIT_JOBS = 2"
plan "$tmp/f" alpha 'held .tmp/up.beta; status='
plan "$tmp/f" beta 'held .tmp/validate-alpha.parsed; sleep 0.5'
out="$(_rv "$tmp/f")"; rc=$?
[[ "$rc" -eq 1 && "$out" == *"produced no result for suite 'alpha'"* && "$out" != *"beta ->"* ]] || bad "an empty parse must end the run at 1 (rc=$rc): $out"
[[ "$(order "$tmp/f")" == *"end beta;"* && "$(order "$tmp/f")" != *gamma* ]] \
    || bad "the running suite must be waited for and the waiting one never start: $(order "$tmp/f")"
if grep -qv '^#' "$tmp/f/.workflow/validate-evidence.txt"; then bad "nothing may fold after an error"; fi
[[ -z "$(find "$tmp/f/.tmp" \( -name '*lock*' -o -name '*batch*' \))" ]] || bad "the lock and the batch must be released"

# G — a reused member starts nothing and keeps its line's place, a name outside the roster is neither
#     refused nor printed, and a group left with one suite to run runs it alone.
mk_tree "$tmp/g" "alpha beta gamma" "EVIDENCE_KIT_REUSE_SUITES[] = beta" "$(named alpha beta ghost gamma)" "EVIDENCE_KIT_JOBS = 2"
_rv "$tmp/g" >/dev/null; rm -f "$tmp/g/.tmp/order"
out="$(_rv "$tmp/g")"; rc=$?
[[ "$rc" -eq 0 && "$(order "$tmp/g")" != *beta* && "$out" == "run-validate: alpha, gamma run side by side, at most 2 at once
run-validate: alpha -> clean (pass=1 fail=0 ignore=0)
run-validate: beta reused — clean at "*"
run-validate: gamma -> clean (pass=1 fail=0 ignore=0)" ]] || bad "a reused member must start nothing and print in place (rc=$rc): $out"
printf 'EVIDENCE_KIT_REUSE_SUITES[] = gamma\n' >>"$tmp/g/scripts/evidence-config.knobs"
planned "$tmp/g"; _rv "$tmp/g" >/dev/null
out="$(_rv "$tmp/g")"; rc=$?
[[ "$rc" -eq 0 && "$out" != *"side by side"* && "$(grep -c ' reused ' <<<"$out")" -eq 2 ]] || bad "one suite left to run is no group (rc=$rc): $out"

# H — a new failure in one suite is its own: the other's line is clean, and the run exits 1.
mk_tree "$tmp/h" "alpha beta" "$(named alpha beta)" "EVIDENCE_KIT_JOBS = 2"
plan "$tmp/h" alpha 'status=fail'
out="$(_rv "$tmp/h")"; rc=$?
[[ "$rc" -eq 1 && "$(field "$tmp/h" alpha verdict) $(field "$tmp/h" beta verdict)" == "verdict=new-failures verdict=clean" ]] \
    || bad "a new failure must stay its suite's (rc=$rc): $out"
[[ "$out" == *"suite 'alpha' exited 1"*"alpha -> new-failures"*"beta -> clean"* ]] || bad "the exit line must stand at its suite's place: $out"

# I — a jobs count that is no positive integer refuses before anything runs.
mk_tree "$tmp/i" "alpha" "EVIDENCE_KIT_JOBS = 0"
out="$(_rv "$tmp/i")"; rc=$?
[[ "$rc" -eq 2 && "$out" == *"EVIDENCE_KIT_JOBS '0' is not a positive decimal integer"* && ! -e "$tmp/i/.tmp/order" ]] || bad "a zero count must refuse at 2 (rc=$rc): $out"

if [[ "$fails" -gt 0 ]]; then
    echo "parallel-suites.test: $fails assertion(s) failed"
    exit 1
fi
echo "parallel-suites.test: ok (serial at either default, line for line; named neighbours overlap up to the count; barriers, controls, budgets, re-runs and a pre-hook run alone; roster order kept; the tree read at both ends; an error waits for what runs)"
exit 0
