# SPEC amendment: an isolated turn end released from another tree's earlier run

Amends **delegation-kit/SPEC.md** §The turn-end liveness hook and §Attribution was weighed and is not available, with **evidence-kit/SPEC.md** §The producer-liveness lock and **guard-kit/SPEC.md** §The generic ruleset, for queue entry `isolated-turn-end-tree`, so that an agent isolated in its own worktree can end its turn while a run that names another tree, and that was going before the agent started, is still live.

**Stage decisions:**

- **The tree line alone does not free a turn end.** An isolated agent can start a child isolated in a further worktree, and that child's producer names the child's tree. Read by tree alone, the record would free the parent whose own child still has a run going. So a second fact is required: the record was last written before the agent's transcript began. Everything the agent or a descendant starts is written after it.
- **Time alone does not free one either.** The shared scratch directory stays the hook's subject, and a release by writer alone would leave this hook and guard-kit rule `git_mutation_under_producer` disagreeing about one record. Release needs the tree statement that rule already reads, so a record that names no tree holds every tree in both.
- **Every listed record must be free, not the live one.** The hook holds one exit code and does not know which record is live. Finding out would need a second liveness predicate, which the section refuses. A dead record that names no tree therefore holds the turn end while another run is live. Deleting it is the exit the refusal already names.
- **An override's `red` is not released.** `DELEGATION_KIT_LIVENESS_CMD` may answer for a producer that wrote no `*.run` record, so a listing free of holders proves nothing about its answer.
- **`--run-validate`'s lock does not state its tree.** Its default is `.tmp/run-validate.lock`, which is no `*.run` record, so neither this hook nor the guard's rule reads it. The launch record beside a backgrounded run is what both read, and its launcher states the tree there. No kit writer writes the line, as before.
- **A record written after the agent started still holds it.** Nothing on disk separates it from the agent's own child's. Of the seven isolated agents this clone's transcripts show held by a record naming the main checkout alone, four are released and three stay held.
- **No knob.** The release follows from what a record states, and a tree whose launchers write no `tree=` line sees no change.

## What changes

### (1) The release {design-bearing} {user-facing: lead decision, 2026-12-25, which left this design to the spec stage}

delegation-kit/SPEC.md §The turn-end liveness hook gains, after the paragraph **An isolated firing reads the main checkout's set** (**Not yet applied**):

> **An isolated firing is released from a run that names another tree and was going before the agent started.** On `red` the hook allows where all of these hold:
>
> - **The firing is isolated.** The hook's working directory is in a linked worktree.
> - **The default reader answered.** An override may report a producer that wrote no `*.run` record, so its `red` refuses as before.
> - **Every record in the listing is free.** A record is free when its `tree=` line names a different work tree of the same clone, by guard-kit rule `git_mutation_under_producer`'s own comparison, and its last write is more than two seconds earlier than the first timestamp in the firing child's transcript. Two seconds is the coarsest file time a supported filesystem keeps.
>
> A record holds in every other case: an empty, absent or malformed `tree=` line, `tree=none`, a tree git does not answer for, a file time or a transcript that cannot be read, and a transcript with no timestamp. So the hook errs toward refusing.
>
> - **Why both facts.** The time keeps the agent's own producers and its descendants' held, since each is written after the agent's first record and a later write only moves the time forward. The tree alone would not: a child isolated in a further worktree records a run that names that worktree. The time alone would release by writer, which the shared scratch dir paragraph refuses. With both, this hook and guard-kit's rule treat a record that names no tree alike.
> - **Why every record.** The hook does not know which record the reader found live. A leftover record that is not free holds the turn end until it is deleted, the exit the refusal names.
> - **What it leaves alone.** The release decides the reading's part only. An own running `shell` task still refuses under `refuse`, and the short-wait window applies as on any allowing reading. Under `resume-wait` a released `red` allows whatever `handoff=` line a record carries, since no released record is the session's. A firing in the main checkout is never released, whatever its records name.
>
> **Honest limits on the release.** A run started after the agent holds it even where it is another session's. A record whose file time was set back, by a copy that preserves times or by hand, can release an agent whose child wrote it, and so can a scratch directory on a network filesystem whose clock runs behind. The transcript's timestamp is uncontracted harness state. A harness that gave a resumed agent a fresh transcript would move its start past the runs its earlier children recorded.

### (2) The log field {mechanical} {user-facing: lead decision, 2026-12-25, as delta 1}

The line gains `freed=<comma-separated run keys|->` immediately after `runs=`, and the field list gains, after **`runs`' honest limit** (**Not yet applied**):

> - **`freed`** — the run keys the release found free, sorted and comma-joined, `-` where the reading was not `red`, the firing was not isolated, an override answered, or no record was free. The triage reads it for why a `red` allowed: `freed` equal to `runs` is a release, and a refusal whose `freed` is shorter names, by difference, the records that held it.

The paragraph on field order says `freed` sits beside `runs`, whose membership it divides. The writer's field table and its arity cases take the one new field.

