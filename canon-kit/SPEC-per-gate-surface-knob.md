# SPEC amendment — each task-binding comment gate takes a surface knob of its own

`check-todo-task-liveness` and `check-deprecation-task` read the comment surface `CANON_KIT_COMMENT_SURFACE` selects, the one `check-comment-tier` and `check-spec-pointer` read. An adopter widening the corpus for the two task-binding gates widens it for the two pointer and tier gates with it, so they judge sources the adopter never meant to hold to a comment tier. This amendment gives each of the two gates its own selecting knob, falling back to the shared one, and moves drift-kit's deprecated-surface trend with the deprecation gate.

## What changes

### (1) Two per-gate surface knobs select files, falling back to the shared selection {design-bearing} {user-facing: two new knobs, default empty, under which nothing changes}

canon-kit/SPEC.md §Layout and configuration, the comment-surface knobs list, gains after the `CANON_KIT_COMMENT_SURFACE` bullet (**Not yet applied**):

> - `CANON_KIT_TODO_TASK_SURFACE` / `CANON_KIT_DEPRECATION_SURFACE` — arrays of globs, default empty: the files `check-todo-task-liveness` and `check-deprecation-task` respectively draw their surface from. An empty knob takes `CANON_KIT_COMMENT_SURFACE`'s selection, derived default included, so a consumer setting neither reads what it reads today. A set one replaces the shared selection for its gate alone; the shared knob still selects for every other caller.

- **A selector, as the shared knob is.** A per-gate knob takes the shared knob's place at the selecting step and nowhere else. The `templates/` parameter, the kit-root prune, the walker's prune set, the byte sort, the workflow tier and `CANON_KIT_COMMENT_ACTIONS`' YAML join apply to its selection exactly as they apply to the shared one (§The shared spec adapters, the configured-branch bullets).
- **Fallback, not union.** A set per-gate knob does not add to the shared selection. A consumer wanting the shared files plus more names both sets of globs in the per-gate knob. A union would leave the per-gate knob unable to narrow, which is half of what a gate-scoped selection is for.
- **Why two knobs, not one keyed knob.** A keyed `CANON_KIT_COMMENT_SURFACE_FOR[<gate>]` would make a gate name a knob key, which the table validator would have to hold to the registry, for a roster of two. Each knob's reader is one gate, and its name says which.
- **`check-scaffold-marker` stays on the shared knob.** Its surface is the branch's added lines over the comment surface, and no adopter ask scopes it; it keeps the shared selection.

### (2) The shared primitive takes the selecting knob {mechanical}

canon-kit/SPEC.md §The shared spec adapters, **The governed comment surface**, replaces "`comment_surface`, the one corpus primitive `check-spec-pointer`, `check-comment-tier`, `check-todo-task-liveness` and `check-deprecation-task` call. Its single parameter decides whether `templates/` sources are pruned." with (**Not yet applied**):

> `comment_surface`, the one corpus primitive `check-spec-pointer`, `check-comment-tier`, `check-todo-task-liveness`, `check-deprecation-task` and `check-scaffold-marker` call, and drift-kit's kpi-deprecated-surface, which reads the deprecation gate's surface. One parameter decides whether `templates/` sources are pruned, and a second names the selecting knob: `CANON_KIT_COMMENT_SURFACE` for every caller but the two task-binding gates, which pass their own knob and fall back to the shared one where theirs is empty (§Layout and configuration).

- **The roster was stale.** The sentence named four callers; `check-scaffold-marker` and the deprecated-surface trend call the primitive too (probe: `grep -rn "comment_surface(" native/src`, over the crate, rev bd805757f). The replacement names all six.
- **The code.** `spec::comment_surface` in `native/src/spec.rs` takes the knob name, reads it, and on an empty value reads `CANON_KIT_COMMENT_SURFACE`; `todo_task_liveness.rs` and `deprecation_task.rs` pass their knobs, the other callers the shared one.

### (3) The two gates' declarations couple and declare the new knobs {mechanical}

- **Descriptors.** `canon-kit/checks/check-todo-task-liveness.gate` adds `knob:CANON_KIT_TODO_TASK_SURFACE` to `couples=`, and `canon-kit/checks/check-deprecation-task.gate` adds `knob:CANON_KIT_DEPRECATION_SURFACE`, beside the shared knob each keeps, since an empty per-gate knob reads the shared one.
- **Registry rows.** Each member's row in `native/src/gates/mod.rs` declares its new knob among the knobs it reads, and its read roots declare the per-gate glob ahead of the shared glob, guarded so the shared one is read where the per-gate one is empty (the `else:` guard of gate-sdk/SPEC.md §check-reads-couples). `check-reads-couples` is the oracle for the declaration; an over-declared root passes it.
- **SPEC sections.** §check-todo-task-liveness and §check-deprecation-task each name their knob where they name the surface they scan. §check-scaffold-marker's descriptor sentence keeps its own literal couples list and drops "as `check-todo-task-liveness.gate` couples it", which stops being true.

