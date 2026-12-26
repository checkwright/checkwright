# SPEC amendment: whether a reader gets an answer from the docs

Amends **drift-kit/SPEC.md** with a new section, §The docs reader measure, for queue entry `docs-reader-measure`, so that a docs edit is judged by whether fresh readers answer more questions rightly, or read less for each right answer, and not by taste.

**Stage decisions:**

- **A template and one small arm, and no knob.** The method is a procedure a session runs with its own agents, so a template carries it, as `templates/economics.md` carries the cost narrative. Two readings cannot be left to a session: whether a reader strayed, and how many words it read. Both are counted off a transcript, and a rule counted by hand twice is two rules, so an arm counts them.
- **`--selection-probe` is not extended.** Its call runs in an empty directory with no docs, spawns a consumer's agent program and reads the answer for a name. What is taken from it is its shape: keyed questions, a dated record line, and nothing run until somebody asks.
- **This iteration's baseline is run by the build session's own read-only agents** (lead decision, 2026-12-26).
- **The figures below are fixed here, before any run:** 24 questions, five runs an arm, two scorers, the scoring rule, the difference rule and the bound on cost. A build session that finds one wrong stops and returns it to the lead. It never changes one after a run.
- **One reader answers the whole set in one run.** A reader for each question would cost 240 runs. The price is that a page read for one question helps the next, so each run starts the set at another place.
- **It is never a gate.** No battery, hook or stage runs it, and no suite reads its record.
- **What the held-back questions must do to share a gain is fixed here too:** their median rises at all. Eight questions are too few for the difference rule's margin of two, and a threshold left to be judged after the runs is not fixed before them.

## What changes

### (1) The new section {design-bearing} {user-facing: lead decision, 2026-12-26, the method on demand, the question set the consumer's}

drift-kit/SPEC.md gains, after §The agent-selection probe (**Not yet applied**):

> ## The docs reader measure
>
> Whether a document answers its reader is outside any gate's reach, since a page can be true, short and well linked and still leave the reader wrong. The measure asks fresh readers fixed questions and counts what they get right. It runs on demand, by a person or a session that wants to weigh a docs edit, and never in a battery, a hook or a stage.
>
> The method is the template [`templates/docs-reader.md`](templates/docs-reader.md). The kit ships the method, the arm and the record's grammar. The question set, its answers, the pages, the agent class and the record's file are the consumer's, and the template names each as a slot.
>
> **Two arms of readers.** A docs reader gets a copy of the published pages. A no-docs reader gets the questions alone. An answer the second gives unaided is not the docs' doing, so a figure is always read as the first arm's beside the second's. Both arms carry the same standing context, whatever the harness loads into an agent, so that context is no difference between them.
>
> **`--emit reader-run <corpus-dir | -> <transcript.jsonl | session8>...`** reads each named reader's transcript and prints, for each:
>
> ```
> <agent8> calls=<n> strayed=<n> pages=<n> words=<n>
>   read <words> <path>
>   stray <tool> <what>
> ```
>
> - **A call in bounds** is the harness's file-read tool on a file under `<corpus-dir>`, the two paths compared lexically once each is made absolute against the working directory and `..` is folded. With `-` no call is in bounds.
> - **A stray** is every other call, a search and a shell command among them, printed with its tool and the path, pattern or command it named, cut to one line. The child's own handback is neither, since it returns the answer. A tool the arm does not know is a stray, so a new tool fails closed.
> - **`words`** counts the words of what the reads returned, each line's own number left out. A page read twice counts twice, since the reader paid for it twice. A read that failed returns none.
> - **`pages`** counts distinct files read. The `read` rows give each file's words, relative to `<corpus-dir>`, in the order first read.
>
> It writes nothing and judges nothing. A stray is a reading and not a failure, so it exits 0 with one. It exits 2 on a missing operand, a malformed one or a `<corpus-dir>` that is no directory, and 3 on a transcript that is absent or cannot be read. A `session8` resolves as §The compaction census's does, that transcript alone.
>
> **The record** is one line for each run that counts, in the file the consumer names:
>
> ```
> <date> <round> <docs|none> <run> verdicts=<letters> words=<n> pages=<n> specs=<n>
> ```
>
> `verdicts` holds one letter for each question in the set's order: `r` right, `w` wrong and marked unsure, `x` wrong and marked sure, `n` no answer. `specs` counts the reads of a specification page. `<round>` is `[a-z0-9-]+` and names what was measured. Every other figure, the share right and the spread among them, is computed from these lines and never stored beside them. One line for each round names what bound it:
>
> ```
> <date> <round> set questions=<n> held=<n> class=<class> strayed=<n> disagreed=<n>
> ```
>
> **Honest limits.** A model reader stands in for a person, so the measure ranks two versions of a page and says little about how a person fares. The questions cover what their author thought to ask. Reading is counted in words returned, not in attention. The no-docs arm knows what the harness's standing context and the model's training told it, so in a repository whose standing context states the answers it understates what the docs give. The bounds test reads the transcript, so a fact a hook or the harness put into the reader's context is no call and is not seen.

