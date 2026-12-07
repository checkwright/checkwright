# SPEC amendment: the `--guard-json calls` mode

Pairs `shell-views-emit`. A consumer rule (§Consumer rules) that needs a command's program and verb gets the word read's values from `--guard-json words`, one tab-joined line per segment. That line carries neither what an adopter's rule needs: where one call ends and by which separator, and whether a word's value is what the shell runs. So an adopter carries its own reader beside the guard's to recover both. This amendment adds a mode printing each call with its bounds and each word with its marks, as JSON a shell consumer reads through `--guard-json field`.

**What the tree does today**, each bullet with the probe that settled it:

- The modes are `field`, `field-or-empty`, `view`, `words`, `allow-entries`, `advise`, `allow` and `rewrite`. Probe: `native/src/guard/mod.rs`, `json_arm`'s match and its usage line.
- `words` prints the values alone, one line per compound-split segment. Probe: `json_words` in the same file.
- "The segments carry no record of which separator produced them." Probe: guard-kit/SPEC.md §The reader and its views, the reader's honest limits.
- The compound split does not cut at a lone `&`, the harness's own split not doing so, and it parts `>|` at its bar. Probe: §The reader and its views, **The class is the harness's, measured** and **The noclobber operator `>|` is parted at its bar**.
- A word carries its spelling, value and live text, and is read as pieces: bare characters, escapes and quoted spans. Probe: §The reader and its views, **The word read**; `native/src/guard/reader.rs`, `struct Word`.
- `field` reads any JSON object on stdin, not only a hook payload. Probe: `json_field` over `crate::hook::read_payload`, which parses stdin whole.

**Why the kit and not the adopter's reader.** The adopter's copy of the quoting and splitting rules drifts from the guard's at each reader change. A rule judging a call the guard's rules also judge then reads a different command than the guard reads.

**Why a new mode and not a widened `words`.** `words`' line format is a published read that consumers already parse, and a separator or a mark needs a field a tab-joined line has no slot for. A new mode leaves every `words` reader unchanged.

**Why its own split and not the compound split.** The compound split models the harness's permission matcher, which a grant must not out-read (§The reader and its views, **It is the one holder**). A consumer rule asks what bash runs, in which a lone `&` ends a call and `>|` is one redirect. So the call split is the compound split with those two readings changed, kept to this mode, and no rule or grant reads it.

**Why every word is marked.** The ask names the words from the command word through git's subcommand. Where that run ends hangs on git's global options, `-C <dir>`, `-c <key>=<value>` and the rest, a grammar the reader does not model and a mode serving every program should not. Marking every word costs nothing more, since the read already walks every piece, and the consumer stops where its own grammar does.

**Why booleans and not a list.** `field` prints nothing for an array, and a mark list would need a JSON reader to test membership. A mark object with every key present lets `--guard-json field-or-empty '.calls[0].words[1].marks.expanded'` print `true` or nothing, which keeps the no-toolchain constraint (gate-sdk/SPEC.md §The adopter constraints). Counts are printed beside the arrays for the same reason, since `field` reads no filter.

## What changes

### (1) The mode and its section text {design-bearing} {user-facing: the entry's deliverable as narrowed by the lead's ruling at this spec stage from the adopter's confirmation — each call's bounds with its separator, and per-word marks quoted, escaped, expanded and brace-expanded, keeping the no-toolchain constraint}

**Not yet applied.** §Consumer rules' mode list gains, after the `words` bullet:

> - **`calls`** reads the same command and prints one JSON object on one line: what bash runs as separate calls, each with the separator that ends it, and each word's value with marks telling whether that value is what the shell passes. It takes no operand. It prints nothing for a PowerShell payload and wherever `words` prints nothing.
>   - **The object.** `count` is the number of calls, and `calls` is the array of them. Each call holds `count`, the number of its words, `words`, and `separator`, the separator ending it, absent on the last call when nothing ends it. Each word holds `value`, as `words` prints it but in a JSON string, and `marks`, an object of four booleans, every key always present:
>     - `quoted`: the word holds a quoted span, of any quote form;
>     - `escaped`: it holds a backslash escape outside quotes;
>     - `expanded`: it holds a parameter, a command or an arithmetic expansion the shell performs, unquoted or in a double-quoted span: a `$` before a name, a digit, a special parameter, a `{` or a `(`, or a backtick;
>     - `brace-expanded`: an unquoted, unescaped `{…}` in it holds a `,` or a `..` at its own depth.
>   - **The call split** cuts where bash ends a simple command or a pipeline stage: at `&&`, `||`, `;`, `|`, `|&`, a lone `&`, and an unquoted newline. A separator inside a quoted span, an escaped one, and a `&` or `|` inside a redirect operator (`>&`, `<&`, `&>`, `&>>`, `>|`) cut nothing. A trailing `&` is the last call's separator, so a backgrounded call reads as one. A heredoc's body and terminator lines are no call: the opener's call ends at its line's newline, and the next call starts after the terminator.
>   - **Read through `field`.** A shell consumer stores the line once and pipes it to `--guard-json field '.calls[1].words[0].value'`, and to `field-or-empty` for a mark.
>   - **Honest limits.** A separator inside an unquoted `$(…)`, a backtick substitution or a `( … )` group cuts where the call split meets it, as the compound split cuts there, so a substitution's interior can read as calls. A value marked `expanded` holds the expansion as spelled, never its result. PowerShell is unread: its call operator is `&`, its escape the backtick, and no reading of them here is measured.

