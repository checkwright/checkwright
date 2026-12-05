# SPEC amendment: clause-target-alias

Pairs `clause-target-alias-refusal`. Two clause targets spelling one file differently, such as `AGENTS.md` and `./AGENTS.md`, each keyed with its own selection, each plan a rewrite of that file; the later plan wins, the arm succeeds, and the parity gate then reds under the other spelling's selection. gate-sdk/SPEC.md §The adopt-arm contract states no physical-uniqueness requirement. The per-target selection is unreleased since v0.68.0, so the contract can take one without a declared break.

**Direction (queue entry):** refuse two targets resolving to one file, naming both spellings, or state the requirement in that section; the native change and its case.

**What the tree does today**, each bullet with the probe that settled it:

- `selection` validates each key by exact string against the targets knob's spellings and never resolves a path. Probe: `grep -n 'pub fn selection' -A40 native/src/adopt.rs`.
- `install` plans one rewrite per target spelling from the bytes read before any write, so two spellings of one file yield two plans and the later rename wins. Probe: `grep -n 'fn install' -A40 native/src/adopt.rs`.
- The arm and the gate both reach the selection through `Member::selection`, and only delegation-kit's member declares a selection knob. Probe: `grep -n 'self.selection(' native/src/adopt.rs`; `git grep -n 'selection: Some' -- native/src`.
- `DELEGATION_KIT_TARGET_CLAUSES` is a pending *Knob changes* bullet, so the selection has not shipped. Probe: `grep -n 'TARGET_CLAUSES' .workflow/release-declarations.md`; `git show v0.68.0:native/src/adopt.rs | grep -c 'TARGET_CLAUSES\|fn selection'` prints 0.

## What changes

### (1) Two spellings of one file must take one selection {design-bearing} {user-facing: narrows the admitted selection config}

**Decision (spec stage):** the refusal is scoped to aliased targets whose selections differ. Two spellings with one selection, or with none, plan identical rewrites of the file from the same bytes, so the result is what one spelling writes, and v0.68.0 already admits such a targets list. Refusing every alias would refuse a config v0.68.0 accepted, a declared break this unit does not need.

**Not yet applied.** In gate-sdk/SPEC.md §The adopt-arm contract, the selection bullet gains, after "So a misspelled key never hands a target the whole roster.":

> Two targets whose paths resolve to one existing file, each link followed, are one file: where their selections differ, compared as sets of clauses with a key's absence reading as every clause, the arm and the gate refuse at exit 2 naming the knob and both spellings, since each run's later write would win and the gate would red under the other.

The bullet's **Honest limit** gains: "Two hard links to one file, and two spellings a case-insensitive file system folds together where the resolution keeps the spelled case (inferred), read as two files."

`Member::selection` in `native/src/adopt.rs` runs the check after `selection` validates the keys, over the targets that exist, resolved with `walk::canonical_path` against the working directory, as `marker::target` resolves a target for the arm and the gate reads one from the repository root. An absent target takes no part, since the arm refuses it at exit 3 and the gate refuses an in-tree one at exit 2 or counts an outside one unreachable, each after this check. The help names the remedy: "spell the file once in <targets knob>, or give both spellings one selection".

### (2) The cases {mechanical}

**Not yet applied.**

- `native/src/adopt.rs`' tests: over a temporary file, two spellings with differing selections refuse naming both and the knob; two spellings with one selection, two with none, two naming the same clauses in another order, and one keyed with every clause beside one with no key, are admitted.
- `delegation-kit/smoke/install.sh`, beside its selection case: a targets knob naming one agent file twice, `./`-prefixed once, with two different selections, makes `--install-delegation` and `check-delegation-clauses` both exit 2 and leaves the file's bytes unchanged.

### (3) The declaration {mechanical}

**Not yet applied.** In `.workflow/release-declarations.md`, the pending `DELEGATION_KIT_TARGET_CLAUSES` bullet under *Knob changes* and the pending `check-delegation-clauses` bullet under *New and tightened gates*, which restates the gate's refusals of a bad key, an unknown clause and an empty value, each add the refusal of two spellings of one file keyed with different selections, beside their other exit-2 refusals. They amend unreleased bullets and are no break.

## Producers and consumers

- **The alias refusal.** Producer: `Member::selection`. Consumers: `--install-delegation` (writes nothing, exit 2, `--remove` included, since the arm reads the selection before it branches, as it does for a misspelled key) and `check-delegation-clauses` (exit 2 before any target is judged), each through the one function. A member declaring no selection knob never reaches it.
- **Point 2.** No name is minted: the refusal is a new exit-2 case of the existing selection validation.
- **Point 5.** The admitted config narrows. Red condition: a consumer whose targets knob spells one file twice with differing selections meets exit 2 from the arm and the gate, where the arm wrote and the gate redded.
- **Point 6.** No corpus member is newly obliged. This repo's targets knob spells each file once (`scripts/delegation-config.knobs`).

## Existing sections updated

Roster probe: `git grep -n -e 'misspelled key' -e 'TARGET_CLAUSES' -e 'an empty value' -- gate-sdk/SPEC.md delegation-kit/SPEC.md delegation-kit/README.md .workflow/release-declarations.md`, run over those paths. Its hits in delegation-kit/SPEC.md and delegation-kit/README.md cite the contract and restate none of its refusals.

- gate-sdk/SPEC.md §The adopt-arm contract: the selection bullet and its honest limit (delta 1).
- `native/src/adopt.rs` (deltas 1 and 2).
- `delegation-kit/smoke/install.sh` (delta 2).
- `.workflow/release-declarations.md`, the `DELEGATION_KIT_TARGET_CLAUSES` and `check-delegation-clauses` bullets (delta 3).
- `docs/gate-sdk/SPEC.md`, the generated mirror (delta 1).

## Retired spellings

- None — no name changes; the refusal is a new case of an existing check.

## Definition of Done

- [ ] **Causal completeness:** every point of canon-kit/SPEC.md §The causal-completeness check holds for each new state, event, interface and obligation.
- [ ] **Instruction surfaces: instruction only:** the refusal names both spellings, the knob and the remedy, and carries no grounds.
- [ ] **Merged with no information lost:** §The adopt-arm contract reads as one document with the alias rule stated once.
- [ ] **Amendment deleted:** this file is removed on merge (`ls gate-sdk/SPEC-*.md`).
- [ ] **Removals propagated:** `## Retired spellings` holds.
- [ ] **Entry moved:** `clause-target-alias-refusal` moves to Done before the drain stage.
- [ ] **Gaps filed:** cross-component gaps discovered during the work are filed as debt tasks. A causal gap found at build time is resolved in that session, not deferred.
