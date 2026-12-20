# SPEC amendment — a guard mode that asks every recorded launch to state its tree

Amends `guard-kit/SPEC.md` §The rule roster, §Layout and configuration and §Testing, `evidence-kit/SPEC.md` §The producer-liveness lock, and `delegation-kit/SPEC.md` §The delegation model with its template and its `producer-record` clause, for queue entries `record-tree-required-mode` and `producer-record-clause-tree`, one amendment. A bash record with no `tree=` line holds the whole clone, so a long untreed run holds every sibling session's commit, and nothing steers a session off writing one: the clause teaches the untreed record and leaves the line to guard-kit's correctives, on the ground that a session's run seldom outlasts its own wait, and an attested three-hour run that held other sessions twice in one day refuted that ground (adopter ask, accepted reshaped by the lead).

**The ruled shape, kept.** Knob `GUARD_KIT_RECORD_TREE`, `optional` (the default, today's behaviour) or `required`. Under `required`, a bash recorded launch from inside a work tree with no tree statement is a `background_no_record` block whose corrective is the treed `record_spelling` with the root filled in. One explicit whole-clone statement stays lawful, and arm (B0) grants it. PowerShell stays optional unless `powershell-record-tree-line` ships its spelling first. The `producer-record` clause teaches the treed spelling.

**Stage decisions, inside the ruled envelope:**

- *The whole-clone token is an empty value, `tree=`.* The record grammar already reads a second line that is not rooted as naming no tree, the empty one included, and every in-tree reader parses it through one function whose unit test lists `tree=\n` among the lines naming none (`parse_tree_line` in `native/src/evidence.rs`). So the token changes no reader's verdict. No script, test or manifest in the tree parses the line outside the crate (`git grep -n 'tree=' -- '*.sh' '*.ps1' '*.py' '*.json' '*.tsv' '*.gate'` finds writers in fixtures and no reader), and a reader of another's following the grammar reads it the same way.
- *Arm (B0) grants the empty statement under both values.* It says what an untreed record says, and the untreed record is granted, so the grant adds no capability. It asks git nothing, having no tree to compare.
- *Under `required`, any rooted or empty tree statement satisfies the exemption.* Whether the rooted value is the session's own tree is arm (B0)'s question, which withholds its grant from a foreign one. The exemption asks only that the launch said something.
- *The clause teaches the empty statement as its "else", in place of the untreed record.* A clause installed in consumers on either value must teach a form both accept, and the untreed record is refused under `required`.
- *The correctives name the empty statement under both values*, in place of telling a multi-tree run to leave the line out. The verdict moves under `required` alone.
- *The PowerShell ordering is settled by stating both acts.* The lanes put `powershell-record-tree-line` ahead of this unit in the native lane, so the batch knows which act holds before delta 4 merges. That unit's treed value takes this amendment's value class, rooted or empty.
- *This repo stays on the default.* Binding `required` here is a calibration this unit does not take, so `.claude/commands/validate.md`'s untreed launch is untouched.

## What changes

### (1) The knob {design-bearing} {user-facing: the knob, its values and its default are the lead's ruling on the queue entry}

`guard-kit/SPEC.md` §Layout and configuration's knob list gains, after `GUARD_KIT_MONITOR` (**Not yet applied**):

> - `GUARD_KIT_RECORD_TREE` — what rule `background_no_record` asks of a recorded bash launch, `optional` or `required`, read as `GUARD_KIT_EXEC_OVERWRITE` is, default `optional`. Under `required` a recorded launch from inside a work tree states its tree (§The rule roster). It is a selector on `GUARD_KIT_WORKTREE_READS`' ground: whether an untreed record, which holds the whole clone, is lawful is a calibration, and `optional` keeps the shipped behaviour (doctrine-kit/DOCTRINE.md, Policy-as-choice).

`guard-kit/templates/guard-config.knobs` gains a commented example under a `# spec:` line naming the same section (**Not yet applied**). `native/src/knobs/guard_kit.rs` gains the row, scalar with default `optional` and the empty value taking the default, and the validator line refusing any value but `optional`, `required` or empty. `native/src/guard/host.rs`' knob list gains the name.

### (2) Exemption (1) under `required` {design-bearing} {user-facing: the verdict under `required` is the lead's ruling on the queue entry}

`guard-kit/SPEC.md` §The rule roster, rule `background_no_record`, the **Exemption (1)** bullet is replaced by (**Not yet applied**):

> - **Exemption (1), the call writes a record**, discharging the obligation inline. Under `GUARD_KIT_RECORD_TREE=required` it must also state its tree, wherever git answers a work tree for the payload's rooted working directory. That takes the tree statement arm (B0) reads, `echo "tree=<value>" >> <record path>` on the record's own path after the record's write, `<value>` rooted in either path dialect or empty. One reader of that statement serves both. A call without one is blocked. A value naming a tree other than the session's own passes here, and arm (B0) withholds its grant, so it costs one permission decision.
>   - **Under `required`, the honest limits.** A tree line spelled another way, such as a `printf` or a second line inside the record's own `echo`, is not read and blocks, and the corrective names the statement. A call carrying an expansion is declined by the rule whatever the value (§The generic ruleset, the expansion decline), so `required` reaches only what the rule reads. From outside a work tree, or with no rooted working directory in the payload, the value asks nothing.

The corrective paragraph after the canonical spelling is replaced by (**Not yet applied**):

> The corrective fills `<work tree>` with the toplevel git answers for the payload's working directory. It says the tree statement is for a run that depends on that work tree alone and frees the clone's other trees, and that a run depending on more writes it empty, `echo "tree=" >> <scratch-dir>/<key>.run`, the whole-clone statement. Under `GUARD_KIT_RECORD_TREE=required` it says that one of the two is owed. Where git answers no work tree, or the payload carries no rooted working directory, it names the spelling without the tree statement. Rule `wait_no_producer`'s exit that launches a recorded producer names the same spelling, filled in the same way.

The **No knob is minted** sentence of the rule's **Declines** paragraph is replaced by (**Not yet applied**):

> **No roster knob is minted**: a producer roster, *which backgrounded commands are worth a record*, is consumer vocabulary the provenance seam keeps out of a kit, and a consumer wanting a narrower population narrows the two knobs that already exist. `GUARD_KIT_RECORD_TREE` is no such roster: it selects what a record says, never which launches owe one.

In `native/src/guard/rules/liveness.rs`, `background_no_record` reads the knob after exemption (1)'s record test, and the one reader the delta names is a function factored out of `launch_tail`'s inline tree-statement parse, since exemption (1)'s own test is the bare `.run` redirect test and parses no statement; the factored reader finds the statement among a call's segments and `launch_tail` calls it on its tail. And `tree_note` names the empty statement under both values, and the mode's owed statement under `required`. `wait_no_producer` calls the same note.

### (3) Arm (B0) grants the whole-clone statement {design-bearing} {user-facing: the whole-clone statement's grant is the lead's ruling on the queue entry}

`guard-kit/SPEC.md` §The rule roster, rule `bounded_wait`'s clause (B0), the **tree statement** sub-bullet is replaced by (**Not yet applied**):

> - **The tree statement is `echo "tree=<path>" >> <dir>/<key>.run`** byte for byte, on the record's own path, `<path>` rooted in either path dialect or empty. It follows the record statement, so a reader meeting a half-written record reads it as naming no tree, the fail-closed side (evidence-kit/SPEC.md §The producer-liveness lock). An empty `<path>` is the whole-clone statement, which names no tree to every reader, so it is granted without asking git. A rooted one is granted only where git answers one work tree for `<path>` and for the payload's working directory, the same one by git dir and by toplevel. The two are compared by file identity, as rule `git_mutation_under_producer` compares them, and where git answers none for either, or two, the arm grants nothing. So the tree's root and any directory in it are granted, the identity being the work tree's and not the spelling's.

The sub-bullet's last sentence, on PowerShell, is kept as the tree holds it when this delta merges, since `powershell-record-tree-line` may rewrite it first.

In `native/src/guard/rules/liveness.rs`, `launch_tail` admits an empty tree value, which it now refuses on `j > s`. `recorded_launch` skips `launch_tree` for an empty value. `record_set_aside` needs no change: its replacement already spells an empty value as `echo tree= >> <path>`, which passes `literal_call` (no quote, escape, `$`, glob or `~`-led word), and a unit test pins it.

### (4) The PowerShell reading {design-bearing} {user-facing: PowerShell staying optional unless its tree line ships first is the lead's ruling on the queue entry}

Where `powershell-record-tree-line` lands in the same batch ahead of this delta and teaches a treed `Set-Content` value that the PowerShell exemption (1) reads, `guard-kit/SPEC.md` §The rule roster, rule `background_no_record`'s PowerShell **Exemption (1)** bullet gains, and the PowerShell corrective follows it (**Not yet applied**):

> Under `GUARD_KIT_RECORD_TREE=required`, from inside a work tree, the value also carries the tree line after the pid line, `tree=<value>` with `<value>` rooted or empty, and the corrective names the treed value with the root filled in.

Where that unit lands stating why the treed value is not taught, or does not land in the batch, the PowerShell reading's **The honest limit** bullet gains instead (**Not yet applied**):

> `GUARD_KIT_RECORD_TREE` does not reach this reading: the PowerShell record is taught without its tree line, so `required` asks the bash reading alone.

### (5) The grammar names the whole-clone statement {mechanical}

`evidence-kit/SPEC.md` §The producer-liveness lock, the sentence *A run that depends on more leaves the line out.* is replaced by (**Not yet applied**):

> A run that depends on more leaves the line out, or writes it empty, `tree=`, the explicit whole-clone statement, which a guard that asks every launch to state its tree accepts (guard-kit/SPEC.md §Layout and configuration, `GUARD_KIT_RECORD_TREE`).

The next paragraph's first two sentences, its bold lead and the sentence after it, are replaced by (**Not yet applied**):

> **The line never makes a record malformed.** A second line that is absent, empty, unterminated, relative or of any other shape names no tree, and the record says what its first line says.

### (6) The clause and the template teach the tree line {design-bearing} {user-facing: the clause teaching the treed spelling is the lead's ruling on the queue entry}

`delegation-kit/templates/clauses.md` §producer-record, its first sentence, is replaced by (**Not yet applied**):

> A shell child that writes anything a later reader must not race is a producer: launch it and write its liveness record in one call, in a file named `<key>.run` in `@GATE_SDK_TMP_DIR@/` in the main checkout, never in a temporary worktree or a system temp dir. The record is one line `pid=<n> run=<key>`, then one line `tree=<root>` naming the one work tree the run depends on, or `tree=` with nothing after it where it depends on more than one.

`delegation-kit/templates/agent-execution.md`, the **A producer … takes a liveness record at its launch** sub-bullet's first sentence, is replaced by (**Not yet applied**):

> - **A producer, a shell child that writes anything a later reader must not race, takes a liveness record at its launch**, in a file named `<key>.run` in the scratch dir the **Resume journal** bullet below names: one line `pid=<n> run=<key>`, then `tree=<root>` naming the one work tree the run depends on, or `tree=` empty where it depends on more than one.

The installed copies are re-rendered with `--install-delegation`, and the generated agent variant with `--emit agent-tiers --write`. The red fixture's `producer-record` block of `check-delegation-clauses` still differs from the new rendering, so its expectation is unchanged.

### (7) The delegation model's ground {design-bearing}

`delegation-kit/SPEC.md` §The delegation model, the sentence on the `tree=` line, is replaced by (**Not yet applied**):

> A launcher writes the grammar's `tree=` line too, which narrows guard-kit rule `git_mutation_under_producer` to the named tree and no other reader. The clause teaches it, since a run that outlives its session's attention is the case the line exists for: an untreed long run holds every sibling session's commit in the clone for as long as it runs, which an attested three-hour run did twice in one day. A run that depends on more than one tree writes the line empty, the whole-clone statement every reader reads as naming no tree, so the clause teaches one form guard-kit accepts under either value of `GUARD_KIT_RECORD_TREE`. guard-kit's correctives fill the launching tree in, and rule `bounded_wait`'s arm (B) grants both forms.

## Producers and consumers

- **Producers:** a launcher writing the tree statement, rooted or empty; the correctives that name it (`record_spelling` and `tree_note` in `native/src/guard/rules/liveness.rs`, called by rules `background_no_record` and `wait_no_producer`); the clause and the template that teach it; the knob's binding in a consumer's guard config.
- **Consumers:** the knob's one reader, rule `background_no_record`'s bash exemption (1), through the host's knob list; arm (B0)'s parse (`launch_tail`, `recorded_launch`, `record_set_aside`); the record's one tree reader, rule `git_mutation_under_producer`, unchanged, since an empty value already names no tree; every first-line reader of the record (`check-producer-liveness`, the stage-entry preflight, the turn-end hook, rule `wait_no_producer`'s clause (d)), unchanged; `check-delegation-clauses`, which reds every installed `producer-record` block until it is re-rendered.
- **Field readers:** the knob's two values and the empty one are read by the validator and by the rule, and by nothing else. The empty `tree=` value is read by `parse_tree_line` as naming no tree, unchanged, and by arm (B0) as the whole-clone statement.
- **Red conditions:** a bash recorded launch from inside a work tree with no rooted or empty tree statement, under `required`; a knob value outside the roster, at the validator.
- **Sibling units:** `powershell-record-tree-line` decides which act delta 4 takes. `producer-hold-cross-repo` edits `first_held` in the same file and no function this amendment touches, so the two merge in either order.
- **Release surface:** `.workflow/release-declarations.md` gains:
  - a Knob changes bullet led **`GUARD_KIT_RECORD_TREE`**, the new selector, with its values and its default;
  - a Behavior changes bullet led **`bounded_wait` grants the whole-clone statement**, `echo "tree=" >> <dir>/<key>.run`;
  - a Behavior changes bullet led **The `producer-record` clause teaches the tree line**;
  - an Upgrading bullet: a consumer vendoring delegation-kit re-runs `--install-delegation`, since `check-delegation-clauses` reds each installed `producer-record` block until then.
  - Probe: none.

