#!/usr/bin/env bash
# spec: gate-sdk/SPEC.md §Consumer smoke — lifecycle-kit consumer-smoke install (README.md §Install)
# cwd = scratch-consumer root; SMOKE_KIT_ROOT = the vendored lifecycle-kit copy.
# no-port: gate-sdk/SPEC.md §Consumer smoke, The port disposition — legs 2 and 3.
set -euo pipefail
: "${SMOKE_KIT_ROOT:?run via --run-consumer-smoke on the gate binary}"
SDK="$(cd "$SMOKE_KIT_ROOT/../gate-sdk" && pwd)"   # the vendored gate-sdk beside this kit
# spec: gate-sdk/SPEC.md §run-gates — pinned absolute for the same reason the binary below is:
# three of the dispatches run from a sandbox cwd, and the front-end cds to that sandbox's own
# repository toplevel before resolving anything
# spec: gate-sdk/SPEC.md §lib/gate.sh — the smoke resolves a kit gate through gate_command, the way
# a consumer's own battery does: this is the one context where a ported member's `.sh` is genuinely
# absent, and an absent binary is exit 3 — never a skip, never a pass, never an invented fallback.
# shellcheck source=../../gate-sdk/lib/gate.sh
source "$SDK/lib/gate.sh"

kit_gate() {   # $1=gate-name  $2.. = gate args — dispatch a vendored lifecycle-kit gate by name
    local g="$1" out; shift
    local -a argv=()
    out="$(gate_command "$g" "$SMOKE_KIT_ROOT/checks")" && [[ -n "$out" ]] || return 2
    mapfile -t argv <<<"$out"
    "${argv[@]}" "$@"
}

cat >> scripts/gates.list <<'EOF'
# lifecycle-kit
check-stage-evidence
check-stage-entry
check-close-surfaces
check-authority-claim
check-merge-attrs
check-lifecycle-registration
check-survey-record
check-audit-roster
check-audit-findings
check-gap-inbox-neutrality
check-disposed-findings
check-scratch-citation
check-stamp-subject
check-dispatch-entry
# spec: gate-sdk/SPEC.md §check-gate-substrate-parity — assertion I's own declaration grammar
# (§The install disposition's `# smoke-unregistered:` sibling on a second roster). These four
# read LIFECYCLE_KIT_SKILLS_DIR (default .claude/commands); this script vendors no skill files
# there, so each finds nothing rather than exercising real coverage.
# unregistered: check-lesson-disposition — its subject is TASK-QUEUE.md's Lessons Learned entries at HEAD vs the worktree; the scratch consumer's seeded queue carries none
# unregistered: check-shim-restatement — its subject is a binding shim under .claude/commands; the scratch consumer vendors no skill files there
# unregistered: check-stage-skill-coverage — its subject is stage-to-skill coverage under .claude/commands; the scratch consumer vendors no skill files there
# unregistered: check-skill-binding — its subject is a binding directive under .claude/commands; the scratch consumer vendors no skill files there
EOF

if [[ ! -f TASK-QUEUE.md ]]; then
    cat > TASK-QUEUE.md <<'EOF'
# TASK-QUEUE.md — smoke consumer work queue

## Iteration: —

---

## New Features

## Technical Debt

## Deferred

## Done
EOF
fi

mkdir -p .workflow
cat > .workflow/WORKFLOW-STATE.txt <<EOF
# contract: lifecycle-kit/SPEC.md §check-stage-evidence

---

— scope smoke001 $(date +%F) $(git rev-parse --short HEAD)
EOF

# spec: lifecycle-kit/SPEC.md §check-survey-record — file a real block off the seed commit so the
# gate's registration exercises its actual grammar, rev-existence and corpus-match assertions, not the absent-record
# inert pass (the optional-surface case that gate is designed never to redden on)
bash "$SDK/bin/run-gates.sh" --emit file-survey \
    "smoke: does a freshly vendored install leave a survey record check-survey-record can parse" \
    "." \
    "bash gate-sdk/bin/run-gates.sh --for .workflow/survey-record.md" \
    "none" \
    "yes — a filed block naming the seed commit parses clean" >/dev/null

# spec: lifecycle-kit/SPEC.md §check-disposed-findings — seed one well-formed record so the gate's
# registration exercises the record grammar, not the absent-record clean pass
cat > .workflow/disposed-findings.txt <<'EOF'
# contract: lifecycle-kit/SPEC.md §The disposed-findings record — - <YYYY-MM-DD> — `<term>`[, `<term>`]… — <finding and ground>
- 2026-01-02 — `smoke-runner-image` — a smoke finding discarded on a ground that still holds.
EOF

# spec: lifecycle-kit/README.md §Install — step 4 points the consumer's own always-loaded agent file at the machine; run it on the consumer, not only on a scratch copy, or check-lifecycle-registration has nothing to hold
if [[ ! -f CLAUDE.md ]]; then
    cat > CLAUDE.md <<'EOF'
# CLAUDE.md — smoke consumer

Resident bindings the consumer keeps.
EOF
fi
bash "$SDK/bin/run-gates.sh" --install-lifecycle >/dev/null

