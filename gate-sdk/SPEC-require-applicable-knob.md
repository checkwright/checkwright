# SPEC amendment: require-applicable-knob

Pairs `require-applicable-knob`. A member a caller names in `--only` can report `not applicable` and read as green, so the caller may treat a gate that judged nothing as a pass. This amendment ships the requirement as an opt-in: the knob `GATE_SDK_REQUIRE_APPLICABLE` (`off` by default, or `on`) and a leading option, `--require-applicable`, which turns it on for one run. Under it, a member named in `--only` whose result is `notApplicable` becomes an `error` member and the run's verdict `error`. Declared omissions are untouched. The requirement reaches `--only` runs alone. The run document takes a minor version.

**What the tree does today**, each bullet with the probe that settled it:

- A green member whose clean line's parenthetical opens `not applicable: ` is a `notApplicable` result in the SARIF log and a `notApplicable` member in the run document, which is green (gate-sdk/SPEC.md §run-gates, the SARIF result kinds and the `members` paragraph).
- The run's verdict is `pass`, `fail` or `error`, and it exits 0, 1 or 3. The run's own refusals are 2 (gate-sdk/SPEC.md §run-gates, its opening paragraph).
- `error` members carry `error`, `refused` or `tool`. The value sets are the contract's, and adding a value is a minor version of the document, `1.0.0` today (gate-sdk/SPEC.md §run-gates, *The value sets are the contract's* and *The goldens*; `grep -n 'const CONTRACT' native/src/runner.rs`).
- A stored verdict is keyed by `treeId`, `tool.version` and `gateSet` alone, and is written only for a `registry` run (gate-sdk/SPEC.md §run-gates, `GATE_SDK_VERDICT_STORE`).
- `--json` and `--gates-dir <dir>` are the arm's leading options (`grep -n 'usage: --run' native/src/runner.rs`; `gate-sdk/gate-tests/binary-only-recipe.test.sh` asserts the usage line).

## What changes

### (1) The requirement {design-bearing} {user-facing: the entry's adopter ask as the lead filed it, 2026-12-01 — opt-in, a named --only member reporting notApplicable becomes kind error and the run verdict error; spec settles the registry-run reach}

**Not yet applied** — gate-sdk/SPEC.md §Layout and configuration gains a knob bullet:

> - `GATE_SDK_REQUIRE_APPLICABLE` (default `off`): `on` makes a `--only` member that reports not applicable an error (§run-gates). Any other value refuses the run at exit 2, naming the knob.

§run-gates gains a paragraph after the `--json` value-set paragraph:

> **A caller naming a member can require it to apply.** Under `GATE_SDK_REQUIRE_APPLICABLE=on`, or the leading option `--require-applicable`, a `--only` run treats a member whose result would be `notApplicable` as an `error` member. In the run document it carries `kind` `error`, `error` `notApplicable` and its `exit`, 0. Its verdict line is `  FAIL: <name> (not applicable, required)`, and its SARIF result is a `fail` at its registry line whose message is its clean line. The run's verdict composes as for any `error` member: `error` and exit 3, or `fail` where another member failed. The option leads any selector, beside `--json` and `--gates-dir` in any order. Under `--for` or a bare run, the option and the knob change nothing, and the option is no refusal there.
>
> - **Why `--only` alone.** A caller who names a member is asking for its judgment, and a `not applicable` there answers a different question. A bare run's `notApplicable` members are registered members with nothing yet to judge, which `# armed-by:` and `doctor` report, and a stored verdict's key does not carry the knob, so a stored `pass` would mean two things. A `--for` selection is computed from paths, so a member there that does not apply is answering the path.
> - **Why exit 3 and not 2.** The run's 2 is its own refusal of the request, decided before any member runs, with no member document. Here the member ran and the run composed a verdict, and an `error` verdict exits 3 under the contract.
> - **Declared omissions are untouched:** an omission is not a member of a `--only` run.

§run-gates' account of the verdict-line tails (the sentence listing `(exit N)` and `(unresolved)`) gains `(not applicable, required)`; `parse-gates-log` keys on the `  PASS: ` and `  FAIL: ` prefixes alone and never reads the parenthetical, so its code is unchanged. The `--run` usage line, which `gate-tests/binary-only-recipe.test.sh` asserts, and the front end's help name the option.

### (2) The document's version {mechanical}

