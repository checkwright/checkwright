# SPEC amendment: supersession

Pairs `declared-supersession-gate`. doctrine-kit/DOCTRINE.md's *A unit deletes what it leaves behind* is enforced by convention. Dead-code tooling finds only unreachable code, so a superseded path still wired beside its replacement survives every sweep. This amendment adds a declaration of what a unit supersedes and a canon-kit gate, `check-supersession`. The gate reds each declared subject still present once the task the subject is bound to resolves closed through the task resolver. It spans canon-kit and doctrine-kit, so it sits at the root.

**What the tree does today**, each bullet with the probe that settled it:

- The task resolver answers `Live`, `Closed` or `Unknown` for a slug, from the queue or from `CANON_KIT_TASK_LOOKUP_CMD`. Two gates read it, `check-todo-task-liveness` and `check-deprecation-task`. Probe: `grep -rn "TaskResolver::open" native/src`.
- Under the queue source, a slug cleared from the done section at close resolves `Unknown`. The resolver reads live and done slugs only. Probe: `resolve` in `native/src/spec.rs`, and queue-kit/SPEC.md §The queue-edges arm's *the close's clearing*.
- No gate reads a declared supersession. `## Retired spellings` holds a literal only while its amendment is on disk, and only against that amendment's roster (canon-kit/SPEC.md §check-amendment-retired-spelling). Probe: `git grep -n -i "supersed" -- '*/SPEC.md'`. The only hits are prose uses.
- The tracked-tree corpus with a history-bearing exclusion is `corpus` in `native/src/gates/amendment_retired_spelling.rs`, over `listing::tracked` and `CANON_KIT_RETIRED_SPELLING_EXCLUDE`. This repo sets that knob to the queue, the ruling record, `.workflow/*` and `*/gate-tests/*`. Probe: `bash gate-sdk/bin/run-gates.sh --emit knob-values CANON_KIT_RETIRED_SPELLING_EXCLUDE`.
- No knob under `CANON_KIT_SUPERSESSION_` exists. Probe: `git grep -n "SUPERSESSION_"`, before this file was added, no hit.
- Rule 45's *Enforced by* is `convention.`, followed by the sentence *What a change superseded, whether an entry contradicts a direction, and whether a revision reached its giver leave nothing a check reads.* Probe: `grep -n "What a change superseded" doctrine-kit/DOCTRINE.md`.

**The declaration is the subject, and nothing is inferred.** The gate never guesses what a change made dead. A unit names each subject it supersedes when it plans the change, and the gate proves each one gone. A heuristic would red on code the toolchain's own unused-code check already owns, and would miss a path still wired beside its replacement, the case the rule names. Unused-code detection stays each toolchain's, run as a consumer gate. The kit has no dead-code knob.

**Armed by the task, not by the commit.** A subject is present by design while its unit is in flight. The resolver's `closed` answer is the event that makes the subject's presence a defect. Under the queue source, that is the move to the done section at the merge. Under a lookup command, it is the tracker's close.

**An unknown task arms its subjects.** Under the queue source, the close clears a done slug, and after that the slug resolves `Unknown`. Reading unknown as pending would disarm every declaration at the next close. Reading it as a finding would force the record's deletion and drop the guard against a subject coming back. Reading it as armed keeps the guard for as long as the block stands. A typo in a live task's slug arms that block early, and the red names the unresolved slug.

**A later deletion is the same bind to a later item.** A subject that goes at a step after its unit closes is bound to that step. Examples are a backup a forward-only install removes at its next run, or a table dropped after a soak. The step is an item the resolver answers. A consumer whose step is no tracker item answers it through its lookup command, which maps any id its wrapper chooses.

## What changes

### (1) The declaration file and its knobs {design-bearing} {user-facing: the scope lead decision of 2026-12-07 — a declaration with each subject bound to the task whose close arms it, opt-in adoption}

**Not yet applied.** In canon-kit/SPEC.md §Layout and configuration, the knob list gains, after the `CANON_KIT_TASK_LOOKUP_CMD` bullet:

