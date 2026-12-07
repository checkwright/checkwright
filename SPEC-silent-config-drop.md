# SPEC amendment: silent-config-drop

Pairs `silent-config-drop`. A configured always-loaded surface that names no file passes clean, and an indexed or keyed knob exported in the environment is dropped with no notice, so a misconfigured adopter's surface ratchet governs nothing and reads green at every commit. This amendment refuses both at exit 2: the exported name at the knob reader, the missing surface in the meter, its ceiling writer and `check-surface-ratchet`. It spans gate-sdk and context-kit, with one sentence in drift-kit, so it sits at the root.

**What the tree does today**, each bullet with the probe that settled it:

- The knob reader takes a scalar from the environment and never reads an indexed or keyed knob there (gate-sdk/SPEC.md §The knob file, *Where a static knob resolves from*, item 1). An exported indexed name is neither read nor refused. Probe: `grep -n "var_os" native/src/knobs/mod.rs`. The one environment check in the kit validator is the retired-name refusal in `validated`.
- No tracked script, workflow or test exports an indexed or keyed static knob, so the refusal reds nothing here. Probe: `--emit knob-roster` filtered to the non-scalar rows (197 names), then `git grep` over shell, PowerShell, YAML and Rust `env("…")` spellings of each, outside markdown and knob files. No hit.
- `governed_fault` and `measure` in `native/src/emit/always_loaded.rs` skip a `CONTEXT_KIT_SURFACES` element that is not a file, and skip a file they cannot read. context-kit/SPEC.md states neither skip: §The surface ratchet's ignore rule covers ceiling rows, not governed names. drift-kit/SPEC.md §The statistics view's *as the meter counts it* implies the live skip. Probe: `grep -n "is_file" native/src/emit/always_loaded.rs`.
- `check-surface-ratchet` exits 3 on every error from the governed set, a knob refusal included, though §The surface ratchet says an unresolved knob exits 2. Probe: `grep -n "exit::TOOL" native/src/gates/surface_ratchet.rs`.
- The `--emit always-loaded` arm maps every meter error to exit 2. Probe: `grep -n "Fault::refused" native/src/emit/always_loaded.rs`.
- The split for a configured file is owned by gate-sdk/SPEC.md §Output contract, *A configured file splits on whether it is there*. It covers a default location standing in for a configured one. `exit::lookup` makes that split. The queue entry cites §Fail-closed contract, which does not own it. Probe: `grep -n "A configured file splits" gate-sdk/SPEC.md`.
- `kpi-always-loaded` renders `meter failed` as not-applicable on any meter error. Probe: `grep -n "meter failed" native/src/emit/kpi/always_loaded.rs`.

**Refused, not noted.** A note would leave the run green over a surface it does not govern. That is the fail-open an adopter met. The scope lead decision of 2026-12-07 settled it as a refusal at exit 2.

**The surface split is the output contract's, unchanged.** A configured surface is a configured file read at a path the caller chose, with the default standing in for one. No new rule is needed, only the reader applying the existing one.

## What changes

### (1) An indexed or keyed knob exported in the environment is refused {design-bearing} {user-facing: the scope lead decision of 2026-12-07 — refused at exit 2, naming the knob file and its `.local` overlay as the route, declared as tightened behaviour}

**Not yet applied.** In gate-sdk/SPEC.md §The knob file, item 1 of *Where a static knob resolves from* becomes:

> 1. **the environment, for a scalar knob only**: `NAME` exported by the invoker, an exported empty value included. An indexed or keyed knob takes no environment override, because one name meaning two grammars is the defect §lib/gate.sh's one-grammar rule exists against. **An exported indexed or keyed name is refused at exit 2**, at the kit's first resolution. The refusal names the knob, its shape and the two file layers that set it: the tracked file `<gates-dir>/<stem>-config.knobs` (or `<KIT>_KNOB_FILE`) and its local overlay `<gates-dir>/<stem>-config.local.knobs` (or `<KIT>_LOCAL_KNOB_FILE`). Dropping it unread would let an adopter believe it set a value it never set.

The paragraph *A kit's table may list retired names* keeps its text. Its retired-scalar refusal and this one run at the same point.

In code, `knobs::validated` refuses before the kit's validator runs, beside the retired-name check. The refusal covers the first `kit.rows` entry whose shape is not `Shape::Scalar` and whose name `std::env::var_os` finds. The error reads `<kit root>: <NAME> is an <indexed|keyed> knob, and the environment sets no indexed or keyed knob — set it in <tracked file> or <overlay file>`. Each file is the locator's value when the locator is set, else the default path. A unit test in `native/src/knobs/mod.rs` sits beside `a_locator_in_a_file_and_a_retired_gate_sdk_name_are_refused`. It exports `CONTEXT_KIT_SURFACES` and asserts that the first resolution of a context-kit knob is refused with both file names. It also exports a scalar sibling, `CONTEXT_KIT_BREVITY_CAP`, and asserts that resolution passes. A bespoke case in `context-kit/gate-tests/check-surface-ratchet.test.sh` runs the gate with `CONTEXT_KIT_SURFACES` exported. It asserts exit 2 and the overlay's name on stderr.

