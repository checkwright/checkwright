# SPEC amendment — a ledger's counts can only fall, an exclusion can be made to name its owner, and an unregistered gate is re-measured

Amends `gate-sdk/SPEC.md` and the upgrade template of lifecycle-kit for queue entries `ratchet-row-grammars`, `exemption-width-bound` and `unregistered-gate-report`. Each closes a place where a consumer's own promise is read by nobody: a ceiling row raised in the commit that broke it, an exclusion of one file with no owner, and a reason for leaving a gate out that stopped being true.

**The two ratchets are values of the knob that exists (stage decision, not a ruling).** `GATE_SDK_APPEND_ONLY_FILES` already holds a set of files to their merge base, with the base resolution, its fallback and the fixture mode a ratchet needs. A sibling gate would copy all of it to compare one integer.

**One row grammar holds every ceiling file in this repository (stage decision, not a ruling).** The prose ceiling writes `<n> <path>`, the surface ceiling `<n>cp <path>`. So a count is digits with optional unit letters.

Refused:

- *A consumer-supplied row pattern.* Two spellings exist and one grammar reads both.
- *Holding a row that names no path.* The one baseline file of that shape here holds two figures and a commit, so a fall in one column has no single meaning. Declaring it refuses; it does not pass unread.
- *Binding either ratchet here.* This repository's surface ceiling rises lawfully when a template grows and is re-stamped.
- *Judging a prose reason.* Whether its cause still holds is a reader's question.
- *Running unregistered gates in the battery.* A consumer left them out of it on purpose.

## What changes

### (1) The `fall` and `shrink` grammars {design-bearing} {user-facing: a declared ceiling file's rows may drop and never rise}

`gate-sdk/SPEC.md` §check-append-only-rows: the declaration reads `<line|file|fall|shrink>`, its sentence on a grammar outside the set says *outside the four*, and after the `file` bullet (**Not yet applied**):

> - **`fall`** and **`shrink`** hold a ledger, one `<count> <path>` row per line, the count decimal digits with optional unit letters after them, as in `120` or `120cp`. Blank lines and lines opening `#` are no rows. A row the base carries may lower its count or go, and may not raise it or change its unit. `fall` admits a path the base does not list and counts it on the clean line. `shrink` makes it red too.
> - **A ledger that cannot be read as one refuses.** An index line that is no row, or a second row for one path, is exit 3 naming the file and line. A base line that is no row holds nothing, and a path the base lists twice is held at the lower count. A ledger the base lacks is set by the commit that adds it, and a deleted one has dropped every row.
> - **A path several globs match** is held by the first of `file`, `line`, `shrink`, `fall` that matches, the stricter reading first.

Red reads `raised ledger row: <file>:<n> (<base label> held <old>): <row>`, `new ledger row: <file>:<n> (not in <base label>): <row>`, with `<file>` the ledger, `<n>` the row's line in its index copy and `<old>` the base's count with its unit. The `help:` line for a ledger names its own remedy: lower the count by shortening what it counts, or delete the row. The paragraph that calls the row grammar a two-value choice says four, and its ground, that a row-per-line file and a file-per-row set cover the shapes, gains the ledger of counts. §Layout and configuration's row lists the four values.

**Honest limits, joining that section's:** a renamed path reads as a new row, so it passes `fall` at any count and reds under `shrink`. A row dropped in one merge and added back in a later one is new. A path holding a space cannot be a row.

### (2) The `bound` width {design-bearing} {user-facing: a consumer can require every exclusion it wrote to name a live task or a standing reason}

§The exemption-width policy gains, after the paragraph on `file` (**Not yet applied**):

> **Under `bound`, every value names its owner.** Each value the consumer set on a class knob carries `task:<slug>` or `permanent:<reason>`, whatever its width, one literal file included. So it refuses all that `file` refuses, and the fix it names is the binding, or the row's per-line valve where it has one. A kit default and an element carried over from it stay unjudged.

§Layout and configuration's row reads: *`off` admits any value, `file` refuses an unbound value wider than one file, and `bound` refuses any unbound value. Any other value is refused at exit 2.* The refusal of an unknown value names the three. The `GATE_SDK_PRUNE_PATHS` row says each value needs a binding under `file` and `bound`.

### (3) The report arm {design-bearing} {user-facing: one command says which gates left out on a measured reason now behave differently}

A `### unregistered-report` section follows §check-gate-substrate-parity (**Not yet applied**):

> `--unregistered-report` runs each member the consumer's registry declares `# unregistered:` (§Layout and configuration) and prints its result beside the stated reason. Each runs alone through the sole-name door `init` measures a new member by, with this binary, and its result has that measurement's spelling, `<kind>, exit <n>` (installer/SPEC.md §Payload recipes).
>
> Each declaration prints one line, in registry order:
>
> - `holds` — the reason is exactly `measured at v<version>: <result>` and the result is the same;
> - `moved` — the reason has that form and the result differs; the line carries both;
> - `review` — any other reason, a measured one with words added among them. The line carries the result and the reason, and nothing is judged.
>
> The last line counts the three. No declaration is one line saying so.
>
> **Exit** 0 with none moved, 1 with one moved, 2 for an operand, 3 for an unreadable registry or outside a repository. The 1 is a verdict, so it is an `Arm::Run` (§The non-gate arm). `moved` is not *now passes*: a gate that went from dormant to failing has moved too, and the reader rules on either.
>
> **Named caller and transition**: the upgrade walk after its battery is green, and a consumer's validate or close. It is in no battery tier. It writes nothing.
>
> **Honest limits.** It costs one run of each declared gate. A gate reading a remote or a clock can move with the tree unchanged.

