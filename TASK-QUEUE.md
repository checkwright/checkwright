# TASK-QUEUE.md — Checkwright work queue

## Iteration: ubiquitous-language-pass

  The lifecycle-kit gates read this header's iteration name and the stage cursor — the last stamp in `.workflow/WORKFLOW-STATE.txt` (lifecycle-kit/SPEC.md §The state machine); queue-kit formalizes the queue format itself and gates this file. One iteration per hardening or roadmap unit; [docs/kits.md](docs/kits.md) maps the kits.

  **Set record**

  **The unit set (2026-12-05, scope, lead decision, not a ruling):** 9 units in five ranks, the lead one held by the 2026-12-04 lead decision and the adopter's reply: (1) `ubiquitous-language-audit`, its help-coverage limb split out as `binary-help-coverage`; (2) `adopt-arm-per-target-clauses`, the board's one session-class row, joining on the shared gate-sdk surface; (3) `peer-ready-follow-up-pairing`, `peer-git-failure-exit-class` and `lifecycle-smoke-peer-spec`, correcting peer-channel code v0.69.0 ships; (4) `doctrine-ask-at-cost-fork`, `doctrine-backup-outside-tree` and `doctrine-digest-foreign-head`, one doctrine-kit batch; (5) `tree-terms-untracked-scan`, the lead unit's gate, where a recorded refusal is an acceptable outcome. Three debts are promoted here; spec authors and promotes the six features. Drain 9 against inflow 8.2.

  **The seam (2026-12-05, scope, lead decision):** the term-list grammar and its reader are gate-sdk mechanism; the kits' own term list is kit data, by the voice-not-content discriminator (gate-sdk/SPEC.md §The provenance seam); an adopter's lists, glossary and untracked paths are consumer config, off by default.

  **Build cuts (2026-12-05, lead decision):** ranks 1 and 3 must land. If build runs long, ranks 2, 4 and 5 may go back to Deferred at build's own judgment, the cut recorded on the entry, with no lead ruling owed.

  **Push need (2026-12-05, align, lead decision, inside the budget):** 2 against 2: the scope, spec and align commits ride a separate watched push before build's lexicon batch lands, since the range scan of the pushed commits reds on the retired spellings the lexicon amendment's own prose carries once its knob binds the kits' lexicon; the close push is the second.

  **Owed at close's drain:** `liveness-red-allow-reading`'s read, the `wait=` and `decision=` count per `verdict=red` line of the subagent-stop-liveness log, before `--done`. The entry stays deferred.

---

## New Features

### ubiquitous-language-audit

[spec: SPEC-lexicon.md]

An adopter asks for a ubiquitous-language audit of the gate runner: each SPEC term holding one meaning per bounded context, no synonyms for one concept, and every flag and knob named in its help. The words it shares with us where meanings may diverge: kit, gate, knob, overlay, lane. Its naming note joins here: "kit" names three things across its fleet, this repo's gate-bundle kits, its pinned job unit and its validation kits, so a qualified term or a glossary line in the public docs would disambiguate. The adopter will send the rows where its use of these terms differs, ours to rule on.

