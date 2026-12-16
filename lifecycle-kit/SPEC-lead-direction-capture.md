# SPEC amendment — a direction given to a lead is captured, and disposal waits for its landing

Amends `lifecycle-kit/SPEC.md`, its lead template, `doctrine-kit/SPEC.md` and `context-kit/SPEC.md` for queue entry `decision-durability-capture`. The steering vocabulary says where a direction lands and how its stamp reads, and doctrine-kit's gate holds the stamps that landed. Nothing holds a direction that never landed. A lead takes one in conversation while a stage session is live, when it may write nothing into the tree, so the direction waits in its context or in a journal line no reader tells apart from narration. A compaction or a busy close then loses it, and the operator learns of it when the old behavior returns.

**The lead journal is the capture log (stage decision, not a ruling).** The kit already owns a place the lead writes while the tree is closed to it, a mark that ends it and a boundary reader that names what was left. What is missing is a line the machine can tell from prose, and a disposal that reads it. So the capture adds forms to the lead's journal arm, and adds no file, no knob, no gate and no hook.

**It is opt-in by use (stage decision, not a ruling).** A journal that holds no captured line behaves as it does today, byte for byte. No knob turns that on or off, since writing the first line is the choice.

Refused:

- *A gate that reds a landed stamp the log contradicts.* The log is scratch on one machine, absent in CI and in every other clone. A commit-time verdict over it would differ by checkout. The same comparison runs where the landing is recorded, which is the moment both sides are in hand.
- *A tracked direction log.* A direction would then have two tracked homes, and the second one drifts.
- *An arm that proposes the nearest existing rule.* Nearness is a judgment over prose, and a wrong proposal is followed. The lead names the direction, and the name is the join key.
- *A prompt counter that nudges.* It cannot see a direction. It counts prompts and spends context on every one.
- *A capture form for stage sessions, with a drain at close.* A stage session may write the tree, so it lands a direction in the commit it is making. A second store there would only delay that.
- *A context-kit section of its own.* The brief already runs a consumer's commands at every session start, a compaction's included, and the read form is one such command.

## The cut line

Two build batches, each landing green by itself:

- **Batch A is deltas 1 to 4.** It is the whole protection: the lines, the landing check, the disposal refusal and the lead's duty.
- **Batch B is deltas 5 to 7.** It widens who sees an open direction: the next iteration's entering session, and a lead after a compaction. It also closes the reservation doctrine-kit holds.

If the iteration runs short, batch B moves to a Deferred entry of its own, and batch A needs no edit to stand.

## What changes

### (1) Three lines and their writers {design-bearing} {user-facing: a captured direction is a journal line a machine can read, written by the lead who heard it}

`lifecycle-kit/SPEC.md` §The journal arm gains a subsection (**Not yet applied**):

> #### The direction forms
>
> The lead form takes a direction flag as its second argument. Each appends one line to the lead journal, with the lead form's refusals and its stdout line, and after it the line it wrote.
>
> - `--direction "<name>" [--origin "<origin>"] "<text>"` captures a direction: `- direction: **<name>** (<date>[, <origin>]): <text>`. The date is the day of the call in UTC. `<origin>` is an origin field of §The steering vocabulary, `enforced`, `on <role> proposal` or `on consult advice`; any other value is refused, and an omitted one reads as suggested.
> - `--landed "<name>" <path>` records that the direction reached its owner surface: `- landed: **<name>** in <path>`. It is refused until the surface holds the direction (below).
> - `--closed "<name>" "<reason>"` ends a direction that no surface will carry under its name: `- closed: **<name>**: <reason>`. The giver withdrew it, another replaced it, or the change it asked for landed on a surface that carries no stamp.
>
> **The name is the join key.** It is the bold label the landed entry will carry, non-blank and free of `**`. Names compare ASCII-case-folded with whitespace collapsed. Whitespace in the name, the text and the reason collapses to single spaces, so each record is one line.
>
> **State is the last line for a name, over the whole file.** A `direction` line leaves it open, a `landed` or a `closed` line ends it. Capturing a name again opens it again, which is how a revision is recorded: the revised text owes its own landing. `--landed` and `--closed` are refused for a name with no open direction. A line written by a raw append counts as one the arm wrote.

Every refusal exits 2 and writes nothing, as the arm's do. The usage text gains the three forms.

### (2) The landing check {design-bearing} {user-facing: a direction counts as landed only when its surface holds its name, its date and its origin}

The same subsection gains (**Not yet applied**):

