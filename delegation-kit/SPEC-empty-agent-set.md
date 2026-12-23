# SPEC amendment: an agent directory that holds no definition reds where the consumer asked for one

Amends **delegation-kit/SPEC.md** §install-delegation, §check-agent-tier-explicit, §Layout and configuration and §Testing for queue entry `empty-agent-set-red`.

A consumer that turned coverage on, or named its own agent directory, has said that definitions exist. A typo or a moved directory then leaves nothing to read, and both gates pass.

**Stage decisions:**

- **The trigger is the consumer's own setting**, never the directory's absence. A tree that set nothing and has no agents stays clean.
- **A bound clause target is no trigger**, since a target may be any instruction file.
- **No knob turns the finding off.** A consumer with no definitions turns coverage off, or drops the directory line. Both are the state the settings then describe.

**Always-loaded cost:** none.

## What changes

### (1) Coverage on over no definition reds {design-bearing} {user-facing: an adopter's ask accepted reshaped, lead decision, 2026-12-23}

`coverage` in `native/src/gates/delegation_clauses.rs` adds one finding where the switch is `on` and the listing is empty, a missing directory included: `<dir>: 0 agent definitions, and DELEGATION_KIT_CLAUSE_COVERAGE is on`. Its help line names the two ways out: point `DELEGATION_KIT_AGENT_DIR` at the definitions, or set the switch `off`.

§install-delegation, **Coverage**, "The gate reds a definition meeting none, an exempt key naming no definition, and an empty reason." reads (**Not yet applied**): "The gate reds a definition meeting none, an exempt key naming no definition, an empty reason, and a directory holding no definition at all, missing or empty: a switch that is on over nothing read is a wrong path, not a covered tree."

### (2) A directory the consumer named reds when it holds no definition {design-bearing} {user-facing: the same ask, lead decision, 2026-12-23}

`check-agent-tier-explicit` reads the origin of `DELEGATION_KIT_AGENT_DIR` beside its value (gate-sdk/SPEC.md §The knob file). Where the value was set, or the directory came as the operand, and no definition is there, the gate prints `<dir>: 0 agent definitions, and the consumer named this directory` and exits 1. Assertion C's findings over no definitions print beside it as now.

§check-agent-tier-explicit, **Counted inertness**, reads (**Not yet applied**):

> **Counted inertness.** A consumer that leaves `DELEGATION_KIT_AGENT_DIR` at its default and has no definition there, the directory missing or empty, scans zero and reports a clean counted line, the derived-scan-set shape the kit's other gates use. **A directory the consumer named is a claim that definitions live there**, by a knob file, the environment or the operand, so one that holds none reds, naming the directory and the count 0. Inertness covers the definitions alone: the bindings are read first, and C's binding-side clauses run over no definitions. A context key or a variant left behind by the last definition's removal still reds, since each binds nothing.

A value set to the default's own spelling counts as set. The knob's row in §Layout and configuration ends "one with no such directory leaves it unset, and the gate reports its counted-inert clean line" (**Not yet applied**).

### (3) Cases and the declaration {mechanical}

A `good/` and `bad/` pair holds one tree each, and an empty directory is a state git does not track, so these are cases of a hermetic test, `gate-tests/empty-agent-set.test.sh`: coverage on over a missing and over an empty directory; the knob set in the knob file, in the environment and by operand; the unset knob with coverage off, clean; and a bound clause target alone, clean.

`gate-tests/agent-tier-inert.test.sh` hands the gate its directory as the operand, which delta 2 makes a named one. Its two no-binding cases therefore take no operand and no knob, over a tree whose default directory is absent and then empty, and its header and §Testing's **Inertness** bullet say the same.

`.workflow/release-declarations.md` gains a bullet for each gate under `## New and tightened gates`, with the probe that shows it: run the gate with the knob naming a directory that does not exist.

## Producers and consumers

- **The two findings.** Producers: the consumer's coverage switch and directory knob, both set in this repository's tree (`scripts/delegation-config.knobs` sets the switch). Consumer: the battery and the commit hook, at exit 1.
- **Red condition of the widened reading.** The corpus is unchanged. Zero definitions was a clean count, and is now red where the consumer spoke.
- **Satisfying value.** A tree with definitions passes by having them. A tree without them passes with the knob unset and the switch `off`, which is the default of each.
- **Who else reads the directory knob.** `git grep -n 'DELEGATION_KIT_AGENT_DIR'` over `native/src` names the dispatch hook, the tiers arm and the two gates. The first two are unchanged.

## Existing sections updated

- `delegation-kit/SPEC.md` §install-delegation's Coverage paragraph (delta 1), §check-agent-tier-explicit's Counted inertness and the directory knob's row in §Layout and configuration (delta 2), §Testing and the layout tree (delta 3).
- `.workflow/release-declarations.md` (delta 3).
- `docs/delegation-kit/SPEC.md` and the other generated mirrors and catalogs that `docs/generated-projections.md` lists (all deltas).

## Retired spellings

- None — no name is retired, and the paragraph keeps its lead.

## Definition of Done

- [ ] Both gates red on a directory that does not exist when their consumer named it or turned coverage on, and stay clean on a tree that set neither.
- [ ] **Causal completeness** — every point of canon-kit/SPEC.md §The causal-completeness check holds.
- [ ] **Merged with no information lost** — the paragraphs are re-phrased, not appended to.
- [ ] **Amendment deleted** — this file removed on merge.
- [ ] **Removals propagated** — none declared.
- [ ] **Gaps filed** — cross-component gaps found during the work are filed.
- [ ] The queue entry moved to Done in a stage before the drain stage.