§Layout and configuration's paragraph on the `# unregistered:` form names the arm as its third reader. §The non-gate arm's list of arms forced out of the `--emit-` family gains the row.

### (4) The upgrade walk runs it {mechanical} {user-facing: the upgrade walk re-measures what was left out}

`lifecycle-kit/templates/upgrade.md` step 4 gains: *With the battery green, run `--unregistered-report`: register each gate whose measured reason moved, or write the reason that now holds.*

Implementation notes for the build, none of them contract:

- Delta 1 reads rows through the parser that queue entry `section-and-page-ceilings` moves to a crate module, which returns each row's line and takes the unit letters as a parameter. That entry lands first, and its two gates keep refusing a row that carries letters while this delta's ledgers admit them. If it is cut, this one moves the parser itself.
- `append_only_rows.rs` reads each base path's index copy for `line` and `file` already. `fall` and `shrink` read the same copy and differ only in how they judge a row the base lacks, so no path is read that the base does not name.
- `width_findings` in `native/src/knobs/mod.rs` matches two words today, and its message and unit test, and the third-value case of `gate-sdk/gate-tests/exemption-width.test.sh`, name them: all three change to name `off|file|bound`.
- Lift `measure` and `member_result` out of `installer/init.rs` into a module both call. The reason's own spelling, `measured at v<version>: <result>`, becomes one function that writes it and one that reads it, side by side, and the installer smoke's `new_gate.rs`, which writes the line and tells a measured one apart, calls them too.
- The arm needs a row in the feature roster's purpose table and a line in the runner's help.

## Producers and consumers

- **Producers**: the consumer's knob file; `init` and `update`, which write the measured reason; the upgrade walk, which runs the arm.
- **Consumers**: the committing session for deltas 1 and 2, the upgrading one for delta 3. Every gate of a kit meets delta 2's refusal at config load, as it does `file`'s.
- **Fields**: a row's count, unit and path are each compared. A measured reason's result is compared; its version is printed and never compared.
- **Red on narrowing**: the `line` and `file` cases stay green unedited, and so do the `off` and `file` cases. New cases: a raised row, a changed unit, a new row under each grammar, a malformed index row, a ledger new to the branch; a bare one-file exclusion under `bound`, the same one bound, and a default left unjudged; a registry with one declaration of each kind, and one with none.
- **Honest limit**: stated in deltas 1 and 3.
- **Release surface**: one Knob changes row for the new values and a line for the arm, with no act owed. Every default stays.

## Existing sections updated

The roster is from `git grep` for `GATE_SDK_APPEND_ONLY_FILES`, `check-append-only-rows`, `GATE_SDK_EXEMPTION_WIDTH`, `# unregistered:` and `measured at v` over the tracked tree outside `docs/posts`.

- `gate-sdk/SPEC.md` §check-append-only-rows (delta 1), §The exemption-width policy (delta 2), the new report section and §The non-gate arm (delta 3), and §Layout and configuration (deltas 1 to 3).
- `installer/SPEC.md` §Payload recipes, the measured line, which gains a pointer to its reader (delta 3).
- `canon-kit/SPEC.md` and `site-kit/SPEC.md`, the sentence on exemption-class knobs, which names no value; checked and left (delta 2).
- `native/src/gates/append_only_rows.rs` (delta 1), `native/src/knobs/mod.rs` (delta 2), `native/src/installer/init.rs` and `native/src/emit/installer_smoke/new_gate.rs`, which share the lifted spelling, with the new arm's module, `native/src/emit/mod.rs`, `native/src/emit/feature_roster.rs` and `native/src/runner.rs` (delta 3).
- `native/src/registry.rs`, the declaration reader the arm calls (delta 3).
- `gate-sdk/gate-tests/check-append-only-rows.test.sh` and its fixture pair (delta 1), `gate-sdk/gate-tests/exemption-width.test.sh` (delta 2) and a new test for the arm (delta 3).
- `lifecycle-kit/templates/upgrade.md` and, where the ceiling governs it, `.workflow/surface-ceiling.txt` (delta 4).
- `gate-sdk/README.md`, the arm roster (delta 3).
- `docs/gate-sdk/SPEC.md`, `docs/gate-sdk/README.md`, `docs/installer/SPEC.md` and `docs/llms-full.txt`, regenerated (all deltas).
- `.workflow/release-declarations.md`, the row named above (deltas 1 to 3).

## Retired spellings

- None — both knobs gain values, and no value, flag or reason form leaves.

## Definition of Done

- [ ] Every delta is merged into its owning section with no information lost, and the prose ceiling's and the surface ceiling's row spellings are each a case that rises, falls and holds.
- [ ] A reason `init` writes over a scratch consumer reads `holds` in the report run straight after it.
- [ ] No SPEC carries a date, a version history or these units' slugs.
- [ ] The markers are gone, this amendment is deleted, the battery and the suites of gate-sdk, canon-kit and lifecycle-kit are green, and what a batch leaves undone is filed.