bash "$SDK/bin/run-gates.sh" --emit graph > scripts/CHECK-GRAPH.html

# spec: gate-sdk/SPEC.md §Consumer smoke — pinned after the artifacts above, never before them
# spec: gate-sdk/SPEC.md §lib/gate.sh — the binary pinned absolute off its own default spelling,
# because two of the dispatches below run from a sandbox cwd where the knob's repo-relative
# default resolves to nothing (the rule lib/test-hermetic.sh already applies in the test lane)
smoke_bin="$(gate_native_bin)"
gate_path_rooted "$smoke_bin" || export GATE_SDK_NATIVE_BIN="$PWD/$smoke_bin"
unset smoke_bin

# spec: lifecycle-kit/SPEC.md §bin/enter-stage.sh — exercise the --enter-stage arm end-to-end under .tmp (advisory tooling, no fixture pair). The knob paths are absolute, so the front-end's cd to the git toplevel leaves every one of them resolving where this smoke put it.
es="$PWD/.tmp/enter-stage-smoke"
rm -rf "$es"; mkdir -p "$es/.workflow" "$es/sessions" "$es/tmp"
: > "$es/sessions/aabbccdd-0000-0000-0000-000000000000.jsonl"
cat > "$es/TASK-QUEUE.md" <<'EOF'
# smoke queue
## Iteration: prev-iter

---

## New Features
## Technical Debt
## Deferred
## Done
EOF
cat > "$es/.workflow/WORKFLOW-STATE.txt" <<'EOF'
# contract

---

prev-iter close ffffffff 2020-01-01 none
EOF

es_run() {
    env -u CLAUDE_CODE_SESSION_ID -u CLAUDE_CODE_CHILD_SESSION -u LIFECYCLE_KIT_SESSION_ID \
    LIFECYCLE_KIT_QUEUE_FILE="$es/TASK-QUEUE.md" \
    LIFECYCLE_KIT_STATE_FILE="$es/.workflow/WORKFLOW-STATE.txt" \
    LIFECYCLE_KIT_SESSIONS_DIR="$es/sessions" \
    GATE_SDK_TMP_DIR="$es/tmp" \
    bash "$SDK/bin/run-gates.sh" --enter-stage "$@"
}
esq="$es/TASK-QUEUE.md"; ess="$es/.workflow/WORKFLOW-STATE.txt"; d="$(date +%F)"

es_run scope >/dev/null
grep -q "^## Iteration: —\$" "$esq" || { echo "smoke(enter-stage): scope header wrong" >&2; exit 1; }
grep -Eq "^— scope aabbccdd $d ([0-9a-f]{7,40}|none)\$" "$ess" || { echo "smoke(enter-stage): scope stamp missing or carries no head field" >&2; exit 1; }
if grep -q 'prev-iter' "$ess"; then echo "smoke(enter-stage): state not truncated on reset" >&2; exit 1; fi

# spec: lifecycle-kit/SPEC.md §The stamp protocol — a non-boundary entry writes the evidence file ONLY: the cursor advances by the appended stamp and the queue is byte-identical afterwards
cp "$esq" "$es/q.before"
es_run align >/dev/null
cmp -s "$es/q.before" "$esq" || { echo "smoke(enter-stage): a non-boundary entry wrote the queue" >&2; exit 1; }
grep -Eq "^— align aabbccdd $d ([0-9a-f]{7,40}|none)\$" "$ess" || { echo "smoke(enter-stage): align stamp missing or carries no head field" >&2; exit 1; }
grep -Eq "^— scope aabbccdd $d ([0-9a-f]{7,40}|none)\$" "$ess" || { echo "smoke(enter-stage): scope stamp lost on append" >&2; exit 1; }
[[ "$(awk '/^---[[:space:]]*$/{f=1;next} f && NF {l=$2} END{print l}' "$ess")" == align ]] \
    || { echo "smoke(enter-stage): cursor did not advance to align" >&2; exit 1; }

es_run align >/dev/null
if [[ "$(grep -c "^— align aabbccdd " "$ess")" -ne 1 ]]; then
    echo "smoke(enter-stage): idempotent re-entry duplicated the align stamp" >&2; exit 1
fi

# spec: lifecycle-kit/SPEC.md §bin/enter-stage.sh — a surplus argument after the stage is a refusal, never a silent drop: an unread trailing --simulate turns a read-only probe into a real stamp, and only an end-to-end run proves the stamp did not land
cp "$esq" "$es/q.before"; cp "$ess" "$es/s.before"
es_rc=0; es_run build --simulate >/dev/null 2>&1 || es_rc=$?
[[ "$es_rc" -eq 2 ]] || { echo "smoke(enter-stage): a trailing --simulate must be a usage refusal (exit 2), got $es_rc" >&2; exit 1; }
cmp -s "$es/s.before" "$ess" || { echo "smoke(enter-stage): a trailing --simulate stamped for real" >&2; exit 1; }
cmp -s "$es/q.before" "$esq" || { echo "smoke(enter-stage): a trailing --simulate wrote the queue" >&2; exit 1; }

