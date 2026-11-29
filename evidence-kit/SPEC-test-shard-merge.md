# SPEC amendment: test-shard-merge

Pairs `test-shard-merge`. A caller that runs a Rust workspace's suite as one `cargo test --workspace` on one host wants to spread it over N hosts and still hold one verdict that every listed test ran exactly once. The scheduling stays the caller's: which host takes which shard, how a shard's tests are dispatched, and how its libtest output becomes per-test outcomes. This amendment adds the two ends the caller cannot build without a shared contract: a split that turns a caller-built test list and N into a plan, and a merge that turns the plan and N shard results into one verdict. It mints three published contracts, a plan, a shard result and a verdict, beside `docs/contracts/test-scope-plan/v1/` and reuses that contract's conventions.

**What the tree does today**, each bullet with the probe that settled it:

- No arm splits or merges a test run: `git grep -n -i shard -- native/src evidence-kit gate-sdk/SPEC.md` finds nothing.
- A published machine contract here is a `docs/contracts/<name>/v1/` directory: one JSON object per document, keys sorted and no insignificant whitespace, a `contract` semver held to its major, SHA-256 digests as 64 lowercase hex digits, a draft 2020-12 `schema.json`, goldens a unit test byte-compares, an `error.json`, and a `malformed/` set a rules test holds (`ls docs/contracts/test-scope-plan/v1/ docs/contracts/test-scope-plan/v1/malformed/`; evidence-kit/SPEC.md §The test-scope plan, *The published contract*).
- An arm whose verdict and whose unreadable input are different answers takes the bare-flag `Arm::Run` spelling, and an arm whose exits are 0, 2 and 3 alone may take `--emit-` (gate-sdk/SPEC.md §The non-gate arm, *The family follows the exit contract*). `--verify-gate-run` is the evidence-kit precedent of the first, `--emit test-scope-plan` of the second (`grep -n -e '"--verify-gate-run"' -e '"--emit-test-scope-plan"' native/src/emit/mod.rs`).
- The crate holds a JSON reader and a SHA-256 (`serde_json` in `native/Cargo.toml`, `native/src/sha256.rs`).
- A rooted path is judged by gate-sdk/SPEC.md §The path-dialect contract, which admits either dialect.

## What changes

### (1) The test list {design-bearing} {user-facing: the adopter's input relayed by the lead — a caller-built list, never parsed libtest `--list`; identity is the package, the target kind from cargo metadata plus `doc`, the target name and the test path; doctests are split and merged by target, never by test; a field separator other than a space, since a doctest name holds spaces; the list is canonical and in byte order, so a plan is a function of the unit set and N alone, each shard host building its own list and plan; every library-family kind is spelled `lib`; a fixed 4 MiB read cap}

**Not yet applied**: a new evidence-kit/SPEC.md section, §The test shards, after §The test-scope plan, opening:

> **A test shard run** spreads one suite over N shards and proves it ran whole. Two arms bound it. `--emit test-shard-plan` splits a caller-built test list into a plan, and `--merge-test-shards` judges the plan against the shards' results. Everything between them is the caller's: which host runs which shard, how a shard dispatches its tests, and how its output becomes a result document. Neither arm runs cargo or reads git.
>
> **The test list** is JSON Lines: one JSON object per line, each line ending in a newline, UTF-8, and no blank line. Each object names one **unit**, the thing the split assigns and the merge accounts for:
>
> | key | value |
> |---|---|
> | `package` | the package's name |
> | `kind` | the target's kind: `lib`, `bin`, `test`, `bench` or `example`, or `doc` for the package's doctests. Cargo metadata gives a target's kind as an array: a target with any library-family member (`lib`, `rlib`, `dylib`, `cdylib`, `staticlib`, `proc-macro`) is spelled `lib`, so one spelling is selected by `--lib`; any other target takes its one kind as cargo spells it |
> | `target` | the target's name. For `doc` it is the library target's name |
> | `test` | the test's path as libtest prints it, `module::name`. Present for every kind but `doc`, and absent for `doc` |
>
> A `doc` unit is the whole doctest target, never one doctest. A doctest's name carries its source line, which moves with any edit above it, and a doctest run is one invocation over the target, so a doctest is identified, split and merged only by its target.
>
> **The list is canonical.** Each line is its unit's **key**: the object rendered with keys sorted, no insignificant whitespace, and strings escaped minimally (`"` and `\` backslashed, U+0008, U+0009, U+000A, U+000C and U+000D as `\b`, `\t`, `\n`, `\f` and `\r`, any other character below U+0020 as `\u00xx` in lowercase hex, every other character literal). The lines are in strictly ascending byte order of their keys. A list is therefore a function of its set of units: one set has one list, and so one `inputs.list` digest.
>
> **The list is read strictly.** Each rule below it breaks is an `input` error at exit 3 naming the line (the file, for the cap), never a plan over the rest:
>
> - Each line parses as one JSON object with exactly the keys its kind takes, each a non-empty string. `kind` is one of the six.
> - Each line is byte-for-byte its key. A line that parses but is spelled otherwise is refused, since two spellings of one unit would be two digests.
> - Each line is greater than the line before it. A line that is less is out of order, and a line that is equal names a unit twice.
> - The list holds at least one line. An empty list would plan a run that proves nothing.
> - The list is at most 4 194 304 bytes (4 MiB), the cap on every input of both arms (below).
>
> **Read caps.** `--emit test-shard-plan` reads no more than 4 194 304 bytes of the list, and `--merge-test-shards` no more than that of the plan and of each result. The cap is a fixed, stated constant and no knob, since a reader that bounds untrusted input before it parses it must state the bound its writers are held to; at about 200 bytes a unit line it holds some twenty thousand units. An input over the cap, a stdin stream included, is an `input` error at exit 3 naming the file, or `-`, and the arm reads no further than one byte past the cap.
>
> - **Why JSON Lines.** A doctest's name, and a test path a macro builds, can hold a space, and a tab-separated field can only be escaped by a rule each side spells for itself. A JSON string is escaped by a rule both sides' readers already hold, and a line per unit lets a caller stream the list from its own build.
> - **Why canonical and ordered.** Each shard host may build, list and split for itself, and the plan digest then proves every host saw one list. That holds only where the list is a function of the unit set alone: a list spelled or ordered by its builder's enumeration would give each host's plan a digest of its own, and a refusal at the split turns that disagreement into a failure at the host that caused it. The caller sorts its keys with a byte-order sort.
> - **Why the library family is one kind.** Cargo's library-family kinds are the crate types one target produces, and all of them run their unit tests through one `--lib` selection. Spelled apart, a `proc-macro` or `cdylib` target's tests would have no `args` the plan could carry.
> - **Why a caller-built list and not libtest's output.** How a workspace's targets and tests are enumerated (cargo metadata for targets, a listing run per test binary) is the caller's toolchain's answer under the caller's pinning, as §The test-scope plan's fed document is. The arm reads the answer and never re-derives it.

### (2) The split and the plan {design-bearing} {user-facing: the adopter's terms relayed by the lead — a deterministic name-hash split from the list and N; the split emits the shard assignment as a plan artifact whose SHA-256 every shard carries}

**Not yet applied**: §The test shards continues:

> **`--emit test-shard-plan --shards <n> (<list> | -)`** is an `Arm::Emit` member (gate-sdk/SPEC.md §The non-gate arm), dispatched to `native/src/emit/test_shard_plan.rs`. It reads the list from the file `<list>` or from stdin for `-`. `<n>` is a decimal from 1 to 1024 with no leading zero. A missing or malformed `--shards`, a second positional and an unknown flag refuse at exit 2. The arm reads no knob and needs no repository.
>
> **The assignment is a hash of the unit's identity.** A unit's **key** is its object rendered with keys sorted and no insignificant whitespace. Its shard is the first eight bytes of the key's SHA-256, read as a big-endian unsigned integer, modulo `<n>`. A unit's shard depends on that unit and `<n>` alone, so adding a test moves no other test, and a caller can recompute any assignment without the arm.
>
> **The plan** is one object on stdout, keys sorted and no insignificant whitespace, ending in a newline, at contract `1.0.0` under gate-sdk/SPEC.md §run-gates' verdict-contract rule:
>
> | key | value |
> |---|---|
> | `contract` | the document's version |
> | `inputs` | `list`, the SHA-256 in lowercase hex of the list's bytes as read, and `shards`, `<n>` |
> | `shards` | exactly `<n>` objects in `id` order, each `{"id":<i>,"targets":[…]}` for `<i>` from 0. A shard no unit hashes to has an empty `targets` |
> | `units` | the number of units in the list |
>
> Each target object groups one shard's units of one target, ordered by `package`, `kind` and `target`:
>
> - `package`, `kind` and `target`, the list's values.
> - `args`, the arguments the test tool selects the target by: `["-p","<package>","--lib"]` for `lib`, `["-p","<package>","--doc"]` for `doc`, and `["-p","<package>","--<kind>","<target>"]` for the other kinds.
> - `tests`, the target's tests in that shard in byte order, for every kind but `doc`. A `doc` target carries no `tests` key, and appears in exactly one shard.
>
> **The plan is a function of the unit set and `<n>` alone.** Every key of it derives from the canonical list's bytes and `<n>`, so two hosts that build the same units and pass the same `<n>` print the same plan and compute the same digest.
>
> **The plan digest** is the SHA-256 in lowercase hex of the plan's bytes as the arm printed them, the final newline included. A caller stores the plan unchanged and hands each shard both the plan and its digest.
>
> The exits are the `Arm::Emit` family's: 0, a plan; 2, a refusal of the argument vector; 3, an `input` fault, a list that cannot be read or breaks a rule of §The test list above. At exit 2 or 3 the arm prints the error document, as §The test-scope plan's does.
>
> - **Why a hash and not a balanced partition.** A partition balanced by count or by recorded runtime moves units between shards whenever the list changes, so a shard's history means nothing from one run to the next. A hash moves only the units added or removed.
> - **Honest limit.** The split balances by expectation over unit count, never by runtime. A shard holding a slow test runs long, and a `doc` target is indivisible. The caller picks `<n>`.
> - **Why the plan carries `args`.** The caller dispatches in the test tool's own spelling and parses nothing out of a name, as §The test-scope plan's units do. How it passes `tests` (one `--exact` filter per test, or a target run filtered afterwards) is its scheduling.

### (3) The shard result {design-bearing} {user-facing: the adopter's terms relayed by the lead — a versioned shard-result format with malformed fixtures, carrying the head sha, the plan digest, the shard id, the host as a name grammar, the absolute log path, one entry per test with pass, fail or ignore, a target-level outcome (crash, build-fail, timeout) for a binary that printed no per-test lines, and per-shard passed, failed and ignored counts}

**Not yet applied**: §The test shards continues:

> **The shard result** is the document a caller writes for one shard's run, one JSON object at contract `1.0.0`. The kit publishes its shape and never writes one. Its keys:
>
> | key | value |
> |---|---|
> | `contract` | the document's version |
> | `plan` | the plan digest of the plan the shard ran |
> | `head` | the commit the shard's checkout held, a full hex object name of 40 or 64 lowercase digits |
> | `shard` | the shard's `id` in that plan |
> | `host` | the host that ran it, a name: dot-separated labels of lowercase ASCII letters, digits and inner hyphens, each 1 to 63 bytes, 253 bytes at most in all |
> | `log` | the shard's captured log, a rooted path in either dialect (gate-sdk/SPEC.md §The path-dialect contract) |
> | `counts` | `passed`, `failed` and `ignored`, non-negative integers |
> | `results` | the shard's entries, in any order |
>
> An entry is one of two shapes:
>
> - A **test entry**, `package`, `kind`, `target` and `test`, as the list names a unit, and `outcome`: `pass`, `fail` or `ignore`. Its kind is never `doc`.
> - A **target entry**, `package`, `kind` and `target` with no `test`, and `outcome`. For a `doc` target it is the unit's result: `pass`, `fail`, `crash`, `build-fail` or `timeout`. For any other kind it is `crash`, `build-fail` or `timeout`, the outcome of a test binary that did not finish printing its tests. It accounts for every test of that target in the shard that no test entry names.
>
> `counts` tallies the entries that are unit results: each test entry under its outcome, and each `doc` target entry under `passed` for `pass` and `failed` for any other outcome. A target entry of another kind is no unit result and is not counted.
>
> - **Why the result carries its own counts.** The merge recomputes them from the entries. A tally that disagrees with them says entries were lost between the shard's run and its document, which no entry can say by itself.
> - **Why the host is a name and not free text.** It is compared and printed by the merge, and a free-text host carries whatever its producer's environment held, a path or an account among them.
> - **Why `ignore` is its own outcome.** A test the caller listed and the run reported `ignored`, when run without `--include-ignored`, is accounted for and not failed, so it is `ignore`, counts under `ignored`, and does not fail its shard. A caller that treats an ignored test as a failure reads the verdict's `counts.ignored`, and the merge takes no knob for it.
> - **Honest limit.** The merge judges the entries as written. Reading libtest's output into them, a crash among them, is the caller's, and a caller that writes `pass` for a test that never ran is believed.

