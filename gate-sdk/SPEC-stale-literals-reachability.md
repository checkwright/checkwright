# SPEC amendment: stale-literals-reachability

Pairs `stale-literals-reachability`. gate-sdk/SPEC.md §The since-base corpus' `--emit stale-literals` lists a test line asserting a removed literal wherever in the tree that test lives. In a Rust workspace a literal removed from one crate then lists tests of crates that cannot reach it. An adopter's own lint scopes the list by crate reachability. This amendment adds an opt-in reachability scope, off by default: given the workspace's `cargo metadata` document, a removed literal lists only the tests of crates that reach the crate it was removed from.

**Direction (the entry's deliverable and the lead's direction, scope, not a ruling):** an opt-in reachability scope reading the workspace dependency graph, `cargo metadata` where present, off by default; a literal removed from crate A never lists a test of crate B that cannot reach A.

**What the tree does today**, each bullet with the probe that settles it:

- The arm takes `--base` and `--tools` and nothing else; every changed fragment is matched against every test line. Probe: `git grep -n "USAGE\|fn listed" -- native/src/emit/stale_literals.rs`.
- A changed fragment carries its source sites, path and line, so a fragment knows the files it was removed from. Probe: `git grep -n "type Site" -- native/src/emit/stale_literals.rs`.
- evidence-kit's `--emit test-scope-plan` already reads `cargo metadata --format-version 1 --no-deps` strictly, from a file or stdin, into members with directories and typed internal edges, with `--root` placing the workspace in the repository; the caller runs cargo and the arm runs none. Probe: `git grep -n "fn workspace\|fn owner\|fn root_of\|enum EdgeKind" -- native/src/emit/test_scope_plan.rs`.

## What changes

### (1) The scope {design-bearing} {user-facing: the entry's deliverable, an opt-in `--metadata` scope on `--emit stale-literals`}

**Not yet applied.** gate-sdk/SPEC.md §The since-base corpus: the arm's signature becomes **`--emit stale-literals [--base <ref>] [--tools <dir>] [--metadata (<file> | -) [--root <dir>]]`**, and after the `--tools` bullet it gains:

> - **`--metadata` scopes the list by crate reach.** Without it the arm reads the whole tree as one scope, its default. With it, the arm reads the output of `cargo metadata --format-version 1 --no-deps` from `<file>`, or from stdin for `-`, under the validation rules and the `--root` placement of evidence-kit/SPEC.md §The test-scope plan, each member's directory holding a `Cargo.toml` in the working tree rather than a head commit. The caller runs cargo, under its own pinning flags; the arm runs none. A document breaking a rule is exit 3 naming the rule, and `--root` without `--metadata` refuses at exit 2.
> - **A file's crate** is the member whose directory is the file's deepest prefix at a component boundary, that section's owner rule. A file under no member has no crate.
> - **A crate reaches** itself, each member it has an internal edge to of any kind, and, from those, each member reached through `normal` and `build` edges alone. A `dev` edge reaches one hop: a crate's tests build against its own dev-dependencies, never against theirs.
> - **The scoped match.** A test line is listed against a changed fragment only where the test file's crate reaches the crate of one of the fragment's source sites. A source site or a test file with no crate scopes nothing, so it matches as it does unscoped, and so does a `--tools` file. The record's source site is the first, by path and line, among the sites the test's crate reaches.
> - A fragment some non-test working-tree line still holds stays no change, wherever that line lives: the scope narrows the list, never the changed set.
> - **Why opt-in.** The scope needs a document only a toolchain run produces, and the adopter constraints assume no toolchain, so the unscoped read stays the default and a Rust consumer passes the document where it has one.
> - **Why the caller runs cargo.** The test-scope plan's ground: the toolchain, the lockfile and the network are the caller's to pin.

The honest limit gains: reach is the manifest graph, so a test reading another crate's output at run time, through a spawned binary or a fixture file, is out of the scoped list, and a consumer relying on such a test leaves `--metadata` off.

The member reader and the owner rule move out of `native/src/emit/test_scope_plan.rs` into a module both arms call, so the document is read by one reader; the head-commit `Cargo.toml` check stays the plan's, and stale-literals checks the working tree. `stale_literals.rs` parses the two flags, reads the document, and filters each test line's candidate sites by reach before `listed` picks the first.

