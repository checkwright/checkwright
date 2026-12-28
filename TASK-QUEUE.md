# TASK-QUEUE.md — Checkwright work queue

## Iteration: guard-reads-pass

  **Set record**

  **The unit set (2026-12-28, scope, from the lead's weighed candidates):** eight units. Debt promoted here: `xargs-bundle-read`, which leads, `guard-unread-spellings`, `group-redirect-reads`, `powershell-group-reads`, `record-relative-tree`, `lzma-dictionary-sizes` and `hook-panic-passes`. For spec to author and promote: `turn-end-foreign-tree`.

  **Rulings owed at spec:** `turn-end-foreign-tree` alone. `hook-panic-passes` needs none, since its entry cites the two sections that settle it.

  **Spec ruling made (2026-12-28, lead decision):** `turn-end-foreign-tree` takes a line in the dispatch that names the batch's worktree, read by the turn-end hook alone. Confinement and landing do not change. A record's tree decides and not when its run started, except in the main checkout, where the batch's own landing battery must still hold it. A session in its own worktree needs no line, and an absent or malformed one changes nothing.

  **No debt unit takes an amendment (2026-12-28, spec):** each of the seven makes a reader, a recognizer or a hook do what its owning section already asks, and adds no name to a governed surface. Their entries hold the cases, the limits and the sentences that change.

  **Build order (2026-12-28, scope):** three batches in two lanes, and the lanes share no source file or case table, and three sentences of one spec.

  - **Batch 1:** `xargs-bundle-read` and `guard-unread-spellings`, in rule `untrusted_bundle_read`'s module, the bash reader, `liveness.rs` and `scripts/guard-rules.sh`.
  - **Batch 2, after batch 1:** `group-redirect-reads`, `powershell-group-reads` and `record-relative-tree`, in the two readers, `liveness.rs`, `reach.rs` and rule `untrusted_bundle_read`'s module. Batches 1 and 2 both edit guard-kit/SPEC.md, the case tables and the bash reader, so they never run side by side.
  - **Batch 3, beside batch 1 or 2:** `turn-end-foreign-tree`, `hook-panic-passes` and `lzma-dictionary-sizes`, in `native/src/hook/`, `native/src/gzip.rs`, delegation-kit/SPEC.md, evidence-kit/SPEC.md, gate-sdk/SPEC.md and the dispatch and build templates. It shares two files with the guard batches' kit and neither with their work: the reader of a dispatch's declared line, `native/src/guard/confinement.rs`, which no other unit edits, and three sentences of guard-kit/SPEC.md, one in §The declared confinement root, one in §The generic ruleset's rule `git_mutation_under_producer` and one in §The fail-open postures, which its landings merge.

  The release declarations, this file, `.workflow/surface-ceiling.txt` and the generated projections cross the batches and are written at each landing.

  **Seam (2026-12-28, scope):** every unit is kit mechanism, but for `scripts/guard-rules.sh`, which is this repo's own rule file. The handler list stays the consumer's in `GUARD_KIT_UNTRUSTED_HANDLERS`: the clearer refusal names the shipped default and changes no list. No adopter's name enters tracked text.

  **Cut (2026-12-28, scope):** `binary-note-standing-run` and `build-tries-standing-test` are tests no user of the kits notices, share no file with the set and together cost most of a session. `stopped-battery-children` with `serial-suite-stop` is the next unit worth adding: half a session that changes how every run ends, on a surface this set does not touch. `interpreter-option-tables` needs a ruling and stops no miss known today. Every other deferred entry has no reporter, needs a design session of its own, or waits on the operator, an upstream or an adopter.

  **Composition (2026-12-28, scope):** bundled — the lead unit and the four guard entries share the shell guard's readers and case tables, `hook-panic-passes` the hook that runs them, `record-relative-tree` and `turn-end-foreign-tree` the launch record, and `lzma-dictionary-sizes` joins as an adopter's report for a tenth of a session; drain 8 against inflow 7.4; fixed 60.89 per-unit 9.61 floor break-even (7).

  **Supersession (2026-12-28, scope):** group-redirect-reads — reshaped by guard-unread-spellings, which changes where a redirect and a heredoc opener are read and goes first.

  **Push need (2026-12-28, inside the budget):** 1 against 1 — no unit's completion reads a remote run; the closing push. A release adds the tag's run and the pin-moving commit the binding allows.

---

## New Features

### turn-end-foreign-tree

[spec: delegation-kit/SPEC-turn-end-foreign-tree.md] [recurrence: 2026-12-28]

The turn-end liveness hook releases a record that names another work tree only for a session whose own working directory is a linked worktree. A batch dispatched in the main checkout that builds in a worktree gets no release, so a finished batch was held for over half an hour on its siblings' runs. The cause is the hook's read of the isolated tree (native/src/hook/stop_liveness.rs), which takes the firing's working directory alone, as delegation-kit/SPEC.md §The turn-end liveness hook states.

**Deliverable:** feature: a dispatch names the batch's worktree on a `turn-end-worktree:` line, which the turn-end hook alone reads. A session with a worktree of its own, declared there or its working directory, ends its turn past runs that name another linked worktree, whenever they started, and past runs that name the main checkout from before it began. Its own worktree's runs hold it, and so does a later run in the main checkout, its landing battery among them. With no usable line nothing changes. The amendment owns the design and its limits.

**Cost while deferred:** side-by-side batches wait on each other's runs at the handback, minutes to half an hour each. A quarter of a build session with a ruling, inferred. Filed 2026-12-27 at spec-copies-pass' close from its inbox bullet, not fixed at the drain: the release is a stated rule. Owner lookup: `turn-end liveness` in this file and the disposed-findings record: the 2026-12-24 record is an agent in its own worktree, released since 2026-12-25; owner that section.

## Technical Debt

### xargs-bundle-read

Rule `untrusted_bundle_read` lets `xargs` print a download. `xargs` puts the words of its input on the command line of the program it runs, and the rule judges that program alone, `echo` where none is named, which is a handler. So `xargs echo < <file>`, `xargs -a <file> echo`, `xargs -a <file>` and `xargs -a <file> ls` pass, and each puts the file's words in front of the session. Probed 2026-12-28 through `--hook shell-guard` under the shipped defaults in an empty repository: rule `ro_pipeline` grants each where the path is absolute, and nothing refuses it where the path opens with `~`. `cp <file> /dev/stdout` beside them is refused as a read, and guard-kit/SPEC.md's limits for the rule do not name this one.

`find` hands its own input to the program an action runs, and the rule judges that action's words alone: `find . -exec cat ';' < <file>` falls through while `cat < <file>` is refused. Probed 2026-12-28 with `--guard-verdict --sandbox`.

**Deliverable:** fix: an `xargs` whose input redirect or list file is a bundle file is a reader, whatever it runs, while one fed a listing of a bundle directory stays as it is. One rule covers every spelling: where `xargs cat` is refused for its redirect or its list file, `xargs` running any other program is refused in the same place, and the block names `xargs` as the reader. A reader that a `find` action runs is refused for a bundle file redirected into the `find`, as it is when run alone. **Verdicts moved:** `allow` or `fallthrough` to `block` for each form above and each refused below.

- **Refused, a case each:**
  - the redirect behind the program, ahead of `xargs`, on another descriptor, and beside an output redirect;
  - the list file as `-a <file>`, `-a<file>`, `-0a<file>`, `--arg-file=<file>` and a shortened `--arg=<file>`, alone and as the last of two;
  - each with no program named, with a second `xargs` as the program, behind `command`, `timeout`, `env` and `sudo`, in a group, in a loop's body, and by a relative path from a directory under a root;
  - a list file on an `xargs` that `find -exec` runs;
  - a reader that a `find` action runs, with the `find`'s input redirected from a bundle file: under each of `-exec`, `-execdir`, `-ok` and `-okdir` with either terminator, the redirect behind the `find` or ahead of it, the `find` alone, in a group or behind `timeout`, and `env` or `xargs` as what the action runs.
- **Passing as before, a case each:** a plain list in either form; a listing of a bundle directory through a pipe; a here-string or heredoc body that names a bundle path to a handler; an output redirect to such a path; one as the program's own operand or as the value of `-E`; a bundle list file that a later `-a` replaces; `echo xargs -a <file>`, where `xargs` is a word; `find . -exec cat ';' < README.md` and the same from `/dev/null`, ordinary files; and `find . -exec ls ';' < <file>`, a handler under the action.
- **Rows and sentences that change:** the decision table's rows where a bundle redirect or list file feeds a handler, or a `find` that runs one or runs nothing, now block. So do guard-kit/SPEC.md's sentence that no other word of xargs' own is judged for a handler, and the sentences of its testing section that pin those rows. The ground is that a handler prints the words it cannot use, as `rm` and `ls` name a missing file. The section's account of the `find` actions, which judges each action's words alone, gains the segment's input redirect.
- **The refusal's wording**, in both shells: where the program judged a reader is on the shipped default of `GUARD_KIT_UNTRUSTED_HANDLERS` and missing from the project's own list, the block states those two facts. It does not say to add the program, since a project may leave one out on purpose. It says neither where `xargs` is the reader, nor under an empty list, which has its own sentence.

**Cost while deferred:** a session reads untrusted words with no prompt, the one act the rule exists to stop, by an ordinary spelling. A third of a build session, and a tenth more for the `find` form, inferred. Filed 2026-12-28 at macos-binary-pass' close, not fixed there: a change that moves a guard verdict lands in a build. Owner lookup: `xargs` in this file and the disposed-findings record, none on this; owner guard-kit/SPEC.md §The generic ruleset.

### guard-unread-spellings

The bash reader misses these spellings, each probed with `--guard-verdict` on 2026-12-28 with `rm README.md`, `echo x > README.md` or the like in it:

- **A command word:** `time find . -exec grep x '{}' +`, `coproc rm README.md`, and a case arm, `case a in a) rm README.md;; esac`.
- **A redirect of a tracked file:** ahead of the command (`> README.md echo x`, `2>/dev/null echo x > README.md`) and beside a here-string (`echo x > README.md <<<y`).
- **A shift read as a heredoc**, which hides the lines below it: `a[1<<n]=5` right behind `]] then` or `]] do`, behind `time --`, and behind a keyword that follows a `coproc` name.
- **A heredoc read wrong:** `(\` and a new line, then `(1<<n))`; `cat <\`, a new line and `<E`, where the body holds an opener; an unquoted body whose last line is `E\` and an empty line; and `<<E` in a comment behind `$[1]`.

Spec's probes of the same day found more of the first group, each a command bash runs: behind `time --` and `time !`, behind `]] then`, `]] do` and `for ((…)) do` with no separator, and past an assignment to an element or an array (`A[1]=2 rm README.md`, `A=(x y) rm README.md`).

The first two groups and the heredocs are older than v0.113.0. The shifts came with its reader. Two costs stand beside them. `names` in native/src/guard/bash.rs reads the name again ahead of every `[`, so `:;`, N letters and N brackets take a time that grows with N squared, 2.2 s at 4,000. This repo's `scripts/guard-rules.sh` grows the same way, 5.4 s for 2,000 case arms. And `assigns` stands twice, in that file and in native/src/guard/rules/liveness.rs, and the two differ on `a[1]b=2`.

**Deliverable:** fix: each spelling is read as bash reads it. The bash reader holds one answer to where a command begins, and the heredoc scan and the command read both take it from there, so no spelling gets a patch of its own. A name is read once per word, the script's word loop once per call, and one `assigns` serves both files. The two limits guard-kit/SPEC.md §The reader and its views states then go. **Verdicts moved:** `fallthrough` to `block` for each form above.

- **Where a command begins**, each place with a case for a refused delete, for a refused redirect and for a shift ahead of a refused line:
  - behind `time` with `-p`, `--`, both or a `!`;
  - behind `coproc`, and behind a keyword that follows its name;
  - behind a `case` arm's pattern, with and without its opening parenthesis, an alternation and a quoted pattern among them, on one line and on several;
  - behind a `then` or `do` that follows `]]` or `))` with no separator;
  - past leading assignments, an element's and an array's among them, and past redirects ahead of the command.
- **Where none begins, a passing case each:** a `case` word and pattern, a `for` and a `select` name and list, an array's list, a `[[ … ]]` test, an argument that spells a keyword, a quoted mention, the name in `coproc N rm README.md`, which runs `N`, and `a[1]b=2`, which is a command's name.
- **A redirect belongs to its command** wherever it stands among its words, a here-string beside it or not, and a `>` inside a here-string's quoted word is none.
- **Held to bash:** the crate's test that nests groups at random and compares the reading with what bash runs takes these places too. Its commands are harmless markers.
- **Nothing is granted that was not before.** A group behind `coproc` stays unjudged, as that section states and a table row pins.
- **Time grows with a call's length and no faster**, held by a crate test for each shape that did not on 2026-12-28, at 4,000 repeats: a long name ahead of brackets 4.0 s, `env` 4.0 s, `<<E` 1.9 s, `coproc` 1.9 s, closing parentheses behind a run of blanks 1.5 s, and digits ahead of redirects 1.1 s. Other shapes took under a second. `env` is read in rule `untrusted_bundle_read`'s module, the same batch.

**Cost while deferred:** a refused delete or write passes in a spelling few sessions write, and a hook past the harness's timeout judges nothing, inferred. One build session, inferred, with the places and shapes spec's probes added. Filed 2026-12-28 at macos-binary-pass' close from three inbox bullets, not fixed at the drain: they move verdicts. Owner lookup: `heredoc`, `coproc`, `redirect` in this file and the disposed-findings record: [group-redirect-reads](#group-redirect-reads) is a redirect behind a group; owner that section.

### group-redirect-reads

Three redirect spellings are judged on no command, probed with `--guard-verdict` on 2026-12-27. A redirect behind a group of several commands goes to the last one alone, so `(echo x; make) > README.md` falls through and `(make; echo x) > README.md` blocks. Behind a group whose last command takes a heredoc, the redirect stands below the body and is not read. With no group, `touch <main root>>/dev/null` from a linked worktree falls through, since rule `worktree_confinement` compares the path with the redirect glued to it. guard-kit/SPEC.md §The reader and its views states the first two as limits.

**Deliverable:** fix: a group's redirect is read against each command in it, moved to the opener line where a heredoc stands between, and the confinement rule reads its path without the redirect. A case per spelling. **Verdicts moved:** `fallthrough` to `block` for each form above.

- **Passing as before, a case each:** a group's redirect to a scratch dir or `/dev/null`, `(make; echo x) > .tmp/log` among them, which the new reading must not refuse as a compounded emitter write, though `make; echo x > .tmp/log` is refused as one.
- **Sentences that change:** guard-kit/SPEC.md §The reader and its views' account of what covers a whole group giving two readings, for a redirect, and the two redirect limits under its *Honest limits*.

**Cost while deferred:** a refused write or read passes in these spellings. A third of a build session, inferred. Filed 2026-12-28 at docs-measured-use-pass' close from its inbox bullet, not fixed at the drain: it moves verdicts. Owner lookup: `redirect` in this file and the disposed-findings record, none on this; owner that section.

### powershell-group-reads

The PowerShell reader reads no command inside a group. `(git stash)`, `(Remove-Item README.md)`, `& { Remove-Item README.md }` and `if (git stash) { ls }` fall through, and each command blocks alone. So does a command that stands alone in the braces of an ordinary `if`, `try` or `ForEach-Object`, such as `if (Test-Path README.md) { Remove-Item README.md }`, probed 2026-12-28, though behind a `;` in the same braces it blocks. The bash reader has an ungrouped reading.

**Deliverable:** fix: the PowerShell reader gives the same ungrouped reading, with a case per spelling. **Verdicts moved:** `fallthrough` to `block` for each form above.

- **Passing as before, a case each:** a hashtable literal, a script block assigned and not run, and a quoted mention of a grouped command.
- **A rule that takes no part in the ungrouped reading**, because it reads a group itself, reads a PowerShell one too, or the section states the limit.
- **Sentences that change:** guard-kit/SPEC.md §The reader and its views' statement that the PowerShell reader gives no reading, and its PowerShell limit on a command inside a script block, a subexpression or a parenthesized pipeline, which narrows to what stays unread.

**Cost while deferred:** a refused command passes in a group on PowerShell. A third of a build session, inferred. Filed 2026-12-28 at docs-measured-use-pass' close from its inbox bullet, not fixed at the drain: it moves verdicts. Owner lookup: `PowerShell` in this file and the disposed-findings record: [powershell-untrusted-reach](#powershell-untrusted-reach) is one rule's reach; owner guard-kit/SPEC.md §The reader and its views.

### record-relative-tree

A launch record with a relative `tree=` holds the whole clone, and two ways to write one are not refused. Rule `bounded_wait` judges the value in the bash call that starts the child alone. A PowerShell launch passes unless `GUARD_KIT_RECORD_TREE` is `required`, and a later call that appends the line to the record passes in any shell.

**Deliverable:** fix: PowerShell refuses the value at every setting, and a write of such a line to a record is judged wherever it stands. A case per value. **Verdicts moved:** `fallthrough` to `block` for a PowerShell launch with a relative value, and for `echo "tree=wt/a" >> .tmp/a.run` on its own.

- **A write of a record under PowerShell** is a `Set-Content`, an `Add-Content` or a redirect, alone or after a launch, a case each.
- **Sentences that change:** guard-kit/SPEC.md §The generic ruleset's *A tree value no reader takes is refused*, which takes the launching call alone and reads the value under PowerShell only where a tree is required, and the testing section's passing case of a call that launches nothing.

**Cost while deferred:** work in other work trees waits on a record that names none of them. A quarter of a build session, inferred. Filed 2026-12-27 at spec-copies-pass' close from two inbox bullets, not fixed at the drain: each moves a verdict. Owner lookup: `tree=`, `relative` in this file and the disposed-findings record, none live, the landed `unread-launch-tree-value` having taken the launch call alone; owner guard-kit/SPEC.md §The generic ruleset.

### lzma-dictionary-sizes

The outbound scan recognizes a raw `.lzma` file by its 13-byte header, and only for a dictionary size of 2^n or 2^n + 2^(n-1). A header with another whole number of MiB, such as 5, 7 or 10, is read as plain bytes, though a decoder accepts it. That some encoders write such headers is inferred. A file written with other lc, lp or pb options opens with another properties byte (`5e`, `6c` and `03` seen) and is read as plain bytes too. delegation-kit/SPEC.md §A caller-given workspace states the limit. Two more headers pass, reported by an adopter on 2026-12-28, and the SPEC names neither: a dictionary size of zero, and a declared size of 256 GiB or more, such as 2^40. These 41 bytes decode to a planted private address and pass with a 5 MiB dictionary: `5d00005000ffffffffffffffff00371bc8b0533e25a8d68a1202e206fdcb83f7ec28e3bffff3544000`. With bytes 1 to 4 zero they decode and pass too; with `00004000`, 4 MiB, they are refused.

**Deliverable:** debt: the recognizer in native/src/gzip.rs widens in two parts, with rows for 5 and 10 MiB, for zero, for 2^40 and for each byte seen. The SPEC's sentence and a declaration go with it.

- **Properties byte `5d`:** a dictionary of any whole number of MiB or of zero, and any declared size. Counted at scope on 2026-12-28 over two sets of ordinary files, about 106,000 and 147,000: no false hit.
- **Any other valid byte:** a dictionary of a whole number of MiB, above zero and at most 1.5 GiB, where byte 13 is zero, as the first byte of an LZMA stream is, whatever size it declares. About 6 false hits in the larger set. A dictionary of zero stays unread here, since it hits hundreds of ordinary files. A trial decode does not remove the false hits, so none is added.

A header cut short stays unread: it does not decode. What is recognized today stays so.

**The limits the SPEC states, as limits:**

- Still read as plain bytes: behind `5d`, a dictionary that is neither zero, a whole number of MiB, 2^32 - 1, nor a 2^n or 2^n + 2^(n-1) of 4 KiB or more; behind another valid byte, one that is zero, not a whole number of MiB, or above 1.5 GiB.
- The rule refuses on a header alone, so it can refuse an ordinary file. The counts above are what two sets of files showed, not a bound, and the caller's way past one is the section's own: send another form of the file or leave it out.

**Cost while deferred:** a term inside such a file reaches the vendor unread, and an adopter keeps a second scan of its own, about 820 lines, for this difference alone. A tenth of a build session, inferred. Filed 2026-12-26 at bounded-wait-pass' close from the review of its debt fixes. Owner lookup: `lzma` in this file and the disposed-findings record, none open; owner delegation-kit/SPEC.md §A caller-given workspace.

### hook-panic-passes

A panic in a shell-guard hook lets its call through with no rule applied. The hook ends with exit 101, which the harness takes for an error that blocks nothing, and the session sees one hook error notice at most. No hook catches a panic, read from the source on 2026-12-28. The one trigger known, a `sed` operand that opens with a non-ASCII character, is fixed in v0.113.0.

**Deliverable:** fix: the hook arm's one entry catches a panic in any member, and that member takes its own degraded path and names the panic. The specs already settle the answer: a malfunction leaves the call to the harness and says so (guard-kit/SPEC.md §The fail-open postures), and a payload no member can read never brings a panic, nor a block the member would not otherwise have issued (gate-sdk/SPEC.md §The harness-integration arm). So the shell guard advises, and the one member whose degraded path denies still denies. Spec confirmed both sections decide it, and that the decline every member already shares carries the notice, so no name is added.

- **What a session sees.** On a tool call, exit 0 and one context line that names the member, says it panicked and with what message, and says the call was allowed. On any other event the same line reaches the operator as the harness's notice, and the event goes on. `wakeup-guard` blocks as it does on a payload it cannot read, and says so.
- **Every way in takes the catch:** the plain call, one outside a repository, one with a named knob file, and the child an observed or bound run starts.
- **`GUARD_KIT_UNREAD_POSTURE` does not reach it.** That posture is for a rule that declines on a construct, and a panic is a malfunction.

gate-sdk/SPEC.md's section states it, and the sentence of guard-kit/SPEC.md §The fail-open postures that names the shell guard's instances of the loud posture gains the panic. It states two limits: an abort, such as a stack overflow, is not caught, and a member that had printed its answer before it panicked has printed two. A crate test already puts a character of several bytes at each place of every case row and finds no panic, so this unit adds none of that and a case for the catch itself. **Verdict moved:** an error with no verdict becomes `advise`, or the member's own `block`.

**Cost while deferred:** the next panic turns the guard off for the calls that meet it. A fifth of a build session, inferred. Filed 2026-12-28 at macos-binary-pass' close from its inbox bullet, not fixed at the drain: it moves a verdict. Owner lookup: `panic` in this file and the disposed-findings record, none; owner gate-sdk/SPEC.md §The harness-integration arm.

## Deferred

### consumer-ranked-guard-digest

[cost: event/low] [surface: guard-kit]

`--emit guard-primer` prints the kit's own ranking of the most-hit refusals, the same rows in every tree. In adopter sessions a guard rule set too long to act on was learned only from refusals. Split from `context-load-checks`' deliverable (f) at context-reach-pass' scope (lead decision, 2026-12-21); the carrier half shipped with the parent.

**Deliverable:** feature, design-pending: a digest ranked from the consumer's own refusal record, generated and freshness-gated, beside the kit ranking.

**Cost while deferred:** a session meets the guard rules its tree refuses most only at the refusal, paid at the first hit after each session start or compaction. Half to one build session with a spec ruling, inferred. Filed 2026-12-21 at scope, split from its parent. Owner lookup: `guard-primer` in this file and the disposed-findings record, the parent alone; owner guard-kit/SPEC.md §guard-primer.

### domain-term-qualify

[cost: event/low] [surface: docs] [not-icebox-eligible: 2026-12-21 debt the domain model page owes, drained as per-kit build batches, so age is no signal]

Existing prose uses scope, stage, track, lane, grant and queue bare where the domain model page, docs/domain-model.md, has them qualified. The scope survey of 2026-12-13 (survey record) counted, over 781 tracked markdown files, bare stage 4125, queue 2733, scope 1149, grant 601, lane 129 and track 37 hits, most of them compounds or mechanism names that stay.

**Deliverable:** debt: qualify each bare use carrying the delivery-tool sense, "scope stage", "iteration stage", "roadmap track", "test lane", "operator grant", "queue file", across SPECs, templates and docs pages, batched per kit; identifiers, skill names, stamp grammar and knobs stay. The `.claude/` directory is already qualified and out of this sweep. A judged sweep: which sense a hit carries is not decidable from its text, so no gate holds it.

**Cost while deferred:** a reader arriving from a delivery tool's vocabulary meets the bare words in the other sense. Several build sessions of judged reading, inferred from the counts. Filed 2026-12-13 at scope, split off the domain model page's unit when its sweep measured wide. Owner lookup: `qualif`, `scope stage` in this file, none; owner docs/domain-model.md.

**Detached from its landed slice (2026-12-14, lead triage ruling, option a):** this body no longer cites that slice, so the roadmap-lag arm reads no row for it, and its per-kit batches land as build batches of this one entry, never as queue splits; it stays untagged debt.

**Batches:** site-kit swept 2026-12-21 at designation-homes-pass, no edit owed: none of its 21 hits carries the delivery sense. Track is git's, scope is CSS's, a token's or plain English, and the render fixture's queue header is a compound. Next by raw count that day was context-kit, at 113, taken as a second batch the same iteration (lead decision, 2026-12-21): site-kit owed no edit. context-kit swept the same day: the bare iteration-stage uses its SPEC and close-brevity template carried are qualified, the first in each list item or paragraph, a later one there reading back to it. Its grants are permission entries, its tracks git's or a verb, and its compounds stay: close-stage, stage cursor, stage session, queue index.

### benchmark-ab-experiment

[roadmap: later/adoption] [cost: once/low] [surface: drift-kit] [roadmap-summary: A controlled experiment measuring drift with and without governance.]

a controlled A/B trial.

**Cost while deferred:** zero — the self-referential drift-trajectory route already carries the claim this rung would upgrade, and the measurement half it consumes ships independently; what is foregone is an externally-comparable number the project does not currently claim. The controlled differential experiment: same model, same dependent-task series, two arms (ungoverned loop vs Checkwright-governed), drift *accumulation across the series* as the metric — a governance layer's effect, not a model leaderboard number. Metric axis: Drift-Bench's "satisfiable drift". Substrate/vocab primaries: seqBench (arXiv 2509.16866), Drift-Bench (arXiv 2602.02455 — real title "Diagnosing Cooperative Breakdowns in LLM Agents under Input Faults via Multi-Turn Interaction"; the "Decomposing Reasoning Into Failure Types" expansion is confabulated, do not repeat it), Lost-in-Conversation / FlowBench as prior art. Surfaced 2026-07-08 inside adoption-track; split out 2026-07-09 — the self-referential route (drift-trajectory) ships first and this rung upgrades the claim only if demand attests it. The experiment's measurement half — per-stage, per-model, price-weighted token burn off harness transcripts — is the stage-economics meter (drift-kit/SPEC.md §The stage-economics meter); this rung consumes it rather than rebuilding it. Nearer use of that tool: verifying the split-lead posture's savings (lifecycle-kit/templates/lead.md §Economics). Surfaced 2026-07-15 by the per-stage budget analysis that motivated that posture.

### hosted-attestation-service

[roadmap: later/commercial] [cost: event/low] [surface: evidence-kit] [roadmap-summary: Gate runs verified by a neutral party no committing agent can touch.]

hosted attestation. The team/paid rung: gates verified server-side by a party the committing agents cannot touch — hosted gate runs as a neutral attestation, cross-repo drift dashboards, maintained rulesets. A service, not code: cloning the kits does not clone the neutrality or the ops. No longer demand-gated: the operator direction, 2026-10-25, lead-relayed (not a ruling), advances the track. Its tree-side first unit, the gate-run Statement, landed at machine-verdict-contract-pass (evidence-kit/SPEC.md §The gate-run predicate); the service half, outside this tree, stays the operator's. Hosting and sequencing decisions are in the operator's local brief, and its prerequisite mechanism has landed (lifecycle-kit/SPEC.md §Multi-operator semantics). Its single-repo statistics half split off as `iteration-statistics-view`, landed at site-health-statistics-pass (operator direction, 2026-10-17, on consult advice, lead-relayed, not a ruling); the cross-repo dashboards stay here. Surfaced 2026-07-07.

**Cost while deferred:** zero — this is a service rather than tree mechanism, so nothing rots; the residue is that gate runs stay self-attested, which binds only when a party the committing agents cannot touch is asked to trust them.

### design-partner-preview

[roadmap: now/adoption] [cost: event/low] [surface: drift-kit] [roadmap-summary: A small observed preview measuring first green, first useful red and retention on real installs.]

a narrow external preview before any broad announcement: a preview cohort whose composition is set in the operator's private brief, the first install observed live and the rest arriving through the observation record, instrumented for time-to-first-green, first useful red, false-positive dispositions, and 7/30-day retention per kit. It is the first rung on this queue whose deliverable is **evidence from outside this tree** rather than a tree change.

**The TREE HALF landed in `external-install-evidence`** — drift-kit/SPEC.md §The install-observation record and §The install-evidence projection, the `--emit file-install` capture arm, and `docs/install-evidence.md` behind `check-install-evidence-fresh`. What is kept here is the expensive half: operator hours and a calendar window of thirty days or more, running beside later iterations and never inside a stage session. What re-promotes this entry is an observed install, not another tree change.

**Sequencing is the load-bearing part.** The preview runs *before* [benchmark-ab-experiment](#benchmark-ab-experiment), so pilot findings shape that experiment's task classes and metrics rather than being retrofitted to them; per-gate true/false-positive history and profile retention are preview deliverables, not pre-launch builds. The launch direction behind it stays in the private brief; this entry is the queue-visible rung.

**Expected FIRST FINDING, not a precondition** (facts restated to the current floor, operator direction, 2026-10-11, lead-relayed, not a ruling): today's quick start is a one-line install under POSIX sh or PowerShell; bash is owed only by a runnable fence or a registered shell gate; native Windows needs Git for Windows for `git` (docs/requirements.md). So the merged channel gives the installer no delta: those host-floor facts are the observation's output, not its input.

**Refused, grounds carried forward:** parking behind `native-windows-bash-floor` (landed 2026-09-18) or the git-only-floor discharge (the trigger is what the preview measures); the icebox (the highest cost-while-deferred in the intake).

**Operator direction, 2026-09-27, on consult advice:** the cohort is one observed install, then the installers the catalogs and the plugin marketplace send; the ledger's `catalog-then-plugin` ruling discharged 2026-09-29. The catalog submission it ordered after that install went first, 2026-12-04, on the operator's later go-ahead; the rest re-promotes on the first observed install.

**Readiness holds discharged:** v0.26.0's repaired front door and `front-door-container-rehearsal` at preview-readiness.

**Operator-seat installs count toward the observed install (operator direction, 2026-10-25, lead-relayed, not a ruling, revising 2026-09-29's that they gate nothing):** an agent session in one operator project on `prose` and one in a second on the full technical profile, each from a lead-drafted cold prompt, then friends on their own machines. `op-01` and `op-02`, both `prose`, were filed 2026-10-25; `op-02` stopped at init's commit, fixed at install-commit-hooks-pass.

**Installer-only adoption (operator direction, 2026-12-01, lead-relayed, not a ruling):** the observed install is the adopter projects', made through the installer, not a stranger's. Both were asked to switch and to report the install, proof, red and checkin fields, through the lead.

**Comparison arm (operator direction, 2026-10-17, lead-relayed, not a ruling):** where the metrics allow, beside a custom-CI baseline and one named same-seat entrant, on mistakes caught, setup effort, interruptions and retention.

**Cost while deferred — still the highest of its intake, and now the more exposed half.** Every claim that would be strongest with external evidence still rests on internal dogfooding, and the channel that would carry it is built and reading zero: the published page states an honest `0` on every pass while the volume of unattested governed surface keeps growing. Deferring it also defers [benchmark-ab-experiment](#benchmark-ab-experiment) (sequencing, above). Surfaced 2026-08-02 at close.

### external-gate-quality-evidence

[cost: event/low] [surface: drift-kit]

durable, published evidence of **gate quality as experienced outside this tree**: per-gate true/false-positive history, the disposition of each red a non-author hit, and whether a red changed behaviour or was worked around. The direct answer to the standing threat that a false positive converts the enforcement advantage into bypass and distrust — every blocking gate raises the stakes of a wrong red.

**Why it is not just a report.** The tree already publishes evidence projections, so the mechanism exists; what does not exist is a *population* to measure. A red in this repo is authored and dispositioned by the same party, which cannot distinguish a gate that is right from a gate whose author agrees with it.

**The record's FIELDS landed in `external-install-evidence`**, settling the open design question the deferred form carried: the collection surface is a new capture stream — the observation record's `red` line, with its closed `<verdict>`, `<disposition>` and `<behaviour>` sets — rather than a field on a disposition this tree already records, the disposition being measured being the *adopter's*. What is kept here is the evidence itself, which accrues only once observations exist; `docs/install-evidence.md` publishes zero reds today, and a population is what re-promotes this entry.

**The bundle with [design-partner-preview](#design-partner-preview) was not convenience.** This entry's own carry sentence rules the history unrecoverable — it cannot be retroactively collected, and starts accruing only once someone decides to record it — so a protocol landing without the gate-quality fields designed into it would have sent the first installs' reds somewhere this baseline can never read. There was one chance to fix the record's fields and it is spent.

**Cost while deferred — moderate, asymmetric, and no longer unrecoverable.** The gate-quality claim still rests on fixture pairs and a green battery, which prove a gate does what its author specified and say nothing about whether that was the right thing to specify. The irreversible half is discharged: the record exists, so the history starts accruing at the first observation rather than never. What remains is that the first externally-hit false positive is argued from anecdote until a population exists. Surfaced 2026-08-02 at close, in the same intake pass, as the last of the growth half.

### record-stamp-encoding-compression

[cost: event/low] [surface: queue-kit] [recurrence: 2026-09-03] [not-icebox-eligible: 2026-09-22 operator direction, 2026-09-01; evicting it would drop a standing direction]

buy discrimination in the queue's record stamps by RE-ENCODING them rather than by adding text, the deferred pool's per-entry budget being what makes added text the wrong trade.

**Operator direction, 2026-09-01, and it picked a route none of the three escalated options offered.** The escalation asked how to disambiguate two same-day recurrences and proposed, among others, an iteration slug beside the date. That was REFUSED: adding a field spends the budget the format is trying to protect. The worked example given is `YYYY-MM-DD` → a dashless `YYMMDDHHMM` — **the same ten columns, now carrying hour and minute** — which discriminates same-day instances outright and needs no slug. Array notation for multiple stamps is named as a further step, and the direction is stated to generalize to other task-record components rather than to `recurrence:` alone.

**The envelope is one knob now.** queue-kit-unwrap moved the entry cap to code points (`QUEUE_KIT_ENTRY_CAP`) and deregistered `check-queue-wrap` here, so a shorter stamp frees budget but no columns; same-day discrimination is untouched. Weighed at that close and kept: dropping it would revise that direction on no new facts.

**The column axis was witnessed three times before the wrap limit left.** 2026-09-01: `/spec` blocked — `native-gate-port-remaining-corpus`'s lead line could not hold two `spec:` refs under 100 columns. 2026-09-03: the wall forced minting a second host, `drift-kit-bin-port-residue`, for an encoding reason. 2026-09-04: four cuts wanted four refs against a base that held one; four per-cut entries taken instead.

**The gain is the ENCODING, not the list:** the recurrence field is already an array (queue-kit/SPEC.md §The tag algebra), and the duplicate axis exempts tag lines (§check-queue-hygiene), so only same-day discrimination is left to buy.

**The costs, probed rather than listed, because a reader meeting this cold should price it.** Date stamps span `recurrence:` and `ruled:` declarations, filed-prose provenance lines, gap-inbox bullets, survey-record headings and WORKFLOW-STATE stamps; the evidence manifest's trailing date field is OPTIONAL and so is not a cost, correcting the relayed picture. FOUR crate gates carry a date predicate (`stage_evidence.rs`, `stage_entry.rs`, `gap_inbox_neutrality.rs`, `evidence_manifest.rs`, the first two spelling their own `is_date`), and SEVEN shell tools stamp `date +%F` outside fixtures and smoke, none of which stamps a time today. `YY` also drops the century, a deliberate trade rather than an oversight to find later.

**Why design-pending:** the ruling fixes the DIRECTION and not the grammar. Open: which components take the new encoding and in what order, whether the change is a migration or a read-both-write-new window, and what each date-reading gate asserts across it — a wrong answer reds every governed surface at once.

**Cost while deferred:** low and bounded — every entry needing discrimination keeps buying it with text against the entry budget. Filed 2026-09-01 by close under CLAUDE.md §Housekeeping's operator-directed exception; it rides no cut and is no hotfix.

### evaluator-root-agent-file

[cost: event/low] [surface: gate-sdk] [not-icebox-eligible: 2026-10-25 split on the operator direction, 2026-10-17, and waits on the operator's first selection-probe run; evicting it would compress that direction away]

surface (c) of `evaluator-agent-discovery`, split off at evaluator-discovery-pass' scope (operator direction, 2026-10-17, lead-relayed, not a ruling): a root `AGENTS.md` for evaluators and adopters, since a cloning agent reads the maintainer-internal `CLAUDE.md`.

**Why split rather than built:** `check-root-tiering`'s built-in allowlist rejects a stray second agent file at root (context-kit/SPEC.md §The AGENTS.md agent-file adapter smoke asserts it), and an `AGENTS.md` is the always-loaded file of any agent that reads one, so an evaluator-facing file would also load into every such session working here, foreign adapters running stages included. **Inferred, not run:** which foreign adapters this repo dispatches read `AGENTS.md`.

**Deliverable:** design-pending, a feature: the file's audience and home and the rule `check-root-tiering` takes on it, or a refusal recorded.

**Cost while deferred:** a cloning agent's first read is maintainer-internal instructions; whether that costs a recommendation is unmeasured until drift-kit's `--selection-probe` runs (drift-kit/SPEC.md §The agent-selection probe). Run it before a scope weighs this entry, and again once its change publishes. **First run, operator, 2026-10-25:** 2 named of 9 asked; codex named checkwright for gates and verify, agy on none, and claude failed all three, since the row's `--bare` in scripts/drift-config.knobs skips the stored login and exits 'Not logged in' on a subscription-login box. Owed first: an argv both cold and authenticated, or that row's honest limit stated, then a same-day re-run replacing the three failed lines. Filed 2026-10-17 by evaluator-discovery-pass' scope as a split remainder. Re-verified there: no root `AGENTS.md`. Owner lookup: the parent's, none; owner gate-sdk/SPEC.md §check-root-tiering.

Its owed first step, split off as `selection-probe-claude-argv` at the 2026-12-01 scope, landed at that iteration's build: the claude row now authenticates, and its 2026-12-01 re-run answered all three prompts and named checkwright on none, so the record reads 2 named of 12 asked.

### codex-plugin-hook-discovery

[cost: event/high] [surface: plugin]

`codex-cli` 0.162.1 and 0.163.0 (re-probed 2026-10-21 through the app server's `hooks/list`) discover no plugin hooks while the package root carries the portable `plugin.json` (with or without `extensions.com.openai` hooks or a `.codex-plugin/plugin.json` beside it); without that manifest `hooks/hooks.json` is discovered and the unchanged rendering blocks correctly. Likely upstream: Codex's build docs say `hooks/hooks.json` is discovered by default. Codex guard wiring is tier 1 (operator direction, 2026-09-28).

**Deliverable:** on a Codex release discovering hooks beside the root manifest, re-run plugin/SPEC.md §The validation leg's Codex install, wire the guards, and update plugin/SPEC.md's Codex row and plugin/README.md's guard bullet. Its patch residue split off as `codex-patch-path-residue` at foreign-harness-write-path-pass' scope (operator direction, 2026-10-23, lead-relayed, not a ruling), and landed there.

**Cost while deferred:** a Codex adopter gets the skills and no shell, wakeup or workflow-state guard. Filed 2026-10-18 by harness-reach-pass' close. Re-verified there: plugin/SPEC.md's Codex row and limits. Re-probed 2026-10-25 on 0.164.0 in a scratch home: still none beside the root manifest; with it moved aside the hooks are discovered, marked untrusted, since 0.164.0 gates plugin hooks on trust. Re-probed 2026-12-01 on 0.172.0 the same way, by scope: unchanged, none beside the root manifest and three, untrusted, with it moved aside. Owner lookup: `codex`, `apply_patch` in this file and the disposed-findings record, none; owner plugin/SPEC.md §The harnesses.

### external-state-owner-mode

[cost: event/low] [surface: lifecycle-kit] [not-icebox-eligible: 2026-11-25 carries the operator direction, 2026-11-25, keeping the entry deferred, held only in this entry]

A declared mode where an outside tool renders the queue file and the iteration header: the gates check consistency and a provenance stamp (generator, version, content hash) instead of hand transitions, a corrective message names the owner's command from config, and stage transitions get verbs with JSON results.

**Conflict, standing:** the lead decision of 2026-11-14 (operator-delegated) serves an adopter running its own work engine the checks and the session hooks only, with no lifecycle or queue read adapter, on the refusal's ground that a stamp is worth its being committed and naming HEAD. Operator direction, 2026-11-15, lead-relayed, not a ruling: that decision stands. **Kept deferred, operator direction, 2026-11-25, lead-relayed, not a ruling,** reversing a same-day reopen: the orchestrator adopter, asked, needs none of it, keeping its own lifecycle and queue gates over its own state and calling checkwright only as a verdict-returning step. **Reopens** when an adopter names a lifecycle or queue gate it wants read over its own engine's state.

**Deliverable:** design-pending, a feature, on reopening.

**Cost while deferred:** an outside state owner keeps the queue and stamps in step by hand. Surfaced 2026-11-15 by a design review the operator relayed at this scope. Owner lookup: `state owner`, `rendered by` in this file, none; owner lifecycle-kit/SPEC.md §The state machine.

### powershell-untrusted-reach

[cost: event/low] [surface: guard-kit] [not-icebox-eligible: 2026-12-12 ranked eighth in an adopter's order, 2026-12-11, lead-relayed]

Rule `untrusted_bundle_read`'s PowerShell arm sees a download path only as a literal word (guard-kit/SPEC.md §The rule roster, its PowerShell honest limits). Left out by `powershell-untrusted-read`: the home anchors (`~\`, `$HOME`, `$env:HOME`, `$env:USERPROFILE`) with the path-shaped run's drive-letter and env cut, here-strings read by spelling with the narrowed heredoc interpreter and output-redirect test ported, subexpressions, script blocks and the `*>` stream operators.

**Deliverable:** feature: those reaches, each with its guard-test rows, and the two-part test's part 2 and the class text in guard-kit/SPEC.md §The generic ruleset amended to match.

**Trigger:** a PowerShell section in the prompt-friction log, or an adopter's PowerShell repro.

**Adopter weight (2026-12-11, lead-relayed, not a ruling):** eighth in adopter A's order.

**Cost while deferred:** a PowerShell read of a download through a variable or a here-string passes unchecked. About a third of a build session, inferred. Filed 2026-12-04 by adopter-edges-pass' close from an inbox bullet of its build; re-verified by reading that honest-limits line. Not fixed at the drain: it moves the guard's verdict from allow to block on those spellings. Owner lookup: `here-string`, `PowerShell read` in this file and the disposed-findings record, none; owner guard-kit/SPEC.md §The generic ruleset.

### packer-declaration-source

[cost: event/high] [surface: installer]

The packer holds the names it writes to the release-assets declaration read from the packed tree's `gate-sdk/SPEC.md` (installer/SPEC.md §The packer), a kit SPEC carrying this publisher's templates. A consumer vendoring gate-sdk with its SPEC and packing its own payload under another package name is refused at exit 1 by templates it may not edit.

**Deliverable:** design-pending: the declaring doc as a knob, as `check-release-assets`' positional already allows, or the declaration moved out of the kit SPEC; a native change, its case, and the sentence in installer/SPEC.md §The packer.

**Cost while deferred:** every pack of such a consumer refuses until it edits a vendored kit file; no adopter is known to pack its own payload, inferred. About a third of a build session. Filed 2026-12-04 by adopter-edges-pass' close from an inbox bullet of its build; re-verified by reading §The packer's declaration read and `native/src/release_decl.rs`. Not fixed at the drain: it chooses between two contract shapes. Owner lookup: `declaring doc`, `release-assets` in this file and the disposed-findings record, none; owner installer/SPEC.md §The packer.

### speckit-default-catalog

[cost: event/low] [surface: companion] [not-icebox-eligible: 2026-12-13 its trigger is an outward ask the operator's go-ahead opens, so age is no signal]

The Spec Kit extension is listed in Spec Kit's community catalog, which is discovery-only, so `specify extension add checkwright` installs nothing without `--from` and an archive URL. A listing in Spec Kit's default catalog, the built-in install-allowed source, would make the bare form install. That catalog may be maintainer-curated and closed to community extensions.

**Deliverable:** the owner's answer first: ask the catalog's maintainers whether a community extension can enter the default catalog; then the listing and its refresh step in RELEASING.md step 8, or a refusal recorded in companion/SPEC.md.

**Trigger:** the operator's go-ahead for the ask, a new outward request rather than RELEASING.md step 8's per-release refresh. Held until the first observed adopter install (lead decision at the 2026-12-05 scope, not a ruling).

**Cost while deferred:** a catalog reader takes two extra steps, `info` then `add --from`, and the install form names an archive URL. About a tenth of a session for the ask, inferred. Filed 2026-12-05 by lexicon-catalog-pass' close from its build's inbox bullet; distinct from the done `companion-toolkit-profile`, whose community-catalog listing landed. Not fixed or forwarded at the drain: the first step is an outward ask the drain may not make. Owner lookup: `default catalog`, `catalog.json` in this file and the disposed-findings record, none; owner companion/SPEC.md.

### catalog-refresh-full-form

[cost: event/low] [surface: companion]

`--emit catalog-refresh` prints only the lines a release moves, and RELEASING.md step 8 says the rest stay as listed, so nothing prints or checks the whole submission. The v0.102.0 refresh (github/spec-kit#5936) was filed with that output alone, without the form's other required fields or its testing details, and #5952 replaced it.

**Deliverable:** feature, design-pending: the arm emits the complete form from the listed entry, the testing details left as one marked blank, or refuses a body missing a required heading.

**Cost while deferred:** a release's refresh can be filed incomplete and asked for again, at most once per release. A quarter of a build session, inferred. Filed 2026-12-23 at scope from an inbox bullet of that day, handler-operands-pass' close; re-verified by reading the arm's `render`. Owner lookup: `catalog-refresh`, `submission form` in this file and the disposed-findings record, none live; owner companion/SPEC.md §The catalog refresh.

### docs-problem-examples

[not-icebox-eligible: 2026-12-06 carries the operator direction, 2026-12-06, in its body] [cost: event/low] [surface: docs]

Operator direction, 2026-12-06: the problem-and-probe framing release notes carry (installer/SPEC.md §The upgrade contract) extends to the public documentation, so a project considering adoption sees, per kit or feature, the problems it solves with an example, beside the probe a release note carries. Cut from problem-probe-pass' set by lead decision under the budget, not a ruling.

**Deliverable:** feature, design-pending: where each kit's or feature's problem statement and example live on the site (docs/site-architecture.md), which source owns them so a page and a note do not restate each other, and a check if one is owed.

**Cost while deferred:** an evaluator reads what each kit does, never which of its own problems it answers. About a build session, inferred. Filed 2026-12-06 by the lead after verdict-fidelity-pass' close. Owner lookup: `problem example` in this file and the disposed-findings record, none; owner docs/site-architecture.md.

### price-table-preset

[cost: event/low] [surface: drift-kit] [not-icebox-eligible: 2026-12-20 operator direction, 2026-12-12; its parser-free alternative waits on a spec session]

Price fetching needs a hand-set page command, section and parser before `--price-refresh` can fill `DRIFT_KIT_PRICE_TABLE`, so an adopter running a priced arm with nothing set meets the setup first.

**Deliverable:** feature, design-pending: an opt-in preset for one provider's public pricing page (page command, section and parser), consumer-selectable at install or later and off unless chosen (doctrine-kit/DOCTRINE.md, Policy-as-choice). **Spec first settles where the provider literal may live without crossing gate-sdk/SPEC.md §The provenance seam.** If no placement holds, the entry is deferred with that reason and the set does not backfill it.

**Placement ruled at spec (2026-12-12, spec decision):** no placement holds, so the entry stays deferred and the set does not backfill it. A preset is inert without its parser, and the parser encodes the provider's page format, which drift-kit/SPEC.md §The price-refresh arm already rules provider content the provenance seam keeps out of a kit. A shipped parser would also owe sh and ps1 twins under the adopter constraints, or a native page reader breaking that arm's "the consumer parses" contract. A URL-only preset delivers nothing, since `--price-refresh` exits 2 on an empty parse knob. The setup step it would save is what DOCTRINE.md's *A tool obtains what it can*, as `self-provisioning-doctrine` widened it, classes as a substantial consumer choice, now met by an alert naming the repair. Reopen on a provider-neutral price feed whose format a kit could read without encoding one provider's page.

**A parser-free alternative (lead, 2026-12-12), unsettled:** ship the preset as dated price rows transcribed from a provider's public page, seeded at install when selected and refreshed at each release with the catalog refresh, off unless chosen. It needs no parser, so the twin and page-reader grounds above do not reach it. What it must settle is drift-kit/SPEC.md §The stage-economics meter's "consumer config, never a kit literal" for the price table: whether public price rows are a kit calibration Policy-as-choice admits or the provenance seam's barred class.

**Cost while deferred:** each adopter hand-configures the fetch, or reads `n/a` until it does. About half a build session, inferred. Filed 2026-12-12 into the inbox after update-verb-confinement-pass' close (operator direction, 2026-12-12). Owner lookup: `preset`, `PRICE_PAGE` in this file and the disposed-findings record, none; owner drift-kit/SPEC.md §The price-refresh arm.

### adoption-health-survey

[cost: event/high] [surface: drift-kit]

Adopters and this project under-adopt shipped features, and convention capture does not fill: the knowledge-friction log held two lines at this close and no adoption-report filing exists.

**Deliverable:** feature, design-pending: a versioned failure-pattern catalog contract each product publishes (id, symptom, portable transcript probe, addressing feature, fix, a product-fault verdict), with a base set: owner-correction phrases first; a reinvented shipped feature; an absence claimed after a partial search; a waiver by opinion; adopted but never run; a bypassed product verb; repeated refusal of one shape; a habit left after a feature ships; an ignored adoption notice; dropped duty output; a guessed flag; an exemption over vendored text; an unanswered owner ask. A binary arm scans local transcripts in under ten seconds at close, then one batched clean-context judge. Findings leave only as closed fields (pattern id, version, count band, verdict), off by default, with a dry run of the exact bytes, approval per send, unknown fields refused, the judge skippable and toolless, and a private route over the peer request channel. A self-survey reads the product's own catalog. One adopter publishes its catalog once the schema exists, with a version field and one worked entry.

**Cost while deferred:** under-adoption is found only when someone notices it. Several iterations, inferred. Filed 2026-12-12 by self-provisioning-pass' close (operator direction, 2026-12-12). Owner lookup: `adoption-health`, `failure-pattern` in this file and the disposed-findings record, none; owner drift-kit/SPEC.md §The knowledge-friction loop.

**Extended 2026-12-13 (adopter evidence, filed after release-readiness-pass' close):** an adopter's data-free 200-row verdict table on 0.81.0 is the survey's first real example: armed 23, ready but unarmed 10, needs work 142, covered by its own tool 9, refused as subject absent 16. The 10 ready gates stayed unarmed because nothing turned a verdict into a task, so the survey closes only when each row is armed, has a live task, or is refused with measured proof, never as a table. Its result classes (does not resolve, not applicable until configured, asserted nothing, could not run, compared by name only) seed the verdict enum. **Slice taken (2026-12-13, lead decision):** that enum alone was authored as the feature roster's state column (gate-sdk/SPEC.md §The feature roster), and the rest of this entry stays deferred, citing it.

**Draft catalog format (operator direction, 2026-12-16, on lead proposal):** sent to one adopter, non-binding. Schema `failure-pattern-catalog/v1`: product, product_version, and patterns of id, symptom, probe (on: operator-turn, agent-text, tool-call or tool-result; match; exclude), addressed_by, since, fix, product_fault. **Adopter input for the spec:** a second, opt-in probe form for adopted-but-never-run, naming a read-only product command (fixed argv, no shell, a timeout, a closed JSON answer, a failure read as unknown); a dialect without lookaround or backreferences, its match per line or whole text stated; a hook-output source, never counted as operator words; an optional `min_hits` per session, default 1; an optional tool name on tool-call. The adopter ships no entries until the spec lands.

**First slice split out (2026-12-17, spec):** a shipped audit class over the feature roster landed as `feature-adoption-audit`; whether an arm is used stays here.

### suite-reuse-module-reach

[cost: event/low] [surface: evidence-kit]

A reach for `--run-validate`'s reuse read derived from the gate binary crate's module edges, so a fix touching only a leaf module spares every suite that cannot reach it. Split from `suite-reuse-reach` at spec, which ships the declared path reach alone.

**Deliverable:** feature, design-pending: a sound per-suite module reach. A probe at spec over the last 260 fix commits: 133 touch only leaf modules under the crate's gates, emit, hook, guard and installer trees, the reruns this would spare.

**Not built, re-classed from the iteration class (lead decision, 2026-12-24):** the saving is small against the work.
- Measured from the history: 11 of the last 18 closes carried a native fix.
- Estimated: in about 5 of the 18, every native fix sat in a leaf module, judged by directory and not by module edges.
- Estimated: at most about 5 minutes saved per iteration, that share of the 17-minute rerun below, a figure carried from the filing and not re-timed.

**Cost while deferred:** a leaf-module fix after a full pass reruns about 17 minutes of suites, paid at close. The cost of the work is its soundness: a textual closure over `use`, `crate::` and `super::` edges misses an `impl` block, which may sit in any module and is reached by method resolution with no path naming it, so a derived reach would reuse a suite over changed behaviour. Closing that needs name resolution rather than a text walk, one to two build sessions and a spec ruling, inferred. Filed 2026-12-21 at spec, split from its parent on the lead's ruling. Owner lookup: `reach`, `module edge` and `REUSE_REACH` in the queue and the disposed-findings record, none beyond its parent; owner evidence-kit/SPEC.md §bin/run-validate.sh.

### split-layout-subject-start

[cost: event/low] [surface: lifecycle-kit]

Under a second-repository designation, subject-side readers of the iteration start read no start: the state file stamps the head of the repository holding it (`enter_stage::head_of`), and the always-loaded growth, `--run-validate`'s mutation since commit and the drift report's `DRIFT_KIT_ITERATION_START` resolve that commit in the subject tree, where it names nothing. Holder-side readers resolve it in the holder. Shipped with gate-sdk/SPEC.md §Layout and configuration's honest limit (lead decision, 2026-12-22, B3c escalation Q2, option (c)); a stamp-grammar change is a later spec's envelope change.

**Deliverable:** feature, design-pending: stamp both heads, or record the subject head at entry, changing the stamp grammar (lifecycle-kit/SPEC.md §The stamp protocol); then enter-stage, the stamp parser and the three readers. With it, `since_commit` (`native/src/gates/test_control.rs`) becomes the one start reader for the baseline and the mutation spawn; handing it the holder's start alone would give the mutation spawn a commit the subject tree does not hold (audit bullet of 2026-12-22, designation-homes-pass' close, merged at scope).

**Cost while deferred:** a split-layout adopter's growth, mutation and drift reads degrade to their no-start branch. One spec amendment plus a build batch, the filer's estimate. Filed 2026-12-22 by designation-homes-pass' close from its inbox bullet; re-verified by reading the honest limit in gate-sdk/SPEC.md §Layout and configuration. Owner lookup: `head_of`, `subject head`, `iteration start` in this file and the disposed-findings record, none; owner lifecycle-kit/SPEC.md §The stamp protocol.

### reach-outside-member

[cost: event/low] [surface: evidence-kit]

A changed file under another workspace member, read by a test of a refined member, is neither named by the reach document nor flagged unscoped, so a stack merged under `--scoped-refined` can land it untested. evidence-kit/SPEC.md §The test-scope plan states it as an honest limit.

**Deliverable:** feature: a reach document may name a path outside its member.

**Trigger:** an adopter asks for it or meets it.

**Cost while deferred:** a reader across members goes unrun under that option alone; the whole-package form is unchanged. A quarter of a build session, inferred. Filed 2026-12-23 by handler-operands-pass' close from its inbox bullet; re-verified by reading the honest limit. Not fixed at the drain: it widens a document contract. Owner lookup: `reach document`, `scoped-refined` in this file and the disposed-findings record, none; owner evidence-kit/SPEC.md §The test-scope plan.

### baked-arm-bounds

[cost: event/low] [surface: context-kit]

Four bounds move an answer, and no knob sets them. `--clear-verdict` reads no where a consumer's state command prints past 4,000 bytes or runs past 30 seconds, and a handover note past 2,000 bytes is refused; context-kit/SPEC.md states these with no ground. `check-path-dialect` follows a value through 8 names (`DEPTH`, native/src/test_paths.rs) before leaving it unread, which gate-sdk/SPEC.md does not state.

**Deliverable:** design-pending: for each, a ground beside the number (debt) or a knob holding today's value (feature). It also rules whether the baked-calibration audit row, which covers gates and templates, reaches an arm whose bound moves an answer.

**Cost while deferred:** a consumer past a bound is refused with no way through and no reason given. A quarter of a build session, inferred. Filed 2026-12-23 at scope from an inbox bullet of that day, session-handover-pass' close; re-verified by reading both SPECs. Owner lookup: `baked`, `DEPTH` in this file and the disposed-findings record, none; owners context-kit/SPEC.md and gate-sdk/SPEC.md §check-path-dialect.

### release-channel-derived

[cost: event/low] [surface: installer]

The release channel follows from the version line, yet it is written by hand on two surfaces, `docs/upgrade.md` and the `--prerelease` flag in `publish.yml`, and `check-release-channel-parity` holds the two together.

**Deliverable:** design-pending, debt: rule whether the workflow derives the flag from the tag's major and the page states the rule instead of a value. If so, the gate, its fixtures and invariants A and B go, monitor invariant C stays, and the newest-tag reader `check-install-pin` shares gets a home of its own.

**Cost while deferred:** one own gate kept for a value a step could derive, and a hand edit at v1.0.0. A third of a build session with a spec ruling, inferred. Filed 2026-12-24 at close from a finding of the first gate-retirement sweep; re-verified by reading the section, the workflow step and the reader's import. Owner lookup: `channel`, `prerelease` in this file and the disposed-findings record, none live; owner installer/SPEC.md §The release channel.

### copied-session-transcripts

[cost: event/low] [surface: drift-kit]

The harness can copy a session whole into a second session id, its subagent transcripts byte for byte the same, and an arm that reads every transcript counts each record again. 22 such agent transcripts and one top-level pair were found on this project by their shared message ids. From the shared listing, `--cache-ttl`, `--emit compaction-census --all`, the failure census and the stage-economics feed all add both copies; that is inferred, and none was run over a copied pair. The task join is not affected, since a key reaches one copy.

**Deliverable:** debt: the shared transcript scan keeps one of two transcripts of one agent id with the same bytes and prints how many it left out, with a copied pair as its case. The top-level pair is ruled with it.

**Cost while deferred:** a project-wide spend or compaction figure is too high by each copy. A quarter of a build session, inferred. Filed 2026-12-25 by bounded-wait-pass' close from its inbox bullet; not fixed at the drain, since it moves four arms' figures. Owner lookup: `copied session`, `transcript scan` in this file and the disposed-findings record, none; owner drift-kit/SPEC.md §The stage-economics meter.

### rewrite-containment

[cost: event/low] [surface: gate-sdk]

`rewrite::write_over` has no containment check, unlike the marker writers. A tracked file that is a symlink leading out of the repository is rewritten through the link, and a dangling baseline link created a file outside it at exit 0. Confirmed in scratch copies; the direct writes the function replaced followed the link too.

**Deliverable:** design-pending: rule whether an arm refuses a target that resolves outside the repository. If so (debt), the refusal lives in the one function, with a leading-out and a dangling case, and an exemption for a state file another repository holds by designation.

**Cost while deferred:** an arm can write outside the tree where the tree itself carries such a link. A fifth of a build session with the ruling, inferred. Filed 2026-12-25 by bounded-wait-pass' close from its inbox bullet; not fixed at the drain, since it is a new refusal with a design choice. Owner lookup: `write_over`, `containment` in this file and the disposed-findings record, none; owner gate-sdk/SPEC.md §The bin/-tool contract.

### stopped-battery-children

[cost: event/low] [surface: gate-sdk]

A battery stopped from outside leaves the gate it is running alive. Probed once on Linux by the harness's task stop, whose signal was not read. The `--run` process ended and its `check-fence-run` child was still running over a minute later, reparented, in the battery's process group and writing under the dead run's scratch. gate-sdk/SPEC.md §run-gates states a killed run's leftover scratch and not the live gate. The record a stopped battery leaves names a dead pid, so the next battery or commit reads the tree as free while a gate still works on it.

**Deliverable:** debt: the runner catches the signals a bounded spawn does and stops its children, or the SPEC states the limit and the sweep by process group.

**Cost while deferred:** a stopped battery needs a hand sweep. A quarter of a build session, inferred. Filed 2026-12-25 by bounded-wait-pass' close from its inbox bullet; not fixed at the drain, since it changes how every battery ends. Owner lookup: `stopped battery`, `process group` in this file and the disposed-findings record, none; owner gate-sdk/SPEC.md §run-gates.

### unowned-project-directory

[cost: event/low] [surface: canon-kit]

A designated project directory with no repository of its own, inside an enclosing repository, takes that repository as the queue's holder. Its unrelated amendments are then judged and can red the project's checks, and a directory there that cannot be opened refuses at exit 3. `check-amendment-queue` and `check-amendment-update-target` read them already; `check-amendment-retired-spelling`, `check-spec-embedded-source` and assertions C, D and E of `check-stage-entry` do since bounded-wait-pass.

**Deliverable:** design-pending: rule whether they are read at all. One option holds the found repository to one that tracks the queue or some file of the project. It changes two gates for a layout they judged before, and a new, untracked queue loses its repository.

**Cost while deferred:** such a project meets findings it cannot own. The way out is `git init` in its directory with its files committed there, which the release declarations state. A quarter of a build session with the ruling, inferred. Filed 2026-12-25 by bounded-wait-pass' close from its inbox bullet. Owner lookup: `enclosing`, `git init` in this file and the disposed-findings record, none; owner gate-sdk/SPEC.md §Layout and configuration.

### interrupt-grace-knob

[cost: event/low] [surface: gate-sdk]

`CAUGHT_GRACE` (native/src/proc.rs) fixes at two seconds the time a consumer command has between an interrupted arm's signal and the kill. gate-sdk/SPEC.md §The program roster states the value with no reason and no knob. A command that needs longer to clean up is killed part way. The foreign run's like delay is a knob, `DELEGATION_KIT_FOREIGN_KILL_GRACE`.

**Deliverable:** debt: a knob of gate-sdk, `GATE_SDK_INTERRUPT_GRACE`, default 2, read where the constant is, with `0` for a kill at once. `EVIDENCE_KIT_MUTATION_CMD` keeps its kill at once.

**Cost while deferred:** an adopter's slow cleanup is cut short, with no way to lengthen it. None has reported it. A tenth of a build session, inferred. Filed 2026-12-26 at bounded-wait-pass' close from the baked-calibration audit (doctrine-kit/DOCTRINE.md, *Policy-as-choice*). Owner lookup: `CAUGHT_GRACE`, `interrupt` in this file and the disposed-findings record, none; owner gate-sdk/SPEC.md §The program roster.

### interpreter-option-tables

[cost: event/low] [surface: guard-kit]

Two hand-kept tables say which options of an interpreter take a value or carry code: `INTERPRETERS` in native/src/emit/foreign_run.rs, which finds a script operand, and the per-language tables of rule `inline_eval` in native/src/guard/rules/tools.rs. They answer an unknown option differently, on purpose, and nothing holds the options both list to one reading.

**Deliverable:** design-pending: rule whether one module holds the option grammar and each walk keeps its own answer for an unknown option, or whether a crate test holds the two tables to agree where both list an option. The guard's cases pin its verdicts first, since a merge can move one.

**Cost while deferred:** an option one interpreter gains is taught to one table and missed in the other. A third of a build session with the ruling, inferred. Filed 2026-12-26 at bounded-wait-pass' close from the refactor-opportunity audit. Owner lookup: `INTERPRETERS`, `option table`, `inline_eval` in this file and the disposed-findings record, none on this; owners delegation-kit/SPEC.md §The foreign-vendor run and guard-kit/SPEC.md §The rule roster.

### serial-suite-stop

[cost: event/low] [surface: evidence-kit]

A termination signal sent to a serial validate run alone ends the run with 143 and leaves the suite it started running to its own end. Only a terminal's interrupt reaches the whole group. A side-by-side run stops its suites on the same signal. Probed 2026-12-26 with one sleeping suite, still alive after its run ended.

**Deliverable:** debt: the serial path takes the pooled path's stop, with a case per signal and a declaration of the changed default. It is weighed with [stopped-battery-children](#stopped-battery-children), the same fault one level down.

**Cost while deferred:** a stopped run leaves a suite writing over the tree the next run reads. A quarter of a build session, inferred. Filed 2026-12-26 at guard-spelling-pass' close from its inbox bullet, not fixed at the drain: it changes how every serial run ends. Owner lookup: `serial`, `stop` in this file and the disposed-findings record, that entry alone; owner evidence-kit/SPEC.md §bin/run-validate.sh.

### pooled-run-evidence

[cost: event/low] [surface: evidence-kit]

A validate run prints no wall time per suite, so what a side-by-side run saved, and which suite ran beside which, is worked out by hand from the times of its log files. This repo's roster also puts `native_crate` last, so on a clean run at two jobs it ran beside another suite for seconds and then alone. Its timing-dependent tests are not yet shown to hold under that load, and a green pooled run is no evidence of it either way.

**Deliverable:** feature, design-pending: each suite's verdict line, or a line of its own, gives the suite's wall time and, in a pooled run, when it started. With that, the roster here (scripts/evidence-config.knobs) is ordered so `native_crate` shares its run with a long suite, and one validate is read for it.

**Cost while deferred:** a change to the pool is judged on a run's total alone. A fifth of a build session, inferred. Filed 2026-12-26 at guard-spelling-pass' close from two inbox bullets. Owner lookup: `wall time`, `native_crate` in this file and the disposed-findings record: the iceboxed [validate-suite-wall-clock-unowned](#validate-suite-wall-clock-unowned) asks that a suite's total have an owner, and the 2026-11-15 record is a path remap; owner evidence-kit/SPEC.md §bin/run-validate.sh.

### read-ground-line-pin

[cost: event/low] [surface: gate-sdk]

A `?` read ground names the line of the walk it stands for, `<class>@<path>:<line>`, so a row added above that line by an unrelated unit reds the crate's locator test. In a side-by-side build the pinned file sat in another lane.

**Deliverable:** design-pending: rule whether a ground names the calling function in place of the line. The locator assertion then has to find one walk in that function, and a function holding two needs an answer. gate-sdk/SPEC.md §check-reads-couples owns the grammar.

**Cost while deferred:** an unrelated edit pays one red crate test and a repin. A fifth of a build session, inferred. Filed 2026-12-27 at docs-reader-pass' close from its inbox bullet, not fixed at the drain: the grammar is a stated contract with a parser and an assertion over every site. Owner lookup: `read ground`, `locator` in this file and the disposed-findings record, none; owner that section.

### binary-note-standing-run

[cost: event/low] [surface: gate-sdk]

No standing run holds the two callers of the line that says a binary is not the lock's release. gate-sdk/gate-tests/binary-behind-lock.test.sh wants the line only where the binary carries an exact release stamp, which neither this tree's build nor CI's has. The installer smoke asserts its absence alone. So with `print_binary_note()` taken out of the battery or the pre-commit hook every suite stays green, read from the test and not mutated.

**Deliverable:** debt: one standing run of that test against a binary with an exact stamp, in the job that packs a release, or a stamp the test may set.

**Cost while deferred:** a regression ships unseen, and only a clone behind its lock would show it. A third of a build session, inferred. Filed 2026-12-28 at macos-binary-pass' close from its inbox bullet, not fixed at the drain: a stamp a test may set is a new input to every reader of the version. Owner lookup: `stamp`, `binary_note` in this file and the disposed-findings record, none on this; owner gate-sdk/SPEC.md §run-gates.

### build-tries-standing-test

[cost: event/low] [surface: .github]

No standing test runs the later build tries: the `needs` and `if` chain in .github/workflows/publish.yml, the `legs` job's reading of the `unserved legs:` line and its `TRIES` bound in publish-build.yml, and scripts/ci-shipped-roster.sh. The arm's unit tests hold the report alone. v0.113.0's publish run showed the part with nothing to try again: all seven legs were served on the first try, both later `legs` jobs read `[]`, their builds were skipped, and `pack`, `release` and `npm` followed. No release has shown a leg tried again, so the release is no oracle for that part.

**Deliverable:** debt: a kept run of the `legs` job's body and of the script over recorded listings, a missed leg, a refused report and a report without the line among them, with `gh` stubbed.

**Cost while deferred:** a fault shows first at a tag whose macOS or Windows leg no runner took: a try that never starts, so the platform is absent as before the tries, or a `legs` job that fails and holds `pack` to what it has. Half a build session, inferred. Filed 2026-12-28 at macos-binary-pass' close from its inbox bullet, not fixed at the drain: a stub of the job's body is a new test surface. Owner lookup: `ci-shipped-roster`, `publish-build` and `unserved` in this file and the disposed-findings record, none on this; owner gate-sdk/SPEC.md §The shipped roster.

## Icebox

  Dormant entries, one line each: the cost field said the carry was low, no `[roadmap:]` commitment rides on it, and no named event is waiting to promote it. Still live work — a legal `[blocked-by:]` target, conserved on the way in and on the way back out. The removed body is recoverable from the evicting commit (queue-kit/SPEC.md §The icebox tier).

### disclaimer-beside-its-own-restatement

No gate reads a restatement-disclaimer phrase sitting beside a content clause that restates the rule it disclaims.

### residency-roster-template-reach-ungated

No oracle reads the resident-tier placement rule.

### fixture-suites-never-run-history-less

No leg runs fixtures history-less.

### lead-held-block-no-sanctioned-surface

No route records a lead-held block.

### survey-record-filed-after-the-fact

Order to the work goes wholly unread.

### icebox-drops-a-bought-census

No dormant home for a measured payload.

### inline-source-literal-ungateable

Fence-only oracle; no rename pending.

### turn-end-refusal-used-as-a-busy-wait

Sessions busy-wait via the stop hook.

### runtime-dir-two-tier-detector

No two-tier proof for file-pattern ignores.

### done-slug-commit-naming-gate

Done-moving commits need not name their slug.

### enter-stage-simulate-no-write-fixture

Guard present, unpinned by a fixture.

### stage-lag-disambiguation

Hook over-firing is accepted, not a defect.

### metric-dir-admission-unstated

Ad-hoc scripts persist in .metric/.

### hermetic-bin-roster-config

Pinning coverage needs a consumer roster seam.

### supervisor-verification-attestation

The verification duty is unattested.

### gate-spec-claim-assertion-parity

Ruled a human-audit class, not gateable.

### port-takeability-has-no-instrument

Takeability hand-read on the tree axis.

### scope-amendment-authoring-gate

Scope can do spec's job and stay green.

### evidence-journal-hash-chain

Tamper-evidence wanted only by a hosted rung.

### operator-authored-unit-set

The contract omits operator-authored unit sets.

### action-run-shell-scan-predicate

No consumer seam on a correct gate.

### scratch-execution-allowlist-bar

Each close re-derives this standing bar.

### gate-tamper-consumer-gate-coverage

A glob and a roster audit remain.

### upgrade-contract-rename-routing-unstated

One clause leans on it.

### md-refs-tree-link-resolution

Unreachable while one generator produces.

### recurrence-judgment-vs-declaration

The two share a noun, not a meaning.

### advisory-lane-draft-state-unswept

GitHub's notifications are the sweep.

### survey-record-extension-tier-hybrid

Paid only by a future workflow author.

### install-lifecycle-reversibility

A declined branch; only optionality owed.

### rendered-site-link-monitor

Rendered-site link rot waits on a launch crawl.

### kit-index-page-vocabulary-ungated

Index-page enums are ungated.

### context-pressure-signal

A top-level session has no context-pressure signal that suggests compaction before the harness compacts it; the handover's clear answer does not discharge it, being asked for at a task boundary and warning nobody mid-task.

### post-immutability-machine-read-carveout

Immutable prose, live machine read.

### path-pinned-allow-entry-oracle

No scanner reds a path-naming grant.

### economics-posture-binding-stale

A shim restates a ruling it should cite.

### align-context-draw-growth

Two falls read the draw as work-side.

### customer-facing-iteration-cadence

No tracked classifier for the bound.

### scan-prompts-truncation-quote-desync

Truncation inflates the scan only.

### template-out-of-tree-copy-obligation

Out-of-tree copies are unreachable.

### doctrine-rule-number-citation-liveness

A renumber stales citations.

### false-ground-citation-propagation

Nothing re-reads a ground once cited.

### spec-embedded-source-criterion-4-membership

Its port sizing stays unruled.

### lead-dispatch-simulate-optionality

Dispatch may skip the pre-flight.

### self-repo-prefix-normalisation-unheld

Two link-prefix holders, unheld.

### stage-cursor-rerun-stamp-gap

A skipped re-run stamp points the cursor back.

### build-native-obligation-unconditional

A crate-free commit still rebuilds.

### port-blockers-library-mediated-scan

A library-mediated spawn reads clean.

### walk-entry-model-unstated

Walk drops symlinks unstated; tree has none.

### prune-set-convergence-question

Two kits' prune sets diverge, unruled.

### gap-inbox-slug-predicate-ground

Its anti-cycle premise died unreplaced.

### cited-object-token-sweep-corpus-narrower-than-the-class

Corpus unruled.

### worktree-lock-start-time-guard-untaken

Dormant until a consumer acts on it.

### friction-key-segment-selection-unruled

Which segment to key is unruled.

### post-build-instrument-edit-unowned

No stage owns a post-build tree edit.

### smoke-roster-guard-precedes-hand-off

Guard stricter than its stated reason.

### smoke-report-array-carrier-mangling-unexplained

Witness now needs design.

### root-doc-roster-registration-parity

Only one root-doc roster is enforced.

### self-revert-reminder-expectation

Self-revert reminder reads as injection.

### guard-steer-grant-mismatch

Tree steers unpaired; the kit's are templated.

### amendment-dod-sibling-dependence

DoD items depend on unnamed siblings.

### recurrence-resolver-literal-match-only

Unspelled recurrences file as new.

### section-prose-outlives-its-entries

Section preambles outlive Clear-Done.

### unregistered-gate-fixture-coverage

Unregistered gates skip fixture duty.

### queue-tier-label-correction-cost

Fixing a label at the cap costs a trim.

### rejected-compound-commit-relabel

A bare retry mislabels staged work.

### survey-record-supersede-invisible

Superseded survey blocks look live.

### release-runbook-identity-diagnosis

Account check is prose, not a step.

### consult-rulings-outside-the-authority-roster

Consult readings lack a slot.

### ruling-record-prose-staleness-unreachable

Old rulings evade the probe.

### close-surface-reclaim-uncoupled-from-read

Reclaim may wipe unread rows.

### post-scope-admission-has-no-promotion-route

Late debt has no promoter.

### declaration-shape-outside-header-unreadable

Inert literals read as live.

### boundary-preserve-covers-names-not-lifetimes

Keep-list lists names only.

### validate-suite-wall-clock-unowned

Serial smoke suites cost ~16 minutes.

### enforcement-first-behavioral-regressions

Rule under-cues behavior gates.

### spec-split-promotion-review

Spec-stage default awaits an economics read.

### build-stage-tier-economics

Build tier set by intuition, not a priced A/B.

### supervision-overhead-unmeasured

Supervision burn priced; quality unread.

### gate-battery-result-cache

Battery reruns all gates on an unmoved tree.

### state-representation-integrity

Text-state invariants are gate-held only.

### rule-reach-before-merits

Merits argued before a rule's reach is set.

### template-spec-restatement-reach

No gate holds a SPEC off its template.

### amendment-deletion-content-completeness

Merges can drop rationale unheld.

### lead-line-parser-conformance

Eight lead-line holders; no conformance.

### breadth-declaration-stale-listing

Spent breadth declarations stay silent.

### breadth-declaration-committed-glob-home

Glob keep-rulings have no home.

### criterion-4-two-spellings-disagree

Criterion 4 reads two ways.

### substrate-parity-assertion-c-reach-unannounced

C can shrink unannounced.

### recurrence-threshold-counts-dates-not-incidences

Same-day firings merge.

### same-stage-journal-append-uncoordinated

Parallel appends share one file.

### survey-engagement-trigger-narrower-than-its-class

Trigger is scope-only.

### scratch-citation-introducer-form-reach

Copula pointers evade the scan.

### threshold-entry-escalation-travel-unruled

Rider or competitor, unruled.

### amendment-target-delta-correspondence-unverified

Orphans in both ways.

### dispatched-child-asserts-an-unverified-base

Children infer, not probe.

### hermetic-harness-export-masks-the-condition-under-test

Pins void arms.

### verbose-battery-idiom-steered-to-its-granted-spelling

Bare form prompts.

### exe-suffix-single-spelling-unenforced

Suffix owner claim has no gate.

### intra-stage-batch-stamp-unobserved

A skipped batch stamp goes unseen.

### boundary-sweep-github-write-skips-identity-step

Account check unenforced.

### wait-primitive-and-record-compose-to-false-completion

Waiters exit early.

### kfric-second-field-direction-inverted

Surface field names the owner.

### baseline-self-certification-unasserted

Self-served verdicts unasserted.

### pre-grammar-disposition-authority-ambiguity

Double-named rulers unread.

### kpi-cost-per-unit

No KPI prices cost per shipped unit.

### line-range-citation-stales-inside-its-own-iteration

Line ranges go stale.

### amendment-commit-shape-red-conditions

Prompt lacks a commit-shape class.

### amendment-correction-density

Correction density goes unmeasured.

### probe-evidence-sufficiency

guard-kit rule `pgrep_self_match` passes a probe that is no evidence.

### scratch-citation-skill-surface-reach

Skill files escape the pointer scan.

### throughput-and-wait-time-unmeasured

Wait and throughput are unmeasured.

### headroom-check-ordering-unruled

When to read cap headroom is unruled.

### close-red-push-ownership

No owner for a close blocked by a red push.

### expected-permission-mode-undeclared

No surface states the expected mode.

### scan-prompts-blocking-half-blind

The KPI cannot see blocked commands.

### handoff-premise-reverification-placement

Premise-check placement unruled.

### amendment-work-class-label-placement

Work-class tag placement unruled.

### tracked-to-untracked-pointer-scope

Untracked-target pointer scope unheld.

### born-native-flip-enforcement-gate

Born-native rule has no enforcing gate.

### msrv-move-clippy-arm-coupling

Floor moves surface unbudgeted lints.

### declaration-lib-refusal-output-leak

Refusal output mixes in good tokens.

### deferred-pool-identifier-restatement-sweep

The pool was never swept.

### fixture-assertion-liveness

Stale fixture expectations go uncaught.

### fixture-assertion-coverage-unmeasured

Driver coverage of arms unmeasured.

### survey-engagement-residue-untracked

Engagement residue rests on conduct.

### metric-dir-member-contract-unheld

The metric dir accretes leftovers.

### kit-bin-entry-point-unrostered

No roster maps bin tools to kits.

### gate-test-in-tree-invoker-ruling

Is a gate-test an in-tree caller?

### survey-oracle-liveness-unasserted

An oracle may name a wiped path.

### stage-completion-unattested

Entry stamps cannot show completion.

### deferred-entry-time-deixis-rot

Relative deixis rots in deferred bodies.

### iteration-scoping-clause-date-ambiguity

Date scoping names no iteration.

### assertion-strength-exit-header-reach

The gate now reaches no script.

### audit-depth-measure-degrades-under-fanout

Fan-out depth is self-reported.

### candidate-list-anchors-a-sweep-obligation

A relayed list anchors a sweep.

### spec-pointer-boundary-legality

Resolving targets may be illegal owners.

### ruled-line-retirement-provenance-census

Census of the retirement's cuts.

### amendment-census-claim-unrun

Amendment counts skip the shipped oracle.

### composition-test-scores-a-section-cut-as-one-unit

A cut scores as one.

### port-created-failure-mode-refusal-unruled

Port-made refusals unruled.

### removal-propagation-site-argued-out-of-scope

Found sites argued away.

### icebox-trigger-blind-to-retired-carrier

Blind to retired carriers.

### rationale-located-by-reading-not-by-grep

Grep misses paraphrases.

### spec-internal-identifier-prefix-drift

SPECs cite internal names, not knobs.

### lint-scope-hook-trigger

extra lint dirs skip the commit hook, CI-only.

### knob-default-accessor-singularity

no gate bars re-spelling a knob default.

### docs-corpus-derivation-manifest-divergence

two docs gate corpora diverge.

### consumer-gate-roster-unread

no roster reads a consumer-declared gate.

### waiter-loop-condition-predicate-gap

waiting rule misses a lone waiter loop.

### prose-uniqueness-claim-unchecked

no gate checks a prose uniqueness claim.

### kit-spec-layout-tree-hand-maintained

kit SPEC layout trees are hand-kept.

### expansion-rule-backtick-blind

expansion rule misses backtick substitution.

### artifact-substitution-remedy-has-no-end-to-end-arm

untested end to end.

### readme-bin-roster-underived

no gate holds a kit README's bin/ tool roster.

### align-in-session-absorption-tier-unruled

operator-class; awaits a consult.

### push-account-selection-has-an-explicit-per-command-form

remedy probed, unranked.

### survey-locator-review-catches-after-loss

a gate here reopens a stated refusal.

### lead-agent-id-compaction-defense

each claim still wants its own probe.

### gap-capture-argv-prompt-friction

Capture arms take their prose as argv, so a filing carrying shell punctuation costs a permission decision; a `--from <path>` body arm is the candidate fix.

### docs-cmd-retired-path-blind-to-queue

`check-docs-cmd` assertion (C) misses a retired path cited from the queue, which is outside its manifest corpus and whose `<path>:<line>` token fails the path shape.

### local-only-files-write-back-untriggered

The consumer's local-only companion files (private brief, ops runbook) have read triggers but no write-back trigger, so shipped-unit forward memory and an out-of-tree state verifier drift until a consult audits them; owed are close and release-sweep template slots for both, and a retired-slug arm over plain code on the local-only globs.

### retired-citation-referent-rule

Whether a live queue entry should cite shipped mechanism by a stable anchor (a SPEC section, a gate name, a path) rather than a retired slug, and whether a check-queue-hygiene axis should hold that, is unruled; close's retired-block read corrects each instance inline meanwhile, as it did twice at preview-readiness' close.

### docs-liquid-literal-unseen

A balanced Liquid token a docs page means literally parses and renders blank, and neither check-docs-liquid-parse nor check-docs-render-fidelity sees the loss; no live page carries it, and the fix is a render-side assertion or a token scan outside raw blocks (site-kit/SPEC.md §check-docs-liquid-parse).

### spec-pointer-unstated-literal

Ported gate and emit modules carry spec: comments citing a section for a literal or a port note the section does not state, so a reader following the pointer finds no support for it; a crate-wide sweep would retag, delete or relocate each, and a new instance returns the entry.

### site-video-poster-rule

No rule holds a docs video to a local poster linking out, so a first embed adds a third-party request.

### install-smoke-sh-matrix

Three unix install-smoke legs in gates.yml are hand-copied jobs where a matrix over the roster's unix legs would hold them in step.

### worktree-memory-dir-key

`check-memory-off` derives the memory dir from the repository toplevel, so a linked-worktree session's memory may land where no scan reads if the harness keys that dir on a canonical working-copy root, a keying read from its bundle and never observed.

### manual-ops-door-subkey

the manual-operation meter keys every arm called through the gate binary's door as one key, split across the door's two spellings, so it cannot name a repeated arm; the deliverable is a door-aware sub-key owned by drift-kit/SPEC.md §The manual-operation meter or guard-kit/SPEC.md §scan-prompts.

### step-title-cite-unresolved

a citation naming a numbered step by its bold title, in RELEASING.md's procedure or lifecycle-kit/templates/lead.md, resolves under no gate, since check-spec-pointer and check-citation-link resolve the heading alone, so a reworded title strands every citing site with the battery green; the deliverable is a title-resolution arm on check-spec-pointer or the cited steps made headings, owned by canon-kit/SPEC.md §check-spec-pointer.

### kit-spec-arm-span-unresolved

A retired gate-binary arm cited in a kit SPEC code span resolves under no gate, since check-front-door-verbs reads the front-door pages alone; widening its arm resolution to the kit SPECs, with the history valves, would catch it.

### toolchain-pin-trails-stable

The Rust pin trails stable by more than one minor, and the tried move to 1.99.0 reddened the x86-64 glibc floor check (2.34 measured against the declared 2.39), so it waits on a floor-row or floor-rule decision that the audit roster's toolchain-pin class re-surfaces at release prep.

### cursor-muse-plugin-observed

Cursor and Muse Code's plugin/SPEC.md §The harnesses rows rest on vendor docs alone (skill load, Cursor's Bash-to-Shell hook mapping, Muse's hook payload) until a machine carrying either CLI turns them from read to run, and no build machine carries one.

### personal-workflow-export

No arm exports a developer's workflow commits off a vendored tree they do not own, so the workflow half of a personal adoption is stripped by hand before an upstream pull request.

### personal-one-kit-hooks

A personal install cannot take one kit's hooks alone or opt a worktree out.

### hook-double-registration

Nothing detects a hook registered both by the plugin and by hand.

### outbound-public-text-lint

No rule reads the body of an issue comment, review or release note an agent posts for leak patterns.

### reader-handback-head-line

No return contract names the commit a reviewing agent read.

### user-install-doctor-diff

The doctor and diff verbs read no user install.

### user-install-update-notice

A user install gets no update notice.

### tree-bound-hook-pages

Tree-bound hook arms have no docs/hooks page.

### powershell-verify-probe

The manual-install PowerShell attestation-verify block has not been run on a Windows host.

### exit-status-funnel-typing

Retype the knob-loader and walk::knob_* String error funnels onto exit::Fault so an unreadable knob file exits 3 and a malformed finder knob exits 2 as gate-sdk/SPEC.md §Output contract rules; dormant because no reader in or out of the tree is known to branch 2 against 3, and it returns on one that does.

### command-liveness-flags-fences

check-command-liveness asserts neither the flags after a verb nor a verb path inside a shell fence, each needing a grammar the verb list lacks (canon-kit/SPEC.md §check-command-liveness).

### path-names-manifest-names

the asking adopter retired its names lint on check-tree-terms (manifest and file contents) and check-path-names (paths), and no other consumer asks.

### backlog-verdict-plan-gate

A doctrine-kit check refusing an audit plan whose verdict lacks per-item evidence, design-pending on a plan grammar and home kit, dormant since no adopter ranks it.

### release-body-existing-compare

The release job's existing-Release branch, the byte-exact body compare and rewrite of installer/SPEC.md §The release body, has never run live; read its log on the next natural re-run of a tag's release job, never forcing one.

### brevity-kit-block-exemption

check-brevity cannot be exempted for an over-cap kit-written bullet inside an adopt block, since the marker line above is the block's begin marker and in-block edits revert.

### dispatch-write-rights-guard

A launch-time guard checking a dispatch's declared writes against the agent type's write rights, the mechanism half of the doctrine rule the typed sweep agents now hold by convention.

### decision-id-act-gate

A guard refusing an act on a declared subject unless it names an approved decision id; no adopter claims it since its asker re-ranked it to adopt later, and the withdrawn amendment and its open design points are recoverable from guard-kit/SPEC-decision-guard.md's history.

### heredoc-sh-escape-check

A sh stub written through a heredoc that echoes a backslash escape passes under a bash sh and fails under dash, unseen by check-shellcheck; a check over test-script heredocs or one dash-sh CI run of the gate-test suites would catch it, and no such stub recurred since its one 2026-12-07 hotfix.

### mutation-hunk-flag

evidence-kit has no check that every hunk of a declared mutation range sits behind its own named flag, the flag spelling a consumer pattern, so a hunk outside any flag ships active and its test control witnesses the wrong defect; one adopter asked, ranked it low and holds its own local check; owner evidence-kit/SPEC.md §Test controls, about half a build session.

### cache-ttl-writeless-request

A write-free request in the cache-TTL arm prices as recorded at both TTLs, understating 1h for a read-heavy type; carry the chain's last recorded TTL onto it or state the bias as the arm's honest limit (drift-kit/SPEC.md §The cache-TTL arm).

### identity-commit-kind-hook

check-identity's author and committer kinds are not read by an ordinary commit's pre-commit hook, so a commit carrying another ident passes unless the identity manifest is staged; the fix is a commit-msg-tier member or an always-selected trigger plus a Kind enum and a derived install-hooks roster (gate-sdk/SPEC.md §check-identity).

### published-post-immutability

No gate refuses an edit to a published release post under docs/posts/; registering check-append-only-rows over them waits on how its base resolves on a CI checkout.

### mutation-bound-setsid-escape

An expired mutation run signals only its own process group, so a descendant that calls setsid() survives the bound evidence-kit/SPEC.md §Surviving mutants states; spec rules stating the limit or reaping past it.

### run-validate-suite-bound

The validate runner bounds the mutation spawn but no suite spawn, so a hung suite holds the run and killing it loses every earlier suite's row; spec rules a per-suite bound or an incremental row write.

### bash-floor-rederive

The declared bash floor stays at 4.3 with no shipped construct forcing it; re-derive it under a bash 4.0 run and lower it across installer/SPEC.md §Requirements and its mirrors if the battery passes.

### init-derived-parity-declare

A registry init derives with check-gate-substrate-parity through --with-gate reds assertion I on the in-scope members it leaves out, since init writes no # unregistered: line for them.

### degraded-cell-cause-gate

No gate holds a bare n/a cell, one naming no cause, in a native arm's output, which DOCTRINE.md's A tool obtains what it can requires; the fix migrates the pinned cells and adds a source scan.

### drift-all-degraded-exit

drift-kit's report and its arms other than --cache-ttl exit 0 when every row degrades, which DOCTRINE.md's A tool obtains what it can calls a failure; spec re-rules the report's never-fails-a-session contract first.

### discard-exit-verb

A discard exit, a verb or done-line marker, that --emit queue-shipped and the close's peer-reply --landed step read as no landing, dormant since no entry has been discarded through the done exit since it was filed.

### docs-cochange-gate

canon-kit's check-docs-cochange, holding a documentation page to co-change with its source glob behind a Docs-Exempt trailer valve, dormant until an adopter reports with a repro a recurring miss the content recipe leaves.

### tree-terms-prune-retire

Retire the superseded GATE_SDK_TREE_TERMS_PRUNE_PATHS knob behind a Knob changes declaration and a supersessions task block, dormant until no known consumer binds it.

### configured-read-exit-sweep

Native reads of a required configured file that test is_file() refuse an unreached file at exit 2 where the output contract owes 3; about 79 sites, unread past eight.

### fault-message-allowed-form

No sweep has read whether the crate's exit-2 and exit-3 refusals name a form that would pass.

### command-liveness-tree-arming

This tree binds no flag or verb source for check-command-liveness, so a renamed arm keeps its old spelling in governed prose until a reader runs it.

### valve-reader-code-span-sweep

Readers outside the shared valve reader still take an exemption token written in inline code on markdown, so a line that documents one of those valves exempts itself.

### windows-config-hook-double-run

On Windows one commit may run a config-defined git hook twice where the gate binary also starts a chained prior hook through git hook run, seen on Linux alone and never on a Windows host, so a report from one or a Windows host to reproduce it on reopens it with a start that runs the chained directory's hook alone.

### header-reset-arm

Close resets the gap inbox and the release declarations to their contract header by hand, so an arm that does it is worth building once a mistyped reset loses a bullet.

## Done

