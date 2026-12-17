#!/usr/bin/env bash
# Behavioral test of check-append-only-rows's git arm, which the good/+bad/ pair cannot reach: the
# pair stands a directory in for the base, and a committed fixture is identical to HEAD. Each case
# runs in a sandbox repository whose history the case builds: the merge base a branch behind its
# base is held to, an edit still read as red, and the refusals for a ref that resolves to nothing
# or shares no history.
#
# Run by the --run-gate-tests arm (any <tests-dir>/*.test.sh; must exit 0).
set -uo pipefail
source "$(dirname "${BASH_SOURCE[0]}")/../../gate-sdk/lib/test-hermetic.sh"

DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"   # gate-sdk/
CHECKS="$DIR/checks"
SANDBOX="$(mktemp -d)"
trap 'rm -rf "$SANDBOX"' EXIT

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

refute() {  # refute <label> <substring> <output>
    if grep -qF -- "$2" <<<"$3"; then
        echo "  FAIL [$1]: output holds '$2': $3"; fails=$((fails + 1))
    fi
}

KNOBS="$SANDBOX/append-only.knobs"
printf 'GATE_SDK_APPEND_ONLY_FILES[pins.txt] = line\nGATE_SDK_APPEND_ONLY_FILES[locked/*] = file\n' > "$KNOBS"

commit() {  # commit <repo> <message> — everything staged
    git -C "$1" add -A
    git -C "$1" -c user.name=t -c user.email=t@e.invalid commit -qm "$2"
}

# A repository on main shipping two rows and one locked file, a topic branch checked out over it, then
# main advanced by a third row the topic has never seen.
behind() {  # behind <name> — prints the repository path
    local r="$SANDBOX/$1"
    mkdir -p "$r/locked"
    git -C "$r" init -q -b main
    printf 'alpha 1\nbeta 1\n' > "$r/pins.txt"
    printf 'frozen\n' > "$r/locked/one.sql"
    commit "$r" base
    git -C "$r" checkout -qb topic
    git -C "$r" checkout -q main
    printf 'alpha 1\nbeta 1\ngamma 1\n' > "$r/pins.txt"
    printf 'also frozen\n' > "$r/locked/two.sql"
    commit "$r" newer
    git -C "$r" checkout -q topic
    printf '%s' "$r"
}
gate() {  # gate <repo> [BASE] — the gate in <repo> against BASE (default main)
    ( cd "$1" && gate_env GATE_SDK_KNOB_FILE="$KNOBS" GATE_SDK_APPEND_ONLY_BASE="${2:-main}" \
        && gate_run check-append-only-rows "$CHECKS" 2>&1 )
}

# --- a branch behind its base, declared files untouched: held to the rows it branched from.
r="$(behind behind-untouched)"
out="$(gate "$r")"; rc=$?
expect behind-untouched 0 'clean (2 shipped file(s), 2 shipped row(s) in merge base' "$rc" "$out"
refute behind-untouched-no-gamma 'gamma' "$out"

# --- the branch appends a row and adds a file: still clean.
printf 'alpha 1\nbeta 1\ndelta 1\n' > "$r/pins.txt"
printf 'new\n' > "$r/locked/three.sql"
commit "$r" appended
out="$(gate "$r")"; rc=$?
expect behind-appended 0 'clean (' "$rc" "$out"

# --- the branch edits a row the merge base shipped: red, naming the merge base.
r="$(behind behind-edited)"
printf 'alpha 2\nbeta 1\n' > "$r/pins.txt"
commit "$r" edited
mb="$(git -C "$r" merge-base main HEAD)"
out="$(gate "$r")"; rc=$?
expect behind-edited-row 1 "edited shipped row: pins.txt:1 (in merge base ${mb:0:12}): alpha 1" "$rc" "$out"
refute behind-edited-not-newer 'gamma' "$out"
printf 'frozen, edited\n' > "$r/locked/one.sql"
commit "$r" edited-file
out="$(gate "$r")"; rc=$?
expect behind-edited-file 1 "edited shipped file: locked/one.sql (in merge base ${mb:0:12})" "$rc" "$out"
refute behind-edited-file-not-newer 'locked/two.sql' "$out"

# --- a branch not behind: the merge base is the base's own tip.
r="$(behind level)"
git -C "$r" merge -q --no-edit main
out="$(gate "$r")"; rc=$?
expect level 0 'clean (' "$rc" "$out"
printf 'alpha 1\nbeta 1\n' > "$r/pins.txt"
commit "$r" dropped-gamma
out="$(gate "$r")"; rc=$?
expect level-dropped 1 'edited shipped row: pins.txt:3' "$rc" "$out"

