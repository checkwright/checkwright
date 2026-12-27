Measure whether fresh readers get an answer from your docs (drift-kit/SPEC.md §The docs reader measure). Follow the steps by hand to weigh a docs edit: one round before the pages change, one after. This is no skill, stage or gate.

**Choose a form.** *Whole-set*: each reader answers every question, which finds a page that is wrong or silent. *One-question*: each reader answers one, which shows how much is read to find an answer. A line that names a form holds for it alone.

1. **Bind.** Write these seven slots at the head of your question file, for the second round to find:
   - **Pages:** the pages under test.
   - **Start pages:** the pages a reader is given first. One-question: the front page alone.
   - **Corpus:** the published pages to copy, and the scratch directory for them.
   - **Question files:** this file, and the one that holds the held-back questions.
   - **Agent class:** the model class every reader and scorer rides. Take a cheaper class.
   - **Record:** the tracked file that takes the result lines.
   - **Round:** a short name for each round.
2. **Write the questions and the key before any run.** Write each answer from what the tool does, and record the command that showed it or the code that says it. An answer taken from the docs is no key. Try each key against every form the pages and the tool accept.
   - Whole-set: take three questions for each page under test. Prefer "why does it refuse, and what is the way past". Leave out a question the tool's own help answers.
   - One-question: take what a person using the tool has to do, before you search the pages for answers.
3. **Hold back one question in three** in a file of its own, one for each page in the whole-set form. Whoever edits the pages does not open it until the edited pages are committed.
4. **Commit the questions, the key and the rule for a gain** (below). Change nothing in them once a run has started. One exception: a rule the first round shows no second round could meet is changed before any page is. Whole-set: a key found wrong afterwards drops its question from both rounds. The record says either, and why.
5. **Try the path once.** Give one reader a throwaway question outside the set, and take its answer through steps 6 to 10. Fix the path, not the set. This reader counts toward no round.
6. **Make the corpus.** Copy the published pages, and the specification pages they link to, into a scratch directory of their own with relative links whole. Check that neither question file is among them.
7. **Run the readers**, each a fresh read-only agent of the bound class, its one tool the file-read tool where your harness has agent types. Start readers and scorers only while no producer's launch record is live in your project. Tell no reader of another, of the measure or of an expected result.
   - Whole-set: five docs readers and five no-docs readers. Run `n` starts the set at question `1 + 5(n - 1)` and wraps round.
   - One-question: two docs readers for each question, told to stop as soon as they can answer.
   - Tell a docs reader: use the file-read tool alone, on files under the corpus directory alone, starting at the start pages and following links; stop opening pages after about 40,000 words.
   - Tell a no-docs reader: use no tool; answer from what you know.
   - Tell each: answer in at most 40 words on one line, `<key>: <answer> | sure` or `| unsure`, or `<key>: not found`.
8. **Throw out a run that strayed.** Run `--emit reader-run` on the gate binary over the transcripts, with the corpus directory for docs readers and `-` for the others. Replace a run with any stray by a fresh one, unscored, at most two in each arm. A third voids the round: record nothing, and file what the readers strayed for.
9. **Score blind.** Put every answer under its question in shuffled order, with no arm, round, run or path in it. Two fresh agents score each against the key, apart from each other. Where they differ, decide from the key before you unmask anything, and count the differences.
   - Score the first claim an answer commits to. One that offers two and picks neither is wrong.
   - A right claim is right whether marked sure or unsure.
   - `not found`, and an answer that claims nothing, is no answer.
10. **Unmask, and write the record's lines** in the grammar drift-kit/SPEC.md §The docs reader measure gives. Keep the answers in gitignored scratch, never in the record, until a second round is scored.
11. **For a second round**, run the same docs readers on the edited pages with the same set, class and prompt, and score both rounds' answers on one shuffled sheet. Where the first ones are gone, record that the sheets were separate. Run no no-docs reader again.

**A gain, whole-set.** The figures are the count right, the count confidently wrong, and the words read for each right answer. One differs only where every run of one round lies beyond every run of the other, and a count's medians are also two or more questions apart. An edit is *better* where one improves so and none gets worse so, *worse* where any gets worse so, else *no finding*, resting on its other grounds. Where the open questions' count right improves, the held-back median must rise too, or the pages were fitted to the test and it is no finding. One already full must only not fall, whichever figure improved.

**One page, whole-set,** is worse where the median of its own questions falls by more than its first round's spread, highest less lowest. Put it back to its old text.

**A gain, one-question.** A right answer costs the words read, any other the reading limit. Before the first reader, fix the least median fall in cost and the least count of questions that must cost less. Right answers must be no fewer. Report the held-back questions' falls beside the rest.

**What a round may cost.** Whole-set: at most 14 readers and two scorers, about 280,000 words, and seven readers in a second round. One-question: two readers for each question and two scorers. Keep to your project's bound on agents at once.
