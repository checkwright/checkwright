#!/usr/bin/env bash
# spec: queue-kit/SPEC.md §The queue-shipped arm — the seeded history a crate unit test cannot reach:
# a live slug is unlanded; a done slug with no tag is unshipped with the stderr note; a tag after
# the landing ships it at the first release in version order, a tag off the knob ignored; a cleared
# slug stays shipped; a move back to a task section withdraws the landing and a second done move
# lands anew; a reused slug reads its new life; a `..`, absolute, subdirectory, foreign-directory
# or linked-directory spelling answers as the plain one does; an unknown slug, an absent queue file
# and an empty knob refuse at 2, as does a run outside a work tree; no git, an unreadable queue
# file, a history read git fails and a shallow cut above the landing exit 3; --json prints each
# state's document.
#
# Run by the --run-gate-tests arm (any <tests-dir>/*.test.sh; must exit 0).
set -uo pipefail
source "$(dirname "${BASH_SOURCE[0]}")/../../gate-sdk/lib/test-hermetic.sh"

SANDBOX="$(mktemp -d)"
OUTSIDE="$(mktemp -d)"
SHALLOW="$(mktemp -d)"
NOGIT="$(mktemp -d)"
trap 'rm -rf "$SANDBOX" "$OUTSIDE" "$SHALLOW" "$NOGIT"' EXIT

fails=0
checks=0
note() { echo "  FAIL [$1]: $2"; fails=$((fails + 1)); }

REPO="$SANDBOX/repo"
git init -q "$REPO"
git -C "$REPO" config user.email seed@example.invalid
git -C "$REPO" config user.name Seed
: >"$SANDBOX/config.knobs"
export QUEUE_KIT_KNOB_FILE="$SANDBOX/config.knobs"

queue() {  # $1 = the New Features block, $2 = the done lines
    cat >"$REPO/TASK-QUEUE.md" <<EOF
# TASK-QUEUE.md

## Iteration: seeded

## New Features
$1
## Technical Debt

## Deferred

## Done
$2

## Lessons Learned
EOF
}

entry() { printf '\n### %s\n\nthe %s entry.\n' "$1" "$1"; }

commit() { git -C "$REPO" add TASK-QUEUE.md && git -C "$REPO" commit -q -m "$1" && git -C "$REPO" rev-parse HEAD; }

arm() { ( cd "${AT:-$REPO}" && gate_arm_run --emit-queue-shipped "$@" 2>"$SANDBOX/stderr" ); }

expect() {  # $1 = case, $2 = expected exit, $3 = expected stdout, $4.. = the arm's argv
    local name="$1" want_rc="$2" want="$3" out rc
    shift 3
    checks=$((checks + 1))
    out="$(arm "$@")"; rc=$?
    [[ "$rc" -eq "$want_rc" && "$out" == "$want" ]] \
        || note "$name" "exit $rc and '$out', wanted exit $want_rc and '$want'; stderr: $(cat "$SANDBOX/stderr")"
}

# --- the lives: s-ship lands and ships, s-back returns to a task section, s-reuse ships and is filed again.
queue "$(entry s-ship; entry s-back; entry s-reuse; entry s-live)" ''
commit "file the four" >/dev/null
queue "$(entry s-live)" "- s-ship
- s-back
- s-reuse"
landed="$(commit "land three")"
short="${landed:0:8}"

expect live 0 "s-live unlanded" s-live
expect untagged 0 "s-ship unshipped $short" s-ship
checks=$((checks + 1))
grep -qxF 'note: no tag matches *; fetch tags to judge shipment' "$SANDBOX/stderr" \
    || note untagged-note "no tag printed no stderr note: $(cat "$SANDBOX/stderr")"
expect json-unshipped 0 "{\"contract\":\"1.0.0\",\"landed\":\"$landed\",\"slug\":\"s-ship\",\"state\":\"unshipped\",\"tag\":null}" s-ship --json
checks=$((checks + 1))
[[ -s "$SANDBOX/stderr" ]] && note json-note "--json printed the stderr note: $(cat "$SANDBOX/stderr")"

git -C "$REPO" tag v1.10.0
git -C "$REPO" tag v1.9.0
git -C "$REPO" tag aaa-snapshot
expect shipped-any 0 "s-ship shipped-in aaa-snapshot $short" s-ship
printf 'QUEUE_KIT_RELEASE_TAGS[] = v*\n' >"$SANDBOX/config.knobs"
expect shipped-version-order 0 "s-ship shipped-in v1.9.0 $short" s-ship
expect json-shipped 0 "{\"contract\":\"1.0.0\",\"landed\":\"$landed\",\"slug\":\"s-ship\",\"state\":\"shipped\",\"tag\":\"v1.9.0\"}" s-ship --json
expect json-unlanded 0 '{"contract":"1.0.0","landed":null,"slug":"s-live","state":"unlanded","tag":null}' s-live --json

