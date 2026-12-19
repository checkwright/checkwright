# SPEC amendment: context-load

Amends `doctrine-kit/DOCTRINE.md` and `context-kit/SPEC.md` for queue entry `context-load-feature`. The doctrine gains where an instruction lives, how its layers combine and how brief an instruction file stays; context-kit gains a per-role load report and an opt-in limit family that fails a role over its bound.

## What changes

### (1) Load-trigger residency names where a rule lives, first match wins {design-bearing} {user-facing: the queue entry's direction "Context engineering as a feature": rules for where an instruction lives}

`doctrine-kit/DOCTRINE.md` *Load-trigger residency*, its first paragraph becomes (**Applied**):

> 6. **Load-trigger residency.** A rule lives at the first of these that fits it:
>
>     - **A check**, where a tool can decide it (*Enforcement-first*).
>     - **One line of the always-loaded file**, where every session needs it and no stage, skill or tool-call trigger loads it.
>     - **A skill**, where one task or one moment needs it. A loaded skill is resident too: it re-attaches after every compaction and never unloads.
>     - **An agent type**, where the work needs a context of its own: it reads much and returns little, judges without the session's lean, or takes other tools or another model.
>     - **The section owning the mechanism**, where it is grounds: why a rule holds, a failure it prevents, an alternative refused.

The paragraph opening "So a judgement class moves into a clean-context agent type" opens "A judgement class moves into a clean-context agent type", and the rest of the rule stands but its *Enforced by*, which gains after the hook-seam clause, in the commit that lands delta 4's section, since `check-spec-pointer` reds the cite before it (**Not yet applied**): "context-kit's load report and limits measure and bound what each role carries ([context-kit/SPEC.md](../context-kit/SPEC.md) §The load report)."

Its *Digest:* becomes (**Applied**): "a rule lives at the first that fits: a check, a line every session needs, a skill, an agent type, the owning section for grounds."

### (2) Content-tiering states how layers combine {design-bearing} {user-facing: the queue entry's direction "Context engineering as a feature": how the layers combine without duplicates}

`doctrine-kit/DOCTRINE.md` *Content-tiering / SSOT*, the sentence opening "An instruction surface" and the one after it become (**Applied**):

> An instruction surface — template, agent definition, binding shim — owns the instruction tier, what to do and how, never why: its grounds go to the section owning the mechanism (a failure it prevents included, undated), its history to version control. Layers compose by addition: the always-loaded file, a skill, an agent type and a template each add only what the layer loaded above them does not say, a variant of a surface is generated from its base (*Derivation-first*), and two layers that disagree are a defect, fixed at the owner. A parallel copy is the defect; the fix is one shape: replace the slab with a pointer to the owner, then a gate forbids it growing back.

Its *Digest:* becomes (**Applied**): "one content tier per surface; point, never restate; layers add, never disagree."

### (3) Always-loaded shape bounds an instruction file's size {design-bearing} {user-facing: the queue entry's direction "Brief instruction files": brief enough to fit into context after a compaction}

`doctrine-kit/DOCTRINE.md` *Always-loaded shape*, the sentence opening "No tier is free" becomes (**Applied**):

> No tier is free: an on-demand doc pays at every open, and one a stage opens each iteration is always-loaded in effect, so brevity binds every governed file and the close pass walks each one that grew. An instruction file stays small enough that the harness carries it whole across a compaction; one past that size moves a rule out by *Load-trigger residency*, never drops it.

Its *Enforced by* gains "and the load limits' `surface` bound ([context-kit/SPEC.md](../context-kit/SPEC.md) §The load limits)", in the commit that lands delta 5's section (**Not yet applied**). Its *Digest:* stands.

### (4) `--emit context-load` reports each role's instruction load {design-bearing} {user-facing: the queue entry's direction "Context engineering as a feature": tooling that keeps a main or agent session from being overloaded}

`context-kit/SPEC.md` gains, after §The surface ratchet (**Not yet applied**):

