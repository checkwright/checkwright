# SPEC amendment: delegation-install-arm

Pairs `delegation-install-arm`. delegation-kit's operative-residency passages bind a dispatched agent that never loads the protocol template, so §Operative residency sanctions a consumer restating each one as an imperative in its agent definitions. Every consumer writes those lines by hand today, and they drift from the template the moment either one changes. This amendment adds `--install-delegation`. It writes each passage as a **clause**, one marked block per clause, into each file a knob names, none by default. A **parity gate** holds each installed block to the vendored clause text, and a **declared trim** keeps a clause out of one target across re-runs. The arm is the first member of kit-adopt-arms, so the shared arm contract, the part every later kit's arm reuses, lands here in gate-sdk.

**What the tree does today**, each bullet with the probe that settled it:

- The template header names four passages restated under §Operative residency: the **Background + notification, never poll** rule, the **Findings you will act on are durable before you act on them** rule, and the child-side clauses of isolation cost (3), the resume check included. It ends "when any of the four changes here, propagate" (`delegation-kit/templates/agent-execution.md`, line 5).
- Propagation finds its carriers by grep. "nothing in the battery catches a *non*-compliant restatement": (a)–(c) are review-enforced (delegation-kit/SPEC.md §Operative residency).
- The journal bullet tells the dispatcher to grant an absolute path and names `.tmp/` as this repo's scratch dir. A stage session takes no grant (`delegation-kit/templates/agent-execution.md`, the journal bullet; delegation-kit/SPEC.md §Resume journal — agent writes, scratch reset sweeps).
- The marker module has `install_block`, `installable`, `read_block` and `uninstall_block`. A regular file outside any repository is written, and a link at a path with no repository above it refuses (gate-sdk/SPEC.md §lib/inject.sh; `native/src/marker.rs`, `target`).
- `--install-doctrine` is the one adopt arm. It does read-compute-emit with a declared trim harvested from inside its block, and the module carries no kit's vocabulary (doctrine-kit/SPEC.md §install-doctrine; gate-sdk/SPEC.md §lib/inject.sh).
- `uninstall` touches only the doctrine block in the agent file, and "a marker-bounded block of some other tool is one `init` never wrote" (installer/SPEC.md §uninstall).
- Owner lookup: `git grep -n -e 'install-delegation' -e 'adopt-arm' -- '*.md' 'native/src'` returns only the queue.

## What changes

### (1) The shared adopt-arm contract {design-bearing} {user-facing: the kit-adopt-arms direction as the lead ruled it, 2026-12-01 — the shared arm contract on the marker module lands inside this entry}

**Not yet applied** — gate-sdk/SPEC.md gains §The adopt-arm contract after §lib/inject.sh:

> ### The adopt-arm contract
>
> An **adopt arm** writes a kit's adoption text into a consumer's instruction surfaces as marked blocks, so no adopter hand-maintains it. Every member keeps to this contract, and the shared half is `native/src/adopt.rs`, riding §lib/inject.sh.
>
> - **The clause source is vendored text.** The kit ships one file whose `## <clause>` sections are its clauses, each body the clause verbatim. The clause roster is derived from those headings and never listed elsewhere. A clause name is `[a-z0-9-]`.
> - **Tokens are rendered, never hand-filled.** A clause body may carry `@<KNOB>@` for a knob the arm's declared roster names, which may be another kit's (delegation-kit's one token is gate-sdk's `GATE_SDK_TMP_DIR`). The arm and the gate render it with one function, so a consumer's value reaches both.
> - **One block per clause per target**, bounded by `<!-- <kit>:<clause>:begin -->` and `<!-- <kit>:<clause>:end -->`. A re-run replaces each block where it stands and appends a missing one, so re-running never duplicates and unchanged input is byte-identical output.
> - **The declared trim is the whole block.** A block whose content is exactly `<!-- <kit>-clause-trim: <reason> -->`, the reason non-empty, is carried verbatim by every re-run. So a target can decline one clause and keep it declined. A selected clause is otherwise rendered fresh, and an edit inside a block is reverted. Everything outside the markers is the consumer's.
> - **Targets come from the kit's knob.** It is an array of paths, repo-root-relative or absolute, expanded by nothing. An absolute path outside the tree is admitted: a user-level agent definition is a real target.
> - **All or nothing.** Every target is checked with `marker::installable` before any is written. A missing target is exit 3, since the arm edits instruction surfaces and never mints one, and so is a malformed one. Nothing is written when any target refuses.
> - **The argv:** `--install-<kit> [--clauses <name>[,<name>…]] [--remove]`. `--clauses` selects the clauses this run writes, default every clause, and a name outside the roster is exit 2. A block of an unselected clause is left where it stands. `--remove` uninstalls every block of the kit from every target with `marker::uninstall_block`, the selection narrowing it, and a target carrying none is a quiet no-op.
> - **Its parity gate** reads every target and holds each of the kit's blocks to its rendered clause or to a well-formed trim. A block naming no clause in the roster, a trim with an empty reason, and a block differing from its rendering are findings. A target outside the tree that is absent is counted as `unreachable` on the clean line, never red: such a target is held on the machine that has it, and a CI host has no user home. An absent in-tree target is exit 2, a knob naming nothing. A target with no block of the kit is not a finding, since installing is the consumer's opt-in.
>
> `--install-doctrine` predates the contract and keeps its own: its block is a digest derived from rules, not a set of clauses. **Honest limit:** a block deleted by hand is invisible to the gate. The trim is the way to decline a clause and have it stay declined.

