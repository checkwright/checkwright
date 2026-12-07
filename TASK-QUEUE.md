# TASK-QUEUE.md — Checkwright work queue

## Iteration: leftover-sweep-pass

  **Set record**

  **The unit set (2026-12-07, scope, lead decision, not a ruling):** leftover cleanup and refactoring exposed to adopters, on the operator direction, 2026-12-07, in two layers, a declared-supersession gate and opt-in audit classes, with ready adopter asks filling the rest. Must land: `declared-supersession-gate`, `cleanup-audit-classes` and `silent-config-drop`, amendments spec authors and promotes. Should land: `runner-wall-clock-cap` and `run-annotation-reader`, amendments spec authors and promotes, then the debt `help-hook-install-listing`, `ci-watch-poll-interval` and `declaration-field-residue`. Cut to Deferred: `decision-id-act-gate`, first-tier next, `scaffold-diff-arm`, `shell-views-emit`, `windows-lookup-spawn-coverage` and `direction-revision-return`. Cut rule, if spec or build runs long: the debt goes first, in reverse order, then the runner pair; the three musts are never cut. Amendments in several components walk align and the audit stage. Composition: bundled, drain 8 against inflow 5.2. Supersession: none mooted, `scaffold-diff-arm` independent of the supersession gate. Push need: 2 against 2, the closing push and `run-annotation-reader`'s live read.

  **Release (2026-12-07, scope, lead decision):** close cuts v0.73.0 when the three musts land; a must that misses moves the cut to the next close. The `silent-config-drop` refusal of an exported indexed knob ships declared as tightened behaviour.

  **Set widened (2026-12-07, spec, lead decision):** `windows-lookup-spawn-coverage` leaves the cut and joins the debt, last in the cut order, so it goes first if the rule fires. The route is a Rust test of the spawn in `native/src/spec.rs`, which the x64 Windows crate leg already runs, and no CI shape changes. Composition: drain 9 against inflow 5.2.

  **The seam (2026-12-07, scope):** the declaration, the gate, the audit-class templates and the filing and probe command slots are generic mechanism; a consumer's subject kinds, its probe and filing commands, and its severity floor are consumer config under Policy-as-choice. Unused-code detection stays each toolchain's, run as a consumer gate (gate-sdk/SPEC.md §The provenance seam).

---

## New Features

### silent-config-drop

[spec: SPEC-silent-config-drop.md]

A configured always-loaded surface that names no file passes clean. With `CONTEXT_KIT_SURFACES` set in the knob file to a missing path, `--emit always-loaded --ceiling` writes `0 governed file(s)` at exit 0, the meter reads `0cp`, and `check-surface-ratchet` is clean, because `governed()` and `measure()` in `native/src/emit/always_loaded.rs` skip a name that is not a file, as context-kit/SPEC.md §The surface ratchet sanctions. `check-brevity` refuses the same file at exit 2. An adopter met it through a second route: the knob exported in the environment, which gate-sdk/SPEC.md §The knob file gives an indexed knob no override for, is dropped with no notice, so even an in-tree surface reads `0 governed`. An absolute out-of-tree path set in a knob file is governed today, which is the adopter's real need.

**Deliverable:** amendment, design-pending: a configured surface resolving to no file refused on gate-sdk/SPEC.md §Fail-closed contract's configured-file split, in the ratchet, its ceiling writer and the meter; and an exported indexed or keyed knob name refused or noted rather than dropped, its shape the authoring stage's.

**Cost while deferred:** a misconfigured consumer's ratchet governs nothing and reads green at every commit; one adopter keeps a wrapper script until it ships. About half a spec-and-build pass with an audit stage, inferred. Filed 2026-12-07 by scope from an adopter probe the lead relayed, reproduced on a scratch repository against this tree's binary. Owner lookup: `exported`, `absent surface`, `resolves to no file` in this file and the disposed-findings record, none; owners context-kit/SPEC.md §The surface ratchet and gate-sdk/SPEC.md §The knob file.

**The exported knob (2026-12-07, scope, lead decision):** an exported indexed or keyed knob name is refused at exit 2, naming the knob file and its `.local` overlay as the route, not noted. A consumer exporting one today goes red, so the release declarations carry it as tightened behaviour with its problem and probe. The surface naming no file is refused on the configured-file split, which the spec already settles.

### declared-supersession-gate

[spec: SPEC-supersession.md]

doctrine-kit/DOCTRINE.md's *A unit deletes what it leaves behind* is enforced by convention, and dead-code tooling finds only unreachable code, so a superseded path still wired beside its replacement survives every sweep. An adopter's cut-over supersedes a CLI verb family, a database table and its triggers, a config line, scaffold files on disk and doc references at once, and wants each proven gone, including subjects outside the git tree and backups a forward-only install removes at a later step. A second adopter's leftovers are branches and worktrees after a unit lands and README lines stale after a code change; its toolchain already reds dead code in CI.

**Deliverable:** amendment, design-pending: a declaration of what a unit supersedes, each subject bound to the task whose close arms it, and a gate that reds a declared subject still present once that task resolves closed through the task resolver (canon-kit/SPEC.md §The shared spec adapters). Built-in kinds for a tracked path, a literal spelling, and a branch or worktree; a consumer probe command, `CANON_KIT_TASK_LOOKUP_CMD`'s shape, for any other kind, out-of-tree ones included; a subject removed at a later step carries that step as its deleted-by event. No dead-code heuristic and no dead-code command knob: the declaration is the subject, and unused-code detection stays each toolchain's, run as a consumer gate.