> ## The load report
>
> `--emit context-load` prints the instruction load each session role carries before it does any work, read from the consumer's own files. The roles:
>
> - **The main session** carries each `CONTEXT_KIT_SURFACES` file and the hook body, each measured as §The always-loaded meter measures it.
> - **An agent type** is each `*.md` file directly under `CONTEXT_KIT_AGENT_DIR`, named as delegation-kit's definition lookup names it (delegation-kit/SPEC.md §The delegation model, D5). It carries its body, the text after the shared front-matter span (canon-kit/SPEC.md §The shared spec adapters), and the main session's pieces, since a dispatched session loads the project file and the session-start hook's output. <!-- harness-binding: what a dispatched session loads besides its definition -->
> - **A skill** is each `*.md` file directly under `CONTEXT_KIT_SKILLS_DIR`, named by its stem, and each `SKILL.md` one directory below, named by its directory. It carries its file, the template its binding directive names (lifecycle-kit/SPEC.md §check-skill-binding), and the main session's pieces.
>
> Every piece takes the meter's code-point count. A row is one role: its name (`main`, `agent:<type>`, `skill:<name>`), its total as §bin/footprint prints a tier, its limit where one is bound (§The load limits), and its three largest pieces with their counts. The main row comes first, then every other row largest first, a tie by name.
>
> **Exit.** It is an `Arm::Emit`. Every report exits 0, a role over its limit included, since `check-context-load` is what fails; an operand or a malformed knob is exit 2, and a piece it cannot read is exit 3. A surface naming no file is refused as the meter refuses it. An agent or skills directory that does not exist adds no row, and the report's first line names it, so an absent directory never reads as an empty one. The measurement is a library function the arm and the gate share, the kit's split (§bin/footprint).
>
> **Honest limits.** The harness's own system text, git status and nested project files are not read; a consumer lists a nested file in `CONTEXT_KIT_SURFACES`. A definition's preloaded skills are not counted, and its row is marked `+skills` where its front matter carries a `skills:` key. A file a template tells its reader to open loads past the role and is not counted. A skill invoked inside an agent session adds to that type's load, which the report does not multiply out. The hook body is the live run's, so it follows the stage cursor, as the meter's does.

`context-kit/SPEC.md` §Layout and configuration gains, after `CONTEXT_KIT_RATCHET_PATHS` (**Not yet applied**):

> - `CONTEXT_KIT_AGENT_DIR` — the agent-definition directory the load report reads (§The load report); default `.claude/agents`. It re-derives delegation-kit's `DELEGATION_KIT_AGENT_DIR`, on drift-kit's ground that a sibling kit's fact keeps the reading kit's own knob (drift-kit/SPEC.md §Layout and configuration).
> - `CONTEXT_KIT_SKILLS_DIR` — the skill directory the load report reads; default `.claude/commands`. It re-derives lifecycle-kit's `LIFECYCLE_KIT_SKILLS_DIR` on the same ground.

The roles read only consumer files, so no kit path is a default beyond the two directory knobs.

### (5) `check-context-load` fails a role over the limit its consumer binds {design-bearing} {user-facing: the queue entry's direction "Context engineering as a feature", calibrated by the dispatch: off by default, consumer-selectable, over the limit fails and never drops a rule}

`context-kit/SPEC.md` gains, after §The load report (**Not yet applied**):

