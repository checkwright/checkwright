# SPEC amendment: liveness-reader-template

Pairs `liveness-reader-template`. A consumer whose producers run off the host, a scheduler job or a CI run, writes its own `DELEGATION_KIT_LIVENESS_CMD` reader, and nothing tells it how that reader must fail. A reader that exits 0 when its sample failed reads `green`, and the hook allows the turn end over a producer it never saw. This amendment ships a copy-out reader template with its failure contract, and states the hook's read of a reader that ran and did not answer as the template's boundary.

**What the tree does today**, each bullet with the probe that settled it:

- The override is an argv spawned with the scratch dir appended, and its exit class is the reading: 0 `green`, 1 `red`, 2 or 3 `corrupt` or `unresolved` by the hook's own `*.run` count, anything else `error`. Probe: delegation-kit/SPEC.md §The turn-end liveness hook, the seven-arm table and the override paragraph.
- A reader that ran and did not answer, a timeout among them, reads `error` and allows, on the degradation posture. Probe: the same section, the paragraph opening "**`unavailable`, `unstarted` and `error` allow on the degradation posture.**".
- The wait bound is ten seconds, held in the member and stated in no SPEC. Probe: `grep -n "READER_BOUND_SECS" native/src/hook/stop_liveness.rs` and `grep -n "wait bound" delegation-kit/SPEC.md`, which names the bound and no value.
- The kit ships no reader template. Probe: `ls delegation-kit/templates/`.
- The `*.run` grammar is evidence-kit's, and the hook counts `*.run` records to name a failed reading. Probe: the section's paragraph opening "**The liveness reading reuses `check-producer-liveness`**".

## What changes

### (1) The reader template {design-bearing} {user-facing: a consumer reading off-host producers copies a reader whose failed sample refuses rather than allows}

**Not yet applied** — `delegation-kit/templates/liveness-reader.md`, new, a copy-out template. Its body is instruction only:

> - **The contract.** Exit 0 when no producer is live, exit 1 when one is, exit 3 when any sample failed. Never exit 0 on a failed sample: a reader that cannot tell is not a reader that saw nothing.
> - **Compose, don't replace.** Run the default reader first, the gate binary's `check-producer-liveness` over the scratch dir the hook appends, then sample each off-host record. Resolve the set as the default does: exit 3 wins over 1, which wins over 0.
> - **Off-host records live beside, never inside, `*.run`.** Write one file per off-host producer under the scratch dir with an extension of your own, the examples' `*.job`, holding its kind and its id. A `*.run` record is the gate's grammar and is read by the gate.
> - **Map every sample to live, dead or unknown.** Read the sampling command's exit code and its first output token; a value the map does not name is unknown, and unknown exits 3.
> - **Bound your own sample under the hook's wait bound** (delegation-kit/SPEC.md §The turn-end liveness hook), so a hung sample is your exit 3 rather than the hook's timeout.
> - **Retract on completion.** Delete a `*.job` record once its producer is dead, as a `*.run` record is deleted.

It carries two worked readers, one POSIX `sh` and one PowerShell, each composing the default reader with two kinds: a CI run, sampled by `gh run view <id> --json status --jq .status`, `queued`, `in_progress`, `waiting`, `requested` and `pending` live, `completed` dead, anything else unknown; and a scheduler job whose status command the consumer names. Each worked reader is registered by the indexed argv the knob takes, the interpreter its first element.

### (2) The hook's read of an unanswered reader, stated for a reader's author {design-bearing}

**Not yet applied** — delegation-kit/SPEC.md §The turn-end liveness hook, the paragraph opening "**The reader runs under a wait bound the member applies unconditionally**", gains its value and its consequence for an override:

> The bound is ten seconds, held in the member. An override that can take longer bounds its own sample below it and exits 3 when the bound expires, which refuses where a timeout would allow. `templates/liveness-reader.md` is the copy-out reader that holds this contract.