grep -v '^## Iteration:' "$esq" > "$es/q.headerless"; cp "$es/q.headerless" "$esq"
cp "$esq" "$es/q.before"; cp "$ess" "$es/s.before"
if es_run build >/dev/null 2>&1; then echo "smoke(enter-stage): should refuse a headerless queue" >&2; exit 1; fi
cmp -s "$es/s.before" "$ess" || { echo "smoke(enter-stage): wrote state on a refusal" >&2; exit 1; }
cmp -s "$es/q.before" "$esq" || { echo "smoke(enter-stage): wrote queue on a refusal" >&2; exit 1; }

# spec: lifecycle-kit/SPEC.md §bin/enter-stage.sh — LIFECYCLE_KIT_ENTRY_PREFLIGHT: a red entry command refuses the entry (no writes), a green one lets it through
cat > "$esq" <<'EOF'
# smoke queue
## Iteration: pf-iter

---

## New Features
## Technical Debt
## Deferred
## Done
EOF
cat > "$ess" <<EOF
# contract

---

pf-iter build aabbccdd $d none
EOF
cat > "$es/preflight-stub.sh" <<'STUB'
#!/usr/bin/env bash
[[ -f "$(dirname "$0")/preflight-ok" ]]
STUB
chmod +x "$es/preflight-stub.sh"
cat > "$es/stages.knobs" <<STAGES
LIFECYCLE_KIT_ENTRY_PREFLIGHT[] = validate=$es/preflight-stub.sh
STAGES

es_pf_run() {
    env -u CLAUDE_CODE_SESSION_ID -u CLAUDE_CODE_CHILD_SESSION -u LIFECYCLE_KIT_SESSION_ID \
    LIFECYCLE_KIT_QUEUE_FILE="$esq" \
    LIFECYCLE_KIT_STATE_FILE="$ess" \
    LIFECYCLE_KIT_SESSIONS_DIR="$es/sessions" \
    GATE_SDK_TMP_DIR="$es/tmp" \
    LIFECYCLE_KIT_KNOB_FILE="$es/stages.knobs" \
    bash "$SDK/bin/run-gates.sh" --enter-stage "$@"
}

cp "$esq" "$es/q.before"; cp "$ess" "$es/s.before"
if es_pf_run validate >/dev/null 2>&1; then echo "smoke(enter-stage): red preflight should refuse the entry" >&2; exit 1; fi
cmp -s "$es/s.before" "$ess" || { echo "smoke(enter-stage): wrote state on a preflight refusal" >&2; exit 1; }
cmp -s "$es/q.before" "$esq" || { echo "smoke(enter-stage): wrote queue on a preflight refusal" >&2; exit 1; }

touch "$es/preflight-ok"
es_pf_run validate >/dev/null || { echo "smoke(enter-stage): green preflight should let the entry through" >&2; exit 1; }
[[ "$(awk '/^---[[:space:]]*$/{f=1;next} f && NF {l=$2} END{print l}' "$ess")" == validate ]] \
    || { echo "smoke(enter-stage): green preflight did not advance the cursor to validate" >&2; exit 1; }
grep -Eq "^pf-iter validate aabbccdd $d ([0-9a-f]{7,40}|none)\$" "$ess" || { echo "smoke(enter-stage): green preflight did not stamp" >&2; exit 1; }

# spec: lifecycle-kit/SPEC.md §bin/enter-stage.sh — --simulate: would-no-op, would-pass, would-refuse; read-only and prefix-marked in all three
cp "$esq" "$es/q.before"; cp "$ess" "$es/s.before"
out="$(es_pf_run --simulate validate 2>&1)" || { echo "smoke(enter-stage): --simulate of a stamped stage should exit 0" >&2; exit 1; }
grep -q "idempotent no-op" <<<"$out" || { echo "smoke(enter-stage): --simulate did not report the would-be no-op: $out" >&2; exit 1; }
out="$(es_pf_run --simulate close 2>&1)" || { echo "smoke(enter-stage): --simulate of a clean entry should exit 0" >&2; exit 1; }
grep -q "would proceed" <<<"$out" || { echo "smoke(enter-stage): --simulate did not report would-proceed: $out" >&2; exit 1; }
if out="$(es_pf_run --simulate build 2>&1)"; then
    echo "smoke(enter-stage): --simulate of an unstamped predecessor should exit 1" >&2; exit 1
fi
grep -q "would refuse" <<<"$out" || { echo "smoke(enter-stage): --simulate did not relay the refusal: $out" >&2; exit 1; }
if grep -qv "^enter-stage (simulate): " <<<"$out"; then
    echo "smoke(enter-stage): --simulate emitted an unprefixed line: $out" >&2; exit 1
fi
cmp -s "$es/s.before" "$ess" || { echo "smoke(enter-stage): --simulate wrote state" >&2; exit 1; }
cmp -s "$es/q.before" "$esq" || { echo "smoke(enter-stage): --simulate wrote queue" >&2; exit 1; }

