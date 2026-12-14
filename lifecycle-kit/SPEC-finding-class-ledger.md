# SPEC amendment — a finding-class ledger whose count past a threshold forces a disposition

A recurring finding reaches this kit's machinery only as a queue entry's `[recurrence:]` array, which counts re-filings of one entry. An adopter whose findings recur by **class**, such as a kind of review comment landing at different locations, has no entry to stamp and counts by hand. This amendment adds an adopter-written ledger of dated findings by class, a committed record of the dispositions that answer a class, and a native gate that holds the ledger's grammar and, past a configured count, the class's disposition. Every knob ships off or inert, so a consumer that keeps no ledger sees nothing.

## What changes

### (1) The ledger, the disposition record and their knobs {design-bearing} {user-facing: six new knobs, the ledger path defaulting empty, under which nothing reads either file}

lifecycle-kit/SPEC.md gains a section, **The finding-class ledger**, after §The disposed-findings record (**Not yet applied**):

> **The ledger** is the consumer's file, named by `LIFECYCLE_KIT_FINDING_LEDGER_FILE`, written by whoever records a finding. Its first line is a `# contract:` header citing this section, and every later non-blank line is one finding, four tab-separated fields:
>
> ```
> <YYYY-MM-DD> TAB <class> TAB <location> [TAB <note>]
> ```
>
> The date is calendar-valid, by the shared queue adapter's strict calendar-date test (`queue::is_calendar_date`, queue-kit/SPEC.md §The shared queue adapters), the one `check-disposed-findings` reads. The class matches `[a-z][a-z0-9-]*`, and where `LIFECYCLE_KIT_FINDING_CLASSES` is set, names one of its members. The location is non-empty text naming where the finding landed, and is never resolved, since a finding's location is history the tree may no longer hold. A fourth field, when present, is non-empty. Lines need not be in date order.
>
> **The disposition record** is `.workflow/finding-dispositions.txt` (knob `LIFECYCLE_KIT_FINDING_DISPOSITION_FILE`), a committed `.txt` in the workflow directory (gate-sdk/SPEC.md §The workflow directory). Its first line is
>
> ```
> # contract: lifecycle-kit/SPEC.md §The finding-class ledger — <YYYY-MM-DD> <class> rule <file>|task <slug>|discard <reason> — <note>
> ```
>
> and every later non-blank line is one disposition. It has three kinds:
>
> - `rule <file>` names the tracked file that now holds the class, such as a gate or a doctrine line. The file must be tracked.
> - `task <slug>` names the queue entry filed to answer the class. The slug must name a live entry or one in the done section, through the shared queue adapter's slug lists (`queue::live_slugs` over the sections `Sections::with_done()` names, and `queue::done_slugs`), the pair `check-task-conservation` and `check-queue-slug-liveness` combine, so it is a slug reader beside the gates that resolve a task slug. The gate declares the `QUEUE_KIT_*` section knobs those lists read.
> - `discard <reason>` records that the class is not worth answering, the reason running to the ` — ` separator and non-empty.
>
> The note after ` — ` is non-empty. The class follows the ledger's class rule. A disposition **covers every finding of its class dated on or before its own date**, so a class's count restarts after its newest disposition. No kind harvests the findings it covers: the ledger keeps them. The record is written by hand at close (§templates/stages/), in close's commit, the first record seeding the header byte for byte. It takes normal merge semantics, since a `task` record is rewritten when its task lands, on §The disposed-findings record's ground.
>
> **The count.** A class's count is its findings dated after its newest disposition, and, where `LIFECYCLE_KIT_FINDING_WINDOW_DAYS` is a number `n`, dated no earlier than `n` days before the **ledger's newest date**. The anchor is the ledger, never the clock, so the verdict is a function of the committed files and a ledger nobody writes never ages a count away. A class whose count reaches `LIFECYCLE_KIT_FINDING_THRESHOLD` is **held**: it owes a disposition.
>
> **Close surface.** A consumer setting the ledger knob owes a `close-surface: <ledger-path> advisory` declaration on a surface its `LIFECYCLE_KIT_CLOSE_SURFACE_GLOBS` reach (§The close-surface roster), without which the ledger reaches no derived roster. `advisory` is the kit's declaration because under the default `advise` mode nothing forces the disposition. A consumer binding `block` may declare `forced=lifecycle-kit/SPEC.md §The finding-class ledger` instead, on a manifest surface, since its gate is then the forcing function. The kit writes neither, because the ledger's path is the consumer's. The disposition record is no close surface, on §The disposed-findings record's ground: close writes it and reads it, and it has no backlog.
>
> **Honest limit.** A count is only as sound as the class its writer chose. A finding recorded under a near-synonym class counts toward neither class's hold, and a closed `LIFECYCLE_KIT_FINDING_CLASSES` fixes the spellings but not the judgment. This is the limit the `[recurrence:]` tag carries (§The committed gap inbox), at the grain of a class.

