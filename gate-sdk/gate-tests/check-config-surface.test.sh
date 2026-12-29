#!/usr/bin/env bash
# Behavioral test of check-config-surface's hold on the merge base, which the good/+bad/ pair cannot
# reach: a committed fixture holds no history. Each case runs in a sandbox repository whose history
# the case builds.
#
# Run by the --run-gate-tests arm (any <tests-dir>/*.test.sh; must exit 0).
set -uo pipefail
source "$(dirname "${BASH_SOURCE[0]}")/../../gate-sdk/lib/test-hermetic.sh"

DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"   # gate-sdk/
CHECKS="$DIR/checks"
SANDBOX="$(mktemp -d)"
trap 'rm -rf "$SANDBOX"' EXIT
export GATE_SDK_KNOB_FILE=scripts/gate-sdk-config.knobs

fails=0
cases=0

expect() {  # expect <label> <want-rc> <substring> <got-rc> <output>
    cases=$((cases + 1))
    if [[ "$4" -ne "$2" ]]; then
        echo "  FAIL [$1]: want exit $2, got $4 -- $5"; fails=$((fails + 1))
    elif ! grep -qF -- "$3" <<<"$5"; then
        echo "  FAIL [$1]: exit $2 but output lacks '$3': $5"; fails=$((fails + 1))
    fi
}

lines() {  # lines <label> <want-count> <substring> <output>
    local n
    n="$(grep -cF -- "$3" <<<"$4")"
    if [[ "$n" -ne "$2" ]]; then
        echo "  FAIL [$1]: want $2 line(s) holding '$3', got $n: $4"; fails=$((fails + 1))
    fi
}

commit() {  # commit <repo> <subject> — every change in it
    git -C "$1" add -A
    git -C "$1" -c user.name=t -c user.email=t@e.invalid commit -qm "$2"
}

knobs() {  # knobs <repo> <line>… — the repository's gate-sdk knob file
    local r="$1"
    shift
    printf '%s\n' "$@" > "$r/scripts/gate-sdk-config.knobs"
}

DECLARED='GATE_SDK_CONFIG_DECLARED[app] = main.toml'
RETIRING='GATE_SDK_CONFIG_RETIRING[legacy.conf] = app kv'
BASE_A='GATE_SDK_CONFIG_BASELINE[] = legacy.conf A'
BASE_B='GATE_SDK_CONFIG_BASELINE[] = legacy.conf B'
BASE_C='GATE_SDK_CONFIG_BASELINE[] = legacy.conf C'

fresh() {  # fresh <name> — main holding one retiring file of two keys, a topic branch over it
    local r="$SANDBOX/$1"
    mkdir -p "$r/scripts"
    git -C "$r" init -q -b main
    printf 'x = 1\n' > "$r/main.toml"
    printf 'A=1\nB=2\n' > "$r/legacy.conf"
    knobs "$r" "$DECLARED" "$RETIRING" "$BASE_A" "$BASE_B"
    commit "$r" base
    git -C "$r" checkout -qb topic
    printf '%s' "$r"
}

surface() {  # surface <repo> <hold> [gate args…]
    local r="$1" hold="$2"
    shift 2
    ( cd "$r" && gate_env GATE_SDK_CONFIG_BASELINE_HOLD="$hold" && gate_run check-config-surface "$CHECKS" "$@" 2>&1 )
}

at() {  # at <repo> <rev> — the twelve characters a finding prints
    git -C "$1" rev-parse --short=12 "$2"
}

NEW="is not in the baseline retiring legacy.conf had at"

# --- a new key with its baseline line, uncommitted and then committed; the hold off admits it.
r="$(fresh grown)"
printf 'A=1\nB=2\nC=3\n' > "$r/legacy.conf"
knobs "$r" "$DECLARED" "$RETIRING" "$BASE_A" "$BASE_B" "$BASE_C"
out="$(surface "$r" base)"; rc=$?
expect grown-uncommitted 1 "legacy.conf:3: key 'C' $NEW $(at "$r" main) — put it in main.toml (owner app)" "$rc" "$out"
commit "$r" grow
out="$(surface "$r" base)"; rc=$?
expect grown-committed 1 "legacy.conf:3: key 'C' $NEW $(at "$r" main) — put it in main.toml (owner app)" "$rc" "$out"
out="$(surface "$r" off)"; rc=$?
expect grown-hold-off 0 'CONFIG-SURFACE: clean (1 declared file(s), 1 retiring file(s), 3 baseline key(s), 0 swept file(s))' "$rc" "$out"
out="$(surface "$r" '')"; rc=$?
expect empty-is-the-default 0 '0 swept file(s))' "$rc" "$out"
out="$( cd "$r" && gate_env GATE_SDK_CONFIG_BASELINE_HOLD=base GATE_SDK_BASE_REF=topic GATE_SDK_APPEND_ONLY_BASE=main \
    && gate_run check-config-surface "$CHECKS" 2>&1 )"; rc=$?