### (4) The merge {design-bearing} {user-facing: the adopter's terms relayed by the lead — one verdict proving each listed test ran exactly once; it fails naming each missing, duplicated or failed shard; a plan test no shard reports merges as missing, a failure; the merge refuses shards cut from different plans; an ignored test passes and counts under ignored, the caller failing on ignored itself; a fixed 4 MiB read cap on the plan and each result}

**Not yet applied**: §The test shards continues:

> **`--merge-test-shards <plan> <result>...`** judges one plan and its shards' results, dispatched to `native/src/emit/merge_test_shards.rs`. It reads the plan's bytes and at least one result file. It needs no repository and reads no knob.
>
> **It reads before it refuses, and refuses before it judges.** The plan and every result are read first, each strictly as below, so a file that cannot be read is exit 3 whatever else is wrong with the set. The set is refused next, at exit 2: a result whose `plan` is not the SHA-256 of the plan's bytes, results that do not share one `head`, and a result whose `shard` the plan has no shard for. A set mixing plans or commits has no single run to judge.
>
> **It reads as the verdict-contract rule has a reader read.** A contract major other than 1 is an input fault, and a field the contract does not name is ignored (gate-sdk/SPEC.md §run-gates). **It reads strictly** within what the contract names. A plan or a result over the read cap (§Read caps, 4 MiB each), that cannot be read, or breaks its contract's schema or a rule stated above, is an `input` error at exit 3 naming the file and the rule. So is a plan whose assignment is not the split's hash of its own units, or whose `units` is not their count: the merge recomputes the assignment rather than trusting it.
>
> **Each plan shard is judged once:**
>
> - `missing`, where no result names it. Every unit it holds merges as `missing`.
> - `duplicated`, where two or more results name it. Every unit it holds merges as `duplicated`, since each ran more than once.
> - Otherwise its one result is judged, and the shard is `pass` or `fail`.
>
> **Each unit of a judged shard takes one outcome.** A test entry or a `doc` target entry naming it gives its own outcome. A target entry of another kind gives its outcome to each of the target's tests that no test entry names. A unit no entry accounts for is `missing`, and a unit two entries name is `duplicated`.
>
> **A judged shard fails** where a unit it holds has any outcome but `pass` and `ignore`, so an `ignore` entry passes its shard and a verdict whose only non-`pass` outcomes are `ignore` is `pass`, where an entry names a unit the plan does not assign to that shard (`unassigned`), or where its `counts` disagree with the tally of its entries (`count-mismatch`).
>
> **The verdict** is `pass` where every plan shard is `pass`, and `fail` otherwise. The arm prints one object on stdout, keys sorted and no insignificant whitespace, at contract `1.0.0`, on exit 0 or 1:
>
> | key | value |
> |---|---|
> | `contract` | the document's version |
> | `verdict` | `pass` on exit 0, `fail` on exit 1 |
> | `plan` | the plan digest |
> | `head` | the results' shared `head` |
> | `counts` | `passed`, `ignored` and `failed` over every plan unit, and `units`, the plan's count. `failed` counts every outcome but `pass` and `ignore`, so the three sum to `units` |
> | `shards` | one object per plan shard in `id` order: `id`, `status` (`pass`, `fail`, `missing` or `duplicated`), and for a judged shard its `host` and `log`, copied from its result |
> | `failures` | one object per unit that did not pass or ignore, ordered by its key: the unit's `package`, `kind`, `target` and, where it has one, `test`, its `shard`, and `outcome` (`fail`, `crash`, `build-fail`, `timeout`, `missing` or `duplicated`). Then one per `unassigned` entry, with the shard that wrote it |
> | `findings` | one string per shard that is not `pass`, naming it and its cause, in `id` order |
>
> The document's keys, their types, the value sets and the orders are the contract. A finding's text is not, as §verify-gate-run's are not.
>
> **It is an `Arm::Run`**, because a failed run (exit 1) and an unreadable result (exit 3) are different answers, which the `--emit-` mapping would merge (gate-sdk/SPEC.md §The non-gate arm). Exit 0 means the verdict is `pass`. Exit 1 means it is `fail`. Exit 2 means a refusal: the argument vector (no plan, or no result), or a set refused above. Exit 3 means a plan or a result could not be read or judged. At exit 2 or 3 the arm prints the error document.
>
> - **Why an ignored unit passes.** The merge proves each listed unit was accounted for exactly once, and an ignored test was. Whether an ignored test is acceptable is the caller's policy over `counts.ignored`, which the verdict carries, so the merge needs no knob for it.
> - **Why a missing unit fails.** A unit no shard reports is a unit nobody saw pass. A merge that read it as skipped would let a lost log or a dropped binary turn a red run green.
> - **Honest limit.** The merge proves the list ran, never the workspace. A test the caller's list leaves out is never planned, and the merge cannot see it unless a shard reports it, as `unassigned`.

