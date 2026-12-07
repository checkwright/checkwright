# SPEC amendment: outcome check

Pairs `outcome-check-observation`. doctrine-kit/DOCTRINE.md's *Done means its outcome check passed* has an entry name, when it is planned, the check that will show its outcome, and close only when that check passes. Its *Enforced by* line is convention and states the missing check's shape: "read the entry's named check at planning and that check's recorded result at the close". This amendment ships that shape: an `[outcome-check:]` tag naming the check under a consumer-selected kind, an `[outcome-result:]` tag recording where its passing result lives, and the Done move refused, by the verb and by a gate, while the first stands without the second.

**What the tree does today**, each bullet with the probe that settled it:

- `[observed-by:]` is the one completion-predicate tag, its value opaque to every gate (`check-stage-entry` reads its presence), the value's one reader a human at the promotion transition. Probe: queue-kit/SPEC.md §The tag algebra, the `[observed-by:]` bullet.
- `done` refuses on an entry's own content already, a deferred `[roadmap:]` entry, so a content refusal is the verb's precedent and not a caller-authority decision. Probe: §The queue verbs, the `done` bullet, and the paragraph "**A verb moves an entry; it never decides whether the caller may.**"
- A Done move rewrites the entry to a bare `- <slug>` line, dropping every tag, and `check-task-conservation` diffs `HEAD`'s live set against the worktree. Probe: §check-task-conservation, its third paragraph.
- A tag value checked against a set has its precedent in `check-task-names`' `[blocked-by:]` resolution and `check-roadmap-fresh` assertion B. Probe: §check-task-names' third bullet; §check-roadmap-fresh.
- No queue entry here carries either new tag spelling. Probe: `grep -c "outcome-check:\|outcome-result:" TASK-QUEUE.md`, run before this amendment was committed, 0.

**Why a sibling of `[observed-by:]` and not that tag widened.** `[observed-by:]` selects a push placement at promotion, and a consultation or an acceptance has no run to place a push for. Widening its value into kinds would make the placement branch read a kind it has no use for, and the opaque-value seam would break for every adopter. The two tags answer different questions, when the predicate is observable and what shows the outcome; an entry may carry both.

**Why the result is a tag on the live entry and not a field of the done line.** The done line is a bare slug by grammar, read by `check-task-names`, `check-task-conservation` and §The queue-history arm, and the done section is cleared at every close. The result tag rides the entry's last live revision, which the Done-move commit's parent holds and §The queue-history arm already reads, so it survives the clear with no new done-line grammar.

**Why the kinds are a consumer set.** The doctrine names four checks: an oracle, a measurement, a consultation and the owner's acceptance. Which of them a project admits is a calibration (doctrine-kit/DOCTRINE.md, Policy-as-choice): a project with no operator consultation channel drops it, and one that never ships on acceptance drops that. Acceptance is opt-in per entry by construction, since only an entry's own tag names a kind.

**Honest limit.** The result's value is opaque, as `[observed-by:]`'s is: the gate reads that a result was recorded, never that the check passed. What the tags buy is that the close names its evidence on the entry, where review reads it, instead of closing on landed work and green gates.

## What changes

### (1) The two tags and the kind set {design-bearing} {user-facing: the entry's deliverable as filed by the lead from an adopter's candidate — check kinds a consumer selects, acceptance opt-in per entry, the Done move refused until the named check's result is recorded; doctrine-kit/DOCTRINE.md's Done-means-its-outcome-check-passed rule names the same shape on its Enforced-by line; the two sibling tags in place of a widened `[observed-by:]` are the lead's ruling at this iteration's spec stage}

**Not yet applied.** queue-kit/SPEC.md §The tag algebra gains, after the `[observed-by:]` bullet:

> - `[outcome-check: <kind> <check>]` — outcome-check marker: the entry's value is an outcome, and `<check>` names the check that will show it, written when the entry is planned (doctrine-kit/DOCTRINE.md, *Done means its outcome check passed*). `<kind>` is one word from `QUEUE_KIT_OUTCOME_KINDS`, and `<check>` is non-empty free text. At most one per entry, lead-line-scoped. Acceptance is opt-in because only an entry's own tag names a kind; an entry carrying none closes as before.
> - `[outcome-result: <pointer>]` — the record of the named check's passing result: a commit, a run, a measurement's file or a consultation's record, opaque to every gate as `[observed-by:]`'s value is. It is non-empty, at most one per entry, lead-line-scoped, and stands only beside `[outcome-check:]`. The session that ran the check writes it in a commit before the Done move's, so the extent `HEAD` holds carries it, which assertion C below reads. An entry closed as mooted or ruled wontfix is exempt from the refusal: nothing was observed, so there is no result to require. Its session removes `[outcome-check:]` in a commit before the Done move, naming the moot or the ruling in that commit's message, so the move meets no check left unmet.

The paragraph "**`[observed-by:]` is not redundant with `[precondition-ok:]`.**" gains a sibling after it:

> **`[outcome-check:]` is not `[observed-by:]` widened.** That tag selects a push placement at promotion, which a consultation or an acceptance has no run for, so its value stays opaque and its reader unchanged. An entry may carry both. The result rides the live entry rather than the done line, which stays a bare slug and is cleared at every close; the Done move's parent commit holds the tag, where §The queue-history arm reads the revision before a move. **Honest limit:** the result is opaque, so a gate reads that one was recorded, never that the check passed.

§Layout and configuration gains:

> - `QUEUE_KIT_OUTCOME_KINDS` — array of the kinds `[outcome-check:]` may name; default `(oracle measurement consultation acceptance)`, the four checks doctrine-kit/DOCTRINE.md's *Done means its outcome check passed* names. Empty is off: any `[outcome-check:]` then reds as an unknown kind, so a consumer not running the rule carries none.

§check-tag-lead-line's governed set gains `[outcome-check:]` and `[outcome-result:]`, the move-time readers below reading lead lines alone.

### (2) The refusals {design-bearing} {user-facing: the entry's deliverable as filed — the Done move refused until the named check's result is recorded, here by the verb, the conservation gate and the names gate; an exit by moot or wontfix exempt, the lead's ruling at align}

**Not yet applied.**

- §The queue verbs' `done` bullet gains, in its refusals: "an entry carrying `[outcome-check:]` and no `[outcome-result:]`, the message naming the check and the tag to write". The verb's grammar is unchanged.
- §check-task-conservation gains **assertion C, the outcome record**: a slug that is live at `HEAD` and in the worktree's done set, whose `HEAD` extent carries `[outcome-check:]` and no `[outcome-result:]`, reds, the finding naming the slug and the check. It catches a hand-made move the verb never saw, and reads the diff assertion A already reads. A slug done at `HEAD` is never re-read.
- §check-task-names gains a bullet: every `[outcome-check:]` names a kind in `QUEUE_KIT_OUTCOME_KINDS` and a non-empty check, and every `[outcome-result:]` is non-empty and stands on an entry carrying `[outcome-check:]`. Two of either on one entry red.

In code: `native/src/emit/queue_verbs.rs` (the `done` refusal), `native/src/gates/task_conservation.rs` (assertion C, with unit cases for a move with and without the result and a hand move), `native/src/gates/task_names.rs` (the value bullet), `native/src/gates/tag_lead_line.rs`' class table (both tags), and `native/src/knobs/queue_kit.rs` (the array row).

### (3) The doctrine's enforcement line {mechanical}

**Not yet applied.** doctrine-kit/DOCTRINE.md's *Done means its outcome check passed*, its *Enforced by:* line, re-phrases to: "*Enforced by:* queue-kit's `[outcome-check:]` and `[outcome-result:]` tags (queue-kit/SPEC.md §The tag algebra): the Done move is refused while an entry names a check and records no result. The record is read, never verified."

### (4) Fixtures and the release declaration {mechanical}

**Not yet applied.**

