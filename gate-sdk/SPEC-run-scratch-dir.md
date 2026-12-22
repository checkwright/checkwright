# SPEC amendment: the run scratch has a directory knob of its own

Amends **gate-sdk/SPEC.md** §Layout and configuration, §run-gates and §run-gate-tests for queue entry `run-scratch-dir-knob`, so that a consumer can put a run's throwaway scratch on another filesystem and leave everything the tmp dir keeps where it is.

A run writes two kinds of file under `GATE_SDK_TMP_DIR`. The run scratch, `checkwright-run.<pid>` with every member's private `TMPDIR` in it, lives for one run and can be gigabytes. The rest is kept between runs: journals, liveness records, the timings file, the crate-arms cache, and the scratch path rendered into clauses. One knob holds both, so putting the first on tmpfs puts the second there too.

**Stage decisions:**

- **The knob moves the run scratch and nothing else.** The arms that build trees of their own under the tmp dir, `--upgrade-smoke`, `--run-config-variant` and the foreign-run and foreign-shell arms, keep them there. They are not part of a battery.
- **Its default is the tmp dir's value**, so nothing moves until a consumer sets it.
- **The kit does not choose tmpfs.** The section's argument for a repo-local scratch, that a tmpfs holds it in memory, stands for the default, and a consumer who prefers memory to device writes now says so.
- **A run scratch outside the tmp dir is private to its user.** A consumer will name a directory on a shared mount, and the name `checkwright-run.<pid>` can be guessed.

## What changes

### (1) `GATE_SDK_RUN_SCRATCH_DIR` holds the run scratch {design-bearing} {user-facing: lead decision, 2026-12-22, that this knob be split out and taken with its default unchanged}

A row in `native/src/knobs/gate_sdk.rs` beside `GATE_SDK_IMPACT_DIR`, with the same shape: derived from `GATE_SDK_TMP_DIR`, declaring the root. Every holder of a run scratch reads it in place of the tmp dir: the runner, the git hooks, `--run-gate-tests`, `--run-guard-tests`, `--guard-verdict --sandbox`, `--run-index-tests` and `--run-front-end-parity`. Each declares it. The runner, `--run-gate-tests` and `--guard-verdict` keep declaring `GATE_SDK_TMP_DIR`, for the timings file, the case pin and the log. The other four stop declaring it where nothing else in them reads it.

§Layout and configuration gains a bullet after `GATE_SDK_TMP_DIR` (**Not yet applied**):

