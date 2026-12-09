# TASK-QUEUE.md — Checkwright work queue

## Iteration: lint-retirement-pass

  **Set record**

  **The unit set (2026-12-09, scope, lead decision, not a ruling):** adopter asks that retire adopter modules, led by the census residual of v0.76.0's promise. Must land: `census-unsearchable-dir`, debt, and `parse-junit`, an amendment spec authors and promotes. Should land: the amendments `stale-literals-reachability`, `migration-clash-first-claim`, `path-names-manifest-names` and `shell-guard-monitor-tool`, which spec authors and promotes; and the debt `pipefail-unset-scope`, `guard-rules-helper-hoist`, `context-size-config-read`, `catalog-read-all-refusal` and `amendment-delete-reuse-miss`. Build order: `census-unsearchable-dir`, `parse-junit`, `stale-literals-reachability`, `migration-clash-first-claim`, `path-names-manifest-names`, `pipefail-unset-scope`, `guard-rules-helper-hoist`, `shell-guard-monitor-tool`, `context-size-config-read`, `catalog-read-all-refusal`, `amendment-delete-reuse-miss`, the last landing before the build-end push so this iteration's validate reuses CI evidence. A must is never cut. Deferred by the same ruling: `task-economics-usage-source` (demoted by its asker), `deny-row-unread-sites` (design-heavy), and the retired-names trio, the next iteration's set (on `exemption-width-policy`). Composition: bundled, the four gate-sdk lint remainders an adopter ranks, the delegation-kit census and context-size pair, and the guard-kit hoist and Monitor pair; drain 6 against inflow 4.6. Supersession: none in the set; `supersession-exempt-valve` reshaped by `exemption-width-policy`, both out of it. Push need: 2 against 2, inside the budget: one build-end push carrying every unit, so CI's Windows and macOS legs run the native changes and the r-without-x case, and the closing push.

  **The seam (2026-12-09, scope):** the JUnit parse arm, the clash policy and its knob, the reachability scope, the manifest-name read, the `set +o pipefail` scope rule and the Monitor registration are generic mechanism with fixtures; each adopter's runner, migration layout, crate graph and deny terms are consumer config or input (gate-sdk/SPEC.md §The provenance seam).

---

## New Features

### parse-junit

[spec: SPEC-parse-junit.md]

evidence-kit ships no parser for nextest, the common Rust runner, whose stable machine form is a JUnit XML report, so an adopter retiring its own runner onto evidence-kit authors a consumer parser for per-test outcomes. The asking adopter ranks it first: it retires that override and the last piece of its runner.

**Deliverable:** amendment: a kit-shipped `--emit parse-junit` arm on the parse-libtest-json precedent, one scenario per testcase, failure or error to fail, skipped to ignore, covering any JUnit-emitting runner.

**Direction (2026-12-09, lead decision, not a ruling):** the JUnit XML reader stays dependency-free unless spec argues a crate in under gate-sdk/SPEC.md §The adopter constraints' footprint rule; never added silently.

**Cost while deferred:** each Rust adopter writes and maintains the same parser, and one adopter's runner retirement stays blocked. One spec amendment plus one build unit, inferred. Filed 2026-12-09 by the lead after enforcement-catalog-pass' close from an adopter request; re-verified: evidence-kit/SPEC.md names four parse arms and no JUnit reader. Owner lookup: `junit`, `nextest` in this file and the disposed-findings record, none; owner evidence-kit/SPEC.md §The evidence adapters.

### migration-clash-first-claim

[spec: SPEC-migration-clash-first-claim.md]

gate-sdk/SPEC.md §check-migration-guard's **No clash** reds every branch adding a number another unmerged ref adds, so two branches claiming one number both red. An adopter's own migration lint reds only the later claim by author time, and it retires that lint onto the gate only if the gate can let the first claimant win. Ranked by the lead: it retires a whole adopter module.

**Deliverable:** amendment: a selectable clash policy per Policy-as-choice, `both` the default and `first-by-author-time`, with its knob, the author-time read and its tie rule stated, and a fixture pair per policy.

**Cost while deferred:** the adopter keeps a duplicate migration lint beside the gate. One spec amendment plus one build unit, inferred. Filed 2026-12-09 by enforcement-catalog-pass' close from the lead's inbox bullet; re-verified against **No clash**, which reads each ref's additions with no order between claimants. Not fixed at the drain, since it adds a knob and a policy, a spec amendment's work. Owner lookup: `clash`, `first claim`, `author time` in this file and the disposed-findings record, one 2026-11-30 record on the cross-branch read, distinct; owner gate-sdk/SPEC.md §check-migration-guard.

