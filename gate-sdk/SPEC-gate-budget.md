# SPEC amendment: a budget for the gate count, and a review of what can retire

Amends **gate-sdk/SPEC.md** (a new §check-gate-budget, §Layout and configuration, §When a gate earns its place), **lifecycle-kit/SPEC.md** §The shipped classes with a new prompt under its `templates/audit/`, and **doctrine-kit/DOCTRINE.md** rule 2, for queue entry `gate-budget-retirement-review`, so that a consumer can cap how many gates they carry and has a routine that finds the ones to give up.

Enforcement-first buys each gate against a budget of count, runtime and maintenance. Runtime is measured already (drift-kit's `kpi-gate-runtime`). Nothing holds the count, and no audit class asks whether the cause a gate guards against could go.

**Stage decisions:**

- **Both halves ship.** A budget alone says only that there are too many. A review alone has nothing that makes it happen when the set grows. The budget's red names the review, and the review finds what to retire.
- **The unit is the registered gate, counted two ways.** `registered` counts every member, since each one runs and can raise a false alarm. `own` counts the members the consumer's own gates directory declares, since those are the ones the consumer writes, tests and repairs. A consumer binds either, both or neither.
- **Runtime is no budget here.** It differs by host and by load, so a gate on it would red one machine and pass another.
- **The review is an audit class, not a check.** Whether a cause can go is a judgment, which is what the audit roster holds (lifecycle-kit/SPEC.md §The audit roster).
- **This tree adopts the review and leaves the budget off.** A budget bound before the first review would only write down today's count. The first sweep's result is what a number can be set from.

## What changes

### (1) `check-gate-budget` holds the registry to the consumer's cap {design-bearing} {user-facing: lead decision, 2026-12-23, that the kit ships the gate-count review with `off` as its default and the consumer's config holds the budget}

gate-sdk/SPEC.md gains this section after §check-projection-roster (**Not yet applied**):

> ### check-gate-budget
>
> **The gate count stays within what the consumer set.** `GATE_SDK_GATE_BUDGET[<count>]` binds a cap, a whole number with `0` among them, on either of two counts. Empty, the default, is dormant, and a count with no cap is printed and not judged.
>
> - **`registered`** — the names `gates.list` registers, this gate among them. Each one is run, read and able to raise a false alarm.
> - **`own`** — those the consumer's gates directory declares, a shadowed kit gate included (§Layout and configuration, the registry's resolve order). Each one is the consumer's to write, test and repair.
>
> Any other key or value is exit 2 naming it. A registered name that resolves nowhere is the runner's own red. It counts under `registered`, not under `own`, and the clean line says how many there were.
>
> **Red** is one finding per count over its cap, `over budget: <count> <n> of <cap>`. The `help:` line gives the three ways out, best first: remove a gate's cause and the gate with it, stop registering a gate another check already covers, or raise the cap in the same commit, which leaves the decision in the history. It names lifecycle-kit's `gate-retirement` audit class as the review that finds the first two. The clean line gives each count and its cap, so the room left is visible before the red.
>
> The descriptor is `checks/check-gate-budget.gate`, `tier=precommit`, `dir=one`, `# install: on-surface` and `# armed-by: GATE_SDK_GATE_BUDGET`. Its `couples=` names `gates.list` and the `check-*` declarations in the gates directory. The knob's own file is a derived couple. Its knobs are `GATE_SDK_GATE_BUDGET`, `GATE_SDK_GATES_DIR` and `GATE_SDK_KIT_DIRS`.
>
> **Honest limits.** It counts gates and never weighs them: one slow or noisy gate can cost more than ten quiet ones. A cap also invites merging two gates into one to pass, which lowers the count and removes no cause, so the review judges the set and not this number.

### (2) The knob joins the roster {mechanical}

gate-sdk/SPEC.md §Layout and configuration gains, after the `GATE_SDK_PROJECTION_ROSTER` bullet (**Not yet applied**):

> - `GATE_SDK_GATE_BUDGET` (keyed, `registered` or `own` to a whole number, default **empty**: dormant): §check-gate-budget's caps.

`native/src/knobs/gate_sdk.rs` gains the keyed row.

### (3) The `gate-retirement` audit class ships as a seed {design-bearing} {user-facing: lead decision, 2026-12-23, that the kit ships the gate-count review with `off` as its default and the consumer's config holds the budget}

`lifecycle-kit/templates/audit/gate-retirement.md` is new (**Not yet applied**):

