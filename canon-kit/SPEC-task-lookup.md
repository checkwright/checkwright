# SPEC amendment: task-lookup

Pairs `todo-liveness-resolver`. `check-todo-task-liveness` resolves a `TODO(task: <slug>)` marker against the queue file alone, so a consumer whose items live in its own tracker reads not-applicable and cannot adopt the delete-when-closed arm. This amendment adds a consumer lookup command as the second source of one shared task resolver, which both liveness gates read, the queue staying the default.

**What the tree does today**, each bullet with the probe that settled it:

- Both liveness gates read the queue at `CANON_KIT_QUEUE_FILE` through `spec::queue_present` and `spec::queue_slugs`, and nothing else answers a slug. Probe: `grep -n "queue_present\|queue_slugs\|knob_pub" native/src/gates/todo_task_liveness.rs native/src/gates/deprecation_task.rs`.
- Both read the slug off the line on one alphabet: a lowercase letter or digit, then lowercase letters, digits and `-`. Probe: `markers` in `native/src/gates/todo_task_liveness.rs` and `binding` in `native/src/gates/deprecation_task.rs`.
- A command knob is an argv spawned with no shell, and a reader appending an operand appends it after the argv's last element (canon-kit's §Layout and configuration, *The `CANON_KIT_*_CMD` knobs are command knobs*, and the knob-file contract it points at). Probe: `grep -n "appends it after the argv" -r --include=SPEC.md .`.
- The bounded spawn with captured output and a working directory is `proc::run_bounded_capture`, the one `check-command-liveness` takes for its verb command. Probe: `grep -n "run_bounded_capture" native/src/proc.rs native/src/gates/command_liveness.rs`.
- No knob name under `CANON_KIT_TASK_LOOKUP_` exists. Probe: `git grep -n "TASK_LOOKUP"` before this file was added, no hit.

**One resolver for both gates.** `check-deprecation-task` already takes its binding grammar and its queue resolution from `check-todo-task-liveness`, over the same adapter. A consumer whose tracker answers for one marker answers for the other, and a second knob, or the command on one gate alone, would make two resolvers of one binding.

**The id is appended, not templated.** The command-knob contract already places an operand after the argv's last element, so the lookup takes the slug the way every command knob takes an operand, and no knob carries a placeholder grammar of its own. The adopter's one-line wrapper puts the id where its tracker wants it.

**The class word is parsed now and read once.** Fixing `once` or `reusable` in the answer grammar now keeps a consumer's wrapper at one shape when a reader gating on the class arrives (the Deferred `scaffold-diff-arm`). This unit's reader is the stale finding, which names the class.

## What changes

### (1) The two lookup knobs {design-bearing} {user-facing: the queue entry's deliverable, a consumer command beside the queue-file default, opt-in; the lead's dispatch delegating the knob name, grammar and exit contract to this amendment}

**Not yet applied.** In canon-kit/SPEC.md §Layout and configuration, the knob list gains, directly after the `CANON_KIT_QUEUE_FILE` bullet:

> - `CANON_KIT_TASK_LOOKUP_CMD` — a command knob, default empty: the lookup command the task resolver spawns in place of the queue for `check-todo-task-liveness` and `check-deprecation-task` (§The shared spec adapters). `CANON_KIT_TASK_LOOKUP_TIMEOUT` — positive integer seconds bounding each lookup, default `10`.

In `native/src/knobs/canon_kit.rs`, the table gains `Row::indexed("CANON_KIT_TASK_LOOKUP_CMD", &[])` and `Row::scalar("CANON_KIT_TASK_LOOKUP_TIMEOUT", "10")` beside the queue row, and the validator refuses a timeout that is not a positive integer at exit 2, with a unit case on the command-liveness timeout's shape. In `native/src/gates/mod.rs`, both members' declared knob lists gain the two knobs.

### (2) The shared task resolver {design-bearing} {user-facing: the queue entry's deliverable, which fixed the answer line and that a failed or malformed answer exits 3}

**Not yet applied.** In canon-kit/SPEC.md §The shared spec adapters, the *Section grammar and queue resolution* bullet's sentence *`check-todo-task-liveness` and `check-deprecation-task` resolve a `task: <slug>` binding through it.* becomes *The task resolver's queue source reads it.*, and a bullet follows it:

> - **The task resolver** `task_resolver`, the one answer both liveness gates read for a `task: <slug>` binding: **live**, **closed** or **unknown**, with the item's class where its source carries one. It has two sources, and the queue is the default:
>   - **The queue** at `CANON_KIT_QUEUE_FILE`, through `queue_slugs`: a live slug is live, a done slug closed and any other unknown. It carries no class.
>   - **A lookup command**, `CANON_KIT_TASK_LOOKUP_CMD`, for a consumer whose items live in its own tracker. Set, it is the source, and no queue is read, a gate's queue operand included. The slug is appended after the argv's last element, so no shell parses it, and the binding grammar admits only lowercase letters, digits and `-`, so a batch-file wrapper on Windows receives no character its command processor interprets. It is spawned from the scan root with standard input null, once per distinct slug per process, at the first marker naming it, so a surface with no marker spawns nothing. It is killed at `CANON_KIT_TASK_LOOKUP_TIMEOUT` seconds with every process it started, under §check-command-liveness's tree kill.
>   - **The answer** is the command's standard output read as one line: the bytes before an optional final newline hold no newline, and split on ASCII whitespace they are `live` or `closed` followed by `once` or `reusable`, or `unknown` alone. A carriage return before the newline is whitespace, so a Windows wrapper's line reads. `once` marks an item for a one-time act, whose scaffolding goes when it closes; `reusable` marks any other.
>   - **A lookup that fails exits 3:** a command that cannot run, exits non-zero whatever it printed, outlives its bound, or prints output that is not UTF-8 or not one answer line. The message names the knob, the slug and what was read, and the run prints no findings, since a verdict over the markers resolved before the failure would read as coverage. An unknown item is an answer, never a failure: the wrapper exits 0 and prints `unknown`.

In code, `native/src/spec.rs` gains the resolver: opened once per run from the knobs and the gate's queue operand, answering `Live(class)`, `Closed(class)` or `Unknown` for a slug, caching each command answer by slug. The answer parser is a pure function with unit cases: each of the four two-word answers, `unknown`, a CRLF line, a trailing blank, an empty output, two lines, three words, `unknown once`, an unknown word and an uppercase `LIVE`. The spawn is `proc::run_bounded_capture` under `Program::consumer("CANON_KIT_TASK_LOOKUP_CMD", …)`.

### (3) `check-todo-task-liveness` resolves through it {design-bearing} {user-facing: the queue entry's deliverable: `closed` reds as stale and an unknown item as unresolved}

**Not yet applied.** In canon-kit/SPEC.md §check-todo-task-liveness:

- The first paragraph's first four sentences become the text below, and its closing sentence and citation stand:

  > Invariant: every `TODO(task: <slug>)` marker on a governed source resolves to a live task through the task resolver (§The shared spec adapters). A slug it reads as closed, a `Done` entry or a `closed` answer, is **stale**, the item having left the live pool while the marker did not, and one it does not know is **unresolved**, a typo or an unfiled task. Both redden, since a marker referencing nothing is a dangling forward reference, the source-side twin of a stale `blocked-by` tag.

- In the third paragraph, *and reads the queue through `CANON_KIT_QUEUE_FILE` with no new knob. The live/done split is the shared `queue_slugs` adapter (§The shared spec adapters).* becomes *and resolves each slug through the task resolver, whose source is the queue at `CANON_KIT_QUEUE_FILE` unless `CANON_KIT_TASK_LOOKUP_CMD` names a lookup command.* The sentence after it ends *through the same resolver* in place of *through the same adapter*. *An absent queue is an absent subject* opens *Under the queue source, an absent queue is an absent subject*, and the paragraph's exit-3 sentence gains *and a lookup that fails, on the resolver's terms*. The sentence naming `check-todo-task-liveness.test.sh` becomes: *`check-todo-task-liveness.test.sh` holds the non-file case and the lookup command's cases, since the pair runs under the queue source.*
- A paragraph follows the third:

  > **A stale finding names the class** a lookup answered, so a closed one-time item reads as scaffolding to delete. **Honest limits:** a lookup's verdict is the tracker's at run time. An item closing changes no tracked file, so a stored verdict does not move, as for §check-command-liveness's command, and a marker on it reds at the next run that reaches the gate. A run spawns once per distinct slug, so a surface binding many items pays that many lookups at each precommit run. An id the binding grammar cannot spell cannot be bound, so a consumer's wrapper maps its tracker's ids onto the grammar.

In `native/src/gates/todo_task_liveness.rs`, the queue reads give way to the resolver, the absent-queue clean line stays the queue source's, and the clean line names the source it resolved through. The pair is unchanged. `canon-kit/gate-tests/check-todo-task-liveness.test.sh` gains cases under a sandbox knob file whose command is a `bash` script answering by its last argument:

- `live once` passes, `closed once` reds naming the slug and `once`, and `unknown` reds as unresolved;
- two markers on one slug spawn once, counted by a file the script appends to;
- the absent queue with the command set reads no queue and passes on a `live` answer;
- a non-zero exit, a two-line answer, a one-word `live`, and a timeout under `CANON_KIT_TASK_LOOKUP_TIMEOUT = 1` each exit 3;
- an all-empty argv is no command, so the queue source answers;
- a timeout of `0` exits 2.

### (4) `check-deprecation-task` resolves through it {mechanical} {user-facing: the queue entry left whether this gate takes the resolver open for authoring; this amendment takes it, on the shared binding}

