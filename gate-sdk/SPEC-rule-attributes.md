# SPEC amendment: rule-attributes

Pairs `msg-patterns-exceptions-scopes`. The msg-patterns lists hold bare POSIX ERE lines under `# rule:` ids. So a pattern cannot allow one placeholder user, one synthetic UUID or one permitted org, and cannot be limited to a class of file such as markdown. This amendment adds one attribute syntax on the `# rule:` grammar, a line `# rule-<key>: <value>` binding a value to the id in force above it. It defines two keys for the ERE pattern files, `except` and `scope`, which both `check-commit-msg` and `check-tree-terms` read. gate-sdk/SPEC-check-text.md uses the same syntax for its own two keys.

**What the tree does today**, each bullet with the probe that settled it:

- `native/src/deny_terms.rs` owns the `# rule:` grammar for the term lists and §check-binary-strings' shape lists. `check-tree-terms` applies it to the ERE pattern files too, refusing a malformed id at exit 2 (gate-sdk/SPEC.md §check-tree-terms, the record paragraph). `check-commit-msg` skips every `#` line, so it reads no id: §The deny-term list's closing paragraph says the `# rule:` line *is invisible to §check-commit-msg*.
- A pattern's position counts live lines only. Probe: §The deny-term list, *A term's position*, and `pattern <position>` in §check-commit-msg's range record.
- The crate's ERE engine iterates matches by span. Probe: `grep -n "pub fn find" native/src/ere.rs` lists `find` and `find_from`.
- A glob matcher for whole paths exists. Probe: `grep -n "fn glob_match" native/src/walk.rs`, the whole-string form, in which `*` crosses every byte.
- A line opening `# rule-` is not a `# rule:` line. The lead is `# rule:` with its colon, so every reader shipped today skips an attribute line as a comment.

## What changes

### (1) The attribute syntax {design-bearing} {user-facing: the entry's deliverable, a per-rule-id exception list and file-class scope, settled as one `# rule-<key>: <value>` line syntax shared with check-text}

**Not yet applied** — §The deny-term list's `# rule:` paragraph gains, after its malformed-line sentence:

> **An attribute line, `# rule-<key>: <value>`, binds a value to the rule id in force above it.** `<key>` is lowercase letters and hyphens, and the value is the rest of the line, trimmed. A list-valued key may repeat, each line adding its values. A single-valued key never repeats, and a second line for it under one id is a malformed list, whichever value it carries. Each reader takes its own keys: the ERE pattern files take `except` and `scope`, both list-valued (§check-commit-msg), a text-shape list takes `max`, single-valued, and `upper`, list-valued (§check-text), and a term list or §check-binary-strings' shape list takes none. A text-shape list also takes its own id grammar (§check-text), wider than the class grammar the other lists' ids follow. An attribute line before any `# rule:` line, a key its reader does not take, or a value its key refuses is the reader's malformed-list refusal, naming the file and line and never the value: exit 2 here, as for a malformed `# rule:` line, and exit 3 in §check-text, whose contract gives a bad list that code. An attribute line is not a live line, so a position still counts patterns and terms alone.
>
> - **Why a comment line and not a column.** A reader shipped before this syntax skips the line as a comment. An older binary therefore reads a list carrying exceptions as having none, and refuses more, never less. A column on the pattern line would make that line a malformed pattern to the same binary.
> - **Why per id and not per pattern.** The id is the unit a consumer names in a finding and reasons about, and an exception belongs to the class of leak and not to one spelling of it.

The paragraph's closing sentence *so the same `# rule:` line in an ERE pattern file is invisible to §check-commit-msg* is rephrased: *§check-commit-msg reads the ids and their attributes through this module, as §check-tree-terms does.*

### (2) The `except` and `scope` keys {design-bearing} {user-facing: the entry's deliverable, read by both check-commit-msg and check-tree-terms}

**Not yet applied** — §check-commit-msg gains a paragraph after *The pattern set is two whitespace-list knobs*:

> **Two attributes narrow an id's patterns** (§The deny-term list, the attribute syntax), in the message and the tree alike.
>
> - **`# rule-except: <ERE>` excuses a match.** Each match of the id's patterns on a line is a span: the leftmost-longest match, then the next one after its end. A span is excused when one of the id's exceptions matches the whole span, from its first character to its last. A line hits the id when any span is not excused. A placeholder user, a synthetic UUID or a permitted org is spelled as an exception beside the pattern that would ban it. An exception that is not a valid ERE is exit 2, as a malformed pattern is.
> - **`# rule-scope: <glob>…` limits an id to paths.** The value is one or more whitespace-separated globs, matched whole against a path relative to the repository root, `*` crossing `/`. A scoped id judges only a tracked file whose path matches one of its globs, in §check-tree-terms' tip scan and range mode, and judges no commit message, since a message has no path. An id with no scope judges every path and every message. `# rule-scope: *.md` holds an id to markdown.
>
> A pattern before the first `# rule:` line takes the reading gate's default id and no attribute. A record still names the first matching pattern's position, now the first pattern with an unexcused span.