> - `CANON_KIT_SUPERSESSION_FILE` — the supersession record `check-supersession` reads, a path, default empty: the gate asserts nothing until it is set (§check-supersession). `CANON_KIT_SUPERSESSION_PROBE_CMD` — a command knob, default empty: the probe for a subject kind the gate does not build in. `CANON_KIT_SUPERSESSION_PROBE_TIMEOUT` — positive integer seconds bounding each probe, default `10`.

The `CANON_KIT_RETIRED_SPELLING_EXCLUDE` bullet's first clause becomes *array of globs, default empty: tracked paths held out of `check-amendment-retired-spelling`'s reconciliation corpus and `check-supersession`'s spelling corpus.* The rest stands. A history-bearing surface carries a superseded spelling legitimately for either gate.

In `native/src/knobs/canon_kit.rs`, the table gains these rows:

- `Row::scalar("CANON_KIT_SUPERSESSION_FILE", "")`;
- `Row::indexed("CANON_KIT_SUPERSESSION_PROBE_CMD", &[])`;
- `Row::scalar("CANON_KIT_SUPERSESSION_PROBE_TIMEOUT", "10")`.

The validator refuses a probe timeout that is not a positive integer at exit 2, with a unit case on the lookup timeout's shape.

### (2) `check-supersession` {design-bearing} {user-facing: the scope lead decision of 2026-12-07 — built-in kinds for a tracked path, a literal spelling, and a branch or worktree, armed by the bound task's close through the task resolver}

**Not yet applied.** canon-kit/SPEC.md gains a section after §check-deprecation-task:

> ### check-supersession
>
> Invariant: every subject the supersession record declares is gone once the task it is bound to resolves closed. A unit names in the record what it supersedes, when it plans the change. The gate proves each subject gone and infers none. Code no declaration names is the toolchain's unused-code check's, run as a gate of the consumer's own.
>
> **The record** is the file `CANON_KIT_SUPERSESSION_FILE` names, UTF-8 text read line by line. A blank line separates blocks, and a line whose first non-blank character is `#` is ignored. Each block opens with a `task: <slug>` line, in the binding grammar of §check-todo-task-liveness. One or more subject lines follow:
>
> ```
> task: <slug>
> <kind>: <subject>
>   deleted-by: <slug>
> ```
>
> - `<kind>` matches `[a-z][a-z0-9-]*`. `<subject>` is the rest of the line after `: `, trimmed and non-empty, and read verbatim.
> - An indented `deleted-by: <slug>` line binds the subject line above it to a later item in place of the block's task. That item is a step after the unit's close, such as a backup a later install removes.
> - A line off this grammar is refused at exit 2, naming the file and the line.
>
> **A subject is armed** when its binding resolves through the task resolver (§The shared spec adapters) as closed or unknown. Its binding is its `deleted-by` item where it has one, else the block's task. A live binding leaves the subject pending, since a superseded path stands by design while its unit is in flight. Unknown arms because the queue source forgets a slug once the close clears it, and a pending read would disarm the record at every close. A slug that never existed arms too, and the finding names it unresolved.
>
> **An armed subject still present is a finding.** The built-in kinds, each probed from the repository's toplevel:
>
> - `path` — a tracked path, a file or a directory: present while `git ls-files` lists anything at or under it, matched literally.
> - `spelling` — a literal: present while a tracked file carries it, byte for byte. The corpus is the tracked tree less the record itself, the amendment set (`CANON_KIT_AMENDMENT_GLOB`), and `CANON_KIT_RETIRED_SPELLING_EXCLUDE`, the history-bearing surfaces.
> - `branch` — a branch name: present while `refs/heads/<name>` or any `refs/remotes/<remote>/<name>` exists.
> - `worktree` — a path, absolute or relative to the toplevel: present while `git worktree list` names a worktree there.
>
> Any other kind is the consumer's: a database table, a CLI verb on a deployed host, a file outside the tree. The gate spawns `CANON_KIT_SUPERSESSION_PROBE_CMD` for it, with the kind and the subject appended as two operands after the argv's last element. It runs under the resolver's spawn terms: no shell, standard input null, the toplevel as working directory, killed with every process it started at `CANON_KIT_SUPERSESSION_PROBE_TIMEOUT` seconds. It is spawned once per armed subject and never for a pending one. Its standard output is one line, `present` or `gone`, and a carriage return before the newline is whitespace. A probe that cannot run, exits non-zero, outlives its bound, or prints anything else exits 3, naming the knob, the kind and the subject. A consumer kind with no probe configured is refused at exit 2 naming the knob, since an unprobed subject would read as gone.
>
> **The finding** is `<record>:<line>: <kind> <subject> is still present — <slug> <closed|unresolved>`. A spelling also names its first surface as `<path>:<line>`, and a closed task under a lookup command names its class. The clean line counts the blocks, the subjects armed and gone, and the subjects pending, so a record whose every task is in flight reads as such, not as coverage.
>
> **Exit 2:** the record set and naming no file, on gate-sdk/SPEC.md §Output contract's split, a malformed line, a consumer kind with no probe, a non-positive timeout, or no task source: the queue source with nothing at the queue path and no lookup command. The liveness gates read an absent queue as an absent subject, but here the record is the subject and the consumer named it, so a record no source can arm is refused rather than read clean. **Exit 3:** an unreadable record, a queue path naming anything but a file, a lookup or a probe that fails, and a `git` that cannot list. A failure prints no findings, as the resolver's does. **Empty knob:** the clean line names the disarmed state, and the descriptor declares `# armed-by: CANON_KIT_SUPERSESSION_FILE` (gate-sdk/SPEC.md §The install disposition).
>
> **Honest limits.** The record proves what it names, so a subject left out stays the review's. A remote branch is read from the clone's remote-tracking refs, so one deleted upstream reads present until a fetch prunes it. A block stays a guard until a consumer deletes it. Its subjects reaching gone discharges nothing, so a subject coming back reds again.
>
> *Additive extension, not taken:* an arm reading a commit range for an item the resolver classes `once`, which reds source or tests the range adds with no `TODO(task: <item>)` marker, so scaffolding for a one-time act cannot land unmarked. It would read the same resolver and the same class word.
>
> **Declared by `check-supersession.gate`, dispatching to the binary.** `precommit` tier, trigger `*`, since a spelling can come back in any tracked file. Born native. Its `good/`+`bad/` pair is its oracle:
>
> - `bad/` declares, under a done slug, a tracked path still present and a spelling still carried. It also has a `deleted-by` subject whose item is done and whose spelling survives.
> - `good/` declares a done slug whose path and spelling are gone, a live slug whose subject stands pending, and a `deleted-by` subject whose item is live.
>
> `check-supersession.test.sh` holds what the pair cannot spell: the branch and worktree kinds, the probe command's answers, failures and bound, an unknown slug arming, a lookup-command source, and each exit-2 refusal.