# spec: lifecycle-kit/SPEC.md §bin/enter-stage.sh — the one-shot pre-flight valve on a live install: an armed line admits the entry the same red command would otherwise refuse, the state token flips to used, and --simulate reports the would-be admission ahead of it without touching the ledger
esv="$es/preflight-valve.txt"
printf '# contract: lifecycle-kit/SPEC.md §bin/enter-stage.sh\n' > "$esv"
cat > "$es/valve-stages.knobs" <<STAGES
LIFECYCLE_KIT_ENTRY_PREFLIGHT[] = close=$es/preflight-stub.sh
LIFECYCLE_KIT_PREFLIGHT_VALVE_FILE = $esv
STAGES
es_valve_run() {
    env -u CLAUDE_CODE_SESSION_ID -u CLAUDE_CODE_CHILD_SESSION -u LIFECYCLE_KIT_SESSION_ID \
    LIFECYCLE_KIT_QUEUE_FILE="$esq" \
    LIFECYCLE_KIT_STATE_FILE="$ess" \
    LIFECYCLE_KIT_SESSIONS_DIR="$es/sessions" \
    GATE_SDK_TMP_DIR="$es/tmp" \
    LIFECYCLE_KIT_KNOB_FILE="$es/valve-stages.knobs" \
    bash "$SDK/bin/run-gates.sh" --enter-stage "$@"
}
rm -f "$es/preflight-ok"
cp "$ess" "$es/s.before"
if es_valve_run close >/dev/null 2>&1; then echo "smoke(enter-stage): an unarmed valve should leave the red preflight refusing" >&2; exit 1; fi
cmp -s "$es/s.before" "$ess" || { echo "smoke(enter-stage): wrote state on an unarmed valve refusal" >&2; exit 1; }
printf 'pf-iter close armed the accepted red only this stage can file against\n' >> "$esv"
cp "$esv" "$es/v.before"
out="$(es_valve_run --simulate close 2>&1)" || { echo "smoke(enter-stage): --simulate of an armed entry should exit 0 -- $out" >&2; exit 1; }
grep -q "would be consumed" <<<"$out" || { echo "smoke(enter-stage): --simulate did not report the would-be admission: $out" >&2; exit 1; }
cmp -s "$es/v.before" "$esv" || { echo "smoke(enter-stage): --simulate wrote the valve ledger" >&2; exit 1; }
out="$(es_valve_run close 2>&1)" || { echo "smoke(enter-stage): an armed valve should admit the entry -- $out" >&2; exit 1; }
grep -q "valve admitted this entry" <<<"$out" || { echo "smoke(enter-stage): the admitted entry printed no valve report: $out" >&2; exit 1; }
grep -q "^pf-iter close used " "$esv" || { echo "smoke(enter-stage): the admitted entry did not consume the armed line" >&2; exit 1; }
grep -Eq "^pf-iter close aabbccdd $d ([0-9a-f]{7,40}|none)\$" "$ess" || { echo "smoke(enter-stage): the admitted entry did not stamp" >&2; exit 1; }

# spec: gate-sdk/SPEC.md §The bin/-tool contract — behavioral coverage, one member at a time: help on stdout at exit 0, an unrecognized leading '-' refused on stderr at exit 2, and the capture members' durable surface byte-unchanged after both (a test reading exit codes alone passes the bug)
av="$es/argv"; mkdir -p "$av"
printf '# contract: seeded\n- 2026-01-01 — a real bullet\n' > "$av/inbox.md"
printf '# contract: seeded\n\n## 2026-01-01 scope — a seeded survey\n- corpus: x\n- oracle: y\n- rev: z\n- finding: w\n' > "$av/record.md"
cp "$av/inbox.md" "$av/inbox.before"; cp "$av/record.md" "$av/record.before"

emit_run() {
    local arm="$1"; shift
    env LIFECYCLE_KIT_GAP_INBOX_FILE="$av/inbox.md" \
        LIFECYCLE_KIT_SURVEY_RECORD_FILE="$av/record.md" \
        bash "$SDK/bin/run-gates.sh" --emit "$arm" "$@"
}

# spec: gate-sdk/SPEC.md §The bin/-tool contract — the help half is still owed, and it is now owed by an arm rather than by a bin/ member: the per-tool loop this replaces held exactly one member, and the enter-stage port emptied it (file-gap.sh's two cases had already retired with its own port). Asserted through the front-end that now carries the arm, so what is covered is the reachable spelling rather than a script that no longer exists.
for h in --help -h; do
    out="$(es_run "$h" 2>/dev/null)" \
        || { echo "smoke(argv): --enter-stage $h should exit 0" >&2; exit 1; }
    grep -q '^usage: ' <<<"$out" \
        || { echo "smoke(argv): --enter-stage $h wrote no usage to stdout: $out" >&2; exit 1; }
done

# spec: lifecycle-kit/SPEC.md §The committed gap inbox — the discriminating half of the capture arm's argv contract, the seam a crate unit test cannot see: the front-end resolves --emit file-gap, a leading-dash prose is still exit 2 through the front-end, and the inbox is byte-unchanged after the refusal (a test reading exit codes alone passes the bug). The grammar cases are pinned in the ported module's own #[cfg(test)] tests, where check-crate-arms runs them.
rc=0; emit_run file-gap --list >/dev/null 2>&1 || rc=$?
[[ "$rc" -eq 2 ]] || { echo "smoke(argv): --emit file-gap refused --list with exit $rc, want 2" >&2; exit 1; }
so="$(emit_run file-gap --list 2>/dev/null)" || true
[[ -z "$so" ]] || { echo "smoke(argv): --emit file-gap wrote usage to stdout on a refusal: $so" >&2; exit 1; }

