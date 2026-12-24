# SPEC amendment: a foreign audit reads the commit its caller names

Amends **delegation-kit/SPEC.md** §The foreign-vendor run for queue entry `foreign-run-chosen-commit`, so that a headless review can judge a branch's commit while the adapters, the knobs and the commands stay those of the checkout it is started from.

**Stage decisions:**

- **The entry's contract stands whole.** Two of its facts were wrong or incomplete when run, and deltas 1, 3 and 5 say how each is met.
- **A relative adapter program is the clone's copy today.** Run 2026-12-24 on a scratch repository: with the adapter's program word `scripts/a.sh`, the committed script ran and not the edited one in the checkout, since the adapter's working directory is the clone. With `--commit`, the commit under review would then supply its own adapter. A bare name did the same where `PATH` held a relative or an empty entry. Delta 3 refuses both under the option. The words after the program stay a stated limit.
- **Refused, not resolved elsewhere.** Resolving the word against the checkout would move every adapter in use with a relative program. A script that finds its repository from its own path would then point the vendor at the caller's live checkout, where the runner checks nothing. So a run without `--commit` keeps its program word, and a run with it fails (lead decision, 2026-12-24).
- **A shallow checkout loses more commits than the entry says.** Run the same day: a clone of a shallow repository carries its branches, its tags and its `HEAD`. A commit held only by a remote-tracking ref or by `FETCH_HEAD`, which is how a CI job fetches a branch, does not arrive. Giving it a local branch cures that. A full repository carries any commit it holds, one on no ref included.
- **The default takes the same path.** `HEAD` is resolved where a named commit is, so one rule states when resolution happens and what its failure reads.

## What changes

### (1) `--commit <rev>` names the commit an audit reads {mechanical} {user-facing: lead decision, 2026-12-24, accepting the entry's contract as a whole}

The invocation gains `[--commit <rev>]` after `[--key <key>]`. §The foreign-vendor run gains, ahead of the numbered steps (**Not yet applied**):

> **The commit.** A clone run reads one commit of the run repo, the repository the arm is started in: `HEAD`, or in `audit` mode the one `--commit <rev>` names. The executor resolves `<rev>^{commit}` there, last among the pre-spawn checks and before the budget read. The answer must be one full object name. Anything else fails the run as `FAILED (commit: <why>)` at exit 2 with `budget=-`, and nothing is written. The run uses the resolved id from there on, so a branch that moves during the run changes nothing.
>
> - **Why audit alone.** A sweep's patch is applied to the caller's own checkout, and one made against another commit need not fit it.
> - **Why before the budget read.** A commit that does not exist is the caller's defect, found like every other before a window is read or a directory made.
> - **Why one full name.** Git answers some spellings, such as an exclusion `^main`, with exit 0 and something other than a commit's name.

An empty operand is a shape refusal, and so is `--commit` beside `--workspace`, `--mode sweep`, `--budget` or `--preflight`. The malformed-argv paragraph, §The keyed verdict's sentence on the options `--budget` refuses, and the exit 2 list each gain it in place (**Not yet applied**). The exit 2 list and the verdict line's list of runs that print `budget=-` gain the unresolved commit and delta 3's refused program.

**What moves for a run without the option.** In a repository whose `HEAD` names no commit yet, the run fails as `commit: …` with `budget=-`, where it failed as `clone: …` after a budget read and with a run directory made. The exit is 2 either way.

### (2) The clone stands at the resolved commit {mechanical} {user-facing: lead decision, 2026-12-24, as delta 1}

Step 1's opening sentence reads (**Not yet applied**): "A no-checkout clone of the toplevel that copies its objects (`--no-hardlinks`), checked out detached at the run's commit (**The commit.**), under the run's directory as `tree/`, with its `origin` remote removed." The rest of the step stands. The session record's `base=` is that commit, and a resume runs in the kept clone as it does today.