§Layout and configuration gains six bullets after `LIFECYCLE_KIT_RECURRENCE_THRESHOLD` (**Not yet applied**):

> - `LIFECYCLE_KIT_FINDING_LEDGER_FILE` — the consumer's finding-class ledger (§The finding-class ledger); **default empty**, which leaves the ledger, the disposition record and `check-finding-classes` inert, on `LIFECYCLE_KIT_RULING_RECORD`'s ground: a kit default would assert every adopter keeps one.
> - `LIFECYCLE_KIT_FINDING_DISPOSITION_FILE` — the committed disposition record; default `${GATE_SDK_WORKFLOW_DIR:-.workflow}/finding-dispositions.txt`, a kit default on `LIFECYCLE_KIT_DISPOSED_FILE`'s ground, since the kit's close step mints it.
> - `LIFECYCLE_KIT_FINDING_CLASSES` — array of class names; default empty, which admits any name in the class grammar. Set, it is the closed class set. The table validator refuses a member off `[a-z][a-z0-9-]*` and a repeated member, at exit 2.
> - `LIFECYCLE_KIT_FINDING_THRESHOLD` — positive integer or `off`; default `3`. A stated policy on `LIFECYCLE_KIT_RECURRENCE_THRESHOLD`'s posture, sized as that knob is: a third incidence is a pattern. `off` holds no class and leaves the grammar checks. The validator refuses any other value at exit 2.
> - `LIFECYCLE_KIT_FINDING_WINDOW_DAYS` — positive integer or `off`; default `off`, which counts every finding after the newest disposition. The validator refuses any other value at exit 2.
> - `LIFECYCLE_KIT_FINDING_MODE` — `block` or `advise`; default `advise`. Under `advise` a held class is printed and the gate passes; under `block` it reds. The validator refuses any other value at exit 2.

- **Why a ledger and not a queue entry per class.** A class recurs at locations no entry names, and an entry per class written before the class is held would grow the deferred pool by every class ever seen. The ledger holds findings, and the queue receives a class only when a `task` disposition files one.
- **Why a disposition restarts the count.** A held class owes one answer. Counting from zero after it asks whether the answer held, which is the question a second hold should raise.
- **Why advise by default.** A new consumer's first ledger may already hold classes past the threshold. Under `block` its first commit with the ledger would red on history it had not yet answered, so blocking is the consumer's choice once it has dispositioned its backlog (doctrine-kit/DOCTRINE.md, Policy-as-choice).

### (2) `check-finding-classes` holds the grammar, the class set and the hold {design-bearing} {user-facing: a new native gate, `install: on-surface`, armed by the ledger knob}

lifecycle-kit/SPEC.md gains a gate section, **check-finding-classes**, beside §check-disposed-findings (**Not yet applied**):

> Invariant: the ledger and the disposition record each open with their `# contract:` header and every later non-blank line is in its grammar (§The finding-class ledger). Every `rule` file is tracked, every `task` slug resolves as a live or done queue entry, every class is in the class set where one is configured, and under `block` no class is held.
>
> - **Red** names the file, the line and the field for a grammar fault, in either mode. A malformed line drops out of a count silently, so the grammar is never only advised, on §check-disposed-findings' ground.
> - **The hold** names the class, its count, the threshold, the window (`off` or `n days to <newest date>`) and the remedy: append a disposition for the class to the record, as `rule <file>`, `task <slug>` or `discard <reason>`. Under `advise` the same line is printed as an advisory and the gate passes.
> - **Inert** while `LIFECYCLE_KIT_FINDING_LEDGER_FILE` is empty, reporting not applicable. A set ledger path that does not exist is a refusal at exit 2, naming the knob. An absent disposition record reads as one holding no disposition.
> - **Install.** The member is `install: on-surface` and declares `# armed-by: LIFECYCLE_KIT_FINDING_LEDGER_FILE` (gate-sdk/SPEC.md §The install disposition), so `doctor` names the unarmed state.
> - **The slug reader.** A `task` slug resolves through the shared queue adapter, so a later task-liveness source re-sources it with the other slug readers.
> - **Not asserted.** A location is never resolved. A disposition for a class no ledger line names is admitted, since a class may be answered before it is first recorded.

- **One gate, not a gate and an emit arm.** The close step runs the gate, whose advisory under `advise` names every held class, the one read the step needs. A printing arm sharing the parser would be a second reader with no consumer the gate does not serve, so none ships. One is filed if a reader appears.

### (3) Close dispositions every held class {design-bearing} {user-facing: the close template gains a step and renumbers its later steps, so a consumer that copied it re-takes it}

lifecycle-kit/templates/stages/close.md gains a step after step 4, the roster sweep, and the later steps renumber (**Not yet applied**):

