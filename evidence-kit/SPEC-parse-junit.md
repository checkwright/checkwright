# SPEC amendment: parse-junit

Pairs `parse-junit`. evidence-kit ships four parser arms, and none reads a JUnit XML report, the stable machine form nextest and most other runners write. An adopter whose runner speaks only JUnit authors a consumer parser for per-test outcomes. This amendment adds a fifth kit-shipped arm, `--emit parse-junit`, on the `parse-libtest-json` precedent: one scenario per testcase, read by a dependency-free reader in the crate.

**Direction (the entry's deliverable and the lead's direction, scope, not a ruling):** a kit-shipped `--emit parse-junit` arm on the parse-libtest-json precedent, one scenario per testcase, failure or error to fail, skipped to ignore, covering any JUnit-emitting runner; the XML reader dependency-free unless a crate is argued under gate-sdk/SPEC.md §The adopter constraints' footprint rule. No crate is argued: the subset a JUnit report uses (elements, attributes, the five predefined entities, character references, comments, CDATA, processing instructions) is a scanner over the standard library, and the footprint rule prefers the standard library wherever it covers the need.

**What the tree does today**, each bullet with the probe that settles it:

- The four arms are table rows in `native/src/emit/mod.rs`, each with an empty knob roster. Probe: `git grep -n "emit-parse-" -- native/src/emit/mod.rs`.
- `parse-libtest-json` takes its log as its one positional, refuses a missing log at 2 and an unreadable one at 3, and prints `<name> <status>[ time=<s>]` lines, first-seen order, last status per name. Probe: `git grep -n "USAGE\|Fault::" -- native/src/emit/parse_libtest_json.rs`.
- The line grammar splits on whitespace, so a scenario name holds none. Probe: `git grep -n "fn scenario_status" -A 6 -- native/src/evidence.rs`.
- The crate carries no XML dependency. Probe: `git grep -n -i "xml" -- native/Cargo.toml`, which prints nothing.
- The log is the run's captured stdout and stderr, written fresh per run, controls and flake re-runs included. Probe: `git grep -n "Sink::File" -- native/src/emit/run_validate.rs native/src/proc.rs`.

## What changes

### (1) The arm {design-bearing} {user-facing: the entry's deliverable, a kit-shipped `--emit parse-junit` arm a suite's parser knob names}

**Not yet applied.** evidence-kit/SPEC.md §Layout and configuration gains, after the `parse-libtest-json` block and its honest limits:

> **`parse-junit`** is the value `bash gate-sdk/bin/run-gates.sh --emit parse-junit`. It maps a JUnit XML report to one scenario per testcase, whatever runner wrote it.
>
> - **What it reads.** Each top-level `<testsuites>` or `<testsuite>` element in the log, from its start tag to its matching end tag. Text outside such an element is skipped: an XML declaration, cargo's build output and the runner's own stderr interleaved in the log. A `<testsuite>` nests inside either.
> - **A scenario** is one `<testcase>` element, named `<classname>/<name>` from its attributes, or `<name>` alone where `classname` is absent or empty. In the name, each whitespace character and each `%` is written as `%` and two uppercase hex digits of its UTF-8 bytes, so the name is one word of the line grammar and two names never collide.
> - **Its status.** A `<failure>` or `<error>` child is `fail`, and outranks a `<skipped>` child, which is `ignore`. A testcase with none of the three is `pass`. Every other child is read no further, so a runner's retry record (nextest's `flakyFailure` and `rerunFailure`) leaves a testcase that passed on retry a `pass` and one that failed every try a `fail`.
> - **`time=`** is the testcase's `time` attribute where it is a decimal of the line grammar's form, and is omitted otherwise.
> - A name is one line in first-seen order, its status its last testcase's, as `parse-libtest-json` collapses a repeated name.
> - **The XML read.** Entities are the five predefined ones and decimal or hex character references. Comments, CDATA sections and processing instructions are skipped. A root element left unclosed at the log's end, an undefined entity, a malformed tag, and a testcase with no `name` or an empty one are each exit 3 with no line printed, naming the log and the byte offset. A truncated report then fails the run through `--run-validate`'s produced-no-result guard, never reading as the testcases before the cut.
> - A log holding no root element prints nothing and exits 0; the produced-no-result guard owns it, as for `parse-libtest-json`.
>
> **Honest limits.** A runner that writes its report to a file reaches the arm through a run command that prints the report into the log once the run ends, nextest's `cargo nextest run --profile <p>` followed by printing the profile's `junit.xml` say, its exit status carried through. The arm reads no report path of its own: the log is written fresh by every run, a control and a flake re-run included, where a report file a failed build never rewrote would read as this run's result. The reader is a well-formedness subset: it reads no DTD and validates no schema, and a report whose testcases sit under another element name yields no scenario.

The arm's row in `native/src/emit/mod.rs` sits beside the other four, `KNOBS = &[]`, its usage `usage: --emit parse-junit <log>`. The module is `native/src/emit/parse_junit.rs`, holding the scanner and the arm; no crate is added to `native/Cargo.toml`.

### (2) The rosters naming the parser arms {mechanical}

**Not yet applied.** Every place that names the kit's parser arms by count or by list gains `parse-junit`:

- evidence-kit/SPEC.md §Layout and configuration, "The kit ships four parser arms … `--emit parse-status-records`": five, `--emit parse-junit` listed last.
- evidence-kit/SPEC.md §Layout and configuration, `parse-libtest-json`'s honest limit "A runner with a stable machine form, nextest's or a JUnit report, reaches the same field through a consumer command" becomes "A runner with a stable machine form reaches the same field through `parse-junit` where it writes a JUnit report, else through a consumer command."
- evidence-kit/SPEC.md §The evidence adapters, the paragraph refusing a third bare-name adapter, names the five arms.
- evidence-kit/SPEC.md §Producers and consumers, the `time=` bullet's producer: `parse-libtest-json`, `parse-junit` or a consumer command.
- gate-sdk/SPEC.md §The non-gate arm, the *Empty, because the member reads nothing* bullet: `--emit-parse-junit` joins the four.
- evidence-kit/README.md, the test-time hygiene step naming a parser that emits `time=`: `parse-junit` beside `parse-libtest-json`.
- The `// spec:` comment over the parser rows in `native/src/emit/mod.rs`, "the four parser arms": the parser arms, uncounted.

### (3) The cases {mechanical}

**Not yet applied.** `parse_junit.rs`' unit tests hold:

- a nextest report: a pass, a failure, an error, a skipped testcase, a flaky pass carrying `flakyFailure` and a failure carrying `rerunFailure`, each to its status, with `time=`;
- a testcase with no classname, a name holding a space and a `%`, encoded, and a `time` that is no decimal, omitted;
- a repeated name, first-seen order and last status;
- cargo build output and an XML declaration before the root and stderr after it, skipped; a comment, a CDATA section inside `<system-out>`, a processing instruction, an entity and a character reference in a name;
- exit 3 for a root cut mid-testcase, an undefined entity and a testcase with an empty name; exit 0 and no line for a log with no root;
- a missing log at 2 and an unreadable one at 3, as `parse-libtest-json`'s tests hold them.

`evidence-kit/gate-tests/evidence-lib.test.sh` gains a JUnit suite through the front end, a green log matching its baseline and a red one diffing as a new failure, beside the records suite's case G.

## Producers and consumers

- **The scenario lines.** Producer: the arm, over the log `--run-validate` captures. Consumers: `--run-validate`'s parse, the baseline diff and the time budget, through §The evidence adapters' line grammar, unchanged.
- **The log.** Producer: the suite's run command, which for a file-writing runner prints the report into it (delta 1's honest limit). Consumer: the arm, last on its argv.
- **Point 2, roster-holding readers.** The arm table, the two evidence-kit SPEC rosters, the `time=` producer list, gate-sdk's empty-roster bullet, the README step and the mod.rs comment (delta 2). Probe: `git grep -n -e "parse-status-records" -e "four parser" -e "parse-libtest-json\` or a consumer" -- . ':!TASK-QUEUE.md' ':!.workflow' ':!docs/posts' ':!CHANGELOG.md'`.
- **Point 5, narrowing.** None: an added arm, and no existing suite's parser moves.

## Existing sections updated

Roster probe: `git grep -l -e "parse-libtest-json" -e "four parser arms" -- . ':!TASK-QUEUE.md' ':!.workflow' ':!docs/posts' ':!CHANGELOG.md'`.

- `evidence-kit/SPEC.md` §Layout and configuration — the arm block and the four-arm roster and libtest honest limit (deltas 1 and 2).
- `evidence-kit/SPEC.md` §The evidence adapters — the five arms (delta 2).
- `evidence-kit/SPEC.md` §Producers and consumers — the `time=` producers (delta 2).
- `evidence-kit/README.md` — the test-time hygiene step (delta 2).
- `gate-sdk/SPEC.md` §The non-gate arm — the empty-roster bullet (delta 2).
- `native/src/emit/mod.rs` — the row, its module line and the parser-rows comment (deltas 1 and 2).
- `native/src/emit/parse_junit.rs` — new: the scanner, the arm and its tests (deltas 1 and 3).
- `evidence-kit/gate-tests/evidence-lib.test.sh` — the JUnit suite case (delta 3).
- `docs/evidence-kit/SPEC.md`, `docs/evidence-kit/README.md`, `docs/gate-sdk/SPEC.md` — the generated mirrors (deltas 1 and 2).
- `docs/llms-full.txt` — the generated projection, regenerated with `--emit llms --write` (deltas 1 and 2).

## Retired spellings

- `four parser arms` — the evidence-kit roster sentence and the mod.rs comment, each counting the arms (delta 2).
- `nextest's or a JUnit report` — `parse-libtest-json`'s honest limit naming the consumer command as the only JUnit route (delta 2).

## Definition of Done

- [ ] **Causal completeness** — every point of canon-kit/SPEC.md §The causal-completeness check holds for each new state, event, interface and obligation.
- [ ] **Instruction surfaces: instruction only** — the arm's usage line and error text state what it reads and what refused, nothing else.
- [ ] **Merged with no information lost** — the arm block and its honest limits are stated once, in §Layout and configuration.
- [ ] **No dependency added** — `native/Cargo.toml` gains no crate (`git diff <base> -- native/Cargo.toml native/Cargo.lock` empty).
- [ ] **Amendment deleted** — this file removed on merge (`ls evidence-kit/SPEC-*.md`).
- [ ] **Removals propagated** — `## Retired spellings` holds, and `check-amendment-retired-spelling` runs green.
- [ ] **Entry moved** — `parse-junit` moves to Done before the drain stage.
- [ ] **Gaps filed** — cross-component gaps discovered during the work filed as debt tasks (a build-time causal gap is resolved that session, not deferred).
