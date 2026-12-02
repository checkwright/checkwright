# SPEC amendment: runner-member-ordering

Pairs `runner-member-ordering`. `gates.list` declares no order or exclusion between members, and `GATE_SDK_JOBS` caps the whole pool. So a consumer that wraps heavy steps as members cannot make one run only after another passes, nor keep two apart. This amendment adds two optional `# graph:` manifest fields. `after=<member>[,<member>]` starts a member only once every named prerequisite in the run has passed, and skips it, reported as skipped, where one did not. `exclusive=<group>` keeps members sharing a group from running at once. A manifest declaring neither runs as today, so the fields are opt-in per member. Output stays in registry order, the run's verdict and exit are unchanged, and a skipped member is counted on a line of its own after the summary and in the run document.

**What the tree does today**, each bullet with the probe that settled it:

- The manifest grammar is `couples=`, `dir=`, `valve=`, `tier=`, `mode=` and `trigger=`, and no field orders or excludes members (gate-sdk/SPEC.md §The `# graph:` manifest; `grep -n '"couples" | "dir"' native/src/gates/graph.rs`).
- Members run on a worker pool of `GATE_SDK_JOBS` workers, and each member's output is flushed in registry order (gate-sdk/SPEC.md §run-gates, *The concurrency contract*).
- The summary is `All N gates passed.` or `<k> of <N> gates FAILED: <names>` (`grep -n 'gates FAILED' native/src/runner.rs`).
- A run-document member's `kind` is `pass`, `notApplicable`, `fail` or `error`, and adding a value is a minor version of the document (gate-sdk/SPEC.md §run-gates, *The value sets are the contract's*).
- The `--git-hook` arm runs its members serially, in registry order, to the first failure (gate-sdk/SPEC.md §git-hook).

## What changes

### (1) The two fields {design-bearing} {user-facing: the entry's adopter ask as the lead filed it, 2026-12-01 — a per-member after: dependency whose member is skipped and reported skipped while the prerequisite is red, and an exclusive group, both on the member's descriptor}

**Not yet applied** — gate-sdk/SPEC.md's manifest grammar gains `[after=<members>] [exclusive=<group>]`, with two bullets:

> - `after=` — comma-separated member names, each registered **above** this member in `gates.list`. In a `--run`, the member starts only once each named prerequisite **in the run's gate set** has finished. It is **skipped** where any of them failed, errored or was skipped. A prerequisite outside the gate set, because a selection left it out or the registry omits it, imposes nothing. A name registered nowhere, or registered at or below the member, refuses the run at exit 2 before any member runs, naming both members.
> - `exclusive=` — one group token, `[A-Za-z0-9._-]+`. Two members carrying the same group never run at the same time. The pool starts another ready member instead, and the group is free again when its member finishes.

§run-gates' concurrency contract gains a property:

> - **Declared order is a start condition, never an output order.** A member waits for its `after=` prerequisites and its `exclusive=` group, and the output still flushes in registry order. Requiring a prerequisite to sit above its member keeps the declarations acyclic, and a serial run (`GATE_SDK_JOBS=1`) meets every `after=` without reordering. **A skipped member** prints `  SKIP: <name> (after <prerequisite>)`, naming the first prerequisite that did not pass. It writes no timing row and adds nothing to the verdict, which its prerequisite already composed. The summary line is unchanged. Wherever a member was skipped, a line `<k> skipped: <names>` follows the `FAILED:` line on its own, a lead decision, so a reader of the `FAILED:` line never meets a skipped name.
>
> **Why skip rather than fail.** A member that never ran has not judged the tree. Counting it as a failure would report one red twice, and the prerequisite's own red is the finding.

The run document's `kind` set gains `skipped`. A skipped member carries `after`, the prerequisite it names, and no `exit`. In the SARIF log it is a `notApplicable` result at level `none` whose message is the `SKIP` line's parenthetical, since SARIF has no kind for a rule that was not evaluated and the log's kinds stay unchanged. The `--git-hook` arm reads neither field: it runs serially in registry order and stops at the first failure, so a member below a red prerequisite never starts there. `parse-gates-log` reads the `  SKIP: ` prefix and gives the member a distinct `skipped` status, never green, so the run's red comes from the failed prerequisite and a reader of the log never counts a skipped member as a pass (a lead decision); the verdict-line paragraph's reserved-prefix readers are re-checked against it.

### (2) The document's version {mechanical}

**Not yet applied** — the run document's `contract` takes a minor version for the `skipped` kind and the `after` key. If `require-applicable-knob`'s change (merged into gate-sdk/SPEC.md §run-gates at `1.1.0`) lands in the same release, both additions share that one minor version, `1.1.0`. `fail.json` gains a member skipped after its failing one.

