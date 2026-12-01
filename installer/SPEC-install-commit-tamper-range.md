# SPEC amendment: install-commit-tamper-range

Pairs `install-commit-tamper-range`. `init`'s one commit stages the gate files beside the CI workflow it seeds, `.github/workflows/gates.yml`, and that path is none of assertion A's meta-layer paths at their defaults. So `check-gate-tamper --range` over a history holding a fresh install commit reds on a commit the installer made, and a supervisor ranging over that history learns to discount the gate. This amendment counts the seeded workflow as meta-layer at the gate's reader, beside the install manifest and on the same ground, and asserts a fresh install commit clean under the range form in the consumer smoke.

**What the tree does today**, each bullet with the probe that settled it:

- Assertion A admits beside a gate file only the `DELEGATION_KIT_META_PATHS` prefixes, every kit root, root `*.md` and `checkwright.lock`; the reader unions the kit roots and the manifest into the knob's value (`grep -n 'DELEGATION_KIT_META_PATHS' -A18 native/src/gates/gate_tamper.rs`; delegation-kit/SPEC.md §Verify after every agent commit).
- The knob's default is `("${GATE_SDK_GATES_DIR}/" "${GATE_SDK_WORKFLOW_DIR:-.workflow}/" ".claude/")`, and delegation-kit's template leaves it there, while this repo's own knob file adds `.github/`, `docs/` and `native/` (delegation-kit/SPEC.md §Layout and configuration; `grep -n 'META_PATHS' delegation-kit/templates/delegation-config.knobs scripts/delegation-config.knobs`).
- Run at the defaults over a fixture staging a gate file, `checkwright.lock`, `TASK-QUEUE.md`, `.workflow/WORKFLOW-STATE.txt` and `.github/workflows/gates.yml`, the gate reds `gate edit not isolated` naming `.github/workflows/gates.yml` alone, exit 1 (`check-gate-tamper --fixture` over a scratch copy of the good fixture, with `GATE_SDK_GATES_DIR` pointed at an empty directory so this repo's knob file is not read).
- Every other path `init` writes is under the gates directory, the workflow directory, a kit root, at a root `*.md`, or the manifest: the binary, the graph projection and the seams under the gates directory, the evidence manifests and state file under `.workflow/` (`grep -n 'r.record(' native/src/installer/init.rs native/src/installer/recipe.rs`). The `full` profile's paths are read off that code, not run; the smoke step below is their oracle.
- The workflow's path is one crate constant, `installer::workflow::PATH`, and the gate already reads the installer's manifest name from the crate as `installer::lock::FILE` (`grep -n 'lock::FILE\|workflow::PATH' native/src/gates/gate_tamper.rs native/src/installer/workflow.rs`).
- No smoke arm runs the range form over an install commit: the hooked move arm judges a re-run's commit through the pre-commit hook, and the first install commits with no hook placed (installer/SPEC.md §The consumer smoke, the hooked move arm).

## What changes

### (1) The seeded workflow joins the meta layer {design-bearing} {user-facing: the entry's deliverable and the lead's constraint — the install commit judges clean under `check-gate-tamper --range`}

**Not yet applied** — delegation-kit/SPEC.md §Verify after every agent commit, assertion A: "the install manifest `checkwright.lock` at the toplevel" becomes "the install manifest `checkwright.lock` and the installer's seeded CI workflow `.github/workflows/gates.yml`, each at the toplevel". The sentence after "would refuse that commit under the hooks it vendors" gains:

> The seeded workflow rides the install commit for the same reason, and it is a governance surface, the battery's server-side tier (gate-sdk/SPEC.md §Enforcement tiers), so a commit changing it with a gate file is a governance change, not product code riding one.

delegation-kit/SPEC.md §Layout and configuration's `DELEGATION_KIT_META_PATHS` row: "the install manifest joins it on the same ground" becomes "the install manifest and the installer's seeded CI workflow join it on the same ground". The reader `native/src/gates/gate_tamper.rs` pushes `crate::installer::workflow::PATH` after the manifest, an exact toplevel path the value does not already hold.

The grounds, as a bullet list under the assertion's new sentence:

- **Why not split the install commit.** **One commit** is a promise `init` makes about what a run leaves behind, read by its no-op residue commit, its hook-failure report and the reversal's tree-object equality (installer/SPEC.md §init). A second commit for the workflow would reshape each of those for one path.
- **Why not `.github/` in the knob's default.** A default prefix would admit every workflow and repository setting beside a gate edit in every consumer, a wider admission than the one path the installer writes. A consumer wanting the directory adds it to the knob.
- **Why at the reader.** A file value replaces the knob's default whole, and the install commit must stay clean under a consumer's own value, which is why the kit roots and the manifest join there too.

**Honest limit**, a sentence after the grounds: a consumer that keeps the CI workflow at another path, or adds product steps to the seeded one, gets the seeded path admitted all the same, and a workflow the installer did not seed is product code unless the consumer's value names it.

### (2) The range over a fresh install {design-bearing}

**Not yet applied** — installer/SPEC.md §The consumer smoke's per-profile sequence, step 1, becomes:

> 1. `init`. Where the vendored kit set ships `check-gate-tamper`, read off the tree rather than the profile's name, its range form `check-gate-tamper --range <seed>..HEAD`, run by name through the consumer's placed gate binary, as the close-surface arm runs its gate, from the scratch consumer's seed commit, must exit 0 with its clean line naming one commit, so the install commit judges clean at the consumer's own knob values.

The step reads the workflow's premise from the consumer's `origin` remote (installer/SPEC.md §What init seeds, the CI condition the `installer-seed-opt-out` amendment adds), so the range holds the seeded workflow on every profile that seeds one.

installer/SPEC.md §init's "**The commit passes the hooks it vendors.**" paragraph: "`check-gate-tamper` counts the manifest as meta-layer" becomes "`check-gate-tamper` counts the manifest and the seeded workflow as meta-layer", and the paragraph gains "The per-profile sequence's first step is the witness over the install commit itself, judged as a range."

### (3) The fixture and the tests {mechanical}

**Not yet applied** — `delegation-kit/gate-tests/check-gate-tamper/good/staged-files` gains `.github/workflows/gates.yml` beside `checkwright.lock`, its comment naming the install commit's shape. This repo's knob value already names `.github/`, so the fixture records the shape rather than discriminating it. `delegation-kit/gate-tests/check-gate-tamper.test.sh` gains the discriminating pair beside its install-manifest case H, over a throwaway repository at the knob's default: a gate edit co-staged with `.github/workflows/gates.yml` is isolated, and one co-staged with `.github/workflows/other.yml` is not, naming it. A crate test in `native/src/gates/gate_tamper.rs` holds the reader itself: at the knob's default, the meta set holds the workflow path, and a staged list of a gate file and that path judges isolated, while a sibling `.github/workflows/other.yml` does not. The meta set's assembly moves into a function the test calls, so the test holds the reader rather than a copy of it.

## Producers and consumers

- **The workflow path in the meta set.** Producer: the gate's reader, from the crate constant (delta 1). Consumers: assertion A's judgment in every corpus, the index, a range and a fixture, and the clean line's meta report (delta 1).
- **The range step.** Producer: the per-profile sequence (delta 2). Consumers: the smoke's verdict. The enabling configuration is the vendored kit set shipping the gate, read off the tree, and the consumer's `origin` remote, which the `installer-seed-opt-out` amendment adds so the workflow is seeded.
- **Point 2, roster-holding readers.** Assertion A's meta list, the `DELEGATION_KIT_META_PATHS` row, installer/SPEC.md §init's hooks paragraph, the good fixture and the gate's behavioural test (deltas 1, 2 and 3). Roster probe: `git grep -n -e 'the install manifest' -e 'counts the manifest as meta' -- ':!docs/posts'`.
- **Point 5, narrowing.** None: the change widens assertion A's admission by one exact path, so no commit that passed reds. Its widening is bounded by delta 1's honest limit.
- **Point 6, every member.** The admission ranges over every corpus the gate reads and every consumer value of the knob, which is why it sits at the reader (delta 1). The range step ranges over every profile whose vendored set ships the gate, `delegation` and `full` among the profiles today, read off the tree so a profile gaining the kit is covered with no edit (delta 2).

## Existing sections updated

Roster probe: `git grep -n -l -e 'the install manifest' -e 'counts the manifest as meta'` over the tracked tree, less `docs/posts/`.

- `delegation-kit/SPEC.md` §Verify after every agent commit — assertion A's meta list and grounds (delta 1).
- `delegation-kit/SPEC.md` §Layout and configuration — the `DELEGATION_KIT_META_PATHS` row (delta 1).
- `installer/SPEC.md` §init — the hooks paragraph (delta 2).
- `installer/SPEC.md` §The consumer smoke — step 1 of the per-profile sequence (delta 2).
- `native/src/gates/gate_tamper.rs` — the union, its function and the crate test (deltas 1 and 3).
- `native/src/emit/installer_smoke/` — the range step's driver (delta 2).
- `delegation-kit/gate-tests/check-gate-tamper/good/staged-files` — the added path (delta 3).
- `delegation-kit/gate-tests/check-gate-tamper.test.sh` — the workflow-path pair beside case H (delta 3).
- `docs/delegation-kit/SPEC.md` — the generated mirror (delta 1).
- `docs/installer/SPEC.md` — the generated mirror (delta 2).

## Retired spellings

- `the install manifest joins it on the same ground` — the knob row's union sentence (delta 1).
- `counts the manifest as meta-layer` — the hooks paragraph's reading (delta 2).

## Definition of Done

- [ ] **Causal completeness** — every point of canon-kit/SPEC.md §The causal-completeness check holds for each new state, event, interface and obligation.
- [ ] **Instruction surfaces: instruction only** — the gate's finding and help carry the remedy, never the grounds.
- [ ] **Merged with no information lost** — each addition re-phrases the canonical-spec text it refines rather than appending to it.
- [ ] **Amendment deleted** — this file removed on merge (`ls installer/SPEC-*.md`).
- [ ] **Removals propagated** — `## Retired spellings` holds.
- [ ] **Deployed and run** — the consumer smoke's per-profile step 1 green on its legs over `delegation` and `full`, and the packed binary's `check-gate-tamper --range` over a scratch consumer's install commit reads clean at the template's knob value.
- [ ] **Entry moved** — `install-commit-tamper-range` moves to Done before the drain stage.
- [ ] **Gaps filed** — cross-component gaps discovered during the work filed as debt tasks (a build-time causal gap is resolved that session, not deferred).