and the override paragraph gains:

> A consumer whose producers run off the host starts from `templates/liveness-reader.md`, which composes this gate with its own records and states the failure contract every override owes.

The `error` arm's decision does not move. A reader's exit 3 is read as `unresolved` over no `*.run` record, which refuses once under the loop guard as the section's `unresolved` paragraph rules, and as `corrupt` over some, which refuses until the record is gone, so the template's "refuses" is at least that first refusal.

**Decision (lead, 2026-12-03, not a ruling):** the `error` arm keeps allowing. The template puts the fail-closed choice on the reader, which exits 3 on a failed sample.

### (3) The roster and the test {mechanical}

**Not yet applied** — delegation-kit/SPEC.md's layout block lists the template beside `dispatch-checklists.md`. delegation-kit/README.md's step 3, the turn-end liveness hook's wiring, which names no override today, gains one sentence pointing at it. The member's cases in `native/src/hook/stop_liveness.rs` gain a reader that sleeps past the bound, pinning `error`, and the worked POSIX reader is run in `delegation-kit/smoke/` against a stub `gh` answering each mapped status and an unmapped one, asserting exits 0, 1 and 3.

## The seam

Kit mechanism: the template, its contract and the stated bound. Consumer config: the copied reader, its record extension, its kinds and the knob naming it. The template names no consumer's scheduler.

## Producers and consumers

- **The template.** Producer: the kit. Consumer: a consumer writing an override, who copies it out.
- **The off-host record.** Producer: the consumer's launch step, under its own extension. Consumer: the copied reader alone; the hook and the gate read no such file, and the hook's `*.run` count stays the gate's.
- **The reader's exit 3 on a failed sample.** Producer: the copied reader. Consumer: the hook, which reads `unresolved` over no `*.run` records and `corrupt` over some, and refuses either.
- **Point 2, roster-holding readers.** The layout block and the README's hook-wiring step (delta 3). Probe: `grep -n "dispatch-checklists.md" delegation-kit/SPEC.md`, which finds the layout block and no README line, and `grep -n "LIVENESS_CMD" delegation-kit/README.md`, which finds none.
- **Point 5, no narrowing.** No arm's decision moves.
- **Fields.** The off-host record's kind and id, read by the copied reader.

## Existing sections updated

Roster probe: `git grep -n -e "DELEGATION_KIT_LIVENESS_CMD" -e "wait bound" -- delegation-kit native/src/hook` over the kit and the hook module.

- `delegation-kit/SPEC.md` §The turn-end liveness hook — the bound and the override paragraphs (delta 2).
- `delegation-kit/templates/liveness-reader.md`, new (delta 1).
- `delegation-kit/SPEC.md` layout block, `delegation-kit/README.md` step 3, `native/src/hook/stop_liveness.rs` and `delegation-kit/smoke/` (delta 3).
- `.workflow/release-declarations.md` — a Behavior changes bullet led by the template's path (delta 1).
- `docs/delegation-kit/SPEC.md` — the generated mirror (all deltas).

## Retired spellings

- None — a new template; no name moves.

## Definition of Done

- [ ] **Causal completeness** — every point of canon-kit/SPEC.md §The causal-completeness check holds for each new state, event, interface and obligation.
- [ ] **Instruction surfaces: instruction only** — the template carries the contract and the worked readers and no grounds; the grounds stay in §The turn-end liveness hook.
- [ ] **Merged with no information lost** — the bound's value is stated once, in the SPEC, and the template points at it.
- [ ] **Amendment deleted** — this file removed on merge (`ls delegation-kit/SPEC-*.md`).
- [ ] **Removals propagated** — `## Retired spellings` holds.
- [ ] **Entry moved** — `liveness-reader-template` moves to Done before the drain stage.
- [ ] **Gaps filed** — cross-component gaps discovered during the work filed as debt tasks (a build-time causal gap is resolved that session, not deferred).
