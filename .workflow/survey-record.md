# contract: lifecycle-kit/SPEC.md §The survey record — carried surveys, one block per survey; boundary-truncated, cited only behind a passing witness.

## 2026-12-25 scope — Which Deferred entries does scope rank for this iteration, and what cites them?
- corpus: TASK-QUEUE.md
- oracle: bash gate-sdk/bin/run-gates.sh --emit queue-edges
- rev: f43b63b7cd3c83f8a78e3368a29f6d327e636e27
- finding: Live inbound edges reach only benchmark-ab-experiment (2) and design-partner-preview (1); no entry is tagged cost session or iteration and none is at the recurrence threshold, so cost of deferral ranks the pool. First tier: accepted adopter asks (bounded-wait-spelling, task-log-cache-rewrites, compaction-summary-fields, foreign-run-script-operand), then shipped defects filed 2026-12-23 and 2026-12-25. Every other cited slug is retired; none is a premise of a taken unit but amendment-corpus-tree, which shipped.
- inferred: The three independent supersession verdicts are judged from one-line icebox bodies.

## 2026-12-25 spec — What do the harness's compaction and usage records hold, for compaction-summary-fields and task-log-cache-rewrites?
- corpus: none
- oracle: none: a one-shot script over the raw transcripts, not kept
- rev: c4d29a40c95ac61992e22ee03cd1578bfa5e6e8c
- finding: Read by run over 1004 transcripts of this project. Each of 1158 compactions is followed by one user record with isCompactSummary true and string content, 1 to 16 lines after the boundary. durationMs is always an integer. precomputed is true in 1112 and absent in 46, never false. 518 prepared compactions waited over 5 seconds. Of 109404 requests neither first nor after a compaction, 109142 read exactly the previous read plus write, 7 more and 255 less. Five assistant messages carry an all-zero usage and are not requests. Shared message ids come only from sessions copied whole.
- inferred: that another harness version writes the same shape

## 2026-12-25 spec — Which isolated agents did the turn-end hook hold on another tree's record, for isolated-turn-end-tree?
- corpus: none
- oracle: none: a one-shot script joining the hook's log to the transcripts, not kept
- rev: c4d29a40c95ac61992e22ee03cd1578bfa5e6e8c
- finding: Read by run over the turn-end log and 996 agent transcripts of this project. 321 isolated agents, 63 refused, 7 of them held only by another session's main-checkout record. Release by the record's tree together with its last write before the transcript began frees 4, the two held about 49 minutes among them, and holds 3.
- inferred: that the pattern holds on another clone

## 2026-12-25 align — Which kit SPEC sentences outside gate-sdk does the interrupted-consumer-child fix falsify?
- corpus: drift-kit/SPEC.md canon-kit/SPEC.md lifecycle-kit/SPEC.md
- oracle: git grep -n -i -E 'interrupted (run|arm)|outlive its bound|without stopping the command' -- drift-kit/SPEC.md canon-kit/SPEC.md lifecycle-kit/SPEC.md
- rev: 702d523d844c311be4a2e32b68cef16ae68fa50b
- finding: drift-kit/SPEC.md, the item limits section, its interrupted-run limit says the arm ends without stopping the command it waits on and that the command can outlive its bound. The queue entry names only gate-sdk/SPEC.md as owner, so the fix owes that limit's correction too.
- inferred: that no sentence states the same behaviour in other words
