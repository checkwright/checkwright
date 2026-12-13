# SPEC amendment — an overlap with a tool's vocabulary reds unless accepted

`check-tree-terms` reds a `[TERM-COLLISION]`, one term an own lexicon and another declared lexicon define in one context with two meanings. One term an own lexicon and a tool lexicon each define in another context, or with another meaning, is only reported, by `--emit term-overlap`'s pair rows. So a new overlap with a tool's vocabulary lands unread unless someone runs the report. This amendment adds an arm to `check-tree-terms`: with a tracked accepted-pairs list named, every pair row the report would print must be on the list, so an overlap two products agreed to keep passes and a new one reds. The list is consumer config, and the kit ships no pairs. The arm reads no row of the kits' own lexicon, so it builds whether or not the kits' full lexicon (gate-sdk/SPEC.md §The lexicon) has landed. Landing that lexicon first means an adopter writes its first list against the qualified terms.

## What changes

### (1) The overlap arm of `check-tree-terms` {design-bearing} {user-facing: a new opt-in arm, off until a consumer names a list}

`GATE_SDK_LEXICON_ACCEPTED_OVERLAPS` names the accepted-pairs lists, space-separated, each a path from the repository root, default empty. While it is empty the arm does not run, so no consumer is tightened by an upgrade. While it names a list, the tip scan judges every **pair**, the unit `--emit term-overlap`'s first block prints: an own row and a tool row naming one term with another context or meaning. A pair whose term, own context and tool context one accepted line names passes. Any other pair prints `<own lexicon>:<line>: [TERM-OVERLAP]` at the own row's defining line, ahead of the tree's records with the collision records. A help line follows, naming the list knob and the accepted-line form, and saying the other remedy is renaming the own term.

An accepted line matching no pair is stale and prints `<list>:<line>: [TERM-OVERLAP]` under a help line of its own saying to delete it. Without this, a list outlives the overlaps it was written for and silently accepts the next row a tool adds under that term and context.

- **Why own against tool only.** It is the pair the tree can fix, by renaming its own term or recording the agreement. Two tool lexicons disagreeing is no collision, by this section's existing rule, and is not judged here either.
- **Why the key is the term and the two contexts, not the meanings.** A context names a product's bounded context, so an agreement is between two contexts over one word. Keying the meaning text would red every rewording of a meaning cell, and both lexicons' meaning cells paraphrase their owners. **Honest limit:** a tool changing what its term means, inside the same context, passes an accepted line. Sense is semantic, as §The lexicon's honest limit says.
- **Why an arm, not a gate.** The arm reads the two lexicon knobs this member already reads and judges lexicon pairs as the collision arm does, at the same tier and trigger. A separate member would resolve and refuse the same lexicons a second time.
- **Why the tip scan alone.** The pairs are a function of the lexicons at the judged commit, not of lines a commit adds, so the range mode has nothing per commit to judge. It does not read the list, as it does not judge collisions.
- **Off by default.** A tree with a tool lexicon and no agreement recorded keeps today's verdict. The arm is the consumer's choice, per the doctrine's policy-as-choice.

`--emit term-overlap` is unchanged: the report still prints every pair, accepted or not, since a row is for a reader to judge.

### (2) The accepted-pairs list {design-bearing}

A list is UTF-8 text read line by line, a blank or `#` line skipped, as a lexicon is. Every other line is `<term> TAB <own context> TAB <tool context>`. The term is compared as a lexicon term is, and each context takes the lexicon's context grammar. A line with other than three fields, an empty field, a context off its grammar, a duplicate line, or a line that is not UTF-8 is malformed: exit 2 naming the file, the line and the field, as a malformed lexicon is. A named list missing, a directory, untracked, a symbolic link or reached through a linked directory is exit 2, and one present, tracked and unreadable is exit 3, on §The lexicon's grounds for reading the index. A list the knob names is self-exempt, as a lexicon is. `TERM-OVERLAP` joins `TERM-RETIRED` and `TERM-COLLISION` as a reserved id: a pattern file or deny-term list naming it in a `# rule:` line is exit 2.

- **Why a file of its own and not a column of the lexicon.** An agreement names two lexicons, and a tool lexicon is never edited by the consumer, so neither row can carry it.
- **The seam.** The kit ships the grammar, the knob and the arm. Which overlaps a consumer accepts is that consumer's agreement with its tools, so the list is consumer config, and no list ships in a kit.

