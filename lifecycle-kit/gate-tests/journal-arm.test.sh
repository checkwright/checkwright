#!/usr/bin/env bash
# spec: lifecycle-kit/SPEC.md §The journal arm — the arm end-to-end in a non-git sandbox: an operand and a standard input land in the journal of the caller's last-stamped stage and never the cursor's, a waiver line is no stage, every refusal exits 2 leaving each journal byte-identical, an absent journal and directory are created whatever the require switch, a retargeted pattern is followed, an absent state file is refused as an unstamped caller, standard input lands byte for byte, from a subdirectory of a repository every reader of the derivation names one file and the path the entry printed and the one the arm prints each take a raw append into it, and a derived id no stamp carries walks its own scan newest-first to the first stamped id, refusing when none is, and two siblings of the cursor's stage run that ran at once are refused as ambiguous while a finished earlier batch is not; and the lead form: an operand and a standard input land after an open heading with the one stdout line and no stamp read, an absent journal and a disposed last segment are refused naming the opener, a linked worktree is refused, and the separator admits a text that begins with the flag; and the direction forms: a journal with no captured line keeps its bytes and its exits, each form writes its one line and prints it, a landing is read at HEAD or from an ignored file and refused where the name, the date or the origin is missing, a second capture opens a name again, and the disposition mark waits for the last segment's open directions
set -uo pipefail
source "$(dirname "${BASH_SOURCE[0]}")/../../gate-sdk/lib/test-hermetic.sh"

SANDBOX="$(mktemp -d)"
trap 'rm -rf "$SANDBOX"' EXIT

fails=0
note() { echo "  FAIL [$1]: $2"; fails=$((fails + 1)); }

seed() {  # $1=sandbox subdir  $2..=stamp lines
    local sb="$1"; shift
    mkdir -p "$sb/state"
    : >"$sb/lifecycle-config.knobs"
    { printf '# contract: lifecycle-kit/SPEC.md §check-stage-evidence\n\n---\n\n'; printf '%s\n' "$@"; } >"$sb/state/stamps.txt"
}

arm() {  # $1=sandbox  $2=caller id  $3..=the arm's argv; stdin is the caller's
    local sb="$1" id="$2"; shift 2
    ( cd "$sb" && gate_env LIFECYCLE_KIT_KNOB_FILE="$sb/lifecycle-config.knobs" \
                           LIFECYCLE_KIT_STATE_FILE=state/stamps.txt \
                           LIFECYCLE_KIT_STAGE_JOURNAL_PATTERN="${PATTERN:-scratch/<stage>-journal.md}" \
                           LIFECYCLE_KIT_STAGE_JOURNAL_REQUIRE="${REQUIRE:-0}" \
                           LIFECYCLE_KIT_SESSION_ID="$id" \
        && gate_arm_run --emit-journal "$@" 2>&1 )
}

journals() { ( cd "$1" && find . -path ./state -prune -o -type f ! -name lifecycle-config.knobs -print | sort | while read -r f; do echo "== $f"; cat "$f"; done ); }

# --- an operand lands last under the opener's heading, and stdout is the one line ---
sb="$SANDBOX/operand"; seed "$sb" 'demo scope aaaaaaaa 2026-06-01 none' 'demo build deadbeef 2026-06-02 none'
mkdir -p "$sb/scratch"
heading='# stage-journal build — demo deadbeef 2026-06-02 none'
printf '%s\n' "$heading" >"$sb/scratch/build-journal.md"
out="$(arm "$sb" deadbeef01 "a confirmed finding")"; rc=$?
[[ "$rc" -eq 0 ]] || note operand-status "want exit 0, got $rc -- $out"
[[ "$out" == "journal: "*"scratch/build-journal.md build deadbeef" ]] || note operand-stdout "stdout is not the one line: $out"
[[ "$(cat "$sb/scratch/build-journal.md")" == "$heading"$'\n'"a confirmed finding" ]] \
    || note operand-body "the operand did not land verbatim under the heading: $(cat "$sb/scratch/build-journal.md")"

# --- a multi-line standard input lands whole, and DONE as the operand is the last line ---
out="$(printf 'line one\nline two\n' | arm "$sb" deadbeef01)"; rc=$?
[[ "$rc" -eq 0 ]] || note stdin-status "want exit 0 on standard input, got $rc -- $out"
[[ "$(tail -n 2 "$sb/scratch/build-journal.md")" == $'line one\nline two' ]] \
    || note stdin-body "the standard input did not land whole: $(cat "$sb/scratch/build-journal.md")"
