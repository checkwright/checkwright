# TASK-QUEUE.md — Checkwright work queue

## Iteration: adopter-doctrine-pass

  The lifecycle-kit gates read this header's iteration name and the stage cursor — the last stamp in `.workflow/WORKFLOW-STATE.txt` (lifecycle-kit/SPEC.md §The state machine); queue-kit formalizes the queue format itself and gates this file. One iteration per hardening or roadmap unit; [docs/kits.md](docs/kits.md) maps the kits.

  **Set record**

  **The unit set (2026-12-05, scope, lead decision, not a ruling):** adopter asks under the operator grant, ending in the v0.70.0 cut. Must land: `hook-key-terminator-trim`, which the cut must not ship without. Should land, in rank order: `configured-file-exit-sites` and `release-body-directory-exit`, one exit-code family; then the adopter asks `doctrine-adopter-rules`, `commit-msg-retired-names` and `slug-release-lookup-arm`. Cut order if spec or build runs long, each cut filed Deferred: the doctrine rules not ready at spec, then `slug-release-lookup-arm`, then `commit-msg-retired-names`, then the remaining doctrine rules. Push need: 2 against 2, the closing push and the release tag.

  **The relayed message ask (2026-12-05, scope, lead decision, not a ruling):** `commit-msg-retired-names` is should-land, ranked after `doctrine-adopter-rules` and before `slug-release-lookup-arm`, since the adopter adopts `TERM-RETIRED` at this cut. Its message arm is opt-in, off by default. Spec's steer, not a decision: each message is judged against its parent's lexicon, HEAD's in hook mode, so a retiring commit may name its term.

  **The doctrine unit (2026-12-05, scope, lead decision, not a ruling):** spec authors craft rules: rules 1 and 2 merged; rule 4, its audit the three gate modules printing no `help:` line; rule 5; and rule 3 as a conditional rule, since it holds for any project shipping a tool adopters run. Rule 5's dispatch-time guard is `dispatch-write-rights-guard`, deferred; no opt-in register is built.

  **Release (2026-12-05, scope, lead decision):** this iteration ends in the v0.70.0 cut; close's fix-first question is ruled, so the cut waits on `hook-key-terminator-trim`.

  **The seam (2026-12-05, scope):** the key trim, the exit-code family, the slug lookup arm and a message arm of `TERM-RETIRED` are gate-sdk and queue-kit mechanism; every lexicon and the message arm's selector are consumer config. A doctrine rule ships in doctrine-kit only where it holds for every consumer, and an adopter's own practice stays its own (gate-sdk/SPEC.md §The provenance seam).

---

## New Features

### doctrine-adopter-rules

[spec: doctrine-kit/SPEC-adopter-craft-rules.md] [roadmap: now/adoption] [roadmap-summary: Delivery rules an adopter observed in its own work, shipped as doctrine.]

An adopter proposes five doctrine-kit rules, each checked by the adopter against doctrine-kit/DOCTRINE.md's numbered rules and observed in its own delivery. (1) Serialise only on a dependency: a serial order names the shared files or the consumed result, and ranked work idle beside free capacity is surfaced (the adopter saw two days of top-ranked work unstarted). (2) A mechanism owns every open unit's next step, a queued task, a wait, a wake or a hold, never a session's memory, and a unit with none is surfaced by age; the live-work sibling of rule 10. (3) A delivery tool's own project is its first adopter, its felt gaps filed as adopter gaps first; this repo binds it as project policy, so whether it ships is a widest-true-tier call, likely opt-in. (4) A refusal names what it refused, why, and the nearest allowed form; partly mechanism already in gate-sdk/SPEC.md §Output contract and the shell guard, so the rule generalises it and owes an audit of refusals that do not. (5) A dispatch declares the deliverable's writes and checks them against the agent's write rights at dispatch, not at handback; partly covered by the typed audit-sweep and edit-sweep agents, and the dispatch-time check may need a guard.

**Deliverable:** specified by the `[spec:]` amendment: rules 1 and 2 merged, rules 3, 4 and 5 accepted, 3 conditional and 5's guard deferred as [dispatch-write-rights-guard](#dispatch-write-rights-guard). As filed, one scoped doctrine unit: per accepted rule a spec amendment with its Enforced-by line, the rule numbering and stage-rules pointers derived; a ruling on merging 1 and 2, a placement ruling for 3 and a mechanism ruling for 5, or a refusal of any recorded in doctrine-kit/SPEC.md.

**Cost while deferred:** the adopter carries the five as local practice and each consumer re-derives them. About one iteration with a spec stage, inferred. Filed 2026-12-05 by lexicon-catalog-pass' close from its inbox bullet; not fixed at the drain, since each rule adds a governed name. Owner lookup: `serialis`, `next step`, `first adopter`, `nearest allowed`, `write rights`, `dispatch-time` in this file and the disposed-findings record, none; owner doctrine-kit/DOCTRINE.md.

