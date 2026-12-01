# SPEC amendment: scheduled-audits

An audit-roster class becomes runnable by a scheduler outside any stage session. The class names its prompt and its paths, a pure query says which classes are due, and a structured findings record comes back that a gate holds to the tree. It spans lifecycle-kit, which owns the roster, and delegation-kit, which owns the run a scheduler hands a due class to.

**What the tree does today**, probed before authoring:

- The roster grammar is `class`, `scope`, `due`, `last`, then `corpus`, `hits`, `declined` unless `last: never` (lifecycle-kit/SPEC.md §The audit roster). `due:` and `scope:` are prose for a session, and `last:` carries no time.
- `git grep -n "audit-due\|audit_due\|audit-findings\|audit_findings\|AUDIT_FINDINGS\|AUDIT_VERDICTS"` over the tracked tree returns nothing, and `native/src/gates/audit_roster.rs` reads no `prompt`, `paths` or `verdicts` key.
- `git grep -nE "^due: ([1-9][0-9]*[hd]|event:)"` over every tracked `*.txt` and `*.md` returns nothing, so no roster block or fixture holds a `due:` value that delta 1's machine form would re-read.
- `--foreign-run`'s `--class` is the run's tier class (delegation-kit/SPEC.md §The foreign-vendor run), not an audit class. The verdict line carries no scope.
- The roster's grammar reader in `audit_roster.rs` is private and fused with assertions A to C, so no second reader can call it today.

