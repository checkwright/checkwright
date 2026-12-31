# SPEC amendment: typed-turn-census

No arm reports the turns a person typed into a session. The hook contract's transcript rows name what is not a typed turn, a notification, a summary and a harness's own line among them, so a count by exclusion is too high at each new kind. After this change `--emit typed-turns` counts the turns the harness itself marks as a person's, prints where each one stands, and never prints what it says.

**The seam.** The arm and the binding row are kit mechanism. The arm takes no knob of its own.

## What changes

### (1) The harness's mark of who a record came from

**Not yet applied.** gate-sdk/SPEC.md §The hook contract gains a binding row, *Transcript origins*, and `native/src/hook/binding.rs` the constants it names. {design-bearing} {user-facing: the queue entry's Deliverable, the mark becomes a row in the hook contract}

- A `user` line that came from outside the model carries `origin`, an object whose `kind` is `human` for a person's turn. `peer` is another agent's message, `task-notification` a completion notice, and `auto-continuation` a turn the harness opened.
- A turn queued while the agent worked is a line of `type` `attachment` whose `attachment` has `type` `queued_command`, and there `origin` stands inside `attachment`. The time stands on the line in both shapes.
- A tool result, a compaction's summary and a harness caveat carry no `origin`. Neither does a slash command the harness answers itself, whose content opens `<command-name>`, nor a shell command a person ran from the prompt, whose content opens `<bash-input>`. A slash command that runs a skill opens `<command-message>` and is marked `human`.
- A prompt sent through the headless mode carries none.

The shapes were measured on real transcripts of versions 2.1.332 to 2.1.356, and the row says so, as its neighbours say how each was read. A constant and its place in the row land together, since the module's own test holds the two equal, and the row joins the test's list.

This lands after the sibling unit `hook-registration-behind-cd`, which edits another section of the same file. Where that unit is dropped, nothing here changes.

### (2) `--emit typed-turns`

**Not yet applied.** `--emit typed-turns [--since <date>] [--all | transcript.jsonl | session8]` reads the transcripts the compaction census's operand names, through that census's one reader and with its notices. {design-bearing} {user-facing: the queue entry's Deliverable, a print-only census with a `--since` cut, one line per typed turn and a count}

- **A typed turn** is a `user` line, or a `queued_command` attachment, whose `origin` has the `kind` `human`. The mark is believed alone, with no test on the text.
- **The line** is `<session8> <agent8|-> <time|-> line=<n>`. The time is formatted from the instant read, in UTC to the second, and never copied from the record. `line` counts from 1, so an editor opens the record it names. With `--all` only the closing lines print, as the census does.
- **The closing lines.** `typed-turns: <n|-> turn(s) in <t> transcript(s)`, then the records that were not counted, `typed-turns: not counted: <o> of another origin, <c> slash or shell command(s), <u> with no origin mark`. The three are disjoint and range over the same two record shapes. A tool result is in none of them, being the model's own traffic. A command is known by the opening of its content, which the arm compares and does not print.
- **No mark is not no turn.** A transcript whose `user` lines all lack an `origin` cannot answer, so the arm counts such transcripts on a line of their own. Where every transcript read is one, `<n>` prints `-` and the line says that the harness marked no origin. It never prints 0 there.
- **The period** is `--since`, by the grammar of §The stage-economics meter's *The period*, and cuts every count. With the flag, a typed turn with no readable time is left out and counted on a line of its own. Whether a transcript carries the mark is asked of the whole transcript, before the cut.
- **A copied session.** A record's `uuid` that two transcripts hold is counted once, in the first one read, and a line gives how many were passed over.
- **No text, under any flag.** The arm's stdout is stored in the transcript of the agent that runs it, so a printed turn would be kept a second time.
- **Exit** is as the failure census's, with no log to fail.

The reader is one function beside the census's own, returning each record's class, time and line, so a later reader of a person's turns does not spell the mark again.

**Honest limits, stated in the section:**

- The arm repeats what the harness recorded. A harness that marks a turn wrongly is counted wrongly.
- A headless prompt has no mark, so a session driven that way reads as unknown.
- A built-in slash command is counted apart and one that runs a skill is a typed turn, as the harness marks them.
- One dispatched agent's record was seen to carry both `human` and `isMeta`. It is counted, and `<agent8>` shows it.
- Versions outside the measured range were not read.

This lands after the sibling units `top-level-session-price`, which builds `native/src/emit/period.rs`, and `copied-session-transcripts`, whose scan already leaves out a copied agent transcript.

### (3) The cases

**Not yet applied.** Crate tests over made-up records, and one smoke run through the arm. No fixture holds text from a real session. {mechanical}

- A `user` line and a queued attachment, each marked `human`: two lines, with the right times and line numbers.
- Each record that is not one: a peer's message, a notification, an automatic continuation, in both shapes where both exist, a tool result, a summary, a built-in slash command and a shell command. Each falls in its count.
- A transcript with no `origin` prints `-`. One where a peer's message alone is marked prints 0.
- `--since` with a turn before the date, one on it and one with no time. `--all`, which prints no turn line. A `uuid` in two transcripts.
- A marked turn whose text is a known word: the word is nowhere in the output.

## Producers and consumers

- **Producer:** the harness, which writes `origin`.
- **Consumers:** the arm, and the reader of its printout. It writes no log.
- **Obliged members:** the binding's lockstep test holds each new constant to the row. A renamed mark reads as unknown and never as 0, which is the red condition the arm has.

## Existing sections updated

The roster comes from `git grep -l failure-census`, the last census arm to land, and a read of the binding's lockstep test.

- `gate-sdk/SPEC.md` — §The hook contract: the row *Transcript origins*, beside *Transcript notices* (delta 1).
- `native/src/hook/binding.rs` — the constants and the test's row list (delta 1).
- `drift-kit/SPEC.md` — §The compaction census: the paragraph on its readers names this arm. A new section, *The typed-turn census*, follows §The failure census (delta 2).
- `drift-kit/SPEC.md` — §Testing: the arm's bullet (delta 3).
- `native/src/emit/mod.rs` — the arm's row and its module (delta 2).
- `native/src/emit/feature_roster.rs` — the arm's line (delta 2).
- `drift-kit/README.md` — the arm list and one paragraph, and `docs/drift-kit/README.md` regenerated from it (delta 2).
- `drift-kit/smoke/install.sh` — the run through the arm (delta 3).
- `.workflow/release-declarations.md` — a new behavior, the arm (delta 2).

The arm's module is new: `typed_turns.rs` under `native/src/emit/`.

## Retired spellings

- None — nothing read the mark before.

## Definition of Done

- [ ] **Causal completeness** — every point of SPEC §The causal-completeness check holds for each new state, event, interface and obligation.
- [ ] **Instruction surfaces: instruction only** — replacement text for a template, agent definition or shim carries no grounds; a delta places them (the Content-tiering / SSOT rule).
- [ ] **Merged with no information lost** — each addition re-phrases the canonical-spec text it refines rather than appending to it; the merged spec reads as one document a reader who never saw the amendment can use alone.
- [ ] **Amendment deleted** — this file removed on merge; none remain for the component (`ls <component>/SPEC-*.md`).
- [ ] **Removals propagated** — every name this change retired is declared in `## Retired spellings` above, and `check-amendment-retired-spelling` runs each declaration against the whole tracked tree, not against the specs alone.
- [ ] **Gaps filed** — cross-component gaps discovered during the work filed as debt tasks (a build-time causal gap is resolved that session, not deferred).
