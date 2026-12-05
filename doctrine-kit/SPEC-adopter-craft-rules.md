# SPEC amendment: adopter-craft-rules

Pairs `doctrine-adopter-rules`. An adopter proposed five delivery rules observed in its own work. Two describe one failure, an open unit whose next step nothing holds. One generalises a contract that gate findings already keep. One splits off its own guard, and one holds only where a project ships a tool. This amendment adds four engineering-craft rules to doctrine-kit/DOCTRINE.md. They are the merged pair, the refusal rule, the dispatch rule and the conditional first-adopter rule. It also adds the refusal rule's audit remedy to the two shared readers the audit found refusing with no allowed form.

**What the tree does today**, each bullet with the probe that settled it:

- The craft section ends at *Ask at a cost fork, never at a settled one*. Each rule carries *Under agent work*, *Enforced by* and its own `*Stages:*` paragraph. Probe: `grep -n '^[0-9]*\. \*\*\|Stages:' doctrine-kit/DOCTRINE.md | tail -6`.
- A craft rule is load-triggered. It carries no digest, so `--install-doctrine` writes nothing of it. The stage-rules emitter prints one pointer line per rule a stage's trailer names, its number read off the list. Probe: `./native/target/release/checkwright-gates --emit md-section doctrine-kit/SPEC.md "stage-rules"`.
- No craft rule covers a live unit's next step. *Gap disposition* gives a deferred gap an owner, and `kpi-deferred-age` reports the oldest deferred entry's age. Neither reads an open unit. Probe: `grep -n 'next step' doctrine-kit/DOCTRINE.md`, none; `grep -n 'kpi-deferred-age' drift-kit/SPEC.md`.
- A gate finding's `help:` line is mechanized twice. `check-gate-output` holds its presence in each member's source, and the fixture runner holds its emission by each `bad/` case. No gate asserts the general rule for other refusals. Probe: `./native/target/release/checkwright-gates --emit md-section gate-sdk/SPEC.md "Output contract"`; `grep -n 'every refusal names a remedy' gate-sdk/SPEC.md`.
- The adopter's audit stand-in, `grep -L "help:"` over `native/src/gates`, lists four files: `mod.rs`, `settings_pins_parity.rs`, `install_docs.rs` and `pinned_release.rs`. None of them is a gate or prints a line.
  - `settings_pins_parity.rs` is `#![cfg(test)]`.
  - The other two are shared readers whose `Fault`s reach stderr through the gates that call them.
  - Five of their refusals name no form that would pass: `install_docs.rs`' empty-knob, missing-member and tag-carries-none refusals, and `pinned_release.rs`' tag-carries-none and no-header refusals.
  - Probe: `grep -L "help:" native/src/gates/*.rs`, then `grep -n 'Fault::' native/src/gates/install_docs.rs native/src/gates/pinned_release.rs`.
- The typed read-only and mutating sweep agents exist only in this repo's agent definitions; no kit ships them. Delegation-kit's template rules that a read-only claim is made by isolation, not by sentence. Probe: `git ls-files '.claude/agents/*.md'`; `grep -n 'made by isolation' delegation-kit/templates/agent-execution.md`.

## What changes

Each rule appends at the craft section's end, numbered on from the last rule, in the order below; no rule is renumbered. No new text cites a rule by its number: a rule is named by its bold name, as *Gap disposition* is.

### (1) *A mechanism holds every open unit's next step, and only a dependency serializes* {design-bearing} {user-facing: a new craft rule, the adopter's next-step and serialise-only-on-a-dependency proposals merged}

**Not yet applied.** The craft section gains:

> **A mechanism holds every open unit's next step, and only a dependency serializes.** Every unit opened and not finished has its next step held by a mechanism that will wake it. That is a queued task, a wait on a named artifact, a scheduled wake, or a hold naming its release condition, and never a session's memory. Work runs one unit after another only where one consumes the other's result or both write the same files, and the serial order names which. A unit with no held next step, and ranked work idle beside free capacity, are surfaced by age. Which ages count is the adopter's calibration.
>
>     *Under agent work:* a session that means to come back is the step's only record. It ends, compacts or is replaced, the step goes with it, and nothing in the tree reads as late. A serial order adopted by habit reads as caution, so ranked work waits behind unrelated work with nothing saying why.
>
>     *Enforced by:* partly mechanism. A queue entry's `[blocked-by:]` tag names its dependency, which `check-task-names` resolves and `check-queue-prose-precondition` demands where the entry's prose states one ([queue-kit/SPEC.md](../queue-kit/SPEC.md) §The queue format). A backgrounded child's liveness record holds a wait's producer ([delegation-kit/SPEC.md](../delegation-kit/SPEC.md) §The delegation model). `kpi-deferred-age` surfaces the oldest deferred entry ([drift-kit/SPEC.md](../drift-kit/SPEC.md) §Bundled KPIs). That an open unit has a held next step, and that idle ranked work is surfaced, is convention. This is *Gap disposition*'s sibling for live work: that rule gives a deferred gap its owner, and this one gives an open unit its next step.
>
>     *Stages:* scope, build, close