In code, `native/src/gates/supersession.rs` holds the record parser as a pure function with unit cases:

- a block of each kind, and a `deleted-by` binding;
- a comment, and a trailing blank;
- an indented line with no subject above it;
- a subject line before any `task:`, and a `task:` with no subject;
- a kind off the grammar, and an empty subject;
- a slug off the binding grammar.

The gate opens `spec::TaskResolver` once, with no queue operand, and resolves each distinct binding once. It reads paths through `listing::tracked`. It reads spellings by running `git grep -F -n -z` over the corpus, which comes from `amendment_retired_spelling`'s `corpus` once that is moved into `spec.rs` as a shared adapter. It reads branches with `git for-each-ref` and worktrees with `git worktree list --porcelain`. The probe answer parser is a pure function with unit cases: `present`, `gone`, a CRLF line, an empty output, two lines, and an unknown word. The spawn is `proc::run_bounded_capture` under `Program::consumer("CANON_KIT_SUPERSESSION_PROBE_CMD", …)`. `native/src/gates/mod.rs` registers the member, declaring the three knobs, `CANON_KIT_RETIRED_SPELLING_EXCLUDE`, `CANON_KIT_AMENDMENT_GLOB`, and the resolver's `CANON_KIT_QUEUE_FILE`, `CANON_KIT_TASK_LOOKUP_CMD` and `CANON_KIT_TASK_LOOKUP_TIMEOUT`. `canon-kit/checks/check-supersession.gate` carries `# install: zero-config`, `# armed-by: CANON_KIT_SUPERSESSION_FILE` and a `couples=` naming each of those knobs.

### (3) The resolver names its third reader {mechanical}

