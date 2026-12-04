# SPEC amendment: tree-terms-pattern-files

Pairs `tree-terms-vocabulary-knob`. `check-tree-terms` reads its pattern set from the leak-ban roster it shares with `check-commit-msg`. A repository whose leak list bans, in commit messages, words its tracked text legitimately holds therefore cannot register the tree scan: one adopter reports 1159 hits and leaves the gate off. Two adopters ask for the same thing, a declared list of retired terms that a text scan refuses, enforced over the tree without the leak list. This amendment gives the tree scan a pattern source of its own. It is a plain list of pattern files in the grammar the scan already reads.

**Direction (queue entry, lead-relayed):** a vocabulary pattern knob for the tree scan, apart from the leak ban, framed as a declared retired-terms list that a text scan refuses. The set record gives spec the knob's name and its resolution. The name is `GATE_SDK_TREE_TERMS_PATTERN_FILES`, and its resolution is delta 1. **Sized small:** one table row, one branch in `prepare`, the help's wording and the cases, a fraction of a build session.

**What the tree does today**, each bullet with the probe that settled it:

- The tree scan's pattern set is the positional list, else the two shared message-pattern knobs, through `commit_msg::resolve_files`. Probe: `grep -n "fn prepare" -A16 native/src/gates/tree_terms.rs`.
- The gate's only knob of its own is `GATE_SDK_TREE_TERMS_PRUNE_PATHS`. Probe: `grep -n "TREE_TERMS" native/src/knobs/gate_sdk.rs`.
- Both fixture cases pass a positional pattern file, so neither reaches the knob path. `check-tree-terms.test.sh` holds the knob-resolution cases. Probe: `head -3 gate-sdk/gate-tests/check-tree-terms/good/args gate-sdk/gate-tests/check-tree-terms/bad/args`.
- Both modes' help name a leak: "leaked local/private term" and "remove the leaked term". Probe: `grep -n "leaked" native/src/gates/tree_terms.rs`.
- docs/ddd.md's worked example points the scan at a retired-synonym list through `GATE_SDK_MSG_PATTERN_FILES`. That replaces the leak list for the run, and it is the only route available today. Probe: `grep -n "GATE_SDK_MSG_PATTERN_FILES" docs/ddd.md`.

## What changes

### (1) The tree scan's own pattern source {design-bearing} {user-facing: the queue entry's direction, a vocabulary pattern knob for the tree scan apart from the leak ban, its name and resolution the spec's per the set record}

**Not yet applied.** In gate-sdk/SPEC.md §check-tree-terms, the lead paragraph's sentence "It is the tracked-files half of the leak ban, sharing one pattern source with §check-commit-msg (`gate_msg_pattern_files`) so the two halves cannot drift apart." becomes:

> By default it is the tracked-files half of the leak ban, sharing one pattern source with §check-commit-msg (`gate_msg_pattern_files`) so the two halves cannot drift apart. A consumer may give it a source of its own (below).

A new paragraph follows *Its terms arm*:

> **`GATE_SDK_TREE_TERMS_PATTERN_FILES` gives the tree scan a pattern source of its own**, such as a list of retired terms. It names ERE pattern files, whitespace-separated, each a path from the repository root, and its default is empty. When it is set non-empty, its files are the scan's pattern set in both modes, in place of the two message-pattern knobs' files, which §check-commit-msg still reads.
>
> - Precedence: the positional list outranks the knob, and the knob outranks the shared pair.
> - Every file it names is required. A missing one is exit 2 and an unreadable one exit 3, the shared required knob's rule. A file it names need not be tracked: a retired-terms list is vocabulary, and a list of private terms belongs in `GATE_SDK_DENY_TERMS`.
> - `GATE_SDK_DENY_TERMS` is still read beside it, as it is beside a positional list.
> - The files take the grammar the shared pair takes, `# rule:` ids and their attributes included, so a retired-terms list names each retired word under an id of its own.
>
> - **Why a separate source.** A retired synonym is vocabulary, not a leak. Folded into the shared pair, it would also refuse every commit message that names the word. And a repository whose leak list bans in commit messages what its tracked text holds could not run the tree scan at all.
> - **Why the deny terms stay beside it.** A deny-term list holds what may never be tracked, by its own contract (§The deny-term list), so no choice of pattern source drops it.
> - **The leak ban on the tree as well.** The knob replaces the shared pair for the tree scan, so the leak ban stops reaching tracked files unless the tracked message-pattern file is named among the knob's files. Name it there to keep both.
>
> When the knob is in force, the scan's clean line says so once: `TREE-TERMS: clean (… ; patterns from GATE_SDK_TREE_TERMS_PATTERN_FILES, the shared message patterns not scanned)`, in both modes. The line is the gate's existing verdict line, so no new surface is added. A red record already carries the rule id of the list a hit came from.

