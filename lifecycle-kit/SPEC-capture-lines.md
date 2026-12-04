# SPEC amendment: capture-lines

Pairs `lifecycle-capture-lines-clause`. Three of lifecycle-kit's obligations bind any session rather than a stage, and no stage, skill or tool loads them for a session outside a stage. They are gap capture, the recurrence stamp and survey capture. context-kit/SPEC.md §The consumer footprint already rules that each costs one resident line in the consumer's always-loaded file. Nothing writes those lines: this repo hand-writes them, and lifecycle-kit/README.md never asks an adopter for them, so an adopter's non-stage sessions are never told the channels exist. This amendment renders the three lines into `--install-lifecycle`'s registration block. The arm then writes them and `check-lifecycle-registration` holds them byte for byte, as it already holds the rest of the block.

**What the tree does today**, each bullet with the probe that settled it:

- `stages::registration_block` renders one paragraph: the queue file, the `/<stage>` roster and the SPEC link (`grep -n 'fn registration_block' -A 12 native/src/stages.rs`). The arm and the gate share it, so a change to it reaches both (lifecycle-kit/SPEC.md §bin/install-lifecycle.sh, *The block is pointer-only, and its roster is derived*).
- This repo's `CLAUDE.md` Housekeeping list hand-writes the three lines as the bullets *Gap capture (any mid-iteration session)*, *Recurrence stamping (any session that judges one)* and *Survey capture (any stage session)* (`grep -n 'Gap capture\|Recurrence stamping\|Survey capture' CLAUDE.md`). The gap capture bullet also carries a clause of this repo's own, the operator-directed direct entry committed with the only-paths form.
- lifecycle-kit/README.md names `--emit file-gap` and `--emit file-survey` in its Use block and in two gate-roster annotations, and asks no adopter to write a line (`grep -n 'file-gap\|file-survey\|recur' lifecycle-kit/README.md`).
- context-kit/SPEC.md §The consumer footprint's lifecycle-kit row names the three lines and says "Each section states its line's cost and earn-back condition". Neither §The committed gap inbox nor §The survey record states one (`head -n 520 lifecycle-kit/SPEC.md | tail -n +267 | grep -n -i 'agent file\|one line\|hook is\|bullet in'` finds no such statement). That claim is false today, and the re-phrased row drops it.
- The block's byte-exact readers are `native/src/stages.rs`' unit tests, the fixture pair `lifecycle-kit/gate-tests/check-lifecycle-registration/` and this repo's `CLAUDE.md` (`git grep -n -l "runs lifecycle-kit's iteration state machine"`). `lifecycle-kit/smoke/install.sh` reads the block by its markers and through the gate, so it follows the renderer.
- `check-lifecycle-registration` declares `LIFECYCLE_KIT_AGENT_FILE`, `LIFECYCLE_KIT_STAGES` and `LIFECYCLE_KIT_QUEUE_FILE`. The arm's roster of nine already holds `LIFECYCLE_KIT_SURVEY_RECORD_FILE` through `check-merge-attrs` (§bin/install-lifecycle.sh).

## What changes

### (1) The three lines in the block {design-bearing} {user-facing: the entry's deliverable, three capture lines rendered into the registration block, settled as one bullet per obligation after the existing paragraph, the survey record's path rendered from its knob, and the consumer's own riders kept outside the block}

**Not yet applied** — `stages::registration_block` renders, after its paragraph and one blank line, three bullets:

> - **Gap capture (any mid-iteration session):** a gap, task or defect goes to the gate binary's `--emit file-gap "<gap>"`, never a queue edit (lifecycle-kit/SPEC.md §The committed gap inbox).
> - **Recurrence stamping (any session that judges one):** stamp a finding that recurred with `--queue recur <slug>`, in the commit you are already making. A session that may not write the queue files the judgment and its grounds as a gap bullet instead (lifecycle-kit/SPEC.md §The committed gap inbox).
> - **Survey capture (any stage session):** read the survey record, `<survey>`, and run its witness before buying a survey. Land one a later stage will want before acting on it, with `--emit file-survey "<question>" "<corpus>" "<oracle>" "<inferred>" "<finding>"` (lifecycle-kit/SPEC.md §The survey record).

`<survey>` is `LIFECYCLE_KIT_SURVEY_RECORD_FILE` as it resolves. The other two lines name no path, since their arms resolve the inbox themselves. Each bullet is the bare imperative of its section and cites it, the shape delegation-kit/SPEC.md §Operative residency's (b) and (c) require. The bound actor is any session, so this tier is the one carrier (context-kit/SPEC.md §The consumer footprint, *Resident once, never once per template*).

