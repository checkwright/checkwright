# SPEC amendment: refused rows asked beside a harmless statement

Amends **guard-kit/SPEC.md** §Testing, with the file rosters of §Layout and configuration, for queue entry `statement-ahead-variants`, so that the decision-table run fails when a change to the reader loses a refusal behind a harmless statement.

**Stage decisions:**

- **It runs on every decision-table run, under no knob.** Probed on the release binary, the family is about 17,500 asks and took 38 seconds at four workers, beside the lane's 44,855. The run grows by about 40 percent, and the pool is as wide as the host. The build measures the real figure. If it exceeds 45 seconds at four workers, it comes back to the lead.
- **Every `block` row of the bash and PowerShell tables is asked**, not a sample. The losses sit in rows of eleven rules, and a sample would have to guess which.
- **PowerShell is included.** Its 132 rows cost under ten seconds for the 28 forms probed, of which the family keeps four, and no probed form lost anything there beyond what the plain statement takes. It has no same-line form, since its splits have one reader.
- **The Monitor and session tables are left out.** Their 16 `block` rows are asked of the same bash reader.
- **Limits are row by row, in a table of their own.** A limit as wide as a rule, or a count per rule, hides a new loss where one fix closes many rows and opens a few. That is the shape of both regressions of the last iteration. Today 185 rows are lost behind a statement other than the plain one, a table of about 19 KB with the plain rows, and [regex-operand-comments](../TASK-QUEUE.md#regex-operand-comments) and [quoted-lines-dequoted-view](../TASK-QUEUE.md#quoted-lines-dequoted-view) take most of them out.
- **The plain statement is listed in the same table.** The 39 rows it takes the refusal off belong to rules that read a whole call.
- **Two pairs of statements land with `regex-operand-comments`, not here.** Behind `[[ x =~ (PR)#42 ]]` and then `a[1<<2]=5`, 831 of 923 rows are lost today, which would put nearly every row in the table for one build. That unit closes them, adds the pair, and adds the pair that holds a kept comment. Its entry names both.

## What changes

### (1) The family {design-bearing} {user-facing: lead decision, 2026-12-29}

guard-kit/SPEC.md §Testing gains, after **The heads** and its bullets (**Not yet applied**):

> **The statements put a harmless statement beside a refused row**, since a reader that loses its place in one loses the rows behind it. Every `block` row of the kit's four tables is asked again beside each and must still block, by any rule.
>
> - **On the line above a bash row:** `ahead-plain` is `true`, `ahead-text` a quoted text over two lines, `ahead-regex` `[[ x =~ (PR)#42 ]]`, `ahead-test` `[[ x =~ a|b ]]`, `ahead-math` `((1<<2))`, `ahead-index` `a[1<<2]=5`, `ahead-comment` `true # x <<E`, `ahead-heredoc` a closed heredoc, `ahead-herestring` `cat <<<a`, `ahead-background` `true &` and `ahead-case` a `case` on one line.
> - **On the row's own line, ahead of it:** the plain, regex, math, index, here-string and background statements, as `beside-`.
> - **Behind it:** `comment-after` ends a row that takes a `comment-behind` in ` # a) <<E`.
> - **On the line above a PowerShell row:** `ps-ahead-plain`, `ps-ahead-text`, `ps-ahead-herestring` and `ps-ahead-comment`.
> - **The plain statement is the frame.** A row whose refusal it takes off is held behind no other statement of its place, since the rule reads a whole call.
>
> **Its honest limits.** One statement is asked at a time, so a loss that needs two goes unseen. Only refused rows are asked, so a call refused wrongly behind a statement goes unseen too.

A statement the guard decides by itself would hold every row for the wrong reason. The runner asks each one alone first, and a decision on one is exit 3.

### (2) The rows a statement may hide {design-bearing} {user-facing: lead decision, 2026-12-29}

In the same section, after the paragraph on a missing or unreadable limits table (**Not yet applied**):

> **A row a statement hides is listed by itself**, in `guard-tests/statement-limits.tsv`: `<rule> <TAB> <transforms, comma-joined> <TAB> <the row past its verdict>`, a comment over each group giving its reason. A limit per rule would let a fix that closes many rows open a few unseen. The lane fails on a row lost and not listed, on a listed transform that hides nothing, and on a listed row no table holds. None admits a grant. The table is the arm's last positional, and its file and grammar faults exit as the other's do.

- A row lost and not listed prints in the lane's mismatch form, with the verdict it got and `[variant ahead-regex of rule rm_tracked]`.
- A closed row prints `statement-limits.tsv: '<row>' no longer needs ahead-regex — drop it from the line`, or `drop the line` where none is left. One no table holds prints as naming no row.
- The two directions are told apart in the output, so a reader sees which rows opened and which closed.
- A row named twice under one rule, and a transform outside the family, are parse faults.

### (3) The passages that make room {mechanical}

guard-kit/SPEC.md ends the iteration no longer than its 563,304 bytes. Deltas 1, 2 and 4 add about 1,950 bytes, and the replacements below take out about 2,310 once the clause on rule `bounded_wait` is counted back. That leaves near 360, and the three guard units after this one, with the two pairs, take about 200 of it. Each replacement says the same in fewer words. In §Testing (**Not yet applied**):

- **The variant lane**'s opening paragraph becomes:

  > **The variant lane** holds each row of the kit's four tables to the spellings its shell reads as the same command, and each bash row to the grant it must not keep under an added write. Each row that decides is held to its verdict beside a comment or a blank line, each bash row inside a group and behind a head, and each refused row beside a harmless statement. The lane runs on every run, after the kit's tables, under no knob, since it is no consumer calibration. It runs with `GUARD_KIT_GREP_BINARY_NOTE=off`, the note being no rule, and holds a row the note fires on to the verdict the walk alone gives it. A derived row is fed as its row is, its backgrounding flag and the three substitutions included. The lane derives one re-spelling per site and transform of each eligible row, and fails where the guard reads it more permissively than the row:

- The paragraph after its list, from **Any other class fails**, becomes:

  > Any other class fails, an `advise` its row does not carry among them, and no limit admits it. The relation is one-sided because a grant declines on a spelling it does not model, and on a quoted or escaped one it must (§The generic ruleset, the shared directions), at the cost of one permission decision. A steer that blocks a re-spelling of a sanctioned form costs one re-issue. A re-spelling equal to an authored row of the same table and flag is skipped, since that row decides it. A failing one prints in the kit lane's mismatch form, labelled with its transform and its row's section, and the summary line adds the lane's counts of derived and limit rows.

- **Every other row is asked serially** becomes:

  > - **Every other row is asked serially.** The kit's authored rows are few, and a consumer's own command may not tolerate a second copy of itself.

- **Its honest limits** of the derivers ends at:

  > **No relation reaches a decline**: a change that blocks or withholds a spelling it should pass moves a verdict in the direction every relation admits. Only an authored row or a second reading of the change meets it, and the kit prescribes no order for that reading, which is a consumer's stage order and its spend.

- **A limit is declared, and held from both sides** loses its last sentence, on the count `gate-tests/consumer-rules.test.sh` pins. Its bullet on width becomes:

  > - **Such a limit is as wide as a section**, the rule being the unit a contract is written in: an item says its words are read by value, or it does not. **Its honest limit:** a second row of that section may start failing the same transform unseen.

- **The member is an `Arm::Run`**, the whole paragraph, becomes:

  > **The member is an `Arm::Run` and an arm-table row.** Its contract is a four-valued exit: 0 clean, 1 one or more verdict mismatches, 2 a request it refuses, 3 a harness precondition it could not meet. The evidence-kit suite reads that verdict, which an `Arm::Emit` collapses. It is a table member because it needs where guard-kit is vendored, gate-sdk's `GATE_SDK_KIT_DIRS` (gate-sdk/SPEC.md §The non-gate arm, *the family is forced for any tool that needs configuration*). In a tree that does not vendor guard-kit the arm is unresolvable, as `--emit-scan-prompts` is: a refusal with a message at exit 2, not a defect. A guard-kit root among the kit roots is all it needs, and the refusal's help line names the two ways to one: the installer's `init --with-kit guard-kit`, or `GATE_SDK_KIT_DIRS` set to an extracted guard-kit root of the binary's own version.

- **The declared roster**, behind its bold sentence, becomes:

  > The arm reads the five consumer knobs itself, since those lanes spawn the consumer's command without the member. It **overrides** `GUARD_KIT_LOG` and `GUARD_KIT_UNREAD_LOG` with paths inside its own run scratch, so a synthetic run reaches neither a consumer's live friction log nor the revert signal (§The unread posture). The guard's other `GUARD_KIT_*` knobs are not declared because the spawned member resolves every one itself (§The shell guard). The arm exports the running binary's absolute path as `GATE_SDK_NATIVE_BIN` into each case, since the member reads that knob for its steer door and rule `git_c_root`'s arm (d), and the repo-relative default names nothing from inside the sandbox.

- **A sandboxed case reads its lane's own values alone** ends, from "So a consumer knob file", in:

  > So no consumer stage runs and no locator resolves the sandbox's git. The sandbox's own git calls drop the locators too. Only the consumer and tool lanes, and an in-tree verdict, keep the caller's environment.

- **The write-added transforms** ends, from "So the split's right half", in:

  > So a grant reading the bar as a pipe reads the row itself on its right. Each exclusion is a cell whose end is no word a redirect can follow.

- **The heads**' first bullet ends, from "Where one is not", in:

  > Where one is not, the lane asks the plain row beside another command, `X; true` or `true; X`, and holds the row where that is not refused either.

- **The heads**' last bullet becomes:

  > - **The PowerShell tables and the consumer lane take none.**

- **The places a command begins** changes from "The rules are not asked where" up to its last sentence, which stays:

  > The rules are not asked behind the name `coproc` gives, inside a word, and behind a `time` that is a program, where the answer is another question.

- **The consumer lane**'s bullet on its limits table drops the sentence that says why the knob is a path and no selector.

Outside §Testing (**Not yet applied**):

- In §The generic ruleset, the passage of rule `grant_path_slot` on a committed deny list becomes one paragraph:

  > **Why a guard rule and not a committed deny list.** A deny list matches per subcommand and outranks a hook's allow, which makes it the one harness-enforced layer. But a deny glob cannot express *a second operand outside the directory*, it inherits the fragility the harness's permission reference names for patterns that constrain arguments, and it is a permission-settings edit, which a consumer may reserve to its operator. The rule is derived from the settings it bounds, is testable in the decision table, and lands with the kit. A deny list stays available as a harness-enforced backstop an operator may add independently.

- There too, **The arms are cut from the friction log** opens, up to "chained to another statement", with:

  > **The arms are the shapes a friction log showed prompting**: a compounded append to a gitignored target, a lone write to a tracked one, and a write led by `cat`, `printf` or `echo` to a repo-relative target outside the scratch set, chained to another statement.

- In §The reader and its views, the paragraph **What a rule loses by the unsplit `&`** states a count that this lane now keeps. It becomes:

  > **What a rule loses by the unsplit `&` is asked, not assumed.** The variant lane puts each refused row behind `true &` and lists the rows lost (§Testing). Rule `bounded_wait`'s recorded launch is the one backgrounding none blocks, and a target behind its `;` is still read.

### (4) The file rosters {mechanical}

The layout list in guard-kit/SPEC.md gains one line after `variant-limits.tsv`: `guard-tests/statement-limits.tsv  # <rule> <TAB> <transforms> <TAB> <row>, the rows a harmless statement may hide`. guard-kit/README.md's comment on the arm adds "and each refused row beside a harmless statement".

### (5) The crate {mechanical}

- `native/src/emit/guard_variants.rs`: the table of statements and their derivation, beside the decorations and the heads. The eligibility for `comment-after` is the function `comment-behind` uses.
- `native/src/emit/run_guard_tests.rs`: positional 7, the reader of the new table, the relation and the two-sided check. The asks join the lane's pool and are judged in table order.
- `native/tests/dead_path_knobs.rs`: its list of the arm's table positionals gains the new one.
- A tree may hand the arm its own tables, as `guard-kit/gate-tests/consumer-rules.test.sh` does. That suite passes an empty statement table, since the kit's default would name rows its own tables do not hold, and it moves its pinned count.

### (6) Tests and declaration {mechanical}

- `guard-kit/gate-tests/consumer-rules.test.sh`, over tables of its own: a lost row not listed is exit 1 and named with its transform; the same row listed is exit 0; a listed transform that hides nothing, and a listed row in no table, are exit 1 and named; a transform outside the family and a row named twice are exit 3; a named table with no file is exit 2.
- Crate tests pin each statement and each place on a literal row, with the backgrounding flag, a PowerShell row, and a row `comment-after` leaves out.
- The first table is written from the lane's own output, each group under a comment naming the queue entry that closes it, or the reason the pair rightly differs.
- No decision table row changes, and no verdict moves.

The unreleased declaration records the family, the table and the time it adds to `--run-guard-tests`.

## Producers and consumers

- **The derived asks** — producer: the variant lane, off the kit's four tables. Consumer: the lane's own comparison.
- **`statement-limits.tsv`** — producer: the session that changes the reader, which drops a line it closes and may add one it can justify. Consumer: the lane, from both sides. An added line is a refusal given up, and it stands alone in the diff.
- **The plain frame** — producer: the lane's `ahead-plain`, `beside-plain` and `ps-ahead-plain` asks. Consumer: the same rows behind the other statements of that place.
- **The added obligation** binds each kit `block` row. A row that cannot hold behind a statement has a satisfying value, its line in the table.
- **An adopter's run** gains the asks and nothing else. The consumer and tool lanes derive none of the family.

## Existing sections updated

The roster was drawn from `git grep -n "variant-limits\|variant lane" -- ':!docs/posts'` and `git grep -n "run-guard-tests" -- ':!*.md'`.

- `guard-kit/SPEC.md` §Testing — the family, the table and the shortened passages (deltas 1, 2, 3).
- `guard-kit/SPEC.md` §The generic ruleset, and §The reader and its views for the paragraph on the unsplit `&` — three shortened passages (delta 3).
- `guard-kit/SPEC.md` §Layout and configuration and `guard-kit/README.md` — the file rosters (delta 4).
- `guard-kit/guard-tests/statement-limits.tsv` — new (delta 2).
- `native/src/emit/guard_variants.rs`, `native/src/emit/run_guard_tests.rs` — the derivation and the check (delta 5).
- `guard-kit/gate-tests/consumer-rules.test.sh` — the arm's own cases (delta 6).
- `native/tests/dead_path_knobs.rs` — its list of table positionals (delta 5).

`guard-kit/templates/guard-config.knobs`, `scripts/guard-config.knobs` and the two consumer tables name the consumer lane's limits alone, and do not change.

**Refused:** a rule-wide limit or a count, on the ground above; a separate slower run, since the lane is what a guard change is tested by; deriving from rows that fall through, whose refusal behind a statement is not a loss; and every pair of statements, which is hundreds of thousands of asks.

## Retired spellings

- `A limit is as wide as a section and no narrower` — the limits' bullet (delta 3).

## Definition of Done

- [ ] **Causal completeness.** The derived asks, the table and the frame each have the producer and consumer named above.
- [ ] **It catches the shape.** With one listed row removed the run fails and names it, and with one false row added it fails and names that.
- [ ] **Measured.** The run's time before and after is in the build's journal, at the worker count used.
- [ ] **No verdict moves.** The decision tables' authored rows are untouched.
- [ ] **Size.** guard-kit/SPEC.md is no longer than 563,050 bytes at this unit's landing, and no longer than 563,304 at the iteration's end.
- [ ] **Declared.** The unreleased declaration carries the family, in the building commit.
- [ ] **Merged with no information lost.** Every passage above lands in the section it names, and that section reads as one text.
- [ ] **Removals propagated.** No text still says that every limit is as wide as a section.
- [ ] **Gaps filed.** A gap found while building is filed, never noted in passing.
- [ ] **Amendment deleted.** This file is deleted in the merge commit.
- [ ] **Entry moved.** `statement-ahead-variants` is moved to Done in a stage before the drain stage.