out="$(arm "$sb" deadbeef01 DONE)"; rc=$?
[[ "$rc" -eq 0 && "$(tail -n 1 "$sb/scratch/build-journal.md")" == "DONE" ]] \
    || note done-last "DONE is not the file's last line (exit $rc): $(tail -n 2 "$sb/scratch/build-journal.md")"
[[ "$(tail -c 5 "$sb/scratch/build-journal.md" | od -An -c | tr -d ' \n')" == 'DONE\n' ]] \
    || note done-newline "the closing newline was doubled or dropped"

# --- the caller's own stage, never the cursor's ---
sb="$SANDBOX/superseded"; seed "$sb" 'demo build deadbeef 2026-06-02 none' 'demo validate cccccccc 2026-06-03 none'
out="$(arm "$sb" deadbeef01 "a late finding")"; rc=$?
[[ "$rc" -eq 0 && "$out" == "journal: "*"scratch/build-journal.md build deadbeef" ]] \
    || note superseded "a caller the cursor left did not write its own stage's journal (exit $rc): $out"
[[ -e "$sb/scratch/validate-journal.md" ]] && note superseded-cursor "the arm wrote the cursor's journal"

# --- two stamps: the later one's stage; a waiver line carrying the id is no stage ---
sb="$SANDBOX/two-stamps"; seed "$sb" 'demo scope deadbeef 2026-06-01 none' 'demo build deadbeef 2026-06-02 none' 'demo align-waived deadbeef 2026-06-02 none'
out="$(arm "$sb" deadbeef01 "after two stamps")"; rc=$?
[[ "$rc" -eq 0 && "$out" == "journal: "*"scratch/build-journal.md build deadbeef" ]] \
    || note two-stamps "the later stamp's stage was not taken, or the waiver line was read as one (exit $rc): $out"

# --- every refusal exits 2 and leaves every journal byte-identical ---
sb="$SANDBOX/refusals"; seed "$sb" 'demo build deadbeef 2026-06-02 none'
mkdir -p "$sb/scratch"; echo "kept" >"$sb/scratch/build-journal.md"
before="$(journals "$sb")"
refused() {  # $1=label  $2=caller id  $3..=argv
    local label="$1" id="$2" out rc; shift 2
    out="$(arm "$sb" "$id" "$@" </dev/null)"; rc=$?
    [[ "$rc" -eq 2 ]] || note "$label-status" "want exit 2, got $rc -- $out"
    [[ "$(journals "$sb")" == "$before" ]] || note "$label-nowrite" "a refused call wrote a journal"
    REFUSAL="$out"
}
refused unstamped 0badc0de01 "a finding"
grep -qF '0badc0de' <<<"$REFUSAL" || note unstamped-id "the refusal does not name the id: $REFUSAL"
grep -qF -- '--enter-stage <stage>' <<<"$REFUSAL" || note unstamped-remedy "the refusal does not name the remedy: $REFUSAL"
refused empty-operand deadbeef01 ""
refused empty-stdin deadbeef01
refused second-operand deadbeef01 one two
refused dash-led deadbeef01 -led
out="$(arm "$sb" deadbeef01 -- "-led text" </dev/null)"; rc=$?
[[ "$rc" -eq 0 && "$(tail -n 1 "$sb/scratch/build-journal.md")" == "-led text" ]] \
    || note separator "the separator did not admit a dash-led text (exit $rc): $out"

# --- an absent journal and directory are created, whatever the require switch ---
for req in 0 1; do
    sb="$SANDBOX/create-$req"; seed "$sb" 'demo build deadbeef 2026-06-02 none'
    out="$(REQUIRE="$req" arm "$sb" deadbeef01 "first line")"; rc=$?
    [[ "$rc" -eq 0 && "$(cat "$sb/scratch/build-journal.md" 2>/dev/null)" == "first line" ]] \
        || note "create-$req" "the journal and its directory were not created (exit $rc): $out"
done

# --- a retargeted pattern is followed ---
sb="$SANDBOX/pattern"; seed "$sb" 'demo build deadbeef 2026-06-02 none'
out="$(PATTERN='notes/j/<stage>.log' arm "$sb" deadbeef01 "retargeted")"; rc=$?
[[ "$rc" -eq 0 && "$out" == "journal: "*"notes/j/build.log build deadbeef" && "$(cat "$sb/notes/j/build.log" 2>/dev/null)" == "retargeted" ]] \
    || note pattern "a retargeted pattern was not followed (exit $rc): $out"

