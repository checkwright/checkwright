# SPEC amendment: test-stack

Pairs `stacked-head-verification`. A caller landing commits as a fast-forward-only train holds N heads stacked on its main branch, and each head's branch reruns the full suite after every landing ahead of it. This amendment adds one verification over the whole stack. A plan names the stack's heads, each against the commit below it, and a merge turns one piece of evidence per head into a stack verdict: the first failing head, and the green prefix the caller may fast-forward to. The runner stays the caller's, any CI. A head's evidence is the existing test-shard verdict, run over the head's `test-scope-plan` units against its anchor, so this amendment also teaches the split to record which stage its list is, and the shard merge to carry that into its verdict.

**The design envelope** is the orchestrator adopter's five answers and its base-verdict suggestion, relayed by the lead at this spec stage and accepted as the envelope, with the lead's three notes and its full-proof point:

- N is small and wall time, not CPU, is scarce. N is bounded generically, with no adopter number as a kit literal.
- The plan states both a parallel shape and a bisection, and the caller picks. Under bisection a red midpoint leaves the heads above it `unverified`, and the rounds reach the parallel shape's stack verdict.
- The input is one linear chain from a named base. A merge commit, a non-linear stack, a duplicate head and a base that is not an ancestor are refused.
- A head runs its scoped units against its parent, the full suite where the scope plan omits the scoped stage, sharded where the caller chooses. The scoping is sound only where the base passed in full, a precondition the caller holds and an optional base verdict proves. A base verdict that is not a full pass at exactly the base refuses at exit 3; without one the stack verdict carries `unproven`. Full must be provable from the documents the verdict binds to.
- The outcome is a per-head test-shard verdict. Heads above the first red are `unverified`, the verdict names the green prefix, and every result is bound to its head and plan digest. A later head repairing an earlier break is not needed. A missing head result fails, no wall time enters a contract, and the read caps are the test shards' 4 MiB.

**What the tree does today**, each bullet with the probe that settled it:

- No arm takes a stack of heads: `git grep -n -i -w -e stack -e stacked -- native/src/emit evidence-kit/SPEC.md` names only a chart's stacked bands and an unrelated phrase.
- A scope plan's scoped stage is an ordering and never a substitute, and a run passes only on its full stage (evidence-kit/SPEC.md §The test-scope plan). Its `inputs.base` is the merge base, which is the parent for `--base <parent> --head <head>` over a single-parent head (`git merge-base HEAD~1 HEAD` equals `git rev-parse HEAD~1`).
- A test-shard verdict binds its `head` and its plan digest and says nothing of whether its list was the full suite or a scoped one: its schema requires `contract`, `counts`, `failures`, `findings`, `head`, `plan`, `shards` and `verdict`, and the plan's `inputs` requires `list` and `shards` (`grep -o '"required": *\[[^]]*\]' docs/contracts/test-shard-verdict/v1/schema.json docs/contracts/test-shard-plan/v1/schema.json`).
- No shard schema closes an object (`grep -c additionalProperties docs/contracts/test-shard-*/v1/schema.json` gives 0 for each), so a key added to one is a minor rise under gate-sdk/SPEC.md §run-gates' verdict-contract rule, and a `1.0.0` reader ignores it.
- The crate resolves a revision to a commit and refuses one naming none at exit 2 (`native/src/since_base.rs`), and the split arm holds the 4 MiB cap and the 1 to 1024 bound of `--shards` as constants (`grep -n 'pub const' native/src/emit/test_shard_plan.rs`).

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
> | `--scope <scope-plan>` | `{"base":…,"head":…,"kind":"scoped","scope":…}`, the list is the scoped stage's units |
> | `--scope <scope-plan> --full` | `{"base":…,"head":…,"kind":"full","scope":…}`, the full suite, run where that scope plan scoped the head |
>
> `base` and `head` are the scope plan's `inputs.base` and `inputs.head`, and `scope` is the SHA-256 in lowercase hex of its bytes as read. The arm reads the scope plan under the list's 4 MiB cap and as §The test-scope plan's reader rules have a reader read: a contract major other than 1, a `base` or `head` that is not 40 or 64 lowercase hex digits, and a first stage that is not the scoped stage are `input` errors at exit 3. So is `--scope` without `--full` where the scoped stage's `omitted` is non-empty: a trigger runs the full suite, and the caller declares it.
>
> - **Why the split records the stage.** The plan digest is what every result and the verdict carry, so a stage recorded in the plan is bound to the run before any shard starts. A caller cannot read a scoped run as a full one afterwards without splitting again, and a reader proves a verdict full from the plan its digest names, never from a label beside it.
> - **Honest limit.** The arm holds the declaration, never the list. Whether a list declared `full` holds every test, or one declared `scoped` holds every test of the scoped packages, is the caller's, as the list's completeness always is.

