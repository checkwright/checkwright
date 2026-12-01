# SPEC amendment: validate-concurrent-with-ci

Pairs `validate-concurrent-with-ci`. A stage session that pushes for an entry whose completion is the read of a remote run waits in-turn for that run and reads it before the Done move, so the build stage holds the drain stage's entry for the length of a CI run. This amendment settles the predicate's place as a **drain-exempt reading**: the pushing session may hand the read forward instead of waiting, tagging each entry the run completes `[drain-exempt:]` with the run named, and the drain-stage session reads the run before its own exit while its local suites ran beside it. The existing successor backstop is the close-entry check, so no new check and no knob are needed, and the in-turn wait stays the default.

**What the tree does today**, each bullet with the probe that settled it:

- The pushing session is the one whose next act reads the run; it pushes after its landing commit, waits in-turn and reads before the Done move (lifecycle-kit/SPEC.md §The state machine, *The actor is*; lifecycle-kit/templates/stages/build.md, *Run the system*).
- Assertion B refuses the drain stage's entry on any active entry not tagged `[drain-exempt: <reason>]`, and every drain successor's entry on any active entry, tagged or not (lifecycle-kit/SPEC.md §check-stage-entry, *B has one modeled residue class* and *B's backstop*). This repo's drain stage is `validate` and its one successor is `close` (`grep -n 'DRAIN_STAGE\|PREDECESSOR' scripts/lifecycle-config.knobs lifecycle-kit/SPEC.md`).
- No queue verb adds `[drain-exempt:]`; it is written by hand on the tag line, and `demote` drops it (queue-kit/SPEC.md §The queue verbs, `demote`; `grep -n 'drain-exempt' queue-kit/SPEC.md`).
- At a successor's entry assertion B prints each refused entry's whole tag line under *nothing may remain active past* the drain stage, so a reason naming the owed read is the refusal's remedy with no message change (`grep -n 'the drain successor' -A3 native/src/gates/stage_entry.rs`).
- The validate template carries no step reading a remote run (`grep -n -i 'push\|run' lifecycle-kit/templates/stages/validate.md`).

## What changes

### (1) The pusher may hand the read forward {design-bearing} {user-facing: the entry's operator authorization, 2026-12-01 — move the push-done predicate to close entry so validate runs locally while CI runs}

**Not yet applied** — lifecycle-kit/SPEC.md §The state machine's actor paragraph re-phrases its wait. The pushing session pushes after its landing commit, then takes one of two branches. It **waits** in-turn for the run and reads it before the Done move, the default. Or it **hands the read forward**: each entry the run completes gains `[drain-exempt: awaits the read of the <short-sha> push's runs]` on its tag line, in a commit before the push so the push carries it, and the session exits without waiting. A handed-forward read is drain-stage work by construction, which is the residue class the tag exists for, and §check-stage-entry's successor backstop is its deadline: at the drain successor's entry the entry is refused unless the read landed its Done move. A paragraph of grounds follows:

> **Why the drain stage, and why no new check.** The drain stage's own oracle is local, so it runs while the remote one does, and its session is the next to need the run's verdict. The backstop already refuses every active entry at a successor's entry, so an unread run is caught there with no arm added. Whether a session waits or hands forward is a session's choice, since only it knows whether its next act needs the verdict; the kit ships no knob for it.

The `[observed-by:]` placement rule is unchanged: the first push still falls at or before the stage landing the entry's work, and a handed-forward read is read at the drain stage, still between the two pushes.

### (2) The build template's push line {mechanical}

**Not yet applied** — lifecycle-kit/templates/stages/build.md's *Run the system* sentence "wait in-turn for the run, and read it before the Done move" re-phrases: "then either wait in-turn for the run and read it before the Done move, or, where the stage would otherwise only wait, hand the read to the drain stage by tagging each entry the run completes `[drain-exempt: awaits the read of the <short-sha> push's runs]` in a commit before the push (lifecycle-kit/SPEC.md §The state machine)".

### (3) The validate template's run read {mechanical}

**Not yet applied** — lifecycle-kit/templates/stages/validate.md gains a ritual paragraph after *Record the evidence*:

> **Read a handed-forward run before your successor's entry.** For each active entry whose `[drain-exempt:]` reason names a push's runs, read those runs as the consumer's binding names the push read, while or after your suites run, and land the entry's Done move once they are green. A red run is a validate red: triage it as one. An entry still active when you run `--enter-stage --simulate` for the successor is refused there, which names the read you still owe.

`.claude/commands/validate.md` today binds only the exit condition and the suites and names no push read, so it gains one binding line naming close's push-budget read (`.claude/commands/close.md`) as the read this paragraph means (delta 3 of the `macos-legs-non-blocking` amendment, SPEC-macos-legs-non-blocking.md, narrows that read to the binding run; this delta reads whichever read is in force). The `evidence-kit/SPEC-validate-reuses-ci-verdicts.md` amendment's delta 4 rewrites the same file's suites binding, so the two edits merge. Where the consumer binds reuse, the order is that amendment's, a lead decision: the suites CI does not run first, beside the run, then the import once the run is read.

## Producers and consumers

- **The handed-forward tag.** Producer: the pushing session, by hand on the tag line (deltas 1 and 2). Consumers: assertion B, which skips it at the drain stage's entry and refuses it at the successor's (unchanged), and the drain-stage session's read (delta 3). Its reason is free text, echoed by B as every reason is.
- **The run's verdict.** Producer: the push's remote runs. Consumer: the drain-stage session (delta 3), else the pushing session under the default branch.
- **Point 2, roster-holding readers.** The surfaces stating who reads a push's run: the state machine's actor paragraph, build's *Run the system* and validate's ritual (all deltas). Roster probe: `git grep -n -e 'waits in-turn for the run' -e 'wait in-turn for the run' -e 'reads it before the Done move' -- ':!docs/posts'`.
- **Point 5, narrowing.** None: the default branch is today's behaviour, and the hand-forward only adds a branch.
- **Point 6, every member.** The rule ranges over every stage that pushes. Only a stage before the drain stage hands forward, since the tag means nothing at or after it; a drain-stage or later pusher waits.

## Existing sections updated

Roster probe: as point 2, over the tracked tree.

- `lifecycle-kit/SPEC.md` §The state machine — the actor paragraph and its grounds (delta 1).
- `lifecycle-kit/SPEC.md` §check-stage-entry — unchanged: the successor refusal echoes the tag line, reason included. <!-- update-target-exempt: the reason is the remedy text -->
- `lifecycle-kit/templates/stages/build.md` — *Run the system* (delta 2).
- `lifecycle-kit/templates/stages/validate.md` — the run-read paragraph (delta 3).
- `.claude/commands/validate.md` — the push-read binding line (delta 3).
- `lifecycle-kit/SPEC.md` §The state machine's `[observed-by:]` paragraph ("in time to be read, committed and drained before the drain gate") and `lifecycle-kit/templates/stages/scope.md`'s observed-by branch ("arrives in time to be drained") — the observation may now arrive at the drain stage itself, read there and drained by its Done move (delta 1).
- `native/src/gates/stage_entry.rs` — unchanged: no message changes. <!-- update-target-exempt: the reason is the remedy text -->
- `lifecycle-kit/templates/stages/close.md` — unchanged: its entry is the backstop, which already refuses every active entry. <!-- update-target-exempt: the backstop is unchanged -->
- `queue-kit/SPEC.md` — unchanged: the tag's syntax and its hand-written form already hold. <!-- update-target-exempt: syntax unchanged -->
- `docs/lifecycle-kit/SPEC.md` — the generated mirror (delta 1).

## Retired spellings

- None — every change re-phrases a sentence in place, and no name, tag or knob is removed.

## Definition of Done

- [ ] **Causal completeness** — every point of canon-kit/SPEC.md §The causal-completeness check holds for each new state, event, interface and obligation.
- [ ] **Instruction surfaces: instruction only** — the templates name the act, never the grounds.
- [ ] **Merged with no information lost** — each addition re-phrases the canonical-spec text it refines rather than appending to it.
- [ ] **Amendment deleted** — this file removed on merge (`ls lifecycle-kit/SPEC-*.md`).
- [ ] **Removals propagated** — `## Retired spellings` holds.
- [ ] **Deployed and run** — the build-end push of this iteration hands its read forward, and the drain-stage session reads the run and lands the Done moves before its successor's entry.
- [ ] **Entry moved** — `validate-concurrent-with-ci` moves to Done before the drain stage.
- [ ] **Gaps filed** — cross-component gaps discovered during the work filed as debt tasks (a build-time causal gap is resolved that session, not deferred).
