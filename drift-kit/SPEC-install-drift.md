# SPEC amendment: install-drift

Pairs `drift-kit-adopt-arm`. The knowledge-friction loop's one hook is a bullet in the consumer's always-loaded file, and drift-kit/README.md has the adopter write it by hand with the log path spelled as a literal, so the bullet drifts from `DRIFT_KIT_KNOWLEDGE_LOG` the moment either moves. This amendment gives drift-kit an adopt arm on gate-sdk/SPEC.md §The adopt-arm contract. `--install-drift` renders the bullet with the log path taken from the knob, and `check-drift-clauses` holds every installed block to its rendering. drift-kit has registered no gate until now, so this is its first.

**What the tree does today**, each bullet with the probe that settled it:

- The contract has two members, delegation-kit's `--install-delegation` and gate-sdk's `--install-gate-sdk`. Each is two thin modules over `native/src/adopt.rs`: `native/src/emit/install_delegation.rs` with `native/src/gates/delegation_clauses.rs`, and `install_gate_sdk.rs` with `gate_sdk_clauses.rs` (`ls native/src/emit/install_*.rs native/src/gates/*_clauses.rs`).
- `adopt::source` finds a clause file under the kit root whose name is the marker kit name, so a drift-kit member's clause file is `drift-kit/templates/clauses.md`. `ls drift-kit/templates` holds no clause file.
- The shared render already refuses a token whose knob resolves empty, at exit 2 naming the knob (gate-sdk/SPEC.md §The adopt-arm contract). `DRIFT_KIT_KNOWLEDGE_LOG` is derived from `GATE_SDK_WORKFLOW_DIR` and never resolves empty at its default (`grep -n KNOWLEDGE_LOG native/src/knobs/drift_kit.rs`).
- drift-kit says in four places that it registers no gate: README.md line 9, `docs/drift-kit/index.md` line 11 ("It registers no gates."), and drift-kit/SPEC.md §Layout and configuration's paragraph under the tree ("Registers no gates (advisory), so no `checks/` … no `gate-tests/`"). The fourth, drift-kit/SPEC.md line 5, is about the report and stays true (`grep -n -i 'registers no\|no gates' drift-kit/README.md drift-kit/SPEC.md docs/drift-kit/index.md`).
- The README's step 1 bullet names `.workflow/knowledge-friction.log` as a literal. This repo's `CLAUDE.md` Housekeeping bullet names no path, and calls the arm `--emit kfric "<fact>" "<surface>"` (`grep -n 'Knowledge-friction capture' CLAUDE.md`).
- context-kit/SPEC.md §The consumer footprint's drift-kit row names the bullet as the kit's resident ask. The block-sized-ask paragraph lists the asks a gate holds in lockstep, and this one is not yet among them.

## What changes

### (1) The arm and its clause {design-bearing} {user-facing: the entry's deliverable, an `--install-drift` arm whose one clause is the capture bullet with the log path rendered from the knob, its parity gate `check-drift-clauses`}

**Applied** (merged into drift-kit/SPEC.md, drift-kit/README.md, docs/drift-kit/index.md and context-kit/SPEC.md) — drift-kit/SPEC.md gains a section after §The knowledge-friction loop:

> ## install-drift
>
> `--install-drift [--clauses <name>[,<name>…]] [--remove]` is drift-kit's adopt arm, on gate-sdk/SPEC.md §The adopt-arm contract. It is an `Arm::Run` whose clause source is `templates/clauses.md`, whose marker kit name is `drift-kit`, and whose targets are `DRIFT_KIT_CLAUSE_TARGETS`. Its declared roster is the knobs it reads (gate-sdk/SPEC.md §The non-gate arm).
>
> **Its one clause, `knowledge-friction`,** is the loop's capture hook (§The knowledge-friction loop, step 1). It renders `DRIFT_KIT_KNOWLEDGE_LOG` as the log the arm `--emit kfric` appends to, so the bullet and the arm name one path. It is a markdown bullet, since the file that carries it usually holds its other always-loaded rules as a list.
>
> **`check-drift-clauses`** is its parity gate, on the contract's terms. `tier=precommit`; it couples `knob:DRIFT_KIT_CLAUSE_TARGETS`, `knob:DRIFT_KIT_KNOWLEDGE_LOG` and the clause file. `install: zero-config`, since with no target declared, or no block installed, it reads clean.
>
> **The target is the always-loaded agent file.** The bound actor is any session, so the carrier is that file and no agent definition or template (context-kit/SPEC.md §The consumer footprint, *Resident once, never once per template*).
>
> **Honest limit.** `uninstall` leaves the block, since `init` never wrote it (installer/SPEC.md §uninstall). A consumer removing the kit runs `--install-drift --remove` first.