**Ran at align (2026-12-05):** `grep -L "help:" native/src/gates/*.rs` lists four files, `mod.rs`, `settings_pins_parity.rs`, `install_docs.rs` and `pinned_release.rs`. None is a gate. The two shared readers' five refusals are the amendment's delta (3).

### commit-msg-retired-names

[spec: gate-sdk/SPEC-commit-msg-retired-names.md]

An adopter retiring words in batches, with no aliases, wants a retired name refused in commit messages as well as in the tree. The tree half exists: `check-tree-terms` records an own lexicon's retired names under `TERM-RETIRED`, and `GATE_SDK_LEXICON_EXEMPT` spares history paths. `check-commit-msg` reads no lexicon, so a retired name in a message passes. Re-verified 2026-12-05 by scope: only `tree_terms.rs` and the `term-retired` and `term-overlap` arms read the lexicon.

**Deliverable:** feature, specified by the `[spec:]` amendment: the selector is `GATE_SDK_COMMIT_MSG_RETIRED`, `off` or `parent`; both modes judge each message against the lexicon of the commit it follows, which is the valve; the records mode judges none. As filed: `check-commit-msg` judging message text for an own lexicon's retired names under `TERM-RETIRED`, with the exempt-path knob not applying, since a message has no path. Open for spec: whether the range mode judges past messages, and against which lexicon revision; the selector, opt-in under the Policy-as-choice rule; and the valve for the commit whose message names the term it retires.

**Cost while deferred:** a retired name re-enters through every message the adopter's history keeps. About a third of a build session with a spec stage, inferred. Surfaced 2026-12-05 by an adopter ask, lead-relayed to scope. Owner lookup: `retired name`, `message text`, `TERM-RETIRED` in this file and the disposed-findings record, none; owner gate-sdk/SPEC.md §check-commit-msg.

### slug-release-lookup-arm

[spec: queue-kit/SPEC-queue-shipped-arm.md]

An adopter waiting mechanically on a handed-over requirement must learn when its queue slug first ships. Today that is derived: the oldest commit listing the slug under the queue's Done section (`git log --format=%H -G '^- <slug>$' -- TASK-QUEUE.md | tail -1`), then the first tag containing it (`git tag --contains <sha> --sort=v:refname | head -1`); empty means unshipped, no commit means not landed. Re-verified 2026-12-05 at the drain: `binary-help-coverage` resolves to its Done commit and no tag contains it. Adjacent and distinct: `--emit entry-history` names the commit a departed entry left at but no release (queue-kit/SPEC.md §check-queue-entry-budget), and the peer request channel's `shipped` state answers by request id for an ask filed through the channel, never by slug (lifecycle-kit/SPEC.md §The peer request channel).

**Deliverable:** feature, specified by the `[spec:]` amendment: `--emit queue-shipped <slug> [--json]` printing `unlanded`, `unshipped` or `shipped-in <tag>`, the landing being the current life's newest move into Done not later withdrawn, so a reused slug reads its new life; a shallow clone past the landing exits 3, and the release globs are `QUEUE_KIT_RELEASE_TAGS`. As filed: a one-step arm printing `landed`, `unshipped` or `shipped-in <tag>` for a slug, with the edge cases settled (a slug re-entering Done, a reused slug), its cases and its section; or a refusal pointing adopters at the peer channel.

**Cost while deferred:** every adopter polling a slug hand-rolls the two-step pipeline and its edges. About a quarter of a build session with a spec stage, inferred. Filed 2026-12-05 by lexicon-catalog-pass' close from the lead's inbox bullet; not fixed at the drain, since an arm is a governed name. Owner lookup: `first release`, `shipped-in`, `unshipped`, `tag --contains` in this file and the disposed-findings record, none; owner queue-kit/SPEC.md, whose Done grammar it reads.

## Technical Debt

### hook-key-terminator-trim

The hook launcher's clone-key read strips every trailing CR and LF from `git config --get`'s output, so a `gate-sdk.hooksNoInstall` value of `pass` followed by an escaped newline reads as `pass` and a lone CR reads as empty. Both let a no-install commit through at 0, where gate-sdk/SPEC.md §git-hook refuses any value but `pass`, `refuse` or empty at 2, naming the `--show-origin` command. Re-verified 2026-12-05 by scope: `key_read` in `native/src/emit/hook_launcher.rs` trims with `trim_end_matches(['\n', '\r'])`.

**Deliverable:** strip only the one line feed git appends, with unit cases for the escaped-newline and lone-CR values refusing at 2.