**Deliverable:** feature, design-pending: the term-list format and `check-tree-terms`' reading of it (below), the kits' own term list, and a ruling on each divergence row with its renames. The help-coverage limb split out as [binary-help-coverage](#binary-help-coverage) (lead decision, 2026-12-05). Rename-surface counts: the survey record's 2026-12-05 block.

**Trigger:** the adopter's divergence rows arriving. **Fired 2026-12-04 (lead-relayed);** the rows, ours to rule: (1) bare "lane" is overloaded, a test or comparison lane in gate-sdk/SPEC.md, delegation-kit/SPEC.md and guard-kit/SPEC.md against a queue lane in queue-kit/SPEC.md, asked as "test lane" for the test sense; (2) queue-kit's "tracks" and lifecycle-kit's hotfix "standing lane" read as one concept, asked as one word across both kits. Nothing is owed on "kit", which the adopter renames on its side, nor on "stage", "verdict" and "scope", which it qualifies; "knob" and "gate" agree. Its retired-terms ask landed as `tree-terms-vocabulary-knob` at adopter-install-repair-pass (`GATE_SDK_TREE_TERMS_PATTERN_FILES`, gate-sdk/SPEC.md §check-tree-terms). Kept deferred on the budget (lead decision); the lead weighs it for the next set.

**The adopter's term-list proposal joins here (filed 2026-12-04, drained at adopter-install-repair-pass' close):** each tool publishes a machine-readable term list (term, one meaning, context, retired old names), derived from or freshness-gated against its owner, in a shared format this repo owns; the adopter keeps its list as convertible data and waits for that format. The lead advised against a TOML shape, every kit-owned consumer config being a `.knobs` or `.list` file. `check-tree-terms` would read the lists an adopter declares: (a) refuse a term two declared lists define with different meanings, a decidable cross-list collision; (b) an informational word-only overlap report, where an adopter glossary term (default) or a docs word (opt-in, noisy) matches a term in a declared tool list, naming the word and both definitions for the adopter to judge, since sense is semantic and outside a deterministic gate. The same file's retired names would generate the pattern file `GATE_SDK_TREE_TERMS_PATTERN_FILES` names, so no second hand list; the knob reads only the file, so a generated one serves.

**Cost while deferred:** a shared term read two ways goes unnoticed until it misleads. Unsized, a spec stage first. Surfaced 2026-12-04 by an adopter ask the lead relayed to this scope after the stamp, with the adopter's kit naming note from adopter-edges-pass' inbox; its other naming note joined `prove-route-after-curl-install`, which landed at adopter-install-repair-pass. Owner lookup: `glossary`, `ubiquitous`, `synonym` in this file and the disposed-findings record, none; owner gate-sdk/SPEC.md.

### adopt-arm-per-target-clauses

[spec: SPEC-target-clauses.md]

gate-sdk/SPEC.md §The adopt-arm contract selects clauses per run (`--clauses`), never per target: a full run appends every missing clause to every target, so a target taking part of a roster declines the rest by a trim block each. This repo's CLAUDE.md takes delegation-kit's `protocol-pointer` alone and carries six trims, eighteen always-loaded lines; each agent definition declining a dispatching-role clause carries more.

**Deliverable:** design-pending, a contract change: a per-target clause list, on a targets-knob element or a companion knob, read by both the adopt arm and its parity gate (`check-delegation-clauses` first), with fixture cases and the trims it retires removed here.

**Cost while deferred:** three always-loaded lines per trim in every session reading such a target, eighteen in this repo's CLAUDE.md today, and the same for any adopter naming its always-loaded file beside its agent definitions. About half a build session with a spec stage, inferred. Filed 2026-12-05 by adopter-protocol-pass' close.

### doctrine-ask-at-cost-fork

[spec: SPEC-ask-at-cost-fork.md]

An adopter's candidate engineering-craft rule, "Ask at a cost fork": a request with two readings far apart in cost (port the existing code or rebuild it from its description; adopt or re-derive) is asked of its owner before the first unit of work, and a gap list growing after each batch re-opens the reading. Under agent work the reading is settled silently on the first pass and a no-pausing rule reads as permission; the adopter measured four days and ten commits rebuilding tested code against an explicit port rule. No rule covers it: #14 owns who holds a capability, and #33's growing-workaround corollary is the late detector where this is the early one.

**Its converse half joins (2026-12-05 adopter reply, lead-relayed):** a fork a stated rule already settles is not asked; the session acts on the rule and reports it. The adopter broke this an hour after landing the first half, asking its operator to choose a port its own adopter-first rule already decided, and the operator asked why approval was needed. One rule, two halves: ask at a real fork, never at one a rule settles.

**Deliverable:** the rule, both halves, in doctrine-kit/DOCTRINE.md's engineering-craft section with its *Under agent work* line, enforced by convention, and the doctrine registration regenerated.

**Cost while deferred:** the adopter carries it as a local session rule and re-vendors doctrine-kit when it lands. About a tenth of a build session with a spec stage, inferred. Filed 2026-12-05 by adopter-protocol-pass' close.

### doctrine-backup-outside-tree

