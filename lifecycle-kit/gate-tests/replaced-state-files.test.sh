#!/usr/bin/env bash
# spec: lifecycle-kit/SPEC.md §bin/enter-stage.sh — the entry's writes end-to-end through a sandboxed enter-stage: a file whose mode denies the write refuses the boundary, a valve-admitted entry and --rename with every file as it was, --simulate alike; a write that fails or is killed part-way leaves the old bytes and no half-written file; and a boundary keeps a link and a mode, and replaces the queue rather than truncating it
set -uo pipefail
source "$(dirname "${BASH_SOURCE[0]}")/../../gate-sdk/lib/test-hermetic.sh"

# spec: lifecycle-kit/SPEC.md §bin/enter-stage.sh — the second sanctioned caller: this harness
# drives the arm from a non-git sandbox cwd, so it resolves the binary through gate_arm_run
SANDBOX="$(mktemp -d)"
trap 'chmod -R u+rwX "$SANDBOX"; rm -rf "$SANDBOX"' EXIT

fails=0
cases=0
note() { echo "  FAIL [$1]: $2"; fails=$((fails + 1)); }

FILES=(TASK-QUEUE.md .workflow/WORKFLOW-STATE.txt .workflow/record.txt .workflow/lessons.txt .workflow/preflight-valve.txt)

seed() {  # $1=case name  $2=last stamp's stage
    local sb="$SANDBOX/$1" i
    mkdir -p "$sb/.workflow" "$sb/scratch"
    cat >"$sb/TASK-QUEUE.md" <<'EOF'
# TASK-QUEUE.md

## Iteration: demo-iteration

---

## New Features

## Technical Debt

## Done
EOF
    {
        printf '# contract: lifecycle-kit/SPEC.md §check-stage-evidence\n\n---\n\n'
        printf 'demo-iteration scope aaaaaaaa 2026-06-01 none\n'
        [[ "$2" == scope ]] || printf 'demo-iteration %s dddddddd 2026-06-04 none\n' "$2"
    } >"$sb/.workflow/WORKFLOW-STATE.txt"
    # The header outgrows the 1024-byte block the limited cases allow, so its write fails part-way.
    {
        printf '# contract: a record\n'
        for ((i = 0; i < 60; i++)); do printf '# header line %02d of a header past the limit\n' "$i"; done
        printf '\na line of the closing iteration\n'
    } >"$sb/.workflow/record.txt"
    printf '# contract: lessons\n\na lesson\n' >"$sb/.workflow/lessons.txt"
    printf '# contract: lifecycle-kit/SPEC.md §bin/enter-stage.sh\ndemo-iteration build armed the reason\n' \
        >"$sb/.workflow/preflight-valve.txt"
    printf '#!/usr/bin/env bash\necho refused\nexit 1\n' >"$sb/refuse.sh"
    chmod +x "$sb/refuse.sh"
    cat >"$sb/config.knobs" <<'EOF'
LIFECYCLE_KIT_BOUNDARY_TRUNCATE[] = .workflow/record.txt
LIFECYCLE_KIT_LESSON_EVIDENCE_FILE = .workflow/lessons.txt
LIFECYCLE_KIT_ENTRY_PREFLIGHT[] = build=./refuse.sh
LIFECYCLE_KIT_PREFLIGHT_VALVE_FILE = .workflow/preflight-valve.txt
EOF
    rm -rf "$sb.before"
    cp -R "$sb" "$sb.before"
    printf '%s' "$sb"
}

run_enter() {  # $1=case dir, rest=argv
    ( cd "$1" && gate_env GATE_SDK_TMP_DIR=scratch LIFECYCLE_KIT_KNOB_FILE=config.knobs \
        LIFECYCLE_KIT_SESSION_ID=deadbeef07 && gate_arm_run --enter-stage "${@:2}" 2>&1 )
}

unchanged() {  # $1=case label  $2=case dir
    local f
    for f in "${FILES[@]}"; do
        cmp -s "$2.before/$f" "$2/$f" || note "$1" "$f changed"
    done
}

no_temporary() {  # $1=case label  $2=case dir
    local left
    left="$(find "$2" -name '*.tmp')"
    [[ -z "$left" ]] || note "$1" "a temporary file was left: $left"
}

# --- a file whose mode denies the write is refused before the first write ---
printf 'x\n' >"$SANDBOX/probe"
chmod 444 "$SANDBOX/probe"
if ( : >>"$SANDBOX/probe" ) 2>/dev/null; then
    echo "  SKIP: this account writes past a file's mode, so the denied cases do not run"