> 5. **Disposition the finding-class ledger**, where `LIFECYCLE_KIT_FINDING_LEDGER_FILE` names one (lifecycle-kit/SPEC.md §The finding-class ledger). Run `check-finding-classes` with `--only` and disposition every class it holds. Append one record per class to the disposition record: `rule <file>` where a tracked file now holds the class, `task <slug>` where you file a deferred entry to answer it, or `discard <reason>`. Then rewrite each `task` record whose slug sits in the done section as the `rule <file>` the task landed, or a `discard`, before Done is cleared. A ledger holding no class is a clean disposition and says so in one line.

The step sits after the roster sweep, which reads the ledger's row, and before the moot sweep, which clears Done. Every citation of a renumbered step moves with it: `.claude/commands/close.md`'s brevity-pass reference (`step 11` becomes `step 12`) and queue-kit/SPEC.md's moot-sweep reference (`step 5` becomes `step 6`).

### (4) §The committed gap inbox points at the class-grain limit {mechanical}

The recurrence judgment paragraph's closing sentence is followed by (**Not yet applied**): "A finding that recurs by class rather than by entry is counted on the finding-class ledger, under the same limit (§The finding-class ledger)."

### (5) Tests {mechanical}

- **A fixture pair** for `check-finding-classes`: `good/` holds a ledger, a disposition record covering a class past the threshold, a `rule` naming a tracked file and a `task` naming a live slug; `bad/` holds a class past the threshold with no disposition under `block`.
- **Scenario cases** in `lifecycle-kit/gate-tests/check-finding-classes.test.sh`: each grammar fault in each file; an untracked `rule` file; a `task` slug resolving nowhere; a class outside a configured set; the count restarting after a disposition dated on a finding's own date; the window anchored to the ledger's newest date; `advise` passing with the hold printed; an empty ledger knob inert; a missing ledger refused at exit 2.
- **Unit tests** in `native/src/knobs/lifecycle_kit.rs` for the validator's refusals.

## Producers and consumers

- **The ledger.** Producer: the consumer, by hand or by its own tooling. Consumers: `check-finding-classes`, close's step 5, and the close-surface roster through the consumer's declaration.
- **The disposition record.** Producer: close's step 5, by hand. Consumers: `check-finding-classes`'s count and its rule, slug and class checks.
- **The knobs.** Producer: the consumer's lifecycle-kit knob file. Consumers: the table validator, the gate, the close step's read of the ledger path, and the knob roster.
- **Red conditions on the narrowing.** The gate's corpus is new, and the default ledger path is empty, so no existing verdict moves. A consumer setting the ledger meets grammar reds at once, and holds only under `block`.

## Existing sections updated

- `lifecycle-kit/SPEC.md` — §Layout and configuration's knob roster (delta 1); the new §The finding-class ledger (delta 1); the new §check-finding-classes (delta 2); §The committed gap inbox (delta 4).
- `lifecycle-kit/templates/stages/close.md` — the new step 5 and the renumbering (delta 3).
- `.claude/commands/close.md` — the binding's brevity-pass step reference (delta 3).
- `queue-kit/SPEC.md` — §The roadmap-lag arm's citation of close's moot-sweep step (delta 3).
- `lifecycle-kit/checks/check-finding-classes.gate`, `lifecycle-kit/gate-tests/check-finding-classes/{good,bad}/`, `lifecycle-kit/gate-tests/check-finding-classes.test.sh` — the member, its pair and its scenarios (deltas 2, 5).
- `native/src/gates/finding_classes.rs`, `native/src/gates/mod.rs` — the gate and its registry row with its declared knobs (delta 2).
- `native/src/knobs/lifecycle_kit.rs` — six rows, the validator and its unit tests (deltas 1, 5).
- `lifecycle-kit/smoke/` — registers the member beside its `on-surface` siblings (delta 2).
- `docs/lifecycle-kit/SPEC.md`, `docs/queue-kit/SPEC.md`, `docs/check-graph.html` and the knob-roster projection — regenerated by their owning commands, as `docs/generated-projections.md` rosters them (all deltas).

The roster is from `grep -rn "LIFECYCLE_KIT_DISPOSED_FILE\|check-disposed-findings" --include=*.md --include=*.rs --include=*.gate --include=*.sh --include=*.knobs .`, the nearest precedent's footprint, over the tree at the spec stage's entry.

## Retired spellings

- None — every name is new.

## Definition of Done

- [ ] **Causal completeness** — every point of canon-kit/SPEC.md §The causal-completeness check holds for the six knobs, the two files and the gate.
- [ ] **Merged with no information lost** — each addition re-phrases the canonical-spec text it refines rather than appending to it.
- [ ] **Amendment deleted** — this file removed on merge (`ls lifecycle-kit/SPEC-*.md`).
- [ ] **Removals propagated** — none declared, and none made.
- [ ] **Battery and suites** — `bash gate-sdk/bin/build-native.sh`, the full battery green, and the lifecycle-kit fixture suite run.
- [ ] **Gaps filed** — cross-component gaps discovered during the work filed as debt tasks.
