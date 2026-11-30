# SPEC amendment: foreign-run-empty-audit

Pairs `foreign-run-empty-audit-ok`. An audit's return value is its report, and `OK` means the adapter exited 0 with the shape held, which an empty report meets. A local review adapter whose headless run had its shell tool denied returned an empty response and exited 0, so the line read `OK` over an audit that read nothing. This amendment offers the consumer two ways to make that a failure. The kit's arm is a knob whose `fail` member turns an audit turn's empty report into `FAILED (the report is empty)`. The vendor's arm is the adapter's own non-zero exit on a denied action, which the consumer configures in the adapter's argv and the kit already reads as `FAILED`. The knob's default keeps today's reading, so no consumer meets a change it did not select.

**What the tree does today**, each bullet with the probe that settled it:

- The turn's outcome, once the shape held, is a timeout, a non-zero exit or a lost status failing, and anything else `OK`. The report is never read (`grep -n 'fn outcome' -A8 native/src/emit/foreign_run.rs`).
- `outcome` is called on the workspace path, the clone path and the resumed turn (`grep -n 'outcome(&' native/src/emit/foreign_run.rs`, lines 1020, 1158 and 1391).
- The exit-0 bullet reads "the adapter exited 0 and the shape held" (delegation-kit/SPEC.md §The foreign-vendor run, the exits).
- A turn ending `FAILED` runs the failed-turn usage producer, and a failed resume keeps its session open (`grep -n 'after_failed_turn' native/src/emit/foreign_run.rs`; delegation-kit/SPEC.md §Resuming a session, the `FAILED` bullet).
- No knob reads a report's content (`grep -n 'DELEGATION_KIT_FOREIGN' native/src/knobs/delegation_kit.rs`).

## What changes

### (1) The empty audit report and its knob {design-bearing} {user-facing: the entry's deliverable — an audit-mode refusal of an empty report, or the adapter's own non-zero exit on a denied action, offered as a consumer-selectable choice}

**Not yet applied** — the exit-0 bullet of delegation-kit/SPEC.md §The foreign-vendor run, "**0 `OK`** — the adapter exited 0 and the shape held.", becomes "**0 `OK`** — the adapter exited 0, the shape held, and an audit's report is one `DELEGATION_KIT_FOREIGN_EMPTY_AUDIT` accepts." The exit-2 bullet's "a non-zero adapter exit" becomes "a non-zero adapter exit, an empty audit report under `fail`". A new paragraph follows the exits:

> **An empty audit report is the consumer's to fail.** Under the `fail` member of `DELEGATION_KIT_FOREIGN_EMPTY_AUDIT`, an `audit` turn whose adapter exited 0 with the shape held, and whose `report.txt` holds no byte but ASCII whitespace, is `FAILED (the report is empty)` at exit 2. It holds for an open, a workspace run and a resumed turn alike. The report is kept and the line names it, with `exit=0`. It is a failed turn in every other respect: the extractor and the failed-turn producer run, an open opens no session, and a resumed session stays open. Under `ok`, the default, an empty report reads as the turn's outcome says, as before. A `sweep` turn is never judged by its report, since its work is the patch.
>
> The second way is the vendor's. A consumer whose vendor CLI can exit non-zero on a denied action sets that option in the adapter's argv, and the turn fails as any non-zero exit does, whatever the knob says.

The grounds, as a bullet list under the new paragraph:

- **Why a choice, off by default.** Whether an empty report means nothing was read depends on the vendor's output mode, which only the consumer knows. A kit-wide refusal would fail a consumer whose audit legitimately prints nothing, and today's reading is the off member.
- **Why both ways.** The vendor's exit is exact where the vendor offers it, since it reports the denial itself. The kit's check catches the residue, a vendor that exits 0 whatever it was denied, but cannot tell a denial from an audit with nothing to say.
- **Why `FAILED`, not `REFUSED`.** Exit 1 says the agent broke the run's shape, and its evidence stands. An empty report broke nothing. It is a turn that returned nothing, which a caller retries as it retries a non-zero exit, so both ways land on one branch.
- **Why after the shape check.** A refusal outranks a failure (**The shape**), so an audit that wrote and returned nothing is `REFUSED`, its evidence kept.
- **Why whitespace counts as empty.** A vendor that prints only a trailing newline around an empty response returned nothing a reader can use.
- **Why the knob is not per adapter.** Every adapter's standard output is its report (**What returns, and how it lands.**), so whether an empty one is a failure is the consumer's one reading across them. A vendor whose report is never empty is untouched by `fail`.

### (2) The knob's row and rosters {mechanical} {user-facing: delta 1's direction, which the row restates}

**Not yet applied** —

- §Layout and configuration gains a row after `DELEGATION_KIT_FOREIGN_TIMEOUT`:

  > - `DELEGATION_KIT_FOREIGN_EMPTY_AUDIT` — whether an `audit` turn's empty report fails it (§The foreign-vendor run): `ok` or `fail`, a policy-as-choice set; default `ok`, which reads the turn's outcome as the adapter's exit and the shape give it. Any other value is refused at validation.

- §The foreign-vendor run's declared knob list gains `DELEGATION_KIT_FOREIGN_EMPTY_AUDIT` after `DELEGATION_KIT_FOREIGN_KILL_GRACE`, and so does `foreign_run::KNOBS`. `--foreign-resume` declares the same list, so it reads the knob too.
- `native/src/knobs/delegation_kit.rs` gains the scalar row with its default and the member validation `DELEGATION_KIT_STOP_WAIT` has, with its refusal case.
- delegation-kit/templates/delegation-config.knobs gains one commented row after the kill grace's, with a `spec:` line: `DELEGATION_KIT_FOREIGN_EMPTY_AUDIT = fail`.
- `native/src/runner.rs`' `--foreign-run` help gains, after the kill-grace sentence: "Under DELEGATION_KIT_FOREIGN_EMPTY_AUDIT=fail an audit turn whose report is empty fails."

### (3) The honest limit {mechanical}

**Not yet applied** — §The foreign-vendor run's **Honest limits** gain, after **The report's own claims.**:

> - **An empty report is bytes, not meaning.** The kit reads the report as bytes, so a vendor's output envelope around an empty response, a JSON object with an empty field say, is not empty to it, and a report saying it could read nothing is not either. A consumer whose vendor writes either sets the vendor's own exit on a denied action, or reads the report.

### (4) The cases {design-bearing}

**Not yet applied** — §Testing's foreign-vendor list gains:

> - the empty audit report: under `fail`, a stub adapter exiting 0 with an empty report, and one printing only whitespace, read `FAILED (the report is empty)` at exit 2 with `exit=0` and the report named, on an open, a workspace run and a resumed turn. The resumed session stays open, the open opens none, and the failed-turn producer runs. Under `ok` the same stubs read `OK`. A non-empty report reads `OK` under `fail`. An audit that wrote and returned nothing reads `REFUSED` under `fail`. A sweep with an empty report reads `OK` under `fail`. A stub adapter exiting non-zero on a denied action, with an empty report, reads `FAILED (the adapter exited <n>)` under either member.

The validator's rows gain the unknown-member case.

## Producers and consumers