# --- an absent state file is the unstamped refusal, never an I/O failure ---
sb="$SANDBOX/no-state"; seed "$sb" 'demo build deadbeef 2026-06-02 none'
rm "$sb/state/stamps.txt"
out="$(arm "$sb" deadbeef01 "a finding")"; rc=$?
[[ "$rc" -eq 2 ]] || note no-state-status "want exit 2 with the state file absent, got $rc -- $out"
grep -qF 'deadbeef' <<<"$out" && grep -qF -- '--enter-stage <stage>' <<<"$out" \
    || note no-state-refusal "the refusal does not name the id and the remedy: $out"
[[ -e "$sb/scratch" ]] && note no-state-nowrite "a refused call created the journal directory"

# --- a standard-input byte that is no UTF-8 lands as itself ---
sb="$SANDBOX/bytes"; seed "$sb" 'demo build deadbeef 2026-06-02 none'
out="$(printf 'a\377b\n' | arm "$sb" deadbeef01)"; rc=$?
[[ "$rc" -eq 0 && "$(od -An -b "$sb/scratch/build-journal.md" | tr -d ' \n')" == '141377142012' ]] \
    || note bytes "the byte was replaced or dropped (exit $rc): $(od -An -b "$sb/scratch/build-journal.md" 2>&1)"

# --- from a subdirectory of a repository the opener, the entry assertion and the arm name one file ---
sb="$SANDBOX/subdir"; seed "$sb" 'demo scope aaaaaaaa 2026-06-01 none' 'demo build bbbbbbbb 2026-06-02 none'
mkdir -p "$sb/sub" "$sb/scratch"
printf '# TASK-QUEUE.md\n\n## Iteration: demo\n\n---\n\n## New Features\n\n## Technical Debt\n\n## Done\n' >"$sb/TASK-QUEUE.md"
echo "the predecessor's finding" >"$sb/scratch/build-journal.md"
git -C "$sb" init -q
git -C "$sb" add -A
git -C "$sb" -c user.email=t@t.invalid -c user.name=t -c commit.gpgsign=false commit -qm seed
from_sub() {  # $1.. = the binary's argv, run from the subdirectory under absolute queue and state knobs
    ( cd "$sb/sub" && gate_env LIFECYCLE_KIT_KNOB_FILE="$sb/lifecycle-config.knobs" \
                               GATE_SDK_TMP_DIR=scratch \
                               LIFECYCLE_KIT_QUEUE_FILE="$sb/TASK-QUEUE.md" \
                               LIFECYCLE_KIT_STATE_FILE="$sb/state/stamps.txt" \
                               LIFECYCLE_KIT_STAGE_JOURNAL_PATTERN='scratch/<stage>-journal.md' \
                               LIFECYCLE_KIT_STAGE_JOURNAL_REQUIRE=1 \
                               LIFECYCLE_KIT_SESSION_ID=deadbeef01 \
        && gate_arm_run "$@" 2>&1 )
}
out="$(from_sub --enter-stage validate)"; rc=$?
[[ "$rc" -eq 0 ]] || note subdir-entry "the entry did not read the predecessor journal at the repository root (exit $rc): $out"
out="$(from_sub --emit-journal "from the subdirectory")"; rc=$?
[[ "$rc" -eq 0 ]] || note subdir-arm "the arm refused from a subdirectory (exit $rc): $out"
[[ "$(head -n 1 "$sb/scratch/validate-journal.md" 2>/dev/null)" == '# stage-journal validate — demo deadbeef '* \
   && "$(tail -n 1 "$sb/scratch/validate-journal.md" 2>/dev/null)" == "from the subdirectory" ]] \
    || note subdir-one-file "the opener and the arm did not write one file at the repository root: $(cat "$sb/scratch/validate-journal.md" 2>&1)"
[[ -e "$sb/sub/scratch/validate-journal.md" ]] && note subdir-second-file "a second journal was written under the working directory"

# --- the path the entry printed, and the one the arm prints, each take a raw append from the subdirectory into that one file ---
sb="$SANDBOX/printed"; seed "$sb" 'demo scope aaaaaaaa 2026-06-01 none' 'demo build bbbbbbbb 2026-06-02 none'
mkdir -p "$sb/sub" "$sb/scratch"
printf '# TASK-QUEUE.md\n\n## Iteration: demo\n\n---\n\n## New Features\n\n## Technical Debt\n\n## Done\n' >"$sb/TASK-QUEUE.md"
echo "the predecessor's finding" >"$sb/scratch/build-journal.md"
git -C "$sb" init -q
git -C "$sb" add -A
git -C "$sb" -c user.email=t@t.invalid -c user.name=t -c commit.gpgsign=false commit -qm seed
out="$(from_sub --enter-stage validate)"; rc=$?
printed="$(sed -n 's/.*resume journal opened at \(.*\) — append each finding.*/\1/p' <<<"$out")"
[[ "$rc" -eq 0 && -n "$printed" ]] || note printed-note "the entry printed no journal path (exit $rc): $out"
( cd "$sb/sub" && printf 'by hand\n' >>"$printed" ) 2>/dev/null
[[ "$(tail -n 1 "$sb/scratch/validate-journal.md" 2>/dev/null)" == "by hand" ]] \
    || note printed-append "a raw append to the printed path '$printed' from a subdirectory missed the journal: $(cat "$sb/scratch/validate-journal.md" 2>&1)"
