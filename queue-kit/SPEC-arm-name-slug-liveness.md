# SPEC amendment: arm-name-slug-liveness

Pairs `arm-name-slug-liveness`. queue-kit/SPEC.md §check-queue-slug-liveness assertion B reds a retired slug whose name is no tracked file's stem, so a slug naming a shipped non-file artifact, a gate-binary arm such as the JUnit parse arm, reds its own current citations at its Done move. This amendment widens the shared live-name test, §The queue-edges arm's, to read the gate binary's arm table beside the tracked listing, so a slug that shipped as an arm's name is current prose as a file's is.

**Direction (the entry's deliverable, scope, not a ruling):** design-pending between two routes: either the live-name test also reads the gate binary's arm table, or scope refuses a slug equal to a shipped name; with its fixture. Scope recommends the first; this amendment settles it, on the grounds in delta 1.

**What the tree does today**, each bullet with the probe that settles it:

- Assertion B's live-name test is the queue-edges arm's, the tracked listing's stems alone. Probe: `git grep -n "The live-name test is the queue-edges arm's" -- queue-kit/SPEC.md`.
- The queue-edges arm states the under-claim: a live name that is no file's own stem is unmarked. Probe: `git grep -n "under-claims" -- queue-kit/SPEC.md`.
- One function holds the test for both readers. Probe: `git grep -n "name_live_at" -- native/src`.
- The binary resolves an arm name through one predicate over three tables: the top-level flags, the `--emit-` arm table and the gate table, the last keyed by bare gate name. The two spellings the live-name test tries, `--<slug>` and `--emit-<slug>`, reach the first two only; a slug equal to a gate's name is live through its declaration's file stem already. Probe: `git grep -n -A 2 "fn known_arm" -- native/src/main.rs`.
- `--emit <name>` is spelled `--emit-<name>` in the arm table. Probe: `git grep -n '"--emit-parse-junit"' -- native/src/emit/mod.rs`.

## What changes

### (1) The live-name test reads the arm table {design-bearing} {user-facing: a retired slug equal to a gate-binary arm's name renders as name-live and no longer reds its citations}

**Not yet applied.** queue-kit/SPEC.md §The queue-edges arm's retired-name paragraph is re-phrased from *A target whose slug is the basename…* on:

> A target's name is **live** where it shipped as current mechanism: as the basename, less its final extension, of a tracked file, or as the name of an arm of the gate binary, `<slug>` resolving as the arm `--<slug>` or `--emit <slug>`. A live target renders as `<slug> (<N> inbound, retired — name live at <where>)`. `<where>` is the first such file in tracked order, a further file match noted as `(+<M>)`, or, with no file match, `arm --emit <slug>` or `arm --<slug>`. The inputs are the tree listing and the binary's own arm table, not a curated roster, on the ground §The tag algebra gives for the `[surface:]` value set. The test **under-claims**: a live name that is neither a file's own stem nor an arm, a consumer's own shipped command or a published package, is unmarked. It adds evidence and filters nothing.
>
> - **Why widen the test, not refuse the slug at scope.** A refusal at scope needs the same arm-table read to know the name is shipped, and then forbids the natural name for the entry that ships the arm, so every such entry is respelled at birth instead of its citations at death. The arm table is the binary's, which every kit runs on, so reading it costs no kit dependency.

§check-queue-slug-liveness assertion B's live-name sentence is re-phrased: *The live-name test is the queue-edges arm's: a slug that shipped as a tracked file's name or a gate-binary arm's is current prose, not a pointer.* Its opening sentence's *whose name is no tracked file's stem* becomes *whose name is not live (§The queue-edges arm)*.

`native/src/queue.rs`' `name_live_at` keeps its file read and gains the arm read through the binary's one arm predicate, `known_arm` in `native/src/main.rs`, tried as `--<slug>` and `--emit-<slug>`; the predicate is not copied. `native/src/emit/queue_edges.rs` renders the arm form, and `native/src/gates/queue_slug_liveness.rs` reads the widened result unchanged.

### (2) The cases {mechanical}

**Not yet applied.** `check-queue-slug-liveness`' `good/` gains a retired slug named after a shipped `--emit` arm, `knob-roster`, cited bare in a governed surface, which passes; its `bad/` is unchanged, a retired slug naming no file and no arm still red. The crate's unit tests hold the three outcomes of the test: a file stem, an `--emit` arm and a top-level flag each live, and a name neither is not. The queue-edges arm's test gains the `arm --emit <slug>` rendering. queue-kit/SPEC.md §check-queue-slug-liveness' pair paragraph names the new case.

## Producers and consumers

- **The arm table.** Producer: the gate binary's top-level flags and `--emit-` table, through `known_arm`. Consumers: the live-name test, and through it assertion B and the queue-edges rendering.
- **Point 2, roster-holding readers.** The two readers of `name_live_at`, `queue_edges.rs` and `queue_slug_liveness.rs`, both named by the probe above; no other surface restates the live-name test. Probe: `git grep -n "name live at" -- . ':!TASK-QUEUE.md' ':!.workflow' ':!docs/posts'`.
- **Point 5, narrowing.** Assertion B reds less: a retired slug equal to an arm's name no longer reds its citations. The admitted names are the binary's own shipped arms, the same class of evidence as a tracked file's stem.

## Existing sections updated

Roster probe: `git grep -ln "live-name test\|name live at" -- . ':!TASK-QUEUE.md' ':!.workflow' ':!docs/posts' ':!CHANGELOG.md'`.

- `queue-kit/SPEC.md` §The queue-edges arm — the retired-name paragraph and its ground (delta 1).
- `queue-kit/SPEC.md` §check-queue-slug-liveness — assertion B's opening and live-name sentences, and the pair paragraph (deltas 1 and 2).
- `native/src/queue.rs` — the arm read in `name_live_at` and its unit tests (deltas 1 and 2).
- `native/src/emit/queue_edges.rs` — the arm rendering (delta 1).
- `queue-kit/gate-tests/check-queue-slug-liveness` — the arm-named case (delta 2).
- `docs/queue-kit/SPEC.md` — the generated mirror (all deltas).
- `docs/llms-full.txt` — the generated projection, regenerated with `--emit llms --write` (delta 1).

## Retired spellings

- None — the file-stem test stands, and the arm read is added beside it.

## Definition of Done

- [ ] **Causal completeness** — every point of canon-kit/SPEC.md §The causal-completeness check holds for each new state, event, interface and obligation.
- [ ] **Instruction surfaces: instruction only** — no instruction surface restates the live-name test.
- [ ] **Merged with no information lost** — the test, its two inputs and the route's ground are stated once, in §The queue-edges arm.
- [ ] **Amendment deleted** — this file removed on merge (`ls queue-kit/SPEC-*.md`).
- [ ] **Removals propagated** — `## Retired spellings` holds, and `check-amendment-retired-spelling` runs green.
- [ ] **Entry moved** — `arm-name-slug-liveness` moves to Done before the drain stage.
- [ ] **Gaps filed** — cross-component gaps discovered during the work filed as debt tasks (a build-time causal gap is resolved that session, not deferred).