**Honest limit.** The refusal fires where a reader resolves through the kit's validated path. A reader that takes the wire alone (`knobs::wire_in`, `knobs::set_in`) resolves no environment layer, so it neither reads nor refuses the name. A kit whose knob is never resolved in a run never reads the name either.

### (2) A configured surface naming no file is refused {design-bearing} {user-facing: the scope lead decision of 2026-12-07 — a configured surface resolving to no file is refused on the configured-file split in the ratchet, its ceiling writer and the meter}

**Not yet applied.**

- In context-kit/SPEC.md §The always-loaded meter, the opening paragraph's first sentence gains a second sentence:

  > Each surface is a configured file on gate-sdk/SPEC.md §Output contract's split, the default included. A surface with no regular file at its path refuses the measurement at exit 2, naming it. One standing behind a failed lookup, or one that cannot be read, is exit 3. No surface is ever counted as zero.

- The same section's `--update-baseline` and `--ceiling` bullets each gain: *A refused measurement writes nothing.*
- The same section's *measurement is a library function* paragraph ends *…and the surfaces' size there* and gains a sentence: *A surface the commit does not carry counts zero there, since a surface added since had no size at it.* That rule is the past-commit read's own (`surface_at`) and stays unchanged.
- In drift-kit/SPEC.md §The statistics view, the always-loaded line's clause *and a path absent at a commit counts nothing, as the meter counts it* becomes *and a path absent at a commit counts nothing, as the meter's past-commit read counts it*. The live meter refuses an absent surface.
- In context-kit/SPEC.md §The surface ratchet, the **Governed** bullet becomes:

  > - **Governed:** `CONTEXT_KIT_SURFACES`, each a configured file on the meter's split, plus tracked files matching `CONTEXT_KIT_RATCHET_PATHS`; size = the meter's code-point count. A matched file absent from the working tree is skipped, as a deletion the commit makes. One that cannot be read is exit 3.

- The **Exit 3** bullet's list gains *a governed file unreadable*. The **Exit 2** bullet becomes: *a knob unresolved, a configured surface naming no file, or the ceiling file absent — the surface the consumer has not written, which the consumer smoke reads as a surface-absent probe.*

In code, `governed_fault` reads each `CONTEXT_KIT_SURFACES` element through `exit::lookup`. `Absent` is `Fault::refused` naming the knob and the path. `Unreached` is `Fault::input`. A read error on a file the lookup found is `Fault::input`. For the files the ratchet pathspecs list, a path that is not a file is still skipped, and a read error is `Fault::input`. `measure` returns `Result<Measurement, Fault>` and reads the surfaces on the same split. The arm passes its fault through rather than mapping it to `refused`. `governed` returns the `Fault`. `check-surface-ratchet` exits with `fault.status()` in place of `exit::TOOL`. `kpi-always-loaded` keeps `meter failed`, now on a refused surface too.

`context-kit/gate-tests/check-surface-ratchet.test.sh` gains three cases, each under a sandbox knob file naming a missing surface:

- the gate exits 2 and names the path;
- `--emit always-loaded --ceiling` exits 2 and leaves an existing ceiling file byte-identical;
- the bare `--emit always-loaded` exits 2.

A fourth case names a surface behind an unsearchable directory (skipped as root). The gate exits 3 there.

### (3) The release declarations carry both {mechanical}

**Not yet applied.** `.workflow/release-declarations.md` gains three bullets, each carrying its own Problem and Probe fields, since the field reader holds each bullet to both:

- Under New and tightened gates, `` `check-surface-ratchet` `` — tightened: a configured surface naming no file now refuses at exit 2, the default `CLAUDE.md` included, so an adopter that never set `CONTEXT_KIT_SURFACES` and keeps no `CLAUDE.md` meets it too. An unresolved knob now exits 2, not 3. Problem: a missing surface was skipped, so the ratchet governed nothing and passed. Probe: `bash gate-sdk/bin/run-gates.sh --emit knob-values CONTEXT_KIT_SURFACES | cut -f3 | while read -r f; do [ -f "$f" ] || echo "$f"; done`. A printed path names no file, so set the knob to the surface you mean, or create the file.
- Under Behavior changes, **`--emit always-loaded`** — the meter, its `--ceiling` writer and its `--update-baseline` writer refuse a configured surface naming no file at exit 2, and write nothing. Problem: a missing surface counted zero, so the meter read `0cp` and the writers recorded `0 governed file(s)`. Probe: `bash gate-sdk/bin/run-gates.sh --emit knob-values CONTEXT_KIT_SURFACES | cut -f3 | while read -r f; do [ -f "$f" ] || echo "$f"; done`. A printed path names no file, so set the knob to the surface you mean, or create the file.
- Under Behavior changes, **an indexed or keyed knob exported in the environment** — refused at exit 2 at the owning kit's first resolution, naming the knob file and its local overlay. Problem: the reader dropped it unread, so a value the invoker set never applied. Probe: `bash gate-sdk/bin/run-gates.sh --emit knob-roster | awk -F'\t' '$2!="scalar"{print $1}' | sort -u | while read -r n; do printenv "$n" >/dev/null && echo "$n"; done`. A printed name is a knob your environment exports. Move it into the knob file or its overlay.

