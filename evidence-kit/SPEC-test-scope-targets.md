# SPEC amendment: a scoped package may be refined to the test targets that reach the change

Amends **evidence-kit/SPEC.md** §The test-scope plan, §The test shards, §The test stack and §Producers and consumers for queue entry `test-scope-target-grain`, so that a caller who knows which files each test target reads can have the scoped stage run those targets instead of the whole package.

The plan stops at a package. A one-line change therefore selects every test target of its member, however few of them read the line. Which files a target reads is language knowledge the kit does not hold, and a lexical reading of `use` and `mod` was found to leave tests out. The caller can hold it, as it holds the path map.

**Stage decisions:**

- **The caller states the reach, and the kit parses no Rust.** `--reach <file>` names a document in the target vocabulary the test list already has. Without the operand every plan keeps its bytes.
- **The kit falls back to the whole package wherever the document is silent.** The fallbacks are fixed and no option turns one off.
- **A changed member that depends on another changed member stays whole.** The plan lists it as `changed`, but its tests can break as a dependent's do, through code its own entries never name. The rule that dependents stay whole covers it.
- **In a stack a refined run stands in for the full stage only by opt-in.** Without the option it is a sound pass that lands nothing, as a run short of an unowned path is. The option is its own, since a caller that accepts a missing owner has not accepted a believed reach.
- **The split filters nothing.** It holds the declaration and never the list, for packages today and for targets here. The caller builds its list from the units, whose vocabulary is the list's, and the split records which packages were refined.

## What changes

### (1) `--reach` refines a changed package to its test targets {design-bearing} {user-facing: lead decision, 2026-12-22, accepting an adopter's ask as an opt-in caller-fed operand with fixed fallbacks}

`native/src/emit/test_scope_plan.rs` takes `--reach <file>` at most once, beside `--map`. Only a run given it reads the metadata document's `targets`, so a document that is accepted today stays accepted without it.

§The test-scope plan's arm syntax gains `[--reach <file>]` after `[--map <file>]`, and the sentence listing what refuses at exit 2 reads "a second `--map` or `--reach`". After the path map's bullets the section gains (**Not yet applied**):

> **The reach document** is the caller's statement of which paths each test target of a member reads. It is off unless `--reach <file>` names one. It is one JSON object, each key a member's name and each value an object. That object's keys are the member's **test targets**, each spelled `<kind>/<target>`, and its values are arrays of paths relative to the repository's top. A path names the path it spells and every path under it at a component boundary, as a map's key does.
>
> A member's test targets are read from the metadata document's `targets`: each one whose `test` is true, its kind spelled as §The test shards' list spells it, and `doc/<library target>` where the library target's `doctest` is true. A library's unit tests are the one target `lib/<name>`.
>
> Under `--reach` the metadata document is held to one more rule: each member has a `targets` array of objects, each with a `name` and a `src_path` string, a non-empty `kind` array of strings, and `test` and `doctest` booleans. Each rule the reach document breaks is an `input` error at exit 3 naming the rule:
>
> - it cannot be read, or is not one JSON object;
> - a key is no member's `name` in the fed document;
> - a member's value is not a non-empty object;
> - a target key is not one of that member's test targets;
> - a target's value is not a non-empty array of distinct strings;
> - a path breaks a rule the path map holds its keys to;
> - a path does not belong to the member by the owner rule of class 2, so no change could select by it.
>
> **A changed unit is refined** where the reach document names its member and none of the fallbacks below holds. Its selection is every target one of whose paths names a changed path of the member, and every test target of the member the document does not list. The unit then carries `targets`. A selection that is every test target is the whole package, and the unit carries none.
>
> **A unit stays at the package** where any of these holds:
>
> - it is a `dependent` unit, or its member is a changed one that would be a dependent of another changed package;
> - the reach document does not name its member;
> - a changed path of the member is named by no entry of it;
> - a changed path is the member's `Cargo.toml` or its build script, the `src_path` of its `custom-build` target;
> - a mapped path names the member.
>
> - **Why the caller states it.** What a target reads follows module, macro and include rules that are the language's. A kit that read them in part would leave out a test it could not see, and the plan would not say so.
> - **Why an unlisted target runs.** A test file added since the document was written is in the metadata and not in the document. Running it costs time, and skipping it would hide it.
> - **Why the document may name only targets the package's own run holds.** `cargo test -p <name>` runs the targets whose `test` is true. A refined unit is a subset of that run and never adds to it.
> - **Honest limit.** The reach document is believed. An entry that leaves out a path its target reads leaves that target unselected when another entry names the path. The full stage covers it.
> - **Honest limit.** A refined unit builds only its targets. An example or a benchmark the change broke, which the package's run would have built, is found by the full stage.
> - **Honest limit.** Cargo skips a target whose `required-features` are off in a package's run and refuses it where it is named. The refusal is cargo's, at the caller's dispatch, and the caller passes the features or leaves the member out of the document.