**Not yet applied** — the run document's `contract` becomes `1.1.0`, a minor version, since it adds a value to `error`'s set. Every golden's `contract` field moves with it. A fifth golden, `required.json`, is an `only` run under the requirement, holding a `pass` member and a required `notApplicable` one at verdict `error`. If `runner-member-ordering`'s amendment (gate-sdk/SPEC-runner-member-ordering.md) lands in the same release, both additions share the one minor version. The SARIF log keeps its contract, since it writes the member as a `fail`, a kind it already writes.

### (3) The cases {design-bearing}

**Not yet applied** — `gate-tests/run-json.test.sh` gains three cases on its fixture registry, extended with a member printing a `not applicable` clean line:

- `--run --json --require-applicable --only <that member>` exits 3 with verdict `error`, kind `error` and error `notApplicable`.
- The same run without the option exits 0 with kind `notApplicable`.
- `GATE_SDK_REQUIRE_APPLICABLE=on --run --json --for <a path triggering it>` exits 0.

A runner unit case holds the knob's refusal of an unknown value, and the golden test byte-compares `required.json`.

## Producers and consumers

- **The knob and the option.** Producer: the consumer's knob file, the environment or the command line (delta 1). Consumer: the `--run` arm's composition of a `--only` run.
- **The `notApplicable` error value.** Producer: the runner (delta 1). Consumers: run-document readers, who branch on `error`'s value set, and the goldens (delta 2).
- **Point 2, roster-holding readers.** The readers of the document's value sets and version, and the verdict-line tail grammar (all deltas). Roster probe: `git grep -n -e 'const CONTRACT' -e '"1.0.0"' -e 'unresolved)' -- native/src/runner.rs native/src/emit/parse_gates_log.rs docs/contracts/run`.
- **Point 5, narrowing.** None by default. Under the requirement a `--only` run that passed may now error, which is the caller's choice.
- **Point 6, every member.** The requirement covers each `--only` member, whatever its substrate. A member resolving nowhere is already an error.

## Existing sections updated

Roster probe: as point 2, over the tracked tree.

- `gate-sdk/SPEC.md` §Layout and configuration — the knob bullet (delta 1).
- `gate-sdk/SPEC.md` §run-gates — the requirement paragraph, the `error` value set, the option (delta 1), the version and the goldens (delta 2).
- `native/src/runner.rs` — the option, the composition, the version and the unit case (deltas 1, 2 and 3).
- `native/src/knobs/gate_sdk.rs` — the knob's file row, not an `env_only` entry, so a consumer binds it in a knob file (delta 1); `native/src/runner.rs`'s `--run` usage help gains a line naming the knob and the option, as the help documents the other run-level knobs (delta 1), a lead decision.
- `gate-sdk/SPEC.md` §run-gates' tail sentence, its `error` kind definition ("exited with any other non-zero status", which the exit-0 `notApplicable` member joins), its `contract` row and its goldens paragraph, where `runner-member-ordering`'s amendment edits the same paragraph and the two merge (deltas 1 and 2); the comment at `native/src/proc.rs` reading "no fourth tail shape" (delta 1).
- `gate-sdk/gate-tests/binary-only-recipe.test.sh` — the asserted usage line (delta 1).
- `docs/contracts/run/v1/` — the goldens' version and `required.json` (delta 2).
- `gate-sdk/gate-tests/run-json.test.sh` — the cases (delta 3).
- `docs/gate-sdk/SPEC.md` — the generated mirror (deltas 1 and 2).

## Retired spellings

- None — the version moves as the contract's rule names, and no name, value or option is removed.

## Definition of Done

- [ ] **Causal completeness** — every point of canon-kit/SPEC.md §The causal-completeness check holds for each new state, event, interface and obligation.
- [ ] **Instruction surfaces: instruction only** — the verdict line names the state, never the grounds.
- [ ] **Merged with no information lost** — each addition re-phrases the canonical-spec text it refines rather than appending to it.
- [ ] **Amendment deleted** — this file removed on merge (`ls gate-sdk/SPEC-*.md`).
- [ ] **Removals propagated** — `## Retired spellings` holds.
- [ ] **Deployed and run** — the build-end push's legs run `run-json.test.sh` green, and the published goldens carry `1.1.0`.
- [ ] **Entry moved** — `require-applicable-knob` moves to Done before the drain stage.
- [ ] **Gaps filed** — cross-component gaps discovered during the work filed as debt tasks (a build-time causal gap is resolved that session, not deferred).
