# SPEC amendment: test-stack

Pairs `stacked-head-verification`. A caller landing commits as a fast-forward-only train holds N heads stacked on its main branch, and each head's branch reruns the full suite after every landing ahead of it. This amendment adds one verification over the whole stack. A plan names the stack's heads, each against the commit below it, and a merge turns one piece of evidence per head into a stack verdict: the first failing head, and the green prefix the caller may fast-forward to. The runner stays the caller's, any CI. A head's evidence is the existing test-shard verdict, run over the head's `test-scope-plan` units against its anchor, so this amendment also teaches the split to record which stage its list is, and the shard merge to carry that into its verdict.

**The design envelope** is the orchestrator adopter's five answers and its base-verdict suggestion, relayed by the lead at this spec stage and accepted as the envelope, with the lead's three notes and its full-proof point:

- N is small and wall time, not CPU, is scarce. N is bounded generically, with no adopter number as a kit literal.
- The plan states both a parallel shape and a bisection, and the caller picks. Under bisection a red midpoint leaves the heads above it `unverified`, and the rounds reach the parallel shape's stack verdict.
- The input is one linear chain from a named base. A merge commit, a non-linear stack, a duplicate head and a base that is not an ancestor are refused.
- A head runs its scoped units against its parent, the full suite where the scope plan omits the scoped stage, sharded where the caller chooses. The scoping is sound only where the base passed in full, a precondition the caller holds and an optional base verdict proves. A base verdict that is not a full pass at exactly the base refuses at exit 3; without one the stack verdict carries `unproven`. Full must be provable from the documents the verdict binds to.
- The outcome is a per-head test-shard verdict. Heads above the first red are `unverified`, the verdict names the green prefix, and every result is bound to its head and plan digest. A later head repairing an earlier break is not needed. A missing head result fails, no wall time enters a contract, and the read caps are the test shards' 4 MiB.

**The adopter's read of the draft**, five directions the lead accepted and this amendment folds into the deltas named:

- A reused head's evidence matches both its head and its shard plan digest exactly, or it is not reused (delta 5).
- A path outside every member widens its head to the full suite, and the opt-out is explicit, `--scoped-unowned` on the stack merge. Either way the verdict lists the unowned paths (deltas 1 and 5).
- `land` never includes a `covered` head, under either shape (delta 5).
- A prior stack verdict whose `land` is exactly the new base is accepted as a base, recorded as `derived` and distinct from `proven`, carrying that verdict's digest, its own base status and a derivation depth back to the last `proven` base. The arm sets no depth limit, and whether a derived base is enough is the caller's policy (delta 4).
- Each chain refusal stays at exit 2, names the rule it broke, and stays distinct from exit 3 (delta 4).

**The lead's additions at build**, five directions folded into the deltas named:

- A changed path the scope plan did not record is unowned under the `no-member` rule, the stack plan recording each head's change against its parent and the scope plan recording its root where it is not the top, so a scope plan with nothing to run is a clean pass only over an empty change (deltas 1, 4, 5 and 8).
- `--expect <head>=<digest>` on the merge holds the reuse comparison arm-side, refusing a mismatch or a head with no matching evidence at exit 2 (delta 5).
- Unowned is a status, never an error: `unowned`, `incomplete` at exit 1, the head named for a `--full` run as `bisect` names a probe, `land` below it, and exit 3 for unreadable or malformed input alone (delta 5).
- A derived base carries a sticky `scoped`, true once any stack beneath it was judged under `--scoped-unowned` (delta 4).
- An opt-in path map for the scope plan, consumer-supplied, each use listed, a malformed map or a non-member at exit 3, a minor contract rise with no byte moved for a run at the top without one, every existing golden unmoved (delta 8).

**What the tree does today**, each bullet with the probe that settled it:

- No arm takes a stack of heads: `git grep -n -i -w -e stack -e stacked -- native/src/emit evidence-kit/SPEC.md` names only a chart's stacked bands and an unrelated phrase.
- A scope plan's scoped stage is an ordering and never a substitute, and a run passes only on its full stage (evidence-kit/SPEC.md §The test-scope plan). Its `inputs.base` is the merge base, which is the parent for `--base <parent> --head <head>` over a single-parent head (`git merge-base HEAD~1 HEAD` equals `git rev-parse HEAD~1`).
- A test-shard verdict binds its `head` and its plan digest and says nothing of whether its list was the full suite or a scoped one: its schema requires `contract`, `counts`, `failures`, `findings`, `head`, `plan`, `shards` and `verdict`, and the plan's `inputs` requires `list` and `shards` (`grep -o '"required": *\[[^]]*\]' docs/contracts/test-shard-verdict/v1/schema.json docs/contracts/test-shard-plan/v1/schema.json`).
- No shard schema closes an object (`grep -c additionalProperties docs/contracts/test-shard-*/v1/schema.json` gives 0 for each), so a key added to one is a minor rise under gate-sdk/SPEC.md §run-gates' verdict-contract rule, and a `1.0.0` reader ignores it.
- A scope plan's `no-member` path scopes no unit and omits nothing: only a trigger sets `omitted` (`grep -n 'NoMember\|omitted.insert' native/src/emit/test_scope_plan.rs`), so a head whose change is `no-member` paths alone gets an empty scoped stage, a pass with nothing run. The shipped contract does not widen it to the full stage, so the widening below is the stack's own rule. A path outside `--root` is recorded nowhere in the plan (§The test-scope plan, *A path outside `--root`, bar the toolchain files, is not read*).
- `native/src/since_base.rs` resolves a revision to a commit through `commit_of`, private, and refuses one naming none at exit 2; its `resolve` returns the merge base beside the named commit. The stack plan needs the named commit itself, so the helper is shared (delta 7). The split arm holds the 4 MiB cap and the 1 to 1024 bound of `--shards` as constants (`grep -n 'pub const' native/src/emit/test_shard_plan.rs`).
- The merge reads the plan's named keys only and ignores the rest, and reads no `inputs.stage` today (`grep -n 'inputs' native/src/emit/merge_test_shards.rs`), so a `1.0.0` plan reaches a `1.1.0` merge with no stage.

## What changes