**Not yet applied.** In canon-kit/SPEC.md §check-deprecation-task's second paragraph, *over the same `queue_slugs` adapter (§The shared spec adapters), the same pruned comment surface and `CANON_KIT_QUEUE_FILE`, with no knob beyond the roster* becomes *through the same task resolver (§The shared spec adapters), over the same pruned comment surface, with no knob beyond the roster and the resolver's*. *An absent queue, with a roster set,* opens *Under the queue source, an absent queue, with a roster set,*, and the exit-3 list gains *a lookup that fails*.

In `native/src/gates/deprecation_task.rs`, the queue reads give way to the resolver, and a stale finding under the command names the class. `canon-kit/gate-tests/check-deprecation-task.test.sh` gains one case: under the lookup command, a marker whose slug answers `closed reusable` reds as stale.

### (5) The kit's surfaces name the second source {mechanical}

**Not yet applied.**

- `canon-kit/README.md`'s roster comment for `check-todo-task-liveness` becomes *resolves TODO(task:) slugs against the queue or a lookup command*.
- `.workflow/release-declarations.md` gains two Knob changes bullets, each an addition with its problem-and-probe field: `CANON_KIT_TASK_LOOKUP_CMD`, whose problem is that a tree tracking its items outside the queue could not resolve a task marker, and `CANON_KIT_TASK_LOOKUP_TIMEOUT`. Each probe is `none`, a knob no consumer meets until it sets the command.
- The consumer smoke stays as it is: it registers both gates at the zero-config default, which is the queue source, and the command's arms ride the bespoke tests. Probe: `grep -n "TASK_LOOKUP\|QUEUE_FILE" canon-kit/smoke/install.sh`, no hit.

**Inferred, cannot run before build:** both `.gate` descriptors keep their `couples=`, the command knob being read as a value rather than walked — `check-reads-couples` and `check-graph` decide it once the members read the knobs.

## Producers and consumers

- **The lookup command.** Producer: the consumer, by setting `CANON_KIT_TASK_LOOKUP_CMD` in its knob file; this repo sets none, so the queue source stays the live default here and the command's arms are reached by the bespoke tests. Consumers: the resolver (delta 2), spawning it per distinct slug, and the knob table's validator (delta 1).
- **The answer line.** Producer: the consumer's command. Consumer: the resolver's parser (delta 2). Fields: the state word is read by both gates at every marker, live passing and closed reddening as stale (deltas 3, 4); the class word is read at the stale finding, which names it (deltas 3, 4); `unknown` is read as unresolved.
- **The timeout.** Producer: the knob, defaulted. Consumer: the resolver's spawn bound.
- **Point 5.** The command source reads no queue, so a consumer setting it drops the queue from both gates' corpus. Neither reds on finding none: a surface with no marker is clean under either source, and the gates assert no count or floor. Under the queue source nothing narrows.

## Existing sections updated

Roster probe: `grep -n "queue_slugs\|CANON_KIT_QUEUE_FILE\|against the queue" canon-kit/SPEC.md canon-kit/README.md`; `grep -rln "queue_slugs\|queue_present" native/src`.

- `canon-kit/SPEC.md` §Layout and configuration's knob list (delta 1), §The shared spec adapters (delta 2), §check-todo-task-liveness (delta 3), §check-deprecation-task (delta 4), and its docs mirror (all deltas).
- `native/src/knobs/canon_kit.rs` and `native/src/gates/mod.rs` (delta 1).
- `native/src/spec.rs` (delta 2).
- `native/src/gates/todo_task_liveness.rs` and `canon-kit/gate-tests/check-todo-task-liveness.test.sh` (delta 3).
- `native/src/gates/deprecation_task.rs` and `canon-kit/gate-tests/check-deprecation-task.test.sh` (delta 4).
- `canon-kit/README.md` and its docs mirror, and `.workflow/release-declarations.md` (delta 5).

## Retired spellings

- None — the queue source stays under its knob and no name is retired.

## Definition of Done

- [ ] **Causal completeness** — every point of canon-kit/SPEC.md §The causal-completeness check holds for each new state, event, interface and obligation.
- [ ] **Instruction surfaces: instruction only** — the merged sections state the resolver and its exits; the grounds above stay in history.
- [ ] **Merged with no information lost** — §check-todo-task-liveness and §check-deprecation-task read as one document with §The shared spec adapters.
- [ ] **Amendment deleted** — this file removed on merge; none remain for the component (`ls canon-kit/SPEC-*.md`).
- [ ] **Removals propagated** — `## Retired spellings` holds.
- [ ] **Entry moved** — `todo-liveness-resolver` moves to Done at the merge, a stage before the drain stage.
- [ ] **Gaps filed** — cross-component gaps discovered during the work filed as debt tasks (a build-time causal gap is resolved that session, not deferred).