### (5) The published contracts {design-bearing} {user-facing: the adopter's terms relayed by the lead — a versioned file format with malformed fixtures, so each side parses strictly}

**Not yet applied**: §The test shards closes:

> **The published contracts** sit beside `docs/contracts/test-scope-plan/v1/` and follow its conventions, each served at its `/contracts/<name>/v1/`:
>
> - `docs/contracts/test-shard-plan/v1/`: `schema.json` for the plan; `list.jsonl`, a fixed list in canonical key order holding units of a `lib`, a `test` and a `doc` target over two packages; `plan.json`, its plan at three shards, one of them empty; `error.json`, the error document for an unreadable list, at exit 3; and `malformed/`, each plan breaking the one rule its name says: `contract-major.json`, `shard-count.json` (a `shards` length other than `inputs.shards`), `doc-with-tests.json`, `misassigned.json` (a unit in a shard its hash does not name), and `list-digest.json`.
> - `docs/contracts/test-shard-result/v1/`: `schema.json`; `result.json`, a result for `plan.json`'s shard 0 holding test entries of every outcome, a `doc` target entry and a `crash` target entry; and `malformed/`: `contract-major.json`, `host-free-text.json`, `log-relative.json`, `doc-test-entry.json` (a test entry of kind `doc`), `target-pass.json` (a `pass` target entry of a kind other than `doc`), and `plan-digest.json`.
> - `docs/contracts/test-shard-verdict/v1/`: `schema.json`; `pass.json`, the verdict over results for each of `plan.json`'s shards, one test ignored; `fail.json`, a verdict with a missing shard, a duplicated shard, and a shard failing by a `fail` entry, an `unassigned` entry and a count mismatch; and `error.json`, a result from another plan, at exit 2.
>
> `list.jsonl` is the one file outside the one-object-per-document convention, since the list is the split's input and is JSON Lines; the verdict contract's `.sarif` goldens are the other non-`.json` precedent.
>
> A unit test in each arm's module byte-compares each golden it renders against the renderer, and holds each schema's property names and `required` sets equal to the fields its writer writes, the result's schema to the merge's reader. A sibling test reads the rules each schema states, and the ones it cannot state (the hash assignment, the `counts` tally), and checks the goldens and every malformed document against them: each malformed file breaks exactly its named rule, and the goldens break none. These are fixtures a test holds, never a regenerated projection. A byte change to a golden is judged against the verdict-contract rule and lands with its version.
>
> - **Why the result's contract is published though the kit never writes one.** The caller writes it and the merge reads it, so it is the one document whose writer the kit cannot test. Its malformed set is what the caller's writer is tested against.

