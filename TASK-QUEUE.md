# TASK-QUEUE.md — Checkwright work queue

## Iteration: guard-spelling-pass

  **Set record**

  **The unit set (2026-12-26, scope's composition under the lead's undirected dispatch):** eleven units. Debt promoted here: `banner-assigning-printf`, `confined-function-definition`, `untrusted-bundle-spellings`, `subdirectory-path-advice`, `knob-prefix-empty-remedy`, `door-root-coverage` and `killed-test-scratch`. For spec to author and promote: `remote-copy-operand`, `confined-read-alone`, `page-length-exclusion-report` and `validate-pool-jobs`.

  **Spec rulings landed (2026-12-26, spec):** `validate-pool-jobs` takes a jobs option, two knobs that leave the default run as it is, and the second lane by hand is not built. The grounds are its amendment's stage decisions. The seven debt entries are buildable as written, two of them tightened: `confined-function-definition` and `subdirectory-path-advice`.

  **Spec rulings owed (2026-12-26, scope):** the first three features carry their contract in their entries, settled with the adopter asks. `validate-pool-jobs` is open design: whether `--run-validate` takes a jobs option or the local binding names a second lane. The ruling says which suites may run beside each other over one tree, scratch directory and crate build, what bounds the load on the host, and how the manifest's roster order, the lock, the pre-hook, a time budget and a flake re-run hold when two suites run at once. No suite is dropped or run less often. Where no reading keeps the evidence contract, the jobs option stays out and the local route alone is built.

  **Build order (2026-12-26, scope):** the confinement batch takes `banner-assigning-printf`, `confined-function-definition`, `confined-read-alone`, then `remote-copy-operand`. The second guard batch follows it, since `untrusted-bundle-spellings` edits the reader source `remote-copy-operand` reuses and wants the first unit's read of `printf -v`; `subdirectory-path-advice`, `knob-prefix-empty-remedy` and `door-root-coverage` ride with it. `validate-pool-jobs`, `page-length-exclusion-report` and `killed-test-scratch` make the third, sharing no rule source with the guard batches. Every batch writes the release declarations and rebuilds the crate, so one commits at a time.

  **Cut (2026-12-26, scope):** `docs-reader-measure`, a measure to design and then a rewrite decided on its numbers, better led by an iteration of its own; `interpreter-option-tables`, a ruling first, and a merge can move verdicts this set is moving; `queue-kpi-holder`, `held-walk-helper`, `interrupt-grace-knob`, `lzma-dictionary-sizes`, `stopped-battery-children`, `copied-session-transcripts`, `rewrite-containment`, `unowned-project-directory` and `header-reset-arm`, each a further surface while the set is past the floor. Every other deferred entry is a design, a survey or a session of its own, or waits on a host, an upstream, the operator or an adopter's trigger.

  **Seam (2026-12-26, scope):** all eleven are kit mechanism or the crate's own tests, save the local route of `validate-pool-jobs`, which stays in untracked config. `page-length-exclusion-report` adds a setting that is off by default, and `validate-pool-jobs` may add one. No adopter's name or number enters tracked text.

  **Composition (2026-12-26, scope):** bundled — banner-assigning-printf, confined-function-definition, untrusted-bundle-spellings, subdirectory-path-advice, knob-prefix-empty-remedy, door-root-coverage, remote-copy-operand, confined-read-alone (guard-kit); validate-pool-jobs (evidence-kit), page-length-exclusion-report (canon-kit) and killed-test-scratch (native) join to share the fixed cost; drain 11 against inflow 9.6; fixed 45.95 per-unit 5.64 floor break-even (9).

  **Supersession (2026-12-26, scope):** confined-read-alone — reshaped by confined-function-definition: its message fires where a read would be admitted alone, which that entry narrows, so the definition lands first. untrusted-bundle-spellings — reshaped by banner-assigning-printf: both read a `printf -v`, so one read serves the two.

  **Push need (2026-12-26, inside the budget):** 1 against 1 to 3 — the closing push only; a release tag and its pin-moving commit add their own.

---

## New Features

### confined-read-alone

[spec: guard-kit/SPEC-confined-read-alone.md]

Rule `worktree_confinement` refuses an admitted main-checkout read that stands beside an unrelated statement, with about 2,000 characters whose usable route comes near the end.

**Deliverable:** feature, accepted reshaped from an adopter's ask, a refusal text alone:

- The verdict stays, since an earlier statement can change what a roster name runs, a ground guard-kit/SPEC.md gains.
- A short message with no roster fires where the statements naming the main checkout would be admitted alone and the refusal is owed only to statements naming no main-checkout path. It says to issue the read as its own call.
- Statements split at `;`, `&&`, `||` and a newline, never at a pipe.
- Every other refusal keeps the general message, and no knob is added.

**Cost while deferred:** a confined session reads a long refusal to find a one-line answer. A fifth of a build session, inferred. Filed 2026-12-25 by bounded-wait-pass' close from its inbox bullet; kept out of the release by a lead decision, 2026-12-25. Owner lookup: `confined-read`, `main-checkout read` in this file and the disposed-findings record, none; the 2026-12-21 record on `GUARD_KIT_NONPATH_ARGS` is about operands that name no path and is no ground against it; owner guard-kit/SPEC.md §The generic ruleset.

