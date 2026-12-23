# SPEC amendment: a freshness gate for a consumer's marked blocks

Amends **gate-sdk/SPEC.md** (a new §check-marked-block-fresh, §Layout and configuration, §The non-gate arm) for queue entry `marker-block-freshness`, so that a consumer who generates part of a hand-written page holds that part fresh with one config line instead of a gate of their own.

The freshness gates this kit ships each compare a page against one emitter in the binary. A consumer whose emitter is their own program has no such gate, so each block costs them a script with its own marker reading, diff, refusals and fixtures.

**Stage decisions:**

- **A knob row, not the shell escape hatch.** A consumer can already register a script of their own, and that stays the route for a check with a rule of its own. A freshness check has none: read a block, run a command, compare. Every copy would repeat the marker, line-ending and bound rules this kit already owns, and each would add shell the consumer must test on every host they build on.
- **`precommit` tier.** §The `# graph:` manifest sorts by whether the commit that breaks the invariant can restore it, and re-running an emitter can. The hook selects the gate only when a declared page or input is staged.
- **The gate never writes the page.** The consumer's emitter prints the block. Whether another mode of it also writes the page is the emitter's affair.
- **This tree's own freshness gates stay as they are.** Each compares in process, which spawns nothing, and moving one to a row would add a spawn and lose its page rules.

## What changes

### (1) `check-marked-block-fresh` compares each declared block with its command's output {design-bearing} {user-facing: lead decision, 2026-12-23, that the kit ships the marked-block gate with `off` as its default and the consumer's config holds the rows}

gate-sdk/SPEC.md gains this section after §check-member-command (**Not yet applied**):

> ### check-marked-block-fresh
>
> **A generated block in a hand-written page matches what its command prints now.** `GATE_SDK_MARKED_BLOCKS[]` declares the blocks, one element each: `<page> <key> <inputs> <command words…>`, its fields split on blanks. Empty, the default, is dormant.
>
> - **The block** is the lines between `<!-- <key>:begin -->` and `<!-- <key>:end -->` in the page, each marker a whole line, read by the marker module (§lib/inject.sh). The key is `[A-Za-z0-9][A-Za-z0-9._:-]*`.
> - **The inputs** are the tracked paths the command reads, as globs separated by commas. They decide when the hook runs the gate, so a source left out lets the block go stale until the next battery.
> - **The command** is the rest of the element, its argv split on blanks, so no word of it carries one. It runs from the toplevel with no shell and standard input null, and prints the block's lines without the markers. A command needing a pipe or a quoted blank is a script the row names.
> - **The comparison** is line by line, with one trailing carriage return dropped from each line and the blank lines at the end of each side dropped. The page is read before any command runs, so a command that rewrites the page in place cannot make its own block pass.
> - **The bound.** Each run is killed with every process it started at `GATE_SDK_MARKED_BLOCK_TIMEOUT` seconds: a positive integer, `600` by default or when empty, or `off` for no bound. Any other value is exit 2.
>
> **Red** is one finding per block, printed as its run ends, so a later refusal keeps the findings already shown:
>
> - `stale block: <page> <key>`, followed by the diff under the family's report cap (§The diff renderer);
> - `empty block command: <page> <key>`, where the command exits 0 and prints nothing but blanks, since two empty sides would compare equal and hold nothing;
> - `block command failed: <page> <key> (exit <n>|timed out after <n>s)`, followed by the run's last 20 stderr lines.
>
> Each carries a `help:` line naming the command to run from the toplevel and the marker pair its output goes between.
>
> **Exit 2**, before any command runs, names the element and is one of: fewer than four fields, a page that is not one tracked path, a key outside its grammar, two elements naming one page and key, an input glob matching no unpruned tracked path, and a page where the marker pair is absent, repeated or unpaired. In each of these nothing could be compared, so a pass would be false. A spawn failure is exit 3. The clean line counts the blocks compared.
>
> The descriptor is `checks/check-marked-block-fresh.gate`, `tier=precommit`, `dir=one`, `# install: on-surface` and `# armed-by: GATE_SDK_MARKED_BLOCKS`. Its `# projection:` is `knob:GATE_SDK_MARKED_BLOCKS.page`, and its `couples=` names that field and `knob:GATE_SDK_MARKED_BLOCKS.inputs`. The command is no couple, since the derivation stops at a command (§The `# graph:` manifest): a command that is itself a tracked script belongs in its row's inputs. A consumer arming both this gate and §check-projection-roster keys one roster row to it, whatever the number of blocks.
>
> Its knobs are `GATE_SDK_MARKED_BLOCKS`, `GATE_SDK_MARKED_BLOCK_TIMEOUT`, `GATE_SDK_PRUNE_DIRS` and `GATE_SDK_PRUNE_PATHS`. **Fixture mode** needs none: each case's own knob file names a script under the case dir, run through `bash`. The dormant and refused arms are held by the module's unit test, since a `bad/` case exits 1.
>
> **Honest limits.**
>
> - The gate holds a block to its command, never the command to the truth.
> - A run compares every declared block, not only those whose inputs are staged, so one slow command is paid by each commit that selects the gate.
> - `--projection-witness` can tell that a declared input is missing (§projection-witness), but only for a command that runs from tracked files alone. One needing installed dependencies is red in the witness's scratch, which reports it as already stale.
> - The marker form is an HTML comment, so a block in a file with another comment syntax is outside the gate.

§The first cohort, and the rule that selects the next opens **The generated-projection freshness family** on a live emitter and has every member compare in process. This gate declares `# projection:` and runs a consumer's command, so the opening bounds the family (**Not yet applied**): "Its members byte-compare a tracked projection against a live emitter of the binary's, and each declares so in its own header's `# projection:` line (§The install disposition), which `check-projection-roster` reads. §check-marked-block-fresh declares the line too and compares against a consumer's command, outside this family."