- **Why one rule.** The two proposals name one miss from two sides. A unit whose next step is in a session's memory is idle the moment the session ends. A serial order with no dependency holds ranked work's next step in another unit's completion. Both are fixed by the same act, naming what holds the step.
- **Why surfacing is the adopter's calibration.** The ages that mark a unit stale differ by cadence, and *Policy-as-choice* puts a threshold in the consumer's hands.

### (2) *A refusal names the nearest allowed form* {design-bearing} {user-facing: a new craft rule generalising the gate finding's `help:` contract}

**Not yet applied.** The craft section gains:

> **A refusal names the nearest allowed form.** A refusal says what it refused and why, and names the nearest form that would pass. Where no form passes, it names who can lift the refusal. A refusal that names only the violation leaves its reader to guess the repair.
>
>     *Under agent work:* an agent meets a bare refusal by trying variants until one passes. The repair it lands is the first that cleared the check, not the one the check's author meant. A refusal naming the form makes the retry one step.
>
>     *Enforced by:* partly mechanism. A gate finding's `help:` remedy line is the contract. `check-gate-output` holds its presence in every member's source, and the fixture runner holds its emission by every `bad/` case ([gate-sdk/SPEC.md](../gate-sdk/SPEC.md) §Output contract). Every other refusal is judged at review: an exit-2 or exit-3 message, a tool guard's denial, a hook's refusal. So is whether any refusal's named form would pass.
>
>     *Stages:* spec, build

### (3) The refusal rule's audit: five reader refusals name their allowed form {mechanical} {user-facing: none, the readers serve this repo's own gates; exits unchanged}

**Not yet applied.** Each message keeps its text and exit and gains a clause, after `; `, that names what would pass:

- `install_docs::paths`, the knob naming no page: `; name the install pages in GATE_LOCAL_INSTALL_DOCS, or one page as the operand`.
- `install_docs::read`, a member that is no file: `; name a page that exists, in GATE_LOCAL_INSTALL_DOCS or as the operand`.
- `install_docs::at_tag`, a tag carrying none of the pages: `; move the pin to a release carrying one, or name in GATE_LOCAL_INSTALL_DOCS the path the tag carries it at`.
- `pinned_release::show_at`, a tag carrying no such file: `; move the pin to a release carrying it, or correct the path`.
- `pinned_release::iteration_disposition`, a queue with no iteration header: `; add a '## Iteration: <name>' line`.

The knob name is spelled from `install_docs::KNOB`, never as a literal. `install_docs`' missing-member unit test pins the new text. **Out of scope:** the crate-wide sweep of every `Fault` message for a named form. The stand-in grep reads gate source for `help:` lines, and a `Fault` carries no `help:` line, so the sweep's subject is each refusal's text (`--emit file-gap`, filed by spec).

### (4) *A dispatch fits its deliverable to the agent's write rights* {design-bearing} {user-facing: a new craft rule, its dispatch-time guard deferred}

**Not yet applied.** The craft section gains:

> **A dispatch fits its deliverable to the agent's write rights.** Before a dispatch, name the writes its deliverable needs, its files, its commits and its queue edits, and dispatch an agent whose rights cover them. A deliverable the agent cannot write is narrowed, or given an agent that can write it, before the launch. It is never found at hand-back.
>
>     *Under agent work:* a brief describes the deliverable and the agent's type sets its rights, and the two are chosen apart. An agent dispatched to commit lands on a type that cannot, and spends its run on work it hands back unwritten.
>
>     *Enforced by:* convention, beside delegation-kit's rule that a read-only claim is made by isolation, not by sentence ([delegation-kit/SPEC.md](../delegation-kit/SPEC.md) §The delegation model). No check reads a dispatch's writes against its agent's rights at launch.
>
>     *Stages:* scope, build, validate, close