### (3) A named commit never supplies the adapter's program {design-bearing} {user-facing: lead decision, 2026-12-24, that config never comes from the reviewed commit and that a run without the option is unchanged}

§The foreign-vendor run gains, after **The commit** (**Not yet applied**):

> **A named commit supplies no program.** The adapters, every other knob and every consumer command come from the run repo as it stands on disk, and the consumer commands spawn from its toplevel. An adapter spawns from the clone, so a relative program word runs the clone's copy. Without `--commit` that is the caller's own committed `HEAD`. With it, the commit under review would choose the program, so the run fails as `FAILED (program: <why>)` at exit 2 with `budget=-`, before the commit is resolved, and nothing is written. The check reads the program word of the adapter's open form, and of its resume form where it has one, with the tokens known at the open substituted. It fails on:
>
> - a path that is not absolute;
> - a name, where a relative or empty `PATH` entry comes before the first absolute entry that holds it, or where no absolute entry holds it and `PATH` has a relative or empty one;
> - an absolute path, written in the word or found on `PATH`, under the run's own directory.
>
> `<why>` names the knob and the word, and the remedy: an absolute path, or a name that an absolute `PATH` entry supplies first.
>
> - **Why a relative `PATH` entry fails unread.** It is searched from the clone. The run repo may lack the file where the reviewed commit holds it, so looking there would answer for the wrong tree.
> - **Why it fails rather than taking the checkout's file.** A script that finds its repository from its own path would then send the vendor to the caller's live checkout, which no shape check compares.
> - **Why `--commit HEAD` fails too.** The rule follows the option and not its value, so a schedule's outcome does not turn on which commit its branch names.

**A resume holds to the same rule.** `session.txt` gains `chosen=<yes|->` after `base=`: `yes` where the open named its commit, and `-` otherwise. A line without the field reads as `-`, which is sound, since no build without the field had the option. Step 4 of §The foreign-vendor run gains the field, and §Resuming a session gains, among the failures before the spawn (**Not yet applied**):

> Where the session records `chosen=yes`, the form's program word is checked as the open checked it (§The foreign-vendor run, **A named commit supplies no program**), before the budget read. A failure is `FAILED (program: <why>)`: the session stays open, the turn does not advance and no report rotates.

Both checks are needed. The open's keeps a turn from being spent on a session that cannot resume. The resume's covers a knob or a `PATH` changed since, because the form is read again at each turn.

**A run without the option is untouched by this delta.** Its program word resolves as it does today, on an open, a resume and a workspace run. §The host preflight's honest limit on a relative word therefore stands as it reads.

### (4) The run and resume lines name the commit {mechanical} {user-facing: lead decision, 2026-12-24, as delta 1, the minor version included}

- Both lines gain `commit=<id|->` as their last field, after `sent=` on the run line and after `patch=` on the resume line. The three places that spell a form gain it in place: **The verdict line**, §Resuming a session and §The line contract (**Not yet applied**).
- The value is the commit's full object name in lowercase hex. On the run line it reads `-` for a workspace run and wherever the run failed before the commit resolved. On the resume line it is the session's `base`, and `-` where no session was read. A run that failed or paused after the commit resolved still names it.
- Its reader is the caller, which records which commit a verdict judged, and which would otherwise have to resolve a moving branch name a second time.
- The contract is `1.1.0`, by the rule that a field added immediately before the arrow raises the minor. The close line gains no field and carries the new version. The value list gains `commit`.
- All twelve goldens take the version and ten the field, the two close goldens excepted. `run-workspace.txt` and the two config goldens show `-`.

### (5) The honest limits {mechanical}

The section's limits gain (**Not yet applied**):

