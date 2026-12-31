# TASK-QUEUE.md — Checkwright work queue

## Iteration: unread-forms-pass

  **Set record**

  **The unit set (2027-01-01, scope; lead decision, 2027-01-01):** seven units, one theme: a reader meets a form in real use, does not know it, and answers as if nothing were there. Three are debt, promoted: `git-bash-paths-unread`, `untrusted-read-link-spelling` and `copied-session-transcripts`. Four are features for spec to author and promote: `top-level-session-price`, `manual-ops-named-session`, `typed-turn-census` and `hook-registration-behind-cd`.

  **Build order (2027-01-01, scope):** three batches.

  - **Batch A, the guard:** `untrusted-read-link-spelling`, then `git-bash-paths-unread`. Both change one path reader. Spec turned the order round on 2027-01-01: a folded drive reads `c:` where the root may read `C:`, and the two compare equal only once the link unit asks for the path on disk.
  - **Batch B, beside A:** `copied-session-transcripts` first, since the three after it count over its scan. Then `top-level-session-price`, which builds the shared time cut, `manual-ops-named-session` and `typed-turn-census`.
  - **Batch C, beside A:** `hook-registration-behind-cd`. It lands before `typed-turn-census`, which also edits gate-sdk/SPEC.md.

  **Cut line (2027-01-01, scope; lead decision, 2027-01-01):** `hook-registration-behind-cd` drops first, then `typed-turn-census`. The other five stay. No push is spent mid-iteration.

  **The guard's lines (lead decision, 2027-01-01):** native/src/guard/ stays within 4,500 lines, so a guard unit pays there for what it adds. A new case may go to guard-kit/guard-tests/cases.tsv or guard-kit/gate-tests/. No existing test moves out only to free lines, and a build that cannot pay escalates.

  **Release hold (lead-relayed, 2027-01-01):** no tag until the lead has read the adopter's trial counts, due 2027-01-02. Work is not held.

---

## New Features

### top-level-session-price

[spec: drift-kit/SPEC-top-level-session-price.md]

No report prices a top-level session in a tree without stage stamps. Run on made-up transcripts, one lead with two models and two agents, `--task-economics` prices the agents and counts the lead among the transcripts it bills to no row, and `--emit stage-economics` finds no stamps to read.

**Deliverable:** feature, accepted from an adopter and reshaped: a print-only mode, `--emit stage-economics --sessions [--since <date>] [--until <date>]`, its names for the spec stage to settle. It prints one row per top-level session and model with a total, by the same usage reader and price table, and adds no log and no knob.

