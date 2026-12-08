# SPEC amendment: changed-test-functions

Pairs `changed-test-functions`. `--emit test-scope-plan` maps a diff to the packages it touches and stops there, so a changed test that never ran reads as covered by its package's green run. An adopter keeps its own arm for three things: listing the test functions a diff touches or adds, building the runner filter from them, and flagging any listed name with no result line in the run's log.

This amendment gives evidence-kit two arms, a plan and a verdict. `--test-function-plan` asks a consumer's command which test functions a branch changed, and publishes their names and the runner filter that selects them. `--test-function-verdict` reads a parsed run log against that plan and names every listed test that has no result line. What a test function is, and how a diff reveals one, is language knowledge, so it stays behind the consumer's command.

**Direction (scope, a lead decision, not a ruling):** the arms sit beside the test-scope plan in evidence-kit, and their contract is published beside the plan's.

**What the tree does today**, each bullet with the probe that settles it:

- No arm reads anything finer than a package. The plan's units are `{package,args,reason}`. Probe: evidence-kit/SPEC.md §The test-scope plan, the unit list.
- The test shards carry test names, but only from a list the caller builds for a whole suite or a scoped stage, never from a diff. Probe: evidence-kit/SPEC.md §The test shards, *The test list*.
- The kit's parser arms print `<scenario> <pass|fail|ignore> [time=<seconds>]`, a scenario being a whitespace-free first field. `parse-libtest-json` spells a test's scenario as libtest prints its path. Probe: evidence-kit/SPEC.md §The evidence adapters, the parser-adapter line, and the `parse-libtest-json` paragraph.
- A command knob is an indexed argv spawned with no shell. Probe: `EVIDENCE_KIT_STATEMENT_CMD` in evidence-kit/SPEC.md §Layout and configuration.
- An arm that spawns a consumer's command takes a bare-flag `Arm::Run` spelling, even where its exit grammar is the `--emit-` collapse. Probe: gate-sdk/SPEC.md §The non-gate arm, the fence-safe set paragraph.

## What changes

### (1) The function plan {design-bearing} {user-facing: a new arm and a new command knob}

**Not yet applied.** evidence-kit/SPEC.md gains `### The test-function plan`, after §The test-scope plan:

> **`--test-function-plan [--base <ref>] [--head <rev>] [--filter libtest|regex]`** is an `Arm::Run` member dispatched to `native/src/emit/test_function_plan.rs`. It takes a bare-flag spelling because it spawns a consumer's command, which may reach the network, so it stays out of the fence-safe set (gate-sdk/SPEC.md §The non-gate arm). `--base` and `--head` are gate-sdk/SPEC.md §The since-base corpus's, and the arm declares `GATE_SDK_BASE_REF`. The head defaults to `HEAD`, and the corpus is always read in its head-commit mode, as §The test-scope plan's is, so the arm reads no working tree and its plan names the commit it was computed from.
>
> **The lister.** `EVIDENCE_KIT_TEST_FUNCTIONS_CMD` names the consumer's command. It is spawned from the repository's top with no shell. Two operands are appended: the merge base and the head commit, each a full hex object name. Its stdout is one test name per line, and the line terminator is stripped. A name is spelled exactly as the scenario the consumer's parser prints for that test (§The evidence adapters), so the verdict below compares bytes and never interprets a name. The command reads the diff itself, since what a test function is, and which hunk changed one, is its language's to answer.
>
> **The lister's output is read strictly.** Each rule it breaks is an `input` fault at exit 3 naming the line, never a plan over the rest:
>
> - A line that is empty or holds whitespace is refused, since a scenario is a whitespace-free field.
> - Output that is not UTF-8 is refused.
> - Output over 4 194 304 bytes is refused, the test shards' read cap.
>
> A name given twice is listed once. An empty output is a plan with no names.
>
> **Fail-closed.** Each of these is a `tool` fault at exit 3 with no plan:
>
> - a lister that cannot be spawned;
> - a lister that exits non-zero, since a lister that failed partway can list too few names;
> - a lister killed by a signal.
>
> An empty knob is a refusal at exit 2 naming the knob. A malformed argument vector, or a `--filter` outside the two forms, is also a refusal at exit 2.
>
> **The filter** is the arguments the consumer's runner selects the names by. The kit ships a set of forms, and the consumer selects one with `--filter`. With no `--filter`, the form is `none`.
>
> - `none`: `args` is empty, and the plan is a list of names alone.
> - `libtest`: `args` is `--exact` followed by each name. The caller passes it after the test tool's `--`.
> - `regex`: `args` is one pattern, `^(<n1>|<n2>|…)$`. Each name's regex metacharacters `\ . + * ? ( ) | [ ] { } ^ $` are backslash-escaped, so a runner whose name filter is a regular expression matches each name whole.
>
> **A plan with no names selects nothing, and the caller runs nothing at function grain.** A `libtest` or `regex` filter over no names would select every test, so its `args` is empty, and empty `names` with empty `args` is the plan's whole statement that the run is skipped.
>
> **The plan** is one object on stdout at contract `1.0.0`, with keys sorted and no insignificant whitespace:
>
> | key | value |
> |---|---|
> | `contract` | the document's version |
> | `inputs` | `base`, the merge base; `head`, the head commit; and `names`, the SHA-256 in lowercase hex of the lister's stdout bytes as read |
> | `names` | the distinct names, in byte order |
> | `filter` | `{"form":…,"args":[…]}`, the form and the arguments above |
>
> At exit 2 or 3 the arm prints the error document, as §The test-scope plan's does, since its caller is a machine.
>
> - **Why a command and not a parser in the kit.** A test function's boundary is the language's syntax, and its runner's naming is the toolchain's. Any reader of either in the kit would carry one language into a kit whose plan already leaves the toolchain to the caller (§The test-scope plan, *Why a fed document*).
> - **Why the names are the parser's spelling.** The verdict compares the two byte for byte. A name spelled any other way would need a mapping, and the kit would then own a language's naming.
> - **Why the filter is an operand and not a knob.** It is a choice of output, bound where the caller dispatches its runner, and the argument vector the caller logs records it.
> - **Honest limit.** The plan is the lister's word. A lister that misses a changed function lists too few names, and the verdict cannot see the omission. Running the package's whole suite stays the caller's floor, and the function plan is an ordering inside it, as the scoped stage is.
> - **Honest limit.** `libtest` matches a name against each test binary's tests. A name two binaries share selects both, and `parse-libtest-json` collapses them into one scenario.

### (2) The result verdict {design-bearing}

**Not yet applied.** The section continues:

> **`--test-function-verdict <plan> (<scenarios> | -)`** is an `Arm::Run` member dispatched to `native/src/emit/test_function_verdict.rs`. It reads a function plan, and the scenario lines a parser printed for the run (§The evidence adapters), from a file or from stdin. Both inputs are read under the 4 MiB cap.
>
> - A name **ran** when a scenario line's first field equals it byte for byte.
> - A name is **ignored** when its only status is `ignore`.
> - A name is **unrun** when no line names it.
>
> **What it prints.** One `unrun: <name>` line per unrun name, then one `ignored: <name>` line per ignored name, each group in byte order. Then the summary: `test-function-verdict: <n> name(s), <r> ran, <i> ignored, <u> unrun`.
>
> **Exit:**
>
> - 0 when no name is unrun;
> - 1 when one or more names are unrun;
> - 2 on a malformed argument vector;
> - 3 on an input fault: a plan that breaks the published schema's rules, at a contract major other than 1, or unreadable scenarios.
>
> Exit 1 is a verdict, so the arm takes the bare-flag `Arm::Run` spelling (gate-sdk/SPEC.md §The non-gate arm). A plan with no names is clean.
>
> - **Why presence and not status.** A failed test fails its suite's own verdict. What the suite's verdict cannot see is a listed test with no line at all: the filter missed it, the runner skipped its binary, or the lister named it in a spelling the parser does not print. The verdict owns that gap and no other.
> - **Why ignored is no failure.** A test the run reports ignored was accounted for, as the shard merge reads it (§The test shards). It is printed so a reader sees a changed test that did not execute. A caller that treats it as a failure reads the summary's count.