### (2) The method {design-bearing} {user-facing: lead decision, 2026-12-26, runs, questions, scoring, straying, noise and cost fixed in advance}

`drift-kit/templates/docs-reader.md` is new. It holds the steps in this order, each as an instruction (**Not yet applied**):

> 1. **Bind.** Name the pages under test, the start pages a reader is given, the corpus, the question files, the agent class, the record file and the round. The question file's head holds them, so a second round finds the first one's.
> 2. **Write the questions and the key before any run.** Take three questions for each page under test. Prefer "why does it refuse, and what is the way past". Leave out a question the tool's own help answers. Write each answer from what the tool does, and record the command that showed it or the code that says it. An answer taken from the docs is no key.
> 3. **Hold back one question in three, one for each page**, in a file of its own. Whoever edits the pages does not open it until the edited pages are committed. Where the open questions' count right improves by a real difference, by the rule below, and the held-back ones' median does not rise, the pages were fitted to the test, and that gain is no finding.
> 4. **Commit the questions, the key and these figures.** Nothing in them changes once a run has started. A key found wrong afterwards drops that question from both rounds, and the record says so.
> 5. **Make the corpus.** Copy the published pages into a scratch directory of their own, with their relative links whole, the specification pages they link to included.
> 6. **Run five docs readers and five no-docs readers**, each a fresh read-only agent of the bound class. No reader is told of the other arm, of the measure or of an expected result. Run `n` starts the set at question `1 + 5(n - 1)` and wraps round.
>    - A docs reader is told: use the file-read tool alone, on files under the corpus directory alone, starting at the start pages and following links; stop opening pages after about 40,000 words.
>    - A no-docs reader is told: use no tool; answer from what you know.
>    - Both are told to answer each question in at most 40 words on one line, `<key>: <answer> | sure` or `| unsure`, or `<key>: not found`.
> 7. **Throw out a run that strayed.** Run `--emit reader-run` over each arm's transcripts, with the corpus directory for the docs arm and `-` for the other. A run with any stray is not scored. It is replaced by a fresh one, at most two for each arm. An arm that needs a third voids the round: record nothing, and file what the readers strayed for.
> 8. **Score blind.** Put every answer under its question in shuffled order, with no arm, no run and no path in it. Two fresh agents score each answer against the key, apart from each other. Where they differ, decide from the key before anything is unmasked, and count the differences.
>    - The first claim an answer commits to is the one scored.
>    - An answer that offers two claims and picks neither is wrong.
>    - A right claim is right whether marked sure or unsure.
>    - `not found`, and an answer that claims nothing, is no answer.
> 9. **Unmask, and write the record's lines.** Keep the answers in gitignored scratch, never in the record.
> 10. **For a second round**, run five docs readers on the edited pages with the same set, class and prompt, and score them by the same steps. The no-docs arm saw no page, so its first figures stand.
>
> **What counts as a real difference.** For the whole set, between two sets of five runs, a figure differs only where every run of one lies beyond every run of the other. For a count of right or of confidently wrong answers the medians must also be two or more questions apart. Everything else is noise and is reported as *no finding*. Five runs against five separate that far by chance about once in 126 rounds, for each figure.
>
> **How an edit is judged.** The figures are the count right, the count confidently wrong, and the words read for each right answer. An edit is *better* where one of them improves by a real difference and none gets worse by one. It is *worse* where one gets worse by a real difference, whatever else improved. Otherwise it is *no finding*, and the edit rests on its other grounds.
>
> **One page.** A page's figure is the count right among its own questions, one figure for each run. Its spread is the highest less the lowest of its first round. A page is worse where its median falls by more than that spread, and it goes back to its old text.
>
> **What a round may cost.** At most 14 readers and two scorers, run no wider than the project's own bound on agents at once. The no-docs readers open nothing, so a round reads at most about 280,000 words. A second round is at most seven readers and two scorers.

### (3) This repo's baseline {design-bearing}

The build session binds and runs round `baseline`, and commits it before `install-path-rewrite` starts:

- **Pages under test:** docs/index.md, docs/install.md, docs/requirements.md, docs/manual-install.md, docs/maintenance.md, docs/choosing.md, docs/binary-only.md and installer/README.md, so 24 questions, 16 of them open and eight held back.
- **Start pages:** docs/index.md and installer/README.md.
- **Corpus:** the tracked files under docs/ and installer/README.md, at their own paths, under `.tmp/docs-reader/`. The site is built from docs/, so the SPEC mirrors come with it.
- **Class:** `mechanical`, the cheaper class, since a stronger reader hides a page that is hard to use.
- **Files:** `scripts/docs-reader-questions.md` with the bindings at its head, `scripts/docs-reader-held.md`, and the record `.workflow/docs-reader-record.txt`. None lies under docs/, so no corpus carries the key.

