# SPEC amendment: the projection witness runs on several workers

Amends **gate-sdk/SPEC.md** §projection-witness for queue entry `projection-witness-workers`, so that the longest validate suite ends sooner with every perturbation still made.

**Stage decisions:**

- **`GATE_SDK_JOBS` is the bound, and no knob is added.** It is gate-sdk's worker count, and §run-gates already rules a worker count an environment name, since it changes no member's membership. `EVIDENCE_KIT_JOBS` is refused: it is another kit's name and counts suites, not a suite's workers.
- **Unset means one worker here**, where the battery takes the machine's parallelism. A worker costs a checkout of its own, and a caller that never asked for more keeps the present load.
- **A value that is no positive whole number refuses.** The battery falls back in silence, which here would hide a typo behind a run several times longer.
- **A unit of work is one member with one class**, not one member. Members differ widely in cost, so a queue of members would leave one worker running long after the rest.

## What changes

### (1) Workers {design-bearing}

§projection-witness gains, after its numbered steps (**Not yet applied**):

> **Workers.** `GATE_SDK_JOBS` in the environment is the count of workers. Unset or empty is one, not the machine's parallelism the battery takes (§run-gates), since each worker costs a scratch of its own. A value that is no positive whole number exits 2 and names it, and a count above the number of units is cut to it.
>
> Each worker has one scratch, built as step 2 says, and perturbs no other. Every scratch is built before the first gate runs, so a scratch never holds what another run did to the source. The baselines are taken once for each member, spread over the workers, and every one is done before the first perturbation. A unit is one member with one class: its edit, its create and its in-trigger edit, in that order. A free worker takes the next unit.
>
> The count changes the wall-clock and nothing else. Every perturbation is made at every count, and the report is in member order, then class order, whichever worker finished first. A fault in one worker ends the run at exit 2: the others finish the gate they are running, take no further unit, and every scratch is removed.
>
> **Beside another suite**, the count bounds this suite alone, and the load is the sum of the two. A host that is busy, or a validate run that overlaps suites (evidence-kit/SPEC.md §bin/run-validate.sh), lowers it in its environment or its suite's command.

Steps 2 and 3 read "each worker's scratch" for "the scratch". In **Honest limits**, "Each gate run is a spawn and each class costs up to three, so the arm is a validate suite rather than a battery member" gains (**Not yet applied**): "Workers divide that wall-clock and add one checkout and one copy of the binary each."

### (2) The worker count's two readers {mechanical}

§run-gates' paragraph on `GATE_SDK_JOBS`, and the knob's row in §Layout and configuration, gain (**Not yet applied**): "`--projection-witness` reads it too, with one worker as its unset value and a refusal for an unusable one (§projection-witness)."

### (3) This repo's count {design-bearing}

`scripts/evidence-config.knobs` runs the suite with `env GATE_SDK_JOBS=4` ahead of the present command: a quarter of a 16-core host, beside at most one other suite under `EVIDENCE_KIT_JOBS = 2`.

The build session measures before it commits the line: the arm alone at one worker and at four, and the arm at four beside `native_crate`, the suite that holds the most timing tests. A red there that the same tests do not show alone takes `projection_witness` out of `EVIDENCE_KIT_PARALLEL_SUITES`, and the measured figures decide which of the two saves more. One worker's run takes some 23 minutes, so it runs in the background once.

**Inferred, cannot run before build:** four workers cut the suite to under half its time — no pooled arm exists to time.

### (4) The crate {mechanical}

- `native/src/emit/projection_witness.rs`: `witness_in` takes the count, and the gate closure becomes one that threads can share. The results are kept by unit index and folded in order.
- `native/src/runner.rs`: the parse of the name is one function the battery and the arm share, each with its own answer to an unset and an unusable value. The battery's does not move.
- `tracked_history_scratch` already takes a label, and each worker passes its own, so two scratches of one process never share a directory.

### (5) Tests and declaration {mechanical}

- Crate tests with an injected gate, on a toy tree of several members and classes: the whole report is equal at one, at three and at more workers than units; the count of perturbations is equal; the known defect reds at each count; two findings found out of order print in order; no gate is ever called in one directory by two threads at once; a red baseline and a gate that fails to spawn each end the run at exit 2 with no scratch left; `0`, `-1`, `x` and `1.5` refuse, and unset and empty are one.
- `.workflow/release-declarations.md` records: the arm reads `GATE_SDK_JOBS`; unset runs as before; and a caller that already exports it for the battery now gets that many workers here, or a refusal where the value is unusable.

## Producers and consumers

- **The count** — producer: the caller's environment, here the suite's command. Consumers: the battery, unchanged, and the arm. Its readers were drawn from `git grep -n 'GATE_SDK_JOBS' native/src`: `native/src/runner.rs` and the environment-only row in `native/src/knobs/gate_sdk.rs`.
- **The report** — producer: the arm. Consumers: the suite, by its exit code, and a person reading the inert lines. Neither meets a changed line.
- **Red condition.** Unmoved: a member red outside its declared trigger, exit 1. New at exit 2: an unusable count.
- **No corpus narrows.** The same members, classes and perturbations are run at every count.

## Existing sections updated

The roster was drawn from `git grep -ln 'projection-witness\|projection_witness'` and `git grep -ln 'GATE_SDK_JOBS'` over the tree, posts aside.

- `gate-sdk/SPEC.md` §projection-witness — the workers, the steps and the limit (delta 1).
- `gate-sdk/SPEC.md` §run-gates — the second reader of the count (delta 2).
- `gate-sdk/SPEC.md` §Layout and configuration — the knob's row (delta 2).
- `scripts/evidence-config.knobs` — the suite's command (delta 3).
- `native/src/emit/projection_witness.rs` — the pool, with its tests (deltas 4 and 5).
- `native/src/runner.rs` — the shared parse (delta 4).
- `.workflow/release-declarations.md` — the declaration (delta 5).
- `docs/gate-sdk/SPEC.md` — regenerated from its source (all deltas).

**Refused:** one shared scratch with a lock, since a member reads the whole tree and would see another's perturbation; and fewer samples, which would trade the check for the time.

## Retired spellings

- None — the arm's name, its lines and the name of the count all stand.

## Definition of Done

- [ ] **Causal completeness.** The count reaches the arm from the suite's command, and the report reaches the suite.
- [ ] **Instruction surfaces: instruction only.** The merged text states the pool's rules and their grounds, with no measured minute in it.
- [ ] **Same check, less time.** The arm's whole output is byte-equal at one worker and at four on this tree, and both times are in the build journal.
- [ ] **Declared.** The declaration lands in the building commit.
- [ ] **Merged with no information lost.** Every passage above lands in the section it names, and that section reads as one text.
- [ ] **Behaviour pinned.** The crate tests hold.
- [ ] **Removals propagated.** None owed.
- [ ] **Gaps filed.** A gap found while building is filed, never noted in passing.
- [ ] **Amendment deleted.** This file is deleted in the merge commit: `ls gate-sdk/SPEC-*.md` lists it no longer.
- [ ] **Entry moved.** `projection-witness-workers` is moved to Done in a stage before the drain stage.
