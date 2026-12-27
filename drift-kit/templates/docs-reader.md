Measure whether fresh readers get an answer from your docs (drift-kit/SPEC.md §The docs reader measure). Follow the steps by hand when you want to weigh a docs edit: run a first round before the pages change, and a second after the edit. This is no skill, stage or gate.

1. **Bind.** Write these seven slots at the head of your question file, so a second round finds the first one's:
   - **Pages:** the pages under test.
   - **Start pages:** the pages a reader is given first.
   - **Corpus:** the published pages to copy, and the scratch directory to copy them to.
   - **Question files:** this file, and the one that holds the held-back questions.
   - **Agent class:** the model class every reader and scorer rides. Take a cheaper class.
   - **Record:** the tracked file that takes the result lines.
   - **Round:** a short name for each round.
2. **Write the questions and the key before any run.** Take three questions for each page under test. Prefer "why does it refuse, and what is the way past". Leave out a question the tool's own help answers. Write each answer from what the tool does, and record the command that showed it or the code that says it. An answer taken from the docs is no key.
3. **Hold back one question in three, one for each page**, in a file of its own. Whoever edits the pages does not open it until the edited pages are committed. Where the open questions' count right improves by a real difference, by the rule below, and the held-back ones' median does not rise, the pages were fitted to the test, and that gain is no finding. A held-back median that is already full cannot rise: there it must not fall, whichever figure improved.
4. **Commit the questions, the key and these figures.** Change nothing in them once a run has started, with one exception: a rule the first round shows no second round could meet is changed before any page is, and the record says so and why. A key found wrong afterwards drops that question from both rounds, and the record says so.
5. **Try the path once.** Give one reader one throwaway question outside the set, over the corpus step 6 makes, and take its answer through steps 8 to 10. Fix the path, not the set. This reader counts toward no round.
6. **Make the corpus.** Copy the published pages into a scratch directory of their own, with their relative links whole, the specification pages they link to included. Check that neither question file is among them.
7. **Run five docs readers and five no-docs readers**, each a fresh read-only agent of the bound class. Where your harness has agent types, dispatch both as a type whose one tool is the file-read tool. Tell no reader of the other arm, of the measure or of an expected result. Run `n` starts the set at question `1 + 5(n - 1)` and wraps round.
   - Tell a docs reader: use the file-read tool alone, on files under the corpus directory alone, starting at the start pages and following links; stop opening pages after about 40,000 words.
   - Tell a no-docs reader: use no tool; answer from what you know.
   - Tell both: answer each question in at most 40 words on one line, `<key>: <answer> | sure` or `| unsure`, or `<key>: not found`.
   - Start a round, its scorers included, only while no producer's launch record is live in your project.
8. **Throw out a run that strayed.** Run `--emit reader-run` on the gate binary over each arm's transcripts, with the corpus directory for the docs arm and `-` for the other. Do not score a run with any stray. Replace it with a fresh one, at most two for each arm. An arm that needs a third voids the round: record nothing, and file what the readers strayed for.
9. **Score blind.** Put every answer under its question in shuffled order, with no arm, no run and no path in it. Have two fresh agents score each answer against the key, apart from each other. Where they differ, decide from the key before you unmask anything, and count the differences.
   - Score the first claim an answer commits to.
   - An answer that offers two claims and picks neither is wrong.
   - A right claim is right whether marked sure or unsure.
   - `not found`, and an answer that claims nothing, is no answer.
   - Where you compare two versions of the pages, put both versions' answers on one sheet, shuffled together. Scorers who see one version alone each settle on a standard of their own.
10. **Unmask, and write the record's lines** in the grammar drift-kit/SPEC.md §The docs reader measure gives. Keep the answers in gitignored scratch, never in the record, and a first round's docs answers there until a second round is scored.
11. **For a second round**, run five docs readers on the edited pages with the same set, class and prompt, and score them on one sheet with the first round's docs answers, by the same steps. Where those answers are gone, say in the record that the sheets were separate. Run no no-docs reader again; its arm keeps its first figures.

**What counts as a real difference.** For the whole set, between two sets of five runs, a figure differs only where every run of one lies beyond every run of the other. For a count of right or of confidently wrong answers the medians must also be two or more questions apart. Report everything else as *no finding*.

**How an edit is judged.** The figures are the count right, the count confidently wrong, and the words read for each right answer. An edit is *better* where one of them improves by a real difference and none gets worse by one. It is *worse* where one gets worse by a real difference, whatever else improved. Otherwise it is *no finding*, and the edit rests on its other grounds.

**One page.** A page's figure is the count right among its own questions, one figure for each run. Its spread is the highest less the lowest of its first round. A page is worse where its median falls by more than that spread: put it back to its old text.

**What a round may cost.** At most 14 readers and two scorers, run no wider than your project's own bound on agents at once. The no-docs readers open nothing, so a round reads at most about 280,000 words. A second round is at most seven readers and two scorers.
