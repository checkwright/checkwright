#!/usr/bin/env bash
# Behavioral test of check-append-only-rows's git arm, which the good/+bad/ pair cannot reach: the
# pair stands a directory in for the base, and a committed fixture is identical to HEAD. Each case
# runs in a sandbox repository whose history the case builds: the merge base a branch behind its
# base is held to, an edit still read as red, the refusals for a ref that resolves to nothing or
# shares no history, and the tip mode that holds the ref itself.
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

# --- under the tip mode the unrelated history runs: held to the base ref itself, clean with its
# rows kept and red with one edited; a third mode value is refused.
gate_tip() {  # gate_tip <repo> <mode> — the gate in <repo> against main in <mode>
    ( cd "$1" && gate_env GATE_SDK_KNOB_FILE="$KNOBS" GATE_SDK_APPEND_ONLY_BASE=main GATE_SDK_APPEND_ONLY_BASE_MODE="$2" \
        && gate_run check-append-only-rows "$CHECKS" 2>&1 )
}
tip="$(git -C "$r" rev-parse --short=12 main)"
git -C "$r" checkout -q main -- .
commit "$r" exported
out="$(gate_tip "$r" tip)"; rc=$?
expect tip-unrelated-clean 0 "clean (3 shipped file(s), 3 shipped row(s) in tip $tip" "$rc" "$out"
printf 'alpha 1\nbeta 2\ngamma 1\n' > "$r/pins.txt"
commit "$r" edited-unrelated
out="$(gate_tip "$r" tip)"; rc=$?
expect tip-unrelated-edited 1 "edited shipped row: pins.txt:2 (in tip $tip): beta 1" "$rc" "$out"
out="$(gate_tip "$r" head)"; rc=$?
expect mode-refused 2 "GATE_SDK_APPEND_ONLY_BASE_MODE must be merge-base|tip (got 'head')" "$rc" "$out"

# --- under the tip mode a branch behind its base is held to the rows the base added since.
r="$(behind tip-behind)"
tip="$(git -C "$r" rev-parse --short=12 main)"
out="$(gate_tip "$r" tip)"; rc=$?
expect tip-behind-row 1 "edited shipped row: pins.txt:3 (in tip $tip): gamma 1" "$rc" "$out"
expect tip-behind-file 1 "edited shipped file: locked/two.sql (in tip $tip)" "$rc" "$out"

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

# --- the ledger grammars, over one topic branch whose base ships a ceiling in each row spelling: a
# bare count and one carrying a unit. Each case rewrites the index copy, judges it, and puts it back.
LEDGER="$SANDBOX/ledger.knobs"
grammar() { printf 'GATE_SDK_APPEND_ONLY_FILES[*.ceil] = %s\n' "$1" > "$LEDGER"; }
ledger() {  # ledger <text> — the gate over $r with w.ceil staged as <text>, then restored
    printf "$1" > "$r/w.ceil"; git -C "$r" add -A
    out="$(judge)"; rc=$?
    git -C "$r" reset -q --hard
}
judge() {
    ( cd "$r" && gate_env GATE_SDK_KNOB_FILE="$LEDGER" GATE_SDK_APPEND_ONLY_BASE=main && gate_run check-append-only-rows "$CHECKS" 2>&1 )
}
r="$SANDBOX/ledgers"
mkdir -p "$r"
git -C "$r" init -q -b main
printf '# words\n\n10 a.md\n20 my  page.md\n' > "$r/w.ceil"
printf '# bytes\n100cp a.md\n200cp b.md\n' > "$r/s.ceil"
commit "$r" base
git -C "$r" checkout -qb topic
mb="$(git -C "$r" rev-parse --short=12 main)"
for g in fall shrink; do
    grammar "$g"
    ledger '# words\n\n10 a.md\n20 my  page.md\n'
    expect "$g-held" 0 '; 2 shipped ledger(s): 4 row(s) at or under the count there, 0 gone, 0 new; 0 ledger(s) not there yet)' "$rc" "$out"
    ledger '20 my  page.md\n9 ./a.md\n'
    expect "$g-lowered-and-reordered" 0 'clean (' "$rc" "$out"
    ledger '10 a.md\n21 my  page.md\n'
    expect "$g-raised" 1 "raised ledger row: w.ceil:2 (merge base $mb held 20): 21 my  page.md" "$rc" "$out"
    expect "$g-raised-help" 1 'help: lower each named count' "$rc" "$out"
    refute "$g-raised-not-shipped-help" 'help: restore each named row' "$out"
    ledger '10 a.md\n'
    expect "$g-removed" 0 '3 row(s) at or under the count there, 1 gone' "$rc" "$out"
    ledger '5cp a.md\n'
    expect "$g-unit-changed" 1 "changed ledger unit: w.ceil:1 (merge base $mb held 10): 5cp a.md" "$rc" "$out"
    ledger '10 a.md\n9 a.md\n'
    expect "$g-duplicate" 3 "w.ceil:2: a second row for 'a.md', first listed at line 1" "$rc" "$out"
    ledger '10 a.md\nten b.md\n'
    expect "$g-malformed" 3 "w.ceil:2: 'ten b.md' is not a '<count> <path>' row" "$rc" "$out"
    ledger '160cp 135cp 1a5e2f94c9de\n'
    expect "$g-two-figures" 3 'a file with several figures on a row cannot be declared fall or shrink' "$rc" "$out"

    # a ledger new in this commit sets its counts, and one no run could judge is refused as it lands
    printf '7 a.md\n' > "$r/new.ceil"; git -C "$r" add -A; out="$(judge)"; rc=$?
    expect "$g-new-ledger" 0 '0 new; 1 ledger(s) not there yet)' "$rc" "$out"
    printf 'seven a.md\n' > "$r/new.ceil"; git -C "$r" add -A; out="$(judge)"; rc=$?
    expect "$g-new-ledger-malformed" 3 "new.ceil:1: 'seven a.md' is not a" "$rc" "$out"
    git -C "$r" reset -q --hard
    git -C "$r" rm -q w.ceil; out="$(judge)"; rc=$?
    expect "$g-ledger-deleted" 0 '2 row(s) at or under the count there, 2 gone' "$rc" "$out"
    git -C "$r" reset -q --hard