# --- a base that resolves to no commit, and one sharing no history: refused, never clean.
r="$(behind refusals)"
out="$(gate "$r" trunk)"; rc=$?
expect base-unresolved 2 'GATE_SDK_APPEND_ONLY_BASE = trunk does not resolve to a commit' "$rc" "$out"
git -C "$r" checkout -q --orphan unrelated
printf 'alpha 1\n' > "$r/pins.txt"
commit "$r" unrelated
out="$(gate "$r")"; rc=$?
expect no-merge-base 2 'GATE_SDK_APPEND_ONLY_BASE = main shares no merge base with HEAD' "$rc" "$out"

# --- the default base absent: a clone whose one remote is named backup falls back to the branch's
# upstream, then to the sole remote's HEAD; with two remotes and neither, it refuses naming the chain.
gate_default() {  # gate_default <repo> — the gate with the base knob at its default
    ( cd "$1" && gate_env GATE_SDK_KNOB_FILE="$KNOBS" && gate_run check-append-only-rows "$CHECKS" 2>&1 )
}
r="$(behind upstream-origin)"
git -C "$r" checkout -q main
git clone -q -o backup "$r" "$SANDBOX/upstream-clone"
c="$SANDBOX/upstream-clone"
git -C "$c" remote set-head backup -d
out="$(gate_default "$c")"; rc=$?
expect fallback-upstream 0 'shipped row(s) in merge base' "$rc" "$out"
expect fallback-upstream-named 0 'of backup/main' "$rc" "$out"
git -C "$c" branch -q --unset-upstream
git -C "$c" remote set-head backup main
out="$(gate_default "$c")"; rc=$?
expect fallback-remote-head 0 'of backup/HEAD' "$rc" "$out"
git -C "$c" remote set-head backup -d
git -C "$c" remote add other "$r"
out="$(gate_default "$c")"; rc=$?
expect fallback-none 2 'set-head <remote> --auto' "$rc" "$out"
git -C "$c" branch -q --set-upstream-to=backup/main
out="$(gate "$c" trunk)"; rc=$?
expect set-ref-no-fallback 2 'GATE_SDK_APPEND_ONLY_BASE = trunk does not resolve to a commit' "$rc" "$out"

# --- a glob matching nothing beside one that matches: refused naming the unmatched glob. A glob
# matching only a path deleted since the base still holds that path.
GLOBS="$SANDBOX/globs.knobs"
printf 'GATE_SDK_APPEND_ONLY_FILES[pins.txt] = line\nGATE_SDK_APPEND_ONLY_FILES[pinz.txt] = line\n' > "$GLOBS"
r="$(behind globs)"
out="$( cd "$r" && gate_env GATE_SDK_KNOB_FILE="$GLOBS" GATE_SDK_APPEND_ONLY_BASE=main && gate_run check-append-only-rows "$CHECKS" 2>&1 )"; rc=$?
expect glob-unmatched 2 'GATE_SDK_APPEND_ONLY_FILES[pinz.txt] matches no path in the base or the index' "$rc" "$out"
refute glob-matched-not-named 'GATE_SDK_APPEND_ONLY_FILES[pins.txt] matches' "$out"
git -C "$r" rm -q locked/one.sql
commit "$r" deleted
printf 'GATE_SDK_APPEND_ONLY_FILES[locked/one.sql] = file\n' > "$GLOBS"
out="$( cd "$r" && gate_env GATE_SDK_KNOB_FILE="$GLOBS" GATE_SDK_APPEND_ONLY_BASE=main && gate_run check-append-only-rows "$CHECKS" 2>&1 )"; rc=$?
expect glob-deleted-path 1 'edited shipped file: locked/one.sql' "$rc" "$out"

# --- a base directory git tracks no declared file in checks nothing: refused naming the directory.
# Tracked, the same directory is held.
r="$(behind base-dir)"
mkdir -p "$r/base"
printf 'alpha 1\nbeta 1\n' > "$r/base/pins.txt"
base_dir() { ( cd "$r" && gate_env GATE_SDK_KNOB_FILE="$KNOBS" && gate_run check-append-only-rows "$CHECKS" base 2>&1 ); }
out="$(base_dir)"; rc=$?
expect base-dir-untracked 2 'base directory base holds no tracked file a GATE_SDK_APPEND_ONLY_FILES glob matches' "$rc" "$out"
commit "$r" base-dir
out="$(base_dir)"; rc=$?
expect base-dir-tracked 0 'clean (1 shipped file(s), 2 shipped row(s) in base' "$rc" "$out"

if [[ "$fails" -gt 0 ]]; then
    echo "check-append-only-rows.test.sh: $fails case(s) failed"
    exit 1
fi
echo "check-append-only-rows.test.sh: clean (the merge base read for a branch behind its base, an edited row and an edited file still red, a level branch, the unresolved-ref and no-merge-base refusals, the default base's fallback to the upstream then the sole remote's HEAD, the unmatched-glob refusal, and the base directory holding no declared file — $cases cases)"
exit 0
