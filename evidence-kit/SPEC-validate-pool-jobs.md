# SPEC amendment: independent suites may run side by side

Amends **evidence-kit/SPEC.md** §Layout and configuration, §Evidence manifest and §bin/run-validate.sh for queue entry `validate-pool-jobs`, so that a validate run finishes sooner with every suite still run and every line still telling the truth about the tree it ran on.

**Stage decisions:**

- **The run takes a jobs option.** The other route, a second lane by hand, needs a second worktree, its own overlay and an import, and its lines read as imported. One run that starts two suites at once keeps one lock, one batch and one fold, so nothing downstream of the manifest learns a new shape.
- **Two knobs, since two parties know the two facts.** Which suites are independent is the project's to say: the kit cannot see what a suite writes. How many may run at once is the host's. One knob would make every host inherit one machine's number, or every project inherit a guess at independence.
- **Either default is today's run.** An empty roster or a count of one runs every suite alone, in roster order, by the same steps.
- **An unnamed suite is a barrier.** It runs alone, after everything before it has ended. A suite the project has said nothing about keeps the tree to itself, which is the safe reading of silence, and a new suite is serial until someone claims otherwise.
- **A suite whose reading depends on the clock or on a second run stays alone.** A time budget read beside a busy sibling measures the sibling, and a flake re-run would report the load as flakiness. A control's witness re-runs its suite on the tree that suite just ran on, so it is kept beside them. These are the three a reuse already stops at, so one predicate serves both.
- **A pre-hook makes the whole run serial.** It prepares the tree before a suite, and may write it, so it cannot run under a sibling. The run says that it chose this, since the project asked for a pool.
- **The evidence stays per suite and honest.** A pooled suite's tree is read at its start and at its end, because a sibling is a new way for the tree to move under it. A serial suite keeps its one read.
- **A name outside the suite roster is not refused.** The reuse roster refuses one, since a mistyped name there silently re-runs. Here an overlay that narrows the roster for one run would have to restate this one too, and a miss costs time and never a verdict. The run prints each group, so a mistyped name shows by its absence.
- **The host's job pool stays out of tracked text.** Sending the whole run to another machine is a local route, in the maintainer's untracked config, and it changes no contract here.

## What changes

### (1) Two knobs {design-bearing} {user-facing: lead direction, 2026-12-26, the simplest contract that finishes sooner with no fewer checks}

§Layout and configuration, the knob roster gains, behind `EVIDENCE_KIT_REUSE_MAX_AGE_DAYS` (**Not yet applied**):

> - `EVIDENCE_KIT_PARALLEL_SUITES` (array, default empty): the suites the project states may run beside each other over one tree (§bin/run-validate.sh). Empty runs every suite alone. A name `EVIDENCE_KIT_SUITES` does not hold names nothing in that run.
> - `EVIDENCE_KIT_JOBS` (positive integer, default `1`): how many of them may run at once, the host's bound. The environment wins over the file, as for any scalar.

The validator's list gains: "`EVIDENCE_KIT_JOBS` is not a positive decimal integer, an empty value having taken the default first".

### (2) The run pools a group {design-bearing} {user-facing: lead direction, 2026-12-26, as delta 1}

§bin/run-validate.sh, step 2 gains "alone, or beside others where the consumer selects it (*Suites side by side*, below)" in place of "foreground", and the section gains, behind the reuse read's honest limit (**Not yet applied**):

