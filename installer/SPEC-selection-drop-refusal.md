# SPEC amendment: selection-drop-refusal

Pairs `selection-drop-refusal`. installer/SPEC.md §Selecting kits and gates has any selection flag replace the recorded selection whole, so a lone `update --without-seed <path>`, the remedy the re-seed line itself names, silently drops a recorded `--with-kit` or `--without-kit` set: one adopter's tree re-vendored three removed kits, put two added ones outside the selection, and red its next commit. This amendment keeps whole-statement semantics and fails closed instead: a run whose flags would drop a recorded entry refuses at exit 2 with nothing written, an explicit `--replace-selection` keeps today's replace-whole run, and both the refusal and the re-seed line name the recorded flags.

**Direction (the entry's deliverable and its narrowing, scope, lead decision, not a ruling):** keep whole-statement semantics with no half-merge, but fail closed: a run whose selection flags would drop an entry of a non-empty recorded selection refuses at exit 2 with nothing written, its help naming both remedies, the recorded flags to repeat and an explicit opt-in under which the run's flags replace the record whole as today; the re-seed line's `--without-seed` hint names the recorded flags too; a consumer-smoke arm on a tree carrying a recorded selection. The opt-in's name is spec's: `--replace-selection`.

**What the tree does today**, each bullet with the probe that settles it:

- A run passing any selection flag replaces the recorded selection whole. Probe: `git grep -n "a run passing any replaces it whole" -- installer/SPEC.md`.
- The re-seed line names `--without-seed <path>` alone. Probe: `git grep -n "re-seeded — " -- native/src/installer/init.rs installer/SPEC.md`.
- The selection's five lists and their flag rendering exist as one type. Probe: `git grep -n "pub fn summary\|pub fn lists\|without_seeds" -- native/src/installer/selection.rs`.
- `--no-selection` beside another selection flag already refuses at exit 2. Probe: `git grep -n "no-selection" -- native/src/installer/init.rs`.
- The flag table the front door gates on carries `--no-selection` for `init` and `update`. Probe: `git grep -n '"--no-selection"' -- native/src/installer/mod.rs`.
- The seed opt-out arm runs on a selection-free consumer, and the selection arm's re-runs pass the whole selection or none. Probe: `git grep -n "fn seed_opt_out\|fn selection" -- native/src/emit/installer_smoke/`.

## What changes

### (1) The drop refusal {design-bearing} {user-facing: the entry's deliverable, a run whose selection flags would drop a recorded entry now exits 2 with nothing written}

**Not yet applied.** installer/SPEC.md §Selecting kits and gates' recorded-selection paragraph is re-phrased whole:

> **The recorded selection.** `checkwright.lock` records it (§The manifest). A run passing no selection flag re-applies it, and `--no-selection` clears it. A run passing any selection flag states the whole selection, and it must carry every entry of the recorded one: each recorded flag and its value, which a run may add to but not drop. A run that would drop one is refused before any write, at exit 2, naming the entries it drops. The help names both remedies: the recorded flags to repeat beside the new ones, rendered as a command line, or `--replace-selection`, under which the run's flags replace the record whole. So the command line that made an install states its whole selection, no re-run half-merges two, and no re-run narrows one by accident.
>
> - **Why refuse and not merge.** A merge would make a removal inexpressible but by `--no-selection` and a re-statement, and would read a flag's absence two ways. Refusing keeps one reading, the command line states the whole selection, and makes the drop a choice the adopter spells.
> - **Why an opt-in and not `--no-selection` first.** A narrowing through a clear and a re-run writes the tree twice and passes through the profile's bare state between, re-vendoring what the selection removed.

The refusal list gains two bullets:

> - a run passing selection flags that would drop an entry of the recorded selection, without `--replace-selection`;
> - `--replace-selection` with no other selection flag, or beside `--no-selection`, the help naming `--no-selection` as the flag that clears.

The refusal follows every other selection refusal, so a malformed flag is named for what it is first. That order is a build constraint, not a courtesy: the consumer smoke's seed opt-out arm runs `update --without-seed <outside-roster path>` over a recorded decline, which drops that decline, and it holds the roster refusal's exit 2 only while the malformed flag is named ahead of the drop. An empty recorded selection drops nothing, so a first selection and `--replace-selection` over an empty record both pass. `--dry-run` refuses alike, since it plans through the same code. `update` forwards the flag unchanged (§update), and a recorded `--without-kit x` meeting a run's `--with-kit x` is a drop whose remedy is the opt-in, since the repeat would name one kit both ways.

`native/src/installer/selection.rs` gains the drop set, the recorded entries a run's lists lack, and `native/src/installer/init.rs`' flag parse gains `--replace-selection`, its two refusals beside `--no-selection`'s, and the drop check before the plan.

### (2) The re-seed hint names the recorded flags {mechanical} {user-facing: the re-seed line's `--without-seed` remedy now names the flags the run records}

**Not yet applied.** installer/SPEC.md §What init seeds' re-seed line is re-phrased: where the run records a non-empty selection, the line reads `init: <path> re-seeded — <reader> requires it; --without-seed <path> <recorded flags> declines it.`, `<recorded flags>` the selection's command-line rendering, so the remedy the line names passes the drop refusal as written. With no recorded selection the line is unchanged. The `println!` in `native/src/installer/init.rs` renders through the selection's existing summary.

### (3) The flag surfaces {mechanical} {user-facing: a new `--replace-selection` flag on `init` and `update`}

**Not yet applied.** `--replace-selection` joins the flag table `FLAGS` in `native/src/installer/mod.rs` for `init` and `update`, the `USAGE` text in `init.rs` and `update.rs`, `installer/README.md`'s flag table beside `--no-selection`, which installer/SPEC.md §The front door's verbs invariant A holds equal to `FLAGS`, and `docs/install.md`'s choosing paragraph, re-phrased: a re-run keeps the recorded flags, a run that would drop one refuses until you repeat them or pass `--replace-selection`, and `--no-selection` clears them. Invariant B admits the new flag as pending until the release disposition, so the close owes a release whose note carries it.

Four more surfaces state the replace-whole run as the way to narrow, and each is re-phrased to the opt-in. The three prose ones gain the same remedy, *run it again without that kit's `--without-kit` and with `--replace-selection`*:

- `companion/SPEC.md` §The component's left-out-kit paragraph, which tells the adopter to run the `complement` line again without that kit's `--without-kit` and states the replace-whole rule as its reason;
- `docs/openspec.md` and `docs/speckit.md`, each ending its `complement` paragraph with *Drop a kit's `--without-kit` to adopt it later*;
- `native/src/installer/init.rs`' `BESIDE_MODE`, the roster of flags a doctrine mode refuses beside, which gains `--replace-selection`, with its unit test beside the list; and the comment above the `chosen` selection read, which restates replace-whole and now names the drop refusal and the opt-in.

The `complement` lines themselves are unchanged, the companion arm holding each line's `--without-kit` set to the exclusions list, and its smoke runs on fresh trees that no recorded selection reaches.

### (4) The smoke cases {mechanical}

**Not yet applied.** installer/SPEC.md §The consumer smoke's selection arm, after the selection is re-applied, gains: a lone `update --without-seed <path>` naming a declinable path exits 2, writes nothing, and its output names each recorded flag and `--replace-selection`; the same run repeating the recorded flags passes and records the seed decline beside them; and a `--replace-selection --with-kit <kit>` run narrows the record to that flag alone. `--replace-selection` alone exits 2 and writes nothing, beside the arm's other exit-2 cases. The arm is implemented in `native/src/emit/installer_smoke/moves.rs`, each a named failure.

## Producers and consumers

- **The recorded selection.** Producer: a prior run's `checkwright.lock` `selection` object. Consumers: the drop check; the re-seed line; the re-apply, unchanged.
- **`--replace-selection`.** Producer: the adopter's command line. Consumers: `init`'s flag parse, `update`'s forwarding, the `FLAGS` table and through it the front door's invariants A and B.
- **The drop set.** Producer: the selection type, from the recorded lists and the run's. Consumer: the refusal's message alone.
- **Point 2, roster-holding readers.** `FLAGS`, the two `USAGE` texts, `installer/README.md`'s flag table, and the front-door fixture trees' README copies. Probe: `git grep -ln -- "--no-selection" -- . ':!docs/posts' ':!CHANGELOG.md' ':!TASK-QUEUE.md' ':!.workflow'`. The fixture copies under `scripts/gate-tests/check-front-door-verbs` hold their own flag sets and are unchanged, the gate reading the README a case carries.
- **Point 5, narrowing.** The refusal narrows what passes: a run that replaced a selection whole now exits 2 unless it repeats the record or opts in. It is the entry's settled envelope, the opt-in restoring the old run in one flag, and the release note declares it a behavior change.

## Existing sections updated

Roster probe: `git grep -ln "recorded selection\|re-seeded\|Drop a kit" -- . ':!TASK-QUEUE.md' ':!.workflow' ':!docs/posts' ':!CHANGELOG.md'`.

- `installer/SPEC.md` §Selecting kits and gates — the recorded-selection paragraph and the refusal list (delta 1).
- `installer/SPEC.md` §What init seeds — the re-seed line (delta 2).
- `installer/SPEC.md` §The consumer smoke — the selection arm (delta 4).
- `native/src/installer/selection.rs`, `native/src/installer/init.rs` and `native/src/installer/update.rs` — the drop set, the flag, its refusals, the re-seed line and the usage (deltas 1, 2 and 3).
- `native/src/installer/mod.rs` — the `FLAGS` row (delta 3).
- `native/src/installer/init.rs` — `BESIDE_MODE`, its unit test and the replace-whole comment (delta 3).
- `installer/README.md` — the flag table (delta 3).
- `docs/install.md` — the choosing paragraph (delta 3).
- `companion/SPEC.md` §The component — the left-out-kit paragraph (delta 3).
- `docs/openspec.md` and `docs/speckit.md` — the closing sentence of each `complement` paragraph (delta 3).
- `docs/companion/SPEC.md` — the generated mirror (delta 3).
- `native/src/emit/installer_smoke/moves.rs` — the selection arm's cases (delta 4).
- `.workflow/release-declarations.md`, Behavior changes: a selection-flag run that would drop a recorded entry refuses at exit 2; `--replace-selection` restores the replace-whole run (deltas 1 and 3).
- `docs/installer/SPEC.md` and `docs/installer/README.md` — the generated mirrors (all deltas).
- `docs/llms-full.txt` — the generated projection, regenerated with `--emit llms --write` (deltas 1 to 3).

## Retired spellings

- None — the replace-whole run survives under the opt-in, and the paragraph stating it is re-phrased, not removed.

## Definition of Done

- [ ] **Causal completeness** — every point of canon-kit/SPEC.md §The causal-completeness check holds for each new state, event, interface and obligation.
- [ ] **Instruction surfaces: instruction only** — the README row and `docs/install.md` state the flag and its use alone, pointing at installer/SPEC.md for the rule.
- [ ] **Merged with no information lost** — the refusal, the opt-in and their grounds are stated once, in §Selecting kits and gates.
- [ ] **Amendment deleted** — this file removed on merge (`ls installer/SPEC-*.md`).
- [ ] **Removals propagated** — `## Retired spellings` holds, and `check-amendment-retired-spelling` runs green.
- [ ] **Entry moved** — `selection-drop-refusal` moves to Done before the drain stage.
- [ ] **Gaps filed** — cross-component gaps discovered during the work filed as debt tasks (a build-time causal gap is resolved that session, not deferred).