> ## The load limits
>
> `check-context-load` holds each role to the limit its consumer binds. `CONTEXT_KIT_LOAD_LIMITS` is one keyed family of code-point limits:
>
> - `main`, `agent` and `skill` bind a class of roles; `agent:<type>` and `skill:<name>` bind one role, ahead of its class key.
> - `surface` binds each authored piece a role carries, the hook body excepted: a project file, a definition body, a skill file, a template. The ratchet holds a file to its last stamped size (§The surface ratchet) and this holds it to the consumer's bound, so `--ceiling` never moves it.
>
> **Red:** a role above its limit, a piece above `surface`, or a key naming no role; each finding prints the report's row for its role. **Clean:** otherwise; the line names the keys bound, or `no limit bound` while the knob is empty. A rule is never dropped to fit: a role over its limit moves a rule out by doctrine-kit/DOCTRINE.md's *Load-trigger residency*, or the commit re-binds the limit.
>
> **The hook piece counts at `CONTEXT_KIT_BRIEF_BUDGET`**, the bound the brief folds under, so the gate reads no stage state and stays hermetic. The budget is bytes, which bound the code-point count from above, so the piece is never undercounted. A finding prints its role's row with the hook piece at that figure, so the total shown is the one compared; the report's own row counts the live body. With `CONTEXT_KIT_HOOK_CMD` empty it counts zero.
>
> **Exit 2:** a malformed knob, or a role key bound while the budget is `off` and the hook command is set, since the hook piece then has no bound. **Exit 3:** a piece it cannot read.
>
> - **Why off by default:** a limit is a calibration and each consumer's own (doctrine-kit/DOCTRINE.md, *Policy-as-choice*).
> - **Why `on-surface`:** its subject is the adopter's instruction surfaces, and `init` binds no limit.
> - **Honest limit:** a brief that overruns its budget reports itself by its head line at run time (§The session-context hook); the gate holds the bound, not the run.

`context-kit/SPEC.md` §Layout and configuration gains, after the two directory knobs (**Not yet applied**):

> - `CONTEXT_KIT_LOAD_LIMITS` — keyed knob of code-point limits, one `CONTEXT_KIT_LOAD_LIMITS[<key>] = <n>` line each (§The load limits); default empty, which binds none. The table validator refuses a key outside `main`, `agent`, `skill`, `surface`, `agent:<name>` and `skill:<name>`, a value that is not a positive integer, and the unbounded hook case.

The layout listing gains `checks/check-context-load.gate` and `gate-tests/check-context-load/{good,bad}/`; the bad tree holds a role over its class key, a piece over `surface` and a key naming no role, each a finding. The descriptor declares `# install: on-surface`, and its `# graph:` couples the three knobs, `knob:CONTEXT_KIT_SURFACES` and `knob:CONTEXT_KIT_BRIEF_BUDGET`. The gate and the arm are `native/src/gates/context_load.rs` and `native/src/emit/context_load.rs`, the shared measurement in the latter.

### (6) The close pass, the README and this tree carry the report {mechanical}

- `context-kit/templates/close-brevity.md` step 1 gains a last sentence: "Then run `--emit context-load`: a role whose load grew is walked like a grown file."
- `context-kit/README.md` §Use lists `--emit context-load`, and its install step names `check-context-load` beside `check-surface-ratchet` as waiting on a step of the adopter's: binding `CONTEXT_KIT_LOAD_LIMITS`.
- `scripts/gates.list` registers `check-context-load`. This tree binds no limit in this unit: the shipped lead and agent-execution templates stand above the trim's size aim until the queue's `instruction-template-trim` cuts them.
- `doctrine-kit/DOCTRINE.md`'s re-phrased digests, deltas 1 and 2, regenerate `CLAUDE.md`'s digest block with `--install-doctrine`, and `--emit always-loaded --ceiling` re-stamps the ceiling file in that commit.
- `.workflow/release-declarations.md` gains a bullet for the report, the gate and the three knobs, and one for the three doctrine rules.

## Producers and consumers