**Cost while deferred:** every supersession's leftovers are found by review or not at all, and an adopter proves its cut-over by hand. About a spec-and-build pass with an audit stage, inferred. Filed 2026-12-07 by scope on an operator direction, 2026-12-07, the lead relayed, with an adopter's requirements. Owner lookup: `supersed`, `refactor` in this file and the disposed-findings record, none; adjacent [scaffold-diff-arm](#scaffold-diff-arm), distinct, its subject unmarked new scaffolding; owner canon-kit/SPEC.md.

**The scaffold arm (2026-12-07, scope, lead decision):** [scaffold-diff-arm](#scaffold-diff-arm) stays Deferred, and this unit's amendment names it as a possible later arm of the same gate.

### cleanup-audit-classes

[spec: SPEC-cleanup-audit-classes.md]

No cadence reads refactoring opportunity or a superseded path no declaration names. lifecycle-kit/SPEC.md §The audit roster ships no class, close's brevity pass trims prose only, the second-vendor review hunts defects, and drift-kit's `kpi-task-split` measures the feature and debt split with nothing acting on it.

**Deliverable:** amendment, design-pending: kit-shipped opt-in audit classes, refactor-opportunity and superseded-path, each a prompt template and a seed roster block a consumer selects, off among the set; event-keyed due-ness, release prep at least; findings filed as costed deferred entries, never refactored in the close, through a consumer filing command where the consumer's tracker owns triage, and a consumer severity floor below which a finding is reported but not filed; a doctrine rule for the audit half, and rule 45's enforcement line updated. This repo's roster adopts both.

**Cost while deferred:** refactoring is surveyed by no one, and an adopter has no shipped prompt to schedule. About a spec-and-build pass with an audit stage, inferred. Filed 2026-12-07 by scope on an operator direction, 2026-12-07, the lead relayed. Owner lookup: `refactor`, `audit class` in this file and the disposed-findings record, none; owner lifecycle-kit/SPEC.md §The audit roster.

**Shipped classes (2026-12-07, scope, lead decision):** the amendment rewrites §The audit roster's statement that the kit ships no class, since that is a SPEC statement with no ruling behind it. The classes ship opt-in, off among the set, file through the consumer filing command above its severity floor, and this repo's roster adopts both.

### runner-wall-clock-cap

[spec: gate-sdk/SPEC-wall-clock-cap.md]

`GATE_SDK_STALL_MINUTES` stops a silent battery member only. A member that hangs while printing runs unbounded: on v0.70.0 with the knob at 1, a silent member stopped at 60s with exit 3, while one printing every 5s ran 150s, exited 0 and was never stopped. An adopter keeps its own outer timeout around the battery to cover it.

**Deliverable:** amendment, design-pending: a per-member wall-clock cap knob beside the stall knob, stopping a member at the cap with the stall arm's named stop line and exit code, with a fixture pair and a smoke case, so a caller drops its wrapper. The name is the authoring stage's.

**Cost while deferred:** an adopter carries an outer timeout until it ships, and a printing hang in any consumer's battery runs to that wrapper or forever. About a third of a spec-and-build pass, inferred. Filed 2026-12-06 by the lead after problem-probe-pass' close, from an adopter ask marked not urgent. Owner lookup: `wall-clock`, `STALL_MINUTES` in this file and the disposed-findings record, none; owner gate-sdk/SPEC.md §Layout and configuration.

**Next set (2026-12-06, field-fidelity-pass' scope, lead decision):** cut here because a second component's amendment fires the audit stage; it leads the next set beside [run-annotation-reader](#run-annotation-reader), one align covering both on the gate-sdk surface.

### run-annotation-reader

[spec: SPEC-run-annotations.md]

No kit reads the check-run annotations of a watched CI run, so a runner-image or deprecation notice on a green run goes unseen unless a reader opens the run. This repo's close binding reads them by hand, one API call per job, on every watched push. An adopter asks for the reader.

**Deliverable:** amendment, design-pending: a read-only arm listing a run's annotations (level, path, message) under the curl/gh floor, with a fixture, and the close template's watch reading it on every watched run and filing a non-trivial one as a gap. Filing into a consumer's own notice system stays the consumer's; no sensor daemon. It spans gate-sdk and lifecycle-kit, so its iteration walks the audit stage.

**Cost while deferred:** every close pays a per-job hand read, and a consumer with no such binding misses the notices outright. About half a spec-and-build pass with an audit stage, inferred. Filed 2026-12-06 by the lead after problem-probe-pass' close, from an adopter ask it reshaped. Owner lookup: `annotation` in this file and the disposed-findings record, none; owner gate-sdk/SPEC.md's arm roster and lifecycle-kit's close template.

**Next set (2026-12-06, field-fidelity-pass' scope, lead decision):** first-tier by its class, cut here because joining walks the audit stage; it leads the next set beside [runner-wall-clock-cap](#runner-wall-clock-cap).

**Push (2026-12-07, scope, lead decision):** this unit spends the set's one push beyond the closing push, a mid-iteration push whose watched run the new arm reads live before close.

## Technical Debt

### help-hook-install-listing

The binary's `--help` leaves git-hook placement undiscoverable. Its verb block lists the adopter verbs, and its synopsis shows `--install <op>`, whose ops place an artifact or a queue source. `--install-hooks` appears only in the derived `arms:` line, one name among about a hundred and fifty on a single line. An adopter read the 0.72.0 usage and concluded that the binary has no hook install, though the arm has shipped since v0.26.0.

**Deliverable:** the usage text surfaces hook placement where an adopter reads, in the verb block or the synopsis, derived from the arm table rather than hand-listed, with a usage test that holds it.

**Cost while deferred:** an adopter misses the hook install and hand-wires hooks, or runs none. About a quarter of a build session, inferred. Filed 2026-12-07 by scope from an adopter report the lead relayed, probed against this tree's binary: the arm is listed but buried, not absent. Owner lookup: `--install-hooks`, `usage` in this file and the disposed-findings record, none; owner gate-sdk/SPEC.md §install-hooks.

### ci-watch-poll-interval

`gh run watch` polls every 3s by default with several calls a tick, so a few concurrent watches over a release approach the hourly REST limit an account's sessions share. guard-kit/SPEC.md names it the sanctioned blocking primitive, and RELEASING.md and the close binding prescribe watching every run, with no rate.

**Deliverable:** the sanctioned primitive spelled with `--interval 60`, or a poll ceiling per run stated at its owner, one watch per run and never one per job, and the binding and RELEASING.md following it.

**Cost while deferred:** every watched push spends the shared quota at the default rate; an adopter's sessions exhausted it twice. About a tenth of a build session, inferred. Filed 2026-12-07 by the lead after field-fidelity-pass' close, from an adopter report of exhaustion this repo did not cause; disposed at this scope. Owner lookup: `poll`, `--interval` in this file and the disposed-findings record, none; owner guard-kit/SPEC.md.

### declaration-field-residue

Two readings of a release declaration's problem-and-probe field. `check-release-declaration-parity` compares one field per lead token: `fields()` in `native/src/gates/release_declaration_parity.rs` keeps the first bullet's (`or_insert_with`), so a second bullet sharing a token can swap its probe and pass, and installer/SPEC.md §The upgrade contract states no token uniqueness. And the field reader's meaning test (`meant` in `native/src/declaration.rs`) passes any alphanumeric text after the probe, a remedy included, an honest limit neither gate-sdk/SPEC.md's field reader nor installer/SPEC.md states.

**Deliverable:** the grammar refusing a repeated lead token in a section, or parity comparing every bullet's field; and the meaning test's honest limit stated at its owner.

**Cost while deferred:** a note can swap one probe for another past parity, and a remedy passes as meaning. About a quarter of a build session, inferred. Filed 2026-12-06 by field-fidelity-pass' close second-vendor review, two inbox bullets each re-read at the cited line; disposed at this scope. Owner lookup: `lead token`, `meaning test` in this file and the disposed-findings record, none; owner installer/SPEC.md §The upgrade contract.

### windows-lookup-spawn-coverage

No Windows CI leg runs a fixture suite, so the task resolver's lookup command (canon-kit/SPEC.md §The shared spec adapters) is exercised on Windows only by the cross-compile and the crate's unit tests, and `native/src/spec.rs` holds no Rust test of the spawn. Its Windows claims, a batch-file wrapper receiving no interpreted character, a carriage return read as whitespace and the tree kill at the bound, run on no Windows host. The same holds for any case that lives only in a fixture or a `gate-tests/` script.

**Deliverable:** a Rust test of the spawn in `native/src/spec.rs`'s test module, which the x64 Windows crate leg runs, with no CI shape change. It builds a `TaskResolver` over a stub written the way `stub` in `native/src/hook/stop_liveness.rs` writes one, a `.cmd` on Windows and a shebang script on unix. It holds three claims: a CRLF answer reads as `live`; the wrapper receives the slug as its last argument unaltered; and a stub sleeping past a 1-second bound returns the outlived fault, its own child killed with it. The fixture route was weighed and refused: `check-todo-task-liveness.test.sh` drives its lookup through `bash lookup.sh`, so running it on that leg exercises no batch file without a new `.cmd` case and a new leg step.

**Cost while deferred:** a Windows adopter setting the lookup command meets any spawn defect first, at exit 3 on every precommit. About a fifth of a build session, inferred: one test in an existing module with a precedent stub writer, and no production change expected. Filed 2026-12-06 by field-fidelity-pass' close, from its validate's finding relayed by the lead. Owner lookup: `Windows` with `fixture`, `spawn`, `lookup` in this file and the disposed-findings record, none; owner canon-kit/SPEC.md §The shared spec adapters, the leg gate-sdk/SPEC.md §check-crate-arms.

## Deferred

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

[cost: event/low] [surface: docs] [not-icebox-eligible: 2026-11-14 its since: lever landed at liveness-arm-adoption-pass, and which pages it widens to is the next scope's call]

The site, served from master, documents behaviour no release ships yet. `hookspath-chain` landed after v0.33.0, and an operator-seat install (`op-01`) of v0.33.0 had its `core.hooksPath` replaced with no chain record and an unset restore while gate-sdk/SPEC.md §install-hooks on the site described chaining. v0.34.0 shipped that fix; the gap between a landing and its release stays. Since liveness-arm-adoption-pass, `since:` front matter settles the `docs/hooks/` pages alone; `SITE_KIT_SINCE_PAGES` is the widening lever, and each page it widens to owes a `since:` value judged against the release history.

**Deliverable:** design-pending: whether the site may describe unreleased behaviour, and if not, what marks it (a since-version note, or a release-pinned SPEC copy).

**Cost while deferred:** between a landing and its release, an adopter reading the site is told the published binary does what it does not. Surfaced 2026-10-25 at restore-line-marker-tail-pass' close; filed at the next scope. Owner lookup: `unreleased`, `site` in this file, none; owner docs/site-architecture.md.

### external-state-owner-mode

[cost: event/low] [surface: lifecycle-kit] [not-icebox-eligible: 2026-11-25 carries the operator direction, 2026-11-25, keeping the entry deferred, held only in this entry]

A declared mode where an outside tool renders the queue file and the iteration header: the gates check consistency and a provenance stamp (generator, version, content hash) instead of hand transitions, a corrective message names the owner's command from config, and stage transitions get verbs with JSON results.

**Conflict, standing:** the lead decision of 2026-11-14 (operator-delegated) serves an adopter running its own work engine the checks and the session hooks only, with no lifecycle or queue read adapter, on the refusal's ground that a stamp is worth its being committed and naming HEAD. Operator direction, 2026-11-15, lead-relayed, not a ruling: that decision stands. **Kept deferred, operator direction, 2026-11-25, lead-relayed, not a ruling,** reversing a same-day reopen: the orchestrator adopter, asked, needs none of it, keeping its own lifecycle and queue gates over its own state and calling checkwright only as a verdict-returning step. **Reopens** when an adopter names a lifecycle or queue gate it wants read over its own engine's state.

**Deliverable:** design-pending, a feature, on reopening.

**Cost while deferred:** an outside state owner keeps the queue and stamps in step by hand. Surfaced 2026-11-15 by a design review the operator relayed at this scope. Owner lookup: `state owner`, `rendered by` in this file, none; owner lifecycle-kit/SPEC.md §The state machine.

### command-liveness-flags-fences

[cost: event/low] [surface: canon-kit]

`check-command-liveness` leaves two rounds unasserted, both named in canon-kit/SPEC.md §check-command-liveness's *Deliberately not asserted*: the flags after a verb, which need a per-verb flag grammar the verb list's lines do not carry, and a verb path inside a shell fence, whose head §check-fence-command-head reads and whose verbs no gate walks.

**Deliverable:** design-pending, a feature: a list-grammar extension declaring each verb's flags, and a fence reader over the same verb tree, each with its fixture pair, or a refusal of either recorded in that section.

**Value case, own need only:** the adopter that once named the flags the next round, re-polled 2026-12-01 (lead-relayed), does not run the gate, so it ranks on this repo's prose, whose `--emit` and `--queue` flags and fenced verbs it would hold.

**Cost while deferred:** a doc naming a dropped flag, or a dead verb inside a shell fence, passes; paid when the tool renames a flag or a verb a fence cites. About one iteration with a spec stage, inferred. Filed 2026-11-29 by prose-command-liveness-pass' close from an inbox bullet of its spec session. Re-verified by reading that section's *Deliberately not asserted* line. Owner lookup: `flag grammar`, `fence` in this file and the disposed-findings record, none; owner canon-kit/SPEC.md §check-command-liveness.

### release-body-existing-compare

[observed-by: publish] [cost: event/low] [surface: installer]

The release job's branch for a Release that already exists, the byte-exact compare of its body against the record and the rewrite on a difference (installer/SPEC.md §The release body), has never run live: each release so far took the create branch, since no Release existed for its tag. It was simulated locally only, the compare exiting 0 on an equal body and 1 on one differing by a trailing line feed.

**Deliverable:** the observe half: read that branch's log on the next natural re-run of a tag's release job and dispose what it shows. Never force it by re-running a published release's job, which re-uploads its assets.

**Cost while deferred:** a defect in that branch surfaces only on a re-run, as a failed job or a stale body left in place. One log read when the run exists. Filed 2026-11-29 by workspace-release-edges-pass' close as a gap bullet, promoted at the next scope. Owner lookup: `release-body`, `compare`, `existing Release` in this file and the disposed-findings record, none; owner installer/SPEC.md §The release body.

### backlog-verdict-plan-gate

[cost: event/low] [surface: doctrine-kit]

The optional half of `backlog-per-item-verdict`'s ask: a check refusing an audit plan whose verdict lacks per-item evidence. doctrine-kit ships no plan check today (doctrine-kit/SPEC.md names none), so it needs a home and a plan grammar first.

**Deliverable:** design-pending, a feature: the plan surface the check reads and its home kit, or a refusal recorded.

**Cost while deferred:** the rule is enforced by judgment where no drain covers the backlog. Unsized, a spec stage first. Filed 2026-12-02 by scope from a lead-relayed adopter ask, held out of the set by lead decision. Owner lookup: `audit plan`, `plan check` in this file and the disposed-findings record, none; owner doctrine-kit/SPEC.md.

### powershell-untrusted-reach

[cost: event/low] [surface: guard-kit]

Rule `untrusted_bundle_read`'s PowerShell arm sees a download path only as a literal word (guard-kit/SPEC.md §The rule roster, its PowerShell honest limits). Left out by `powershell-untrusted-read`: the home anchors (`~\`, `$HOME`, `$env:HOME`, `$env:USERPROFILE`) with the path-shaped run's drive-letter and env cut, here-strings read by spelling with the narrowed heredoc interpreter and output-redirect test ported, subexpressions, script blocks and the `*>` stream operators.

**Deliverable:** feature: those reaches, each with its guard-test rows, and the two-part test's part 2 and the class text in guard-kit/SPEC.md §The generic ruleset amended to match.

**Trigger:** a PowerShell section in the prompt-friction log, or an adopter's PowerShell repro.

**Cost while deferred:** a PowerShell read of a download through a variable or a here-string passes unchecked. About a third of a build session, inferred. Filed 2026-12-04 by adopter-edges-pass' close from an inbox bullet of its build; re-verified by reading that honest-limits line. Not fixed at the drain: it moves the guard's verdict from allow to block on those spellings. Owner lookup: `here-string`, `PowerShell read` in this file and the disposed-findings record, none; owner guard-kit/SPEC.md §The generic ruleset.

### task-economics-minutes

[cost: event/low] [surface: drift-kit]

An adopter asked for tokens and minutes per delegated task key, proposing an optional task key on each spend record. The premise fell in part: `--task-economics` (drift-kit/SPEC.md §The task-economics arm, shipped in v0.65.0) already keys spend by the consumer's `DRIFT_KIT_TASK_KEY_CMD`, one row per key and model with tokens and cost. What it lacks is wall-clock time per key, and the record-carried key is the adopter's alternative to the agent-id key source.

**Deliverable:** feature, design-pending: a duration column on the task log, or a refusal recorded in that section; the record-carried key is weighed against the key source with the adopter's reply to the pointer.

**Cost while deferred:** an adopter reads per-task spend but not per-task time. About a quarter of a build session with a spec stage, inferred. Filed 2026-12-04 by adopter-edges-pass' close from an adopter ask in its inbox; re-verified by reading that section and `git tag --contains` on its landing. Owner lookup: `task-economics`, `task key` in this file and the disposed-findings record, none; owner drift-kit/SPEC.md §The task-economics arm.

**Unclaimed (2026-12-04 adopter poll, lead-relayed):** no polled adopter claims it, and the one that probed sets no `DRIFT_KIT_TASK_KEY_CMD` and holds no answer on the key-source pointer; held out of adopter-protocol-pass (lead decision).

### guard-rule-session-scope

[cost: event/low] [surface: guard-kit]

An adopter asked for a per-rule session-class scope, so that rules such as `expansion` and `cd_compound` judge dispatched sessions and leave the main session alone. No knob scopes a rule by session. The ask's second premise fell in part: a consumer rule command reading `.agent_id` can pre-empt the generic ruleset (guard-kit/SPEC.md §Consumer rules), but only by deciding in its place, never by abstaining from one rule.

**Deliverable:** feature, design-pending: a session-class selector per generic rule, keyed on the payload's child id, with guard-test rows in both classes, or a consumer-rule protocol verdict that skips named rules.

**Cost while deferred:** a consumer wanting a rule for children only either keeps it in the main session or writes a replacement decision. About half a build session with a spec stage, inferred. Filed 2026-12-04 by adopter-edges-pass' close from an adopter ask in its inbox; re-verified by reading §Consumer rules' exit protocol. Not fixed at the drain: it moves the guard's verdict for a main-session call. Owner lookup: `agent_id`, `session class` in this file and the disposed-findings record, none; owner guard-kit/SPEC.md §Consumer rules.

**Unclaimed (2026-12-04 adopter poll, lead-relayed):** no polled adopter claims it, and the one that probed configures no guard-kit rules, so no requirement holder exists to spec it against; held out of adopter-protocol-pass (lead decision).

### packer-declaration-source

[cost: event/high] [surface: installer]

The packer holds the names it writes to the release-assets declaration read from the packed tree's `gate-sdk/SPEC.md` (installer/SPEC.md §The packer), a kit SPEC carrying this publisher's templates. A consumer vendoring gate-sdk with its SPEC and packing its own payload under another package name is refused at exit 1 by templates it may not edit.

**Deliverable:** design-pending: the declaring doc as a knob, as `check-release-assets`' positional already allows, or the declaration moved out of the kit SPEC; a native change, its case, and the sentence in installer/SPEC.md §The packer.

**Cost while deferred:** every pack of such a consumer refuses until it edits a vendored kit file; no adopter is known to pack its own payload, inferred. About a third of a build session. Filed 2026-12-04 by adopter-edges-pass' close from an inbox bullet of its build; re-verified by reading §The packer's declaration read and `native/src/release_decl.rs`. Not fixed at the drain: it chooses between two contract shapes. Owner lookup: `declaring doc`, `release-assets` in this file and the disposed-findings record, none; owner installer/SPEC.md §The packer.

### release-runner-capacity-cancel

[cost: event/low] [surface: .github]

On a release day the macOS arm64 hosted runners cancelled five jobs with no code failure, each `not acquired by Runner ... capacity constraints`: three `advisory` native-artifacts legs and two `publish` build legs. The advisory read counts such a cancel as a red, and `publish` needed two leg re-runs before its release and npm jobs could run.

**Deliverable:** design-pending: the advisory read tells a runner-acquisition cancel from a failure, and `publish`'s arm64 build leg retries one automatically, or a refusal of either recorded in RELEASING.md step 4.

**Cost while deferred:** each release whose arm64 legs are not acquired costs a lead ruling over the advisory and manual leg re-runs. Surfaced 2026-12-04 by adopter-install-repair-pass' close, on the v0.68.0 release day, as a gap bullet, promoted at the next scope. Owner lookup: `capacity`, `not acquired`, `runner acquisition` in this file and the disposed-findings record, none; owner RELEASING.md step 4.

### brevity-kit-block-exemption

[cost: event/low] [surface: context-kit]

`check-brevity` judges a kit-written bullet against the consumer's section cap, and its exempt marker is read only on the bullet's line or the line above it (context-kit/SPEC.md §The brevity gate). A kit block's begin marker holds the line above, and an edit inside the block is reverted by the next adopt run, so an over-cap kit bullet in a governed section cannot be exempted or shortened by the consumer. drift-kit's knowledge-friction clause renders at about 400 code points against the default `CONTEXT_KIT_BREVITY_CAP`.

**Deliverable:** design-pending, one of two shapes: skip whole-line kit marker blocks, as `check-doctrine-registration` does, or honour an exempt marker on the begin marker's predecessor; the native change, its fixture pair and the sentence in that section.

**Cost while deferred:** an adopter naming a capped always-loaded file as a clause target and placing a kit block in a governed section reds on a bullet it did not write; the same holds for any adopt-arm or derived block over the cap. About a quarter of a build session with a spec stage, inferred. Filed 2026-12-05 by adopter-protocol-pass' close.

### tree-terms-tip-below-root

[cost: event/low] [surface: gate-sdk]

`check-tree-terms`' tip scan, run below the repository root, resolves `GATE_SDK_TREE_TERMS_PATTERN_FILES` and its kin against the working directory, so a root-relative knob pattern file is refused at exit 2 (missing) where a root run finds it. gate-sdk/SPEC.md §Layout and configuration names each such file "a path from the repository root", and the range mode now enters the root first (`tree_terms::enter_root`). The tip scan cannot simply do the same: every fixture case runs it in a case dir below the root, reading that case's own `scripts/gate-sdk-config.knobs` and pattern files relative to the case dir (§check-tree-terms, "A case dir is not its own repository").

**Deliverable:** design-pending: a below-root tip scan resolves knob-named files from the root while the fixture runner's case-dir knob layer stays hermetic, or the knob roster's sentence says the tip scan reads them from the working directory; the native change, a case, and the sentence in §check-tree-terms.

**Cost while deferred:** a direct binary run of the tip scan below the root is exit 2 on a knob file a root run finds; the battery front-end enters the root first, so a battery run is unaffected. About a tenth of a build session with a spec decision, inferred. Filed 2026-12-05 by lexicon-hardening-pass' close from its build's inbox bullet; re-verified by running the binary from `gate-sdk/` with the knob naming `gate-sdk/templates/msg-patterns.list` (exit 2, missing) and from the root (clean). Not fixed at the drain: entering the root breaks the fixture cases' cwd-relative config. Owner lookup: `below the root`, `root-relative knob` in this file and the disposed-findings record, none; owner gate-sdk/SPEC.md §check-tree-terms.

### speckit-default-catalog

[cost: event/low] [surface: companion]

The Spec Kit extension is listed in Spec Kit's community catalog, which is discovery-only, so `specify extension add checkwright` installs nothing without `--from` and an archive URL. A listing in Spec Kit's default catalog, the built-in install-allowed source, would make the bare form install. That catalog may be maintainer-curated and closed to community extensions.

**Deliverable:** the owner's answer first: ask the catalog's maintainers whether a community extension can enter the default catalog; then the listing and its refresh step in RELEASING.md step 8, or a refusal recorded in companion/SPEC.md.

**Trigger:** the operator's go-ahead for the ask, a new outward request rather than RELEASING.md step 8's per-release refresh. Held until the first observed adopter install (lead decision at the 2026-12-05 scope, not a ruling).

**Cost while deferred:** a catalog reader takes two extra steps, `info` then `add --from`, and the install form names an archive URL. About a tenth of a session for the ask, inferred. Filed 2026-12-05 by lexicon-catalog-pass' close from its build's inbox bullet; distinct from the done `companion-toolkit-profile`, whose community-catalog listing landed. Not fixed or forwarded at the drain: the first step is an outward ask the drain may not make. Owner lookup: `default catalog`, `catalog.json` in this file and the disposed-findings record, none; owner companion/SPEC.md.

### dispatch-write-rights-guard

[cost: event/low] [surface: guard-kit]

The mechanism half of doctrine-kit/DOCTRINE.md's *A dispatch fits its deliverable to the agent's write rights*: a dispatch declares the writes its deliverable needs, and a guard checks them against the dispatched agent's write rights when the agent is launched rather than when it hands back. Today the typed sweep agents carry the split by convention, a read-only type for audits and a mutating one for edits, and no tool-call check reads a dispatch's declared writes.

**Deliverable:** feature, design-pending: the declaration's grammar in a dispatch, the agent rights it is checked against, and a rule on the tool guard with its guard-test rows; or a refusal recorded in guard-kit/SPEC.md.

**Cost while deferred:** a dispatch whose agent cannot write its deliverable is found at hand-back, a wasted agent run. About half a build session with a spec stage, inferred. Filed 2026-12-05 by scope, split from the doctrine unit by lead decision, not a ruling. Owner lookup: `write rights`, `dispatch-time` in this file and the disposed-findings record, the parent only; owner guard-kit/SPEC.md §The tool guard.

### fault-message-allowed-form

[cost: once/low] [surface: gate-sdk]

No sweep has read whether the crate's exit-2 and exit-3 refusals name a form that would pass, doctrine-kit/DOCTRINE.md's *A refusal names the nearest allowed form*. A `Fault` carries one message line and no `help:` line, so the help-line grep over `native/src/gates` sees gate source only; the subject is each `Fault` constructor's text. Distinct from the done `doctrine-adopter-rules`, whose audit settled the four files that grep lists.

**Deliverable:** an audit-sweep over every `Fault` constructor, its findings fixed or filed, and the rule's reach stated in gate-sdk/SPEC.md §Output contract.

**Cost while deferred:** an adopter meeting a refusal that names no allowed form re-derives one. Sized at the 2026-12-05 scope: 1036 `Fault` constructor call sites in `native/src`, tests included, 567 of them refused or usage, so most of a build session; cut from that scope's set by lead decision. Filed 2026-12-05 by adopter-doctrine-pass' close from its spec's inbox bullet; not fixed at the drain, being an audit rather than a fix. Owner lookup: `Fault constructor`, `help line`, `allowed form` in this file and the disposed-findings record, none.

### configured-read-exit-sweep

[cost: once/low] [surface: gate-sdk]

Native reads of a required configured file that test `is_file()` and refuse at exit 2 for anything not a file, so an unreached file (behind an unsearchable directory, a link loop) exits 2 where gate-sdk/SPEC.md §Output contract's configured-file split owes 3. The done `operand-read-exit-split` swapped the queue-transition reads to `exit::present` and `exit::read_configured`; the sites outside it include `audit_roster.rs`, `brief_authority.rs` (two), `enforcement_fresh.rs` (two), `docs_kit_parity.rs`, `docs_highlight_coverage.rs` and `binary_strings.rs`. It is the class's third piecemeal round after the done `configured-file-exit-sites` and `operand-read-exit-split`.

**Deliverable:** every such site swapped to `exit::present` or `exit::read_configured`, each with a unit case on `exit::sealed`, and a self-lint refusing an `is_file()` test followed by a refusal, so the class closes rather than being found a site at a time.

**Cost while deferred:** a gate that cannot reach a required configured file reads as missing (2) rather than unreadable (3); the one adopter on record branches on neither. Sized at this close: 79 `is_file()` lines within three lines of a refusal, across 59 files in `native/src`, an upper bound. Most of a build session with the self-lint, inferred. Filed 2026-12-05 by verdict-fidelity-pass' close from its build's inbox bullet; re-verified by reading the eight named sites, each `is_file()` then a refusal. Not fixed at the drain: the site set is unread past those eight, and its catcher adds a governed name. Owner lookup: `is_file`, `read_configured`, `exit::present`, `configured-file split` in this file and the disposed-findings record, none; [fault-message-allowed-form](#fault-message-allowed-form) is adjacent and distinct, its subject a refusal's text rather than its exit; owner gate-sdk/SPEC.md §Output contract.

**Inferred, not run:** which of the 79 lines read a required configured file, rather than an optional one or a non-configured path — `grep -rn -A3 "is_file()" native/src`, each hit read against its knob.

### sealed-setup-skip

[cost: once/low] [surface: gate-sdk]

`exit::sealed::Sealed::new` turns every setup failure into `None` with no SKIP line, and its callers return on `None` before their cases that need no seal. So the pattern-split parity test in `native/src/knobs/gate_sdk.rs` skips its absent, directory, ENOTDIR, dangling-link and loop cases, and the message-operand tests of `check-commit-msg`, `check-commit-subject` and `check-stamp-subject` skip their absent case, silently. Re-verified 2026-12-06 by scope, reading `Sealed::new`; the skip path not run.

**Deliverable:** the unsealed cases run unconditionally and every `None` prints a SKIP line.

**Cost while deferred:** on a host whose temp setup fails those cases pass unrun; every host this repo's runs reach sets it up, inferred. A few edits. Filed 2026-12-05 by verdict-fidelity-pass' close from its second-vendor review; held out of the next scope's set on its sizing under the budget. Owner lookup: `Sealed`, `SKIP` in this file and the disposed-findings record, none; owner gate-sdk/SPEC.md §Output contract.

### docs-problem-examples

[not-icebox-eligible: 2026-12-06 carries the operator direction, 2026-12-06, in its body] [cost: event/low] [surface: docs]

Operator direction, 2026-12-06: the problem-and-probe framing release notes carry (installer/SPEC.md §The upgrade contract) extends to the public documentation, so a project considering adoption sees, per kit or feature, the problems it solves with an example, beside the probe a release note carries. Cut from problem-probe-pass' set by lead decision under the budget, not a ruling.

**Deliverable:** feature, design-pending: where each kit's or feature's problem statement and example live on the site (docs/site-architecture.md), which source owns them so a page and a note do not restate each other, and a check if one is owed.

**Cost while deferred:** an evaluator reads what each kit does, never which of its own problems it answers. About a build session, inferred. Filed 2026-12-06 by the lead after verdict-fidelity-pass' close. Owner lookup: `problem example` in this file and the disposed-findings record, none; owner docs/site-architecture.md.

### outcome-check-observation

[cost: event/low] [surface: queue-kit]

The mechanism half of doctrine-kit/DOCTRINE.md's *Done means its outcome check passed*: the `observed-by` tag takes only a remote run as its observation (queue-kit/SPEC.md §The tag algebra), and `discharge:` belongs to a ruling, its `manual` operand prior art for the shape, tied to no queue entry's Done move.

**Deliverable:** feature, design-pending: the observation predicate widened to a consumer-selected set of check kinds, operator acceptance opt-in per entry, with the Done move refused until the named check's result is recorded; or a refusal recorded in that section.

**Cost while deferred:** the rule is held by convention alone. About half a build session with a spec stage, inferred. Filed 2026-12-06 by the lead after verdict-fidelity-pass' close, from an adopter's candidate; held out of the next scope's set on the budget. Owner lookup: `observed-by`, `acceptance` in this file and the disposed-findings record, none; owner queue-kit/SPEC.md §The tag algebra.

### tree-terms-verb-flag-form

[cost: event/low] [surface: gate-sdk]

`check-tree-terms` matches a retired name only as a contiguous run (gate-sdk/SPEC.md §The lexicon), so a retired command form whose flag is separated from its verb by other arguments is never found. Data-free repro: a lexicon retiring `tool grant --release` and a tracked line `tool grant --item X --release` report clean.

**Deliverable:** feature, design-pending: a lexicon entry kind for a verb plus a flag, hitting where the flag follows the verb on the same command, bounded by end of line or a shell separator.

**Cost while deferred:** an adopter's retired flag form survives where another argument intervenes; its only stopgap, `check-portability-floor`'s ERE roster, reads as a portability finding. About a quarter of a build session with a spec stage, inferred. Filed 2026-12-06 by the lead after verdict-fidelity-pass' close, from an adopter ask marked not blocking. Owner lookup: `verb plus a flag`, `contiguous` in this file and the disposed-findings record, none; adjacent [tree-terms-tip-below-root](#tree-terms-tip-below-root), distinct; owner gate-sdk/SPEC.md §The lexicon.

### foreign-run-verdict-line

[cost: event/low] [surface: delegation-kit]

`--foreign-run` and `--foreign-resume` print their verdict line on stdout only, so a caller that died mid-turn cannot tell OK from REFUSED or FAILED afterwards, though the run directory's report and stderr survive until the key's next free run. Data-free repro: kill only the parent shell of a `--foreign-run`, let the turn end OK, and nothing under the key's run directory records the verdict.

**Deliverable:** feature, design-pending: the exact stdout line written atomically to a fixed file in the run directory before the clone's removal, cleared with the other returns on the key's next run; or a `--forget <key>` verb for the clearing.

**Cost while deferred:** a caller restarted mid-turn re-runs a turn whose verdict it lost. About a fifth of a build session with a spec stage, inferred. Filed 2026-12-06 by the lead after verdict-fidelity-pass' close, from an adopter ask marked not blocking. Owner lookup: `verdict line`, `result.line` in this file and the disposed-findings record, one 2026-10-04 record on a FAILED open's patch, distinct; owner delegation-kit/SPEC.md §The foreign-vendor run.

### catalog-refresh-arm

[cost: event/low] [surface: companion]

The Spec Kit catalog refresh at each release (RELEASING.md step 8) is composed by hand: the refresh issue's title and its four moved fields, the version, the companion archive's URL, its digest from the `.sha256` sidecar and the changelog URL.

**Deliverable:** feature, design-pending: an arm printing that issue's title and fields off the tag.

**Cost while deferred:** each release's close composes it by hand, three edits at the last one. About a tenth of a build session, inferred. Filed 2026-12-05 by verdict-fidelity-pass' close after its drain. Owner lookup: `catalog refresh`, `refresh issue` in this file and the disposed-findings record, none; adjacent [speckit-default-catalog](#speckit-default-catalog), distinct; owner RELEASING.md step 8 and companion/SPEC.md §The Spec Kit extension.

### direction-revision-return

[cost: once/low] [surface: lifecycle-kit]

The stricter form of doctrine-kit/DOCTRINE.md's *A unit deletes what it leaves behind*: a later stage revising a direction returns the revision to the direction's giver before work proceeds on it. As landed, the rule only states the revision in the hand-back for relay, and lifecycle-kit/SPEC.md §The steering vocabulary lets a later scoping or authoring stage revise a direction on better facts with no return. Lead decision, 2026-12-06, to file it as its own amendment, not a ruling.

**Deliverable:** amendment, design-pending: §The steering vocabulary narrows a later stage's revision of a direction to one returned to its giver, and the doctrine rule's hand-back clause points at it.

**Cost while deferred:** a revision proceeds on the revising stage's judgment and its giver learns of it only from the relayed hand-back, after work has run on it. About a third of a spec-and-build pass, inferred. Filed 2026-12-06 by problem-probe-pass' close, merging two inbox bullets, one from its spec and one from its build. Owner lookup: `giver`, `revision to the` in this file and the disposed-findings record, none; owner lifecycle-kit/SPEC.md §The steering vocabulary.

### one-time-access-findings

[cost: once/low] [surface: doctrine-kit]

doctrine-kit/DOCTRINE.md's *Rigor matches reversibility and reuse* lets a review of a one-time change block only on lost data or a failed rollback. A one-time access or permissions repair that grants the wrong principal loses no data and rolls back cleanly, yet the rollback does not undo the exposure.

**Deliverable:** design-pending: the rule bounds its waiver to changes whose material effects the rollback reverses, and keeps correctness and access-control findings blocking, or states why it does not.

**Cost while deferred:** an adopter applying the rule as written may ship an access repair over an unheld finding. A doctrine edit, inferred. Filed 2026-12-06 by problem-probe-pass' close from its second-vendor review, a policy reading. Owner lookup: `access-control`, `principal` in this file and the disposed-findings record, none; owner doctrine-kit/DOCTRINE.md.

### scaffold-diff-arm

[cost: event/low] [surface: canon-kit]

The same adopter ask's third piece: a diff on an item the task resolver's lookup command classes `once` (canon-kit/SPEC.md §The shared spec adapters) that adds source or tests carrying no `TODO(task: <item>)` marker reds, so scaffolding for a one-time act cannot land unmarked. It would enforce doctrine-kit/DOCTRINE.md's *A unit deletes what it leaves behind*.

**Deliverable:** amendment, design-pending: the arm, its range read and how a diff names its item, reading the class word the resolver now answers.

**Cost while deferred:** scaffolding added with no marker escapes the liveness check and is caught by review alone. About a spec-and-build pass, inferred, design-bearing. Filed 2026-12-06 by the lead after problem-probe-pass' close, from an adopter ask that ranked it behind the resolver, which has landed. Owner lookup: `scaffold`, `once` in this file and the disposed-findings record, none; owner canon-kit/SPEC.md §check-todo-task-liveness.

### guard-inline-eval-exec

[cost: event/low] [surface: guard-kit]

guard-kit judges interpreter heredoc bodies and scratch-script bodies (rule `script_interpreter`) but not inline interpreter code. So `python3 -c 'exec(open(f).read())'`, or `node -e`, `perl -e` or `ruby -e` doing eval or exec over data read at run time, passes, running a file's content as code without the file ever being named as a script.

**Deliverable:** amendment, design-pending: a rule over the `-c`/`-e` code argument denying eval or exec, and each language's equivalents, applied to data read at run time, steering to running the file as a named script. Consumer-selectable, off among the set; a per-language spelling roster with a fixture pair per interpreter.

**Cost while deferred:** a file's content runs as code past the guard whenever a session spells it inline. About half a spec-and-build pass, inferred. Filed 2026-12-06 by the lead after problem-probe-pass' close, from an adopter ask. Owner lookup: `inline`, `-c` with `exec` in this file and the disposed-findings record, none; owner guard-kit/SPEC.md §The rule roster.

### shell-views-emit

[cost: event/low] [surface: guard-kit]

A consumer rule (guard-kit/SPEC.md §Consumer rules) receives the harness's raw hook payload, not the shell reader's views, `native/Cargo.toml` builds no library target, and no mode prints a command's views. So a consumer rule wanting a program and verb with heredoc bodies and quoted spans inert re-implements the reader; an adopter carries its own copy until this ships.

**Deliverable:** amendment, design-pending: a views payload for consumer rules or a `--emit shell-views` arm printing segments and statements as JSON, keeping the no-toolchain constraint (gate-sdk/SPEC.md §The adopter constraints); a library target serves Rust consumers only.

**Cost while deferred:** an adopter's reader copy drifts from the guard's at each reader change. About half a spec-and-build pass, inferred. Filed 2026-12-06 by the lead after field-fidelity-pass' close, from an adopter ask with a data-free repro; disposed at this scope. Owner lookup: `views` in this file and the disposed-findings record, none; owner guard-kit/SPEC.md §Consumer rules.

### decision-id-act-gate

[cost: event/low] [surface: guard-kit]

An adopter offers a generic gate refusing an act on a declared subject (an edit or write tool call, or a shell redirect onto a declared path; optionally a push or publish) unless it names an approved decision id, found through a consumer lookup command of `CANON_KIT_TASK_LOOKUP_CMD`'s shape. It ships its own instance at the point of use. Not taken: commit-message directions, advisory only, and settings files, which the harness owns.

**Deliverable:** amendment, design-pending: the rule in guard-kit's framework (guard-kit/SPEC.md §The guard framework), its subject declaration and lookup, or a refusal recorded.

**Cost while deferred:** none for this repo; the offering adopter keeps its own instance and marked it not urgent, while a second adopter names it its top pending ask. About a spec-and-build pass, inferred. Filed 2026-12-06 by the lead after field-fidelity-pass' close, from an adopter offer; disposed at this scope. Owner lookup: `decision id` in this file and the disposed-findings record, none; owner guard-kit/SPEC.md §The guard framework.

**Next set (2026-12-07, scope, lead decision):** cut from this set, which is sized to its theme and the runner pair; it is first-tier for the next set as the second adopter's top ask.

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

Compaction timing has no per-session signal.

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

### turn-end-context-size-check

No check holds an agent to handing off past a context size its consumer sets.

### personal-one-kit-hooks

A personal install cannot take one kit's hooks alone or opt a worktree out.

### hook-double-registration

Nothing detects a hook registered both by the plugin and by hand.

### outbound-public-text-lint

No rule reads the body of an issue comment, review or release note an agent posts for leak patterns.

### reader-handback-head-line

No return contract names the commit a reviewing agent read.

### readonly-child-gate-arms

An isolated read-only child cannot run the gate binary's non-writing arms.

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

## Done

