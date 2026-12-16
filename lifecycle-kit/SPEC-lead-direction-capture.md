# SPEC amendment — an open direction is named to the sessions that can land it

Amends `lifecycle-kit/SPEC.md`, `doctrine-kit/SPEC.md` and `context-kit/SPEC.md` for queue entry `decision-durability-capture`. A lead captures an operator direction in its journal, records its landing there, and cannot dispose of the journal over an open one (lifecycle-kit/SPEC.md §The direction forms). Only the lead that captured it sees an open direction, and only when it disposes. A lead after a compaction, and the session that opens the next iteration, are told nothing.

**The lead journal is the capture log (stage decision, not a ruling).** The forms below read it, and add no file, no knob, no gate and no hook.

**It is opt-in by use (stage decision, not a ruling).** A journal that holds no captured line behaves as it does today, byte for byte. No knob turns that on or off, since writing the first line is the choice.

Refused:

- *A prompt counter that nudges.* It cannot see a direction. It counts prompts and spends context on every one.
- *A context-kit section of its own.* The brief already runs a consumer's commands at every session start, a compaction's included, and the read form is one such command.

## The cut line

One build batch, batch B, deltas 1 to 3. It widens who sees an open direction: the next iteration's entering session, and a lead after a compaction. It also closes the reservation doctrine-kit holds. If the iteration runs short, it moves to a Deferred entry of its own, and what has landed needs no edit to stand.

## What changes

### (1) The read form {design-bearing} {user-facing: a lead after a compaction sees the directions it took and which are still open}

A fourth flag, `--directions`, reads and writes nothing. The usage text gains it, and §The direction forms gains (**Not yet applied**):

> **`--directions` prints one line per captured direction in an undisposed segment**, oldest first: its state, name, stamp and text, a landed one naming its path. Open ones come first. It exits 0, and prints nothing where there is no lead journal or no such line, so a consumer binds it as a session-brief command (context-kit/SPEC.md §The session-context hook) and a session that took no direction reads no line. The brief runs its commands for every session, not the lead alone, so a stage session meets the lines too. It takes no further argument. A linked worktree is not refused, since nothing is written. Its scratch directory holds no lead journal, so it prints nothing.

The subsection's opening sentence says each form appends a line. It is reworded, since this one does not.

`context-kit/SPEC.md`'s paragraph **Brief commands** names `--emit journal --lead --directions` as a second value the knob takes, beside guard-kit's primer. The knob's default stays empty.

This repository binds it: `scripts/context-config.knobs` gains the element after `--emit consult-count`.

### (2) The boundary names the open directions {design-bearing} {user-facing: the boundary advisory lists a direction the previous lead left open}

`lifecycle-kit/SPEC.md` §bin/enter-stage.sh, at the paragraph **Preserving is not draining**, gains (**Not yet applied**):

> Under the headings it prints, the advisory names each direction those segments captured that is still open, with its stamp and text (§The direction forms). The entering session was not told it, so the advisory asks it to land the direction or to raise it with the operator. It stays advisory, on the ground below.

§The direction forms says an earlier segment's open direction does not block disposal, since it belongs to a lead that has gone. That sentence gains: *and the boundary advisory names it.*

The advisory's exemption for the live segment is unchanged. A segment with no captured line prints as today.

### (3) The reserved letter is released {mechanical} {user-facing: none; a reservation ends}

`doctrine-kit/SPEC.md` §check-direction-entries drops its bullet reserving the letter **D**. The section's **Honest limits** gain in its place (**Not yet applied**):

> A stamp that contradicts the direction as it was given is not this gate's to find, since the gate reads tracked text alone. lifecycle-kit refuses it where the landing is recorded (lifecycle-kit/SPEC.md §The direction forms).

The gate's assertions and its fixtures are unchanged.

## Producers and consumers

- **Producers:** the lead session, through the write forms. The read form and the advisory produce nothing.
- **Consumers:** `--directions` and the boundary advisory print the state. The consumer's brief runs `--directions`. The opener drops disposed segments and so drops their lines.
- **Fields:** the name, the stamp and the text are read by the lead after a compaction and by the next boundary's entering session. The path is printed by `--directions`.
- **Red on narrowing:** none. Both readers print, and neither refuses.
- **Release surface:** `.workflow/release-declarations.md` gains a `behavior` entry for the read form and the advisory's new lines. It can red no gate on upgrade.

## Existing sections updated

The roster is from `git grep -n -E "emit journal --lead|emit-journal|reserved for the capture log|undisposed"` over the tracked tree outside `docs/posts`.

- `lifecycle-kit/SPEC.md` §The journal arm — deltas 1 and 2; its paragraph on the hermetic cases gains the new ones.
- `lifecycle-kit/SPEC.md` §bin/enter-stage.sh — delta 2.
- `context-kit/SPEC.md` §The session-context hook — delta 1.
- `doctrine-kit/SPEC.md` §check-direction-entries — delta 3.
- `native/src/emit/journal.rs` — delta 1, the usage text.
- `native/src/emit/directions.rs` — deltas 1 and 2, the forms' dispatch and the open-direction read.
- `native/src/emit/enter_stage.rs` — delta 2.
- `lifecycle-kit/gate-tests/journal-arm.test.sh` and `lifecycle-kit/gate-tests/boundary-scratch-wipe.test.sh` — deltas 1 and 2.
- `scripts/context-config.knobs` — delta 1.
- `.workflow/release-declarations.md` — deltas 1 and 2.
- `.workflow/surface-ceiling.txt` — deltas 1 to 3, re-stamped by `--emit always-loaded --ceiling` in each commit that grows a governed SPEC or template, since `check-surface-ratchet` reds on growth until it is.
- `docs/lifecycle-kit/SPEC.md`, `docs/context-kit/SPEC.md`, `docs/doctrine-kit/SPEC.md` and `docs/llms-full.txt` — deltas 1 to 3, regenerated.

## Retired spellings

- None — a reserved letter is released, and no shipped name is retired.

## Definition of Done

- [ ] Batch B: deltas 1 to 3 merged with no information lost. Tests hold the read form's silence and its order, and the advisory's lines for a prior segment beside its silence for the live one.
- [ ] A journal with no captured line gives the same bytes and the same exits as before, held by a test.
- [ ] No SPEC carries a date, a version history or this unit's slug, and no kit file spells a consumer's authority.
- [ ] Markers gone, amendment deleted, battery and the lifecycle-kit, context-kit and doctrine-kit suites green, gaps filed.