- **The empty-report check.** Producer: `outcome`, on each of its three callers, given the mode and the report's path, after the shape held and the adapter exited 0 (delta 1). The enabling configuration is the consumer's knob file setting `fail`, which a consumer running an adapter whose denied tools return an empty body sets. Consumer: the verdict and its exit.
- **`FAILED (the report is empty)`.** Producer: the arm (delta 1). Consumers: the dispatcher reading the existing `FAILED` and exit 2, and the failed-turn producer and the resume's session rule, each of which already keys on a failed turn. No reader parses the reason, which is outside §The line contract, so the contract's version does not move.
- **`DELEGATION_KIT_FOREIGN_EMPTY_AUDIT`.** Producer: the consumer's knob file. Consumers: `outcome`'s callers (delta 1), the validator, the declared knob list, `foreign_run::KNOBS` and `--emit knob-values` (delta 2).
- **The vendor's way.** Producer: the vendor CLI's exit, under an option the consumer puts in the adapter's argv. Consumer: `outcome`'s existing non-zero arm. The kit ships no vendor option, which would cross the provenance seam (gate-sdk/SPEC.md §The provenance seam).
- **Point 2, roster-holding readers.** The knob lands in the declared knob list, `foreign_run::KNOBS`, the knob table, the template and the help (delta 2). Roster probe: `git grep -n -l 'FOREIGN_KILL_GRACE'` over the tracked tree less `docs/posts/`, which names every surface that rosters a scalar foreign knob.
- **Point 5, narrowing.** The `fail` member narrows `OK`: an audit turn with an empty report, which read `OK`, reads `FAILED`. Its red condition is a consumer that sets `fail` with an adapter whose legitimate audit prints nothing. No tracked configuration sets it (`git grep -n 'EMPTY_AUDIT' -- scripts`, empty before build), so this tree meets the change only when its overlay selects it.
- **Point 6, every member.** The obligation ranges over the audit turns the arms run: the open's clone run, its workspace run and the resumed turn, each through `outcome` (delta 1).

## Existing sections updated

Roster probe: `git grep -n -l -e 'FOREIGN_KILL_GRACE' -e 'the adapter exited 0 and the shape held' -e 'non-zero adapter exit'` over the tracked tree, less `docs/posts/`.

- delegation-kit/SPEC.md §The foreign-vendor run — the exit-0 and exit-2 bullets, the new paragraph (delta 1), the declared knob list (delta 2) and the honest limit (delta 3).
- delegation-kit/SPEC.md §Resuming a session — unchanged: its `FAILED` bullet already keeps the session open for any failed turn. <!-- update-target-exempt: the failed-turn rule it states covers the new cause unchanged -->
- delegation-kit/SPEC.md §Layout and configuration — the knob row (delta 2).
- delegation-kit/SPEC.md §Testing — the empty-report bullet (delta 4).
- delegation-kit/templates/delegation-config.knobs — the commented row (delta 2).
- native/src/emit/foreign_run.rs — `outcome` and its three callers, `KNOBS`, the config field and the cases (deltas 1, 2 and 4).
- native/src/knobs/delegation_kit.rs — the row and its validation (delta 2).
- native/src/runner.rs — the help sentence (delta 2).
- docs/delegation-kit/SPEC.md — the generated mirror (all deltas).

## Retired spellings

- None — the change adds a knob and a failure cause, and retires no name.

## Definition of Done

- [ ] **Causal completeness** — every point of canon-kit/SPEC.md §The causal-completeness check holds for each new state, event, interface and obligation.
- [ ] **Instruction surfaces: instruction only** — the help sentence and the template row carry the knob's shape, never its grounds.
- [ ] **Merged with no information lost** — each addition re-phrases the canonical-spec text it refines rather than appending to it.
- [ ] **Amendment deleted** — this file removed on merge (`ls delegation-kit/SPEC-*.md`).
- [ ] **Removals propagated** — `## Retired spellings` holds.
- [ ] **Deployed and run** — one `--foreign-run --mode audit` from the built binary under `DELEGATION_KIT_FOREIGN_EMPTY_AUDIT=fail`, on a scratch adapter whose program prints nothing and exits 0, prints `FAILED (the report is empty)`; the same run under `ok` prints `OK`.
- [ ] **Entry moved** — `foreign-run-empty-audit-ok` moves to Done before the drain stage.
- [ ] **Gaps filed** — cross-component gaps discovered during the work filed as debt tasks (a build-time causal gap is resolved that session, not deferred).