**Existing tools checked first.** The roster and `LIFECYCLE_KIT_AUDIT_ROSTER_FILE` stay the one class store: the new keys extend its blocks, and no second file is minted. `--foreign-run --mode audit` stays the executor, and its verdict line stays unchanged. The scheduler hands it the class's `prompt:` as the prompt file, and `report.txt` carries the record back. The `--emit` arms (`file-gap`, `file-survey`, `journal`, `cite-survey`, `close-surfaces`) each write or read another surface, and none answers due-ness. So the due query is a new member of the family. §check-survey-record's revision probe (`git cat-file -e`) and the published-contract goldens (gate-sdk/SPEC.md, the `--verdict-lookup` precedent) are reused as patterns. The scheduler itself (a CI `schedule:` trigger, cron or a host's timer) is the consumer's own infrastructure, and the kit ships none.

## What changes

### (1) The roster takes a prompt, a path list, a verdict set and machine due terms {design-bearing} {user-facing: the entry's ask, and the lead's scope[] decision at spec}

**Not yet applied.** lifecycle-kit/SPEC.md §The audit roster gains three optional keys. Each block sits between `due:` and `last:`, in this order, at most once:

```
prompt: <tracked path>
paths: <pathspec> [<pathspec>...]
verdicts: <word> [<word>...]
```

- `prompt` — the brief a sweep of the class runs from: the prompt file a scheduler hands `--foreign-run`, and the reading a session sweep starts from. It cites the class's own block rather than restating `scope:`, so a reading folded into `scope:` reaches the next run unchanged.
- `paths` — git pathspecs, space-separated, in §The survey record's corpus grammar: a pathspec carrying whitespace, a quote, a shell metacharacter or a glob character is single-quoted, and the literal `none` is no value here. One reader holds that grammar, `parse_corpus` in `native/src/gates/survey_record.rs`, and assertion A and the due query both call it. They are the class's machine-checkable scope: the due query hands them on as `scope`, unquoted, and a sweep reads them as its corpus floor. `scope:` keeps the prose reading.
- `verdicts` — the words a findings record for the class may carry as its verdict (§The findings record). Each word matches `[a-z][a-z0-9-]*`, and no word repeats. Absent, the set is `LIFECYCLE_KIT_AUDIT_VERDICTS`.

`due:` gains a **machine form**. The value is one or more terms separated by `, `. Each term is an **interval**, `<n>h` or `<n>d` with `<n>` a positive decimal and no leading zero, or an **event**, `event:<name>` with `<name>` matching `[a-z][a-z0-9-]*`. Which events exist is the consumer's vocabulary, as the prose form's are. A value whose first term parses as a machine term must parse whole. Any other value stays prose for the review, read as today.

`last:` gains a **time**: `last: <iteration> <stage> <at>`, `<at>` being UTC in the form `YYYY-MM-DDTHH:MM:SSZ`. `<stage>` may be `-` when the time is present, for a sweep that ran outside any stage session. A block whose `due:` holds an interval is stamped with its time, so the interval has a start.

Who reads each new field: `prompt` by the due query, the sweep and assertion E; `paths` by the due query, the sweep and assertion E; `verdicts` by §check-audit-findings; the machine terms and `<at>` by the due query and the review.

Changing `scope:` prose into paths a machine can check would be `paths:`'s job, and the two stay apart. *Additive extension, not taken:* a `paths:<glob>` due term that fires on changed paths, with `--changed <path>` inputs, can join the machine form when an ask needs path-triggered due-ness. Neither recorded ask does.

### (2) check-audit-roster reads the new grammar and resolves what it names {design-bearing} {user-facing: the entry's ask, and delta 1's grammar}

**Not yet applied.** lifecycle-kit/SPEC.md §check-audit-roster:

- **(A)** admits the three optional keys at their position, each with a non-empty value, a `paths:` value parsing under the corpus grammar and a `verdicts:` value of distinct words on delta 1's pattern. It requires a machine `due:` to parse whole. It reads `last` as `never`, `<iteration> <stage>` or `<iteration> <stage>|- <at>`, with `<at>` a real UTC time in the stated form. A `last: never` block closes after its `last:` line, which is no longer the fourth key.
- **(D)** skips a `last` whose stage is `-`.
- **(E), new, bare mode only:** a `prompt:` names a file the index tracks, and each `paths:` pathspec matches at least one tracked path (`git ls-files -- <pathspec>`). A hermetic file argument skips E, as it skips D, since a fixture's paths name nothing in the host's tree. E reads the index with git, so a failed read is exit 3.

The assertion count moves from four to five in the section's lead sentence. The bad fixture gains a `due:` mixing a machine term with prose, a malformed `<at>` and a duplicated `verdicts:` word. The good fixture gains a block carrying all three keys, an interval-and-event `due:` and a timed `last:` with `-`. `gate-tests/check-audit-roster.test.sh` gains E's two arms in a sandbox repo: an untracked prompt, and a pathspec matching nothing. The roster's block reader moves to a `pub(crate)` pure function in `native/src/gates/audit_roster.rs` that returns each block's keys with their line numbers, its `due:` terms parsed and its `last:` instant read by the crate's existing calendar check, `is_instant` in `native/src/release_body.rs`, promoted to `pub(crate)` with the epoch arithmetic the crate already holds, so no further reader of the instant form is minted. The gate's assertions and delta 3's query both call it, so one grammar has one reader.

### (3) The due query {design-bearing} {user-facing: the entry's ask, and the lead's scope[] decision at spec}

**Not yet applied.** lifecycle-kit/SPEC.md §The audit roster gains a subsection, *The due query*:

`--emit audit-due --now <at> [--event <name>]...` reads the configured roster and writes nothing. It is a pure function of its flags and the roster: it reads no clock, no git state and no environment beyond the knobs. It judges only blocks whose `due:` has the machine form, since a prose `due:` is the review's judgment. A judged block is **due** when its `last` is `never`, or when any term fires:

- an interval fires when `last` carries no `<at>`, or when `<at>` plus the interval is not after `--now`;
- an event fires when an `--event` names it.

For each due block, in roster order, it prints one JSON line on standard output, each line a document under gate-sdk/SPEC.md §The non-gate arm's machine-form rule, keys sorted and no insignificant whitespace:

```
{"class":"<slug>","contract":"1.0.0","prompt":"<path>"|null,"scope":["<pathspec>",...],"why":"<why>"}
```

That rule reads one document per answer. An arm minted for a machine caller alone whose answer is a set prints one such document per member, and nothing where the set is empty, so the rule gains that sentence. The keys are always present. `why` is `never`, `untimed`, `interval:<term>` or `event:<name>`, naming the first term that fired. `prompt` is the class's `prompt:` or `null`. `scope` is the class's `paths:` list, `[]` when it has none. It exits 0 whether or not any line printed.

Refusals at exit 2, naming the remedy: a missing or malformed `--now`, an `--event` name off the grammar, an unknown flag, an empty `LIFECYCLE_KIT_AUDIT_ROSTER_FILE` (a scheduler asking with no roster would otherwise read *nothing due* forever), and a roster any of whose blocks assertion A refuses, read through the shared reader (the help names `check-audit-roster`). The line cap, assertion B, is no refusal here. An unreadable roster is exit 3. At exit 2 and 3 the arm prints the error document, `{"contract":"1.0.0","error":"<kind>"}`, on standard output (gate-sdk/SPEC.md §The non-gate arm), and the diagnostic stays on standard error.

The line is a published contract. Its goldens are in `docs/contracts/audit-due/v1/`: `due.jsonl` holds one line per `why` shape, a `null` prompt and an empty scope; `schema.json` is the line's schema; `error.json` is the empty-knob refusal's error document. A unit test in `native/src/emit/audit_due.rs` byte-compares `due.jsonl` and `error.json` with the arm's output and holds each line to `schema.json` with the crate's schema-rules reader (evidence-kit/SPEC.md §The test shards). The arm-table row takes a `Parsed` grammar, since a `Flags` grammar names tokens and cannot admit the operand `--now` and `--event` carry, and declares the knob roster `LIFECYCLE_KIT_AUDIT_ROSTER_FILE` and `LIFECYCLE_KIT_STAGES`. As an `--emit` member that writes nowhere, it joins the fence-safe set by derivation.

*Honest limits:* the query trusts `<at>`, which a hand restamp can mis-set. It judges no prose `due:`, so a class the review owns is never printed. An event the scheduler fails to pass is an event that never fired.

### (4) The findings record {design-bearing} {user-facing: the entry's ask}

**Not yet applied.** lifecycle-kit/SPEC.md §The audit roster gains a subsection, *The findings record*. It is the structured result a sweep of a class writes, in its report or in a file of its own:

```
# audit-findings v1
class: <class-slug>
rev: <40-hex commit the sweep read>
verdict: <word>
finding: <path>:<line> <note>
```

The record opens at the line `# audit-findings v1` and runs to the first blank line, the first line opening with a code fence, or the end of the file. So a transcript's preamble and postscript and a fence wrapping the record are not read. `class`, `rev` and `verdict` come once each, in that order, followed by zero or more `finding:` lines. `<line>` is a positive decimal, and `<note>` is non-empty. `verdict` is exactly one word from the class's set (delta 1), so a value naming two words is no verdict. A file holds exactly one record. A class's `prompt:` asks the sweep for one, and `rev` is the commit the sweep's tree was cut from.

Which verdict goes with which findings is the class's own semantics: a consumer may declare words of its own. So the record's shape is checked, and the verdict's agreement with its finding lines is not.

### (5) check-audit-findings {design-bearing} {user-facing: the entry's ask}

**Not yet applied.** lifecycle-kit/SPEC.md gains `### check-audit-findings` beside §check-audit-roster. It is born native: `native/src/gates/audit_findings.rs`, `lifecycle-kit/checks/check-audit-findings.gate`, and a `good/`+`bad/` pair under `lifecycle-kit/gate-tests/`.

Invariant: a findings record has the shape §The findings record states, and every location it cites exists in the tree it names.

- **(A) Shape.** Exactly one record per file, its keys in order, no stray line, and every `finding:` well-formed.
- **(B) Verdict.** The verdict is one word of the set its class declares, or of `LIFECYCLE_KIT_AUDIT_VERDICTS` when the class declares none.
- **(C) Tree.** `class` names a block of the configured roster, read through delta 2's shared reader, whose `verdicts:` is the set B holds the record to. `rev` is a 40-hex commit that exists (`git cat-file -e`, §check-survey-record's probe). Each finding's `<path>` is a file in `rev`'s tree, and `<line>` is no greater than that file's line count at `rev`.