### (1) The stage a shard plan declares {design-bearing} {user-facing: the adopter's per-head unit and the lead's full-proof point, in the design envelope above — a head's units are its scope plan's, full where the scope plan omits them, and full is read from the documents a verdict binds to, never taken on trust}

**Not yet applied**: §The test shards, the split's grammar and its plan, rewritten:

> **`--emit test-shard-plan --shards <n> [--scope <scope-plan>] [--full] (<list> | -)`** … Each of `--scope` and `--full` is taken at most once.
>
> **The stage** is what the caller declares its list to be, recorded in the plan as `inputs.stage` before any shard runs:
>
> | flags | `inputs.stage` |
> |---|---|
> | neither | `{"kind":"none"}` |
> | `--full` | `{"kind":"full"}`, the list is the full suite |
> | `--scope <scope-plan>` | `{"base":…,"head":…,"kind":"scoped","mapped":[…],"root":…,"scope":…,"unowned":[…]}`, the list is the scoped stage's units |
> | `--scope <scope-plan> --full` | `{"base":…,"head":…,"kind":"full","scope":…}`, the full suite, run where that scope plan scoped the head |
>
> `base` and `head` are the scope plan's `inputs.base` and `inputs.head`, and `scope` is the SHA-256 in lowercase hex of its bytes as read. `unowned` is the `path` of each of the scope plan's `unscoped` entries whose `reason` is `no-member`, in the plan's order, and `[]` where it has none: the changed paths the scoped list cannot have run. `root` is the scope plan's `inputs.root`, `.` where it has none, and `mapped` the `path` of each of its `mapped` entries, `[]` where it has none: with them a reader tells the changed paths the scope plan read from those it never read. The arm reads the scope plan under the list's 4 MiB cap and as §The test-scope plan's reader rules have a reader read: a contract major other than 1, a `base` or `head` that is not 40 or 64 lowercase hex digits, a first stage that is not the scoped stage, and an `unscoped` that is not an array of objects with a string `path` and a `reason` among the four are `input` errors at exit 3. So is `--scope` without `--full` where the scoped stage's `omitted` is non-empty: a trigger runs the full suite, and the caller declares it. A scoped stage with `unowned` is no fault here, since a scoped run is an ordering step outside a stack too; the stack merge is what judges it (delta 5).
>
> - **Why the split records the stage.** The plan digest is what every result and the verdict carry, so a stage recorded in the plan is bound to the run before any shard starts. A caller cannot read a scoped run as a full one afterwards without splitting again, and a reader proves a verdict full from the plan its digest names, never from a label beside it.
> - **Honest limit.** The arm holds the declaration, never the list. Whether a list declared `full` holds every test, or one declared `scoped` holds every test of the scoped packages, is the caller's, as the list's completeness always is.

§The test shards' plan table gains `stage` under `inputs`, and *The plan is a function of the unit set and `<n>` alone* becomes *of the unit set, `<n>` and the declared stage*.

### (2) The shard merge carries the stage {design-bearing} {user-facing: the lead's full-proof point, in the design envelope above — a verdict's fullness is read from its own document, bound to its head; and the verdict-contract rule's reader compatibility, a `1.0.x` plan read as it was written}

**Not yet applied**: §The test shards, the merge, gains:

> The merge reads the plan's `inputs.stage` strictly, one of the four shapes above, and refuses the set at exit 2 where a stage naming a `head` is not the results' shared `head`: a scope plan's head and the commit the shards ran are one commit, or the set has no single run to judge. A plan at contract `1.0.x` has no `inputs.stage` and is read as `{"kind":"none"}`, so a plan a `1.0.0` split wrote still merges; a plan at `1.1.0` or above with no stage is an `input` error at exit 3. The verdict carries the plan's `stage` unchanged, `none` for a `1.0.x` plan.

The verdict table gains `stage`, the plan's `inputs.stage`.

### (3) The test-scope plan inside a stack {design-bearing} {user-facing: the adopter's soundness statement, in the design envelope above — the scoping is sound only because the base passed in full and each head's parent is verified in the same stack}

**Not yet applied**: §The test-scope plan, *The scoped stage is an ordering and never a substitute*, rewritten:

> **The scoped stage is an ordering and never a substitute, except inside a stack.** A run passes only on its full stage. A caller runs the scoped stage first, to fail early, and records it as its own step; a scoped stage that passes proves nothing about the full one. Inside a stack verification (§The test stack) a head's scoped stage stands in for its full stage, on that section's premises, and only where the plan records no unowned path. The full stage carries no arguments, because the full suite is the caller's command.

The published schema at `docs/contracts/test-scope-plan/v1/schema.json` restates the rule in its `description`, and gains the exception in the same words. The rule moves no byte of the arm's output, since it is the caller's, never a field of the document; the path map of delta 8 is the scope plan's one contract change.

### (4) The stack plan {design-bearing} {user-facing: the adopter's answers 2 and 3 and its base-verdict suggestion, in the design envelope above — a linear chain from a named base, a merge commit, a non-linear stack, a duplicate head and a non-ancestor base refused; both shapes stated and the caller picking; an optional base verdict refused at exit 3 unless a full pass at exactly the base, and `unproven` without one; the adopter's read: a prior stack verdict whose `land` is exactly the base accepted as `derived`, carrying its digest, its base's status and a depth, and each chain refusal at exit 2 naming its rule}

**Not yet applied**: a new evidence-kit/SPEC.md section, §The test stack, after §The test shards, opening:

> **A test stack** is N commits stacked on a base as a fast-forward-only train, verified as one. Two arms bound it, as two bound a shard run. `--emit test-stack-plan` checks the chain and names each head's anchor, and `--merge-test-stack` judges one piece of evidence per verified head into a stack verdict. Each head's run is the caller's, a test-shard run over its `test-scope-plan` units (§The test shards, §The test-scope plan). The verdict names the first failing head and the **green prefix**, the heads the caller may fast-forward its base to.
>
> **`--emit test-stack-plan --base <rev> [--base-verdict <verdict>] <head>...`** is an `Arm::Emit` member (gate-sdk/SPEC.md §The non-gate arm), dispatched to `native/src/emit/test_stack_plan.rs`. The heads are given bottom first, from 1 to 1024 of them, the bound `--shards` takes. Each revision is resolved to the commit it names, as `--emit test-scope-plan`'s `--base` and `--head` are (gate-sdk/SPEC.md §The since-base corpus). `--base` is that commit itself, never a merge base, and has no knob to fall back on, the two ways it differs. A missing or repeated `--base`, a repeated `--base-verdict`, an unknown flag, no head, more than 1024, and a revision naming no commit refuse at exit 2, as does a directory outside a repository. The arm reads no knob.
>
> **The chain is checked before anything is planned**, and each break refuses at exit 2, naming the head and the rule it broke:
>
> - `duplicate`: a head named twice;
> - `parentage`: a head with no parent or more than one, a root or a merge commit;
> - `off-base`: a first head whose parent is not the base, which covers a base that is not an ancestor and one with commits between it and the first head;
> - `gap`: a later head whose parent is not the head before it.
>
> A chain break is a fault of the argument vector, never of a document, so it is exit 2 and the base verdict's faults below are exit 3.
>
> **The base verdict** is optional. Given one, the arm reads it under the 4 MiB cap and holds it at exit 3, as an `input` error, to one of two documents, told apart by the `stage` and `land` keys; a document carrying both or neither is an `input` error:
>
> - A **test-shard verdict** of major 1 whose `verdict` is `pass`, whose `head` is the base commit and whose `stage.kind` is `full`. A scoped verdict, or one whose plan declared no stage, is refused, since its plan never claimed the full suite. It proves the base.
> - A **test-stack verdict** of major 1 whose `land` is exactly the base commit and whose own `base.status` is `proven` or `derived`. A `land` that is `null` or another commit is refused, and so is a verdict over an `unproven` base, which names no full run beneath it. Its `verdict` may be any, since `land` is a head that passed whatever lies above it. It derives the base.
>
> **The plan** is one object on stdout, keys sorted and no insignificant whitespace, ending in a newline, at contract `1.0.0`:
>
> | key | value |
> |---|---|
> | `contract` | the document's version |
> | `base` | `commit`, the base's full object name, and `status`, one of three. `proven`, with the companions `verdict`, the SHA-256 in lowercase hex of the base verdict's bytes, and `plan`, its `plan` digest. `derived`, with `verdict`, the SHA-256 of the prior stack verdict's bytes, `from`, that verdict's own `base.status`, `depth`, an integer of 1 or more: 1 where `from` is `proven`, else the prior verdict's `base.depth` plus 1, so it counts the stacks back to the last `proven` base, and `scoped`, a boolean: true where the prior verdict's `unowned` is `scoped` or its `base.scoped` is true, so it is false from a `proven` base on and, once true, true in every base derived after it. `unproven`, with none of them |
> | `heads` | one `{"head":…,"parent":…,"paths":[…]}` per head, bottom first, `paths` the paths the head changes against its parent in byte order, read as gate-sdk/SPEC.md §The since-base corpus reads a change, so a rename is both its paths |
> | `bisect` | the first bisection probe, `{"anchor":…,"head":…}` (below) |
>
> **The two shapes.** The **parallel** shape verifies every head against its `parent`, in one round. The **bisection** verifies `bisect`, then each `bisect` the merge's verdict names, one round at a time, until the verdict names none. The caller picks; the plan holds both, and the merge judges either.
>
> **The precondition.** A head's scoped run stands for its full suite only where its anchor passes the full suite. The base's is the caller's to hold, and the plan records whether a base verdict proved it or a prior stack derived it. Every anchor above the base is a head the stack itself verifies. The arm sets no limit on `depth`, and whether a `derived` base is enough, or a `proven` one is owed again, is the caller's policy, applied by reading `base.status`, `base.depth` and `base.scoped` from the plan or the verdict.
>
> - **Why the chain is refused, never repaired.** A head off the chain, a merge, or a gap below the first head is a commit no stack evidence verifies, and the caller would land it.
> - **Why a base verdict and not a statement.** A stated precondition is believed. A verdict is a full run at that commit, whose fullness its own plan records.
> - **Why a derived base carries a depth.** Each derivation rests on scoped runs whose mapping has the limits below, and they compound. A caller that wants a full run every so many stacks reads `depth` against its own number. The arm holds none, since the interval is a trade the caller prices.
> - **Why the opt-out is sticky.** A stack judged under `--scoped-unowned` may have landed a change no run tested, and every base derived above it rests on that landing. A caller whose policy refuses the opt-out reads one flag on its base, never the chain of verdicts beneath it.
> - **Why a derived base needs `land` and no more.** `land` is never above a `covered` head (the judgment, below), so every head to it passed its own verification, and the chain of those down to a `proven` base is the one `depth` counts.
> - **Why 1024.** The plan's size and its argument vector need a bound its writers are held to, and the shard bound is the one this family already states.
>
> **The exits** are the `Arm::Emit` family's, as §The test-scope plan's: 0 a plan; 2 a refusal, the argument vector or a chain break above; 3 an `input` fault, a base verdict that cannot be read or breaks a rule above, or a `tool` fault, a failed git read or a changed path that is not UTF-8, as the scope plan's is. A plan whose bytes would pass the 4 MiB cap its readers hold is an `input` fault too, never a plan the merge refuses to read. At exit 2 or 3 the arm prints the error document.

### (5) The stack merge {design-bearing} {user-facing: the adopter's answers 2 and 5, in the design envelope above, with the lead's bisection note — a per-head test-shard verdict, heads above the first red `unverified`, the green prefix named, every result bound to its head and plan digest, a missing head result failing, no later-head repair; the bisection rounds reach the parallel shape's verdict; the adopter's read: evidence reused only on an exact head and shard plan digest, a pass over an unowned path refused unless `--scoped-unowned`, and `land` never at or past a `covered` head under either shape}

**Not yet applied**: §The test stack continues:

> **`--merge-test-stack [--scoped-unowned] [--expect <head>=<digest>]... <stack-plan> <evidence>...`** judges a stack plan and at least one piece of evidence, dispatched to `native/src/emit/merge_test_stack.rs`. Its options open the argument vector: `--scoped-unowned` at most once, and `--expect` once per head it names. It needs no repository and reads no knob. Any other operand beginning with a dash, a repeated `--scoped-unowned`, no plan and no evidence refuse at exit 2. It reads every file first, under the 4 MiB cap, then refuses the set, then judges, as §The test shards' merge does.
>
> **Evidence** is a **verification** of one head against an **anchor**, the base or a head below it, with an outcome. It is one of two documents:
>
> - A test-shard verdict whose `stage` names a `head`: the head is that, the anchor `stage.base`, and the outcome its `verdict`. A verdict whose stage is `none`, or `full` with no head, or that has no `stage`, as a `1.0.x` verdict has none, is an `input` error at exit 3: a head's evidence names the anchor it was scoped against.
> - A test-scope plan whose scoped stage is empty and not omitted: a head whose change maps to no member, with nothing to run. The head is its `inputs.head`, the anchor its `inputs.base`, and the outcome `pass`. A scope plan with a unit or a trigger is an `input` error at exit 3.
>
> The two are told apart by the `verdict` and `stages` keys, and a document carrying both or neither is an `input` error. The stack plan is read strictly and its chain and `bisect` re-derived, any break an `input` error. The set is refused at exit 2 where an evidence's head is not a stack head, or its anchor is neither the base nor a head below it. A head may carry several verifications.
>
> **A head that changed an unowned path runs the full suite.** A path outside every member scopes no unit (§The test-scope plan), so a scoped run of it ran nothing that tests the path, and a scope plan with nothing to run for it is a pass of nothing. A path the scope plan never read is unowned under the same rule, and the merge reads the change from the stack plan, which records every path each head changes, never from the scope plan's word. A verification's **span** is the heads above its anchor up to its head. Its unowned paths are the `stage.unowned` of a shard verdict's scoped stage, or the `no-member` entries of a scope plan's `unscoped`, and every path a span head changes that lies outside the verification's root and is not among its mapped paths: a shard verdict's `stage.root` and `stage.mapped`, a scope plan's `inputs.root`, `.` where absent, and its `mapped` paths. A `full` stage has none, having run everything. A scope plan with nothing to run is therefore a clean pass only over an empty change, since every path a change holds maps to a member, which runs a unit, or is a trigger, which omits the stage, or is unowned. A **passing** verification with an unowned path is **unowned**: a pass of what it ran that lands nothing (the judgment), its head's status `unowned` and the head named in the verdict's `full`, the `--full` run that would verify it. A failing one is judged as any red is, since it fails the head whatever it left out. Under `--scoped-unowned` a passing verification with unowned paths is a pass, and the verdict states the policy and lists the paths either way.
>
> **Evidence is reused only as the document it was.** A caller that carries a head's evidence from one merge to the next, the bisection rounds' and the next stack's, reuses it only where both its head and its shard plan digest are exactly the ones the caller's current plan for that head names: the commit in full, and the digest the shard plan it would now split hashes to. A different head or a different digest is no reuse but another verification, run again. The merge never matches on the head alone. It keys a verification by its head, its anchor and its document's digest, so two verifications of one head under different shard plans are two entries, each listed with its `plan`, and a failing one still fails; the same bytes named twice are one.
>
> **`--expect <head>=<digest>`** names the plan the caller means one head's evidence to carry, so the merge holds the reuse comparison itself. `<head>` is a full object name of 40 or 64 lowercase hex digits and `<digest>` 64 of them. A value of another shape, a head two `--expect` name, and a head that is no stack head refuse at exit 2. A verification's **plan digest** is a test-shard verdict's `plan`, and a scope plan's own digest, the plan that head ran. The set is refused at exit 2, naming the head, where an expected head has a verification whose plan digest is not `<digest>`, or has none whose is. A head no `--expect` names is judged on whatever verifies it, and a caller that names none makes the comparison itself on `heads[].evidence[].plan`.
>
> **The judgment.** Number the base 0 and the heads 1 to N bottom first.
>
> 1. **The green prefix** is heads 1 to *g*. *g* starts at 0, and while a passing verification of a head above *g* has its anchor at or below *g*, *g* rises to the highest such head. *g* then falls to one below the lowest head any failing verification names.
> 2. **The first failing head** is head *g*+1, where a failing verification of it has its anchor at or below *g*.
> 3. **Each head's status:** at or below *g*, `pass` where a passing verification that is not unowned names it, else `unowned` where an unowned one does, else `covered`. The first failing head is `fail`, and every head above it `unverified`. Where none is first failing, a head above *g* is `missing` where no verification names it, else `unverified`.
> 4. **The landing head** is head *ℓ*, the highest head at or below *g* with no `covered` or `unowned` head at or below it: *g* where there is none, else one below the lowest. A `covered` head was never verified itself, an `unowned` one was verified short of its change, and a fast-forward to either, or past it, lands a commit no run fully saw. *ℓ* is never above the first failing head, which is above *g*.
> 5. **The verdict** is `pass` where *ℓ* is N, `fail` where a first failing head exists, and `incomplete` otherwise.
> 6. **The next probe** is owed on `incomplete`, and on `fail` where a head is `covered`. Let *r* be the first failing head, else N+1, and *m* the midpoint of *g* and *r*, rounded down. Where *m* is above *g* the probe is head *m* anchored at head *g* (the base where *g* is 0). Otherwise it is the lowest `covered` head, anchored at the head below it (the base where that is 1), and where none is `covered` no probe is owed.
> 7. **The full runs owed** are one per `unowned` head, the head anchored at the head below it (the base for head 1): its `--full` run, whose pass verifies it and lets *ℓ* rise past it.
>
> **The verdict document** is one object on stdout, keys sorted and no insignificant whitespace, ending in a newline, at contract `1.0.0`, on exit 0 or 1:
>
> | key | value |
> |---|---|
> | `contract` | the document's version |
> | `verdict` | `pass`, `fail` or `incomplete` |
> | `plan` | the stack plan's digest, the SHA-256 in lowercase hex of its bytes |
> | `base` | the stack plan's `base`, unchanged |
> | `land` | head *ℓ*'s commit, the one the caller fast-forwards to and never a `covered` or `unowned` head, or `null` where *ℓ* is 0 |
> | `first` | the first failing head's commit, or `null` |
> | `bisect` | the next probe, `{"anchor":…,"head":…}`, where one is owed (judgment 6); `null` otherwise |
> | `full` | the full runs owed (judgment 7), one `{"anchor":…,"head":…}` per `unowned` head, bottom first; `[]` where none is |
> | `unowned` | `full` or `scoped`: the policy the merge ran under, `scoped` only where `--scoped-unowned` was given |
> | `heads` | one object per stack head, bottom first: `head`, `status`, and `evidence`, one `{"anchor":…,"digest":…,"kind":…,"outcome":…,"unowned":[…]}` per verification of it, in `digest` order, plus `plan`, the shard plan digest, for a test-shard verdict. `digest` is the SHA-256 of the evidence's bytes, `kind` is the stage's, `scoped` for a scope plan, and `unowned` the verification's unowned paths, `[]` where it has none |
> | `findings` | one string per head neither `pass` nor `covered`, naming it and its status, bottom first, each also printed to stderr |
>
> The keys, their types, the value sets and the orders are the contract; a finding's text is not.
>
> **It is an `Arm::Run`.** Exit 0 means `pass`. Exit 1 means `fail` or `incomplete`: a head no result verifies, or one verified short of its change, fails the stack as surely as a red one. Exit 2 means a refusal, the argument vector or a set refused above, an `--expect` among them. Exit 3 means a document could not be read or is malformed, and nothing else. At exit 2 or 3 the arm prints the error document.
>
> - **Why heads above the first failure are `unverified`.** A head's verification stands on its anchor, and above a red head every anchor at or below it is red or unknown.
> - **Why a failing verification is never outweighed.** A rerun that passes beside a failure is two answers for one head; the merge keeps the red one, and a caller that judged the failure flaky drops it from the set.
> - **Why `incomplete` is its own value.** A bisection round in flight, a lost result and a pass over an unowned path are all short of a verdict, and none is a red head the caller should go looking for. All exit 1, so none lands.
> - **Why `unowned` is a status and not a refusal.** A pass over an unowned path is a sound run of what it reached. Refusing it would discard that run and every verification above that rests on it, where as a status the heads above keep theirs, and the one `--full` run `full` names lands them all. A malformed document is a fault of the input; an unowned path is a fact of the change, judged as one.
> - **Why `land` stops before a `covered` or `unowned` head.** A bisection probe at head *m* runs the span's change from its anchor and says nothing of the commits between, and an unowned head's run left out part of its own change. A verdict that lets the caller land either lands a commit no run fully saw. The safety is the verdict's, whichever shape the caller picked: a stack read at any round names a `land` of heads each verified itself, and a `covered` or `unowned` head stays in `heads` as information, with the run that would verify it in `bisect` or `full`.
> - **Why the two shapes reach one verdict.** Under the premise that a break persists, every head above a red head is red. The green heads are then a prefix, the parallel shape finds its end by verifying each head against its parent, and each bisection round halves the span between *g* and *r* until *r* is *g*+1. The bisection then verifies each `covered` head against its parent, which are independent and may run in one round, so its last round is the parallel shape's. Both name one `land` and one `first`, with every head at or below `land` `pass` and every head above `first` `unverified`. A caller reaches the first failing head in at most as many bisection rounds as the base-2 logarithm of N+1, rounded up, and the heads it may land after those, plus the one round that verifies the `covered` ones.
> - **Honest limit.** Where a later head repairs a break below it, the premise fails, and a bisection probe above the repair can raise *g* past the red head, marking it `covered`. `land` stops below it, and the probe `bisect` names verifies it against its parent, which, where the head is red, fails it and drops *g* below it. The parallel shape verifies every head against its parent and never raises past one.
> - **Honest limit.** A head's scoped run stands for its full suite only as far as §The test-scope plan's mapping holds. A file a member's tests read from under another member's directory scopes that member and not the reader, and the merge cannot see it; the caller states the reader in a path map, or declares the head's run `--full`. A path under no member, or outside `--root`, is not in this limit: it is `unowned` unless a map names it.
> - **Honest limit.** A span unions its heads' paths, never their net change, so a path one head changes and a later head in the span restores counts as unowned, though the span leaves it as it was. The count errs toward a `--full` run.
> - **Honest limit.** A toolchain file outside `--root` is a trigger the scope plan reads, which omits the scoped stage and so makes the head's run `full`. It reaches a scoped verification only as a path a span changes and restores, which the union above counts as unowned.
> - **Honest limit.** A base `unproven` leaves the precondition to the caller; the verdict carries the status, and whether to land on it is the caller's policy. A `derived` base rests on every stack back to its `proven` one, and the verdict's `base.depth` is the count a caller bounds, or resets with a full run at the base.