The paragraph after the units' bullets, **The keys a run adds**, reads (**Not yet applied**): "Where `--root` names a directory other than the top, the plan carries `inputs.root`, the root as the arm read it, with no `./` and no trailing `/`. Where a map is given, it carries `inputs.map`, the SHA-256 in lowercase hex of the map's bytes as read, and `mapped`, one `{"members":[…],"path":…}` per mapped path in path byte order, `members` every name its keys give, sorted. Where a reach document is given, it carries `inputs.reach`, the SHA-256 in lowercase hex of that document's bytes as read, and each refined unit carries `targets`. A plan with `inputs.reach` is at contract `1.2.0`, and one with `inputs.root` or `inputs.map` and no `inputs.reach` at `1.1.0`. A run at the top without either document carries none and stays at `1.0.0`. Each is byte for byte the plan the arm printed before the later keys existed."

The unit bullets gain a last one (**Not yet applied**): "`targets`, on a refined unit alone: one `{"args":[…],"kind":…,"target":…}` per selected target, non-empty and in strictly ascending byte order of `kind` and `target`, spelled as §The test shards' plan spells a target. `args` on the unit stays the whole package's, so a reader that does not know `targets` runs more and never less."

The plan's opening sentence on its contract reads "at contract `1.0.0` … or the higher minor its added keys give it (below)", and the paragraph **The scoped stage is an ordering** says of its stack exception "only where the plan records no unowned path and no refined unit, unless the merge was told otherwise" (**Not yet applied**).

### (2) The split records which packages were refined {design-bearing} {user-facing: lead decision, 2026-12-22, whose queue entry leaves the split's handling to this amendment}

`ScopeRead` in `native/src/emit/test_scope_plan.rs` gains the refined packages, read from the units that carry `targets`. `native/src/emit/test_shard_plan.rs` writes them into a scoped stage, and `native/src/emit/merge_test_shards.rs` reads and copies them.

§The test shards, in the stage table the `--scope` row's list "is the scoped stage's units, a refined unit's being its `targets`". The stage's keys gain (**Not yet applied**):

> - `refined`, the `package` of each unit that carries `targets`, in ascending byte order. It is present only where there is one, and only in a scoped stage. A plan that carries it is at contract `1.2.0`, and every other plan stays at `1.1.0` with its bytes unchanged.

The list of `input` faults gains "a unit whose `targets` is present and is not a non-empty array of objects, each with a `kind` among the six, a `target` string and an `args` array of strings".

The **Honest limit** on the declaration reads (**Not yet applied**): "The arm holds the declaration, never the list. Whether a list declared `full` holds every test, or one declared `scoped` holds every test of the scoped packages, and of the selected targets where a unit is refined, is the caller's, as the list's completeness always is. The arm drops no line of a list to fit a scope plan: a list wider than its scope is a sound run, and a silent filter would hide a caller's mistake in building it."

**The stage is read strictly** gains: "A `refined` that is present in any stage but a scoped one, is empty, or is not in strictly ascending order is an `input` error." The verdict's opening sentence says it is "at contract `1.1.0`, or `1.2.0` where its `stage` carries `refined`", and **The published contracts** opening says the same of both documents.

### (3) The stack lands a refined run only under `--scoped-refined` {design-bearing} {user-facing: lead direction, 2026-12-22, that a refined scoped stage stands in for the full stage by opt-in only}

`native/src/emit/merge_test_stack.rs` takes `--scoped-refined` at most once, among the options that open its argument vector. `native/src/emit/test_stack_plan.rs` reads the policy from a prior stack verdict. The arm's help rows in `native/src/runner.rs` name the option beside `--scoped-unowned`.

§The test stack gains, after the paragraph on unowned paths and its bullet (**Not yet applied**):