# spec: lifecycle-kit/SPEC.md §The survey record — the discriminating half of the capture arm's argv contract, the seam a crate unit test cannot see: the front-end resolves --emit file-survey, a flag in the FIFTH slot is still exit 2 through the front-end, and the record is byte-unchanged after the refusal (a test reading exit codes alone passes the bug). The grammar cases are pinned in the ported module's own #[cfg(test)] tests, where check-crate-arms runs them.
rc=0; emit_run file-survey q c o e --finding >/dev/null 2>&1 || rc=$?
[[ "$rc" -eq 2 ]] || { echo "smoke(argv): --emit file-survey took a flag in its fifth slot (exit $rc)" >&2; exit 1; }

cmp -s "$av/inbox.before" "$av/inbox.md" \
    || { echo "smoke(argv): the file-gap arm wrote the gap inbox on a refusal path" >&2; exit 1; }
cmp -s "$av/record.before" "$av/record.md" \
    || { echo "smoke(argv): the file-survey arm wrote the survey record on a refusal path" >&2; exit 1; }

# spec: lifecycle-kit/SPEC.md §The survey record — the other half of that seam: a SET consumer knob
# actually reaches the arm's write, which the refusal above cannot show
emit_run file-survey "smoke: does a set record knob reach the arm" . o e f >/dev/null
grep -q -- '— smoke: does a set record knob reach the arm$' "$av/record.md" \
    || { echo "smoke(argv): a set LIFECYCLE_KIT_SURVEY_RECORD_FILE did not reach the file-survey arm" >&2; exit 1; }

# spec: gate-sdk/SPEC.md §The bin/-tool contract — '--' ends option processing, so the refusal never makes a legitimate filing unfileable
emit_run file-gap -- "--list is captured at exit 0" >/dev/null
grep -q -- '— --list is captured at exit 0$' "$av/inbox.md" \
    || { echo "smoke(argv): --emit file-gap -- did not file prose beginning with a dash" >&2; exit 1; }

# spec: lifecycle-kit/SPEC.md §bin/install-lifecycle.sh — exercise the injector + check-lifecycle-registration end-to-end under .tmp (advisory tool, no fixture pair)
il="$es/agent"; mkdir -p "$il"
cat > "$il/CLAUDE.md" <<'EOF'
# Scratch agent file

Resident context the consumer keeps.
EOF
il_run() { LIFECYCLE_KIT_AGENT_FILE="$il/CLAUDE.md" bash "$SDK/bin/run-gates.sh" --install-lifecycle; }
il_gate() { ( export LIFECYCLE_KIT_AGENT_FILE="$il/CLAUDE.md"; kit_gate check-lifecycle-registration ); }

il_run >/dev/null
grep -q "<!-- lifecycle-kit:begin -->" "$il/CLAUDE.md" || { echo "smoke(install-lifecycle): block not injected" >&2; exit 1; }
il_gate >/dev/null || { echo "smoke(install-lifecycle): a freshly installed block should pass the parity gate" >&2; exit 1; }

cp "$il/CLAUDE.md" "$il/before"
il_run >/dev/null
cmp -s "$il/before" "$il/CLAUDE.md" || { echo "smoke(install-lifecycle): re-run was not idempotent" >&2; exit 1; }

sed -i 's#`/close`##' "$il/CLAUDE.md"
if il_gate >/dev/null 2>&1; then echo "smoke(install-lifecycle): a staled block should redden the parity gate" >&2; exit 1; fi

# spec: lifecycle-kit/SPEC.md §bin/install-lifecycle.sh — the survey line names the record the knob resolves to, so a moved record stales the block and a re-run renders the new path
il_run >/dev/null
if LIFECYCLE_KIT_SURVEY_RECORD_FILE=notes/surveys.md il_gate >/dev/null 2>&1; then
    echo "smoke(install-lifecycle): a moved survey record should stale the block" >&2; exit 1
fi
LIFECYCLE_KIT_SURVEY_RECORD_FILE=notes/surveys.md il_run >/dev/null
grep -qF 'read the survey record, `notes/surveys.md`, and run its witness' "$il/CLAUDE.md" \
    || { echo "smoke(install-lifecycle): a re-run did not render the moved survey record's path" >&2; exit 1; }
LIFECYCLE_KIT_SURVEY_RECORD_FILE=notes/surveys.md il_gate >/dev/null \
    || { echo "smoke(install-lifecycle): a block re-rendered for the moved record should read clean" >&2; exit 1; }
il_run >/dev/null