### (6) The published contracts {design-bearing} {user-facing: the adopter's answer 5 and its 4 MiB caps, in the design envelope above — versioned contracts with malformed sets, each side parsing strictly}

**Not yet applied**: §The test shards' contracts, and a closing paragraph of §The test stack:

> **The shard contracts** move to `1.1.0`, one key added to each. `docs/contracts/test-shard-plan/v1/` gains `inputs.stage` in `schema.json`, held to its four shapes; `plan.json` and `error.json` are re-rendered at `1.1.0` with the stage `none`; `scoped.json` is `list.jsonl` split at three shards with `--scope` over `docs/contracts/test-scope-plan/v1/plan.json`, its `unowned` and `mapped` empty and its `root` `.`, since that plan holds no unowned path, no map and no root; and `full.json` the same list split with `--full`. Each existing `malformed/` plan is re-rendered at `1.1.0` with the stage `none`, so it still breaks its one rule and not the added `required` key. `malformed/` gains `stage-kind.json`, a kind outside the three, `scoped-without-scope.json`, a scoped stage with no `scope` digest, and `scoped-without-unowned.json`, a scoped stage with no `unowned`. A plan with an unowned path has no golden, since no scope plan golden holds one; the arm's unit test builds it. `docs/contracts/test-shard-verdict/v1/` gains `stage` in `schema.json`, and its goldens are re-rendered at `1.1.0`; `full.json` is a pass verdict over `full.json`'s plan. `docs/contracts/test-shard-result/v1/` stays at `1.0.0`, its shape unmoved; `result.json`'s `plan` follows `plan.json`'s digest.
>
> **The stack contracts** sit beside them on the same conventions, each served at its `/contracts/<name>/v1/`. Their goldens are rendered from one fixed four-head stack:
>
> - `docs/contracts/test-stack-plan/v1/`:
>   - `schema.json`, holding each `status`'s companions to its own: `proven` to `verdict` and `plan`, `derived` to `verdict`, `from`, `depth` and `scoped`, `unproven` to none.
>   - `plan.json`, with a base proven by the shard verdict contract's `full.json`, `unproven.json`, and `derived.json`, over two heads above the stack verdict contract's `pass.json`'s `land`, with that verdict as the base verdict.
>   - `error.json`, the error document for a head whose parent is not the head before it, at exit 2.
>   - `malformed/`: `contract-major.json`; `chain-break.json`, a parent that is not the head before it; `proven-without-verdict.json`; `derived-without-depth.json`; `derived-without-scoped.json`; `derived-from-unproven.json`, a `from` outside `proven` and `derived`; `bisect-off-midpoint.json`.
> - `docs/contracts/test-stack-verdict/v1/`:
>   - `schema.json`.
>   - `pass.json`, a parallel stack every head of which passes, one by a scope plan over an empty change, the one change a scope plan with nothing to run passes cleanly.
>   - `fail.json`, a parallel stack whose second head fails: the first head lands, and the two above are `unverified`.
>   - `bisect.json`, an `incomplete` bisection over an `unproven` base after one passing probe: the head below it is `covered`, `land` is `null` and `bisect` names the next probe.
>   - `unowned.json`, an `incomplete` parallel stack whose second head passes a scoped run over a root its change reaches past: the first head lands, the second is `unowned` and named in `full` against the first, and the heads above it `pass`.
>   - `error.json`, for an evidence naming a head outside the stack, at exit 2.
>   - `malformed/`: `contract-major.json`; `pass-with-first.json`; `land-above-first.json`; `land-over-covered.json`, a `land` at or above a `covered` head; `land-over-unowned.json`, the same over an `unowned` head; `unowned-without-full.json`, an `unowned` head `full` does not name.
>
> A unit test in each arm's module byte-compares each golden it renders against the renderer, and holds each schema's property names and `required` sets equal to the fields its writer writes. A sibling test checks the goldens and every malformed document against the rules each schema states and the ones it cannot: the chain, the bisection midpoint, and `land`, `first` and the statuses against the judgment. Each malformed file breaks exactly its named rule, and the goldens break none. These are fixtures a test holds, never a regenerated projection, and a byte change to a golden lands with its version.