[[ -e "$sb/sub/scratch/validate-journal.md" ]] && note printed-stray "the printed path named a file under the working directory"
out="$(from_sub --emit-journal "by the arm")"; rc=$?
printed="$(sed -n 's/^journal: \(.*\) validate deadbeef$/\1/p' <<<"$out")"
[[ "$rc" -eq 0 && -n "$printed" ]] || note arm-printed-line "the arm printed no journal path (exit $rc): $out"
( cd "$sb/sub" && printf 'by hand again\n' >>"$printed" ) 2>/dev/null
[[ "$(tail -n 1 "$sb/scratch/validate-journal.md" 2>/dev/null)" == "by hand again" ]] \
    || note arm-printed-append "a raw append to the arm's printed path '$printed' from a subdirectory missed the journal: $(cat "$sb/scratch/validate-journal.md" 2>&1)"
[[ -e "$sb/sub/scratch/validate-journal.md" ]] && note arm-printed-stray "the arm's printed path named a file under the working directory"

# --- a live child's newer transcript does not unseat the stamped caller, and no stamped candidate is the refusal ---
lead='11112222-3333-4444-5555-666677778888'
walk() {  # $1=sandbox  $2..=the binary's argv, the id derived from a narrowed transcript scan
    local sb="$1"; shift
    ( cd "$sb" && gate_env LIFECYCLE_KIT_KNOB_FILE="$sb/lifecycle-config.knobs" \
                           LIFECYCLE_KIT_STATE_FILE=state/stamps.txt \
                           LIFECYCLE_KIT_STAGE_JOURNAL_PATTERN='scratch/<stage>-journal.md' \
                           LIFECYCLE_KIT_SESSION_ID= \
                           LIFECYCLE_KIT_SESSIONS_DIR="$sb/sessions" \
                           CLAUDE_CODE_SESSION_ID="$lead" \
                           CLAUDE_CODE_CHILD_SESSION=1 \
        && gate_arm_run "$@" 2>&1 )
}
transcripts() {  # $1=sandbox — the stamped session's transcript, then its child's, newer
    mkdir -p "$1/sessions/$lead/subagents"
    : >"$1/sessions/$lead/subagents/agent-deadbeef0001.jsonl"; touch -t 202001010000 "$1/sessions/$lead/subagents/agent-deadbeef0001.jsonl"
    : >"$1/sessions/$lead/subagents/agent-0badc0de0001.jsonl"; touch -t 202001020000 "$1/sessions/$lead/subagents/agent-0badc0de0001.jsonl"
}
sb="$SANDBOX/child"; seed "$sb" 'demo build deadbeef 2026-06-02 none'; transcripts "$sb"
out="$(walk "$sb" --emit-session-id)"
[[ "$out" == "0badc0de" ]] || note child-derived "the case is not built: the derivation did not answer the child's id: $out"
out="$(walk "$sb" --emit-journal "held while a child ran")"; rc=$?
[[ "$rc" -eq 0 && "$out" == "journal: "*"scratch/build-journal.md build deadbeef" ]] \
    || note child-walk "the arm did not walk past the unstamped child to the stamped caller (exit $rc): $out"
[[ "$(cat "$sb/scratch/build-journal.md" 2>/dev/null)" == "held while a child ran" ]] || note child-body "the text did not land in the stamped caller's journal"
sb="$SANDBOX/child-none"; seed "$sb" 'demo build cccccccc 2026-06-02 none'; transcripts "$sb"
out="$(walk "$sb" --emit-journal "a finding")"; rc=$?
[[ "$rc" -eq 2 ]] || note child-none-status "want exit 2 with no stamped candidate in the scan, got $rc -- $out"
grep -qF '0badc0de' <<<"$out" || note child-none-id "the refusal does not name the derived id: $out"
[[ -e "$sb/scratch" ]] && note child-none-nowrite "a refused walk created the journal directory"

