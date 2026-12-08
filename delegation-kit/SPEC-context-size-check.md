# SPEC amendment: context-size-check

Pairs `turn-end-context-size-check`. Nothing holds a dispatched agent to handing off once its context passes a size its consumer's rule sets. An adopter measured code agents averaging 144k tokens per turn, 86% of its agent tokens, under a hand-off rule that nothing enforces. This amendment gives delegation-kit both halves the adopter runs for itself. The first is a before-tool-call **advisory**, never a block, that tells a dispatched agent it is past the configured size. The second is a **context census** over transcripts. For each dispatched agent it reports the peak context, its tokens and wall time, and whether the agent passed the size and kept working until the harness compacted it.

**Direction (scope, owner ruled at scope, not a ruling):** delegation-kit owns both halves. It owns the dispatch hand-off, and `--model-verdict` already reads a dispatched agent's newest usage record. The compaction census stays drift-kit's (`compaction-census`). The census line carries the per-dispatch token and wall time joined to the entry on consult advice. A per-task spend throttle stays refused: agent-budget-guard blocks on the account window, and a per-task budget is a work engine's figure.

**What the tree does today**, each bullet with the probe that settles it:

- No delegation-kit hook runs on a dispatched agent's tool calls. Its three hook members are agent-budget-guard and agent-dispatch-guard, both on matcher `Agent`, and subagent-stop-liveness, on `SubagentStop`. Probe: delegation-kit/SPEC.md §Layout and configuration, the three wiring paragraphs.
- A hook payload carries `agent_id` and `agent_type` only inside a dispatched agent, alongside `transcript_path`. Probe: gate-sdk/SPEC.md §The hook contract, the binding table's common-payload row.
- `--model-verdict` reads the newest assistant record whose usage is not all zero. Probe: delegation-kit/SPEC.md §model-verdict.
- The only context gauge is the statusline arm. It renders the harness's own `context_window.used_percentage` field, a top-level session's figure, and computes none. Probe: `grep -n "used_percentage" native/src/hook/statusline.rs`.
- Measured over 20 top-level and 6463 dispatched-agent transcripts on this box:
  - an assistant record's `message.usage` carries `input_tokens`, `cache_creation_input_tokens`, `cache_read_input_tokens` and `output_tokens`, and streaming repeats a message id across lines;
  - 1098 dispatched-agent transcripts hold a compaction record.

  Probe: `jq -c 'select(.type=="assistant") | .message.usage | keys'` over a transcript under the sessions dir, and `grep -la '"subtype":"compact_boundary"'` over `*/subagents/agent-*.jsonl`. Its record shape is `compaction-census`'s amendment's.
- The context size at a point, `input_tokens + cache_creation_input_tokens + cache_read_input_tokens` of the newest deduplicated assistant record, is **inferred** from the key names. No harness document was read for it, and the statusline's percentage was not reconciled against it. The build's first act is to compare the two on one top-level session and record the result in the section.
- drift-kit already deduplicates usage to the last record per message id. Probe: drift-kit/SPEC.md §The stage-economics meter.

## What changes

### (1) The context reading {design-bearing}

**Not yet applied.** delegation-kit/SPEC.md gains `## The context-size check`, after §model-verdict, opening:

> **The reading.** A transcript's **context** at an assistant record is the sum of that record's `input_tokens`, `cache_creation_input_tokens` and `cache_read_input_tokens`. The record is the last line carrying its message id, read as drift-kit/SPEC.md §The stage-economics meter deduplicates. A record whose usage is all zero is skipped, as §model-verdict skips one, and an unparseable line is skipped. The reading is one crate function, shared by both halves below and by nothing that computes its own sum.
>
> **The size** is `DELEGATION_KIT_CONTEXT_HANDOFF`, a token count. When it is empty, the default, the advisory is off and the census reports peaks with no flag.

The section states the sum's grounds, whichever way the build's reconciliation with the harness's percentage comes out (above). If the two disagree, the section names the gap.

### (2) The advisory hook {design-bearing} {user-facing: a dispatched agent past the configured size gains an advisory on its next tool call; nothing is blocked}

**Not yet applied.** The section continues:

> **`context-size-advisory`** is a before-tool-call hook member. It is registered under `PreToolUse` with no matcher, so every tool call of the session fires it.
>
> **When it is silent.** It exits 0 with nothing written when any of these holds:
>
> - the payload carries no `agent_id`, since a top-level session has the statusline's gauge;
> - the size is empty;
> - the context at the newest record is below the size.
>
> **When it advises.** It advises when the newest record **crosses a band**. The first band is the size itself, and each further quarter of the size is another band. A record crosses a band when it sits in a higher band than the previous assistant record. So the advisory fires at the crossing and again at each quarter past it, not on every call. A compaction drops the context, and a later re-crossing advises again.
>
> **What it says.** The advisory carries the context, the size and the knob that sets it. It tells the agent to finish the step in hand, land its findings in its journal, and hand back, and that the dispatcher re-dispatches what remains. It never blocks: whether to stop is the agent's call and its dispatcher's.
>
> **Reading the transcript.** It reads `transcript_path` from its tail, backward, only far enough to find the two newest distinct assistant message ids. A call therefore costs a bounded read, whatever the transcript's length.
>
> **Fail-open-but-loud.** A transcript it cannot read, or one holding no usage record, gives an advisory naming the failure and the size it could not check (guard-kit/SPEC.md §The fail-open postures). A refused knob read is the same advisory naming the knob, since the hook blocks nothing.
>
> **What it does not hold, stated:**
>
> - parallel tool calls in one assistant message share a newest record, so a crossing advises once per call in that message;
> - a dispatched agent's own context is the only one read, so a fan-out below it is each child's own check.

Wiring is §Layout and configuration's, and so is the opt-in, which is registration alone.

### (3) The context census {design-bearing}

**Not yet applied.** The section continues:

> **`--emit context-census [--all | <session8|transcript.jsonl>…]`** reads dispatched-agent transcripts. With no operand it reads every child of the session the delegation-aware `resolve` names, as §model-verdict resolves one. With `--all` it reads every child under `DELEGATION_KIT_SESSIONS_DIR`. A `session8` names a top-level session whose children it reads, and a `.jsonl` operand is read as given.
>
> **The line.** One line per agent, oldest first:
>
> `<session8> <agent8> <agent-type> peak=<n> tokens=<n> wall=<seconds> past=<yes|no> after=<n> compacted=<n> <ok|no-handoff>`
>
> - `session8` and `agent8` are the keys drift-kit/SPEC.md §The compaction census defines for its log: the top-level session's eight-character id, and the dispatched agent's id with its `agent-` prefix stripped and cut to eight characters.
> - `agent-type` is the transcript's sibling `.meta.json` `agentType`, or `-`.
> - `tokens` is the deduplicated sum of all four usage fields.
> - `wall` is the span from the first record's timestamp to the last's.
> - `peak` is the largest context.
> - `after` counts the assistant records after the first one past the size, and `compacted` counts the compaction records after it.
> - The flag is `no-handoff` when `compacted` is at least 1: the agent passed the size and ran on until the harness compacted it.
> - With the size empty, `past`, `after`, `compacted` and the flag read `-`.
>
> A summary line follows, `context-census: <n> agent(s), <p> past <size>, <f> no-handoff`.
>
> **Why compaction is the flag.** No transcript record marks a hand-off. Every dispatched agent ends with its last message, so an ending says nothing about when the agent ended. A compaction after the crossing is measured and unambiguous: the agent was still working when the harness had to drop its context. `after` is reported beside it for a reader's own judgment, and no threshold on it is minted.
>
> **Exit.** It is an `Arm::Emit`. It exits 0 on any report, empty included. It exits 2 on a malformed operand or a session it cannot resolve, and 3 on an unreadable sessions dir.

The compaction record's shape is read through the one reader `compaction-census` lands in drift-kit (see Producers and consumers), and this census does not spell it a second time.

### (4) The knob and the wiring {mechanical}

**Not yet applied.** delegation-kit/SPEC.md §Layout and configuration gains:

> - `DELEGATION_KIT_CONTEXT_HANDOFF` — the context size, in tokens, past which a dispatched agent is advised to hand off (§The context-size check). The default is empty, which is off. A non-empty value that is not a positive integer is refused at validation. The size is a consumer's rule, so the kit ships none (doctrine-kit/DOCTRINE.md, Policy-as-choice).

A wiring paragraph is added after subagent-stop-liveness's. `context-size-advisory` registers under `PreToolUse` with no matcher. Wire the same binary as `command`, with `--hook context-size-advisory` as `args`. Registration is the whole opt-in. The hook runs with no repository, and there `DELEGATION_KIT_SESSIONS_DIR` is not read, since the payload names the transcript. The paragraph carries the `harness-binding:` tag its siblings carry. `templates/delegation-config.knobs` gains the knob, commented at its empty default.

### (5) The cases {mechanical}

**Not yet applied.** Each half's crate tests run over synthetic transcripts:

- the reading: a streamed message id repeated across lines counts once; an all-zero usage record is skipped; an unparseable line is skipped;
- the hook, on synthetic payloads, is silent on a top-level payload, with the size empty, and below the size. It advises at the crossing and at a quarter past. It is silent between bands, and advises again on a re-crossing after a compaction. It gives the loud advisory on an absent transcript and on a refused knob. Its tail read stays bounded on a transcript padded past the read window;
- the census: an agent past the size with a compaction after its crossing is `no-handoff`; one past it with none is `ok`; one below it is `ok`; and with the size empty the flag columns read `-`. A missing `.meta.json` reads `-`.