[spec: SPEC-backup-outside-tree.md]

An adopter's candidate engineering-craft rule: a backup copy of a file under edit never stays inside a git working tree a scanner reads; it goes outside the tree, or version control is the backup. A peer's `.bak` of a script carried the script's credential patterns, the tree's deny scan exempted only the live script, and every hourly backup commit was refused for twelve hours.

**No existing rule covers it, checked at this scope:** #21 governs an edit's scope (merge, never a rewrite), not where a copy is left; #1 and #4 govern a second source of a fact, not an on-disk artefact a scan reads; guard-kit's untrusted-read rule governs reading downloads. Kin to #21, so the spec stage weighs a corollary there against a rule of its own.

**Deliverable:** the rule, or #21's corollary, with its *Under agent work* line, enforced by convention, and the doctrine registration regenerated.

**Cost while deferred:** an agent's in-tree backup of a pattern-bearing file can wedge a scanning commit path until found by hand. About a tenth of a build session with a spec stage, inferred. Surfaced 2026-12-05 by an adopter's reply to the lead's poll, lead-relayed, filed at this scope. Owner lookup: `backup`, `.bak` in this file and the disposed-findings record, none; owner doctrine-kit/DOCTRINE.md.

### tree-terms-untracked-scan

[spec: SPEC-untracked-scan.md]

`check-tree-terms` scans tracked files only, but an adopter's live retired-term hits sit outside git: harness agent definitions under the home directory, agent files kept out by an exclude, a non-git tools directory, a gitignored harness settings file. It asks for a scan over consumer-named untracked paths, citing context-kit's local-environment class as precedent.

**Deliverable:** design-pending, a feature: a scan over consumer-named untracked paths, or a refusal recorded. The seam is the question: an untracked, possibly home-directory corpus is machine-specific and outside the tracked-tree verdict CI holds.

**Cost while deferred:** those hits stay unscanned. Unsized, a spec stage first. Surfaced 2026-12-04 by an adopter ask in adopter-edges-pass' inbox, filed at the next scope. Owner lookup: `untracked`, `tree-terms` in this file and the disposed-findings record, none; owner gate-sdk/SPEC.md §check-tree-terms.

### peer-ready-follow-up-pairing

[spec: SPEC-peer-follow-up.md]

`--emit peer-ready` counts an asked request answered while the follow-ups naming it are at least as many as its `asked` lines (lifecycle-kit/SPEC.md §The peer request channel; `native/src/emit/peer_channel.rs`). Two follow-ups filed to a first question therefore answer a second asked question neither addresses, and its notice is silenced. Spec, code and tests agree: the count assumes one follow-up per question, in order, which `peer-file --re` does not enforce.

**Deliverable:** design-pending: the assumption stated as the protocol's, or the count tightened so a follow-up answers only an `asked` line older than itself, with its case.

**Cost while deferred:** a peer's second question can go unanswered with no notice, in code v0.69.0 ships. About a fifth of a build session with a spec delta, inferred. Surfaced 2026-12-05 by adopter-protocol-pass' second-vendor review, promoted at the next scope. Owner lookup: `peer-ready`, `follow-up` in this file and the disposed-findings record, none; owner lifecycle-kit/SPEC.md §The peer request channel.

## Technical Debt

### peer-git-failure-exit-class

The peer channel's revision and note checks read any unsuccessful git child as an absent object. `since_base::commit_of` runs `rev-parse --verify --quiet` and maps every failure to `None`, and the note check maps any failed `cat-file` to 'names no file'. An object-access error or a corrupt repository then reports as an exit-2 operand refusal, or an unknown adoption notice, where lifecycle-kit/SPEC.md's peer arms split an invalid operand (exit 2) from a tool failure (exit 3). `commit_of` is shared with the since-base corpus. Confirmed for `commit_of` by reading the source at this scope.

**Deliverable:** debt: a missing object told from a failed git child in both readers, the latter at exit 3, with a case for each; the shared callers re-read against their own exit contracts.