# --- two siblings stamped in the cursor's stage run, the older written after the newer was born: ambiguous, refused naming the knob; the older finished first: the newer is taken ---
siblings() {  # $1=sandbox  $2=the older sibling's touch stamp
    mkdir -p "$1/sessions/$lead/subagents"
    : >"$1/sessions/$lead/subagents/agent-aaaaaaaa0001.jsonl"; touch -t 202001010000 "$1/sessions/$lead/subagents/agent-aaaaaaaa0001.jsonl"
    sleep 1
    : >"$1/sessions/$lead/subagents/agent-bbbbbbbb0001.jsonl"
    touch -t "$2" "$1/sessions/$lead/subagents/agent-aaaaaaaa0001.jsonl"
}
sb="$SANDBOX/siblings"; seed "$sb" 'demo scope 99999999 2026-06-01 none' 'demo build aaaaaaaa 2026-06-02 none' 'demo build bbbbbbbb 2026-06-02 none'
siblings "$sb" 209901010000
out="$(walk "$sb" --emit-journal "a sibling's finding")"; rc=$?
[[ "$rc" -eq 2 ]] || note siblings-status "want exit 2 for two siblings running at once, got $rc -- $out"
grep -qF 'LIFECYCLE_KIT_SESSION_ID' <<<"$out" && grep -qF 'aaaaaaaa' <<<"$out" && grep -qF 'bbbbbbbb' <<<"$out" \
    || note siblings-names "the refusal does not name both siblings and the knob: $out"
[[ -e "$sb/scratch" ]] && note siblings-nowrite "an ambiguous caller's refusal created the journal directory"
sb="$SANDBOX/serial"; seed "$sb" 'demo build aaaaaaaa 2026-06-02 none' 'demo build bbbbbbbb 2026-06-02 none'
siblings "$sb" 202001010000
out="$(walk "$sb" --emit-journal "a later batch's finding")"; rc=$?
[[ "$rc" -eq 0 && "$out" == "journal: "*"scratch/build-journal.md build bbbbbbbb" ]] \
    || note serial-taken "a finished earlier batch made the later one ambiguous (exit $rc): $out"

# --- the lead form: the knob names the file, no stamp is read, and the write is the stage form's ---
lead_arm() {  # $1=sandbox  $2..=the arm's argv after --lead; stdin is the caller's; no state file is named
    local sb="$1"; shift
    ( cd "${FROM:-$sb}" && gate_env LIFECYCLE_KIT_KNOB_FILE="$sb/lifecycle-config.knobs" \
                           GATE_SDK_TMP_DIR=scratch \
                           LIFECYCLE_KIT_STATE_FILE=state/absent.txt \
                           LIFECYCLE_KIT_LEAD_JOURNAL_FILE="${LEADFILE:-lead-journal.md}" \
                           LIFECYCLE_KIT_SESSION_ID=0badc0de01 \
        && gate_arm_run --emit-journal --lead "$@" 2>&1 )
}
sb="$SANDBOX/lead"; mkdir -p "$sb/scratch"; : >"$sb/lifecycle-config.knobs"
opened='## lead-journal opened after build deadbeef 2026-06-02 none'
printf '## early\nDISPOSED\n\n%s\n' "$opened" >"$sb/scratch/lead-journal.md"
out="$(lead_arm "$sb" "a lead finding")"; rc=$?
[[ "$rc" -eq 0 && "$out" == "journal: "*"scratch/lead-journal.md lead" ]] || note lead-stdout "want exit 0 and the one line, got $rc -- $out"
[[ "$(tail -n 2 "$sb/scratch/lead-journal.md")" == "$opened"$'\n'"a lead finding" ]] \
    || note lead-body "the operand did not land verbatim after the open heading: $(cat "$sb/scratch/lead-journal.md")"
out="$(printf 'line one\nline two\n' | lead_arm "$sb")"; rc=$?
[[ "$rc" -eq 0 && "$(tail -n 2 "$sb/scratch/lead-journal.md")" == $'line one\nline two' ]] \
    || note lead-stdin "the standard input did not land whole (exit $rc): $out"
out="$(lead_arm "$sb" -- "--lead is where this text begins" </dev/null)"; rc=$?
[[ "$rc" -eq 0 && "$(tail -n 1 "$sb/scratch/lead-journal.md")" == "--lead is where this text begins" ]] \
    || note lead-separator "the separator did not admit a text beginning with the flag (exit $rc): $out"
