# SPEC amendment — a variant carries its own description, and this tree's long-wait variant is named for its property

delegation-kit/SPEC.md §The context binding generates a variant as its base's bytes with `name:` and `variant-of:` changed, so the variant's `description:` is the base's word for word. A harness choosing a type by description cannot tell the two apart, and the section states that as an honest limit. This tree's one variant is named `stage-session-closing`, but the property it differs by is its one-hour prompt-cache TTL, and validate rides it as well as close. A build batch that owns a push and its CI watch rides the five-minute base instead, so each wait past five minutes rewrites its context. This amendment lets a consumer bind a variant's description (option M), retires the honest limit, renames the variant after its property, and has the lead dispatch a pushing build batch as that type.

## What changes

### (1) `DELEGATION_KIT_AGENT_VARIANT_DESCRIPTION` binds a variant's `description:` line {design-bearing}

delegation-kit/SPEC.md §The context binding, the variant paragraph, replaces "Every other byte is the base's, so an edit to the base reaches the variant at the next `--write`, and the assertion reds until it does." with (**Not yet applied**):

> Where `DELEGATION_KIT_AGENT_VARIANT_DESCRIPTION` binds the variant, its `description:` line is the bound text, written as `description: <text>` where the base's line stands, or after `variant-of:` where the base has none. Every other byte is the base's, so an edit to the base reaches the variant at the next `--write`, and the assertion reds until it does. A variant serves a role its base does not, and a harness that picks a type by description reads the role there, so the description is the one line a variant owns besides its name.

- **The knob.** `DELEGATION_KIT_AGENT_VARIANT_DESCRIPTION` is keyed by a variant type, its value the description text taken verbatim to end of line; default empty, under which every variant keeps its base's line, as today. §Layout and configuration gains its roster bullet beside `DELEGATION_KIT_AGENT_VARIANT`'s: the table validator refuses a key no `DELEGATION_KIT_AGENT_VARIANT` key names, an empty value, and a value a YAML plain scalar misreads (one opening with an indicator character, or carrying `: ` or ` #`), so the written line stays one the harness parses as the text bound.
- **The writer.** `rename` in `native/src/emit/agent_tiers.rs` takes the bound text and rewrites or inserts the line inside the first frontmatter block; `variants` passes it from `Bindings`, which loads the knob beside `variants`. Assertion C compares the arm's in-process rewrite whole-file as now, so a description edit reds the variant file until `--write` runs, with no new clause.
- **Why a knob, not a hand-written line.** A hand edit to the generated file is the drift assertion C refuses, and a second hand-written definition restates the base's body, the alternative the paragraph already refuses. The description is consumer content, so it is consumer config (doctrine-kit/DOCTRINE.md, Policy-as-choice).

### (2) The variant's shared-description honest limit retires {mechanical}

delegation-kit/SPEC.md §The context binding, **Honest limits**, drops the bullet "A variant shares its base's `description:`, so a harness choosing a type by description cannot tell the two apart; a variant is dispatched by name." (**Not yet applied**). Where the knob leaves a variant unbound the base's line still stands, and the knob's roster bullet says so; that is the default stated, no limit.

§check-agent-tier-explicit's arm paragraph adds `DELEGATION_KIT_AGENT_VARIANT_DESCRIPTION` to the arm's declared knobs, and the registry entry in `native/src/gates/mod.rs` declares it.

### (3) The fixtures take the description {mechanical}