**Not yet applied.** In canon-kit/SPEC.md §The shared spec adapters, the task resolver bullet's opening *the one answer both liveness gates read for a `task: <slug>` binding* becomes *the one answer both liveness gates and §check-supersession read for a slug*. The lookup command's clause *at the first marker naming it, so a surface with no marker spawns nothing* becomes *at the first binding naming it, so a run reading no binding spawns nothing*. Two further sites name the readers. The `CANON_KIT_TASK_LOOKUP_CMD` bullet in §Layout and configuration reads *for `check-todo-task-liveness`, `check-deprecation-task` and `check-supersession`* in place of its two-gate list. The sentence in §check-todo-task-liveness reading *The `task: <slug>` binding is one grammar both liveness gates share* reads *…one grammar the liveness gates and §check-supersession share*.

### (4) Rule 45 names the gate {mechanical}

**Not yet applied.** In doctrine-kit/DOCTRINE.md rule 45, *A unit deletes what it leaves behind*, the *Enforced by* paragraph becomes:

> *Enforced by:* `check-supersession` for what a unit declares it supersedes ([canon-kit/SPEC.md](../canon-kit/SPEC.md) §check-supersession): each subject is held gone once its task closes. *Enforcement-first* ranks removing a duplicate above gating it, and this rule makes a unit's own leavings its own to remove. What a change superseded without declaring it, whether an entry contradicts a direction, and whether a revision reached its giver leave nothing a check reads.

The sibling unit `cleanup-audit-classes` edits this paragraph again, against the text above. Build lands this delta first.

### (5) This repo adopts the gate {mechanical}

**Not yet applied.**

- `scripts/gates.list` registers `check-supersession` beside `check-deprecation-task`.
- `scripts/canon-config.knobs` sets `CANON_KIT_SUPERSESSION_FILE = .workflow/supersessions.txt`.
- That file is created with a `# contract: canon-kit/SPEC.md §check-supersession` header and one block for each supersession this set lands:
  - `task: run-annotation-reader` with `spelling: check-runs/<job id>/annotations`, the close binding's hand read, which the arm replaces;
  - `task: runner-wall-clock-cap` with `spelling: Why output growth and not wall time`, the stall bound's grounds bullet, which that unit rewrites;
  - `task: silent-config-drop` with `spelling: as the meter counts it`, the statistics view's clause.

Each is pending while its task is live and arms when the task moves to Done. `.workflow/*` is in this repo's spelling exclusion, so the record's own lines are out of the corpus twice over.

### (6) The kit's surfaces name the gate {mechanical}

**Not yet applied.**

- `canon-kit/README.md`'s gate roster gains `check-supersession` after `check-deprecation-task`, commented *needs a supersession record (each declared subject gone once its task closes)*.
- `canon-kit/smoke/install.sh`'s registered list gains `check-supersession` in order. At the zero-config default, the empty knob, it prints its disarmed clean line.
- `.workflow/release-declarations.md` gains these bullets, each carrying its Problem and Probe fields:
  - Under New and tightened gates, `` `check-supersession` `` — new. Problem: what a unit superseded had no check, and dead-code tooling misses a path still wired beside its replacement. Probe: none, since the gate is disarmed until a record is named, so nothing to do.
  - Under Knob changes, `CANON_KIT_SUPERSESSION_FILE`, `CANON_KIT_SUPERSESSION_PROBE_CMD` and `CANON_KIT_SUPERSESSION_PROBE_TIMEOUT`, one bullet each, `— new`. Each probe is none: a knob no consumer meets until it adopts the gate.
  - Under Knob changes, a bullet for `CANON_KIT_RETIRED_SPELLING_EXCLUDE`, which now holds paths out of `check-supersession`'s spelling corpus too. Its probe is none, since a consumer's existing value keeps its meaning.

## Producers and consumers

- **The record.** Producer: the consumer, a unit's planning session writing a block for each supersession it plans. This repo writes `.workflow/supersessions.txt` (delta 5). Consumers: the gate's parser (delta 2), per field:
  - `task` and `deleted-by` are read by the resolver at arming;
  - `kind` is read at probe dispatch;
  - `subject` is read by the kind's probe and named in the finding.
