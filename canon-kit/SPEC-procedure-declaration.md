# SPEC amendment: procedure-declaration

Pairs `procedure-declaration-gate`. A session asked to run a documented procedure sometimes copies a past run's commands out of old work directories or transcripts instead, and a procedure written as loose steps invites it: nothing on the page says whether one command runs the whole thing. This amendment adds a declaration a procedure section opens with, `Procedure: <command>` or `Procedure: steps`, and a born-native gate, `check-procedure-declaration`, that holds the declaration to the section and reds an unmarked step list under the headings a consumer names. guard-kit's prior-art advisory reads the same declaration (guard-kit/SPEC-procedure-prior-art.md).

**What the tree does today**, each bullet with the probe that settled it:

- No surface declares a procedure: `git grep -n 'Procedure:' -- ':!TASK-QUEUE.md' ':!*/SPEC-*.md'` finds nothing.
- canon-kit reads section-scoped markdown already: check-install-claim selects `##`-or-deeper sections by a consumer ERE over the heading text, the `^#{2,6}[[:space:]]+` heading grammar a kit literal, the ERE compiled through the crate's matcher (canon-kit/SPEC.md §check-install-claim, *The heading grammar goes through the matcher*).
- A glob-corpus gate armed by its glob knob is the born-native shape here: check-fence-paste-unit's descriptor couples to its knob, declares `install: zero-config` and `armed-by:`, and its knob defaults empty to a clean `0 page(s)` (`canon-kit/checks/check-fence-paste-unit.gate`; canon-kit/SPEC.md §check-fence-paste-unit).
- This tree's READMEs hold nine sections whose own body lists three or more ordered steps, every one a kit's `## Install`: canon-kit, context-kit, delegation-kit, doctrine-kit, evidence-kit, guard-kit, lifecycle-kit, queue-kit and site-kit. Probe: an `awk` pass over `git ls-files 'README.md' '*/README.md'`, fixtures and `docs/` dropped, counting top-level `N.` and `N)` items outside fences per section.

## What changes

### (1) The declaration {design-bearing} {user-facing: the design agreed with the adopter, relayed by the lead — a README procedure section opens with `Procedure: <command>`, naming one command, or `Procedure: steps`}

**Not yet applied**: a new canon-kit/SPEC.md section, §check-procedure-declaration, after §check-install-claim, opening:

> Invariant: a procedure section says whether one command runs it, and a procedure that needs more than a few steps names that command. A reader who finds loose steps re-derives them, often from a past run's evidence, instead of running what the page owns.
>
> **A section** is a heading line matching the kit literal `^#{2,6}[[:space:]]+` outside a fence, and its **own body**: the lines after it up to the next heading line of any level. A subsection is a section of its own, so a step list belongs to the section whose own body holds it.
>
> **The declaration** is the own body's first non-blank line, when that line opens with `Procedure:` and a space:
>
> - `Procedure: steps` declares a **steps procedure**: the section's steps are the procedure.
> - `Procedure: <command>` declares a **command procedure** for any other text. The command is the rest of the line, trimmed, with one code span wrapping the whole of it removed, so `` Procedure: `make release` `` and `Procedure: make release` declare the same command.
>
> **A step** is a line of the own body outside a fence that opens, unindented, with an ordered-list marker: one to nine digits, then `.` or `)`, then whitespace. A nested or indented item is part of the step above it, never a step.
>
> - **Why the first line.** The declaration is the reader's first fact about the section, before any step invites a copy, and a reader holding the section's heading finds it without scanning. One position gives one grammar for every reader of it, the gate and guard-kit's advisory alike.
> - **Why a code span is stripped.** A page renders a command in a code span by habit, and a declaration whose meaning moved with that habit would make the two spellings two commands.

### (2) The gate's arms {design-bearing} {user-facing: the adopter's terms relayed by the lead — a `steps` procedure of three or more steps reds, since it wants a command; an unmarked step list reds under a heading set the consumer configures; the knobs are `CANON_KIT_PROCEDURE_*`}

**Not yet applied**: §check-procedure-declaration continues:

> - **Corpus:** files matching `CANON_KIT_PROCEDURE_GLOBS`, an array of globs expanded through the pruning walk like every canon-kit glob knob, read as markdown and byte-sorted by path, default empty. An empty expansion is a clean `0 file(s)`. Fenced code and the front-matter span are never read, so a fenced list is no step list and a fenced `Procedure:` line is no declaration.
> - **Arm A — a steps procedure past its bound.** A steps procedure with more steps than `CANON_KIT_PROCEDURE_STEPS_MAX` is a finding, since a procedure that long wants one command a reader runs whole. So is a steps procedure with no step, which declares a procedure its section does not hold. `off` turns the bound off and keeps the empty-procedure finding.
> - **Arm B — an undeclared step list.** A section whose heading text matches a `CANON_KIT_PROCEDURE_HEADINGS` member, and whose own body holds a step with no declaration, is a finding. The heading text is the heading line less its `#` run and the whitespace after it, matched by each member as an ERE through the crate's matcher (gate-sdk/SPEC.md §The POSIX ERE matcher). An empty set, the default, turns arm B off.
> - **Arm C — a declaration that does not parse.** A `Procedure:` line anywhere in an own body but its first non-blank line is a finding, since no reader looks for it there. So is a command declaration whose command is empty.
> - **Valve: the declaration.** A section the heading set selects is declared, never exempted. A list under it that is no procedure moves under a heading the set does not select.
>
> A command procedure is not judged further: whether its command runs is §check-fence-run's and §check-command-liveness's question, and a command section may hold steps that explain what it does.
>
> **Red** names the file, the heading's line, the arm and, for arm A, the step count against the bound. Arm A's `help:` line is *name the command that runs the steps: `Procedure: <command>`*; arm B's, *open the section with `Procedure: <command>`, or `Procedure: steps` for a short list*; arm C's, *move the declaration to the section's first line, with its command*. The clean line counts files, command procedures and steps procedures, so an armed corpus that declares nothing reads zero rather than passing unseen. **Exit 2:** a `CANON_KIT_PROCEDURE_STEPS_MAX` other than a non-negative integer or `off`, or a heading member the matcher refuses. **Exit 3:** an unreadable file. `tier=precommit`, `install: zero-config`, armed by `CANON_KIT_PROCEDURE_GLOBS`.
>
> **Honest limits.** The gate reads the page, never the session: it cannot see a session copying past commands while the page declares its command, which is guard-kit's advisory's ground (guard-kit/SPEC.md §The prior-art advisory). A heading the set misses holds an undeclared list unread, and the set's quality is the consumer's, as a pattern's is under §check-install-claim.

### (3) The knobs {design-bearing} {user-facing: the adopter's terms relayed by the lead — the heading set is the consumer's}

**Not yet applied**: canon-kit/SPEC.md §Layout and configuration's knob roster gains, after `CANON_KIT_FENCE_PASTE_PAGES`:

> - `CANON_KIT_PROCEDURE_GLOBS` — the files `check-procedure-declaration` reads, an array of globs, default empty. `CANON_KIT_PROCEDURE_HEADINGS` — an array of EREs selecting the headings whose sections arm B holds to a declaration, default empty, which turns arm B off. `CANON_KIT_PROCEDURE_STEPS_MAX` — the steps a steps procedure may hold, a non-negative integer or `off`, default `2`. The table validator refuses a malformed bound at exit 2 (§check-procedure-declaration).

`native/src/knobs/canon_kit.rs` gains the three rows: two indexed rows defaulting empty and a scalar defaulting `2`, the scalar under the table validator.

- **Why the bound is a knob and the heading set has no default.** Which headings name procedures is a consumer's vocabulary: an `Install` heading here is a procedure and elsewhere a link list, so a kit default would publish one project's page shape as a kit fact. The bound is a calibration the adopter's design fixes at two and a consumer may move, `off` among its values.

### (4) The declaration reader, shared {design-bearing}

**Not yet applied**: the section reader lives in `native/src/gates/procedure_declaration.rs` as one crate function: given a file's text and a heading's text, it returns the section's declaration, steps or a command, or none. The gate and guard-kit's prior-art advisory both call it, so the two read one grammar.

- **Why one reader.** The advisory quotes a section's declared command to a session. A second reading of the grammar could quote a command the gate never judged.

### (5) This repo's binding {design-bearing}

**Not yet applied**: `scripts/canon-config.knobs` sets `CANON_KIT_PROCEDURE_GLOBS[] = README.md` and `CANON_KIT_PROCEDURE_GLOBS[] = */README.md`, and leaves `CANON_KIT_PROCEDURE_HEADINGS` empty. `scripts/gates.list` registers the gate.

- **Why bind it with no heading set.** Every gate here runs on this tree. Arm C and arm A hold every declaration a README gains from the day it lands, and the clean line counts what is declared. A heading set naming `Install` would red the nine kit READMEs whose install lists run three to seven steps, each wanting a command or a shorter list, which is that set's own unit and is filed as a gap, never folded into this one.

### (6) Registration and the fixture pair {mechanical}

**Not yet applied**:

- `canon-kit/checks/check-procedure-declaration.gate`: `# graph: couples=knob:CANON_KIT_PROCEDURE_GLOBS dir=one valve=none tier=precommit`, `# install: zero-config`, `# armed-by: CANON_KIT_PROCEDURE_GLOBS`, and a `# spec:` binding to canon-kit/SPEC.md §check-procedure-declaration.
- The module registered in `native/src/gates/mod.rs`.
- The fixture pair under `canon-kit/gate-tests/check-procedure-declaration/`, each with its `scripts/canon-config.knobs` setting the globs and a heading member:
  - `good/`: a command procedure in a code span, a steps procedure of two, a selected heading declared, an undeclared list under an unselected heading, and a fenced list under a selected heading.
  - `bad/`: a steps procedure of three (arm A), a steps procedure with no step (arm A), an undeclared list under a selected heading (arm B), a declaration on a later line (arm C), and an empty command (arm C).
