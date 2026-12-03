# SPEC amendment: grep-binary-note

Pairs `guard-grep-binary-count-advise`. Some harnesses wrap grep so that it skips binary input. Under such a grep, a count or existence test (`-c`, `-q`, `-l`, `-L`, their long forms, or grep piped to `wc -l`) over a file holding a NUL byte reads 0 or false without a word, and the session concludes that what it searched for is absent. This amendment meets such a call with an advisory note that names the binary skip and the `-a` that defeats it. The note rides the call's verdict as the prior-art advisory's does, so it is no rule and decides nothing.

**What the tree does today**, each bullet with the probe that settled it:

- No guard text names the binary skip. Probe: `git grep -n -i -e "binary-files" -e "NUL byte" -- guard-kit native/src/guard`, over the kit and the guard module, finds nothing in a rule.
- An advise row placed before the auto-allow band would take the call off rule `ro_pipeline`'s grep grant. The decision table grants `grep -c x tracked.md` today. Probe: guard-kit/SPEC.md §The prior-art advisory, *Why a carried note and not a rule*, and `grep -n "grep -c" guard-kit/guard-tests/cases.tsv`.
- Placed after the band, an advise row would never meet the calls the band grants, which are most of the count tests a session makes.
- The skeleton's command word separates the bare spelling from the two that bypass a harness's shell function. `command grep` is led by `command`, and an absolute path names the binary itself. Probe: §The generic ruleset, *Any other rule reads the skeleton's word*, and `names_command` in the guard module, which reads `/usr/bin/grep` as grep by value, so the note reads the skeleton's word and not the command read.

## What changes

### (1) The binary-count note {design-bearing} {user-facing: the entry's deliverable, the advise on a grep count or existence test, carried on the call's verdict so no grant moves, with its decision-table rows}

**Not yet applied** — guard-kit/SPEC.md gains `## The binary-count note` after §The prior-art advisory:

> A harness may run grep through a shell function that skips binary input, so a count or an existence test over a file holding a NUL byte reads 0, or false, with no message. The note meets such a call with the remedy. It is a note and never a decision, carried as §The prior-art advisory's note is: computed at the same point, before the rule walk, and riding whichever verdict the walk returns, after the prior-art note where both are present. With `GUARD_KIT_GREP_BINARY_NOTE=off` it is off. The note is `native/src/guard/binary_count.rs`.
>
> **When it fires.** A bash segment fires it when its first word in the `sq dq hd` skeleton is exactly `grep`, and either:
>
> - an option word asks for a count or an existence answer: a short cluster holding `c`, `q`, `l` or `L`, or one of `--count`, `--quiet`, `--silent`, `--files-with-matches` and `--files-without-match`; or
> - the segment pipes into a segment whose words are `wc -l`.
>
> It stays silent when an option word of the grep segment is `-a`, a short cluster holding `a`, `--text`, or opens `--binary-files`, since the caller has chosen how binary input is read. A grep led by `command`, or spelled by a path, reaches the binary itself and not a harness function, so its command word is not `grep` and the note stays silent. A grep inside another program's operands, such as the remote command of `ssh host grep -c x f`, is no segment's first word.
>
> **What it says.** One line: the grep may skip a file holding a NUL byte, so a 0 count or a false test may mean *not read* rather than *absent*, and `-a` (`--text`) reads such a file as text.
>
> - **Why a carried note and not a rule.** A rule decides and ends the walk. An advise row before the auto-allow band would take a granted count off rule `ro_pipeline` and cost it a permission decision. After the band, it would never meet the calls the band grants. The note leaves every verdict as the rules return it.
> - **Why the skeleton's word.** The hazard is the harness's function, which only the bare word reaches. Reading the word by value would note `command grep` and `/usr/bin/grep`, which bypass it.
> - **Honest limits.** The note sees only the call's words. It cannot tell whether a file holds a NUL byte, so it notes every bare count, and it cannot tell whether the running harness wraps grep at all. A consumer whose harness does not wrap grep turns it off. A PowerShell command does not fire it, on the steers' ground under §The generic ruleset.

