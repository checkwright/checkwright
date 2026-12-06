# SPEC amendment: release-note-problem-probe

Pairs `release-note-problem-probe`. Adopters triage each release per change, and a declared bullet gives them what moved and a remedy, never the problem the change solves or a way to tell whether it reaches them. This amendment adds a problem-and-probe field to the declared bullets' grammar, holds it with the grammar reader on the release declaration surface and the note under composition, adds the craft rule, points the release runbook and the upgrade skill at the field, and backfills the pending bullets.

**What the tree does today**, each bullet with the probe that settled it:

- installer/SPEC.md §The upgrade contract fixes each role's lead token and nothing after it. Probe: `./native/target/release/checkwright-gates --emit md-section installer/SPEC.md "The upgrade contract"`.
- The declaration holder reads a bullet off any line whose first non-blank byte is a marker, so an indented sub-bullet is a bullet of its own and reds the lead-token read. The field therefore rides the bullet's own line. Probe: `bullet_body` in `native/src/declaration.rs`.
- `check-tightened-gates-grammar` and `check-release-declaration-parity` are this repo's consumer-declared members. No kit template registers either, so a requirement they hold binds this repo alone. Probe: `git grep -n check-tightened-gates-grammar -- '*.list' '*/templates/*'`, which hits `scripts/gates.list` only.
- The one note under composition is the untagged note `release_bump::untagged_notes` returns, and the parity gate refuses more than one. Probe: `grep -n untagged_notes native/src/gates/release_declaration_parity.rs`.
- The surface holds five bullets: two gates bullets and three behavior bullets, none naming a problem or a probe. Probe: `cat .workflow/release-declarations.md`.

**Required, with no knob.** The reader is a consumer-declared gate, so no kit ships the calibration and *Policy-as-choice* mints no set. This repo binds the field as required in its own gate. The craft rule is generic doctrine, and how a consumer holds it is that consumer's.

**The release body is unchanged.** Schema `1` is frozen, and a probe pair would be schema `2` with no reader asking for it. Each `item` line's `install` URL already reaches the note section holding the bullet and its field.

## What changes

### (1) The field in the note grammar {design-bearing} {user-facing: the queue entry's deliverable, the field both adopters asked for, required by this repo's own gate}

**Not yet applied.** In installer/SPEC.md §The upgrade contract, the Behavior changes bullet's closing paragraph, *The knobs, authoring and behavior lead-token pins bind …*, is deleted, and the two paragraphs below take its place at top level, after the role list and before the `None` paragraph, since they govern every declared section:

> **Every declared bullet names its problem and its probe.** A bullet in a declaration-bearing section but Platforms, which composition derives, carries two labelled clauses on its own line after its lead token and what moved, in this order. `Problem:` states the failure a consumer met before the change, in the consumer's terms. `Probe:` gives either a backticked command a consumer runs in its own tree before upgrading, followed by what its result means, or `none` and why no command decides it: a change every consumer meets, or one none meets until it opts in. The remedy, or "Nothing to do", follows them. A consumer triages a release per bullet off the two clauses, skipping a change its probe says does not reach it.
>
> The knobs, authoring and behavior lead-token pins and this field bind the release declaration surface and the **note under composition** only. No gate reads them on a published note, and notes published before them are not retro-fitted.

### (2) The reader holds the field {design-bearing} {user-facing: none, the reader is this repo's own gate}

**Not yet applied.** In the same section, the paragraph *It also holds the release declaration surface's bullets to the note grammar …* is rewritten to:

> It also holds the release declaration surface's bullets to the note grammar at every commit, in every section the surface carries. Each bullet is read by its role's lead-token rule from the roster table and must carry the problem-and-probe field. The Platforms role is not read from the surface, which carries none because composition derives it. The note under composition, the untagged note `check-release-declaration-parity` reads, is held to the field in the same sections. A bullet whose lead token is unreadable, or whose field is missing or malformed, is a finding naming the file, the section and the bullet, with the lead-token rule or the field's form as the remedy. The smoke's untagged arm reads that surface, so a bullet it cannot read disarms the smoke long before any note is composed. An absent or still-empty section there is accumulation, never a finding. A roster with no gates role leaves the published notes unread and the surface's other rostered sections read. Registry membership is not asserted: a gate renamed or retired since a note shipped would make membership false about history without the record being wrong.

In `native/src/gates/tightened_gates_grammar.rs`:

- A pure predicate over one bullet line, beside the lead-token read. The field holds where the text after the lead token carries `Problem: ` followed by a non-blank clause, then a later `Probe: ` that opens either a backtick span closed on the line or the word `none` followed by a non-blank reason. Each label is matched at its first occurrence.
- `surface_findings` applies it to every bullet whose lead token reads.
- A second pass applies it to each note `release_bump::untagged_notes` returns, in the same roles, under each section's heading or alias. A tagged note is never read for the field.
- The `help:` line names the field's form beside the lead-token rules.
- The module's and `scripts/check-tightened-gates-grammar.gate`'s `spec:` lines name the field.

Cases:

- **Fixture pair.** The `good/` surface gives each bullet the field, one with a `none` probe. The `bad/` surface gains a bullet missing `Problem:` and one whose probe is neither backticked nor `none`, each pinned in `expect.txt`.
- **Unit cases** on the predicate: the field present, `Problem:` absent, `Probe:` before `Problem:`, an empty problem clause, an unclosed backtick, and `none` with no reason.
- **`scripts/gate-tests/check-tightened-gates-grammar.test.sh`** gains three scenarios. An untagged note lacking the field reds, one carrying it passes, and a tagged note lacking it passes.

### (3) The bullet's other readers stop at the field {design-bearing} {user-facing: impact's reach and the releases table's action cell stay what the change's own text gives, so the field cannot widen either}

**Not yet applied.** Two readers scan a bullet's text past its lead token, and the field would feed both:

- `impact` reads every code span of a bullet as a name, and a glob-shaped span reaches any consumer setting a knob of the same anchor class. A probe command carrying `*`, `?` or `[` would reach nearly every consumer. Probe: `code_spans` and `reaches` in `native/src/installer/impact.rs`.
- The releases table marks a knobs bullet as needing action when `→` appears anywhere after its lead token. A knob addition whose field carries an arrow would read as a rename. Probe: `bullet_needs_action` in `native/src/emit/release_table.rs`.

In installer/SPEC.md §impact, the sentence *A note's declaration-bearing bullet **reaches** this consumer when one of these holds:* becomes:

> A note's declaration-bearing bullet **reaches** this consumer when one of these holds over its text before the `Problem:` label, so a probe's command is never read as a name:

In installer/SPEC.md §The releases table, *a bullet carrying `→` anywhere after its lead token* becomes *a bullet carrying `→` after its lead token and before its `Problem:` label*.

In code, one `declaration` helper returns a bullet's text up to its first `Problem: `, or the whole text where there is none. `impact`'s `note_bullets` collects code spans through it, and `bullet_needs_action` looks for the arrow through it. The `fix:` and `silent` lines still print the whole bullet. Unit cases:

- a bullet whose probe span names a registered gate and carries `*` reaches nothing by that span;
- a knob addition whose field carries `→` needs no action;
- a bullet without the field reads as before in both.

### (4) The craft rule *A release note names each change's problem and its probe* {design-bearing} {user-facing: a new craft rule, the entry's deliverable}

**Not yet applied.** doctrine-kit/DOCTRINE.md's craft section gains, at its end and numbered on from the last rule there when it lands:

> **A release note names each change's problem and its probe.** Each change a release note declares names the problem it solves, as a consumer met it, and a probe: a command the consumer runs in its own tree before upgrading, whose result says whether the change reaches it. Where no command decides it, the note says so and why, as for a change every consumer meets or one none meets until it opts in. What moved and the remedy stay. The problem and the probe let a reader skip a change that does not reach it.
>
>     *Under agent work:* the session writing a note holds the change in its fix's terms, the module and the condition corrected, so the note says what moved. A consumer triaging the release holds only its own tree, and a change stated in the fix's terms leaves it re-deriving, bullet by bullet, whether it is affected.
>
>     *Enforced by:* convention. A note's grammar is its project's own, so no kit gate reads it. A project composing notes from a declared surface can hold the field where it already reads that surface's bullets.
>
>     *Stages:* build, close

### (5) The runbook carries the field through composition {mechanical}

**Not yet applied.** In RELEASING.md's skeleton, the declaration-bearing sections bullet's clause *One note bullet per surface bullet, in the same section, each section's lead tokens carried unchanged; the prose may be edited for the reader.* becomes *One note bullet per surface bullet, in the same section, each lead token and each problem-and-probe field carried over; the other prose may be edited for the reader.*

### (6) The upgrade skill reads the probe {mechanical} {user-facing: the upgrade skill's step 2, the triage both adopters asked for}

**Not yet applied.** In lifecycle-kit/templates/upgrade.md, step 2 ends with a sentence after *… and read Gate-authoring changes if you write or shadow gates.*:

> Run each bullet's probe first: a bullet whose probe says the change does not reach you needs no further reading.

### (7) Backfill the declared bullets {mechanical}

**Not yet applied.** Each bullet below gains its field after what moved and before its remedy, with the rest of its text unchanged. These are the satisfying values, one per bullet:

- `check-queue-slug-liveness`. Problem: under a git configuration that breaks `git log`, the gate read no history and passed with an empty retired set, so a retired slug went uncaught. Probe: `git log -1 -- <your queue file>` — an error means you are affected.
- `check-commit-msg`. Problem: in a shallow clone, the range mode under `parent` judged the boundary commit as a root, so a retired name in its message passed. Probe: `git rev-parse --is-shallow-repository` in the checkout your range-mode run uses — `true`, with `GATE_SDK_COMMIT_MSG_RETIRED` bound to `parent`, means you are affected.
- **queue history arms**. Problem: a queue file named other than by its plain path, or a run from another directory, read no history, so a landed slug answered as unlanded. Probe: `git grep -nE -e '--emit (queue-shipped|queue-history|entry-history|roadmap-lag)' -e '--queue '` over your scripts — a hit naming the queue file by a `..`, absolute or linked path, or run outside the work-tree root, means you are affected.
- **`bin/build-native.sh`'s local pattern path**. Problem: a local pattern path the build could not reach was skipped silently, so the build ran without the patterns it names. Probe: `bash gate-sdk/bin/run-gates.sh --emit knob-values GATE_SDK_MSG_PATTERN_FILES_LOCAL`, then `ls -L` on the path it prints — an error other than no such file means you are affected.
- **message-file operands**. Problem: an unreached message file exited as missing and an absent `--dist` as unreadable, so a caller branching on 2 against 3 took the wrong branch. Probe: `git grep -nE 'check-(commit-msg|commit-subject|stamp-subject|dispatch-entry)|release-body'` over your scripts — a hit that branches on the exit code means you are affected.

A bullet another unit of this iteration appends or rewrites (`queue-operand-history-reads`, `pattern-files-shell-split`, `adopter-craft-rules`) depends on its order against this unit:

- **This unit lands first.** The reader reds the bullet until its own landing session writes the field.
- **The other unit lands first.** This delta writes the field on that bullet too, in the same form.

The `--emit stage-rules` bullet is one bullet across this unit and `adopter-craft-rules`. Whichever lands second extends the bullet already on the surface with its rule pointers and adds no second one, and the field is written once, by the first.

## Producers and consumers

- **The field.** Producers: the session landing a kit-shipped change, on the surface, and the composing session, on the note. Consumers:
  - `check-tightened-gates-grammar`, on both, by delta 2's predicate.
  - `checkwright impact`, which reads names from the text before the field only (delta 3) and prints the whole bullet, field included, on its `fix:` and `silent` lines.
  - `--emit release-table`'s action cell, which reads the arrow before the field only (delta 3).
  - The upgrading consumer, by delta 6's step and by reading the note.
  - `check-release-declaration-parity`, `check-release-change-declared`, `check-release-bump`, `--emit release-body` and the table's count cell read lead tokens and bullet counts only, and the field changes neither. Probe: `grep -rln section_bullets native/src`.
- **The rule.** Producer: doctrine-kit/DOCTRINE.md. Consumers: `--emit stage-rules` through its trailer, in build and close; `check-doctrine-registration`'s assertion D; the docs mirror.
- **Point 5.** Delta 3 narrows `impact`'s name corpus and the table's arrow corpus. Neither reader reds: a bullet reaching nothing prints nothing, a `no` cell is no finding, and the narrowing drops the field and the remedy after it from both readers' corpus, text no published note carries in that position. Delta 2 grows the grammar reader's red set by the field, and every member of the live surface is named in delta 7.

## Existing sections updated

Roster probe: `git grep -n 'lead-token pins bind\|It also holds the release declaration surface\|reaches\*\* this consumer\|Action on upgrade\*\* is' -- installer docs/installer`; `git grep -n 'lead tokens carried unchanged' -- RELEASING.md`; `grep -rn 'Gate-authoring changes if you write' lifecycle-kit`.

- `installer/SPEC.md` §The upgrade contract (deltas 1, 2), §impact and §The releases table (delta 3), and its docs mirror.
- `native/src/gates/tightened_gates_grammar.rs`, `scripts/check-tightened-gates-grammar.gate`, its fixture pair and `scripts/gate-tests/check-tightened-gates-grammar.test.sh` (delta 2).
- `native/src/declaration.rs`, `native/src/installer/impact.rs` and `native/src/emit/release_table.rs` (delta 3).
- `doctrine-kit/DOCTRINE.md`'s craft section and its docs mirror (delta 4).
- `RELEASING.md`, the skeleton (delta 5).
- `lifecycle-kit/templates/upgrade.md`, step 2 (delta 6).
- `.workflow/release-declarations.md`: the five bullets (delta 7). It also gains three *Behavior changes* bullets, each with its field: one led by `checkwright impact` (delta 3), one by `--emit stage-rules` naming each landed rule's pointer, this unit's and `adopter-craft-rules`' (delta 4), and one by the upgrade template (delta 6).
- `.workflow/surface-ceiling.txt`, re-stamped for the growth the surface ratchet reports in `installer/SPEC.md` and `lifecycle-kit/templates/upgrade.md` (deltas 1, 2, 3, 6).

## Retired spellings

- None — the field is added and no name is retired.

## Definition of Done

- [ ] **Causal completeness:** every point of canon-kit/SPEC.md §The causal-completeness check holds for each new state, event, interface and obligation.
- [ ] **Instruction surfaces: instruction only:** the rule states the practice, its grounds in *Under agent work*.
- [ ] **Merged with no information lost:** §The upgrade contract reads as one document.
- [ ] **Amendment deleted:** this file is removed on merge (`ls installer/SPEC-*.md`).
- [ ] **Removals propagated:** `## Retired spellings` holds.
- [ ] **Entry moved:** `release-note-problem-probe` moves to Done before the drain stage.
- [ ] **Gaps filed:** cross-component gaps discovered during the work are filed as debt tasks. A causal gap found at build time is resolved in that session, not deferred.