[[ -e "$sb/state" ]] && note lead-no-state "the lead form created or needed a state file"
before="$(cat "$sb/scratch/lead-journal.md")"
for argv in 'one two' '-led' ''; do
    # shellcheck disable=SC2086
    out="$(lead_arm "$sb" $argv </dev/null)"; rc=$?
    [[ "$rc" -eq 2 && "$(cat "$sb/scratch/lead-journal.md")" == "$before" ]] || note "lead-argv[$argv]" "want exit 2 and no write, got $rc -- $out"
done
out="$(LEADFILE=other.md lead_arm "$sb" "a finding")"; rc=$?
[[ "$rc" -eq 2 && ! -e "$sb/scratch/other.md" ]] || note lead-absent "an absent lead journal was not refused without a write (exit $rc): $out"
grep -qF -- '--enter-stage --open-lead-journal' <<<"$out" || note lead-absent-remedy "the refusal does not name the opener: $out"
printf 'DISPOSED\n\n' >>"$sb/scratch/lead-journal.md"; before="$(cat "$sb/scratch/lead-journal.md")"
out="$(lead_arm "$sb" "after the mark")"; rc=$?
[[ "$rc" -eq 2 && "$(cat "$sb/scratch/lead-journal.md")" == "$before" ]] || note lead-disposed "a disposed last segment was not refused without a write (exit $rc): $out"
grep -qF -- '--enter-stage --open-lead-journal' <<<"$out" || note lead-disposed-remedy "the refusal does not name the opener: $out"
grep -qF 'and a line after the mark would turn it back' <<<"$out" || note lead-disposed-text "the refusal's sentence is broken: $out"

# --- a journal with no captured line: the same stdout, the same bytes and the same exits ---
sb="$SANDBOX/plain"; mkdir -p "$sb/scratch"; : >"$sb/lifecycle-config.knobs"
printf '%s\n- a direction the lead heard, in prose\n- direction: not a captured line\nunclosed' "$opened" >"$sb/scratch/lead-journal.md"
listed() {  # $1=label  $2=the whole output wanted; the listing reads no standard input and writes nothing
    local rc log="$sb/scratch/lead-journal.md"
    [[ ! -e "$log" ]] || cp "$log" "$SANDBOX/listed-before"
    printf 'standard input\n' | lead_arm "$sb" --directions >"$SANDBOX/listed"; rc=$?
    [[ "$rc" -eq 0 ]] && printf '%s' "$2" | cmp -s - "$SANDBOX/listed" || note "$1" "want exit 0 and '$2', got $rc -- $(cat "$SANDBOX/listed")"
    [[ ! -e "$log" ]] || cmp -s "$log" "$SANDBOX/listed-before" || note "$1-write" "the listing wrote the journal: $(cat "$log")"
}
listed listed-plain ""
LEADFILE=other.md listed listed-absent ""
[[ -e "$sb/scratch/other.md" ]] && note listed-absent-write "the listing created the journal it read as absent"
out="$(lead_arm "$sb" $'two\nlines')"; rc=$?
[[ "$rc" -eq 0 && "$out" == "journal: "*"scratch/lead-journal.md lead" ]] || note plain-stdout "want exit 0 and the one line, got $rc -- $out"
out="$(lead_arm "$sb" $'all done\nDISPOSED')"; rc=$?
[[ "$rc" -eq 0 && "$out" == "journal: "*"scratch/lead-journal.md lead" ]] || note plain-disposed "the mark was refused with no direction captured (exit $rc): $out"
printf '%s\n- a direction the lead heard, in prose\n- direction: not a captured line\nunclosedtwo\nlines\nall done\nDISPOSED\n' "$opened" >"$sb/want"
cmp -s "$sb/want" "$sb/scratch/lead-journal.md" || note plain-bytes "a journal with no captured line changed: $(cat "$sb/scratch/lead-journal.md")"