### stale-literals-reachability

[spec: SPEC-stale-literals-reachability.md]

gate-sdk's `--emit stale-literals` flags a test asserting a removed literal anywhere in the tree. An adopter's own lint scopes it by crate reachability, so a literal removed from crate A never flags a test of crate B that cannot reach A.

**Deliverable:** amendment: an opt-in reachability scope reading the workspace dependency graph, `cargo metadata` where present, off by default.

**Cost while deferred:** cross-crate false positives keep that adopter on its own lint. One spec amendment plus one build unit, inferred. Filed 2026-12-09 by enforcement-catalog-pass' close from the lead's inbox bullet; re-verified: gate-sdk/SPEC.md's stale-literal corpus names no reachability scope. Not fixed at the drain, since it adds a knob and a graph read. Owner lookup: `reachab`, `stale-literal` in this file and the disposed-findings record, none; owner gate-sdk/SPEC.md §The since-base corpus.

### path-names-manifest-names

[spec: SPEC-path-names-manifest-names.md] [recurrence: 2026-12-09]

gate-sdk's `check-path-names` judges paths only. An adopter's names lint also refuses a deny term in a `Cargo.toml` package name and its `[[bin]]` names, which no path carries.

**Deliverable:** amendment: the deny-term check extended to manifest-declared names, `Cargo.toml`'s `package.name` and `[[bin]].name` first, behind the existing deny list, with a fixture pair.

**Cost while deferred:** the adopter keeps a names lint for the manifest half. One spec amendment plus one build unit, inferred. Filed 2026-12-09 by enforcement-catalog-pass' close from the lead's inbox bullet; re-verified: gate-sdk/SPEC.md §check-path-names reads path components alone. Not fixed at the drain, since it widens a gate's corpus, a declared behavior change. Owner lookup: `package name`, `Cargo.toml` in this file and the disposed-findings record, none; owner gate-sdk/SPEC.md §check-path-names.

### shell-guard-monitor-tool

[spec: SPEC-shell-guard-monitor-tool.md]

guard-kit's shell guard judges the Bash and PowerShell tools only. A command an agent runs through the Monitor tool is never read, so a sandboxed-read or other shell rule is bypassed there; `tool-guard`'s matcher names Monitor, but it runs only the consumer's own command.

**Deliverable:** shell-guard registered on Monitor's command field with the same rule set and its decision-table rows, or a stated reason in guard-kit/SPEC.md it cannot be.

**Cost while deferred:** every session using Monitor runs its commands unguarded, and an adopter keeps its own guard for them. About half a build session, inferred. Filed 2026-12-09 by enforcement-catalog-pass' close from the lead's inbox bullet; re-verified: `tool-guard`'s matcher in native/src/hook/mod.rs names Monitor and the shell guard's does not. Not fixed at the drain: registering the guard on a new tool moves every Monitor command's verdict, and a close files a verdict-moving guard change and never lands one. Owner lookup: `Monitor` in this file and the disposed-findings record, none; owner guard-kit/SPEC.md §The shell guard.

## Technical Debt

### census-unsearchable-dir

native/src/sessions.rs `every_transcript_listed` checks that the sessions dir and each `subagents` dir list, then returns `every_transcript`'s soft glob, whose walk keeps a path only where it stats. A dir readable but not searchable (r without x) lists clean and every transcript under it vanishes, so `--emit context-census --all` and `--emit compaction-census --all` exit 0 over an empty census where delegation-kit/SPEC.md §The context-size check promises 3. The landed `census-sessions-dir-unlisted` fixture seals the top dir only.

**Deliverable:** debt: one fallible glob walk serving both readers, the census arms faulting at 3 on any failure but not-found and the meters mapping `Err` to empty; an r-without-x case on the sealed fixture.

**Push need (2026-12-09, inside the budget):** the shared build-end push, so CI's macOS leg runs the r-without-x case and its Windows leg the case's skip.