A reader that runs isolated in a worktree is given the corpus by its absolute path in the main checkout. The key's commit precedes the first reader, and git shows it. So the unit lands in two commits (lead decision, 2026-12-26): first the arm, the template and the questions with their key, then the baseline with this file's merge. The baseline reads its pages as the first commit holds them.

**Inferred, cannot run before build:** a round of 24 questions tells a page that fails its readers from one that does not — the readers have not run, and the first round's spread is what shows it.

### (4) The crate {mechanical}

- `native/src/emit/reader_run.rs` is new: the arm, an `Arm::Emit` whose one knob is `DRIFT_KIT_SESSIONS_DIR`, for the `session8` lookup. It takes the tool, block and field names from `native/src/hook/binding.rs`, and the lookup from `native/src/sessions.rs`.
- `native/src/emit/mod.rs` gains its row, and `native/src/emit/feature_roster.rs` its line.

### (5) Tests and declaration {mechanical}

- Crate tests over a transcript built in the test: a read in the corpus; one outside it; one that climbs out by `..`; one of a sibling whose name opens with the corpus's; a search, a shell command and an unknown tool, each a stray; the handback, which is none; a failed read, with no words; a page read twice; a result given as a string and as an array; line numbers left out of the count; `-` with one read, a stray. A missing operand, a file for `<corpus-dir>` and an absent transcript exit 2, 2 and 3.
- `drift-kit/smoke/install.sh` runs the arm over a two-reader fixture, `smoke/reader-fixture/`, and asserts the whole printout for a clean reader and for one that strayed.
- `.workflow/release-declarations.md` records the arm, the template and that no knob is added.

## Producers and consumers

- **The arm's printout** — producer: `--emit reader-run`. Consumer: the session running the template, which throws a run out on `strayed` and copies `words` and `pages` to the record.
- **The record** — producer: that session, by hand, from the scored answers. Consumer: `install-path-rewrite`, which picks its pages from the first round and is judged by the second. No program parses it, so its grammar is the reader's.
- **The question files** — producer: the build session. Consumers: both rounds.
- **The transcript fields** — producer: the harness. Their readers, drawn from `git grep -ln 'TOOL_USE_BLOCK\|TOOL_RESULT_BLOCK' native/src`, take the names from the one binding table, and the new arm joins them.
- **Red condition.** None: the arm is a reading. Its fault exits are a missing directory and an unreadable transcript.
- **No corpus narrows.** Nothing existing reads less.

## Existing sections updated

The roster was drawn from `git grep -ln 'selection-probe\|templates/economics.md'` over the tree, posts aside.

- `drift-kit/SPEC.md` §The docs reader measure — new (delta 1).
- `drift-kit/SPEC.md` §Layout and configuration — the tree gains `templates/docs-reader.md` and `smoke/reader-fixture/`, and `DRIFT_KIT_SESSIONS_DIR` names the arm among its readers (deltas 2 and 5).
- `drift-kit/SPEC.md` §Testing — the smoke's reader case (delta 5).
- `drift-kit/README.md` — the arm and the template, one line each (deltas 1 and 2).
- `drift-kit/templates/docs-reader.md` — new (delta 2).
- `native/src/emit/reader_run.rs` — new (delta 4).
- `native/src/emit/mod.rs` — the arm's row (delta 4).
- `native/src/emit/feature_roster.rs` — the arm's line (delta 4).
- `drift-kit/smoke/install.sh` — the reader case (delta 5).
- `scripts/docs-reader-questions.md` — new, this repo's bindings, open questions and key (delta 3).
- `scripts/docs-reader-held.md` — new, the held-back questions and key (delta 3).
- `.workflow/docs-reader-record.txt` — new, the baseline's lines (delta 3).
- `.workflow/release-declarations.md` — the declaration (delta 5).
- `docs/drift-kit/SPEC.md` — regenerated from its source, as every generated page and roster is (all deltas).

**Refused:** a knob for the counts, since the template's text is the consumer's to change; a gate on the record; a word limit on a page, which no measurement supports; and a scorer that sees which arm wrote an answer.

## Retired spellings

- None — nothing existing is renamed or withdrawn.

## Definition of Done

- [ ] **Causal completeness.** The arm, the record and the question files each have the producer and the consumer named above.
- [ ] **Instruction surfaces: instruction only.** The template states steps and rules, with grounds only where a reader would otherwise undo the step.
- [ ] **Fixed before the runs.** The commit holding the questions and the key precedes the first reader's transcript, and no figure above moved after it.
- [ ] **The baseline is committed**, and the held-back questions are named to nobody who rewrites the pages.
- [ ] **Declared.** The declaration lands in the building commit.
- [ ] **Merged with no information lost.** Every passage above lands in the section it names, and that section reads as one text.
- [ ] **Behaviour pinned.** The crate tests and the smoke case hold.
- [ ] **Gaps filed.** A gap found while building is filed, never noted in passing.
- [ ] **Amendment deleted.** This file is deleted in the merge commit: `ls drift-kit/SPEC-*.md` lists it no longer.
- [ ] **Entry moved.** `docs-reader-measure` is moved to Done in a stage before the drain stage.
