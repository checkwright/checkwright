# SPEC amendment: producer-lock-worktree-scope

<!-- reach-exempt: an amendment is found by its queue entry's [spec:] tag and deleted on merge -->

Amends `evidence-kit/SPEC.md`, `guard-kit/SPEC.md` and `delegation-kit/SPEC.md` for queue entry `producer-lock-worktree-scope`. One live run record in the main checkout's scratch dir holds a git mutation in every worktree of the clone, because the record names no tree.

**The carrier is a second line, and that removes the upgrade order.** The record's parser reads the file's first line alone, so a reader without this change takes the verdict it took before on a record that carries the line. Run over such a record, the binary before this change blocked repo-wide and `check-producer-liveness` named the live producer, for a file and in set mode. A launcher may therefore write the line before any binary is upgraded, and narrowing begins with the binary that reads it.

Refused:

- *A third same-line field.* The same binary let the commit through over such a record, since the guard skips a record it cannot parse, and `check-producer-liveness` exited 3. Every reader would have to be upgraded before the first launcher wrote the field, and an adopter who got the order wrong would lose the block without a word.
- *A sidecar file beside the record.* It needs its own cleanup and its own pairing rule, and a stale one would narrow a later run under the same key.
- *Reading the producer's working directory off its PID.* No portable read of another process's directory exists, and a run's directory does not say which tree it depends on.

## What changes

### (1) The record may carry a second line naming the one work tree the run depends on {design-bearing} {user-facing: the queue entry's direction, an optional field in evidence-kit's one record grammar naming the producer's worktree, written at launch}

`evidence-kit/SPEC.md` §The producer-liveness lock, the paragraph opening "**The record** is one line", opens instead (**Not yet applied**):

> **The record** opens with one line, `pid=<n> run=<key>[ handoff=<path>]`, fields in that fixed order, where `<key>` is the evidence-line key the run-key reader yields.

In the same paragraph, "Anything else does not parse:" becomes "Any other first line does not parse:", and the sentence "Every field has a named reader and nothing else is carried" becomes "Every field has a named reader". In the next paragraph, opening "**The grammar has a second writer class**", "in this same one-line form" becomes "in this same grammar". After the record paragraph the section gains (**Not yet applied**):

> **A second line, `tree=<path>`, may name the one work tree the run depends on.**
>
> ```
> pid=4242 run=ci-long
> tree=/work/repo-a
> ```
>
> The writer declares that the run reads and writes that tree and no state another tree can move: no branch by name, no stash, no second tree. A run that depends on more leaves the line out. `<path>` is the whole rest of the line, so it may hold a space. It is UTF-8, rooted in either path dialect, and names the tree's root or a directory in it. The line ends in a newline, and one carriage return before that newline is dropped. On a Windows host `/<letter>/…` is read as `<letter>:/…`, since a launcher under an MSYS shell spells its own directory so.
>
> **The line never makes a record malformed.** A second line that is absent, unterminated, relative or of any other shape names no tree, and the record says what its first line says. It is a line of its own for that reason: a reader that stops at the first line keeps its verdict, and one that meets a half-written record reads it as naming no tree. A field on the first line would make the record unparseable to every reader that does not know it, and a guard that skips an unparseable record would stop holding anything.
>
> Its one reader is guard-kit rule `git_mutation_under_producer` (guard-kit/SPEC.md §The generic ruleset). Every other reader takes the first line alone, and no kit writer writes the second.

`native/src/evidence.rs`: `LockRead::Held` gains `tree: Option<String>`, filled by `lock_read` from the bytes after the first newline. `parse_lock_line` is unchanged. The drive-letter reading is a pure function taking the host as a parameter, so both hosts' answers are unit cases on either.

### (2) The rule holds a mutation of the producer's own tree, and passes one it can show is in another {design-bearing} {user-facing: the queue entry's direction, the rule blocks only a mutation of the named tree, and a record without the field keeps the repo-wide block}

`guard-kit/SPEC.md` §The generic ruleset, rule `git_mutation_under_producer`: in the item's lead, the last sentence, opening "A record carrying the optional field", becomes (**Not yet applied**):

