# SPEC amendment: a turn end released from runs in other work trees

Amends **delegation-kit/SPEC.md** §The turn-end liveness hook, §Attribution was weighed and is not available and §The delegation model, with **evidence-kit/SPEC.md** §The producer-liveness lock, **guard-kit/SPEC.md** §The declared confinement root and §The generic ruleset, **lifecycle-kit/SPEC.md** §The build template and **delegation-kit/README.md**, for queue entry `turn-end-foreign-tree`, so that a build batch dispatched into the main checkout can end its turn while a sibling's run in another worktree is still live.

**Stage decisions:**

- **The dispatch names the batch's worktree on a line of its own, and the turn-end hook alone reads it** (lead decision, 2026-12-28). The `confinement-root:` line cannot serve, since a batch confined to its worktree could not land in the main checkout. Confinement and landing do not change.
- **Between linked worktrees the tree decides, and the time no longer does** (lead decision, 2026-12-28). A sibling's run started after the held batch began is released too.
- **A run in the main checkout keeps the time test.** Every session lands there and a record does not say who started it, so only a run that was going before the agent is surely not its own. The batch's own landing battery therefore holds it. A sibling's landing battery started after the batch began holds it too, a stated limit. The lead lands one batch at a time, which keeps the case rare.
- **A session that sits in its own linked worktree needs no line.** The hook reads that tree from its working directory today, so a read-only reviewer there takes the same release.
- **A declared path with no work tree on it still counts.** The batch adds its worktree after the dispatch and removes it when it lands, so its last turn end finds nothing there. That is the turn end the change is for.
- **The record set stays the main checkout's.** guard-kit rule `background_no_record` refuses a record written into a linked worktree's scratch dir, so a run's own tree is read off its `tree=` line and not off where its record lies.
- **No knob.** A dispatch without the line behaves as before.

## What changes

### (1) The declared worktree {design-bearing} {user-facing: lead decision, 2026-12-28}

delegation-kit/SPEC.md §The turn-end liveness hook gains, after the release's paragraphs (**Not yet applied**):

> **A dispatch declares the worktree its session will work in** on a line of its own in the prompt, `turn-end-worktree: <absolute path>`. It serves a session dispatched into the main checkout that adds a linked worktree itself, such as one of several build batches run side by side. This hook alone reads the line: it confines no write, satisfies no dispatch rule and changes no landing. The grammar is the declared root's (guard-kit/SPEC.md §The declared confinement root), under this key, through the same function: the first user record of the child's transcript, one line opening with the key after any leading blanks, an absolute value.
>
> - **The path needs no work tree on it at the turn end.** The session adds its worktree after the dispatch and removes it once its work has landed, so a path git does not answer for still counts, wherever it lies.
> - **A line that cannot be used counts as no line:** a relative value, a second line with the key, a prompt that cannot be read, and a path git places in the main checkout's work tree or in another clone. The hook then decides as it does for a dispatch that carries none, and its refusal adds no sentence on the release.

### (2) The release {design-bearing} {user-facing: lead decision, 2026-12-28}

In the same section, the paragraph **An isolated firing is released from a run that names another tree and was going before the agent started**, its bullets and its limits become (**Not yet applied**):

