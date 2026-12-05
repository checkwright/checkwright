# SPEC amendment: lexicon

Pairs `ubiquitous-language-audit`. An adopter keeps its vocabulary as convertible data and waits for a shared format this repo owns before it ports its own language gate: each tool publishes a machine-readable list of its terms (term, one meaning, a context, retired old names), and a consumer declares the lists it keeps and the lists of the tools it uses. This amendment names that format, gives `check-tree-terms` the two readings the entry asks for, adds the overlap report as an arm, ships the kits' own list, and rules the adopter's two divergence rows with their renames. The help-coverage limb rides `binary-help-coverage`, still deferred.

**Directions in force (set record and entry, lead-relayed):** the format's grammar and its reader are gate-sdk mechanism; the kits' own list is kit data by the voice-not-content discriminator (gate-sdk/SPEC.md §The provenance seam); an adopter's lists, glossary and paths are consumer config, each named by a knob and off by default. The consumer declares lists without a kit edit. A rename reaching a public gate's output or a knob is a declared change. The lead advised against a TOML shape: every kit-owned consumer config is a `.knobs` or `.list` file.

**What the tree does today**, each bullet with the probe that settled it:

- "term list" already names a deny-term list: gate-sdk/SPEC.md §The deny-term list says "A term list or §check-binary-strings' shape list takes none", and §check-tree-terms' pair "names a term list inside its tree". Probe: `grep -n -i 'term list' gate-sdk/SPEC.md`. A second format under the same name would give one noun two grammars, the defect this unit exists to catch, so the format is named **lexicon** (delta 1).
- canon-kit's glossary is a prose page: its term set is the bold lead-ins and first table column of one section, read by the align-only `check-surface-duplication`, with no context and no retired-name field. Probe: `./native/target/release/checkwright-gates --emit md-section canon-kit/SPEC.md "check-surface-duplication"`.
- gate-sdk may depend on no other kit's format: gate-sdk/SPEC.md states "gate-sdk cannot depend on queue-kit" for the substrate. Probe: `grep -n 'cannot depend on' gate-sdk/SPEC.md`.
- `check-tree-terms` reads ERE pattern files and deny-term lists, never a structured vocabulary file. Probe: `grep -n 'fn prepare' -A20 native/src/gates/tree_terms.rs`.
- This repo registers `check-tree-terms` and sets none of its vocabulary knobs. Probe: `grep -n 'check-tree-terms' scripts/gates.list; grep -n 'TREE_TERMS\|DENY_TERMS' scripts/gate-sdk-config.knobs`.
- The rename surface: every `lane` and `track` occurrence over the five SPECs and the crate, read for its sense at this stage. Probe: `git grep -n -i -w -E 'lanes?|tracks?' -- gate-sdk/SPEC.md delegation-kit/SPEC.md guard-kit/SPEC.md queue-kit/SPEC.md lifecycle-kit/SPEC.md native/src`. The scope survey's per-kit lane counts reproduce, guard-kit 51, delegation-kit 11, gate-sdk 5, queue-kit 1, lifecycle-kit 1; they sum to 69, not the 71 its finding states.

## What changes

### (1) The lexicon format {design-bearing} {user-facing: the set record's seam direction and the entry's term-list proposal, a shared format this repo owns, kept as `.list` per the lead's advice}

**Not yet applied.** gate-sdk/SPEC.md gains a section after §The deny-term list:

> ### The lexicon
>
> A lexicon is a tool's or a project's vocabulary as data: each term it uses, the one meaning it gives the term in a named context, and the names the term retired. `GATE_SDK_LEXICONS` names the lexicons a tree speaks, `GATE_SDK_TOOL_LEXICONS` those of the tools it uses (§Layout and configuration); §check-tree-terms and `--emit term-overlap` read them.
>
> **A lexicon is UTF-8 text read line by line.** A blank line, or one whose first non-blank character is `#`, is skipped. Every other line is a row of tab-separated fields:
>
> `<term> TAB <context> TAB <meaning> [TAB <retired name>]…`
>
> - `<term>` is the word or phrase, trimmed and non-empty. Two terms are the same when they are equal after ASCII case folding and each run of blanks is one space.
> - `<context>` names the bounded context the meaning holds in, matching `[a-z0-9][a-z0-9-]*`. A tool's own lexicon uses one context; a project's may use several.
> - `<meaning>` is one line of prose, trimmed and non-empty. Two meanings are the same when they are equal after the same blank collapse, with no case folding.
> - Each `<retired name>` is a spelling the term replaced, trimmed and non-empty, compared as a term is.
>
> A row with fewer than three fields, an empty field, a context off its grammar, a second row for one term and context, or a retired name equal to a term the same file defines in the same context, is malformed. A malformed lexicon is exit 2 naming the file, the line and the field, never the row. A file a knob names that is missing, or present and not in the index, is exit 2; one present, tracked and unreadable is exit 3. **Why the index.** The verdict is a function of the commit, so CI and every clone reach the same one, and a lexicon outside the index would differ by machine (§check-tree-terms, the tracked tree as the corpus).
>
> - **Why a format of its own and not the glossary table.** canon-kit's glossary is a prose section a reader browses, with no field for a context or a retired name, and this kit's mechanism depends on no other kit's format. A consumer generating its glossary from its lexicon, or the reverse, joins the two.
> - **Why tab-separated rows.** A row carries three fields and an open list, one value per key cannot hold it, so the knob file's grammar does not fit; a tab never occurs inside a one-line meaning, and a foreign tool converts the rows with a split.
> - **Why the retired names live on the row.** A retired name belongs to the term that replaced it, so one row says both what to write and what no longer to write. §check-tree-terms reads them in place, and no pattern file is generated from them.
>
> **One reader.** `native/src/lexicon.rs` owns the grammar, the comparison rules and the refusals; each reader owns its use.
>
> **The seam ruling.** Kit mechanism is the grammar, the reader, the two knobs and their readers. A kit's own vocabulary is kit data, voice rather than content: `gate-sdk/templates/lexicon.list` is the kits' own lexicon, context `checkwright`. Every consumer lexicon, glossary and context is consumer config.
>
> **Honest limit.** A meaning cell paraphrases its owning section and may drift from it; review catches that, no gate. Sense is semantic: the format decides when two rows disagree and never which meaning is right.

The new reader lives at `native/src/lexicon.rs`, beside `native/src/deny_terms.rs`, with its own unit tests over each refusal.

### (2) The two knobs {design-bearing} {user-facing: the set record's seam direction, an adopter's lists named by knobs and off by default}

**Not yet applied.** §Layout and configuration's knob list gains two bullets after `GATE_SDK_TREE_TERMS_PATTERN_FILES`:

> - `GATE_SDK_LEXICONS` (default empty): space-separated lexicons (§The lexicon) the tree speaks, each a path from the repository root, required and tracked. §check-tree-terms enforces their retired names and their agreement; `--emit term-overlap` reads them as the tree's own.
> - `GATE_SDK_TOOL_LEXICONS` (default empty): space-separated lexicons of the tools the tree uses, such as a vendored kit's `templates/lexicon.list`, each required and tracked. §check-tree-terms reads them for agreement with the tree's own alone; `--emit term-overlap` reports where they share a word with the tree's own.

`native/src/knobs/gate_sdk.rs` gains two rows in the shape of `GATE_SDK_TREE_TERMS_PATTERN_FILES`' row, `Row::scalar(<name>, "").empty_takes_default().words()`.

### (3) check-tree-terms reads the lexicons {design-bearing} {user-facing: the entry's reading (a), a cross-lexicon collision refused, and its retired names enforced without a generated pattern file}

**Not yet applied.** §check-tree-terms gains a paragraph after *Its terms arm*:

> **It reads the declared lexicons** (§The lexicon) in both modes, beside whatever pattern source is in force.
>
> - **A retired name** of a lexicon `GATE_SDK_LEXICONS` names hits a line as a deny term does, and its record's id is `TERM-RETIRED`. A tool's retired names are the tool's history and are never matched.
> - **A collision** is judged only for a pair holding at least one lexicon `GATE_SDK_LEXICONS` names: a term one such lexicon defines that another declared lexicon defines in the same context with another meaning, or a retired name of the tree's own lexicons that any declared lexicon defines as a term. Each defining line of a collision prints `<lexicon>:<line>: [TERM-COLLISION]`, ahead of the tree's records. Two lexicons agreeing on a row are no collision, and one term in two contexts is the bounded contexts doing their work. Two tool lexicons disagreeing is no collision, since the tree can fix neither; `--emit term-overlap` reports it.
>
> Every lexicon either knob names is self-exempt, as a pattern list is. With a lexicon in force, the clean line names it once, `(… ; <n> lexicon(s) read)`.