`drift-kit/templates/clauses.md` is the clause file:

> CLAUSES — the knowledge-friction loop's always-loaded capture hook, as the bullet `--install-drift` writes into the files `DRIFT_KIT_CLAUSE_TARGETS` names. Each `## ` heading names one clause and its body is the clause verbatim. Owned by drift-kit/SPEC.md §install-drift.
>
> ## knowledge-friction
>
> - **Knowledge-friction capture (any session):** the moment you re-derive a fact no doc owns, off an implementation, a gate's source, a commit, or a prior or sibling deliverable, stamp it with the gate binary's `--emit kfric "<fact>" "<surface>"`, which appends `<date> <fact> ← <surface>` to `@DRIFT_KIT_KNOWLEDGE_LOG@`. Deferred capture is no capture (drift-kit/SPEC.md §The knowledge-friction loop).

§The knowledge-friction loop's step 1 *Its hook* bullet is re-phrased:

> - **Its hook** is one always-loaded bullet in the consumer's instructions file, rendered by `--install-drift` (§install-drift). It must earn its recurring cost by the log actually filling.

§Layout and configuration's tree gains `templates/clauses.md`, `checks/check-drift-clauses.gate` and `gate-tests/check-drift-clauses/`, and the paragraph under the tree is re-phrased so it opens:

> Registers one gate, `check-drift-clauses`, the parity gate of its adopt arm (§install-drift), with its fixture pair under `gate-tests/`. Every other surface is advisory, so no `smoke/violation.sh`, and **every other assertion this kit makes runs from `smoke/install.sh`**, reached by `--run-consumer-smoke` with **every** kit vendored. One invocation a session reaches for first does not work:

Its first bullet, on `--run-gate-tests drift-kit/gate-tests` erroring, is deleted, since that tree now exists. The roster under it gains:

> - `DRIFT_KIT_CLAUSE_TARGETS` (array, default empty): the files `--install-drift` writes its clause block into and `check-drift-clauses` reads (§install-drift), each repo-root-relative or absolute.

drift-kit/README.md:

- Line 9 is re-phrased: "drift-kit registers one gate, `check-drift-clauses`, which holds the capture bullet its adopt arm installs. Every other surface is a set of advisory `--emit` arms and a KPI registry. It follows gate-sdk's resolution and smoke conventions."
- The knowledge-friction step 1 is re-phrased: "Name your always-loaded instructions file in one `DRIFT_KIT_CLAUSE_TARGETS[] = <path>` element of your drift config, register `check-drift-clauses` in your `gates.list`, and run the gate binary `GATE_SDK_NATIVE_BIN` names with `--install-drift`. It writes the capture bullet as a marked block, the log path rendered from `DRIFT_KIT_KNOWLEDGE_LOG`, and a re-run refreshes it. That bullet is the loop's only hook, so earn its cost by the log actually filling. The bullet names the `--emit kfric [--] "<fact>" "<surface>"` arm, which stamps the grammar prompt-free: both fields are required non-empty in that order, `--` files one beginning with a dash, and a refusal, `--help` included, prints the usage at exit 2. Raw append stays legal. Run `--install-drift --remove` before removing the kit, since `uninstall` leaves the block (drift-kit/SPEC.md §install-drift)."
- The knowledge-friction step gains the `<!-- gate-roster:begin -->` block naming `check-drift-clauses`, which `check-readme-roster` requires of a kit shipping `checks/`.
- The Test section gains the fixture runner: `"$gates" --run-gate-tests drift-kit/gate-tests drift-kit/checks  # the parity gate's fixture pair`.

