# SPEC amendment: an agent that compacts gets its own brief again

Amends `context-kit/SPEC.md` §The session-context hook, §The carried rules, §The agent brief, §The load report, §Layout and configuration and §Testing, `gate-sdk/SPEC.md` §The hook contract and `guard-kit/SPEC.md` §guard-primer, for queue entry `agent-compaction-reinject`. When a dispatched agent compacts, the harness fires session-start inside it, and `--hook session-context` answers with the main session's brief. The agent loses the rules addressed to its role and pays for a queue index, a drift line and craft rules its start never gave it.

**The entry's open question is settled by a probe.** In one run on harness build 2.1.355 with the hook events logged, a dispatched agent's compaction fired session-start with the start source at the compaction value and with the child id and the child type both set. Its session id and transcript path were the parent's. No child-start fired at the compaction. So the child is read off the payload, and no transcript lookup is needed.

**Stage decisions, inside the entry's envelope:**

- *The child id decides, never the child type.* The harness's payload schema puts the child type alone on a main session started under an agent type, so the type would misread that session as a child.
- *Any session-start naming a child gets the agent's answer*, though only the compaction source has been seen there. The session brief addresses the main role whatever the source.
- *The brief follows the knobs, not the child-start registration.* Reading the settings file would miss a registration made elsewhere, a plugin's among them, and cost that agent its rules.
- *Where no agent brief is configured, the agent gets the compaction block alone*, and nothing where that is off too. Its start gave it no session brief, so its compaction restores none.

## What changes

### (1) A session-start inside a dispatched agent prints the compaction block and the agent brief {design-bearing} {user-facing: the queue entry's deliverable, taken as rewritten by lead decision, 2026-12-22}

`context-kit/SPEC.md` §The session-context hook, after the **After a compaction** text (**Not yet applied**):

> **Inside a dispatched agent the member prints that agent's brief, never the session brief.** A payload with a child id (gate-sdk/SPEC.md §The hook contract) gets, in order:
>
> 1. the compaction block, where the start source is the compaction value;
> 2. the agent brief for the payload's child type (§The agent brief).
>
> No step above runs, so an agent's compaction sweeps no scratch and starts no probe. The text has no opening or closing rule. `CONTEXT_KIT_AGENT_BUDGET` bounds the two together: over it, the text opens with the head line, naming the largest of the compaction block, the carried rules and the agent commands. Nothing folds. With nothing selected the member writes nothing.
>
> A child type with no child id is a main session started under an agent type, and a `null` child id names no child. Both get the session brief. The brief follows the knobs, so an agent whose type the child-start wiring leaves out still gets it here.

`native/src/hook/session_context.rs` asks `binding::child_id` before it gathers anything. `native/src/hook/agent_context.rs` gives it the brief: its `brief` takes the compaction block as a leading piece, empty at child-start, so the budget and the head line keep one implementation. The two agent knobs join the member's `KNOBS` and are read on the child branch alone, so a fault in one never costs a main session its brief.

### (2) The agent brief's section names both of its carriers {mechanical}

`context-kit/SPEC.md` §The agent brief, its closing **Honest limit** paragraph replaced by (**Not yet applied**):

> **It comes back at the agent's compaction**, through session-context (§The session-context hook), since the harness fires no child-start then. A consumer registering `--hook agent-context` alone gives an agent its brief at its start and at a resumed run, and nothing after a compaction. <!-- harness-binding: which event fires inside a compacting child -->

§The carried rules' agent-brief bullet gains (**Not yet applied**): "at that child's start and again after its compaction".

`guard-kit/SPEC.md` §guard-primer, "and the agent brief at each dispatched agent's start" reads (**Not yet applied**): "and the agent brief at each dispatched agent's start and again after its compaction".

### (3) The statements that no session-start fires in a child are corrected {mechanical}

`context-kit/SPEC.md` §The session-context hook, the session-role signal. The **Match** bullet from "It is read from the hook payload" to its end, and the **Why top-level scoping suffices** bullet, are replaced by (**Not yet applied**):

> It is read from the hook payload, never from the session-id variable, which a subagent is handed carrying its *parent's* id. A concurrent or later top-level session never bleeds, and a stale marker self-invalidates when the id rotates.
>
> - **A dispatched agent never reaches the match.** Its payload carries its parent's session id too, which would read a lead's agent as the lead, so the member answers a payload with a child id before it reads the marker.

The **One stdin read** bullet's second sentence becomes (**Not yet applied**): "The same read yields the start source the compaction block keys on, and the child id and type the agent's answer keys on."

§The load report, the agent-type bullet's sentence from "It carries no hook piece" to its section cite is replaced by (**Not yet applied**): "It carries no session brief, since a session-start inside a dispatched child prints the agent brief (§The session-context hook)." The report's figures do not move: it prices a role at its start, and the compaction block is counted for no role.

### (4) The hook contract records the firing {mechanical}

`gate-sdk/SPEC.md` §The hook contract. In the **events** bullet, "and never for a dispatched child" becomes (**Not yet applied**): "and inside a dispatched child at that child's own compaction".

The **payload** bullet gains, after its sentence on an adapter whose harness names no child (**Not yet applied**):

> At a session-start inside a child the session id and the transcript path are the parent's. A main session started under an agent type carries the child type with no child id.

In the measured record, the session-start bullet gains, and the child-start bullet's text from "the context comes again" to its end is replaced by, in that order (**Not yet applied**):

> A dispatched child's compaction fired it too, with `source` `compact`, `agent_id` and `agent_type`, and the parent's `session_id` and `transcript_path`. No child-start fired then. The child type alone on a main session is read off the harness's payload schema, not off a firing. <!-- harness-binding: the recorded firing inside a child -->

