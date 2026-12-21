# SPEC amendment: a producer record's statement that its run touches no tree

Amends `guard-kit/SPEC.md` §The rule roster (rules `git_mutation_under_producer`, `background_no_record` and `bounded_wait`'s arm (B0)) and §Testing, `evidence-kit/SPEC.md` §The producer-liveness lock, and `delegation-kit/SPEC.md` §The delegation model with its template and its `producer-record` clause, for queue entry `record-tree-none`. A record's second line states one work tree or, empty, the whole clone. A run that touches no tracked path, ref or stash in any work tree has no statement of its own, and the launch corrective steers it to empty, under which rule `git_mutation_under_producer` holds every tree's git mutations for as long as it runs.

**The ruled shape, kept.** A third statement, `tree=none`: the run touches no tracked path, ref or stash in any work tree, so `git_mutation_under_producer` holds nothing for it, while every liveness reader still sees the record. Arm (B0) grants it only at one permission decision. It counts as stated under `GUARD_KIT_RECORD_TREE=required`. The launch corrective names it as a third choice beside the own tree and empty. delegation-kit's clause teaches all three, and evidence-kit's "names no tree" wording becomes "holds the whole clone". Refusing empty under `required` is declined, since empty is the explicit multi-tree statement (doctrine-kit/DOCTRINE.md, Policy-as-choice).

**Stage decisions, inside the ruled envelope:**

- *The token is the literal word `none`, the whole rest of the line.* Today the grammar reads `tree=none` as a relative value, which names no tree, so a reader that predates this change reads the new statement as the whole clone: the fail-closed side. No rooted path in either dialect spells `none`, so the word cannot shadow a tree.
- *The grammar's parse answers three values, not two.* `parse_tree_line` in `native/src/evidence.rs` answers a work tree, the none statement, or the whole clone for every other shape. The readers that take only the first line are untouched.
- *Arm (B0)'s withheld grant is already the tree's behaviour.* `recorded_launch` refuses a non-empty value `launch_tree` does not answer for, and `none` is not rooted (probed at authoring, `native/src/guard/rules/liveness.rs`). The delta states it in the arm's text and pins it with a unit test. **Grounds:** a none statement frees every tree on the writer's word alone, which no git answer can check, so the claim is the operator's to admit once.
- *The tail `rm` and the record's other statements are unchanged.* A none record is a producer record in every other respect: rule `wait_no_producer`, the turn-end hook, `check-producer-liveness` and rule `bounded_write`'s live-record clause read it as live.

## What changes

### (1) The record grammar reads the none statement {design-bearing} {user-facing: the `none` token and its meaning are the lead's ruling on the queue entry}

`evidence-kit/SPEC.md` §The producer-liveness lock, the paragraph after the treed example is replaced by (**Not yet applied**):

> The writer declares that the run reads and writes that tree and no state another tree can move: no branch by name, no stash, no second tree. A run that depends on more writes the line empty, `tree=`, the explicit whole-clone statement, or leaves it out, which says the same. A run that touches no tracked path, ref or stash in any work tree writes `tree=none`, the none statement. A guard that asks every launch to state its tree accepts all three (guard-kit/SPEC.md §Layout and configuration, `GUARD_KIT_RECORD_TREE`). `<path>` is the whole rest of the line, so it may hold a space. It is UTF-8, rooted in either path dialect, and names the tree's root or a directory in it. The line ends in a newline, and one carriage return before that newline is dropped. On a Windows host `/<letter>/…` is read as `<letter>:/…`, since a launcher under an MSYS shell spells its own directory so.

The **The line never makes a record malformed** paragraph's second sentence is replaced by (**Not yet applied**):

> A second line that is absent, empty, unterminated, relative other than the word `none`, or of any other shape holds the whole clone, and the record says what its first line says.

The same paragraph's later clause, "one that meets a half-written record reads it as naming no tree", reads "reads it as holding the whole clone" (**Not yet applied**), since "naming no tree" would now also say the none statement.

The paragraph naming the line's one reader is replaced by (**Not yet applied**):

> Its one reader is guard-kit rule `git_mutation_under_producer` (guard-kit/SPEC.md §The generic ruleset), which holds the named tree, nothing for the none statement, and the whole clone otherwise. Every other reader takes the first line alone, so a none record is as live to it as any other, and no kit writer writes the second.

In `native/src/evidence.rs`, `LockRead::Held`'s `tree` field becomes a three-valued type, a work tree, `None` statement or the whole clone, and `parse_tree_line` answers it, with unit cases for `tree=none`, `tree=none\r`, `tree=None` (whole clone: the word is case-sensitive) and `tree= none` (whole clone). `LiveRun` in `native/src/guard/host.rs` carries the same type, and `LiveRun::named` says the record touches no tree.

### (2) Rule `git_mutation_under_producer` holds nothing for a none record {design-bearing} {user-facing: a none record freeing every tree's mutations is the lead's ruling on the queue entry}

`guard-kit/SPEC.md` §The rule roster, rule `git_mutation_under_producer`, the lead paragraph's last sentence is replaced by (**Not yet applied**):

> A record whose second line names a work tree holds that tree alone (below), and one whose second line is the none statement, `tree=none`, holds nothing, its writer stating that the run touches no tracked path, ref or stash in any tree.

In `native/src/guard/rules/liveness.rs`, `git_mutation_under_producer` drops none records from the live set it judges, after `live_runs` and before its empty test, so a call meeting only none records passes asking git nothing. `live_runs`, `live_run_records` and `live_run_paths` keep them. A `git-mutation-under-producer.test.sh` case holds a live none record beside a `git commit`, which passes, and a whole-clone record beside the same commit, which blocks.

### (3) Exemption (1) under `required` takes the none statement {mechanical} {user-facing: the none statement counting as stated is the lead's ruling on the queue entry}

`guard-kit/SPEC.md` §The rule roster, rule `background_no_record`, the **Exemption (1)** bullet's value clause, "`<value>` rooted in either path dialect or empty", reads "rooted in either path dialect, empty, or the word `none`" (**Not yet applied**), and the PowerShell reading's treed value clause, "`tree=<value>` with `<value>` rooted or empty", reads "rooted, empty or `none`" (**Not yet applied**).

In `native/src/guard/rules/liveness.rs`, `tree_value_ok` admits `none`, read by `states_tree` and the PowerShell arm alike, with a unit case each for the bash and the PowerShell value.

### (4) Arm (B0) withholds its grant from the none statement {mechanical} {user-facing: one permission decision per none launch is the lead's ruling on the queue entry}

`guard-kit/SPEC.md` §The rule roster, rule `bounded_wait`'s clause (B0), the **tree statement** sub-bullet's value clause and the sentence on the empty value are replaced by (**Not yet applied**):

> `<path>` rooted in either path dialect, empty, or the word `none`. … An empty `<path>` is the whole-clone statement, which holds what an untreed record holds, so it is granted without asking git. The none statement is never granted: it frees every tree on its writer's word, which no git answer checks, so the launch falls through to one permission decision.

The elided sentence between them, "so a reader meeting a half-written record reads it as naming no tree, the fail-closed side", reads "reads it as holding the whole clone, the fail-closed side" (**Not yet applied**), for the same reason.

The tree already withholds it (stage decisions above). A unit test in `native/src/guard/rules/liveness.rs` pins `recorded_launch` answering no grant for a canonical launch whose tree statement is `none`, beside the same launch granted with an empty one.

### (5) The corrective names three statements {design-bearing} {user-facing: the corrective naming the none statement as a third choice is the lead's ruling on the queue entry}

`guard-kit/SPEC.md` §The rule roster, rule `background_no_record`, the corrective paragraph after the canonical spelling is replaced by (**Not yet applied**):

> The corrective fills `<work tree>` with the toplevel git answers for the payload's working directory and names the three statements. The tree statement is for a run that depends on that work tree alone and frees the clone's other trees. A run depending on more writes it empty, `echo "tree=" >> <scratch-dir>/<key>.run`, which holds the whole clone. A run that touches no tracked path, ref or stash in any tree writes `echo "tree=none" >> <scratch-dir>/<key>.run`, which holds nothing and costs one permission decision at launch. Under `GUARD_KIT_RECORD_TREE=required` it says that one of the three is owed. Where git answers no work tree, or the payload carries no rooted working directory, it names the spelling without the tree statement. Rule `wait_no_producer`'s exit that launches a recorded producer names the same spelling, filled in the same way.

The PowerShell reading's **The tree line** bullet says of the line what the bash corrective says, so it follows by reference and is unchanged.

In `native/src/guard/rules/liveness.rs`, `tree_note` names the three statements, the none one beside the empty one, and the owed sentence says "one of the three". Every caller of `tree_note` takes the new text with no change of its own. Where [guard-rule-tables](TASK-QUEUE.md#guard-rule-tables) lands in the same batch after this delta, as its reshape records, its note builder takes the three statements; where it does not, this delta's `tree_note` stands as written.

### (6) The clause and the delegation model teach the three statements {mechanical} {user-facing: delegation-kit's clause teaching all three is the lead's ruling on the queue entry}

`delegation-kit/templates/clauses.md`, the `producer-record` clause's record sentence is replaced by (**Not yet applied**):

> The record is one line `pid=<n> run=<key>`, then one line naming what the run touches: `tree=<root>` for the one work tree it depends on, `tree=` with nothing after it where it depends on more than one, or `tree=none` where it touches no tracked path, ref or stash in any tree.

`delegation-kit/templates/agent-execution.md`, the producer bullet's record clause takes the same three statements in its own words (**Not yet applied**). `--install-delegation` re-renders every installed block (delegation-kit/SPEC.md §install-delegation), the agent definitions under `.claude/agents/` among them, in the same commit.

`delegation-kit/SPEC.md` §The delegation model, the **A launcher writes the grammar's `tree=` line too** paragraph's last three sentences, the multi-tree run and the two after it, are replaced by (**Not yet applied**):

> A run that depends on more than one tree writes the line empty, which holds the whole clone, and a run that touches no tracked path, ref or stash in any tree writes `tree=none`, which holds nothing. So the clause teaches three forms, each of which guard-kit accepts under either value of `GUARD_KIT_RECORD_TREE`. guard-kit's correctives fill the launching tree in, and rule `bounded_wait`'s arm (B0) grants the tree and the empty forms and withholds its grant from the none one.

## Producers and consumers

- **The none statement** (new state of a record's second line). Producer: a launching session writing `echo "tree=none" >> <scratch-dir>/<key>.run`, taught by the clause (delta 6) and the corrective (delta 5); no config enables it, it is a spelling any session may write. Consumers, from `grep -rn "LockRead::Held" native/src` (outside `native/src/evidence.rs`): `guard/host.rs`' `live_runs`, whose `LiveRun.tree` rule `git_mutation_under_producer` reads (delta 2) and `LiveRun::named` prints (delta 1); `hook/stop_liveness.rs` reads the handoff alone, `gates/producer_liveness.rs` and `emit/run_validate.rs` the pid alone, so each sees a none record as live, unchanged. Outside the crate the record is read by no tracked program (inferred: the readers above are the crate's, and the kits ship no other parser).
- **Field `LockRead::Held.tree`, three-valued.** Reader: `live_runs` at the guard's read of the scratch homes, carried to `git_mutation_under_producer`'s filter and `LiveRun::named`.
- **Exemption (1)'s value class** (delta 3). Producer: a launch under `GUARD_KIT_RECORD_TREE=required`, which a consumer binds in its guard knob file. Consumer: `states_tree` and the PowerShell arm through `tree_value_ok`.
- **Arm (B0)'s withheld grant** (delta 4). Consumer: the harness's permission decision, which the fall-through hands the call to.
- **The corrective's text** (delta 5). Consumer: the session the block steers; rows of `guard-kit/guard-tests/cases.tsv` that match the corrective's text, which a build probe re-reads (`grep -n "whole-clone" guard-kit/guard-tests/*.tsv guard-kit/gate-tests/*.sh`).
- **Point 5, narrowing.** `git_mutation_under_producer`'s corpus narrows by the none records. Its red condition is unchanged for every record that is not a none statement, which the paired test case holds.

## Existing sections updated

- `evidence-kit/SPEC.md` §The producer-liveness lock — the treed paragraph, the malformed-line paragraph and the reader paragraph (delta 1).
- `guard-kit/SPEC.md` §The rule roster, rule `git_mutation_under_producer` — the lead paragraph's last sentence (delta 2).
- `guard-kit/SPEC.md` §The rule roster, rule `background_no_record` — exemption (1)'s value class and the PowerShell treed value (delta 3), the corrective paragraph (delta 5).
- `guard-kit/SPEC.md` §The rule roster, rule `bounded_wait`'s clause (B0) — the tree statement sub-bullet (delta 4).
- `guard-kit/SPEC.md` §Testing — the `git-mutation-under-producer.test.sh` none case and the unit cases (deltas 2, 3 and 4).
- `delegation-kit/templates/clauses.md` — the `producer-record` clause (delta 6).
- `delegation-kit/templates/agent-execution.md` — the producer bullet (delta 6).
- `delegation-kit/SPEC.md` §The delegation model — the launcher paragraph (delta 6).
- `.claude/agents/` — every definition carrying the `producer-record` block, re-rendered by `--install-delegation`, found by `git grep -l "delegation-kit:producer-record:begin"` (delta 6).
- `native/src/evidence.rs`, `native/src/guard/host.rs` and `native/src/guard/rules/liveness.rs` — the parse and its directive comment, the carried type, the filter, the value test and the note (deltas 1, 2, 3, 4 and 5).
- `guard-kit/gate-tests/guard-config-knobs.test.sh` — the `rt-owed` case asserts the owed sentence's "one of the two", which delta 5 words as "one of the three".
- `guard-kit/gate-tests/git-mutation-under-producer.test.sh` — the new cases, and the directive comment above the tree-statement case reworded off the retired phrase (deltas 1 and 2).
- `docs/evidence-kit/SPEC.md` — the generated SPEC mirror, regenerated by the command its freshness gate prints (all deltas).
- `docs/guard-kit/SPEC.md` — the generated SPEC mirror, regenerated the same way (all deltas).
- `docs/delegation-kit/SPEC.md` — the generated SPEC mirror, regenerated the same way (all deltas).
- `TASK-QUEUE.md` — the `record-tree-none` entry's body quotes the retired phrase, and leaves with the entry's Done move (delta 1). <!-- update-target-exempt: the entry is the request, removed by its own Done move, not edited -->
- `SPEC-record-tree-none.md` — this file quotes the retired phrase until its merge deletes it (delta 1). <!-- update-target-exempt: the amendment is deleted at merge -->

## Retired spellings

- `names no tree` — the grammar's wording for a second line that holds the whole clone, replaced by "holds the whole clone" wherever it describes a record (deltas 1 and 4).

## Definition of Done

- [ ] **Causal completeness** — every point of canon-kit/SPEC.md §The causal-completeness check holds for the none statement, the three-valued field, the exemption's value class, the withheld grant and the corrective.
- [ ] **Instruction surfaces: instruction only** — the clause and the agent-execution bullet carry the three statements and no grounds.
- [ ] **Merged with no information lost** — each passage re-phrased in place.
- [ ] **Behaviour pinned** — the parse's unit cases, the none and whole-clone `git commit` cases, the exemption's two value cases and arm (B0)'s withheld grant pass.
- [ ] **Clauses re-rendered** — `check-delegation-clauses` clean after `--install-delegation`.
- [ ] **Entry moved** — `record-tree-none` moved to Done in a stage before the drain stage.
- [ ] **Amendment deleted** — this file removed on merge (`ls SPEC-*.md`).
- [ ] **Removals propagated** — `check-amendment-retired-spelling` clean.
- [ ] **Gaps filed** — cross-component gaps found during the work filed through `--emit file-gap`.