done
# a new row, and a renamed path, which reads as one row gone and one new at whatever count
grammar fall
ledger '10 a.md\n20 my  page.md\n99 c.md\n'
expect fall-new-row 0 '4 row(s) at or under the count there, 0 gone, 1 new' "$rc" "$out"
ledger '10 a.md\n99 my page renamed.md\n'
expect fall-renamed 0 '3 row(s) at or under the count there, 1 gone, 1 new' "$rc" "$out"
grammar shrink
ledger '10 a.md\n20 my  page.md\n1 c.md\n'
expect shrink-new-row 1 "new ledger row: w.ceil:3 (not in merge base $mb): 1 c.md" "$rc" "$out"
ledger '10 a.md\n20 my page renamed.md\n'
expect shrink-renamed 1 "new ledger row: w.ceil:2 (not in merge base $mb): 20 my page renamed.md" "$rc" "$out"
# a second glob of a looser grammar leaves the stricter one holding
printf 'GATE_SDK_APPEND_ONLY_FILES[w.ceil] = fall\n' >> "$LEDGER"
ledger '1 c.md\n'
expect shrink-outranks-fall 1 'new ledger row: w.ceil:1' "$rc" "$out"

# --- a merge: the base lowered a row after the topic branched, and the topic kept the old count. The
# merge in progress is held to the merge base it starts from; the merge commit is held to the base's
# tip, so the row it kept is raised. Taking the base's count is clean both times.
grammar fall
git -C "$r" checkout -q main
printf '5 a.md\n20 my  page.md\n' > "$r/w.ceil"; commit "$r" lowered
git -C "$r" checkout -q topic
printf '10 a.md\n19 my  page.md\n' > "$r/w.ceil"; commit "$r" topic
merge_as() {  # merge_as <text> — the merge of main with w.ceil resolved to <text>, judged before and after
    git -C "$r" -c user.name=t -c user.email=t@e.invalid merge -q --no-commit -X ours main >/dev/null 2>&1
    printf "$1" > "$r/w.ceil"; git -C "$r" add -A
    out="$(judge)"; rc=$?
    expect "$2-in-progress" 0 'clean (' "$rc" "$out"
    commit "$r" merged
    out="$(judge)"; rc=$?
}
merge_as '10 a.md\n19 my  page.md\n' merge-keeps
expect merge-keeps-old-count 1 "raised ledger row: w.ceil:1 (merge base $(git -C "$r" rev-parse --short=12 main) held 5): 10 a.md" "$rc" "$out"
git -C "$r" reset -q --hard HEAD~1
merge_as '5 a.md\n19 my  page.md\n' merge-takes
expect merge-takes-base-count 0 'clean (' "$rc" "$out"

# --- the index is what is judged, so a raise left unstaged is not read.
printf '99 a.md\n' > "$r/w.ceil"
out="$(judge)"; rc=$?
expect unstaged-raise-unread 0 'clean (' "$rc" "$out"

if [[ "$fails" -gt 0 ]]; then
    echo "check-append-only-rows.test.sh: $fails case(s) failed"
    exit 1
fi
echo "check-append-only-rows.test.sh: clean (the merge base read for a branch behind its base, an edited row and an edited file still red, a level branch, the unresolved-ref and no-merge-base refusals, an unrelated history and a branch behind its base under the tip mode and a third mode refused, the default base's fallback to the upstream then the sole remote's HEAD, the unmatched-glob refusal, the base directory holding no declared file, and the fall and shrink grammars over a raised, lowered, new, removed, renamed and repeated row and a changed unit, a new and a deleted ledger, and a merge — $cases cases)"
exit 0
