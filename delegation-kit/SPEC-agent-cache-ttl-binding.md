# SPEC amendment: agent-cache-ttl-binding

Pairs `agent-cache-ttl-binding`. Every agent definition falls to the harness's default prompt-cache TTL and to the compaction window it inherits unless something writes both keys, and nothing in the kits does. This amendment adds a per-type **context binding**, a keyed knob from agent type to a TTL and a compaction window, projects it into each definition beside `model:` through `--emit agent-tiers --write`, and extends `check-agent-tier-explicit` to fail a definition lacking either key once the binding is set. A **variant** gives a type's role a second definition with a binding of its own, generated from its base so the two bodies cannot drift, which is how close and validate bind apart from the other stages while one type carries every stage's instructions. Each consumer selects its values from its own measurement, drift-kit's cache-TTL arm (`cache-ttl-pricing-arm`, built first in this batch).

**Lead decisions, 2026-12-11 (not rulings, recorded on the entry and the set record):** the assertion extends `check-agent-tier-explicit`, both keys riding the `--emit agent-tiers --write` projection, and no new gate, since a new gate would abort `update` at a customized consumer; the binding is consumer-selected per type with no per-role default; close and validate must be able to bind differently from the other stages; assertion C fires only once a consumer has set the binding, the choice staying the consumer's (Policy-as-choice); and a generated variant, not a hand-written second type, carries the separate binding.

**Operator direction, 2026-12-11 (lead-relayed, not a ruling):** the knob, the per-type selection, the separate close and validate binding, and the gate. Also this repo's compaction window, 200000 for every type, the cost-optimal threshold for every model (delta 5).

**What the tree does today**, each bullet with the probe that settles it:

- `--emit agent-tiers` rewrites `model:` and `effort:` inside the first frontmatter block and touches no other byte; it reads top-level keys only. Probe: `native/src/emit/agent_tiers.rs`, `field` and `rewrite`.
- `check-agent-tier-explicit` holds `model:` present (A) and the generated copy byte-equal (B), B off while the tier binding is empty. Probe: delegation-kit/SPEC.md §check-agent-tier-explicit.
- No definition here carries `cacheTtl` or `autoCompactWindow`. Probe: the five files under `.claude/agents`, each frontmatter `name`, `description`, `tier`, `model`, `effort`.
- The lifecycle already takes several stage-session types: `LIFECYCLE_KIT_STAGE_SESSION_TYPES` is indexed. This repo binds one, `stage-session`. Probe: lifecycle-kit/SPEC.md §Layout and configuration; `scripts/lifecycle-config.knobs`.
- The lead template names a single stage-session type in its ruling-config slot and in its foreign-dispatch line. Probe: lifecycle-kit/templates/lead.md, §The lead model and the slot roster.
- §The context-size check says nothing in the kit reads the auto-compact window. Probe: that section, *The remaining gap*.
- The harness's precedence, per its prompt-caching and sub-agent documentation: a forced 5-minute switch, then the subagent TTL environment variable, then the user-level subagent TTL setting, all rank above a definition's `experimental:` `cacheTtl:`, and a global 1-hour switch and the 5-minute subagent default rank below it. `cacheTtl` takes `5m` or `1h`, and any other value is ignored. A `1h` declaration is ignored while the account draws on usage credits. `autoCompactWindow` is a top-level integer token count with a floor of its own. A subagent takes the lowest of it, the model's window and the window environment variable, so the key can only lower. It has no effect on a definition run as the main session, and an invalid value is logged in the harness's debug log. Probe: this repo's newest dispatched transcript records 1-hour writes and no 5-minute ones, and the operator's user-level settings carry a subagent TTL key set to `1h`, the control the entry's operator direction waits to remove.

## What changes

### (1) The context binding {design-bearing} {user-facing: the entry's deliverable and the operator direction, a per-type TTL and compaction window, consumer-selected with no per-role default}