## Producers and consumers

- **The exported-knob refusal.** Producer: an invoker exporting an indexed or keyed static knob, read by `knobs::validated` at the kit's first resolution through `knobs::resolve`. Consumers: every member, arm and hook resolving that kit's knobs. Each exits 2 with the message on stderr, the path the retired-name refusal already takes. Its fields are the knob's name and shape and the two file paths. The adopter reads each to find the line it must write.
- **The surface refusal.** Producer: a `CONTEXT_KIT_SURFACES` element with no regular file at its path, the default `CLAUDE.md` included. Consumers:
  - `check-surface-ratchet`, through `governed_fault`, at exit 2;
  - the `--emit always-loaded` arm in every mode, through `measure` or `write_ceiling`, at exit 2, writing nothing;
  - `kpi-always-loaded`, which renders `meter failed` as not-applicable, and so does the session-context hook's drift line, which reads it;
  - `--emit statistics` and `--emit agents-md-smoke`. These read the past-commit `surface_at`, whose absent path counts zero by its own contract, and stay unchanged.
- **Point 5.** No delta narrows a corpus. Delta 2 widens what refuses. The ratchet's narrowing rule, that a row for a deleted or ungoverned file is ignored, reads the ceiling rows and stays as written. A surface dropped from the knob leaves the governed set rather than refusing.
- **Point 6.** The surfaces this repo configures are `CLAUDE.md`, which is present. The `scripts/context-config.knobs` file names no further surface. Probe: `bash gate-sdk/bin/run-gates.sh --emit knob-values CONTEXT_KIT_SURFACES`. Each kit smoke that runs the meter writes the agent file first. Probes: `context-kit/smoke/install.sh` writes `CLAUDE.md` before its `--update-baseline`, and `doctrine-kit/smoke/install.sh` seeds one.

**Inferred, cannot run before build:** — the refusal is unbuilt, so no smoke can run against it yet.

- No other kit's smoke or bespoke test runs the meter or the ratchet in a tree without its configured surface. The battery and every kit's smoke decide it.
- A smoke that does is fixed by writing the surface, not by narrowing the refusal.
- A bespoke test the sibling units add sets an indexed or keyed knob through its kit's knob-file locator, as `canon-kit/gate-tests/check-todo-task-liveness.test.sh` does, and never by export. One that exports it reds at its first run under delta 1.

## Existing sections updated

Roster probe: `grep -n "is_file\|governed()\|measure(" native/src/emit/always_loaded.rs native/src/gates/surface_ratchet.rs native/src/emit/kpi/always_loaded.rs`; `grep -n "for a scalar knob only" gate-sdk/SPEC.md`.

- `gate-sdk/SPEC.md` §The knob file and its docs mirror (delta 1).
- `native/src/knobs/mod.rs`, `context-kit/gate-tests/check-surface-ratchet.test.sh` (deltas 1, 2).
- `context-kit/SPEC.md` §The always-loaded meter, §The surface ratchet and its docs mirror (delta 2).
- `drift-kit/SPEC.md` §The statistics view and its docs mirror (delta 2). Probe: `grep -rn "as the meter counts it" --include=SPEC.md .`.
- `native/src/emit/always_loaded.rs`, `native/src/gates/surface_ratchet.rs` (delta 2).
- `.workflow/release-declarations.md` (delta 3).

## Retired spellings

- None — no name changes, only two refusals.

## Definition of Done

- [ ] **Causal completeness** — every point of canon-kit/SPEC.md §The causal-completeness check holds for each new state, event, interface and obligation.
- [ ] **Instruction surfaces: instruction only** — the merged sections state the refusals and their exits; the grounds above stay in history.
- [ ] **Merged with no information lost** — gate-sdk/SPEC.md §The knob file and context-kit/SPEC.md §The always-loaded meter and §The surface ratchet read as one contract.
- [ ] **Amendment deleted** — this file removed on merge (`ls SPEC-*.md`).
- [ ] **Removals propagated** — `## Retired spellings` holds.
- [ ] **Entry moved** — `silent-config-drop` moves to Done at the merge, a stage before the drain stage.
- [ ] **Gaps filed** — cross-component gaps discovered during the work filed as debt tasks (a build-time causal gap is resolved that session, not deferred).