- **Producers:** the consumer's surface files, agent definitions, skill files and the templates their directives name, read from the tree; the hook command for the report's live hook body; `CONTEXT_KIT_LOAD_LIMITS` from the consumer's knob file, empty by default. Every knob row has a default, so the report resolves in every configuration and the gate is clean with no limit bound.
- **Consumers:** `--emit context-load` prints every role; `check-context-load` reads the same library measurement, the hook piece at the budget, and fails a bound role or piece. The close-stage brevity pass reads the report (delta 6).
- **Every field has a reader:** a row's total and limit are read by the gate's red condition, its pieces by the reader moving a rule out, and the `+skills` mark by the reader of an undercounted row.
- **The doctrine rules** (deltas 1 to 3) are read by every session through the digest and by the build ritual's instruction-surface check; check-doctrine-registration holds the regenerated digest to the rule text.
- **Obligation over a corpus:** each `CONTEXT_KIT_LOAD_LIMITS` key must name a class or an existing role; an empty knob satisfies it. A dispatched session loading the session-start hook's output is inferred from this tree's dispatched sessions, which receive the brief on compaction; build confirms it at the harness's hooks page.
- **Roster-holding readers of the minted names:** `--emit knob-roster` and the knob-file template read the kit's defaults table, so the three knobs reach them by derivation; the enforcement map and the install-evidence page read `gates.list` and the descriptor.

## Existing sections updated

The roster is from `git grep -n -E "Load-trigger residency|Always-loaded shape|Content-tiering / SSOT|CONTEXT_KIT_RATCHET_PATHS|close-brevity"` over the tracked tree outside `docs/posts`, less the hits that cite a rule or the template by name and read unchanged (the registration gate's fixtures, delegation-kit's agent-type rule, the amendment template, the close shim), plus the files the arm and the gate add.

- `doctrine-kit/DOCTRINE.md` *Load-trigger residency* — delta 1; *Content-tiering / SSOT* — delta 2; *Always-loaded shape* — delta 3.
- `CLAUDE.md`'s doctrine digest — deltas 1 and 2; `.workflow/surface-ceiling.txt`, re-stamped with every governed file the deltas grow — deltas 1, 2, 4, 5 and 6.
- `context-kit/SPEC.md` §The load report and §Layout and configuration's directory knobs — delta 4; §The load limits, its knob and the layout listing — delta 5.
- `native/src/knobs/context_kit.rs` — deltas 4 and 5; `native/src/emit/context_load.rs` and the arm table — delta 4; `native/src/gates/context_load.rs`, the gate registry in `native/src/gates/mod.rs`, `context-kit/checks/check-context-load.gate` and its fixture pair — delta 5.
- The new-gate fan-out (docs/projection-fan-outs.md §The new-gate fan-out): `context-kit/smoke/install.sh`'s registry heredoc, `docs/enforcement.md`, `docs/check-graph.html` and `docs/value.md`'s rollup block — delta 5.
- `context-kit/templates/close-brevity.md`, `context-kit/README.md`, `scripts/gates.list` and `.workflow/release-declarations.md` — delta 6.
- `docs/footprint.md` and `docs/value.md`, which the template's growth moves — delta 6.
- `docs/doctrine-kit/DOCTRINE.md`, `docs/context-kit/SPEC.md` and `docs/context-kit/README.md`, the generated mirrors — all deltas; `docs/llms-full.txt`, which carries `docs/enforcement.md` and `docs/value.md` in full — deltas 5 and 6.

## Retired spellings

- None — every change re-phrases a rule under its standing name or adds an arm, a gate and knobs beside the existing ones.

## Definition of Done

- [ ] **Causal completeness** — every point of SPEC §The causal-completeness check holds for each new state, event, interface and obligation.
- [ ] **Instruction surfaces: instruction only** — replacement text for a template, agent definition or shim carries no grounds; a delta places them (the Content-tiering / SSOT rule).
- [ ] **Merged with no information lost** — each addition re-phrases the canonical-spec text it refines rather than appending to it; the merged spec reads as one document a reader who never saw the amendment can use alone.
- [ ] **Amendment deleted** — this file removed on merge; none remain for the component (`ls SPEC-*.md`).
- [ ] **Removals propagated** — every name this change retired is declared in `## Retired spellings` above, and `check-amendment-retired-spelling` runs each declaration against the whole tracked tree, not against the specs alone.
- [ ] **Gaps filed** — cross-component gaps discovered during the work filed as debt tasks (a build-time causal gap is resolved that session, not deferred).