else
    denied() {  # $1=label  $2=last stage  $3=the denied file, rest=argv
        local sb out rc
        cases=$((cases + 1))
        sb="$(seed "$1" "$2")"
        chmod 444 "$sb/$3"
        out="$(run_enter "$sb" "${@:4}")"; rc=$?
        [[ "$rc" -eq 3 ]] || note "$1" "want exit 3, got $rc -- $out"
        grep -qF "cannot write $3: " <<<"$out" || note "$1" "the refusal does not name $3: $out"
        grep -qF 'nothing written' <<<"$out" || note "$1" "the refusal does not say nothing was written: $out"
        unchanged "$1" "$sb"
        no_temporary "$1" "$sb"
    }
    denied boundary-queue    close TASK-QUEUE.md                    scope
    denied boundary-state    close .workflow/WORKFLOW-STATE.txt     scope
    denied boundary-member   close .workflow/record.txt             scope
    denied boundary-lessons  close .workflow/lessons.txt            scope
    denied boundary-simulate close TASK-QUEUE.md                    --simulate scope
    denied valve-ledger      scope .workflow/preflight-valve.txt    build
    denied rename-queue      scope TASK-QUEUE.md                    --rename new-name
    denied rename-state      scope .workflow/WORKFLOW-STATE.txt     --rename new-name
    denied rename-simulate   scope .workflow/WORKFLOW-STATE.txt     --simulate --rename new-name

    # An entry past the first stage appends its stamp alone, so a denied queue does not stop it.
    cases=$((cases + 1))
    sb="$(seed ordinary build)"
    chmod 444 "$sb/TASK-QUEUE.md"
    out="$(run_enter "$sb" validate)"; rc=$?
    [[ "$rc" -eq 0 ]] || note ordinary "an entry that writes no queue was refused over it, exit $rc -- $out"
fi

# --- a write that fails, or is killed, part-way leaves the old bytes ---
if ( trap '' XFSZ; ulimit -c 0; ulimit -f 1 && printf '%2048s' '' >"$SANDBOX/limited" ) 2>/dev/null \
    || [[ "$(wc -c <"$SANDBOX/limited")" -gt 1024 ]]; then
    echo "  SKIP: this host holds no file-size limit, so the part-way cases do not run"
else
    for how in fails killed; do
        cases=$((cases + 1))
        sb="$(seed "part-way-$how" close)"
        out="$(
            [[ "$how" == killed ]] || trap '' XFSZ
            ulimit -c 0
            ulimit -f 1
            run_enter "$sb" scope
        )"; rc=$?
        [[ "$rc" -ne 0 ]] || note "part-way-$how" "the entry reported success over a write it did not finish: $out"
        cmp -s "$sb.before/.workflow/record.txt" "$sb/.workflow/record.txt" \
            || note "part-way-$how" "the record is not its old bytes: $(wc -c <"$sb/.workflow/record.txt") bytes left"
        cmp -s "$sb.before/TASK-QUEUE.md" "$sb/TASK-QUEUE.md" || note "part-way-$how" "the queue changed"
        if [[ "$how" == fails ]]; then
            [[ "$rc" -eq 3 ]] || note part-way-fails "want exit 3, got $rc -- $out"
            grep -qF 'cannot write .workflow/record.txt: ' <<<"$out" || note part-way-fails "the failure does not name the file: $out"
            no_temporary part-way-fails "$sb"
        fi
    done
fi

# --- a boundary replaces the queue and the state file, through a link its repository holds and with the mode kept ---
cases=$((cases + 1))
sb="$(seed kept close)"
mkdir "$sb/real"
git init -q "$sb"
mv "$sb/TASK-QUEUE.md" "$sb/real/queue.md"
mv "$sb/.workflow/WORKFLOW-STATE.txt" "$sb/real/state.txt"
ln -s real/queue.md "$sb/TASK-QUEUE.md"
ln -s ../real/state.txt "$sb/.workflow/WORKFLOW-STATE.txt"
chmod 640 "$sb/real/queue.md" "$sb/real/state.txt"
ln "$sb/real/queue.md" "$sb/second-name.md"
mode() { local l; l="$(ls -l "$1")"; printf '%s' "${l:0:10}"; }
if [[ -L "$sb/TASK-QUEUE.md" ]]; then
    want="$(mode "$sb/real/queue.md")"
    out="$(run_enter "$sb" scope)"; rc=$?
    [[ "$rc" -eq 0 ]] || note kept "want exit 0, got $rc -- $out"
    [[ -L "$sb/TASK-QUEUE.md" && -L "$sb/.workflow/WORKFLOW-STATE.txt" ]] || note kept "the boundary replaced a link with a file"
    grep -qxF '## Iteration: —' "$sb/real/queue.md" || note kept "the linked queue was not reset"
    grep -qF ' scope deadbeef ' "$sb/real/state.txt" || note kept "the linked state file carries no stamp"
    [[ "$(mode "$sb/real/queue.md")" == "$want" && "$(mode "$sb/real/state.txt")" == "$want" ]] \
        || note kept "a mode changed: want $want, got $(mode "$sb/real/queue.md") and $(mode "$sb/real/state.txt")"
    cmp -s "$sb.before/TASK-QUEUE.md" "$sb/second-name.md" || note kept "the queue was truncated in place, not replaced"
    no_temporary kept "$sb"
else
    echo "  SKIP: this host makes no link, so the link case does not run"
fi

[[ "$fails" -eq 0 ]] || { echo "replaced-state-files.test: $fails assertion(s) failed"; exit 1; }
echo "replaced-state-files.test: clean (a denied file refuses the boundary, a valve-admitted entry and a rename with nothing written; a write stopped part-way leaves the old bytes; a boundary keeps a link and a mode and replaces the file; $cases cases)"
exit 0
