# SPEC amendment: one task lookup command for every gate that resolves a slug

Amends **gate-sdk/SPEC.md**, **canon-kit/SPEC.md**, **evidence-kit/SPEC.md** and **lifecycle-kit/SPEC.md** for queue entry `task-id-source`, so that a tree whose work lives in its own delivery tool keeps no stand-in queue file for `check-gate-exemption-tasks`, `check-evidence-baseline` and `check-finding-classes`.

**Stage decisions:**

- **The command's contract moves to gate-sdk/SPEC.md.** Four kits read it once this lands, and a tree may vendor evidence-kit or lifecycle-kit without canon-kit. gate-sdk is the kit every tree carries, and it already owns the queue-file knob the others derive from.
- **Each gate keeps its own mapping of an answer to a verdict.** The three read liveness differently, so the shared contract says what an answer means and each gate's section says what it does with one.
- **A slug the grammar refuses is never spawned with.** Two of the three gates take any word as a slug. The refusal keeps the promise that no shell or command processor receives a character it interprets.

## What changes

### (1) `GATE_SDK_TASK_LOOKUP_CMD` and its bound {mechanical} {user-facing: lead decision, 2026-12-24, for the knob and its empty default}

gate-sdk/SPEC.md §Layout and configuration gains, after `GATE_SDK_QUEUE_FILE` (**Not yet applied**):

> - `GATE_SDK_TASK_LOOKUP_CMD` (command knob, default empty): the command that answers whether a task is live, read in place of the queue file by the gates that resolve a task slug (§The task lookup command). `GATE_SDK_TASK_LOOKUP_TIMEOUT` (default `10`): positive integer seconds bounding each lookup, any other value refused at exit 2 naming the knob.

The command is an indexed row, one argv element per line, and the bound a scalar the gate-sdk table validator checks.

### (2) The contract gets one section {design-bearing}

gate-sdk/SPEC.md gains a section after §The exemption-width policy (**Not yet applied**):