### (4) drift-kit's deprecated-surface trend follows the deprecation gate's surface {mechanical}

drift-kit/SPEC.md §Bundled KPIs, the kpi-deprecated-surface bullet's first sub-bullet, replaces "An unset surface roster takes that function's answer, canon-kit's own default." with (**Not yet applied**):

> It passes the gate's own selecting knob, `CANON_KIT_DEPRECATION_SURFACE`, so an unset knob takes the shared selection and an unset shared one canon-kit's own default, the function's answer either way.

`native/src/emit/kpi/deprecated_surface.rs` passes the knob, and `native/src/emit/drift_report.rs` declares `CANON_KIT_DEPRECATION_SURFACE` among the canon-kit knobs its in-process read needs.

### (5) The fixtures hold the fallback and the scope {mechanical}

- `check-deprecation-task`: a `good/` case sets `CANON_KIT_DEPRECATION_SURFACE` to a glob holding a bound marker, beside a stale marker in a file only `CANON_KIT_COMMENT_SURFACE` selects, so the per-gate knob is shown to replace the shared selection; a `bad/` case puts an unbound marker in a file only the per-gate knob selects.
- `check-todo-task-liveness`: the same pair over a `TODO(task:)` marker.
- A unit test in `native/src/spec.rs` asserts an empty per-gate knob returns the shared selection, a set one returns its own, and the shared caller's surface is unchanged by a set per-gate knob.
- The drift-kit KPI's unit test asserts the trend counts over the per-gate selection when it is set.

## Producers and consumers

- **`CANON_KIT_TODO_TASK_SURFACE`.** Producer: the consumer's canon-kit config. Consumers: `check-todo-task-liveness` through `comment_surface`, the table's knob roster (`--emit knob-roster`) and `check-reads-couples` through the member's declaration.
- **`CANON_KIT_DEPRECATION_SURFACE`.** Producer: the consumer's canon-kit config. Consumers: `check-deprecation-task` and kpi-deprecated-surface through `comment_surface`, `--emit drift-report`'s declared knobs, the knob roster, and `check-reads-couples`.
- **Red conditions on the narrowing.** A set per-gate knob can narrow its gate's corpus below the shared one. A marker that falls outside it goes unread by that gate; the narrowing is the consumer's selection, as the shared knob's already is, and each gate's clean line counts the files it read.

## Existing sections updated

- `canon-kit/SPEC.md` — §Layout and configuration's comment-surface knobs (delta 1), §The shared spec adapters' governed comment surface (delta 2), §check-todo-task-liveness, §check-deprecation-task and §check-scaffold-marker's descriptor sentence (delta 3).
- `drift-kit/SPEC.md` — §Bundled KPIs, the kpi-deprecated-surface bullet (delta 4).
- `docs/canon-kit/SPEC.md` — the mirror, regenerated (deltas 1, 2 and 3).
- `docs/drift-kit/SPEC.md` — the mirror, regenerated (delta 4).
- `native/src/spec.rs` — `comment_surface` and its unit test (deltas 2, 5).
- `native/src/gates/todo_task_liveness.rs`, `native/src/gates/deprecation_task.rs` — the knob each passes (delta 2).
- `native/src/knobs/canon_kit.rs` — two indexed rows (delta 1).
- `native/src/gates/mod.rs` — the two member rows' knobs and read roots (delta 3).
- `canon-kit/checks/check-todo-task-liveness.gate`, `canon-kit/checks/check-deprecation-task.gate` — `couples=` (delta 3).
- `native/src/emit/kpi/deprecated_surface.rs`, `native/src/emit/drift_report.rs` — the knob passed and declared (delta 4).
- `canon-kit/gate-tests/check-todo-task-liveness/`, `canon-kit/gate-tests/check-deprecation-task/` — the fixture cases (delta 5).
- `docs/check-graph.html` and any knob-roster projection — regenerated by their owning commands, as `docs/generated-projections.md` rosters them (all deltas).

The caller roster in delta 2 is from `grep -rn "comment_surface(" native/src` over the crate at rev bd805757f.

## Retired spellings

- None — every existing knob and function name stays; the primitive gains a parameter and two knobs are added.

## Definition of Done

- [ ] **Causal completeness** — every point of canon-kit/SPEC.md §The causal-completeness check holds for both knobs.
- [ ] **Merged with no information lost** — each addition re-phrases the canonical-spec text it refines rather than appending to it.
- [ ] **Amendment deleted** — this file removed on merge (`ls canon-kit/SPEC-*.md`).
- [ ] **Removals propagated** — none declared, and none made.
- [ ] **Battery and suites** — the full battery green, and the canon-kit and drift-kit fixture suites run, since `native/src/spec.rs` is shared.
- [ ] **Gaps filed** — cross-component gaps discovered during the work filed as debt tasks.
