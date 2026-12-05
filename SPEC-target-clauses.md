# SPEC amendment: target-clauses

Pairs `adopt-arm-per-target-clauses`. gate-sdk/SPEC.md §The adopt-arm contract selects clauses per run, never per target: a full run appends every missing clause to every target, so a target taking part of a roster declines the rest by one trim block each. This repo's `CLAUDE.md` takes delegation-kit's `protocol-pointer` alone and carries six trims, eighteen always-loaded lines; its five agent definitions carry fourteen more. This amendment lets a consumer name the clauses each target takes, read by the arm and its parity gate alike, and retires the twenty trims here.

**What the tree does today**, each bullet with the probe that settled it:

- The contract's argv narrows a run with `--clauses`, and a re-run appends a missing selected clause to every target. Probe: `./native/target/release/checkwright-gates --emit md-section gate-sdk/SPEC.md "The adopt-arm contract"`.
- Three members ride the contract; delegation-kit's roster holds seven clauses, gate-sdk's and drift-kit's one each. Probe: `grep -c '^## ' delegation-kit/templates/clauses.md gate-sdk/templates/clauses.md drift-kit/templates/clauses.md`.
- The trims: `CLAUDE.md` 6, `.claude/agents/stage-session.md` 4, `consult-session.md` 3, `hotfix-session.md` 3, `audit-sweep.md` 2, `edit-sweep.md` 2, all delegation-kit's. Probe: `git grep -c 'clause-trim:' -- CLAUDE.md .claude/agents`.
- The readers of a targets knob are the three adopt arms and the three parity gates alone. Probe: `git grep -l 'CLAUSE_TARGETS' -- native/src`.
- The knob grammar has a keyed shape, `NAME[key] = value`, which takes no environment override. Probe: `./native/target/release/checkwright-gates --emit md-section gate-sdk/SPEC.md "The knob file"`; `grep -n 'Row::keyed' native/src/knobs/*.rs`.

## What changes

### (1) A member may declare a per-target clause selection {design-bearing} {user-facing: the entry's direction, a per-target clause list read by both the adopt arm and its parity gate, on a companion knob}

**Not yet applied.** gate-sdk/SPEC.md §The adopt-arm contract gains a bullet after *Targets come from the kit's knob*:

> - **A target may name the clauses it takes**, in the member's keyed selection knob, `<KIT>_TARGET_CLAUSES[<target>] = <clause>[,<clause>…]`, where `<target>` is the target exactly as the targets knob spells it. A target with no key takes every clause. A key naming no target, a clause outside the roster and an empty value are refused at exit 2 by the arm and by the gate, naming the knob and the key, so a misspelled key never hands a target the whole roster. A run writes, in each target, the clauses both its selection and `--clauses` hold, and removes every block, trim included, of a clause `--clauses` names, every clause by default, that lies outside its selection. A run naming one clause touches that clause alone. A member declares the knob only while its roster holds more than one clause, since a one-clause target takes it or leaves the targets knob.

The *Its parity gate* bullet gains: "A block of a clause outside its target's selection is a finding, a trim included, since the next run that names its clause removes it, and a run narrowed by `--clauses` leaves it until a full run." The *declared trim* bullet's second sentence becomes: "So a target can decline one clause and keep it declined; a target declining several names the ones it takes instead."

The *argv* bullet's "A block of an unselected clause is left where it stands" becomes "A block of a clause outside the run's `--clauses` is left where it stands, an outside-selection block included".

- **Why a companion knob and not a form of the targets element.** Every reader of a targets knob keeps its reading, an element stays a bare path, and the per-target list is one keyed line a consumer adds beside it.
- **Why a selection and not a second trim form.** A trim is a block in the target, so a target taking one clause of seven carries six; a selection is one line in the consumer's config and costs the target nothing.

**Honest limit:** a target whose path holds `]`, `=` or a tab cannot be a key, and takes every clause with its declines trimmed.