The *Two skips* bullet list gains "a lexicon either lexicon knob names". The `# armed-by:` sentence and `gate-sdk/checks/check-tree-terms.gate`'s `# armed-by:` line gain `GATE_SDK_LEXICONS`; `GATE_SDK_TOOL_LEXICONS` arms nothing alone, since no tool row reds a tracked line. The descriptor's `couples=` token gains both knobs if `check-reads-couples` asks. `prepare` in `native/src/gates/tree_terms.rs` reads both through `native/src/lexicon.rs`, adds the own lexicons' retired names to the compiled term set under the fixed id, and runs the collision check before the walk. The help gains a line for each class: "replace the retired name with the term its lexicon row names" and "make the two rows agree, or give one its own context".

### (4) The overlap report is an arm {design-bearing} {user-facing: the entry's reading (b), served by an arm because a gate prints one line on success}

**Not yet applied.** The entry places the informational report in `check-tree-terms`; gate-sdk/SPEC.md §Output contract allows a gate exactly one line on success, and the report is no verdict, so it is an `--emit` arm. gate-sdk/SPEC.md §The lexicon gains:

> **`--emit term-overlap [<file>…]` reports the words a tree shares with its tools.** It reads both lexicon knobs and prints one tab-separated row per pair of an own row and a tool row naming the same term with another context or meaning: `<term> TAB <own context>: <own meaning> TAB <tool context>: <tool meaning>`, sorted by folded term. Each `<file>` operand adds the noisy opt-in reading: a tool term no own lexicon defines, at its first hit in that file by the deny-term match, prints `<term> TAB <file>:<line> TAB <tool context>: <tool meaning>`. Two tool lexicons defining one term in one context with two meanings, which §check-tree-terms leaves unjudged, print in the same row shape with a tool cell in both columns, after the rows above. A row is for the reader to judge, since sense is semantic.
>
> It exits 0 with rows or none, and prints nothing while no tool lexicon is declared. A malformed lexicon, a missing or untracked named lexicon and a missing operand file are exit 2; an unreadable one is exit 3. It declares both lexicon knobs.

`native/src/emit/mod.rs`' arm table gains the row, declaring both knobs, with a module `native/src/emit/term_overlap.rs` and its tests.

### (5) The kits' own lexicon {mechanical} {user-facing: the entry's ask, each tool publishing its list}

**Not yet applied.** `gate-sdk/templates/lexicon.list` ships, context `checkwright`, one row per term below. Each meaning is one line paraphrasing its owner and citing it by section; build picks the owner each `git grep` of the term's defining sentence finds.

- `kit`, `gate`, `knob`, `overlay`, `stage`, `verdict` and `scope`, the adopter's shared words;
- `lane`: a family of cases one runner drives against one subject beside its run's other lanes (guard-kit/SPEC.md §Testing), the one sense delta 6 leaves in the kit SPECs;
- `horizon`: a roadmap tag's first label, `[roadmap: <horizon>/<track>]`, its values `QUEUE_KIT_HORIZONS`, the term delta 6's queue-sense renames name beside `track` (queue-kit/SPEC.md §The tag algebra);
- `track`: a roadmap tag's second label, `[roadmap: <horizon>/<track>]`, its values `QUEUE_KIT_TRACKS` (queue-kit/SPEC.md §The tag algebra);
- `port`: moving a gate onto the binary substrate (gate-sdk/SPEC.md §Porting a gate to the binary substrate), retiring `port track` and `port-track`.

This repo's `scripts/gate-sdk-config.knobs` gains `GATE_SDK_LEXICONS = gate-sdk/templates/lexicon.list`, so the format, the collision check and the retired-name match run on every commit here, and the delta 6 rename of the port's phrase stays held.

**The retired spellings constrain the landing.** The tree scan's range mode judges every line a commit in the pushed range adds, with the lexicon read at the tip, so a range holding this amendment's own commits, which spell `port track` and `port-track`, reds. The lead pushes the scope, spec and align commits as a separate watched push before the build batch lands, so the push carrying build's commits excludes them. Within build, the knob line lands in the same commit that deletes this file, since the tip scan reds while the file stands, and no build commit message or file outside the lexicon itself carries a retired spelling.

### (6) The divergence rows ruled, and their renames {mechanical}

