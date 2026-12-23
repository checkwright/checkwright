# TASK-QUEUE.md — Checkwright work queue

## Iteration: session-handover-pass

  **Set record**

  **The unit set (lead direction, 2026-12-23, its ranking corrected on one row by scope):** three debt units promoted, `scratch-repo-git-locators`, `crate-test-host-assumptions` and `test-path-spelling-lint`. For spec to author and promote: `compaction-handoff-decision` with `agent-brief-type-key` in one amendment, `context-load-residue`, `empty-agent-set-red`, `kpi-loop-doctrine`, `battery-write-cost` and `layer-duplicate-review`. `battery-write-cost` leads the "if room" group: it is the board's one `iteration`-class row whose surface the set carries, and its part 1 rewrites the function the locator fix edits.

  **Scope's escalations ruled (lead decision, 2026-12-23):** `test-path-spelling-lint` joins the set in B1, and its lint is widened to the third form its recurrence names. The set, the lanes and the cut stand as recorded. `context-pressure-signal` stays iceboxed, and spec rules whether the clear answer discharges it.

  **Lanes (2026-12-23, scope's proposal, taken by the lead):** the native batches run one at a time. B1 scratch-repo-git-locators, crate-test-host-assumptions, test-path-spelling-lint, then battery-write-cost. B2 compaction-handoff-decision and agent-brief-type-key. B3 context-load-residue, empty-agent-set-red, and any crate work kpi-loop-doctrine's amendment asks for. B4, prose and templates, layer-duplicate-review and kpi-loop-doctrine's doctrine half, runs beside a native batch. If the iteration must shrink, layer-duplicate-review goes first, then battery-write-cost's part 2.

  **Cut (2026-12-23, scope's proposal, taken by the lead):** `split-layout-subject-start`, a stamp-grammar change every adopter reads, for reads that fall back to their no-start branch; `untrusted-loader-variables`, `device-prefix-shm-write` and the new `xargs-find-old-read`, one guard batch that shares no surface with this set and moves guard verdicts both ways; `suite-reuse-module-reach`, `iteration`-class but on a surface the set does not carry and behind a soundness ruling; `gate-helper-duplicates` and `catalog-refresh-full-form`, behind the set.

  **Seam (2026-12-23, scope):** mechanism ships the clear answer, the state format, the notes part, the posture knob, the type-keyed agent brief, the load checks, the empty-set reds and the KPI loop's rule. Consumer config holds each project's state command, posture value, agent types and its KPIs with their targets. No adopter name, host or figure of an adopter's enters tracked text.

  **Composition (2026-12-23, scope):** bundled — context-kit's four entries, the scratch builder `battery-write-cost` and the locator fix share, and one release; drain 9 against inflow 7.2; fixed 28.51 per-unit 9.94 floor 3.

  **Supersession (2026-12-23, scope):** battery-write-cost — reshaped by scratch-repo-git-locators, which goes first in the same function. The iceboxed context-pressure-signal — reshaped by compaction-handoff-decision and not discharged by it (2026-12-23, spec): the clear answer is asked for at a task boundary, and nothing in it warns a session before the harness compacts. item-spend-limit — reshaped by kpi-loop-doctrine, whose per-item instance it is, so it waits. The rest searched independent.

  **Push need (2026-12-23, inside the budget):** 1 against 2 — the closing push; crate-test-host-assumptions is proved locally and confirmed by that push's advisory run, which binds nothing.

---

## New Features

## Technical Debt

### scratch-repo-git-locators

[not-icebox-eligible: 2026-12-23 the lead ruled it an early slot in the next scope]

The tracked-tree scratch writes to the committing repository when a battery runs under an exported `GIT_DIR`. `tracked_scratch` (native/src/emit/csmoke.rs), reached from `check-fence-run`, runs `git init` with the locators inherited, since a new scratch holds no `.git` mark yet. In a linked worktree's hook, `git init` then writes `core.worktree` into the clone's shared config (`core.bare = true` without `GIT_WORK_TREE`), and the main worktree refuses every work-tree command until the key is removed. The seed commit aims at the linked worktree's branch.

**Early slot (lead decision, 2026-12-23):** the next scope takes this first among the debt, since it can write a clone's shared git config.

**Deliverable:** fix: build every scratch repository without `proc::GIT_REPO_LOCATORS`, sweeping the other native `git init` and `git clone` sites (agents_md_smoke, both csmoke scratches, demo, front_end_parity, upgrade_smoke, and the installer smoke's staging and untracked clones). A case runs `check-fence-run` under `GIT_DIR` and compares the repository's config and refs before and after.

**Cost while deferred:** a consumer's own hook running `--run` from a linked worktree can break the main worktree; the placed hook never selects the member. Half a build session, inferred. Filed 2026-12-23 by handler-operands-pass' close from its inbox bullet; re-verified 2026-12-23 at scope by a probe in a throwaway repository: `git init` under a linked worktree's `GIT_DIR` wrote `core.bare = true` and the main worktree refused `git status`. The spawn funnel's strip (`proc::command`) misses it, since an unmarked directory reads as no other repository. Owner lookup: `GIT_REPO_LOCATORS`, `git init` in this file and the disposed-findings record, none; owner gate-sdk/SPEC.md §Consumer smoke.

### crate-test-host-assumptions

Two crate tests judge the host rather than the code, and each reds an advisory leg. `a_timed_out_turn_calls_the_producer_and_its_failure_is_soft` (native/src/emit/foreign_run.rs) gives its adapter one second and reads `PAUSE` only if the child's `bash` started and wrote `WALL` within it, so a slow start reads `OK` (advisory run 51030374480, Windows on aarch64). `a_second_holders_unpaired_marker_leaves_every_file_unwritten` (native/src/emit/install_lifecycle.rs) tests `starts_with` on the unresolved path against a refusal spelling the resolved one, so it fails on macOS and both Windows legs (advisory run 51203473564), and its three unwritten-file assertions have never run there.

**Deliverable:** debt: the first proves the timeout path at any host speed, the child's `WALL` written before the bound that matters; the second compares the resolved spelling, or the file name and the message alone. Witness the second locally under a `TMPDIR` reached through a link; close reads both on its push's advisory run.

**Cost while deferred:** a standing red on the advisory run hides a new one. A quarter of a build session, inferred. Filed 2026-12-23 at scope from two inbox bullets of that day, handler-operands-pass' close; re-verified by reading both tests, the slow start being the filer's inference. Owner lookup: both test names, `flak` in this file and the disposed-findings record, none; owner gate-sdk/SPEC.md §check-crate-arms.

### test-path-spelling-lint

[recurrence: 2026-12-19, 2026-12-23]

A Windows-only test-path defect recurred two iterations running (a748c10a4, then 439f64df9): production built a run dir with `walk::child`, which joins with a forward slash, while its tests built the expectation with `Path::join`, a backslash on Windows. Both went red only on the remote `crate-tests-windows` legs (gates runs 49116565915 and 49164942338), each costing a push to find.

**Deliverable:** debt: one shared expected-path constructor the crate tests call wherever production composes through `walk::child`, or a lint (a `check-path-dialect` arm or a sibling) flagging a test comparing a `walk::child`-built path against a `Path::join`-built expectation, with a fixture pair.

**Widened 2026-12-19 at scope, from a bullet adopter-guard-pass' close filed that day:** the lint also covers a crate test whose literal sample path opens with a one-letter directory. Production reads `/w/a` as drive `w` on Windows, so the test passes on Unix and failed on both `crate-tests-windows` legs (advisory run 50501638878); that test is fixed. The comparison above would miss it, so the lint needs a second arm that reads literals.

**Widened 2026-12-23 (lead decision):** a third arm covers a test that compares a path spelled from its scratch root with one production resolved, the `install_lifecycle` form below: green where the temp root is its own canonical path, red where it is a link or a short name. A tree that still holds the form is the arm's `bad/` fixture.

**Recurred 2026-12-23, a third spelling:** the `install_lifecycle` test compares a path as the scratch spells it with production's resolved spelling, red on macOS and both Windows legs (advisory run 51203473564). [crate-test-host-assumptions](#crate-test-host-assumptions) fixes that test alone.

**Cost while deferred:** each recurrence costs a remote round and a push. About a third of a build session, inferred. Filed 2026-12-14 by agent-dir-adopter-pass' close drain from a 2026-12-14 build bullet; re-verified: both commits exist and `walk::child` joins with `/` in native/src/walk.rs. Not fixed at the drain: a lint is a born-native gate with a fixture pair. Owner lookup: `walk::child`, `Path::join` in this file and the disposed-findings record, none; owner gate-sdk/SPEC.md §check-path-dialect.

## Deferred

### compaction-handoff-decision

[cost: event/low] [surface: context-kit]

A main session has no deterministic answer to "is it safe to clear me now?", and the session after a clear has no brief built from tracked and live state. Filed as the choice among compaction, a clean handoff and a compaction limit, made on measurement (operator direction, 2026-12-20, on `context-load-checks`; split off at context-reach-pass' scope, lead decision, 2026-12-21).

**Operator direction, 2026-12-22 (adopter-relayed, not a ruling):** build the handover brief and the main-session clear signal.

**Deliverable:** feature, design-pending, for spec to author with [agent-brief-type-key](#agent-brief-type-key):

- **The clear answer.** A command says whether clearing is safe. A yes needs no agent running, no uncommitted or in-flight work and every open duty filed, and it asks the session to write down directions given only in chat. The user types the clear; nothing here starts a session.
- **It fails closed (lead direction, 2026-12-23).** A source that cannot be read, or cannot tell, answers `clear no` with that source as the reason. Cases cover a test run or other background job still going, and an agent launched moments ago that no record shows yet, the two misses an adopter's independent review found.
- **The state format, a draft.** One fact per line, tab-separated `kind, subject, value, source, read time`; `state none` when empty; the last line `clear yes|no` with its reason, source and time. A consumer's own command can supply the facts of its own store, so the format is a contract: spec escalates the draft to the lead before settling it, for an adopter to read (lead direction, 2026-12-23).
- **The notes part.** Bounded, for what no store holds: peer agreements, refusals, reasons behind code choices, warnings. A note carries who said it and when, and is rehomed or dropped at the next clear. A note is never a permission.
- **The posture.** A consumer-selectable setting with `off` among its values. The lead leans to a clean handover at a task boundary, compaction as the mid-task fallback.

**A trial, its measure named first** (doctrine-kit/DOCTRINE.md, *Name the revert signal first*). The failure census shows no rise in refusals with context size or after a compaction. An adopter's sample found wrong carried facts rare and stale ones all task state, which printing live state at session start fixes without a clear. So the benefit of clearing is unproven, and spec names the baseline and the revert signal before the posture ships. The measure compares cleared sessions with compacted ones that also print live state, on look-ups, lost duties and redone work, and needs a reading of carried-summary size.

**Cost while deferred:** a main session is cleared on a guess or carried through compactions, and whatever only its context held is lost unseen. One and a half to two build sessions with the spec, inferred. Filed 2026-12-21 at scope, rewritten 2026-12-23 at scope. Owner lookup: `clear`, `handover` in this file and the disposed-findings record, the iceboxed [context-pressure-signal](#context-pressure-signal) only, which this unit does not discharge; owner context-kit/SPEC.md §The session-context hook.

### agent-brief-type-key

[cost: event/low] [surface: context-kit]

`CONTEXT_KIT_AGENT_COMMANDS` runs one command list for every agent type and hands the command no type, so a consumer cannot give one agent type its own live brief.

**Deliverable:** feature, design-pending: the agent type handed to each command, or a type-keyed form of the knob, with context-kit/SPEC.md §The agent brief and a fixture. Taken with the handover brief of [compaction-handoff-decision](#compaction-handoff-decision) (lead decision, 2026-12-23).

**Cost while deferred:** a per-type live brief is carried by every type or by none. A quarter of a build session, inferred. Filed 2026-12-23 by handler-operands-pass' close from its inbox bullet; re-verified by reading native/src/hook/agent_context.rs and the knob's roster line. Owner lookup: `AGENT_COMMANDS`, `agent type` in this file and the disposed-findings record, none live; owner context-kit/SPEC.md §The agent brief.

### consumer-ranked-guard-digest

[cost: event/low] [surface: guard-kit]

`--emit guard-primer` prints the kit's own ranking of the most-hit refusals, the same rows in every tree. In adopter sessions a guard rule set too long to act on was learned only from refusals. Split from `context-load-checks`' deliverable (f) at context-reach-pass' scope (lead decision, 2026-12-21); the carrier half ships with the parent.

**Deliverable:** feature, design-pending: a digest ranked from the consumer's own refusal record, generated and freshness-gated, beside the kit ranking.

**Cost while deferred:** a session meets the guard rules its tree refuses most only at the refusal, paid at the first hit after each session start or compaction. Half to one build session with a spec ruling, inferred. Filed 2026-12-21 at scope, split from its parent. Owner lookup: `guard-primer` in this file and the disposed-findings record, the parent alone; owner guard-kit/SPEC.md §guard-primer.

### layer-duplicate-review

[cost: event/low] [surface: context-kit]

One rule kept in several layers drifted, and a page-size ceiling pushed a copy out of one layer, twice in adopter sessions. Split from `context-load-checks` at context-reach-pass' scope (lead decision, 2026-12-21).

**Deliverable:** feature, design-pending: a guided review, no gate, of the same rule in two layers and of segments that should become a skill or an agent type, narrowed to rules kept outside the carry file. A rule moved into `CONTEXT_KIT_CARRY_FILE` has one source packaged per role, and the load report names each role reaching a rule through two pieces (context-kit/SPEC.md §The carried rules, §The load report).

**Cost while deferred:** a duplicated rule drifts between layers and a ceiling can push its only reachable copy out, paid at each touch of a layered rule. Half a build session, inferred. Filed 2026-12-21 at scope, split from its parent. Owner lookup as its parent's; owner doctrine-kit/DOCTRINE.md, *Content-tiering / SSOT*.

### context-load-residue

[cost: event/low] [surface: context-kit]

The load checks of `context-load-checks`' deliverable (d) that no shipped mechanism covers, split off at context-reach-pass' scope (lead decision, 2026-12-21). `CONTEXT_KIT_BRIEF_BUDGET` and `check-context-load` already hold this kit's brief under the harness's 10,000-character hook limit.

**Deliverable:** feature, design-pending: a check that the rules load. It reds an unresolved `@` reference in a surface, a brief budget above the harness limit or `off` while the hook is set, another session-start hook's output past the limit or printing a pointer where a file was meant, and a session-start registration whose matcher skips compaction.

**Widened 2026-12-23 at scope:** (1) the load report counts a definition's preloaded skills, which context-kit/SPEC.md §The load report's honest limit leaves out behind a `+skills` mark (lead direction, 2026-12-23). (2) A landed or closed direction prints in the session brief as its name, stamp and path alone; only an open one keeps its text, which nothing else holds (inbox bullet of 2026-12-23, handler-operands-pass' close). Today `--directions` (lifecycle-kit/SPEC.md §The journal arm) prints both in full, a sixth of this tree's brief by the filer's count.

**Cost while deferred:** a rule that never loads, or loads as a truncated preview, fails silently in every session needing it; the shipped budget covers this kit's own brief alone. Half a build session with a spec ruling, inferred. Filed 2026-12-21 at scope, split from its parent. Owner lookup as its parent's; owner context-kit/SPEC.md §The load limits.

### domain-term-qualify

[cost: event/low] [surface: docs] [not-icebox-eligible: 2026-12-21 debt the domain model page owes, drained as per-kit build batches, so age is no signal]

Existing prose uses scope, stage, track, lane, grant and queue bare where the domain model page, docs/domain-model.md, has them qualified. The scope survey of 2026-12-13 (survey record) counted, over 781 tracked markdown files, bare stage 4125, queue 2733, scope 1149, grant 601, lane 129 and track 37 hits, most of them compounds or mechanism names that stay.

**Deliverable:** debt: qualify each bare use carrying the delivery-tool sense, "scope stage", "iteration stage", "roadmap track", "test lane", "operator grant", "queue file", across SPECs, templates and docs pages, batched per kit; identifiers, skill names, stamp grammar and knobs stay. The `.claude/` directory is already qualified and out of this sweep. A judged sweep: which sense a hit carries is not decidable from its text, so no gate holds it.

**Cost while deferred:** a reader arriving from a delivery tool's vocabulary meets the bare words in the other sense. Several build sessions of judged reading, inferred from the counts. Filed 2026-12-13 at scope, split off the domain model page's unit when its sweep measured wide. Owner lookup: `qualif`, `scope stage` in this file, none; owner docs/domain-model.md.

**Detached from its landed slice (2026-12-14, lead triage ruling, option a):** this body no longer cites that slice, so the roadmap-lag arm reads no row for it, and its per-kit batches land as build batches of this one entry, never as queue splits; it stays untagged debt.

**Batches:** site-kit swept 2026-12-21 at designation-homes-pass, no edit owed: none of its 21 hits carries the delivery sense. Track is git's, scope is CSS's, a token's or plain English, and the render fixture's queue header is a compound. Next by raw count that day was context-kit, at 113, taken as a second batch the same iteration (lead decision, 2026-12-21): site-kit owed no edit. context-kit swept the same day: the bare iteration-stage uses its SPEC and close-brevity template carried are qualified, the first in each list item or paragraph, a later one there reading back to it. Its grants are permission entries, its tracks git's or a verb, and its compounds stay: close-stage, stage cursor, stage session, queue index.

### task-id-source

[cost: event/high] [surface: canon-kit]

Eleven gates outside queue-kit read the queue file only to resolve a task slug: amendment-queue, deprecation-task, supersession, todo-task-liveness, provenance-seam's queue-slug arm, evidence-baseline, evidence-manifest, test-control and gate-exemption-tasks, and line-width and fence-balance as exemptions. A tree tracking work in a delivery tool keeps a stand-in queue file for them alone. The count is an adopter's, not re-run here.

**Deliverable:** feature, design-pending: a task-liveness command knob a delivery tool answers, as an alternative to the queue file, read by every one of those gates; spec settles the command's contract and whether one knob serves three kits.

**Cost while deferred:** an adopter with its own delivery tool maintains a second work record for these gates. About a spec session and a build session across canon-kit, evidence-kit and gate-sdk, inferred. Filed 2026-12-13 into the inbox after adopter-verdict-pass' close from an adopter's domain-model review. Owner lookup: `task-liveness`, `stand-in queue` in this file and the disposed-findings record, none live; `per-gate-surface-knob` is adjacent and distinct, its subject the source corpus; owner queue-kit/SPEC.md §The queue format.

**Amended 2026-12-17 (lead decision on a second ask):** todo-task-liveness, deprecation-task and supersession already take `CANON_KIT_TASK_LOOKUP_CMD`, so eight of the eleven remain, and the second ask names `check-gate-exemption-tasks`. Proposed home: `GATE_SDK_TASK_LOOKUP_CMD` with a timeout knob, default empty, under the canon-kit resolver's answer contract, the canon-kit knob deriving its default from it as the queue-file knobs do. An extension, not a recurrence.

### marker-block-freshness

[cost: event/low] [surface: gate-sdk] [not-icebox-eligible: 2026-12-21 an adopter's standing ask; the next scope ranks it]

No shipped gate byte-compares a marked block in a hand-written page against a consumer-declared emitter command, so each adopter writes its own freshness gate, and this tree's fresh-gates repeat that shape.

**Deliverable:** feature, design-pending: one gate over a packed knob of rows (page, block key, command, input globs) that declares `# projection:` through the knob and couples on the input globs, weighed against the shell escape hatch that already serves a consumer.

**Cost while deferred:** each adopter hand-writes one gate per generated block. About a build session with a spec ruling, inferred. Filed 2026-12-13 into the inbox after adopter-verdict-pass' close from an adopter's ask. Owner lookup: `marker block`, `freshness` in this file and the disposed-findings record, none live; owner gate-sdk/SPEC.md §check-projection-roster, the projection declaration it reads.

### user-scope-settings-audit

[cost: event/high] [surface: guard-kit]

A manual cleanup found five live defects in an operator's user-level settings that nothing reads: allow rules naming an absent script, a read-looking allow that can write (`sed -n`), an `autoMode` list missing the defaults splice so the built-in environment entries were silently replaced, shadowing (per-model `modelSettings` keys over the top-level key; a user-level `subagentPromptCacheTtl` while the tree's agents declare `cacheTtl`), and project-specific absolute paths at user scope.

**Deliverable:** feature: `compare-settings-allow` (advisory, close audit) extended to read the user-level settings file for those five classes, advisory because user scope is off-tree and not hermetic; and one hermetic gate refusing a tracked project settings file carrying `autoMode`, which the harness ignores at project scope.

**Operator direction, 2026-12-11 (lead-relayed, not a ruling):** the extension and the hermetic gate.

**Cost while deferred:** each such defect lives until a manual audit finds it. One spec amendment plus half a build session, inferred. Filed 2026-12-11 by the lead's gap bullet after price-class-pass' close, promoted at the next scope. Owner lookup: `compare-settings-allow`, `autoMode`, `user-level`, `user scope` in this file and the disposed-findings record, none; owner guard-kit/SPEC.md §compare-settings-allow.

### kpi-loop-doctrine

[cost: event/low] [surface: doctrine-kit]

The craft rule *Name the revert signal first* names a baseline and a revert signal before a process change lands and leaves the rest to the adopter. Nothing holds a measure to a target or schedules its re-measure, and this repo's drift report carries measures with no baseline, target or decision count. Adopter evidence: a one-shot triage notice ignored for five days, an advisory hint ignored 85 times in 157.

**Deliverable:** feature: extend *Name the revert signal first* into the loop (operator aligns objectives; the session sets KPIs, targets and means, re-measures and adjusts) rather than adding a rule. Each consumer binds its KPIs under Policy-as-choice. No default period: re-measure on the counted event and decide after N events sized from the measured rate, any floor keyed on an event or a count, never a date, or none, for spec to rule; a KPI pausing with its objective. The re-measure is a tool's or a duty's, never memory's. Means rank: remove the cause, derive, deterministic check, read. This repo binds three or four drift measures with baselines and targets, governance share priced before it leads (today a byte proxy).

**Operator direction, 2026-12-11 (lead-relayed, not a ruling):** the loop, its home in *Name the revert signal first*, and running it here. **Operator direction, 2026-12-19 (adopter-relayed, not a ruling):** a review waits on a sample count or a named event, never a date, which that rule now carries; it replaces the daily floor this entry first set.

**Widened 2026-12-23 at scope (lead direction):** the operator holds that success depends on measurements and on audits of them (lead-relayed). An adopter's audit found this repo's KPIs measured and rarely acted on: overhead share and knowledge friction decided nothing, the other bundled KPIs carry no target or decision count, and nothing retires a KPI. Design idea for spec to weigh: a KPI decision is typed, as work changed, reverted, measure fault, or no change with its reason, and past the revert line "no change" is refused. A KPI that decides nothing has a route to retirement.

**Cost while deferred:** this repo's drift measures move with nothing deciding on them. One doctrine amendment, a drift-kit binding and this repo's KPI set, inferred at a build session; the priced share reads the weighted reading the landed `price-class-grammar` ships. Filed 2026-12-11 by the lead's gap bullet after adopter-order-pass' close, promoted at the next scope. Owner lookup: `revert signal`, `baseline` in this file and the disposed-findings record, the iceboxed [kpi-cost-per-unit](#kpi-cost-per-unit) only, a different measure; owner doctrine-kit/DOCTRINE.md, *Name the revert signal first*.

### item-spend-limit

[cost: event/low] [surface: drift-kit]

drift-kit's task-economics arm reads spend per consumer work item, and no limit exists. Data-free adopter ask: a declared per-item limit on priced spend (the weighted reading or `cost=`, never raw tokens) and on failed rounds (a revise or a red gate), severity-weighted, over a window opening at the item's design decision; on breach a notice to the human, or a consult filed where the actor is an agent under a deterministic rule; never a block.

**Deliverable:** feature: the limit as the per-item instance of [kpi-loop-doctrine](#kpi-loop-doctrine), re-measured per round event; spec places the notice and the consult route (delegation-kit carries the agent half).

**Adopter weight (2026-12-11, lead-relayed, not a ruling):** lower; it needs the weighted reading first.

**Cost while deferred:** an item's overrun is seen only by reading the arm. One spec amendment plus half a build session, inferred; the weighted reading it needs landed with `price-class-grammar`. Filed 2026-12-11 by the lead's gap bullet after adopter-order-pass' close, promoted at the next scope. Owner lookup: `spend limit`, `per-item` in this file and the disposed-findings record, none; owner drift-kit/SPEC.md §The task-economics arm.

### gate-budget-retirement-review

[cost: event/low] [surface: gate-sdk] [not-icebox-eligible: 2026-12-19 an adopter's standing ask, the Adopter weight paragraph]

Enforcement-first buys a gate against a budget of count, runtime and maintenance, and nothing measures or holds the count: this repo's `scripts/gates.list` grows each iteration, and no audit-roster class asks whether a gate's cause can now be removed.

**Deliverable:** feature, design-pending: a kit check holding a consumer-calibrated gate-count budget, off among its settings (doctrine-kit/DOCTRINE.md, Policy-as-choice), and/or a cadence-keyed retirement review asking per gate whether its cause can be removed, either a shipped seed class under lifecycle-kit's `templates/audit/` or an arm; spec places it and settles the budget's unit.

**Adopter weight (2026-12-11, lead-relayed, not a ruling):** an adopter would adopt both halves if shipped as a kit check.

**Cost while deferred:** the battery grows with no review of what could retire. About half a build session with a spec stage, inferred. Filed 2026-12-11 by adopter-order-pass' close from the lead's inbox bullet. Owner lookup: `gate count`, `gate-count`, `retirement review` in this file, the disposed-findings record and the kit SPECs, none; owner gate-sdk/SPEC.md, lifecycle-kit/SPEC.md §The audit roster.

### benchmark-ab-experiment

[roadmap: later/adoption] [cost: once/low] [surface: drift-kit] [roadmap-summary: A controlled experiment measuring drift with and without governance.]

a controlled A/B trial.

**Cost while deferred:** zero — the self-referential drift-trajectory route already carries the claim this rung would upgrade, and the measurement half it consumes ships independently; what is foregone is an externally-comparable number the project does not currently claim. The controlled differential experiment: same model, same dependent-task series, two arms (ungoverned loop vs Checkwright-governed), drift *accumulation across the series* as the metric — a governance layer's effect, not a model leaderboard number. Metric axis: Drift-Bench's "satisfiable drift". Substrate/vocab primaries: seqBench (arXiv 2509.16866), Drift-Bench (arXiv 2602.02455 — real title "Diagnosing Cooperative Breakdowns in LLM Agents under Input Faults via Multi-Turn Interaction"; the "Decomposing Reasoning Into Failure Types" expansion is confabulated, do not repeat it), Lost-in-Conversation / FlowBench as prior art. Surfaced 2026-07-08 inside adoption-track; split out 2026-07-09 — the self-referential route (drift-trajectory) ships first and this rung upgrades the claim only if demand attests it. The experiment's measurement half — per-stage, per-model, price-weighted token burn off harness transcripts — is the stage-economics meter (drift-kit/SPEC.md §The stage-economics meter); this rung consumes it rather than rebuilding it. Nearer use of that tool: verifying the split-lead posture's savings (lifecycle-kit/templates/lead.md §Economics). Surfaced 2026-07-15 by the per-stage budget analysis that motivated that posture.

### hosted-attestation-service

[roadmap: later/commercial] [cost: event/low] [surface: evidence-kit] [roadmap-summary: Gate runs verified by a neutral party no committing agent can touch.]

hosted attestation. The team/paid rung: gates verified server-side by a party the committing agents cannot touch — hosted gate runs as a neutral attestation, cross-repo drift dashboards, maintained rulesets. A service, not code: cloning the kits does not clone the neutrality or the ops. No longer demand-gated: the operator direction, 2026-10-25, lead-relayed (not a ruling), advances the track. Its tree-side first unit, the gate-run Statement, landed at machine-verdict-contract-pass (evidence-kit/SPEC.md §The gate-run predicate); the service half, outside this tree, stays the operator's. Hosting and sequencing decisions are in the operator's local brief, and its prerequisite mechanism has landed (lifecycle-kit/SPEC.md §Multi-operator semantics). Its single-repo statistics half split off as `iteration-statistics-view`, landed at site-health-statistics-pass (operator direction, 2026-10-17, on consult advice, lead-relayed, not a ruling); the cross-repo dashboards stay here. Surfaced 2026-07-07.

**Cost while deferred:** zero — this is a service rather than tree mechanism, so nothing rots; the residue is that gate runs stay self-attested, which binds only when a party the committing agents cannot touch is asked to trust them.

### design-partner-preview

[roadmap: now/adoption] [cost: event/low] [surface: drift-kit] [roadmap-summary: A small observed preview measuring first green, first useful red and retention on real installs.]

a narrow external preview before any broad announcement: a preview cohort whose composition is set in the operator's private brief, the first install observed live and the rest arriving through the observation record, instrumented for time-to-first-green, first useful red, false-positive dispositions, and 7/30-day retention per kit. It is the first rung on this queue whose deliverable is **evidence from outside this tree** rather than a tree change.

**The TREE HALF landed in `external-install-evidence`** — drift-kit/SPEC.md §The install-observation record and §The install-evidence projection, the `--emit file-install` capture arm, and `docs/install-evidence.md` behind `check-install-evidence-fresh`. What is kept here is the expensive half: operator hours and a calendar window of thirty days or more, running beside later iterations and never inside a stage session. What re-promotes this entry is an observed install, not another tree change.

**Sequencing is the load-bearing part.** The preview runs *before* [benchmark-ab-experiment](#benchmark-ab-experiment), so pilot findings shape that experiment's task classes and metrics rather than being retrofitted to them; per-gate true/false-positive history and profile retention are preview deliverables, not pre-launch builds. The launch direction behind it stays in the private brief; this entry is the queue-visible rung.

**Expected FIRST FINDING, not a precondition** (facts restated to the current floor, operator direction, 2026-10-11, lead-relayed, not a ruling): today's quick start is a one-line install under POSIX sh or PowerShell; bash is owed only by a runnable fence or a registered shell gate; native Windows needs Git for Windows for `git` (docs/requirements.md). So the merged channel gives the installer no delta: those host-floor facts are the observation's output, not its input.

**Refused, grounds carried forward:** parking behind `native-windows-bash-floor` (landed 2026-09-18) or the git-only-floor discharge (the trigger is what the preview measures); the icebox (the highest cost-while-deferred in the intake).

**Operator direction, 2026-09-27, on consult advice:** the cohort is one observed install, then the installers the catalogs and the plugin marketplace send; the ledger's `catalog-then-plugin` ruling discharged 2026-09-29. The catalog submission it ordered after that install went first, 2026-12-04, on the operator's later go-ahead; the rest re-promotes on the first observed install.

**Readiness holds discharged:** v0.26.0's repaired front door and `front-door-container-rehearsal` at preview-readiness.

**Operator-seat installs count toward the observed install (operator direction, 2026-10-25, lead-relayed, not a ruling, revising 2026-09-29's that they gate nothing):** an agent session in one operator project on `prose` and one in a second on the full technical profile, each from a lead-drafted cold prompt, then friends on their own machines. `op-01` and `op-02`, both `prose`, were filed 2026-10-25; `op-02` stopped at init's commit, fixed at install-commit-hooks-pass.

**Installer-only adoption (operator direction, 2026-12-01, lead-relayed, not a ruling):** the observed install is the adopter projects', made through the installer, not a stranger's. Both were asked to switch and to report the install, proof, red and checkin fields, through the lead.

**Comparison arm (operator direction, 2026-10-17, lead-relayed, not a ruling):** where the metrics allow, beside a custom-CI baseline and one named same-seat entrant, on mistakes caught, setup effort, interruptions and retention.

**Cost while deferred — still the highest of its intake, and now the more exposed half.** Every claim that would be strongest with external evidence still rests on internal dogfooding, and the channel that would carry it is built and reading zero: the published page states an honest `0` on every pass while the volume of unattested governed surface keeps growing. Deferring it also defers [benchmark-ab-experiment](#benchmark-ab-experiment) (sequencing, above). Surfaced 2026-08-02 at close.

### external-gate-quality-evidence

[cost: event/low] [surface: drift-kit]

durable, published evidence of **gate quality as experienced outside this tree**: per-gate true/false-positive history, the disposition of each red a non-author hit, and whether a red changed behaviour or was worked around. The direct answer to the standing threat that a false positive converts the enforcement advantage into bypass and distrust — every blocking gate raises the stakes of a wrong red.

**Why it is not just a report.** The tree already publishes evidence projections, so the mechanism exists; what does not exist is a *population* to measure. A red in this repo is authored and dispositioned by the same party, which cannot distinguish a gate that is right from a gate whose author agrees with it.

**The record's FIELDS landed in `external-install-evidence`**, settling the open design question the deferred form carried: the collection surface is a new capture stream — the observation record's `red` line, with its closed `<verdict>`, `<disposition>` and `<behaviour>` sets — rather than a field on a disposition this tree already records, the disposition being measured being the *adopter's*. What is kept here is the evidence itself, which accrues only once observations exist; `docs/install-evidence.md` publishes zero reds today, and a population is what re-promotes this entry.

**The bundle with [design-partner-preview](#design-partner-preview) was not convenience.** This entry's own carry sentence rules the history unrecoverable — it cannot be retroactively collected, and starts accruing only once someone decides to record it — so a protocol landing without the gate-quality fields designed into it would have sent the first installs' reds somewhere this baseline can never read. There was one chance to fix the record's fields and it is spent.

**Cost while deferred — moderate, asymmetric, and no longer unrecoverable.** The gate-quality claim still rests on fixture pairs and a green battery, which prove a gate does what its author specified and say nothing about whether that was the right thing to specify. The irreversible half is discharged: the record exists, so the history starts accruing at the first observation rather than never. What remains is that the first externally-hit false positive is argued from anecdote until a population exists. Surfaced 2026-08-02 at close, in the same intake pass, as the last of the growth half.

### record-stamp-encoding-compression

[cost: event/low] [surface: queue-kit] [recurrence: 2026-09-03] [not-icebox-eligible: 2026-09-22 operator direction, 2026-09-01; evicting it would drop a standing direction]

buy discrimination in the queue's record stamps by RE-ENCODING them rather than by adding text, the deferred pool's per-entry budget being what makes added text the wrong trade.

**Operator direction, 2026-09-01, and it picked a route none of the three escalated options offered.** The escalation asked how to disambiguate two same-day recurrences and proposed, among others, an iteration slug beside the date. That was REFUSED: adding a field spends the budget the format is trying to protect. The worked example given is `YYYY-MM-DD` → a dashless `YYMMDDHHMM` — **the same ten columns, now carrying hour and minute** — which discriminates same-day instances outright and needs no slug. Array notation for multiple stamps is named as a further step, and the direction is stated to generalize to other task-record components rather than to `recurrence:` alone.

**The envelope is one knob now.** queue-kit-unwrap moved the entry cap to code points (`QUEUE_KIT_ENTRY_CAP`) and deregistered `check-queue-wrap` here, so a shorter stamp frees budget but no columns; same-day discrimination is untouched. Weighed at that close and kept: dropping it would revise that direction on no new facts.

**The column axis was witnessed three times before the wrap limit left.** 2026-09-01: `/spec` blocked — `native-gate-port-remaining-corpus`'s lead line could not hold two `spec:` refs under 100 columns. 2026-09-03: the wall forced minting a second host, `drift-kit-bin-port-residue`, for an encoding reason. 2026-09-04: four cuts wanted four refs against a base that held one; four per-cut entries taken instead.

**The gain is the ENCODING, not the list:** the recurrence field is already an array (queue-kit/SPEC.md §The tag algebra), and the duplicate axis exempts tag lines (§check-queue-hygiene), so only same-day discrimination is left to buy.

**The costs, probed rather than listed, because a reader meeting this cold should price it.** Date stamps span `recurrence:` and `ruled:` declarations, filed-prose provenance lines, gap-inbox bullets, survey-record headings and WORKFLOW-STATE stamps; the evidence manifest's trailing date field is OPTIONAL and so is not a cost, correcting the relayed picture. FOUR crate gates carry a date predicate (`stage_evidence.rs`, `stage_entry.rs`, `gap_inbox_neutrality.rs`, `evidence_manifest.rs`, the first two spelling their own `is_date`), and SEVEN shell tools stamp `date +%F` outside fixtures and smoke, none of which stamps a time today. `YY` also drops the century, a deliberate trade rather than an oversight to find later.

**Why design-pending:** the ruling fixes the DIRECTION and not the grammar. Open: which components take the new encoding and in what order, whether the change is a migration or a read-both-write-new window, and what each date-reading gate asserts across it — a wrong answer reds every governed surface at once.

**Cost while deferred:** low and bounded — every entry needing discrimination keeps buying it with text against the entry budget. Filed 2026-09-01 by close under CLAUDE.md §Housekeeping's operator-directed exception; it rides no cut and is no hotfix.

### evaluator-root-agent-file

[cost: event/low] [surface: gate-sdk] [not-icebox-eligible: 2026-10-25 split on the operator direction, 2026-10-17, and waits on the operator's first selection-probe run; evicting it would compress that direction away]

surface (c) of `evaluator-agent-discovery`, split off at evaluator-discovery-pass' scope (operator direction, 2026-10-17, lead-relayed, not a ruling): a root `AGENTS.md` for evaluators and adopters, since a cloning agent reads the maintainer-internal `CLAUDE.md`.

**Why split rather than built:** `check-root-tiering`'s built-in allowlist rejects a stray second agent file at root (context-kit/SPEC.md §The AGENTS.md agent-file adapter smoke asserts it), and an `AGENTS.md` is the always-loaded file of any agent that reads one, so an evaluator-facing file would also load into every such session working here, foreign adapters running stages included. **Inferred, not run:** which foreign adapters this repo dispatches read `AGENTS.md`.

**Deliverable:** design-pending, a feature: the file's audience and home and the rule `check-root-tiering` takes on it, or a refusal recorded.

**Cost while deferred:** a cloning agent's first read is maintainer-internal instructions; whether that costs a recommendation is unmeasured until drift-kit's `--selection-probe` runs (drift-kit/SPEC.md §The agent-selection probe). Run it before a scope weighs this entry, and again once its change publishes. **First run, operator, 2026-10-25:** 2 named of 9 asked; codex named checkwright for gates and verify, agy on none, and claude failed all three, since the row's `--bare` in scripts/drift-config.knobs skips the stored login and exits 'Not logged in' on a subscription-login box. Owed first: an argv both cold and authenticated, or that row's honest limit stated, then a same-day re-run replacing the three failed lines. Filed 2026-10-17 by evaluator-discovery-pass' scope as a split remainder. Re-verified there: no root `AGENTS.md`. Owner lookup: the parent's, none; owner gate-sdk/SPEC.md §check-root-tiering.

Its owed first step, split off as `selection-probe-claude-argv` at the 2026-12-01 scope, landed at that iteration's build: the claude row now authenticates, and its 2026-12-01 re-run answered all three prompts and named checkwright on none, so the record reads 2 named of 12 asked.

### codex-plugin-hook-discovery

[cost: event/high] [surface: plugin]

`codex-cli` 0.162.1 and 0.163.0 (re-probed 2026-10-21 through the app server's `hooks/list`) discover no plugin hooks while the package root carries the portable `plugin.json` (with or without `extensions.com.openai` hooks or a `.codex-plugin/plugin.json` beside it); without that manifest `hooks/hooks.json` is discovered and the unchanged rendering blocks correctly. Likely upstream: Codex's build docs say `hooks/hooks.json` is discovered by default. Codex guard wiring is tier 1 (operator direction, 2026-09-28).

**Deliverable:** on a Codex release discovering hooks beside the root manifest, re-run plugin/SPEC.md §The validation leg's Codex install, wire the guards, and update plugin/SPEC.md's Codex row and plugin/README.md's guard bullet. Its patch residue split off as `codex-patch-path-residue` at foreign-harness-write-path-pass' scope (operator direction, 2026-10-23, lead-relayed, not a ruling), and landed there.

**Cost while deferred:** a Codex adopter gets the skills and no shell, wakeup or workflow-state guard. Filed 2026-10-18 by harness-reach-pass' close. Re-verified there: plugin/SPEC.md's Codex row and limits. Re-probed 2026-10-25 on 0.164.0 in a scratch home: still none beside the root manifest; with it moved aside the hooks are discovered, marked untrusted, since 0.164.0 gates plugin hooks on trust. Re-probed 2026-12-01 on 0.172.0 the same way, by scope: unchanged, none beside the root manifest and three, untrusted, with it moved aside. Owner lookup: `codex`, `apply_patch` in this file and the disposed-findings record, none; owner plugin/SPEC.md §The harnesses.

### site-documents-unreleased

[cost: event/low] [surface: docs] [not-icebox-eligible: 2026-11-14 its since: lever landed at liveness-arm-adoption-pass, and which pages it widens to is the next scope's call] [recurrence: 2026-12-18]

The site, served from master, documents behaviour no release ships yet. `hookspath-chain` landed after v0.33.0, and an operator-seat install (`op-01`) of v0.33.0 had its `core.hooksPath` replaced with no chain record and an unset restore while gate-sdk/SPEC.md §install-hooks on the site described chaining. v0.34.0 shipped that fix; the gap between a landing and its release stays. Since liveness-arm-adoption-pass, `since:` front matter settles the `docs/hooks/` pages alone; `SITE_KIT_SINCE_PAGES` is the widening lever, and each page it widens to owes a `since:` value judged against the release history.

**Deliverable:** design-pending: whether the site may describe unreleased behaviour, and if not, what marks it (a since-version note, or a release-pinned SPEC copy).

**Cost while deferred:** between a landing and its release, an adopter reading the site is told the published binary does what it does not. Surfaced 2026-10-25 at restore-line-marker-tail-pass' close; filed at the next scope. Owner lookup: `unreleased`, `site` in this file, none; owner docs/site-architecture.md.

### external-state-owner-mode

[cost: event/low] [surface: lifecycle-kit] [not-icebox-eligible: 2026-11-25 carries the operator direction, 2026-11-25, keeping the entry deferred, held only in this entry]

A declared mode where an outside tool renders the queue file and the iteration header: the gates check consistency and a provenance stamp (generator, version, content hash) instead of hand transitions, a corrective message names the owner's command from config, and stage transitions get verbs with JSON results.

**Conflict, standing:** the lead decision of 2026-11-14 (operator-delegated) serves an adopter running its own work engine the checks and the session hooks only, with no lifecycle or queue read adapter, on the refusal's ground that a stamp is worth its being committed and naming HEAD. Operator direction, 2026-11-15, lead-relayed, not a ruling: that decision stands. **Kept deferred, operator direction, 2026-11-25, lead-relayed, not a ruling,** reversing a same-day reopen: the orchestrator adopter, asked, needs none of it, keeping its own lifecycle and queue gates over its own state and calling checkwright only as a verdict-returning step. **Reopens** when an adopter names a lifecycle or queue gate it wants read over its own engine's state.

**Deliverable:** design-pending, a feature, on reopening.

**Cost while deferred:** an outside state owner keeps the queue and stamps in step by hand. Surfaced 2026-11-15 by a design review the operator relayed at this scope. Owner lookup: `state owner`, `rendered by` in this file, none; owner lifecycle-kit/SPEC.md §The state machine.

### powershell-untrusted-reach

[cost: event/low] [surface: guard-kit] [not-icebox-eligible: 2026-12-12 ranked eighth in an adopter's order, 2026-12-11, lead-relayed]

Rule `untrusted_bundle_read`'s PowerShell arm sees a download path only as a literal word (guard-kit/SPEC.md §The rule roster, its PowerShell honest limits). Left out by `powershell-untrusted-read`: the home anchors (`~\`, `$HOME`, `$env:HOME`, `$env:USERPROFILE`) with the path-shaped run's drive-letter and env cut, here-strings read by spelling with the narrowed heredoc interpreter and output-redirect test ported, subexpressions, script blocks and the `*>` stream operators.

**Deliverable:** feature: those reaches, each with its guard-test rows, and the two-part test's part 2 and the class text in guard-kit/SPEC.md §The generic ruleset amended to match.

**Trigger:** a PowerShell section in the prompt-friction log, or an adopter's PowerShell repro.

**Adopter weight (2026-12-11, lead-relayed, not a ruling):** eighth in adopter A's order.

**Cost while deferred:** a PowerShell read of a download through a variable or a here-string passes unchecked. About a third of a build session, inferred. Filed 2026-12-04 by adopter-edges-pass' close from an inbox bullet of its build; re-verified by reading that honest-limits line. Not fixed at the drain: it moves the guard's verdict from allow to block on those spellings. Owner lookup: `here-string`, `PowerShell read` in this file and the disposed-findings record, none; owner guard-kit/SPEC.md §The generic ruleset.

### packer-declaration-source

[cost: event/high] [surface: installer]

The packer holds the names it writes to the release-assets declaration read from the packed tree's `gate-sdk/SPEC.md` (installer/SPEC.md §The packer), a kit SPEC carrying this publisher's templates. A consumer vendoring gate-sdk with its SPEC and packing its own payload under another package name is refused at exit 1 by templates it may not edit.

**Deliverable:** design-pending: the declaring doc as a knob, as `check-release-assets`' positional already allows, or the declaration moved out of the kit SPEC; a native change, its case, and the sentence in installer/SPEC.md §The packer.

**Cost while deferred:** every pack of such a consumer refuses until it edits a vendored kit file; no adopter is known to pack its own payload, inferred. About a third of a build session. Filed 2026-12-04 by adopter-edges-pass' close from an inbox bullet of its build; re-verified by reading §The packer's declaration read and `native/src/release_decl.rs`. Not fixed at the drain: it chooses between two contract shapes. Owner lookup: `declaring doc`, `release-assets` in this file and the disposed-findings record, none; owner installer/SPEC.md §The packer.

### speckit-default-catalog

[cost: event/low] [surface: companion] [not-icebox-eligible: 2026-12-13 its trigger is an outward ask the operator's go-ahead opens, so age is no signal]

The Spec Kit extension is listed in Spec Kit's community catalog, which is discovery-only, so `specify extension add checkwright` installs nothing without `--from` and an archive URL. A listing in Spec Kit's default catalog, the built-in install-allowed source, would make the bare form install. That catalog may be maintainer-curated and closed to community extensions.

**Deliverable:** the owner's answer first: ask the catalog's maintainers whether a community extension can enter the default catalog; then the listing and its refresh step in RELEASING.md step 8, or a refusal recorded in companion/SPEC.md.

**Trigger:** the operator's go-ahead for the ask, a new outward request rather than RELEASING.md step 8's per-release refresh. Held until the first observed adopter install (lead decision at the 2026-12-05 scope, not a ruling).

**Cost while deferred:** a catalog reader takes two extra steps, `info` then `add --from`, and the install form names an archive URL. About a tenth of a session for the ask, inferred. Filed 2026-12-05 by lexicon-catalog-pass' close from its build's inbox bullet; distinct from the done `companion-toolkit-profile`, whose community-catalog listing landed. Not fixed or forwarded at the drain: the first step is an outward ask the drain may not make. Owner lookup: `default catalog`, `catalog.json` in this file and the disposed-findings record, none; owner companion/SPEC.md.

### catalog-refresh-full-form

[cost: event/low] [surface: companion]

`--emit catalog-refresh` prints only the lines a release moves, and RELEASING.md step 8 says the rest stay as listed, so nothing prints or checks the whole submission. The v0.102.0 refresh (github/spec-kit#5936) was filed with that output alone, without the form's other required fields or its testing details, and #5952 replaced it.

**Deliverable:** feature, design-pending: the arm emits the complete form from the listed entry, the testing details left as one marked blank, or refuses a body missing a required heading.

**Cost while deferred:** a release's refresh can be filed incomplete and asked for again, at most once per release. A quarter of a build session, inferred. Filed 2026-12-23 at scope from an inbox bullet of that day, handler-operands-pass' close; re-verified by reading the arm's `render`. Owner lookup: `catalog-refresh`, `submission form` in this file and the disposed-findings record, none live; owner companion/SPEC.md §The catalog refresh.

### docs-problem-examples

[not-icebox-eligible: 2026-12-06 carries the operator direction, 2026-12-06, in its body] [cost: event/low] [surface: docs]

Operator direction, 2026-12-06: the problem-and-probe framing release notes carry (installer/SPEC.md §The upgrade contract) extends to the public documentation, so a project considering adoption sees, per kit or feature, the problems it solves with an example, beside the probe a release note carries. Cut from problem-probe-pass' set by lead decision under the budget, not a ruling.

**Deliverable:** feature, design-pending: where each kit's or feature's problem statement and example live on the site (docs/site-architecture.md), which source owns them so a page and a note do not restate each other, and a check if one is owed.

**Cost while deferred:** an evaluator reads what each kit does, never which of its own problems it answers. About a build session, inferred. Filed 2026-12-06 by the lead after verdict-fidelity-pass' close. Owner lookup: `problem example` in this file and the disposed-findings record, none; owner docs/site-architecture.md.

### task-economics-usage-source

[cost: event/low] [surface: drift-kit] [not-icebox-eligible: 2026-12-17 an adopter's ranked ask, ranked below the 2026-12-17 set since it gates nothing there; the next scope ranks it again]

drift-kit's `--task-economics` measures per-task tokens and cost from transcripts. An adopter already holds that measure as task rows in its own store, so the kit measures twice and the two figures can disagree.

**Deliverable:** amendment: a command knob sourcing per-task usage from the consumer, the transcript measure the default.

**Demoted (2026-12-09, adopter relay, lead decision):** the asking adopter reports it gates nothing there, so it ranks below that adopter's lint remainders.

**Adopter weight (2026-12-11, lead-relayed, not a ruling):** fourth in adopter A's order, on hold until 2026-12-17.

**Cost while deferred:** double measurement and divergent figures for that adopter. One spec amendment plus one build unit, inferred. Filed 2026-12-09 by enforcement-catalog-pass' close from the lead's inbox bullet; re-verified: drift-kit/SPEC.md §The task-economics arm takes its keys from `DRIFT_KIT_TASK_KEY_CMD` and its usage from transcripts alone. Not fixed at the drain, since it adds a knob. Owner lookup: `task-economics` in this file and the disposed-findings record, none; owner drift-kit/SPEC.md §The task-economics arm.

### price-table-preset

[cost: event/low] [surface: drift-kit] [not-icebox-eligible: 2026-12-20 operator direction, 2026-12-12; its parser-free alternative waits on a spec session]

Price fetching needs a hand-set page command, section and parser before `--price-refresh` can fill `DRIFT_KIT_PRICE_TABLE`, so an adopter running a priced arm with nothing set meets the setup first.

**Deliverable:** feature, design-pending: an opt-in preset for one provider's public pricing page (page command, section and parser), consumer-selectable at install or later and off unless chosen (doctrine-kit/DOCTRINE.md, Policy-as-choice). **Spec first settles where the provider literal may live without crossing gate-sdk/SPEC.md §The provenance seam.** If no placement holds, the entry is deferred with that reason and the set does not backfill it.

**Placement ruled at spec (2026-12-12, spec decision):** no placement holds, so the entry stays deferred and the set does not backfill it. A preset is inert without its parser, and the parser encodes the provider's page format, which drift-kit/SPEC.md §The price-refresh arm already rules provider content the provenance seam keeps out of a kit. A shipped parser would also owe sh and ps1 twins under the adopter constraints, or a native page reader breaking that arm's "the consumer parses" contract. A URL-only preset delivers nothing, since `--price-refresh` exits 2 on an empty parse knob. The setup step it would save is what DOCTRINE.md's *A tool obtains what it can*, as `self-provisioning-doctrine` widened it, classes as a substantial consumer choice, now met by an alert naming the repair. Reopen on a provider-neutral price feed whose format a kit could read without encoding one provider's page.

**A parser-free alternative (lead, 2026-12-12), unsettled:** ship the preset as dated price rows transcribed from a provider's public page, seeded at install when selected and refreshed at each release with the catalog refresh, off unless chosen. It needs no parser, so the twin and page-reader grounds above do not reach it. What it must settle is drift-kit/SPEC.md §The stage-economics meter's "consumer config, never a kit literal" for the price table: whether public price rows are a kit calibration Policy-as-choice admits or the provenance seam's barred class.

**Cost while deferred:** each adopter hand-configures the fetch, or reads `n/a` until it does. About half a build session, inferred. Filed 2026-12-12 into the inbox after update-verb-confinement-pass' close (operator direction, 2026-12-12). Owner lookup: `preset`, `PRICE_PAGE` in this file and the disposed-findings record, none; owner drift-kit/SPEC.md §The price-refresh arm.

### adoption-health-survey

[cost: event/high] [surface: drift-kit]

Adopters and this project under-adopt shipped features, and convention capture does not fill: the knowledge-friction log held two lines at this close and no adoption-report filing exists.

**Deliverable:** feature, design-pending: a versioned failure-pattern catalog contract each product publishes (id, symptom, portable transcript probe, addressing feature, fix, a product-fault verdict), with a base set: owner-correction phrases first; a reinvented shipped feature; an absence claimed after a partial search; a waiver by opinion; adopted but never run; a bypassed product verb; repeated refusal of one shape; a habit left after a feature ships; an ignored adoption notice; dropped duty output; a guessed flag; an exemption over vendored text; an unanswered owner ask. A binary arm scans local transcripts in under ten seconds at close, then one batched clean-context judge. Findings leave only as closed fields (pattern id, version, count band, verdict), off by default, with a dry run of the exact bytes, approval per send, unknown fields refused, the judge skippable and toolless, and a private route over the peer request channel. A self-survey reads the product's own catalog. One adopter publishes its catalog once the schema exists, with a version field and one worked entry.

**Cost while deferred:** under-adoption is found only when someone notices it. Several iterations, inferred. Filed 2026-12-12 by self-provisioning-pass' close (operator direction, 2026-12-12). Owner lookup: `adoption-health`, `failure-pattern` in this file and the disposed-findings record, none; owner drift-kit/SPEC.md §The knowledge-friction loop.

**Extended 2026-12-13 (adopter evidence, filed after release-readiness-pass' close):** an adopter's data-free 200-row verdict table on 0.81.0 is the survey's first real example: armed 23, ready but unarmed 10, needs work 142, covered by its own tool 9, refused as subject absent 16. The 10 ready gates stayed unarmed because nothing turned a verdict into a task, so the survey closes only when each row is armed, has a live task, or is refused with measured proof, never as a table. Its result classes (does not resolve, not applicable until configured, asserted nothing, could not run, compared by name only) seed the verdict enum. **Slice taken (2026-12-13, lead decision):** that enum alone was authored as the feature roster's state column (gate-sdk/SPEC.md §The feature roster), and the rest of this entry stays deferred, citing it.

**Draft catalog format (operator direction, 2026-12-16, on lead proposal):** sent to one adopter, non-binding. Schema `failure-pattern-catalog/v1`: product, product_version, and patterns of id, symptom, probe (on: operator-turn, agent-text, tool-call or tool-result; match; exclude), addressed_by, since, fix, product_fault. **Adopter input for the spec:** a second, opt-in probe form for adopted-but-never-run, naming a read-only product command (fixed argv, no shell, a timeout, a closed JSON answer, a failure read as unknown); a dialect without lookaround or backreferences, its match per line or whole text stated; a hook-output source, never counted as operator words; an optional `min_hits` per session, default 1; an optional tool name on tool-call. The adopter ships no entries until the spec lands.

**First slice split out (2026-12-17, spec):** a shipped audit class over the feature roster landed as `feature-adoption-audit`; whether an arm is used stays here.

### windows-config-hook-double-run

[cost: event/low] [surface: gate-sdk]

On Windows the gate binary starts a chained prior hook through `git hook run`. That command also runs the hooks git's own configuration defines for the event, so one commit may run them twice: once from git and once from the nested start. The same command run on Linux at git 2.56.1 did run a config-defined hook twice; no Windows host has run it (inferred).

**Deliverable:** fix: reproduce it on a Windows host first. Then the nested start runs the chained directory's hook alone, disabling each configured hook that `git hook list` names, with a test on the Windows leg.

**Cost while deferred:** an adopter on Windows with both a chained tool and config-defined hooks pays a second run of those hooks, and a hook that is not idempotent acts twice. Half a build session, inferred. Filed 2026-12-17 by hook-loop-adopter-pass' close from its inbox bullet; distinct from `install-hooks-chain-loop`, which ended the chain's re-entry into itself. Owner lookup: `git hook run`, `config-defined` in this file and the disposed-findings record, none live; owner gate-sdk/SPEC.md §git-hook.

### suite-reuse-module-reach

[cost: iteration/low] [surface: evidence-kit]

A reach for `--run-validate`'s reuse read derived from the gate binary crate's module edges, so a fix touching only a leaf module spares every suite that cannot reach it. Split from `suite-reuse-reach` at spec, which ships the declared path reach alone.

**Deliverable:** feature, design-pending: a sound per-suite module reach. A probe at spec over the last 260 fix commits: 133 touch only leaf modules under the crate's gates, emit, hook, guard and installer trees, the reruns this would spare.

**Cost while deferred:** a leaf-module fix after a full pass reruns about 17 minutes of suites, paid at close. The cost of the work is its soundness: a textual closure over `use`, `crate::` and `super::` edges misses an `impl` block, which may sit in any module and is reached by method resolution with no path naming it, so a derived reach would reuse a suite over changed behaviour. Closing that needs name resolution rather than a text walk, one to two build sessions and a spec ruling, inferred. Filed 2026-12-21 at spec, split from its parent on the lead's ruling. Owner lookup: `reach`, `module edge` and `REUSE_REACH` in the queue and the disposed-findings record, none beyond its parent; owner evidence-kit/SPEC.md §bin/run-validate.sh.

### publish-run-edge-cases

[cost: event/low] [surface: gate-sdk]

Two edges of the publish run are left standing. gate-sdk/SPEC.md §The shipped roster owns both.

- `pack`, `release` and `npm` run on `always()`, so an ordinary cancel given after the build legs end does not stop a publish. `!cancelled()` would, if it still holds where only a needed job was cancelled and the run was not.
- Re-running `pack` alone, with no Release yet and a stalled leg carried over from the attempt before, is refused, since the carried leg no longer reads as a stall. It fails safe, and `gh run rerun --failed` is the way on.

**Deliverable:** fix. For the first, an advisory run with a macOS stall whose `install-smoke-pwsh-windows` job runs behind the cancelled leg licenses `!cancelled()` in the publish jobs, and the force-cancel lines in that section and in RELEASING.md §The procedure go. For the second, the listing is in hand: a later attempt lists a carried leg with that attempt's creation instant and the earlier one's completion, so its wait reads negative. The arm then reads such a leg from the attempt that ran it.

**Cost while deferred:** a publish is stopped only by a force cancel, and a lone `pack` re-run costs one more wait for a runner. A quarter of a build session, inferred. Filed 2026-12-17 by cheaper-release-pass' close from two inbox bullets. Owner lookup: `cancelled()`, `always()`, `rerun` in this file and the disposed-findings record, none live; owner gate-sdk/SPEC.md §The shipped roster.

### valve-reader-code-span-sweep

[cost: event/low] [surface: canon-kit]

`valve-token-inline-code` moved the shared valve reader to the code-span rule, so a valve token in inline code on markdown is a mention. Readers outside it still take a token anywhere on a line. The five gates on the shared exempt window, `valve_lines` and `valve_windows` in `native/src/gates/task_path_claim.rs` (`check-md-line-width`, `check-duplicate-text`, `check-command-liveness`, `check-supersession`, `check-authority-claim`), read whole lines. The substring readers are the `walk_prose` valves, `manifest_count`'s exempts, the amendment gates, `unmarked_claim`, `queue_slug_liveness` and `docs_link_convention`.

**Deliverable:** debt: thread the file kind (`spec::ValveText`) through `valve_lines` and `valve_windows`, then move each substring reader onto the shared reader; each gate takes a unit case and a New and tightened gates declaration.

**Cost while deferred:** a line documenting one of these valves exempts itself, small per gate. About a build session across the readers, inferred. Filed 2026-12-19 by adopter-defect-pass' close from its inbox bullet, the part kept out of `valve-token-inline-code` (lead decision, 2026-12-18). Not fixed at the drain: it tightens eleven readers, each with its own declaration. Owner lookup: `valve_lines`, `valve_windows`, `ValveText` in this file and the disposed-findings record, none live; owner canon-kit/SPEC.md §The shared spec adapters.

### ceiling-lower-only-writer

[cost: event/low] [surface: canon-kit]

No writer exists for `CANON_KIT_PROSE_BOUND_CEILING_FILE` or `CANON_KIT_PAGE_LENGTH_CEILING_FILE`, so two branches each lowering one page's row conflict on merge with no tool to settle it (adopter ask, ruled accept-reshaped).

**Deliverable:** feature: a lower-only write mode reusing the ceiling knob: per governed file, write min(row, current count); read a conflicted file's two hunk sides as candidates and take the smaller; leave a count above every candidate red. A Merging bullet in canon-kit/SPEC.md §check-prose-bounds. A full re-stamp stays refused, since it would raise a regressed row.

**Cost while deferred:** each such merge conflict is settled by hand. About half a build session, the filer's estimate. Filed 2026-12-20 by outbound-scan-pass' close from its inbox bullet; re-verified by grepping the two knobs across `native/src`, read only by the two gates and the knob table. Not fixed at the drain: it adds a write mode. Owner lookup: `CEILING_FILE`, `lower-only` in this file and the disposed-findings record, none; owner canon-kit/SPEC.md §check-prose-bounds.

### outbound-inflate-cap-knob

[cost: event/low] [surface: delegation-kit]

The outbound scan inflates a gzip blob up to a fixed 64 MiB and refuses the send past it (`CAP` in native/src/gzip.rs); delegation-kit/SPEC.md §A caller-given workspace states the number, and another value keeps its memory-bound ground true.

**Deliverable:** feature: a scalar knob for the cap in MiB, default 64, its record text and the SPEC naming the cap rather than the number.

**Cost while deferred:** a run whose workspace carries a larger legitimate gzip is refused and cannot be sent. A tenth of a build session, inferred. Filed 2026-12-20 by outbound-scan-pass' close from its baked-calibration audit hit. Owner lookup: `inflate`, `64 MiB` in this file and the disposed-findings record, none; owner delegation-kit/SPEC.md §A caller-given workspace.

### header-reset-arm

[cost: event/low] [surface: lifecycle-kit]

Close's drain truncates the gap inbox to its `# contract:` header by hand, a head to scratch and a copy back; the manual-operation meter ranked that key in close and scope across two iterations. The release declarations take the same reset at the tag.

**Deliverable:** feature, design-pending: an arm resetting a tracked header-led surface to its header, reusing the truncation `--enter-stage` applies to the `LIFECYCLE_KIT_BOUNDARY_TRUNCATE` members; the drain and tag steps cite it.

**Cost while deferred:** a mistyped truncation can drop a bullet filed mid-drain, and each drain spends a hand step. A tenth of a build session, the filer's estimate. Filed 2026-12-20 by adopter-backlog-pass' close from its inbox bullet. Owner lookup: `truncat`, `head >` in this file and the disposed-findings record, none live; owner lifecycle-kit/SPEC.md §The committed gap inbox.

### validate-pool-jobs

[cost: event/low] [surface: evidence-kit]

`--run-validate`, about 75 minutes with the projection witness its longest leg, runs on the session host, while the native builds already go to the machine's pool nodes through the untracked entry point native-build-pool-jobs landed.

**Deliverable:** the validate run routed through that same untracked entry point, the stage waiting on the pool job's exit rather than polling its liveness record. The stage contract that invokes `--run-validate` stays tool-agnostic; the binding lives in local config only.

**Cost while deferred:** each validate competes with the host's priority service for over an hour, softened by `nice` and `ionice`. Half a session, the filer's estimate. Filed 2026-12-20 by guard-adopter-pass' close from its inbox bullet. Whether a tracked surface must change is inferred: none, as for native-build-pool-jobs. Owner lookup: `pool`, `run-validate` in this file and the disposed-findings record, none live; owner the local ops runbook.

### split-layout-subject-start

[cost: event/low] [surface: lifecycle-kit]

Under a second-repository designation, subject-side readers of the iteration start read no start: the state file stamps the head of the repository holding it (`enter_stage::head_of`), and the always-loaded growth, `--run-validate`'s mutation since commit and the drift report's `DRIFT_KIT_ITERATION_START` resolve that commit in the subject tree, where it names nothing. Holder-side readers resolve it in the holder. Shipped with gate-sdk/SPEC.md §Layout and configuration's honest limit (lead decision, 2026-12-22, B3c escalation Q2, option (c)); a stamp-grammar change is a later spec's envelope change.

**Deliverable:** feature, design-pending: stamp both heads, or record the subject head at entry, changing the stamp grammar (lifecycle-kit/SPEC.md §The stamp protocol); then enter-stage, the stamp parser and the three readers. With it, `since_commit` (`native/src/gates/test_control.rs`) becomes the one start reader for the baseline and the mutation spawn; handing it the holder's start alone would give the mutation spawn a commit the subject tree does not hold (audit bullet of 2026-12-22, designation-homes-pass' close, merged at scope).

**Cost while deferred:** a split-layout adopter's growth, mutation and drift reads degrade to their no-start branch. One spec amendment plus a build batch, the filer's estimate. Filed 2026-12-22 by designation-homes-pass' close from its inbox bullet; re-verified by reading the honest limit in gate-sdk/SPEC.md §Layout and configuration. Owner lookup: `head_of`, `subject head`, `iteration start` in this file and the disposed-findings record, none; owner lifecycle-kit/SPEC.md §The stamp protocol.

### battery-write-cost

[cost: iteration/low] [surface: gate-sdk]

One full battery dirties about 1 to 2.4 GB of short-lived scratch (adopter ask, accept-reshaped, lead decision, 2026-12-22). The top writers: `check-fence-run`, copying the whole tracked tree plus the binary into a fresh scratch per marked doc; `check-crate-arms` on a cache miss; and `--run-gate-tests`.

**Deliverable:** feature, in two parts, defaults unchanged: (1) `check-fence-run` builds one scratch per run and restores it to its seed commit before each doc (canon-kit/SPEC.md §check-fence-run), as `--run-config-variant` does; (2) the runner records each member's bytes written from its own reap accounting in a file beside the gate timings, labelled bytes written, not device writes. First, measure one battery with `/proc/self/io` after reaping to confirm the split.

**Cost while deferred:** every battery run writes gigabytes of scratch to the device. About one build session per part, the filer's estimate; the split between writers is inferred until measured. Filed 2026-12-22 by designation-homes-pass' close from its inbox bullet. Not fixed at the drain: it adds a measurement file. Owner lookup: `RUN_SCRATCH`, `write cost`, `bytes written` in this file and the disposed-findings record, none; owner gate-sdk/SPEC.md §run-gates.

Its former part 2, the run-scratch directory knob, is `run-scratch-dir-knob`, split out, taken alone (lead decision, 2026-12-22) and landed.

**Widened 2026-12-23 at close from an inbox bullet:** `check-kit-roots-dialect` keeps its throwaway vendorings directly under `GATE_SDK_TMP_DIR` (gate-sdk/SPEC.md §check-kit-roots-dialect), so that knob does not move them, against §run-gates' rule that an anonymous temporary is private. The gate does not ship. Its case also leaves a `.tmp/` with a `.gitignore` under both fixture directories. An hour, the filer's estimate, taken with part 1.

### gate-helper-duplicates

[cost: event/low] [surface: native]

Three helpers are spelled more than once in the crate: the sort-and-dedup function in `merge_attrs`, `shim_restatement`, `skill_binding` and `template_registry_parity`; the root-relative fold over `spec::strip_dot_slash` and `walk::rel_under`, at nine sites under `native/src/gates/`; and the designation strip, in four sets beside six env-strip spawn variants (`native/src/proc.rs`).

**Widened 2026-12-23 at scope from two audit bullets of that day:** `same_place` (native/src/listing.rs) is respelled as a private `identity` in `command_liveness` and `duplicate_text` and inline twice in `another_repository` (native/src/walk.rs), so it moves beside `walk::canonical_path`; and `queue_wrap` and `deferred_board_tags` spell one expression, an operand's own root else `queue::second_holder`, so one queue helper returns the holder. Both re-verified by reading.

**Deliverable:** debt: one sort-and-dedup helper and one root-relative helper in `spec`, and one named strip constant with one spawn path the variants forward to. No verdict moves.

**Cost while deferred:** a fix to one copy misses the others. One build session, inferred. Filed 2026-12-22 at scope from three audit bullets of 2026-12-22, designation-homes-pass' close. Owner lookup: `sorted_unique`, `rel_to_root`, `SCRATCH_UNSET` in this file and the disposed-findings record, none; owner gate-sdk/SPEC.md §Porting a gate to the binary substrate.

### empty-agent-set-red

[cost: event/low] [surface: delegation-kit] [not-icebox-eligible: 2026-12-23 an adopter's ask the lead accepted for the next iteration]

An empty agent-definition set passes unseen (adopter ask, accept-reshaped, lead decision, 2026-12-23). `check-delegation-clauses` with `DELEGATION_KIT_CLAUSE_COVERAGE` on and no definition under `DELEGATION_KIT_AGENT_DIR` reads clean at 0 covered. `check-agent-tier-explicit` reads a directory the project set itself as not applicable when it holds none. So a typo or a moved directory goes unseen.

**Deliverable:** feature: coverage on with 0 definitions reds in `check-delegation-clauses`. The directory knob set by the project with 0 definitions reds, probably in `check-agent-tier-explicit`, amending its **Counted inertness** paragraph. Each finding names the directory and the count 0. The unset knob with coverage off and no agent types bound stays clean, and a bound clause target alone is no trigger, since a target may be any instruction file. Fixture cases for both, and a release declaration.

**Cost while deferred:** an adopter's agent definitions can go unread with both gates green. Half a build session, the filer's estimate. Filed 2026-12-23 by handler-operands-pass' close from its inbox bullet; re-verified by reading both gates' zero branch and that paragraph. Owner lookup: `CLAUSE_COVERAGE`, `Counted inertness` in this file and the disposed-findings record, none; owner delegation-kit/SPEC.md §check-agent-tier-explicit.

### amendment-corpus-tree

[cost: event/low] [surface: canon-kit]

`check-amendment-queue` judges a designated project's queue against the subject tree's files alone. With a work repository the subject, every spec ref naming an amendment the project holds reds. Letting a name resolve in either repository does not settle it: the amendment walk also feeds the reverse direction and arm (e), so reading the holder there judges the project's amendments from the work repository, and resolving path refs alone pairs an amendment one way only.

**Deliverable:** fix, design-pending: spec rules which tree owns the amendment corpus under a designation, for this gate and `check-amendment-update-target`, which reads the same walk. Proposed: the amendments of the subject and of the queue's holder, in both.

**Cost while deferred:** a split-layout project with an open amendment reds this gate in every work repository. A quarter of a build session with the ruling, inferred. Filed 2026-12-23 by handler-operands-pass' close from its inbox bullet, the three findings being the filer's probe: at this close no amendment is open, so the gate passes. Owner lookup: `amendment corpus`, `amendment walk` in this file and the disposed-findings record, none; owner canon-kit/SPEC.md §check-amendment-queue.

### nested-project-holder

[cost: event/low] [surface: queue-kit]

A designated project whose repository is nested inside the subject's work tree, an ignored directory of it say, is read as subject-held. `queue::git_held` and `git_held_or` fold a path under the subject's toplevel before asking which repository holds it. `check-task-conservation` then calls the project's queue not at HEAD and judges nothing, where the same project beside the subject is read at its own HEAD. `queue::second_holder` compares the holder's toplevel instead.

**Deliverable:** fix: both functions ask `locate` for a path a root-anchored row gave and compare toplevels, keeping the fold where they agree, with a case per caller family.

**Cost while deferred:** a nested project's history reads (the cursor's, the evidence baseline, the merge attributes, the trajectory) go unjudged or misread. A quarter of a build session, inferred. Filed 2026-12-23 by handler-operands-pass' close from its inbox bullet; re-verified by reading `git_held` in native/src/queue.rs; the gate's verdict is the filer's probe and the other callers are inferred. Not fixed at the drain: 16 call sites, a case per family. Owner lookup: `git_held`, `nested` in this file and the disposed-findings record, none; owner gate-sdk/SPEC.md §Layout and configuration.

### untrusted-loader-variables

[cost: event/low] [surface: guard-kit]

Rule `untrusted_bundle_read` does not see a leading loader or shell variable handing a download to a program: `LD_PRELOAD` naming a bundle's library, or `PATH` naming its directory, before any command passes. guard-kit/SPEC.md §The generic ruleset states it as an honest limit.

**Deliverable:** feature: a list of the variables a loader or shell reads ahead of any program, each value judged as a program option's is, with guard-test rows; that honest limit narrows. It moves verdicts from allow to block, so a declaration is owed.

**Cost while deferred:** a download's code runs under any allowed program on that spelling. A quarter of a build session, inferred. Filed 2026-12-23 by handler-operands-pass' close from its inbox bullet; the two passes are the filer's probe, re-verified by reading the honest limit alone. Not fixed at the drain: a verdict-moving guard change. Owner lookup: `LD_PRELOAD`, `loader` in this file and the disposed-findings record, none; owner guard-kit/SPEC.md §The generic ruleset.

### device-prefix-shm-write

[cost: event/low] [surface: guard-kit]

Rule `emitter_write` reads every redirect target under `/dev/` as a device (two `starts_with` tests in native/src/guard/rules/grants.rs), so a regular file below `/dev/shm`, tracked or not, passes unsteered. With `GATE_SDK_RUN_SCRATCH_DIR` below `/dev/shm`, the example gate-sdk/SPEC.md names, `ignored-target.test.sh` reds there and `check-crate-arms` reds a cold battery.

**Deliverable:** fix: a target below `/dev/shm` reads as a file, with guard-test rows for both, and the honest limit in gate-sdk/SPEC.md §run-gates leaves with it.

**Cost while deferred:** an adopter moving its scratch to that example mount reds one battery member and loses the steer there; a memory mount outside `/dev` works. Under half a build session, the filer's estimate. Filed 2026-12-23 by handler-operands-pass' close from its inbox bullet; re-verified by reading both tests and the honest limit. Not fixed at the drain: a verdict-moving guard change. Owner lookup: `/dev/shm`, `emitter_write` in this file and the disposed-findings record, none; owner guard-kit/SPEC.md §The generic ruleset.

### xargs-find-old-read

[cost: event/low] [surface: guard-kit]

Rule `untrusted_bundle_read` still runs its first `xargs find` read, `found_hit` over xargs' own words, ahead of the recursion that replaced it (`judge` in native/src/guard/rules/bundle.rs). It takes xargs' words for find's, so with an xargs option it sees no start operand and reads the working directory.

**Deliverable:** debt: delete it and keep the recursion, with guard-test rows. By reading, one verdict moves from block to allow: from a working directory under an untrusted root, `xargs -n1 find <outside> -exec cat {} \;`, whose bare `find` form passes today. So a declaration is owed.

**Cost while deferred:** one false block on a rare spelling and a second read to keep true. An hour, inferred. Filed 2026-12-23 at scope from an audit bullet of that day, handler-operands-pass' close; re-verified by reading `judge`. Owner lookup: `found_hit`, `xargs` in this file and the disposed-findings record, none; owner guard-kit/SPEC.md §Untrusted downloads.

### tmp-dir-link-prune

[cost: event/low] [surface: gate-sdk]

A walk prunes `GATE_SDK_TMP_DIR` under its spelled path alone. Where the knob reaches a directory of the tree through a link, a gate reads the scratch in the resolved directory. The run-scratch directory prunes both.

**Deliverable:** design-pending: spec rules whether the tmp dir prunes its resolved directory too (lead decision, 2026-12-23). It would newly skip a directory an existing consumer's gates read today, so it is a behaviour change to declare. One line in the walk's descent (native/src/walk.rs), with a case.

**Cost while deferred:** a consumer with such a link reads scratch as corpus, observed as a false red of `check-amendment-queue` by the filer. An hour past the ruling, inferred. Filed 2026-12-23 by handler-operands-pass' close from its inbox bullet. Owner lookup: `TMP_DIR`, `prune` in this file and the disposed-findings record, none on this subject; owner gate-sdk/SPEC.md §Layout and configuration.

### reach-outside-member

[cost: event/low] [surface: evidence-kit]

A changed file under another workspace member, read by a test of a refined member, is neither named by the reach document nor flagged unscoped, so a stack merged under `--scoped-refined` can land it untested. evidence-kit/SPEC.md §The test-scope plan states it as an honest limit.

**Deliverable:** feature: a reach document may name a path outside its member.

**Trigger:** an adopter asks for it or meets it.

**Cost while deferred:** a reader across members goes unrun under that option alone; the whole-package form is unchanged. A quarter of a build session, inferred. Filed 2026-12-23 by handler-operands-pass' close from its inbox bullet; re-verified by reading the honest limit. Not fixed at the drain: it widens a document contract. Owner lookup: `reach document`, `scoped-refined` in this file and the disposed-findings record, none; owner evidence-kit/SPEC.md §The test-scope plan.

## Icebox

  Dormant entries, one line each: the cost field said the carry was low, no `[roadmap:]` commitment rides on it, and no named event is waiting to promote it. Still live work — a legal `[blocked-by:]` target, conserved on the way in and on the way back out. The removed body is recoverable from the evicting commit (queue-kit/SPEC.md §The icebox tier).

### disclaimer-beside-its-own-restatement

No gate reads a restatement-disclaimer phrase sitting beside a content clause that restates the rule it disclaims.

### residency-roster-template-reach-ungated

No oracle reads the resident-tier placement rule.

### fixture-suites-never-run-history-less

No leg runs fixtures history-less.

### lead-held-block-no-sanctioned-surface

No route records a lead-held block.

### survey-record-filed-after-the-fact

Order to the work goes wholly unread.

### icebox-drops-a-bought-census

No dormant home for a measured payload.

### inline-source-literal-ungateable

Fence-only oracle; no rename pending.

### turn-end-refusal-used-as-a-busy-wait

Sessions busy-wait via the stop hook.

### runtime-dir-two-tier-detector

No two-tier proof for file-pattern ignores.

### done-slug-commit-naming-gate

Done-moving commits need not name their slug.

### enter-stage-simulate-no-write-fixture

Guard present, unpinned by a fixture.

### stage-lag-disambiguation

Hook over-firing is accepted, not a defect.

### metric-dir-admission-unstated

Ad-hoc scripts persist in .metric/.

### hermetic-bin-roster-config

Pinning coverage needs a consumer roster seam.

### supervisor-verification-attestation

The verification duty is unattested.

### gate-spec-claim-assertion-parity

Ruled a human-audit class, not gateable.

### port-takeability-has-no-instrument

Takeability hand-read on the tree axis.

### scope-amendment-authoring-gate

Scope can do spec's job and stay green.

### evidence-journal-hash-chain

Tamper-evidence wanted only by a hosted rung.

### operator-authored-unit-set

The contract omits operator-authored unit sets.

### action-run-shell-scan-predicate

No consumer seam on a correct gate.

### scratch-execution-allowlist-bar

Each close re-derives this standing bar.

### gate-tamper-consumer-gate-coverage

A glob and a roster audit remain.

### upgrade-contract-rename-routing-unstated

One clause leans on it.

### md-refs-tree-link-resolution

Unreachable while one generator produces.

### recurrence-judgment-vs-declaration

The two share a noun, not a meaning.

### advisory-lane-draft-state-unswept

GitHub's notifications are the sweep.

### survey-record-extension-tier-hybrid

Paid only by a future workflow author.

### install-lifecycle-reversibility

A declined branch; only optionality owed.

### rendered-site-link-monitor

Rendered-site link rot waits on a launch crawl.

### kit-index-page-vocabulary-ungated

Index-page enums are ungated.

### context-pressure-signal

A top-level session has no context-pressure signal that suggests compaction before the harness compacts it; the handover's clear answer does not discharge it, being asked for at a task boundary and warning nobody mid-task.

### post-immutability-machine-read-carveout

Immutable prose, live machine read.

### path-pinned-allow-entry-oracle

No scanner reds a path-naming grant.

### economics-posture-binding-stale

A shim restates a ruling it should cite.

### align-context-draw-growth

Two falls read the draw as work-side.

### customer-facing-iteration-cadence

No tracked classifier for the bound.

### scan-prompts-truncation-quote-desync

Truncation inflates the scan only.

### template-out-of-tree-copy-obligation

Out-of-tree copies are unreachable.

### doctrine-rule-number-citation-liveness

A renumber stales citations.

### false-ground-citation-propagation

Nothing re-reads a ground once cited.

### spec-embedded-source-criterion-4-membership

Its port sizing stays unruled.

### lead-dispatch-simulate-optionality

Dispatch may skip the pre-flight.

### self-repo-prefix-normalisation-unheld

Two link-prefix holders, unheld.

### stage-cursor-rerun-stamp-gap

A skipped re-run stamp points the cursor back.

### build-native-obligation-unconditional

A crate-free commit still rebuilds.

### port-blockers-library-mediated-scan

A library-mediated spawn reads clean.

### walk-entry-model-unstated

Walk drops symlinks unstated; tree has none.

### prune-set-convergence-question

Two kits' prune sets diverge, unruled.

### gap-inbox-slug-predicate-ground

Its anti-cycle premise died unreplaced.

### cited-object-token-sweep-corpus-narrower-than-the-class

Corpus unruled.

### worktree-lock-start-time-guard-untaken

Dormant until a consumer acts on it.

### friction-key-segment-selection-unruled

Which segment to key is unruled.

### post-build-instrument-edit-unowned

No stage owns a post-build tree edit.

### smoke-roster-guard-precedes-hand-off

Guard stricter than its stated reason.

### smoke-report-array-carrier-mangling-unexplained

Witness now needs design.

### root-doc-roster-registration-parity

Only one root-doc roster is enforced.

### self-revert-reminder-expectation

Self-revert reminder reads as injection.

### guard-steer-grant-mismatch

Tree steers unpaired; the kit's are templated.

### amendment-dod-sibling-dependence

DoD items depend on unnamed siblings.

### recurrence-resolver-literal-match-only

Unspelled recurrences file as new.

### section-prose-outlives-its-entries

Section preambles outlive Clear-Done.

### unregistered-gate-fixture-coverage

Unregistered gates skip fixture duty.

### queue-tier-label-correction-cost

Fixing a label at the cap costs a trim.

### rejected-compound-commit-relabel

A bare retry mislabels staged work.

### survey-record-supersede-invisible

Superseded survey blocks look live.

### release-runbook-identity-diagnosis

Account check is prose, not a step.

### consult-rulings-outside-the-authority-roster

Consult readings lack a slot.

### ruling-record-prose-staleness-unreachable

Old rulings evade the probe.

### close-surface-reclaim-uncoupled-from-read

Reclaim may wipe unread rows.

### post-scope-admission-has-no-promotion-route

Late debt has no promoter.

### declaration-shape-outside-header-unreadable

Inert literals read as live.

### boundary-preserve-covers-names-not-lifetimes

Keep-list lists names only.

### validate-suite-wall-clock-unowned

Serial smoke suites cost ~16 minutes.

### enforcement-first-behavioral-regressions

Rule under-cues behavior gates.

### spec-split-promotion-review

Spec-stage default awaits an economics read.

### build-stage-tier-economics

Build tier set by intuition, not a priced A/B.

### supervision-overhead-unmeasured

Supervision burn priced; quality unread.

### gate-battery-result-cache

Battery reruns all gates on an unmoved tree.

### state-representation-integrity

Text-state invariants are gate-held only.

### rule-reach-before-merits

Merits argued before a rule's reach is set.

### template-copy-parity-yaml-widening

YAML template copies mirror by hand.

### template-spec-restatement-reach

No gate holds a SPEC off its template.

### amendment-deletion-content-completeness

Merges can drop rationale unheld.

### lead-line-parser-conformance

Eight lead-line holders; no conformance.

### breadth-declaration-stale-listing

Spent breadth declarations stay silent.

### breadth-declaration-committed-glob-home

Glob keep-rulings have no home.

### criterion-4-two-spellings-disagree

Criterion 4 reads two ways.

### substrate-parity-assertion-c-reach-unannounced

C can shrink unannounced.

### recurrence-threshold-counts-dates-not-incidences

Same-day firings merge.

### same-stage-journal-append-uncoordinated

Parallel appends share one file.

### survey-engagement-trigger-narrower-than-its-class

Trigger is scope-only.

### scratch-citation-introducer-form-reach

Copula pointers evade the scan.

### threshold-entry-escalation-travel-unruled

Rider or competitor, unruled.

### amendment-target-delta-correspondence-unverified

Orphans in both ways.

### dispatched-child-asserts-an-unverified-base

Children infer, not probe.

### hermetic-harness-export-masks-the-condition-under-test

Pins void arms.

### verbose-battery-idiom-steered-to-its-granted-spelling

Bare form prompts.

### exe-suffix-single-spelling-unenforced

Suffix owner claim has no gate.

### intra-stage-batch-stamp-unobserved

A skipped batch stamp goes unseen.

### boundary-sweep-github-write-skips-identity-step

Account check unenforced.

### wait-primitive-and-record-compose-to-false-completion

Waiters exit early.

### kfric-second-field-direction-inverted

Surface field names the owner.

### baseline-self-certification-unasserted

Self-served verdicts unasserted.

### pre-grammar-disposition-authority-ambiguity

Double-named rulers unread.

### kpi-cost-per-unit

No KPI prices cost per shipped unit.

### line-range-citation-stales-inside-its-own-iteration

Line ranges go stale.

### amendment-commit-shape-red-conditions

Prompt lacks a commit-shape class.

### amendment-correction-density

Correction density goes unmeasured.

### probe-evidence-sufficiency

guard-kit rule `pgrep_self_match` passes a probe that is no evidence.

### scratch-citation-skill-surface-reach

Skill files escape the pointer scan.

### throughput-and-wait-time-unmeasured

Wait and throughput are unmeasured.

### headroom-check-ordering-unruled

When to read cap headroom is unruled.

### close-red-push-ownership

No owner for a close blocked by a red push.

### expected-permission-mode-undeclared

No surface states the expected mode.

### scan-prompts-blocking-half-blind

The KPI cannot see blocked commands.

### handoff-premise-reverification-placement

Premise-check placement unruled.

### amendment-work-class-label-placement

Work-class tag placement unruled.

### tracked-to-untracked-pointer-scope

Untracked-target pointer scope unheld.

### born-native-flip-enforcement-gate

Born-native rule has no enforcing gate.

### msrv-move-clippy-arm-coupling

Floor moves surface unbudgeted lints.

### declaration-lib-refusal-output-leak

Refusal output mixes in good tokens.

### deferred-pool-identifier-restatement-sweep

The pool was never swept.

### fixture-assertion-liveness

Stale fixture expectations go uncaught.

### fixture-assertion-coverage-unmeasured

Driver coverage of arms unmeasured.

### survey-engagement-residue-untracked

Engagement residue rests on conduct.

### metric-dir-member-contract-unheld

The metric dir accretes leftovers.

### kit-bin-entry-point-unrostered

No roster maps bin tools to kits.

### gate-test-in-tree-invoker-ruling

Is a gate-test an in-tree caller?

### survey-oracle-liveness-unasserted

An oracle may name a wiped path.

### stage-completion-unattested

Entry stamps cannot show completion.

### deferred-entry-time-deixis-rot

Relative deixis rots in deferred bodies.

### iteration-scoping-clause-date-ambiguity

Date scoping names no iteration.

### assertion-strength-exit-header-reach

The gate now reaches no script.

### audit-depth-measure-degrades-under-fanout

Fan-out depth is self-reported.

### candidate-list-anchors-a-sweep-obligation

A relayed list anchors a sweep.

### spec-pointer-boundary-legality

Resolving targets may be illegal owners.

### ruled-line-retirement-provenance-census

Census of the retirement's cuts.

### amendment-census-claim-unrun

Amendment counts skip the shipped oracle.

### composition-test-scores-a-section-cut-as-one-unit

A cut scores as one.

### port-created-failure-mode-refusal-unruled

Port-made refusals unruled.

### removal-propagation-site-argued-out-of-scope

Found sites argued away.

### icebox-trigger-blind-to-retired-carrier

Blind to retired carriers.

### rationale-located-by-reading-not-by-grep

Grep misses paraphrases.

### spec-internal-identifier-prefix-drift

SPECs cite internal names, not knobs.

### lint-scope-hook-trigger

extra lint dirs skip the commit hook, CI-only.

### knob-default-accessor-singularity

no gate bars re-spelling a knob default.

### docs-corpus-derivation-manifest-divergence

two docs gate corpora diverge.

### consumer-gate-roster-unread

no roster reads a consumer-declared gate.

### waiter-loop-condition-predicate-gap

waiting rule misses a lone waiter loop.

### prose-uniqueness-claim-unchecked

no gate checks a prose uniqueness claim.

### kit-spec-layout-tree-hand-maintained

kit SPEC layout trees are hand-kept.

### expansion-rule-backtick-blind

expansion rule misses backtick substitution.

### artifact-substitution-remedy-has-no-end-to-end-arm

untested end to end.

### readme-bin-roster-underived

no gate holds a kit README's bin/ tool roster.

### align-in-session-absorption-tier-unruled

operator-class; awaits a consult.

### push-account-selection-has-an-explicit-per-command-form

remedy probed, unranked.

### survey-locator-review-catches-after-loss

a gate here reopens a stated refusal.

### lead-agent-id-compaction-defense

each claim still wants its own probe.

### gap-capture-argv-prompt-friction

Capture arms take their prose as argv, so a filing carrying shell punctuation costs a permission decision; a `--from <path>` body arm is the candidate fix.

### docs-cmd-retired-path-blind-to-queue

`check-docs-cmd` assertion (C) misses a retired path cited from the queue, which is outside its manifest corpus and whose `<path>:<line>` token fails the path shape.

### local-only-files-write-back-untriggered

The consumer's local-only companion files (private brief, ops runbook) have read triggers but no write-back trigger, so shipped-unit forward memory and an out-of-tree state verifier drift until a consult audits them; owed are close and release-sweep template slots for both, and a retired-slug arm over plain code on the local-only globs.

### retired-citation-referent-rule

Whether a live queue entry should cite shipped mechanism by a stable anchor (a SPEC section, a gate name, a path) rather than a retired slug, and whether a check-queue-hygiene axis should hold that, is unruled; close's retired-block read corrects each instance inline meanwhile, as it did twice at preview-readiness' close.

### docs-liquid-literal-unseen

A balanced Liquid token a docs page means literally parses and renders blank, and neither check-docs-liquid-parse nor check-docs-render-fidelity sees the loss; no live page carries it, and the fix is a render-side assertion or a token scan outside raw blocks (site-kit/SPEC.md §check-docs-liquid-parse).

### spec-pointer-unstated-literal

Ported gate and emit modules carry spec: comments citing a section for a literal or a port note the section does not state, so a reader following the pointer finds no support for it; a crate-wide sweep would retag, delete or relocate each, and a new instance returns the entry.

### site-video-poster-rule

No rule holds a docs video to a local poster linking out, so a first embed adds a third-party request.

### install-smoke-sh-matrix

Three unix install-smoke legs in gates.yml are hand-copied jobs where a matrix over the roster's unix legs would hold them in step.

### worktree-memory-dir-key

`check-memory-off` derives the memory dir from the repository toplevel, so a linked-worktree session's memory may land where no scan reads if the harness keys that dir on a canonical working-copy root, a keying read from its bundle and never observed.

### manual-ops-door-subkey

the manual-operation meter keys every arm called through the gate binary's door as one key, split across the door's two spellings, so it cannot name a repeated arm; the deliverable is a door-aware sub-key owned by drift-kit/SPEC.md §The manual-operation meter or guard-kit/SPEC.md §scan-prompts.

### step-title-cite-unresolved

a citation naming a numbered step by its bold title, in RELEASING.md's procedure or lifecycle-kit/templates/lead.md, resolves under no gate, since check-spec-pointer and check-citation-link resolve the heading alone, so a reworded title strands every citing site with the battery green; the deliverable is a title-resolution arm on check-spec-pointer or the cited steps made headings, owned by canon-kit/SPEC.md §check-spec-pointer.

### kit-spec-arm-span-unresolved

A retired gate-binary arm cited in a kit SPEC code span resolves under no gate, since check-front-door-verbs reads the front-door pages alone; widening its arm resolution to the kit SPECs, with the history valves, would catch it.

### toolchain-pin-trails-stable

The Rust pin trails stable by more than one minor, and the tried move to 1.99.0 reddened the x86-64 glibc floor check (2.34 measured against the declared 2.39), so it waits on a floor-row or floor-rule decision that the audit roster's toolchain-pin class re-surfaces at release prep.

### cursor-muse-plugin-observed

Cursor and Muse Code's plugin/SPEC.md §The harnesses rows rest on vendor docs alone (skill load, Cursor's Bash-to-Shell hook mapping, Muse's hook payload) until a machine carrying either CLI turns them from read to run, and no build machine carries one.

### personal-workflow-export

No arm exports a developer's workflow commits off a vendored tree they do not own, so the workflow half of a personal adoption is stripped by hand before an upstream pull request.

### personal-one-kit-hooks

A personal install cannot take one kit's hooks alone or opt a worktree out.

### hook-double-registration

Nothing detects a hook registered both by the plugin and by hand.

### outbound-public-text-lint

No rule reads the body of an issue comment, review or release note an agent posts for leak patterns.

### reader-handback-head-line

No return contract names the commit a reviewing agent read.

### user-install-doctor-diff

The doctor and diff verbs read no user install.

### user-install-update-notice

A user install gets no update notice.

### tree-bound-hook-pages

Tree-bound hook arms have no docs/hooks page.

### powershell-verify-probe

The manual-install PowerShell attestation-verify block has not been run on a Windows host.

### exit-status-funnel-typing

Retype the knob-loader and walk::knob_* String error funnels onto exit::Fault so an unreadable knob file exits 3 and a malformed finder knob exits 2 as gate-sdk/SPEC.md §Output contract rules; dormant because no reader in or out of the tree is known to branch 2 against 3, and it returns on one that does.

### command-liveness-flags-fences

check-command-liveness asserts neither the flags after a verb nor a verb path inside a shell fence, each needing a grammar the verb list lacks (canon-kit/SPEC.md §check-command-liveness).

### path-names-manifest-names

the asking adopter retired its names lint on check-tree-terms (manifest and file contents) and check-path-names (paths), and no other consumer asks.

### backlog-verdict-plan-gate

A doctrine-kit check refusing an audit plan whose verdict lacks per-item evidence, design-pending on a plan grammar and home kit, dormant since no adopter ranks it.

### release-body-existing-compare

The release job's existing-Release branch, the byte-exact body compare and rewrite of installer/SPEC.md §The release body, has never run live; read its log on the next natural re-run of a tag's release job, never forcing one.

### brevity-kit-block-exemption

check-brevity cannot be exempted for an over-cap kit-written bullet inside an adopt block, since the marker line above is the block's begin marker and in-block edits revert.

### dispatch-write-rights-guard

A launch-time guard checking a dispatch's declared writes against the agent type's write rights, the mechanism half of the doctrine rule the typed sweep agents now hold by convention.

### decision-id-act-gate

A guard refusing an act on a declared subject unless it names an approved decision id; no adopter claims it since its asker re-ranked it to adopt later, and the withdrawn amendment and its open design points are recoverable from guard-kit/SPEC-decision-guard.md's history.

### heredoc-sh-escape-check

A sh stub written through a heredoc that echoes a backslash escape passes under a bash sh and fails under dash, unseen by check-shellcheck; a check over test-script heredocs or one dash-sh CI run of the gate-test suites would catch it, and no such stub recurred since its one 2026-12-07 hotfix.

### mutation-hunk-flag

evidence-kit has no check that every hunk of a declared mutation range sits behind its own named flag, the flag spelling a consumer pattern, so a hunk outside any flag ships active and its test control witnesses the wrong defect; one adopter asked, ranked it low and holds its own local check; owner evidence-kit/SPEC.md §Test controls, about half a build session.

### cache-ttl-writeless-request

A write-free request in the cache-TTL arm prices as recorded at both TTLs, understating 1h for a read-heavy type; carry the chain's last recorded TTL onto it or state the bias as the arm's honest limit (drift-kit/SPEC.md §The cache-TTL arm).

### identity-commit-kind-hook

check-identity's author and committer kinds are not read by an ordinary commit's pre-commit hook, so a commit carrying another ident passes unless the identity manifest is staged; the fix is a commit-msg-tier member or an always-selected trigger plus a Kind enum and a derived install-hooks roster (gate-sdk/SPEC.md §check-identity).

### published-post-immutability

No gate refuses an edit to a published release post under docs/posts/; registering check-append-only-rows over them waits on how its base resolves on a CI checkout.

### mutation-bound-setsid-escape

An expired mutation run signals only its own process group, so a descendant that calls setsid() survives the bound evidence-kit/SPEC.md §Surviving mutants states; spec rules stating the limit or reaping past it.

### run-validate-suite-bound

The validate runner bounds the mutation spawn but no suite spawn, so a hung suite holds the run and killing it loses every earlier suite's row; spec rules a per-suite bound or an incremental row write.

### bash-floor-rederive

The declared bash floor stays at 4.3 with no shipped construct forcing it; re-derive it under a bash 4.0 run and lower it across installer/SPEC.md §Requirements and its mirrors if the battery passes.

### init-derived-parity-declare

A registry init derives with check-gate-substrate-parity through --with-gate reds assertion I on the in-scope members it leaves out, since init writes no # unregistered: line for them.

### degraded-cell-cause-gate

No gate holds a bare n/a cell, one naming no cause, in a native arm's output, which DOCTRINE.md's A tool obtains what it can requires; the fix migrates the pinned cells and adds a source scan.

### drift-all-degraded-exit

drift-kit's report and its arms other than --cache-ttl exit 0 when every row degrades, which DOCTRINE.md's A tool obtains what it can calls a failure; spec re-rules the report's never-fails-a-session contract first.

### discard-exit-verb

A discard exit, a verb or done-line marker, that --emit queue-shipped and the close's peer-reply --landed step read as no landing, dormant since no entry has been discarded through the done exit since it was filed.

### docs-cochange-gate

canon-kit's check-docs-cochange, holding a documentation page to co-change with its source glob behind a Docs-Exempt trailer valve, dormant until an adopter reports with a repro a recurring miss the content recipe leaves.

### tree-terms-prune-retire

Retire the superseded GATE_SDK_TREE_TERMS_PRUNE_PATHS knob behind a Knob changes declaration and a supersessions task block, dormant until no known consumer binds it.

### configured-read-exit-sweep

Native reads of a required configured file that test is_file() refuse an unreached file at exit 2 where the output contract owes 3; about 79 sites, unread past eight.

### fault-message-allowed-form

No sweep has read whether the crate's exit-2 and exit-3 refusals name a form that would pass.

### command-liveness-tree-arming

This tree binds no flag or verb source for check-command-liveness, so a renamed arm keeps its old spelling in governed prose until a reader runs it.

## Done

