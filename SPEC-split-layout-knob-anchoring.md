# SPEC amendment: knob rows declare their anchor

Amends `gate-sdk/SPEC.md` §Layout and configuration and §The workflow directory, `drift-kit/SPEC.md` §Layout and configuration (`DRIFT_KIT_METRIC_DIR`), `queue-kit/SPEC.md` (`QUEUE_KIT_ROADMAP_FILE`), `lifecycle-kit/SPEC.md` (`LIFECYCLE_KIT_PERMANENT_SURFACE_GLOBS`) and `guard-kit/SPEC.md` §Layout and configuration (`GUARD_KIT_SCRATCH_DIRS`), for queue entry `split-layout-knob-anchoring`.

A designation resolves the layout against the configuration root, but only a hand-kept list of four rows and per-site wrappers carry that anchoring. The queue, the roadmap page and the metric directory still read the subject tree, and the rows already anchored break their own readers: a tree designated to its own toplevel reds 11 of 187 gates. This amendment adds one declaration on the knob row, one resolver step that applies it, and one fold for every reader that brings an anchored value back to the subject tree.

**Rulings at this stage, the lead's on the questions this stage asked:**

- *An explicit designation wins, and with none nothing changes.* Every anchoring below is the identity where nothing designates a project.
- *The harness's project-directory variable is never a designation.*
- *Glob rosters and corpus files stay subject-relative*, except where this amendment argues otherwise for a reader. None is argued.
- *The fold covers the rows already anchored as well.* Every reader of the workflow, tmp, tests and kit-dir rows folds, and a binding test holds a tree designated to its own toplevel to the undesignated tree's verdicts and `--for` selection. Those 11 reds are a defect in the shipped release that a split-layout adopter meets on designating, so the second batch is not optional.
- *Rule `bounded_write`'s clause (b) stays at the session's toplevel.* The auto-allow grant is not widened. Only the knob's wording is corrected (delta 6).
- *A declaration on the row replaces the `ROOT_ANCHORED` list and the per-site wrappers.*

**Stage decisions, inside the ruled envelope:**

- *The roadmap page anchors with the queue.* It projects the queue's tags, and its link to the queue is relative between the two, so a page left in the subject tree would link across repositories.
- *Every metric row anchors at the root.* Capture keeps its main-checkout rule where nothing designates a project. Under a designation the value is absolute before `walk::capture_path` reads it, and an absolute value is used as written.
- *The gates directory and the knob-file locators keep their anchoring, and no row declaration replaces it.* They are read before any row, because they locate the files the rows come from.

**Two build batches, both on the judgment tier.** B3a covers deltas 1–4: the declaration, the resolver, the fold and the queue, roadmap and metric families. B3b covers deltas 5 and 6: the folds for the layout rows already anchored, which the self-designation oracle finds, the binding test, and the guard wording.

## What changes

### (1) A knob row declares its anchor, and the resolver anchors last {design-bearing} {user-facing: the lead's ruling on the questions this stage asked, that a declaration on the row replaces the list and the wrappers and that nothing changes without a designation}

`gate-sdk/SPEC.md` §Layout and configuration. The paragraph headed **The configuration root resolves the layout, and the subject tree keeps the corpus** is replaced by (**Not yet applied**):

