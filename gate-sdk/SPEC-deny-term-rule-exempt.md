# SPEC amendment — a pattern id may exempt paths

Amends `gate-sdk/SPEC.md` §The deny-term list and §check-commit-msg, and `delegation-kit/SPEC.md` §A caller-given workspace, for queue entry `deny-term-rule-exempt`. An id's `# rule-scope:` names the paths it judges, and nothing names the paths it must not: an adopter carving one file out of a pattern rewrites its scope as every other path, a list that goes stale with each new file (accepted adopter ask, its shape ruled on the entry).

**The ruled shape, kept.** A list-valued `# rule-exempt: <glob>…` attribute in the ERE pattern-file grammar, matched as `rule-scope` matches. An id judges a path in its scope that no exempt glob matches, in `check-tree-terms`' tip and range modes and in delegation-kit's outbound scan, where an exempt workspace file is skipped and the prompt and the path strings are still judged. A message is unaffected. A rooted, empty, `.` or `..` value is refused at exit 2. The exemption's width is not judged.

**Stage decisions, inside the ruled envelope:**

- *Rooted reads both path dialects.* A glob opening with `/`, with `\` or with a drive letter and a colon can match no repository-relative path, so each is refused as a rooted value. The path-dialect owner (`walk::path_root`, gate-sdk/SPEC.md §The path-dialect contract) reads a drive root only where a separator follows the colon, so the check composes it with a drive-letter-and-colon test and does not call it alone.
- *The value check is per glob.* A value is whitespace-separated globs, as `rule-scope`'s is, so `.` and `..` are refused as a glob of the value, not only as the whole value.

## What changes

### (1) The attribute {design-bearing} {user-facing: an adopter may exempt paths from a pattern id, accepted adopter ask ruled on the queue entry}

`gate-sdk/SPEC.md` §The deny-term list, the attribute paragraph's sentence on the pattern files, is replaced by (**Not yet applied**):

> The ERE pattern files take `except`, `scope` and `exempt`, all list-valued (§check-commit-msg), and refuse the reserved ids as a term list does.

`gate-sdk/SPEC.md` §check-commit-msg's lead-in reads "**Three attributes narrow an id's patterns**", and its list gains, after `rule-scope` (**Not yet applied**):

> - **`# rule-exempt: <glob>…` carves paths out of an id.** The value is globs as `rule-scope`'s is, matched as it matches. An id judges a path its scope reaches that no exempt glob matches, in §check-tree-terms' tip scan and range mode; it judges a commit message exactly as it would without the attribute, since a message has no path. A glob that is rooted (opening with `/`, `\` or a drive letter and colon), or is `.` or `..`, and an empty value, are values the key refuses. `# rule-exempt: docs/legal/*` keeps an id off the legal pages and on every other path. The width of an exemption is not judged: `# rule-exempt: *` leaves the id judging messages alone.

### (2) The shared value check {mechanical}

The refusal is the reader's malformed-list refusal, exit 2 naming the file and line and never the value (§The deny-term list). Where `rule-scope-negation-refusal` has landed, the `exempt` key's check is that unit's `!`-led refusal for `scope` plus the rooted, `.` and `..` refusals above, one predicate both keys call for the `!` half. Where it has not, this unit's check carries the `!`-led refusal for `exempt` alone, and that unit then makes `scope` call it. The queue's supersession lands the negation first.

### (3) The outbound scan reads it {design-bearing} {user-facing: an adopter may exempt paths from a pattern id, accepted adopter ask ruled on the queue entry}

`delegation-kit/SPEC.md` §A caller-given workspace's pattern bullet is replaced by (**Not yet applied**):

> - **A pattern** hits by gate-sdk/SPEC.md §check-commit-msg's rule, `rule-except` included. An id with `rule-scope` judges only a file whose workspace-relative path one of its globs matches, and judges neither the prompt nor any path. An id with `rule-exempt` judges no file whose workspace-relative path one of its exempt globs matches, its bytes and its gzip stream alike, and still judges the prompt and every path.

Where `clause-text-trim` has landed first, it has moved grounds into other sections of that file and this passage stands as quoted; where it has not, the passage merges as quoted and that unit's later edit does not reach it.

## Producers and consumers

- **Producers:** the consumer, who writes the attribute under an id in its pattern files; `gate-sdk/templates/msg-patterns.list`, whose header names each attribute and gains the exempt one.
- **Consumers:** `native/src/deny_terms.rs`, which owns the key, its value check and `Rule::reaches`; through `reaches`, `check-tree-terms` (tip scan and range mode), `check-commit-msg`, which parses the key and judges messages as before, and the outbound scan in `native/src/emit/outbound_scan.rs`, which passes a file's workspace-relative path for its bytes and `None` for the prompt and a path string.
- **Field readers:** each glob is read by `reaches` alone.
- **Red on narrowing:** none on any tree today, since no list carries the key: a binary without it refused such a list at exit 2 as a key its reader does not take. An exemption only removes reds.
- **Release surface:** `.workflow/release-declarations.md` gains a Behavior changes bullet led **`# rule-exempt:`**: the attribute, its readers, its refused values, and that a binary without it refuses a list carrying it at exit 2. Probe: `grep -rn "rule-exempt" <gates dir>` lists the lists that need the new binary. The template's header line rides the same bullet.

## Existing sections updated

The roster is from `git grep -n "rule-scope" -- ':!docs/posts' ':!TASK-QUEUE.md'` and `grep -rn "\.reaches(" native/src`.

- `gate-sdk/SPEC.md` §The deny-term list — delta 1.
- `gate-sdk/SPEC.md` §check-commit-msg — deltas 1 and 2.
- `delegation-kit/SPEC.md` §A caller-given workspace — delta 3.
- `native/src/deny_terms.rs` — deltas 1 and 2: the `exempt` key beside `except` and `scope`, its value check, the globs carried on `Rule` and read in `reaches`; unit tests for a path exempted, a path in scope and not exempted, a message unaffected, and each refused value.
- `native/src/gates/tree_terms.rs` — delta 1, no code change: it calls `reaches` with the repository-relative path in both modes; a range-mode unit case holds an exempt path unjudged.
- `native/src/gates/commit_msg.rs` — delta 1, no code change: its parse takes the key through `deny_terms::PATTERNS`; a unit case holds a message judged under an exempting id.
- `native/src/emit/outbound_scan.rs` — delta 3, no code change: a unit case beside the `rule-scope` one holds an exempt file skipped and its path string and the prompt still judged.
- `gate-sdk/gate-tests/check-tree-terms/good/patterns.list` and its bad twin — delta 1, an id with an exempt glob whose exempt file carries a match, green on the good side and red on the bad side where the file falls outside the glob.
- `gate-sdk/templates/msg-patterns.list` — delta 1, the header's attribute sentence names `# rule-exempt: <glob>...`.
- `.workflow/release-declarations.md` — deltas 1 and 3.
- `docs/gate-sdk/SPEC.md`, `docs/delegation-kit/SPEC.md` and `docs/llms-full.txt` — deltas 1 to 3, regenerated.

## Retired spellings

- None — a key is added and nothing is renamed.

## Definition of Done

- [ ] Deltas 1 to 3 merged with no information lost.
- [ ] Unit tests and fixture arms above green; each refused value exit 2.
- [ ] Battery, the gate-sdk suite and the delegation-kit suite green.
- [ ] No SPEC carries a date, a version history or this unit's slug.
- [ ] Markers gone, amendment deleted, the entry moved to Done before the drain stage.