- The crate's unit tests hold the exit-2 bound and heading refusals, the `off` bound, the code-span strip, and the shared reader's answer per section shape.
- canon-kit/README.md's gate roster and `canon-kit/smoke/install.sh` gain the gate.

## Producers and consumers

- **The declaration.**
  - Producer: an author writing a procedure section, in a file the corpus globs name.
  - Deployed: this repo, under delta 5's binding, holding every declaration a README gains; and the in-house adopter whose design this is, under its own heading set *(inferred: its configuration is out of tree and was relayed by the lead)*.
  - Consumers: the gate's three arms, through the shared reader; guard-kit's prior-art advisory, through the same reader, which quotes a command declaration or names a steps section (guard-kit/SPEC-procedure-prior-art.md); and the reader of the page, who runs the command or the steps.
- **`CANON_KIT_PROCEDURE_GLOBS`.** Producer: consumer config; this repo's delta 5. Consumers: the gate's corpus walk, and its descriptor's `couples=knob:` token, which selects it at commit time for a matched file.
- **`CANON_KIT_PROCEDURE_HEADINGS`.** Producer: consumer config; empty here. Consumers: arm B, and the matcher's compile at the table's validation.
- **`CANON_KIT_PROCEDURE_STEPS_MAX`.** Producer: the kit's table default, or consumer config. Consumers: the table validator and arm A.
- **The findings and the clean line.** Producer: the gate. Consumers: the committing author through the output contract; the adopter's count of undeclared step-list procedures, which reads arm B's findings, the KPI only this gate counts.
- **Point 2, roster-holding readers.** The gate lands in `scripts/gates.list`, canon-kit/README.md's gate roster, `canon-kit/smoke/install.sh`, docs/enforcement.md and the generated graph `docs/check-graph.html`; its knobs in canon-kit/SPEC.md §Layout and configuration, `native/src/knobs/canon_kit.rs` and the knob roster `--emit knob-roster` derives from that table. Roster probe: `git grep -n -e 'check-fence-paste-unit' -e 'CANON_KIT_FENCE_PASTE_PAGES' -- ':!docs/posts'` over the tracked tree, which names every surface the last born-native canon-kit glob gate landed on.
- **Point 5, narrowing.** None. The gate is new, and no reader's corpus narrows.
- **Point 6, every member.** Arm B obliges every selected section, and this repo selects none (delta 5); arm A and arm C oblige every declaration, and this tree holds none yet, by the probe above. The adopter's members are its own.

## Existing sections updated

Roster probe: `git grep -n -e 'check-fence-paste-unit' -e 'CANON_KIT_FENCE_PASTE_PAGES' -- ':!docs/posts'` over the tracked tree.

- canon-kit/SPEC.md §check-procedure-declaration, new (deltas 1 and 2).
- canon-kit/SPEC.md §Layout and configuration, the knob roster (delta 3).
- `native/src/knobs/canon_kit.rs`, the three rows (delta 3).
- `native/src/gates/procedure_declaration.rs`, new, and its registration in `native/src/gates/mod.rs` (deltas 1, 2, 4 and 6).
- `scripts/canon-config.knobs` and `scripts/gates.list` (delta 5).
- `canon-kit/checks/check-procedure-declaration.gate` and `canon-kit/gate-tests/check-procedure-declaration/`, new (delta 6).
- canon-kit/README.md's gate roster and `canon-kit/smoke/install.sh` (delta 6).
- docs/enforcement.md's gate row (delta 6).
- `docs/canon-kit/SPEC.md`, `docs/canon-kit/README.md` and `docs/check-graph.html`, the generated projections (all deltas).

## Retired spellings

- None — the change adds a gate, three knobs and a declaration, and retires no name.

## Definition of Done

- [ ] **Causal completeness** — every point of canon-kit/SPEC.md §The causal-completeness check holds for each new state, event, interface and obligation.
- [ ] **Instruction surfaces: instruction only** — the README roster line carries the gate's invariant, never its grounds.
- [ ] **Merged with no information lost** — each addition re-phrases the canonical-spec text it refines rather than appending to it; the merged spec reads as one document a reader who never saw the amendment can use alone.
- [ ] **Amendment deleted** — this file removed on merge; none remain for the component (`ls canon-kit/SPEC-*.md`).
- [ ] **Removals propagated** — `## Retired spellings` holds.
- [ ] **Deployed and run** — the battery runs the gate on this tree under delta 5's binding, its clean line counting the READMEs the globs name; and a scratch `Procedure: steps` over the three-step `## Install` list of canon-kit/README.md reds arm A under the default bound, then is reverted.
- [ ] **Entry moved** — `procedure-declaration-gate` moves to Done before the drain stage, in the commit that lands the merge.
- [ ] **Gaps filed** — the nine kit READMEs' install lists filed as a gap for a heading set naming `Install`; any other cross-component gap discovered during the work filed as a debt task (a build-time causal gap is resolved that session, not deferred).