# spec: lifecycle-kit/SPEC.md §bin/install-lifecycle.sh — exercise the merge-attribute + driver-config steps and check-merge-attrs end-to-end in a scratch git repo (advisory tool, no fixture pair)
ma="$es/merge-attrs"; mkdir -p "$ma"
git -C "$ma" init -q
printf '# Scratch agent file\n' > "$ma/CLAUDE.md"
( cd "$ma" && bash "$SDK/bin/run-gates.sh" --install-lifecycle >/dev/null )
grep -q "^# lifecycle-kit:merge:begin\$" "$ma/.gitattributes" || { echo "smoke(install-lifecycle): merge-attribute block not injected into .gitattributes" >&2; exit 1; }
grep -q "^\.workflow/WORKFLOW-STATE.txt merge=iteration-scoped\$" "$ma/.gitattributes" || { echo "smoke(install-lifecycle): state-file merge attribute missing" >&2; exit 1; }
[[ "$(git -C "$ma" config --get merge.iteration-scoped.driver)" == "true" ]] || { echo "smoke(install-lifecycle): keep-ours driver not registered in git config" >&2; exit 1; }
( cd "$ma" && kit_gate check-merge-attrs >/dev/null ) || { echo "smoke(install-lifecycle): a freshly installed .gitattributes should pass the parity gate" >&2; exit 1; }

cp "$ma/.gitattributes" "$ma/before"
( cd "$ma" && bash "$SDK/bin/run-gates.sh" --install-lifecycle >/dev/null )
cmp -s "$ma/before" "$ma/.gitattributes" || { echo "smoke(install-lifecycle): merge-attribute re-run was not idempotent" >&2; exit 1; }

printf 'README.md merge=iteration-scoped\n' >> "$ma/.gitattributes"   # smuggled reverse-edge line
if ( cd "$ma" && kit_gate check-merge-attrs >/dev/null 2>&1 ); then
    echo "smoke(install-lifecycle): a smuggled out-of-set merge attribute should redden the parity gate" >&2; exit 1
fi

# spec: lifecycle-kit/SPEC.md §The stage-machine adapters — the validator compiles a configured lock-reason pattern under bash, and a pattern that compiles must leave the arm able to re-emit a consumer's derived surfaces. Exercised with a real pattern set, because the kit default is empty and an unconfigured run never reaches the branch.
printf 'LIFECYCLE_KIT_WORKTREE_LOCK_PID_RE = ^held by pid ([0-9]+)$\n' > "$ma/lock-stages.knobs"
( cd "$ma" && LIFECYCLE_KIT_KNOB_FILE=lock-stages.knobs bash "$SDK/bin/run-gates.sh" --install-lifecycle >/dev/null ) \
    || { echo "smoke(install-lifecycle): a configured lock-reason pattern aborted the installer" >&2; exit 1; }

# spec: lifecycle-kit/SPEC.md §bin/session-id.sh — the derivation order: env-first, agent- strip, widened + child-narrowed subagents scan (advisory tool, no fixture pair)
sid="$es/sid"; mkdir -p "$sid"
sid_run() { env -u CLAUDE_CODE_SESSION_ID -u CLAUDE_CODE_CHILD_SESSION -u LIFECYCLE_KIT_SESSION_ID -u LIFECYCLE_KIT_SESSIONS_DIR "$@" bash "$SDK/bin/run-gates.sh" --emit session-id; }

o="$(sid_run LIFECYCLE_KIT_SESSION_ID=agent-deadbeefcafe0000)"           # source 1, agent- strip
[[ "$o" == "deadbeef" ]] || { echo "smoke(session-id): override did not strip agent- (got '$o')" >&2; exit 1; }
o="$(sid_run CLAUDE_CODE_SESSION_ID=abcdef0123456789)"                    # source 2 (CHILD unset)
[[ "$o" == "abcdef01" ]] || { echo "smoke(session-id): harness session id not used (got '$o')" >&2; exit 1; }

lead="11112222-3333-4444-5555-666677778888"                              # source 2 skipped when CHILD set → narrowed scan
mkdir -p "$sid/tree/$lead/subagents"
: > "$sid/tree/$lead/subagents/agent-aaaabbbbccccdddd.jsonl"
: > "$sid/tree/$lead.jsonl"
touch -d '2020-01-01T00:00:00' "$sid/tree/$lead/subagents/agent-aaaabbbbccccdddd.jsonl"
touch -d '2025-01-01T00:00:00' "$sid/tree/$lead.jsonl"                    # lead top-level newer, yet excluded
o="$(sid_run CLAUDE_CODE_CHILD_SESSION=1 CLAUDE_CODE_SESSION_ID=$lead LIFECYCLE_KIT_SESSIONS_DIR=$sid/tree)"
[[ "$o" == "aaaabbbb" ]] || { echo "smoke(session-id): dispatched child did not narrow to subagents (got '$o')" >&2; exit 1; }

spur="ccccdddd-1111-2222-3333-444455556666"                             # spurious flag: empty subagents/ + top-level transcript → fall back to env uuid
mkdir -p "$sid/spur/$spur/subagents"                                     # subagents/ dir exists but empty
: > "$sid/spur/$spur.jsonl"
o="$(sid_run CLAUDE_CODE_CHILD_SESSION=1 CLAUDE_CODE_SESSION_ID=$spur LIFECYCLE_KIT_SESSIONS_DIR=$sid/spur)"
[[ "$o" == "ccccdddd" ]] || { echo "smoke(session-id): spurious flag did not fall back to top-level uuid (got '$o')" >&2; exit 1; }

