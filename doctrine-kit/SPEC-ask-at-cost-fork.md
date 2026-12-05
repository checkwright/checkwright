# SPEC amendment: ask-at-cost-fork

Pairs `doctrine-ask-at-cost-fork`. A request with two readings far apart in cost is settled silently on an agent's first pass, and the converse, a fork a stated rule already settles, is asked anyway. No craft rule covers either: *Adopt, then feed back* owns who holds a capability, and the growing-workaround corollary of rule 33 is the late detector where this is the early one. This amendment adds the rule, both halves, to doctrine-kit/DOCTRINE.md's engineering-craft section.

**What the tree does today**, each bullet with the probe that settled it:

- The craft section ends at rule 36, each rule carrying *Under agent work*, *Enforced by* and its own `*Stages:*` paragraph. Probe: `grep -n '^[0-9]*\. \*\*\|Stages:' doctrine-kit/DOCTRINE.md | tail -6`.
- A craft rule is load-triggered: it carries no digest, so `--install-doctrine` writes nothing of it, and the stage-rules emitter prints one pointer line per rule a stage's trailer names. Probe: `./native/target/release/checkwright-gates --emit md-section doctrine-kit/SPEC.md "stage-rules"`; `bash gate-sdk/bin/run-gates.sh --emit stage-rules build`.

## What changes

### (1) Rule 37, *Ask at a cost fork, never at a settled one* {design-bearing} {user-facing: the entry's direction, both halves as one craft rule}

**Not yet applied.** doctrine-kit/DOCTRINE.md's craft section gains, after rule 36, numbers stable:

> 37. **Ask at a cost fork, never at a settled one.** A request with two readings far apart in cost, such as porting existing code or rebuilding it from its description, or adopting a capability or re-deriving it, is asked of its owner before the first unit of work. A gap list that grows after each batch re-opens the reading. A fork a stated rule already settles is not asked: the session acts on the rule and reports which rule decided it. How far apart two costs must be to count as a fork is the adopter's calibration. *Under agent work:* an agent settles the reading on its first pass without saying so, and a rule against pausing reads as permission to keep going, so the costly reading runs to its end before its owner sees the choice. The converse is the same miss turned round: an agent that asks at a fork a rule already settled hands its owner a decision that was made, and the ask costs a turn and decides nothing. *Enforced by:* convention. Whether a session asked before its first unit, or asked what a rule settled, leaves nothing in the tree. *Adopt, then feed back* owns who holds a capability, and rule 33's growing-workaround corollary is the late detector of a wrong reading, where this rule is the early one.
>
>     *Stages:* scope, spec, build

- **Why one rule and not two.** Each half alone teaches the other's failure: ask-at-every-fork is the converse's miss, and never-ask is the first half's. The rule is the discrimination, a real fork against a settled one.
- **Why a craft rule and no digest.** The rule bears at the moment a stage meets a request, which the stage-rules pointer reaches, so the always-loaded file carries nothing new.

## Producers and consumers

- **Rule 37.** Producer: doctrine-kit/DOCTRINE.md. Consumers: `--emit stage-rules` for scope, spec and build, through its trailer; `check-doctrine-registration`'s assertion D, which holds the trailer well-formed; the docs mirror.
- **Point 5.** No digest changes, so `check-doctrine-registration`'s digest lockstep and every consumer's always-loaded block stay byte-identical.

## Existing sections updated

Roster probe: `git grep -n 'rule 36\|36\. \*\*' -- doctrine-kit docs/doctrine-kit`, run over the doctrine's surfaces.

- `doctrine-kit/DOCTRINE.md`, the craft section (delta 1).
- `docs/doctrine-kit/DOCTRINE.md`, the generated mirror (all deltas).
- `.workflow/release-declarations.md`, a *Behavior changes* bullet led by `--emit stage-rules` naming the new pointer (delta 1).

## Retired spellings

- None — a rule is added and none is renamed.

## Definition of Done

- [ ] **Causal completeness:** every point of canon-kit/SPEC.md §The causal-completeness check holds for each new state, event, interface and obligation.
- [ ] **Instruction surfaces: instruction only:** the rule states the practice, and its grounds sit in *Under agent work*.
- [ ] **Merged with no information lost:** the craft section reads as one document, rules 1–36 unrenumbered.
- [ ] **Amendment deleted:** this file is removed on merge (`ls doctrine-kit/SPEC-*.md`).
- [ ] **Removals propagated:** `## Retired spellings` holds.
- [ ] **Entry moved:** `doctrine-ask-at-cost-fork` moves to Done before the drain stage.
- [ ] **Gaps filed:** cross-component gaps discovered during the work are filed as debt tasks. A causal gap found at build time is resolved in that session, not deferred.