### (2) The delegation clauses {design-bearing} {user-facing: the entry's adopter ask as the lead filed it, 2026-12-01 — clause-granular marked blocks with a doctrine-style trim, a journal clause naming the dispatcher-granted path as opaque with the repo-local scratch default for a consumer with no dispatcher}

**Not yet applied** — `delegation-kit/templates/clauses.md` is the clause source. It holds five clauses. Each is the bare imperative of its passage, (b), and ends citing the template rule it restates, (c):

- `wait-in-turn` — the **Background + notification, never poll** rule's dispatched-role half: no turn ends on running work; wait in-turn on the work's own artifact; `while` for liveness.
- `durable-findings` — the **Findings you will act on are durable before you act on them** rule.
- `isolated-child` — the child-side clauses of isolation cost (3), the resume check included, as the template header names them.
- `resume-journal` — the journal rule's agent half, rendered from `GATE_SDK_TMP_DIR`:

  > Journal as you go to the path your dispatch grants, exactly as granted: the path is your dispatcher's, so never derive, shorten or rename it. With no grant, journal to the path your stage entry reported where you are a stage session, else to `@GATE_SDK_TMP_DIR@/` in the main checkout. Land each finding inline as you confirm it, and append `DONE` as the last line on success (delegation-kit/templates/agent-execution.md, the **Resume journal — agent writes, scratch reset sweeps** rule).

- `child-return` — the **A child's only upward route is a durable artifact** rule's child half: the report is the final message or the harness's hand-back, and no send reaches a peer.

The template header's "Four passages" becomes the clause file's roster, by pointer: the passages restated under §Operative residency are the clauses `clauses.md` holds. "when any of the four changes here, propagate" becomes: when a passage changes, change its clause and re-run the arm. `resume-journal` and `child-return` join the sanctioned set on (a)'s own test, since each binds a dispatched agent that fires no trigger loading the template.

delegation-kit/SPEC.md §Operative residency re-phrases two paragraphs. *Propagation finds its carriers by grep* stays for a hand-written carrier. A kit-installed carrier is re-rendered by the arm, so a wording fix ships through `clauses.md` once rather than by N pastes. *The anti-restatement gates do not reach a sanctioned restatement* gains its exception: `check-delegation-clauses` holds an installed clause to its source, and (a)–(c) stay review-enforced for a hand-written carrier.

### (3) The arm, its knob and its gate {design-bearing} {user-facing: as delta 2 — the arm, its knob, the parity gate and fixture pair, a user-level agent definition reached or its limit stated}

**Not yet applied** — delegation-kit/SPEC.md gains §install-delegation, after §Verify after every agent commit:

> `--install-delegation [--clauses <name>[,<name>…]] [--remove]` is delegation-kit's adopt arm (gate-sdk/SPEC.md §The adopt-arm contract). It is an `Arm::Run`, the clause source `templates/clauses.md`, the marker kit name `delegation-kit`, and its targets are `DELEGATION_KIT_CLAUSE_TARGETS`. Its declared roster is that knob and `GATE_SDK_TMP_DIR`, the one token a clause carries.
>
> **`check-delegation-clauses`** is its parity gate, on the contract's terms. `tier=precommit`; it couples `knob:DELEGATION_KIT_CLAUSE_TARGETS`, `knob:GATE_SDK_TMP_DIR` (the `resume-journal` rendering reads it) and the clause file. `install: zero-config`, since with no target declared, or no block installed, it reads clean.
>
> **Where each clause goes is the consumer's call, made by trim.** Operative residency's (a) licenses one restatement and not one per reader (delegation-kit/SPEC.md §Operative residency, unchanged here), so the kit names no target by default, a lead decision. The consumer binds each file that is the one restatement a dispatched agent loads: a clause binding a dispatched agent belongs in the agent definitions such agents load, and the always-loaded agent file carries it only where the consumer's own dispatched sessions load nothing else. A consumer narrows a target by trimming the clauses it should not carry, with the reason.
>
> **Honest limits.** `uninstall` leaves these blocks, since `init` never wrote them (installer/SPEC.md §uninstall). A consumer removing the kit runs `--install-delegation --remove` first, or each block's citation names a template no longer vendored. A user-level target is held only on a machine that has it, and one that is a symlink with no repository above it refuses at exit 3 (`marker::target`), which the all-or-nothing preflight turns into no write at any target; a consumer whose dotfile manager links its agent definition names the link's real path.

§Layout and configuration gains:

> - `DELEGATION_KIT_CLAUSE_TARGETS` — the files `--install-delegation` writes and `check-delegation-clauses` reads (§install-delegation): array of paths, repo-root-relative or absolute, expanded by nothing; default empty, no target. The arm with no target refuses at exit 2 naming the knob, and the gate reads clean as `not applicable: no target declared`.

The layout block gains `templates/clauses.md`, `checks/check-delegation-clauses.gate` and the pair.

**This repo registers the gate** in `scripts/gates.list`, since dogfooding is total, and binds no `DELEGATION_KIT_CLAUSE_TARGETS`, so the arm runs on no target in this unit and the gate reads `not applicable`. Whether this repo's own agent definitions trade their hand-written imperatives for installed blocks is a separate, later unit.

### (4) The cases {design-bearing}

**Not yet applied:**

- **`delegation-kit/gate-tests/check-delegation-clauses/`.** `good/` holds an agent file with two rendered blocks and a trimmed third, and an agent definition with one rendered block. `bad/` holds:
  - a block edited inside its markers;
  - a trim with an empty reason;
  - a block naming a clause the roster lacks;
  - a rendered `resume-journal` block whose scratch dir disagrees with the fixture's knob file.
- **`delegation-kit/smoke/install.sh` gains the round trip:**
  - install all clauses into a scratch agent file and definition, and re-run byte-identical;
  - trim one clause, re-run, and hold the trim kept and the gate green;
  - an absolute target outside the scratch repository, written, then absent and read `unreachable`;
  - a missing in-tree target, which refuses at exit 3 with every target byte-unchanged;
  - an unknown `--clauses` name, which exits 2;
  - `--remove` twice, the second quiet, restoring the pre-install bytes.
- **`native/src/adopt.rs`'s unit tests** hold the roster derivation, the token rendering and the trim recognition.

## Producers and consumers

- **`clauses.md`.** Producer: the kit (delta 2). Consumers: the arm and the gate, through `adopt.rs`.
- **`DELEGATION_KIT_CLAUSE_TARGETS`.** Producer: the consumer's knob file (delta 3). Consumers: the arm, the gate, and the `knob:` couples token.
- **The installed blocks.** Producer: the arm (delta 3). Consumers: the dispatched agent that loads the target, and the gate.
- **The trim.** Producer: the consumer, inside a block. Consumers: the arm, which carries it, and the gate, which checks its reason.
- **Point 2, roster-holding readers.** The template header's passage count, §Operative residency's propagation and gate paragraphs, the kit's knob roster and layout, and gate-sdk's adopt-arm roster (all deltas). Roster probe: `git grep -n -e 'Four passages' -e 'Propagation finds its carriers' -e 'anti-restatement gates do not reach' -- delegation-kit`.
- **Point 5, narrowing.** None: nothing is written until the arm runs.
- **Point 6, every member.**
  - The clause set is every passage §Operative residency sanctions plus the two the ask names on (a)'s test.
  - `--install-doctrine` stays outside the contract, with its reason stated in delta 1.
  - The kits still owing an arm are kit-adopt-arms' roster, narrowed at close.
  - `init` does not run the arm, since installing is the consumer's opt-in, as hook wiring is.