The rulings, made here; their renames are mechanical.

**Row 1, bare "lane".** The adopter asks "test lane" for the test sense. Refused: the test sense is every lane in gate-sdk, delegation-kit and guard-kit's §Testing, so qualifying it would rewrite about sixty occurrences while the other senses stayed. The kit-SPEC lines carrying another sense are few and none is public, so they go, and bare "lane" keeps one meaning in the kit SPECs, the one delta 5's row states. The intake lane of this repository's boundary sweep, in CONTRIBUTING.md, the scope command and the measured-claims script, is repo-operating vocabulary outside the kits and stays. **Not yet applied:**

- queue-kit/SPEC.md §The roadmap arm, "and not one lane name (§The tag algebra)" becomes "and not one horizon or track name (§The tag algebra)";
- guard-kit/SPEC.md, the *Placement is a verification decision* paragraph: "The generic lane carries" becomes "The generic ruleset carries", "The consumer lane carries none" becomes "The consumer's rules carry none", and "A rule that qualifies for either lane therefore belongs in the generic one" becomes "A rule that could sit in either therefore belongs in the generic ruleset";
- `native/src/emit/roadmap.rs`, the header comment's "every lane name is a knob" becomes "every horizon and track name is a knob";
- `native/src/gates/mod.rs`, the `check-roadmap-fresh` row's comment "the consumer's lane vocabulary is knobs" becomes "the consumer's horizons and tracks are knobs".

**Row 2, queue-kit's "tracks" and lifecycle-kit's hotfix "standing lane" as one concept.** Refused as one word: they are two concepts. queue-kit's track is a roadmap label, public as the `[roadmap:]` tag's grammar and `QUEUE_KIT_TRACKS`, and keeps its name. lifecycle-kit's is a refused process alternative, parallel hotfixing, which needs no noun. A third sense, the port's "track", goes the same way. **Not yet applied:**

- lifecycle-kit/SPEC.md §Deviation transitions, "**A parallel hotfix track is refused**:" becomes "**Parallel hotfixing is refused**:";
- lifecycle-kit/SPEC.md §The committed gap inbox, the *fix-shaped* paragraph, "is not the refused hotfix track" becomes "is not the refused parallel hotfixing";
- lifecycle-kit/SPEC.md §templates/lead.md, the hotfix dispatch paragraph, "**A ruled hotfix is a dispatch, never a track.** The refused parallel hotfix track (§Deviation transitions) is a standing lane that contends on live stage surfaces." becomes "**A ruled hotfix is one dispatch, never a standing process.** Parallel hotfixing, refused at §Deviation transitions, would run beside the stages and contend on their live surfaces.";
- lifecycle-kit/SPEC.md §The ruling-staleness probe, "**The producer/checker split is the one the port track runs on.**" becomes "**The producer/checker split is the one the port runs on.**";
- gate-sdk/SPEC.md §The port-candidate criteria, "the port-track selector" becomes "the port's selector";
- `native/src/emit/mod.rs`, the `--emit-port-blockers` row's comment "the port track's completion predicate" becomes "the port's completion predicate".

No rename reaches a gate's output, a knob, a tag or an arm, so no rename is a declared change. gate-sdk's "standing lane" (§The decisions this substrate already closed) is a parity-comparison lane, the test sense, and stays.

### (7) The worked example takes a lexicon {mechanical} {user-facing: the entry's term-list proposal, met where an adopter first reads the ubiquitous-language page}

**Not yet applied.** docs/ddd.md:

- *The mechanisms* gains a bullet after *Banned-synonym enforcement*: "**One meaning per term per context.** A lexicon lists each term with its context, its one meaning and the names it retired; the tree scan refuses a retired name and a term two lexicons define differently in one context, and `--emit term-overlap` names the words you share with the tools you use. Owned by [`gate-sdk/SPEC.md §The lexicon`](gate-sdk/SPEC.md#the-lexicon)."
- *An example*'s pattern file becomes a lexicon row, `cargo TAB shipping TAB <meaning> TAB parcel TAB shipment`, shown with its tabs named, and the knob line becomes `GATE_SDK_LEXICONS = cargo.lexicon.list`. The word-boundary paragraph becomes one sentence: a retired name matches as a whole word, case folded, so no pattern is written by hand; `GATE_SDK_TREE_TERMS_PATTERN_FILES` stays for a shape no word list expresses.
- The sentences that restate the pattern file follow it: *Vocabulary as consumer config*'s "Every banned-word list here takes the same shape" names the lexicon beside the pattern file; the registration paragraph's "in place of the commit-message leak patterns" goes, since a lexicon is read beside whatever pattern source is in force and displaces none; and the closing paragraph's "the pattern file is the consumer's" becomes "the lexicon is the consumer's".

