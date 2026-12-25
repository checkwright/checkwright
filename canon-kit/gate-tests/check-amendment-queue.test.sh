#!/usr/bin/env bash
# spec: canon-kit/SPEC.md §check-amendment-queue — the absent-queue clean and the wrong-kind refusal,
# arms the pair cannot spell: its good/ holds a queue, and exit 3 has no pair spelling
#
# Run by the --run-gate-tests arm (any <tests-dir>/*.test.sh; must exit 0).
set -uo pipefail
source "$(dirname "${BASH_SOURCE[0]}")/../../gate-sdk/lib/test-hermetic.sh"

DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
SANDBOX="$(mktemp -d)"
trap 'chmod -R u+rwX "$SANDBOX" 2>/dev/null; rm -rf "$SANDBOX"' EXIT

fails=0

check_case() {  # $1=label  $2=want-rc  $3=want-substring  $4=queue path
    local label="$1" want="$2" sub="$3" queue="$4"
    local out rc
    out="$(cd "$SANDBOX" && gate_run check-amendment-queue "$DIR/checks" "$queue" "$SANDBOX" 2>&1)"
    rc=$?
    if [[ "$rc" -ne "$want" ]]; then
        echo "  FAIL [$label]: want exit $want, got $rc -- $out"; fails=$((fails + 1)); return
    fi
    if ! grep -qF -- "$sub" <<<"$out"; then
        echo "  FAIL [$label]: exit $rc OK but output lacks '$sub':"; printf '    %s\n' "$out"
        fails=$((fails + 1))
    fi
}

check_case "absent-queue-is-not-applicable" 0 "clean (not applicable: no queue file at" "$SANDBOX/TASK-QUEUE.md"

mkdir -p "$SANDBOX/dirqueue"
check_case "non-file-queue-fails-closed" 3 "not a file" "$SANDBOX/dirqueue"

ln -s "$SANDBOX/gone.md" "$SANDBOX/danglingqueue" 2>/dev/null
if [[ -L "$SANDBOX/danglingqueue" ]]; then
    check_case "dangling-link-queue-fails-closed" 3 "not a file" "$SANDBOX/danglingqueue"
fi

# spec: canon-kit/SPEC.md §check-amendment-queue — the corpus where another repository holds the queue:
# its amendments and the subject's read as one set, in both directions and under arm (e).
new_pair() {  # $1=the project's directory; sets project, work and top
    rm -rf "$SANDBOX/pair"
    work="$SANDBOX/pair/work"; project="$1"
    mkdir -p "$work" "$project"
    git init -q "$work"; git init -q "$project"
    top="$(git -C "$project" rev-parse --show-toplevel)"
}
write_pair_queue() {  # $1..=one [spec:] ref per entry
    { printf '%s\n' '# TASK-QUEUE.md' '' '## New Features' ''
      local n=0 ref
      for ref in "$@"; do
          n=$((n + 1)); printf '%s\n' "### entry-$n" '' "[spec: $ref]" '' 'its body.' ''
      done
      printf '%s\n' '## Technical Debt' '' '## Deferred' '' '## Done'; } >"$project/TASK-QUEUE.md"
}
write_amendment() {  # $1=path  $2=body line
    mkdir -p "$(dirname "$1")"; printf '%s\n' '# SPEC amendment' '' "$2" >"$1"
}
pair_case() {  # $1=label  $2=want-rc  $3=want-substring  $4=want its lines  $5..=queue and root operands
    local label="$1" want="$2" sub="$3" count="$4" out rc n; shift 4
    out="$(cd "$work" && gate_env GATE_SDK_PROJECT="$project" && gate_run check-amendment-queue "$DIR/checks" "$@" 2>&1)"; rc=$?
    n="$(grep -cF -- "$sub" <<<"$out")"
    [[ "$rc" -eq "$want" && "$n" -eq "$count" ]] \
        || { echo "  FAIL [$label]: want exit $want naming '$sub' on $count line(s), got $rc, $n line(s) -- $out"; fails=$((fails + 1)); }
}

new_pair "$SANDBOX/pair/project"
write_amendment "$project/SPEC-held.md" 'prose.'
write_amendment "$project/comp/SPEC-path.md" 'prose.'
write_pair_queue SPEC-held.md comp/SPEC-path.md
pair_case "holder-amendments-pair" 0 "AMENDMENT-QUEUE: clean" 1
write_amendment "$work/SPEC-own.md" 'prose.'
write_amendment "$work/tool/SPEC-far.md" 'prose.'
write_pair_queue SPEC-held.md comp/SPEC-path.md SPEC-own.md tool/SPEC-far.md
pair_case "both-trees-pair" 0 "AMENDMENT-QUEUE: clean" 1
write_amendment "$project/SPEC-held.md" 'reads SPEC-own.md and tool/SPEC-far.md.'
write_amendment "$work/SPEC-own.md" 'reads SPEC-held.md and comp/SPEC-path.md.'
pair_case "cited-across" 0 "AMENDMENT-QUEUE: clean" 1
write_amendment "$project/SPEC-held.md" 'reads SPEC-gone.md and comp/SPEC-gone.md.'
pair_case "holder-citation-dangles" 1 "$top/SPEC-held.md:3: cites SPEC-gone.md, which names no file" 1
pair_case "holder-path-citation-dangles" 1 "$top/SPEC-held.md:3: cites comp/SPEC-gone.md, which names no file" 1
write_amendment "$project/SPEC-held.md" 'prose.'
write_pair_queue comp/SPEC-path.md SPEC-own.md tool/SPEC-far.md
pair_case "unpaired-in-holder" 1 "amendment on disk with no queue entry: $top/SPEC-held.md" 1
write_pair_queue SPEC-held.md comp/SPEC-path.md tool/SPEC-far.md
pair_case "unpaired-in-subject" 1 "amendment on disk with no queue entry: ./SPEC-own.md" 1
write_pair_queue SPEC-held.md comp/SPEC-path.md SPEC-own.md tool/SPEC-far.md SPEC-gone.md comp/SPEC-gone.md
pair_case "ref-in-neither" 1 "[spec: SPEC-gone.md] but no amendment file named SPEC-gone.md exists on disk, under the working directory or $top" 1
pair_case "path-ref-in-neither" 1 "[spec: comp/SPEC-gone.md] but no such file exists at that path, under the working directory or $top" 1
write_pair_queue SPEC-held.md SPEC-own.md
pair_case "an-operand-has-no-holder" 1 "[spec: SPEC-held.md] but no amendment file named SPEC-held.md exists on disk" 1 "$project/TASK-QUEUE.md"