The self-exemption sentence in *Two skips* becomes: "a pattern file the gate resolved, by the branch that supplied the patterns: the positional list alone when one is given; else this knob's files together with the two shared knobs' files, which stay exempt when the knob displaces them; else the two shared knobs' files". A pattern list contains what it bans, whichever reader takes it, and a positional list displacing the shared pair leaves that pair non-exempt, as today. `prepare` reads the shared pair's names with `walk::knob_words`, names only, so none of the shared pair's required-file refusals are raised for a file the knob displaces.

The *armed-by* sentence becomes: "The member declares `# armed-by: content` over the two shared pattern knobs, `GATE_SDK_TREE_TERMS_PATTERN_FILES` and `GATE_SDK_DENY_TERMS`". It gains the honest limit: "`doctor` reads the union, so under the knob a live line in a shared file the scan no longer reads can show the gate armed." `gate-sdk/checks/check-tree-terms.gate`'s `# armed-by:` line gains the knob. The descriptor's `couples=` token is checked by `check-reads-couples` at build, and the knob is added there if that gate asks.

*One resolution, two readers* gains: "`GATE_SDK_TREE_TERMS_PATTERN_FILES` sits above that shared resolution and is read by this member alone."

§Layout and configuration's knob list gains a bullet after `GATE_SDK_TREE_TERMS_PRUNE_PATHS`:

> - `GATE_SDK_TREE_TERMS_PATTERN_FILES` (default empty): space-separated ERE pattern files from the repository root that §check-tree-terms reads in place of the two message-pattern knobs' files; no other gate reads it.

`native/src/knobs/gate_sdk.rs` gains the row `Row::scalar("GATE_SDK_TREE_TERMS_PATTERN_FILES", "").empty_takes_default().words()`. `prepare` in `native/src/gates/tree_terms.rs` reads it between the positional list and `resolve_files`, holding each named file to the required file's two refusals. It adds the knob's files to the self-exempt set beside the shared pair's.

### (2) The help names a term, not a leak {mechanical} {user-facing: the queue entry's direction, a retired-terms list the same scan refuses, so the red no longer calls every hit a leak}

**Not yet applied.** Both modes' red lead line drops "(leaked local/private term)". The tip scan's help becomes:

> help: remove or replace the term on the line each record names; the record carries the rule id, never the term. A private term list belongs in a gitignored local file, never in a tracked one.

The range mode's help becomes "remove or replace the term on the line each record names, in the commit that adds it; the record carries the rule id, never the term", followed by the rewrite remedy as today. The rule id in each record says which list a hit came from.

### (3) The worked example takes the knob {mechanical} {user-facing: the queue entry's direction, the retired-synonym use the example already shows}

**Not yet applied.** In docs/ddd.md §An example, the paragraph before the command and the command become a standing configuration:

> Register the tree scan, which no install profile registers for you (pass `--with-gate check-tree-terms` to `init`, or add the name to your `gates.list`), and name the list in your `gate-sdk-config.knobs`. The tree scan then reads it in place of the commit-message leak patterns:
>
> ```
> GATE_SDK_TREE_TERMS_PATTERN_FILES = cargo-terms.list
> ```

The `door-contributor` comment and the `run-gates.sh` command it labels go. The page's mechanisms bullet is unchanged.

### (4) The cases {mechanical}

**Not yet applied.** The good/bad pair is unchanged: both of its cases pass a positional pattern file, which outranks the knob. Adding the knob there would leave the pair's proofs of the positional path unproved. The knob's cases join the env-knob resolution cases in `gate-sdk/gate-tests/check-tree-terms.test.sh`, each in that file's sandbox repository:

- with the knob naming a retired-terms file, a tracked file carrying a retired word reds under its id, and a tracked file matching only the shared message-pattern file stays clean;
- the knob naming a missing file is exit 2;
- the knob's own file, which holds the retired word, is self-exempt;
- a deny term still reds beside the knob;
- the positional list outranks the knob, and a shared message-pattern file is not exempt in that case;
- under the knob, the shared message-pattern file is exempt from the scan though it holds the patterns it bans;
- under the knob, the clean line names the knob and says the shared patterns are not scanned, and without the knob it does not.

The range mode's case joins `commit-msg-range.test.sh`: a commit adding a retired word reds under the knob.

## The seam