> **The configuration root resolves the layout and the project's state, and the subject tree keeps the corpus.** A row declared root-anchored joins a relative value onto the designated directory. That directory is never a repository, so a project whose tooling sits in a subdirectory names that subdirectory.
>
> - *The layout* is the gates directory, its registry, manifests and knob files, each kit's knob-file locators, the kit set, `GATE_SDK_ROOT`, the tests, workflow and tmp directories, and the runner's `--gates-dir`.
> - *The project's state* is the queue file, its roadmap page, the metric directory, and every scalar row derived from a root-anchored row.
> - *The subject tree* keeps the corpus walks, `git ls-files`, the index, HEAD and the hooks' git directory. Every other path knob, a glob roster or a corpus file, stays relative to the subject tree.
>
> A root-anchored value that a reader uses against the subject tree is folded first (below). The front ends are unedited, since the crate anchors the relative `--gates-dir` and `GATE_SDK_ROOT` a stub passes. A split layout sets `GATE_SDK_NATIVE_BIN` absolute, because the stub resolves the binary in the subject tree before the binary reads any designation.
>
> **The anchor is declared on the knob row.** Each row names its base: the subject tree by default, or the configuration root. The resolver derives every value from its inputs as spelled, then anchors the result if the row declares the root. That covers a scalar value, each word of a words row, and each value of a keyed row. An indexed row is a glob roster and never declares the root. It reads as spelled only a glob roster's input and the queue seed of `LIFECYCLE_KIT_PERMANENT_SURFACE_GLOBS`. A derivation that computes a path from a root-anchored input keeps the anchored input: the fixture suites `suites()` derives through `walk::kit_roots_from`, and `DELEGATION_KIT_META_PATHS`, stat or join it against a directory. With no designation, anchoring is the identity. The gates directory and the knob-file locators anchor before any row is read, since they locate the files the rows come from, and so a locator reads anchored.

A relative override of a row derived from `GATE_SDK_TMP_DIR`, `GATE_SDK_IMPACT_DIR` and `GATE_SDK_HOOK_OBSERVE_LOG` among them, resolves under a designation against the configuration root. Undesignated behavior is unchanged. This amends the `GATE_SDK_IMPACT_DIR` bullet's sentence "A relative value resolves against the repository root" in the same section, which gains *, or against the configuration root under a project designation*.

In `native/src/knobs/mod.rs`, `Row` gains the anchor field, and the root-anchored rows set it:

- the four layout rows `ROOT_ANCHORED` names today;
- delta 2's rows;
- every scalar row derived from one of these;
- the context reads the hooks wrap today: `CONTEXT_KIT_STATE_FILE`, `CONTEXT_KIT_ENV_PROFILE_FILE`, `CONTEXT_KIT_BRIEF_NUDGES`, `CONTEXT_KIT_BRIEF_FOOTER_FILE`, `CONTEXT_KIT_COMPACT_SPELLINGS_FILE`, `CONTEXT_KIT_CARRY_FILE` and `LIFECYCLE_KIT_STATE_FILE`.

The anchoring moves from `lookup_held`'s per-name test to a single step after `or_default` inside `lookup_held`, and a scalar derivation's `input` reads the spelled value. The readers of a default or of another tree's value (`wire_in_value`, `moved_in`, `at_defaults`) stay unanchored. Because the step applies to every value a row answers, an override and a default alike, a relative override of a derived row is anchored without a wrapper. The per-site wrappers are deleted:

- `hook/session_context.rs` `knobs()`;
- `hook/workflow_state.rs`;
- `hook/carry.rs` `knobs()`;
- `hook/statusline.rs`' queue read.

`gates_dir`, `Kit::layer_path` and `runner.rs`' `--gates-dir` anchoring stay as they are.

Two unit cases cover the declaration:

- Resolved with every default under a designation, a row declares the root exactly when its scalar value lies under the configuration root, so a derived row cannot miss the declaration its input carries.
- No indexed row declares the root.

### (2) The queue, its roadmap page and the metric directory anchor at the root {design-bearing} {user-facing: the entry's deliverable, a split-layout adopter's queue and metric reads landing in the project, under the lead's ruling that a designation wins}

The following rows declare the root:

- `GATE_SDK_QUEUE_FILE` and its five kit rows: `LIFECYCLE_KIT_QUEUE_FILE`, `QUEUE_KIT_QUEUE_FILE`, `EVIDENCE_KIT_QUEUE_FILE`, `DRIFT_KIT_QUEUE_FILE` and `CANON_KIT_QUEUE_FILE`;
- `QUEUE_KIT_ROADMAP_FILE`;
- `DRIFT_KIT_METRIC_DIR` and every row `native/src/knobs/drift_kit.rs` derives under it.

Spec text changes (**Not yet applied**):