## Existing sections updated

The roster is from `git grep -n 'tree=\|No knob is minted\|GUARD_KIT_MONITOR' -- guard-kit/SPEC.md evidence-kit/SPEC.md delegation-kit/SPEC.md delegation-kit/templates`, `git grep -ln 'liveness record in one call'`, and `grep -n 'fn launch_tail\|fn recorded_launch\|fn record_set_aside\|fn tree_note\|fn record_spelling' native/src/guard/rules/liveness.rs`.

- `guard-kit/SPEC.md` §Layout and configuration — delta 1.
- `guard-kit/templates/guard-config.knobs` — delta 1.
- `native/src/knobs/guard_kit.rs` and `native/src/guard/host.rs` — delta 1.
- `guard-kit/SPEC.md` §The rule roster, rule `background_no_record` — deltas 2 and 4.
- `guard-kit/SPEC.md` §The rule roster, rule `bounded_wait`'s clause (B0) — delta 3.
- `native/src/guard/rules/liveness.rs` — deltas 2 to 4, with unit tests: the empty statement parsed and granted, the required block and its corrective, the note under both values.
- `guard-kit/SPEC.md` §Testing, the `guard-config-knobs.test.sh` cases by knob, and that test — delta 2: a **`GUARD_KIT_RECORD_TREE`** bullet. Under `required`, an untreed recorded launch blocks with the corrective naming the scratch directory's root, while a treed one and an empty-statement one meet no block from the rule. Under `optional` the untreed launch meets none either. A refused value blocks with the validator's text.
- `guard-kit/guard-tests/cases.tsv` — delta 3: the empty-statement recorded launch of an allowlisted command granted under arm (B), beside the existing arm (B) rows.
- `evidence-kit/SPEC.md` §The producer-liveness lock — delta 5.
- `delegation-kit/templates/clauses.md` and `delegation-kit/templates/agent-execution.md` — delta 6.
- `.claude/agents/stage-session.md`, `consult-session.md`, `hotfix-session.md`, `audit-sweep.md`, `edit-sweep.md` and `stage-session-long-wait.md` — delta 6, re-rendered.
- `delegation-kit/SPEC.md` §The delegation model — delta 7.
- `.workflow/release-declarations.md` — deltas 1, 3 and 6.
- `docs/guard-kit/SPEC.md`, `docs/evidence-kit/SPEC.md`, `docs/delegation-kit/SPEC.md` and `docs/llms-full.txt` — deltas 1 to 7, regenerated.

## Retired spellings

- None — the untreed record stays lawful under `optional` and wherever no work tree answers, and the empty `tree=` value already parsed as naming no tree.

## Definition of Done

- [ ] Deltas 1 to 7 merged with no information lost, delta 4 in the act its sibling's landing selects.
- [ ] Unit tests, the guard test rows and the knob test cases above green.
- [ ] Battery, the guard-kit suite, the evidence-kit suite and the delegation-kit suite green.
- [ ] No SPEC carries a date, a version history or a queue slug.
- [ ] Markers gone, amendment deleted, both entries moved to Done before the drain stage.
