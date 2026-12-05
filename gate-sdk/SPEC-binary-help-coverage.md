# SPEC amendment: binary-help-coverage

Pairs `binary-help-coverage`. An adopter asked that every flag the gate binary accepts and every knob a kit SPEC rosters be named in the binary's help. Today `--help` names the adopter verbs alone and defers the rest to a usage arm that is a refusal. This amendment makes `--help` print the binary's whole roster, derived and never transcribed, and name the arm that lists every knob. It records why no shipped gate holds the help to the rosters.

**Direction (queue entry):** a gate over the help output and the knob rosters, born native with its fixture pair, or a refusal recorded in gate-sdk/SPEC.md. The seam is the set record's: the help-coverage rule is gate-sdk mechanism.

**What the tree does today**, each bullet with the probe that settled it:

- `--help` prints `adopter_usage()`. That is the two usage lines, the verb roster read off `installer::VERBS`, and the line "Run with no arguments for the gate-harness usage.". It exits 0. Probe: `grep -n 'fn adopter_usage' -A13 native/src/main.rs`; `./native/target/release/checkwright-gates --help`.
- With no argument, the binary prints the roster on stderr at exit 2. The roster is the verb words, one hand-written `usage:` line spelling the hardcoded flags, and `arms:`, which is every `ARMS` row read off the table. Probe: `./native/target/release/checkwright-gates`, exit 2. gate-sdk/SPEC.md §The non-gate arm states this roster.
- `--emit knob-roster` prints every statically owned knob with its shape and default, read off the tables: 519 distinct names. None appears in the binary's `--help` or in its no-subcommand roster. The 25 that appear in any help are in the battery's usage, which `run-gates.sh --help` and `--run --help` print. Probe: `--emit knob-roster | cut -f1 | sort -u > <file>`, then `grep -o -F -f <file>` over each help's output; gate-sdk/SPEC.md §The non-gate arm, the `--emit-knob-roster` paragraph.
- Only the `usage:` line is maintained by hand, and so only it can drift. `TOP_LEVEL_FLAGS` in `native/src/main.rs` rosters the hardcoded flags for the argv normalization, while that line spells their usage. Today they agree: every entry other than `-h`, `--help` and the verbs appears on the line. Probe: `grep -n 'const TOP_LEVEL_FLAGS' -A18 native/src/main.rs`.
- An arm's own options print on its usage line when it is given an argument it does not take. Probe: `./native/target/release/checkwright-gates --emit close-surfaces --help`, exit 2 with `usage: --emit close-surfaces [scan-root]`.
- `--help`'s text is released, and no reader parses it. The bootstrap's fallback probe reads its exit status alone (installer/SPEC.md §Selection). Probe: `git show v0.69.0:native/src/main.rs | grep -c 'gate-harness usage'` prints 1; `git grep -n 'gate-harness usage'` hits `native/src/main.rs` and this amendment alone.

## What changes

### (1) `--help` prints the whole roster {design-bearing} {user-facing: widens `--help`'s output, which keeps exit 0 on stdout}

**Decision (spec stage, confirmed by the lead at align, 2026-12-05, lead decision, not a ruling):** the help prints the roster the no-argument refusal already prints, through one renderer both callers read. It names the two arms that list what a roster line cannot hold: `--list` for the gate subcommands and `--emit knob-roster` for the knobs. Printing 519 knob names inline would be a second copy of the knob-roster arm at the wrong tier. So the help names that arm, which reads the same tables.

**Not yet applied.** In installer/SPEC.md §The verbs, the sentence "`--help` gives both usages and lists each verb dashed, as the binary run directly takes it" reads:

> `--help` gives both usages, lists each verb dashed as the binary run directly takes it, and then prints the binary's harness roster (gate-sdk/SPEC.md §The non-gate arm), exiting 0.

In gate-sdk/SPEC.md §The non-gate arm, the sentence "The binary run with no subcommand prints the whole roster: the adopter verbs, the hardcoded flags' usage line and every arm-table member." reads:

> **The binary prints its whole roster in two places, from one renderer.** `--help` prints it on stdout at exit 0, after the adopter usage. The binary run with no subcommand prints it on stderr at exit 2. The roster is the adopter verbs, the hardcoded flags' usage line, every arm-table member, and two pointers: `--list` lists the gate subcommands, and `--emit knob-roster` lists every statically owned knob with its default.

In `native/src/main.rs`, one function renders the roster. `adopter_usage` appends its output in place of the "Run with no arguments" line, and the no-subcommand path prints it after its refusal line. The verb, flag and arm lines keep their content.

### (2) The coverage is held by a crate test, and a shipped gate is refused {design-bearing}