- `gate-sdk/SPEC.md` §Layout and configuration: the `GATE_SDK_QUEUE_FILE` bullet gains *root-anchored, under a designation the project's queue*.
- `drift-kit/SPEC.md`: the `DRIFT_KIT_METRIC_DIR` bullet gains *root-anchored with every row derived from it (gate-sdk/SPEC.md §Layout and configuration), so under a designation the project's measurement home*.
- `queue-kit/SPEC.md`: the `QUEUE_KIT_ROADMAP_FILE` bullet's "repo-relative path" becomes *a path relative to the configuration root, anchored with the queue it projects*.
- `gate-sdk/SPEC.md` §The workflow directory: the sentence "An absolute path is used as written" gains *, and under a project designation a root-anchored capture location is absolute by then, the configuration root's*.

State readers read the anchored value and need no edit:

- the queue gates;
- the queue verbs, `--enter-stage` and the evidence arms;
- the metric writers through `walk::capture_path` and `file_survey::anchored_capture`.

`emit/enter_stage.rs`' `repo_anchored` and `file_survey::anchor` then see an absolute value under a designation, and their identity on one is the fix.

`emit/roadmap.rs`' `link_base` takes the page and the queue each as spelled (delta 4's accessor), both relative to the configuration root, so the link stays relative inside the project and is the same with or without a designation. Delta 3's fold spells a value against the subject toplevel and does not apply to it.

Seam cases:

- A native unit case per reader class, under a tree designated to a second repository: a queue read, a queue write through `--queue`, a stamp through `--enter-stage`, a metric append, and the roadmap link.
- The same cases undesignated read the subject tree as before.

### (3) A reader that brings a root-anchored value to the subject tree folds it {design-bearing} {user-facing: the lead's ruling on the questions this stage asked, that a tree designated to its own toplevel behaves as the undesignated tree}

`gate-sdk/SPEC.md` §Layout and configuration gains after delta 1's paragraph (**Not yet applied**):

> **A root-anchored value is folded wherever it is used against the subject tree.** That covers matching it against a staged or `--for` path, expanding it into a couples or covering pattern, naming it to git as a pathspec or a `<rev>:<path>`, and rendering it into a tracked file. The fold spells the value relative to the subject toplevel when it lies under that toplevel. Otherwise the value is read through the repository that holds it. A value outside the subject tree matches no staged path, so a work repository's commit selects no gate coupled only to the project's queue. A tree designated to its own toplevel therefore runs every gate, and selects every `--for` set, as the undesignated tree does.

The fold adopts `spec::toplevel_relative` (`native/src/spec.rs`), which moves beside `walk::anchored` as the crate's single fold. A value outside the subject tree is read through `queue::locate`, which already resolves a file's own repository.

B3a's readers:

- `registry.rs`' `expand_couples`, `knob_paths` and `rooted_paths`;
- `check-task-conservation`'s and `check-lesson-disposition`'s `git show HEAD:<file>`;
- `emit/statistics.rs`' and `emit/queue_flow.rs`' blob reads;
- `check-stage-evidence`'s comparison of the state file's path against the staged paths (a workflow-derived row, so delta 5's class);
- `check-root-tiering`'s first-segment allow;
- `emit/queue_verbs.rs`' `post_check`, which passes the folded value to `--run --for`.

`check-md-line-width` and `check-kit-ref-liveness` already fold or compare by basename, and need no edit.

### (4) Corpus and rendering readers take the spelled value {mechanical}

A reader that treats the queue as a corpus file or a rendered spelling reads the row's spelled value, through an accessor beside `walk::knob_scalar` that build names:

- `check-spec-fence-balance` lints the queue as a corpus member of the subject tree.
- `check-scratch-citation` globs `LIFECYCLE_KIT_PERMANENT_SURFACE_GLOBS`, whose default seeds from the spelled queue value by delta 1's indexed-row rule.
- `native/src/stages.rs` renders the queue and survey-record spellings into the registration block that `check-lifecycle-registration` byte-compares. An anchored value there would write a host path into a tracked file, and the survey-record row anchors at default today, so the accessor serves both.

`lifecycle-kit/SPEC.md`: the `LIFECYCLE_KIT_PERMANENT_SURFACE_GLOBS` bullet's default gains *, the queue file as spelled, a glob over the subject tree* (**Not yet applied**).

### (5) The layout rows' readers fold, held by a binding test {design-bearing} {user-facing: the lead's ruling on the questions this stage asked, B3b not optional}

Every reader of `GATE_SDK_WORKFLOW_DIR`, `GATE_SDK_TMP_DIR`, `GATE_SDK_TESTS_DIR`, `GATE_SDK_KIT_DIRS` and their derived rows that uses the value against the subject tree takes delta 3's fold. The starting roster is the self-designation oracle's red set, from the probe `env GATE_SDK_PROJECT=<own toplevel> bash gate-sdk/bin/run-gates.sh --run` on the spec stage's tree:

- `check-graph`
- `check-kit-roots-dialect`
- `check-lifecycle-registration`
- `check-trajectory-fresh`, whose extractor reads an absolute state path from git
- `check-workflow-tiering`, which joins `./` onto an absolute directory
- `check-merge-attrs`
- `check-close-surfaces`
- `check-release-change-declared`
- `check-provenance-seam`
- `check-delegation-clauses`
- `check-drift-clauses`

Plus the `--for` selection the same probe narrows from 38 gates to 25 for `.workflow/WORKFLOW-STATE.txt`. The roster ends when the probe is green, not when this list is worked through. B3b re-runs the self-designation probe after B3a, and a new red is in scope. The readers it is expected to hit are the context rows' non-hook readers `emit/env_probe.rs` and `emit/always_loaded.rs`, the `CARRY_FILE` declaration in `gates/mod.rs`, and `registry.rs`' `rooted_patterns`.

The binding test has two parts:

- **Selection.** A native unit case expands every registered manifest's couples twice, undesignated and designated to the same toplevel, and asserts the two are equal.
- **Verdicts.** `.github/workflows/gates.yml` runs the full battery a second time after its **full battery** step, with `GATE_SDK_PROJECT` set to the checkout's own toplevel. A verdict that differs reds the binding run.

### (6) `GUARD_KIT_SCRATCH_DIRS`' reading for rule `bounded_write` is stated as clause (b) reads it {mechanical} {user-facing: the lead's ruling on the questions this stage asked, the auto-allow not widened}

`guard-kit/SPEC.md` §Layout and configuration, `GUARD_KIT_SCRATCH_DIRS`: the sentence "An absolute member is read as written everywhere. Rule `scratch_redirect` reads the member as written, rule `bounded_write` reads it against the toplevel, and rule `script_interpreter` reads it both ways from a worktree." is replaced by (**Not yet applied**):

> Rule `scratch_redirect` reads a member as written, and rule `script_interpreter` reads it both ways from a worktree. Rule `bounded_write` reads a relative member against the session's own toplevel, under a project designation too, and bounds no target by an absolute member (clause (b)). A write into the configuration root's scratch from a work repository is therefore no bounded write and falls to the permission decision.

No verdict moves, and `grants.rs`' `bounded()` is unedited.

## Producers and consumers

- **The anchor declaration** (new field). Producer: each kit's row table in `native/src/knobs/`. Consumer: the resolver's anchoring step, the single reader of the field. Its enabling configuration is a designation: `GATE_SDK_PROJECT`, or the marker `--install-hooks --project` writes. Unset, every anchoring is the identity.
- **The fold** (one helper, moved). Producers: the root-anchored values. Consumers: the readers delta 3 names, and those delta 5's probe finds. The roster comes from `grep -rnE '(QUEUE_KIT|LIFECYCLE_KIT|EVIDENCE_KIT|DRIFT_KIT|CANON_KIT|GATE_SDK)_QUEUE_FILE' native/src --include=*.rs` (the survey record's oracle) and the self-designation battery.
- **The spelled accessor** (new). Consumers: delta 4's three readers.
- **The self-designation step** (new CI step). Producer: `gates.yml`. Consumer: the binding run's verdict, read at close by the push watch.
- **Point 5, narrowing.** One selection narrows: in a work repository under a designation, a gate coupled only to a root-anchored value is no longer selected by the work repository's staged paths. Its red condition is unchanged in the project's own commits, where the fold yields the relative path. Clause (b) narrows nothing.