**Cost while deferred:** a census over such a dir reports nothing at exit 0, a residual of the promise v0.76.0 shipped. About a fifth of a build session, inferred. Filed 2026-12-09 by enforcement-catalog-pass' close from its second-vendor review and its refactor-opportunity audit (rev 87e766c529f5), two bullets merged; re-verified at the next scope by reading both functions. Not fixed at the drain: it moves an exit status. Owner lookup: `unsearchable`, `every_transcript` in this file and the disposed-findings record, the done parent only; owner delegation-kit/SPEC.md §The context-size check.

### pipefail-unset-scope

gate-sdk/SPEC.md §The shell reader turns the `pipefail` scope on at `set -o pipefail` and never off, so `check-pipefail-readers` and `check-script-preflight`'s early-exit rule refuse a reader after `set +o pipefail`, where it is safe. An adopter's script lint honours the unset.

**Deliverable:** the shared reader tracks `set +o pipefail` lexically under the same frame rules as the set, its unit test and a fixture row per member gate.

**Cost while deferred:** false refusals keep that adopter on its own script preflight. About a quarter of a build session, inferred. Filed 2026-12-09 by enforcement-catalog-pass' close from the lead's inbox bullet; re-verified: `sets_pipefail` in native/src/shell_lines.rs only ever turns a frame's scope on. Not fixed at the drain: it moves three gates' verdicts, a declared behavior change a build's validate reads before a release carries it. Owner lookup: `set +o` in this file and the disposed-findings record, none; owner gate-sdk/SPEC.md §The shell reader.

### guard-rules-helper-hoist

The `block` helper is spelled identically in native/src/guard/rules/grants.rs, reach.rs, spelling.rs and tools.rs, and liveness.rs, exec.rs and bundle.rs spell its body inline at seven sites. tools.rs' `inline_eval` and exec.rs' `exec_in_place_write` read the host selector fields directly beside `Host::selector`, each spelling its own advise-else-block.