> **A firing is released from runs in other work trees.** A session's **own trees** are the linked worktree its working directory is in and the one its dispatch declares. On `red` the hook allows where all of these hold:
>
> - **The firing has an own tree.** A firing in the main checkout with no declared worktree has none and is never released.
> - **The default reader answered.** An override may report a producer that wrote no `*.run` record, so its `red` refuses as before.
> - **Every record in the listing is free.** A record is free where its `tree=` line names a work tree of the same clone, by guard-kit rule `git_mutation_under_producer`'s own comparison, and one of these holds:
>   - the tree is a linked worktree and none of the own trees, whenever the record was written;
>   - the tree is the main checkout, and the record's last write came more than two seconds before the first timestamp in the firing child's transcript. Two seconds is the coarsest file time a supported filesystem keeps.
>
> A record holds in every other case: one that names an own tree, an empty, absent or malformed `tree=` line, `tree=none`, and a tree git does not answer for. One that names the main checkout holds too where its file time or the transcript cannot be read, or the transcript has no timestamp.
>
> - **Why the tree decides between linked worktrees.** A linked worktree is one session's place of work, so a run that names another one is another session's, whenever it started.
> - **Why the main checkout needs the time too.** Every session lands there, and a record does not say who started its run. A run written before the agent began is not the agent's. A later one may be its own landing battery.
> - **Why every record.** The hook does not know which record the reader found live. A leftover record that is not free holds the turn end until it is deleted, the exit the refusal names.
> - **What it leaves alone.** The release decides the reading's part only. An own running `shell` task still refuses under `refuse`, and the short-wait window applies as on any allowing reading. Under `resume-wait` a released `red` allows whatever `handoff=` line a record carries, since a freed record is not this session's to hand back.
>
> **Honest limits on the release.**
>
> - A run in the main checkout started after the agent holds it even where it is another session's.
> - A run the agent or a child of its own started in a further linked worktree does not hold it. The launcher's own wait covers that run, and a child's own turn end is held by it.
> - A declared path the session does not work at releases it from its own runs, since nothing on disk ties the line to the worktree the session added.
> - A record naming the main checkout whose file time was set back, by a copy that preserves times or by hand, can release an agent that started the run, and so can a scratch directory on a network filesystem whose clock runs behind.
> - The transcript's timestamp and its first user record are uncontracted harness state. A harness that gave a resumed agent a fresh transcript would move its start and drop its line.

### (3) The refusal sentence {mechanical} {user-facing: lead decision, 2026-12-28, as delta 2}

On `red`, for a firing with an own tree under the default reader, the added sentence reads (**Not yet applied**):

> A record is let go if it names another linked worktree of this clone, or names the main checkout and was written before this agent started. The records that held this turn end are `<keys>`.

The section's paragraph on that sentence describes this text.

### (4) The sentences the release makes false {mechanical}

In delegation-kit/SPEC.md:

- §The turn-end liveness hook's opening paragraph says a session with a linked worktree of its own is released where every record is of another work tree, and points at *A firing is released*.
- **The refusal is unconditional under `refuse`** gives the narrowing's ground as: the run is another work tree's, or was going in the main checkout before the session began.
- The **`freed`** field reads `-` where "the firing had no own tree" in place of "the firing was not isolated".
- **The shared scratch dir is the subject** keeps its close: the release still does not turn on who wrote the record.
- **An isolated firing reads the main checkout's set** stands, its last sentences naming the release as delta 2 words it.
- **An unreadable payload does not disable enforcement** says what such a payload or transcript withholds: the declared worktree, and the release of a record that names the main checkout. A firing whose working directory is in a linked worktree is still released from the other linked worktrees.
- **No knob turns the refusal off** says of the release: it frees a record only on what the record's launcher and the session's dispatch state, and a record that names no tree holds.
- **The resolved reader is observed** and the stub lane's paragraph on the release describe the cases of delta 8. The case of a second worktree written after the firing's start now allows.
- §Attribution was weighed and is not available closes its first paragraph on the new ground: a tree still does not say whose run it is where sessions share one, which is the main checkout, so there the release pairs the tree with the agent's own start. Between linked worktrees the tree is enough. A session with no own tree reads the whole set.
- §The delegation model's sentence on the `tree=` line says it also frees a turn end from a run in another work tree, by *A firing is released*.
- §The delegation model's **A child that records a producer** says the parent's turn end is refused where the release does not free the child's record. The parent waits in-turn on the recorded PID in either case, since the rule is the template's and the hook only backs it.

In delegation-kit/README.md, the wiring step's sentence on the release reads: "The turn end of a subagent that works in a worktree of its own, or whose dispatch names one on a `turn-end-worktree:` line, is let go from runs in other work trees." It points at *A firing is released* for the conditions.

### (5) The line's readers in the two sibling specs {mechanical}