mkdir -p "$sid/tree2/somelead/subagents"                                 # source 3 widened glob, no env id vars
: > "$sid/tree2/somelead/subagents/agent-9999888877776666.jsonl"
o="$(sid_run LIFECYCLE_KIT_SESSIONS_DIR=$sid/tree2)"
[[ "$o" == "99998888" ]] || { echo "smoke(session-id): widened subagents glob did not resolve (got '$o')" >&2; exit 1; }

# spec: lifecycle-kit/SPEC.md §bin/enter-stage.sh — LIFECYCLE_KIT_BOUNDARY_REQUIRE: at the iteration boundary each member must carry a line naming the closing iteration, else refuse (fail-closed on a missing file); a never-named (—) closing iteration skips the check
br="$es/boundary-require"; mkdir -p "$br/.workflow"
brq="$br/TASK-QUEUE.md"; brs="$br/.workflow/WORKFLOW-STATE.txt"; brd="$br/.workflow/release-disposition.txt"
write_br_fixture() {   # $1 = header (and stamp) iteration name
    cat > "$brq" <<EOF
# smoke queue
## Iteration: $1

---

## New Features
## Technical Debt
## Deferred
## Done
EOF
    cat > "$brs" <<EOF
# contract

---

$1 close aabbccdd $d none
EOF
}
cat > "$br/stages.knobs" <<STAGES
LIFECYCLE_KIT_BOUNDARY_REQUIRE[] = $brd
STAGES
br_run() {
    env -u CLAUDE_CODE_SESSION_ID -u CLAUDE_CODE_CHILD_SESSION -u LIFECYCLE_KIT_SESSION_ID \
    LIFECYCLE_KIT_QUEUE_FILE="$brq" \
    LIFECYCLE_KIT_STATE_FILE="$brs" \
    LIFECYCLE_KIT_SESSIONS_DIR="$es/sessions" \
    GATE_SDK_TMP_DIR="$es/tmp" \
    LIFECYCLE_KIT_KNOB_FILE="$br/stages.knobs" \
    bash "$SDK/bin/run-gates.sh" --enter-stage "$@"
}

write_br_fixture closing-iter                                            # (a) member missing the closing-iteration line → refuse
printf '# contract\n' > "$brd"
cp "$brq" "$br/q.before"; cp "$brs" "$br/s.before"
if br_run scope >/dev/null 2>&1; then echo "smoke(enter-stage): boundary-require should refuse a member missing the closing-iteration line" >&2; exit 1; fi
cmp -s "$br/s.before" "$brs" || { echo "smoke(enter-stage): wrote state on a boundary-require refusal" >&2; exit 1; }
cmp -s "$br/q.before" "$brq" || { echo "smoke(enter-stage): wrote queue on a boundary-require refusal" >&2; exit 1; }

write_br_fixture closing-iter                                            # (b) member absent from disk → fail-closed refusal
rm -f "$brd"
cp "$brs" "$br/s.before"
if br_run scope >/dev/null 2>&1; then echo "smoke(enter-stage): boundary-require should fail closed on an absent member" >&2; exit 1; fi
cmp -s "$br/s.before" "$brs" || { echo "smoke(enter-stage): wrote state on a fail-closed boundary-require refusal" >&2; exit 1; }

write_br_fixture closing-iter                                            # (c) member names the closing iteration → boundary entry proceeds
printf '# contract\n\nclosing-iter release none — smoke basis\n' > "$brd"
br_run scope >/dev/null || { echo "smoke(enter-stage): boundary-require should pass when the member names the closing iteration" >&2; exit 1; }
grep -q "^## Iteration: —\$" "$brq" || { echo "smoke(enter-stage): boundary-require pass did not reset the header" >&2; exit 1; }

write_br_fixture —                                                       # (d) never-named (—) closing iteration skips the check even with no line
printf '# contract\n' > "$brd"
br_run scope >/dev/null || { echo "smoke(enter-stage): boundary-require should skip a never-named closing iteration" >&2; exit 1; }

# spec: lifecycle-kit/SPEC.md §The committed gap inbox — the iteration-boundary gap-inbox check: one detector, two dispositions. A close-skipped boundary refuses (the Lessons-refusal contract, nothing written); a post-close one admits and carries the bullets; an empty (header-only) inbox passes either way.
gp="$es/gap-inbox"; mkdir -p "$gp/.workflow"
gpq="$gp/TASK-QUEUE.md"; gps="$gp/.workflow/WORKFLOW-STATE.txt"; gpi="$gp/.workflow/gap-inbox.md"
cat > "$gpq" <<EOF
# smoke queue
## Iteration: gap-iter

---