> **A head whose run was refined runs the full suite too, unless the caller opts out.** A verification is **refined** where its stage carries `refined`: it ran the targets a reach document named, and that document is believed (§The test-scope plan). A passing refined verification is a pass of what it ran that lands nothing, its head's status `refined` and the head named in the verdict's `full`. A failing one is judged as any red is. Under `--scoped-refined` a passing refined verification is a pass, and the verdict states the policy and names the packages either way. `--scoped-unowned` and `--scoped-refined` each lift their own rule alone, so a verification that is both unowned and refined is a pass only under both.
>
> - **Why two options.** An unowned path is a change no test was claimed to cover. A refined package is one whose coverage the caller has stated target by target. A caller may trust its statement and still refuse the gap.

The rules that name the `unowned` status take the new one (**Not yet applied**):

- The judgment's step 3: "at or below *g*, `pass` where a passing verification that is neither unowned nor refined names it, each under the policy the merge ran with, else `unowned` where an unowned one does, else `refined` where a refined one does, else `covered`."
- Step 4 and the `land` row: no `covered`, `unowned` or `refined` head at or below it. A `refined` head was verified by targets a statement chose.
- Step 7 and the `full` row: one per `unowned` or `refined` head.
- **Why a derived base needs `land` and no more** and **Why `land` stops before**: the same three statuses.

The verdict's table gains (**Not yet applied**):

> | `refined` | `scoped`, present only where `--scoped-refined` was given: the merge let a refined run stand for the full stage |

and in the `heads` row, an evidence entry carries "`refined`, the stage's `refined`, where it has one". The verdict is at contract `1.1.0` where it carries either key, a `refined` status or a `base.refined`, and otherwise at `1.0.0` with its bytes unchanged. The arm's error document keeps `1.0.0`.

The policy is sticky as the other is. In the stack plan's `base` row a `derived` base also carries "`refined`, true where the prior verdict's `refined` is `scoped` or its `base.refined` is true, and absent otherwise". A plan carrying it is at contract `1.1.0`, and any other at `1.0.0` with its bytes unchanged. **Why the opt-out is sticky** names both options, and **The precondition** lists `base.refined` among what the caller's policy reads.

The **Honest limit** that a scoped run stands for the full suite only as far as the mapping holds gains: "Under `--scoped-refined` it rests on the reach document as well. An entry that leaves out a path its target reads lets a head land on tests that never ran."

### (4) The contracts, the cases and the declaration {mechanical} {user-facing: follows deltas 1 to 3, whose contracts it states, lead decision, 2026-12-22}

Each schema gains its new keys as optional and its new status value, and its `description` states when they are present and restates each rule delta 3 changes. Every golden there today keeps its bytes. New ones follow each contract's conventions:

- `docs/contracts/test-scope-plan/v1/`: `reach.json`, a reach document over the fixed workspace; `refined.json`, the plan under it, with one unit refined to two targets, one of them unlisted, and one unit at the package by a path no entry names; `malformed/targets-without-reach.json` and `malformed/targets-empty.json`. `reach.json` and `refined.json` are over a copy of the fixed workspace document that gains `targets`; the document today's goldens are rendered from keeps its bytes, since each records its digest as `inputs.metadata`.
- `docs/contracts/test-shard-plan/v1/`: `refined.json`, the fixed list split with `--scope` over that plan; `malformed/refined-empty.json` and `malformed/refined-on-full.json`.
- `docs/contracts/test-shard-verdict/v1/`: `refined.json`, a pass verdict over that shard plan.
- `docs/contracts/test-stack-plan/v1/`: `derived-refined.json`, a base derived from a verdict under `--scoped-refined`.
- `docs/contracts/test-stack-verdict/v1/`: `refined.json`, an `incomplete` stack whose second head passes a refined run, named in `full`; `malformed/land-over-refined.json` and `malformed/refined-without-full.json`.

The modules' unit tests hold, beside the goldens:

- each fallback of delta 1 on its own keeps the unit at the package, the changed member that depends on another changed one among them, over a normal and over a dev edge;
- each rule of the reach document refuses at exit 3 naming it, and a repeated `--reach` refuses at exit 2;
- a document with no `targets` is accepted without `--reach` and refused with it;
- a selection of every test target carries no `targets`, and a trigger under `--reach` omits the stage and still records `inputs.reach`;
- the four pairings of the two merge options over a verification that is unowned, refined, both and neither;
- `base.refined` stays true through a second derivation and is absent from a `proven` base.

`evidence-kit/README.md`, which names the arm nowhere today, gains a line under §Optional saying that `--emit test-scope-plan` plans a Rust workspace's tests for a branch and that a caller-fed reach document narrows a changed package to its test targets. `.workflow/release-declarations.md` gains a behavior bullet in the building commit (gate-sdk/SPEC.md §upgrade-smoke), naming the two operands and saying that without them every document keeps its bytes.

