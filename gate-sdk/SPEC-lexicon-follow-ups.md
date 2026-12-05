# SPEC amendment: lexicon-follow-ups

Pairs `lexicon-adopter-follow-ups`. An adopter whose rename tables retire about forty names cannot arm `check-tree-terms`' lexicon arm until three changes land, and the second-vendor review of the reader found two more edges in the same function: a blank collapse the section never states, and a lexicon read through a tracked symbolic link. The lexicon surface is unreleased since v0.68.0, so each change ships with it and no adopter loses a received behavior.

**Direction (queue entry):** the five changes with their fixtures and the gate-sdk/SPEC.md sentences, or a recorded refusal of any. The seam is the set record's: the retired-name boundary, the `TERM-RETIRED`-scoped exempt knob and the count arm are gate-sdk mechanism, the knob's default empty; every retired name and exempt glob is consumer config; the kits' own lexicon stays kit data.

**What the tree does today**, each bullet with the probe that settled it:

- `lexicon::mentions` collapses the line's blanks and then calls the deny-term matcher `tree_terms::word_hit`, whose boundary is `is_ascii_alphanumeric`, so `_` breaks a word. Probe: `grep -n 'fn collapse\|fn mentions' -A3 native/src/lexicon.rs`; `grep -n 'is_ascii_alphanumeric' native/src/gates/tree_terms.rs`. A scratch repository whose own lexicon retires `old` reds `[TERM-RETIRED]` on a line holding `item_old`.
- `word_hit` is released: v0.68.0 ships it as the deny-term matcher, and `native/src/lexicon.rs` does not exist at v0.68.0. Probe: `git show v0.68.0:native/src/gates/tree_terms.rs | grep -n 'fn word_hit'`; `git cat-file -e v0.68.0:native/src/lexicon.rs` fails. The survey record's 2026-12-05 scope block, witness re-run at this stage, lists the lexicon reader and term-overlap as unreleased.
- `mentions`' `spec:` comment cites "each run of blanks in the line read as one space", a sentence §The lexicon lacks; §check-tree-terms says a retired name "hits a line as a deny term does", which the collapse already contradicts. Probe: `grep -n 'run of blanks' gate-sdk/SPEC.md native/src/lexicon.rs`.
- `read_one` tests the named path with `symlink_metadata`, checks the path is listed in the index, then reads with `fs::read`, which follows a link. In the scratch repository a lexicon tracked as a file link (index mode `120000`) is read through its link, while one named through a linked directory is listed by no `ls-files` and already refused at exit 2 as outside the index. Probe: `grep -n 'fn read_one' -A20 native/src/lexicon.rs`; the scratch run is journaled.
- No knob skips the retired names alone, and no arm counts their hits without failing. `GATE_SDK_TREE_TERMS_PRUNE_PATHS` drops every pattern and term from a whole directory. Probe: `grep -n 'LEXICON\|PRUNE_PATHS' native/src/knobs/gate_sdk.rs`; `grep -n '"--emit-term' native/src/emit/mod.rs`.

## What changes

### (1) The lexicon's own match, its blank collapse stated {design-bearing} {user-facing: narrows the retired-name hit set, a name joined by `_` no longer hitting}

**Decision (spec stage):** the lexicon takes a boundary of its own, and the deny-term matcher is left as v0.68.0 shipped it. Widening `word_hit` would stop a deny term hitting `acme_x`, loosening a released leak guard, which is a declared break. The blank collapse is kept and stated rather than dropped: a term is already compared after the same collapse, and dropping it from the line alone would make a row's phrase miss a line that aligns it with a tab.

**Not yet applied.** In gate-sdk/SPEC.md §The lexicon, after the paragraph *A row with fewer than three fields…*, a paragraph:

> **A name hits a line** where it occurs with no ASCII letter, digit or `_` on either side, ASCII case folded, each run of blanks in the line read as one space. The test reads the two characters beside the occurrence and nothing of the name's own edge characters, so a name opening or closing on a non-word character takes no special handling. A retired `pins` hits `(pins)` and `pins-x`, never `item_pins` or `pins2`; a retired `old name` hits `old  name` and a tab-split spelling; a retired `[notes]` hits `see [notes]` and `([notes])`, never `x[notes]` or `[notes]x`; a retired `Ask::Pin` hits `use Ask::Pin;` and `Ask::Pin(`, never `Ask::Pinned` or `MyAsk::Pin`. §check-tree-terms reads an own lexicon's retired names by this match, and `--emit term-overlap` an operand's tool terms.
>
> - **Why the neighbours decide and the name's edges do not.** One rule serves every spelling a rename table holds, with no per-name edge classification to state or get wrong. **Honest limit:** a retired `.pin` never hits `item.pin`, since a letter stands beside its opening dot, so a name is retired by the spelling a codebase writes whole, such as `icebox.pin`.
> - **Why `_` joins a word here and not in a deny term.** A lexicon's names are the identifiers a codebase spells, where `_` joins the words of one name. A deny term is a leak guard (§The deny-term list), where `acme_x` must still hit `acme`.
> - **Why the line's blanks collapse.** A term and a retired name are compared after the same collapse, so the line is read the way the row is.

§check-tree-terms' retired-name bullet reads "hits a line by the lexicon's match (§The lexicon)" in place of "hits a line as a deny term does". §The lexicon's term-overlap paragraph reads "at its first hit in that file by the lexicon's match" in place of "by the deny-term match".

`lexicon::mentions` in `native/src/lexicon.rs` takes its own boundary test over the collapsed line, a word byte being an ASCII letter, digit or `_`, read on the byte before and the byte after each occurrence whatever the name's own first and last bytes are, and stops calling `tree_terms::word_hit`; its `spec:` comment cites the new sentence. `word_hit` is unchanged.

### (2) A symbolic-link lexicon is refused {design-bearing} {user-facing: narrows the admitted lexicon paths}

**Decision (spec stage):** refused, over requiring the link's target tracked and inside the tree. The index records a link's target path and never the rows, and a clone with links off (`core.symlinks=false`, the usual Windows setting, inferred) checks the link out as a file holding that path. Reading through a resolved target would still need a second reader to resolve the link from the index blob on such a clone, so the verdict stays a function of the commit only if the link is refused.

**Not yet applied.** In §The lexicon, the refusal sentence reads:

> A file a knob names that is missing, present and not in the index, or a symbolic link in the index or in the working tree, is exit 2; one present, tracked and unreadable is exit 3.

The **Why the index** paragraph gains: "A link is refused rather than read through, since the index holds its target's path and never its rows, and a clone checking links out as files reads that path as the lexicon. A lexicon named through a linked directory is in no index listing and is refused as untracked."

`read_one` refuses where `symlink_metadata` reports a link or the path's index entry has mode `120000`, read with `ls-files -s`, naming the knob and the path, with the help line "name the file the link points to, tracked inside the tree". The refusal comes before the read, so no link is followed.

### (3) `GATE_SDK_LEXICON_EXEMPT`, an exempt list for the retired names alone {design-bearing} {user-facing: new knob, default empty}

**Not yet applied.** §Layout and configuration's knob list gains, after `GATE_SDK_TOOL_LEXICONS`:

> - `GATE_SDK_LEXICON_EXEMPT` (default empty): space-separated globs, each matched whole against a path relative to the repository root, `*` crossing `/`, as `# rule-scope:` matches (§check-commit-msg). A tracked file whose path one matches is not judged for an own lexicon's retired names by §check-tree-terms, in both modes, or by `--emit term-retired`; every pattern and deny term still judges it.

§check-tree-terms gains, after the retired-name bullet:

> - **An exempt path.** A path `GATE_SDK_LEXICON_EXEMPT` matches takes no `[TERM-RETIRED]` record, since a migration note or a refusal test names a retired name by design. The prune paths would drop every pattern and term from a whole directory. A value holding a root, or an empty, `.` or `..` component, refuses at exit 2 naming the knob before any file is read, since it matches no path the listing yields.

The **Cheap filter, then match** paragraph's last sentence gains: "The same function answers whether the retired names judge the path, so the two modes and `--emit term-retired` exempt a path alike." The armed-by list is unchanged, since the knob arms nothing.

In `native/src/gates/tree_terms.rs`, `Set` carries the exempt globs and `judging` answers the retired names' reach beside the rules, the glob matched against the root-relative path an id's scope is matched against. `prepare` reads and refuses the knob. The knob takes a `words()` row beside the lexicon knobs in `native/src/knobs/gate_sdk.rs` and joins check-tree-terms' declared knob list in `native/src/gates/mod.rs`.

### (4) `--emit term-retired`, the count arm for a first rollout {design-bearing} {user-facing: new arm}

**Not yet applied.** In §The lexicon, after the term-overlap paragraphs:

> **`--emit term-retired` prints where the tree still spells a retired name**, so a rollout burns the hits down before the gate enforces them. It prints one row per own retired name per line it hits, `<path>:<line>:<name>`, the path relative to the repository root and the name as its row spells it, running to the row's end and free to hold `:`, ordered by path in byte order, then line, then folded name. A binary file prints `<path>:-:<name>` once per name across the file. It reads the tracked tree from the repository root wherever it runs, through §check-tree-terms' per-path filter, the exempt knob included. Its self-exempt paths are read as names alone, so no pattern-file refusal is raised. No row means the gate, run from the repository root, records no `[TERM-RETIRED]`.
>
> It takes no argument. Outside a work tree it refuses at exit 2 before anything else, as §check-tree-terms does. Within one it exits 0 with rows or none, and prints nothing while no own lexicon is declared. The lexicon refusals, the prune-path refusal and the exempt knob's refusal are its own, at their exits. It reads `GATE_SDK_LEXICONS` as every reader does, so a rollout sets it in the run's environment, burns the rows to none, then names the lexicon in the knob file. It declares the knobs §check-tree-terms declares.
>
> - **Why the row prints the name, where a gate record never prints the line.** A gate record is redacted because a pattern file may be private. A retired name comes from a tracked lexicon, so the row publishes nothing the tree does not, and a burn-down needs the name it replaces.

The arm is `native/src/emit/term_retired.rs`, registered as `--emit-term-retired` in `native/src/emit/mod.rs` beside `--emit-term-overlap`. It shares `tree_terms`' per-path filter and `lexicon::mentions`, and no second copy of either.

### (5) The cases {mechanical}

**Not yet applied.**

- `native/src/lexicon.rs`' tests: a retired `pins` hits `(pins)`, `pins-x` and `PINS`, and misses `item_pins`, `pins_x` and `pins2`; a phrase hits across a tab and across two spaces. The edges of a non-word name: a retired `[notes]` hits `see [notes]` and `([notes])` and misses `x[notes]` and `[notes]x`; a retired `Ask::Pin` hits `use Ask::Pin;` and `Ask::Pin(` and misses `Ask::Pinned`, `MyAsk::Pin` and `Ask::Pin_x`; a retired `icebox.pin` hits `icebox.pin()` and misses `xicebox.pin` and `icebox.pins`. `native/src/gates/tree_terms.rs`' tests: `word_hit` still hits `acme` in `acme_x`, pinning the deny-term boundary unchanged.
- `gate-sdk/gate-tests/check-tree-terms.test.sh`, in the lexicon sandbox: a retired name joined by `_` stays clean. A lexicon tracked as a file link is exit 2 with no row read; where `ln -s` fails for want of a privilege the case skips and declares, as the dangling-link arm does. Under `GATE_SDK_LEXICON_EXEMPT` a retired name in a matching path is clean while a deny term on that path still reds, and a rooted value is exit 2. `--emit term-retired` prints a hit's row and none for an exempt path or a `_`-joined name, prints a row whole for a name holding `:`, exits 0 with rows, prints nothing with no own lexicon, is exit 2 on a missing lexicon and outside a work tree, and refuses an argument at exit 2. Run below the root, it prints the same rows.
- `gate-sdk/gate-tests/commit-msg-range.test.sh`: a commit adding a retired name on an exempt path stays clean in range mode.
- `gate-sdk/smoke/install.sh`, the lexicon leg: a tracked file spelling the own lexicon's retired name once as a word and once joined by `_` yields one `--emit-term-retired` row, and none with the file's path in `GATE_SDK_LEXICON_EXEMPT`.
- §check-tree-terms' lexicon-cases paragraph and its range-cases paragraph name these cases.

### (6) The declarations {mechanical}

**Not yet applied.** In `.workflow/release-declarations.md`, all three on the unreleased lexicon surface, none a break:

- The pending `check-tree-terms` bullet under *New and tightened gates* says a retired name hits with no letter, digit or `_` beside it, that a named lexicon that is a symbolic link is refused at exit 2, and that `GATE_SDK_LEXICON_EXEMPT` keeps its paths from the retired names alone.
- *Knob changes* gains a `GATE_SDK_LEXICON_EXEMPT` bullet: new, words, default empty; nothing to do.
- *Behavior changes* gains an `--emit term-retired` bullet: new; nothing to do; run it with the lexicon named in the environment before naming it in the knob file.

