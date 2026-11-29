# SPEC amendment: test-scope-plan

Pairs `test-scope-plan`. A caller whose test step runs a Rust workspace's whole suite wants the tests of the crates a branch touches to run first, so a red in a changed crate fails the run in a minute rather than after the suite. The scheduling stays the caller's. This amendment adds the plan: an evidence-kit arm that reads a base, a head commit and the workspace's `cargo metadata` document, and prints a versioned, typed order of `-p` units followed by the full suite. It needs one widening of gate-sdk's since-base corpus: a head other than the working tree.

**What the tree does today**, each bullet with the probe that settled it:

- No arm reads a Rust workspace's member graph: `git grep -n -e workspace_members -e 'cargo metadata' -- native/src` finds nothing.
- Every since-base reader compares the merge base with `HEAD` against the working tree (gate-sdk/SPEC.md §The since-base corpus). `resolve` in `native/src/since_base.rs` takes its merge base with `HEAD`, and `changed` hands `git diff` one commit. Its two callers are `--emit stale-literals` and check-migration-guard (`git grep -n 'since_base::resolve' -- native/src`).
- The crate already holds a JSON reader and a SHA-256: `serde_json` is in `native/Cargo.toml`, and `hex` is in `native/src/sha256.rs`.
- A published machine contract here is a `docs/contracts/<arm>/v1/` directory of goldens that a unit test byte-compares, with a schema where a strict outside reader needs one (`ls docs/contracts/`; evidence-kit/SPEC.md §The gate-run predicate).

## What changes

### (1) A head commit for the since-base corpus {design-bearing} {user-facing: the adopter's input relayed by the lead — the plan records the base and head shas}

**Not yet applied**: gate-sdk/SPEC.md §The since-base corpus gains, after its first paragraph:

> A reader may instead take a **head commit**, `--head <rev>`. Its merge base is then `git merge-base <ref> <rev>`, and a changed path is one whose content differs between the merge base and that commit, read by `git diff --name-only -z --no-renames --no-ext-diff <merge-base> <head>`. The working tree and the index are not read. A head that names no commit, or shares no merge base with the base ref, refuses at exit 2, as a base does. A reader takes this mode only where its output names the commit it was computed from. evidence-kit/SPEC.md §The test-scope plan does; `--emit stale-literals` and check-migration-guard keep the working tree.
>
> - **Why a commit for such a reader.** Its output records the head's sha so a caller can tell which tree it was computed from, and a working tree has no sha. An uncommitted edit would make the record name a commit the output was not computed from.

In `native/src/since_base.rs`, `resolve` takes the head as a second argument. `None` keeps today's reading of `HEAD` and the working tree. `Base` carries the head commit, and `changed` passes it to `git diff` as the second tree when it is set. The working-tree readers (`hunks`, `untracked`) stay the working tree's: a `Base` holding a head is read through `changed` alone, and the module's tests hold that a head-mode `changed` ignores an uncommitted edit.

- **Why widen the shared corpus rather than diff in the arm.** The base's resolution, its two refusals and the `-z` listing's fail-closed decode are the corpus's already. A second diff site would be a second spelling of each.

### (2) The workspace document {design-bearing} {user-facing: the adopter's input relayed by the lead — `cargo metadata --format-version 1 --locked --offline --no-deps`, run by the caller in its pinned image and fed to the arm; no TOML reader; a missing or unmappable member is a tool error}

**Not yet applied**: a new evidence-kit/SPEC.md section, §The test-scope plan, after §The baseline-claims arm, opening:

> **`--emit test-scope-plan [--base <ref>] [--head <rev>] [--root <dir>] (<metadata> | -)`** is an `Arm::Emit` member (gate-sdk/SPEC.md §The non-gate arm), dispatched to `native/src/emit/test_scope_plan.rs`. It orders a Rust workspace's tests for a branch: first the packages the branch touches and those depending on them, then the full suite. It reads the output of `cargo metadata --format-version 1 --no-deps`, from the file `<metadata>` or from stdin for `-`. The caller runs that command at plan time against the head checkout, under its own pinning flags (`--locked --offline`, say). The arm runs no cargo, since the toolchain, the lockfile and the network are the caller's to pin.
>
> **The document is read strictly.** Each rule below that the document breaks is an `input` error at exit 3 naming the rule, never a plan that scopes everything:
>
> - It is one JSON object whose `version` is `1`, with a `workspace_root` string, a `workspace_members` array of strings and a `packages` array. A field the arm does not name is ignored.
> - `workspace_members` is non-empty, and each member is the `id` of exactly one package.
> - Every package is a member, and no two members share a `name`. A document made without `--no-deps` is therefore refused, never read as a larger workspace.
> - Each member's `manifest_path` names a `Cargo.toml` inside `workspace_root`. Its **directory** is the manifest's parent relative to `workspace_root`, with `\` read as `/`, and is the empty path for a package at the root itself.
> - Each member's directory, placed under `--root`, holds a `Cargo.toml` in the head commit's tree. A document taken from another checkout is therefore refused, never mapped by accident.
> - Each entry of a package's `dependencies` is an object with a `name` string, a `kind` of `null`, `"dev"` or `"build"`, and, where present, a `path` string. A `path` equal to a member's directory under `workspace_root` is an **internal edge** of that kind. Any other path, or none, is external and read no further.
>
> `--root <dir>` places `workspace_root` in the repository, relative to its top; the default is `.`. An absolute root, or one holding `..`, refuses at exit 2, as does a second positional or an unknown flag. `--base` and `--head` are gate-sdk/SPEC.md §The since-base corpus's. The head defaults to `HEAD`, and the corpus is always read in its head-commit mode, so the arm reads no working tree. The arm declares `GATE_SDK_BASE_REF`.
>
> - **Why a fed document and not the manifests.** How a workspace resolves (globbed members, exclusions, inherited fields, renamed dependencies) is cargo's own rule, and a second reader of it would drift from the toolchain the caller pins. The document is that toolchain's answer.
> - **Why `--no-deps`.** It needs no registry and no lockfile resolution, so it runs offline in the caller's image. The workspace's internal edges are all the plan reads, and a path dependency on a member is one.

### (3) The scope {design-bearing} {user-facing: the adopter's input relayed by the lead — every dependency kind counts, and reverse dependencies come from the path edges; a path under no member and a change to the lock, the toolchain or the workspace manifest are recorded and scope no unit, the last omitting the scoped stage, never widening it to every member; nested members and renames as stated}

**Not yet applied**: §The test-scope plan continues:

> **The changed paths** are the corpus's, which lists a rename as a delete and an add, so both spellings count, and a path deleted from a member the head still has counts toward it. Each path falls in the first class below that holds it:
>
> 1. A **trigger**, a path that can change how every member builds. Its reason is `lock` for `<root>/Cargo.lock`, `workspace-manifest` for `<root>/Cargo.toml`, and `toolchain` for a file named `rust-toolchain` or `rust-toolchain.toml`, or any file under a `.cargo/` directory, held directly in `<root>` or in a directory above it up to the repository's top, `<root>` being `--root`. Cargo and rustup read those files from the directory they run in and every directory above it.
> 2. A path under a member's directory. It maps to the member whose directory is its deepest prefix at a path-component boundary, so a path under two nested members belongs to the inner one alone. A member that only the merge base holds is no member here: its files map to none, and the manifests of its dependents that the same diff changes map to their own members.
> 3. Any other path under `--root`, which maps to none and has the reason `no-member`.
>
> A path outside `--root`, bar the toolchain files of class 1, is not read. A trigger and a `no-member` path scope no unit; the plan records each in `unscoped` (delta 4). The changed packages are the members class 2 names.
>
> **Where any trigger is among the changed paths the scoped stage is omitted**, and the plan records which triggers. The full stage always runs, so scoping every member in a trigger's place would only run the suite twice.
>
> **The dependents.** A member is a dependent when it reaches a changed package by following internal edges in reverse. Every edge of every kind is read, target-specific ones among them. A normal or build edge carries the reach on, since the depending member's library compiles against the dependency. A dev edge ends the reach: the depending member's tests build the dependency, but nothing depending on that member does. So a dev edge counts only as the last hop of a reach, never an earlier one.
>
> **The order.** The changed packages come first, by name. The dependents follow, by their fewest hops to a changed package and then by name. No package is listed twice.
>
> - **Honest limit.** A file a member reads from outside its own directory (an `include_str!` target, a build script's input) maps to whichever member's directory holds it, or to none, and the plan cannot tell the member that reads it. The full stage covers it.
> - **Honest limit.** A workspace root that is also a package reads an edit to its own manifest as a `workspace-manifest` change, and omits the scoped stage, since the arm reads no TOML to tell the package's tables from the workspace's.
> - **Honest limit.** A change the plan records as unscoped, and a path outside `--root`, scope nothing, and the full stage covers each.
> - **Honest limit.** A unit is named `-p <name>`. Cargo refuses that name as ambiguous where a package outside the workspace, somewhere in the build graph, shares it, and a document read with `--no-deps` cannot see such a package. The refusal is cargo's, at the caller's dispatch.

### (4) The plan document {design-bearing} {user-facing: the adopter's terms relayed by the lead — an ordered, typed, versioned plan: the scoped units with their reasons, then the full suite; the scoped stage an ordering, never a substitute, and omitted where the lock, the toolchain or the workspace manifest changed; the paths scoped to no unit listed in `unscoped` with their reasons; the caller keeps dispatch and scheduling; and, a lead decision relayed at build, the scoped stage always carrying both `units` and `omitted`, each empty when it holds nothing, never both non-empty}

**Not yet applied**: §The test-scope plan continues:

> **The plan** is one object on stdout, keys sorted and no insignificant whitespace, at contract `1.0.0` under gate-sdk/SPEC.md §run-gates' verdict-contract rule:
>
> | key | value |
> |---|---|
> | `contract` | the document's version |
> | `inputs` | `base`, the merge base the corpus was read from; `head`, the head commit (both full hex object names); and `metadata`, the SHA-256 in lowercase hex of the document's bytes as read |
> | `stages` | exactly two, in order: the scoped stage and `{"kind":"full"}`. The scoped stage is `{"kind":"scoped","omitted":[…],"units":[…]}` and always carries both arrays: `units` empty where delta 3's triggers omit the stage, `omitted` empty where they do not, never both non-empty |
> | `unscoped` | one `{"path":…,"reason":…}` per changed path delta 3 leaves unscoped, in path byte order. `reason` is `lock`, `no-member`, `toolchain` or `workspace-manifest`. It is empty when every changed path under `--root` maps to a member |
>
> `omitted` holds the distinct trigger reasons among `unscoped`'s, sorted: `lock`, `toolchain`, `workspace-manifest`. Where it is non-empty `units` is empty, and the full stage still follows, so the caller's run is the full suite alone, with the omission recorded as its own step.
>
> Each unit is an object with three keys and one companion:
>
> - `package`, the member's name.
> - `args`, `["-p","<name>"]`, the arguments the test tool takes it by.
> - `reason`, which is `changed` with the companion `path`, the first changed path under the member in byte order, or `dependent` with the companion `of`, the first package by name that is one hop nearer a changed package and that this member has an edge to.
>
> Where nothing maps and no trigger is present, the scoped stage carries both arrays empty.
>
> **The scoped stage is an ordering and never a substitute.** A run passes only on its full stage. A caller runs the scoped stage first, to fail early, and records it as its own step; a scoped stage that passes proves nothing about the full one. The full stage carries no arguments, because the full suite is the caller's command.
>
> **`inputs.base` is the merge base, never the base ref's tip**, because the corpus is read from it. A tip carrying commits the head never had would name content the plan did not read.
>
> The exits are the `Arm::Emit` family's:
>
> - 0: a plan.
> - 2: a refusal. That covers a malformed argument vector, a refused `--root`, and a base or head that §The since-base corpus refuses.
> - 3: an `input` fault or a `tool` fault. An `input` fault is a document that cannot be read or parsed, or that breaks a rule above. A `tool` fault is a failed git read, or a changed path that is not UTF-8.
>
> At exit 2 or 3 the arm prints the error document (gate-sdk/SPEC.md §The non-gate arm), the arm being minted for a machine caller alone and so printing it with no `--json` option. An `Arm::Emit` fault reaches stdout through `Fault::with_stdout`, which the front end prints before its diagnostic.
>
> - **Why a unit carries `args`.** The caller dispatches in the test tool's own spelling, and parses nothing out of a name.
> - **Why the full stage is in the document.** A plan holding only the scoped units would let a caller read the scope as the run. A plan that always ends on the full stage says the order is all the plan decides.

### (5) The published contract {design-bearing} {user-facing: the adopter's terms relayed by the lead — malformed-input fixtures, so the caller can parse strictly and pin the version; one fixture each for outside-only, a lock change, nested members and a rename across members}

**Not yet applied**: §The test-scope plan closes:

> **The published contract** is `docs/contracts/test-scope-plan/v1/`, served at `/contracts/test-scope-plan/v1/`:
>
> - `schema.json`, a JSON Schema (draft 2020-12) for the plan. `stages` is a two-item `prefixItems` closed by `items: false`, the scoped stage requires both `units` and `omitted` and holds at most one of them non-empty, `reason` selects its one companion key, `unscoped`'s `reason` is held to its four values, `base` and `head` are 40 or 64 lowercase hex digits, and `contract` is held to major `1`.
> - Six goldens, rendered from one fixed workspace document, a nested pair of members among its members, with fixed changed paths for each:
>   - `plan.json`, holding a changed unit, a dependent two hops away over normal edges, and a dependent over a dev edge whose own dependents are not listed.
>   - `empty.json`, no changed path: the scoped stage is empty and `unscoped` is empty.
>   - `outside-only.json`, changed paths under no member alone (a docs file and a CI script): the scoped stage is empty and `unscoped` lists each as `no-member`.
>   - `lock-omitted.json`, `Cargo.lock` changed beside a path under a member: the scoped stage is `omitted` with `["lock"]`, and `unscoped` lists the lockfile.
>   - `nested.json`, a path under the inner of two nested members: the inner member is the changed unit, and the outer one is listed only where it depends on the inner.
>   - `rename.json`, a file renamed from one member's directory into another's: both members are changed units, each with its own side's path.
>   - `error.json`, the error document for an unreadable document, at exit 3.
> - `malformed/`, plans a strict reader refuses. Each breaks the one rule its name says:
>   - `contract-major.json`, at `2.0.0`.
>   - `no-full-stage.json`.
>   - `full-first.json`.
>   - `dependent-without-of.json`.
>   - `metadata-digest.json`, whose digest is not 64 hex digits.
>   - `omitted-with-units.json`, a scoped stage holding both non-empty.
>   - `scoped-key-missing.json`, a scoped stage with no `omitted` key.
>   - `unscoped-reason.json`, a reason outside the four.
>   - `omitted-unexplained.json`, an `omitted` naming a reason no `unscoped` entry carries.
>
> A unit test in the arm's module byte-compares each golden against the renderer. It also holds the schema's property names and `required` sets equal to the fields the renderer writes, so neither file moves without the other. A sibling test reads the rules the schema states, and the one it cannot state (`omitted` is the sorted distinct trigger reasons of `unscoped`), and checks the goldens and every malformed plan against them: each malformed file breaks exactly its named rule, and the goldens break none. These are fixtures a test holds, never a regenerated projection. A byte change to a golden is judged against the verdict-contract rule and lands with its version.
>
> - **Why malformed plans are published.** A caller that pins `1.x` parses strictly. A strict parser is proved only by what it refuses, and a caller cannot build these refusals from the schema alone without reading it the same way the arm does.

### (6) Registration and the arm's own tests {mechanical}

**Not yet applied**:

- The arm-table row `--emit-test-scope-plan` in `native/src/emit/mod.rs`, with `test_scope_plan::KNOBS` set to `[since_base::KNOB]` and a `spec:` binding to evidence-kit/SPEC.md §The test-scope plan.
- evidence-kit/README.md's tools sentence gains `--emit test-scope-plan`: a branch's tests ordered, the changed and dependent packages before the full suite, from a fed `cargo metadata` document.
- The module's `#[cfg(test)]` block holds:
  - the argument grammar and the refused roots at 2;
  - each document rule at 3, with the error document;
  - the deepest-prefix mapping at a component boundary, nested members included;
  - the classes of delta 3: each trigger at `--root` and in a directory above it, a `no-member` path, a path outside `--root` left unread, and a root package's manifest read as the workspace's;
  - a rename across members and a delete from a surviving member, over a scratch repository, and a member only the merge base holds;
  - the dev-edge last hop and the order;
  - the head-commit read over a scratch repository with an uncommitted edit, which the plan does not read;
  - the goldens of delta 5.