> **Suites side by side.** Where `EVIDENCE_KIT_JOBS` is above 1, neighbours in `EVIDENCE_KIT_SUITES` that `EVIDENCE_KIT_PARALLEL_SUITES` names form a **group**, and at most that many of a group run at once. They start in roster order, each as a place frees. Every other suite runs alone, once all before it have ended, and so does a suite the reuse read never asks about for its control, budget or flake member, since a control wants the tree its suite just ran on and the other two read the clock. Where that would form a group of two or more and `EVIDENCE_KIT_PRE_HOOK` is set, every suite runs alone instead, since a hook may write the tree under a running sibling, and stderr says `run-validate: EVIDENCE_KIT_PRE_HOOK is set — every suite runs alone`.
>
> - **What a reader sees is the serial run's.** A suite alone takes its reuse read as its turn comes, and a group takes its members' reads in roster order before its first suite starts, so a group is the suites to run. Reuse lines, verdict lines, batch, fold and Statement stand in roster order whatever order the suites end in, and each suite has its own log. One claim of the lock covers the run. A group of two or more to run prints `run-validate: <suite>, <suite> run side by side, at most <n> at once` before its first starts.
> - **The tree is read twice for each suite of a group of two or more to run**, before it starts and after it ends. `commit=` is the first read's. `tree=` is `modified` where either read is, or where the two name different commits, so a sibling that moved the tree costs both their claim to a clean one. The refusal of a suite whose commit is not the Statement's subject reads the first.
> - **A failure to run stops the rest.** Where a suite gives an error that ends the run, no further suite starts, the running ones are waited for, and the run ends with the first such error in roster order. A suite that ends in new failures is a verdict, and stops nothing.
>
> **Its honest limits.** Independence is the project's claim and the kit cannot check it: two suites that write one path need not move the tracked tree, and a sibling that changes a file and restores it between the two reads is not seen. The count bounds suites and not processes, so a suite's own fan-out, `GATE_SDK_JOBS` for a battery or a build's threads, is set where that suite reads it. And a suite sensitive to load may fail beside a sibling, which is a red to look at, never one the run retries.

The declared knob roster gains both names. The exit contract stands: no code is added or moved.

### (3) What `tree=` says {mechanical}

§Evidence manifest, "**`commit=` and `tree=` are read per suite**, after its pre-hook and before its run" gains "and, for a suite run beside others, once more after it (§bin/run-validate.sh, *Suites side by side*)".

§The gate-run predicate's `suites[].tree` row reads "`clean` or `modified`, the worktree state when the suite started, and for a suite run beside others when it ended too, under `EVIDENCE_KIT_TREE_UNTRACKED`", and its honest limit "A `tree: modified` suite ran on content that is not the subject commit" gains "or, run beside others, may have". `docs/contracts/gate-run/v1/schema.json`'s description of `tree` says both. The field's meaning stands, a `modified` suite being one not shown to have run on the subject's content, so `contract` does not move.

### (4) This tree's group and its order {mechanical}

- `scripts/evidence-config.knobs` names `projection_witness`, `demo`, `installer_smoke`, `consumer_smoke`, `upgrade`, `agents_md_smoke`, `index_tests` and `native_crate`, and sets `EVIDENCE_KIT_JOBS` to 2. Each builds in a scratch of its own or its own target directory. `gates`, the fixture suites and `guard_tests` write the tree's own scratch directory, so they stay alone, and they stay first.
- `projection_witness`, the longest, moves to the head of the group in `EVIDENCE_KIT_SUITES`: started last it would run on by itself.
- Before the setting lands, the builder reads each named suite's arm for a path it writes outside its own scratch, and drops from the roster a suite that has one, saying which in the commit.
- `.claude/commands/validate.md` says under **suites** that the run pools what the knob names, that a host already busy sets `EVIDENCE_KIT_JOBS` to 1 in its environment, and drops the dated duration.
- CI's overlays narrow the roster to suites this group does not hold, or to one that it does, so no CI run changes.

### (5) Cases and the declaration {mechanical}

- A new `evidence-kit/gate-tests/parallel-suites.test.sh`, its suites held open on files the case writes and never on a sleep that stands for an order:
  - at each knob's default, and with one of the two set, two suites never overlap, and a pre-hook prints no notice;
  - with both set, two named neighbours do overlap, three never exceed a count of two, and an unnamed suite between them overlaps neither side;
  - the second suite ending first still prints, folds and attests second;
  - a suite with a control, one with a budget and one with a flake member each runs alone though named, as does every suite under a pre-hook, with the notice;
  - a sibling that rewrites a tracked file leaves `tree=modified` on a suite that started on a clean tree, and one that commits does too;
  - a suite whose parse is empty ends the run at 1 with the running one waited for, the waiting one never started, nothing folded and the lock released;
  - a reused suite in a group starts nothing, and a name outside the roster is neither refused nor printed;
  - a new failure in one suite leaves the other's line clean and the exit 1.