> the context comes again at a resumed run, the event cannot block, and its output takes the harness's 10,000-character hook-output cap. The contract names plain stdout as context for session-start alone, so a child-start member writes the envelope.

The session-start row of the binding table gains (**Not yet applied**): "inside a child, `agent_id` and `agent_type`, read by session-context".

### (5) The cases, the knob rows and the behavior declaration {mechanical}

`context-kit/gate-tests/session-context-spawn.test.sh` gains a carry file with one rule for `main`, one for `agent` and one for `agent:review`, an agent command and the live-state line on, and asserts:

- a compaction payload with a child id and the type `review` prints the live-state line, both agent rules and the agent command's line, in that order, and none of the queue index, the `main` rule and the brief commands;
- the same payload under a session-role marker naming its session id prints the same bytes;
- another type prints the bare `agent` rule and not the `review` one;
- with the agent knobs, the carried rules and the compaction pieces empty, the output is empty;
- a payload with the type and no child id, and one with a `null` child id, print the session brief;
- a stale scratch file outlives a child's firing.

Unit tests in `native/src/hook/agent_context.rs` hold the piece order with a compaction block, the head line naming it when it is the largest, and today's child-start output byte for byte. `context-kit/SPEC.md` §Testing names both.

`context-kit/SPEC.md` §Layout and configuration: the `CONTEXT_KIT_AGENT_BUDGET` row gains "the compaction block included where the agent has compacted", and the `CONTEXT_KIT_COMPACT_*` rows say their pieces reach a compacted agent too (**Not yet applied**). `context-kit/README.md`'s install step on the agent brief gains (**Not yet applied**): "With the session-start hook wired too, an agent gets it again after it compacts."

`.workflow/release-declarations.md` gains a bullet in its behavior section, in the building commit (gate-sdk/SPEC.md §upgrade-smoke), saying (**Not yet applied**): after a dispatched agent compacts, `--hook session-context` prints the compaction block and that agent's brief, where it printed the main session's brief. A consumer with neither configured sees nothing printed there. A line an agent needs after a compaction goes in `CONTEXT_KIT_AGENT_COMMANDS` or in a carried rule declaring `agent`.

## Producers and consumers

- **The child branch** (new state). Producer: the harness, on a compaction inside a dispatched agent, with no knob to arm it. Consumer: `--hook session-context`, whose plain stdout the harness already adds to the agent's context, today with the wrong brief.
- **The child id and child type at session-start** (new reads of existing fields). Producer: the harness's payload. Consumer: the member. The Antigravity adapter serves the before-tool-call members alone, so none of its payloads reach this branch.
- **`CONTEXT_KIT_AGENT_COMMANDS`, `CONTEXT_KIT_AGENT_BUDGET`** (widened). Both keep their defaults and gain session-context as a second reader.
- **The scratch sweep, the profile re-probe and the update probe** (narrowed). They no longer run at an agent's compaction. The main session's own starts still run them.
- **Size.** This repo's agent brief is about 1.3 KB (`--hook agent-context` fed a child-start payload), and its compaction block is one line.

## Existing sections updated

- `context-kit/SPEC.md` §The session-context hook — the new paragraphs (delta 1), and the session-role bullets (delta 3).
- `context-kit/SPEC.md` §The carried rules — the agent-brief bullet (delta 2).
- `context-kit/SPEC.md` §The agent brief — the closing paragraph (delta 2).
- `context-kit/SPEC.md` §The load report — the agent-type bullet (delta 3).
- `context-kit/SPEC.md` §Layout and configuration — the budget and compaction rows (delta 5).
- `context-kit/SPEC.md` §Testing — the new cases (delta 5).
- `gate-sdk/SPEC.md` §The hook contract — the events, the payload, the binding row and the measured record (delta 4).
- `guard-kit/SPEC.md` §guard-primer — when the agent brief carries the digest (delta 2).
- `native/src/hook/session_context.rs` — the child branch and the knob roster (delta 1).
- `native/src/hook/agent_context.rs` — the leading piece and its unit tests (deltas 1 and 5).
- `context-kit/gate-tests/session-context-spawn.test.sh` — the cases (delta 5).
- `context-kit/README.md` — the install step (delta 5).
- `.workflow/release-declarations.md` — the behavior bullet (delta 5).
- `docs/context-kit/SPEC.md`, `docs/gate-sdk/SPEC.md`, `docs/guard-kit/SPEC.md` and `docs/context-kit/README.md` — the generated mirrors, regenerated by the command their freshness gate prints (all deltas).

## Retired spellings

- None — the deltas correct statements and add a branch, and rename nothing.

## Definition of Done

- [ ] **Causal completeness** — every point of canon-kit/SPEC.md §The causal-completeness check holds for the child branch.
- [ ] **Merged with no information lost** — every replaced sentence re-phrased in place, none appended beside the one it corrects.
- [ ] **Behaviour pinned** — every case of delta 5 passes, the child-start output unchanged among them.
- [ ] **No false statement left** — a search of the tracked docs for session-start and a dispatched child finds no line saying the event cannot fire there.
- [ ] **Declared** — the behavior bullet lands in the building commit.
- [ ] **Entry moved** — `agent-compaction-reinject` moved to Done in a stage before the drain stage.
- [ ] **Amendment deleted** — this file removed on merge (`ls SPEC-*.md`).
- [ ] **Removals propagated** — no spelling retired.
- [ ] **Gaps filed** — cross-component gaps found during the work filed through `--emit file-gap`.