### (3) The knob {mechanical}

**Not yet applied.** evidence-kit/SPEC.md §Layout and configuration gains:

> - `EVIDENCE_KIT_TEST_FUNCTIONS_CMD` — the lister `--test-function-plan` spawns (§The test-function plan). It defaults empty, which makes the arm refuse. It is a **command knob**, on `EVIDENCE_KIT_STATEMENT_CMD`'s terms. The kit ships no lister, since every lister reads a language.

`templates/evidence-config.knobs` gains the knob, commented at its empty default. This repo leaves it empty. The arms are an adopter's floor, and minting a Rust lister for this tree is no part of this unit.

### (4) The published contract {mechanical}

**Not yet applied.** `docs/contracts/test-function-plan/v1/` holds:

- `schema.json`: the plan's JSON Schema, draft 2020-12. It requires `names` in strictly ascending order and holds `filter.form` to its three values. It requires `args` empty for `none` and wherever `names` is empty. `base` and `head` are 40 or 64 lowercase hex digits, and the contract is held to major `1`.
- Goldens from one fixed lister output:
  - `plan.json`, form `none`;
  - `libtest.json`;
  - `regex.json`, whose names carry a `::` and a `.` so that escaping is visible;
  - `empty.json`, no names under `libtest`, `args` empty;
  - `error.json`, the error document for a lister exiting non-zero.
- `malformed/`, plans a strict reader refuses, each breaking the one rule its name says:
  - `contract-major.json`;
  - `names-unsorted.json`;
  - `names-duplicate.json`;
  - `form-unknown.json`;
  - `args-without-names.json`.

The test-scope plan's golden rule applies. A unit test in the plan arm's module byte-compares each golden with the renderer, and holds the schema's property names and `required` sets equal to what the renderer writes. A sibling test checks each malformed file against the schema rules with the crate's schema-rules reader: each breaks exactly its named rule, and the goldens break none. The verdict arm's unit tests read the goldens as their plans.

### (5) The cases {mechanical}

**Not yet applied.** `evidence-kit/gate-tests/test-function-plan.test.sh` builds a throwaway repository with a base and a head commit. Its knob file names a `bash -c` lister that echoes its two operands to stderr and prints fixed names. It asserts:

- the lister receives the merge base and the head;
- the plan's bytes under each form;
- a duplicate name collapses to one;
- an empty knob refuses at exit 2;
- a lister exiting 1 gives exit 3 and the error document;
- a name holding a space gives exit 3, naming its line.

Over that plan, the verdict is asserted against a scenario file:

- every name present gives exit 0;
- one name absent gives exit 1 and its `unrun:` line;
- one name only `ignore` gives exit 0 and its `ignored:` line;
- a plan at contract `2.0.0` gives exit 3;
- scenarios read from `-` give the same verdict as the file.

A crate test checks the regex escaping over every metacharacter.

## The seam

The kit owns the mechanism: the plan, the filter forms, the verdict and the contract. The consumer configures the lister and selects the form. No language, runner or test-naming rule enters a kit literal beyond the two filter forms the kit ships as a selectable set (doctrine-kit/DOCTRINE.md, Policy-as-choice). This repo binds no lister.

## Producers and consumers