**Deliverable:** debt: one `block` (and grants.rs' `allow`) in rules/mod.rs beside `unread`, every site calling it; the two rules reading through `selector(Selector::..)` with the fields private. No guard verdict moves, the guard-test table the witness.

**Cost while deferred:** a decision-shape change lands in four helpers and seven inline bodies. About a tenth of a build session, inferred. Filed 2026-12-09 by enforcement-catalog-pass' close from its refactor-opportunity audit (rev 87e766c529f5), two bullets merged; re-verified at the next scope by grep, four `fn block` definitions. Owner lookup: `block helper`, `selector` in this file and the disposed-findings record, none; owner guard-kit/SPEC.md §The unread posture.

### context-size-config-read

Three native/src/hook/context_size.rs findings. `band()` narrows the u128 band to u64 with `unwrap_or(u64::MAX)`, so a `DELEGATION_KIT_CONTEXT_HANDOFF_BANDS` value the validator admits but large beside the size maps adjacent contexts to one band and `crossed()` stays silent. The size-then-bands read is spelled again at hook/mod.rs's knob reads. And `size()` and `bands()` keep refusals the delegation-kit table validator already runs first.

**Deliverable:** debt: the band compared in u128, or a bands value above the size refused, with the crossing case on the extreme-value fixture; one `config()` returning the pair for `decide` and the knob reads, parsing as table-validated.

**Cost while deferred:** a missed handoff crossing at an extreme knob value, and a size or bands fix landing twice. About a tenth of a build session, inferred. Filed 2026-12-09 by enforcement-catalog-pass' close from its second-vendor review and its refactor-opportunity and superseded-path audits (rev 87e766c529f5), three bullets merged; re-verified at the next scope by reading `band()` and hook/mod.rs's `size().and_then` line. Not fixed at the drain: the band fix moves a hook verdict. Owner lookup: `band`, `HANDOFF_BANDS` in this file and the disposed-findings record, none; owner delegation-kit/SPEC.md §The context-size check.

### catalog-read-all-refusal

native/src/enforcement_catalog.rs `read_all` refuses an empty member, beside canon_kit.rs' `catalog_refusals`, which knob resolution runs before the gate's only `read_all` call.

**Deliverable:** debt: drop the dead refusal, or share one with the knob validator.

**Cost while deferred:** one refusal spelled twice, the second unreachable. A twentieth of a build session, inferred. Filed 2026-12-09 by enforcement-catalog-pass' close from its superseded-path audit (rev 87e766c529f5); re-verified at the next scope by reading `read_all`. Owner lookup: `read_all`, `catalog_refusals` in this file and the disposed-findings record, none; owner canon-kit/SPEC.md §The enforcement catalog.

### amendment-delete-reuse-miss

Validate's CI-evidence reuse missed after a queue close-out `git rm`'d a merged `SPEC-*.md` amendment: the delete sits outside what `EVIDENCE_KIT_REUSE_IGNORE` lists, so content equality against the CI-covered push failed and all 22 suites re-ran locally, about 25 minutes.

**Deliverable:** design-pending: either the amendment merge-delete lands before the build-end push, an ordering rule in lifecycle-kit/templates/stages/build.md for units held on a remote verdict, or the reuse read treats a pure deletion of a file no suite reads as equal. The second option's premise is open: canon-kit's amendment gates read amendment files in the battery, so an amendment may be no such file.

**Cost while deferred:** about 25 minutes of local re-run per iteration whose close-out deletes an amendment after the push. A template line or a reuse rule, a tenth of a session, inferred. Filed 2026-12-09 by enforcement-catalog-pass' close from the lead's inbox bullet; re-verified: 6d36a52d6 deletes `installer/SPEC-short-commit-subject.md` and the reuse knob ignores only the two paths. Not fixed at the drain: the two routes are a design choice between a template rule and a reuse rule. Owner lookup: `reuse`, `merge-delete` in this file and the disposed-findings record, none; owner evidence-kit/SPEC.md §bin/run-validate.sh.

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

### docs-problem-examples

[not-icebox-eligible: 2026-12-06 carries the operator direction, 2026-12-06, in its body] [cost: event/low] [surface: docs]

Operator direction, 2026-12-06: the problem-and-probe framing release notes carry (installer/SPEC.md §The upgrade contract) extends to the public documentation, so a project considering adoption sees, per kit or feature, the problems it solves with an example, beside the probe a release note carries. Cut from problem-probe-pass' set by lead decision under the budget, not a ruling.

**Deliverable:** feature, design-pending: where each kit's or feature's problem statement and example live on the site (docs/site-architecture.md), which source owns them so a page and a note do not restate each other, and a check if one is owed.

**Cost while deferred:** an evaluator reads what each kit does, never which of its own problems it answers. About a build session, inferred. Filed 2026-12-06 by the lead after verdict-fidelity-pass' close. Owner lookup: `problem example` in this file and the disposed-findings record, none; owner docs/site-architecture.md.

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

### decision-id-act-gate

[cost: event/low] [surface: guard-kit]

An adopter offers a generic gate refusing an act on a declared subject (an edit or write tool call, or a shell redirect onto a declared path; optionally a push or publish) unless it names an approved decision id, found through a consumer lookup command of `CANON_KIT_TASK_LOOKUP_CMD`'s shape. It ships its own instance at the point of use. Not taken: commit-message directions, advisory only, and settings files, which the harness owns.

**Deliverable:** amendment, design-pending: the rule in guard-kit's framework (guard-kit/SPEC.md §The guard framework), its subject declaration and lookup, or a refusal recorded.

**Demoted from adopter-asks-pass (2026-12-07, align, lead decision, not a ruling):** the adopter that ranked it first re-ranked it to adopt later, its tracker not backing the lookup and deleting the code plus `check-supersession` in CI already covering the reversals it would catch, the guard only catching them earlier. No adopter claims it now. A full amendment was drafted and withdrawn at that iteration; recover it from `guard-kit/SPEC-decision-guard.md`'s history. Its open design points, where a reopening starts: the firing case rows cannot fire in the guard-test sandbox, so they move to a `.test.sh`; the shell write-target extraction, one `segment_write_targets` shared with `bounded_write`; the NotebookEdit payload fields, never measured; renderings whose payload carries no text field, where the member declines; the `{user-facing}` items the mark left open; and lexical against canonical containment of the subject.

**Trigger:** a path-bound reversal reaches a commit despite `check-supersession`.

**Cost while deferred:** none for this repo; the offering adopter keeps its own instance and marked it not urgent, and no adopter now claims it. About a spec-and-build pass, inferred. Filed 2026-12-06 by the lead after field-fidelity-pass' close, from an adopter offer; disposed at this scope. Owner lookup: `decision id` in this file and the disposed-findings record, none; owner guard-kit/SPEC.md §The guard framework.

### heredoc-sh-escape-check

[cost: event/low] [surface: gate-sdk]

A `#!/bin/sh` stub a test writes through a heredoc and that `echo`es a backslash escape passes under a bash `sh` and fails under dash, which expands the escape. `check-shellcheck` lints `*.sh` files and never sees a heredoc body as a script (gate-sdk/SPEC.md §check-shellcheck), so the suite passes locally and reds on CI; the run-annotations stub hit it this iteration and was fixed through `printf '%s\n'`.

**Deliverable:** design-pending: either a check over test scripts flagging an `echo` with a backslash argument inside a heredoc whose body opens with `#!/bin/sh`, born native with its fixture pair, or one CI run of the gate-test suites with `sh` resolving to dash.

**Cost while deferred:** the next such stub reds a push after a green local run, one hotfix each. About half a build session, inferred. Filed 2026-12-07 by leftover-sweep-pass' close from the hotfix's inbox bullet; not fixed at the drain, since either route adds a gate or a CI leg. Owner lookup: `heredoc`, `dash` in this file and the disposed-findings record, one 2026-12-04 record on an interpreter heredoc's guard verdict, distinct; owner gate-sdk/SPEC.md §check-shellcheck.

### mutation-hunk-flag

[cost: event/low] [surface: evidence-kit]

evidence-kit's test controls re-run a suite under a consumer env assignment and record red, but nothing checks that every hunk of a mutation commit sits behind its own named flag. An adopter checks this locally for Rust.

**Deliverable:** design-pending: a check that each changed hunk in a declared mutation range names a declared flag, the flag-reference spelling a consumer pattern so no language is baked in, or a refusal recorded in evidence-kit/SPEC.md §Test controls.

**Cost while deferred:** a mutation hunk outside any flag ships active and its control witnesses the wrong defect; the asking adopter holds its own check and ranked the ask low. About half a build session, inferred. Filed 2026-12-08 by the lead from an adopter's tooling audit after adopter-asks-pass' close; kept rather than declined as language-specific, since a consumer pattern carries the language. Owner lookup: `mutation`, `hunk` in this file and the disposed-findings record, one 2026-11-30 record on a control's switch, distinct; owner evidence-kit/SPEC.md §Test controls.

### deny-row-unread-sites

[cost: iteration/low] [surface: guard-kit]

guard-kit/SPEC.md §The unread posture's `deny` rows `grant_path_slot`, `worktree_confinement`, `background_no_record` and `shell_wrapper` decline on what they cannot read and mark no unread site, so under `refuse` they stay fail-open with no refused or advised line. Marking them naively refuses calls whose simple form is the call itself or is refused again, the revert trigger's second clause in `scripts/guard-config.knobs`. The filer's sites, inferred: `grant_path_slot`'s undecided exits come before a pattern match establishes the trigger, and a heredoc-fed check script under a `*/checks/*` grant keeps the heredoc in its simple form. `worktree_confinement` reads no root for a `~` word. `background_no_record` reads no loop on a syntax error or a `done)` case arm. `shell_wrapper` skips a `command` lead followed by an option unmarked (native/src/guard/rules/reach.rs), so `command -p bash -c x` simplifies to `bash -c x`, which the rule blocks on its own test.

**Deliverable:** design, per row, a marked site's trigger and its decided simple form so marking under `refuse` never refuses a call whose simple form is itself or is refused again; then the marks, listed under §The unread posture's marked sites, each with an `unread-posture.test.sh` row.

**Cost while deferred:** the four deny rows stay fail-open on what they cannot read, and each close's unread-log count is blind to them. One build unit after a design pass, inferred. Filed 2026-12-09 by enforcement-catalog-pass' close from the build's inbox bullet, split from the done `unread-advise-row-sites` by lead ruling (a). Not fixed at the drain: each mark moves a call's verdict from pass to block under `refuse`, and a close files a verdict-moving guard change and never lands one. Owner lookup: `deny row`, `unread site` in this file and the disposed-findings record, none; the 2026-10-21 `background_no_record` record judged a compound wait's read-only tail, distinct; owner guard-kit/SPEC.md §The unread posture.

### task-economics-usage-source

[cost: event/low] [surface: drift-kit]

drift-kit's `--task-economics` measures per-task tokens and cost from transcripts. An adopter already holds that measure as task rows in its own store, so the kit measures twice and the two figures can disagree.

**Deliverable:** amendment: a command knob sourcing per-task usage from the consumer, the transcript measure the default.

**Demoted (2026-12-09, adopter relay, lead decision):** the asking adopter reports it gates nothing there, so it ranks below that adopter's lint remainders.

**Cost while deferred:** double measurement and divergent figures for that adopter. One spec amendment plus one build unit, inferred. Filed 2026-12-09 by enforcement-catalog-pass' close from the lead's inbox bullet; re-verified: drift-kit/SPEC.md §The task-economics arm takes its keys from `DRIFT_KIT_TASK_KEY_CMD` and its usage from transcripts alone. Not fixed at the drain, since it adds a knob. Owner lookup: `task-economics` in this file and the disposed-findings record, none; owner drift-kit/SPEC.md §The task-economics arm.

### exemption-width-policy

[cost: event/high] [surface: gate-sdk]

An adopter's lexicon exempt glob held 318 applied install notes out of its lexicon gate and retired names survived there, with nothing flagging the width. Which paths are history is a consumer fact, so the generic mechanism is an exemption-width policy: a consumer-selectable knob, `off` the default or `file`, under which every exemption-class knob across the kits refuses at config load a glob matching more than one path or spanning a directory, naming the knob, the glob and the fix. A design input from a second adopter tree: a live exemption of 163 shipped migrations, held until a planned schema squash, would be refused outright, so the policy likely needs a bound form, a wide glob carrying a `task: <slug>` binding admitted while the item is live and red once it closes.

**Deliverable:** amendment: the knob, an exemption class on the knob rosters, the config-load refusal and the bound form, with fixtures; it spans kits, so align audits it.

**Set (2026-12-09, lead decision, not a ruling):** the next iteration's set with [supersession-exempt-valve](#supersession-exempt-valve) and [bare-script-span-resolver](#bare-script-span-resolver), shipped together; the valve is the per-line route this policy pushes a wide glob onto. One adopter binds `file` the day it ships.

**Cost while deferred:** a wide exemption silently blinds a gate to a whole history dir. About one spec amendment with an audit pass plus a build unit, inferred. Filed 2026-12-09 by the lead after enforcement-catalog-pass' close from an adopter request, its design input bullet merged. Owner lookup: `exemption width`, `exempt glob` in this file and the disposed-findings record, none; owner gate-sdk/SPEC.md §Layout and configuration.

### supersession-exempt-valve

[cost: event/low] [surface: canon-kit]

canon-kit's `check-supersession` spelling kind has no per-line valve: a legitimate surviving mention, a migration note or a changelog line, is held out only by a whole-path `CANON_KIT_RETIRED_SPELLING_EXCLUDE` glob, which blinds the gate to the rest of that file.

**Deliverable:** amendment: a `supersession-exempt: <reason>` valve in the shared exempt window, the reason mandatory, as `command-liveness-exempt` takes it; set with [exemption-width-policy](#exemption-width-policy).

**Cost while deferred:** the adopter widens path excludes and loses coverage. About a fifth of a build session with a spec stage, inferred. Filed 2026-12-09 by the lead after enforcement-catalog-pass' close from an adopter request; re-verified: canon-kit/SPEC.md §check-supersession names no valve. Owner lookup: `supersession-exempt`, `per-line valve` in this file and the disposed-findings record, none; owner canon-kit/SPEC.md §check-supersession.

### bare-script-span-resolver

[cost: event/low] [surface: canon-kit]

`check-command-liveness` never reads a span whose first token is a bare script name such as `attach.sh`, which carries a dot and so is not program-shaped, and `check-docs-cmd` and `check-md-refs` read path-shaped tokens only, so a session doc telling an agent to run a deleted script passed every gate in an adopter's tree.

**Deliverable:** amendment: a consumer-selected script-dir resolver, a knob naming the directories a bare `*.sh` or `*.ps1` span resolves against, off by default per Policy-as-choice; set with [exemption-width-policy](#exemption-width-policy).

**Cost while deferred:** a dead script cited in an instruction surface goes unflagged. About a quarter of a build session with a spec stage, inferred. Filed 2026-12-09 by the lead after enforcement-catalog-pass' close from an adopter request. Owner lookup: `bare script`, `script dir` in this file and the disposed-findings record, none; owner canon-kit/SPEC.md §check-command-liveness.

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

A top-level session has no context-pressure signal that suggests compaction before the harness compacts it.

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

### command-liveness-flags-fences

check-command-liveness asserts neither the flags after a verb nor a verb path inside a shell fence, each needing a grammar the verb list lacks (canon-kit/SPEC.md §check-command-liveness).

## Done