> - **What a reviewed commit can still reach.** A vendor's program may load instruction or settings files it finds in its working directory, which are the reviewed commit's (inferred: no vendor's program was run). An adapter for commits the caller does not trust turns that off in its argv where the vendor allows it.
> - **An adapter's later words.** Only the program word is checked. An adapter spelled as an interpreter and a relative script, such as `sh scripts/a.sh`, runs the clone's script, since the kit cannot tell a path among a program's arguments. So does a program that starts another through a relative `PATH` entry, or a link the caller made into the clone. **With `--commit` naming a commit the caller does not trust, this lets that commit run its own code as the adapter, outside any confinement the vendor's program would have set.** Such an adapter names every script by an absolute path, and its `PATH` holds absolute entries alone.
> - **An absolute path into the run repo.** A script there that finds its repository from its own path sends the vendor to the live checkout, which the shape check does not compare. An adapter script takes its working directory as the tree to read.
> - **A shallow run repo.** A clone of one carries its branches, its tags and its `HEAD`. A commit held only by a remote-tracking ref or by `FETCH_HEAD` resolves and then fails as `FAILED (clone: <why>)`, with the commit named on the line. A local branch at that commit, or a full fetch, cures it.

**A clone run is unchecked** says today that a clone holds committed state "the caller's own gates already judged". That clause reads (**Not yet applied**): "A clone holds committed state, which for the caller's own `HEAD` its gates have already judged and for a commit `--commit` names they may not have, and the adapter's working directory there is the clone, so no record of files sent is written to check."

### (6) Usage text, tests and the declaration {mechanical}

- The usage row, the arm's usage text and the kit README's list carry the option. The foreign-run bullet of `delegation-kit/templates/agent-execution.md` says the run sees committed state only, `HEAD` or the commit an audit names with `--commit`.
- In-crate tests:
  - An audit at an older commit, a tag, an abbreviated id and a commit on no ref returns that commit's file content, and `commit=` names its full id.
  - `nosuch`, a blob, a tree, a range, `^main` and an unborn `HEAD` each fail as `commit: …` with `commit=-` and `budget=-`, with no scratch directory made and no producer run.
  - A paused run and a failing adapter each name the commit, and a resumed turn names its session's.
  - Each shape refusal of delta 1.
  - With `--commit`, each of these fails as `program: …` with `commit=-` and `budget=-`, with no scratch directory made and neither the producer nor the adapter run: a relative path in the open form, one in the resume form alone, one under `--commit HEAD`, and a name behind a relative and behind an empty `PATH` entry whose file only the reviewed commit holds.
  - With `--commit`, an absolute path runs, and so does a name an absolute `PATH` entry supplies ahead of a relative one. An absolute path under the run's directory fails.
  - A session opened with `--commit`, whose resume form is then edited to a relative path, fails as `program: …` with the turn, the report and the session unchanged, and resumes once the form is put back.
  - Without `--commit`, a relative program word runs the clone's copy, where the checkout holds an edited one, on an open and a resume, and a workspace run takes the workspace's.
  - `session.txt` reads back `chosen=`, and a line without it reads as `-`.
  - In a shallow repository, a commit under a remote-tracking ref alone fails as `clone: …`, and one under a local branch runs.
- The goldens are edited to the bytes their failing comparison prints.
- `.workflow/release-declarations.md` gains, in the building commit, bullets for:
  - the new option, saying that it refuses an adapter with a relative program, with the remedy, that a run without it keeps its program, and that an adapter's later words are the caller's to make absolute;
  - the contract's `1.1.0`, with no action owed by a reader that splits by key;
  - delta 1's changed reason in a repository with no commit.

## Producers and consumers

- **`--commit`.** Producer: the caller, a scheduler or a session. Consumer: the executor's resolution and its clone.
- **`commit=`.** Producer: the line's renderer, from the resolved id or the session's `base`. Consumer: the caller that records what was judged.
- **The program check.** Producer: one function over a program word, `PATH` and the run's directory. Consumers: the open, for both forms, and the resume.
- **`chosen=`.** Producer: the open that writes `session.txt`. Consumer: the resume's program check.
- **Reader roster.** From `git grep` over the tree for `foreign-run`, `sent=` and the contract version:
  - lifecycle-kit's host protocol, audit roster and lead template start runs or quote the whole line, and none splits it by position, so they are unchanged;
  - gate-sdk/SPEC.md's program list names `git` for the clone already and is unchanged;
  - the published release posts name the first version as history.
- **Red condition.** Today `--foreign-run <adapter> <prompt-file> --commit HEAD~1` is refused as an unrecognized option. An adapter whose program is `scripts/a.sh` runs the clone's copy, so the option built without delta 3 runs the reviewed commit's.

## Existing sections updated

- `delegation-kit/SPEC.md` §The foreign-vendor run — the invocation, the two new paragraphs, step 1, step 4's `session.txt` fields, the verdict line and its `budget` list, the exit 2 list, the malformed-argv paragraph and the limits (deltas 1 to 5).
- `delegation-kit/SPEC.md` §Resuming a session — the program check, the line's form and the field's source (deltas 3 and 4).
- `delegation-kit/SPEC.md` §The line contract — the two forms, the version, the value list and the goldens (delta 4).
- `delegation-kit/SPEC.md` §The keyed verdict — the options `--budget` refuses (delta 1).
- `delegation-kit/SPEC.md` §Layout and configuration — the adapter and resume knobs' bullets, each pointing at the program check (delta 3).
- `delegation-kit/SPEC.md` §Testing — the run, session and line-contract cases (delta 6).
- `delegation-kit/README.md` — the option in the command list (delta 6).
- `delegation-kit/templates/agent-execution.md` — the foreign-run bullet (delta 6).
- `native/src/emit/foreign_run.rs` — the parse, the resolution, the clone, the program check at the open and the resume, the session record, both renderers, the version and tests (deltas 1 to 4 and 6).
- `native/src/proc.rs` — the program check's `PATH` walk, beside the walks it shares its candidates with (delta 3).
- `native/src/runner.rs` — the usage row and text (delta 6).
- `native/tests/foreign_workspace.rs` — the assertions that end a line at `sent=` (delta 4).
- `native/tests/foreign_stop.rs` — any line it compares (delta 4).
- `docs/contracts/foreign-run/v1/` — the goldens (delta 4).
- `.workflow/release-declarations.md` — the bullets (delta 6).
- `.workflow/surface-ceiling.txt` — a re-stamp where the SPEC outgrows its ceiling (deltas 1 to 5).
- `docs/delegation-kit/SPEC.md` — the SPEC's mirror, regenerated by the command its freshness gate prints, with any other generated page that carries the README, the template or the usage text (deltas 1 to 6).

## Retired spellings

- `detached at the committed` — prose (delta 2). It stands in the SPEC and its mirror, and leaves both.
<!-- retired-spelling-exempt: the published release posts name the version their release shipped -->
- `contract=1.0.0` — prose (delta 4). It stands in the goldens and the arm's tests, and leaves both. The published posts keep it.

## Definition of Done

- [ ] **Causal completeness** — every point of canon-kit/SPEC.md §The causal-completeness check holds for the option, the two fields and the program check.
- [ ] **Merged with no information lost** — step 1 and the unchecked-clone limit are re-phrased in place, none appended beside the text it corrects.
- [ ] **Behaviour pinned** — every case of delta 6 passes, and each golden byte-compares.
- [ ] **No program from a named commit** — with the program check removed, delta 6's refusal cases fail, on the open and on the resume.
- [ ] **No move without the option** — delta 6's relative-program cases without `--commit` pass on the code before this change and after it.
- [ ] **Declared** — the three bullets land in the building commit.
- [ ] **Entry moved** — `foreign-run-chosen-commit` moved to Done in a stage before the drain stage.
- [ ] **Amendment deleted** — this file removed on merge (`ls delegation-kit/SPEC-*.md`).
- [ ] **Removals propagated** — each retired spelling is left only where its bullet says.
- [ ] **Gaps filed** — cross-component gaps found during the work filed through `--emit file-gap`.