### remote-copy-operand

[spec: guard-kit/SPEC-remote-copy-operand.md]

Rule `worktree_confinement` joins a remote `rsync` or `scp` operand to the working directory and refuses it as a main-checkout path: `rsync -a host:/abs/b <root>/` is blocked though its source is on another host.

**Deliverable:** feature, an adopter's ask, accepted reshaped. The contract:

- Behind the wrappers the `ssh` walk strips, a word with a colon before its first slash is remote, as source and as destination.
- A word opening with a colon, a rooted Windows drive path, an option's value and the word behind an option the table does not know stay local.
- In a call holding a remote operand every local operand is judged as a path whatever its shape, a bare name and `.` included. Otherwise `rsync host:/x .` becomes an unrefused write.
- The option table in native/src/guard/untrusted.rs is reused, and no knob is added. A loopback host is a stated limit.
- Both directions are declared, with fixtures in guard-kit/gate-tests/worktree-confinement.test.sh. One sets a prefix in `GUARD_KIT_UNTRUSTED_PREFIXES` and a declared root, and copies a remote bundle source into the root: it falls through this rule and `untrusted_bundle_read` alike.

**Cost while deferred:** a confined session cannot copy from another host by the plain spelling. A stopgap for it is refused as well where the source is an untrusted download, so that copy waits on this entry. A third of a build session, inferred. Filed 2026-12-25 by bounded-wait-pass' close from its inbox bullet; not landed at the drain because it moves verdicts in both directions (the close binding). Owner lookup: `rsync`, `scp` in this file, none; the disposed 2026-12-21 record on `GUARD_KIT_NONPATH_ARGS` is no ground against it, since that knob does not match behind an option word and for `scp` admits a local source in the main checkout; owner guard-kit/SPEC.md §The generic ruleset.

### validate-pool-jobs

[spec: evidence-kit/SPEC-validate-pool-jobs.md] [recurrence: 2026-12-25]

`--run-validate`, about 75 minutes with the projection witness its longest leg, runs on the session host, while the native builds already go to the machine's pool nodes through the untracked entry point native-build-pool-jobs landed.

**Deliverable:** `--run-validate` runs side by side the suites the project names as independent, at most a set number at once, every suite still run and the default as today. The contract is the amendment's. Sending the whole run through that same untracked entry point stays a local route: the binding lives in local config only, and no tracked text names it.

**Measured 2026-12-25** on a shared 16-core Linux host, from the per-suite logs' times: projection_witness about 23 minutes, consumer_smoke about 18, installer_smoke 5. So time projection_witness first. A second lane by hand works: a temporary worktree of the same commit with its own evidence overlay, then `--import-gate-run`. Its lines read `origin=imported`, and the scripts suite fails there, since check-crate-arms' fixture cases refuse a linked worktree with no green record.

**Cost while deferred:** each validate competes with the host's priority service for over an hour, softened by `nice` and `ionice`. Half a session, the filer's estimate. Filed 2026-12-20 by guard-adopter-pass' close from its inbox bullet. Whether a tracked surface must change is inferred: none, as for native-build-pool-jobs. Owner lookup: `pool`, `run-validate` in this file and the disposed-findings record, none live; owner the local ops runbook.

### page-length-exclusion-report

[spec: canon-kit/SPEC-page-length-exclusion-report.md]

A green `check-docs-page-length` names neither the pages `CANON_KIT_PAGE_LENGTH_EXCLUDE` drops nor the published pages no pattern matches, and an exclusion meant for one rewrite never ends.

**Deliverable:** feature, an adopter's ask, accepted (lead decision, 2026-12-25), one unit:

- The clean line counts the dropped pages and the unmatched published ones, and names the longest of each with its words.
- Under a setting that is off by default, an exclude entry whose matched pages are all within the bound is a finding naming the entry.
- An entry bound `permanent:<reason>` is never judged, which needs a binding reader. An entry matching nothing is only counted, and a bound of `off` asserts nothing.

**Cost while deferred:** a long page can hide behind an old exclusion. A third of a build session, inferred. Filed 2026-12-25 by bounded-wait-pass' close from its inbox bullet. Owner lookup: `page-length`, `PAGE_LENGTH_EXCLUDE` in this file and the disposed-findings record, none; owner canon-kit/SPEC.md §check-docs-page-length.

## Technical Debt

### banner-assigning-printf

`is_banner` (native/src/guard/rules/mod.rs) reads only the command word, so a `printf -v`, which assigns a shell variable, counts as a banner that does nothing. Rule `ro_pipeline` then grants `printf -v PATH .tmp/bin; ls docs`, in which the second statement no longer runs the `ls` it names. Reproduced with `--guard-verdict` on 2026-12-25; the released v0.107.0 gives the same verdict, so no release since made it worse.