### (6) Registration and the arms' own tests {mechanical}

**Not yet applied**:

- The arm-table rows `--emit-test-shard-plan` and `--merge-test-shards` in `native/src/emit/mod.rs`, neither declaring a knob, each with a `spec:` binding to evidence-kit/SPEC.md §The test shards. The unit's key and its hash live in `test_shard_plan.rs`, and `merge_test_shards.rs` reads them from there.
- gate-sdk/SPEC.md §The non-gate arm's roster of arms that print their document where they judged gains `--merge-test-shards` and `--emit test-shard-plan`, and its closing clause *the one `Arm::Emit` among them* reads *the two*: the roster lists an arm minted for a machine caller that prints its document by default, `--emit test-scope-plan` among them, and the split is the second such `Arm::Emit` (evidence-kit/SPEC.md §The test shards).
- The same section's list of members forced out of the `--emit-` spelling, each by the distinction it carries, gains `--merge-test-shards`: 1 a verdict of `fail`, 2 a refusal, 3 an input it could not read or judge, so the collapse would report a failed run as an unreadable file.
- The usage block and the per-arm paragraph in `native/src/runner.rs`, which list the `Arm::Run` arms by hand, gain `--merge-test-shards <plan> <result>...` beside `--verify-gate-run`'s lines.
- evidence-kit/README.md's tools sentence gains `--emit test-shard-plan` and `--merge-test-shards`: a caller-built test list split into N shards by a hash of each test's name, and the shards' results merged into one verdict that every listed test ran once.
- Each module's `#[cfg(test)]` block holds:
  - the argument grammar at 2, each list rule and each plan and result rule at 3, with the error document;
  - the list's canonical form and order: a line spelled other than its key, a line out of order and a duplicate each refused at 3 naming the line, and the same units in two orders, which give one plan byte-for-byte in the sorted order and a refusal in the other;
  - the read cap on the list (a file and stdin), the plan and a result, an input one byte over it refused at 3 and one at it read;
  - the kind mapping: `args` for a `lib` unit selecting `--lib`;
  - the assignment's independence from the other units;
  - the merge's refusals at 2, a refusal after an unreadable file at 3, and each shard status and unit outcome of §The test shards, an `ignore` entry among them passing its shard and counting under `ignored`;
  - the goldens and the rules tests of delta 5.

## Producers and consumers

- **The test list.**
  - Producer: the caller's list step, from its own target enumeration and test listing at the head checkout.
  - Deployed: the orchestrator adopter's test step *(inferred: its configuration is out of tree and was relayed by the lead)*.
  - Consumer: `--emit test-shard-plan` (deltas 1 and 2), and its `inputs.list` digest.
- **The plan.**
  - Producer: the split arm.
  - Consumers: the caller's scheduler, which hands shard `<i>` its targets' `args` and `tests`; each shard's result writer, which carries the plan digest; and `--merge-test-shards`, which re-derives its assignment and judges against it (delta 4). In tree, the arm's unit tests read every key.
- **`inputs.list` and `inputs.shards`.** Producer: the split arm. Consumer: the caller, holding the plan to the list it fed, and the merge, which recomputes the assignment at `inputs.shards`.
- **The plan digest.** Producer: the caller, hashing the stored plan bytes, as the merge does. Consumers: each shard result's `plan`, and the merge's refusal and its verdict's `plan`.
- **The shard result.**
  - Producer: the caller's shard runner, one per shard, from its libtest output.
  - Consumer: the merge. Every field has a reader: `plan`, `head` and `shard` the refusals; `results` the unit outcomes; `counts` the `count-mismatch` check; `host` and `log` the verdict's `shards`, where the caller reads them to find a failed shard's log.