`docs/drift-kit/index.md` line 11 is re-phrased: "Its one gate holds the capture bullet its adopt arm installs."

context-kit/SPEC.md §The consumer footprint's block-sized-ask paragraph is unchanged, since the bullet is one line. Its drift-kit roster row is re-phrased:

> - **drift-kit** — the knowledge-friction capture bullet, rendered by `--install-drift` and held by `check-drift-clauses`: drift-kit/SPEC.md §The knowledge-friction loop, which already states the one-bullet cost and its earn-back condition.

### (2) The code {mechanical}

**Applied** (merged into the crate, drift-kit/templates, drift-kit/checks and scripts/gates.list) — `native/src/emit/install_drift.rs` and `native/src/gates/drift_clauses.rs` are the member, on `install_gate_sdk.rs` and `gate_sdk_clauses.rs`' shape. `ARMS` in `native/src/emit/mod.rs` gains the arm's row, and the gate registry in `native/src/gates/mod.rs` its entry. `native/src/knobs/drift_kit.rs` gains `Row::indexed("DRIFT_KIT_CLAUSE_TARGETS", &[])`. `drift-kit/templates/clauses.md` is the clause file and `drift-kit/checks/check-drift-clauses.gate` the descriptor. `drift-kit/templates/drift-config.knobs` stays a one-line pointer to the roster, which lists no knob by name. `scripts/gates.list` registers the gate.

### (3) The cases {mechanical}

**Applied** (merged into drift-kit/gate-tests and drift-kit/smoke/install.sh) — `drift-kit/gate-tests/check-drift-clauses/` holds the fixture pair. `good/` is a knob file naming one in-tree target that holds the rendered block, and a second target holding a well-formed trim. `bad/` is the same target with the rendered log path edited inside the block, the one planted violation and its line of `expect.txt`. `drift-kit/smoke/install.sh` gains the round trip over a scratch consumer:

- an install;
- a byte-identical re-run;
- a trim carried and green;
- a target that is absent refusing at exit 3 with nothing written;
- a relocated `DRIFT_KIT_KNOWLEDGE_LOG` rendered into the block on a re-run, so the bullet follows the knob;
- `--remove` restoring the pre-install bytes.

### (4) This repo binds the arm {mechanical}

**Not yet applied** — `scripts/drift-config.knobs` gains `DRIFT_KIT_CLAUSE_TARGETS[] = CLAUDE.md` with a `# spec:` line citing §install-drift. The hand-written Housekeeping bullet `Knowledge-friction capture (any session)` in `CLAUDE.md` is replaced where it stands by an empty marker pair, which the run fills in place. The rendered bullet takes over all of the hand-written one's content.

## The seam

Kit mechanism is the arm, the clause and the gate. The log path is consumer config, `DRIFT_KIT_KNOWLEDGE_LOG`, and so are the targets. No private content is involved.

## Producers and consumers

- **`DRIFT_KIT_CLAUSE_TARGETS`.** Producer: the consumer's drift knob file or its overlay (delta 1). Consumers: the arm and the gate (delta 2).
- **The `knowledge-friction` block.** Producer: the arm. Consumers: every session reading the always-loaded file, which runs `--emit kfric`, and the gate.
- **`DRIFT_KIT_KNOWLEDGE_LOG` in the block.** Producer: the knob, derived by default. Consumers: the render, the gate's freshness read, the `--emit kfric` arm that writes the log, and `kpi-knowledge-friction` that counts it. The last two read the knob already, so the block and they cannot disagree after a re-run.
- **Point 2, roster-holding readers.** These are the knob table and §Layout and configuration's roster, read by `check-knob-citation` and `check-knob-default-coupling`, and `ARMS`, read by `check-front-door-verbs`. Then the gate registry, `scripts/gates.list` and the generated rosters: `docs/enforcement.md`, `docs/check-graph.html` and `docs/llms-full.txt`. drift-kit/README.md has no gate-roster block today, and `check-readme-roster` reds a kit root holding `checks/` with no marker block (gate-sdk/SPEC.md §check-readme-roster), so the README gains one naming `check-drift-clauses` in the knowledge-friction step. Roster probe: `git grep -n -l -e install-gate-sdk -e check-gate-sdk-clauses -- ':!docs/posts' ':!TASK-QUEUE.md'`.
- **Point 5, narrowing.** None. A new gate over a block no consumer has yet reads clean, and the "registers no gates" claims are re-phrased with the gate landing.