**Cost while deferred:** a broken repository reads as a bad operand, sending the reader to fix an argument. About a fifth of a build session, inferred. Surfaced 2026-12-05 by adopter-protocol-pass' second-vendor review, promoted at the next scope. Owner lookup: `commit_of`, `tool failure` in this file and the disposed-findings record, none; owner lifecycle-kit/SPEC.md §The peer request channel.

### lifecycle-smoke-peer-spec

The peer-channel block of `lifecycle-kit/smoke/install.sh` opens on a `spec:` comment of about 1.5 kB narrating the smoke's legs, grown by the v2 legs. It restates the test body beneath it, which canon-kit/SPEC.md §check-comment-tier's one-line-binding rule for `spec:` forbids though the gate passes it. Eight more `spec:` lines in the file run past 300 characters.

**Deliverable:** debt: that line cut to its binding, and the file's other long `spec:` lines read against the same rule.

**Cost while deferred:** a reader of the smoke reads the body twice. About a twentieth of a build session, inferred. Surfaced 2026-12-05 by adopter-protocol-pass' close audit sweep, promoted at the next scope. Owner lookup: `spec: comment`, `one-line-binding` in this file and the disposed-findings record, none; owner canon-kit/SPEC.md §check-comment-tier.

### doctrine-digest-foreign-head

`check-doctrine-registration` bounds the digest section before skipping another kit's marker block: `digest_entries` in `native/src/gates/doctrine_registration.rs` runs `section::sections` on the raw lines and `foreign_lines` after, so a heading inside a paired foreign block ends the digest and the bullets after the block go ungraded. doctrine-kit/SPEC.md §check-doctrine-registration says B, C and F read the digest section past every block another kit wrote there. Confirmed by reading the source at this scope; latent, since no shipped kit block carries a heading.

**Deliverable:** debt: the section bounds computed past foreign blocks, with a fixture case whose foreign block carries a heading.

**Cost while deferred:** an adopter whose kit block carries a heading gets its later digest bullets ungraded, silently. About a tenth of a build session, inferred. Surfaced 2026-12-05 by adopter-protocol-pass' second-vendor review, promoted at the next scope. Owner lookup: `digest section`, `foreign block` in this file and the disposed-findings record, none; owner doctrine-kit/SPEC.md §check-doctrine-registration.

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

**Filed 2026-12-04** as github/spec-kit#5699, naming v0.67.0's asset, through the API, so the form's intake label is absent; the real asset was installed end to end with Spec Kit 1.4.5 first. **Owed once the catalog lists it, its trigger:** the catalog install form, `specify extension add checkwright` with no `--from`, in the extension README and docs/spec-toolkits.md.