**Not yet applied.** delegation-kit/SPEC.md gains a section, *The context binding*, after §The tier binding. The same merge re-points drift-kit/SPEC.md §The cache-TTL arm's one citation of §The tier binding to it, as that section's amendment declares (`cache-ttl-pricing-arm`, delta 1):

> A consumer binds each **agent type** to a prompt-cache TTL and a compaction window, and `--emit agent-tiers --write` writes both into the type's definition (§check-agent-tier-explicit). `DELEGATION_KIT_AGENT_CONTEXT` holds the binding, keyed by type, each value `<ttl>,<window>`. A type is a definition's first frontmatter `name:`, else its file's stem, as D5 finds one (§The delegation model). An empty binding is off: no key is written or checked, and every definition keeps the harness's defaults.
>
> - **`<ttl>`** is `5m` or `1h`, written as `cacheTtl: <ttl>` in the definition's `experimental:` map. The pair is the one the transcript's usage record splits writes by and the price table's columns 5 and 7 price (drift-kit/SPEC.md §The stage-economics meter), and a value the harness ignores would fall to its default unseen, the state the assertion exists to make visible.
> - **`<window>`** is a positive integer, written as `autoCompactWindow: <window>`. The kit holds no floor: the harness's is its own and moves with it. A window at or above the model's own is the spelling of not lowering it.
>
> **No per-role default, and why.** The cheaper TTL depends on how long a type waits between requests: a type that waits in-turn on remote checks past five minutes pays a rewrite per wait at `5m`, and a type that works in short turns pays the dearer write at `1h`. The same role waits differently at two consumers, so a kit default would be one author's measurement shipped as everyone's (doctrine-kit/DOCTRINE.md, Policy-as-choice). The consumer selects each type's TTL from drift-kit's cache-TTL arm (drift-kit/SPEC.md §The cache-TTL arm), whose `suggest` column names the cheaper TTL per type and per stage.
>
> **A variant binds a role apart from its type.** `DELEGATION_KIT_AGENT_VARIANT` is keyed by a variant type, its value the base type. `--emit agent-tiers --write` writes `<agent-dir>/<variant>.md` as the base definition with `name:` set to the variant, a `variant-of: <base>` line after it, and the variant's own context binding. Every other byte is the base's, so an edit to the base reaches the variant at the next `--write`, and the assertion reds until it does. A consumer whose one type serves stages that wait differently, such as a stage-session type, dispatches the slower stages as a variant. The alternative, a second hand-written definition, would restate the base's body, which drifts.
>
> **Why keyed knobs.** A scalar takes an environment override, and the binding feeds a freshness gate, so an exported value would red it against an unchanged tree. That is the tier binding's ground (§The tier binding), and keyed knobs take no override either (gate-sdk/SPEC.md §The knob file).
>
> **Honest limits.**
>
> - A harness control above the definition sets the TTL for every type: a forced 5-minute switch, the subagent TTL environment variable or a user-level subagent TTL setting. The binding then holds the tree and changes no request, the shape §The delegation model refuses for the subagent-model override. drift-kit's cache-TTL arm surfaces it, reading the TTL a type's requests were written at against the one its definition declares.
> - A `1h` declaration is ignored while the account draws on usage credits.
> - The window only lowers, and has no effect on a definition run as the main session.
> - A built-in type has no definition file, so no key reaches it.
> - A definition loads at session start, so a binding reaches only sessions started after it lands.
> - A variant shares its base's `description:`, so a harness choosing a type by description cannot tell the two apart; a variant is dispatched by name.

### (2) The projection {design-bearing} {user-facing: the entry's deliverable, both keys generated by `--emit agent-tiers --write`}

**Not yet applied.** §check-agent-tier-explicit's projection paragraphs are re-phrased so `--emit agent-tiers` generates three things from the tier binding, the context binding and the variants:

> `bash gate-sdk/bin/run-gates.sh --emit agent-tiers [--write]` generates every key a definition's bindings determine. From the tier binding, a tiered definition's `model:` and, where its class binds one, `effort:`. From the context binding (§The context binding), every definition's `cacheTtl:` and `autoCompactWindow:`, tiered or not. From the variants, each variant's file. Bare, it prints one line per definition a binding reaches, `<path>: current` or the fields that move, `<key>: <current|-> -> <expected>` joined by `, `, and exits 0. `--write` rewrites each line where it stands inside the first frontmatter block, or inserts it: `model:` after `tier:`, `effort:` after `model:`, the `experimental:` map with its `cacheTtl:` line before the block's close where the map is absent and the `cacheTtl:` line inside it where the map is present, and `autoCompactWindow:` before the block's close. It touches no other byte. It writes each variant file whole.
>
> The arm writes nothing until every definition has resolved, and exits 2 naming each fault: a definition naming an unbound class, a definition whose type the context binding does not name while the binding is set, a variant whose base names no definition or is itself a variant, and a variant path holding a definition without a `variant-of:` line. With both bindings and the variants empty, it prints `binding off`.

The `experimental:` map reader is the one `cache-ttl-pricing-arm` authors (its amendment, delta 3); this unit's generator and assertion take it. docs/generated-projections.md's *The agent-definition tiers* entry, which names `model:` and `effort:` as the generated lines, is re-phrased to the three things above.

### (3) Assertion C {design-bearing} {user-facing: the lead decision, the assertion extending `check-agent-tier-explicit` over both keys}

**Not yet applied.** §check-agent-tier-explicit's lead sentence names a third assertion, and a paragraph after B's states it:

> **C holds the context keys.** Where `DELEGATION_KIT_AGENT_CONTEXT` is set, every definition under `DELEGATION_KIT_AGENT_DIR` carries `cacheTtl:` in its `experimental:` map and `autoCompactWindow:`, each its type's bound value, so no type falls to the harness default unseen. C reds on a missing or stale key, on a definition whose type the binding does not name, and on a binding key naming no definition, which binds nothing. It reds as well on a variant file differing from its generation, and on a file carrying `variant-of:` that no variant key names. Each finding points at `--emit agent-tiers --write`, or for the last at deleting the file. Like B, it compares the arm's in-process rewrite whole-file. C is off while the binding is empty: a consumer that has not chosen keeps the harness's defaults, the choice the kit leaves it (Policy-as-choice), and an adopter updating onto the extended gate with no binding reads it clean. The variant clauses hold whenever a variant is declared or a file carries `variant-of:`. The clean line adds the state: `context binding off`, or the count of definitions holding their type's pair.

§check-agent-tier-explicit's *Honest limits* gains the context binding's first and fourth limits by citation (§The context binding), not restatement.

### (4) Integration: the knobs, the census and the lifecycle's stage types {mechanical}

**Not yet applied.**

- §Layout and configuration gains the two knobs:

  > - `DELEGATION_KIT_AGENT_CONTEXT` — the context binding (§The context binding): keyed, each key an agent type, each value `<ttl>,<window>`; default empty, which is off. The table validator refuses a key outside a type's shape, a `<ttl>` other than `5m` or `1h`, and a `<window>` that is not a positive integer.
  > - `DELEGATION_KIT_AGENT_VARIANT` — the variants (§The context binding): keyed, each key a variant type, each value its base type; default empty. The table validator refuses a key or value outside a type's shape, a key equal to its value, and a value that is itself a key.

  A type's shape is a name's: an ASCII letter or digit followed by ASCII letters, digits, `.`, `_` or `-`.