The knob, its precedence, the matcher and the record are kit mechanism. The retired words, their ids and the files that hold them are consumer config and rule content. No kit file names a domain word, and the docs/ddd.md example is fictional by construction. A file the knob names may be hand-kept or generated, for example from a term list. The gate reads the file and never its source.

## Producers and consumers

- **The knob's value.** Producer: a consumer's `gate-sdk-config.knobs`, or the environment, as a scalar. Its enabling configuration is a consumer that keeps a retired-terms list, the deployed use two adopters asked for. Consumer: `prepare`, in both modes.
- **The pattern files it names.** Producer: the consumer. Consumers: `read_patterns`, the self-exempt set, and `doctor` through `# armed-by:`.
- **Point 2, roster-holding readers.** The new name reaches several rosters:
  - gate-sdk's table;
  - `--emit knob-roster`, which renders every row;
  - `check-docs-cmd`'s static names, which take every row;
  - the `# armed-by:` line;
  - §Layout and configuration's knob list.

  Probe: `git grep -n "GATE_SDK_TREE_TERMS_PRUNE_PATHS" -- . ':!*/SPEC-*.md'`, run at merge for each roster that lists the gate's existing knob.
- **Point 5, narrowing.** Setting the knob narrows the tree scan's pattern corpus from the shared pair to the knob's files. Red condition: a tracked file that matched only a shared pattern no longer reds under the tree scan, and the commit-message half still refuses it in a message. Unset, nothing narrows.
- **Point 6.** No corpus member is newly obliged.
- **Fields.** The record is unchanged. Its id names the rule, whichever list it came from.

## Existing sections updated

Roster probe: `git grep -n -e "check-tree-terms" -e "TREE_TERMS" -e "leaked" -- . ':!*/SPEC-*.md'`, run over the whole tracked tree, since a path-scoped run missed the gate registry, the doctor quote and the generated projection.

- `gate-sdk/SPEC.md`:
  - §check-tree-terms: the lead paragraph, the knob paragraph, *Two skips*, *armed-by* and *One resolution, two readers* (delta 1); the test-file paragraph (delta 4);
  - §Layout and configuration, the knob bullet (delta 1);
  - the prose that states one shared pattern source without qualification: §check-commit-msg's consumer-copy and "one pattern source feeds two readers" sentences, the `msg-patterns.list` bullet in the layout section, and §check-tree-terms' invariant sentence, each gaining "by default" (delta 1).
- `gate-sdk/checks/check-tree-terms.gate`, the `# armed-by:` line and the `# spec:` line's "tracked-files half of the leak guard" (delta 1).
- `native/src/knobs/gate_sdk.rs` and `native/src/gates/tree_terms.rs` (deltas 1 and 2).
- `native/src/gates/mod.rs`, the gate's knob declaration row and the comment that calls the two pattern-file knobs this gate's shared pair (delta 1).
- `installer/SPEC.md` §doctor, the quoted disarmed render of `check-tree-terms`, which names the armed-by knobs (delta 1); `native/src/installer/doctor.rs` joins them from the descriptor and needs no edit.
- `gate-sdk/gate-tests/check-tree-terms.test.sh` and `gate-sdk/gate-tests/commit-msg-range.test.sh` (delta 4); the first holds hard-coded assertion and case counts that its added cases move.
- `docs/ddd.md` (delta 3).
- `docs/llms-full.txt`, the generated projection embedding docs/ddd.md, regenerated with `--emit llms --write` (delta 3).
- `.workflow/release-declarations.md`, under Knob changes a bullet ``- `GATE_SDK_TREE_TERMS_PATTERN_FILES` — new`` (delta 1), and under Behavior changes a bullet led by the bolded `check-tree-terms` for the neutral red wording (delta 2).
- `docs/gate-sdk/SPEC.md` and `docs/installer/SPEC.md`, the generated mirrors (all deltas).

## Retired spellings

- None — the help drops a phrase but no name. The positional form and both shared knobs keep their spellings.

## Definition of Done

- [ ] **Causal completeness:** every point of canon-kit/SPEC.md §The causal-completeness check holds for each new state, event, interface and obligation.
- [ ] **Instruction surfaces: instruction only:** the help and the worked example instruct and carry no grounds.
- [ ] **Merged with no information lost:** §check-tree-terms reads as one document with the knob beside the shared resolution.
- [ ] **Amendment deleted:** this file is removed on merge (`ls gate-sdk/SPEC-*.md`).
- [ ] **Removals propagated:** `## Retired spellings` holds.
- [ ] **Entry moved:** `tree-terms-vocabulary-knob` moves to Done before the drain stage.
- [ ] **Gaps filed:** cross-component gaps discovered during the work are filed as debt tasks. A causal gap found at build time is resolved in that session, not deferred.
