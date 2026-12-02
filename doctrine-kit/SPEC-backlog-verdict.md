# SPEC amendment: backlog-verdict

Pairs `backlog-per-item-verdict`. *Gap disposition* governs a gap being deferred and says nothing about the backlog its deferrals build. So a reduction asked as a count, a bulk park or an age sweep breaks no stated rule, though each removes items no one judged. This amendment widens the rule from a gap entering the backlog to a gap leaving it. The rule text only: the check refusing an audit plan stays `backlog-verdict-plan-gate`'s.

**What the tree does today**, each bullet with the probe that settled it:

- doctrine-kit/DOCTRINE.md rule 10, *Gap disposition*, says a deferred gap is costed and filed, and that a bare flag-and-skip is the defect. Its *Enforced by* names judgment and the two capture surfaces. Its digest is *a gap you defer is costed and filed, never flagged-and-skipped*, held verbatim in this repo's `CLAUDE.md` by `check-doctrine-registration` assertion F.
- No rule speaks to reducing a backlog: `git grep -n -i -e 'per-item' -e 'bulk' -e 'age sweep' -e 'count target' -- doctrine-kit/DOCTRINE.md` finds one hit, rule 30's per-item output, which is about a runner and not a backlog.
- The queue names a ruled won't-do and a promotion as recognised exits (queue-kit/SPEC.md §The queue format, the done section, and the icebox's conserved moves). The per-item half runs as mechanism in three places, in part:
  - The gap inbox's drain gives each bullet exactly one disposition and records each discard with its grounds (lifecycle-kit/SPEC.md §The committed gap inbox, §The disposed-findings record).
  - `check-task-conservation` reds a live slug that vanishes from both the live pool and the done record. It holds that an exit is recorded, and the done exit needs no evidence, so it does not verify the verdict (queue-kit/SPEC.md §check-task-conservation).
  - The icebox evicts a dormant entry by age but keeps it live and promotable (queue-kit/SPEC.md §The icebox tier).
- The digest is the methodology register's, so a change to it reaches every consumer's agent file through `--install-doctrine` (doctrine-kit/SPEC.md §install-doctrine). Assertion F reds a consumer's stale bullet at its next commit after a re-vendor, and a re-run of the arm clears it.

## What changes

### (1) The rule {design-bearing} {user-facing: the entry's deliverable, the rule text and its placement, settled as a widening of *Gap disposition* rather than a rule of its own, its digest naming the verdict, and age moving an item to a colder tier without removing it}

**Not yet applied** — rule 10's statement paragraph keeps its text, and a paragraph follows it:

> **A filed gap leaves the backlog only by its own verdict.** Reducing a backlog disposes of each item on its own verdict: fixed; closed with the evidence that it no longer holds; folded into a live item that carries it; promoted into scope; or ruled won't-do by the ruler. A count target, a bulk park and an age sweep each remove items no one judged, and so lose live work as surely as a skipped flag. A line folded into an item is judged again when that item closes, since closing the item need not settle every line folded into it. Age may move an item to a colder tier that keeps it live, but age alone never removes one.

Its *Under agent work* paragraph is rephrased:

> *Under agent work:* a fresh context window cannot see a gap the prior session only reasoned about, so an unwritten deferral is one the next session re-discovers from scratch, and the costed remedy is the only carrier of the analysis across the reset. A reduction asked as a number is the form an agent meets most cheaply, by grouping items under a reason it checked for none of them.

Its *Enforced by* paragraph is rephrased:

> *Enforced by:* judgment, where the session costs a remedy or reduces a backlog no drain covers: neither leaves anything for a scanner to read. The capture surfaces are the queue's Deferred section for design gaps and the knowledge-friction log ([drift-kit/SPEC.md](../drift-kit/SPEC.md) §The knowledge-friction loop) for fact gaps. The per-item exit runs as mechanism where a backlog has one: the gap inbox's drain gives each bullet one disposition and records each discard ([lifecycle-kit/SPEC.md](../lifecycle-kit/SPEC.md) §The committed gap inbox, §The disposed-findings record), a queue entry cannot leave unrecorded, the gate holding that a slug is not lost and never that its verdict was sound ([queue-kit/SPEC.md](../queue-kit/SPEC.md) §check-task-conservation), and the icebox evicts by age while keeping the entry live ([queue-kit/SPEC.md](../queue-kit/SPEC.md) §The icebox tier).

Its digest is rephrased:

> *Digest:* a gap you defer is costed and filed, never flagged-and-skipped, and leaves only by its own verdict.

- **Why a widening, not a rule of its own.** Deferring a gap and reducing a backlog are the two ends of one gap's life, and the defect is the same at both: a gap lost unjudged. A rule of its own would add a resident digest line for a rule this one already holds.
- **Why the methodology register.** The rule governs how a session maintains the queue, not how it writes code, so the digest carries it to every session.

This repo's agent-file block is re-derived by `--install-doctrine`.

## Producers and consumers

- **The rule.** Producer: delta 1. Consumers: every session reducing a backlog, through the digest and the doctrine link.
- **The digest bullet.** Producer: the rule's trailer. Consumers: `--install-doctrine`, which derives the bullet, and assertion F, which holds it verbatim.
- **Point 2, roster-holding readers.** The agent-file digest, which `--install-doctrine` derives, and the doctrine's site mirror. Roster probe: `git grep -n -l flagged-and-skipped`, whose other hits cite the phrase as prose and read no digest, bar `native/src/gates/queue_entry_budget.rs`, which prints the old digest verbatim in its help. That is a prefix of the new digest, so it stays true and needs no edit.
- **Point 5, narrowing.** None at a gate. A consumer whose digest is stale reds at assertion F until it re-runs the arm, the upgrade path every digest change takes.

## Existing sections updated

Roster probe: as point 2, over the tracked tree.

- `doctrine-kit/DOCTRINE.md` — rule 10's added paragraph, its *Under agent work*, *Enforced by* and digest (delta 1).
- `CLAUDE.md` — the doctrine block, re-derived by `--install-doctrine` (delta 1).
- `.workflow/release-declarations.md` — a doctrine bullet: rule 10's digest changed, so an adopter re-runs `--install-doctrine` after re-vendoring (delta 1).
- `docs/doctrine-kit/DOCTRINE.md` — the generated mirror (delta 1).

## Retired spellings

- None — the rule's name is unchanged, and the old digest is a prefix of the new.

## Definition of Done

- [ ] **Causal completeness** — every point of canon-kit/SPEC.md §The causal-completeness check holds for each new state, event, interface and obligation.
- [ ] **Instruction surfaces: instruction only** — no new message.
- [ ] **Merged with no information lost** — rule 10's paragraphs are rephrased, and the reduction paragraph is the one addition.
- [ ] **Amendment deleted** — this file removed on merge (`ls doctrine-kit/SPEC-*.md`).
- [ ] **Removals propagated** — `## Retired spellings` holds.
- [ ] **Entry moved** — `backlog-per-item-verdict` moves to Done before the drain stage.
- [ ] **Gaps filed** — cross-component gaps discovered during the work filed as debt tasks (a build-time causal gap is resolved that session, not deferred).
