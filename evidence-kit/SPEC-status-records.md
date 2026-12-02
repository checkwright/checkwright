# SPEC amendment: status-records

Pairs `evidence-baseline-out-of-tree`. A consumer whose scenario results are `key=value` status records written on build hosts has no adapter that reads them. Its baseline therefore holds none of those scenarios, flip causation never judges them, and a drift knowable at change time surfaces at a release candidate. This amendment ships a fourth parser arm, `--emit parse-status-records`. It maps a log of status records to scenario lines, and the consumer sets the record grammar and the verdict and exit-code maps on the arm's own argv. The records' scenarios then enter the consumer's own baseline by the route every suite's do: a run, then a human commit.

**What the tree does today**, each bullet with the probe that settled it:

- The kit ships three parser arms, `parse-gates-log`, `parse-smoke-log` and `parse-libtest-json`, each an `Arm::Emit` row in `native/src/emit/mod.rs`'s `ARMS`. Each declares an empty knob roster and reads its operands off argv (evidence-kit/SPEC.md §Layout and configuration, *Suite granularity is a floor*; gate-sdk/SPEC.md §The non-gate arm names the three).
- A parser value naming neither bundled adapter is a consumer command, word-split and spawned with the log appended last, and its exit status is not read (§The evidence adapters). A consumer can author a records parser today, and nothing ships one.
- §Baseline manifest: tooling never writes the baseline, and a row is a claim about one scenario its suite's parser emits.
- §check-evidence-baseline reads the tracked baseline and the baseline at the iteration-start commit, so a scenario reaches flip causation only as a committed row.
- The parse arms' cases are crate tests in each arm's module (`parse_libtest_json.rs`' `#[test]`s). `gate-tests/evidence-lib.test.sh` drives the per-suite dispatch through `--diff-baseline` against a fixture baseline.
- `git grep -n -e 'status record' -e 'out-of-tree' -- evidence-kit` finds nothing.

## What changes

### (1) The arm and its grammar {design-bearing} {user-facing: the entry's deliverable, an ingest of out-of-tree status records whose record grammar and exit-code map the consumer sets, settled as a shipped parser arm configured on its argv, the baseline staying human-written}

**Not yet applied** — §Layout and configuration's sentence *The kit ships three parser arms …* is rephrased to name four, `--emit parse-status-records` among them, and a paragraph follows `parse-libtest-json`'s honest limits:

> **`parse-status-records`** maps a log of status records to one scenario per record. Its value spells the record grammar, so a consumer's whole configuration lives in its `EVIDENCE_KIT_PARSER_<suite>` value:
>
> `bash gate-sdk/bin/run-gates.sh --emit parse-status-records --scenario <key>[,<key>…] [--verdict <key> --map <value>=<status>[,…]] [--rc <key> --rc-map <code>=<status>[,…]] <log>`, the log appended last as every parser value's is (§The evidence adapters).
>
> - **A record** is a line whose whitespace-separated `<key>=<value>` tokens carry a non-empty value for every `--scenario` key. Any other line is skipped. Where a key repeats on a line, its last value counts.
> - **The scenario** is the `--scenario` keys' values joined by `/`, in the order given. A scenario two records name is one line in first-seen order, its status the last record's.
> - **The status** comes from the verdict where the record carries the `--verdict` key: an exact `--map` entry, else the entry for the value's part before its first `:`, so a `--map FAIL=fail` maps every `FAIL:<class>`. A record carrying no verdict key reads its `--rc` value through `--rc-map`. A `<status>` is `pass`, `fail` or `ignore`.
> - **A value neither map reads is `fail`**, named on stderr, the arm still exiting 0. So is a record carrying neither the `--verdict` key nor the `--rc` key, named as carrying no status, so a log whose records stopped carrying one reds. A record carrying a verdict the map does not know is `fail` even where its rc maps, so a new verdict class reds as a new failure rather than passing behind its exit code.
> - **An argument vector it cannot parse is exit 2**: no `--scenario`, a `--verdict` without `--map` or the reverse, the same for `--rc`, neither pair given, or a map entry whose status is not one of the three.
>
> - **Why an arm, not knobs.** Each parse arm reads its configuration off argv, so the parser value is the one place it lives and there is no enabling knob to forget. A consumer whose records outgrow the grammar keeps authoring its own command.
> - **Why no ingest writes the baseline.** §Baseline manifest's rows are human commits. The arm makes the records scenarios a run diffs. A row a reader commits from that run is then a claim flip causation judges, as any suite's is.
> - **Honest limit, the collection.** The kit fetches nothing from a build host. The records reach the arm as the log a suite's run command captures, a command that copies or prints them, or as the file `--diff-baseline` is handed on the host itself. A change-time diff is as fresh as the records that command reaches.
> - **Honest limit, one status per record.** A record carrying several verdicts, one per side, yields one scenario. A consumer wanting a scenario per side names its verdict key in one suite per side, or writes a record per side keyed on a side field.

§The evidence adapters' sentence naming the arms a parser value reaches, *`parse-gates-log`, `parse-smoke-log` and `parse-libtest-json`*, gains `parse-status-records`. gate-sdk/SPEC.md §The non-gate arm's sentence naming the three parse arms' argv operands names four.

This repo binds no suite to the arm.

### (2) The code {mechanical}

**Not yet applied** — `native/src/emit/parse_status_records.rs` holds the arm, its `USAGE` and an empty `KNOBS`, and `ARMS` gains its row beside `parse-libtest-json`'s.

### (3) The cases {mechanical}

**Not yet applied** — the module's crate tests cover each branch of delta 1: a record per verdict class, an exact entry beating the class-prefix one, the rc fall-back, an unmapped verdict over a mapped rc reading `fail`, a skipped non-record line, a repeated scenario keeping its last status, and a record carrying neither key reading `fail`, and each exit-2 argument shape. `gate-tests/evidence-lib.test.sh` gains the fixture pair: one fixture baseline holding a pass and a fail row for a records suite, a green records log matching it, and a red log in which the pass scenario's verdict maps to `fail`, read out of `--diff-baseline`'s findings as a new failure.

## Producers and consumers

- **The status records.** Producer: the consumer's harness, on its own hosts. Consumer: the arm (delta 1).
- **The scenario lines.** Producer: the arm (delta 2). Consumers: `--diff-baseline` and `--run-validate` through the parser dispatch, unchanged. The time budget reads none, since the arm emits no `time=`.
- **Point 2, roster-holding readers.** The sentences naming the parse arms in evidence-kit/SPEC.md §Layout and configuration and §The evidence adapters and in gate-sdk/SPEC.md §The non-gate arm. The `ARMS` table and its reader `check-front-door-verbs` (installer/SPEC.md §The front door's verbs), which holds every arm a front-door page advertises in an inline code span to the pinned release, or admits it pending (installer/SPEC.md §The pending admission). Roster probe: `git grep -n -l -e parse-smoke-log -e parse_smoke_log -- ':!docs/posts'`.
- **Point 5, narrowing.** None: a suite not bound to the arm reads as today.

## Existing sections updated

Roster probe: as point 2, over the tracked tree.

- `evidence-kit/SPEC.md` §Layout and configuration — the arm count and the arm's paragraph (delta 1).
- `evidence-kit/SPEC.md` §The evidence adapters — the arm sentence (delta 1).
- `gate-sdk/SPEC.md` §The non-gate arm — the parse-arm sentence (delta 1).
- `native/src/emit/parse_status_records.rs` and `native/src/emit/mod.rs` — the arm and its row (delta 2), and the `mod.rs` comment that counts *the three parser arms*, which reads four.
- `evidence-kit/gate-tests/evidence-lib.test.sh` — the fixture pair (delta 3).
- `.workflow/release-declarations.md` — a new-arm bullet (delta 1).
- `docs/evidence-kit/SPEC.md` and `docs/gate-sdk/SPEC.md` — the generated mirrors (all deltas).

## Retired spellings

- `The kit ships three parser arms`, the sentence's count, becomes four (delta 1).

## Definition of Done

- [ ] **Causal completeness** — every point of canon-kit/SPEC.md §The causal-completeness check holds for each new state, event, interface and obligation.
- [ ] **Instruction surfaces: instruction only** — the exit-2 message names the argument at fault, and the stderr note names the record's unmapped value.
- [ ] **Merged with no information lost** — the arm count is rephrased, not appended to.
- [ ] **Amendment deleted** — this file removed on merge (`ls evidence-kit/SPEC-*.md`).
- [ ] **Removals propagated** — `## Retired spellings` holds.
- [ ] **Entry moved** — `evidence-baseline-out-of-tree` moves to Done before the drain stage.
- [ ] **Gaps filed** — cross-component gaps discovered during the work filed as debt tasks (a build-time causal gap is resolved that session, not deferred).