> A record carrying the `handoff=` field is the same live producer and blocks; the guard reads it through the crate's one parser, so a record no reader of the grammar can parse is the only one it skips. A record whose second line names a work tree holds that tree alone (below).

After the **act set** bullet the item gains (**Not yet applied**):

> - **A record naming its tree holds that tree, and the rest of the clone passes.** The record blocks a mutation unless git answers, for the directory the mutation acts in and for the record's `tree=` path, two different work trees of one repository: one common git dir, two git dirs. Git is asked only where a mutation meets a live record that names a tree. A call is judged mutation by mutation and record by record, and one held pair blocks it.
>   - **The directory a mutation acts in** is the payload's working directory, moved by each `-C` value in order. On a Windows host a `/<letter>/…` value is read as the record's is.
>   - **Where that directory cannot be read, the block stays.** It stays under any other global option that takes a value and under `--bare`; where a word of the call names a directory-changing command, by its value; where the call's text names a variable that locates a repository (`GIT_DIR` and its siblings) or sets git's configuration (`GIT_CONFIG…`); where the payload carries no rooted working directory; and where git answers no work tree for either path. A `~`-led `-C` value is not expanded, so it lands there. `git -C <tree> …`, spelled from the root, is the form the rule reads.
>   - **`clean` and `mv` also stay held from a tree that contains the producer's.** A linked worktree can sit inside another one, and a doubly forced `clean` deletes it there and an `mv` of its parent directory moves it. No other verb of the act set reaches into a nested worktree.
>   - **Every verb narrows, the ref-moving ones included.** Worktrees share one ref store, and git refuses to check out, reset or rebase a branch another worktree has checked out, and `rebase --update-refs` leaves such a branch where it is. So a commit, a cherry-pick or a rebase in one tree moves neither the `HEAD`, the index nor the files of another. What it can move is a ref the run reads by name, and the `tree=` line is its writer's statement that the run reads none (evidence-kit/SPEC.md §The producer-liveness lock).
>   - **Honest limits.** A call that forces the sharing git refuses, such as a checkout with `--ignore-other-worktrees`, can still move a branch the producer's tree is on. A declaration that is wrong passes a mutation the repo-wide block would have held. A submodule is a repository of its own, so a mutation there stays held.

The **over-reaches** bullet's last sentence becomes (**Not yet applied**):

> The corrective is cheap and names its exits: **wait for the producer on its own artifact, or delete the record if the producer is done**, which retracts a statement that has become false. For a run that depends on one work tree, its writer can add the `tree=` line, and the other trees are free.

`native/src/guard/rules/liveness.rs` and `native/src/guard/host.rs`: the record read keeps `tree`, and the rule filters the live records per mutation before it blocks. The global-option walk yields the `-C` values beside the option names. The identity read is `walk.rs`'s `git_dirs` with its toplevel, the read `main_working_tree_in` already makes, so a variable in the hook's own environment that locates a repository answers alike for both paths and keeps the block. The directory-changing roster is `PS_LOCATION` in `native/src/guard/rules/spelling.rs`, shared rather than copied. The block message names a held record's tree where it carries one, and states the third exit and the `git -C <tree>` form in one sentence. Rules `wait_no_producer` and `bounded_write` keep reading the whole live set.

`guard-kit/SPEC.md` §Testing, the paragraph opening "Rule `git_mutation_under_producer`'s firing arm takes the bespoke lane", gains after its sentence on the rule's test file (**Not yet applied**): "A record naming a tree makes two rows of it: the verbs pass from another work tree of the clone and block from the named one, the tree path spelled by working directory and by `git -C`, and every spelling of the cases below that keeps the block holds it."

Cases, in `guard-kit/gate-tests/git-mutation-under-producer.test.sh` over a clone with two linked worktrees, one nested in the main checkout:

