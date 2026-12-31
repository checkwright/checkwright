# SPEC amendment: manual-ops-named-session

`--emit manual-ops` finds its transcripts by an iteration alone. A project that keys its work otherwise cannot rank the repeated hand steps of a session it names, and an operand that names a file is taken for an iteration name and reported as 0 calls. After this change `--session` names a session or a transcript, and a file given as an iteration is refused.

**The seam.** The flag is kit mechanism. The ranking keeps the consumer's own ignore list and length, and no knob is added.

## What changes

### (1) `--session` ranks a named session

**Not yet applied.** `--emit manual-ops --session <transcript.jsonl | session8> [--since <date>]` ranks the calls of the transcripts the operand names. {design-bearing} {user-facing: the queue entry's Deliverable, a flag naming a session or a transcript file with a `--since` cut}

- **The operand** is read by the compaction census's one reader, `compaction_census::read`. A path is read alone. A session8 is read with its agents' transcripts, so the work a lead dispatched is counted with its own.
- **It must name something.** The flag with no operand, with a word that is neither form, with `--all`, given twice, or beside an iteration name is a usage error. Where the reader answers with its notice that no transcript matches, the arm prints that notice and exits 2. No named session is ever reported as 0 calls because it was not found.
- **The count.** Each call is keyed and counted as for an iteration, a repeated block id once in its transcript.
- **The period** is `--since`, by the grammar of §The stage-economics meter's *The period*. A call falls in it by the day of its own record. With the flag, a call with no readable time is ranked nowhere and counted on a line of its own. Without the flag every call is ranked, since nothing is cut. `--since` without `--session` is a usage error, since an iteration already bounds its sessions.
- **It prints only.** The row is `<calls> <sessions> <kind> <key>`. The log counts iterations and a session is not one, so the mode neither reads nor writes it and leaves the iterations column out. It names no row, so `[<rows>]` is left out too.
- **Exit.** A named transcript that cannot be read is exit 3, as the census's is, where the iteration's ranking passes over one.

`Ranking::report` splits into the count over the sessions, the ranking, and the log. The iteration and the task ranking call all three with their output unchanged, and this mode calls the first two.

This lands after the sibling unit `top-level-session-price`, which builds `native/src/emit/period.rs`.

### (2) An iteration operand that names a file is refused

**Not yet applied.** A positional operand that names an existing file is a usage error at exit 2, and the message gives `--session <file>`. The test is on disk, so an iteration that shares its name with a file in the working directory is refused too. A name after the `--` separator the arm already takes is an iteration whatever the disk holds. {design-bearing} {user-facing: the queue entry's Deliverable, an operand that names an existing file is refused with the flag's spelling}

*Stated limit:* an iteration name no stamp carries still reports 0 calls in 0 transcripts, as it did, because a stamp may have aged out of the history the arm reads. The first line says how many transcripts were read.

### (3) The cases

**Not yet applied.** In `drift-kit/smoke/install.sh`, beside the meter's own run, over its fixture and a session with an agent. {mechanical}

- A transcript path and a session8 with an agent: the rows, and the log's bytes unmoved.
- `--since` with a call before the date, one on it and one with no time: the first is out, the second in, the third on the counted line.
- Exit 2, each with its message: an operand that names no transcript, `--session` alone, `--all` after it, `--since` without it, and a file as the iteration operand. The same name after `--` is read as an iteration.
- The iteration's run and `--task-economics --manual-ops` print and log what they did.

## Producers and consumers

- **Producer:** the harness's transcripts, through the census's reader.
- **Consumers:** the reader of the printout. The log's one reader, the iterations column, is not reached.
- **Obliged members:** the two callers of `Ranking::report`, the iteration's emit and `task_economics.rs`, move to the split form.

## Existing sections updated

The roster comes from `git grep -l "manual-ops\|manual_ops"` and a read of drift-kit/SPEC.md §The manual-operation meter.

- `drift-kit/SPEC.md` — §The manual-operation meter: the sessions bullet takes the second way to name them, the ranking bullet the shorter row, the log bullet the mode that keeps none, and the opening line the refused operand (deltas 1 and 2).
- `drift-kit/SPEC.md` — §Testing: the meter's bullet gains the cases (delta 3).
- `native/src/emit/manual_ops.rs` — the flags, the split of `report`, the day beside each call, `USAGE` (deltas 1 and 2).
- `native/src/emit/task_economics.rs` — the call to the split form (delta 1).
- `native/src/emit/feature_roster.rs` — the arm's line names a session beside an iteration (delta 1).
- `drift-kit/README.md` — the arm list and the paragraph on the meter, and `docs/drift-kit/README.md` regenerated from it (delta 1).
- `drift-kit/smoke/install.sh` — the cases (delta 3).
- `.workflow/release-declarations.md` — a new behavior, the flag, and a tightened one, the refused file operand (deltas 1 and 2).

## Retired spellings

- None — the iteration operand keeps its spelling.

## Definition of Done

- [ ] **Causal completeness** — every point of SPEC §The causal-completeness check holds for each new state, event, interface and obligation.
- [ ] **Instruction surfaces: instruction only** — replacement text for a template, agent definition or shim carries no grounds; a delta places them (the Content-tiering / SSOT rule).
- [ ] **Merged with no information lost** — each addition re-phrases the canonical-spec text it refines rather than appending to it; the merged spec reads as one document a reader who never saw the amendment can use alone.
- [ ] **Amendment deleted** — this file removed on merge; none remain for the component (`ls <component>/SPEC-*.md`).
- [ ] **Removals propagated** — every name this change retired is declared in `## Retired spellings` above, and `check-amendment-retired-spelling` runs each declaration against the whole tracked tree, not against the specs alone.
- [ ] **Gaps filed** — cross-component gaps discovered during the work filed as debt tasks (a build-time causal gap is resolved that session, not deferred).