> **A landing is checked against the surface.** The path is read at `HEAD`, so an uncommitted edit has not landed. A path `HEAD` lacks is read from the working tree where git ignores it, since a consumer's untracked private binding is an owner surface too, and is refused otherwise. A path under the scratch directory is refused whatever git says, since scratch holds the lead journal and every other file the session itself writes, and a surface the lead can write by raw append satisfies nothing. A direction whose owner is an untracked private binding is therefore recorded with `--landed` and that path, and `--closed` stays for one no surface carries. The direction has landed where one unit of the text holds the name, the captured date and the captured origin field, each anywhere in the unit. The unit is §check-direction-entries' own in doctrine-kit, the list item with its continuation lines or the paragraph outside a list. Comparison is case-folded and whitespace-collapsed, with backticks and bold marks read as absent.
>
> The refusal names what is missing: the name, or the date or origin beside it. The second is a contradiction. The surface carries an older wording, or a stamp that raises or lowers where the direction came from. The remedy is to correct the surface, or to capture the direction again as it now stands.
>
> **Honest limits.** A direction nobody captured is not detected, here or anywhere. The check compares the name and the stamp, never the sense of the text, so an entry that states the opposite under the right stamp passes. A direction captured without an origin passes beside any origin, since an unmarked stamp reads as suggested and free text may follow it. The class word is not compared, because its spelling is the consumer's.

The unit walker is the one `native/src/gates/direction_entries.rs` holds, shared and not copied. It reads files today, through the prose walk in `native/src/spec.rs`, so the blob at `HEAD` needs that walk's text-source form, which both the gate and the arm then call.

### (3) Disposal waits for the open ones {design-bearing} {user-facing: a lead cannot mark its journal disposed while a direction it captured is open}

The same subsection gains (**Not yet applied**):

> **The disposition mark is refused over an open direction.** Where the text the lead form would append ends in the line `DISPOSED`, and the last segment captured a direction that is still open, the arm writes nothing and names each one with the two ways to end it. An earlier segment's open direction does not block. It belongs to a lead that has gone, and the boundary advisory names it.

§The journal arm's bullet **The lead form** counts its own refusals as two. It becomes three and points at the subsection.

A raw append of the mark still passes, the contract being the file's and not the writer's. That limit is already stated for both forms and covers this one.

### (4) The lead's duty {mechanical} {user-facing: the same decisions, as the lead reads them}

`lifecycle-kit/templates/lead.md` §The escalation protocol gains a paragraph before the one on collaboration terms (**Not yet applied**):

> **Capture an operator direction when it is given.** Before you act on it, run `--emit journal --lead --direction "<name>" [--origin "<origin>"] "<text>"`, in the operator's words where they are short. Pass the name and the printed date and origin to whoever lands it, since the landing is checked against them. Once it is committed, run `--emit journal --lead --landed "<name>" <path>`. A direction withdrawn, replaced or already met by a landed change takes `--closed "<name>" "<reason>"`. An answer that binds only the question in hand is a relay and owes no capture.

The paragraph **Dispose of your journal before you report** gains one sentence: *The mark is refused while a direction you captured is open, so land or close each one first.*

`lifecycle-kit/SPEC.md` §The steering vocabulary, the **Direction** item, gains: *A lead captures one in its journal the moment it is given and records its landing there (§The direction forms).* §templates/lead.md gains the duty beside its account of the collaboration-terms rule. `lifecycle-kit/README.md`'s command block gains the capture and landing lines.

### (5) The read form {design-bearing} {user-facing: a lead after a compaction sees the directions it took and which are still open}

A fourth flag, `--directions`, reads and writes nothing. The usage text gains it, and §The direction forms gains (**Not yet applied**):

> **`--directions` prints one line per captured direction in an undisposed segment**, oldest first: its state, name, stamp and text, a landed one naming its path. Open ones come first. It exits 0, and prints nothing where there is no lead journal or no such line, so a consumer binds it as a session-brief command (context-kit/SPEC.md §The session-context hook) and a session that took no direction reads no line. The brief runs its commands for every session, not the lead alone, so a stage session meets the lines too. It takes no further argument. A linked worktree is not refused, since nothing is written. Its scratch directory holds no lead journal, so it prints nothing.

`context-kit/SPEC.md`'s paragraph **Brief commands** names `--emit journal --lead --directions` as a second value the knob takes, beside guard-kit's primer. The knob's default stays empty.

This repository binds it: `scripts/context-config.knobs` gains the element after `--emit consult-count`.

### (6) The boundary names the open directions {design-bearing} {user-facing: the boundary advisory lists a direction the previous lead left open}

`lifecycle-kit/SPEC.md` §bin/enter-stage.sh, at the paragraph **Preserving is not draining**, gains (**Not yet applied**):

> Under the headings it prints, the advisory names each direction those segments captured that is still open, with its stamp and text (§The direction forms). The entering session was not told it, so the advisory asks it to land the direction or to raise it with the operator. It stays advisory, on the ground below.

The advisory's exemption for the live segment is unchanged. A segment with no captured line prints as today.

### (7) The reserved letter is released {mechanical} {user-facing: none; a reservation ends}