§The test shards' plan table gains `stage` under `inputs`, and *The plan is a function of the unit set and `<n>` alone* becomes *of the unit set, `<n>` and the declared stage*.

### (2) The shard merge carries the stage {design-bearing} {user-facing: the lead's full-proof point, in the design envelope above — a verdict's fullness is read from its own document, bound to its head}

**Not yet applied**: §The test shards, the merge, gains:

> The merge reads the plan's `inputs.stage` strictly, one of the four shapes above, and refuses the set at exit 2 where a stage naming a `head` is not the results' shared `head`: a scope plan's head and the commit the shards ran are one commit, or the set has no single run to judge. The verdict carries the plan's `stage` unchanged.

The verdict table gains `stage`, the plan's `inputs.stage`.

### (3) The test-scope plan inside a stack {design-bearing} {user-facing: the adopter's soundness statement, in the design envelope above — the scoping is sound only because the base passed in full and each head's parent is verified in the same stack}

**Not yet applied**: §The test-scope plan, *The scoped stage is an ordering and never a substitute*, rewritten:

> **The scoped stage is an ordering and never a substitute, except inside a stack.** A run passes only on its full stage. A caller runs the scoped stage first, to fail early, and records it as its own step; a scoped stage that passes proves nothing about the full one. Inside a stack verification (§The test stack) a head's scoped stage stands in for its full stage, on that section's premises. The full stage carries no arguments, because the full suite is the caller's command.

### (4) The stack plan {design-bearing} {user-facing: the adopter's answers 2 and 3 and its base-verdict suggestion, in the design envelope above — a linear chain from a named base, a merge commit, a non-linear stack, a duplicate head and a non-ancestor base refused; both shapes stated and the caller picking; an optional base verdict refused at exit 3 unless a full pass at exactly the base, and `unproven` without one}

**Not yet applied**: a new evidence-kit/SPEC.md section, §The test stack, after §The test shards, opening:

> **A test stack** is N commits stacked on a base as a fast-forward-only train, verified as one. Two arms bound it, as two bound a shard run. `--emit test-stack-plan` checks the chain and names each head's anchor, and `--merge-test-stack` judges one piece of evidence per verified head into a stack verdict. Each head's run is the caller's, a test-shard run over its `test-scope-plan` units (§The test shards, §The test-scope plan). The verdict names the first failing head and the **green prefix**, the heads the caller may fast-forward its base to.
>
> **`--emit test-stack-plan --base <rev> [--base-verdict <verdict>] <head>...`** is an `Arm::Emit` member (gate-sdk/SPEC.md §The non-gate arm), dispatched to `native/src/emit/test_stack_plan.rs`. The heads are given bottom first, from 1 to 1024 of them, the bound `--shards` takes. Each revision is resolved to a commit. A missing or repeated `--base`, a repeated `--base-verdict`, an unknown flag, no head, more than 1024, and a revision naming no commit refuse at exit 2, as does a directory outside a repository. The arm reads no knob.
>
> **The chain is checked before anything is planned**, and each break refuses at exit 2, naming the head:
>
> - a head named twice;
> - a head with no parent or more than one, a root or a merge commit;
> - a first head whose parent is not the base, which covers a base that is not an ancestor and one with commits between it and the first head;
> - a later head whose parent is not the head before it.
>
> **The base verdict** is optional. Given one, the arm reads it under the 4 MiB cap and holds it at exit 3, as an `input` error, to a test-shard verdict of major 1 whose `verdict` is `pass`, whose `head` is the base commit and whose `stage.kind` is `full`. A scoped verdict, or one whose plan declared no stage, is refused there, since its plan never claimed the full suite.
>
> **The plan** is one object on stdout, keys sorted and no insignificant whitespace, ending in a newline, at contract `1.0.0`:
>
> | key | value |
> |---|---|
> | `contract` | the document's version |
> | `base` | `commit`, the base's full object name, and `status`: `proven` with the companions `verdict`, the SHA-256 in lowercase hex of the base verdict's bytes, and `plan`, its `plan` digest, or `unproven` with neither |
> | `heads` | one `{"head":…,"parent":…}` per head, bottom first |
> | `bisect` | the first bisection probe, `{"anchor":…,"head":…}` (below) |
>
> **The two shapes.** The **parallel** shape verifies every head against its `parent`, in one round. The **bisection** verifies `bisect`, then each `bisect` the merge's verdict names, one round at a time, until the verdict names none. The caller picks; the plan holds both, and the merge judges either.
>
> **The precondition.** A head's scoped run stands for its full suite only where its anchor passes the full suite. The base's is the caller's to hold, and the plan records whether a base verdict proved it. Every anchor above the base is a head the stack itself verifies.
>
> - **Why the chain is refused, never repaired.** A head off the chain, a merge, or a gap below the first head is a commit no stack evidence verifies, and the caller would land it.
> - **Why a base verdict and not a statement.** A stated precondition is believed. A verdict is a full run at that commit, whose fullness its own plan records.
> - **Why 1024.** The plan's size and its argument vector need a bound its writers are held to, and the shard bound is the one this family already states.

### (5) The stack merge {design-bearing} {user-facing: the adopter's answers 2 and 5, in the design envelope above, with the lead's bisection note — a per-head test-shard verdict, heads above the first red `unverified`, the green prefix named, every result bound to its head and plan digest, a missing head result failing, no later-head repair; the bisection rounds reach the parallel shape's verdict}

**Not yet applied**: §The test stack continues:

> **`--merge-test-stack <stack-plan> <evidence>...`** judges a stack plan and at least one piece of evidence, dispatched to `native/src/emit/merge_test_stack.rs`. It takes no option, needs no repository and reads no knob. It reads every file first, under the 4 MiB cap, then refuses the set, then judges, as §The test shards' merge does.
>
> **Evidence** is a **verification** of one head against an **anchor**, the base or a head below it, with an outcome. It is one of two documents:
>
> - A test-shard verdict whose `stage` names a `head`: the head is that, the anchor `stage.base`, and the outcome its `verdict`. A verdict whose stage is `none`, or `full` with no head, is an `input` error at exit 3: a head's evidence names the anchor it was scoped against.
> - A test-scope plan whose scoped stage is empty and not omitted: a head whose change maps to no member, with nothing to run. The head is its `inputs.head`, the anchor its `inputs.base`, and the outcome `pass`. A scope plan with a unit or a trigger is an `input` error at exit 3.
>
> The two are told apart by the `verdict` and `stages` keys, and a document carrying both or neither is an `input` error. The stack plan is read strictly and its chain and `bisect` re-derived, any break an `input` error. The set is refused at exit 2 where an evidence's head is not a stack head, or its anchor is neither the base nor a head below it. A head may carry several verifications.
>
> **The judgment.** Number the base 0 and the heads 1 to N bottom first.
>
> 1. **The green prefix** is heads 1 to *g*. *g* starts at 0, and while a passing verification of a head above *g* has its anchor at or below *g*, *g* rises to the highest such head. *g* then falls to one below the lowest head any failing verification names.
> 2. **The first failing head** is head *g*+1, where a failing verification of it has its anchor at or below *g*.
> 3. **Each head's status:** at or below *g*, `pass` where a passing verification names it, else `covered`. The first failing head is `fail`, and every head above it `unverified`. Where none is first failing, a head above *g* is `missing` where no verification names it, else `unverified`.
> 4. **The verdict** is `pass` where *g* is N, `fail` where a first failing head exists, and `incomplete` otherwise.
> 5. **The next probe**, for an `incomplete` verdict alone, is anchored at head *g* (the base where *g* is 0). Its head is the midpoint, rounded down, of *g* and *r*, where *r* is the lowest head above *g* that a failing verification anchored at or below *g* names, else N+1.
>
> **The verdict document** is one object on stdout, keys sorted and no insignificant whitespace, ending in a newline, at contract `1.0.0`, on exit 0 or 1:
>
> | key | value |
> |---|---|
> | `contract` | the document's version |
> | `verdict` | `pass`, `fail` or `incomplete` |
> | `plan` | the stack plan's digest, the SHA-256 in lowercase hex of its bytes |
> | `base` | the stack plan's `base`, unchanged |
> | `land` | head *g*'s commit, the one the caller fast-forwards to, or `null` where *g* is 0 |
> | `first` | the first failing head's commit, or `null` |
> | `bisect` | the next probe, `{"anchor":…,"head":…}`, on `incomplete`; `null` otherwise |
> | `heads` | one object per stack head, bottom first: `head`, `status`, and `evidence`, one `{"anchor":…,"digest":…,"kind":…,"outcome":…}` per verification of it, in `digest` order, plus `plan`, the shard plan digest, for a test-shard verdict. `digest` is the SHA-256 of the evidence's bytes, and `kind` is the stage's, `scoped` for a scope plan |
> | `findings` | one string per head neither `pass` nor `covered`, naming it and its status, bottom first, each also printed to stderr |
>
> The keys, their types, the value sets and the orders are the contract; a finding's text is not.
>
> **It is an `Arm::Run`.** Exit 0 means `pass`. Exit 1 means `fail` or `incomplete`: a head no result verifies fails the stack as surely as a red one. Exit 2 means a refusal, the argument vector or a set refused above. Exit 3 means a document could not be read or judged. At exit 2 or 3 the arm prints the error document.
>
> - **Why heads above the first failure are `unverified`.** A head's verification stands on its anchor, and above a red head every anchor at or below it is red or unknown.
> - **Why a failing verification is never outweighed.** A rerun that passes beside a failure is two answers for one head; the merge keeps the red one, and a caller that judged the failure flaky drops it from the set.
> - **Why `incomplete` is its own value.** A bisection round in flight and a lost result are both short of a verdict, and neither is a red head the caller should go looking for. Both exit 1, so neither lands.
> - **The two shapes agree under one premise: a break persists**, so every head above a red head is red. Then the green heads are a prefix of the stack, the parallel shape finds its end by verifying each head against its parent, and each bisection round halves the span between *g* and *r* until *r* is *g*+1. The two name one `land` and one `first`, and differ only in status: a head the bisection never probed is `covered` inside the prefix and `missing` or `unverified` above it. A caller reaches a verdict in one parallel round, or in at most as many bisection rounds as the base-2 logarithm of N+1, rounded up.
> - **Honest limit.** Where a later head repairs a break below it, the premise fails, and a bisection probe above the repair can raise *g* past the red head, marking it `covered`. The parallel shape verifies every head against its parent and never does. A caller that lands no head whose own run failed picks the parallel shape.
> - **Honest limit.** A head's scoped run stands for its full suite only as far as §The test-scope plan's mapping holds. A file a member's tests read from outside its own directory, and a path the scope plan records as `no-member`, scope no unit, so a change to either is verified by no run of the head. A caller holding such a path to the full suite declares its head's run `--full`.
> - **Honest limit.** A base `unproven` leaves the precondition to the caller; the verdict carries the status, and whether to land on it is the caller's policy.