### (8) The cases {mechanical}

**Not yet applied.** The good/bad pair is unchanged, both its cases passing a positional pattern file. The lexicon cases join `gate-sdk/gate-tests/check-tree-terms.test.sh` in its sandbox repository:

- a tracked line carrying an own lexicon's retired name reds `[TERM-RETIRED]`, a tool lexicon's retired name does not, and the lexicon file itself is self-exempt;
- an own lexicon and another defining one term in one context with two meanings red `[TERM-COLLISION]` at both lines; the same term in two contexts, two agreeing rows, and two tool lexicons disagreeing, stay clean;
- a malformed row, a missing named lexicon and an untracked one (exit 2), and an unreadable one (exit 3); the sandbox adds each lexicon it names to its index;
- the clean line names the lexicons only while one is in force.

The range mode's case joins `commit-msg-range.test.sh`: a commit adding a retired name reds. `term_overlap.rs`' tests pin the row grammar, the order, the opt-in file reading, the tool-against-tool rows and the empty-tool-set silence. gate-sdk/smoke/install.sh gains a leg in its scratch consumer: the vendored `templates/lexicon.list` as a tool lexicon beside an own lexicon defining `gate` in another context, `--emit term-overlap` printing that row and `check-tree-terms` clean.

## The seam

The lexicon grammar, its reader, both knobs, `check-tree-terms`' two readings and `--emit term-overlap` are kit mechanism. `gate-sdk/templates/lexicon.list` is kit data: the kits' own voice, which a consumer reads as a tool lexicon and never edits. Every consumer lexicon, context and file operand is consumer config, off while the knobs are empty. No kit file names a consumer's word, and docs/ddd.md's example stays fictional.

## Producers and consumers

- **A lexicon row.** Producer: the file's author, a consumer for its own lexicons and this repo for the kits' one. Consumers: `native/src/lexicon.rs`, then `check-tree-terms` and `--emit term-overlap`. Fields and their readers: `<term>` (both readers, matching and pairing), `<context>` (collision and overlap pairing, the overlap row), `<meaning>` (collision comparison, the overlap row), retired names (`check-tree-terms`' term set, own lexicons only, and the collision check's retired-against-term arm).
- **`GATE_SDK_LEXICONS`.** Producer: a consumer's `gate-sdk-config.knobs` or the environment; deployed here by delta 5's binding. Consumers: `check-tree-terms`, `--emit term-overlap`, `doctor` through `# armed-by:`.
- **`GATE_SDK_TOOL_LEXICONS`.** Producer: a consumer naming a vendored kit's lexicon. No configuration here sets it, since this repo's own lexicon is the kits' one; its deployed producer is the adopter waiting on the format, and the consumer smoke's leg (delta 8) reaches it through the binary. Consumers: `check-tree-terms` (collision) and `--emit term-overlap`.
- **`[TERM-RETIRED]` and `[TERM-COLLISION]`.** Producer: `check-tree-terms`. Consumers: the committing session, CI, `--run`. Both match the class grammar (gate-sdk/SPEC.md §Output contract).
- **The overlap row.** Producer: `--emit term-overlap`. Consumer: the person or session judging sense; no gate reads it.
- **Point 2, roster-holding readers.** The new names reach the knob table and `--emit knob-roster`, `check-docs-cmd`'s static names, the `# armed-by:` line, §Layout and configuration's knob list, the arm table and the binary's arm listing, and `check-reads-couples` through the descriptor. Probe at merge: `git grep -n 'GATE_SDK_TREE_TERMS_PATTERN_FILES' -- . ':!*SPEC-*.md'` for the knob rosters and `git grep -n 'md-section' -- native/src` for the arm rosters.
- **Point 5.** No corpus narrows: the lexicons are self-exempt files, a new skip; a reader reddening on a lexicon file's content would lose it. `check-tree-terms`' red condition on a lexicon's own retired name is the one lost, which is the point of the exemption, as for a pattern list.
- **Point 6.** Delta 5 obliges each kits' lexicon row to cite an owner; build names each by the probe it states.