**Pinned (2026-12-05, spec):** the value is `git config --get`'s stdout less one trailing line feed and nothing else, computed by a pure function the crate unit-tests on each row below, so the cases run on the Windows leg too. Probed against git: a value is printed with one line feed after it, a quoted CR or escaped newline survives into stdout, and the unquoted CR of a CRLF config line is stripped by git before printing, so the strip owes no CR. Stdout, value, verdict:

- `pass\n` → `pass` → accepted; a no-install commit passes with its note.
- `pass\n\n` → `pass\n` → refused at 2; today trimmed to `pass`.
- `\r\n` → `\r` → refused at 2; today trimmed to empty, the default.
- `pass\r\n` → `pass\r` → refused at 2; today trimmed to `pass`.
- `\n` → empty → the default, unchanged.

Every refusal is `refuses_as`' existing one with its `--show-origin` help line, the value echoed with each control character escaped (`\r`, `\n`), so a refusal never moves the terminal. gate-sdk/SPEC.md §git-hook's clone-key paragraph gains one sentence: the value is git's output less the one line feed git ends it with, so a CR or newline it holds is part of the value and refused. `native-git-hooks.test.sh` case 19b gains a key valued `pass`, which commits with the note; with the unit rows on the Windows leg, it settles that Git for Windows prints the value LF-terminated. No release declaration is owed: the key is unreleased.

**Cost while deferred:** the key is unreleased and lands in v0.70.0, so the cut would ship a carrier that reads two malformed values as valid. About a tenth of a build session. Filed 2026-12-05 by lexicon-catalog-pass' close as a gap bullet from its second-vendor review, promoted at the next scope. Owner lookup: `hooksNoInstall`, `key_read`, `trailing` in this file and the disposed-findings record, none; owner gate-sdk/SPEC.md §git-hook.

### configured-file-exit-sites

Two required configured-file reads miss gate-sdk/SPEC.md §Output contract's configured-file split. `check-commit-msg`'s pattern-file resolution tests `is_file` first, so a `GATE_SDK_MSG_PATTERN_FILES` path behind an unsearchable directory is refused at 2 as missing where the split puts it at 3; `check-tree-terms`' shared-pattern fallback reads the same list. A directory named in `GATE_SDK_LEXICONS` exits 3 as unreadable where the split reads a directory as absent at 2, since the lexicon reader accepts any non-link metadata and the index finds a tracked descendant. Re-verified 2026-12-05 by scope: `GATE_SDK_LEXICONS=native/src` on `check-tree-terms` exits 3.

**Deliverable:** both reads routed through the split's one lookup, a case for each, and the refusal sentences of §check-commit-msg and §The lexicon matched to §Output contract. A sibling of [release-body-directory-exit](#release-body-directory-exit), the third site of one exit-code family.

**Pinned (2026-12-05, spec):**