## Existing sections updated

Roster probe: as point 2, over the tracked tree.

- `gate-sdk/SPEC.md` §The adopt-arm contract — new (delta 1).
- `gate-sdk/SPEC.md` §lib/inject.sh — its caller list names the adopt arms (delta 1).
- `native/src/adopt.rs` — the shared half (deltas 1 and 4).
- `delegation-kit/templates/clauses.md` — new (delta 2).
- `delegation-kit/templates/agent-execution.md` — the header's passage sentence and propagate clause (delta 2).
- `delegation-kit/SPEC.md` §Operative residency — the two paragraphs (delta 2).
- `delegation-kit/SPEC.md` §install-delegation — new (delta 3).
- `delegation-kit/SPEC.md` §Layout and configuration — the knob and the layout lines (delta 3).
- `delegation-kit/SPEC.md` §Testing — the pair and the smoke round trip (delta 4).
- `native/src/emit/install_delegation.rs`, `native/src/gates/delegation_clauses.rs`, `native/src/knobs/delegation_kit.rs` — the arm, the gate and the knob row (delta 3).
- `delegation-kit/checks/check-delegation-clauses.gate`, `delegation-kit/gate-tests/check-delegation-clauses/`, `delegation-kit/smoke/install.sh` — the descriptor and the cases (deltas 3 and 4).
- `scripts/gates.list` — the registration (delta 3).
- `delegation-kit/README.md` — the adoption step names the arm, and its `<!-- gate-roster -->` block gains the gate (delta 3); `docs/delegation-kit/README.md` is its mirror.
- `native/src/emit/mod.rs`'s arm-table row and `native/src/gates/mod.rs`'s module and dispatch row (delta 3); `delegation-kit/templates/delegation-config.knobs` where it lists the kit's knobs (delta 3).
- `docs/check-graph.html`, `docs/enforcement.md` (the new gate), `docs/footprint.md` and `docs/value.md` (the new `templates/clauses.md` is measured) — generated (docs/generated-projections.md) (deltas 2 and 3).
- `delegation-kit/SPEC.md`'s line quoting the template header ("when either rule changes here, propagate"), already stale against the template's "any of the four" — quotes the new text (delta 2).
- `docs/gate-sdk/SPEC.md`, `docs/delegation-kit/SPEC.md` — the generated mirrors (deltas 1 to 3).
- `installer/SPEC.md` §uninstall — unchanged: its never-touch-another-tool's-block rule already covers these blocks. <!-- update-target-exempt: the existing rule already holds -->

## Retired spellings

- `Four passages below` — the header points to the clause file's roster (delta 2).
- `when any of the four changes here, propagate` — changing the clause and re-running the arm (delta 2).

## Definition of Done

- [ ] **Causal completeness** — every point of canon-kit/SPEC.md §The causal-completeness check holds for each new state, event, interface and obligation.
- [ ] **Instruction surfaces: instruction only** — each clause is the imperative and its citation, never the grounds.
- [ ] **Merged with no information lost** — each addition re-phrases the canonical-spec text it refines rather than appending to it.
- [ ] **Amendment deleted** — this file removed on merge (`ls SPEC-*.md`).
- [ ] **Removals propagated** — `## Retired spellings` holds.
- [ ] **Deployed and run** — the build-end push's battery, delegation-kit's suite and its smoke run green.
- [ ] **Entry moved** — `delegation-install-arm` moves to Done before the drain stage.
- [ ] **Gaps filed** — cross-component gaps discovered during the work filed as debt tasks (a build-time causal gap is resolved that session, not deferred).