- evidence-kit/SPEC.md §The producer-liveness lock says of the hook: it "releases a session from runs in work trees other than its own, by the rule that section states, and from nothing else". Its producers and consumers bullet on the `tree=` line says "at a dispatched session's turn end".
- guard-kit/SPEC.md §The generic ruleset, rule `git_mutation_under_producer`, closes its sentence on the hook: "The hook reads the tree line too, to release a session from runs in other work trees."
- guard-kit/SPEC.md §The declared confinement root, where it lists who shares the read's one function, adds delegation-kit's turn-end hook, under its own key (delegation-kit/SPEC.md §The turn-end liveness hook).

### (6) The dispatch and the ritual {mechanical}

- `delegation-kit/templates/agent-execution.md` gains a bullet beside the `confinement-root:` one (**Not yet applied**):

  > **A dispatch into the main checkout whose session will work in a linked worktree names that worktree on a `turn-end-worktree: <absolute path>` line of its own**, once, so a sibling's run does not hold its turn end. An agent dispatched into its own worktree needs none. Grammar: delegation-kit/SPEC.md §The turn-end liveness hook.

- `lifecycle-kit/templates/lead.md`, where it lets build batches run side by side, has each dispatch name the batch's worktree path on that line.
- `lifecycle-kit/templates/stages/build.md`, in the worktree ritual, has the session add its worktree at the path that line names, and at the binding's gitignored path where the dispatch carries none.
- lifecycle-kit/SPEC.md §The build template gives the reason: a batch whose worktree is not the one its dispatch names is held by its siblings, or released from its own run.

The three templates are under the surface ratchet (context-kit/SPEC.md §The surface ratchet), and each stands at or near its ceiling, so the build pays for the added text there.

### (7) The crate {mechanical}

- `native/src/guard/confinement.rs`: the prompt read and the line grammar take the key as an argument. `read` and `parse` keep their results for `confinement-root:`, and no reader of that key changes.
- `native/src/hook/stop_liveness.rs`: the own trees replace the isolated tree. A declared path that git answers for is held to the clone of the hook's working directory and to a linked worktree. One git does not answer for is an own tree that matches no record. The child's start is read only for a record that names the main checkout.

### (8) Tests and declaration {mechanical}

The stub-driven lane, over a repository with two linked worktrees. **Allows:**

- from the main checkout with the line: a record naming the second worktree, written before the agent's start and written after it; one naming the main checkout written before it; and the first with the declared worktree removed;
- from a linked worktree with no line: a record naming the second worktree, written before and after;
- from a linked worktree with a missing or untimed transcript: a record naming the second worktree.

**Refuses:**

- from the main checkout with the line: a record naming the declared worktree or a directory in it, before and after; one naming the main checkout written after the start, or within two seconds before it; one with an empty, absent or malformed `tree=` line, `tree=none`, another clone's tree or a missing tree; and a free record beside one that holds, with `freed` naming the first alone;
- from a linked worktree whose dispatch declares the second one: a record naming either;
- from the main checkout, on a record naming the second worktree: no line, a relative value, two lines, the key inside a sentence, the key in a later user record, a path in the main checkout, a path in another clone, and an unreadable transcript, each with today's refusal text;
- under an override, with the line.

The real-reader lane takes one release and one refusal from the main checkout with the line. A dispatch whose prompt carries the line alone still meets rule D8's refusal, and a child whose prompt carries it alone is confined as an undeclared one is.

The unreleased declaration records the line, the wider release and the changed refusal sentence.

## Producers and consumers

- **The `turn-end-worktree:` line** — producer: the dispatcher, the iteration lead for a side-by-side build batch. Consumers: the turn-end hook on `red`, and the dispatched session, which adds its worktree at that path.
- **The release** — producer: the hook, for a firing with an own tree under the default reader. Consumer: the dispatched session, whose turn ends, and its dispatcher, which receives the report.
- **`freed`** — its producer and its reader, the close-stage triage, are unchanged. Its rows now include a firing in the main checkout.
- **The narrowed corpus.** The records that refuse a turn end lose those naming another linked worktree, and, for a session with the line, those naming the main checkout from before its start. The hook's red condition is otherwise unchanged. The other readers of the set, drawn from `git grep -nE 'lock_read|\.run"' native/src`, do not read this hook's decision.
- **The obligation on dispatches** — it binds a dispatch into the main checkout whose session works in a linked worktree. Each such dispatch has a satisfying value, the path the session will use.

