# TASK-QUEUE.md — Checkwright work queue

## Iteration: installer-adoption-pass

  The lifecycle-kit gates read this header's iteration name and the stage cursor — the last stamp in `.workflow/WORKFLOW-STATE.txt` (lifecycle-kit/SPEC.md §The state machine); queue-kit formalizes the queue format itself and gates this file. One iteration per hardening or roadmap unit; [docs/kits.md](docs/kits.md) maps the kits.

  **Set record**

  **The unit set (2026-12-01, scope, composed under installer-only adoption, operator direction, 2026-12-01, lead-relayed; the composition a lead decision, not a ruling):** the feature [init-lockless-config-claim](#init-lockless-config-claim) leads: probed at this scope, a first `init` over a hand-vendored tree silently replaces the adopter's config and registry, the very move both adopter projects are asked to make. The spec stage authors and promotes it on the installer surface. With it six debts: [speckit-pin-current](#speckit-pin-current), the catalog submission's one tree gap left; [selection-probe-claude-argv](#selection-probe-claude-argv), the evaluator probe's owed first step, its same-day re-run by build or the lead; and four adopter ride-alongs, the canon-kit reader pair [ansi-c-quote-command-split](#ansi-c-quote-command-split) and [single-backtick-span-readers](#single-backtick-span-readers), which share `check-docs-cmd`'s fixture suite and one release declaration, and the audit pair [audit-roster-prompt-directory](#audit-roster-prompt-directory) and [audit-due-pre-stamp-precedence](#audit-due-pre-stamp-precedence) beside the due query an adopter builds on. Composition: bundled; drain 7 against inflow 3.6. Supersession: none, the edited names searched across the pool and the icebox.

  **The pushes (2026-12-01, scope, inside the budget):** push need 2 against 2, one mid-iteration push after build serving the Spec Kit pin's companion job and the feature's hosted consumer-smoke legs, then the closing push. The cut that fits 1 lets the closing push carry both, a red there spending close's hotfix allowance.

---

## New Features

### init-lockless-config-claim

[spec: SPEC-init-unwritten-config.md]

A first `init` over a tree already holding consumer config overwrites it silently. Probed 2026-12-01 with the v0.61.0 package on a scratch repository vendored by hand per installer/SPEC.md §Vendoring without the installer, with no `checkwright.lock`: `init --profile prose` exited 0, and its commit replaced an edited `scripts/canon-config.knobs` with the template, dropping the adopter's knob line, and rewrote a hand-written `scripts/gates.list`, dropping a hand-registered gate. `--dry-run` flagged neither. installer/SPEC.md §init claims nothing on a first install, while its registry hand-off says `init` protects an edited registry. Kit directories copied with `SPEC.md` and `smoke/` keep both, since `init` never deletes.

**Deliverable:** a feature: a first install meeting a config file or registry it did not write keeps and reports it, or merges it under the rule the spec settles, `--force` taking `init`'s file; `--dry-run` names each; a consumer-smoke leg over a hand-vendored tree; and installer/SPEC.md gains the move from a hand-vendored tree onto the installer, the withheld `SPEC.md` and `smoke/` among its leftovers.

**Cost while deferred:** every adopter moving onto the installer (operator direction, 2026-12-01) loses its config edits and hand-registered gates on the first run, silently, recoverable only from the prior commit. About one spec and one build session. Filed 2026-12-01 by scope from its installer-friction probe. Owner lookup: `first install`, `hand-vendored`, `lockless` in this file and the disposed-findings record, none; owner installer/SPEC.md §init.

**Push need (2026-12-01, inside the budget):** the mid-iteration push after build, shared with [speckit-pin-current](#speckit-pin-current), since the new consumer-smoke leg runs on the hosted macOS and Windows legs no local run reaches.

## Technical Debt

### selection-probe-claude-argv

The claude row of `DRIFT_KIT_SELECTION_AGENTS` in `scripts/drift-config.knobs` runs `claude -p --bare`, which reads auth only from an API key or a key helper, so on a subscription-login box every claude line of the first selection-probe run failed with 'Not logged in'. Probed 2026-12-01 by scope: `claude -p --setting-sources project --strict-mcp-config --disable-slash-commands --no-session-persistence` in a fresh temporary directory authenticated on the stored login and answered, reporting no MCP server, skill, hook or `CLAUDE.md` in its context, a self-report rather than a measured coldness.

**Deliverable:** debt: the row's argv authenticated and as cold as the flags make it, its comment stating what still reaches the call, then a same-day `--selection-probe` re-run replacing the three failed claude lines, by build or the lead.

**Cost while deferred:** the probe measures two agents of three, so the cost in [evaluator-root-agent-file](#evaluator-root-agent-file) stays unmeasured for the agent this repo runs most. About a tenth of a build session plus three probe calls. Filed 2026-12-01 by scope, split from that entry, whose owed first step it is. Owner lookup: the parent's, none; owner drift-kit/SPEC.md §The agent-selection probe.

### speckit-pin-current

`companion/toolkits.list` pins Spec Kit at 1.0.12, so the companion job installs the extension with Spec Kit's own command on the 2026-09-25 release, twenty-two releases behind Spec Kit's v1.4.5 of 2026-11-25. The catalog submission's checklist asserts the extension installs from its download URL, and a catalog reader runs the current release.

**Deliverable:** debt: the `speckit` line moved to the current release, `requires.speckit_version` held to companion/SPEC.md §The Spec Kit extension's rule against it, and the companion job green on the push; a recipe or fixture change the job demands rides along.

**Cost while deferred:** the extension's install is proven only on a Spec Kit release no catalog reader runs. About a quarter of a build session plus the watched push. Filed 2026-12-01 by scope from the catalog-preparation probe.

**Push need (2026-12-01, inside the budget):** the mid-iteration push after build, shared with [init-lockless-config-claim](#init-lockless-config-claim), since only the remote companion job installs Spec Kit. Owner lookup: `toolkits.list`, `speckit pin` in this file and the disposed-findings record, none; owner companion/SPEC.md §The toolkit legs.

### audit-roster-prompt-directory

`check-audit-roster` assertion E asks `git ls-files` for a `prompt:` under a `:(literal)` pathspec, which matches a tracked directory recursively, so `prompt: native/src` passes though it names no tracked file (lifecycle-kit/SPEC.md §check-audit-roster, assertion E).

**Deliverable:** debt: assertion E compares each listed path with the prompt exactly, with a bad-fixture block whose `prompt:` names a tracked directory.

**Cost while deferred:** a roster naming a directory as its prompt passes, and the due query hands a scheduler a prompt it cannot read as a file. About a quarter of a build session, lifecycle-kit's fixture suite the fan-out. Filed 2026-12-01 by scheduled-audits-pass' close as a gap bullet, promoted at the next scope. Re-verified by reading the assertion's pathspec in `native/src/gates/audit_roster.rs`. Owner lookup: `prompt:`, `:(literal)` in this file and the disposed-findings record, none; owner lifecycle-kit/SPEC.md §check-audit-roster.

### audit-due-pre-stamp-precedence

lifecycle-kit/templates/stages/close.md step 8 says a machine-due block is due where `--emit audit-due` prints it, and also that a `last:` naming another stage is a pre-stamp, still owed. A 48h class stamped at build an hour before close is not printed, and neither the step nor lifecycle-kit/SPEC.md §The audit roster and §The due query states which reading wins.

**Deliverable:** debt: the SPEC states the precedence for a machine-form block and the step cites it; the due query's contract is untouched unless the ruling moves it into the query, which would make this a feature.

**Cost while deferred:** a close session decides a pre-stamped machine-due class by its own reading, so two closes can sweep or skip the same row. One spec-and-align pass, a template and a SPEC sentence. Filed 2026-12-01 by scheduled-audits-pass' close as a gap bullet, promoted at the next scope. Re-verified by reading step 8 beside §The audit roster's `last` paragraph. Owner lookup: `pre-stamp`, `audit-due` in this file and the disposed-findings record, none; owner lifecycle-kit/SPEC.md §The audit roster.

**Decided at spec, 2026-12-01:** the pre-stamp reading adds to the query's, since §The audit roster already says a pre-stamp's audit is still owed and the query reads `<at>` only as an interval's start. The sentence build lands after that paragraph's pre-stamp sentence: "A block whose `due:` has the machine form is swept where the due query prints it or where its `last:` is a pre-stamp: a pre-stamp's time starts the interval but discharges no audit, and the review's restamp, naming its own stage, ends the pre-stamp." Step 8's first machine-form sentence ends "or where its `last:` is a pre-stamp (lifecycle-kit/SPEC.md §The audit roster)", and its parenthesis on pre-stamps cites the same section. The due query's contract and code are untouched.

### ansi-c-quote-command-split

`split_commands` in `native/src/bashscan.rs` reads an ANSI-C string `$'...'` as a plain single-quoted one, so an escaped apostrophe inside it ends the quote and the real closing one reopens it. In `echo $'it\'s'; bash bin/missing.sh` the second command is never read as a segment by `check-docs-cmd` (A), `check-action-run-path` or `check-procedure-declaration` arm D, which read invocations through `docs_cmd` (canon-kit/SPEC.md §check-docs-cmd).

**Deliverable:** debt: `split_commands` reads `$'...'` with its backslash escapes, with a crate case and a `check-docs-cmd` bad-fixture line hidden today, and a release declaration naming the three gates.

**Cost while deferred:** a command after an ANSI-C string carrying an escaped apostrophe is unread, so a dead path there passes; rare in prose. About a quarter of a build session, three gates' fixture suites the fan-out. Filed 2026-12-01 by scheduled-audits-pass' close as a gap bullet, promoted at the next scope. Re-verified by reading `split_commands`' quote branch. Owner lookup: `ANSI-C`, `split_commands` in this file and the disposed-findings record, none; owner canon-kit/SPEC.md §check-docs-cmd.

### single-backtick-span-readers

Three private code-span readers still pair single backticks where the shared run reader of canon-kit/SPEC.md §The shared spec adapters closes a run only on a run of its length: `inline_code_spans` in `native/src/gates/docs_cmd.rs`, which `check-docs-restatement-parity` also reads, `code_spans` in `native/src/gates/provenance_seam.rs` and `code_spans` in `native/src/gates/queue_hygiene.rs`. A double-backtick span quoting a backtick therefore exposes part of its body to `check-docs-cmd` (C), `check-docs-restatement-parity`, `check-provenance-seam` and `check-queue-hygiene`, and hides the rest. `action_job_ref`'s single-backtick pairing is its SPEC's design and stays.

**Deliverable:** debt: each of the three reads spans through the shared run reader, with a double-backtick case in each gate's fixture pair and a release declaration naming the four gates.

**Cost while deferred:** a false finding or a hidden one on a double-backtick span, rare in this tree. About half a build session, the fan-out being four gates' fixture suites across canon-kit and queue-kit. Filed 2026-12-01 by scheduled-audits-pass' close from an inbox bullet of its spec session; →fix failed because the change moves four gates' verdicts across two kits, a build unit's fixture-and-declaration work rather than a drain repair, and →forward failed because no ruling or operator question is involved. Re-verified by grepping the crate for span readers. Owner lookup: `backtick`, `code_spans`, `code span` in this file and the disposed-findings record, none live; owner canon-kit/SPEC.md §The shared spec adapters.

## Deferred

### benchmark-ab-experiment

[roadmap: later/adoption] [cost: once/low] [surface: drift-kit] [roadmap-summary: A controlled experiment measuring drift with and without governance.]

a controlled A/B trial.

**Cost while deferred:** zero — the self-referential drift-trajectory route already carries the claim this rung would upgrade, and the measurement half it consumes ships independently; what is foregone is an externally-comparable number the project does not currently claim. The controlled differential experiment: same model, same dependent-task series, two arms (ungoverned loop vs Checkwright-governed), drift *accumulation across the series* as the metric — a governance layer's effect, not a model leaderboard number. Metric axis: Drift-Bench's "satisfiable drift". Substrate/vocab primaries: seqBench (arXiv 2509.16866), Drift-Bench (arXiv 2602.02455 — real title "Diagnosing Cooperative Breakdowns in LLM Agents under Input Faults via Multi-Turn Interaction"; the "Decomposing Reasoning Into Failure Types" expansion is confabulated, do not repeat it), Lost-in-Conversation / FlowBench as prior art. Surfaced 2026-07-08 inside adoption-track; split out 2026-07-09 — the self-referential route (drift-trajectory) ships first and this rung upgrades the claim only if demand attests it. The experiment's measurement half — per-stage, per-model, price-weighted token burn off harness transcripts — is the stage-economics meter (drift-kit/SPEC.md §The stage-economics meter); this rung consumes it rather than rebuilding it. Nearer use of that tool: verifying the split-lead posture's savings (lifecycle-kit/templates/lead.md §Economics). Surfaced 2026-07-15 by the per-stage budget analysis that motivated that posture.

### hosted-attestation-service

[roadmap: later/commercial] [cost: event/low] [surface: evidence-kit] [roadmap-summary: Gate runs verified by a neutral party no committing agent can touch.]

hosted attestation. The team/paid rung: gates verified server-side by a party the committing agents cannot touch — hosted gate runs as a neutral attestation, cross-repo drift dashboards, maintained rulesets. A service, not code: cloning the kits does not clone the neutrality or the ops. No longer demand-gated: the operator direction, 2026-10-25, lead-relayed (not a ruling), advances the track. Its tree-side first unit, the gate-run Statement, landed at machine-verdict-contract-pass (evidence-kit/SPEC.md §The gate-run predicate); the service half, outside this tree, stays the operator's. Hosting and sequencing decisions are in the operator's local brief, and its prerequisite mechanism has landed (lifecycle-kit/SPEC.md §Multi-operator semantics). Its single-repo statistics half split off as `iteration-statistics-view`, landed at site-health-statistics-pass (operator direction, 2026-10-17, on consult advice, lead-relayed, not a ruling); the cross-repo dashboards stay here. Surfaced 2026-07-07.

**Cost while deferred:** zero — this is a service rather than tree mechanism, so nothing rots; the residue is that gate runs stay self-attested, which binds only when a party the committing agents cannot touch is asked to trust them.

### companion-toolkit-profile

[roadmap: now/ecosystem] [cost: event/high] [surface: lifecycle-kit] [roadmap-summary: Gate a tree whose specs another toolkit's workflow wrote.]

the interop rung's submission half. The build half landed at companion-catalog-extension: `companion/` holds the Spec Kit extension and both recipes, the consumer smoke's companion arm proves them, and docs/spec-toolkits.md is their landing page (companion/SPEC.md). Horizon `now`, operator direction, 2026-09-29, lead-relayed (not a ruling): the recent iterations work it toward its submission.

**Deliverable:** the Spec Kit community-catalog submission, filed as the catalog's Extension Submission issue with its `download_url` naming the `checkwright-companion-<version>.zip` Release asset; the extension's README and the landing page then gain the catalog's install form.

**Gated on** a published tag carrying that asset, since the catalog installs from a tagged archive, and on [design-partner-preview](#design-partner-preview)'s observed install. **Also gated, operator direction, 2026-09-29, lead-relayed (not a ruling),** on `gate-customer-value-audit`, which landed at gate-sdk-value-pass, and `companion-install-tier`, which landed at companion-tier-delegation-pass: the audit's verdicts decide which gates that tier exposes. **The four preconditions the operator set on 2026-09-27 landed at catalog-submission-preconditions:** `crate-tests-windows-flip`, since red jobs inside a green run read as ignored failures; `linux-glibc-artifacts`; `catalog-landing-docs-polish`; and `spec-toolkits-guarantee`.

**Four more prerequisites, operator direction, 2026-09-29, lead-relayed (not a ruling):** three landed at companion-technical-gates (`install-gate-selection`, `companion-spec-to-code-gates`, `speckit-extension-full-profile`), and `adoption-prompt-templates` landed at companion-adoption-landing. Ground: Spec Kit and OpenSpec are technical toolkits, so a companion offering only document gates reads as near-useless, and the launch needs an early-adopter wow.

**Adopter installs count toward the gate (operator direction, 2026-12-01, lead-relayed, not a ruling):** an adopter project's observed install, made through the installer, counts toward the observed install this submission is gated on, since the catalog listing is the only route a true third party arrives by and so cannot wait on one. The filing, an outward public issue under the operator's account, stays the operator's act. **Tree side, scope 2026-12-01:** the v0.61.0 asset carries every field the Extension Submission template asks for; the one gap left was the Spec Kit pin, taken as [speckit-pin-current](#speckit-pin-current).

**Push need (2026-09-27, inside the budget):** the release tag push beside the closing push, since the submission needs the extension on a published tag; close's release policy decides the cut.

**Cost while deferred:** the extension installs only from a Release URL a reader must already hold, so a Spec Kit user browsing the catalog, where adopters find enforcement extensions, does not find it. Surfaced 2026-08-02 at close.

### design-partner-preview

[roadmap: now/adoption] [cost: event/low] [surface: drift-kit] [roadmap-summary: A small observed preview measuring first green, first useful red and retention on real installs.]

a narrow external preview before any broad announcement: a preview cohort whose composition is set in the operator's private brief, the first install observed live and the rest arriving through the observation record, instrumented for time-to-first-green, first useful red, false-positive dispositions, and 7/30-day retention per kit. It is the first rung on this queue whose deliverable is **evidence from outside this tree** rather than a tree change.

**The TREE HALF landed in `external-install-evidence`** — drift-kit/SPEC.md §The install-observation record and §The install-evidence projection, the `--emit file-install` capture arm, and `docs/install-evidence.md` behind `check-install-evidence-fresh`. What is kept here is the expensive half: operator hours and a calendar window of thirty days or more, running beside later iterations and never inside a stage session. What re-promotes this entry is an observed install, not another tree change.

**Sequencing is the load-bearing part.** The preview runs *before* [benchmark-ab-experiment](#benchmark-ab-experiment), so pilot findings shape that experiment's task classes and metrics rather than being retrofitted to them; per-gate true/false-positive history and profile retention are preview deliverables, not pre-launch builds. The launch direction behind it stays in the private brief; this entry is the queue-visible rung.

**Expected FIRST FINDING, not a precondition** (facts restated to the current floor, operator direction, 2026-10-11, lead-relayed, not a ruling): today's quick start is a one-line install under POSIX sh or PowerShell; bash is owed only by a runnable fence or a registered shell gate; native Windows needs Git for Windows for `git` (docs/requirements.md). So the merged channel gives the installer no delta: those host-floor facts are the observation's output, not its input.

**Refused, grounds carried forward:** parking behind `native-windows-bash-floor` (landed 2026-09-18) or the git-only-floor discharge (the trigger is what the preview measures); the icebox (the highest cost-while-deferred in the intake).

**Operator direction, 2026-09-27, on consult advice:** the cohort is one observed pre-submission install, then the installers the catalogs and the plugin marketplace send; the ledger's `catalog-then-plugin` ruling discharged 2026-09-29. The observed install is owed before the catalog submission; the rest re-promotes on the first observed install.

**Readiness holds discharged:** v0.26.0's repaired front door and `front-door-container-rehearsal` at preview-readiness.

**Operator-seat installs count toward the observed install (operator direction, 2026-10-25, lead-relayed, not a ruling, revising 2026-09-29's that they gate nothing):** an agent session in one operator project on `prose` and one in a second on the full technical profile, each from a lead-drafted cold prompt, then friends on their own machines. `op-01` and `op-02`, both `prose`, were filed 2026-10-25; `op-02` stopped at init's commit, fixed at install-commit-hooks-pass.

**Installer-only adoption (operator direction, 2026-12-01, lead-relayed, not a ruling):** the observed install owed before the catalog submission is the adopter projects', made through the installer, not a stranger's. Both were asked to switch and to report the install, proof, red and checkin fields, through the lead.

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

Its owed first step split off as [selection-probe-claude-argv](#selection-probe-claude-argv) at the 2026-12-01 scope.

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

### brief-payload-reader

[cost: event/high] [surface: delegation-kit]

`check-brief-authority` reads a brief only as a file operand, so a brief passed inline to the harness's `Agent` tool reaches the agent unread (delegation-kit/SPEC.md §check-brief-authority, its honest limit *A dispatch payload is not read*); `native/src/hook/dispatch.rs` reads no brief.

**Deliverable:** feature: a rule on `agent-dispatch-guard` reading the dispatch prompt through the same `DELEGATION_KIT_BRIEF_RULES` grammar and matcher, with its own decision class (advise or deny) and its own resolution of the rule file where the hook runs with no repository.

**Cost while deferred:** every inline dispatch, the common form and this repo's stage dispatches included, is linted only if the dispatcher writes it out and runs the gate first. Filed 2026-11-25 at adopter-followthrough-pass' close from two inbox bullets, the spec session's and build batch 4's. Owner lookup: `payload`, `inline`, `agent-dispatch-guard` in this file, none; owner delegation-kit/SPEC.md §check-brief-authority and §The delegation model.

### manifest-name-deny-terms

[cost: event/low] [surface: gate-sdk]

`check-path-names` reads tracked paths against `GATE_SDK_DENY_TERMS`, so a manifest's package and binary names (the `name` fields of `Cargo.toml` and `package.json`) are outside its corpus.

**Value case void:** re-polled 2026-12-01 (lead-relayed), the adopter that called the arm welcome built its own check and the other wants none, and this repo's manifest names are its public reserved names, so no own need is left; close's eviction weighs it.

**Deliverable:** feature: a manifest-name reading against the deny-term list, its home a `check-path-names` arm or a sibling, with its fixture pair.

**Cost while deferred:** a deny term spelled only in a package or binary name publishes with the package. Filed 2026-11-26 by content-checks-pass' close from an inbox bullet of its build. Owner lookup: `manifest-name`, `package name`, `Cargo.toml` in this file and the disposed-findings record, none; owner gate-sdk/SPEC.md §check-path-names.

### exit-status-funnel-typing

[cost: event/low] [surface: gate-sdk]

The String error funnels still collapse gate-sdk/SPEC.md §Output contract's absent-versus-unreadable cut: the knob loader (`native/src/knobs/mod.rs`) returns an unreadable knob file as a String that each `walk::knob_*` caller maps to refused at 2 where the rule gives input at 3; the spec corpus finders (`manifest_files`, `canonical_specs`, `governed_docs`, `amendments`) carry knob errors (2) and walk errors (3) in one String, mapped input; and the graph registry and vocab reads, `projection_roster`, `fresh::read_captured` and the support-table and llms read helpers do the same.

**Deliverable:** debt: retype those funnels onto `exit::Fault` so each caller receives the kind, with a case per funnel.

**Cost while deferred:** a present-but-unreadable knob file exits 2 instead of 3 and a malformed finder knob 3 instead of 2, so an outside engine retrying on 3 misses one retry or takes a futile one; no in-tree reader branches 2 against 3. About one edit-sweep session, the bulk being some 520 `walk::knob_*` call sites. Split from `exit-status-site-unification` (lead decision 2026-11-25, not a ruling). Filed 2026-11-26 by content-checks-pass' close from its inbox bullet. Owner lookup: `exit::Fault`, `knob loader`, `funnel` in this file and the disposed-findings record, none; owner gate-sdk/SPEC.md §Output contract.

### verdict-key-knob-files

[cost: event/low] [surface: gate-sdk]

An adopter finding, relayed by the lead from the orchestrator adopter and measured on v0.45.0: `--run` reads each kit's knob layers, the gitignored `<stem>-config.local.knobs` overlay among them, but the verdict key's `treeId` names tracked content only, and `worktree` reads `clean` past an untracked tracked-layer file (`--untracked-files=no`). A stored or carried pass can therefore rest on host-local knob values the key does not name. gate-sdk/SPEC.md §run-gates already states, at the verdict store's key, the limit (a knob set in the environment and an untracked file a member reads are in no key field), so widening the key is a feature, not a defect.

**Deliverable:** design-pending, a feature: either a key field digesting every knob file the run read, or a refusal to store or emit a keyed verdict while an untracked knob layer is read, with the verdict-key goldens moved and a fixture per arm.

**Cost while deferred:** a verdict looked up or carried between hosts can be a pass one host's local overlay bought. About one iteration with a spec stage, the key's contract version and goldens moving with it. Filed 2026-11-28 by install-link-safety-pass' close from the lead's relay. Re-verified by reading §run-gates' verdict store's key paragraph and the `worktree` row. Owner lookup: `verdict key`, `local.knobs`, `treeId` in this file and the disposed-findings record, none; owner gate-sdk/SPEC.md §run-gates' verdict store.

### glob-walk-non-utf8-names

[cost: event/low] [surface: gate-sdk]

The shared glob walk skips an entry whose name is not UTF-8 without a word: `entry_path` and `expand` in `native/src/walk.rs` drop it, so a file matched by a glob is absent from the corpus. gate-sdk/SPEC.md §The crate's crosser says a path read from the working directory with no UTF-8 spelling is refused by name at exit 3, and the directory lister already refuses one.

**Deliverable:** debt: the glob walk refuses such a name as the crosser rule states, or the rule states the walk's exception and why, with a unix-only crate case.

**Cost while deferred:** every glob-armed gate passes a file it never read where the name is not UTF-8. About one build session, the fan-out the cost: the walk sits under every glob gate, so every kit's fixture suite reruns, and a tree holding such a name goes from clean to exit 3. Filed 2026-11-28 at foreign-run-metrics-pass' scope, split from `duplicate-text-lossy-identity`, a bullet duplicate-text-reader-pass' close filed. Owner lookup: `non-UTF-8`, `glob` in this file and the disposed-findings record, none; owner gate-sdk/SPEC.md §The crate's crosser.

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

### evidence-schema-strictness

[cost: event/low] [surface: evidence-kit]

Three holds the stacked-head-pass close's second-vendor review found, each re-verified by reading. The shard merge's integral read (`integral` in `native/src/emit/merge_test_shards.rs`) converts a JSON number to `f64` before judging its fraction, so `1.00000000000000001` reads as 1 where evidence-kit/SPEC.md §The test shards refuses a fraction. `docs/contracts/test-shard-plan/v1/schema.json` requires `inputs.stage` while its contract pattern admits `1.0.x`, so a 1.0.0 plan the merge still reads fails the published schema. The test-stack-plan and test-stack-verdict schemas admit a derived base with `from` proven at depth 2, or derived at depth 1, which the reader refuses and §The test stack's base row rules out.

**Deliverable:** debt: the integral judged on the number's own text, a `required` conditional on the contract minor, and an `if`/`then` on `from`, each with a case, the schema edits weighed against each contract's versioning rule.

**Cost while deferred:** a malformed count or base passes where the SPEC refuses it, and a valid old plan fails the published schema. About half a build session. Filed 2026-11-30 by stacked-head-pass' close as three gap bullets, promoted at the next scope. Owner lookup: `integral`, `inputs.stage`, `derived base` in this file and the disposed-findings record, none; owner evidence-kit/SPEC.md §The test shards and §The test stack.

### stage-economics-task-key-join

[cost: event/low] [surface: drift-kit]

An adopter engine wants spend per task and per model with no lifecycle stage stamps. drift-kit/SPEC.md §The stage-economics meter maps each session to the `(iteration, stage)` of its last stamp, so a session no stamp names yields no row.

**Deliverable:** design-pending, a feature: a join keyed by a caller-given task key or transcript list beside the stamp join, its rows kept apart from the stamp-keyed trend log, with a fixture case.

**Value case void:** re-polled 2026-12-01 (lead-relayed), neither adopter wants the join or holds a record of asking for it, and this repo stamps every session, so no own need is left; close's eviction weighs it.

**Cost while deferred:** a consumer without stage stamps prices nothing through the meter and builds its own join. About one spec and one build batch. Filed 2026-11-30 by foreign-run-reap-pass' close from a lead-filed adopter ask, re-verified by reading the join's attribution rule. Owner lookup: `task key`, `transcript list` in this file and the disposed-findings record, none; owner drift-kit/SPEC.md §The stage-economics meter.

### commit-msg-range-scan

[cost: event/low] [surface: gate-sdk]

`check-commit-msg` reads one prospective message, and gate-sdk/SPEC.md §check-commit-msg defers the history-scan backstop to the hosted-attestation rung. An adopter engine would point its privacy patterns at the gate's pattern-file knob and reuse a `--range <base>..<head>` mode over commit messages and added lines rather than build its own.

**Deliverable:** design-pending, a feature: a range mode on the gate, its output and exit contract unchanged, with a fixture case, and the deferral sentence in §check-commit-msg revised to name what the local mode covers.

**Value case, own need only:** the asking adopter, re-polled 2026-12-01 (lead-relayed), built its own range check, so it ranks on this repo's: a message a rebase or cherry-pick rewrites never meets the `commit-msg` hook.

**Cost while deferred:** a leak in a pushed message is found by no local tool. About half a build session. Filed 2026-11-30 by foreign-run-reap-pass' close from a lead-filed adopter ask, re-verified by reading §check-commit-msg's no-argument clause. Owner lookup: `history mode`, `commit-msg --range` in this file and the disposed-findings record, none; owner gate-sdk/SPEC.md §check-commit-msg.

### peer-request-wire-negotiation

[cost: event/low] [surface: lifecycle-kit]

An adopter engine's request, reply and inbox verbs carry the same protocol as lifecycle-kit/SPEC.md §The peer request channel (need, repro, wanted, evidence; filed, refused, landed), which already publishes `# peer-request v1`. The two cannot file to each other until one format serves both.

**Deliverable:** design-pending, negotiated with the adopter before any build: offer `peer-request v1` as the shared format, and spec whatever the adopter needs beyond it as a versioned revision.

**Cost while deferred:** each side's requests reach the other by hand. Two owners, so the first step is the adopter's answer, not a session. Filed 2026-11-30 by foreign-run-reap-pass' close from a lead-filed adopter ask, re-verified by reading the channel's request grammar. Owner lookup: `wire format`, `peer-request v` in this file and the disposed-findings record, none; owner lifecycle-kit/SPEC.md §The peer request channel.

### toml-string-control-characters

[cost: event/low] [surface: installer]

The string reader `quoted` in `native/src/toml_line.rs` admits a raw control character TOML 1.0 forbids in a string (U+0000 to U+001F but tab, and U+007F), in a basic string and a literal one alike. So init's source-tree refusal reads such a package name as parsed rather than refusing it as unparseable (installer/SPEC.md §init), and `check-license-line` and `check-rust-orphan-module`, which read through the same function, take the value as written.

**Deliverable:** debt: `quoted` refuses such a character in either string form, with a crate case carrying a raw U+0001 in a name.

**Cost while deferred:** a manifest value carrying a raw control character, which no real manifest spells, reads as a value where TOML refuses the file. About a quarter of a build session, the three readers' fixture suites its fan-out. Filed 2026-12-01 by scheduled-audits-pass' close as a gap bullet, promoted at the next scope. Re-verified by reading `quoted`, whose basic branch pushes every unescaped character and whose literal branch takes the body whole. Owner lookup: `control character`, `toml_line` in this file and the disposed-findings record, none; owner installer/SPEC.md §init.

### openspec-pin-major

[cost: event/low] [surface: companion]

`companion/toolkits.list` pins OpenSpec at 1.13.2, while OpenSpec is at 2.2.0. Its 2.0.0 moved the skills it installs to `.agents/skills/` and removed its `/opsx:*` commands, so a tree an OpenSpec 2 user writes may carry files the recipe's prune and prose globs were never proven on.

**Deliverable:** debt: the `openspec` line moved to the current release, with the recipe and fixture tree changes the companion job demands.

**Cost while deferred:** an OpenSpec 2 adopter's battery may red on the toolkit's own skill files where the recipe was proven only on 1.x. Unmeasured until the job runs; about half a build session. Filed 2026-12-01 by scope beside [speckit-pin-current](#speckit-pin-current); it gates no catalog submission. Owner lookup: as that entry's, none; owner companion/SPEC.md §The toolkit legs.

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

### liveness-reader-template

No template shows a liveness reader for off-host work, such as a batch job or a CI run.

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

## Done