§Writing a consumer rule's substring discipline names `calls` beside `words`: a rule matching a call's command word and verb reads them off `calls`, where a word marked `expanded` or `brace-expanded` is not the literal its value spells.

In code:

- `native/src/guard/bash.rs` gains the call split, reusing the skeleton scan and the escape test the compound split shares with the statement and pipe splits, and the marks read off each word's pieces.
- `native/src/guard/mod.rs` gains `json_calls` and the `calls` arm in `json_arm`, with the usage line naming it. The object is built as a `serde_json::Value` and printed by the crate's serializer, never spelled by hand.

### (2) The cases {mechanical}

**Not yet applied.**

- Unit tests in `native/src/guard/bash.rs` for the call split: `a && b || c; d | e |& f & g` gives seven calls with their separators; `a >&2 && b`, `a &>/dev/null; b`, `a >| f` and `cmd '&&' "a;b" x\;` each keep their redirect or quoted span inside one call; `a &` is one call ending in `&`; a heredoc opener's call is followed by the call after its terminator.
- Unit tests for the marks: `git`, `'git'`, `g\it`, `$GIT`, `"${G}"`, `$(which git)`, `` `which git` ``, `git{,x}`, `{a..c}` and a bare `{x}` each carry exactly their marks.
- `guard-kit/gate-tests/consumer-rules.test.sh` gains the seam cases: `calls` over a chained git command printing its call count, a separator and a mark through `field` and `field-or-empty`; nothing for a PowerShell payload and for a payload whose word read answers nothing; the usage error on an operand.
- §Testing's `--guard-json` seam-case paragraph names the new cases in its own voice.

### (3) The release declaration {mechanical}

**Not yet applied.** `.workflow/release-declarations.md` gains, under Behavior changes: **`--guard-json calls`** — new: a consumer rule reads each call of a bash command with its separator, and each word's value with its quoting and expansion marks, as JSON. Problem: a consumer rule needing call bounds or a word's quoting re-implemented the shell reader. Probe: none, since a new mode changes no existing output.

## Producers and consumers

- **The `calls` object.** Producer: `json_calls` (delta 1). Consumers: a consumer rule command, through `field` and `field-or-empty`; the seam cases (delta 2).
- **The call split.** Producer: the bash reader (delta 1). Consumer: `json_calls` alone. No rule or grant reads it, so the compound split's matcher model is unchanged.
- **The marks.** Producer: the word read's pieces (delta 1). Consumer: the consumer rule deciding whether a value is literal.
- **The usage line.** Consumer: an operator reading a usage error.
- **Point 5.** No corpus narrows; the mode adds an output and changes none.

## Existing sections updated

Roster probe: `grep -n "\*\*\`words\`\*\*\|guard-json words\|--guard-json\`'s seam cases" guard-kit/SPEC.md`; `grep -rn "guard-json words" --include=*.md . | grep -v "^./docs/"`.

- `guard-kit/SPEC.md` §Consumer rules and §Writing a consumer rule (delta 1); §Testing (delta 2).
- `native/src/guard/bash.rs`, `native/src/guard/mod.rs` (delta 1).
- `guard-kit/gate-tests/consumer-rules.test.sh` (delta 2).
- `.workflow/release-declarations.md` (delta 3).
- `docs/guard-kit/SPEC.md`, `docs/llms-full.txt` and the projections their freshness gates name (all deltas).

## Retired spellings

- None — `words` and every other mode keep their names and their output.

## Definition of Done

- [ ] **Causal completeness** — every point of canon-kit/SPEC.md §The causal-completeness check holds for the object, the call split and the marks.
- [ ] **Instruction surfaces: instruction only** — none touched.
- [ ] **Merged with no information lost** — the `calls` bullet reads beside `words` as its structured sibling, and the call split's two departures from the compound split read with their grounds.
- [ ] **Amendment deleted** — this file removed on merge (`ls guard-kit/SPEC-*.md`).
- [ ] **Removals propagated** — none declared.
- [ ] **Gaps filed** — any cross-component gap found during build filed as debt.