- In-crate tests hold the validator's refusals and the grouping as a pure function of the roster, the named suites and those that run alone.
- `.workflow/release-declarations.md` gains, in the building commit, the two knobs, off by default, and the prints a run with them set adds.
- **The change's own witness** is this iteration's validate run: pooled, every suite's counts equal to its last serial line's save where a unit of this set added cases, and its wall time beside the serial one's.

## Producers and consumers

- **`EVIDENCE_KIT_PARALLEL_SUITES`** and **`EVIDENCE_KIT_JOBS`.** Producer: consumer config or, for the count, the environment. Consumers: the table validator for the count, and `--run-validate` for both.
- **The second tree read.** Producer: the spine, after a pooled suite. Consumers: `tree=`'s own readers, named in §Producers and consumers, none of which changes.
- **The group line and the serial notice.** Producer: the spine. Consumer: whoever reads the run's log. No program parses either.
- **Reader roster.** From `grep -rn "EVIDENCE_KIT_REUSE_SUITES"` over the tree, the sibling both knobs stand beside: this SPEC and its mirror, the knob table, the spine, `scripts/evidence-config.knobs`, the validate binding and the CI workflows that clear it. The workflows need no edit.
- **Red condition.** Observed: the spine's loop waits on each suite before it reads the next, so a run is the sum of its suites, about 75 minutes here, of which the two longest are about 23 and 18.
- **No corpus narrows.** Every suite the roster names runs as before.

## Existing sections updated

- `evidence-kit/SPEC.md` §Layout and configuration — the two knobs and the refusal (delta 1).
- `evidence-kit/SPEC.md` §bin/run-validate.sh — step 2, the new paragraphs, the test-home sentence and the declared roster (delta 2).
- `evidence-kit/SPEC.md` §Evidence manifest — the per-suite read (delta 3).
- `evidence-kit/SPEC.md` §The gate-run predicate — the `tree` row and its honest limit (delta 3).
- `evidence-kit/SPEC.md` §Producers and consumers — the two knobs beside the reuse ones (delta 1).
- `docs/contracts/gate-run/v1/schema.json` — the `tree` description (delta 3).
- `native/src/knobs/evidence_kit.rs` — two rows and one refusal (delta 1).
- `native/src/emit/run_validate.rs` — the grouping, the pool and the second read (delta 2).
- `evidence-kit/templates/evidence-config.knobs` — both knobs, commented as their siblings are (delta 1).
- `scripts/evidence-config.knobs` — the roster, the count and the order (delta 4).
- `.claude/commands/validate.md` — the **suites** binding (delta 4).
- `evidence-kit/gate-tests/parallel-suites.test.sh` — new (delta 5).
- `.workflow/release-declarations.md` — the bullets (delta 5).
- `.workflow/surface-ceiling.txt` — a re-stamp where the SPEC outgrows its ceiling (delta 2).
- `docs/` — the SPEC's mirror and the projections that list a knob or the suite order, each regenerated by the command its freshness gate prints (deltas 1, 2 and 4).

## Retired spellings

- None — every name and every line a run prints today stays.

## Definition of Done

- [ ] **Causal completeness** — both knobs, the group and the second read each have a producer and a consumer on an ordinary run.
- [ ] **Instruction only** — the merged text states what overlaps, what never does and what a reader may rely on.
- [ ] **Declared** — the two knobs and their prints stand in the release declarations.
- [ ] **Merged with no information lost** — each replaced sentence keeps what it held.
- [ ] **Behaviour pinned** — every case of delta 5 stands, and the evidence-kit fixture suite and the crate's tests are green.
- [ ] **Removals propagated** — none owed.
- [ ] **Gaps filed** — a finding outside this contract goes to the gap inbox.
- [ ] **Amendment deleted** — `ls evidence-kit/SPEC-*.md` no longer lists this file.
- [ ] **Entry moved** — `validate-pool-jobs` moved to Done in a stage before the drain stage.
