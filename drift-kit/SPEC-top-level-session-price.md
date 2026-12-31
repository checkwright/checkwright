# SPEC amendment: top-level-session-price

No report prices a top-level session in a tree without stage stamps. `--emit stage-economics` finds no stamp to join on, and `--task-economics` counts the lead among the transcripts it bills to no row. After this change `--emit stage-economics --sessions` prints one row per top-level session and model, with a total, and writes nothing.

**The seam.** The mode is kit mechanism. It reads the consumer's price table and sessions dir through the knobs the meter already has, and adds no knob.

## What changes

### (1) The sessions mode

**Not yet applied.** `--emit stage-economics --sessions [--since <date>] [--until <date>]` prices the top-level transcripts of `DRIFT_KIT_SESSIONS_DIR`. It reads no stamp, and it neither reads nor writes the trend log. {design-bearing} {user-facing: the queue entry's Deliverable, a print-only mode with one row per top-level session and model and a total}

- **What it reads.** The transcripts come from `sessions::every_transcript_listed`, kept where `compaction_census::keys` answers no agent, the test the failure census applies to its own top-level read. The usage comes from `stage_economics::requests`, with a message whose usage counts nothing taken for no request (§The task-economics arm). A request is one message id at its first record's day with its last record's model and usage.
- **The row.** `<session8> <model> requests=<n>` and then the meter's own fields through `stdout_fields`. Sessions stand in the order of their first readable record, then by id, and models in the order they first appear. The total follows in the same fields.
- **The price.** Each request is priced alone, at the row in force on its day, and the unrounded costs are summed, so a price change inside the period or inside a session is honoured. Where some of a row's requests have a price and others none, the sum is a lower bound and prints `≥`. Where none has one the cell is `n/a`. That is the fed row's rule, and the total takes it too.
- **What an unpriceable turn prints.** Its tokens stay in its row. A closing line counts the requests with no price and names their models. The notices on an absent table, on a malformed row and on a write with no TTL split are the meter's.
- **An undated request.** One with no readable time has no day to be priced on and cannot be placed in a period. It is in no row, with or without a period, and a line of its own counts it.
- **What the output says.** The rows never add to the stage log. A dispatched agent is in none of them, so they share no transcript with the rows of `--task-economics`, whose report has no period.
- **Exit.** 0 on every report, among them an empty sessions dir and a period holding no request. 2 on a usage error or an unresolvable knob. 3 on a sessions dir that cannot be listed or a transcript that cannot be read, since a total that dropped one would read as whole.

The bare arm is untouched: the mode returns before the state file or the log is opened. The arm's grammar turns from the empty flag list to a parsed one, and it still refuses an argument it does not know at exit 2. `--since` or `--until` without `--sessions` is refused the same way.

### (2) A message id two sessions share is priced once

**Not yet applied.** A harness can start a session from another's records. The copy keeps each message id, its time and its usage, so the two transcripts would bill one message twice. The mode prices such an id in the session whose first readable record is the earlier, and by the lower id where the two are equal. Sessions are walked in that order and an id already taken is passed over. A line counts the ids left out of a later session, so its row can be read as less than its transcript holds. {design-bearing} {user-facing: the queue entry's Deliverable, no message is priced twice}

- The ids are taken before the period is cut, so the session a message belongs to does not move with the dates asked for.
- A record with no message id is matched to no other session's.
- *Stated limit:* a copy that starts at the original's own first record ties with it, and the lower id takes the shared part. The total is right and the split between those two sessions may not be.
- `Request` gains the message id it is keyed by, which `requests` already reads.

### (3) One grammar for a period

**Not yet applied.** The failure census's reading of `--since` moves to one module, `native/src/emit/period.rs`, with `--until` beside it. It takes the flags off an argument list, and answers whether a day lies in the period. Both dates are UTC calendar days, `YYYY-MM-DD`, and both ends are inside the period. A flag given twice, a word that is no such day, and a `--since` later than `--until` are usage errors. {design-bearing} {user-facing: the queue entry's Deliverable, the `--since` and `--until` flags}