**Deliverable:** debt: a `printf` carrying `-v`, apart or glued, is no banner wherever `is_banner` is read. Rows: `printf -v PATH d; ls docs` and `printf -vPATH d; ls docs` are not allowed, `printf x; ls docs` still is, and the same prefix before a main-checkout read is refused by rule `worktree_confinement`. A declaration goes with it.

**Trigger:** the next scope entry; first candidate, one verdict here being a wrong grant.

**Cost while deferred:** a call the harness should ask about is granted unasked. A tenth of a build session, inferred. Filed 2026-12-25 by bounded-wait-pass' close from its inbox bullet, not fixed at the drain because the fix moves a verdict from allow to fall-through (the close binding). Owner lookup: `is_banner`, `printf -v` in this file and the disposed-findings record, none; owner guard-kit/SPEC.md §The generic ruleset.

### confined-function-definition

Rule `worktree_confinement` reads a function definition named for a roster reader as that reader. From a linked worktree, `ls () ( rm <main>/docs/a.md ); ls x` falls through where the plain `rm` is blocked, and `find ()` does the same. Reproduced on 2026-12-25; the released v0.107.0 gives the same verdict, so no release since made it worse.

**Deliverable:** debt: a statement whose command word is followed by unquoted parentheses is withheld from the admitted reads, and `find <main> \( … \)` stays admitted. The test keys on the parentheses and not on the body: the present definition reader sees only a `{` or `(` body, so `ls () [[ -f <main>/docs/a.md ]]` and a `(( … ))` body fall through too. It stands before the banner skip, so a definition named `echo` is covered. Rows for the definitions, both further bodies and the `find` group in guard-kit/gate-tests/worktree-confinement.test.sh, with a declaration.

