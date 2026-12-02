# SPEC amendment: practices-clause

Pairs `adopter-practices-file-pattern`. An adopter running several projects keeps practices that hold in all of them, and today each project's agent file restates them or points at them in words the adopter invented. This amendment ships the pattern: a practices-file template, and gate-sdk's own adopt arm, `--install-gate-sdk`, whose one clause points an agent file at that file. The arm rides the adopt-arm contract unchanged except for one rule the contract lacks, the refusal of a token whose knob is empty.

**What the tree does today**, each bullet with the probe that settled it:

- §The adopt-arm contract has one member, delegation-kit's: `--install-delegation`, its clause file `delegation-kit/templates/clauses.md`, its parity gate `check-delegation-clauses` (`install: zero-config`) and its target knob `DELEGATION_KIT_CLAUSE_TARGETS`, default empty. The member is two thin modules over `native/src/adopt.rs`: `native/src/emit/install_delegation.rs` and `native/src/gates/delegation_clauses.rs`, 160 lines together.
- `adopt::render` substitutes a token's value as it resolves, so an empty value renders as nothing. delegation-kit's one token, `GATE_SDK_TMP_DIR`, defaults to `.tmp`, so no member meets an empty value today.
- `adopt::source` finds a clause file under the kit root whose name is the marker kit name, so a gate-sdk member's clause file is `gate-sdk/templates/clauses.md`. `ls gate-sdk/templates` holds no clause file and no practices template.
- gate-sdk's knobs live in `gate-sdk-config.knobs` and its gitignored `.local` overlay (§Layout and configuration). `git grep -n PRACTICES -- gate-sdk native/src` finds nothing.
- The parity gate reads an absent target outside the tree as `unreachable`, never red, and an in-tree one as exit 2.

## What changes

### (1) The pattern and its arm {design-bearing} {user-facing: the entry's deliverable, a practices template and a pointer clause an adopt arm installs, settled as gate-sdk's own arm with one `practices` clause, its path a knob that may be absolute, and the project's agent file winning over the shared file}

**Not yet applied** — §The adopt-arm contract's token bullet gains a sentence after its first:

> A token whose knob resolves empty cannot render: the one render refuses at exit 2 naming the knob, so the arm writes nothing and the gate, once a target is declared, reads the refusal rather than a block missing its path.

A section follows §The adopt-arm contract:

> ### install-gate-sdk
>
> `--install-gate-sdk [--clauses <name>[,<name>…]] [--remove]` is gate-sdk's adopt arm, on §The adopt-arm contract. It is an `Arm::Run` whose clause source is `templates/clauses.md`, whose marker kit name is `gate-sdk`, and whose targets are `GATE_SDK_CLAUSE_TARGETS`. Its declared roster is the knobs it reads (§The non-gate arm).
>
> **Its one clause, `practices`,** points an agent file at the adopter's practices file, the file every one of the adopter's projects follows. The clause renders `GATE_SDK_PRACTICES_FILE` as that file's path. It tells the reader to read the file before a session's first edit, and that the project's own agent file wins where the two disagree. A local rule is narrower than a shared one, so a project can depart from a practice without editing the file the others read.
>
> **The template.** `templates/practices.md` is the file an adopter copies to the path the knob names. It holds a title, one paragraph saying what the file is for, the authoring rules (one practice per bullet with its grounds, and a practice a gate already enforces cited by that gate rather than restated), and an empty `## Practices` heading. The arm never writes the practices file, which is the adopter's content, as the contract never mints a target.
>
> **`check-gate-sdk-clauses`** is its parity gate, on the contract's terms. `tier=precommit`; it couples `knob:GATE_SDK_CLAUSE_TARGETS`, `knob:GATE_SDK_PRACTICES_FILE` and the clause file. `install: zero-config`, since with no target declared it reads clean before it renders.
>
> - **A declared target's practices file must exist.** With at least one target declared, the gate also reds when `GATE_SDK_PRACTICES_FILE` names a file that is absent or zero bytes, since the block would tell the agent to read a dangling path. The red names the path and the knob file that set it. A repo-relative path is resolved against the repo root, and an absolute path is checked as written, on the host that declares it. An empty value stays the render's exit-2 refusal, which this check does not change.
> - **The path may be absolute.** A practices file shared across projects often lives outside every repository. The path is rendered as written, never resolved, so a repo-relative path stays one.
> - **Honest limit, where the knob is set.** An absolute path names one host's file. A tracked agent file carrying it publishes the path and points at nothing on another host. So the knob goes in the knob file that holds the targets carrying its block: the tracked file for a repo-relative path and in-tree targets, the `.local` overlay for an absolute path and user-level targets. A host without the overlay then declares no target and renders nothing, and the existence check never runs there.
> - **Honest limit, removal.** `uninstall` leaves these blocks, since `init` never wrote them (installer/SPEC.md §uninstall). A consumer removing the kit runs `--install-gate-sdk --remove` first.

§Layout and configuration's knob roster gains two bullets after `GATE_SDK_AGENT_FILE`:

> - `GATE_SDK_CLAUSE_TARGETS` (array, default empty): the files `--install-gate-sdk` writes its clause blocks into and `check-gate-sdk-clauses` reads (§install-gate-sdk), each repo-root-relative or absolute.
> - `GATE_SDK_PRACTICES_FILE` (default empty): the practices file the `practices` clause points at, rendered as written (§install-gate-sdk). Empty refuses the clause.

This repo declares no target and leaves the path empty.

### (2) The code {mechanical}