### (3) The cases {design-bearing}

**Not yet applied** — `gate-tests/` gains `run-ordering.test.sh` on a fixture registry:

- `b` declares `after=a`, and `a` fails. `b` prints `SKIP`, the line after the `FAILED:` line counts it and the `FAILED:` line names `a` alone, and `--json` gives it kind `skipped` with `after` `a`. With `a` passing, `b` runs after `a`'s end, which each member's start and end stamps show.
- Two members declaring `exclusive=heavy`, under `GATE_SDK_JOBS=4`, never overlap in their stamps.
- `--only b` runs `b` with `a` left out of the gate set.
- `after=` naming a member below, or none, refuses at exit 2 with no member run.

`check-graph`'s manifest parser admits the two keys and holds their token grammar, with a good and a bad fixture for each.

## Producers and consumers

- **`after=` and `exclusive=`.** Producer: a member's manifest (delta 1). Consumers: the `--run` arm's pool and its pre-run check, and `check-graph`'s grammar.
- **The skipped member.** Producer: the runner (delta 1). Consumers: the transcript and summary, `parse-gates-log`, the run document (delta 2) and the SARIF log.
- **Point 2, roster-holding readers.** The readers of the manifest grammar, the verdict-line prefixes and the document's `kind` set (all deltas). Roster probe: `git grep -n -e '"couples" | "dir"' -e '"  PASS: "' -e 'notApplicable' -- native/src gate-sdk/SPEC.md docs/contracts/run`.
- **Point 5, narrowing.** None: a manifest without either field runs as today.
- **Point 6, every member.** The fields cover every `--run` member whatever its substrate, under a bare run, `--only` and `--for`. The hook arm is left out, on delta 1's grounds. `--verify-gate-run` reads a Statement's verdicts and none of a run's members.

## Existing sections updated

Roster probe: as point 2, over the tracked tree.

- `gate-sdk/SPEC.md` §The `# graph:` manifest — the two fields (delta 1).
- `gate-sdk/SPEC.md` §run-gates — the concurrency property, the `SKIP` line, the summary, the `kind` set (delta 1) and the version (delta 2).
- `native/src/runner.rs` — the pool's start conditions, the pre-run check, the line, the summary and the document (deltas 1 and 2).
- `native/src/registry.rs` — the two fields' read (delta 1).
- `native/src/gates/graph.rs` and its fixtures — the grammar (delta 3).
- `native/src/sarif.rs` — the skipped result (delta 1).
- `native/src/emit/parse_gates_log.rs` — the prefix (delta 1), with the readers of its output the three-readers paragraph names (`gate-sdk/SPEC.md` §run-gates, including the overhead meter at `drift-kit/SPEC.md`) and `evidence-kit/SPEC.md`'s "one scenario per registered gate" line, re-checked against a skipped member's status.
- `native/src/emit/upgrade_smoke.rs`'s `red_set` and `gate-sdk/SPEC.md` §upgrade-smoke's two summary literals — unchanged: the skipped list sits on its own line, so the whitespace split after `FAILED: ` reads the failed names alone. <!-- update-target-exempt: the skipped list is a separate line, the summary literals unchanged -->
- `gate-sdk/SPEC.md` §run-gates' goldens paragraph ("`fail.json` an `only` run with a `fail` member and an `error` member"), edited by `require-applicable-knob`'s amendment too, so the two merge (delta 2).
- `docs/contracts/run/v1/` — the version and `fail.json`'s skipped member (delta 2).
- `gate-sdk/gate-tests/run-ordering.test.sh` — the cases (delta 3).
- `docs/gate-sdk/SPEC.md` — the generated mirror (deltas 1 and 2).

## Retired spellings

- None — the fields, the line and the kind are additions.

## Definition of Done

- [ ] **Causal completeness** — every point of canon-kit/SPEC.md §The causal-completeness check holds for each new state, event, interface and obligation.
- [ ] **Instruction surfaces: instruction only** — the `SKIP` line names its prerequisite, never the grounds.
- [ ] **Merged with no information lost** — each addition re-phrases the canonical-spec text it refines rather than appending to it.
- [ ] **Amendment deleted** — this file removed on merge (`ls gate-sdk/SPEC-*.md`).
- [ ] **Removals propagated** — `## Retired spellings` holds.
- [ ] **Deployed and run** — the build-end push's legs run `run-ordering.test.sh` green on every joined host.
- [ ] **Entry moved** — `runner-member-ordering` moves to Done before the drain stage.
- [ ] **Gaps filed** — cross-component gaps discovered during the work filed as debt tasks (a build-time causal gap is resolved that session, not deferred).