**Trigger:** the next scope entry; first candidate, beside [banner-assigning-printf](#banner-assigning-printf).

**Cost while deferred:** a write into the main checkout passes the confinement in that one shape. A tenth of a build session, inferred. Filed 2026-12-25 by bounded-wait-pass' close from its inbox bullet, not fixed at the drain because the fix moves a verdict from fall-through to block (the close binding). Owner lookup: `function definition`, `worktree_confinement` in this file and the disposed-findings record, none live; owner guard-kit/SPEC.md §The generic ruleset.

### untrusted-bundle-spellings

Rule `untrusted_bundle_read` still passes three sorts of spelling, all probed 2026-12-25 from a home directory holding the default root. The first is an option value glued to a short option of a reader other than `xargs`, as in `grep -f<path> /etc/x`, since the word test looks for a path at the word's start or behind `=`. The second is a loader variable set to a relative directory in a form the assignment read does not know: `printf -v PATH <dir>`, `read PATH <<< <dir>`, `env -S 'PATH=<dir> make'`, an array assignment before it, and an `eval` of the assignment. The third is a relative here-string path under `xargs`, for a reader and for `find` alike. Beside them, a handler whose destination is the session's own output passes: `cp <bundle file> /dev/stdout` is allowed under the shipped roster, probed 2026-12-26, though the file's bytes return to the session.

**Deliverable:** debt: the loader forms and the here-string are read in `loader_hit` and the feed read (native/src/guard/rules/bundle.rs), with rows beside `bundle-loader-env` in guard-kit/gate-tests/payload-cwd-readers.test.sh. The glued value changes the word read of every reader, so it needs a replay of past commands first. A copy or move whose destination is a standard stream's device path is refused as a read. A declaration goes with each.

**Cost while deferred:** a downloaded file reaches a reader unwarned in those spellings. Half a build session with the replay, inferred. Filed 2026-12-25 by bounded-wait-pass' close from two of its inbox bullets, the output case on 2026-12-26 from the review of its debt fixes; not fixed at the drain because each fix moves a verdict from fall-through to block (the close binding). Owner lookup: `untrusted_bundle_read`, `loader_hit` in this file and the disposed-findings record: [powershell-untrusted-reach](#powershell-untrusted-reach) is the PowerShell arm alone, and the 2026-12-04 record is an interpreter's heredoc; owner guard-kit/SPEC.md §The rule roster.

### subdirectory-path-advice

Rules `abs_script` and `abs_prefix` say the working directory is the repository root and advise the repo-relative path. From a subdirectory of the main checkout that path does not resolve, and the command exits 127. Probed on v0.107.0 and on this tree.

**Deliverable:** debt: the advice and the rewrite give the path relative to the session's working directory, or keep the absolute one where none is shorter, with a row from a subdirectory for each rule. The rewrite, a grant, attaches only where the relative form would itself be granted; elsewhere the refusal names that form. At the root nothing changes.

**Cost while deferred:** a session in a subdirectory follows the advice into a failed call. A tenth of a build session, inferred. Filed 2026-12-25 by bounded-wait-pass' close from its inbox bullet, not fixed at the drain because the rewrite half moves what is granted (the close binding). Owner lookup: `abs_script`, `abs_prefix` in this file and the disposed-findings record, none; owner guard-kit/SPEC.md §The rule roster.

### knob-prefix-empty-remedy

A call that is `export <knob>=<value>` alone, giving a kit knob the value it already has, is told `Run it without the prefix:` followed by nothing, since the whole command is the prefix. The refusal is right and its remedy is empty. It stood so before bounded-wait-pass.

**Deliverable:** debt: where no command is left, the text says to drop the call, with a row beside the present ones. No verdict moves, so the texts' declaration alone goes with it.

**Cost while deferred:** a session reads a remedy with nothing in it and tries again. A twentieth of a build session, inferred. Filed 2026-12-26 at bounded-wait-pass' close from the review of its debt fixes. Owner lookup: `without the prefix`, `prefix` in this file and the disposed-findings record, none on this; owner guard-kit/SPEC.md §The rule roster.

### door-root-coverage

Two entries of `GUARD_KIT_DOOR_ROOTS` answer badly, both from before bounded-wait-pass. A directory whose tracked members all fall under the prune, such as the parent of a `gate-tests/`, passes with nothing swept, though one with no tracked member is refused. A directory that holds a submodule beside its own files exits 3, since the submodule's own entry is read as an unreadable file.

**Deliverable:** debt: `check-door-binding` refuses an entry whose members are all pruned, as it refuses an empty one, and leaves a submodule's entry out of the member list. Cases go in guard-kit/gate-tests/door-binding-corpus.test.sh, and a declaration with each.

**Cost while deferred:** the first reads as clean over an entry it never judged, and the second stops a consumer from listing a directory that holds a submodule. A tenth of a build session, inferred. Filed 2026-12-26 at bounded-wait-pass' close from the review of its debt fixes. Owner lookup: `DOOR_ROOTS`, `door-binding` in this file and the disposed-findings record, none on this; owner guard-kit/SPEC.md §check-door-binding.

### killed-test-scratch

A crate test run killed before its tests end leaves each running test's scratch directory in the system temp dir: `scratch::temp` (native/src/scratch.rs) removes a directory when its guard drops, which a killed process never does. Ten `checkwright-installer-commit-<pid>-<case>` directories of one dead pid, dated 2026-12-24 and written by native/tests/installer_commit.rs, stood there at this close. That the run was killed is inferred from the one pid and from ten of its cases standing half done.

**Deliverable:** debt: the guard names its directories so that a later test run can remove a dead pid's, or gate-sdk/SPEC.md §check-crate-arms states the limit and the sweep.

**Cost while deferred:** a killed run leaves some 45 MB a case, each holding a copy of the binary, and the ten hold 457 MB, which nothing removes. A tenth of a build session, inferred. Filed 2026-12-25 at bounded-wait-pass' close, on finding the ten. Owner lookup: `scratch::temp`, `temp dir` in this file and the disposed-findings record, none; owner gate-sdk/SPEC.md §check-crate-arms.

## Deferred

### consumer-ranked-guard-digest

[cost: event/low] [surface: guard-kit]

`--emit guard-primer` prints the kit's own ranking of the most-hit refusals, the same rows in every tree. In adopter sessions a guard rule set too long to act on was learned only from refusals. Split from `context-load-checks`' deliverable (f) at context-reach-pass' scope (lead decision, 2026-12-21); the carrier half shipped with the parent.

**Deliverable:** feature, design-pending: a digest ranked from the consumer's own refusal record, generated and freshness-gated, beside the kit ranking.

**Cost while deferred:** a session meets the guard rules its tree refuses most only at the refusal, paid at the first hit after each session start or compaction. Half to one build session with a spec ruling, inferred. Filed 2026-12-21 at scope, split from its parent. Owner lookup: `guard-primer` in this file and the disposed-findings record, the parent alone; owner guard-kit/SPEC.md §guard-primer.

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

**Cost while deferred:** an adopter on Windows with both a chained tool and config-defined hooks pays a second run of those hooks, and a hook that is not idempotent acts twice. Half a build session, inferred. Filed 2026-12-17 by hook-loop-adopter-pass' close from its inbox bullet; distinct from `install-hooks-chain-loop`, which ended the chain's re-entry into itself. Owner lookup: `git hook run`, `config-defined` in this file and the disposed-findings record, none live; owner gate-sdk/SPEC.md §git-hook. **Trigger:** a Windows host to reproduce it on.

### suite-reuse-module-reach

[cost: event/low] [surface: evidence-kit]

A reach for `--run-validate`'s reuse read derived from the gate binary crate's module edges, so a fix touching only a leaf module spares every suite that cannot reach it. Split from `suite-reuse-reach` at spec, which ships the declared path reach alone.

**Deliverable:** feature, design-pending: a sound per-suite module reach. A probe at spec over the last 260 fix commits: 133 touch only leaf modules under the crate's gates, emit, hook, guard and installer trees, the reruns this would spare.

**Not built, re-classed from the iteration class (lead decision, 2026-12-24):** the saving is small against the work.
- Measured from the history: 11 of the last 18 closes carried a native fix.
- Estimated: in about 5 of the 18, every native fix sat in a leaf module, judged by directory and not by module edges.
- Estimated: at most about 5 minutes saved per iteration, that share of the 17-minute rerun below, a figure carried from the filing and not re-timed.

**Cost while deferred:** a leaf-module fix after a full pass reruns about 17 minutes of suites, paid at close. The cost of the work is its soundness: a textual closure over `use`, `crate::` and `super::` edges misses an `impl` block, which may sit in any module and is reached by method resolution with no path naming it, so a derived reach would reuse a suite over changed behaviour. Closing that needs name resolution rather than a text walk, one to two build sessions and a spec ruling, inferred. Filed 2026-12-21 at spec, split from its parent on the lead's ruling. Owner lookup: `reach`, `module edge` and `REUSE_REACH` in the queue and the disposed-findings record, none beyond its parent; owner evidence-kit/SPEC.md §bin/run-validate.sh.

### valve-reader-code-span-sweep

[cost: event/low] [surface: canon-kit]

`valve-token-inline-code` moved the shared valve reader to the code-span rule, so a valve token in inline code on markdown is a mention. Readers outside it still take a token anywhere on a line. The five gates on the shared exempt window, `valve_lines` and `valve_windows` in `native/src/gates/task_path_claim.rs` (`check-md-line-width`, `check-duplicate-text`, `check-command-liveness`, `check-supersession`, `check-authority-claim`), read whole lines. The substring readers are the `walk_prose` valves, `manifest_count`'s exempts, the amendment gates, `unmarked_claim`, `queue_slug_liveness` and `docs_link_convention`.

**Deliverable:** debt: thread the file kind (`spec::ValveText`) through `valve_lines` and `valve_windows`, then move each substring reader onto the shared reader; each gate takes a unit case and a New and tightened gates declaration.

**Cost while deferred:** a line documenting one of these valves exempts itself, small per gate. About a build session across the readers, inferred. Filed 2026-12-19 by adopter-defect-pass' close from its inbox bullet, the part kept out of `valve-token-inline-code` (lead decision, 2026-12-18). Not fixed at the drain: it tightens eleven readers, each with its own declaration. Owner lookup: `valve_lines`, `valve_windows`, `ValveText` in this file and the disposed-findings record, none live; owner canon-kit/SPEC.md §The shared spec adapters.

### header-reset-arm

[cost: event/low] [surface: lifecycle-kit]

Close's drain truncates the gap inbox to its `# contract:` header by hand, a head to scratch and a copy back; the manual-operation meter ranked that key in close and scope across two iterations. The release declarations take the same reset at the tag.

**Deliverable:** feature, design-pending: an arm resetting a tracked header-led surface to its header, reusing the truncation `--enter-stage` applies to the `LIFECYCLE_KIT_BOUNDARY_TRUNCATE` members; the drain and tag steps cite it.

**Cost while deferred:** a mistyped truncation can drop a bullet filed mid-drain, and each drain spends a hand step. A tenth of a build session, the filer's estimate. Filed 2026-12-20 by adopter-backlog-pass' close from its inbox bullet. Owner lookup: `truncat`, `head >` in this file and the disposed-findings record, none live; owner lifecycle-kit/SPEC.md §The committed gap inbox.

### split-layout-subject-start

[cost: event/low] [surface: lifecycle-kit]

Under a second-repository designation, subject-side readers of the iteration start read no start: the state file stamps the head of the repository holding it (`enter_stage::head_of`), and the always-loaded growth, `--run-validate`'s mutation since commit and the drift report's `DRIFT_KIT_ITERATION_START` resolve that commit in the subject tree, where it names nothing. Holder-side readers resolve it in the holder. Shipped with gate-sdk/SPEC.md §Layout and configuration's honest limit (lead decision, 2026-12-22, B3c escalation Q2, option (c)); a stamp-grammar change is a later spec's envelope change.

**Deliverable:** feature, design-pending: stamp both heads, or record the subject head at entry, changing the stamp grammar (lifecycle-kit/SPEC.md §The stamp protocol); then enter-stage, the stamp parser and the three readers. With it, `since_commit` (`native/src/gates/test_control.rs`) becomes the one start reader for the baseline and the mutation spawn; handing it the holder's start alone would give the mutation spawn a commit the subject tree does not hold (audit bullet of 2026-12-22, designation-homes-pass' close, merged at scope).