**Not yet applied** — `native/src/adopt.rs`' `rendered` refuses an empty token value with the knob named. `native/src/emit/install_gate_sdk.rs` and `native/src/gates/gate_sdk_clauses.rs` are the member, on `install_delegation.rs` and `delegation_clauses.rs`' shape. `ARMS` gains the arm's row, and the gate registry its entry. `native/src/knobs/gate_sdk.rs` gains `Row::indexed("GATE_SDK_CLAUSE_TARGETS", &[])` and `Row::scalar("GATE_SDK_PRACTICES_FILE", "")`. `gate-sdk/templates/clauses.md` and `gate-sdk/templates/practices.md` are the clause file and the template, and `gate-sdk/checks/check-gate-sdk-clauses.gate` the descriptor. `scripts/gates.list` registers the gate.

### (3) The cases {mechanical}

**Not yet applied** — `adopt.rs`' unit tests gain an empty token value refused with its knob named. `gate-sdk/gate-tests/check-gate-sdk-clauses/` holds the fixture pair: `good/` a knob file naming one in-tree target holding the rendered block, `bad/` the same target with an edit inside the block, and a second target holding the intact block whose practices path names no file, each planted violation a line of `expect.txt`, since a gate's fixture pair holds one `bad/` case. `gate-sdk/smoke/install.sh` gains the round trip over a scratch consumer: an install, a byte-identical re-run, a trim carried and green, an empty path refused with no target written, a declared target whose practices path is absent read red naming the path and its knob file, an absolute path rendered as written, and `--remove`.

## Producers and consumers

- **`GATE_SDK_CLAUSE_TARGETS` and `GATE_SDK_PRACTICES_FILE`.** Producer: the consumer's knob file or its overlay (delta 1). Consumers: the arm and the gate (delta 2).
- **The `practices` block.** Producer: the arm. Consumers: the agent reading the target, and the gate.
- **The practices file.** Producer: the adopter, from the template. Consumers: the agent, through the block, and `check-gate-sdk-clauses`, which reds a declared target whose practices path is absent or zero bytes (delta 1).
- **The empty-token refusal.** Producer: the shared render (delta 2). Consumers: every member, delegation-kit's included, whose token cannot be empty by default.
- **Point 2, roster-holding readers.** The knob table and the SPEC's knob roster, read by `check-knob-citation` and `check-knob-default-coupling`. `ARMS`, read by `check-front-door-verbs`. The gate registry, `scripts/gates.list` and the generated rosters: gate-sdk/README.md's gate-roster block, `docs/enforcement.md`, `docs/check-graph.html` and `docs/llms-full.txt`. Roster probe: `git grep -n -l -e install-delegation -e check-delegation-clauses -- ':!docs/posts' ':!TASK-QUEUE.md'`.
- **Point 5, narrowing.** The empty-token refusal narrows a render that would have written a block missing its value. No member reaches it at its defaults.

## Existing sections updated

Roster probe: as point 2, over the tracked tree.

- `gate-sdk/SPEC.md` §The adopt-arm contract — the token sentence, and the §install-gate-sdk section after it (delta 1).
- `gate-sdk/SPEC.md` §Layout and configuration — the two knob bullets (delta 1).
- `gate-sdk/README.md` — a practices step naming the template, the two knobs and the arm (delta 1), and its generated gate-roster block (delta 2).
- `native/src/adopt.rs` — the refusal and its unit test (deltas 2 and 3).
- `native/src/emit/install_gate_sdk.rs` and `native/src/emit/mod.rs` — the arm and its row (delta 2).
- `native/src/gates/gate_sdk_clauses.rs` and `native/src/gates/mod.rs` — the gate and its entry (delta 2).
- `native/src/knobs/gate_sdk.rs` — the two rows (delta 2).
- `gate-sdk/templates/clauses.md` and `gate-sdk/templates/practices.md` — the clause file and the template (delta 2).
- `gate-sdk/checks/check-gate-sdk-clauses.gate` — the descriptor (delta 2).
- `gate-sdk/gate-tests/check-gate-sdk-clauses/` — the fixture pair (delta 3).
- `gate-sdk/smoke/install.sh` — the round trip (delta 3).
- `scripts/gates.list` — the registration (delta 2).
- `docs/enforcement.md` — the generated enforcement map (delta 2).
- `docs/check-graph.html` — the generated coupling graph (delta 2).
- `docs/llms-full.txt` — the generated corpus (all deltas).
- `.workflow/release-declarations.md` — a new-arm bullet, a new-gate bullet and a knobs bullet (delta 1).
- `docs/gate-sdk/SPEC.md` and `docs/gate-sdk/README.md` — the generated mirrors (all deltas).

## Retired spellings

- None — no name changes, and a token whose knob is set renders as today.

## Definition of Done

- [ ] **Causal completeness** — every point of canon-kit/SPEC.md §The causal-completeness check holds for each new state, event, interface and obligation.
- [ ] **Instruction surfaces: instruction only** — the empty-token refusal names the knob, and the gate's help lines name the arm and the trim.
- [ ] **Merged with no information lost** — the token bullet gains a sentence, not a restatement.
- [ ] **Amendment deleted** — this file removed on merge (`ls gate-sdk/SPEC-*.md`).
- [ ] **Removals propagated** — `## Retired spellings` holds.
- [ ] **Entry moved** — `adopter-practices-file-pattern` moves to Done before the drain stage.
- [ ] **Gaps filed** — cross-component gaps discovered during the work filed as debt tasks (a build-time causal gap is resolved that session, not deferred).