### (6) The published contracts {design-bearing} {user-facing: the adopter's answer 5 and its 4 MiB caps, in the design envelope above — versioned contracts with malformed sets, each side parsing strictly}

**Not yet applied**: §The test shards' contracts, and a closing paragraph of §The test stack:

> **The shard contracts** move to `1.1.0`, one key added to each. `docs/contracts/test-shard-plan/v1/` gains `inputs.stage` in `schema.json`, held to its four shapes; `plan.json` and `error.json` are re-rendered at `1.1.0` with the stage `none`; `scoped.json` is `list.jsonl` split at three shards with `--scope` over `docs/contracts/test-scope-plan/v1/plan.json`; and `full.json` the same list split with `--full`. `malformed/` gains `stage-kind.json`, a kind outside the three, and `scoped-without-scope.json`, a scoped stage with no `scope` digest. `docs/contracts/test-shard-verdict/v1/` gains `stage` in `schema.json`, and its goldens are re-rendered at `1.1.0`; `full.json` is a pass verdict over `full.json`'s plan. `docs/contracts/test-shard-result/v1/` stays at `1.0.0`, its shape unmoved; `result.json`'s `plan` follows `plan.json`'s digest.
>
> **The stack contracts** sit beside them on the same conventions, each served at its `/contracts/<name>/v1/`. Their goldens are rendered from one fixed four-head stack:
>
> - `docs/contracts/test-stack-plan/v1/`:
>   - `schema.json`, holding `status`'s companions to `proven` alone.
>   - `plan.json`, with a base proven by the shard verdict contract's `full.json`, and `unproven.json`.
>   - `error.json`, the error document for a head whose parent is not the head before it, at exit 2.
>   - `malformed/`: `contract-major.json`; `chain-break.json`, a parent that is not the head before it; `proven-without-verdict.json`; `bisect-off-midpoint.json`.
> - `docs/contracts/test-stack-verdict/v1/`:
>   - `schema.json`.
>   - `pass.json`, a parallel stack every head of which passes, one by a scope plan with nothing to run.
>   - `fail.json`, a parallel stack whose second head fails: the first head lands, and the two above are `unverified`.
>   - `bisect.json`, an `incomplete` bisection over an `unproven` base after one passing probe, its `bisect` the next.
>   - `error.json`, for an evidence naming a head outside the stack, at exit 2.
>   - `malformed/`: `contract-major.json`; `pass-with-first.json`; `land-above-first.json`; `covered-above-land.json`.
>
> A unit test in each arm's module byte-compares each golden it renders against the renderer, and holds each schema's property names and `required` sets equal to the fields its writer writes. A sibling test checks the goldens and every malformed document against the rules each schema states and the ones it cannot: the chain, the bisection midpoint, and `land`, `first` and the statuses against the judgment. Each malformed file breaks exactly its named rule, and the goldens break none. These are fixtures a test holds, never a regenerated projection, and a byte change to a golden lands with its version.

### (7) Registration, rosters and the arms' tests {mechanical} {user-facing: the arms deltas 4 and 5 mint, in the design envelope above}

**Not yet applied**:

- The arm-table rows `--emit-test-stack-plan` (`Arm::Emit`, `Grammar::Parsed`) and `--merge-test-stack` (`Arm::Run`) in `native/src/emit/mod.rs`, neither declaring a knob, each with a `spec:` binding to evidence-kit/SPEC.md §The test stack. `test_stack_plan.rs` holds the chain rule and the first probe, and `merge_test_stack.rs` reads them from there. The shard modules' `CONTRACT` rises to `1.1.0`, and `test_shard_plan.rs`' `USAGE` gains the two flags.
- gate-sdk/SPEC.md §The non-gate arm: the roster of arms printing their document where they judged gains `--emit test-stack-plan` and `--merge-test-stack` (evidence-kit/SPEC.md §The test stack), its closing clause naming the three plans as the `Arm::Emit` among them; the roster of members forced out of `--emit-` gains `--merge-test-stack`, which returns 1 for a verdict of `fail` or `incomplete`, 2 for a refusal and 3 for an unreadable input.
- `native/src/runner.rs`' help gains `--merge-test-stack <plan> <evidence>...` in its usage block and a paragraph beside `--merge-test-shards`', with the exits above.
- evidence-kit/README.md's tools sentence gains `--emit test-stack-plan` and `--merge-test-stack`: a stack of commits checked as one linear chain and planned, and one verification per head judged into the first failing head and the prefix that may land.
- evidence-kit/SPEC.md §Producers and consumers gains a **The test stack** bullet, and its test-shards bullet the stage.
- Each module's `#[cfg(test)]` block holds the argument grammar at 2, each chain break at 2, each base-verdict and document rule at 3, the shard merge's head refusal at 2, each status and verdict of the judgment, the two shapes reaching one `land` and `first` over a stack whose break persists, and the goldens and rules tests of delta 6.

## Producers and consumers