> ### The task lookup command
>
> **A lookup command answers for one task slug, for a consumer whose items live in its own tracker.** `GATE_SDK_TASK_LOOKUP_CMD` names it for every reader, and a kit whose own command knob derives from it may name another. Set, it is the source, and no queue is read, a gate's queue operand included; an argv of empty elements alone is no command.
>
> - **The spawn.** The slug is appended after the argv's last element, so no shell parses it. The command starts in the reading gate's scan root, the working directory where the gate takes none, with standard input null. It runs once per distinct slug per process, at the first binding naming it, so a run reading no binding spawns nothing. It is killed at its timeout with every process it started (canon-kit/SPEC.md §check-command-liveness's tree kill).
> - **What a slug may hold.** Lowercase letters, digits and `-`, not opening with `-`, so a batch-file wrapper on Windows receives no character its command processor interprets. A reader whose own grammar admits any other word answers **unknown** for it and spawns nothing, and its finding says the word is no task slug. A tracker whose ids are spelled otherwise is mapped to this grammar by the wrapper.
> - **The answer** is the command's standard output read as one line: the bytes before an optional final newline hold no newline, and split on ASCII whitespace they are `live` or `closed` followed by `once` or `reusable`, or `unknown` alone. A carriage return before the newline is whitespace, so a Windows wrapper's line reads. `once` marks an item for a one-time act, whose scaffolding goes when it closes; `reusable` marks any other. Only canon-kit's readers use the class.
> - **A lookup that fails exits 3:** a command that cannot run, exits non-zero whatever it printed, outlives its bound, or prints output that is not UTF-8 or not one answer line, no output included. The message names the knob the reader read, the slug and what was read, and the run prints no findings, since a verdict over the slugs resolved before the failure would read as coverage. An unknown item is an answer, never a failure: the wrapper exits 0 and prints `unknown`.
>
> **Its readers.** `check-gate-exemption-tasks` (§check-gate-exemption-tasks), `check-evidence-baseline` (evidence-kit/SPEC.md §check-evidence-baseline), `check-finding-classes` (lifecycle-kit/SPEC.md §check-finding-classes), and canon-kit's task resolver through its own knob (canon-kit/SPEC.md §The shared spec adapters). Each names in its own section what it does with an answer. A gate that reads the queue for anything but one slug's liveness, such as its iteration header or its whole set of live slugs, takes no lookup, since one answer cannot serve it.

In canon-kit/SPEC.md §The shared spec adapters, the resolver's three sub-bullets on the command, the answer and the failure become one (**Not yet applied**):

> - **A lookup command**, `CANON_KIT_TASK_LOOKUP_CMD`, bounded by `CANON_KIT_TASK_LOOKUP_TIMEOUT`, under gate-sdk/SPEC.md §The task lookup command, whose answer carries the item's class.

§check-scaffold-marker's reference to the resolver's spawn terms cites that section too.

### (3) canon-kit's knobs derive from gate-sdk's {mechanical} {user-facing: lead decision, 2026-12-24, that they derive as the queue-file knobs do}

The bullet in canon-kit/SPEC.md §Layout and configuration reads (**Not yet applied**):

> - `CANON_KIT_TASK_LOOKUP_CMD` — the lookup command the task resolver spawns in place of the queue for `check-todo-task-liveness`, `check-deprecation-task`, `check-supersession` and `check-scaffold-marker` (§The shared spec adapters); default `GATE_SDK_TASK_LOOKUP_CMD`'s value. Set empty, it keeps those four on the queue under a gate-sdk command. `CANON_KIT_TASK_LOOKUP_TIMEOUT` — positive integer seconds bounding each lookup and each `CANON_KIT_SCAFFOLD_ITEM_CMD` run; default `GATE_SDK_TASK_LOOKUP_TIMEOUT`'s value.

A tree that sets the canon-kit knob alone keeps today's verdicts everywhere: its four gates read its command, and the three new readers read the queue. A tree that sets the gate-sdk knob moves all seven at once, `check-supersession` and `check-scaffold-marker` where they are armed. A canon-kit message names the canon-kit knob whichever of the two supplied the command, since that is the value the gate read.

### (4) `check-gate-exemption-tasks` {mechanical} {user-facing: lead decision, 2026-12-24, as delta 1}

The one live-slug map becomes one resolver, and all three annotations still go through it. In the first invariant bullet, *live* gains its second source, and the two later bullets read "resolves through the same source" (**Not yet applied**):

> `# until: <slug>` is temporary and must resolve to a live task: the slug of an **entry heading** in the queue file's New Features / Technical Debt / Deferred sections, one per entry, never every slug-shaped token in it, or under `GATE_SDK_TASK_LOOKUP_CMD` a slug that command answers `live` for (§The task lookup command). `closed` and `unknown` are both violations, and the finding says which.

|Configuration|What the gate does|
|---|---|
|No command, a queue file|as today|
|A command, with or without a queue file|the command answers, and the queue is not opened|
|No command, no queue file|as today: every binding is a violation at exit 1|

Under a command the finding's reason reads `does not resolve to a live task (<answer> by GATE_SDK_TASK_LOOKUP_CMD (<argv0>))`, in place of the words on Done and the queue path. The help line says the hold is dropped when the task closes. The clean line's `<n> live task slug(s)`, a count of the queue, becomes `resolved through GATE_SDK_TASK_LOOKUP_CMD (<argv0>)`. A tree with no annotation in scope spawns nothing, and one with no annotation at all stays not applicable.

### (5) `check-evidence-baseline` {mechanical} {user-facing: lead decision, 2026-12-24, as delta 1}

The liveness bullet reads (**Not yet applied**):

> - **Blocking-slug liveness** — every `fail`/`ignore` slug resolves to a live task or a permanent marker. The task source is the queue file, or `GATE_SDK_TASK_LOOKUP_CMD` where it is set (gate-sdk/SPEC.md §The task lookup command). A closed task is stale and red: a slug present only under the `EVIDENCE_KIT_DONE_SECTION` heading, or one the command answers `closed` for. A slug the source does not know is red. A permanent marker is matched first and never looked up.

|Configuration|What the gate does|
|---|---|
|No command, a queue file|as today|
|A command, with or without a queue file|the command answers, and neither the queue nor the queue operand is opened|
|No command, no queue file|as today: every slug that is no permanent marker is red at exit 1|

Under a command the stale finding reads `blocking slug '<slug>' is a closed task by GATE_SDK_TASK_LOOKUP_CMD (<argv0>) — stale; promote the scenario or repoint the slug`, and the unknown one names that source where the queue path stood. §Baseline manifest's sentence on what a slug resolves to, and the step of §check-evidence-manifest's baseline move that files the blocking task, say a live task and leave the source to this section.

### (6) `check-finding-classes` {mechanical} {user-facing: lead decision, 2026-12-24, as delta 1}

§The finding-class ledger's `task` line, the invariant and the slug-reader bullet take the second source (**Not yet applied**):

> - **The slug reader.** A `task` slug resolves to a live or a closed task, through the shared queue adapter reading `LIFECYCLE_KIT_QUEUE_FILE`, or through `GATE_SDK_TASK_LOOKUP_CMD` where it is set (gate-sdk/SPEC.md §The task lookup command). A closed task passes, since a landed fix still answers its class; only an unknown slug is a fault. The source is read, and the tracked set listed, only when a record names a `task` or a `rule`.

|Configuration|What the gate does|
|---|---|
|No command, a queue file|as today, a live or a done slug passing|
|A command, with or without a queue file|`live` and `closed` pass and `unknown` is a fault at exit 1; the queue is not opened|
|No command, no queue file|as today: exit 2 once a record names a `task`|

Under a command the fault names the command where the queue path stood. The fail-closed bullet's clause on an absent queue file is bounded to a run with no command, and gains exit 3 on a lookup that fails.

### (7) The crate {mechanical}

- `native/src/spec.rs` splits the command source out of `TaskResolver` as one type, opened with the command knob's and the timeout knob's names, so its messages name the knob the calling gate read. It answers unknown with no spawn for a word outside the slug grammar. `TaskResolver` holds that type or the queue, and its callers and messages do not change.
- The three gates open it on the gate-sdk knobs, and keep their present queue read where it answers that no command is set. So their verdicts and bytes with none set are the present code's.
- The two canon-kit rows become derived, an indexed and a scalar one, with the gate-sdk names as their inputs.
- Each of the three registry rows declares both knobs, and a `?` requirement naming the command, so `--needs` prints one more line for each.
- Each of the three descriptors couples `knob:GATE_SDK_TASK_LOOKUP_CMD`, so an edit to a tracked wrapper the argv names re-fires the gate.

### (8) Tests and the declaration {mechanical}

- Each gate's `.test.sh` drives a stub command with no queue file: a live, a closed and an unknown slug to that gate's verdict, a wrapper that exits non-zero, one past a one-second bound, one printing nothing and one that does not exist, each at exit 3 with no finding printed. One case sets a command beside a queue that would answer otherwise, and shows the command deciding. One holds a word outside the grammar, and shows no spawn through a marker the stub would write.
- `check-evidence-baseline`'s suite shows a permanent marker never looked up, and `check-gate-exemption-tasks`' drives each of its three annotations.
- The knob tables' tests hold the two derivations, a canon-kit knob set empty under a gate-sdk command, and the refused timeouts.
- Every present case of the three suites and of canon-kit's four passes unedited.
- `.workflow/release-declarations.md` gains, in the building commit, a bullet: the two knobs with their defaults, the canon-kit knobs' derived defaults, and the finding, clean and `--needs` lines that change, with no action owed at the defaults. No verdict tightens for a tree that sets nothing.

## Producers and consumers

- **The knobs.** Producer: a consumer's gate-sdk knob file; the kit's default is empty. Consumers: the three gates, and the four canon-kit gates through the derived defaults.
- **The answer.** Producer: the consumer's command. Consumers: `live`, `closed` and `unknown` at each gate's verdict (deltas 4, 5 and 6). The class word's readers are `check-scaffold-marker`, and `check-todo-task-liveness` in a stale finding; the three new readers ignore it, and a line without it is still refused, so one wrapper serves all seven.
- **Red condition.** No corpus narrows. With nothing set no run changes verdict. With a command set, a red moves with the source: a slug live in the queue and closed in the tracker reds, which is the ask.
- **Reader rosters.** The three gates came from scope's survey of `native/src/gates` and `native/src/spec.rs` in `.workflow/survey-record.md`. The knobs' readers came from `git grep TASK_LOOKUP` over the tree.
- **Honest limits.** A run over many distinct slugs costs one spawn each, up to the bound each, so a slow tracker slows the commit hook. A lookup asks the tracker as it is now, so a run over an old commit is judged by today's answers.

## Existing sections updated

- `gate-sdk/SPEC.md` §Layout and configuration — the two knobs (delta 1).
- `gate-sdk/SPEC.md` §The task lookup command — the new section (delta 2).
- `gate-sdk/SPEC.md` §The exemption-width policy — the paragraph on a `task:` slug's liveness, which stays true, checked at merge (delta 4).
- `gate-sdk/SPEC.md` §The non-gate arm — the paragraph on gates that spawn a consumer's command names the three (deltas 4, 5 and 6).
- `gate-sdk/SPEC.md` §check-gate-exemption-tasks — the three invariant bullets, the arm paragraph and the tests (deltas 4 and 8).
- `canon-kit/SPEC.md` §Layout and configuration — the lookup bullet and the item command's bound (delta 3).
- `canon-kit/SPEC.md` §The shared spec adapters — the resolver's sub-bullets (delta 2).
- `canon-kit/SPEC.md` §check-scaffold-marker — the spawn-terms reference and the arming sentence, which reads the derived value (deltas 2 and 3).
- `evidence-kit/SPEC.md` §Baseline manifest — the slug sentence (delta 5).
- `evidence-kit/SPEC.md` §check-evidence-manifest — the first step of a baseline move (delta 5).
- `evidence-kit/SPEC.md` §check-evidence-baseline — the liveness bullet and the tests (deltas 5 and 8).
- `lifecycle-kit/SPEC.md` §The finding-class ledger — the `task` line (delta 6).
- `lifecycle-kit/SPEC.md` §check-finding-classes — the invariant, the slug reader, fail-closed, the tests and the couples (deltas 6, 7 and 8).
- `native/src/spec.rs` — the command source (delta 7).
- `native/src/gates/gate_exemption_tasks.rs` — the resolver and its lines (delta 4).
- `native/src/gates/evidence_baseline.rs` — the resolver and its lines (delta 5).
- `native/src/gates/finding_classes.rs` — the resolver and its line (delta 6).
- `native/src/gates/mod.rs` — three rows (delta 7).
- `native/src/knobs/gate_sdk.rs` — two rows and the bound's check (delta 1).
- `native/src/knobs/canon_kit.rs` — two derived rows (delta 3).
- `gate-sdk/checks/check-gate-exemption-tasks.gate` — the couple (delta 7).
- `evidence-kit/checks/check-evidence-baseline.gate` — the couple (delta 7).
- `lifecycle-kit/checks/check-finding-classes.gate` — the couple (delta 7).
- `gate-sdk/gate-tests/check-gate-exemption-tasks.test.sh` — the cases (delta 8).
- `evidence-kit/gate-tests/check-evidence-baseline.test.sh` — the cases (delta 8).
- `lifecycle-kit/gate-tests/check-finding-classes.test.sh` — the cases (delta 8).
- `docs/domain-model.md` — the Queue row: a lookup command may replace the queue for every reader it names (deltas 3, 4, 5 and 6).
- `docs/` — the SPEC mirrors and the graph pages, regenerated by the commands their freshness gates print (all deltas).
- `.workflow/release-declarations.md` — the bullet (delta 8).
- `.workflow/surface-ceiling.txt` — a re-stamp where a SPEC outgrows its ceiling (all deltas).

The roster came from `git grep` over the tree for `TASK_LOOKUP`, for the three gates' names and for `live queue`.

## Retired spellings

- None — no name leaves; canon-kit's two knobs keep theirs and change only their default.

## Definition of Done

- [ ] **Causal completeness** — every point of canon-kit/SPEC.md §The causal-completeness check holds for the two knobs and the answer.
- [ ] **Instruction surfaces: instruction only** — no template, agent definition or shim is touched.
- [ ] **Merged with no information lost** — the lookup contract stands once, in gate-sdk/SPEC.md, and canon-kit's resolver points at it.
- [ ] **Nothing set, nothing moved** — the three suites' present cases pass unedited, and a run of the three gates over this tree prints the bytes it printed.
- [ ] **A failure is never an answer** — every failing-command case of delta 8 exits 3 in all three gates with no finding printed.
- [ ] **Declared** — the bullet lands in the building commit.
- [ ] **Entry moved** — `task-id-source` moved to Done in a stage before the drain stage.
- [ ] **Amendment deleted** — this file removed on merge (`ls SPEC-*.md`).
- [ ] **Removals propagated** — nothing is retired.
- [ ] **Gaps filed** — cross-component gaps found during the work filed through `--emit file-gap`.