### (2) The cases {mechanical}

**Not yet applied.** The arm has no shell test today; its cases are `native/src/emit/stale_literals.rs`' unit tests. They gain, over an in-test `cargo metadata` document, a workspace of crates A and B with no edge, plus a crate C with a `normal` edge to A and a crate D with a `dev` edge to C, the reach walk and the scoped match tested as functions:

- unscoped, a literal removed from A lists the matching tests in A, B, C and D, as today;
- with `--metadata`, the same literal lists A's, C's and D's (D through its one `dev` hop to C, then C's `normal` edge to A) and never B's;
- a crate E with a `dev` edge to D lists nothing: the second `dev` hop does not reach;
- a source file under no member, and a `--tools` file, each listed as unscoped;
- a document with a member outside `workspace_root` at 3, and `--root` without `--metadata` at 2, each through `emit`.

The document is hand-written in the test, so the cases run where no cargo is installed. The shared reader keeps the test-scope plan's existing validation tests, moved with it.

## Producers and consumers

- **The metadata document.** Producer: the caller's `cargo metadata --format-version 1 --no-deps`. Consumers: `--emit test-scope-plan` and, new, `--emit stale-literals`, through one reader.
- **A crate's reach set.** Producer: the reach walk over the internal edges. Consumer: the scoped match alone.
- **Point 2, roster-holding readers.** The arm's usage line, the arm table's grammar row and gate-sdk/SPEC.md's signature. Probe: `git grep -n "emit stale-literals" -- . ':!TASK-QUEUE.md' ':!.workflow' ':!docs/posts' ':!CHANGELOG.md'`.
- **Point 5, narrowing.** None at the default: without `--metadata` the list is today's. With it the list narrows to reachable tests, the caller's own selection.

## Existing sections updated

Roster probe: `git grep -l "emit stale-literals\|fn workspace(" -- . ':!TASK-QUEUE.md' ':!.workflow' ':!docs/posts' ':!CHANGELOG.md'`.

- `gate-sdk/SPEC.md` §The since-base corpus — the signature, the scope bullets and the honest limit (delta 1).
- `evidence-kit/SPEC.md` §The test-scope plan — one sentence: its document reader and owner rule are shared with `--emit stale-literals` (delta 1).
- `native/src/emit/stale_literals.rs` — the flags, the scoped match and the tests (deltas 1 and 2).
- `native/src/emit/test_scope_plan.rs` — the reader moved out, its callers unchanged (delta 1).
- A shared module under `native/src/` holding the member reader and the owner rule (delta 1).
- The reader's validation tests, moved with it from `test_scope_plan.rs` (deltas 1 and 2).
- `docs/gate-sdk/SPEC.md`, `docs/evidence-kit/SPEC.md` — the generated mirrors (delta 1).
- `docs/llms-full.txt` — the generated projection, regenerated with `--emit llms --write` (delta 1).

## Retired spellings

<!-- retired-spelling-exempt: a dated release post records the signature the arm shipped with, history the build leaves standing -->
- `--emit stale-literals [--base <ref>] [--tools <dir>]` — the arm's signature, which gains the scope flags (delta 1).

## Definition of Done

- [ ] **Causal completeness** — every point of canon-kit/SPEC.md §The causal-completeness check holds for each new state, event, interface and obligation.
- [ ] **Instruction surfaces: instruction only** — the usage line states the flags alone.
- [ ] **Merged with no information lost** — the document's validation rules stay stated once, in evidence-kit/SPEC.md §The test-scope plan, and the since-base corpus cites them.
- [ ] **Amendment deleted** — this file removed on merge (`ls gate-sdk/SPEC-*.md`).
- [ ] **Removals propagated** — `## Retired spellings` holds, and `check-amendment-retired-spelling` runs green.
- [ ] **Entry moved** — `stale-literals-reachability` moves to Done before the drain stage.
- [ ] **Gaps filed** — cross-component gaps discovered during the work filed as debt tasks (a build-time causal gap is resolved that session, not deferred).