# --- the direction forms: each line, its state, the landing check and the disposition refusal ---
sb="$SANDBOX/direction"; mkdir -p "$sb/scratch" "$sb/sub"; : >"$sb/lifecycle-config.knobs"
log="$sb/scratch/lead-journal.md"
printf '## early\n- direction: **Gone lead** (2026-01-01): open in an earlier segment\n%s\nunclosed' "$opened" >"$log"
printf 'private.md\nabsent.md\nscratch/\n' >"$sb/.gitignore"
printf '# Rules\n\n- other\n' >"$sb/owner.md"
commit() { git -C "$sb" add -A && git -C "$sb" -c user.email=t@t.invalid -c user.name=t -c commit.gpgsign=false commit -qm "$1"; }
git -C "$sb" init -q; commit seed
took() {  # $1=label  $2=the line wanted  $3..=argv
    local label="$1" want="$2" out rc; shift 2
    out="$(lead_arm "$sb" "$@" </dev/null)"; rc=$?
    [[ "$rc" -eq 0 && "$out" == "journal: "*"scratch/lead-journal.md lead"$'\n'"$want" ]] || note "$label-stdout" "want exit 0 and the line '$want', got $rc -- $out"
    [[ "$(tail -n 1 "$log")" == "$want" ]] || note "$label-line" "the journal does not end in the line: $(tail -n 1 "$log")"
}
held() {  # $1=label  $2=a text the refusal names  $3..=argv
    local label="$1" names="$2" out rc before; shift 2
    before="$(cat "$log")"
    out="$(lead_arm "$sb" "$@" </dev/null)"; rc=$?
    [[ "$rc" -eq 2 && "$(cat "$log")" == "$before" ]] || note "$label" "want exit 2 and no write, got $rc -- $out"
    grep -qF -- "$names" <<<"$out" || note "$label-names" "the refusal does not name '$names': $out"
}
today="$(date -u +%Y-%m-%d)"
took capture "- direction: **Push cadence** ($today, on lead proposal): one push at close" \
    --direction "Push  cadence" --origin "on lead proposal" $'one push\nat close'
[[ "$(grep -c '^unclosed$' "$log")" -eq 1 ]] || note capture-unclosed "the line was joined to an unclosed one: $(cat "$log")"
held capture-origin "on <role> proposal" --direction X --origin suggested text
held capture-stdin "were given" --direction X
held capture-bold 'X**y' --direction 'X**y' text
held landed-unknown '**Push cadence**' --landed "Nothing" owner.md
held closed-unknown '**Push cadence**' --closed "Nothing" "a reason"
held landed-name "no list item or paragraph" --landed "push cadence" owner.md
stamp="$today, on lead proposal"
printf '# Rules\n\n- other\n- **Push `cadence`** (`class, %s`): one push,\n  at close\n' "$stamp" >"$sb/owner.md"
held landed-uncommitted "uncommitted" --landed "push cadence" owner.md
printf '# Rules\n\n- **Push cadence** (class, 2026-01-01, enforced): older\n' >"$sb/owner.md"; commit older
held landed-contradicts "date $today and origin 'on lead proposal'" --landed "push cadence" owner.md
held landed-untracked "commit the landing first" --landed "push cadence" new.md
held landed-outside "in this repository" --landed "push cadence" ../elsewhere.md
held landed-directory "is a directory" --landed "push cadence" sub
held landed-absent "absent.md" --landed "push cadence" absent.md
printf -- '- **Push cadence** (class, %s): t\n' "$stamp" | tee "$sb/scratch/self.md" >"$sb/private.md"
held landed-scratch "scratch" --landed "push cadence" scratch/self.md
held disposed-open '**Push cadence**' $'all done\nDISPOSED'
took landed-ignored "- landed: **Push cadence** in private.md" --landed "PUSH cadence" ./private.md
took recapture "- direction: **push cadence** ($today, enforced): two pushes" --direction "push cadence" --origin enforced "two pushes"
held recapture-open 'enforced' $'DISPOSED\n'
held recapture-older "origin 'enforced'" --landed "push cadence" private.md
printf '# Rules\n\n- other\n- **Push `cadence`** (`class, %s, enforced`): two\n  pushes\n' "$today" >"$sb/owner.md"; commit landed
took landed-head "- landed: **push cadence** in owner.md" --landed "Push Cadence" "$sb/owner.md"
held landed-twice "open: **Gone lead**)" --landed "push cadence" owner.md
took capture-plain "- direction: **B** ($today): t" --direction B t
held disposed-second '**B**' DISPOSED
took closed "- closed: **B**: the giver withdrew it" --closed b "the giver  withdrew it"
gone='direction open: **Gone lead** (2026-01-01): open in an earlier segment'
listed listed-order "$gone
direction landed in owner.md: **push cadence** ($today, enforced): two pushes
direction closed: **B** ($today): t
"
held listed-argument "no further argument" --directions all
out="$(lead_arm "$sb" $'all done\nDISPOSED')"; rc=$?
[[ "$rc" -eq 0 && "$(tail -n 1 "$log")" == DISPOSED ]] || note disposed-admitted "the mark was refused with every direction of its segment ended (exit $rc): $out"
held capture-disposed "--open-lead-journal" --direction C t
listed listed-disposed "$gone"$'\n'
printf '\n%s\n- direction: **Q** (%s): t' "$opened" "$today" >>"$log"
held disposed-joined '**Q**' $'- closed: **Q**: r\nDISPOSED'
mkdir "$sb/gone"; echo t >"$sb/gone/file.md"; git -C "$sb" update-index --add --cacheinfo "160000,$(git -C "$sb" rev-parse HEAD),module"
blob="$(printf '%s' "../Q $today" | git -C "$sb" hash-object -w --stdin)"; git -C "$sb" update-index --add --cacheinfo "120000,$blob,link.md"
git -C "$sb" add gone; git -C "$sb" -c user.email=t@t.invalid -c user.name=t -c commit.gpgsign=false commit -qm dirs; rm -r "$sb/gone"
held landed-directory-at-head "gone is a directory at HEAD" --landed Q gone
held landed-submodule-at-head "module is a submodule at HEAD" --landed Q module
held landed-link-at-head "link.md is a symbolic link at HEAD" --landed Q link.md
held landed-in-submodule "no file of this repository" --landed Q module/x.md
log="$sb/private.md"; printf '%s\n- direction: **Q** (%s): t\n' "$opened" "$today" >"$log"
LEADFILE=../private.md held landed-journal "is the lead journal" --landed Q private.md
log="$sb/scratch/lead-journal.md"
git -C "$sb" worktree add -q "$SANDBOX/direction-linked" 2>/dev/null
FROM="$SANDBOX/direction-linked" listed listed-worktree ""
mkdir -p "$SANDBOX/direction-linked/scratch"; printf '%s\n' "$opened" >"$SANDBOX/direction-linked/scratch/lead-journal.md"
out="$(FROM="$SANDBOX/direction-linked" lead_arm "$sb" --direction D t)"; rc=$?
[[ "$rc" -eq 2 && "$(cat "$SANDBOX/direction-linked/scratch/lead-journal.md")" == "$opened" ]] || note capture-worktree "a capture from a linked worktree was not refused without a write (exit $rc): $out"