- **The verdict.** Producer: the merge. Consumer: the caller's run step, which reads the exit status and `verdict`, then `failures` and `shards` for its report. In tree, the module's unit tests read every key.
- **The error documents.** Producer: either arm at exit 2 or 3. Consumer: the caller, which reads the status and then `error`. A refused merge never passes, so a fault cannot turn a run green.
- **The published contracts.** Producer: the commit that changes a renderer or a reader, landing the goldens with it. Consumers: the modules' golden and rules tests (delta 5), and outside callers through the site, who test a strict reader against each `malformed/` and a writer against the result's.
- **Point 2, roster-holding readers.** Both arms land in the arm table, whose unit test resolves each row to a file with a test module, and in the binary's no-subcommand roster and the `no_such_arm` family, both derived from the table. Both land in gate-sdk/SPEC.md §The non-gate arm's roster of arms printing their document where they judged, and the merge in that section's list of members forced out of `--emit-` and in `native/src/runner.rs`'s hand-written usage text. Both land in evidence-kit/README.md's tools sentence and evidence-kit/SPEC.md §Producers and consumers. `FENCE_SAFE_ARMS` lists neither and is unchanged, as it lists neither existing evidence-kit document arm. Roster probe: `git grep -n -e 'test-scope-plan' -e 'verify-gate-run' -- ':!docs/posts' ':!docs/contracts' ':!.workflow'` over the tracked tree, which names every surface that lists an evidence-kit arm.
- **Point 5, narrowing.** None. The change adds two arms and narrows no reader.
- **Point 6, every member.** None. Neither arm obliges a corpus.

## Existing sections updated

Roster probe: `git grep -n -e 'test-scope-plan' -e 'verify-gate-run' -- ':!docs/posts' ':!docs/contracts' ':!.workflow'` over the tracked tree, the `verify-gate-run` spelling taken without its closing quote since the roster surfaces in gate-sdk/SPEC.md and `native/src/runner.rs` carry it unquoted.

- evidence-kit/SPEC.md §The test shards, new (deltas 1, 2, 3, 4 and 5).
- evidence-kit/SPEC.md §Producers and consumers: the list, the plan and its digest, the shard result, the verdict, the error documents and the contracts (delta 6).
- evidence-kit/README.md, the tools sentence (delta 6).
- gate-sdk/SPEC.md §The non-gate arm, the roster of arms printing their document where they judged and the list of members forced out of `--emit-` (delta 6).
- `native/src/runner.rs`, the hand-written usage block and per-arm paragraph (delta 6).
- `native/src/emit/test_shard_plan.rs` and `native/src/emit/merge_test_shards.rs`, new, and their arm-table rows in `native/src/emit/mod.rs` (deltas 2, 4 and 6).
- `docs/contracts/test-shard-plan/v1/`, `docs/contracts/test-shard-result/v1/` and `docs/contracts/test-shard-verdict/v1/`, new (delta 5).
- `docs/gate-sdk/SPEC.md`, `docs/evidence-kit/SPEC.md` and `docs/evidence-kit/README.md`, the generated mirrors (all deltas).

## Retired spellings

- None — the change adds two arms and three contracts, and retires no name.

## Definition of Done

- [ ] **Causal completeness** — every point of canon-kit/SPEC.md §The causal-completeness check holds for each new state, event, interface and obligation.
- [ ] **Instruction surfaces: instruction only** — the README line carries the arms' shape, never their grounds.
- [ ] **Merged with no information lost** — each addition re-phrases the canonical-spec text it refines rather than appending to it; the merged spec reads as one document a reader who never saw the amendment can use alone.
- [ ] **Amendment deleted** — this file removed on merge; none remain for the component (`ls evidence-kit/SPEC-*.md`).
- [ ] **Removals propagated** — `## Retired spellings` holds.
- [ ] **Deployed and run** — one live run on this repo: a list of `native`'s library tests and its doctest target, built from `cargo test --manifest-path native/Cargo.toml --lib -- --list --format terse`, split with `bash gate-sdk/bin/run-gates.sh --emit test-shard-plan --shards 2`, each shard run with its `args` and its tests as `--exact` filters, and a result document written per shard. `--merge-test-shards` over the plan and both results exits 0; over the plan and one result it exits 1 and names the other shard `missing`.
- [ ] **Entry moved** — `test-shard-merge` moves to Done before the drain stage, in the commit that lands the merge.
- [ ] **Gaps filed** — cross-component gaps discovered during the work filed as debt tasks (a build-time causal gap is resolved that session, not deferred).