- **The lister's output.** Producer: the consumer's command. Consumer: the plan arm.
- **The plan.** Producer: `--test-function-plan`. Consumers:
  - the caller's runner step, which reads `filter.args` and `names`;
  - the verdict arm, which reads `names`;
  - a reader holding the plan to its branch, which reads `inputs`.

  Each key has one of those readers.
- **The scenario lines.** Producer: a parser arm, or the consumer's own parser. Consumer: the verdict arm.
- **`EVIDENCE_KIT_TEST_FUNCTIONS_CMD`.** Producer: the consumer's knob file. Consumers: the plan arm, `--emit knob-roster` and the validator.
- **Point 2, roster-holding readers.** The arm table, `FENCE_SAFE_ARMS` (the two arms stay out, spelled bare), the knob table and template, and the contract directory. Probe: `git grep -ln "merge-test-shards" -- native/src evidence-kit/SPEC.md gate-sdk/SPEC.md` lists every roster a sibling `Arm::Run` contract arm sits in.
- **Point 5, narrowing.** None. Both arms are new readers, and nothing existing changes its verdict.

## Existing sections updated

Roster probe: `git grep -n "merge-test-shards" -- gate-sdk/SPEC.md native/src`. gate-sdk/SPEC.md §The non-gate arm's verdict-document roster does not fit either arm: the plan carries no verdict, and the verdict prints no document. Neither arm is fence-safe, so `FENCE_SAFE_ARMS` keeps its members.

- `gate-sdk/SPEC.md` §The non-gate arm: the list of members forced out of the `--emit-` spelling gains `--test-function-verdict`, whose 1 is a verdict. The paragraph naming the arms that spawn a consumer's command gains `--test-function-plan`, through `EVIDENCE_KIT_TEST_FUNCTIONS_CMD` (deltas 1 and 2).
- `gate-sdk/SPEC.md` §The since-base corpus: the sentence naming the readers that take the head-commit mode gains `--test-function-plan` (delta 1).
- `native/src/runner.rs`: the usage and help lines each arm carries beside `--merge-test-shards` (deltas 1 and 2).

- `evidence-kit/SPEC.md`: the new §The test-function plan (deltas 1 and 2).
- `evidence-kit/SPEC.md` §Layout and configuration: the knob (delta 3).
- `evidence-kit/SPEC.md` §Producers and consumers: the plan and the verdict (deltas 1 and 2).
- `evidence-kit/templates/evidence-config.knobs` (delta 3).
- `docs/contracts/test-function-plan/v1/` (delta 4).
- `native/src/emit/mod.rs`, a new `native/src/emit/test_function_plan.rs`, a new `native/src/emit/test_function_verdict.rs` and the knob table (deltas 1 to 3).
- `evidence-kit/gate-tests/test-function-plan.test.sh` (delta 5).
- `.workflow/release-declarations.md`, Knob changes: `EVIDENCE_KIT_TEST_FUNCTIONS_CMD` is new. Problem: a changed test that never ran reads as covered. Probe: none decides it, since the default refuses and the arms run only when invoked (delta 3).
- `docs/evidence-kit/SPEC.md`: the generated mirror (all deltas).

## Retired spellings

- None — the change adds two arms, a knob and a contract, and renames nothing.

## Definition of Done

- [ ] **Causal completeness** — every point of canon-kit/SPEC.md §The causal-completeness check holds for each new state, event, interface and obligation.
- [ ] **Instruction surfaces: instruction only** — the arms' refusals name the knob or the rule at fault.
- [ ] **Merged with no information lost** — the read cap and the error document are cited from their owners, never restated.
- [ ] **Amendment deleted** — this file is removed on merge (`ls evidence-kit/SPEC-*.md`).
- [ ] **Removals propagated** — `## Retired spellings` holds.
- [ ] **Entry moved** — `changed-test-functions` moves to Done before the drain stage.
- [ ] **Gaps filed** — cross-component gaps discovered during the work are filed as debt tasks. A causal gap found at build time is resolved in that session, not deferred.