`native/src/adopt.rs`' `Member` gains a `selection: Option<&'static str>` field. `Member::arm` and `Member::parity` read it through the knob layer, validate each key against the resolved targets and each value against the rendered roster, and narrow per target: `install` takes a per-target name set, and a new pass removes the outside-selection blocks through `marker::uninstall_block` in the same all-or-nothing write.

### (2) delegation-kit declares the knob {design-bearing} {user-facing: the entry's direction, `check-delegation-clauses` first}

**Not yet applied.** delegation-kit is the one member whose roster holds more than one clause. `native/src/emit/install_delegation.rs`' member names `DELEGATION_KIT_TARGET_CLAUSES`; gate-sdk's and drift-kit's members name none.

- delegation-kit/SPEC.md §Layout and configuration gains, after `DELEGATION_KIT_CLAUSE_TARGETS`: "`DELEGATION_KIT_TARGET_CLAUSES` — keyed, default empty: the clauses each target takes, keyed by the target as `DELEGATION_KIT_CLAUSE_TARGETS` spells it, its value comma-separated clause names (gate-sdk/SPEC.md §The adopt-arm contract); a target with no key takes every clause."
- `native/src/knobs/delegation_kit.rs` gains `Row::keyed("DELEGATION_KIT_TARGET_CLAUSES", &[])`.
- delegation-kit/SPEC.md §install-delegation, the paragraph *Where each clause goes is the consumer's call, made by trim*, becomes "…made by selection." and its last two sentences become: "A consumer names the clauses each target takes in `DELEGATION_KIT_TARGET_CLAUSES`. A file holding one kind, the always-loaded agent file with `protocol-pointer` alone, names that kind, and a trim is left for the single clause a target declines with a reason of its own." The `check-delegation-clauses` paragraph's couples sentence gains `knob:DELEGATION_KIT_TARGET_CLAUSES`, and so do `delegation-kit/checks/check-delegation-clauses.gate`'s `couples=` and the member's knob list in `native/src/gates/mod.rs`.
- delegation-kit/README.md: Install step 2's "trim the passage clauses there" becomes "name `protocol-pointer` alone for it in `DELEGATION_KIT_TARGET_CLAUSES`", and Optional step 5 gains "name the clauses a target takes in one `DELEGATION_KIT_TARGET_CLAUSES[<path>] = <clause>,…` line" before the trim sentence, which becomes "decline a single clause in one target by replacing its block's content with …".
- `delegation-kit/templates/delegation-config.knobs` gains a commented `# DELEGATION_KIT_TARGET_CLAUSES[<path>] = <clause>[,<clause>…]` line below the targets line.

### (3) This repo's trims retire {mechanical}

**Not yet applied.** `scripts/delegation-config.knobs` gains one line per target below its targets, the selection the trims encode today:

| Target | Clauses |
|---|---|
| `.claude/agents/stage-session.md` | `wait-in-turn,producer-record,durable-findings` |
| `.claude/agents/consult-session.md` | `wait-in-turn,producer-record,durable-findings,resume-journal` |
| `.claude/agents/hotfix-session.md` | `wait-in-turn,producer-record,durable-findings,resume-journal` |
| `.claude/agents/audit-sweep.md` | `wait-in-turn,producer-record,isolated-child,resume-journal,child-return` |
| `.claude/agents/edit-sweep.md` | `wait-in-turn,producer-record,durable-findings,resume-journal,child-return` |
| `CLAUDE.md` | `protocol-pointer` |

The trims' reasons are the placement rule §install-delegation owns, so the lines carry one `# spec:` binding to it and no per-line reason. The comment above the targets, which says each definition trims what its role owes otherwise and that `CLAUDE.md` trims every passage clause, is rewritten to say each target names the clauses it takes. A `--install-delegation` run then removes the twenty trim blocks. `.workflow/always-loaded-baseline.txt` is regenerated if the always-loaded meter reds on the shrink (context-kit/SPEC.md §The always-loaded meter).

### (4) The cases {mechanical}

**Not yet applied.**

- `check-delegation-clauses`' pair: `good/` names a selection for its agent definition and carries only those blocks; `bad/` carries a rendered block of a clause outside a target's selection, which reds.
- `native/src/adopt.rs`' tests: a key naming no target, an unknown clause and an empty value each refuse at exit 2 and write nothing; a run writes the selection alone and removes an outside-selection block and an outside-selection trim; `--clauses` intersects the selection, and a `--clauses` run leaves another clause's outside-selection block where it stands; a target with no key takes every clause.
- delegation-kit/smoke/install.sh's round trip gains a selection on one scratch target, asserting its blocks after the run and the gate clean.