### (7) Registration, rosters and the arms' tests {mechanical} {user-facing: the arms deltas 4 and 5 mint, in the design envelope above}

**Not yet applied**:

- The arm-table rows `--emit-test-stack-plan` (`Arm::Emit`, `Grammar::Parsed`) and `--merge-test-stack` (`Arm::Run`) in `native/src/emit/mod.rs`, neither declaring a knob, each with a `spec:` binding to evidence-kit/SPEC.md §The test stack. `test_stack_plan.rs` holds the chain rule and the first probe, and `merge_test_stack.rs` reads them from there. The shard modules' `CONTRACT` rises to `1.1.0`, and `test_shard_plan.rs`' `USAGE` gains the two flags. `native/src/since_base.rs`' `commit_of` becomes crate-visible, and `test_stack_plan.rs` resolves `--base` and each head through it, so a revision naming no commit refuses with the wording and the exit the since-base readers already give. `merge_test_stack.rs` takes `--scoped-unowned` and the integral reader for `depth` from `merge_test_shards.rs`, where `shard-merge-plan-strictness` lands it, so that debt builds first.
- gate-sdk/SPEC.md §The non-gate arm: the roster of arms printing their document where they judged gains `--emit test-stack-plan` and `--merge-test-stack` (evidence-kit/SPEC.md §The test stack), its closing clause naming the three plans as the `Arm::Emit` among them; the roster of members forced out of `--emit-` gains `--merge-test-stack`, which returns 1 for a verdict of `fail` or `incomplete`, 2 for a refusal and 3 for an unreadable input.
- `native/src/runner.rs`' help gains `--merge-test-stack [--scoped-unowned] [--expect <head>=<digest>]... <plan> <evidence>...` in its usage block and a paragraph beside `--merge-test-shards`', with the exits above. The two `--emit` arms print their own `USAGE`, as `--emit test-shard-plan` does, and the help names neither.
- evidence-kit/README.md's tools sentence gains `--emit test-stack-plan` and `--merge-test-stack`: a stack of commits checked as one linear chain and planned, and one verification per head judged into the first failing head and the prefix that may land.
- evidence-kit/SPEC.md §Producers and consumers gains a **The test stack** bullet, and its test-shards bullet the stage.
- Each module's `#[cfg(test)]` block holds the argument grammar at 2, each chain break at 2 naming its rule, each base-verdict and document rule at 3 (a stack verdict as base whose `land` is another commit, `null`, or over an `unproven` base, and its `depth` from a `proven` and from a `derived` prior), the shard merge's head refusal at 2, a `1.0.x` plan merging as stage `none` and a `1.1.0` plan with no stage at 3, each status and verdict of the judgment, and the two shapes reaching one `land` and `first` over a stack whose break persists. They also hold: `land` stopping below a `covered` head under a bisection probe over a clean stack, with the next probe naming that head against its parent; a repaired break, where the bisection's `covered` red head is never landed; a passing verification with an unowned path judged `unowned`, its verdict `incomplete` at exit 1 with `land` below it and `full` naming it, then `pass` once its `--full` run joins the set, and a pass under `--scoped-unowned` with its paths listed, a failing one judged either way; each `--expect` refusal at 2 naming its head, a mismatched digest and an expected head with no matching evidence among them; `base.scoped` false from a `proven` prior, true from a prior judged under `--scoped-unowned`, and true from a `derived` prior carrying it whatever the prior's own policy; each path-map rule at 3, a map naming a non-member among them, a mapped path under no member, under another member and outside `--root` each scoping its members and listed in `mapped`, and a run at the top without a map byte-identical to the goldens at `1.0.0`; `inputs.root` written exactly where `--root` is below the top, and copied into a scoped stage's `root` with `mapped`; a head's `paths` against its parent, a rename both its paths; a span's path outside its root and unmapped judged unowned, a mapped one not, and a path changed and restored inside a span counted unowned; a scope plan with nothing to run a clean pass over an empty change and `unowned` over any other; evidence reuse, where one head's verification under a different shard plan digest is a second entry and a verification naming a head by any other commit is refused at 2, and the same bytes named twice are one; and the goldens and rules tests of delta 6.