# --- a linked worktree is refused by both forms' shared check ---
sb="$SANDBOX/lead-wt";mkdir -p "$sb/scratch"; : >"$sb/lifecycle-config.knobs"; echo seed >"$sb/seed"
git -C "$sb" init -q
git -C "$sb" add seed
git -C "$sb" -c user.email=t@t.invalid -c user.name=t -c commit.gpgsign=false commit -qm seed
git -C "$sb" worktree add -q "$SANDBOX/lead-wt-linked" 2>/dev/null
mkdir -p "$SANDBOX/lead-wt-linked/scratch"
printf '%s\n' "$opened" | tee "$sb/scratch/lead-journal.md" >"$SANDBOX/lead-wt-linked/scratch/lead-journal.md"
out="$(FROM="$SANDBOX/lead-wt-linked" lead_arm "$sb" "from a worktree")"; rc=$?
[[ "$rc" -eq 2 ]] || note lead-worktree "want exit 2 from a linked worktree, got $rc -- $out"
[[ "$(cat "$sb/scratch/lead-journal.md" "$SANDBOX/lead-wt-linked/scratch/lead-journal.md")" == "$opened"$'\n'"$opened" ]] \
    || note lead-worktree-nowrite "a refused worktree call wrote a journal"

[[ "$fails" -eq 0 ]] || { echo "journal-arm.test: $fails assertion(s) failed"; exit 1; }
echo "journal-arm.test: clean (an operand and a standard input land in the caller's last-stamped stage's journal with the one stdout line, DONE stands last, the cursor's journal and a waiver line are not read, five refusals exit 2 writing nothing, the separator admits a dash-led text, an absent journal is created at either require value, a retargeted pattern is followed, an absent state file is the unstamped refusal, a non-UTF-8 byte lands as itself, from a subdirectory the opener, the entry assertion and the arm name one file, the path the entry printed and the one the arm prints each take a raw append there into that file, and an unstamped derived id walks its scan to the stamped caller or refuses naming itself, and siblings that ran at once are refused naming the knob while a finished earlier batch is not; the lead form appends an operand, a standard input and a flag-led text behind the separator to the knob's file with no state file, and refuses its argv errors, an absent journal, a disposed last segment and a linked worktree writing nothing; a journal with no captured line keeps its bytes and exits, and the direction forms write and print one line each, refuse a landing its surface does not hold, open a name again on a second capture and hold the disposition mark back while one is open; the listing puts the open ones first, leaves a disposed segment out, writes nothing and prints nothing for an absent journal, a linked worktree or a journal with no captured line)"
exit 0