## New Features
## Technical Debt
## Deferred
## Done
## Lessons Learned
EOF
gp_seed_state() {  # $1 = the last stage the closing iteration reached
    cat > "$gps" <<EOF
# contract

---

gap-iter scope aabbccdd $d none
gap-iter $1 aabbccdd $d none
EOF
}
gp_seed_state build
cat > "$gp/stages.knobs" <<STAGES
LIFECYCLE_KIT_GAP_INBOX_FILE = $gpi
STAGES
gp_run() {
    env -u CLAUDE_CODE_SESSION_ID -u CLAUDE_CODE_CHILD_SESSION -u LIFECYCLE_KIT_SESSION_ID \
    LIFECYCLE_KIT_QUEUE_FILE="$gpq" \
    LIFECYCLE_KIT_STATE_FILE="$gps" \
    LIFECYCLE_KIT_SESSIONS_DIR="$es/sessions" \
    GATE_SDK_TMP_DIR="$es/tmp" \
    LIFECYCLE_KIT_KNOB_FILE="$gp/stages.knobs" \
    bash "$SDK/bin/run-gates.sh" --enter-stage "$@"
}
printf '# contract: gap inbox\n- 2026-07-17 — an untriaged gap bullet\n' > "$gpi"   # (a) close-skipped + non-empty inbox → refuse, nothing written
cp "$gpq" "$gp/q.before"; cp "$gps" "$gp/s.before"
if gp_run scope >/dev/null 2>&1; then echo "smoke(enter-stage): should refuse a boundary entry while the gap inbox holds bullets and the closing stage was skipped" >&2; exit 1; fi
cmp -s "$gp/s.before" "$gps" || { echo "smoke(enter-stage): wrote state on a gap-inbox refusal" >&2; exit 1; }
cmp -s "$gp/q.before" "$gpq" || { echo "smoke(enter-stage): wrote queue on a gap-inbox refusal" >&2; exit 1; }
gp_sim="$(gp_run --simulate scope 2>&1)" || true
grep -q 'would be refused' <<<"$gp_sim" || { echo "smoke(enter-stage): --simulate did not relay the close-skipped gap-inbox refusal -- $gp_sim" >&2; exit 1; }
grep -q 'help:' <<<"$gp_sim" || { echo "smoke(enter-stage): --simulate relayed a refusal without its recovery -- $gp_sim" >&2; exit 1; }
gp_seed_state close                                                                  # (b) post-close + non-empty inbox → admit, carrying the bullets
gp_out="$(gp_run scope 2>&1)" || { echo "smoke(enter-stage): a post-close gap inbox should not refuse a boundary entry -- $gp_out" >&2; exit 1; }
grep -q 'intake' <<<"$gp_out" || { echo "smoke(enter-stage): the post-close admission printed no carried-bullet advisory -- $gp_out" >&2; exit 1; }
grep -q '2026-07-17' <<<"$gp_out" || { echo "smoke(enter-stage): the post-close advisory did not name the carried bullet -- $gp_out" >&2; exit 1; }
grep -q '^- 2026-07-17' "$gpi" || { echo "smoke(enter-stage): the admitted entry consumed the carried bullet" >&2; exit 1; }
grep -q "^## Iteration: —\$" "$gpq" || { echo "smoke(enter-stage): the post-close admission did not reset the header" >&2; exit 1; }
printf '# contract: gap inbox\n' > "$gpi"                                            # (c) header-only inbox → boundary entry proceeds
gp_seed_state close
gp_run scope >/dev/null || { echo "smoke(enter-stage): a header-only gap inbox should not refuse a boundary entry" >&2; exit 1; }
grep -q "^## Iteration: —\$" "$gpq" || { echo "smoke(enter-stage): gap-inbox pass did not reset the header" >&2; exit 1; }

# spec: lifecycle-kit/SPEC.md §The peer request channel — the vendored install's front-end answers the arms over a scratch channel outside the tree: a request files and prints its id, lists as received, and takes a filed reply
pc="$(mktemp -d)"
pc_run() { LIFECYCLE_KIT_PEER_CHANNEL="$pc" bash "$SDK/bin/run-gates.sh" --emit "$@"; }
pc_id="$(printf '## need\nan ask\n\n## repro\nrun it\n\n## wanted\nadmit it\n\n## evidence\nthe log\n' | pc_run peer-file smoke-peer)" \
    || { echo "smoke(peer): --emit peer-file did not file a request -- $pc_id" >&2; rm -rf "$pc"; exit 1; }
[[ -f "$pc/$pc_id.md" ]] || { echo "smoke(peer): the printed id names no request: $pc_id" >&2; rm -rf "$pc"; exit 1; }
pc_row="$(pc_run peer-list)"
[[ "$pc_row" == "$pc_id"$'\tsmoke-peer\t'*$'\treceived\tan ask\t-' ]] || { echo "smoke(peer): --emit peer-list did not list the request as received -- $pc_row" >&2; rm -rf "$pc"; exit 1; }
pc_out="$(pc_run peer-reply "$pc_id" filed smoke-slug)"
[[ "$pc_out" == "$pc_id filed smoke-slug" ]] || { echo "smoke(peer): --emit peer-reply did not record the move -- $pc_out" >&2; rm -rf "$pc"; exit 1; }
rm -rf "$pc"

rm -rf "$es"