`doctrine-kit/SPEC.md` §check-direction-entries drops its bullet reserving the letter **D**. The section's **Honest limits** gain in its place (**Not yet applied**):

> A stamp that contradicts the direction as it was given is not this gate's to find, since the gate reads tracked text alone. lifecycle-kit refuses it where the landing is recorded (lifecycle-kit/SPEC.md §The direction forms).

The gate's assertions and its fixtures are unchanged.

## Producers and consumers

- **Producers:** the lead session, by the template's duty. The arm is the only writer the kit names.
- **Consumers:** `--landed` and `--closed` read the state, the disposition refusal reads it, and `--directions` and the boundary advisory print it. The consumer's brief runs `--directions`. The opener drops disposed segments and so drops their lines.
- **Fields:** the name joins capture to landing. The date and the origin are read by the landing check. The text is read by the lead after a compaction and by the next boundary's entering session. The path is printed by `--directions`.
- **Red on narrowing:** the disposition refusal narrows what the lead form admits, and only over a captured line, which no journal written before this change holds. The value that satisfies it is a `landed` or a `closed` line for each open name. No gate changes.
- **Honest limit:** the lead journal survives the boundary wipe, and the context-kit scratch sweep can take an idle one past `CONTEXT_KIT_SWEEP_HORIZON_HOURS`, with any open direction in it. A consumer that captures directions sets the horizon `off` or keeps the journal fresh. The arm reads the journal's state at call time, so a deleted journal reads as none open.
- **Honest limit:** where the opener drops a disposed segment whose `landed` line ended a direction from an older undisposed one, that direction reads as open again. This is the safe direction, and the same command ends it.
- **Release surface:** `.workflow/release-declarations.md` gains two `behavior` entries, landed with their batches. Batch A's is the direction forms and the disposal refusal, batch B's the read form and the advisory's new lines. Neither can red a gate on upgrade.

## Existing sections updated

The roster is from `git grep -n -E "emit journal --lead|emit-journal|reserved for the capture log|undisposed"` over the tracked tree outside `docs/posts`.

- `lifecycle-kit/SPEC.md` §The journal arm — deltas 1 to 3 and 5; its paragraph on the hermetic cases gains the new ones.
- `lifecycle-kit/SPEC.md` §bin/enter-stage.sh — delta 6.
- `lifecycle-kit/SPEC.md` §The steering vocabulary and §templates/lead.md — delta 4.
- `lifecycle-kit/templates/lead.md` and `lifecycle-kit/README.md` — delta 4.
- `context-kit/SPEC.md` §The session-context hook — delta 5.
- `doctrine-kit/SPEC.md` §check-direction-entries — delta 7.
- `native/src/emit/journal.rs` — deltas 1 to 3 and 5.
- `native/src/gates/direction_entries.rs` and `native/src/spec.rs` — delta 2, the unit walker made shareable and the prose walk given a text-source form.
- `native/src/emit/enter_stage.rs` — deltas 3 and 6, its segment reader serving both.
- `native/src/emit/feature_roster.rs` — delta 1, the arm's purpose line.
- `lifecycle-kit/gate-tests/journal-arm.test.sh` and `lifecycle-kit/gate-tests/boundary-scratch-wipe.test.sh` — deltas 1 to 3, 5 and 6.
- `scripts/context-config.knobs` — delta 5.
- `.workflow/release-declarations.md` — deltas 3 and 5.
- `.workflow/surface-ceiling.txt` — deltas 1 to 7, re-stamped by `--emit always-loaded --ceiling` in each commit that grows a governed SPEC or template, since `check-surface-ratchet` reds on growth until it is.
- `docs/lifecycle-kit/SPEC.md`, `docs/lifecycle-kit/README.md`, `docs/context-kit/SPEC.md`, `docs/doctrine-kit/SPEC.md` and `docs/llms-full.txt` — deltas 1 to 7, regenerated.

## Retired spellings

- None — a reserved letter is released, and no shipped name is retired.

## Definition of Done

- [ ] Batch A: deltas 1 to 4 merged with no information lost. Tests hold each line's shape, the reopening by a second capture, each refusal, the landing check's pass and both its failures, an uncommitted edit refused, an ignored path read, and the disposal refused then admitted.
- [ ] Batch A alone is green: battery, the lifecycle-kit suite, the crate's tests.
- [ ] Batch B: deltas 5 to 7 merged with no information lost. Tests hold the read form's silence and its order, and the advisory's lines for a prior segment beside its silence for the live one.
- [ ] A journal with no captured line gives the same bytes and the same exits as before, held by a test.
- [ ] No SPEC carries a date, a version history or this unit's slug, and no kit file spells a consumer's authority.
- [ ] Markers gone, amendment deleted, battery and the lifecycle-kit, context-kit and doctrine-kit suites green, gaps filed.
