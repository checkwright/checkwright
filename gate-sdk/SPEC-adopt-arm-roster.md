# SPEC amendment: adopt-arm-roster

Pairs `kit-adopt-arms`. The adopt-arm contract says how a kit writes its adoption text, but nothing says which kits owe an arm, so the roster of hand-written instruction lines is found only by reading every README. This amendment states the criterion once, in the contract, and leaves the roster to the READMEs it reads. The probed roster follows, and each arm it names is filed as an entry of its own.

**What the tree does today**, each bullet with the probe that settled it:

- §The adopt-arm contract has one member, delegation-kit's `--install-delegation` (`native/src/emit/mod.rs`' `ARMS`, `git grep -n -l install-delegation`). Its closing paragraph names `--install-doctrine` as predating the contract. It does not name lifecycle-kit's `--install-lifecycle`, whose block is derived from the stage config (lifecycle-kit/README.md step 4).
- No section states when a kit owes an arm: `git grep -n -i -e 'owes an arm' -e 'owe an arm' -e 'adopt arm' -- '*.md' ':!TASK-QUEUE.md' ':!docs'` finds the contract's definition, its §lib/inject.sh neighbours and delegation-kit's member, none a criterion.
- The probed roster. `git grep -n -i -e 'always-loaded instructions' -e 'agent file' -e 'to your .CLAUDE.md' -- '*-kit/README.md' gate-sdk/README.md`, read step by step:
  - drift-kit/README.md's knowledge-friction step has the adopter add one bullet to the always-loaded file by hand. drift-kit ships no arm.
  - delegation-kit/README.md step 2 has the adopter write a `### Agent execution` block, a pre-authorization sentence and the skill pointer, by hand. delegation-kit's arm exists and carries no such clause.
  - lifecycle-kit/README.md asks for no instruction text beyond its own block. This repo's agent file still carries hand-written capture lines for the gap inbox, recurrence stamping and the survey record, which lifecycle-kit and queue-kit own and no README asks an adopter to write.
  - doctrine-kit and lifecycle-kit write their blocks with their own installers.
  - Every other kit's steps create files, such as binding shims, or edit harness settings.
- The README steps above are prose a reader judges. No gate reads them, and none could tell an instruction step from a description without matching on wording.

## What changes

### (1) The criterion {design-bearing} {user-facing: the entry's deliverable, the rule naming which kits owe an arm, settled as an install step that asks for instruction text in a surface the adopter already keeps, with file creation and harness settings out of it and no gate}

**Not yet applied** — §The adopt-arm contract's closing paragraph *`--install-doctrine` predates the contract and keeps its own: its block is a digest derived from rules, not a set of clauses.* is rephrased, and a paragraph follows it:

> `--install-doctrine` and `--install-lifecycle` predate the contract and keep their own: each block is derived, a digest from the doctrine's rules and a roster from the stage config, not a set of verbatim clauses.
>
> **Which kits owe an arm.** A kit owes one when an install step asks the adopter to write instruction text into a surface the adopter already keeps, a line in the always-loaded file or a block in an agent definition. Once the arm lands, that step names the arm and no longer spells the text. A kit with its own derived block carries such text in that block instead.
>
> - **Two kinds of step are not instruction text.** Creating a file the adopter then owns, such as a skill's binding shim, is held by that file's own gates. An edit to harness settings is a permission surface the adopter applies.
> - **No gate holds the criterion.** Telling an instruction step from a description is a judgment. A gate matching a README's wording would be the noisy gate Enforcement-first warns against.

### (2) The roster {mechanical}

**Not yet applied** — each kit the probe names files its own entry, through the gap inbox: a drift-kit arm carrying the knowledge-friction bullet, a delegation-kit clause carrying the agent-execution pointer, and the capture lines riding lifecycle-kit's own block. gate-sdk's own arm is `adopter-practices-file-pattern`'s (gate-sdk/SPEC-practices-clause.md). The SPEC names no kit.

## Producers and consumers

- **The criterion.** Producer: delta 1. Consumers: a kit author adding an install step, and the reader drafting a kit's entry.
- **The roster.** Producer: the READMEs, read under the criterion. Consumers: the filed entries (delta 2).
- **Point 2, roster-holding readers.** None: the SPEC keeps no roster. Probe: as the second bullet above.
- **Point 5, narrowing.** None: no kit's behaviour changes.

## Existing sections updated

Roster probe: as the second bullet above, over the tracked tree.

- `gate-sdk/SPEC.md` §The adopt-arm contract — the rephrased paragraph and the criterion (delta 1).
- `docs/gate-sdk/SPEC.md` — the generated mirror (delta 1).

## Retired spellings

- `predates the contract and keeps its own: its block is a digest`, the closing sentence, becomes the two predating installers (delta 1).

## Definition of Done

- [ ] **Causal completeness** — every point of canon-kit/SPEC.md §The causal-completeness check holds for each new state, event, interface and obligation.
- [ ] **Instruction surfaces: instruction only** — no new message.
- [ ] **Merged with no information lost** — the predating paragraph is rephrased, not appended to.
- [ ] **Amendment deleted** — this file removed on merge (`ls gate-sdk/SPEC-*.md`).
- [ ] **Removals propagated** — `## Retired spellings` holds.
- [ ] **Entry moved** — `kit-adopt-arms` moves to Done before the drain stage.
- [ ] **Gaps filed** — cross-component gaps discovered during the work filed as debt tasks (a build-time causal gap is resolved that session, not deferred).