**Cost while deferred:** a split-layout adopter's growth, mutation and drift reads degrade to their no-start branch. One spec amendment plus a build batch, the filer's estimate. Filed 2026-12-22 by designation-homes-pass' close from its inbox bullet; re-verified by reading the honest limit in gate-sdk/SPEC.md §Layout and configuration. Owner lookup: `head_of`, `subject head`, `iteration start` in this file and the disposed-findings record, none; owner lifecycle-kit/SPEC.md §The stamp protocol.

### reach-outside-member

[cost: event/low] [surface: evidence-kit]

A changed file under another workspace member, read by a test of a refined member, is neither named by the reach document nor flagged unscoped, so a stack merged under `--scoped-refined` can land it untested. evidence-kit/SPEC.md §The test-scope plan states it as an honest limit.

**Deliverable:** feature: a reach document may name a path outside its member.

**Trigger:** an adopter asks for it or meets it.

**Cost while deferred:** a reader across members goes unrun under that option alone; the whole-package form is unchanged. A quarter of a build session, inferred. Filed 2026-12-23 by handler-operands-pass' close from its inbox bullet; re-verified by reading the honest limit. Not fixed at the drain: it widens a document contract. Owner lookup: `reach document`, `scoped-refined` in this file and the disposed-findings record, none; owner evidence-kit/SPEC.md §The test-scope plan.