## Existing sections updated

The roster was drawn from `git grep -nE "isolated firing|isolated agent|isolated session is released|child that records|predates it|turn-end hook"` over the tracked tree, and from `git grep -n "side by side\|beside a sibling" -- lifecycle-kit`.

- `delegation-kit/SPEC.md` §The turn-end liveness hook — the line, the release, the refusal sentence and the passages that name them (deltas 1, 2, 3, 4).
- `delegation-kit/SPEC.md` §Attribution was weighed and is not available — its first paragraph (delta 4).
- `delegation-kit/SPEC.md` §The delegation model — the `tree=` line's reach and the recorded child (delta 4).
- `delegation-kit/README.md` — the wiring step's sentence on the release (delta 4).
- `docs/delegation-kit/README.md` — the generated copy of that README, regenerated at landing (delta 4).
- `evidence-kit/SPEC.md` §The producer-liveness lock — the line's readers and the producers bullet (delta 5).
- `guard-kit/SPEC.md` §The generic ruleset — the mention of the turn-end hook (delta 5).
- `guard-kit/SPEC.md` §The declared confinement root — the sharers of the read (delta 5).
- `delegation-kit/templates/agent-execution.md` — the dispatch bullet (delta 6).
- `lifecycle-kit/templates/lead.md` — the side-by-side dispatch (delta 6).
- `lifecycle-kit/templates/stages/build.md` — the worktree ritual (delta 6).
- `lifecycle-kit/SPEC.md` §The build template — the reason (delta 6).
- `native/src/guard/confinement.rs` — the shared reader (delta 7).
- `native/src/hook/stop_liveness.rs` — the release and the refusal text (delta 7).
- `scripts/gate-tests/subagent-stop-reader.test.sh` — the real-reader cases (delta 8).

**Refused:** starting each batch in its worktree, since the harness's isolated session cannot land in the main checkout; releasing on the tree alone in the main checkout, which would free a batch from its own landing battery; and requiring the declared path to exist, which would hold the batch at its last turn end.

## Retired spellings

- `An isolated firing is released` — the paragraph's name in delegation-kit/SPEC.md and the pointers at it (deltas 2 and 4).
- `releases an isolated agent from a named tree's earlier run` — evidence-kit/SPEC.md's sentence on the hook (delta 5).
- `to release an isolated agent from another tree's earlier run` — guard-kit/SPEC.md's sentence on the hook (delta 5).
- `This agent runs in its own worktree, where a record is let go` — the refusal sentence in the crate (delta 3).
- `An agent isolated in its own worktree is let go` — delegation-kit/README.md's sentence on the release (delta 4).

## Definition of Done

- [ ] **Causal completeness.** The line, the release and the refusal sentence each have the producer and consumer named above.
- [ ] **Instruction surfaces: instruction only.** The three templates carry the instruction, and the specs carry the reasons.
- [ ] **The batch's own runs still hold it.** The refusing cases that name the declared worktree and the later main-checkout run pass.
- [ ] **No line, no change.** Every existing case of both lanes keeps its decision, save the second-worktree record written after the start, which now allows.
- [ ] **Confinement unchanged.** The cases of guard-kit's declared root and of rule D8 pass untouched.
- [ ] **Declared.** The unreleased declaration carries the line, the release and the sentence, in the building commit.
- [ ] **Merged with no information lost.** Every passage above lands in the section it names, and that section reads as one text.
- [ ] **Removals propagated.** No text still says that only an isolated session is released, or that a run in another linked worktree must predate the agent.
- [ ] **Gaps filed.** A gap found while building is filed, never noted in passing.
- [ ] **Amendment deleted.** This file is deleted in the merge commit.
- [ ] **Entry moved.** `turn-end-foreign-tree` is moved to Done in a stage before the drain stage.
