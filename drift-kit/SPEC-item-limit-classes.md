# SPEC amendment: a work item's limit by its class

Amends **drift-kit/SPEC.md** §The item limits for queue entry `item-limit-classes`, so that a consumer budgeting by class of work runs `--item-limits` once, with one knob file and one item source.

**Stage decisions:**

- **The class picks the limit and nothing else.** It is no field of the state line, the breach log or any operand. What a breach is about stays the item, its window, the reading and the limit it passed, so the log keeps its grammar and a line already in it still matches.
- **A key splits at its first `:`.** Neither reading holds one, so a class may, and `cost:a:b` names the class `a:b`.
- **A mistyped class is counted, never refused.** The class comes from the consumer's tracker at run time, and the arm never blocks. The count is what tells the reader that a budget did not apply.

## What changes

### (1) A limit row may name a class {design-bearing} {user-facing: lead decision, 2026-12-24, for the key shape, the fallback and `off`}

**The limits** bullet of drift-kit/SPEC.md §The item limits reads (**Not yet applied**):

> - **The limits.** `DRIFT_KIT_ITEM_LIMITS` is keyed by reading, or by reading and class as `<reading>:<class>`, split at the first `:`. `cost` is US dollars at the price table's rates, and `rounds` is the weighted count of failed rounds. A plain row is a positive decimal and holds every item. A class row is a positive decimal or `off`, and replaces the plain row for its reading and the items of its class, `off` leaving that reading unread for them. An item with no class, or whose class has no row for a reading, takes that reading's plain row. A reading with no row that applies to an item is unread for it. An unknown reading, an empty class or another value is refused at exit 2, naming the key.

An item to which no limit applies on either reading is not read, and is counted. Where any class row is bound, an item whose class no row names, under either reading, is counted too, and is still read against the plain rows. Each count is a line after the states, as the malformed lines are, printed only above zero:

> - `<n> item(s) with no limit on either reading, not read`
> - `<n> item(s) of a class no DRIFT_KIT_ITEM_LIMITS row names`

The section's opening rule reads: with no limit bound, or none but `off` rows, it prints `item-limits: off` and spawns nothing. The **cost reading** runs where any `cost` row, plain or of a class, is a number.

### (2) The open line carries the class {mechanical} {user-facing: lead decision, 2026-12-24, as delta 1}

The first item-source shape reads (**Not yet applied**):

> - `<item> open <date> [<class>]`, the day its window opens, which is the day its design was decided, and the class its limits are read by. Of several, the latest counts, the last printed of two on one date, and its class with it: a counting line with no class leaves the item with none.

`<class>` joins the whitespace-free tokens. An `open` line with a word after its date was skipped and counted until now. It is read as naming a class, and with no class row bound the class changes nothing.

### (3) What a class does to a breach {mechanical} {user-facing: lead decision, 2026-12-24, that the state line and the breach log keep their grammar}

§The item limits gains, after **Filed once** (**Not yet applied**):

> - **A class and a breach.** The `<limit>` a state line prints and a breach is logged with is the one that applied, the class row's where it replaced the plain one. So a breach filed under one limit is filed again once the item's class, or its row, gives it another it is past and the log holds no breach under, and a class change that leaves the limit alone files nothing.

A command that receives breaches, which `item-breach-command` adds, gets that same applied limit as its operand and no class. Whichever unit lands second reads its passage against the other's.

### (4) The crate {mechanical}

In `native/src/emit/item_limits.rs`, `limit` parses a key into its reading and class and a value into a number or `off`, for the arm and for `native/src/knobs/drift_kit.rs`'s validator alike, so the two refuse one row one way. `Limits` holds the rows and answers the limit for a reading and a class, whether any limit is bound and whether cost is read. `Item` keeps its counting open line's class. `native/src/emit/task_economics.rs` asks `Limits` whether cost is read in place of testing one field.

### (5) Tests and declaration {mechanical}

- Unit tests: a class row over a plain one, `off` over a plain one, a class with no row, an item with no class, a class row for one reading alone, a class holding `:`, both counts, the last of two open lines on one date with and without a class, and a later open line with none. Refused: `cost:`, `tokens:a`, `off` on a plain row, and `0` on a class row.
- `drift-kit/smoke/install.sh`: one run over two classes and a plain row, one item past its class's limit and within the plain one, one the reverse, one under `off`, one unnamed class counted. A run whose rows are all `off` prints the off line and leaves the source's marker unwritten. A breach whose class limit moved files again.
- The case that held an `open` line with a fourth word as malformed holds five words instead.

The unreleased declaration records the key shape, the open line's class and the changed reading of a fourth word. No gate is added and no exit moves for a config that resolves today.

## Producers and consumers

- **A class row** — producer: the consumer's knob file, enabled by the row itself. Consumer: `--task-economics --item-limits`, picking each item's limit, and the knob table's validator.
- **The class** — producer: the consumer's `DRIFT_KIT_ITEM_EVENTS_CMD`, on the open line. Consumer: the same arm, at the limit's lookup. It is written nowhere.
- **The two counts** — producer: the arm. Consumer: the person or agent reading the run, who fixes the source's spelling or adds a row.
- **Coverage.** A class row can loosen a reading or turn it off for its class, which the consumer states in its own config. An item it leaves unread is counted in the output.

## Existing sections updated

The roster was drawn from `grep -rn 'ITEM_LIMITS\|item-limits\|The item limits'` over the kits' `*.md`, `drift-kit/smoke/`, `.claude/` and `native/src`. The generated docs mirrors are not listed, since they regenerate.

- `drift-kit/SPEC.md` §The item limits — the opening rule, the limits, the open line, the counts, the cost reading's condition and the class bullet (deltas 1, 2, 3).
- `drift-kit/SPEC.md` §The task-economics arm — the degradation sentence on `rounds` alone bound, which becomes no `cost` limit bound (delta 1).
- `drift-kit/SPEC.md` §Layout and configuration — the `DRIFT_KIT_ITEM_LIMITS` bullet's key shape (delta 1).
- `drift-kit/SPEC.md` §Testing — the item-limit cases (delta 5).
- `drift-kit/README.md` — the item-limit sentence names a limit by class (delta 1).
- `native/src/emit/item_limits.rs` — the parse, the lookup, the class and the counts (delta 4).
- `native/src/emit/task_economics.rs` — the cost test (delta 4).
- `native/src/knobs/drift_kit.rs` — the validator and its tests (delta 4).
- `drift-kit/smoke/install.sh` — the class runs (delta 5).

**Honest limit.** A keyed knob's key holds no `]`, `=` or tab, so a class carrying one cannot be named and falls to the plain row, counted.

## Retired spellings

- None — the knob keeps its name, and each key and line that resolves today keeps its meaning.

## Definition of Done

- [ ] **Causal completeness.** The class and every row are written by a named producer and read by a named consumer above.
- [ ] **Instruction surfaces: instruction only.** Each merged passage states the rule and its reason, with no history of how it was reached.
- [ ] **Declared.** The unreleased declaration carries the key shape, the open line's class and the fourth word now read.
- [ ] **Merged with no information lost.** Every passage above lands in the section it names, and that section reads as one text.
- [ ] **Removals propagated.** No text still says an item takes one limit whatever its class.
- [ ] **Gaps filed.** A gap found while building is filed, never noted in passing.
- [ ] **Amendment deleted.** This file is deleted in the merge commit.
- [ ] **Entry moved.** `item-limit-classes` is moved to Done in a stage before the drain stage.