> The `gate-retirement` audit class's prompt (lifecycle-kit/SPEC.md §The shipped classes). A sweep runs from it at the cadence its roster block names. It reads, and edits nothing.
>
> In the commands below, `<gates>` is the path of the gate binary `GATE_SDK_NATIVE_BIN` names. `init` places it beside your gate registry.
>
> ## The sweep
>
> 1. **List the registered gates.** Run `<gates> --emit feature-roster --json` and keep each `gate` row whose state is neither `unarmed`, `omitted` nor `unresolved`. A row whose `kit` is `-` is a gate of this tree's own.
> 2. **Order them by what they cost.** Take this tree's own gates first, since you maintain those. Within each group take the slowest first, by `gate-timings.txt` in the directory `<gates> --emit knob-values GATE_SDK_TMP_DIR` prints. With no such file, run `<gates> --run` once. The roster block's `declined:` line names what the last sweep left, so start there where it does.
> 3. **Name each gate's cause.** Read its `purpose`, then the section its descriptor's `# spec:` line names. Write in one line the mistake it stops and what in this tree makes that mistake possible.
> 4. **Ask these in order, and stop at the first yes:**
>    - **removable** — could a change to this tree make the mistake impossible? Examples are a copy to delete, a surface to collapse, a convention to drop, or a value to generate instead of keep.
>    - **covered** — does another registered gate, or the toolchain, already refuse the same mistake? Show it with one input that both refuse, and check that nothing the gate refuses gets past the other.
>    - **hollow** — can what it checks no longer go wrong here at all? Examples are a file nothing edits any more, or a heading checked while its content is what drifts.
> 5. **Leave these out.** They are no findings:
>    - a gate that answers no to all three;
>    - a gate whose only mark is that it was never red, since a gate that stops a mistake is quiet;
>    - a gate with nothing to read here yet, and a tool of this tree's own doing a kit gate's job, which are both the `feature-adoption` class's.
> 6. **Write a findings record** (lifecycle-kit/SPEC.md §The findings record), one `finding:` line per gate, its subject `feature:gate/<name>`. Open the note with the sort. Then name the change that removes the cause, or the check that covers it with the input you tried, or why it cannot go wrong. Say what goes with the gate: for one of this tree's own, its registry line, declaration, fixtures and section; for a kit's, its registry line, which becomes `# unregistered: <name> — <reason>`. Where the cause sits in the kit and not in this tree, say so, since that finding is for the kit's owner. `<gates> --emit knob-values LIFECYCLE_KIT_AUDIT_SEVERITIES` always prints one line, with the set in its third column. Where that column is not empty, put one of its words and a space before the sort.
>
> You need not reach every gate in one sweep. Name the ones you did not reach in the report, so the block's `declined:` line can carry them.
>
> The record is filed by `--audit-file` (lifecycle-kit/SPEC.md §The filing arm).
>
> ## The seed block
>
> Copy this block into your audit roster to adopt the class, then edit `scope:` and `due:` for your tree. Pass `event:gate-budget` when check-gate-budget reds (gate-sdk/SPEC.md §check-gate-budget).
>
> ```
> class: gate-retirement
> scope: one finding per registered gate whose cause can go, that another check covers, or that can no longer fail; name here any gate you keep on purpose
> due: event:gate-budget, event:release-prep
> prompt: lifecycle-kit/templates/audit/gate-retirement.md
> last: never
> ```

lifecycle-kit/SPEC.md §The shipped classes adds the file to its opening list, and gains this bullet after `feature-adoption`'s (**Not yet applied**):

> - **`gate-retirement`** reads the gates a tree registers and asks of each whether it could be given up without losing its guarantee. It takes the tree's own gates first and the slowest first, since those cost the most. Each finding opens with one sort, asked in this order:
>   - **removable** — a change to the tree would make the mistake impossible, so the gate goes with its cause (doctrine-kit/DOCTRINE.md, Enforcement-first);
>   - **covered** — another registered gate or the toolchain refuses the same mistake, shown by an input both refuse;
>   - **hollow** — what it checks can no longer go wrong in this tree.
>
>   The three are gate-sdk/SPEC.md §When a gate earns its place's test for a removable gate. A gate that was never red is no finding on that ground, since prevention is quiet. `enforcement-catalog` asks the same first question of a written rule, and `feature-adoption` asks whether a shipped gate is used, so neither reads what this class reads. Its seed is due on `event:gate-budget`, which the consumer passes when §check-gate-budget reds (gate-sdk/SPEC.md), and on `event:release-prep`.

### (4) The rule on when a gate earns its place names both halves {mechanical}

gate-sdk/SPEC.md §When a gate earns its place says that a gate is removable only when its guarantee is delivered another way or was never attested. That sentence is replaced by (**Not yet applied**):

> a gate is removable only when its guarantee is delivered another way, by a removed cause or another check, or was never attested, because what it checks cannot go wrong. lifecycle-kit's `gate-retirement` audit class looks for such gates (lifecycle-kit/SPEC.md §The shipped classes), and §check-gate-budget holds the count to a cap the consumer sets.

doctrine-kit/DOCTRINE.md rule 2 says where the roster's census over the always-loaded rules lives. After that sentence it gains (**Not yet applied**):

