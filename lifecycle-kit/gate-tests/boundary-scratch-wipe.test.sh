#!/usr/bin/env bash
# spec: lifecycle-kit/SPEC.md §bin/enter-stage.sh — the boundary scratch wipe end-to-end through a sandboxed enter-stage: the iteration-boundary entry deletes the scratch dir's members, keeps the .gitkeep, self-ignore .gitignore and lead-journal kit invariants and every child a LIFECYCLE_KIT_BOUNDARY_PRESERVE name or glob matches whole at the scratch root only (a spared directory whole, a nested keep-name deleted with its ancestors), names the wiped set by immediate child rather than by the nested paths deleted to remove it, names each non-root keep-list entry in its report, raises the undisposed-journal advisory without blocking for every prior segment while exempting the live lead's, and a non-boundary entry wipes no scratch at all
set -uo pipefail
source "$(dirname "${BASH_SOURCE[0]}")/../../gate-sdk/lib/test-hermetic.sh"

# spec: lifecycle-kit/SPEC.md §bin/enter-stage.sh — the second sanctioned caller: this harness
# drives the arm from a non-git sandbox cwd, which bin/run-gates.sh refuses by design (it cds to
# the git toplevel and a `mktemp -d` is no repository), so it resolves the binary through
# gate_arm_run rather than through that front-end.
SANDBOX="$(mktemp -d)"
trap 'rm -rf "$SANDBOX"' EXIT

fails=0
note() { echo "  FAIL [$1]: $2"; fails=$((fails + 1)); }