- **The arming event.** Producer: the task resolver's answer for a binding. That answer is a queue move to the done section, a close's clearing, or the tracker's answer under a lookup command. Consumer: the gate, which probes armed subjects only.
- **The probe command.** Producer: the consumer, by setting `CANON_KIT_SUPERSESSION_PROBE_CMD`. This repo declares built-in kinds only and sets none, so the command's arms are reached by the bespoke test. Point 1 holds for the knob through that test and through any adopter declaring a kind of its own. Consumers: the gate's spawn and its answer parser (delta 2), and the knob validator (delta 1).
- **The probe answer.** Producer: the consumer's probe. Consumer: the gate. `present` reds an armed subject and `gone` clears it.
- **Point 5.** Delta 1 widens what `CANON_KIT_RETIRED_SPELLING_EXCLUDE` reaches. It narrows the spelling corpus of the new gate only, and the gate reds on a present subject, never on finding none. Its count line asserts no floor. `check-amendment-retired-spelling` reads the knob as before.
- **Point 6.** The record this repo seeds holds three subjects. Each one's satisfying value is its spelling gone from the corpus once its task closes. Probe: `git grep -n -F -e "Why output growth and not wall time" -e "check-runs/<job id>/annotations" -e "as the meter counts it" -- ':!docs/' ':!SPEC-*.md'`. The hits are gate-sdk/SPEC.md, `.claude/commands/close.md` and drift-kit/SPEC.md, which are the three sibling amendments' own update targets. The docs mirrors regenerate.

**Inferred, cannot run before build:** — the gate is unbuilt, so neither oracle can read the descriptor yet.

- `check-reads-couples` and `check-graph` accept the descriptor's `couples=` as the knob list above.
- The member's observed walk roots match its declaration. The corpus is a `git ls-files` listing beside a record read, which `check-amendment-retired-spelling` declares the same way.

## Existing sections updated

Roster probe: `grep -n "both liveness gates\|RETIRED_SPELLING_EXCLUDE\|TASK_LOOKUP_CMD" canon-kit/SPEC.md`; `grep -n "What a change superseded" doctrine-kit/DOCTRINE.md`; `grep -rln "TaskResolver" native/src`.

- `canon-kit/SPEC.md` §Layout and configuration (deltas 1 and 3), the new §check-supersession (delta 2), §The shared spec adapters and §check-todo-task-liveness (delta 3), and its docs mirror (all deltas).
- `native/src/knobs/canon_kit.rs` (delta 1).
- `native/src/gates/supersession.rs`, `native/src/gates/mod.rs`, `native/src/spec.rs`, `native/src/gates/amendment_retired_spelling.rs`, `canon-kit/checks/check-supersession.gate`, `canon-kit/gate-tests/check-supersession/`, `canon-kit/gate-tests/check-supersession.test.sh` (delta 2).
- `doctrine-kit/DOCTRINE.md` and its docs mirror (delta 4).
- `scripts/gates.list`, `scripts/canon-config.knobs`, `.workflow/supersessions.txt` (delta 5).
- `canon-kit/README.md` and its docs mirror, `canon-kit/smoke/install.sh`, `.workflow/release-declarations.md` (delta 6).
- The projections the new gate and files move, each regenerated by its freshness gate's printed command (docs/generated-projections.md): `docs/enforcement.md` and the `docs/value.md` rollup that joins it, and `docs/check-graph.html` (deltas 2 and 5).

## Retired spellings

- None — every delta adds a name, and the one paragraph rewritten (delta 4) retires no spelling a tree surface carries.

## Definition of Done

- [ ] **Causal completeness** — every point of canon-kit/SPEC.md §The causal-completeness check holds for each new state, event, interface and obligation.
- [ ] **Instruction surfaces: instruction only** — the merged section states the record, the arming and the kinds; the grounds above stay in history.
- [ ] **Merged with no information lost** — §check-supersession reads as one document with §The shared spec adapters and §Layout and configuration.
- [ ] **Amendment deleted** — this file removed on merge (`ls SPEC-*.md`).
- [ ] **Removals propagated** — `## Retired spellings` holds.
- [ ] **Entry moved** — `declared-supersession-gate` moves to Done at the merge, a stage before the drain stage.
- [ ] **Gaps filed** — cross-component gaps discovered during the work filed as debt tasks (a build-time causal gap is resolved that session, not deferred).
