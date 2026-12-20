# contract: lifecycle-kit/SPEC.md §The survey record — carried surveys, one block per survey; boundary-truncated, cited only behind a passing witness.

## 2026-12-21 scope — Which of the candidate context deliverables (a) agent-type rule carriage, (b) compaction re-inject, (c) cross-layer duplicate review, (d) load checks, (e) failure-vs-context-age measurement, (f) guard digest does shipped mechanism already cover?
- corpus: context-kit/SPEC.md delegation-kit/SPEC.md drift-kit/SPEC.md guard-kit/SPEC.md context-kit/templates/settings-sessionstart.json
- oracle: grep -n -e 'guard-primer' -e 'CONTEXT_KIT_BRIEF_BUDGET' -e 'DELEGATION_KIT_TARGET_CLAUSES' -e 'compact_boundary' -e 'Operative residency' context-kit/SPEC.md delegation-kit/SPEC.md drift-kit/SPEC.md guard-kit/SPEC.md
- rev: 5a0fe546a2f1b15daeae67cd9d4e1174a512fe4d
- finding: (f) partly: --emit guard-primer ships a kit-ranked 8-row digest, carried only by the main-session brief, never by an agent type. (b) partly: the session-start template has no matcher so the brief re-fires on compaction, but carries no re-read-live-state line and no consumer spellings block, and reaches no dispatched agent. (d) partly: CONTEXT_KIT_BRIEF_BUDGET default 9000 folds the brief under the 10,000 harness limit and check-context-load holds the hook piece at it; nothing checks @ references, a budget above the harness limit or off, another hook's output, or a session-start matcher that skips compact. (a) partly: install-delegation's 12 clauses and check-delegation-clauses hold kit clauses in DELEGATION_KIT_CLAUSE_TARGETS only; an agent definition outside the target list is unchecked and no consumer-owned must-carry rule or denied-step clause exists. (e) absent: compaction-census and context-census count compactions and sizes, no failure signal. (c) absent: no review template.
- inferred: whether the harness fires session-start (or any hook) inside a dispatched agent on its compaction; whether a subagent-start hook can inject context

## 2026-12-21 align — Do the sessions dir's top-level transcripts carry 173 PreToolUse-prefixed and 4 rejection tool_result lines, as the context-carriage amendment claimed?
- corpus: none
- oracle: jq count over the seven top-level transcripts of is_error tool_result blocks opening with the prefix and with the rejection text
- rev: 6a603a88f3c862fa206e446a6ce6a0e559330b6c
- finding: 144 prefix results and 3 rejections (raw-line greps 184 and 6); the claimed 173 and 4 do not reproduce. Shapes match: is_error true, string content, tool_use_id present. Subagent transcripts add thousands more. The amendment dropped the counts.
- inferred: none