### (3) The sentences the release makes false {mechanical}

In delegation-kit/SPEC.md §The turn-end liveness hook:

- The opening paragraph's rule gains "unless every such record names another tree and predates the agent (*An isolated firing is released*, below)".
- **The refusal is unconditional under `refuse`** names the release as a narrowing on its own ground: the run is another tree's, and it was going before the session began. It coincides with the capped variant nowhere, since the capped variant turns on a record count.
- **The contract** excepts a released `red` from exit 2 under both members.
- The `red` row of the seven-arm table reads, under `refuse`, "log, **exit 2** — the whole subject; exit 0 on a release", and under `resume-wait` adds the release beside the completion path.
- **Refusing a helper delivers nothing** and the **`wait`** bullet say `red` beside `allow` marks a helper or a release under `refuse`, with `freed` telling which, and a helper, a release or a completion-path allow under `resume-wait`.
- **An unreadable payload does not disable enforcement** counts three decisions that read the payload. The third is the release, which an unreadable payload or transcript withholds, so the `red` refuses.
- **The liveness reading reuses `check-producer-liveness`** says the release takes the `tree=` field from the same parser, on a `red` alone, and reads no liveness.
- **The view is scoped where the record set is shared** says a dispatcher's recorded producer still refuses the child through the record set, save where the release frees its record.
- **The `resume-wait` member** says its two facts, the own running task and the declared handback, decide a `red` the release does not free, and that a released `red` allows. **The member's honest limits** on a marked record, a sibling's included, hold on the same terms.
- **The window arm** shows the record set on a `red` the release does not free.
- **No knob turns the refusal off** says the release is no lever, since a record's launcher states the tree and a record without one holds. Its sentence that every member of the wait set refuses a live producer the session does not wait for excepts a released `red`.
- **The shared scratch dir is the subject** closes: "The release reads the statement that rule reads, so the two agree on a record that names no tree, and it does not turn on who wrote the record."
- **An isolated firing reads the main checkout's set** reads "is refused while a record in the main checkout that the release does not free names a live producer", and its "its dispatcher's included" goes, since a dispatcher's earlier record that names the dispatcher's own tree is released.
- The refusal text on `red`, for an isolated firing under the default reader, adds one sentence, which states that a record is let go where it names another tree and was written before this agent started, and names the records that held this turn end. The record set the message shows does not tell the two apart.

Outside that section, each of these says the release where it now says a live producer always refuses:

- delegation-kit/SPEC.md §The handback guard, the sentence that the turn-end hook refuses over the record set always.
- delegation-kit/SPEC.md §Layout and configuration, the `DELEGATION_KIT_STOP_WAIT` bullet, on what `refuse` refuses and on what every member refuses.
- delegation-kit/README.md, the step that wires the hook, on when it refuses.
- docs/hooks/subagent-stop-liveness.md, **What it refuses**, and **What it reads**, which gains the transcript's start and each record's tree.

§Attribution was weighed and is not available closes its first paragraph (**Not yet applied**):

> A tree is no substitute for it. It says what a mutation could harm, and not whose run it is: two sessions share a tree, and one session's runs span several. So the tree line never frees a turn end by itself. The release of *An isolated firing is released* pairs it with the agent's own start, and for a session in the main checkout this hook reads the whole set, whatever trees its records name.

§The delegation model's sentence that the `tree=` line narrows guard-kit's rule "to the named tree and no other reader" says it also frees an isolated agent's turn end from a run that was going before it. Its paragraph on a child that records a producer stands as it is, since a child's record is written after its parent began.

### (4) The line's readers in the two sibling specs {mechanical}

evidence-kit/SPEC.md §The producer-liveness lock reads (**Not yet applied**):

> Its two readers are guard-kit rule `git_mutation_under_producer` (guard-kit/SPEC.md §The generic ruleset), which holds the named tree, nothing for the none statement, and the whole clone otherwise, and delegation-kit's turn-end hook (delegation-kit/SPEC.md §The turn-end liveness hook), which releases an isolated agent from a named tree's earlier run and from nothing else. Every other reader judges liveness on the first line alone, so a none record is as live to it as any other, and no kit writer writes the second.

The producers and consumers bullet of that spec on the optional `tree=` line names both readers. guard-kit/SPEC.md §The generic ruleset, where it says the turn-end hook refuses on its own axis, adds that the hook reads the tree line too, with the agent's start beside it.

### (5) The crate {mechanical}

- `native/src/hook/stop_liveness.rs`: `fire` takes the hook's working directory and whether the reader is the default. The free set is computed on `red` before the wait-set arm, which it precedes in deciding. A window refusal over a released `red` shows no record set.
- `native/src/guard/rules/liveness.rs`: the comparison of two work trees moves where both callers reach it, unchanged. The two rules share it, and neither spells it again.
- The record is read by `evidence::lock_read`, and the child's start is the first readable `timestamp` in the transcript the hook already locates.

### (6) Tests and declaration {mechanical}