§bin/install-lifecycle.sh's paragraph *The block is pointer-only, and its roster is derived* is re-phrased:

> **The block is pointers and the kit's resident imperatives, and its roster is derived.** `crate::stages::registration_block` renders four things. The first is the line naming `LIFECYCLE_KIT_QUEUE_FILE` as the file the repo runs the state machine on. The second is the stage roster as skill invocations (`/<stage>` per `LIFECYCLE_KIT_STAGES` member), and the third the markdown link to the kit SPEC. The fourth is one bullet per any-session obligation whose owning section no session's trigger loads: gap capture, the recurrence stamp and survey capture, the last naming `LIFECYCLE_KIT_SURVEY_RECORD_FILE`. It renders no stage prose and no hand-listed roster, so a reshaped stage set or a moved survey record flows into the block by construction. A consumer's rider on one of those obligations, a direction of its own about filing, say, is the consumer's content and goes outside the markers. The arm and `check-lifecycle-registration` share that renderer, so the emitted block and the certified block cannot diverge.

§check-lifecycle-registration's invariant sentence is re-phrased so it ends "byte-matches the block regenerated from the live stage machine and the survey record's path (`stages::registration_block`)". Its manifest paragraph is unchanged, since `scripts/lifecycle-config.knobs` and the kit's knob table already carry the knob.

lifecycle-kit/README.md Install step 4 is re-phrased so its parenthesis reads "(the state machine, the stage roster as skill invocations, the SPEC link, and one line each telling every session where gaps, recurrences and surveys are filed)".

context-kit/SPEC.md §The consumer footprint's lifecycle-kit roster row is re-phrased:

> - **lifecycle-kit** — the generated registration block (lifecycle-kit/SPEC.md §check-lifecycle-registration), which carries one line per any-session obligation whose owning section no session's trigger loads: gap capture and the recurrence stamp (lifecycle-kit/SPEC.md §The committed gap inbox) and survey capture (§The survey record).

### (2) The code and its declared roster {mechanical}

**Not yet applied** — `native/src/stages.rs`' `registration_block` gains the bullets and reads `LIFECYCLE_KIT_SURVEY_RECORD_FILE` through `walk::knob_scalar`. Its unit tests assert the three bullets and the rendered path. `check-lifecycle-registration`'s declared knobs gain `LIFECYCLE_KIT_SURVEY_RECORD_FILE`, in its registry row in `native/src/gates/mod.rs` and in `lifecycle-kit/checks/check-lifecycle-registration.gate`'s `couples=` as `knob:LIFECYCLE_KIT_SURVEY_RECORD_FILE`. The stale-block `help:` in `native/src/gates/lifecycle_registration.rs` names the knob beside `LIFECYCLE_KIT_STAGES` and `LIFECYCLE_KIT_QUEUE_FILE` as a cause. The arm's roster stays nine, since the union already holds the knob, and §bin/install-lifecycle.sh's roster bullets move the knob into the first bullet's list of what `check-lifecycle-registration` declares, out of the second's.

### (3) The cases {mechanical}

**Not yet applied** — the fixture pair's `good/AGENT.md` is regenerated with the three bullets and its fixture's survey record path. `bad/AGENT.md` keeps its stale-paragraph violation and also carries the bullets, so the one planted violation stays the only finding. `lifecycle-kit/smoke/install.sh`'s install-lifecycle leg gains one assertion: under a relocated `LIFECYCLE_KIT_SURVEY_RECORD_FILE`, a re-run renders the new path into the block and the gate reads it clean.

### (4) This repo's block {mechanical}

**Not yet applied** — `--install-lifecycle` is re-run on this repo, so `CLAUDE.md`'s block carries the three bullets. The three hand-written Housekeeping bullets are deleted. The gap capture bullet's own clause survives outside the block as a Housekeeping bullet of this repo's: "**Direct queue entries:** an operator-directed direct entry is committed with the only-paths form under the shared-index rule above, and is the one exception to gap capture."

### (5) The doctrine digest skips another kit's block {design-bearing} {user-facing: lead ruling, adopters with doctrine-kit installed before lifecycle-kit would otherwise red on re-running `--install-lifecycle`}