§The shell guard's sentence naming the prior-art note's position in the walk gains this note beside it, and §The prior-art advisory's *Where it rides* paragraph names the order of the two notes.

### (2) The knob {mechanical}

**Not yet applied** — guard-kit's table gains `GUARD_KIT_GREP_BINARY_NOTE`, a scalar defaulting to `on` whose empty value takes the default, with `on` and `off` its only values; another value is a refused knob read, which §The shell guard already handles. §Layout and configuration's knob list gains its bullet beside the prior-art knobs. The shell guard's declared knob list, `guard::host::KNOBS`, gains the name.

### (3) The decision-table rows {mechanical} {user-facing: the entry's deliverable, the firing and silent cases it lists}

**Not yet applied** — `guard-kit/guard-tests/cases.tsv` gains rows. Each firing call classifies `advise`, since the note's context is present whatever the rules decided: `grep -c ERROR app.log`, `grep -q needle data.bin && echo hit`, `grep --count x f`, `grep -ic x f` and `grep x f | wc -l`. The silent rows keep the classification they have today: `grep -ac ERROR app.log`, `grep --binary-files=text -c x f`, `command grep -c x f`, `/usr/bin/grep -c x f`, `grep -n foo f` and `ssh host grep -c x f`. The decision table runs under one fixed config, so `gate-tests/guard-config-knobs.test.sh` holds the off switch: `grep -c ERROR app.log` under `off` classifies as it does today.

## Producers and consumers

- **The note.** Producer: the shell guard on a bash call whose grep segment matches (delta 1). Consumer: the session, through the context envelope of whatever verdict the call gets.
- **The knob.** Producer: a consumer's knob file, set to `off` where its harness does not wrap grep. Consumer: the note (delta 2).
- **Point 2, roster-holding readers.** guard-kit's knob table and `guard::host::KNOBS` (delta 2). `check-guard-registration` reads §The rule roster, and the note is not a rule, so the roster gains no item. Probe: `git grep -n "prior_art" -- native/src/guard guard-kit/SPEC.md`, read for every site that seats the prior-art note, which the new note sits beside.
- **Point 5, narrowing.** None. No verdict moves. A granted call that fires gains a context and classifies `advise` in the decision table. That is the table's ladder reading the context, not a verdict change, and existing rows matching a firing shape move to `advise`. Probe: `grep -n -E "grep [^|]*-[a-zA-Z]*[cqlL]" guard-kit/guard-tests/cases.tsv`, read row by row at build.
- **Fields.** The one note line, read by the session.

## Existing sections updated

Roster probe: `git grep -n -e "prior-art" -e "Prior-art" -- guard-kit/SPEC.md guard-kit/README.md` over the kit.

- `guard-kit/SPEC.md` — the new section (delta 1), its position beside the prior-art note in §The shell guard and §The prior-art advisory (delta 1), and the knob bullet in §Layout and configuration (delta 2).
- `guard-kit/guard-tests/cases.tsv` — the rows, and any existing row whose grep shape now fires (delta 3). `guard-kit/gate-tests/guard-config-knobs.test.sh` — the off switch (deltas 2 and 3).
- `docs/guard-kit/SPEC.md` — the generated mirror (all deltas).

## Retired spellings

- None — a new note, and no existing name moves.

## Definition of Done

- [ ] **Causal completeness** — every point of canon-kit/SPEC.md §The causal-completeness check holds for each new state, event, interface and obligation.
- [ ] **Instruction surfaces: instruction only** — the note's line names the hazard and the remedy and carries no grounds.
- [ ] **Merged with no information lost** — the two-note order is stated once, in §The prior-art advisory.
- [ ] **Amendment deleted** — this file removed on merge (`ls guard-kit/SPEC-*.md`).
- [ ] **Removals propagated** — `## Retired spellings` holds.
- [ ] **Entry moved** — `guard-grep-binary-count-advise` moves to Done before the drain stage.
- [ ] **Gaps filed** — cross-component gaps discovered during the work filed as debt tasks (a build-time causal gap is resolved that session, not deferred).