**Modes.**

- **Bare mode** reads every tracked file matching `LIFECYCLE_KIT_AUDIT_FINDINGS_GLOBS` and runs A, B and C. The default glob set is empty, a clean inert line.
- **File arguments**, one or more, run A and B on each file against `LIFECYCLE_KIT_AUDIT_VERDICTS` alone. This is hermetic, the fixture capability, as with §check-audit-roster.
- **`--tree <file>`** runs all three on one file. This is the form a scheduler runs on a run's `report.txt`, untracked scratch the bare corpus never reaches.

The clean line names the mode and counts records and findings.

**Fail-closed.** Exit 2 on `--tree` with no file, on an empty roster knob in any mode running C, on an unknown flag, and on an unresolvable knob. Exit 3 on an unreadable record or roster, no git repository in a mode running C, and a failed git read.

**Fixture pair.** The bad case carries two headers in one file, a two-word verdict, a verdict outside the default set, a `finding:` with no line and a dropped `rev:`. The good case is a record wrapped in a fence after a prose preamble, one with no findings and one with three. `gate-tests/check-audit-findings.test.sh` drives C in a sandbox repo: a real rev and line, an absent rev, a path absent at `rev`, a line past the file's end, a class the roster lacks and a class-declared verdict set. It also covers the inert bare shape. `tier=precommit`, `install: on-surface`. Its `# graph:` couples `LIFECYCLE_KIT_AUDIT_FINDINGS_GLOBS`, `LIFECYCLE_KIT_AUDIT_VERDICTS` and `LIFECYCLE_KIT_AUDIT_ROSTER_FILE`.

