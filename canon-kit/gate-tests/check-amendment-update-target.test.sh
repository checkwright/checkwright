#!/usr/bin/env bash
# Behavioral test of the arms the one-pair good/bad harness cannot spell: the
# three fail-closed exits and the empty-corpus clean. A pair asserts one exit
# code per case dir, so exit 2 has no pair spelling at all, and the
# no-amendment clean needs a case dir with no amendment in it — which the pair's
# own good/ cannot also be.
#
# Run by the --run-gate-tests arm (any <tests-dir>/*.test.sh; must exit 0).
set -uo pipefail
source "$(dirname "${BASH_SOURCE[0]}")/../../gate-sdk/lib/test-hermetic.sh"

DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"   # canon-kit/
SANDBOX="$(mktemp -d)"
trap 'chmod -R u+rwX "$SANDBOX" 2>/dev/null; rm -rf "$SANDBOX"' EXIT

fails=0

check_case() {  # $1=label  $2=want-rc  $3=want-substring  $4=scan root
    local label="$1" want="$2" sub="$3" root="$4"
    local out rc
    out="$(cd "$SANDBOX" && gate_run check-amendment-update-target "$DIR/checks" "$root" 2>&1)"
    rc=$?
    if [[ "$rc" -ne "$want" ]]; then
        echo "  FAIL [$label]: want exit $want, got $rc -- $out"; fails=$((fails + 1)); return
    fi
    if [[ -n "$sub" ]] && ! grep -qF -- "$sub" <<<"$out"; then
        echo "  FAIL [$label]: exit $rc OK but output lacks '$sub':"; printf '    %s\n' "$out"
        fails=$((fails + 1))
    fi
}

# An empty corpus is clean, and it is the state a fresh consumer installs into.
# It is *only* safe to call clean because the finder below refuses rather than
# returning empty when the walk fails.
mkdir -p "$SANDBOX/empty"
check_case "no-amendment-is-clean" 0 "clean (not applicable: no amendment" "$SANDBOX/empty"

# A scan root that is not a directory at all.
mkdir -p "$SANDBOX/notdir"
: >"$SANDBOX/notdir/file"
check_case "non-directory-root-fails-closed" 2 "not a directory" "$SANDBOX/notdir/file"

# An amendment listing update targets with no delta section: every entry is
# unowned and the gate cannot say which arm to blame, so it refuses.
mkdir -p "$SANDBOX/nowhat"
cat >"$SANDBOX/nowhat/SPEC-x.md" <<'EOF'
# SPEC amendment: x

## Existing sections updated

- **component/SPEC.md** — an update target in an amendment with no deltas.
EOF
check_case "updated-without-what-changes-fails-closed" 3 "but no '## What changes'" "$SANDBOX/nowhat"

# The two permission-shaped refusals. A tree where the sandbox owner can read
# what it just made unreadable proves nothing, so each is probed before it is
# asserted rather than assumed to hold for whoever runs this.
mkdir -p "$SANDBOX/unread"
printf '%s\n' '# SPEC amendment: y' >"$SANDBOX/unread/SPEC-y.md"
chmod 000 "$SANDBOX/unread/SPEC-y.md"
if cat "$SANDBOX/unread/SPEC-y.md" >/dev/null 2>&1; then
    echo "  SKIP [unreadable-amendment-fails-closed]: this user reads a 0000 file"
else
    check_case "unreadable-amendment-fails-closed" 3 "cannot read" "$SANDBOX/unread"
fi

mkdir -p "$SANDBOX/unwalk/sub"
chmod 000 "$SANDBOX/unwalk/sub"
if ls "$SANDBOX/unwalk/sub" >/dev/null 2>&1; then
    echo "  SKIP [unwalkable-root-fails-closed]: this user walks a 0000 directory"
else
    # The divergence from check-amendment-queue's one-tree finder, executable:
    # an empty amendment set hides every violation here, so the walk refuses.
    check_case "unwalkable-root-fails-closed" 3 "cannot read directory" "$SANDBOX/unwalk"
fi