### baked-arm-bounds

[cost: event/low] [surface: context-kit]

Four bounds move an answer, and no knob sets them. `--clear-verdict` reads no where a consumer's state command prints past 4,000 bytes or runs past 30 seconds, and a handover note past 2,000 bytes is refused; context-kit/SPEC.md states these with no ground. `check-path-dialect` follows a value through 8 names (`DEPTH`, native/src/test_paths.rs) before leaving it unread, which gate-sdk/SPEC.md does not state.

**Deliverable:** design-pending: for each, a ground beside the number (debt) or a knob holding today's value (feature). It also rules whether the baked-calibration audit row, which covers gates and templates, reaches an arm whose bound moves an answer.

**Cost while deferred:** a consumer past a bound is refused with no way through and no reason given. A quarter of a build session, inferred. Filed 2026-12-23 at scope from an inbox bullet of that day, session-handover-pass' close; re-verified by reading both SPECs. Owner lookup: `baked`, `DEPTH` in this file and the disposed-findings record, none; owners context-kit/SPEC.md and gate-sdk/SPEC.md §check-path-dialect.

### agent-brief-fit

[cost: event/low] [surface: context-kit]

Agent and command files carry rules their reader never uses, or lack one it needs. The placement pass of 2026-12-23 named these:

- The Committing carry reaches audit-sweep and adopter-ask-judge, which never commit, since `CONTEXT_KIT_CARRY_ROLES` takes no agent type.
- adopter-ask-judge states a measure and lacks the shell-append rule.
- edit-sweep cites a template it does not load.
- The check-once rule sits in the lead binding alone.
- The lead template states one stage-session rule twice.
- The account step, the metering chain and the stage templates' first step each have twins.

**Deliverable:** design-pending: an agent-type value for the carry-roles knob (feature), and each other piece moved to its reader or ruled to stay (debt).

**Cost while deferred:** two agent types load a rule they cannot use at every dispatch, and the twins can drift apart. A third of a build session with a spec ruling, inferred. Filed 2026-12-23 at scope from an inbox bullet of that day, session-handover-pass' close; the first is re-verified by reading the knob and the third by reading the definition, the rest being the filer's. Owner lookup: `CARRY_ROLES`, `edit-sweep` in this file and the disposed-findings record, none; owner context-kit/SPEC.md §The carried rules.

### release-channel-derived

[cost: event/low] [surface: installer]

The release channel follows from the version line, yet it is written by hand on two surfaces, `docs/maintenance.md` and the `--prerelease` flag in `publish.yml`, and `check-release-channel-parity` holds the two together.

**Deliverable:** design-pending, debt: rule whether the workflow derives the flag from the tag's major and the page states the rule instead of a value. If so, the gate, its fixtures and invariants A and B go, monitor invariant C stays, and the newest-tag reader `check-install-pin` shares gets a home of its own.

**Cost while deferred:** one own gate kept for a value a step could derive, and a hand edit at v1.0.0. A third of a build session with a spec ruling, inferred. Filed 2026-12-24 at close from a finding of the first gate-retirement sweep; re-verified by reading the section, the workflow step and the reader's import. Owner lookup: `channel`, `prerelease` in this file and the disposed-findings record, none live; owner installer/SPEC.md §The release channel.

### copied-session-transcripts

[cost: event/low] [surface: drift-kit]

The harness can copy a session whole into a second session id, its subagent transcripts byte for byte the same, and an arm that reads every transcript counts each record again. 22 such agent transcripts and one top-level pair were found on this project by their shared message ids. From the shared listing, `--cache-ttl`, `--emit compaction-census --all`, the failure census and the stage-economics feed all add both copies; that is inferred, and none was run over a copied pair. The task join is not affected, since a key reaches one copy.

**Deliverable:** debt: the shared transcript scan keeps one of two transcripts of one agent id with the same bytes and prints how many it left out, with a copied pair as its case. The top-level pair is ruled with it.

**Cost while deferred:** a project-wide spend or compaction figure is too high by each copy. A quarter of a build session, inferred. Filed 2026-12-25 by bounded-wait-pass' close from its inbox bullet; not fixed at the drain, since it moves four arms' figures. Owner lookup: `copied session`, `transcript scan` in this file and the disposed-findings record, none; owner drift-kit/SPEC.md §The stage-economics meter.

### rewrite-containment

[cost: event/low] [surface: gate-sdk]