- **Why no guard here.** The launch-time check is a guard-kit unit of its own, `dispatch-write-rights-guard`, deferred by the scope's lead decision. The rule names no slug, and its *Enforced by* names the absence an adopter must know.

### (5) *A project shipping a tool its adopters run is that tool's first adopter* {design-bearing} {user-facing: a new craft rule, conditional on shipping a tool}

**Not yet applied.** The craft section gains:

> **A project shipping a tool its adopters run is that tool's first adopter.** Such a project runs the tool on itself as an adopter would. It invokes the published entry points and configures the tool through the surfaces an adopter is given. A gap it feels there is filed as an adopter's gap first, against the tool's own surface, before any local workaround. A project that ships no such tool takes nothing from this rule.
>
>     *Under agent work:* an agent in the tool's own tree reaches for the internals it can see, a source path or an unpublished flag. So the project's own use passes where an adopter's fails, and a workaround in the project's tree hides the gap the adopter meets.
>
>     *Enforced by:* convention. Which surfaces count as published is the project's to name. *Rehearse the published front door from a clean seat* is this rule at the release boundary, and this rule is the standing use between releases.
>
>     *Stages:* build, close

- **Why conditional and shipped.** The rule holds for every consumer that ships a tool and binds nothing in one that ships none, so its widest true tier is the kit. The condition stands in the rule's first sentence, not in an opt-in register.

## Producers and consumers

- **The four rules.** Producer: doctrine-kit/DOCTRINE.md. Consumers:
  - `--emit stage-rules`, through each rule's trailer: rule (1) in scope, build and close; (2) in spec and build; (4) in scope, build, validate and close; (5) in build and close.
  - `check-doctrine-registration`'s assertion D, which holds each trailer well-formed.
  - The docs mirror.
- **The five messages.** Producers: `install_docs.rs` and `pinned_release.rs`. Consumers: the gates that call them, `check-front-door-verbs`, `check-install-pin`, `check-install-platforms`, `check-install-toolchain`, `check-plugin-parity`, `check-release-channel-parity` and `check-release-declaration-parity`. These are this repo's own members registered from `scripts/`, and each prints a `Fault` unchanged. Probe: `grep -rln 'install_docs::\|pinned_release::' native/src`. No fixture's `expect.txt` pins the old text. Probe: `git grep -n 'names no install page\|exists and carries no' -- '*expect.txt'`.
- **Point 5.** No digest changes, so `check-doctrine-registration`'s digest lockstep and every consumer's always-loaded block stay byte-identical. No exit changes.

## Existing sections updated

Roster probe: `git grep -n 'Ask at a cost fork' -- doctrine-kit docs/doctrine-kit`, run over the doctrine's surfaces; `git grep -n 'names no install page\|exists and carries no\|Iteration:. header' -- native/src`, run over the crate.

- `doctrine-kit/DOCTRINE.md`, the craft section (deltas 1, 2, 4, 5).
- `docs/doctrine-kit/DOCTRINE.md`, the generated mirror (deltas 1, 2, 4, 5).
- `native/src/gates/install_docs.rs` and `native/src/gates/pinned_release.rs`, the five messages and the unit test (delta 3).
- `.workflow/release-declarations.md`: a *Behavior changes* bullet led by `--emit stage-rules` naming the four new pointers (deltas 1, 2, 4, 5). Delta 3 owes none, since its gates are this repo's own.

## Retired spellings

- None — rules are added and none is renamed.

## Definition of Done

- [ ] **Causal completeness:** every point of canon-kit/SPEC.md §The causal-completeness check holds for each new state, event, interface and obligation.
- [ ] **Instruction surfaces: instruction only:** each rule states the practice, and its grounds sit in *Under agent work*.
- [ ] **Merged with no information lost:** the craft section reads as one document, no earlier rule renumbered.
- [ ] **Amendment deleted:** this file is removed on merge (`ls doctrine-kit/SPEC-*.md`).
- [ ] **Removals propagated:** `## Retired spellings` holds.
- [ ] **Entry moved:** `doctrine-adopter-rules` moves to Done before the drain stage.
- [ ] **Gaps filed:** cross-component gaps discovered during the work are filed as debt tasks. A causal gap found at build time is resolved in that session, not deferred.