## Producers and consumers

- **The reach document.** Producer: the caller, who keeps it beside its workspace or generates it from its toolchain. Consumer: `--emit test-scope-plan` under `--reach`, and nothing else. The caller reads `inputs.reach`, which holds the plan to the document it fed.
- **The metadata document's `targets`.** Producer: `cargo metadata`, whose output a run in this tree showed to give each target `kind`, `name`, `src_path`, `test` and `doctest`. Consumer: the same arm under `--reach` alone. `--emit stale-literals --metadata`, which shares the reader in `native/src/cargo_workspace.rs`, asks for no targets and refuses no more than it does today.
- **A unit's `targets`.** Producer: the arm. Consumers: the caller's dispatcher, which runs each `args`, and its list step; and `--emit test-shard-plan`, which reads the package's name into the stage.
- **The stage's `refined`.** Producer: the split. Consumers: `--merge-test-shards`, which copies it into the verdict, and `--merge-test-stack`, which judges by it.
- **`--scoped-refined` and the verdict's `refined`.** Producers: the caller's train step and the merge. Consumers: the next stack's plan arm, which writes `base.refined`, and the caller's policy.
- **The `refined` status.** Producer: the merge. Consumers: the caller's train step, through `full` and `land`. A reader of `1.0.0` that does not know the word still lands only to `land`.

## Existing sections updated

- `evidence-kit/SPEC.md` §The test-scope plan — the arm's syntax and refusals, the reach document, the unit's keys, the added keys, the scoped-stage paragraph (delta 1), and the published contract (delta 4).
- `evidence-kit/SPEC.md` §The test shards — the stage table, its keys, faults and honest limit, the strict read, the contract versions (delta 2), and the published contracts (delta 4).
- `evidence-kit/SPEC.md` §The test stack — both arms' text, the unowned paragraphs, the judgment, the three tables, the precondition and the limits (delta 3), and the published contracts (delta 4).
- `evidence-kit/SPEC.md` §Producers and consumers — the test-scope plan's, the test shards' and the test stack's bullets, each naming the new keys' producers and readers (all deltas).
- `evidence-kit/README.md` — a line for the arm under §Optional (delta 4).
- `native/src/cargo_workspace.rs` — the `targets` read, asked for by the one caller (delta 1).
- `native/src/emit/test_scope_plan.rs` — the operand, the refinement, the renderer and `ScopeRead` (deltas 1 and 2).
- `native/src/emit/test_shard_plan.rs` and `native/src/emit/merge_test_shards.rs` — the stage's key (delta 2).
- `native/src/emit/merge_test_stack.rs` and `native/src/emit/test_stack_plan.rs` — the option, the status and the base's key (delta 3).
- `native/src/runner.rs` — the stack merge's help rows (delta 3).
- `docs/contracts/test-scope-plan/v1/`, `docs/contracts/test-shard-plan/v1/`, `docs/contracts/test-shard-verdict/v1/`, `docs/contracts/test-stack-plan/v1/` and `docs/contracts/test-stack-verdict/v1/` — the schemas, goldens and malformed documents (delta 4).
- `.workflow/release-declarations.md` — the behavior bullet (delta 4).
- `docs/evidence-kit/SPEC.md` and `docs/evidence-kit/README.md` — the generated mirrors, regenerated by the command their freshness gate prints (all deltas).

## Retired spellings

- None — every key, option and value is an addition, and no document printed today changes.

## Definition of Done

- [ ] **Causal completeness** — every point of canon-kit/SPEC.md §The causal-completeness check holds for the reach document, both options and each new key.
- [ ] **Merged with no information lost** — every replaced sentence re-phrased in place, none appended beside the one it corrects.
- [ ] **Bytes unchanged without the operands** — every golden committed before this unit is untouched by it and still passes its byte comparison.
- [ ] **Behaviour pinned** — every case of delta 4 passes.
- [ ] **Contracts risen as stated** — each document is at the minor its keys give it, under gate-sdk/SPEC.md §run-gates' verdict-contract rule.
- [ ] **Declared** — the behavior bullet lands in the building commit.
- [ ] **Entry moved** — `test-scope-target-grain` moved to Done in a stage before the drain stage.
- [ ] **Amendment deleted** — this file removed on merge (`ls evidence-kit/SPEC-*.md`).
- [ ] **Removals propagated** — no spelling retired.
- [ ] **Gaps filed** — cross-component gaps found during the work filed through `--emit file-gap`.