# spec: canon-kit/SPEC.md §check-amendment-update-target — the corpus where another repository holds the
# queue: the holder's amendments are read beside the subject's, each once, with no queue file needed
new_pair() {  # $1=the project's directory; sets project, work and top
    chmod -R u+rwX "$SANDBOX/pair" 2>/dev/null; rm -rf "$SANDBOX/pair"
    work="$SANDBOX/pair/work"; project="$1"
    mkdir -p "$work" "$project"
    git init -q "$work"; git init -q "$project"
    top="$(git -C "$project" rev-parse --show-toplevel)"
}
write_amendment() {  # $1=path  $2=the delta its one target cites
    printf '%s\n' '# SPEC amendment' '' '## What changes' '' '### (1) one' '' '## Existing sections updated' '' \
        "- **component/SPEC.md** — a target (delta $2)." >"$1"
}
pair_case() {  # $1=label  $2=want-rc  $3=want-substring  $4..=root operand
    local label="$1" want="$2" sub="$3" out rc n; shift 3
    out="$(cd "$work" && gate_env GATE_SDK_PROJECT="$project" && gate_run check-amendment-update-target "$DIR/checks" "$@" 2>&1)"; rc=$?
    n="$(grep -cF -- "$sub" <<<"$out")"
    [[ "$rc" -eq "$want" && "$n" -eq 1 ]] \
        || { echo "  FAIL [$label]: want exit $want naming '$sub' once, got $rc, $n line(s) -- $out"; fails=$((fails + 1)); }
}

new_pair "$SANDBOX/pair/project"
write_amendment "$work/SPEC-own.md" 1
write_amendment "$project/SPEC-held.md" 1
pair_case "both-trees-are-read" 0 "clean (2 amendment(s), 2 delta(s) defined; 2 update target(s)"
write_amendment "$project/SPEC-held.md" 2
pair_case "fault-in-holder" 1 "$top/SPEC-held.md:9: cites delta 2"
pair_case "an-operand-has-no-holder" 0 "clean (1 amendment(s)" .
write_amendment "$project/SPEC-held.md" 1
write_amendment "$work/SPEC-own.md" 2
pair_case "fault-in-subject" 1 "  SPEC-own.md:9: cites delta 2"

mkdir -p "$project/sub"
chmod 000 "$project/sub"
if ls "$project/sub" >/dev/null 2>&1; then
    echo "  SKIP [unwalkable-holder-fails-closed]: this user walks a 0000 directory"
else
    pair_case "unwalkable-holder-fails-closed" 3 "cannot read directory"
fi

new_pair "$SANDBOX/pair/work/state"
write_amendment "$project/SPEC-held.md" 2
pair_case "nested-holder-is-read-once" 1 "$top/SPEC-held.md:9: cites delta 2"
write_amendment "$project/SPEC-held.md" 1
pair_case "nested-holder-is-counted-once" 0 "clean (1 amendment(s)"
new_pair "$SANDBOX/pair"
write_amendment "$work/SPEC-own.md" 1
pair_case "nested-subject-is-counted-once" 0 "clean (1 amendment(s)"

new_pair "$SANDBOX/pair/project"
rm -rf "$project/.git"
write_amendment "$project/SPEC-held.md" 2
pair_case "no-work-tree-is-no-holder" 0 "clean (not applicable: no amendment"

# The holder is found through the queue path's directory, the queue file itself standing or not.
new_pair "$SANDBOX/pair/project"
write_amendment "$project/SPEC-held.md" 2
mkdir -p "$project/planning"
export CANON_KIT_QUEUE_FILE=planning/TASK-QUEUE.md
pair_case "absent-queue-in-a-standing-directory" 1 "$top/SPEC-held.md:9: cites delta 2"
unset CANON_KIT_QUEUE_FILE

if [[ "$fails" -gt 0 ]]; then
    echo "check-amendment-update-target.test.sh: $fails case(s) failed"
    exit 1
fi
echo "check-amendment-update-target.test.sh: clean (an empty corpus is clean; a bad root, an unreadable amendment and an update-target section with no deltas each refuse; the queue holder's amendments are read beside the subject's, each once, and a holder that cannot be walked refuses)"
exit 0