- **good/** binds a description for `explicit-paired-closing`, and its generated variant file carries the bound line.
- **bad/** carries a variant file whose description differs from the bound text, red on assertion C's existing variant-differs finding.
- **The validator.** A unit test in `native/src/knobs/delegation_kit.rs` refuses a description key naming no variant, an empty value, and a value carrying `: `.

### (4) This tree's variant is renamed `stage-session-long-wait` and bound its own description {mechanical} {user-facing: the queue entry's deliverable names the rename}

The variant differs from `stage-session` by its `1h` TTL, which pays where a stage waits in-turn past five minutes: validate's battery, a push's CI watch, close's release watch. The name says that property. The queue entry's candidate, `stage-session-ci-wait`, is narrower than the use: validate's longest wait is the local battery, not CI.

- `scripts/delegation-config.knobs` renames the `DELEGATION_KIT_MUTATING_TYPES`, `DELEGATION_KIT_AGENT_CONTEXT` and `DELEGATION_KIT_AGENT_VARIANT` keys, rewords the context binding's `spec:` comment, and binds `DELEGATION_KIT_AGENT_VARIANT_DESCRIPTION[stage-session-long-wait]` to a description naming the stages and pushing batches that wait past the cache window and pointing at the base for the contract.
- `scripts/lifecycle-config.knobs` renames the `LIFECYCLE_KIT_STAGE_SESSION_TYPES` element and its comment; `scripts/context-config.knobs` renames the ratchet's exclude path.
- `--emit agent-tiers --write` writes `.claude/agents/stage-session-long-wait.md`, and the old file is deleted, since assertion C reds on a `variant-of:` file no key names.
- `docs/check-graph.html` is regenerated by its owning command.

### (5) The lead binding dispatches a pushing build batch as the long-wait type {design-bearing}

`.claude/commands/lead.md`, the **ruling-config** binding, names `stage-session-long-wait` for validate and close, and the **build** bullet of the per-batch tiering gains (**Not yet applied**):

> A batch that owns a push and its watch is dispatched as `stage-session-long-wait`, on the class its deltas tier it to, since its CI wait outlasts the five-minute cache.

The type picks the TTL and the dispatch's `model:` picks the class, so the two choices stay independent: a mechanical pushing batch rides the long-wait type on the mechanical model.

## Producers and consumers

- **The description knob.** Producer: the consumer's delegation config. Consumers: the table validator, the `--emit agent-tiers` arm writing the line, assertion C holding it, and the harness reading the written line when it chooses a type.
- **The renamed type.** Producer: the variant knobs and the generated file. Consumers: the lead dispatching by name, `check-dispatch-entry` through `LIFECYCLE_KIT_STAGE_SESSION_TYPES`, delegation-kit's D4 through `DELEGATION_KIT_MUTATING_TYPES`, and context-kit's ratchet through its exclude path.

## Existing sections updated

- `delegation-kit/SPEC.md` — §The context binding's variant paragraph and honest limits, §check-agent-tier-explicit's declared knobs, §Layout and configuration's knob roster (deltas 1, 2).
- `docs/delegation-kit/SPEC.md` — the mirror, regenerated (deltas 1, 2).
- `native/src/emit/agent_tiers.rs` — `Bindings`, `rename`, `variants` and their unit tests (delta 1).
- `native/src/knobs/delegation_kit.rs` — the keyed row, the validator and its unit test (deltas 1, 3).
- `native/src/gates/mod.rs` — the member's declared knobs (delta 2).
- `delegation-kit/gate-tests/check-agent-tier-explicit/good/scripts/delegation-config.knobs` — the bound description (delta 3).
- `delegation-kit/gate-tests/check-agent-tier-explicit/bad/scripts/delegation-config.knobs` — the bound description the stale file misses (delta 3).
- `scripts/delegation-config.knobs` — the renamed keys, the comment and the description (delta 4).
- `scripts/lifecycle-config.knobs` — the stage-session types element and its comment (delta 4).
- `scripts/context-config.knobs` — the ratchet exclude path (delta 4).
- `.claude/agents/stage-session-closing.md` — deleted, replaced by the generated `stage-session-long-wait.md` (delta 4).
- `.claude/commands/lead.md` — the ruling-config binding and the build bullet (deltas 4, 5).
- `docs/check-graph.html` — regenerated (delta 4).
- `SPEC-close-watch-wait-reaping.md` — its roster names the variant file under the name this unit gives it, so its build reads the new path (delta 4).

Probe for the roster: `git grep -n "stage-session-closing"` and `git grep -n "AGENT_VARIANT"` over the tracked tree, excluding the queue. The fixture variants named `*-closing` are fixture types, not this tree's type, and keep their names.

## Retired spellings

- `stage-session-closing` — the variant type's name, renamed (delta 4).

## Definition of Done

- delegation-kit/SPEC.md states the description knob, drops the honest limit, and its mirror is regenerated.
- The arm writes a bound description, the validator refuses the three malformed shapes, and the fixture pair and unit tests hold both.
- No tracked file outside this roster names `stage-session-closing`; `--emit agent-tiers` prints every definition current, and the lead binding dispatches a pushing build batch as the long-wait type.
- The native crate builds, and the battery, delegation-kit's and lifecycle-kit's fixture suites, and the crate's tests are green.