- Each request falls in the period by its own time and is priced at the row in force on its day. A request with no readable time is counted on a line of its own.
- The output says that its rows never add to the stage log. It says too that they share no transcript with the task rows, whose report has no period.
- They are not rows of `--task-economics`, which needs a key source, has no period and feeds the item limits.
- Cases: the repro, the period cut, a price change inside the period, and a stamped tree unchanged.
- No message is priced twice. Spec rules how a message id that two top-level sessions share is counted (lead decision, 2027-01-01), since [copied-session-transcripts](#copied-session-transcripts) drops byte-identical agent copies only.

**Cost while deferred:** such a tree prices its leads through a scratch stamp file and a scratch log; the adopter ranked it third and nothing is blocked. One build session with a spec, under 450 lines, inferred. Filed 2026-12-30 by macos-stop-pass' close from its inbox bullet, not fixed at the drain: it is a feature. Re-verified by reading both arms. Owner lookup: `top-level session`, `stage-economics`, `price` in this file and the disposed-findings record, none on this; copied-session-transcripts owns the copies and not this report; owner drift-kit/SPEC.md §The stage-economics meter.

### manual-ops-named-session

[spec: drift-kit/SPEC-manual-ops-named-session.md]

`--emit manual-ops` reads transcripts by an iteration alone, so a project that keys its work otherwise cannot rank the repeated hand steps of a session it names. An operand that names an existing file is taken as an iteration name, and the report reads 0 calls at exit 0.

**Deliverable:** feature, accepted from an adopter and reshaped: a flag naming a session or a transcript file, read through the reader the compaction and failure censuses share, with a `--since <date>` cut.

- Each call falls in the period by its own record's time, and a call with no readable time is counted apart.
- It prints only, since the log counts iterations.
- An operand that names an existing file is refused, and the refusal gives the flag's spelling.
- The time cut takes one grammar with [top-level-session-price](#top-level-session-price) and [typed-turn-census](#typed-turn-census). Whichever lands first builds it.

**Cost while deferred:** such a project counts its hand steps by a script of its own, and a mistaken operand reads as a clean report. Half a build session, inferred. Filed 2026-12-31 at guard-everywhere-pass' close from its inbox bullet, not fixed at the drain: it is a feature. The 0-call report was reproduced. Owner lookup: `manual-ops`, `named session` in this file and the disposed-findings record, none on this; owner drift-kit/SPEC.md §The manual-operation meter.

### typed-turn-census

[spec: drift-kit/SPEC-typed-turn-census.md]

No drift-kit arm reports the turns a person typed into a session. The exclusions the hook reader holds overcount on their own, since they name what is not a typed turn and miss each new kind.

**Deliverable:** feature, accepted from an adopter and reshaped: a print-only census over a session or a transcript, with a `--since <date>` cut.

- One line per typed turn gives its time and its line number, then a count. No text is printed, not even behind a flag, since an agent's stdout is stored in its own transcript.
- It reads the harness's own mark, `origin.kind` `human`, on user records and on `queued_command` attachments. The mark becomes a row in gate-sdk/SPEC.md §The hook contract.
- User records with no origin mark are counted on a line of their own, and so are slash and shell commands.

**Cost while deferred:** an adopter counts operator turns with a script of its own. [adoption-health-survey](#adoption-health-survey) needs the same reader. Half a build session, inferred. Filed 2026-12-31 at guard-everywhere-pass' close from its inbox bullet, not fixed at the drain: it is a feature. Re-verified: no arm reads the mark. Owner lookup: `typed turn`, `origin.kind` in this file and the disposed-findings record, none; owner drift-kit/SPEC.md §The compaction census, whose reader it shares.

### hook-registration-behind-cd

[spec: gate-sdk/SPEC-hook-registration-behind-cd.md]

A hook registered as `cd <dir> && <name>=<value> <binary> --hook <member>` is read by nothing: the feature roster calls it unarmed, and `check-settings-paths` passes over a misspelled member there.

**Deliverable:** feature, accepted from an adopter and reshaped: the registration reader skips one leading `cd <one word> &&` and then reads today's grammar.

- Unread and stated as limits: `cd` before `;` or `||`, with an option or no word, over a directory holding a blank, a second `cd`, and any other command first.
- The reader that finds the binary's own path takes no part, since it would resolve a relative one wrongly.
- Cases: the accepted form, each unread one, and a misspelled member behind `cd`. The release declaration says that `check-settings-paths` and `check-context-load` may tighten.

**Cost while deferred:** a project that registers its hooks that way reads an armed hook as unarmed. A quarter of a build session, inferred. Filed 2026-12-31 at guard-everywhere-pass' close from its inbox bullet, not fixed at the drain: it is a feature, and two gates may tighten under it. Re-verified by reading the grammar. Owner lookup: `registration`, `leading cd` in this file and the disposed-findings record, none on this; owner gate-sdk/SPEC.md §The harness-integration arm and context-kit/SPEC.md §check-settings-paths.

## Technical Debt

### git-bash-paths-unread

On Windows the shell guard misses two spellings of a path that Git Bash accepts. Both were read from the source and not run on Windows.

- **A mount other than a drive**, `/tmp` and `/usr` among them. `delete_root` reads a path under one from the drive's own root, where it is normally absent, so a recursive delete of a work tree there passes. The path fold's stated limit says so.
- **A drive, `/c/…`,** in rule `untrusted_bundle_read` and the prior-art advisory. Their shared path reader never folds it, so a read of `/c/Users/<name>/Downloads/x` lies under no root that `~/Downloads` names, and it passes.

**Deliverable:** debt: the second fold first, for the shell half alone, since a file tool names native paths, held by a crate test that takes the host as a parameter. For the first, map the user's temp directory, which costs no spawn, then rule whether the other mounts are worth asking the shell for (`cygpath -m`, or `mount`).

**Design (2027-01-01, spec), built after [untrusted-read-link-spelling](#untrusted-read-link-spelling):**

- **The drive.** On Windows `untrusted_read` and the prior-art note take a word that `/` roots through the segment's own reader, `Segment::resolve` over `walk::shell_word_at`, before they compare it. That reader folds a drive already, so no second fold is written. Every other word is read as today, a `~/` word against home and a relative one on the base its rule names, and so is a word the reader answers none for, one on a share other than the directory's own. Off Windows no word goes through it: the untrusted rule takes `\` as a separator on every host and the reader does not. The message prints the word as spelled, and the prior-art keys are matched on that spelling. A file tool's path never passes there and is not folded.
- **`/tmp`.** The same reader then maps `/tmp` and what lies under it to `std::env::temp_dir()`, after the lexical fold and with no spawn. Git for Windows mounts `/tmp` there. The host and the temp directory are parameters beside `msys_drive`. It holds for a call of the Bash tool alone: PowerShell reads `/tmp` as a directory of its current drive, so mapping it there would lose a refusal, and `Segment` has to carry its shell.
- **The other mounts stay unread, by ruling.** `/`, `/usr`, `/bin` and `/lib` follow the directory Git was installed in, which only a spawn (`cygpath -m`, `mount`) tells, on each call that names one. They hold programs and not work. A mount a user added stays unread too. A plain MSYS2 or Cygwin keeps `/tmp` under its own root, so there the mapping names the wrong directory. guard-kit/SPEC.md's path-fold limit states each.
- **What the mapping gains.** Every rule and the grant that take a segment's path read `/tmp` where it lies, so each answers there as it does for the native spelling. An ordinary clone under the temp directory passes `delete_root` by design, on Linux too, so what that rule begins to refuse under `/tmp` is a delete of the call's own checkout, a linked work tree or a directory holding one, or home. A read under an untrusted root is refused there too.
- **Tests.** Unit cases in walk.rs take the host and the temp directory as parameters and run on every leg. One integration test under native/tests/ builds a linked work tree and an untrusted root in the temp directory and asks the binary's `--guard-verdict` about each spelled `/tmp/…` and `/c/…`, and the PowerShell spelling of `/tmp`. It branches on the host, so it compiles everywhere. Both `crate-tests-windows` legs, x86_64 and aarch64, run it through `cargo test`. The closing push is its first run on Windows, so the build claims nothing there.
- **Release declaration.** A behavior, tightened: on Windows the guard reads these spellings where they lie, and refuses what it refuses in the native one.

**Cost while deferred:** on Windows a linked work tree with unsaved work under `/tmp` is lost to one command, and a downloaded file is read unrefused in that spelling. Half a build session, inferred. Filed 2026-12-31 at guard-everywhere-pass' close from two inbox bullets, not fixed at the drain: each moves a verdict from pass to refuse. Owner lookup: `Git Bash`, `cygpath`, `/tmp` in this file and the disposed-findings record, none; owner guard-kit/SPEC.md §The generic ruleset and §Untrusted downloads.

### untrusted-read-link-spelling

A read of an untrusted download passes where a link spells the call. `untrusted_bundle_read` holds a relative root under the project as spelled and as resolved, but the word only as the call spells it.

- **A relative root.** Three calls pass, each run on Linux: a plain project read by an absolute path through a link to it; one opened through a link, the payload naming its `cwd` by that link; and a project designated by its resolved path, the payload `cwd` naming it by a link.
- **A link to the root itself.** `cat <link>/.` passes where the link leads to `~/Downloads` and `cat ~/Downloads` is refused, run at the scope of 2027-01-01.

`untrusted-read-guard` and the prior-art advisory compare the same way, read from the source.

**Deliverable:** debt: ask the word in both spellings too, as confinement asks a spelled and a landing path, in the one path reader the three share. A unix test holds each call. guard-kit/SPEC.md §Untrusted downloads states both spellings.

**Design (2027-01-01, spec), built before [git-bash-paths-unread](#git-bash-paths-unread):**

- **One place.** A function beside `prior_art::resolve` answers a path as spelled and, where the disk spells it otherwise, as it lands: `resolve`, then `host::spellings`. `Bundles` and `fired` both ask it, for each root and for each word, and so replace the two loops that pair the roots with the project's spellings. A hit is any spelling of the word at or under any spelling of the root, and a prefix is asked of both spellings too. A link to the root itself is then one case and needs no rule. The disk is asked of no share that the call's own directory does not stand on, so a word on another is compared as spelled (guard-kit/SPEC.md §The generic ruleset, which opens no such share).
- **The cost.** The path lookups of one resolution for each root and word, measured near 50 µs a word on Linux, and no spawn. A project that configures no untrusted root, no prefix and no prior-art root pays nothing, and that is the default. `untrusted_read` builds the roots once for a call and not once for each segment.
- **The guard's lines.** native/src/guard/ stands at 4,500 now. The two loops become one, and `untrusted.rs`' own list reader gives way to the shared ones, `host::list` for the roots and `walk::knob_words` for the two word lists. That should free about as much as the two units add, inferred. New cases go outside that directory: the four calls to guard-kit/gate-tests/, since each needs a link on disk.
- **Limits to state.** A `..` after a link is folded before the link is followed. The disk is read before the command runs, so a link the same call makes is not seen. guard-kit/SPEC.md §Untrusted downloads takes the new reading, and so does §The prior-art advisory's limit on a root reached through a symlink.
- **Release declaration.** A behavior, tightened: a read of a download that a link spells is refused.

**Cost while deferred:** a downloaded file is read unrefused through a link, on every host. A quarter of a build session beside [git-bash-paths-unread](#git-bash-paths-unread), inferred. Filed 2027-01-01 at scope from its inbox bullet of 2027-01-01, met after guard-everywhere-pass' close, not fixed inline: it moves a verdict from pass to refuse. Owner lookup: `untrusted_bundle_read`, `link` in this file and the disposed-findings record: [git-bash-paths-unread](#git-bash-paths-unread) owns the drive spelling in the same reader and not links; owner guard-kit/SPEC.md §Untrusted downloads.

### copied-session-transcripts

The harness can copy a session whole into a second session id, its subagent transcripts byte for byte the same, and an arm that reads every transcript counts each record again. 22 such agent transcripts and one top-level pair were found on this project by their shared message ids. `--emit compaction-census --all` counts a made-up copied pair twice, run at the scope of 2027-01-01. `--cache-ttl`, the failure census and the stage-economics feed read the same listing, read from the source. The agent copies still stand at 22, each pair byte for byte the same. The top-level pair shares 30 message ids and is not byte-identical, so a test on bytes does not reach it. The task join is not affected, since a key reaches one copy.

**Deliverable:** debt: the shared transcript scan keeps one of two transcripts of one agent id with the same bytes and prints how many it left out, with a copied pair as its case. It drops byte-identical agent copies only (lead decision, 2027-01-01). The top-level pair is [top-level-session-price](#top-level-session-price)'s, whose report would count it twice. The release declaration is a behavior, changed: the arms that read every transcript leave the copies out, so their figures can fall.

**Cost while deferred:** a project-wide spend or compaction figure is too high by each copy. A quarter of a build session, inferred. Filed 2026-12-25 by bounded-wait-pass' close from its inbox bullet; not fixed at the drain, since it moves four arms' figures. Owner lookup: `copied session`, `transcript scan` in this file and the disposed-findings record, none; owner drift-kit/SPEC.md §The stage-economics meter.

## Deferred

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

### docs-problem-examples

[not-icebox-eligible: 2026-12-06 carries the operator direction, 2026-12-06, in its body] [cost: event/low] [surface: docs]

Operator direction, 2026-12-06: the problem-and-probe framing release notes carry (installer/SPEC.md §The upgrade contract) extends to the public documentation, so a project considering adoption sees, per kit or feature, the problems it solves with an example, beside the probe a release note carries. Cut from problem-probe-pass' set by lead decision under the budget, not a ruling.

**Deliverable:** feature, design-pending: where each kit's or feature's problem statement and example live on the site (docs/site-architecture.md), which source owns them so a page and a note do not restate each other, and a check if one is owed. Suggested lead of a docs iteration next (lead decision, 2027-01-01).

**Cost while deferred:** an evaluator reads what each kit does, never which of its own problems it answers. About a build session, inferred. Filed 2026-12-06 by the lead after verdict-fidelity-pass' close. Owner lookup: `problem example` in this file and the disposed-findings record, none; owner docs/site-architecture.md.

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

### rewrite-containment

[cost: event/low] [surface: gate-sdk]

`rewrite::write_over` has no containment check, unlike the marker writers. A tracked file that is a symlink leading out of the repository is rewritten through the link, and a dangling baseline link created a file outside it at exit 0. Confirmed in scratch copies; the direct writes the function replaced followed the link too.

**Deliverable:** design-pending: rule whether an arm refuses a target that resolves outside the repository. If so (debt), the refusal lives in the one function, with a leading-out and a dangling case, and an exemption for a state file another repository holds by designation.

**Cost while deferred:** an arm can write outside the tree where the tree itself carries such a link. A fifth of a build session with the ruling, inferred. Filed 2026-12-25 by bounded-wait-pass' close from its inbox bullet; not fixed at the drain, since it is a new refusal with a design choice. Owner lookup: `write_over`, `containment` in this file and the disposed-findings record, none; owner gate-sdk/SPEC.md §The bin/-tool contract.

### unowned-project-directory

[cost: event/low] [surface: canon-kit]

A designated project directory with no repository of its own, inside an enclosing repository, takes that repository as the queue's holder. Its unrelated amendments are then judged and can red the project's checks, and a directory there that cannot be opened refuses at exit 3. `check-amendment-queue` and `check-amendment-update-target` read them already; `check-amendment-retired-spelling`, `check-spec-embedded-source` and assertions C, D and E of `check-stage-entry` do since bounded-wait-pass.

**Deliverable:** design-pending: rule whether they are read at all. One option holds the found repository to one that tracks the queue or some file of the project. It changes two gates for a layout they judged before, and a new, untracked queue loses its repository.

**Cost while deferred:** such a project meets findings it cannot own. The way out is `git init` in its directory with its files committed there, which the release declarations state. A quarter of a build session with the ruling, inferred. Filed 2026-12-25 by bounded-wait-pass' close from its inbox bullet. Owner lookup: `enclosing`, `git init` in this file and the disposed-findings record, none; owner gate-sdk/SPEC.md §Layout and configuration.

### interrupt-grace-knob

[cost: event/low] [surface: gate-sdk]

`CAUGHT_GRACE` (native/src/proc.rs) fixes at two seconds the time a consumer command has between an interrupted arm's signal and the kill. gate-sdk/SPEC.md §The program roster states the value with no reason and no knob. A command that needs longer to clean up is killed part way. The foreign run's like delay is a knob, `DELEGATION_KIT_FOREIGN_KILL_GRACE`.

**Deliverable:** debt: a knob of gate-sdk, `GATE_SDK_INTERRUPT_GRACE`, default 2, read where the constant is, with `0` for a kill at once. `EVIDENCE_KIT_MUTATION_CMD` keeps its kill at once. Rule in the same unit the stop's own grace, `STALL_GRACE` (native/src/runner.rs): 30 seconds, since v0.115.0 the bound on any signalled battery, and 35 on a validate suite run alone, with no knob for either.

**Cost while deferred:** an adopter's slow cleanup is cut short, with no way to lengthen it. None has reported it. A tenth of a build session, inferred. Filed 2026-12-26 at bounded-wait-pass' close from the baked-calibration audit (doctrine-kit/DOCTRINE.md, *Policy-as-choice*). Owner lookup: `CAUGHT_GRACE`, `interrupt` in this file and the disposed-findings record, none; owner gate-sdk/SPEC.md §The program roster.

### pooled-run-evidence

[cost: event/low] [surface: evidence-kit]

A validate run prints no wall time per suite, so what a side-by-side run saved, and which suite ran beside which, is worked out by hand from the times of its log files. This repo's roster also puts `native_crate` last, so on a clean run at two jobs it ran beside another suite for seconds and then alone. Its timing-dependent tests are not yet shown to hold under that load, and a green pooled run is no evidence of it either way.

**Deliverable:** feature, design-pending: each suite's verdict line, or a line of its own, gives the suite's wall time and, in a pooled run, when it started. With that, the roster here (scripts/evidence-config.knobs) is ordered so `native_crate` shares its run with a long suite, and one validate is read for it.

**Cost while deferred:** a change to the pool is judged on a run's total alone. A fifth of a build session, inferred. Filed 2026-12-26 at guard-spelling-pass' close from two inbox bullets. Owner lookup: `wall time`, `native_crate` in this file and the disposed-findings record: the iceboxed [validate-suite-wall-clock-unowned](#validate-suite-wall-clock-unowned) asks that a suite's total have an owner, and the 2026-11-15 record is a path remap; owner evidence-kit/SPEC.md §bin/run-validate.sh.

### read-ground-line-pin

[cost: event/low] [surface: gate-sdk]

A `?` read ground names the line of the walk it stands for, `<class>@<path>:<line>`, so a row added above that line by an unrelated unit reds the crate's locator test. In a side-by-side build the pinned file sat in another lane.

**Deliverable:** design-pending: rule whether a ground names the calling function in place of the line. The locator assertion then has to find one walk in that function, and a function holding two needs an answer. gate-sdk/SPEC.md §check-reads-couples owns the grammar.

**Cost while deferred:** an unrelated edit pays one red crate test and a repin. A fifth of a build session, inferred. Filed 2026-12-27 at docs-reader-pass' close from its inbox bullet, not fixed at the drain: the grammar is a stated contract with a parser and an assertion over every site. Owner lookup: `read ground`, `locator` in this file and the disposed-findings record, none; owner that section.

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

