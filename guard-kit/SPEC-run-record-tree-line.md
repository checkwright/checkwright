# SPEC amendment — the recorded launch may name its work tree

Amends `guard-kit/SPEC.md` §The rule roster and §The generic ruleset, and `delegation-kit/SPEC.md` §The delegation model, for queue entry `run-record-tree-line-template`. A launch record without a `tree=` line holds the whole clone, so a session beside a sibling work tree's producer meets a false git-mutation refusal. The treed record exists (evidence-kit/SPEC.md §The producer-liveness lock), but rule `bounded_wait`'s arm (B0) grants only the one-line template, so the treed spelling costs a permission prompt per launch, and no corrective teaches it (adopter ask, ruled accept-reshaped on the entry).

**The ruled shape, kept.** One guard-kit unit. Arm (B0) accepts one optional `echo "tree=<rooted path>" >> <dir>/<key>.run` statement naming the launch directory's own work tree, identity read through `work_tree_at`. The `background_no_record` and `wait_no_producer` correctives teach the treed spelling with the root filled in, and rule `git_mutation_under_producer`'s block names it. Deriving the tree automatically and requiring the line are declined.

**Stage decisions, inside the ruled envelope:**

- *The tree statement sits between the record statement and `wait`.* The record's first line is then written before its second, so a reader meeting a half-written record reads it as naming no tree, the fail-closed side (evidence-kit/SPEC.md §The producer-liveness lock).
- *Any path of the launch directory's work tree is granted, the root included.* The grammar admits the tree's root or a directory in it, and identity is the work tree's, not the spelling's.
- *The bash spelling alone.* Under PowerShell no guard grant applies and the record is one `Set-Content` value; whether exemption (1) reads a two-line value is unmeasured, so the PowerShell corrective is unchanged and the question is filed as a gap.

## What changes

### (1) Arm (B0) grants the treed record {design-bearing} {user-facing: a treed launch passes without a prompt, ruled accept-reshaped on the queue entry}

`guard-kit/SPEC.md` §The rule roster, rule `bounded_wait`'s clause (B0), is replaced by (**Not yet applied**):

> - **(B0) The shape.** The call is three to five statements, separated after the launch by `;` or a newline: a launch ending in a statement-ending `&`; the record statement; optionally the tree statement; `wait`; and optionally `rm -f` of that same record path. **The record statement is the template `echo "pid=$! run=<key>" > <dir>/<key>.run` byte for byte**, `<dir>` a `GUARD_KIT_SCRATCH_DIRS` member, `<key>` matching `[A-Za-z0-9._-]+` and the filename key equal to the `run=` key. **The tree statement is `echo "tree=<path>" >> <dir>/<key>.run`** byte for byte, on the record's own path, `<path>` rooted in either path dialect. It is granted only where git answers one work tree for `<path>` and for the payload's working directory, the same one by git dir and toplevel compared by file identity, as rule `git_mutation_under_producer` compares them; where git answers none for either, or two, the arm grants nothing. The record statement is the literal test's one exemption (§The generic ruleset): the engine sets it aside and holds the rest of the call to the test, so the launch, the tree statement, `wait` and `rm -f` are literal. The shape is read on the raw command and again on the `sq dq hd` skeleton, so the `&` is live and each `echo` argument is a real double-quoted span. The launch's own skeleton must equal the skeleton's launch, so no quote is open across the `&`.

Clause (B2)'s record-path tests take the tree statement's target as the record path it is (**Not yet applied**: no wording change, a test case).

### (2) The correctives teach the treed spelling {design-bearing} {user-facing: a treed launch passes without a prompt, ruled accept-reshaped on the queue entry}

`guard-kit/SPEC.md` §The rule roster, rule `background_no_record`'s canonical spelling, is replaced by (**Not yet applied**):

> `<command> [<redirects>] & echo "pid=$! run=<key>" > <scratch-dir>/<key>.run; echo "tree=<work tree>" >> <scratch-dir>/<key>.run; wait; rm -f <scratch-dir>/<key>.run`
>
> The corrective fills `<work tree>` with the toplevel git answers for the payload's working directory, and says the tree statement is for a run that depends on that work tree alone and frees the clone's other trees; where git answers no work tree, or the payload carries no rooted working directory, it names the spelling without the tree statement.

Rule `wait_no_producer`'s first exit names the same spelling, filled in the same way, since both rules call one spelling function (**Not yet applied**: the rule's corrective paragraph is unchanged in wording).