- **Required pattern files.** `resolve_files` reads each `GATE_SDK_MSG_PATTERN_FILES` path through `exit::lookup`. Absent, a directory or a dangling link included, refuses at 2 with today's `required tracked pattern file missing` line. Unreached, a directory on the path that cannot be searched or a link loop, is exit 3 with today's `pattern file not readable` line, and so is a file that cannot be opened. `check-tree-terms`' shared fallback and the installer smoke's staging step call the same function, so they move with it. The local list's optional arm, which skips a directory or an unreadable file silently, stays as it is (`--emit file-gap`, filed by spec).
- **The lexicon.** `read_one` refuses a named path whose metadata is neither a regular file nor a link at 2, as `names a lexicon that is not a file`, before the index lookup.
- **Passages.** §check-commit-msg's missing-pattern-file sentence and §check-tree-terms' matching sentence say: a required pattern file absent under §Output contract's configured-file split, a directory included, is exit 2, and one the split reads as unreached, or one present that cannot be read, is exit 3. §The lexicon's exit-2 list gains "a directory". §check-commit-msg gains an honest limit: the shell twin `gate_msg_pattern_files`, read only by `bin/build-native.sh` before any binary exists, cannot tell an unreached file from an absent one under `[[ -f ]]`, so there an unreached file refuses at 2.
- **Cases.** A crate unit test in `commit_msg.rs`: a directory named as a required pattern file at 2, and on unix a file under a mode-000 directory at 3, skipped and declared where the run is root. `check-tree-terms.test.sh` gains `GATE_SDK_LEXICONS` naming a tracked directory, at 2, and the gate-sdk SPEC case roster names it.
- **Declaration.** A *Behavior changes* bullet in `.workflow/release-declarations.md` names the two exit moves, a directory named as a lexicon from 3 to 2 and a required pattern file behind an unsearchable directory from 2 to 3. Both fail closed, so nothing is to be done. The bullet may be one with [release-body-directory-exit](#release-body-directory-exit)'s.

**Cost while deferred:** two path classes exit at the wrong one of 2 and 3; both fail closed. About a tenth of a build session. Filed 2026-12-05 by lexicon-catalog-pass' close as two gap bullets from its second-vendor review, merged at the next scope. Owner lookup: `unsearchable`, `named as a lexicon`, `read_configured` in this file and the disposed-findings record, the sibling only; owner gate-sdk/SPEC.md §Output contract.

### release-body-directory-exit

installer/SPEC.md §The release body has `check-release-body` read a directory named as a body or workflow as present and unreadable at 3, and its unit test pins that. gate-sdk/SPEC.md §Output contract reads no regular file at a required configured file's path, a directory included, as an operand naming something absent at 2. The two statements disagree on one path class. Re-verified 2026-12-05 at the drain: `checkwright-gates check-release-body --body native` exits 3.

**Deliverable:** a ruling on which statement holds for the release body, then the code, its unit test and the losing sentence moved to match; routing the read through `exit::read_configured` takes gate-sdk's side.

**Ruled (2026-12-05, lead decision at scope, not a ruling):** gate-sdk's side, exit 2 for a named file that is a directory, matching the lexicon in [configured-file-exit-sites](#configured-file-exit-sites); the spec stage settles the passages to it. Re-verified by scope: `--body native` still exits 3.

**Pinned (2026-12-05, spec):** `check-release-body`'s `read` takes `exit::lookup` and then reads the bytes. Absent, a path under a regular file and a directory included, refuses at 2 with today's `not found` line. Unreached, under a directory that cannot be searched, is exit 3, and so is a file that cannot be read. In installer/SPEC.md §The release body, the gate's exit sentence lists "a directory" beside "a path under a regular file" on the absent side. The unit-test sentence drops the directory from the exit-3 cases and names it among the exit-2 paths, and the mode-000 case stays at 3. In the unit test `an_absent_file_exits_2_and_a_present_unreadable_one_3`, the two directory asserts move from 3 to 2, and the test is renamed to the invariant it then pins. A *Behavior changes* bullet in `.workflow/release-declarations.md` names the exit move. The `--emit release-body` arm's `--note` read is a separate site (`--emit file-gap`, filed by spec).

**Cost while deferred:** one path class exits 3 here where every other required file exits 2; both fail closed. About a tenth of a build session once ruled, inferred. Filed 2026-12-05 by lexicon-catalog-pass' close, found re-verifying the inbox bullet whose not-a-directory half the drain fixed; not fixed there, since it picks between two spec statements. Owner lookup: `directory named`, `present and unreadable` in this file and the disposed-findings record, none; adjacent [release-body-existing-compare](#release-body-existing-compare), distinct (the release job's compare branch); owner installer/SPEC.md §The release body.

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

**Trigger:** the operator's go-ahead for the ask, an outward act under the operator's account (RELEASING.md step 8's account rule). Held until the first observed adopter install (lead decision at the 2026-12-05 scope, not a ruling).

**Cost while deferred:** a catalog reader takes two extra steps, `info` then `add --from`, and the install form names an archive URL. About a tenth of a session for the ask, inferred. Filed 2026-12-05 by lexicon-catalog-pass' close from its build's inbox bullet; distinct from the done `companion-toolkit-profile`, whose community-catalog listing landed. Not fixed or forwarded at the drain: the first step is an outward ask the drain may not make. Owner lookup: `default catalog`, `catalog.json` in this file and the disposed-findings record, none; owner companion/SPEC.md.

### dispatch-write-rights-guard

[cost: event/low] [surface: guard-kit]

The mechanism half of rule 5 in [doctrine-adopter-rules](#doctrine-adopter-rules): a dispatch declares the writes its deliverable needs, and a guard checks them against the dispatched agent's write rights when the agent is launched rather than when it hands back. Today the typed sweep agents carry the split by convention, a read-only type for audits and a mutating one for edits, and no tool-call check reads a dispatch's declared writes.

**Deliverable:** feature, design-pending: the declaration's grammar in a dispatch, the agent rights it is checked against, and a rule on the tool guard with its guard-test rows; or a refusal recorded in guard-kit/SPEC.md.

**Cost while deferred:** a dispatch whose agent cannot write its deliverable is found at hand-back, a wasted agent run. About half a build session with a spec stage, inferred. Filed 2026-12-05 by scope, split from the doctrine unit by lead decision, not a ruling. Owner lookup: `write rights`, `dispatch-time` in this file and the disposed-findings record, the parent only; owner guard-kit/SPEC.md §The tool guard.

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