`rewrite::write_over` has no containment check, unlike the marker writers. A tracked file that is a symlink leading out of the repository is rewritten through the link, and a dangling baseline link created a file outside it at exit 0. Confirmed in scratch copies; the direct writes the function replaced followed the link too.

**Deliverable:** design-pending: rule whether an arm refuses a target that resolves outside the repository. If so (debt), the refusal lives in the one function, with a leading-out and a dangling case, and an exemption for a state file another repository holds by designation.

**Cost while deferred:** an arm can write outside the tree where the tree itself carries such a link. A fifth of a build session with the ruling, inferred. Filed 2026-12-25 by bounded-wait-pass' close from its inbox bullet; not fixed at the drain, since it is a new refusal with a design choice. Owner lookup: `write_over`, `containment` in this file and the disposed-findings record, none; owner gate-sdk/SPEC.md §The bin/-tool contract.

### stopped-battery-children

[cost: event/low] [surface: gate-sdk]

A battery stopped from outside leaves the gate it is running alive. Probed once on Linux by the harness's task stop, whose signal was not read. The `--run` process ended and its `check-fence-run` child was still running over a minute later, reparented, in the battery's process group and writing under the dead run's scratch. gate-sdk/SPEC.md §run-gates states a killed run's leftover scratch and not the live gate. The record a stopped battery leaves names a dead pid, so the next battery or commit reads the tree as free while a gate still works on it.

**Deliverable:** debt: the runner catches the three signals as a bounded spawn does and stops its children, or the SPEC states the limit and the sweep by process group.

**Cost while deferred:** a stopped battery needs a hand sweep. A quarter of a build session, inferred. Filed 2026-12-25 by bounded-wait-pass' close from its inbox bullet; not fixed at the drain, since it changes how every battery ends. Owner lookup: `stopped battery`, `process group` in this file and the disposed-findings record, none; owner gate-sdk/SPEC.md §run-gates.

### unowned-project-directory

[cost: event/low] [surface: canon-kit]

A designated project directory with no repository of its own, inside an enclosing repository, takes that repository as the queue's holder. Its unrelated amendments are then judged and can red the project's checks, and a directory there that cannot be opened refuses at exit 3. `check-amendment-queue` and `check-amendment-update-target` read them already; `check-amendment-retired-spelling`, `check-spec-embedded-source` and assertions C, D and E of `check-stage-entry` do since bounded-wait-pass.

**Deliverable:** design-pending: rule whether they are read at all. One option holds the found repository to one that tracks the queue or some file of the project. It changes two gates for a layout they judged before, and a new, untracked queue loses its repository.

**Cost while deferred:** such a project meets findings it cannot own. The way out is `git init` in its directory with its files committed there, which the release declarations state. A quarter of a build session with the ruling, inferred. Filed 2026-12-25 by bounded-wait-pass' close from its inbox bullet. Owner lookup: `enclosing`, `git init` in this file and the disposed-findings record, none; owner gate-sdk/SPEC.md §Layout and configuration.

### docs-reader-measure

[cost: event/low] [surface: docs]

The docs are to be made measurably easier to use, decided on measured impact (operator direction, 2026-12-25, adopter-relayed): docs serve use, not design, in the fewest words, split into sub-pages, never repeating each other. Nothing measures today whether a reader gets an answer from them.

**Deliverable:** feature, design-pending, in two pieces. The first is a reader measure, run on the install path. It is an on-demand arm or template whose question set the consumer supplies, never a commit gate. Its method:

- A fresh reader gets only the docs and a fixed question set. The record holds the share answered correctly, confident wrong answers apart, the words read per correct answer and how often a SPEC was opened.
- A no-docs arm is required. Without it, an answer the reader gets right unaided is credited to the docs.
- The key is written from the tool's behaviour before any rewrite, and each answer in it is checked against the code before scoring: a first trial had a wrong key where the docs were right.
- The questions are ones the binary's own help cannot answer, best of the form "why does it refuse, and what is the way past". A first trial saw the docs' clearest gain there, and on many others only added reading cost. Some questions are held back.
- Scoring is blind, with the reader's sources masked. How a hedged answer scores is fixed before the arms are unmasked, since in a first trial that choice alone moved a result.
- Several runs are made and the spread recorded. With few runs per question, a difference of one answer is no finding.

The second is decided on those numbers: whether the on-site SPEC mirrors stay, leave navigation and search, or go.

A small trial outside this repo, with model readers, found that moving one subject onto its own short page made that subject's questions cheaper to answer, with as many right. It measured nothing about a word limit, so it supports a split by subject and not a cap (relayed by the lead, 2026-12-26).

**Cost while deferred:** a docs edit is judged by taste. One spec amendment plus a build batch, inferred. Filed 2026-12-25 by bounded-wait-pass' close from its inbox bullet and a lead decision on the method. Owner lookup: `reader measure`, `question set` in this file and the disposed-findings record, none; owner docs/site-architecture.md and context-kit/SPEC.md.

### queue-kpi-holder

[cost: event/low] [surface: drift-kit]