expect append-only-base-unread 0 "1 file(s) held to merge base $(at "$r" topic)" "$rc" "$out"
out="$( cd "$r" && gate_env GATE_SDK_CONFIG_BASELINE_HOLD=base GATE_SDK_BASE_REF=topic \
    && gate_run check-config-surface "$CHECKS" --base main 2>&1 )"; rc=$?
expect base-outranks-the-knob 1 "key 'C' $NEW" "$rc" "$out"

# --- the same commit as the base branch's own tip: the merge base is the pushed commit.
git -C "$r" checkout -q main
git -C "$r" merge -q --ff-only topic
out="$(surface "$r" base)"; rc=$?
expect after-the-push 0 "1 file(s) held to merge base $(at "$r" main)" "$rc" "$out"

# --- a key in neither baseline prints one line.
r="$(fresh neither)"
printf 'A=1\nB=2\nC=3\n' > "$r/legacy.conf"
out="$(surface "$r" base)"; rc=$?
expect neither-baseline 1 "key 'C' $NEW" "$rc" "$out"
lines neither-baseline-once 1 "key 'C'" "$out"

# --- a renamed key, its baseline line renamed with it.
r="$(fresh renamed)"
printf 'A=1\nC=2\n' > "$r/legacy.conf"
knobs "$r" "$DECLARED" "$RETIRING" "$BASE_A" "$BASE_C"
out="$(surface "$r" base)"; rc=$?
expect renamed-key 1 "legacy.conf:2: key 'C' $NEW" "$rc" "$out"
lines renamed-key-once 1 'legacy.conf' "$out"

# --- a path dropped from the retiring list with its file kept, alone and with the declaration emptied.
r="$(fresh unlisted)"
knobs "$r" "$DECLARED"
UNLISTED="scripts/gate-sdk-config.knobs: legacy.conf was retiring at $(at "$r" main) and is still tracked — list it again, or remove the file"
out="$(surface "$r" base)"; rc=$?
expect unlisted 1 "$UNLISTED" "$rc" "$out"
knobs "$r" '# nothing declared'
commit "$r" empty
out="$(surface "$r" base)"; rc=$?
expect emptied-declaration 1 "$UNLISTED" "$rc" "$out"
out="$(surface "$r" off)"; rc=$?
expect emptied-hold-off 0 'CONFIG-SURFACE: clean (not applicable: GATE_SDK_CONFIG_DECLARED declares no file, so the gate is off)' "$rc" "$out"
git -C "$r" rm -q legacy.conf
out="$(surface "$r" base)"; rc=$?
expect emptied-and-removed 0 "so the gate is off; 0 file(s) held to merge base $(at "$r" main))" "$rc" "$out"

# --- two retiring paths, one's name opening the other's: the merge base's own list splits its elements.
r="$SANDBOX/prefix"
mkdir -p "$r/scripts"
git -C "$r" init -q -b main
printf 'x = 1\n' > "$r/main.toml"
printf 'b C\n' > "$r/a"
printf 'C\n' > "$r/a b"
knobs "$r" "$DECLARED" 'GATE_SDK_CONFIG_RETIRING[a b] = app lines' 'GATE_SDK_CONFIG_BASELINE[] = a b C'
commit "$r" base
git -C "$r" checkout -qb topic
printf 'C\nD\n' > "$r/a b"
knobs "$r" "$DECLARED" 'GATE_SDK_CONFIG_RETIRING[a b] = app lines' 'GATE_SDK_CONFIG_RETIRING[a] = app lines' \
    'GATE_SDK_CONFIG_BASELINE[] = a b C' 'GATE_SDK_CONFIG_BASELINE[] = a b D'
printf '# none\n' > "$r/a"
out="$(surface "$r" base)"; rc=$?
expect prefix-path 1 "a b:2: key 'D' is not in the baseline retiring a b had at" "$rc" "$out"
lines prefix-path-once 1 'is not in the baseline' "$out"