## Existing sections updated

Roster probe: as point 2, over the tracked tree.

- `drift-kit/SPEC.md` §The knowledge-friction loop — the *Its hook* bullet (delta 1).
- `drift-kit/SPEC.md` §install-drift — the new section (delta 1).
- `drift-kit/SPEC.md` §Layout and configuration — the tree, the paragraph under it and the knob bullet (delta 1).
- `drift-kit/README.md` — line 9, knowledge-friction step 1 and the Test runner (delta 1).
- `docs/drift-kit/index.md` — line 11 (delta 1).
- `context-kit/SPEC.md` §The consumer footprint — the drift-kit roster row (delta 1).
- `native/src/emit/install_drift.rs` and `native/src/emit/mod.rs` — the arm and its row (delta 2).
- `native/src/gates/drift_clauses.rs` and `native/src/gates/mod.rs` — the gate and its entry (delta 2).
- `native/src/knobs/drift_kit.rs` — the targets row (delta 2).
- `drift-kit/templates/clauses.md` — the clause file (delta 2).
- `drift-kit/checks/check-drift-clauses.gate` — the descriptor (delta 2).
- `drift-kit/gate-tests/check-drift-clauses/` — the fixture pair (delta 3).
- `drift-kit/smoke/install.sh` — the round trip (delta 3).
- `scripts/gates.list` — the registration (delta 2).
- `scripts/drift-config.knobs` and `CLAUDE.md` — the binding and the rendered bullet (delta 4).
- `docs/enforcement.md` and `docs/check-graph.html` — the generated enforcement map and coupling graph (delta 2).
- `.workflow/surface-ceiling.txt` — the ceiling re-stamp for `CLAUDE.md`, whose rendered bullet is longer than the hand-written one it replaces (`--emit always-loaded --ceiling`, context-kit/SPEC.md §The surface ratchet; delta 4).
- `.workflow/release-declarations.md` — a new-arm bullet, a new-gate bullet and a knob bullet (delta 1).
- `docs/drift-kit/SPEC.md`, `docs/drift-kit/README.md` and `docs/llms-full.txt` — the generated mirrors and corpus (all deltas).

## Retired spellings

- None — no name changes. The README's literal log path goes, rendered from the knob instead.

## Definition of Done

- [ ] **Causal completeness** — every point of canon-kit/SPEC.md §The causal-completeness check holds for each new state, event, interface and obligation.
- [ ] **Instruction surfaces: instruction only** — the clause is imperative with its citation, and the gate's help lines name the arm and the trim.
- [ ] **Merged with no information lost** — the README step keeps the arm's argv rules, and this repo's rendered bullet carries every element of the hand-written one.
- [ ] **Amendment deleted** — this file removed on merge (`ls drift-kit/SPEC-*.md`).
- [ ] **Removals propagated** — `## Retired spellings` holds, and `git grep -n -i -E 'registers (\*\*)?no gates' -- drift-kit docs/drift-kit` finds nothing, the optional bold covering the README's spelling.
- [ ] **Entry moved** — `drift-kit-adopt-arm` moves to Done before the drain stage.
- [ ] **Gaps filed** — cross-component gaps discovered during the work filed as debt tasks (a build-time causal gap is resolved that session, not deferred).