## Existing sections updated

- `gate-sdk/SPEC.md` §Layout and configuration — the paragraph rephrased, the declaration and the `GATE_SDK_IMPACT_DIR` bullet's relative-value sentence (delta 1), the queue bullet (delta 2) and the fold (delta 3).
- `gate-sdk/SPEC.md` §The workflow directory — capture under a designation (delta 2).
- `drift-kit/SPEC.md` §Layout and configuration — `DRIFT_KIT_METRIC_DIR` (delta 2).
- `queue-kit/SPEC.md` §Layout and configuration — `QUEUE_KIT_ROADMAP_FILE` (delta 2).
- `lifecycle-kit/SPEC.md` §Layout and configuration — `LIFECYCLE_KIT_PERMANENT_SURFACE_GLOBS` (delta 4).
- `guard-kit/SPEC.md` §Layout and configuration — `GUARD_KIT_SCRATCH_DIRS` (delta 6).
- `native/src/knobs/mod.rs` and each kit's row table under `native/src/knobs/` — the field, the step, the declarations and the unit cases (deltas 1 and 2).
- `native/src/hook/session_context.rs`, `native/src/hook/workflow_state.rs`, `native/src/hook/carry.rs` and `native/src/hook/statusline.rs` — the wrappers deleted (delta 1).
- `native/src/walk.rs` and `native/src/spec.rs` — the fold moved (delta 3).
- `native/src/emit/roadmap.rs` — `link_base` (delta 2).
- `native/src/registry.rs`, `native/src/emit/queue_verbs.rs`, `native/src/emit/statistics.rs`, `native/src/emit/queue_flow.rs`, and the gates `check-task-conservation`, `check-lesson-disposition`, `check-stage-evidence` and `check-root-tiering` under `native/src/gates/` — the fold (delta 3).
- `native/src/gates/spec_fence_balance.rs`, `native/src/gates/scratch_citation.rs` and `native/src/stages.rs` — the spelled reads (delta 4).
- `.github/workflows/gates.yml` — the self-designation step (delta 5).
- `native/src/` — the layout-row readers the self-designation probe finds (delta 5).
- `docs/gate-sdk/SPEC.md`, `docs/drift-kit/SPEC.md`, `docs/queue-kit/SPEC.md`, `docs/lifecycle-kit/SPEC.md` and `docs/guard-kit/SPEC.md` — the generated SPEC mirrors, regenerated by the command each freshness gate prints (all deltas).

## Retired spellings

<!-- retired-spelling-exempt: the queue entry's body names the list it retires, and leaves with the entry at Done -->
- `ROOT_ANCHORED` — the hand-kept list of root-anchored rows, replaced by the row's declaration (delta 1).

## Definition of Done

- [ ] **Causal completeness** — every point of canon-kit/SPEC.md §The causal-completeness check holds for the declaration, the fold, the spelled accessor and the self-designation step.
- [ ] **Merged with no information lost** — the layout paragraph, the scratch-dirs sentence and each knob bullet re-phrased in place.
- [ ] **Behaviour pinned** — the declaration's unit cases, the per-reader seam cases and the couples-equality case pass, and the binding run's self-designation step is green at the closing push.
- [ ] **Release note** — the release declaration's problem and probe name the self-designation red set (delta 5's 11 gates and the narrowed `--for` selection), and its migration step tells a split-layout adopter that the queue, roadmap page and metric directory now read the project.
- [ ] **Entry moved** — `split-layout-knob-anchoring` moved to Done in a stage before the drain stage, once B3b lands.
- [ ] **Amendment deleted** — this file removed on merge (`ls SPEC-*.md`).
- [ ] **Removals propagated** — `ROOT_ANCHORED` absent from the tracked tree outside the exempt queue entry.
- [ ] **Gaps filed** — cross-component gaps found during the work filed through `--emit file-gap`.