- The arm's declared knobs gain both, and the descriptor's knob-file coupling already re-runs the gate on a binding edit.
- §The context-size check's *remaining gap* bullet is re-phrased: the harness takes its percentage against the auto-compact window, which §The context binding generates where a consumer binds it, and the advisory still compares a token count with nothing else, so the size stays a count.
- lifecycle-kit/templates/lead.md: the foreign-dispatch sentence in §The lead model dispatches a foreign stage "as the stage-session type that stage is bound to", and the `ruling-config` slot reads "for each stage-session type, and the stages each is dispatched for where there are several". lifecycle-kit/SPEC.md's `ruling-config` slot line takes the same words. Both are {user-facing: the operator direction, close and validate dispatched on a binding of their own}.

### (5) This repo's binding {mechanical}

**Not yet applied.** Values are chosen at build, from one `--emit cache-ttl` run over this repo's transcripts after `cache-ttl-pricing-arm` lands:

- `stage-session-closing` is a variant of `stage-session`, dispatched for validate and close. The lead binding's ruling-config names it beside `stage-session`, with the stages each is dispatched for. `LIFECYCLE_KIT_STAGE_SESSION_TYPES` and `DELEGATION_KIT_MUTATING_TYPES` each gain it, since a stage session that is not on either roster loses the stamp-before-write rule and is refused a worktree-free dispatch.
- Each type binds the TTL its `suggest` column names. `stage-session` takes the scope, spec, align and build sub-rows' choice, and `stage-session-closing` the validate and close sub-rows'. A type the arm reads `-` for binds `5m`, the harness's subagent default, written out. The expected reading, inferred from the entry's measurement and re-read at build: `5m` for `stage-session`, `1h` for `stage-session-closing`. Where the sub-rows a type serves disagree, the type binds the cheaper sum, and the session journals the split.
- Every type binds window `200000`, the compaction threshold the operator directed as cost-optimal for every model. The operator's user-level settings carry the same value, so the definitions change no request here today: the per-type key is what holds the window in any project and whatever its user settings say. The compaction and context censuses are the readings that would move it.
- `CONTEXT_KIT_RATCHET_PATHS` excludes the variant's file, a generated copy whose size is its base's (context-kit/SPEC.md §The surface ratchet), and the five definitions' growth is re-stamped with `--emit always-loaded --ceiling` in the growing commit.
- Landing the binding is what the entry's operator direction waits on before the operator removes the user-level TTL key, a user-scope settings edit that stays the operator's own. The build session reports it; it applies nothing outside the tree.

### (6) Tests, usage and the release declaration {mechanical}

**Not yet applied.** §Testing's `check-agent-tier-explicit` bullet gains, in its case knob file, a context binding and one variant:

> The `good/` side gains a definition holding its type's pair, an untiered one holding its pair, and a variant equal to its generation. The `bad/` side gains a definition missing `cacheTtl:`, one with a stale `autoCompactWindow:`, a definition whose type the binding does not name, a binding key naming no definition, a stale variant and an orphan `variant-of:` file (C). The map's insert and rewrite, the variant's generation and the arm's new refusals are its module's unit tests, and the two knobs' refusals are crate tests beside the knob table.

`delegation-kit/README.md`'s usage block gains the arm's line where it lacks one. `.workflow/release-declarations.md` gains the behavior bullet and, since C is a widened assertion of a registered gate that reds a bound consumer's existing definitions until it writes them, the tightened-gate declaration.

## Producers and consumers