## Existing sections updated

Roster probe: `git grep -n -i -e 'lane name' -e 'lane vocabulary' -e 'generic lane' -e 'hotfix track' -e 'port track' -e 'port-track' -e 'check-tree-terms' -e 'GATE_SDK_TREE_TERMS_PATTERN_FILES' -- . ':!*SPEC-*.md'`, run over the tracked tree.

- `gate-sdk/SPEC.md`: §The lexicon, new (deltas 1 and 4); §Layout and configuration's knob list (delta 2); §check-tree-terms, the lexicon paragraph, *Two skips*, the `# armed-by:` sentence and the test paragraph (deltas 3 and 8); §The port-candidate criteria (delta 6).
- `native/src/lexicon.rs`, new (delta 1).
- `native/src/knobs/gate_sdk.rs` (delta 2).
- `native/src/gates/tree_terms.rs` and `gate-sdk/checks/check-tree-terms.gate` (delta 3).
- `native/src/emit/mod.rs` (deltas 4 and 6) and `native/src/emit/term_overlap.rs`, new (delta 4).
- `gate-sdk/templates/lexicon.list`, new, and `scripts/gate-sdk-config.knobs` (delta 5).
- `queue-kit/SPEC.md` §The roadmap arm (delta 6).
- `guard-kit/SPEC.md`, the placement paragraph (delta 6).
- `lifecycle-kit/SPEC.md` §Deviation transitions, §The committed gap inbox, §The ruling-staleness probe and §templates/lead.md (delta 6).
- `native/src/emit/roadmap.rs` (delta 6).
- `native/src/gates/mod.rs` (delta 6).
- `docs/ddd.md` (delta 7) and `docs/llms-full.txt`, the generated agent index that carries its text (`check-llms-fresh`).
- `installer/SPEC.md` §doctor, the sentence spelling `check-tree-terms`' content-form `disarmed` line, whose knob list gains `GATE_SDK_LEXICONS` with the descriptor's `# armed-by:` (delta 3).
- `gate-sdk/gate-tests/check-tree-terms.test.sh`, `gate-sdk/gate-tests/commit-msg-range.test.sh` and `gate-sdk/smoke/install.sh` (delta 8).
- `.workflow/release-declarations.md`: the two knobs under *Knob changes*, `check-tree-terms` under *New and tightened gates* as reading the lexicons where a knob names one, and `--emit term-overlap` and the kits' lexicon under *Behavior changes* (deltas 2, 3, 4 and 5).
- `docs/gate-sdk/SPEC.md`, the generated mirror (all deltas).
- `docs/queue-kit/SPEC.md`, the generated mirror (delta 6).
- `docs/guard-kit/SPEC.md`, the generated mirror (delta 6).
- `docs/lifecycle-kit/SPEC.md`, the generated mirror (delta 6).
- `docs/installer/SPEC.md`, the generated mirror (delta 3).

## Retired spellings

- `lane name` — the queue sense of lane leaves queue-kit and the roadmap arm (delta 6).
- `lane vocabulary` — the same, in the roadmap gate's comment (delta 6).
- `generic lane` — rule placement speaks of the generic ruleset (delta 6).
- `hotfix track` — the refused alternative is parallel hotfixing (delta 6).
- `port track` — the port needs no noun beside it, and the kits' lexicon retires the spelling (deltas 5 and 6).
- `port-track` — the selector is the port's (deltas 5 and 6).

## Definition of Done

- [ ] **Causal completeness:** every point of canon-kit/SPEC.md §The causal-completeness check holds for each new state, event, interface and obligation.
- [ ] **Instruction surfaces: instruction only:** the help lines and the docs/ddd.md bullet instruct and carry no grounds.
- [ ] **Merged with no information lost:** §The lexicon and §check-tree-terms read as one document; each rename re-phrases its sentence.
- [ ] **Amendment deleted:** this file is removed on merge (`ls SPEC-*.md`).
- [ ] **Removals propagated:** `## Retired spellings` holds, and the kits' lexicon holds `port track` and `port-track` after the amendment is gone.
- [ ] **Entry moved:** `ubiquitous-language-audit` moves to Done before the drain stage.
- [ ] **Gaps filed:** cross-component gaps discovered during the work are filed as debt tasks. A causal gap found at build time is resolved in that session, not deferred.
