# SPEC amendment: scaffold marker

Pairs `scaffold-diff-arm`. The task resolver answers a class word under a lookup command, `once` for an item whose scaffolding goes when it closes (canon-kit/SPEC.md §The shared spec adapters), and `check-todo-task-liveness` reds a marker left on a closed `once` item. What no gate holds is the other end: scaffolding that lands with no `TODO(task: <item>)` marker is invisible to the liveness check, so it outlives its item and only review catches it. This amendment adds `check-scaffold-marker`, a since-base reader that reds a file the branch adds lines to for a `once` item when none of those lines binds the item, with the items named by a consumer command.

**What the tree does today**, each bullet with the probe that settled it:

- The class word is answered only under `CANON_KIT_TASK_LOOKUP_CMD`; the queue source answers liveness alone. Probe: §The shared spec adapters, the **The answer** bullet.
- The design is recorded as an extension not taken, in the record gate's section. Probe: `grep -n "Additive extension, not taken" canon-kit/SPEC.md`, its hit in §check-supersession.
- A gate reading a branch's change against its merge base has `since_base`'s `changed` and `hunks` modes to read it through. Probe: gate-sdk/SPEC.md §The since-base corpus; `grep -n "fn changed\|fn hunks" native/src/since_base.rs`.
- No gate learns which item a change serves: the liveness gates read the item off each marker, and a commit names none. Probe: `grep -n "task: <slug>" canon-kit/SPEC.md`, every binding a marker's or the record's.

**Why a consumer command names the items.** Where a change's item is recorded is the consumer's convention: a branch name, a tracker's assignment, a commit trailer or a cursor file. A command knob reads any of them without the kit spelling one, on the task resolver's own ground, and a command printing nothing names no item. Reading the items off the range's own markers would pass exactly the case the gate exists for, a range carrying none.

**Why a file holding a marker on an added line, and not each hunk.** A `once` item's additions are all scaffolding, so a finer rule would ask a marker per hunk and turn every two-line edit into a marker and its code. The file is the unit the liveness check later reads, and a marker the range adds there makes the file's scaffolding findable at the close. A marker already in the file before the range does not count, since it binds earlier work.

**Why a new gate and not an arm of `check-todo-task-liveness`.** That gate reads the tree, arms on the queue or the lookup, and its fixture pair is spent on resolution. This one reads a branch against its base, arms only where both a lookup and an item command are set, and needs a base tree in its fixtures.

## What changes

### (1) The gate {design-bearing} {user-facing: the entry's deliverable as filed by the lead from an adopter ask — a check on a diff for an item the resolver classes once, refusing added source or tests with no TODO(task: <item>) marker; the lead's rulings at align settle the rest — the unit is the file, the items come from a consumer command, and the corpus is the files changed since the merge base}

**Not yet applied.** canon-kit/SPEC.md gains a section after §check-supersession:

> ### check-scaffold-marker
>
> Invariant: a branch serving an item the task resolver classes `once` binds what it adds. Each file on the governed comment surface whose diff against the merge base adds lines carries `TODO(task: <item>)` on one of those added lines, so the scaffolding a one-time act leaves is found by `check-todo-task-liveness` when the item closes. It enforces doctrine-kit/DOCTRINE.md's *A unit deletes what it leaves behind* at the point the scaffolding enters.
>
> - **The range** is gate-sdk/SPEC.md §The since-base corpus': the merge base with `--base <ref>`, else `GATE_SDK_BASE_REF`, against the working tree, a file's added lines being its zero-context diff's. The corpus is the pruned comment surface, `templates/` dropped as for §check-todo-task-liveness. A file the range deletes adds nothing.
> - **The items** are the lines `CANON_KIT_SCAFFOLD_ITEM_CMD` prints, each a slug in the binding grammar, blank lines skipped. It is spawned once per run under the resolver's spawn terms (§The shared spec adapters, **A lookup command**): no shell, standard input null, the scan root as working directory, killed with every process it started at `CANON_KIT_TASK_LOOKUP_TIMEOUT` seconds. A wrapper reads the consumer's own record of the change's item, a branch name or a tracker's assignment. A command printing no line names no item, and the clean line says so.
> - **Each item** resolves through the task resolver's lookup command. `live once` arms the check for it; `live reusable` and any `closed` answer arm nothing, a closed item's markers being §check-todo-task-liveness's. `unknown` is a finding, `<item> is unresolved`, since a change naming no tracked item has nothing to close its scaffolding.
> - **The finding** is `<path>: adds <n> line(s) for once item <item> and binds none — mark one with TODO(task: <item>)`, one per file per armed item, in path order. Two armed items each need their own marker in a file both reach.
>
> **Arming.** The descriptor declares `# armed-by: CANON_KIT_SCAFFOLD_ITEM_CMD`, so an empty knob is the clean skip naming the disarmed state, read before any base is resolved. The item command set with no `CANON_KIT_TASK_LOOKUP_CMD` is refused at exit 2 naming both knobs, since the queue source answers no class and the gate would read clean on nothing. A base the since-base corpus refuses is its exit 2; an item command that cannot run, exits non-zero, outlives its bound or prints a line off the binding grammar, a lookup that fails, and a git failure are exit 3, printing no findings.
>
> **Honest limits.** The gate proves the file binds the item, not that each hunk does, so a file with one marked hunk passes its unmarked others. It reads the items the command names, and a change whose item the command misses is unread. The class is the tracker's at run time, so an item reclassed after its scaffolding landed changes nothing already committed. A file off the comment surface, a fixture or a data file, is unread, and so is a file added and still untracked: the range is `since_base`'s `changed` set, git's tracked paths, so the check reads at pre-commit, where an added file is staged, and a battery run over unstaged additions does not see them.
>
> **Declared by `check-scaffold-marker.gate`, dispatching to the binary**, `# install: zero-config`, tier `precommit`, its `couples=` the comment surface's own set as `check-todo-task-liveness.gate` couples it (`*.sh`, `*.gate`, `*.yml`, `*.yaml`, the workflow directory, `CANON_KIT_COMMENT_SURFACE` and `CANON_KIT_COMMENT_ACTIONS`) and both command knobs, and `GATE_SDK_BASE_REF` among the knobs it reads.

§check-supersession's paragraph "*Additive extension, not taken:* an arm reading a commit range …" is deleted, its design now this section.

§Layout and configuration gains, beside `CANON_KIT_TASK_LOOKUP_CMD`:

> - `CANON_KIT_SCAFFOLD_ITEM_CMD` — a command knob, default empty: the command printing the items a change serves, one slug a line, for `check-scaffold-marker`. Empty is off. Its timeout is `CANON_KIT_TASK_LOOKUP_TIMEOUT`.

In code: `native/src/gates/scaffold_marker.rs`, reading `since_base` for the range and the hunks, `spec::comment_surface` for the corpus and `spec::TaskResolver` for each item, its item-command spawn through the bounded consumer-spawn helper that `crate-duplicate-helpers` extracts and builds first, rather than a copy; its registration in `native/src/gates/mod.rs`; `native/src/knobs/canon_kit.rs` gains the command row; `canon-kit/checks/check-scaffold-marker.gate`.

### (2) The fixture pair and the scenario suite {design-bearing}

**Not yet applied.**

- `canon-kit/gate-tests/check-scaffold-marker/{good,bad}/`: a case dir has no merge base, so the pair holds the arming ends alone. `bad/` sets `CANON_KIT_SCAFFOLD_ITEM_CMD` with no lookup command, the refusal at exit 2 naming both knobs; `good/` leaves the item command empty, the clean skip naming the disarmed state.
- `canon-kit/gate-tests/check-scaffold-marker.test.sh` builds a scenario repository with a real merge base and a case-local item command and lookup answering `live once`, and reads it through `since_base`'s `changed` and `hunks` modes. It holds the findings: an added file with no marker, an edited file whose only marker predates the range, an item the lookup answers `unknown`; and the passes: an added file and an edited file each binding the item on an added line, a deleted file, an added file off the comment surface, the item command printing nothing, a `live reusable` item. It holds also the item command exiting non-zero at exit 3.

### (3) Registration here, the roster and the declaration {mechanical}

**Not yet applied.**