> - `GATE_SDK_RUN_SCRATCH_DIR` (default `GATE_SDK_TMP_DIR`'s value), the directory a run makes its run scratch in, and so every member's private `TMPDIR` (§run-gates). It moves nothing else the tmp dir holds. A relative value resolves as `GATE_SDK_IMPACT_DIR`'s does, and the directory ignores itself as the tmp dir does, so name one of its own, `/dev/shm/checkwright` say, rather than a shared temp dir itself.

§run-gates, **Per-gate scratch isolation**: "is `checkwright-run.<pid>` under `GATE_SDK_TMP_DIR`, absolutized at the invoker's root, and the tmp dir is made with its self-ignoring `.gitignore` where it is absent" reads (**Not yet applied**) "is `checkwright-run.<pid>` under `GATE_SDK_RUN_SCRATCH_DIR`, absolutized at the invoker's root, and that directory is made with its self-ignoring `.gitignore` where it is absent".

The bullet on where the scratch is reads (**Not yet applied**): "The scratch is **absolute**, because a child's working directory is its own and a relative `TMPDIR` silently resolves somewhere else inside one. It is **repo-local by default**, because a member's temporaries are the run's scratch, and a tmpfs would hold them in memory. A consumer who would rather spend memory than device writes points `GATE_SDK_RUN_SCRATCH_DIR` at one. The run scratch is removed on the way out, so a battery leaves the directory's file set as it found it, the directory itself excepted where the run made it."

The holders bullet's "declaring `GATE_SDK_TMP_DIR`" reads "declaring `GATE_SDK_RUN_SCRATCH_DIR`" (**Not yet applied**). §git-hook's sentence on what roots the run scratch, guard-kit/SPEC.md's sandbox bullet and two rosters, and context-kit/SPEC.md's index-test roster, name the knob their arm now reads.

### (2) A run scratch outside the tmp dir is made private {design-bearing} {user-facing: the queue entry's "made private to its user", and the exclusive create under the default accepted, lead decision, 2026-12-22}

The run scratch itself is created exclusively, once a leftover of the same name is removed: a name that still exists is refused at exit 3, naming it, where today a directory another user made there would be used. Where the resolved knob differs from the resolved tmp dir, it is also made mode 700 on a Unix host. Under the default its mode is what it is now.

§run-gates gains after the bullet delta 1 rewrites (**Not yet applied**): "**The run scratch is created exclusively**, so a name another user made first is refused at exit 3 and nothing is written there. Outside the tmp dir it is also mode 700, since its base may be a mount every user writes to."

### (3) A walk prunes the run-scratch directory too {mechanical} {user-facing: the queue entry's "every walk prunes its directory", lead decision, 2026-12-22}

`Descent::at` in `native/src/walk.rs` holds the resolved tmp dir. It also holds the resolved run-scratch directory where that differs and lies under the walk's root. Otherwise an in-tree directory under an unpruned name would let one member walk another's live scratch, the failure the tmp-dir prune exists to stop.

§Layout and configuration's paragraph **Every crate walk prunes the resolved directory by path** says "the resolved directory" and "an in-tree tmp dir". It reads (**Not yet applied**) "**Every crate walk prunes the resolved directory by path**, and the resolved `GATE_SDK_RUN_SCRATCH_DIR` with it, whatever their names", and "an in-tree scratch dir under an unpruned name", with "a walk rooted inside either".

### (4) The fixture runner pins both {mechanical}

`--run-gate-tests` hands a case invocation `GATE_SDK_TMP_DIR` absolutized at the invoker's root. It hands `GATE_SDK_RUN_SCRATCH_DIR` the same way, because a relative value in the environment would otherwise resolve inside the tracked fixture directory the case runs in.

§run-gate-tests: in the paragraph on the write side, "`GATE_SDK_TMP_DIR` is absolutized" reads "`GATE_SDK_TMP_DIR` and `GATE_SDK_RUN_SCRATCH_DIR` are absolutized" (**Not yet applied**). The next paragraph's "one exported value" reads "an exported value per knob", and "any member that declares `GATE_SDK_TMP_DIR`" reads "any member that declares either".

### (5) The honest limits {mechanical} {user-facing: follows delta 1, whose limits it states, lead decision, 2026-12-22}

§run-gates' **Honest limits** bullet: "A reset that empties the tmp dir mid-run removes a live run scratch" reads (**Not yet applied**) "A reset that empties the tmp dir mid-run removes a live run scratch that lies in it", and "Pointing `GATE_SDK_TMP_DIR` outside the mount moves the run scratch" reads "Pointing `GATE_SDK_RUN_SCRATCH_DIR` outside the mount moves the run scratch". It gains: "A killed run's leftover outside the tmp dir is reclaimed by nothing of the kit's, since the stage reset and the session sweep read the tmp dir alone. A mount without room fails the member that fills it, and one mounted `noexec` fails a member that runs a file from its own temp dir."

§run-gates' paragraph on a registry with no vendored kit says a run writes nothing into the checkout with `GATE_SDK_SARIF_FILE` and `GATE_SDK_TMP_DIR` outside it. It gains (**Not yet applied**) "and no `GATE_SDK_RUN_SCRATCH_DIR` set inside it". §unregistered-report's sentence on the directory a run makes (**The arm writes only its scratch.**) names the new knob beside the tmp dir.

The runner's `--help` names the knob beside the timings line: the run's throwaway scratch lands in `$GATE_SDK_RUN_SCRATCH_DIR`, by default `GATE_SDK_TMP_DIR`.

### (6) Cases and the declaration {mechanical}

- The runner's unit test `the_run_scratch_roots_under_the_tmp_dir_and_heads_each_childs_ceiling` runs over a base apart from the tmp dir too, and holds the mode there. A sibling test plants an undeletable name and expects the refusal.
- `a_walk_prunes_the_resolved_tmp_dir_by_path_and_not_by_name` gains a run-scratch directory under a name of its own, pruned by path, with its namesake elsewhere walked.
- `gate-sdk/gate-tests/run-gate-tests.test.sh`'s ceiling case runs a second time with the knob set apart: the run scratch lies there and is gone after, and the case's `GATE_SDK_TMP_DIR` is unmoved.
- `gate-sdk/gate-tests/run-locators.test.sh`, or a case beside it, runs an unfiltered battery with the knob set to a directory outside the tree. The member's `TMPDIR` lies there, `gate-timings.txt` lies in the tmp dir, and the directory holds only its `.gitignore` after.

`.workflow/release-declarations.md` gains a behavior bullet in the building commit (§upgrade-smoke), naming the knob, what it moves and does not, and the unchanged default.

## Producers and consumers

- **The knob.** Producer: the consumer's `gate-sdk-config.knobs` or environment, else the row's derivation. Consumers: the seven holders of delta 1, read from `git grep` over `native/src` for `run_scratch(` and `run_scratch_in(`, the walk's descent (delta 3) and the fixture runner's pin (delta 4).
- **What stays on `GATE_SDK_TMP_DIR`.** Every other reader that grep finds for the tmp dir's name: the hooks, the stage-entry arm, the journal, the crate-arms cache, the dispatch-entry gate, the clause renderer, the arms named under the stage decisions and the rows other kits derive from it.
- **Observed.** `check-fence-run` and `--run-guard-tests` pass with their whole scratch on a tmpfs, run on 2026-12-22 by pointing `GATE_SDK_TMP_DIR` there. The full battery there is inferred; the building session runs it once.

## Existing sections updated

- `gate-sdk/SPEC.md` §Layout and configuration — the new bullet (delta 1) and the prune paragraph (delta 3).
- `gate-sdk/SPEC.md` §run-gates — the isolation bullets (deltas 1 and 2), the honest limits and the no-kit paragraph (delta 5).
- `gate-sdk/SPEC.md` §run-gate-tests — the write-side pin (delta 4); §git-hook — the roster sentence (delta 1).
- `gate-sdk/SPEC.md` §unregistered-report — the scratch sentence (delta 5).
- `guard-kit/SPEC.md` §Testing and §guard-verdict — the sandbox bullet and the rosters (delta 1).
- `context-kit/SPEC.md` §Testing — the index-test roster (delta 1).
- `native/src/knobs/gate_sdk.rs` — the row (delta 1).
- `native/src/runner.rs` — the maker, the runner's read, its roster and the help (deltas 1, 2 and 5).
- `native/src/emit/git_hook.rs`, `native/src/emit/run_gate_tests.rs`, `native/src/emit/run_guard_tests.rs`, `native/src/emit/run_index_tests.rs`, `native/src/emit/guard_verdict.rs` and `native/src/emit/front_end_parity.rs` — the reads and rosters (deltas 1 and 4).
- `native/src/walk.rs` — the descent and its test (deltas 3 and 6).
- `gate-sdk/gate-tests/` — the cases (delta 6).
- `.workflow/release-declarations.md` — the behavior bullet (delta 6).
- `docs/gate-sdk/SPEC.md`, `docs/guard-kit/SPEC.md` and `docs/context-kit/SPEC.md` — the generated mirrors, regenerated by the command their freshness gate prints (all deltas).

## Retired spellings

- None — the knob is new, and `GATE_SDK_TMP_DIR` keeps its name and every other use.

## Definition of Done

- [ ] **Causal completeness** — every point of canon-kit/SPEC.md §The causal-completeness check holds for the new knob.
- [ ] **Merged with no information lost** — every replaced sentence re-phrased in place, none appended beside the one it corrects.
- [ ] **Default unchanged** — with the knob unset, a battery writes where it wrote before, and the tmp dir's file set after it is the same.
- [ ] **Nothing else moves** — with the knob set, the journals, the liveness records, the timings file, the crate-arms cache and the rendered clause path stay under `GATE_SDK_TMP_DIR`.
- [ ] **On a tmpfs** — one full battery run with the knob on a tmpfs, its verdict the same as without.
- [ ] **Behaviour pinned** — every case of delta 6 passes.
- [ ] **Declared** — the behavior bullet lands in the building commit.
- [ ] **Entry moved** — `run-scratch-dir-knob` moved to Done in a stage before the drain stage.
- [ ] **Amendment deleted** — this file removed on merge (`ls gate-sdk/SPEC-*.md`).
- [ ] **Removals propagated** — no spelling retired.
- [ ] **Gaps filed** — cross-component gaps found during the work filed through `--emit file-gap`.