**Decision (spec stage, confirmed by the lead at align, 2026-12-05, lead decision, not a ruling):** a shipped gate is refused, which is the queue entry's second branch. The rosters the help prints are read off the tables the parser dispatches on. A gate comparing the help to those tables would check a copy against itself, and Enforcement-first ranks removing the duplication above gating it. The one hand-maintained line is held by a crate unit test. A shipped gate would also judge text no adopter authors: the help is the binary's, and a red on it would hand an adopter a finding they cannot fix.

**Not yet applied.** gate-sdk/SPEC.md §The non-gate arm gains, after the roster paragraph of delta 1:

> **No gate holds the help to the rosters.** The verb, arm and knob rosters are derived, so they cannot drift from what the parser takes. A crate unit test holds the one hand-written line: every `TOP_LEVEL_FLAGS` entry other than the help flags and the verbs is spelled on it. The test also asserts that the help carries each verb, each arm-table row and both pointer arms. A gate over the help would judge text the adopter does not author. **Honest limit:** an arm's own options are named on that arm's usage line, which an argument it does not take prints, never in `--help`.

`native/src/main.rs`' test module gains the test. It extends `a_verb_word_names_its_flag_and_the_help_names_both_spellings` or sits beside it.

### (3) The cases {mechanical}

**Not yet applied.** The crate test of delta 2 is the case. It asserts, over `adopter_usage()`:

- each `installer::VERBS` flag is on its own line;
- each `emit::arms()` row appears;
- each `TOP_LEVEL_FLAGS` entry other than `-h`, `--help` and the verbs appears;
- `--list` and `--emit knob-roster` appear.

It also asserts that the roster the help carries after the adopter usage is byte for byte the roster the no-subcommand path prints after its refusal line. No fixture pair is owed, because no gate is added.

### (4) The declarations {mechanical}

**Not yet applied.** `.workflow/release-declarations.md` gains a `--help` bullet under *Behavior changes*: `--help` now prints the binary's whole roster after the adopter usage, with `--list` and `--emit knob-roster` named for the gates and the knobs. It still exits 0, so nothing is to be done (gate-sdk/SPEC.md §The non-gate arm). Nothing narrows, so no break is declared.

## Producers and consumers

- **The rendered roster.** Producer: the one renderer in `native/src/main.rs`, reading `installer::VERBS`, the usage line and `emit::arms()`. Consumers: `--help` (stdout, exit 0), the no-subcommand path (stderr, exit 2), and the adopter or agent reading either.
- **The coverage test.** Producer: the crate test. Consumer: `cargo test` under §check-crate-arms' test arm, and the `gates` workflow.
- **Point 2.** No name is minted: no knob, arm or gate is added.
- **Point 5.** No narrowing. The help's stdout widens, and the bootstrap's probe reads its exit status alone. The no-subcommand path gains one pointer line on stderr at the same exit.
- **Point 6.** No corpus member is newly obliged. A future hardcoded flag is obliged to its usage line by the test, which is the intended pressure.

## Existing sections updated

Roster probe: `git grep -n -e 'gives both usages' -e 'prints the whole roster' -e 'gate-harness usage' -- gate-sdk/SPEC.md installer/SPEC.md native/src docs/*.md`, run over those paths. The `docs/` hits are the generated mirrors alone.

- installer/SPEC.md §The verbs: the `--help` sentence (delta 1).
- gate-sdk/SPEC.md §The non-gate arm: the roster paragraph and the refusal paragraph (deltas 1, 2).
- `native/src/main.rs` (deltas 1 to 3).
- `.workflow/release-declarations.md` (delta 4).
- The generated projections `docs/gate-sdk/SPEC.md` and `docs/installer/SPEC.md`, regenerated by the commands `docs/generated-projections.md` rosters (deltas 1, 2).

## Retired spellings

- None — the "Run with no arguments" help line is output text, not a name, and no spelling is retired.

## Definition of Done

- [ ] **Causal completeness:** every point of canon-kit/SPEC.md §The causal-completeness check holds for the renderer and the test.
- [ ] **Instruction surfaces: instruction only:** the help lines name what to run and carry no grounds.
- [ ] **Merged with no information lost:** §The non-gate arm owns the roster and the refusal once, and installer/SPEC.md §The verbs points to it.
- [ ] **Amendment deleted:** this file is removed on merge (`ls gate-sdk/SPEC-*.md`).
- [ ] **Removals propagated:** `## Retired spellings` holds.
- [ ] **Entry moved:** `binary-help-coverage` moves to Done before the drain stage.
- [ ] **Gaps filed:** cross-component gaps discovered during the work are filed as debt tasks. A causal gap found at build time is resolved in that session, not deferred.