**Gated on** a published tag carrying that asset, since the catalog installs from a tagged archive, and on [design-partner-preview](#design-partner-preview)'s observed install. **Also gated, operator direction, 2026-09-29, lead-relayed (not a ruling),** on `gate-customer-value-audit`, which landed at gate-sdk-value-pass, and `companion-install-tier`, which landed at companion-tier-delegation-pass: the audit's verdicts decide which gates that tier exposes. **The four preconditions the operator set on 2026-09-27 landed at catalog-submission-preconditions:** `crate-tests-windows-flip`, since red jobs inside a green run read as ignored failures; `linux-glibc-artifacts`; `catalog-landing-docs-polish`; and `spec-toolkits-guarantee`.

**Four more prerequisites, operator direction, 2026-09-29, lead-relayed (not a ruling):** three landed at companion-technical-gates (`install-gate-selection`, `companion-spec-to-code-gates`, `speckit-extension-full-profile`), and `adoption-prompt-templates` landed at companion-adoption-landing. Ground: Spec Kit and OpenSpec are technical toolkits, so a companion offering only document gates reads as near-useless, and the launch needs an early-adopter wow.

**Adopter installs count toward the gate (operator direction, 2026-12-01, lead-relayed, not a ruling):** an adopter project's observed install, made through the installer, counts toward the observed install this submission is gated on, since the catalog listing is the only route a true third party arrives by and so cannot wait on one. The filing, an outward public issue under the operator's account, stays the operator's act. **Tree side, scope 2026-12-01:** the v0.61.0 asset carries every field the Extension Submission template asks for; the one gap left, the Spec Kit pin, landed as `speckit-pin-current` at installer-adoption-pass and ships in v0.62.0.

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

### hook-no-install-clone-carrier

[cost: event/low] [surface: gate-sdk]

`GATE_SDK_HOOKS_NO_INSTALL=refuse` reaches a worktree holding no install only from the environment or an env-named knob file, since the tracked knob file sits beside the absent registry and the overlay is per worktree, so one setting cannot refuse every sibling worktree of a clone.

**Deliverable:** design-pending, a feature: a carrier the clone itself holds, a git config key the launcher reads or a line beside the chain record in the hooks directory, with its fixture case.

**Inferred, not run:** the knob reaches no sibling worktree through the tracked knob file — `GATE_SDK_HOOKS_NO_INSTALL=refuse` in the tracked file, then a commit in a fresh linked worktree holding no install.

**Cost while deferred:** an adopter wanting every worktree refused exports the knob in each committing shell or harness. About a quarter of a build session with a spec stage, inferred. Filed 2026-12-03 by adopter-retire-pass' close from an inbox bullet of its build. Owner lookup: `HOOKS_NO_INSTALL`, `clone-wide` in this file and the disposed-findings record, none; owner gate-sdk/SPEC.md §git-hook.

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

### binary-help-coverage

[cost: event/low] [surface: gate-sdk]

The help-coverage limb of [ubiquitous-language-audit](#ubiquitous-language-audit)'s adopter ask: every flag the gate binary accepts and every knob a kit SPEC rosters is named in the binary's help.

**Deliverable:** feature, design-pending: a gate over the help output and the knob rosters, born native with its fixture pair, or a refusal recorded in gate-sdk/SPEC.md.

**Cost while deferred:** a flag or knob absent from the help is found only by reading a SPEC or the source. Unsized, a spec stage first. Filed 2026-12-05 by this scope, split from the parent's 2026-12-04 adopter ask (lead decision), the parent keeping the term-list work the adopter waits on. Owner lookup: `help coverage`, `--help` in this file and the disposed-findings record, none; owner gate-sdk/SPEC.md.

### release-runner-capacity-cancel

[cost: event/low] [surface: .github]

On a release day the macOS arm64 hosted runners cancelled five jobs with no code failure, each `not acquired by Runner ... capacity constraints`: three `advisory` native-artifacts legs and two `publish` build legs. The advisory read counts such a cancel as a red, and `publish` needed two leg re-runs before its release and npm jobs could run.

**Deliverable:** design-pending: the advisory read tells a runner-acquisition cancel from a failure, and `publish`'s arm64 build leg retries one automatically, or a refusal of either recorded in RELEASING.md step 4.

**Cost while deferred:** each release whose arm64 legs are not acquired costs a lead ruling over the advisory and manual leg re-runs. Surfaced 2026-12-04 by adopter-install-repair-pass' close, on the v0.68.0 release day, as a gap bullet, promoted at the next scope. Owner lookup: `capacity`, `not acquired`, `runner acquisition` in this file and the disposed-findings record, none; owner RELEASING.md step 4.

### waiting-paragraph-clause

[cost: event/low] [surface: delegation-kit]

The waiting paragraph beside the `producer-record` clause (a question is a turn end, never a wait; a wait owes a producer; prefer the backgrounded command to the event-stream form) is hand-written in `.claude/agents/stage-session.md` and `.claude/agents/audit-sweep.md`, the two-copy drift `producer-record-clause` closed for its own half.

**Deliverable:** design-pending: its imperatives folded into the `wait-in-turn` clause or a sibling clause in delegation-kit/templates/clauses.md, the two hand-written copies replaced by the rendered block, and delegation-kit/SPEC.md §Operative residency amended to match.

**Cost while deferred:** a wording fix to either copy must be found by grep and pasted into the other; an adopter's dispatched-agent definitions get no copy at all. About a tenth of a build session with a spec delta, inferred. Filed 2026-12-05 by adopter-protocol-pass' close.

### pwsh-liveness-reader-bound

[cost: event/low] [surface: delegation-kit]

The worked PowerShell reader in delegation-kit/templates/liveness-reader.md waits unbounded on its success path: after `WaitForExit` returns true it reads the stdout task's `Result`, which waits for the redirected stdout's EOF, so a descendant of the sampled command still holding stdout keeps the reader past the hook's bound. Its timeout path's `Kill()` stops the process and not its tree. The POSIX reader's analog landed as `liveness-sample-child-stdout`.

**Deliverable:** the `Result` wait bounded by the remaining deadline and the tree killed, with a pwsh case beside delegation-kit/smoke/install.sh's sh-reader case, run through the foreign-shell leg.

**Cost while deferred:** an adopter registering the PowerShell reader can have the liveness hook overrun its bound whenever a sampled command leaves a descendant holding stdout. About a quarter of a build session, inferred. Filed 2026-12-05 by adopter-protocol-pass' close.

### brevity-kit-block-exemption

[cost: event/low] [surface: context-kit]

`check-brevity` judges a kit-written bullet against the consumer's section cap, and its exempt marker is read only on the bullet's line or the line above it (context-kit/SPEC.md §The brevity gate). A kit block's begin marker holds the line above, and an edit inside the block is reverted by the next adopt run, so an over-cap kit bullet in a governed section cannot be exempted or shortened by the consumer. drift-kit's knowledge-friction clause renders at about 400 code points against the default `CONTEXT_KIT_BREVITY_CAP`.

**Deliverable:** design-pending, one of two shapes: skip whole-line kit marker blocks, as `check-doctrine-registration` does, or honour an exempt marker on the begin marker's predecessor; the native change, its fixture pair and the sentence in that section.

**Cost while deferred:** an adopter naming a capped always-loaded file as a clause target and placing a kit block in a governed section reds on a bullet it did not write; the same holds for any adopt-arm or derived block over the cap. About a quarter of a build session with a spec stage, inferred. Filed 2026-12-05 by adopter-protocol-pass' close.

### liveness-red-allow-reading

[cost: event/low] [surface: delegation-kit]

adopter-protocol-pass' close drained a subagent-stop-liveness log of 31 firings, 4 `verdict=red`, of which 3 refused, so one red reading was allowed. delegation-kit/SPEC.md §The turn-end liveness hook allows a red reading only under `resume-wait`; the allowed line's `wait=` mode was not read before the log was reclaimed, so whether it was a `resume-wait` firing or a red allowed under `refuse` is unknown.

**Deliverable:** the read: at the next close's drain of that log, before `--done`, count `wait=` and `decision=` per `verdict=red` line; a red allowed under `refuse` becomes a defect entry against the hook.

**Cost while deferred:** a hook that allows a red reading under `refuse` lets a session end a turn on running work. One read at a close. Surfaced 2026-12-05 by adopter-protocol-pass' close as a gap bullet, promoted at the next scope. Owner lookup: `red-allow`, `resume-wait` in this file and the disposed-findings record, none; owner delegation-kit/SPEC.md §The turn-end liveness hook.

### kfric-clause-log-grammar

[cost: session/low] [surface: drift-kit]

drift-kit's knowledge-friction clause (`drift-kit/templates/clauses.md`, rendered into CLAUDE.md by `--install-drift`) restates the log line's grammar, `appends <date> <fact> ← <surface>`, which drift-kit/SPEC.md §The knowledge-friction loop's Capture step owns; the agent runs the arm and never writes the line.

**Deliverable:** debt: the clause cut to the arm and the rendered log path, CLAUDE.md re-rendered, and `check-drift-clauses`' fixtures regenerated.

**Cost while deferred:** about seventy always-loaded code points in every session reading a clause target, and the clause sits over `CONTEXT_KIT_BREVITY_CAP` here. About a tenth of a build session, inferred. Surfaced 2026-12-05 by adopter-protocol-pass' close audit sweep, promoted at the next scope. Owner lookup: `kfric`, `knowledge-friction clause` in this file and the disposed-findings record: [brevity-kit-block-exemption](#brevity-kit-block-exemption) only, which this shortens the instance of and leaves standing; owner drift-kit/SPEC.md §install-drift.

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