### (3) The mutation block names the spelling {mechanical} {user-facing: a treed launch passes without a prompt, ruled accept-reshaped on the queue entry}

`guard-kit/SPEC.md` §The generic ruleset, rule `git_mutation_under_producer`'s **The block over-reaches** bullet, its last sentence, is replaced by (**Not yet applied**):

> For a run that depends on one work tree, its writer adds the tree statement of rule `background_no_record`'s spelling to the launch, and the other trees are free; the refusal names that statement with the producer's tree filled in where the record names none.

### (4) The delegation model's sentence {mechanical}

`delegation-kit/SPEC.md` §The delegation model, the sentence on the `tree=` line, is replaced by (**Not yet applied**):

> A launcher may add the grammar's `tree=` line, which narrows guard-kit rule `git_mutation_under_producer` to the named tree and no other reader; guard-kit's correctives teach it with the launching tree filled in and rule `bounded_wait`'s arm (B) grants it, so the clause leaves it to them.

Where `clause-text-trim` has landed first, it has trimmed the generated clauses and moved their grounds into delegation-kit/SPEC.md, and this sentence is re-read against the moved grounds before it merges, the clause still not naming the line. Where it has not, the sentence merges as quoted.

## Producers and consumers

- **Producers:** a session or launcher writing the tree statement; the correctives that name it (`record_spelling` in `native/src/guard/rules/liveness.rs`, called by rules `background_no_record` and `wait_no_producer`) and the mutation block's text.
- **Consumers:** arm (B0)'s parse (`launch_tail` and `recorded_launch`) and the literal test's set-aside (`record_set_aside`), which sets aside the record statement alone; the record's one tree reader, rule `git_mutation_under_producer`, unchanged; every first-line reader of the record (evidence-kit's `check-producer-liveness`, the turn-end hook, rule `wait_no_producer`'s clause (d)), unchanged since the tree line is a second line.
- **Sibling unit:** `producer-record-misfiled-tree` reshapes which trees a record naming another repository's tree holds, in the record-naming-its-tree bullet of the same rule. This unit's B0 grants only the launch directory's own work tree, so its acts hold whichever lands first; the two land in one batch, and the block text of delta 3 is edited once, after that unit's semantics change.
- **Red on narrowing:** none. The arm only widens what it grants, and the correctives only add a statement.
- **Release surface:** `.workflow/release-declarations.md` gains a Behavior changes bullet led **`bounded_wait`**: the treed launch is granted and the correctives name it with the tree filled in. Probe: none.

## Existing sections updated

The roster is from `git grep -n 'pid=\$! run=<key>\|template does not teach' -- ':!docs/posts' ':!TASK-QUEUE.md'` and `grep -rn "record_spelling\|record_set_aside\|fn launch_tail" native/src/guard`.

- `guard-kit/SPEC.md` §The rule roster, rule `bounded_wait`'s arm (B) — delta 1.
- `guard-kit/SPEC.md` §The rule roster, rule `background_no_record` — delta 2.
- `guard-kit/SPEC.md` §The generic ruleset, rule `git_mutation_under_producer` — delta 3.
- `delegation-kit/SPEC.md` §The delegation model — delta 4.
- `native/src/guard/rules/liveness.rs` — deltas 1 to 3: `launch_tail`'s optional tree statement, `recorded_launch`'s work-tree identity through `work_tree_at`, `record_spelling`'s filled-in tree statement, and the mutation block's text; the rule's unit tests.
- `guard-kit/guard-tests/background-cases.tsv` and `cases.tsv`, read by `--run-guard-tests` — deltas 1 and 2: a treed launch from inside a work tree allowed; one naming another work tree, a relative path or a path outside any work tree falling through; the correctives' filled-in spelling. A case whose row cannot spell the sandbox's root is a unit test in `liveness.rs` instead (inferred: no row in either file names a `tree=` line today).
- `.workflow/release-declarations.md` — deltas 1 and 2.
- `docs/guard-kit/SPEC.md`, `docs/delegation-kit/SPEC.md` and `docs/llms-full.txt` — deltas 1 to 4, regenerated.

## Retired spellings

- None — the untreed spelling stays granted and taught where no work tree answers.

## Definition of Done

- [ ] Deltas 1 to 4 merged with no information lost.
- [ ] Unit tests and the guard test rows above green.
- [ ] Battery, the guard-kit suite and the delegation-kit suite green.
- [ ] No SPEC carries a date, a version history or this unit's slug.
- [ ] Markers gone, amendment deleted, the entry moved to Done before the drain stage.