- **pass:** `commit`, `cherry-pick` and `rebase` in the other tree, by working directory and by `git -C`; a tree path with a space; a subdirectory named as the tree.
- **block:** the same verbs in the named tree, by working directory, by `git -C` from another tree and by a relative `-C` chain; a record with no second line; a relative, unterminated or missing-path `tree=`; `--git-dir`, `--work-tree`, a leading `GIT_DIR=`, a `cd` in the call and a payload with no working directory; `clean` and `mv` in the outer tree over a nested producer; a second live record with no tree beside one that names another tree; a tree of an unrelated repository.

### (3) The other readers and their specs say what they do with the line {mechanical}

No verdict moves here. Each passage is **Not yet applied**.

`evidence-kit/SPEC.md` §check-producer-liveness, the paragraph opening "**Its subject is a record, not this lock.**", gains at its end: "A record's `tree=` line moves no verdict here: the question is whether the producer runs, and a stage entry ranges over the whole clone."

`evidence-kit/SPEC.md` §Producers and consumers, the **Producer-liveness lock** bullet, gains a sub-bullet after `handoff=`'s: "the optional `tree=` line at a git mutation in the clone, read by guard-kit rule `git_mutation_under_producer`. No kit writer writes it: its producer is whoever launches the run, a consumer's own launcher or a session."

`delegation-kit/SPEC.md` §The delegation model, the paragraph opening "**The record's grammar is evidence-kit's**": "In the one-line" becomes "With the first line in the", and the paragraph gains before its last sentence: "A launcher may add the grammar's `tree=` line, which narrows guard-kit rule `git_mutation_under_producer` to the named tree and no other reader; the template does not teach it, since a session's run seldom outlasts its own wait."

`delegation-kit/SPEC.md` §The turn-end liveness hook, the paragraph opening "**The shared scratch dir is the subject.**": "blocking index-writing `git` while any `*.run` record names a live PID" becomes "blocking index-writing `git` while any `*.run` record names a live PID, a record that names its work tree holding that tree alone". The records the templates teach name no tree, so the paragraph's argument about one record set stands.

`delegation-kit/SPEC.md` §The turn-end liveness hook, *Attribution was weighed and is not available*, the first paragraph, becomes:

> The payload's session id is shared by a dispatched agent and its dispatcher, and the record grammar carries no writer identity: `handoff=` names a file, and `tree=` names the work tree a run depends on. Adding one is a grammar change across evidence-kit and guard-kit for a narrowing the shared-scratch-dir paragraph argues against wanting. A tree is no substitute for it. It says what a mutation could harm, which is guard-kit's question, and not whose turn may end: two sessions share a tree, and one session's runs span several. So this hook reads the whole set, whatever trees its records name.

`delegation-kit/SPEC.md` §bin/wait-probe, the paragraph opening "**The `<key>.run` record's shape is a contract**": "since the instrument never writes the optional field" becomes "since the instrument writes neither the optional field nor the `tree=` line".

`guard-kit/SPEC.md` §The generic ruleset, rule `bounded_wait`'s arm (B): no text and no template byte changes. A launch that writes the `tree=` line in the same call is not the canonical one and takes the harness's own permission decision. `delegation-kit/templates/clauses.md` and the rendered agent definitions keep their bytes too, since a widened clause reds every installed copy.

`gate-sdk/templates/lexicon.list`, the rows `producer` and `launch record`: "which owes a one-line launch record" becomes "which owes a launch record", and "The one-line liveness record a launcher writes" becomes "The liveness record a launcher writes". The line a launcher is told to write stays one line, so the templates, agent definitions and launch clauses that say "one line `pid=<n> run=<key>`" are true as written.

`docs/hooks/subagent-stop-liveness.md`, **Launch records**: "each one line `pid=<n> run=<key>`" becomes "each opening with the line `pid=<n> run=<key>`", and "A record whose line does not parse" becomes "A record whose first line does not parse". `docs/domain-model.md`: "the one-line liveness record" becomes "the liveness record".

Cases: `evidence-kit/gate-tests/producer-lock.test.sh` reads a two-line record red while its pid lives and green once it is dead, as a file and in set mode, with a well-formed and a malformed second line. `scripts/gate-tests/subagent-stop-reader.test.sh` reads `handoff=` off a record that also carries the line.