- **The declared stage** (`inputs.stage`, then the verdict's `stage`).
  - Producer: `--emit test-shard-plan`, from its flags and the scope plan it reads (delta 1).
  - Consumers: `--merge-test-shards`, which checks `head` against the results and copies the stage (delta 2); `--emit test-stack-plan`, which reads `kind` from a base verdict; `--merge-test-stack`, which reads `head` and `base` as a verification's head and anchor and `kind` into its evidence. `scope` is read by the caller, which holds the plan to the scope plan it fed, as it does `inputs.metadata`.
- **The stack plan.**
  - Producer: `--emit test-stack-plan`, run by the caller's train step before any head runs.
  - Deployed: the orchestrator adopter's train *(inferred: its configuration is out of tree and was relayed by the lead)*.
  - Consumers: the caller, which reads `heads` and their `parent` for the parallel shape or `bisect` for the bisection's first round, and runs `test-scope-plan --base <anchor> --head <head>` per verification; `--merge-test-stack`, which re-derives the chain and `bisect`, copies `base`, and reads `heads` as the stack. `base.verdict` and `base.plan` are read by the caller auditing a `proven` base.
- **The evidence.** Producers: `--merge-test-shards` per head, and `--emit test-scope-plan` for a head with nothing to run. Consumer: `--merge-test-stack`, which reads a verdict's `stage`, `head` and `verdict`, its `plan` into the head's evidence, and a scope plan's `inputs` and scoped stage.
- **The stack verdict.** Producer: `--merge-test-stack`. Consumers: the caller's train step, which reads the exit status and `verdict`, fast-forwards the base to `land`, runs `bisect` as its next round under the bisection, and reports `first`, `heads` and `findings`. In tree, the module's unit tests read every key.
- **The error documents.** Producer: either stack arm at exit 2 or 3. Consumer: the caller, which reads the status and then `error`. A refused merge never passes.
- **The published contracts.** Producer: the commit that changes a renderer or a reader, landing the goldens with it. Consumers: the modules' golden and rules tests (deltas 6 and 7), and outside callers through the site.
- **Point 2, roster-holding readers.** Both arms land in the arm table, whose unit test resolves each row to a file with a test module, and in the no-subcommand roster and the `no_such_arm` family derived from it. They land in gate-sdk/SPEC.md §The non-gate arm's two rosters, in `native/src/runner.rs`' help, in evidence-kit/README.md's tools sentence and in evidence-kit/SPEC.md §Producers and consumers. Roster probe: `git grep -n -l -e 'test-shard-plan' -e 'merge-test-shards' -- ':!docs/posts' ':!docs/contracts'` over the tracked tree, which names every surface listing a test-shard arm.
- **Point 5, narrowing.** None. §The test-scope plan's rule is widened inside a stack and unchanged outside it, and the shard arms gain a key and a refusal no `1.0.0` set reaches, since a plan split with no flag declares `none`, which names no head.
- **Point 6, every member.** None. No arm obliges a corpus.

## Existing sections updated

Roster probe: `git grep -n -l -e 'test-shard-plan' -e 'merge-test-shards' -- ':!docs/posts' ':!docs/contracts'` over the tracked tree.

- evidence-kit/SPEC.md §The test-scope plan, the scoped stage's rule (delta 3).
- evidence-kit/SPEC.md §The test shards: the split's grammar, the plan table and its function rule (delta 1), the merge's refusals and verdict table (delta 2), the published contracts (delta 6).
- evidence-kit/SPEC.md §The test stack, new (deltas 4, 5 and 6).
- evidence-kit/SPEC.md §Producers and consumers (delta 7).
- evidence-kit/README.md, the tools sentence (delta 7).
- gate-sdk/SPEC.md §The non-gate arm, its two arm rosters (delta 7).
- `native/src/emit/test_shard_plan.rs` and `native/src/emit/merge_test_shards.rs` (deltas 1, 2 and 7).
- `native/src/emit/test_stack_plan.rs` and `native/src/emit/merge_test_stack.rs`, new, with their rows in `native/src/emit/mod.rs` (deltas 4, 5 and 7).
- `native/src/runner.rs`, the help (delta 7).
- `docs/contracts/test-shard-plan/v1/`, `docs/contracts/test-shard-verdict/v1/` and `docs/contracts/test-shard-result/v1/result.json` (delta 6).
- `docs/contracts/test-stack-plan/v1/` and `docs/contracts/test-stack-verdict/v1/`, new (delta 6).
- `docs/gate-sdk/SPEC.md`, `docs/evidence-kit/SPEC.md` and `docs/evidence-kit/README.md`, the generated mirrors (all deltas).

## Retired spellings

- None — the change adds two arms, two flags, one key per shard contract and two contracts, and retires no name.

## Definition of Done

- [ ] **Causal completeness** — every point of canon-kit/SPEC.md §The causal-completeness check holds for each new state, event, interface and obligation.
- [ ] **Instruction surfaces: instruction only** — the README line and the help carry the arms' shape, never their grounds.
- [ ] **Merged with no information lost** — each addition re-phrases the canonical-spec text it refines rather than appending to it; the merged spec reads as one document a reader who never saw the amendment can use alone.
- [ ] **Amendment deleted** — this file removed on merge; none remain for the component (`ls evidence-kit/SPEC-*.md`).
- [ ] **Removals propagated** — `## Retired spellings` holds.
- [ ] **Deployed and run** — one live run on this repo, in a scratch clone: a base verdict from a `--full` shard run of `native`'s library tests at the base, and a stack of three linear commits above it, one touching `native/src` and two touching no member. Each head gets its `test-scope-plan --root native` against its parent, the first a `--scope` shard run and the other two their scope plans as evidence. `--merge-test-stack` over the plan and the three exits 0 with `land` the top head; with the top head's evidence withheld it exits 1, `incomplete`, naming that head `missing`. `--emit test-stack-plan` over the chain with its middle head dropped exits 2.
- [ ] **Entry moved** — `stacked-head-verification` moves to Done before the drain stage, in the commit that lands the merge.
- [ ] **Gaps filed** — cross-component gaps discovered during the work filed as debt tasks (a build-time causal gap is resolved that session, not deferred).