**Applied** — `--install-lifecycle` appends its block at the end of the agent file, which in a consumer that installed doctrine-kit first lands it under the doctrine digest heading. Its three new bold bullets then read to `check-doctrine-registration` assertion C as digest bullets owning no rule. doctrine-kit/SPEC.md §check-doctrine-registration gains the paragraph **Another kit's block is never digest content**: B, C and F read the digest section past every whole-line marker pair another kit wrote, a begin with no end bounding nothing. That retires the heading-bounded limit for kit-written content only; an adopter's own bullet under the heading stays graded. `native/src/gates/doctrine_registration.rs`' digest walk skips those lines, with unit tests, and `doctrine-kit/gate-tests/check-doctrine-registration.test.sh` gains the skipped and the unpaired cases. The verdict moves from red to clean, declared in `.workflow/release-declarations.md`. It lands before deltas 1–4, so the consumer smoke is green at every commit.

## The seam

Kit mechanism is the three lines and their renderer. The survey record's path is consumer config. A consumer's rider on an obligation, such as this repo's direct-entry exception, is consumer content and stays outside the markers.

## Producers and consumers

- **The three bullets.** Producer: `stages::registration_block`, through `--install-lifecycle` (delta 1). Consumers: every session reading the always-loaded file, and `check-lifecycle-registration`, which certifies the block byte for byte.
- **`LIFECYCLE_KIT_SURVEY_RECORD_FILE` in the block.** Producer: the knob. Consumers: the renderer and the gate (delta 2), and already `--emit file-survey`, `check-survey-record` and `check-merge-attrs`, so the line and its arm name one file.
- **Point 2, roster-holding readers.** The gate's declared knobs and its descriptor's `couples=` (delta 2), read by `check-knob-citation` and the coupling graph `docs/check-graph.html`. Roster probe: `git grep -n -l -e 'registration_block' -e check-lifecycle-registration -- ':!docs/posts' ':!TASK-QUEUE.md'`.
- **Point 5, narrowing.** The gate's verdict now also depends on the survey record path. A consumer whose block was written before the change reads stale until it re-runs the arm. That is the gate's ordinary red after a renderer change, and its `help:` already names the re-run.
- **Point 6, members.** The block's byte-exact readers are the three named in the last bullet of *What the tree does today*, each given its value in deltas 2, 3 and 4.

## Existing sections updated

Roster probe: as point 2, over the tracked tree.

- `lifecycle-kit/SPEC.md` §bin/install-lifecycle.sh — the block paragraph (delta 1) and the declared-roster bullets (delta 2).
- `lifecycle-kit/SPEC.md` §check-lifecycle-registration — the invariant sentence (delta 1).
- `lifecycle-kit/README.md` — Install step 4 (delta 1).
- `context-kit/SPEC.md` §The consumer footprint — the lifecycle-kit roster row (delta 1).
- `native/src/stages.rs` — the renderer and its tests (delta 2).
- `native/src/gates/mod.rs`, `native/src/gates/lifecycle_registration.rs` and `lifecycle-kit/checks/check-lifecycle-registration.gate` — the declared knob, its help line and its coupling (delta 2).
- `lifecycle-kit/gate-tests/check-lifecycle-registration/` — the regenerated pair (delta 3).
- `lifecycle-kit/smoke/install.sh` — the relocated-path assertion (delta 3).
- `CLAUDE.md` — the re-rendered block, the three deleted bullets and the direct-entry bullet (delta 4).
- `docs/check-graph.html` — the generated coupling graph (delta 2).
- `.workflow/surface-ceiling.txt` — the ceiling re-stamp for `CLAUDE.md`, whose resident text grows by the direct-entry bullet and the survey record's path (`--emit always-loaded --ceiling`, context-kit/SPEC.md §The surface ratchet; delta 4).
- `.workflow/release-declarations.md` — a bullet telling a consumer to re-run `--install-lifecycle` (delta 1).
- `docs/lifecycle-kit/SPEC.md`, `docs/lifecycle-kit/README.md` and `docs/llms-full.txt` — the generated mirrors and corpus (all deltas).

## Retired spellings

- None — no name changes.

## Definition of Done

- [ ] **Causal completeness** — every point of canon-kit/SPEC.md §The causal-completeness check holds for each new state, event, interface and obligation.
- [ ] **Instruction surfaces: instruction only** — each bullet is imperative with its citation, and no reason its section owns rides the block.
- [ ] **Merged with no information lost** — this repo's direct-entry clause survives outside the block.
- [ ] **Amendment deleted** — this file removed on merge (`ls lifecycle-kit/SPEC-*.md`).
- [ ] **Removals propagated** — `## Retired spellings` holds, and `grep -c 'Gap capture (any mid-iteration session)' CLAUDE.md` prints 1, the rendered line.
- [ ] **Entry moved** — `lifecycle-capture-lines-clause` moves to Done before the drain stage.
- [ ] **Gaps filed** — cross-component gaps discovered during the work filed as debt tasks (a build-time causal gap is resolved that session, not deferred).