# --- what the hold admits: a key removed with its line, a changed value, a file first listed with its
# whole baseline, and a retiring file removed with its lines.
r="$(fresh shrunk)"
printf 'B=9\n' > "$r/legacy.conf"
knobs "$r" "$DECLARED" "$RETIRING" "$BASE_B"
out="$(surface "$r" base)"; rc=$?
expect shrunk-and-changed 0 "CONFIG-SURFACE: clean (1 declared file(s), 1 retiring file(s), 1 baseline key(s), 0 swept file(s), 1 file(s) held to merge base $(at "$r" main))" "$rc" "$out"
printf 'Z=1\n' > "$r/second.conf"
knobs "$r" "$DECLARED" "$RETIRING" "$BASE_B" 'GATE_SDK_CONFIG_RETIRING[second.conf] = app kv' 'GATE_SDK_CONFIG_BASELINE[] = second.conf Z'
git -C "$r" add -A
out="$(surface "$r" base)"; rc=$?
expect first-listed 0 "2 retiring file(s), 2 baseline key(s), 0 swept file(s), 1 file(s) held" "$rc" "$out"
r="$(fresh removed)"
git -C "$r" rm -q legacy.conf
knobs "$r" "$DECLARED"
out="$(surface "$r" base)"; rc=$?
expect file-removed 0 '0 retiring file(s), 0 baseline key(s), 0 swept file(s), 0 file(s) held' "$rc" "$out"

# --- no knob file at the merge base holds nothing.
r="$SANDBOX/no-knobs"
mkdir -p "$r/scripts"
git -C "$r" init -q -b main
printf 'x = 1\n' > "$r/main.toml"
printf 'A=1\n' > "$r/legacy.conf"
commit "$r" base
git -C "$r" checkout -qb topic
knobs "$r" "$DECLARED" "$RETIRING" "$BASE_A"
out="$(surface "$r" base)"; rc=$?
expect no-knob-file-at-base 0 "1 retiring file(s), 1 baseline key(s), 0 swept file(s), 0 file(s) held to merge base $(at "$r" main)" "$rc" "$out"

# --- the refusals.
r="$(fresh refused)"
out="$(surface "$r" bases)"; rc=$?
expect unknown-value 2 "GATE_SDK_CONFIG_BASELINE_HOLD must be off|base (got 'bases')" "$rc" "$out"
out="$( cd "$r" && gate_env GATE_SDK_CONFIG_BASELINE_HOLD=base GATE_SDK_BASE_REF=no-such-ref && gate_run check-config-surface "$CHECKS" 2>&1 )"; rc=$?
expect unresolved-ref 2 "base 'no-such-ref' names no commit" "$rc" "$out"
out="$( cd "$r" && gate_env GATE_SDK_BASE_REF=no-such-ref && gate_run check-config-surface "$CHECKS" 2>&1 )"; rc=$?
expect unresolved-ref-unread 0 '2 baseline key(s), 0 swept file(s))' "$rc" "$out"
out="$(surface "$r" off --base main)"; rc=$?
expect base-under-off 2 '--base is read only where GATE_SDK_CONFIG_BASELINE_HOLD is base' "$rc" "$out"
out="$(surface "$r" base --base)"; rc=$?
expect base-without-a-ref 2 '--base takes one ref' "$rc" "$out"
r="$SANDBOX/unparsed"
mkdir -p "$r/scripts"
git -C "$r" init -q -b main
printf 'x = 1\n' > "$r/main.toml"
knobs "$r" 'no knob line'
commit "$r" base
git -C "$r" checkout -qb topic
knobs "$r" "$DECLARED"
out="$(surface "$r" base)"; rc=$?
expect base-knob-file-unparsed 2 "the knob file at merge base $(at "$r" main): scripts/gate-sdk-config.knobs:1" "$rc" "$out"
r="$SANDBOX/reference"
mkdir -p "$r/scripts"
git -C "$r" init -q -b main
printf 'x = 1\n' > "$r/main.toml"
printf 'A=1\n' > "$r/legacy.conf"
knobs "$r" "$DECLARED" "$RETIRING" 'GATE_SDK_CONFIG_BASELINE[] <- GATE_SDK_CONFIG_SWEEP'
commit "$r" base
git -C "$r" checkout -qb topic
knobs "$r" "$DECLARED" "$RETIRING" "$BASE_A"
out="$(surface "$r" base)"; rc=$?
expect base-reference-line 2 "scripts/gate-sdk-config.knobs:3: GATE_SDK_CONFIG_BASELINE takes a reference line" "$rc" "$out"
out="$(surface "$r" off)"; rc=$?
expect base-reference-line-hold-off 0 '1 baseline key(s), 0 swept file(s))' "$rc" "$out"

