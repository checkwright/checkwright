#!/usr/bin/env bash
# spec: gate-sdk/SPEC.md §The bin/-tool contract — the `--emit-` dispatcher's argument refusal, as a
# dispatched member meets it: a token a member's declared grammar does not name is exit 2 before the
# member runs, every shape refusal prints the member's usage block exactly once, and a runtime refusal
# prints none. A crate unit test holds
# the dispatch function; this holds the binary a caller actually reaches.
#
# Run by the --run-gate-tests arm (any <tests-dir>/*.test.sh; must exit 0).
set -uo pipefail
source "$(dirname "${BASH_SOURCE[0]}")/../../gate-sdk/lib/test-hermetic.sh"

scratch="$(mktemp -d)"
trap 'rm -rf "$scratch"' EXIT

fails=0
checks=0
note() { echo "  FAIL [$1]: $2"; fails=$((fails + 1)); }

# run <row> <want-rc> <arm> [args...] — stdout and stderr land in $scratch/<row>.out / .err
run() {
    local row="$1" want="$2"
    shift 2
    checks=$((checks + 1))
    gate_arm_run "$@" >"$scratch/$row.out" 2>"$scratch/$row.err"
    local rc=$?
    [[ "$rc" -eq "$want" ]] || note "$row" "exited $rc rather than $want: $(cat "$scratch/$row.err")"
}
has() { grep -qF -- "$3" "$scratch/$1.$2" || note "$1" "$2 lacks: $3"; }
usage_once() {
    local n
    n="$(grep -c '^usage:\|: usage:' "$scratch/$1.err")"
    [[ "$n" -eq 1 ]] || note "$1" "the refusal printed $n usage lines rather than one"
}

# A member taking no argument refuses a surplus one rather than dropping it at exit 0.
run surplus 2 --emit-session-id bogus-surplus
has surplus err "unrecognized argument: bogus-surplus"
has surplus err "usage: --emit session-id   (it takes no argument)"
[[ -s "$scratch/surplus.out" ]] && note surplus "a refused invocation printed a document"

# A member reading one flag refuses a misspelling of it, naming the flag it does read.
run misspelt 2 --emit-value-rollup --writ
has misspelt err "unrecognized argument: --writ"
has misspelt err "usage: --emit value-rollup [--write]"

# `--help` is no per-arm help flag: it is the member's refusal, and the refusal carries the usage.
run help 2 --emit-file-survey --help
has help err "unrecognized option: --help"
has help err "usage: --emit file-survey"
usage_once help

# The same holds for a member parsing its own flags: its `--help` lands on its own refusal.
for arm in docs-mirror roadmap queue-index entry-history port-blockers; do
    run "help-$arm" 2 "--emit-$arm" --help
    has "help-$arm" err "--help"
    usage_once "help-$arm"
    [[ -s "$scratch/help-$arm.out" ]] && note "help-$arm" "a refused --help printed on stdout"
done

# A free-text reader refuses a dash-led operand rather than reading it as an empty reading.
for arm in md-index pub-index stage-rules stage-contract ruling-staleness close-surfaces; do
    run "dash-$arm" 2 "--emit-$arm" --help
    has "dash-$arm" err "unrecognized option: --help"
    usage_once "dash-$arm"
done

# A one-operand member refuses a surplus second one rather than dropping it.
run cs-surplus 2 --emit-close-surfaces . surplus
has cs-surplus err "unexpected argument: surplus"
usage_once cs-surplus

# A member whose own refusal already spells its usage is not handed it twice.
run spelled 2 --emit-md-section
usage_once spelled

# A parsing member's unknown option is a shape refusal, so it carries the usage too.
run unknown 2 --emit-queue-counts --bogus
has unknown err "unknown option: --bogus"
usage_once unknown

# A runtime refusal is no shape refusal: it names its cause and prints no usage.
run runtime 2 --emit-md-section "$scratch/absent.md" "Heading"
has runtime err "file not found:"
grep -q 'usage:' "$scratch/runtime.err" && note runtime "a runtime refusal printed a usage block"

# A capture arm's record is read by the line, so a field holding a line break is refused before a write.
repo="$scratch/repo"
git init -q "$repo"
printf 'x\n' >"$repo/a.txt"
git -C "$repo" add a.txt
git -C "$repo" -c user.email=t@t.invalid -c user.name=t -c commit.gpgsign=false commit -qm seed
broken() {  # $1=row, rest = the arm's argv, run in the sandbox repository
    pushd "$repo" >/dev/null || exit 1
    run "$1" 2 "${@:2}"
    popd >/dev/null || exit 1
    has "$1" err "a field holds a line break after 'one', and the record is read by the line"
    usage_once "$1"
    [[ -z "$(git -C "$repo" status --porcelain)" ]] || { note "$1" "a refused filing wrote a record"; rm -rf "$repo/.workflow"; }
}
for end in $'\n' $'\r'; do
    broken break-gap --emit-file-gap "one${end}two"
    broken break-consult --emit-file-consult "one${end}two"
    broken break-survey --emit-file-survey q a.txt o none "one${end}two"
    broken break-question --emit-file-survey "one${end}two" a.txt o none f
    broken break-fact --emit-kfric "one${end}two" a.txt
    broken break-surface --emit-kfric fact "one${end}two"
    broken break-install --emit-file-install proof "one${end}two" 3
    broken break-author --emit-file-install --author proof "one${end}two" 3
done

# The negative control: the declared-empty grammar admits the bare invocation it declares.
run bare 0 --emit-kit-roots
[[ -s "$scratch/bare.out" ]] || note bare "the bare invocation printed no kit root"

if [[ "$fails" -gt 0 ]]; then
    echo "emit-arm-shape.test.sh: $fails case(s) failed"
    exit 1
fi
echo "emit-arm-shape.test.sh: clean (a surplus and a misspelt argument are refused before the member runs, a free-text reader refuses a dash-led operand, --help is a refusal, every shape refusal prints its usage once and a runtime one none, a capture arm refuses a field holding a line break and writes nothing, and a bare invocation of an argument-free member still runs; $checks invocations)"
exit 0