> The `gate-retirement` class asks the same first question of each registered gate, and a consumer can cap the count itself ([gate-sdk/SPEC.md](../gate-sdk/SPEC.md) §check-gate-budget).

### (5) Where each half registers {mechanical}

`.workflow/audit-roster.txt` gains the seed block with its `scope:` unchanged and `last: never`, so the next release prep runs the first sweep. `scripts/gates.list` records `check-gate-budget` as `# unregistered:`, on the ground that this tree sets no cap before its first review. `gate-sdk/smoke/install.sh` records it as `# unregistered:` and `# smoke-unregistered:`, on the ground that the scratch consumer sets no cap. `gate-sdk/README.md` gains the gate's name in its roster.

### (6) The cases {mechanical}

The `good/` case binds both caps, one exactly at its count, over a registry holding a kit member, an own member, a shadowed kit member and a comment line. The `bad/` case is over both, each its own `expect.txt` line. The module's unit test holds the dormant arm, one cap bound alone, a cap of `0`, an unknown key, a value that is no whole number, and an unresolved name counted under `registered` alone.

`.workflow/release-declarations.md` gains two feature bullets in the building commit (gate-sdk/SPEC.md §upgrade-smoke), one for the gate and its knob, one for the audit class, each saying it is off until adopted. The first also names the red `check-gate-substrate-parity` assertion I raises until the adopter's registry names the new member.

## Producers and consumers

- **The caps.** Producer: the consumer's gate-sdk knob file. Consumer: the gate, and `doctor` for emptiness through `# armed-by:`.
- **The counts.** Producer: the registry and its resolve order. Consumer: the gate's findings and clean line.
- **`event:gate-budget`.** Producer: the consumer's scheduler, or the review at close, on the gate's red. Consumer: `--emit audit-due` through the block's `due:`.
- **The findings record.** Producer: the sweep. Consumers: `check-audit-findings`, which resolves `feature:gate/<name>` already, and `--audit-file`, which files it.
- **`declined:`.** Producer: the session that restamps the block. Consumer: the next sweep's second step.
- **`check-audit-roster`** reds on a block whose `prompt:` names no tracked file. Delta 5's block lands with delta 3's template, which satisfies it.

## Existing sections updated

Read from `git grep -n "feature-adoption\|enforcement-catalog"` for the class, `git grep -n "check-projection-roster"` for the gate, less the generated mirrors, contracts and published posts.

- `gate-sdk/SPEC.md` §check-gate-budget — new (delta 1); §Layout and configuration (delta 2); §When a gate earns its place (delta 4).
- `gate-sdk/README.md` — the roster (delta 5).
- `gate-sdk/checks/check-gate-budget.gate` — new (delta 1); `gate-sdk/gate-tests/check-gate-budget/` — new (delta 6).
- `gate-sdk/smoke/install.sh`, `scripts/gates.list` — the declared omissions (delta 5).
- `lifecycle-kit/templates/audit/gate-retirement.md` — new (delta 3); `lifecycle-kit/SPEC.md` §The shipped classes — the list and the bullet (delta 3).
- `doctrine-kit/DOCTRINE.md` — rule 2 (delta 4).
- `native/src/gates/gate_budget.rs` — new (deltas 1 and 6); `native/src/gates/mod.rs` — the registry row (delta 1); `native/src/knobs/gate_sdk.rs` — the knob row (delta 2).
- `.workflow/audit-roster.txt` — the block (delta 5).
- `.workflow/release-declarations.md` — the two bullets (delta 6).
- `.workflow/surface-ceiling.txt` — the new template's row, and a re-stamp where a SPEC or the doctrine outgrows its own (deltas 1, 3 and 4).
- `docs/` — the generated mirrors and the projections that count or list gates, regenerated by the command each freshness gate prints (all deltas).

## Retired spellings

- None — the gate, the knob and the class are new names, and the replaced sentence keeps its rule.

## Definition of Done

- [ ] **Causal completeness** — every point of canon-kit/SPEC.md §The causal-completeness check holds for each cap, the event and the class.
- [ ] **Instruction surfaces: instruction only** — the prompt says what to do, and its grounds stand in the SPEC sections it cites.
- [ ] **Merged with no information lost** — every replaced sentence re-phrased in place, none appended beside the one it corrects.
- [ ] **Off by default** — with no cap bound a registered run judges nothing, and with no block in the roster no sweep is due.
- [ ] **Behaviour pinned** — every case of delta 6 passes.
- [ ] **Declared** — both feature bullets land in the building commit.
- [ ] **Entry moved** — `gate-budget-retirement-review` moved to Done in a stage before the drain stage.
- [ ] **Amendment deleted** — this file removed on merge (`ls gate-sdk/SPEC-*.md`).
- [ ] **Removals propagated** — no spelling retired.
- [ ] **Gaps filed** — cross-component gaps found during the work filed through `--emit file-gap`.
