# TASK-QUEUE.md — Checkwright work queue

## Iteration: foreign-run-edges-pass

  The lifecycle-kit gates read this header's iteration name and the stage cursor — the last stamp in `.workflow/WORKFLOW-STATE.txt` (lifecycle-kit/SPEC.md §The state machine); queue-kit formalizes the queue format itself and gates this file. One iteration per hardening or roadmap unit; [docs/kits.md](docs/kits.md) maps the kits.

  **Set record**

  **The unit set (2026-11-30, scope, lead decision under the operator's delegation, not a ruling):** an adopter engine's two line-contract asks lead, carried by the debt [foreign-run-edge-defects](#foreign-run-edge-defects) (the split rule and the re-raise first, then its other findings, the adapter substitution's sibling included), with the debt [foreign-run-windows-job-close](#foreign-run-windows-job-close). The features [foreign-run-outbound-check](#foreign-run-outbound-check), [liveness-record-wait-bound](#liveness-record-wait-bound), [foreign-run-empty-audit-ok](#foreign-run-empty-audit-ok) and [init-source-tree-refusal](#init-source-tree-refusal), which the spec stage authors and promotes. Kept deferred: [brief-payload-reader](#brief-payload-reader); the lifecycle-kit authority-claim set leads the next iteration, then [scheduled-judged-audits](#scheduled-judged-audits).

  **The pushes (2026-11-30, lead decision under the operator's delegation, not a ruling):** push need 2 against 2, inside the budget: one mid-iteration push for the Windows crate legs, and the closing push.

---

## New Features

### foreign-run-outbound-check

[spec: SPEC-foreign-run-outbound-check.md]

A `--workspace` run sends the caller's directory to a vendor, and delegation-kit/SPEC.md §A caller-given workspace leaves the outbound check to the caller, after the fact, reading `sent.txt`. Nothing refuses a snapshot before the spawn.

**Deliverable:** design-pending, a feature: a knob naming each adapter's outbound check command, run over the snapshot after `sent.txt` is written and before the spawn, a non-zero exit failing the run pre-spawn, with a case per arm.

**Cost while deferred:** a workspace holding a file the caller must not send reaches the vendor, and the caller's gate sees it only in the record. About half a build session. Filed 2026-11-30 by foreign-run-reap-pass' close from a lead-filed adopter ask, re-verified by reading the section's record-of-what-was-sent paragraph. Owner lookup: `outbound check`, `pre-spawn` in this file and the disposed-findings record, none; owner delegation-kit/SPEC.md §A caller-given workspace.

### foreign-run-empty-audit-ok

[spec: SPEC-foreign-run-empty-audit.md] [recurrence: 2026-11-30]

`--foreign-run --mode audit` reads `OK` on an empty report. A local review adapter's headless run auto-denied its shell tool, returned an empty response body beside a denied-action record and exited 0, so the line read `OK` with nothing read. delegation-kit/SPEC.md §The foreign-vendor run defines `OK` as an adapter exit of 0 with the shape held, which an empty report meets.

**Deliverable:** design-pending, a feature: an audit-mode refusal of an empty report, or the adapter's own nonzero exit on a denied action, offered as a consumer-selectable choice, with a case per arm.

**Cost while deferred:** an audit that read nothing grades `OK`, and only opening `report.txt` tells. Paid at each foreign audit whose tool is denied. Filed 2026-11-29 by orphan-reader-fixes-pass' close from its review, promoted at the next scope. Owner lookup: `empty response`, `empty report` in this file and the disposed-findings record, none; owner delegation-kit/SPEC.md §The foreign-vendor run.

### liveness-record-wait-bound

[spec: SPEC-liveness-record-wait-bound.md]

A producer's liveness record holds a turn end for as long as its PID lives, and delegation-kit/SPEC.md §The turn-end liveness hook states no age bound, so a stalled producer holds the turn unflagged. An adopter engine bounds each background wait by a configured maximum and flags a stall.

**Deliverable:** design-pending, a feature: an opt-in maximum age for a liveness record, past which the hook names the stall rather than holding silently, with a case.

**Cost while deferred:** a hung producer is found by a reader noticing the turn never ends. About one spec and one build batch. Filed 2026-11-30 by foreign-run-reap-pass' close from a lead-filed adopter ask, re-verified by reading the section for an age or stall bound, which it states only for the reader's own call. Owner lookup: `wait bound`, `stalled` in this file and the disposed-findings record, none; owner delegation-kit/SPEC.md §The turn-end liveness hook.

### init-source-tree-refusal

[spec: SPEC-init-source-tree-refusal.md] [recurrence: 2026-11-30]

A close session's post-tag measurement ran the published `install.sh init` in this repo's own checkout, a `cd` that did not carry. It rewrote 22 tracked kit files and added 17 before failing at `--emit graph`, and the tree was restored by hand. `init`'s four preconditions (installer/SPEC.md §init) refuse no target that is a Checkwright source tree.

**Deliverable:** design-pending, a spec change: a fifth precondition refusing a target whose kit directories carry a `SPEC.md` beside a `native/` crate, before any write, naming a scratch repository as the remedy, with a consumer-smoke case.

**Cost while deferred:** a mistyped directory in a maintainer's release measurement rewrites the source tree, caught only by reading the status. About a quarter of a build session. Filed 2026-11-30 by the lead after stacked-head-pass' close as a gap bullet from that close's incident, promoted at the next scope. Owner lookup: `source tree`, `init` refusal in this file and the disposed-findings record, none; owner installer/SPEC.md §init.

## Technical Debt

### foreign-run-edge-defects

Five edge defects of the foreign-vendor run, each re-verified by reading its code or section:

- The interrupt hold's drop restores the dispositions without re-raising a caught signal, so one landing after a stop's last check and before the tree drops (the capture read and removal) is swallowed, then kills the next group at its first poll.
- §The line contract tells a reader to split at its first `->`, yet a key such as `a->b` is one path component and prints unencoded. The unambiguous rule is the first ` -> `, which no value holds since a value's spaces are encoded.
- The post-turn command substitutes `@RUN_DIR@` then `@KEY@` in sequence, so a key holding the text `@KEY@` re-expands inside the run directory, and the directory passes through a lossy display for a non-UTF-8 path. The adapter's own substitution (`substitute` in `native/src/emit/foreign_run.rs`) has the same sequential shape: a prompt path holding a later token's text re-expands.
- No Windows test builds a name with an unpaired surrogate and asserts its published encoding.
- **The id after the leader's reap** calls the reuse window one system call wide. A group that empties during a poll sleep can have its id reissued before the next probe, which then finds the new group live, so the window is up to one poll interval.

**Deliverable:** the re-raise at the hold's last drop, one-pass token substitution over raw bytes for the post-turn command and the adapter, the split rule respelled inside v1 with no line change, a Windows encoding test, and the reuse limit restated or the probe moved to a member pid, each with a case. An adopter engine parsing the line asked for the first two (peer channel, lead-relayed 2026-11-30): the split rule stated in §The line contract with a golden holding a `->` inside a value, which prints as itself, since a value encodes its spaces and never `-` or `>`, and a crate test asserting the signalled wait status of an arm caught during the hold.

**Version and golden (2026-11-30, spec, a decision inside the deliverable, not a ruling):** the respelled split rule moves no contract version, `contract=1.0.0` stays. The writer is unchanged, every line a v1 writer has printed splits the same at its first ` -> `, and §The line contract versions what a writer prints, so no golden moves (its goldens paragraph judges a moved golden against the version rule). The new golden is `run-arrow.txt`: key `a->b`, raw in `key=` and in the run directory's path, and named in the goldens paragraph. The re-raise moves no version either: a death by a signal already prints no line (§The line contract, "Every exit 0, 1 and 2"). The patch, minor and none were weighed; a patch would move every line's bytes for a writer that did not change, against the deliverable's "no line change".

**Push need (2026-11-30, inside the budget):** the mid-iteration push for the Windows encoding test, shared with [foreign-run-windows-job-close](#foreign-run-windows-job-close)'s Windows test in one build batch.

**Cost while deferred:** each defect needs a rare input, a late signal, an arrow or token inside a key, or a pid reissued within a poll interval, and a reader of the contract may split at the bare arrow. About half a build session, plus a remote run for the Windows test. Filed 2026-11-30 by foreign-run-reap-pass' close from its second-vendor review's five holding findings. Owner lookup: `unpaired surrogate`, `@KEY@`, `re-raise`, `reissued` in this file and the disposed-findings record, none; owner delegation-kit/SPEC.md §The foreign-vendor run and §The line contract.

### foreign-run-windows-job-close

On Windows, a foreign run's job is terminated at its program's exit and at its bound, but not when the executor itself is killed outright or interrupted, since the job is not closed on exit. `JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE` on the job and a console control handler would cover both. It is the group-kill amendment's stated Windows honest limit, a follow-on outside its envelope.

**Deliverable:** both mechanisms in the job setup, with a Windows test, and the honest limit in delegation-kit/SPEC.md §The foreign-vendor run, **The stop**, narrowed to what remains.

**Push need (2026-11-30, inside the budget):** the mid-iteration push for the Windows crate leg, shared with [foreign-run-edge-defects](#foreign-run-edge-defects)' encoding test in one build batch.

**Cost while deferred:** a Windows caller's stop-by-key owns what an interrupted executor leaves. About a quarter of a build session, plus a remote run, since no local host compiles the leg. Filed 2026-11-30 by foreign-run-reap-pass' close from its spec stage's gap bullet. Owner lookup: `KILL_ON_JOB_CLOSE`, `console control` in this file and the disposed-findings record, none; owner delegation-kit/SPEC.md §The foreign-vendor run.

## Deferred

### benchmark-ab-experiment

[roadmap: later/adoption] [cost: once/low] [surface: drift-kit] [roadmap-summary: A controlled experiment measuring drift with and without governance.]

a controlled A/B trial.

**Cost while deferred:** zero — the self-referential drift-trajectory route already carries the claim this rung would upgrade, and the measurement half it consumes ships independently; what is foregone is an externally-comparable number the project does not currently claim. The controlled differential experiment: same model, same dependent-task series, two arms (ungoverned loop vs Checkwright-governed), drift *accumulation across the series* as the metric — a governance layer's effect, not a model leaderboard number. Metric axis: Drift-Bench's "satisfiable drift". Substrate/vocab primaries: seqBench (arXiv 2509.16866), Drift-Bench (arXiv 2602.02455 — real title "Diagnosing Cooperative Breakdowns in LLM Agents under Input Faults via Multi-Turn Interaction"; the "Decomposing Reasoning Into Failure Types" expansion is confabulated, do not repeat it), Lost-in-Conversation / FlowBench as prior art. Surfaced 2026-07-08 inside adoption-track; split out 2026-07-09 — the self-referential route (drift-trajectory) ships first and this rung upgrades the claim only if demand attests it. The experiment's measurement half — per-stage, per-model, price-weighted token burn off harness transcripts — is the stage-economics meter (drift-kit/SPEC.md §The stage-economics meter); this rung consumes it rather than rebuilding it. Nearer use of that tool: verifying the split-lead posture's savings (lifecycle-kit/templates/lead.md §Economics). Surfaced 2026-07-15 by the per-stage budget analysis that motivated that posture.

### hosted-attestation-service

[roadmap: later/commercial] [cost: event/low] [surface: evidence-kit] [roadmap-summary: Gate runs verified by a neutral party no committing agent can touch.]

hosted attestation. The team/paid rung: gates verified server-side by a party the committing agents cannot touch — hosted gate runs as a neutral attestation, cross-repo drift dashboards, maintained rulesets. A service, not code: cloning the kits does not clone the neutrality or the ops. No longer demand-gated: the operator direction of 2026-10-25, lead-relayed (not a ruling), advances the track. Its tree-side first unit, the gate-run Statement, landed at machine-verdict-contract-pass (evidence-kit/SPEC.md §The gate-run predicate); the service half, outside this tree, stays the operator's. Hosting and sequencing decisions are in the operator's local brief, and its prerequisite mechanism has landed (lifecycle-kit/SPEC.md §Multi-operator semantics). Its single-repo statistics half split off as `iteration-statistics-view`, landed at site-health-statistics-pass (operator direction 2026-10-17, on consult advice, lead-relayed, not a ruling); the cross-repo dashboards stay here. Surfaced 2026-07-07.

**Cost while deferred:** zero — this is a service rather than tree mechanism, so nothing rots; the residue is that gate runs stay self-attested, which binds only when a party the committing agents cannot touch is asked to trust them.

### companion-toolkit-profile

[roadmap: now/ecosystem] [cost: event/high] [surface: lifecycle-kit] [roadmap-summary: Gate a tree whose specs another toolkit's workflow wrote.]

the interop rung's submission half. The build half landed at companion-catalog-extension: `companion/` holds the Spec Kit extension and both recipes, the consumer smoke's companion arm proves them, and docs/spec-toolkits.md is their landing page (companion/SPEC.md). Horizon `now`, operator direction 2026-09-29, lead-relayed (not a ruling): the recent iterations work it toward its submission.

**Deliverable:** the Spec Kit community-catalog submission, filed as the catalog's Extension Submission issue with its `download_url` naming the `checkwright-companion-<version>.zip` Release asset; the extension's README and the landing page then gain the catalog's install form.

**Gated on** a published tag carrying that asset, since the catalog installs from a tagged archive, and on [design-partner-preview](#design-partner-preview)'s observed install. **Also gated, operator direction 2026-09-29, lead-relayed (not a ruling),** on `gate-customer-value-audit`, which landed at gate-sdk-value-pass, and `companion-install-tier`, which landed at companion-tier-delegation-pass: the audit's verdicts decide which gates that tier exposes. **The four preconditions the operator set on 2026-09-27 landed at catalog-submission-preconditions:** `crate-tests-windows-flip`, since red jobs inside a green run read as ignored failures; `linux-glibc-artifacts`; `catalog-landing-docs-polish`; and `spec-toolkits-guarantee`.

**Four more prerequisites, operator direction 2026-09-29, lead-relayed (not a ruling):** three landed at companion-technical-gates (`install-gate-selection`, `companion-spec-to-code-gates`, `speckit-extension-full-profile`), and `adoption-prompt-templates` landed at companion-adoption-landing. Ground: Spec Kit and OpenSpec are technical toolkits, so a companion offering only document gates reads as near-useless, and the launch needs an early-adopter wow.

**Push need (2026-09-27, inside the budget):** the release tag push beside the closing push, since the submission needs the extension on a published tag; close's release policy decides the cut.

**Cost while deferred:** the extension installs only from a Release URL a reader must already hold, so a Spec Kit user browsing the catalog, where adopters find enforcement extensions, does not find it. Surfaced 2026-08-02 at close.

### design-partner-preview

[roadmap: now/adoption] [cost: event/low] [surface: drift-kit] [roadmap-summary: A small observed preview measuring first green, first useful red and retention on real installs.]

a narrow external preview before any broad announcement: a preview cohort whose composition is set in the operator's private brief, the first install observed live and the rest arriving through the observation record, instrumented for time-to-first-green, first useful red, false-positive dispositions, and 7/30-day retention per kit. It is the first rung on this queue whose deliverable is **evidence from outside this tree** rather than a tree change.

**The TREE HALF landed in `external-install-evidence`** — drift-kit/SPEC.md §The install-observation record and §The install-evidence projection, the `--emit file-install` capture arm, and `docs/install-evidence.md` behind `check-install-evidence-fresh`. What is kept here is the expensive half: operator hours and a calendar window of thirty days or more, running beside later iterations and never inside a stage session. What re-promotes this entry is an observed install, not another tree change.

**Sequencing is the load-bearing part.** The preview runs *before* [benchmark-ab-experiment](#benchmark-ab-experiment), so pilot findings shape that experiment's task classes and metrics rather than being retrofitted to them; per-gate true/false-positive history and profile retention are preview deliverables, not pre-launch builds. The launch direction behind it stays in the private brief; this entry is the queue-visible rung.

**Expected FIRST FINDING, not a precondition** (facts restated 2026-10-11 to the current floor, operator direction, lead-relayed, not a ruling): today's quick start is a one-line install under POSIX sh or PowerShell; bash is owed only by a runnable fence or a registered shell gate; native Windows needs Git for Windows for `git` (docs/requirements.md). That is why the merged channel gives the installer no delta — those host-floor facts are an output of the observation, not an input.

**Refused, grounds carried forward:** parking behind `native-windows-bash-floor` (landed 2026-09-18) or the git-only-floor discharge (the trigger is what the preview measures); the icebox (the highest cost-while-deferred in the intake).

**Operator direction on consult, 2026-09-27:** the cohort is one observed pre-submission install, then the installers the catalogs and the plugin marketplace send; the ledger's `catalog-then-plugin` ruling that sequenced those two ecosystem units first discharged 2026-09-29, both published. The observed install is owed before the catalog submission; the rest re-promotes on the first observed install.

**Readiness holds, both discharged:** the 2026-09-26 hold until v0.26.0 published the repaired front door, and the 2026-09-29 clean-container rehearsal, `front-door-container-rehearsal` at preview-readiness, filed to the author seat's record.

**Operator-seat installs count toward the observed install (operator direction 2026-10-25, lead-relayed, not a ruling, revising 2026-09-29's that they gate nothing):** an agent session in one operator project on `prose` and one in a second on the full technical profile, each from a lead-drafted cold prompt, then friends on their own machines. `op-01` and `op-02`, both `prose`, were filed 2026-10-25; `op-02` stopped at init's commit (`init-commit-runs-adopter-hooks`, landed at install-commit-hooks-pass).

**Comparison arm (operator direction 2026-10-17, lead-relayed, not a ruling):** where the metrics allow, beside a custom-CI baseline and one named same-seat entrant, on mistakes caught, setup effort, interruptions and retention.

**Cost while deferred — still the highest of its intake, and now the more exposed half.** Every claim that would be strongest with external evidence still rests on internal dogfooding, and the channel that would carry it is built and reading zero: the published page states an honest `0` on every pass while the volume of unattested governed surface keeps growing. Deferring also silently defers [benchmark-ab-experiment](#benchmark-ab-experiment), since running that first would fix the wrong metrics. Surfaced 2026-08-02 at close as the review's fourth-ranked item.

### external-gate-quality-evidence

[cost: event/low] [surface: drift-kit]

durable, published evidence of **gate quality as experienced outside this tree**: per-gate true/false-positive history, the disposition of each red a non-author hit, and whether a red changed behaviour or was worked around. The direct answer to the standing threat that a false positive converts the enforcement advantage into bypass and distrust — every blocking gate raises the stakes of a wrong red.

**Why it is not just a report.** The tree already publishes evidence projections, so the mechanism exists; what does not exist is a *population* to measure. A red in this repo is authored and dispositioned by the same party, which cannot distinguish a gate that is right from a gate whose author agrees with it.

**The record's FIELDS landed in `external-install-evidence`**, settling the open design question the deferred form carried: the collection surface is a new capture stream — the observation record's `red` line, with its closed `<verdict>`, `<disposition>` and `<behaviour>` sets — rather than a field on a disposition this tree already records, the disposition being measured being the *adopter's*. What is kept here is the evidence itself, which accrues only once observations exist; `docs/install-evidence.md` publishes zero reds today, and a population is what re-promotes this entry.

**The bundle with [design-partner-preview](#design-partner-preview) was not convenience.** This entry's own carry sentence rules the history unrecoverable — it cannot be retroactively collected, and starts accruing only once someone decides to record it — so a protocol landing without the gate-quality fields designed into it would have sent the first installs' reds somewhere this baseline can never read. There was one chance to fix the record's fields and it is spent.

**Cost while deferred — moderate, asymmetric, and no longer unrecoverable.** The gate-quality claim still rests on fixture pairs and a green battery, which prove a gate does what its author specified and say nothing about whether that was the right thing to specify. The irreversible half is discharged: the record exists, so the history starts accruing at the first observation rather than never. What remains is that the first externally-hit false positive is argued from anecdote until a population exists. Surfaced 2026-08-02 at close, in the same intake pass, as the last of the growth half.

### record-stamp-encoding-compression

[cost: event/low] [surface: queue-kit] [recurrence: 2026-09-03] [not-icebox-eligible: 2026-09-22 operator-ruled direction of 2026-09-01; evicting it would demote that ruling]

buy discrimination in the queue's record stamps by RE-ENCODING them rather than by adding text, the deferred pool's per-entry budget being what makes added text the wrong trade.

**Operator-ruled 2026-09-01, and the ruling picked a route none of the three escalated options offered.** The escalation asked how to disambiguate two same-day recurrences and proposed, among others, an iteration slug beside the date. That was REFUSED: adding a field spends the budget the format is trying to protect. The worked example given is `YYYY-MM-DD` → a dashless `YYMMDDHHMM` — **the same ten columns, now carrying hour and minute** — which discriminates same-day instances outright and needs no slug. Array notation for multiple stamps is named as a further step, and the direction is stated to generalize to other task-record components rather than to `recurrence:` alone.

**The envelope is one knob now.** queue-kit-unwrap moved the entry cap to code points (`QUEUE_KIT_ENTRY_CAP`) and deregistered `check-queue-wrap` here, so a shorter stamp frees budget but no columns; same-day discrimination is untouched. Weighed at that close and kept: dropping it would re-scope an operator ruling.

**The column axis was witnessed three times before the wrap limit left.** 2026-09-01: `/spec` blocked — `native-gate-port-remaining-corpus`'s lead line could not hold two `spec:` refs under 100 columns. 2026-09-03: the wall forced minting a second host, `drift-kit-bin-port-residue`, for an encoding reason. 2026-09-04: four cuts wanted four refs against a base that held one; four per-cut entries taken instead.

**The gain is the ENCODING, not the list:** the recurrence field is already an array (queue-kit/SPEC.md §The tag algebra), and the duplicate axis exempts tag lines (§check-queue-hygiene), so only same-day discrimination is left to buy.

**The costs, probed rather than listed, because a reader meeting this cold should price it.** Date stamps span `recurrence:` and `ruled:` declarations, filed-prose provenance lines, gap-inbox bullets, survey-record headings and WORKFLOW-STATE stamps; the evidence manifest's trailing date field is OPTIONAL and so is not a cost, correcting the relayed picture. FOUR crate gates carry a date predicate (`stage_evidence.rs`, `stage_entry.rs`, `gap_inbox_neutrality.rs`, `evidence_manifest.rs`, the first two spelling their own `is_date`), and SEVEN shell tools stamp `date +%F` outside fixtures and smoke, none of which stamps a time today. `YY` also drops the century, a deliberate trade rather than an oversight to find later.

**Why design-pending:** the ruling fixes the DIRECTION and not the grammar. Open: which components take the new encoding and in what order, whether the change is a migration or a read-both-write-new window, and what each date-reading gate asserts across it — a wrong answer reds every governed surface at once.

**Cost while deferred:** low and bounded — every entry needing discrimination keeps buying it with text against the entry budget. Filed 2026-09-01 by close under CLAUDE.md §Housekeeping's operator-directed exception; it rides no cut and is no hotfix.

### evaluator-root-agent-file

[cost: event/low] [surface: gate-sdk] [not-icebox-eligible: 2026-10-25 split on the operator direction of 2026-10-17 and waits on the operator's first selection-probe run; evicting it would compress that direction away]

surface (c) of `evaluator-agent-discovery`, split off at evaluator-discovery-pass' scope (operator direction 2026-10-17, lead-relayed, not a ruling): a root `AGENTS.md` for evaluators and adopters, since a cloning agent reads the maintainer-internal `CLAUDE.md`.

**Why split rather than built:** `check-root-tiering`'s built-in allowlist rejects a stray second agent file at root (context-kit/SPEC.md §The AGENTS.md agent-file adapter smoke asserts it), and an `AGENTS.md` is the always-loaded file of any agent that reads one, so an evaluator-facing file would also load into every such session working here, foreign adapters running stages included. **Inferred, not run:** which foreign adapters this repo dispatches read `AGENTS.md`.

**Deliverable:** design-pending, a feature: the file's audience and home and the rule `check-root-tiering` takes on it, or a refusal recorded.

**Cost while deferred:** a cloning agent's first read is maintainer-internal instructions; whether that costs a recommendation is unmeasured until drift-kit's `--selection-probe` runs (drift-kit/SPEC.md §The agent-selection probe). Run it before a scope weighs this entry, and again once its change publishes. **First run, operator, 2026-10-25:** 2 named of 9 asked; codex named checkwright for gates and verify, agy on none, and claude failed all three, since the row's `--bare` in scripts/drift-config.knobs skips the stored login and exits 'Not logged in' on a subscription-login box. Owed first: an argv both cold and authenticated, or that row's honest limit stated, then a same-day re-run replacing the three failed lines. Filed 2026-10-17 by evaluator-discovery-pass' scope as a split remainder. Re-verified there: no root `AGENTS.md`. Owner lookup: the parent's, none; owner gate-sdk/SPEC.md §check-root-tiering.

### codex-plugin-hook-discovery

[cost: event/high] [surface: plugin]

`codex-cli` 0.162.1 and 0.163.0 (re-probed 2026-10-21 through the app server's `hooks/list`) discover no plugin hooks while the package root carries the portable `plugin.json` (with or without `extensions.com.openai` hooks or a `.codex-plugin/plugin.json` beside it); without that manifest `hooks/hooks.json` is discovered and the unchanged rendering blocks correctly. Likely upstream: Codex's build docs say `hooks/hooks.json` is discovered by default. Codex guard wiring is tier 1 (operator direction 2026-09-28).

**Deliverable:** on a Codex release discovering hooks beside the root manifest, re-run plugin/SPEC.md §The validation leg's Codex install, wire the guards, and update plugin/SPEC.md's Codex row and plugin/README.md's guard bullet. Its patch residue split off as `codex-patch-path-residue` at foreign-harness-write-path-pass' scope (operator direction 2026-10-23, lead-relayed, not a ruling), and landed there.

**Cost while deferred:** a Codex adopter gets the skills and no shell, wakeup or workflow-state guard. Filed 2026-10-18 by harness-reach-pass' close. Re-verified there: plugin/SPEC.md's Codex row and limits. Re-probed 2026-10-25 on 0.164.0 in a scratch home: still none beside the root manifest; with it moved aside the hooks are discovered, marked untrusted, since 0.164.0 gates plugin hooks on trust. Owner lookup: `codex`, `apply_patch` in this file and the disposed-findings record, none; owner plugin/SPEC.md §The harnesses.

### site-documents-unreleased

[cost: event/low] [surface: docs] [not-icebox-eligible: 2026-11-14 its since: lever landed at liveness-arm-adoption-pass, and which pages it widens to is the next scope's call]

The site, served from master, documents behaviour no release ships yet. `hookspath-chain` landed after v0.33.0, and an operator-seat install (`op-01`) of v0.33.0 had its `core.hooksPath` replaced with no chain record and an unset restore while gate-sdk/SPEC.md §install-hooks on the site described chaining. v0.34.0 shipped that fix; the gap between a landing and its release stays. Since liveness-arm-adoption-pass, `since:` front matter settles the `docs/hooks/` pages alone; `SITE_KIT_SINCE_PAGES` is the widening lever, and each page it widens to owes a `since:` value judged against the release history.

**Deliverable:** design-pending: whether the site may describe unreleased behaviour, and if not, what marks it (a since-version note, or a release-pinned SPEC copy).

**Cost while deferred:** between a landing and its release, an adopter reading the site is told the published binary does what it does not. Surfaced 2026-10-25 at restore-line-marker-tail-pass' close; filed at the next scope. Owner lookup: `unreleased`, `site` in this file, none; owner docs/site-architecture.md.

### ruling-claim-outside-ledger

[cost: event/low] [surface: lifecycle-kit]

Only TRAJECTORY.md holds rulings (operator direction, 2026-10-25), yet tracked prose labels as rulings what it does not hold: record-stamp-encoding-compression's 'Operator-ruled 2026-09-01' and its `not-icebox-eligible` reason; design-partner-preview's 'Consult ruling, 2026-09-27' was relabelled at this filing. Others are unsurveyed.

**Deliverable:** design-pending, a feature: relabel each instance as the direction it is, and a gate that reds a ruling claim on a tracked surface naming no ledger entry (enforcement-first).

**Cost while deferred:** a session reading the label treats a direction as operator-class and escalates what it could decide. Surfaced 2026-10-25 at restore-line-marker-tail-pass' close; filed at the next scope. Owner lookup: `ruling`, `ruled` in this file, the two instances; owner lifecycle-kit/SPEC.md §The steering vocabulary.

**Leads the set after foreign-run-edges-pass** (lead decision 2026-11-30, not a ruling, revising its two earlier holds): the lifecycle-kit authority-claim set of this entry, [disposition-basis-class](#disposition-basis-class), [hotfix-ruler-literal-gate](#hotfix-ruler-literal-gate) and [close-surfaces-ignored-members](#close-surfaces-ignored-members). One authority-claim gate family may hold the first three's classes. Deferred this time because an adopter's parser-blocking asks come first; [scheduled-judged-audits](#scheduled-judged-audits) follows this set.

### external-state-owner-mode

[cost: event/low] [surface: lifecycle-kit] [not-icebox-eligible: 2026-11-25 carries the operator direction of that date keeping the entry deferred, held only in this entry]

A declared mode where an outside tool renders the queue file and the iteration header: the gates check consistency and a provenance stamp (generator, version, content hash) instead of hand transitions, a corrective message names the owner's command from config, and stage transitions get verbs with JSON results.

**Conflict, standing:** the lead decision of 2026-11-14 (operator-delegated) serves an adopter running its own work engine the checks and the session hooks only, with no lifecycle or queue read adapter, on the refusal's ground that a stamp is worth its being committed and naming HEAD. Operator direction 2026-11-15, lead-relayed, not a ruling: that decision stands. **Kept deferred 2026-11-25, operator direction, lead-relayed, not a ruling,** reversing a same-day reopen: the orchestrator adopter, asked, needs none of it, keeping its own lifecycle and queue gates over its own state and calling checkwright only as a verdict-returning step. **Reopens** when an adopter names a lifecycle or queue gate it wants read over its own engine's state.

**Deliverable:** design-pending, a feature, on reopening.

**Cost while deferred:** an outside state owner keeps the queue and stamps in step by hand. Surfaced 2026-11-15 by a design review the operator relayed at this scope. Owner lookup: `state owner`, `rendered by` in this file, none; owner lifecycle-kit/SPEC.md §The state machine.

### brief-payload-reader

[cost: event/high] [surface: delegation-kit]

`check-brief-authority` reads a brief only as a file operand, so a brief passed inline to the harness's `Agent` tool reaches the agent unread (delegation-kit/SPEC.md §check-brief-authority, its honest limit *A dispatch payload is not read*); `native/src/hook/dispatch.rs` reads no brief.

**Deliverable:** feature: a rule on `agent-dispatch-guard` reading the dispatch prompt through the same `DELEGATION_KIT_BRIEF_RULES` grammar and matcher, with its own decision class (advise or deny) and its own resolution of the rule file where the hook runs with no repository.

**Cost while deferred:** every inline dispatch, the common form and this repo's stage dispatches included, is linted only if the dispatcher writes it out and runs the gate first. Filed 2026-11-25 at adopter-followthrough-pass' close from two inbox bullets, the spec session's and build batch 4's. Owner lookup: `payload`, `inline`, `agent-dispatch-guard` in this file, none; owner delegation-kit/SPEC.md §check-brief-authority and §The delegation model.

### manifest-name-deny-terms

[cost: event/low] [surface: gate-sdk]

`check-path-names` reads tracked paths against `GATE_SDK_DENY_TERMS`, so a manifest's package and binary names (the `name` fields of `Cargo.toml` and `package.json`) are outside its corpus; the orchestrator adopter called that arm welcome, not required.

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

`check-command-liveness` leaves two rounds unasserted, both named in canon-kit/SPEC.md §check-command-liveness's *Deliberately not asserted*: the flags after a verb, which need a per-verb flag grammar the verb list's lines do not carry (an adopter named this the next round), and a verb path inside a shell fence, whose head §check-fence-command-head reads and whose verbs no gate walks.

**Deliverable:** design-pending, a feature: a list-grammar extension declaring each verb's flags, and a fence reader over the same verb tree, each with its fixture pair, or a refusal of either recorded in that section.

**Cost while deferred:** a doc naming a dropped flag, or a dead verb inside a shell fence, passes; paid when the tool renames a flag or a verb a fence cites. About one iteration with a spec stage, inferred. Filed 2026-11-29 by prose-command-liveness-pass' close from an inbox bullet of its spec session. Re-verified by reading that section's *Deliberately not asserted* line. Owner lookup: `flag grammar`, `fence` in this file and the disposed-findings record, none; owner canon-kit/SPEC.md §check-command-liveness.

### scheduled-judged-audits

[roadmap: next/adoption] [cost: event/high] [surface: lifecycle-kit] [roadmap-summary: Audit-roster classes an outside scheduler can run as model-judged audits, with a structured verdict record and a due query.]

A generic adopter ask, two adopters: run the audit roster's classes as scheduled, model-judged audits from outside a close session. Three parts, in the ask's priority order. (3, highest) A roster class names its prompt, so an external scheduler hands a due class to `--foreign-run --mode audit` with no scope restated. (2) A structured findings record of a judged sweep: file:line pairs and one verdict word from a per-class declared set (default `clear`, `findings`, `declined`; two listed words is no verdict), with a shape gate checking the record against the tree. (1) A pure due query, taking `--now` and event inputs, over `due:` in an event form or an interval-from-`last:` form (`48h`), printing one fixed-key typed JSON line per due class (`class`, `why`, `prompt`, `scope[]`) and exiting 0 when none is due. Worked example, consumer-owned: a cross-instruction-file contradiction audit, the same topic carrying different rules.

**Deliverable:** design-pending, a feature: the class-to-prompt link, the findings record and its shape gate, and the due query's grammar and emitter arm, each with fixtures, across lifecycle-kit and delegation-kit.

**Cost while deferred:** each adopter's scheduler restates a class's scope in its own prompt, parses a judged sweep's prose for its verdict, and decides due-ness by hand; paid at every scheduled audit. About one iteration with a spec stage, inferred. Horizon `next` until a scope promotes it. Filed 2026-11-29 by prose-command-liveness-pass' close from the lead's inbox bullet. Owner lookup: `audit roster`, `due query`, `judged` in this file and the disposed-findings record, none (a lexical match on the 2026-10-04 `--foreign-run` patch record is another finding); owner lifecycle-kit/SPEC.md §The audit roster and delegation-kit/SPEC.md §The foreign-vendor run.

### command-liveness-quote-blocks

[cost: event/low] [surface: canon-kit]

`check-command-liveness` strips a line's blockquote markers before it reads the line for a block opening, so a quoted blank line, `>` alone, reads as an empty line in the block rather than a paragraph break, and a change of quote depth opens no block. A backtick left open in one quoted paragraph therefore pairs with one in the next, against canon-kit/SPEC.md §check-command-liveness's rule that a span never crosses a block. The marker strip also runs after four or more leading spaces, where the line is indented code. The guard against a verbs-command argv of empty elements only has no test in the gate's suite or its unit tests. This is the reader-shape class `command-liveness-reader-shapes` closed this iteration, met again.

**Deliverable:** debt: a block closed on a quoted blank line and on a quote-depth change, the strip bounded to three leading spaces, and a test for each beside one driving an all-empty argv.

**Cost while deferred:** a span in a quoted paragraph that follows one with an unbalanced backtick is joined wrongly, which can hide a dead command or red a live one. It needs an unbalanced backtick inside a blockquote, and a consumer must have armed the gate. Filed 2026-11-29 by foreign-run-workspace-pass' close from its second-vendor review, re-verified by reading `BlockSink::on_pflush`, `unquoted` and the gate's suite. Owner lookup: `blockquote`, `quote depth` in this file and the disposed-findings record, none. Owner canon-kit/SPEC.md §check-command-liveness.

### release-body-existing-compare

[observed-by: publish] [cost: event/low] [surface: installer]

The release job's branch for a Release that already exists, the byte-exact compare of its body against the record and the rewrite on a difference (installer/SPEC.md §The release body), has never run live: each release so far took the create branch, since no Release existed for its tag. It was simulated locally only, the compare exiting 0 on an equal body and 1 on one differing by a trailing line feed.

**Deliverable:** the observe half: read that branch's log on the next natural re-run of a tag's release job and dispose what it shows. Never force it by re-running a published release's job, which re-uploads its assets.

**Cost while deferred:** a defect in that branch surfaces only on a re-run, as a failed job or a stale body left in place. One log read when the run exists. Filed 2026-11-29 by workspace-release-edges-pass' close as a gap bullet, promoted at the next scope. Owner lookup: `release-body`, `compare`, `existing Release` in this file and the disposed-findings record, none; owner installer/SPEC.md §The release body.

### disposition-basis-class

[cost: event/low] [surface: lifecycle-kit]

The v0.54.0 release-disposition line gives its basis as "explicit operator direction via the lead", but the basis was a lead decision relaying scope's push grant, and no operator direction was given: the relay inflating a lead's call into the operator's that lifecycle-kit/SPEC.md §The steering vocabulary names. The line left the file at the next boundary's truncation, and the release-disposition step rewrites a line in place only while the file holds it, so no spec states how a past line is corrected.

**Deliverable:** design-pending, a feature: the correction form for a disposition line past its boundary, applied to v0.54.0's, and a gate holding an operator-direction basis to its dated `operator direction, <date>` form. Honest limit: no gate tells a decision spelled as a dated direction from a real one.

**Cost while deferred:** one release's authority is misrecorded, and the next relay can repeat it unread. Reshaped by [ruling-claim-outside-ledger](#ruling-claim-outside-ledger), which gates the ruling class's claims: one gate can hold both classes. Filed 2026-11-29 by the lead after orphan-reader-fixes-pass' close as a gap bullet, promoted at the next scope. Owner lookup: `basis`, `operator direction via` in this file and the disposed-findings record, none; owner lifecycle-kit/SPEC.md §templates/stages/, the release-disposition step.

### procedure-install-headings

[cost: event/low] [surface: canon-kit]

`check-procedure-declaration` binds here with `CANON_KIT_PROCEDURE_HEADINGS` empty, so arm B is off and no `## Install` step list is held to a declaration. Ten kit READMEs carry one of three to seven steps (canon, context, delegation, doctrine, drift, evidence, guard, lifecycle, queue, site-kit), and a heading member naming Install would red each one.

**Deliverable:** bind the heading set to Install, and give each of the ten sections a `Procedure:` command or a list within `CANON_KIT_PROCEDURE_STEPS_MAX`.

**Cost while deferred:** an undeclared install list goes uncounted by the gate, and a reader follows its steps by hand. About one edit-sweep session over ten READMEs. Filed 2026-11-30 by shard-procedure-pass' close from its build's gap bullet, re-verified by counting each README's Install steps (the bullet named nine; drift-kit's four make ten). Owner lookup: `PROCEDURE_HEADINGS`, `Install section` in this file and the disposed-findings record, none; owner canon-kit/SPEC.md §check-procedure-declaration.

### docs-cmd-quoted-separator

[cost: event/low] [surface: canon-kit]

The segment split `check-docs-cmd` (A), `check-action-run-path` and `check-procedure-declaration` arm D share is not quote-aware: it cuts a line at every `;`, `|` or `&` with no quote state, so `bash "bin/a;b.sh"` reads as two segments and arm D reds the fragment as an untracked path.

**Deliverable:** route the split through the crate's shell scanner, judged for each of the three gates, with a fixture case per gate holding a quoted separator.

**Cost while deferred:** a false positive on a quoted separator; the filing build found no declaration or fence in this tree holding one. About half a build session. Filed 2026-11-30 by stacked-head-pass' close from its build's gap bullet, re-verified by reading the split's loop, which carries no quote state. Owner lookup: `split_commands`, `quote-aware` in this file and the disposed-findings record, none; owner canon-kit/SPEC.md §check-docs-cmd.

### close-surfaces-ignored-members

[cost: event/low] [surface: lifecycle-kit]

`check-close-surfaces` derives the capture-tier rows from gitignored workflow-directory files that exist, so a member the `.gitignore` declares and no run has written yet carries no row and owes no declaration. `.workflow/prior-art-hits.log` landed at shard-procedure-pass with no close-surface declaration and stayed green until its first write, which would have redded every commit; that close's workflow-surface-extension audit caught it, and the declaration landed in guard-kit/SPEC.md §The prior-art advisory.

**Deliverable:** design-pending, a spec change: also derive a row from each literal `.gitignore` line under the workflow directory (lifecycle-kit/SPEC.md §The close-surfaces emit arm), so a declared-but-unwritten member without a declaration reds at the commit adding it, with a sandbox case.

**Cost while deferred:** a new capture member is caught by a close audit or by the commit after its first write, never at the commit that declares it. About one spec and one build batch. Filed 2026-11-30 by shard-procedure-pass' close as a gap bullet, promoted at the next scope. Owner lookup: `declared-but-unwritten`, `gitignore line` in this file and the disposed-findings record, none; owner lifecycle-kit/SPEC.md §check-close-surfaces.

### hotfix-ruler-literal-gate

[cost: event/low] [surface: lifecycle-kit]

No gate catches a fixed hotfix ruler reintroduced into kit text: an operator-ruled-hotfix literal, or a sentence giving the operator the hotfix ruling outright, in a kit SPEC, a template or doctrine-kit/DOCTRINE.md re-hard-codes the ruler the lead template's ruling-config slot binds. `CANON_KIT_PROSE_TELL_PHRASES` scans repo-wide prose and would red this repo's own bindings and history-bearing surfaces, and `check-amendment-retired-spelling` reads only amendment-declared spellings, inside a spec and build cycle.

**Deliverable:** design-pending, a feature: a born-native kit-text gate or a kit-path scope knob on `check-prose-tells`, weighed against canon-kit/SPEC.md §check-unmarked-claim's declared-class-not-phrase-ban design.

**Cost while deferred:** a reintroduced literal is seen only in review. About one build unit, the hotfix's estimate. Filed 2026-11-30 by the hotfix-ruler hotfix after shard-procedure-pass' close as a gap bullet, promoted at the next scope. Owner lookup: `hotfix ruler`, `operator-ruled hotfix` in this file and the disposed-findings record, none; owner lifecycle-kit/SPEC.md §templates/lead.md.

### evidence-schema-strictness

[cost: event/low] [surface: evidence-kit]

Three holds the stacked-head-pass close's second-vendor review found, each re-verified by reading. The shard merge's integral read (`integral` in `native/src/emit/merge_test_shards.rs`) converts a JSON number to `f64` before judging its fraction, so `1.00000000000000001` reads as 1 where evidence-kit/SPEC.md §The test shards refuses a fraction. `docs/contracts/test-shard-plan/v1/schema.json` requires `inputs.stage` while its contract pattern admits `1.0.x`, so a 1.0.0 plan the merge still reads fails the published schema. The test-stack-plan and test-stack-verdict schemas admit a derived base with `from` proven at depth 2, or derived at depth 1, which the reader refuses and §The test stack's base row rules out.

**Deliverable:** debt: the integral judged on the number's own text, a `required` conditional on the contract minor, and an `if`/`then` on `from`, each with a case, the schema edits weighed against each contract's versioning rule.

**Cost while deferred:** a malformed count or base passes where the SPEC refuses it, and a valid old plan fails the published schema. About half a build session. Filed 2026-11-30 by stacked-head-pass' close as three gap bullets, promoted at the next scope. Owner lookup: `integral`, `inputs.stage`, `derived base` in this file and the disposed-findings record, none; owner evidence-kit/SPEC.md §The test shards and §The test stack.

### stage-economics-task-key-join

[cost: event/low] [surface: drift-kit]

An adopter engine wants spend per task and per model with no lifecycle stage stamps. drift-kit/SPEC.md §The stage-economics meter maps each session to the `(iteration, stage)` of its last stamp, so a session no stamp names yields no row.

**Deliverable:** design-pending, a feature: a join keyed by a caller-given task key or transcript list beside the stamp join, its rows kept apart from the stamp-keyed trend log, with a fixture case.

**Cost while deferred:** a consumer without stage stamps prices nothing through the meter and builds its own join. About one spec and one build batch. Filed 2026-11-30 by foreign-run-reap-pass' close from a lead-filed adopter ask, re-verified by reading the join's attribution rule. Owner lookup: `task key`, `transcript list` in this file and the disposed-findings record, none; owner drift-kit/SPEC.md §The stage-economics meter.

### commit-msg-range-scan

[cost: event/low] [surface: gate-sdk]

`check-commit-msg` reads one prospective message, and gate-sdk/SPEC.md §check-commit-msg defers the history-scan backstop to the hosted-attestation rung. An adopter engine would point its privacy patterns at the gate's pattern-file knob and reuse a `--range <base>..<head>` mode over commit messages and added lines rather than build its own.

**Deliverable:** design-pending, a feature: a range mode on the gate, its output and exit contract unchanged, with a fixture case, and the deferral sentence in §check-commit-msg revised to name what the local mode covers.

**Cost while deferred:** a leak in a pushed message is found by no local tool, and an adopter wanting the scan builds a second one. About half a build session. Filed 2026-11-30 by foreign-run-reap-pass' close from a lead-filed adopter ask, re-verified by reading §check-commit-msg's no-argument clause. Owner lookup: `history mode`, `commit-msg --range` in this file and the disposed-findings record, none; owner gate-sdk/SPEC.md §check-commit-msg.

### peer-request-wire-negotiation

[cost: event/low] [surface: lifecycle-kit]

An adopter engine's request, reply and inbox verbs carry the same protocol as lifecycle-kit/SPEC.md §The peer request channel (need, repro, wanted, evidence; filed, refused, landed), which already publishes `# peer-request v1`. The two cannot file to each other until one format serves both.

**Deliverable:** design-pending, negotiated with the adopter before any build: offer `peer-request v1` as the shared format, and spec whatever the adopter needs beyond it as a versioned revision.

**Cost while deferred:** each side's requests reach the other by hand. Two owners, so the first step is the adopter's answer, not a session. Filed 2026-11-30 by foreign-run-reap-pass' close from a lead-filed adopter ask, re-verified by reading the channel's request grammar. Owner lookup: `wire format`, `peer-request v` in this file and the disposed-findings record, none; owner lifecycle-kit/SPEC.md §The peer request channel.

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