- gate-sdk/SPEC.md §The non-gate arm's list of the members that print the error document gains `--emit test-scope-plan`, the one `Arm::Emit` among them.
- `native/src/since_base.rs`'s tests gain the head-commit `changed` over a scratch repository.

## Producers and consumers

- **The plan.**
  - Producer: the arm, at a caller's plan step, fed a metadata document the caller made at the head checkout.
  - Deployed: the orchestrator adopter's test step *(inferred: its configuration is out of tree and was relayed by the lead)*.
  - Consumer: that caller's dispatcher. It reads `contract`'s major, then `stages` in order: each unit's `args` to dispatch, or the scoped stage's `omitted` reasons to log in their place, `reason` with `path` or `of` for its log, the full stage as the step that decides the run, and `inputs` as the plan's provenance. It records the scoped stage as its own step, and `unscoped` in its log.
  - In tree, the arm's unit tests read every key (delta 6).
- **`inputs.base`, `inputs.head`, `inputs.metadata`.** Producer: the head-commit corpus's resolution (delta 1) and the arm's digest of the bytes it read (delta 4). Consumer: the caller, which can hold the plan to the commits and the document it fed *(inferred: the caller's own check, out of tree)*.
- **The error document.** Producer: the arm at exit 2 or 3. Consumer: the caller, which reads the status and then `error`. A refused plan never scopes, so a fault cannot shorten a run: the caller's remaining step is the full suite.
- **`--head`.** Producer: the caller, naming the commit its checkout holds. Consumer: `since_base::resolve` (delta 1), whose head commit feeds `changed`, the manifest check of delta 2, and `inputs.head`.
- **`--root`.** Producer: a caller whose workspace sits below the repository's top. Consumer: the member mapping, the path classes and the manifest check (deltas 2 and 3).
- **`unscoped`, `omitted`.** Producer: the path classes of delta 3, read over the corpus's changed paths. Consumer: the caller's log and its scoped step; in tree, the arm's unit tests and the rules test (delta 5).
- **The published contract.** Producer: the commit that changes the renderer, landing the goldens with it. Consumers: the module's golden and rules tests (delta 5), and outside callers through the site, who test a strict reader against `malformed/`.
- **Point 2, roster-holding readers.** The arm lands in the arm table, whose unit test resolves each row to a file with a test module, and in the binary's no-subcommand roster and the `no_such_arm` family, which are both derived from the table. It also lands in evidence-kit/README.md's tools sentence and §Producers and consumers. The mode lands in gate-sdk/SPEC.md §The since-base corpus. Roster probe: `git grep -n -e 'baseline-claims' -e 'since_base::resolve' -e 'since-base reader' -- ':!docs/posts'` over the tracked tree, which names every surface that lists an evidence-kit emit arm or calls the corpus. `native/src/emit/baseline_claims.rs` is that arm's own file, and `scripts/measured-claims.sh` and `scripts/claim-classes.sh` name it as a measured-claims command; none of the three lists an arm roster, so none moves.
- **Point 5, narrowing.** None. The corpus's existing readers pass no head and read as today.
- **Point 6, every member.** None. The arm obliges no corpus.

## Existing sections updated

Roster probe: `git grep -n -e 'baseline-claims' -e 'since_base::resolve' -e 'since-base reader' -- ':!docs/posts'` over the tracked tree.

- gate-sdk/SPEC.md §The since-base corpus — the head-commit paragraph and its reason (delta 1).
- `native/src/since_base.rs`: `resolve`'s head argument, `Base`'s head, `changed`'s second tree, and its tests (deltas 1 and 6). The `resolve` calls in `native/src/emit/stale_literals.rs` and `native/src/gates/migration_guard.rs` pass no head (delta 1).
- evidence-kit/SPEC.md §The test-scope plan, new (deltas 2, 3, 4 and 5).
- evidence-kit/SPEC.md §Producers and consumers — the plan, its inputs, its error document and its contract (delta 6).
- gate-sdk/SPEC.md §The non-gate arm — the error-document member list (delta 6).
- evidence-kit/README.md — the tools sentence (delta 6).
- `native/src/emit/test_scope_plan.rs`, new, and the arm-table row in `native/src/emit/mod.rs` (deltas 2, 3, 4, 5 and 6).
- `docs/contracts/test-scope-plan/v1/`, new (delta 5).
- `docs/gate-sdk/SPEC.md`, `docs/evidence-kit/SPEC.md` and `docs/evidence-kit/README.md`, the generated mirrors (all deltas).

## Retired spellings

- None — the change adds an arm, a corpus mode and a contract, and retires no name.

## Definition of Done

- [ ] **Causal completeness** — every point of canon-kit/SPEC.md §The causal-completeness check holds for each new state, event, interface and obligation.
- [ ] **Instruction surfaces: instruction only** — the README line carries the arm's shape, never its grounds.
- [ ] **Merged with no information lost** — each addition re-phrases the canonical-spec text it refines rather than appending to it; the merged spec reads as one document a reader who never saw the amendment can use alone.
- [ ] **Amendment deleted** — this file removed on merge; none remain for the component (`ls evidence-kit/SPEC-*.md`).
- [ ] **Removals propagated** — `## Retired spellings` holds.
- [ ] **Deployed and run** — one live run on this repo: `cargo metadata --format-version 1 --locked --offline --no-deps --manifest-path native/Cargo.toml`, fed to `bash gate-sdk/bin/run-gates.sh --emit test-scope-plan --root native -` with a `--base` behind a commit that touches `native/src`. It prints a plan whose scoped stage names `checkwright-gates` with reason `changed`, and whose `inputs.metadata` equals the SHA-256 of the bytes fed.
- [ ] **Entry moved** — `test-scope-plan` moves to Done before the drain stage, in the commit that lands the merge.
- [ ] **Gaps filed** — cross-component gaps discovered during the work filed as debt tasks (a build-time causal gap is resolved that session, not deferred).
