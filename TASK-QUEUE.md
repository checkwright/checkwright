# TASK-QUEUE.md — Checkwright work queue

## Iteration: faults-before-release

  **Set record**

  **The set (lead decision, 2027-01-01):** five debt entries in four units, and no feature. `boundary-wipe-bounds` leads. The hooks unit is `installed-hooks-stop-silently` with `chained-hook-without-shebang`. `line-endings-tolerated` and `install-under-ignore-rules` were filed at this scope. Every fault in the set was reproduced again at scope. The iteration adds no gate, setting, command or document.

  **Build order (lead decision, 2027-01-01):** two lanes, side by side. They share no code file. Both edit gate-sdk/SPEC.md, in different sections, so the second to land rebases.

  - **Lane A:** `boundary-wipe-bounds`, then `line-endings-tolerated`, since both edit native/src/emit/enter_stage.rs.
  - **Lane B:** `installed-hooks-stop-silently` with `chained-hook-without-shebang`, then `install-under-ignore-rules`, since both edit native/src/installer/uninstall.rs and installer/SPEC.md.

  **Cut line (2027-01-01, scope):** the byte-order mark drops first, then the `--queue` rewrite, each back to [line-and-slash-inputs](#line-and-slash-inputs). The two sweeps, the hooks unit and the ignored path stay.

  **The next set (lead decision, 2027-01-01):** the second fault round follows this iteration at once, before the release: [guard-git-option-reading](#guard-git-option-reading), [line-and-slash-inputs](#line-and-slash-inputs) and [installer-rerun-faults](#installer-rerun-faults).

  **Release hold (lead decision, 2027-01-01):** no tag in this iteration. The release waits for both fault rounds and for the adopter's trial counts, which the lead reads on 2027-01-02.

  **Still due (2027-01-01, scope):** the second-vendor review, since its vendor's tool does not resolve on this host.

---

## New Features

## Technical Debt

### boundary-wipe-bounds

Two scratch sweeps trust `GATE_SDK_TMP_DIR` for what they may delete. Each case was reproduced on 2027-01-01, in throwaway repositories:

- **The scope entry's wipe.** With the knob naming the work tree's root, or a directory above it, the entry deletes the whole tree, `.git` included, and exits 0.
- **The session-start sweep.** With the same value it deletes every file older than the horizon, `.git` included, with no command given.
- **In-flight scratch.** The same sweep, at the default settings, deletes a file made seconds ago that carries an old modified time, as an unpacked archive does.
- **A live job's record.** It deletes a `*.run` record past the horizon whose process still runs. The shell guard then lets a git commit through under that job.

**Deliverable:** debt:

- One predicate in the crate, asked by both sweeps, on physically resolved paths. It refuses a directory that is or holds the working directory or the work tree's root, holds a `.git`, or holds the queue or the state file. `names_tree_root` (native/src/runner.rs) already answers the first part for the run scratch.
- The scope entry refuses before anything is deleted or stamped, and names the knob. lifecycle-kit/SPEC.md §bin/enter-stage.sh says its wipe notes never refuse; that stays true of the notes, and the section gains this one refusal.
- The session start prints one line and skips the sweep.
- An entry's age is taken from the later of its modified time and the time it arrived: the change time on unix, the created time on Windows.
- A record whose process is alive is never swept.
- One test per case. The existing cases of `boundary-scratch-wipe.test.sh`, which runs outside any repository, stay green unchanged.

**Honest limit to state:** a shared directory outside the work tree is still swept, since gate-sdk/SPEC.md documents a scratch directory outside the checkout as a working setup.

**Push need (2027-01-01, inside the budget):** one mid-iteration push, since only the Windows leg runs the created-time branch. It goes up once both lanes have landed, so it serves the whole set.

**Cost while deferred:** one knob value loses a project and its history, with no warning. A third of a build session, inferred. Filed 2027-01-01 at docs-problem-pass' close, widened the same day at scope. Owner lookup: `wipe`, `GATE_SDK_TMP_DIR` in this file and the disposed-findings record, none on this; owners lifecycle-kit/SPEC.md §bin/enter-stage.sh and context-kit/SPEC.md §The session-context hook.

### line-endings-tolerated

A file checked out with CRLF line ends, as git for Windows does by default, stops three readers, and one writer changes it. A byte-order mark stops two. Each was reproduced on Linux with a converted file; that the Windows default produces it is inferred.

- A CRLF registry fails every gate as unresolved, and so blocks every commit.
- `--enter-stage --rename` refuses a CRLF state file with a remedy that does not apply, and a plain entry appends an LF stamp to it.
- A `--queue` verb rewrites a CRLF queue file as LF, so every line changes.
- A knob file or a registry that opens with a byte-order mark is refused at its first line.

**Deliverable:** debt: a reader takes CRLF and a leading byte-order mark as if absent, and a writer gives a file back with the line ends it had.

- The registry's fix belongs in `member_lines` (native/src/registry.rs). `file_lines` (native/src/fresh.rs) is the diff renderer's line model, with about 98 uses, and stays as it is.
- The lifecycle part is every line writer in native/src/emit/enter_stage.rs: the rename, the stamp, the header reset and the valve line. The queue part is native/src/emit/queue_verbs.rs.
- One test per case above, each red first.

Writing `.gitattributes` rows at `init` was weighed and dropped: it adds a file to the project and does not help a clone made earlier.

**Cost while deferred:** on a stock Windows checkout every gate fails and every commit is blocked, with a remedy that names a blank nobody can see. A third of a build session, inferred. Filed 2027-01-01 at scope. Owner lookup: `CRLF`, `autocrlf`, `byte-order` in this file and the disposed-findings record, one bullet of [line-and-slash-inputs](#line-and-slash-inputs), moved here; owners gate-sdk/SPEC.md §Layout and configuration, lifecycle-kit/SPEC.md §bin/enter-stage.sh and queue-kit/SPEC.md.

### installed-hooks-stop-silently

Installed hooks can stop running and nothing says so. Each case was reproduced on 2027-01-01 over a real install, and in the first, third and fourth the install's `doctor` ends `DOCTOR: clean`:

- **Moved.** `--install-hooks` writes `core.hooksPath` as an absolute path, so a clone that is moved commits with no gate.
- **Copied.** A copied clone runs the first clone's hooks, and its own `--install-hooks` is refused with remedies that do not fit.
- **Uninstalled elsewhere.** An uninstall on one branch or worktree removes the clone-wide hooks that other installed branches still use.
- **Reset by another tool.** A hook manager's own install step points `core.hooksPath` at its directory, and the gates stop.

**Deliverable:** debt: each case works, or `doctor` names it with a remedy that fits:

- The path stays absolute. A relative one was run: a linked worktree then commits with no gate, as gate-sdk/SPEC.md §install-hooks says.
- `doctor` names a clone whose hooks are placed while git starts other ones or none, with the one command that repairs it, and its last line is then no plain `DOCTOR: clean`. The finding takes the class of an artifact finding, so the exit status does not move.
- It is no finding where the hooks were never placed, where `core.hooksPath` is unset (the printed off switch), or where the other directory starts ours.
- In a moved clone a bare `--install-hooks` already repairs the path. In a copied one it does the same: a path naming another clone's hooks directory of ours is re-pointed, not refused.
- An uninstall keeps the hooks while another worktree or local branch of the clone holds an install, and says which one and how to remove them. Kept hooks are harmless in a tree with no registry: a commit there prints one line and passes, run.
- One test per case.

In native/src/emit/install_hooks.rs, native/src/installer/uninstall.rs and native/src/installer/doctor.rs.

**Honest limit to state:** only `doctor` reports it, so a user who never runs `doctor` still learns nothing.

**Cost while deferred:** a project believes its commits are checked and they are not. Half a build session, inferred. Filed 2027-01-01 at docs-problem-pass' close, the last case added the same day at scope. Owner lookup: `hooksPath`, `install-hooks` in this file and the disposed-findings record: the 2026-10-25 record rules that the path compares resolve physically, another question; owners gate-sdk/SPEC.md §install-hooks, installer/SPEC.md §doctor and §uninstall.

### chained-hook-without-shebang

A project's earlier hook with no shebang line blocks every commit once `--install-hooks` chains it. Git runs such a file through `sh`. The hook launcher starts it directly and fails with "Exec format error", reproduced.

**Deliverable:** debt: run the chained hook through `sh` where the host answers that it is no executable format, as git does, with a test that chains one. In native/src/emit/hook_launcher.rs, and the sentence of gate-sdk/SPEC.md §install-hooks that says the prior hook starts directly, as git does.

**Cost while deferred:** a project with such a hook cannot commit after the install, until someone reads the error and adds the line. A tenth of a build session, inferred. Filed 2027-01-01 at docs-problem-pass' close. Owner lookup: `shebang`, `hook_launcher` in this file and the disposed-findings record, none on this; owner gate-sdk/SPEC.md §git-hook.

### install-under-ignore-rules

An install fails or loses a file where the project already has something at a vendored path. Each case was reproduced on 2027-01-01 with a packed payload:

- **Ignored path.** Where `.gitignore` matches a vendored path, and `bin/` is enough, `init` and `update` write every file and then exit 3 at `git add`. Hundreds of files stay half staged, and no re-run gets out.
- **The project's own file.** A file the project keeps at a vendored path is overwritten and never named. It happens to an ignored file, and under `--no-commit` to any untracked one. Git holds no copy of either.

**Deliverable:** debt, two rules:

- `init` and `update` stage their own roster whatever the ignore rules say, at each of the four `git add` calls in native/src/installer/init.rs, and say once that an ignored path was added. The same call in native/src/installer/uninstall.rs takes the same form.
- An untracked file at a vendored path, with other bytes and no row in the lock, is refused before the first write. The refusal names it, and `--force` overwrites it as it does any file `init` protects.
- Tests: with `bin/` ignored, `init` and `update` each exit 0 with one commit and every path in the lock tracked. The refused case leaves the tree as it was.

**Cost while deferred:** a project with a stock ignore file for .NET, Go or Java fails on its first command, or loses a file it kept out of git. A third of a build session, inferred. Filed 2027-01-01 at scope. Owner lookup: `gitignore`, `check-ignore` in this file and the disposed-findings record, none on this; owner installer/SPEC.md §init.

## Deferred

### spare-budget-advice

[cost: event/low] [surface: delegation-kit]

A direct entry (operator direction, 2027-01-01): say by itself when usage budget is about to expire unused, so heavy work starts without the operator pointing at it. The budget verdict already reads the percent used and the seconds to the reset, and already reaches every session start and dispatch; it warns only of a pause.

**Deliverable:** feature, one unit: the verdict line gains one advisory phrase, the share unused and the hours left, when low use meets a near reset. The thresholds are a knob with off among its values, and the phrase never changes a verdict or an exit. The lead template then opens heavy work, an expert critique, a refactor or a docs rewrite, without asking, and says so. No new hook and no new arm.

**Honest limit to state:** the reading covers only the account logged in, so spare budget on another account goes unseen.

**Cost while deferred:** a week's unused budget expires unless someone notices, as on 2027-01-01, when 2% was used with twenty hours left. Filed 2027-01-01. Owner lookup: `headroom`, `unused`, `expir` in this file, only [headroom-check-ordering-unruled](#headroom-check-ordering-unruled), which asks when to read headroom; owner delegation-kit/SPEC.md §usage-verdict.

### domain-term-qualify

[cost: event/low] [surface: docs] [not-icebox-eligible: 2026-12-21 debt the domain model page owes, drained as per-kit build batches, so age is no signal]

Existing prose uses scope, stage, track, lane, grant and queue bare where the domain model page, docs/domain-model.md, has them qualified. The scope survey of 2026-12-13 (survey record) counted, over 781 tracked markdown files, bare stage 4125, queue 2733, scope 1149, grant 601, lane 129 and track 37 hits, most of them compounds or mechanism names that stay.

**Deliverable:** debt: qualify each bare use carrying the delivery-tool sense, "scope stage", "iteration stage", "roadmap track", "test lane", "operator grant", "queue file", across SPECs, templates and docs pages, batched per kit; identifiers, skill names, stamp grammar and knobs stay. The `.claude/` directory is already qualified and out of this sweep. A judged sweep: which sense a hit carries is not decidable from its text, so no gate holds it.

**Cost while deferred:** a reader arriving from a delivery tool's vocabulary meets the bare words in the other sense. Several build sessions of judged reading, inferred from the counts. Filed 2026-12-13 at scope, split off the domain model page's unit when its sweep measured wide. Owner lookup: `qualif`, `scope stage` in this file, none; owner docs/domain-model.md.

**Detached from its landed slice (2026-12-14, lead triage ruling, option a):** this body no longer cites that slice, so the roadmap-lag arm reads no row for it, and its per-kit batches land as build batches of this one entry, never as queue splits; it stays untagged debt.

**Batches:** site-kit swept 2026-12-21 at designation-homes-pass, no edit owed: none of its 21 hits carries the delivery sense. Track is git's, scope is CSS's, a token's or plain English, and the render fixture's queue header is a compound. Next by raw count that day was context-kit, at 113, taken as a second batch the same iteration (lead decision, 2026-12-21): site-kit owed no edit. context-kit swept the same day: the bare iteration-stage uses its SPEC and close-brevity template carried are qualified, the first in each list item or paragraph, a later one there reading back to it. Its grants are permission entries, its tracks git's or a verb, and its compounds stay: close-stage, stage cursor, stage session, queue index.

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

### external-state-owner-mode

[cost: event/low] [surface: lifecycle-kit] [not-icebox-eligible: 2026-11-25 carries the operator direction, 2026-11-25, keeping the entry deferred, held only in this entry]

A declared mode where an outside tool renders the queue file and the iteration header: the gates check consistency and a provenance stamp (generator, version, content hash) instead of hand transitions, a corrective message names the owner's command from config, and stage transitions get verbs with JSON results.

**Conflict, standing:** the lead decision of 2026-11-14 (operator-delegated) serves an adopter running its own work engine the checks and the session hooks only, with no lifecycle or queue read adapter, on the refusal's ground that a stamp is worth its being committed and naming HEAD. Operator direction, 2026-11-15, lead-relayed, not a ruling: that decision stands. **Kept deferred, operator direction, 2026-11-25, lead-relayed, not a ruling,** reversing a same-day reopen: the orchestrator adopter, asked, needs none of it, keeping its own lifecycle and queue gates over its own state and calling checkwright only as a verdict-returning step. **Reopens** when an adopter names a lifecycle or queue gate it wants read over its own engine's state.

**Deliverable:** design-pending, a feature, on reopening.

**Cost while deferred:** an outside state owner keeps the queue and stamps in step by hand. Surfaced 2026-11-15 by a design review the operator relayed at this scope. Owner lookup: `state owner`, `rendered by` in this file, none; owner lifecycle-kit/SPEC.md §The state machine.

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

### unowned-project-directory

[cost: event/low] [surface: canon-kit]

A designated project directory with no repository of its own, inside an enclosing repository, takes that repository as the queue's holder. Its unrelated amendments are then judged and can red the project's checks, and a directory there that cannot be opened refuses at exit 3. `check-amendment-queue` and `check-amendment-update-target` read them already; `check-amendment-retired-spelling`, `check-spec-embedded-source` and assertions C, D and E of `check-stage-entry` do since bounded-wait-pass.

**Deliverable:** design-pending: rule whether they are read at all. One option holds the found repository to one that tracks the queue or some file of the project. It changes two gates for a layout they judged before, and a new, untracked queue loses its repository.

**Cost while deferred:** such a project meets findings it cannot own. The way out is `git init` in its directory with its files committed there, which the release declarations state. A quarter of a build session with the ruling, inferred. Filed 2026-12-25 by bounded-wait-pass' close from its inbox bullet. Owner lookup: `enclosing`, `git init` in this file and the disposed-findings record, none; owner gate-sdk/SPEC.md §Layout and configuration.

### interrupt-grace-knob

[cost: event/low] [surface: gate-sdk]

`CAUGHT_GRACE` (native/src/proc.rs) fixes at two seconds the time a consumer command has between an interrupted arm's signal and the kill. gate-sdk/SPEC.md §The program roster states the value with no reason and no knob. A command that needs longer to clean up is killed part way. The foreign run's like delay is a knob, `DELEGATION_KIT_FOREIGN_KILL_GRACE`.

**Deliverable:** feature, since it adds a name (corrected at the scope of 2027-01-01): a knob of gate-sdk, `GATE_SDK_INTERRUPT_GRACE`, default 2, read where the constant is, with `0` for a kill at once. `EVIDENCE_KIT_MUTATION_CMD` keeps its kill at once. Rule in the same unit the stop's own grace, `STALL_GRACE` (native/src/runner.rs): 30 seconds, since v0.115.0 the bound on any signalled battery, and 35 on a validate suite run alone, with no knob for either.

**Kept deferred (lead decision, 2027-01-01):** no adopter has reported the need, and a knob nobody asked for is cost. A report reopens it.

**Cost while deferred:** an adopter's slow cleanup is cut short, with no way to lengthen it. None has reported it. A tenth of a build session, inferred. Filed 2026-12-26 at bounded-wait-pass' close from the baked-calibration audit (doctrine-kit/DOCTRINE.md, *Policy-as-choice*). Owner lookup: `CAUGHT_GRACE`, `interrupt` in this file and the disposed-findings record, none; owner gate-sdk/SPEC.md §The program roster.

### pooled-run-evidence

[cost: event/low] [surface: evidence-kit]

A validate run prints no wall time per suite, so what a side-by-side run saved, and which suite ran beside which, is worked out by hand from the times of its log files. This repo's roster also puts `native_crate` last, so on a clean run at two jobs it ran beside another suite for seconds and then alone. Its timing-dependent tests are not yet shown to hold under that load, and a green pooled run is no evidence of it either way.

**Deliverable:** feature, design-pending: each suite's verdict line, or a line of its own, gives the suite's wall time and, in a pooled run, when it started. With that, the roster here (scripts/evidence-config.knobs) is ordered so `native_crate` shares its run with a long suite, and one validate is read for it.

**Cost while deferred:** a change to the pool is judged on a run's total alone. A fifth of a build session, inferred. Filed 2026-12-26 at guard-spelling-pass' close from two inbox bullets. Owner lookup: `wall time`, `native_crate` in this file and the disposed-findings record: the iceboxed [validate-suite-wall-clock-unowned](#validate-suite-wall-clock-unowned) asks that a suite's total have an owner, and the 2026-11-15 record is a path remap; owner evidence-kit/SPEC.md §bin/run-validate.sh.

### binary-note-standing-run

[cost: event/low] [surface: gate-sdk]

No standing run holds the two callers of the line that says a binary is not the lock's release. gate-sdk/gate-tests/binary-behind-lock.test.sh wants the line only where the binary carries an exact release stamp, which neither this tree's build nor CI's has. The installer smoke asserts its absence alone. So with `print_binary_note()` taken out of the battery or the pre-commit hook every suite stays green, read from the test and not mutated.

**Deliverable:** debt: one standing run of that test against a binary with an exact stamp, in the job that packs a release, or a stamp the test may set.

**Cost while deferred:** a regression ships unseen, and only a clone behind its lock would show it. A third of a build session, inferred. Filed 2026-12-28 at macos-binary-pass' close from its inbox bullet, not fixed at the drain: a stamp a test may set is a new input to every reader of the version. Owner lookup: `stamp`, `binary_note` in this file and the disposed-findings record, none on this; owner gate-sdk/SPEC.md §run-gates.

### build-tries-standing-test

[cost: event/low] [surface: .github]

No standing test runs the later build tries: the `needs` and `if` chain in .github/workflows/publish.yml, the `legs` job's reading of the `unserved legs:` line and its `TRIES` bound in publish-build.yml, and scripts/ci-shipped-roster.sh. The arm's unit tests hold the report alone. v0.113.0's publish run showed the part with nothing to try again: all seven legs were served on the first try, both later `legs` jobs read `[]`, their builds were skipped, and `pack`, `release` and `npm` followed. v0.114.0's run missed one macOS leg on the first try and built it on the second, so a leg tried again has run once. No release has shown the third try or a refused report.

**Deliverable:** debt: a kept run of the `legs` job's body and of the script over recorded listings, a missed leg, a refused report and a report without the line among them, with `gh` stubbed.

**Cost while deferred:** a fault shows first at a tag whose macOS or Windows leg no runner took: a try that never starts, so the platform is absent as before the tries, or a `legs` job that fails and holds `pack` to what it has. Half a build session, inferred. Filed 2026-12-28 at macos-binary-pass' close from its inbox bullet, not fixed at the drain: a stub of the job's body is a new test surface. Owner lookup: `ci-shipped-roster`, `publish-build` and `unserved` in this file and the disposed-findings record, none on this; owner gate-sdk/SPEC.md §The shipped roster.

### independent-batch-review

[cost: event/low] [surface: lifecycle-kit]

No template asks for an independent reading of a batch before it lands. The lead of guard-ahead-pass dispatched six, three on the retiring-file hold and three on the guard's reader, and each found a fault that every suite had passed. Several were regressions of the previous fix. The iteration before it had three such finds.

**Deliverable:** feature, design-pending: rule whether the lead template has a fresh, isolated reader take a batch that adds a refusing check or moves a guard verdict, before its landing. It gets the code and the contract, never the author's conclusion, and each correction is read again. A consumer selects it, off among the choices, and it names its measure: faults found per reading.

**Cost while deferred:** the practice rests on one lead's habit, and a lead without it ships the regression. Half a build session with the ruling, inferred. Filed 2026-12-29 at guard-ahead-pass' close from its own review step. Owner lookup: `independent`, `review` in this file and the disposed-findings record: the iceboxed [spec-split-promotion-review](#spec-split-promotion-review) and [enforcement-first-behavioral-regressions](#enforcement-first-behavioral-regressions) ask other questions; owner lifecycle-kit/templates/lead.md.

### turn-end-sibling-landing

[cost: event/low] [surface: delegation-kit]

The turn-end hook holds a finished worktree batch for as long as a sibling batch lands in the main checkout. A build batch in its own worktree was refused its handback twice and delivered 20 minutes later, once the sibling's landing runs had ended. Both records were spelled as taught, with a `tree=` line naming the main checkout. The release frees a session from such a record only where it was written before that session started.

**Deliverable:** design-pending: rule whether a session that has launched nothing in the main checkout is released from a run there. One way is an optional record field naming the launching agent, which delegation-kit/SPEC.md argues against today. The other reads the session's own transcript for the launch.

**Cost while deferred:** about 20 minutes of a held report per overlap, met by every pair of batches run side by side, inferred. A third of a build session with the ruling, inferred. Filed 2026-12-29 at guard-ahead-pass' close from its inbox bullet, not fixed at the drain: it wants a ruling against a stated argument. Owner lookup: `turn-end`, `sibling` in this file and the disposed-findings record. The 2026-12-24 record discarded a like finding on the ground that the rule is not narrowed to a record's writer. That ground stands, but the release has since been built, and a sibling's landing is the case it leaves; owner delegation-kit/SPEC.md §The turn-end liveness hook.

### scratch-run-use-measured

[cost: event/low] [surface: guard-kit]

`--scratch-run` let a multi-line script run where the shell guard refused its spellings. The guard no longer refuses a spelling, so that use is gone. Two grounds stay in guard-kit/SPEC.md §scratch-run: the front-end grant runs the script without a prompt, and the printed body leaves a record.

**Deliverable:** design-pending: count its runs over the sessions that follow the new guard, beside the plain `bash <script>` calls that prompted. Then rule whether it stays or retires with its case file, its knob and its SPEC section.

**Cost while deferred:** one arm, one knob and a long SPEC section are carried on a ground nobody has measured. A quarter of a build session, inferred. Filed 2026-12-31 at guard-simplification-pass' close from its inbox bullet, not fixed at the drain: sessions still ran it after the new guard landed, so retiring it wants the count first. Owner lookup: `scratch-run` in this file and the disposed-findings record, none; owner guard-kit/SPEC.md §scratch-run.

### link-delete-refused

[cost: event/low] [surface: guard-kit]

`delete_root` refuses `rm -rf <link>` where the link leads straight to a linked work tree or another checkout holding unsaved work, though `rm` removes the link alone. The rule asks git about the path, and git answers for the target.

**Deliverable:** debt: first run a recursive delete of a junction on Windows, in Git Bash and in PowerShell. Where one empties the target, the refusal is right on that host and stays. Then pass a path that is itself a link and that the command does not follow.

**Cost while deferred:** one wasted turn, whose exit is `rm <link>`; the refusal's text says that work would be lost. A quarter of a build session, inferred. Filed 2026-12-31 at guard-everywhere-pass' close from its inbox bullet, not fixed at the drain: it moves a verdict from refuse to pass and waits on the Windows run. The refusal was reproduced. Owner lookup: `junction`, `link` with `delete_root` in this file and the disposed-findings record, none; owner guard-kit/SPEC.md §The generic ruleset.

### windows-download-path-misses

[cost: event/low] [surface: guard-kit]

The untrusted-read rule misses two forms on Windows and says nothing. A prefix hit on a share is folded to a local path, `//srv/x/a` to `/srv/x/a`, so the stat of the hit asks the local drive, finds nothing and drops it. A `GUARD_KIT_UNTRUSTED_ROOTS` entry written `/c/…` matches no call, since a call's word is read on its drive and a root as written.

**Deliverable:** debt: run both on Windows first. Then keep a share through the fold, and judge a hit there without opening the share. Fold a root as a word is folded, or have the config validator refuse one that names no drive.

**Cost while deferred:** a project that arms the rule on Windows can have a bundle read on a share, or under a root it believes is guarded. The rule is off by default, and its section says a root is written natively. A quarter of a build session, inferred. Filed 2027-01-01 at unread-forms-pass' close from three inbox bullets, not fixed at the drain: both fixes move a verdict from pass to refuse. Read from source, not run on Windows. Owner lookup: `untrusted`, `download` in this file and the disposed-findings record, none; owner guard-kit/SPEC.md §Untrusted downloads.

### guard-git-option-reading

[cost: event/high] [surface: guard-kit]

**Leads the scope after faults-before-release, before the next release (lead decision, 2027-01-01),** with [line-and-slash-inputs](#line-and-slash-inputs) and [installer-rerun-faults](#installer-rerun-faults). The shell guard misreads git's options, so a listed act passes in a legal spelling. Each line was judged with `--guard-verdict`, except the last, which the finder reproduced:

- A long option by an unambiguous prefix, which git accepts, passes: `git push --mirr origin`, `git reset --har`, `git clean --forc -d`, `git switch --discard-c main`. `grant::meets` already matches prefixes.
- `git -c clean.requireForce=false clean -d` passes.
- `git clean -fdqe <pattern>` passes, a valued short option ending the group.
- A valued global option the guard does not know shifts the verb: `git --attr-source HEAD clean -fd` passes.
- With `GUARD_KIT_UNREAD_POSTURE` at `refuse`, `git -C "$X" checkout .` passes while `git -C "$X" restore .` is refused.
- Under a live job a literal `--work-tree=<dir>` is refused with "Spell the directory literally".

**Deliverable:** debt, one unit: one option reading in native/src/guard/ that matches prefixes and knows git's valued options, with a row per act that is red first.

**Cost while deferred:** the guard's promise fails on spellings an agent can write, and the last case costs a turn. Half a build session, inferred. Filed 2027-01-01 at docs-problem-pass' close from two inbox bullets. Owner lookup: `attr-source`, `prefix` with an option in this file and the disposed-findings record, none; owner guard-kit/SPEC.md §The generic ruleset.

### installer-rerun-faults

[cost: event/high] [surface: installer]

**Joins the scope after faults-before-release, before the next release (lead decision, 2027-01-01).** A second run of the installer fails or misleads. The finders reproduced each:

- `init` is refused after an `uninstall` that kept an edited knob file, because that file still names kit directories that are gone.
- `--without-gate <gate>` on a hand-edited registry exits 0, commits and records the choice, and the gate still runs.
- The served shell installer calls a good package unattested where `gh` holds a token and cannot verify.
- A second `init` at the same version, after the coupling graph was regenerated, makes a commit that changes one line of the lock.
- A lock that is not JSON, such as one holding merge-conflict markers, is reported as another release's, with the advice to upgrade. Run again at scope.

**Deliverable:** debt, each with a test that is red first: `init` succeeds over the kept knob file; `--without-gate` names the file and the line to delete; the shell installer names the failed verification as the cause; a run with nothing to change makes no commit; a lock that is not JSON is called that.

**Cost while deferred:** each sends a user to a remedy that cannot work, or reports a choice that did not take. Half a build session, inferred. Filed 2027-01-01 at scope. Owner lookup: `uninstall`, `without-gate`, `attestation`, `lock` in this file and the disposed-findings record, none on these; owner installer/SPEC.md §init.

### inert-and-disarmed-counts

[cost: event/low] [surface: gate-sdk]

Two reports count gates that assert nothing, under two words and with two figures. On one tree `--run` said `inert: 27` and `doctor` said `disarmed 19 of 40`. installer/SPEC.md §doctor explains the gap: `doctor` counts an unset knob and never an empty corpus. A reader of both outputs is told neither.

**Deliverable:** design-pending: one word for the state, and either one count or a line that says why the two differ. Held for the iteration after the next release, which changes what both figures count (lead decision, 2027-01-01).

**Cost while deferred:** a user cannot tell how many of the installed gates do anything. A quarter of a build session, inferred. Filed 2027-01-01 at scope. Owner lookup: `disarmed`, `inert` in this file and the disposed-findings record, none on this; owners gate-sdk/SPEC.md §Output contract and installer/SPEC.md §doctor.

### capture-arm-first-write

[cost: event/low] [surface: lifecycle-kit]

Two faults in how a capture arm writes, both read from source and not reproduced:

- On native Windows the date comes from a `date` program. Where a PowerShell session has none, `--emit file-gap` and `--emit file-survey` write a record with no date and exit 0. `--enter-stage` refuses on an empty date.
- Two sessions filing the first gap into an absent inbox can lose one bullet, since the header is written without an exclusive create.

**Deliverable:** debt: reproduce each first. Then refuse on an empty date, or read the date in the process, and create the inbox exclusively. In native/src/emit/file_gap.rs, native/src/emit/file_survey.rs and native/src/emit/kpi/mod.rs.

**Cost while deferred:** an undated record its own gate refuses, or one lost bullet, each rare. A tenth of a build session, inferred. Filed 2027-01-01 at scope. Owner lookup: `today_iso`, `create_new`, `file-gap` in this file and the disposed-findings record, none on these; owner lifecycle-kit/SPEC.md §The committed gap inbox.

### validate-lock-double-claim

[cost: event/low] [surface: evidence-kit]

Two `--run-validate` starts over one stale lock can both claim it. Each reads the dead holder, and the second removes the first one's fresh lock before it writes its own. Read from native/src/emit/run_validate.rs, not reproduced.

**Deliverable:** debt: reproduce it with two starts held at the read. Then take the stale record away by a rename to a private name, and check that it is still the dead holder's.

**Cost while deferred:** two validate runs share one tree and one evidence file, after a killed run and two starts at the same moment. A tenth of a build session, inferred. Filed 2027-01-01 at scope. Owner lookup: `stale lock`, `run-validate` in this file and the disposed-findings record: [run-validate-suite-bound](#run-validate-suite-bound) bounds a suite's time, another question; owner evidence-kit/SPEC.md §bin/run-validate.sh.

### walk-vanished-entry

[cost: event/low] [surface: gate-sdk]

A file removed while a gate walks the tree turns the gate red with "cannot stat", so an editor's swap file or another session's scratch can fail a commit for no reason. Read from native/src/walk.rs, not reproduced.

**Deliverable:** debt: reproduce it with an entry removed between the listing and the stat. Then treat a listed entry that is no longer there as absent, and keep every other stat failure an error.

**Cost while deferred:** a rare red that is gone on the next run. A tenth of a build session, inferred. Filed 2027-01-01 at scope. Owner lookup: `cannot stat`, `vanish` in this file and the disposed-findings record, none on this; owner gate-sdk/SPEC.md §The crate's crosser.

### suites-away-from-main-checkout

[cost: event/low] [surface: evidence-kit]

Two suites have no clean route away from the main checkout:

- `scripts/gate-tests` is never green in a linked worktree. `check-crate-arms` refuses there by design, and the harness prints that refusal as a malformed fixture and exits 3, so a build batch reads past the red or runs the suite again after landing. Met in a crate batch whose other 30 pairs were green.
- `native_crate` runs a local `cargo test` by its tracked command. A host that must send crate tests to another machine puts a forwarding `cargo` first through the gitignored knob overlay. It must keep that overlay for every later validate pass, or the command digest stops matching and the suite runs locally.

**Deliverable:** design-pending: run that gate's pair in a scratch repository of its own, or have the harness report the refusal as not run. Then give `native_crate` a run command a host selects, or one sentence in the validate binding. Done when validate states the route and a rerun reuses the evidence with no overlay rebuilt by hand.

**Cost while deferred:** each worktree batch meets a known red, and each validate on such a host sets the route up by hand. A third of a build session, inferred. Filed 2027-01-01 at docs-problem-pass' close from two inbox bullets. Owner lookup: `linked worktree`, `crate-arms`, `native_crate` in this file and the disposed-findings record: [pooled-run-evidence](#pooled-run-evidence) asks for a suite's wall time, another question; owners gate-sdk/SPEC.md §check-crate-arms and evidence-kit/SPEC.md §bin/run-validate.sh.

### line-and-slash-inputs

[cost: event/low] [surface: gate-sdk]

Small faults in how an arm reads its input or words its help, each reproduced:

- `--emit file-gap` and `--emit file-survey` accept a line break in a field and write a record their own gate refuses.
- A scan root with a trailing slash drops every root-relative prune, so a gate is red on `sub/` and not on `sub` (`dir_prune_matches`, native/src/walk.rs).
- `--enter-stage` on a state file with no final newline glues its stamp to the last line and says the cursor moved, though it did not.
- The help line of `check-stage-evidence` prints a literal `$stage` where the stage's name belongs.

**Deliverable:** debt: refuse the line break before writing, strip the slash where the root is read, end the last line before the stamp, and print the stage's name, each with a test.

**Cost while deferred:** a red to undo by hand, or a help line that names no command. A fifth of a build session, inferred. Filed 2027-01-01 at docs-problem-pass' close, the last two added at the next scope. The CRLF queue rewrite moved to [line-endings-tolerated](#line-endings-tolerated). Owner lookup: `CRLF`, `newline`, `trailing slash` in this file and the disposed-findings record, none; owners lifecycle-kit/SPEC.md §The committed gap inbox, gate-sdk/SPEC.md §check-reads-couples and queue-kit/SPEC.md.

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

### prose-uniqueness-claim-unchecked

no gate checks a prose uniqueness claim.

### kit-spec-layout-tree-hand-maintained

kit SPEC layout trees are hand-kept.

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

### valve-reader-code-span-sweep

Readers outside the shared valve reader still take an exemption token written in inline code on markdown, so a line that documents one of those valves exempts itself.

### windows-config-hook-double-run

On Windows one commit may run a config-defined git hook twice where the gate binary also starts a chained prior hook through git hook run, seen on Linux alone and never on a Windows host, so a report from one or a Windows host to reproduce it on reopens it with a start that runs the chained directory's hook alone.

### header-reset-arm

Close resets the gap inbox and the release declarations to their contract header by hand, so an arm that does it is worth building once a mistyped reset loses a bullet.

### suite-reuse-module-reach

A reach for --run-validate's suite reuse derived from the crate's module edges would spare suites after a leaf-module fix, about five minutes an iteration by estimate against one to two build sessions, and is unsound without name resolution, since an impl block may sit in any module.

### split-layout-subject-start

Under a second-repository designation the state file stamps the head of the repository holding it, so the subject-side readers of the iteration start (always-loaded growth, the validate run's mutation spawn, the drift report) find no start and take their no-start branch, the honest limit gate-sdk/SPEC.md §Layout and configuration states; the fix stamps both heads or records the subject head at entry, a change to the stamp grammar.

### catalog-refresh-full-form

The catalog refresh prints only the lines a release moves, so a release can file the Spec Kit form without its other required fields; reopened where a filed refresh is asked for again.

### reach-outside-member

A changed file under another workspace member, read by a test of a refined member, is not named by the reach document, so a stack merged under --scoped-refined can land it untested; an adopter who asks for it or meets it reopens it.

### baked-arm-bounds

Four fixed bounds move an answer and carry neither a knob nor a stated ground: three on --clear-verdict and the handover note in context-kit, and the 8 names check-path-dialect follows; a consumer refused past one reopens it.

## Done