- **Producers:** the consumer's knob file, written from drift-kit's cache-TTL arm (`cache-ttl-pricing-arm`); `--emit agent-tiers --write`, the one writer of the keys and the variant files (delta 2).
- **Consumers:** the harness, which reads both keys when it starts a dispatched session; assertion C (delta 3); drift-kit's cache-TTL arm, which reads the declared `cacheTtl:` back through the same map reader; the lead, which dispatches each stage as the type its binding names (delta 4).
- **Roster-holding readers:** `LIFECYCLE_KIT_STAGE_SESSION_TYPES`, `DELEGATION_KIT_MUTATING_TYPES` and the lead binding's ruling-config name each stage-session type, and each takes the variant (delta 5). `DELEGATION_KIT_CLAUSE_TARGETS` takes nothing, since a variant carries its base's clause blocks byte for byte, and the parity gate reads targets alone. `CONTEXT_KIT_RATCHET_PATHS` excludes the variant (delta 5). D5 reads the variant's generated `model:` as it reads any definition's.
- **Point 4, every field has a reader:** `cacheTtl` and `autoCompactWindow` are read by the harness and by C; `variant-of:` is read by C's orphan clause and by a human reading a generated file.
- **Point 5, the narrowing and its red:** C narrows what a bound consumer's definitions may omit. Its red condition is a missing or stale key, an unnamed type, a key naming nothing, a stale or orphan variant, each a finding naming the fix. An unbound consumer is unchanged.
- **Point 6, per-member values:** the five definitions here and the variant each take a pair from delta 5's run; every window is `200000`.

## Existing sections updated

- `delegation-kit/SPEC.md`: the new section (delta 1), §check-agent-tier-explicit's projection paragraphs, lead sentence, assertion and honest limits (deltas 2 and 3), §The tier binding's *read at three places* paragraph naming the context binding beside it (delta 1), §The context-size check (delta 4), §Layout and configuration (delta 4), §Testing (delta 6).
- `drift-kit/SPEC.md`: §The cache-TTL arm's one citation of §The tier binding, re-pointed to §The context binding (delta 1).
- `docs/generated-projections.md`: *The agent-definition tiers* entry (delta 2).
- `lifecycle-kit/templates/lead.md` and `lifecycle-kit/SPEC.md`: the foreign-dispatch sentence and the `ruling-config` slot (delta 4).
- `native/src/emit/agent_tiers.rs` and `native/src/gates/agent_tier_explicit.rs`: the projection, the variants and assertion C (deltas 2 and 3).
- `native/src/knobs/delegation_kit.rs`: the two keyed rows and their validator (delta 4).
- `delegation-kit/gate-tests/check-agent-tier-explicit/`: the fixture cases (delta 6).
- `delegation-kit/README.md`: the usage line (delta 6).
- `scripts/delegation-config.knobs`, `scripts/lifecycle-config.knobs`, `scripts/context-config.knobs`, the context ceiling file, `.claude/commands/lead.md` and `.claude/agents/`: this repo's binding, its variant and its rosters (delta 5).
- `.workflow/release-declarations.md`: the behavior bullet and the tightened-gate declaration (delta 6).
- `docs/delegation-kit/SPEC.md`, `docs/delegation-kit/README.md`, `docs/drift-kit/SPEC.md` and `docs/lifecycle-kit/SPEC.md`: the generated mirrors, regenerated by `--emit docs-mirror --write` (all deltas).

## Retired spellings

- None — the knobs, the keys and `variant-of:` are new, and the re-phrased projection keeps every existing report form.

## Definition of Done

- [ ] **Causal completeness**: every point of canon-kit/SPEC.md §The causal-completeness check holds for the two knobs, the two keys, the variant and assertion C.
- [ ] **Instruction surfaces: instruction only**: the lead template's two lines and this repo's lead binding change by the stage-type words alone.
- [ ] **Merged with no information lost**: the binding is stated once in §The context binding, and §check-agent-tier-explicit, §The context-size check and drift-kit's cache-TTL arm cite it; the arm's interim citation of §The tier binding is re-pointed to it.
- [ ] **Amendment deleted**: this file is removed on merge (`ls delegation-kit/SPEC-*.md`).
- [ ] **Removals propagated**: `check-amendment-retired-spelling` runs clean.
- [ ] **Entry moved**: `agent-cache-ttl-binding` moves to Done with `--queue done` in the build batch's merge commit, before the drain stage. Its oracle is local: the gate's fixture pair, the crate tests, the battery, and `--emit agent-tiers` reading `current` for every definition here after the write.
- [ ] **Gaps filed**: cross-component gaps discovered during the work are filed as debt tasks.