The KPIs `queue net delta` and `queue carry weight` name the queue to git as the knob resolves it (native/src/emit/kpi/queue_net_delta.rs), so an absolute path reaches `git show <rev>:<path>`. With the project designated to this tree's own toplevel, both print `n/a (queue absent at <start>)` where the undesignated report prints figures, run on this tree. gate-sdk/SPEC.md §Layout and configuration rules that the holder is asked and such a value folded before git is given it. The queue-flow arm and the statistics view do so.

**Deliverable:** debt: the reader resolves the path through `queue::held_in`, as those two do, with a case for a tree designated to itself. Where another repository holds the queue, the report's stated limit on the iteration start is unchanged.

**Cost while deferred:** a designated tree's report leaves out two figures it could print. A tenth of a build session, inferred. Filed 2026-12-26 at bounded-wait-pass' close from its code audit, off that audit's class. Owner lookup: `queue net delta`, `queue_net_delta` in this file and the disposed-findings record, none; owner drift-kit/SPEC.md §Bundled KPIs.

### interrupt-grace-knob

[cost: event/low] [surface: gate-sdk]

`CAUGHT_GRACE` (native/src/proc.rs) fixes at two seconds the time a consumer command has between an interrupted arm's signal and the kill. gate-sdk/SPEC.md §The program roster states the value with no reason and no knob. A command that needs longer to clean up is killed part way. The foreign run's like delay is a knob, `DELEGATION_KIT_FOREIGN_KILL_GRACE`.

**Deliverable:** debt: a knob of gate-sdk, `GATE_SDK_INTERRUPT_GRACE`, default 2, read where the constant is, with `0` for a kill at once. `EVIDENCE_KIT_MUTATION_CMD` keeps its kill at once.

**Cost while deferred:** an adopter's slow cleanup is cut short, with no way to lengthen it. None has reported it. A tenth of a build session, inferred. Filed 2026-12-26 at bounded-wait-pass' close from the baked-calibration audit (doctrine-kit/DOCTRINE.md, *Policy-as-choice*). Owner lookup: `CAUGHT_GRACE`, `interrupt` in this file and the disposed-findings record, none; owner gate-sdk/SPEC.md §The program roster.

### held-walk-helper

[cost: event/low] [surface: canon-kit]

Three readers each spell the walk of the subject and the queue holder's tree, where each walk leaves the other's tree to it: `amendments_held` in native/src/spec.rs, `live_tree` in native/src/gates/stage_entry.rs and the source walk of native/src/gates/spec_embedded_source.rs. They differ only in the finder they call.

**Deliverable:** debt: one helper in native/src/spec.rs owns the two prunes and takes the finder. The cases of the three readers stay as they are and hold the change.

**Cost while deferred:** a change to how the two walks share a nested tree is made three times, and one missed reader judges a file twice or not at all. A tenth of a build session, inferred. Filed 2026-12-26 at bounded-wait-pass' close from the refactor-opportunity audit. Owner lookup: `holder_prune`, `amendments_held` in this file and the disposed-findings record, none; owner canon-kit/SPEC.md §The shared spec adapters.

### interpreter-option-tables

[cost: event/low] [surface: guard-kit]

Two hand-kept tables say which options of an interpreter take a value or carry code: `INTERPRETERS` in native/src/emit/foreign_run.rs, which finds a script operand, and the per-language tables of rule `inline_eval` in native/src/guard/rules/tools.rs. They answer an unknown option differently, on purpose, and nothing holds the options both list to one reading.

**Deliverable:** design-pending: rule whether one module holds the option grammar and each walk keeps its own answer for an unknown option, or whether a crate test holds the two tables to agree where both list an option. The guard's cases pin its verdicts first, since a merge can move one.

**Cost while deferred:** an option one interpreter gains is taught to one table and missed in the other. A third of a build session with the ruling, inferred. Filed 2026-12-26 at bounded-wait-pass' close from the refactor-opportunity audit. Owner lookup: `INTERPRETERS`, `option table`, `inline_eval` in this file and the disposed-findings record, none on this; owners delegation-kit/SPEC.md §The foreign-vendor run and guard-kit/SPEC.md §The rule roster.

### lzma-dictionary-sizes

[cost: event/low] [surface: delegation-kit]

The outbound scan recognizes a raw `.lzma` file by its 13-byte header, and only for a dictionary size of 2^n or 2^n + 2^(n-1). A header with another whole number of MiB, such as 5, 7 or 10, is read as plain bytes, though a decoder accepts it. That some encoders write such headers is inferred. delegation-kit/SPEC.md §A caller-given workspace states the limit.

**Deliverable:** debt: the recognizer in native/src/gzip.rs takes a dictionary of a whole number of MiB too, with rows for 5 and 10 MiB, and the false hits are counted over a large set of ordinary files first. The SPEC's sentence and a declaration go with it.

**Cost while deferred:** a term inside such a file reaches the vendor unread. A tenth of a build session, inferred. Filed 2026-12-26 at bounded-wait-pass' close from the review of its debt fixes. Owner lookup: `lzma` in this file and the disposed-findings record, none open; owner delegation-kit/SPEC.md §A caller-given workspace.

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