§check-tree-terms' *Cheap filter, then match* paragraph gains: the scope is read in that one per-path filter, after the prune dirs and the self-exempt paths, so both modes apply it through the same function.

### (3) The template {mechanical}

**Not yet applied** — `gate-sdk/templates/msg-patterns.list`'s header comment gains two lines naming the attribute syntax and its two keys, so a consumer copying the template meets them. It ships no attribute line, since an exception or a scope is consumer config.

## The seam

Kit mechanism: the attribute syntax, the two keys' meaning, and the matcher. Consumer config: every exception and every scope, in the consumer's own copy of the list. A private exception belongs in the gitignored local list, since an exception spelling a private placeholder would leak it.

## Producers and consumers

- **The attribute lines.** Producer: a consumer's pattern lists, tracked or local. Consumers: `native/src/deny_terms.rs`, which parses them (delta 1), and `check-commit-msg` and `check-tree-terms`, which apply them (delta 2).
- **Point 2, roster-holding readers.** Every reader of a `# rule:` file goes through `deny_terms.rs`: check-tree-terms, check-path-names, check-binary-strings and, under this amendment, check-commit-msg. Probe: `git grep -n "deny_terms::" native/src` over the crate. check-path-names and check-binary-strings take no key, so an attribute line in their lists is refused (delta 1). §check-text reads the same module with its own keys and id grammar, through gate-sdk/SPEC-check-text.md. §check-portability-floor reads its own lists through `fresh::live_line`, which skips the line as a comment and takes no id.
- **Point 5, narrowing.** Three red conditions are new. First, `check-commit-msg` now refuses at exit 2 a malformed `# rule:` line, which `check-tree-terms` already refuses on the same files, so a tree whose battery is green carries none. Second, an attribute line a reader does not take is refused at exit 2: in a term list a line opening `# rule-` was a skipped comment until now. Probe: `git grep -n "# rule-" -- '*.list'` over the tracked tree finds none. Third, an exception or a scope narrows what an id refuses, only where a consumer writes one.
- **Fields.** The key, read by the parse to pick the reader's handling. The value, read by the matcher (`except`) or the per-path filter (`scope`).

## Existing sections updated

Roster probe: `git grep -n -e "# rule:" -e "invisible to" -- '*.md' ':!TASK-QUEUE.md' ':!docs'`, over the tracked tree, read for spec text.

- `gate-sdk/SPEC.md` §The deny-term list — the attribute paragraph and the rephrased closing sentence (delta 1).
- `gate-sdk/SPEC.md` §check-commit-msg — the two keys (delta 2).
- `gate-sdk/SPEC.md` §check-tree-terms — the per-path filter reads the scope (delta 2). Its record paragraph's sentence *a `# rule:` line in an ERE pattern file follows §The deny-term list's grammar* gains *and its attribute lines* (delta 1).
- `gate-sdk/templates/msg-patterns.list` — the header lines (delta 3).
- `gate-sdk/gate-tests/check-commit-msg/` and `gate-sdk/gate-tests/check-tree-terms/` — the `good/` pattern files gain an excused placeholder and a markdown-scoped id whose shape sits in a non-markdown file; `bad/` gains an unexcused span on a line beside an excused one (delta 2). `check-tree-terms.test.sh` gains an attribute line before any `# rule:` line and an unknown key, each refused at exit 2 without its value printed (delta 1).
- `docs/gate-sdk/SPEC.md` — the generated mirror (all deltas).

## Retired spellings

- `is invisible to §check-commit-msg` — check-commit-msg now reads the ids (delta 1).

## Definition of Done

- [ ] **Causal completeness** — every point of canon-kit/SPEC.md §The causal-completeness check holds for each new state, event, interface and obligation.
- [ ] **Instruction surfaces: instruction only** — the template's header lines name the syntax and carry no grounds.
- [ ] **Merged with no information lost** — the closing sentence is rephrased, not appended to.
- [ ] **Amendment deleted** — this file removed on merge (`ls gate-sdk/SPEC-*.md`).
- [ ] **Removals propagated** — `## Retired spellings` holds.
- [ ] **Entry moved** — `msg-patterns-exceptions-scopes` moves to Done before the drain stage.
- [ ] **Gaps filed** — cross-component gaps discovered during the work filed as debt tasks (a build-time causal gap is resolved that session, not deferred).