The failure census takes `--since` from it with its messages unchanged and does not gain `--until`. Each arm names the flags it takes, and a flag it does not name is refused as any unknown argument is. The siblings `manual-ops-named-session` and `typed-turn-census` take `--since` from this module, so this unit lands before both.

### (4) The cases

**Not yet applied.** Crate tests in `stage_economics.rs` over made-up transcripts, and one smoke run through the arm. {mechanical}

- A lead with two models and two agents: two rows and a total by a hand-computed sum, and no agent in either.
- The period cut at both ends, each end's own day inside it.
- A price change between two requests of one session and model: the row's cost is the sum at the two prices.
- Two sessions sharing ids: the shared ids are in the earlier one alone, the count line prints, and the total equals the sum over distinct ids. The order the files are listed in does not move it.
- An undated request, a request whose model has no price beside one that has, a model with no price at all, and an absent table.
- A stamped tree: the bare arm's output and log are byte-identical to what they were, and the sessions mode leaves the log's bytes alone.
- `period.rs`: each usage error, and the failure census's messages as they stand.

## Producers and consumers

- **Producer:** the harness's transcripts and the consumer's price table, both read today.
- **Consumers:** the reader of the printout. No log is written, so no kit reader takes the figures.
- **Obliged members:** every arm that takes a period calls `period.rs`: the failure census now, and the two siblings as they land.

## Existing sections updated

The roster comes from `git grep -l "emit stage-economics"`, `git grep -n "fn flags" native/src/emit` and a read of drift-kit/SPEC.md §The stage-economics meter.

- `drift-kit/SPEC.md` — §The stage-economics meter gains the sessions mode, and a paragraph, *The period*, that the failure census and the siblings cite. Its statement that the arm answers one question by stage names the mode beside it (deltas 1, 2 and 3).
- `drift-kit/SPEC.md` — §The failure census: the `--since` bullet cites *The period* for the grammar and keeps what it cuts (delta 3).
- `drift-kit/SPEC.md` — §The task-economics arm: a transcript no anchor reaches is priced by the sessions mode, one sentence (delta 1).
- `drift-kit/SPEC.md` — §Testing: the cases (delta 4).
- `native/src/emit/stage_economics.rs` — the mode, `USAGE`, and the id on `Request` (deltas 1, 2 and 4).
- `native/src/emit/failure_census.rs` — `flags` calls the shared module (delta 3).
- `native/src/emit/mod.rs` — the arm's grammar and the module line (deltas 1 and 3).
- `native/src/emit/feature_roster.rs` — the arm's line names the mode (delta 1).
- `drift-kit/README.md` — the arm list and the paragraph on the meter, and `docs/drift-kit/README.md` regenerated from it (delta 1).
- `drift-kit/smoke/install.sh` — the run through the arm (delta 4).
- `.workflow/release-declarations.md` — a new behavior: the mode and its flags (delta 1).

## Retired spellings

- None — the bare arm keeps its name, its output and its log.

## Definition of Done

- [ ] **Causal completeness** — every point of SPEC §The causal-completeness check holds for each new state, event, interface and obligation.
- [ ] **Instruction surfaces: instruction only** — replacement text for a template, agent definition or shim carries no grounds; a delta places them (the Content-tiering / SSOT rule).
- [ ] **Merged with no information lost** — each addition re-phrases the canonical-spec text it refines rather than appending to it; the merged spec reads as one document a reader who never saw the amendment can use alone.
- [ ] **Amendment deleted** — this file removed on merge; none remain for the component (`ls <component>/SPEC-*.md`).
- [ ] **Removals propagated** — every name this change retired is declared in `## Retired spellings` above, and `check-amendment-retired-spelling` runs each declaration against the whole tracked tree, not against the specs alone.
- [ ] **Gaps filed** — cross-component gaps discovered during the work filed as debt tasks (a build-time causal gap is resolved that session, not deferred).