*Not gated:* whether a finding is true, and whether the verdict agrees with the findings. Both are the reading's.

### (6) Two knobs {mechanical} {user-facing: the entry's ask}

**Not yet applied.** lifecycle-kit/SPEC.md §Layout and configuration, rows beside `LIFECYCLE_KIT_AUDIT_ROSTER_LINE_CAP`, and `native/src/knobs/lifecycle_kit.rs`:

- `LIFECYCLE_KIT_AUDIT_FINDINGS_GLOBS` — array of path globs naming tracked findings records (§check-audit-findings); **default empty**. Whether a consumer commits its records is its choice, and empty leaves the gate's bare mode inert.
- `LIFECYCLE_KIT_AUDIT_VERDICTS` — array of verdict words, the set a class without `verdicts:` takes; default `clear`, `findings`, `declined`. It is a calibration a consumer may rename. The table validator refuses an empty set, a word off the grammar and a repeated word, each at exit 2.

### (7) The close review runs the due query and stamps the time {mechanical} {user-facing: the entry's ask, part 1, due-ness decided by the query}

**Not yet applied.** lifecycle-kit/templates/stages/close.md, step 8. Insert after its first sentence:

> A block whose `due:` is a machine form is due where `--emit audit-due --now <the current UTC time>` prints it, given one `--event <name>` for each of its events that fired since `last:`. A class carrying `prompt:` is swept from that prompt, on a foreign executor where its `scope:` authorizes one, and its findings record must pass `check-audit-findings --tree <file>`; its `paths:` is the corpus floor. A class whose `due:` holds an interval is restamped with its time.

### (8) A due roster class is an audit-mode caller {mechanical}

**Not yet applied.** delegation-kit/SPEC.md §The foreign-vendor run, the second sentence of its opening paragraph, rewritten:

> An audit-mode run may also carry a stage's contract under lifecycle-kit's host protocol (lifecycle-kit/SPEC.md §The host protocol), a reading that carries its stage's class, a project critique a consultation commissions (lifecycle-kit/SPEC.md §templates/consult.md), or a due audit-roster class, its `prompt:` the prompt file and its findings record returned in `report.txt` (lifecycle-kit/SPEC.md §The audit roster).

### (9) Registration and landing {mechanical}

**Not yet applied.**

- The arm-table row for `--emit audit-due` is added, with its module's unit tests.
- `check-audit-findings` is added to `native/src/gates/mod.rs`'s registry with its knob roster.
- It is registered in `scripts/gates.list` beside `check-audit-roster`, in `lifecycle-kit/README.md`'s gate roster as `check-audit-findings  # inert until LIFECYCLE_KIT_AUDIT_FINDINGS_GLOBS names records`, and in `lifecycle-kit/smoke/install.sh`.
- The `docs/contracts/audit-due/v1/` goldens are added.
- The release declaration surface gains what build's rule on declaring to a vendoring consumer requires (lifecycle-kit/templates/stages/build.md): a gates bullet for `check-audit-findings`, a gates bullet for `check-audit-roster`, since its bad fixture's `expect.txt` grows and `check-release-change-declared` reds an undeclared class G path (gate-sdk/SPEC.md §check-release-change-declared), a knob bullet for each of the two knobs, and a behavior bullet for delta 7's template change.
- Every generated projection the unit moves is regenerated with it, each by the command its freshness gate prints (docs/generated-projections.md), and the surface ceiling is restamped where its gate reds.

This repo binds neither new knob and adds no machine-form class at landing. Its roster's classes stay prose-due, under close's review.

## Producers and consumers

- **`prompt:`, `paths:`, `verdicts:`, machine `due:` terms.**
  - Producer: the consumer's roster author, under `LIFECYCLE_KIT_AUDIT_ROSTER_FILE`, which this repo sets.
  - Consumers: the due query (delta 3) and assertions A and E (delta 2), on every precommit run that touches the roster. The close sweep (delta 7) at close, and a consumer's scheduler, which hands `prompt` to `--foreign-run` (delta 8). §check-audit-findings reads `verdicts` (delta 5).
  - Enabling config: a roster block carrying the forms. This repo carries none at landing, so the deployed configuration is an adopter's, the entry's two asks. In this repo the fixtures and the arm's goldens exercise the readers.
- **`last:`'s `<at>` and `-` stage.**
  - Producers: the close session restamping an interval class (delta 7), and a consumer's scheduler restamping after a run outside any stage.
  - Consumers: the due query's interval term, assertion A's form check and assertion D's `-` skip.
- **`--event <name>`.**
  - Producers: the close session (delta 7) and a consumer's scheduler.
  - Consumer: the due query alone.