### (2) The knobs join the roster {mechanical}

gate-sdk/SPEC.md §Layout and configuration gains, after the `GATE_SDK_MEMBER_*` bullet (**Not yet applied**):

> - `GATE_SDK_MARKED_BLOCKS` (indexed, a packed row, default **empty**: dormant) and `GATE_SDK_MARKED_BLOCK_TIMEOUT` (default `600`, or `off`): §check-marked-block-fresh's blocks and its per-run bound in seconds. The section owns each one's shape and refusal.

`native/src/knobs/gate_sdk.rs` gains both rows. The blocks row's packing is an unheaded space separator over `page`, `key`, `inputs` and `command`, with `inputs` a comma list. The timeout row takes the default when empty.

### (3) The spawner rosters name the gate {mechanical}

gate-sdk/SPEC.md §The non-gate arm lists the gates that spawn a consumer's command in two places, the paragraph opening "Gates spawn a consumer's command too" and the bullet **Changeable by a consumer's delegation knob or a gate's command knob**. Each roster gains (**Not yet applied**):

> `check-marked-block-fresh` whatever each `GATE_SDK_MARKED_BLOCKS` element names (§check-marked-block-fresh)

### (4) Where the gate registers {mechanical}

`gate-sdk/README.md` gains the gate's name in its roster and one sentence saying what a row holds. `scripts/gates.list` and `gate-sdk/smoke/install.sh` each record it as `# unregistered:`, and the smoke as `# smoke-unregistered:` too, on one ground: neither tree declares a block whose emitter is outside the binary.

### (5) The cases {mechanical}

The `good/` case holds a page with two fresh blocks from two commands, one of them stored with carriage returns, one whose command ends in blank lines, and prose between the blocks. The `bad/` case holds a stale block, a command that prints nothing, a command that exits non-zero and one that outlives a one-second bound, each its own `expect.txt` line, beside a fresh block that stays unnamed.

The module's unit test holds the dormant arm, each exit 2 condition, `off` as a bound, the spawn failure and a command that rewrites its page. A registry test holds that the descriptor's `couples=` and `# projection:` expand to the pages and inputs of two rows, and to nothing with none.

`.workflow/release-declarations.md` gains a feature bullet in the building commit (gate-sdk/SPEC.md §upgrade-smoke), naming the gate, both knobs and the dormant default. It also names the red `check-gate-substrate-parity` assertion I raises until the adopter's registry names the new member.

## Producers and consumers

- **The rows.** Producer: the consumer's gate-sdk knob file. Consumers: the gate, for all four fields; the hook, the battery's selector and `check-graph`, for `page` and `inputs` through `couples=`; `check-projection-roster` and `--projection-witness`, for `page` through `# projection:`; `doctor`, for emptiness through `# armed-by:`.
- **The bound.** Producer: the same file. Consumer: the gate's spawn.
- **The block.** Producer: whoever runs the command and places its output, a person, an agent or the emitter's own write mode. Consumer: the gate and the page's readers.
- **The findings.** Producer: the gate. Consumer: the committing session, on the hook and the battery.
- **`check-projection-roster`** reds on a consumer who arms it and declares a block with no row keyed to this gate. One keyed row satisfies it.

## Existing sections updated

Read from `git grep -n "check-member-command\|GATE_SDK_MEMBER_CMD"`, the nearest shipped gate of this shape, less the generated mirrors and published posts.

- `gate-sdk/SPEC.md` §check-marked-block-fresh — new (delta 1); §Layout and configuration (delta 2); §The non-gate arm — the two rosters (delta 3); §The first cohort, and the rule that selects the next — the family's opening (delta 1).
- `gate-sdk/README.md` — the roster and the sentence (delta 4).
- `gate-sdk/checks/check-marked-block-fresh.gate` — new (delta 1); `gate-sdk/gate-tests/check-marked-block-fresh/` — new (delta 5).
- `gate-sdk/smoke/install.sh` and `scripts/gates.list` — the declared omissions (delta 4).
- `native/src/gates/marked_block_fresh.rs` — new (deltas 1 and 5); `native/src/gates/mod.rs` — the registry row (delta 1).
- `native/src/knobs/gate_sdk.rs` — the rows and the packing (delta 2).
- `.workflow/release-declarations.md` — the feature bullet (delta 5).
- `.workflow/surface-ceiling.txt` — re-stamped where a SPEC outgrows it (delta 1).
- `docs/` — the generated mirrors and the projections that count or list gates, regenerated by the command each freshness gate prints (all deltas).

## Retired spellings

- None — the gate and both knobs are new names, and no gate gives way to them.

## Definition of Done

- [ ] **Causal completeness** — every point of canon-kit/SPEC.md §The causal-completeness check holds for each field of the row, the bound and each finding.
- [ ] **Instruction surfaces: instruction only** — the README sentence says what to write, and the grounds stand in the SPEC.
- [ ] **Merged with no information lost** — every replaced sentence re-phrased in place, none appended beside the one it corrects.
- [ ] **Off by default** — with no block declared, a registered run spawns nothing and prints the dormant clean line.
- [ ] **Behaviour pinned** — every case of delta 5 passes.
- [ ] **Declared** — the feature bullet lands in the building commit.
- [ ] **Entry moved** — `marker-block-freshness` moved to Done in a stage before the drain stage.
- [ ] **Amendment deleted** — this file removed on merge (`ls gate-sdk/SPEC-*.md`).
- [ ] **Removals propagated** — no spelling retired.
- [ ] **Gaps filed** — cross-component gaps found during the work filed through `--emit file-gap`.