seed() {  # $1=sandbox subdir; writes a boundary-ready consumer with a populated scratch dir
    local sb="$1"
    mkdir -p "$sb/.workflow" "$sb/scratch/doomed-sub" "$sb/scratch/mixed-sub" "$sb/scratch/x/y" "$sb/scratch/kept-dir/deep"
    cat >"$sb/TASK-QUEUE.md" <<'EOF'
# TASK-QUEUE.md

## Iteration: demo-iteration

---

## New Features

## Technical Debt

## Done
EOF
    cat >"$sb/.workflow/WORKFLOW-STATE.txt" <<'EOF'
# contract: lifecycle-kit/SPEC.md §check-stage-evidence

---

demo-iteration scope aaaaaaaa 2026-06-01 none
demo-iteration build bbbbbbbb 2026-06-02 none
demo-iteration validate cccccccc 2026-06-03 none
demo-iteration close dddddddd 2026-06-04 none
EOF
    cat >"$sb/lifecycle-config.knobs" <<'EOF'
LIFECYCLE_KIT_BOUNDARY_PRESERVE[] = keep-me
LIFECYCLE_KIT_BOUNDARY_PRESERVE[] = kept-dir
LIFECYCLE_KIT_BOUNDARY_PRESERVE[] = mixed-sub/keep-me
LIFECYCLE_KIT_BOUNDARY_PRESERVE[] = record-*.green
LIFECYCLE_KIT_BOUNDARY_PRESERVE[] = globbed-sub/*
EOF
    mkdir -p "$sb/scratch/globbed-sub"
    printf 'live\n'   >"$sb/scratch/record-0f1e.green"
    printf 'stale\n'  >"$sb/scratch/record-0f1e.greenish"
    printf 'stale\n'  >"$sb/scratch/old-record-0f1e.green"
    printf 'stale\n'  >"$sb/scratch/globbed-sub/member"
    : >"$sb/scratch/.gitkeep"
    printf 'live\n'   >"$sb/scratch/keep-me"
    printf 'stale\n'  >"$sb/scratch/doomed.log"
    printf 'stale\n'  >"$sb/scratch/doomed-sub/nested.txt"
    printf 'stale\n'  >"$sb/scratch/mixed-sub/keep-me"
    : >"$sb/scratch/x/y/.gitkeep"
    printf 'live\n'   >"$sb/scratch/kept-dir/deep/file"
    cat >"$sb/scratch/lead-journal.md" <<'EOF'
# lead journal

## batch roster and tiering

prose the next lead would have to re-derive
EOF
}

run_enter() {  # $1=sandbox subdir  $2=stage
    ( cd "$1" && gate_env LIFECYCLE_KIT_KNOB_FILE="$1/lifecycle-config.knobs" \
                          GATE_SDK_TMP_DIR=scratch \
                          LIFECYCLE_KIT_SESSION_ID=deadbeef01 \
        && gate_arm_run --enter-stage "$2" 2>&1 )
}

# --- the boundary entry wipes, keeping the invariant and the keep-list ---
bnd="$SANDBOX/boundary"
seed "$bnd"
out="$(run_enter "$bnd" scope)"; rc=$?
[[ "$rc" -eq 0 ]] || note boundary-entry "want exit 0, got $rc -- $out"

[[ -f "$bnd/scratch/.gitkeep" ]]           || note keep-invariant ".gitkeep was deleted (kit invariant)"
[[ "$(cat "$bnd/scratch/.gitignore" 2>/dev/null)" == "*" ]] || note self-ignore "the scratch dir's self-ignore was not written or was wiped (kit invariant)"
[[ -f "$bnd/scratch/keep-me" ]]           || note keep-listed "the PRESERVE member was deleted"
[[ -e "$bnd/scratch/mixed-sub" ]]          && note wipe-nested-name "a keep-list basename below the scratch root was spared"
[[ -e "$bnd/scratch/x" ]]                  && note wipe-nested-gitkeep "a nested .gitkeep kept its ancestors alive"
[[ -f "$bnd/scratch/kept-dir/deep/file" ]] || note keep-dir-whole "a spared root directory was descended and emptied"
[[ -f "$bnd/scratch/record-0f1e.green" ]]  || note keep-glob "a child a PRESERVE glob matches was deleted"
[[ -e "$bnd/scratch/record-0f1e.greenish" || -e "$bnd/scratch/old-record-0f1e.green" ]] && note wipe-glob-near "a child a PRESERVE glob matches only in part was spared"
[[ -e "$bnd/scratch/globbed-sub" ]]        && note wipe-glob-path "a PRESERVE glob below the scratch root spared something"
[[ -e "$bnd/scratch/doomed.log" ]]        && note wipe-file "an unlisted scratch file survived"
[[ -e "$bnd/scratch/doomed-sub" ]]         && note wipe-dir "an all-unlisted subdirectory survived"
[[ -d "$bnd/scratch" ]]                    || note wipe-dir-self "the scratch dir itself was removed (members, not the dir)"

grep -qF 'boundary-wiped from scratch' <<<"$out" || note report "the boundary report names no wiped set: $out"
grep -qF 'doomed.log' <<<"$out"                  || note report-member "the report does not name the wiped file: $out"
wiped_line="$(grep -F 'boundary-wiped' <<<"$out")"
grep -qE 'scratch/keep-me( |$)' <<<"$wiped_line" && note report-kept "the report names a kept member as wiped: $out"
grep -qF 'kept-dir' <<<"$wiped_line"             && note report-kept-dir "the report names the spared directory as wiped: $out"
grep -qF 'scratch/x' <<<"$wiped_line"            || note report-nested "the report does not name the wiped x/ subtree by its own immediate name: $out"
grep -qF 'scratch/x/y/.gitkeep' <<<"$wiped_line" && note report-nested-leak "the report names a nested path rather than the immediate child that owns it: $out"
grep -qF 'nested.txt' <<<"$wiped_line"           && note report-nested-file "the report names a file below an immediate child rather than the child itself: $out"
grep -qF "boundary-preserve entry 'mixed-sub/keep-me' is not a scratch-root name" <<<"$out" || note report-non-root "the non-root keep-list entry was not named: $out"
grep -qF "boundary-preserve entry 'globbed-sub/*' is not a scratch-root name" <<<"$out" || note report-non-root-glob "the non-root keep-list glob was not named: $out"
grep -qF "boundary-preserve entry 'record-" <<<"$out" && note report-root-glob "a scratch-root glob was named as sparing nothing: $out"
grep -qF 'boundary-wipe could not remove' <<<"$out" && note report-failed "a clean wipe reported a failed removal: $out"

# the lead journal is a kit invariant this consumer's keep-list never names, and an undisposed
# one is announced with its headings rather than refused
[[ -f "$bnd/scratch/lead-journal.md" ]]          || note lead-journal-invariant "the lead journal was deleted though no keep-list names it"
grep -qF 'lead-journal.md' <<<"$out"             || note lead-journal-advisory "no undisposed-journal advisory: $out"
grep -qF '## batch roster and tiering' <<<"$out" || note lead-journal-headings "the advisory printed no headings: $out"

# --- a non-boundary entry wipes no scratch ---
non="$SANDBOX/nonboundary"
seed "$non"
before="$(find "$non/scratch" | sort)"
out="$(run_enter "$non" build)"; rc=$?
[[ "$rc" -eq 0 ]] || note nonboundary-entry "want exit 0, got $rc -- $out"
after="$(find "$non/scratch" ! -path "$non/scratch/.gitignore" | sort)"
[[ "$before" == "$after" ]] || note nonboundary-scratch "a non-boundary entry changed the scratch dir beyond its self-ignore"
[[ -f "$non/scratch/.gitignore" ]] || note nonboundary-self-ignore "a stamping entry left the scratch dir without its self-ignore"
grep -qF 'boundary-wiped' <<<"$out" && note nonboundary-report "a non-boundary entry reported a wipe: $out"

# --- an unset keep-list still spares the invariant ---
def="$SANDBOX/default-knob"
seed "$def"
: >"$def/lifecycle-config.knobs"
out="$(run_enter "$def" scope)"; rc=$?
[[ "$rc" -eq 0 ]] || note default-entry "want exit 0, got $rc -- $out"
[[ -f "$def/scratch/.gitkeep" ]] || note default-invariant ".gitkeep was deleted under an empty keep-list"
[[ -e "$def/scratch/keep-me" ]]  && note default-wipe "an unset keep-list spared a member anyway"
[[ -f "$def/scratch/lead-journal.md" ]] || note default-lead-journal "the lead journal was deleted under an empty keep-list (kit invariant, not config)"

# --- a disposed journal survives and raises nothing ---
dis="$SANDBOX/disposed"
seed "$dis"
printf 'DISPOSED\n' >>"$dis/scratch/lead-journal.md"
out="$(run_enter "$dis" scope)"; rc=$?
[[ "$rc" -eq 0 ]] || note disposed-entry "want exit 0, got $rc -- $out"
[[ -f "$dis/scratch/lead-journal.md" ]] || note disposed-kept "a disposed lead journal was deleted"
grep -qF '## batch roster and tiering' <<<"$out" && note disposed-advisory "a disposed journal still raised the advisory: $out"

# --- the segment the live lead opened after the closing stamp is exempt ---
live_key='close dddddddd 2026-06-04 none'
liv="$SANDBOX/live"
seed "$liv"
printf '## lead-journal opened after %s\n\n## live roster\n\nprose\n' "$live_key" >"$liv/scratch/lead-journal.md"
out="$(run_enter "$liv" scope)"; rc=$?
[[ "$rc" -eq 0 ]] || note live-entry "want exit 0, got $rc -- $out"
[[ -f "$liv/scratch/lead-journal.md" ]] || note live-kept "the live lead's journal was deleted"
grep -qF 'is undisposed' <<<"$out" && note live-advisory "the live lead's own segment raised the advisory: $out"

# --- a prior undisposed segment before the live one is reported, and only its headings print ---
pri="$SANDBOX/prior-then-live"
seed "$pri"
printf '## lead-journal opened after close zzzzzzzz 2026-05-01 none\n\n## prior findings\n\nprose\n\n## lead-journal opened after %s\n\n## live roster\n' \
    "$live_key" >"$pri/scratch/lead-journal.md"
out="$(run_enter "$pri" scope)"; rc=$?
[[ "$rc" -eq 0 ]] || note prior-entry "want exit 0, got $rc -- $out"
grep -qF 'is undisposed' <<<"$out" || note prior-advisory "an undisposed prior segment raised no advisory: $out"
grep -qF '## prior findings' <<<"$out" || note prior-headings "the prior segment's headings did not print: $out"
grep -qF 'opened after close zzzzzzzz' <<<"$out" || note prior-opening "the prior segment's opening heading did not print: $out"
grep -qF '## live roster' <<<"$out" && note prior-live-leak "the live segment's headings printed: $out"

grep -qF 'operator direction' <<<"$out" && note prior-no-direction "a journal with no captured line printed a direction note: $out"

# --- a direction a prior segment left open is named; a landed one and the live segment's are not ---
dir="$SANDBOX/prior-direction"
seed "$dir"
held='- direction: **Held** (2026-05-01, on lead proposal): one push at close'
printf '## lead-journal opened after close zzzzzzzz 2026-05-01 none\n\n## prior findings\n%s\n- direction: **Done** (2026-05-01): t\n- direction: **Again** (2026-05-01): t\n\n## lead-journal opened after %s\n- landed: **Done** in owner.md\n- direction: **Again** (2026-06-04): t\n- direction: **Live** (2026-06-04): t\n' \
    "$held" "$live_key" >"$dir/scratch/lead-journal.md"
out="$(run_enter "$dir" scope)"; rc=$?
[[ "$rc" -eq 0 ]] || note direction-entry "want exit 0, got $rc -- $out"
grep -A3 -F '    ## prior findings' <<<"$out" | grep -qxF "    $held" || note direction-open "the open direction is not named under the headings: $out"
grep -qF '1 open operator direction(s)' <<<"$out" || note direction-count "want the one open direction counted: $out"
grep -qE '\*\*(Done|Again|Live)\*\*' <<<"$out" && note direction-leak "a landed direction or the live segment's was named: $out"

alone="$SANDBOX/live-direction"
seed "$alone"
printf '## lead-journal opened after %s\n- direction: **Live** (2026-06-04): t\n' "$live_key" >"$alone/scratch/lead-journal.md"
out="$(run_enter "$alone" scope)"; rc=$?
[[ "$rc" -eq 0 ]] || note live-direction-entry "want exit 0, got $rc -- $out"
grep -qE 'is undisposed|operator direction' <<<"$out" && note live-direction "the live lead's own direction raised the advisory: $out"

# --- a lone segment keyed on an older stamp is prior ---
old="$SANDBOX/older-key"
seed "$old"
printf '## lead-journal opened after validate cccccccc 2026-06-03 none\n\n## stale roster\n' >"$old/scratch/lead-journal.md"
out="$(run_enter "$old" scope)"; rc=$?
[[ "$rc" -eq 0 ]] || note older-entry "want exit 0, got $rc -- $out"
grep -qF '## stale roster' <<<"$out" || note older-advisory "a segment keyed on an older stamp was read as live: $out"

# --- a heading-less journal keeps the whole-file test: a mid-file mark disposes nothing ---
hl="$SANDBOX/headingless"
seed "$hl"
printf '## early\nDISPOSED\n\n## late\nprose\n' >"$hl/scratch/lead-journal.md"
out="$(run_enter "$hl" scope)"; rc=$?
[[ "$rc" -eq 0 ]] || note headingless-entry "want exit 0, got $rc -- $out"
grep -qF '## late' <<<"$out" || note headingless-advisory "a heading-less journal whose last line is not the mark raised no advisory: $out"

# --- a scratch setting that names a project is refused before anything is deleted or stamped ---
# spec: lifecycle-kit/SPEC.md §bin/enter-stage.sh — every value is an absolute path inside this sandbox, so a build that does delete reaches nothing else
inventory() { ( cd "$1" && find . -type f | sort | while IFS= read -r f; do cksum "$f"; done ); }
enter_with() {  # $1=the tree  $2=the scratch setting, rest = argv
    local sb="$1" tmp="$2"; shift 2
    ( cd "$sb" && gate_env LIFECYCLE_KIT_KNOB_FILE="$sb/lifecycle-config.knobs" GATE_SDK_TMP_DIR="$tmp" \
                           LIFECYCLE_KIT_SESSION_ID=deadbeef01 \
        && gate_arm_run --enter-stage "$@" 2>&1 )
}
refused() {  # $1=label  $2=the tree  $3=the scratch setting  $4=what the refusal says of it, rest = argv
    local label="$1" sb="$2" tmp="$3" why="$4" before out rc; shift 4
    [[ "$tmp" == "$SANDBOX"/?* && "$sb" == "$SANDBOX"/?* ]] || { note "$label-setup" "outside the sandbox: $tmp"; return; }
    before="$(inventory "$SANDBOX/guard")"
    out="$(enter_with "$sb" "$tmp" "$@")"; rc=$?
    [[ "$rc" -eq 2 ]] || note "$label-status" "want exit 2, got $rc -- $out"
    grep -qF 'GATE_SDK_TMP_DIR' <<<"$out" || note "$label-knob" "the refusal does not name the knob: $out"
    grep -qF "$why" <<<"$out" || note "$label-reason" "want '$why' in: $out"
    [[ "$(inventory "$SANDBOX/guard")" == "$before" ]] || note "$label-kept" "the refused entry changed the tree"
}
tree() {  # $1=label; prints a fresh project one level down inside its own parent
    local up="$SANDBOX/guard/$1"
    rm -rf "$SANDBOX/guard"
    mkdir -p "$up/project"
    seed "$up/project"
    git init -q "$up/project"
    printf '%s\n' "$up/project"
}
p="$(tree root)";   refused wipe-root "$p" "$p" 'the working directory' scope
p="$(tree above)";  refused wipe-above "$p" "${p%/*}" 'the working directory' scope
p="$(tree sim)";    refused wipe-simulate "$p" "$p" 'the working directory' --simulate scope
p="$(tree state)";  refused wipe-state "$p" "$p/.workflow" 'holds' scope
p="$(tree gitdir)"; refused wipe-gitdir "$p" "$p/.git" '.git' scope
p="$(tree other)"
mkdir -p "${p%/*}/other"
printf 'gitdir: elsewhere\n' >"${p%/*}/other/.git"
printf 'unsaved\n' >"${p%/*}/other/work.txt"
refused wipe-other-checkout "$p" "${p%/*}/other" '.git' scope
p="$(tree link)"
ln -s "$p" "${p%/*}/link" 2>/dev/null
if [[ -L "${p%/*}/link" ]]; then refused wipe-link "$p" "${p%/*}/link" 'the working directory' scope; fi

p="$(tree outside)"
mkdir -p "${p%/*}/shared"
printf 'stale\n' >"${p%/*}/shared/doomed.log"
out="$(enter_with "$p" "${p%/*}/shared" scope)"; rc=$?
[[ "$rc" -eq 0 && ! -e "${p%/*}/shared/doomed.log" ]] || note wipe-outside "a scratch directory outside the work tree was not wiped, exit $rc -- $out"

p="$(tree dotdot)"
mkdir -p "$p/src/deep"
ln -s "$p/src" "$p/scratch/link" 2>/dev/null
if [[ -L "$p/scratch/link" ]]; then refused wipe-dotdot "$p" "$p/scratch/link/.." 'the working directory' scope; fi

p="$(tree tracked)"
mkdir -p "$p/src"
printf 'committed\n' >"$p/src/main.txt"
git -C "$p" add src/main.txt
printf 'unsaved\n' >"$p/src/new.txt"
refused wipe-tracked "$p" "$p/src" 'holds main.txt, a file git tracks' scope
git -C "$p" add -f scratch/.gitkeep
out="$(enter_with "$p" "$p/scratch" scope)"; rc=$?
[[ "$rc" -eq 0 && ! -e "$p/scratch/doomed.log" ]] || note wipe-placeholder "a scratch directory git tracks a placeholder in alone was not wiped, exit $rc -- $out"

# --- a tracked file the keep list spares is no bar, and one it does not spare still is ---
p="$(tree tracked-kept)"
git -C "$p" add -f scratch/.gitkeep scratch/keep-me scratch/kept-dir scratch/record-0f1e.green
out="$(enter_with "$p" "$p/scratch" scope)"; rc=$?
[[ "$rc" -eq 0 && ! -e "$p/scratch/doomed.log" && -z "$(git -C "$p" ls-files --deleted)" ]] || note wipe-tracked-kept "a tracked file the keep list spares stopped the wipe or was wiped, exit $rc -- $out"
for f in doomed.log mixed-sub/keep-me globbed-sub/member x/y/.gitkeep; do
    p="$(tree tracked-loose)"
    git -C "$p" add -f scratch/keep-me "scratch/$f"
    refused "wipe-loose-$f" "$p" "$p/scratch" "take $f out of git, or spare its top-level name in LIFECYCLE_KIT_BOUNDARY_PRESERVE" scope
done

# --- the record of a live process outlives the wipe, at the root and below it ---
p="$(tree record)"
sleep 300 &
live_pid=$!
for f in live.run doomed-sub/live.run; do printf 'pid=%s run=live\ntree=none\n' "$live_pid" >"$p/scratch/$f"; done
printf 'pid=99999999 run=dead\ntree=none\n' >"$p/scratch/dead.run"
out="$(enter_with "$p" scratch scope)"; rc=$?
kill "$live_pid" 2>/dev/null
wait "$live_pid" 2>/dev/null
[[ "$rc" -eq 0 && -f "$p/scratch/live.run" && -f "$p/scratch/doomed-sub/live.run" ]] || note wipe-live-record "a live process's record was wiped, exit $rc -- $out"
[[ ! -e "$p/scratch/dead.run" && ! -e "$p/scratch/doomed-sub/nested.txt" ]] || note wipe-dead-record "a dead process's record or a live one's sibling was kept: $out"
grep -qxF '  note: boundary-wipe kept the record of a run that is not over: scratch/doomed-sub/live.run scratch/live.run' <<<"$out" || note wipe-live-named "the kept records are not named: $out"
grep -qF 'could not remove' <<<"$out" && note wipe-live-failed "a kept record was reported as a failed removal: $out"

# --- a stamp lands on a line of its own under a last line with no newline, in the file's own line end ---
for end in '' $'\r'; do
    p="$(tree unended)"
    st="$p/.workflow/WORKFLOW-STATE.txt"
    body="$(cat "$st")"
    printf '%s' "${body//$'\n'/$end$'\n'}" >"$st"
    out="$(enter_with "$p" scratch build)"; rc=$?
    [[ "$rc" -eq 0 && "$(tail -n 2 "$st" | head -n 1)" == "demo-iteration close dddddddd 2026-06-04 none$end" ]] || note unended-glued "the stamp was glued to the last line, exit $rc -- $(tail -n 2 "$st")"
    [[ "$(tail -n 1 "$st")" == "demo-iteration build deadbeef "*"$end" ]] || note unended-stamp "the stamp is not the last line: $(tail -n 2 "$st")"
done

[[ "$fails" -eq 0 ]] || { echo "boundary-scratch-wipe.test: $fails assertion(s) failed"; exit 1; }
echo "boundary-scratch-wipe.test: clean (boundary wipe keeps .gitkeep, the lead journal and every child a PRESERVE name or glob matches at the scratch root with a spared directory whole, deletes nested keep-names, reports the wiped set by immediate child, announces an undisposed prior segment without blocking, names the directions it left open and exempts the live one, and leaves non-boundary entries untouched)"
exit 0