- **The due line** (`contract`, `class`, `why`, `prompt`, `scope`).
  - Producer: `--emit audit-due`.
  - Consumers: a scheduler, which parses it by key under the published contract: `class` keys the run, `prompt` is its prompt file, `scope` narrows what it hands the run, and `why` is logged for a person. The close session reads `class` and `why`.
  - `contract` is read by every outside parser, as on the `--verdict-lookup` precedent.
- **The findings record.**
  - Producer: a sweep the class's `prompt:` asks for one, run on a foreign executor or in session.
  - Consumers: `check-audit-findings --tree` (the scheduler, and close per delta 7) and its bare mode over committed records, armed by `LIFECYCLE_KIT_AUDIT_FINDINGS_GLOBS`. `class` is read by C; `rev` and each `finding` by C; `verdict` by B and by the reader acting on the result.
- **The two knobs.** Each is read by §check-audit-findings alone. The validator reads `LIFECYCLE_KIT_AUDIT_VERDICTS` too.
- **Corpus narrowing (point 5).** None. Assertion E adds a red over the configured roster in bare mode, and no reader's corpus shrinks.
- **Obligation over an enumerable corpus (point 6).** None. No member of the existing roster is obliged to take a new key, and the probe above shows no existing `due:` value is re-read by the machine form.

## Existing sections updated

Rosters below come from `git grep -n -i "audit roster\|audit-roster\|AUDIT_ROSTER"` over the tracked tree outside `docs/`, the roster file and the queue.

- lifecycle-kit/SPEC.md §The audit roster — the grammar, the due query and the findings record (deltas 1, 3 and 4).
- lifecycle-kit/SPEC.md §check-audit-roster — assertions A, D and E, the fixture pair and the test file (delta 2).
- lifecycle-kit/SPEC.md §check-audit-findings, new (delta 5).
- lifecycle-kit/SPEC.md §Layout and configuration — the two knob rows (delta 6).
- lifecycle-kit/templates/stages/close.md step 8 (delta 7).
- delegation-kit/SPEC.md §The foreign-vendor run — the caller sentence (delta 8).
- `native/src/gates/audit_roster.rs` — the shared block reader and assertions A, D and E (delta 2), and `native/src/release_body.rs` — `is_instant`'s visibility.
- `native/src/emit/audit_due.rs` and the arm table (deltas 3 and 9).
- `native/src/gates/audit_findings.rs`, `native/src/gates/mod.rs` and `native/src/knobs/lifecycle_kit.rs` (deltas 5, 6 and 9).
- `lifecycle-kit/gate-tests/check-audit-roster/` and `check-audit-roster.test.sh` (delta 2).
- `lifecycle-kit/checks/check-audit-findings.gate`, `lifecycle-kit/gate-tests/check-audit-findings/` and its test file (delta 5).
- `lifecycle-kit/README.md`, `lifecycle-kit/smoke/install.sh`, `scripts/gates.list` and `docs/contracts/audit-due/v1/` (delta 9).
- gate-sdk/SPEC.md §The non-gate arm — the machine-form paragraph's one sentence for an arm whose answer is a set (delta 3).
- `.workflow/release-declarations.md` — the bullets delta 9 names.
- The generated projections the unit moves (the SPEC and README mirrors, the enforcement map and the check graph among them), regenerated (all deltas).

## Retired spellings

- None — every delta adds a key, a term, an arm, a gate or a knob beside the existing grammar, and no name, key, arm or value is removed or renamed.

## Definition of Done

- [ ] **Causal completeness** — every point of canon-kit/SPEC.md §The causal-completeness check holds for each new state, event, interface and obligation.
- [ ] **Instruction surfaces: instruction only** — delta 7's close-template text carries no grounds.
- [ ] **Merged with no information lost** — each addition re-phrases the canonical-spec text it refines; the merged specs read whole without this file.
- [ ] **Goldens byte-compared** — `docs/contracts/audit-due/v1/` matches the arm's output in its unit test.
- [ ] **Suites green** — the lifecycle-kit and delegation-kit fixture suites, `bash gate-sdk/bin/build-native.sh`, and the full `--run` battery.
- [ ] **Amendment deleted** — this file removed on merge (`ls SPEC-*.md`).
- [ ] **Removals propagated** — `## Retired spellings` above holds, and `check-amendment-retired-spelling` runs against the tracked tree.
- [ ] **Gaps filed** — cross-component gaps found during the work are filed as debt tasks.
- [ ] **Entry moved** — `scheduled-judged-audits` moves to Done at a stage before the drain stage, once the deltas land.