### (8) The scope plan's root and path map {design-bearing} {user-facing: the lead's opt-in path map and its ruling on the root, relayed at build — the map off by default, consumer-supplied, every mapped path listed with its mapping, a malformed map or one naming a non-member refused at exit 3; the root recorded where it is not the top; a minor contract rise with the output of a run at the top without a map unmoved}

**Not yet applied**: §The test-scope plan's grammar becomes `--emit test-scope-plan [--base <ref>] [--head <rev>] [--root <dir>] [--map <file>] (<metadata> | -)`, `--map` taken at most once, and the section gains, after the changed-path classes:

> **The path map** is the caller's statement that a member's tests read a path its own directory does not hold: a fixture under no member, or a file a member includes from beyond its directory. It is off unless `--map <file>` names one. The map is one JSON object, each key a path relative to the repository's top and each value an array of member names. A key names the path it spells and every path under it at a component boundary, as a member's directory does. Each rule the map breaks is an `input` error at exit 3 naming the rule: a document that is not one object, a key that is empty, absolute, ends in `/` or holds a `.` or `..` component, a value that is not a non-empty array of distinct strings, and a name that is no member's `name` in the fed document.
>
> **A mapped path** is a changed path some key names, wherever it lies, outside `--root` among them. Its class above stands, so a trigger stays a trigger, and every member its keys name is a changed package beside any member its directory names. A mapped path is never `no-member`, and one outside `--root` is read where an unmapped one is not. A member the map alone names is a `changed` unit, so a `changed` unit's `path` is the first changed path under the member or mapped to it.
>
> **The keys a run adds.** Where `--root` names a directory other than the top, the plan carries `inputs.root`, the root as the arm read it, with no `./` and no trailing `/`. Where a map is given, it carries `inputs.map`, the SHA-256 in lowercase hex of the map's bytes as read, and `mapped`, one `{"members":[…],"path":…}` per mapped path in path byte order, `members` every name its keys give, sorted. A plan carrying any of them is at contract `1.1.0`. A run at the top without a map carries none and stays at `1.0.0`, byte for byte the plan the arm printed before either existed.
>
> - **Why the root is recorded.** A plan reads no path outside its root, and a reader holding the plan to a change it read itself, as the stack merge does (§The test stack), tells the paths the plan never read only by knowing where the root was. At the top every path is read, so there is nothing to record.
> - **Why an operand and not a knob.** The map moves what the plan scopes. As an operand it sits in the argument vector the caller logs, with `inputs.map` binding the plan to its bytes, where a knob would scope from an environment no reader of the plan sees.
> - **Why every mapped path is listed.** A reader holding a plan to its change sees which paths the caller's statement moved into scope, and which members it moved them to, without the map in hand.
> - **Honest limit.** The map is believed. A key naming a path no listed member's tests read runs those tests for nothing, and a reader the map leaves out stays the limit above.

The honest limit *A file a member reads from outside its own directory* gains: a caller that knows the reader states it in a map. `native/src/emit/test_scope_plan.rs`' `USAGE` gains the flag, and the module's `CONTRACT` stays the `1.0.0` a run at the top without a map writes, beside the `1.1.0` a run adding a key writes. `docs/contracts/test-scope-plan/v1/schema.json` gains `inputs.root`, `inputs.map` and `mapped`, none required, `mapped` present exactly where `inputs.map` is; `root.json`, the golden workspace placed under a root below the top, with a changed path outside it; `path-map.json`, a map over the golden workspace naming a fixture directory under no member for two members and a file outside the workspace's directories for one; `mapped.json`, the golden workspace's plan under that map with a changed path under each key; and `malformed/mapped-without-map.json`. The existing goldens move in no byte.

## Producers and consumers

- **The path map.**
  - Producer: the caller, a file it keeps beside its workspace.
  - Consumer: `--emit test-scope-plan`, which reads it under `--map` and lists each use in `mapped` (delta 8). The plan's `mapped` is read by `--emit test-shard-plan` into a scoped stage's `mapped` and by `--merge-test-stack` from a scope plan given as evidence; `inputs.map` by the caller, which holds the plan to the map it fed.