`word_hit` is unchanged, so the released deny-term arm takes no bullet.

## Producers and consumers

- **The lexicon match.** Producer: `lexicon::mentions`. Consumers: check-tree-terms' tip scan and range mode, `--emit term-overlap`'s operand reading, `--emit term-retired`.
- **The symbolic-link refusal.** Producer: `lexicon::read_one`. Consumers: every lexicon reader through `read_both`, check-tree-terms, `--emit term-overlap` and `--emit term-retired`, at exit 2.
- **`GATE_SDK_LEXICON_EXEMPT`.** Producer: the consumer's knob file or environment, defaulted empty by its knob row. Consumers: check-tree-terms' per-path filter in both modes, `--emit term-retired` through the same filter. Roster readers: the knob table, check-tree-terms' declared knobs (and the count arm's, which are the same list), §Layout and configuration's knob list.
- **`--emit term-retired`'s rows.** Producer: the arm. Consumer: the adopter's rollout, reading the rows and exit 0. No machine reader is minted.
- **Point 2.** Two names are minted, the knob and the arm. Their roster readers are the knob table, the declared-knob lists, the emit arm table and §Layout and configuration's knob list, each named above and in the sections below.
- **Point 5.** Three narrowings. The retired-name hit set narrows: red condition, a line whose retired name stands beside `_` stops redding, and nothing green turns red. The admitted lexicon paths narrow: red condition, a consumer naming a linked lexicon meets exit 2 where its rows were read. The judged corpus narrows under the knob: red condition, a retired name on a matching path stops redding, while its patterns and deny terms still judge it.
- **Point 6.** No corpus member is newly obliged. The kits' own lexicon is a regular tracked file, and this repo sets no exempt glob.

## Existing sections updated

Roster probe: `git grep -n -e 'deny-term match' -e 'as a deny term does' -e 'GATE_SDK_TOOL_LEXICONS' -e 'Cheap filter' -e 'lexicon cases' -e 'whole word' -- gate-sdk/SPEC.md docs/ddd.md installer/SPEC.md`, run over those paths; installer/SPEC.md has no hit.

- gate-sdk/SPEC.md §The lexicon: the match paragraph, the refusal sentence and **Why the index**, the term-overlap operand sentence, the count arm (deltas 1, 2, 4).
- gate-sdk/SPEC.md §check-tree-terms: the retired-name bullet, the exempt bullet, **Cheap filter, then match**, the lexicon-cases and range-cases paragraphs (deltas 1, 3, 5).
- gate-sdk/SPEC.md §Layout and configuration: the knob list (delta 3).
- `native/src/lexicon.rs`, `native/src/gates/tree_terms.rs`, `native/src/emit/term_retired.rs`, `native/src/emit/mod.rs`, `native/src/knobs/gate_sdk.rs`, `native/src/gates/mod.rs` (deltas 1 to 5).
- `gate-sdk/gate-tests/check-tree-terms.test.sh`, `gate-sdk/gate-tests/commit-msg-range.test.sh`, `gate-sdk/smoke/install.sh` (delta 5).
- `docs/ddd.md` §An example: "A retired name matches as a whole word" gains that `_` joins a word, and the adoption steps gain a `--emit term-retired` run before the lexicon is named (deltas 1 and 4).
- `.workflow/release-declarations.md` (delta 6).
- The generated projections, `docs/gate-sdk/SPEC.md` and `docs/llms-full.txt` (which mirrors `docs/ddd.md`), regenerated by the commands `docs/generated-projections.md` rosters (all deltas).

## Retired spellings

- None — the knob and the arm are new names, and every existing name keeps its spelling.

## Definition of Done

- [ ] **Causal completeness:** every point of canon-kit/SPEC.md §The causal-completeness check holds for each new state, event, interface and obligation.
- [ ] **Instruction surfaces: instruction only:** the refusals and the arm's usage name what to do and carry no grounds.
- [ ] **Merged with no information lost:** §The lexicon reads as one document with the match rule defined once, and §check-tree-terms points to it.
- [ ] **Amendment deleted:** this file is removed on merge (`ls gate-sdk/SPEC-*.md`).
- [ ] **Removals propagated:** `## Retired spellings` holds.
- [ ] **Entry moved:** `lexicon-adopter-follow-ups` moves to Done before the drain stage.
- [ ] **Gaps filed:** cross-component gaps discovered during the work are filed as debt tasks. A causal gap found at build time is resolved in that session, not deferred.