# One repository nested in the other: each amendment is read once, by the tree that holds it.
new_pair "$SANDBOX/pair/work/state"
write_amendment "$project/SPEC-held.md" 'prose.'
write_amendment "$project/templates/SPEC-shown.md" 'prose.'
write_pair_queue SPEC-held.md
pair_case "nested-holder-pairs" 0 "AMENDMENT-QUEUE: clean" 1
write_pair_queue
pair_case "nested-holder-is-read-once" 1 "SPEC-held.md (expected" 1
pair_case "nested-holder-is-named" 1 "no queue entry: $top/SPEC-held.md" 1
new_pair "$SANDBOX/pair"
write_amendment "$work/SPEC-own.md" 'prose.'
write_pair_queue
pair_case "nested-subject-is-read-once" 1 "SPEC-own.md (expected" 1
pair_case "nested-subject-is-named" 1 "no queue entry: ./SPEC-own.md" 1

# The holder's own path decides nothing, and its prunes are read from its own root.
new_pair "$SANDBOX/pair/templates/project"
write_amendment "$project/SPEC-held.md" 'prose.'
write_amendment "$project/vendored/SPEC-theirs.md" 'prose.'
write_pair_queue SPEC-held.md
export GATE_SDK_PRUNE_PATHS=vendored
pair_case "holder-under-templates-and-its-prunes" 0 "AMENDMENT-QUEUE: clean" 1
unset GATE_SDK_PRUNE_PATHS

# A project whose repository git cannot read refuses, never read as no holder.
new_pair "$SANDBOX/pair/project"
rm -rf "$project/.git"
echo "gitdir: $SANDBOX/gone" >"$project/.git"
write_pair_queue
pair_case "broken-holder-fails-closed" 3 "marks a repository" 1

# A tree of the pair that cannot be walked refuses: the refs can all resolve in the other one, so
# neither set, read as empty, would show its orphan.
sealed_case() {  # $1=label  $2=want-rc  $3=want-substring  $4=directory sealed for the run  $5..=operands
    local label="$1" want="$2" sub="$3" dir="$4"; shift 4
    mkdir -p "$dir"; chmod 000 "$dir"
    if ls "$dir" >/dev/null 2>&1; then
        echo "  SKIP [$label]: this user walks a 0000 directory, as root does"
    else
        pair_case "$label" "$want" "$sub" 1 "$@"
    fi
    chmod 755 "$dir"
}
new_pair "$SANDBOX/pair/project"
write_amendment "$project/SPEC-held.md" 'prose.'
write_amendment "$work/SPEC-own.md" 'prose.'
write_pair_queue SPEC-own.md
pair_case "orphan-in-holder" 1 "no queue entry: $top/SPEC-held.md" 1
sealed_case "orphan-in-unwalkable-holder-fails-closed" 3 "cannot read directory" "$project/sealed"
write_pair_queue SPEC-held.md
pair_case "orphan-in-subject" 1 "no queue entry: ./SPEC-own.md" 1
sealed_case "orphan-in-unwalkable-subject-fails-closed" 3 "cannot read directory" "$work/sealed"
sealed_case "one-unwalkable-tree-stays-best-effort" 1 "no amendment file named SPEC-held.md exists on disk" "$work/sealed" "$project/TASK-QUEUE.md"

# A project directory in no work tree is no holder: its amendments are not read.
new_pair "$SANDBOX/pair/project"
rm -rf "$project/.git"
write_amendment "$project/SPEC-held.md" 'prose.'
write_pair_queue
pair_case "no-work-tree-is-no-holder" 0 "AMENDMENT-QUEUE: clean" 1
write_pair_queue SPEC-held.md
pair_case "no-work-tree-resolves-nothing" 1 "[spec: SPEC-held.md] but no amendment file named SPEC-held.md exists on disk" 1

if [[ "$fails" -gt 0 ]]; then
    echo "check-amendment-queue.test.sh: $fails case(s) failed"
    exit 1
fi
echo "check-amendment-queue.test.sh: clean (an absent queue is not applicable; a queue path naming a directory or a dangling link refuses; the queue holder's amendments and the subject's pair, resolve and are cited as one set, each read once, and a tree of the two that cannot be walked refuses)"
exit 0