- **The declared stage** (`inputs.stage`, then the verdict's `stage`).
  - Producer: `--emit test-shard-plan`, from its flags and the scope plan it reads (delta 1).
  - Consumers: `--merge-test-shards`, which checks `head` against the results and copies the stage, reading an absent one on a `1.0.x` plan as `none` (delta 2); `--emit test-stack-plan`, which reads `kind` from a base verdict; `--merge-test-stack`, which reads `head` and `base` as a verification's head and anchor, `kind` into its evidence, and `unowned`, `root` and `mapped` into the unowned paths and the listing (delta 5). `scope` is read by the caller, which holds the plan to the scope plan it fed, as it does `inputs.metadata`.
- **The stack plan.**
  - Producer: `--emit test-stack-plan`, run by the caller's train step before any head runs.
  - Deployed: the orchestrator adopter's train *(inferred: its configuration is out of tree and was relayed by the lead)*.
  - Consumers: the caller, which reads `heads` and their `parent` for the parallel shape or `bisect` for the bisection's first round, and runs `test-scope-plan --base <anchor> --head <head>` per verification; `--merge-test-stack`, which re-derives the chain and `bisect`, copies `base`, reads `heads` as the stack and each head's `paths` into the unowned paths of the spans holding it. `base.verdict` and `base.plan` are read by the caller auditing a `proven` base, and `base.status`, `base.from`, `base.depth` and `base.scoped` by the caller applying its policy to a `derived` one. `--emit test-stack-plan` itself reads a prior stack verdict's `land`, `unowned`, `base.status`, `base.depth` and `base.scoped` (delta 4).
- **The scope plan's root** (`inputs.root`). Producer: `--emit test-scope-plan` under a `--root` below the top (delta 8). Consumers: `--emit test-shard-plan`, which copies it into a scoped stage's `root`, `.` where absent (delta 1); `--merge-test-stack`, which reads it from a scope plan given as evidence (delta 5).
- **The evidence.** Producers: `--merge-test-shards` per head, and `--emit test-scope-plan` for a head with nothing to run. Consumer: `--merge-test-stack`, which reads a verdict's `stage`, `head` and `verdict`, its `plan` into the head's evidence, and a scope plan's `inputs` and scoped stage.
- **The stack verdict.** Producer: `--merge-test-stack`. Consumers: the caller's train step, which reads the exit status and `verdict`, fast-forwards the base to `land`, runs `bisect` as its next round under the bisection, and reports `first`, `heads` and `findings`; the next stack's plan arm, which reads it as a base verdict; and the caller's policy over `base.status`, `base.depth` and `unowned`. In tree, the module's unit tests read every key.
- **The error documents.** Producer: either stack arm at exit 2 or 3. Consumer: the caller, which reads the status and then `error`. A refused merge never passes.
- **The published contracts.** Producer: the commit that changes a renderer or a reader, landing the goldens with it. Consumers: the modules' golden and rules tests (deltas 6 and 7), and outside callers through the site.
- **Point 2, roster-holding readers.** Both arms land in the arm table, whose unit test resolves each row to a file with a test module, and in the no-subcommand roster and the `no_such_arm` family derived from it. They land in gate-sdk/SPEC.md §The non-gate arm's two rosters, in `native/src/runner.rs`' help, in evidence-kit/README.md's tools sentence and in evidence-kit/SPEC.md §Producers and consumers. Roster probe: `git grep -n -l -e 'test-shard-plan' -e 'merge-test-shards' -- ':!docs/posts' ':!docs/contracts'` over the tracked tree, which names every surface listing a test-shard arm.
- **Point 5, narrowing.** None. §The test-scope plan's rule is widened inside a stack and unchanged outside it, and the shard arms gain a key and a refusal no `1.0.0` set reaches, since a plan split with no flag declares `none`, which names no head, and a `1.0.x` plan reads as `none`. The `unowned` status narrows what a stack lands, and no shipped stack exists to narrow. A scope plan's `inputs.root` and `mapped` are minor keys a `1.0.0` reader ignores, written only by a run that uses `--root` below the top or `--map`.
- **Point 6, every member.** None. No arm obliges a corpus.

## Existing sections updated

Roster probe: `git grep -n -l -e 'test-shard-plan' -e 'merge-test-shards' -- ':!docs/posts' ':!docs/contracts'` over the tracked tree.

- evidence-kit/SPEC.md §The test-scope plan, the scoped stage's rule (delta 3).
- evidence-kit/SPEC.md §The test shards: the split's grammar, the plan table and its function rule (delta 1), the merge's refusals and verdict table (delta 2), the published contracts (delta 6).
- evidence-kit/SPEC.md §The test stack, new (deltas 4, 5 and 6).
- evidence-kit/SPEC.md §Producers and consumers (delta 7).
- evidence-kit/README.md, the tools sentence (delta 7).
- gate-sdk/SPEC.md §The non-gate arm, its two arm rosters (delta 7).
- evidence-kit/SPEC.md §The test-scope plan, the path map, its plan keys and its published contract (delta 8).
- `native/src/emit/test_scope_plan.rs` and `docs/contracts/test-scope-plan/v1/` (delta 8).
- `native/src/emit/test_shard_plan.rs` and `native/src/emit/merge_test_shards.rs` (deltas 1, 2 and 7).
- `native/src/emit/test_stack_plan.rs` and `native/src/emit/merge_test_stack.rs`, new, with their rows in `native/src/emit/mod.rs` (deltas 4, 5 and 7).
- `native/src/runner.rs`, the help (delta 7).
- `docs/contracts/test-scope-plan/v1/schema.json`, the `description`'s restatement of the scoped-stage rule (delta 3).
- `native/src/since_base.rs`, `commit_of` crate-visible (delta 7).
- `docs/contracts/test-shard-plan/v1/`, `docs/contracts/test-shard-verdict/v1/` and `docs/contracts/test-shard-result/v1/result.json` (delta 6).
- `docs/contracts/test-stack-plan/v1/` and `docs/contracts/test-stack-verdict/v1/`, new (delta 6).
- `docs/gate-sdk/SPEC.md`, `docs/evidence-kit/SPEC.md` and `docs/evidence-kit/README.md`, the generated mirrors (all deltas).

## Retired spellings

- None — the change adds two arms, five flags, a key to each shard contract, three keys to the scope plan's and two contracts, and retires no name.

## Definition of Done

- [ ] **Causal completeness** — every point of canon-kit/SPEC.md §The causal-completeness check holds for each new state, event, interface and obligation.
- [ ] **Instruction surfaces: instruction only** — the README line and the help carry the arms' shape, never their grounds.
- [ ] **Merged with no information lost** — each addition re-phrases the canonical-spec text it refines rather than appending to it; the merged spec reads as one document a reader who never saw the amendment can use alone.
- [ ] **Amendment deleted** — this file removed on merge; none remain for the component (`ls evidence-kit/SPEC-*.md`).
- [ ] **Removals propagated** — `## Retired spellings` holds.
- [ ] **Deployed and run** — one live run on this repo, in a scratch clone: a base verdict from a `--full` shard run of `native`'s library tests at the base, and a stack of three linear commits above it: one touching `native/src`, one empty, and one touching a path outside `native`. Each head gets its `test-scope-plan --root native` against its parent, the first a `--scope` shard run and the other two their scope plans as evidence. `--merge-test-stack` over the plan and the three exits 1, `incomplete`, with `land` the middle head and the top head `unowned`, named in `full` against the middle one; under `--scoped-unowned` it exits 0 with `land` the top head. With the top head's `--scope --full` shard run added, the strict merge exits 0 with `land` the top head; with the top head's evidence withheld it exits 1, naming that head `missing`; and with an `--expect` naming the first head under another digest it exits 2, naming the head. `--emit test-stack-plan` over the chain with its middle head dropped exits 2, naming the `gap` rule. A second plan with the top head as `--base`, over a new commit above it, records the base `derived` at depth 1 from `proven`: `scoped` false with the strict passing verdict as `--base-verdict`, and true with the `--scoped-unowned` one.
- [ ] **Entry moved** — `stacked-head-verification` moves to Done before the drain stage, in the commit that lands the merge.
- [ ] **Gaps filed** — cross-component gaps discovered during the work filed as debt tasks (a build-time causal gap is resolved that session, not deferred).