queue "$(entry s-live; entry s-back)" ''
commit "clear done, return s-back to a task section" >/dev/null
expect cleared 0 "s-ship shipped-in v1.9.0 $short" s-ship
expect withdrawn 0 "s-back unlanded" s-back

queue "$(entry s-live; entry s-reuse)" "- s-back"
again="$(commit "land s-back again, file s-reuse anew")"
expect relanded 0 "s-back unshipped ${again:0:8}" s-back
expect reused 0 "s-reuse unlanded" s-reuse

# --- the operand's spelling decides nothing: the file's own tree and its path there answer.
mkdir -p "$REPO/sub"
expect dotdot 0 "s-back unshipped ${again:0:8}" s-back ../repo/TASK-QUEUE.md
expect absolute 0 "s-back unshipped ${again:0:8}" s-back "$REPO/TASK-QUEUE.md"
AT="$REPO/sub" expect subdir 0 "s-back unshipped ${again:0:8}" s-back ../TASK-QUEUE.md
AT="$OUTSIDE" expect foreign-dir 0 "s-back unshipped ${again:0:8}" s-back "$REPO/TASK-QUEUE.md"
if [[ "${OSTYPE:-}" != msys* && "${OSTYPE:-}" != cygwin* ]]; then
    ln -s "$REPO" "$OUTSIDE/linked"
    AT="$OUTSIDE" expect linked-dir 0 "s-back unshipped ${again:0:8}" s-back "$OUTSIDE/linked/TASK-QUEUE.md"
fi

# --- the refusals at 2.
expect unknown 2 "" s-nowhere
expect json-refused 2 '{"contract":"1.0.0","error":"refused"}' s-nowhere --json
expect absent-file 2 "" s-live "$REPO/GONE.md"
printf 'QUEUE_KIT_RELEASE_TAGS =\n' >"$SANDBOX/config.knobs"
expect empty-knob 2 "" s-ship
checks=$((checks + 1))
grep -qF 'QUEUE_KIT_RELEASE_TAGS' "$SANDBOX/stderr" || note empty-knob-names "the refusal did not name the knob: $(cat "$SANDBOX/stderr")"
: >"$SANDBOX/config.knobs"
cp "$REPO/TASK-QUEUE.md" "$OUTSIDE/TASK-QUEUE.md"
checks=$((checks + 1))
out="$( cd "$OUTSIDE" && gate_arm_run --emit-queue-shipped s-live "$OUTSIDE/TASK-QUEUE.md" 2>&1 )"; rc=$?
[[ "$rc" -eq 2 ]] || note outside "a run outside a work tree exited $rc rather than 2: $out"

# --- the failures at 3.
checks=$((checks + 1))
bin="$(source "$GATE_SDK_TEST_LIB_DIR/gate.sh" && gate_native_bin)"
out="$( cd "$REPO" && PATH="$NOGIT" "$bin" --emit-queue-shipped s-live 2>&1 )"; rc=$?
[[ "$rc" -eq 3 ]] || note no-git "a run with no git on the path exited $rc rather than 3: $out"
if [[ "$(id -u)" != 0 && "${OSTYPE:-}" != msys* && "${OSTYPE:-}" != cygwin* ]]; then
    cp "$REPO/TASK-QUEUE.md" "$SANDBOX/locked.md"
    chmod 000 "$SANDBOX/locked.md"
    expect unreadable 3 "" s-live "$SANDBOX/locked.md"
    chmod 600 "$SANDBOX/locked.md"
fi
GIT_CONFIG_COUNT=1 GIT_CONFIG_KEY_0=log.date GIT_CONFIG_VALUE_0=bogus expect failed-log 3 "" s-live

git clone -q --depth 1 "file://$REPO" "$SHALLOW/clone"
checks=$((checks + 1))
out="$( cd "$SHALLOW/clone" && gate_arm_run --emit-queue-shipped s-back 2>&1 )"; rc=$?
[[ "$rc" -eq 3 ]] && grep -qF 'git fetch --unshallow' <<<"$out" \
    || note shallow "a landing past the shallow boundary exited $rc or named no unshallow: $out"
checks=$((checks + 1))
out="$( cd "$SHALLOW/clone" && gate_arm_run --emit-queue-shipped s-live 2>&1 )"; rc=$?
[[ "$rc" -eq 0 && "$out" == "s-live unlanded" ]] \
    || note shallow-settled "a live slug in a shallow clone exited $rc rather than answering: $out"

if [[ "$fails" -gt 0 ]]; then
    echo "queue-shipped.test.sh: $fails case(s) failed"
    exit 1
fi
echo "queue-shipped.test.sh: clean (unlanded, unshipped with its note, shipped at the first version-ordered tag the knob matches, a cleared slug still shipped, a withdrawn landing and a relanding, a reused slug, each operand spelling, refusals at 2, no git, an unreadable file, a failed history read and a shallow cut at 3, and each --json document; $checks checks)"
exit 0