- `scripts/gates.list` registers `check-scaffold-marker` beside `check-supersession`; with no item command set here it is the clean skip, as its descriptor declares.
- `canon-kit/README.md`'s gate roster gains the gate (gate-sdk/SPEC.md §check-readme-roster).
- `canon-kit/smoke/install.sh` registers `check-scaffold-marker` in its registry heredoc beside `check-supersession`, or declares it `# unregistered:`, as `check-gate-substrate-parity` assertions I and J and `check-install-disposition` assertion B read it (gate-sdk/SPEC.md §Consumer smoke).
- `.workflow/release-declarations.md` gains, under New and tightened gates, `check-scaffold-marker` — new, zero-config, disarmed until its knob is set. Problem: scaffolding for a one-time item could land unmarked and outlive the item. Probe: none, since an unset knob reads clean. Under the same section, `check-gate-substrate-parity` — if you vendor canon-kit, assertion I reds on the new `check-scaffold-marker` until you register it or declare `# unregistered: check-scaffold-marker — <reason>` in your `gates.list`. Problem: a kit member neither registered nor declared is one an adopter never decided on. Probe: none, the red names the member itself. Under Knob changes, `CANON_KIT_SCAFFOLD_ITEM_CMD` — new: the command printing the item a change serves, default empty, which disarms the gate. Problem: no gate learned which one-time item a change served. Probe: none, a knob no consumer meets until it opts in.
- The generated projections the new member moves regenerate by their own commands (docs/generated-projections.md): `docs/check-graph.html`, `docs/enforcement.md`, the docs mirrors, `docs/llms-full.txt` and whichever footprint and value pages their freshness gates name.

## Producers and consumers

- **The findings.** Producer: the gate (delta 1). Consumers: the committing session at pre-commit and the battery, which mark the file or move the change off the item.
- **The item command's lines.** Producer: the consumer's wrapper. Consumer: the gate, once per run (delta 1).
- **The class word.** Producer: the consumer's lookup command, unchanged. Consumers: `check-todo-task-liveness`, `check-deprecation-task`, `check-supersession` and now this gate (delta 1).
- **The marker.** Producer: the session adding the scaffolding, at the gate's finding. Consumer: `check-todo-task-liveness`, which reds it once the item closes; this gate's finding is the liveness gate's input.
- **The fixture pair and suite.** Consumers: `--run-gate-tests` and `check-gate-fixture-coverage` (delta 2).
- **The registry line.** Consumers: the battery, the hook's `# graph:` dispatch and `check-readme-roster` (delta 3).
- **Point 5.** No corpus narrows; the gate is new, and the deleted extension paragraph carried no rule.

## Existing sections updated

Roster probe: `grep -n "Additive extension, not taken\|CANON_KIT_TASK_LOOKUP_CMD\` —\|^### check-supersession" canon-kit/SPEC.md`; `grep -n "check-supersession" canon-kit/README.md scripts/gates.list`; the generated projections from docs/generated-projections.md.

- `canon-kit/SPEC.md` §Layout and configuration, §check-supersession and the new §check-scaffold-marker (delta 1).
- `native/src/gates/scaffold_marker.rs`, `native/src/gates/mod.rs`, `native/src/knobs/canon_kit.rs`, `canon-kit/checks/check-scaffold-marker.gate` (delta 1).
- `canon-kit/gate-tests/check-scaffold-marker/`, `canon-kit/gate-tests/check-scaffold-marker.test.sh` (delta 2).
- `scripts/gates.list`, `canon-kit/README.md`, `canon-kit/smoke/install.sh`, `.workflow/release-declarations.md` and the projections named in delta 3 (delta 3).
- `doctrine-kit/DOCTRINE.md` rule *A unit deletes what it leaves behind*, whose *Enforced by* line names `check-supersession` alone and gains this gate, with its docs mirror (delta 1).
- `gate-sdk/SPEC.md` §The since-base corpus, whose list of readers gains this gate (delta 1).
- `.workflow/surface-ceiling.txt`, re-stamped with the growth it ratchets (all deltas).

## Retired spellings

- None — no delta retires a spelling; the gate and its knob are new.

## Definition of Done

- [ ] **Causal completeness** — every point of canon-kit/SPEC.md §The causal-completeness check holds for the gate, its knob and the item command's lines.
- [ ] **Instruction surfaces: instruction only** — none touched.
- [ ] **Merged with no information lost** — §check-scaffold-marker reads beside §check-todo-task-liveness as the entry and exit of one marker, and §check-supersession keeps no extension paragraph.
- [ ] **Amendment deleted** — this file removed on merge (`ls canon-kit/SPEC-*.md`).
- [ ] **Removals propagated** — none declared.
- [ ] **Gaps filed** — any cross-component gap found during build filed as debt.