- `queue-kit/gate-tests/check-task-names/` gains a bad case with an unknown kind and an orphan result, beside the good case's valid pair.
- `queue-kit/gate-tests/queue-verbs.test.sh` gains the `done` refusal and the move with the result recorded.
- `queue-kit/gate-tests/check-task-conservation.test.sh` gains assertion C's hand move with and without the result.
- `queue-kit/gate-tests/check-tag-lead-line/` gains both tags on a body line in its bad case.
- `.workflow/release-declarations.md` gains, under New and tightened gates, `check-task-conservation`, `check-task-names` and `check-tag-lead-line`, one bullet each — tightened: an entry naming an outcome check closes only with its result recorded, and the two new tags are held to their grammar. Problem: an outcome entry closed when its work landed. Probe: `grep -c "outcome-check:" <queue file>`; zero means nothing moves. Under Behavior changes, **`--queue done`** — refuses an entry carrying `[outcome-check:]` and no `[outcome-result:]`. Problem and Probe as above. Under Knob changes, `QUEUE_KIT_OUTCOME_KINDS` — new; empty turns the tags off. Problem: no gate held an entry's named outcome check to a recorded result. Probe: none, a knob no consumer meets until it opts in.

## Producers and consumers

- **`[outcome-check:]`.** Producer: the session planning the entry, by the doctrine rule. Consumers: `check-task-names` (kind and shape), `check-tag-lead-line` (placement), the `done` verb and assertion C (the move), and the session running the check, who reads what to run (deltas 1 and 2).
- **`[outcome-result:]`.** Producer: the session that ran the check. Consumers: the `done` verb and assertion C, which read its presence; a reviewer, who reads its pointer; §The queue-history arm, through the Done move's parent revision (deltas 1 and 2).
- **`QUEUE_KIT_OUTCOME_KINDS`.** Producer: the consumer's knob file. Consumer: `check-task-names` (delta 2).
- **Point 2.** The doctrine rule is the instruction surface a planning session already loads at scope, build and close; its *Enforced by* line names the tags (delta 3), so no stage template restates them.
- **Point 5.** No corpus narrows: an entry carrying neither tag closes as before.

## Existing sections updated

Roster probe: `grep -n "observed-by\|^### check-task-conservation\|^### check-task-names\|\*\*\`done <slug>\`" queue-kit/SPEC.md`; `grep -n "No check yet refuses a close" doctrine-kit/DOCTRINE.md`.

- `queue-kit/SPEC.md` §The tag algebra, §Layout and configuration and §check-tag-lead-line (delta 1); §The queue verbs, §check-task-conservation and §check-task-names (delta 2).
- `native/src/emit/queue_verbs.rs`, `native/src/gates/task_conservation.rs`, `native/src/gates/task_names.rs`, `native/src/knobs/queue_kit.rs` and `native/src/gates/tag_lead_line.rs` (delta 2).
- `doctrine-kit/DOCTRINE.md` (delta 3).
- `queue-kit/gate-tests/`, `.workflow/release-declarations.md` (delta 4).
- `.workflow/surface-ceiling.txt`, re-stamped with the growth it ratchets (all deltas).
- `docs/queue-kit/SPEC.md`, `docs/doctrine-kit/DOCTRINE.md`, `docs/llms-full.txt` and the enum and knob projections their freshness gates name (all deltas).

## Retired spellings

- None — no delta retires a spelling; both tags are new.

## Definition of Done

- [ ] **Causal completeness** — every point of canon-kit/SPEC.md §The causal-completeness check holds for both tags, the knob and the two refusals.
- [ ] **Instruction surfaces: instruction only** — the doctrine rule's *Enforced by* line names the mechanism and adds no restated rule.
- [ ] **Merged with no information lost** — §The tag algebra reads the two tags beside `[observed-by:]` with one paragraph parting them.
- [ ] **Amendment deleted** — this file removed on merge (`ls queue-kit/SPEC-*.md`).
- [ ] **Removals propagated** — none declared.
- [ ] **Gaps filed** — any cross-component gap found during build filed as debt.