## Producers and consumers

- **The `tree=` line, producer:** whatever launches the run. It needs no kit tool: `printf 'pid=%s run=%s\ntree=%s\n'` writes it, or an append of the one line to a record already written, and a reader between the two writes still holds the whole clone. No knob enables it.
- **Consumer:** rule `git_mutation_under_producer` at a before-tool-call git mutation (delta 2). It is the field's one named reader.
- **Other readers of the one parser**, from `git grep -nE "lock_read|live_runs|live_run_records|live_run_paths" -- native/src`, each unchanged on the first line: rules `wait_no_producer` and `bounded_write`, the turn-end hook, `--run-validate`'s claim and release, and `check-producer-liveness` with the stage-entry preflight behind it.
- **Narrowing, the red condition:** the rule fires on fewer calls, and only where the record names a tree. A corpus of records with no second line blocks exactly as before, which the existing cases of the rule's test hold unedited.
- **Release surface:** `.workflow/release-declarations.md` gains one `Behavior changes` bullet with delta 2. It gives the two-line example, says that no upgrade order is owed and that narrowing starts with the upgraded guard, and says when to leave the line out. Its probe reads whether a launcher's records carry a second line.

## Existing sections updated

The spec roster is from `git grep -nE "run=<key>|handoff=|producer-liveness lock|one-line liveness"` over the tracked tree outside `docs/posts`, read for each statement of the record's shape or the rule's reach.

- `evidence-kit/SPEC.md` §The producer-liveness lock, the record paragraph and the second-writer-class paragraph — delta 1; §check-producer-liveness and §Producers and consumers — delta 3.
- `guard-kit/SPEC.md` §The generic ruleset, rule `git_mutation_under_producer`, and §Testing, the rule's bespoke-lane paragraph — delta 2.
- `delegation-kit/SPEC.md` §The delegation model, §The turn-end liveness hook (both paragraphs) and §bin/wait-probe — delta 3.
- `gate-sdk/templates/lexicon.list` — delta 3.
- `native/src/evidence.rs` — the parser and its unit cases, delta 1.
- `native/src/guard/rules/liveness.rs`, `native/src/guard/rules/mod.rs`, `native/src/guard/rules/spelling.rs`, `native/src/guard/host.rs` and `native/src/walk.rs` — delta 2.
- `guard-kit/gate-tests/git-mutation-under-producer.test.sh` — delta 2.
- `evidence-kit/gate-tests/producer-lock.test.sh` and `scripts/gate-tests/subagent-stop-reader.test.sh` — delta 3.
- `docs/hooks/subagent-stop-liveness.md` and `docs/domain-model.md` — delta 3.
- `.workflow/release-declarations.md` — delta 2.
- `docs/evidence-kit/SPEC.md`, `docs/guard-kit/SPEC.md`, `docs/delegation-kit/SPEC.md` and `docs/llms-full.txt`, the generated mirrors — all deltas.

## Retired spellings

- None — the first line's grammar, the rule's name and every knob keep their spelling; the change adds one line to a record.

## Definition of Done

- [ ] **Causal completeness** — every point of SPEC §The causal-completeness check holds for each new state, event, interface and obligation.
- [ ] **Instruction surfaces: instruction only** — replacement text for a template, agent definition or shim carries no grounds; a delta places them (the Content-tiering / SSOT rule).
- [ ] **Merged with no information lost** — each addition re-phrases the canonical-spec text it refines rather than appending to it; the merged spec reads as one document a reader who never saw the amendment can use alone.
- [ ] **Amendment deleted** — this file removed on merge; none remain for the component (`ls SPEC-*.md`).
- [ ] **Removals propagated** — every name this change retired is declared in `## Retired spellings` above, and `check-amendment-retired-spelling` runs each declaration against the whole tracked tree, not against the specs alone.
- [ ] **Gaps filed** — cross-component gaps discovered during the work filed as debt tasks (a build-time causal gap is resolved that session, not deferred).