### (3) Tests {mechanical}

The arm's cases ride `check-tree-terms.test.sh`'s lexicon sandbox, since a lexicon and a list resolve from the repository root, which a case dir does not have (this section's pair paragraph). An own lexicon and a tool lexicon defining one term in two contexts stay clean with the knob empty. They red `[TERM-OVERLAP]` at the own row with a list named that lacks the pair, and stay clean with the pair listed. A listed line matching no pair reds at the list's line. A malformed line, a duplicate line, a missing list and an untracked list are exit 2. The list is self-exempt from the tree scan. A pattern file naming `TERM-OVERLAP` in a `# rule:` line is exit 2. The clean line names the accepted count. The pair is unchanged. `native/src/deny_terms.rs` gains the reserved id in its unit test.

### (4) The knob and the release {mechanical}

The knob joins gate-sdk/SPEC.md §Layout and configuration beside `GATE_SDK_LEXICON_EXEMPT`, the gate-sdk knob table, this member's declared knobs (the `KNOBS` roster in `native/src/gates/tree_terms.rs`, which `--emit term-retired` declares too) and the `# armed-by: content` set of `check-tree-terms.gate`. With the arm in force, the clean line adds `; <k> overlap(s) accepted`. The knob is declared on `.workflow/release-declarations.md` under the knob-changes role. The arm is off by default, so no gate is declared tightened.

## Producers and consumers

- **The list.** Producer: a consumer, by hand, recording an agreement with a tool's vocabulary. Consumer: this arm.
- **The arm's records.** Producer: `native/src/gates/tree_terms.rs`, from the pairs `--emit term-overlap` prints. The pairing moves out of `native/src/emit/term_overlap.rs` into `native/src/lexicon.rs`, the one reader §The lexicon names, and both call it, so the report and the arm cannot pair differently. Consumer: the exit contract, read by `run-gates`, the hooks and CI. The member's state in `--emit feature-roster` and `doctor` follows its `# armed-by:` set, which gains the knob.
- **The release declaration.** Producer: the build session. Consumer: the close composing the release note.

This tree declares no tool lexicon, so the arm runs nowhere here and this tree binds no list. Run `grep -n LEXICONS scripts/gate-sdk-config.knobs` to see it: only `GATE_SDK_LEXICONS` is bound. The agreed split between the kits' vocabulary and a delivery tool's is first recorded in the tree that declares both, as that tree's list. The kits' lexicon writes the delivery tool's words qualified, so that list names only the words both products hold.

## Existing sections updated

- `gate-sdk/SPEC.md` — §check-tree-terms, the overlap arm, its records, the reserved id and the test paragraph. §The lexicon, a sentence naming the arm, closing the paragraph that opens "It exits 0 with rows or none" after `--emit term-overlap`'s. §Layout and configuration, the knob (deltas 1 to 4).
- `docs/gate-sdk/SPEC.md` — the mirror, regenerated (deltas 1 to 4).
- `native/src/gates/tree_terms.rs` — the arm (delta 1) and the declared knob (delta 4).
- `native/src/lexicon.rs` — the shared pairing function and the list reader (deltas 1 and 2).
- `native/src/emit/term_overlap.rs` — calls the shared pairing (delta 1).
- `native/src/deny_terms.rs` — the reserved id (delta 2).
- `native/src/knobs/gate_sdk.rs` — the knob row (delta 4).
- `gate-sdk/checks/check-tree-terms.gate` — the `# armed-by: content` set (delta 4).
- `gate-sdk/gate-tests/check-tree-terms.test.sh` — the cases (delta 3).
- `.workflow/release-declarations.md` — the knob (delta 4).

## Retired spellings

- None — the amendment adds an arm, a knob and an id, renaming nothing.

## Definition of Done

- With `GATE_SDK_LEXICON_ACCEPTED_OVERLAPS` empty, `check-tree-terms` prints what it prints today.
- With a list named, an unlisted pair reds `[TERM-OVERLAP]` at the own row, a listed pair passes, and a stale line reds at the list.
- A malformed, missing or untracked list is exit 2, and a list is self-exempt.
- gate-sdk's fixture suite, `check-tree-terms.test.sh` and the install smoke are green, and the release declaration surface names the knob.