- The stub-driven lane, over a repository with a linked worktree: a record naming the main checkout and older than the transcript's first timestamp allows with `freed=` naming it. Each of these refuses: the same record written after that timestamp; one written within two seconds before it; one with an empty line, no line, a malformed line, `tree=none` or the firing's own tree; a free record beside one that holds, with `freed` naming the first alone; a missing transcript; a transcript with no timestamp; an override; and a firing in the main checkout.
- The case the design turns on: a record naming a second linked worktree, written after the firing's start, refuses, which is an isolated child's producer.
- A free record beside an own running `shell` task refuses under `refuse`. Under `resume-wait` a free record with a `handoff=` line allows, and with the window set the released firing refuses once over an own task and shows no record set.
- The real-reader lane takes one release and one refusal from inside a linked worktree.

The unreleased declaration records the release, the new field and the added refusal sentence.

## Producers and consumers

- **The `tree=` line** — producer: whoever launches the run, as today. Consumers: guard-kit rule `git_mutation_under_producer`, and now the turn-end hook on `red`.
- **The release** — producer: the hook, in a linked worktree under the default reader. Consumer: the dispatched agent, whose turn ends, and its dispatcher, which receives the report.
- **`freed`** — producer: the hook, on every firing. Consumer: the close-stage triage.
- **The narrowed corpus.** The records that refuse a turn end lose those that name another tree and predate an isolated agent. The producers behind them stay held by their own launchers' waits and by guard-kit's rule on the tree they name. The other readers of the set, drawn from `git grep -nE 'lock_read|\.run"' native/src`, are the guard's rule, `check-producer-liveness`, context-kit's clear verdict and the wait probe. None of them reads this hook's decision.

## Existing sections updated

The roster was drawn from `git grep -nE 'subagent-stop|turn-end hook|turn-end liveness|stop_liveness'`, over the site's pages and the kit READMEs too, and from `git grep -n 'tree='` over the kits' specs, templates and `native/src`. The generated docs mirrors regenerate; the two holding a retired spelling are listed.

- `delegation-kit/SPEC.md` §The turn-end liveness hook — the release, the field, and the sentences delta 3 names (deltas 1, 2, 3).
- `delegation-kit/SPEC.md` §Attribution was weighed and is not available — its first paragraph (delta 3).
- `delegation-kit/SPEC.md` §The delegation model — the sentence on the `tree=` line's reach (delta 3).
- `delegation-kit/SPEC.md` §The handback guard — the sentence on what the turn-end hook refuses (delta 3).
- `delegation-kit/SPEC.md` §Layout and configuration — the `DELEGATION_KIT_STOP_WAIT` bullet (delta 3).
- `delegation-kit/README.md` — the step that wires the hook (delta 3).
- `docs/hooks/subagent-stop-liveness.md` — what the hook refuses and what it reads (delta 3).
- `evidence-kit/SPEC.md` §The producer-liveness lock — the line's readers, and the producers bullet (delta 4).
- `guard-kit/SPEC.md` §The generic ruleset — the mention of the turn-end hook (delta 4).
- `native/src/hook/stop_liveness.rs` — the release, the field and the refusal text (delta 5).
- `native/src/guard/rules/liveness.rs` — the shared comparison (delta 5).
- `scripts/gate-tests/subagent-stop-reader.test.sh` — the real-reader cases (delta 6).
- `docs/delegation-kit/SPEC.md` — regenerated from its source (delta 3).
- `docs/evidence-kit/SPEC.md` — regenerated from its source (delta 4).

**Refused:** release by the tree line alone, by the time alone, and by finding the agent's run keys in its transcript, which a record written by a script the agent runs would escape.

## Retired spellings

- `Its one reader is guard-kit rule` — evidence-kit/SPEC.md's sentence on the `tree=` line, which gains a second reader (delta 4).
- `to the named tree and no other reader` — delegation-kit/SPEC.md §The delegation model's sentence on the same line (delta 3).

## Definition of Done

- [ ] **Causal completeness.** The release, the field and the refusal sentence each have the producer and consumer named above.
- [ ] **Instruction surfaces: instruction only.** Each merged passage states the rule and its reason, with no history of how it was reached.
- [ ] **The agent's own work still holds it.** The case with a second linked worktree refuses, and so does the agent's own record under any tree line.
- [ ] **A record that names no tree holds as before.** Every existing case of both lanes passes with its decision unchanged.
- [ ] **Declared.** The unreleased declaration carries the release, the field and the refusal sentence, in the building commit.
- [ ] **Merged with no information lost.** Every passage above lands in the section it names, and that section reads as one text.
- [ ] **Removals propagated.** No text still says the `tree=` line has one reader, or that every record holds an isolated turn end.
- [ ] **Gaps filed.** A gap found while building is filed, never noted in passing.
- [ ] **Amendment deleted.** This file is deleted in the merge commit.
- [ ] **Entry moved.** `isolated-turn-end-tree` is moved to Done in a stage before the drain stage.