`delegation-kit/gate-tests/context-census.test.sh` runs the arm over a sandbox sessions dir holding two top-level sessions and their children. It holds the no-operand, `--all`, `session8` and `.jsonl` forms, and the exit-2 and exit-3 refusals. The hook's payload-to-verdict cases sit beside it in `context-size-advisory.test.sh`, fed as the harness feeds them.

## The seam

Kit mechanism: the reading, the band rule, the advisory's text, the census line and its flag. Consumer config: the size, and whether the hook is wired. The adopter's 144k average and its rule's threshold enter no kit literal. This repo leaves `DELEGATION_KIT_CONTEXT_HANDOFF` empty and the hook unwired: it has no hand-off size rule, and minting one is no part of this unit. The census runs here unflagged as a peak reader.

## Producers and consumers

- **The context reading.** Producer: the crate function, over a transcript. Consumers: the hook and the census.
- **`DELEGATION_KIT_CONTEXT_HANDOFF`.** Producer: the consumer's knob file. Consumers: the hook, the census, `--emit knob-roster` and the validator.
- **The advisory.** Producer: the hook, at a band crossing. Consumer: the dispatched agent, whose next step it names.
- **The census line.** Producer: `--emit context-census`. Consumers: a lead or a close reading dispatch economics, which reads `peak`, `tokens` and `wall` per dispatch and the flag for the rule. Each field has that reader, and `after` serves the judgment the flag leaves open.
- **The compaction reader.** Producer: drift-kit's compaction reader (`compaction-census`'s amendment, delta 1). Consumer: the census's `compacted` field. That amendment's build lands first, or this one's build lands the shared reader and the other adopts it. Either way there is one reader in the crate.
- **Point 2, roster-holding readers.** The hook table row in `native/src/hook/mod.rs`, the arm table, the knob roster and template, and the binding table's hook rows. Probe: `git grep -n "subagent-stop-liveness" -- gate-sdk/SPEC.md delegation-kit native/src/hook/mod.rs` lists every roster a sibling hook member sits in.
- **Point 5, narrowing.** None: an advisory blocks nothing, and the census is a new reader.

## Existing sections updated

Roster probe: `git grep -n -e "matcher \`Agent\`" -e "three hook" -e "third hook" -- delegation-kit gate-sdk/SPEC.md`.

- `delegation-kit/SPEC.md` — the new §The context-size check, after §model-verdict (deltas 1 to 3).
- `delegation-kit/SPEC.md` §Layout and configuration — the knob, the wiring paragraph, and the wording that counts the kit's hooks (delta 4).
- `delegation-kit/SPEC.md` §Testing — the two test files (delta 5).
- `delegation-kit/templates/delegation-config.knobs` (delta 4).
- `gate-sdk/SPEC.md` §The hook contract — the binding table's row for a no-matcher `PreToolUse` registration, where the table does not already record one (delta 2).
- `native/src/hook/mod.rs`, a new `native/src/hook/context_size.rs`, a new `native/src/emit/context_census.rs` and the knob table (deltas 1 to 4). Where this build lands first it also lands the shared compaction reader in `native/src/sessions.rs`, the module `compaction-census`'s amendment names for it.
- `.workflow/release-declarations.md`, Knob changes: `DELEGATION_KIT_CONTEXT_HANDOFF` — new. Problem: an over-full dispatched agent keeps working past its consumer's hand-off size. Probe: none decides it, since the default is off and the hook is opt-in (delta 4).
- `docs/delegation-kit/SPEC.md` — the generated mirror (all deltas).

## Retired spellings

- None — the change adds a hook member, an arm and a knob, and renames nothing.

## Definition of Done

- [ ] **Causal completeness** — every point of canon-kit/SPEC.md §The causal-completeness check holds for each new state, event, interface and obligation.
- [ ] **Instruction surfaces: instruction only** — the advisory is a directive naming the next step.
- [ ] **Merged with no information lost** — the reading is stated once and computed once.
- [ ] **Measured, not inferred** — the section records the reading's reconciliation with the harness's own percentage.
- [ ] **Amendment deleted** — this file removed on merge (`ls delegation-kit/SPEC-*.md`).
- [ ] **Removals propagated** — `## Retired spellings` holds.
- [ ] **Entry moved** — `turn-end-context-size-check` moves to Done before the drain stage.
- [ ] **Gaps filed** — cross-component gaps discovered during the work filed as debt tasks (a build-time causal gap is resolved that session, not deferred).