## The seam

The keyed selection, its validation and its reading in `native/src/adopt.rs` are kit mechanism. Which clauses a target takes is consumer config, empty by default, so an adopter that sets nothing meets no change. This repo's six selection lines are its own config.

## Producers and consumers

- **`DELEGATION_KIT_TARGET_CLAUSES`.** Producer: a consumer's delegation config; deployed here by delta 3's six lines. Consumers: `--install-delegation` and `check-delegation-clauses`, through `Member`.
- **The outside-selection finding.** Producer: `check-delegation-clauses`. Consumers: the committing session, CI, `--run`. Its remedy is the arm's re-run, which the help names.
- **Point 2, roster-holding readers.** The new knob reaches the knob table and `--emit knob-roster`, `check-docs-cmd`'s static names, the descriptor's `couples=` and `check-reads-couples`, the member's knob list in `native/src/gates/mod.rs`, and §Layout and configuration. Probe at merge: `git grep -n 'DELEGATION_KIT_CLAUSE_TARGETS' -- . ':!*SPEC-*.md'`.
- **Point 5.** A selection narrows the clauses a target holds. The parity gate never reds on a missing block, so no reader loses a red; the always-loaded meter reads the shrink as a count change, its red condition a baseline mismatch, discharged by delta 3's regeneration.
- **Point 6.** Each of this repo's six targets is named with its selection in delta 3's table.

## Existing sections updated

Roster probe: `git grep -n -e 'clause-trim' -e 'CLAUSE_TARGETS' -e 'made by trim' -- . ':!*SPEC-*.md'`, run over the tracked tree.

- `gate-sdk/SPEC.md` §The adopt-arm contract (delta 1).
- `native/src/adopt.rs`, `native/src/emit/install_delegation.rs`, `native/src/emit/install_gate_sdk.rs` and `native/src/emit/install_drift.rs`, the `Member` field (deltas 1 and 2).
- `delegation-kit/SPEC.md` §install-delegation and §Layout and configuration (delta 2); its testing section's pair and smoke paragraphs (delta 4).
- `native/src/knobs/delegation_kit.rs`, `native/src/gates/mod.rs`, `delegation-kit/checks/check-delegation-clauses.gate` and `native/src/gates/delegation_clauses.rs` (delta 2).
- `delegation-kit/README.md` and `delegation-kit/templates/delegation-config.knobs` (delta 2).
- `scripts/delegation-config.knobs`, `CLAUDE.md`, `.claude/agents/stage-session.md`, `.claude/agents/consult-session.md`, `.claude/agents/hotfix-session.md`, `.claude/agents/audit-sweep.md`, `.claude/agents/edit-sweep.md` and `.workflow/always-loaded-baseline.txt` (delta 3).
- `delegation-kit/gate-tests/check-delegation-clauses/` and `delegation-kit/smoke/install.sh` (delta 4).
- `.workflow/release-declarations.md`: `DELEGATION_KIT_TARGET_CLAUSES` under *Knob changes*, `check-delegation-clauses` under *New and tightened gates* as reddening an outside-selection block where the knob is set, and `--install-delegation` under *Behavior changes* (deltas 1 and 2).
- `docs/gate-sdk/SPEC.md`, `docs/delegation-kit/SPEC.md` and `docs/delegation-kit/README.md`, the generated mirrors (all deltas).

## Retired spellings

- None — the trim keeps its spelling and contract; this repo's trim blocks go, but no name retires.

## Definition of Done

- [ ] **Causal completeness:** every point of canon-kit/SPEC.md §The causal-completeness check holds for each new state, event, interface and obligation.
- [ ] **Instruction surfaces: instruction only:** the README steps instruct and carry no grounds.
- [ ] **Merged with no information lost:** §The adopt-arm contract and §install-delegation read as one document with the selection beside the trim.
- [ ] **Amendment deleted:** this file is removed on merge (`ls SPEC-*.md`).
- [ ] **Removals propagated:** `git grep -c 'clause-trim:' -- CLAUDE.md .claude/agents` counts none.
- [ ] **Entry moved:** `adopt-arm-per-target-clauses` moves to Done before the drain stage.
- [ ] **Gaps filed:** cross-component gaps discovered during the work are filed as debt tasks. A causal gap found at build time is resolved in that session, not deferred.