# --- the knob file's locator, however it is spelled and wherever the gate runs from.
r="$(fresh spelled)"
mkdir "$r/sub"
printf 'x\n' > "$r/sub/kept"
printf 'A=1\nB=2\nC=3\n' > "$r/legacy.conf"
knobs "$r" "$DECLARED" "$RETIRING" "$BASE_A" "$BASE_B" "$BASE_C"
commit "$r" grow
ln -s scripts "$r/linked"
ln -s scripts/gate-sdk-config.knobs "$r/linked.knobs"
located() {  # located <label> <directory under the repository> <NAME=VALUE>… — the grown key stays red
    local label="$1" from="$2" out rc
    shift 2
    out="$( cd "$r/$from" && gate_env GATE_SDK_KNOB_FILE= GATE_SDK_CONFIG_BASELINE_HOLD=base "$@" && gate_run check-config-surface "$CHECKS" 2>&1 )"; rc=$?
    expect "$label" 1 "legacy.conf:3: key 'C' $NEW $(at "$r" main)" "$rc" "$out"
    lines "$label-once" 1 'legacy.conf' "$out"
}
located gates-dir . GATE_SDK_GATES_DIR=scripts
located gates-dir-slash . GATE_SDK_GATES_DIR=scripts/
located gates-dir-dot . GATE_SDK_GATES_DIR=scripts/.
located gates-dir-absolute . GATE_SDK_GATES_DIR="$r/scripts"
located gates-dir-absolute-slash . GATE_SDK_GATES_DIR="$r/scripts/"
located gates-dir-linked . GATE_SDK_GATES_DIR=linked
located gates-dir-absolute-linked . GATE_SDK_GATES_DIR="$r/linked"
located knob-file-two-slashes . GATE_SDK_KNOB_FILE=scripts//gate-sdk-config.knobs
located knob-file-dot-dot . GATE_SDK_KNOB_FILE=scripts/../scripts/gate-sdk-config.knobs
located knob-file-absolute-two-slashes . GATE_SDK_KNOB_FILE="$r/scripts//gate-sdk-config.knobs"
located knob-file-linked . GATE_SDK_KNOB_FILE=linked.knobs
located subdirectory-knob-file sub GATE_SDK_KNOB_FILE=../scripts/gate-sdk-config.knobs
located subdirectory-gates-dir sub GATE_SDK_GATES_DIR=../scripts
located subdirectory-absolute sub GATE_SDK_KNOB_FILE="$r/scripts/gate-sdk-config.knobs"
located gates-dir-itself scripts GATE_SDK_GATES_DIR=.
# a file system that folds case reads this spelling as the same file
[[ -e "$r/SCRIPTS" ]] && located another-case . GATE_SDK_KNOB_FILE=SCRIPTS/GATE-SDK-config.knobs
knobs "$r" '# nothing declared'
for from in . sub; do
    out="$( cd "$r/$from" && gate_env GATE_SDK_KNOB_FILE="$r/scripts//gate-sdk-config.knobs" GATE_SDK_CONFIG_BASELINE_HOLD=base \
        && gate_run check-config-surface "$CHECKS" 2>&1 )"; rc=$?
    expect "emptied-from-$from" 1 "legacy.conf was retiring at $(at "$r" main) and is still tracked" "$rc" "$out"
done

# --- the knob file and its directory gone from the change: the merge base's own copy still holds.
r="$(fresh knobs-gone)"
git -C "$r" rm -rq scripts
out="$( cd "$r" && gate_env GATE_SDK_KNOB_FILE= GATE_SDK_CONFIG_BASELINE_HOLD=base && gate_run check-config-surface "$CHECKS" 2>&1 )"; rc=$?
expect knob-directory-gone 1 "legacy.conf was retiring at $(at "$r" main) and is still tracked" "$rc" "$out"

# --- a locator outside the work tree holds nothing, relative or absolute.
r="$(fresh outside)"
printf '%s\n' "$DECLARED" "$RETIRING" "$BASE_A" "$BASE_B" > "$SANDBOX/outside.knobs"
for at_file in ../outside.knobs "$SANDBOX/outside.knobs"; do
    out="$( cd "$r" && gate_env GATE_SDK_KNOB_FILE="$at_file" GATE_SDK_CONFIG_BASELINE_HOLD=base && gate_run check-config-surface "$CHECKS" 2>&1 )"; rc=$?
    expect "outside $at_file" 0 "0 file(s) held to merge base $(at "$r" main)" "$rc" "$out"
done

# --- a knob file that is a link at the merge base is refused as one.
r="$(fresh link-at-base)"
git -C "$r" checkout -q main
mv "$r/scripts/gate-sdk-config.knobs" "$r/real.knobs"
ln -s ../real.knobs "$r/scripts/gate-sdk-config.knobs"
commit "$r" link
git -C "$r" checkout -q -B topic
out="$(surface "$r" base)"; rc=$?
expect link-at-base 2 "the knob file at merge base $(at "$r" main): scripts/gate-sdk-config.knobs is a symbolic link" "$rc" "$out"

if [[ $fails -gt 0 ]]; then
    echo "check-config-surface.test: $fails failure(s) over $cases case(s)"
    exit 1
fi
echo "check-config-surface.test: all $cases case(s) passed"
