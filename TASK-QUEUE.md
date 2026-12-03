# TASK-QUEUE.md — Checkwright work queue

## Iteration: message-shape-pass

  The lifecycle-kit gates read this header's iteration name and the stage cursor — the last stamp in `.workflow/WORKFLOW-STATE.txt` (lifecycle-kit/SPEC.md §The state machine); queue-kit formalizes the queue format itself and gates this file. One iteration per hardening or roadmap unit; [docs/kits.md](docs/kits.md) maps the kits.

  **Set record**

  **The unit set (2026-12-03, scope, lead decision under the standing grant of adopter-requested features, not a ruling):** 15 units, the adopter asks first, one release. Three debts are promoted here; spec authors and promotes the twelve features: `check-text-shape-arm`, `commit-msg-historyless-records`, `commit-subject-width-only`, `commit-trailer-block-ban`, `tree-terms-prune-by-path`, `upgrade-impact-preview`, `runner-stall-bound`, `msg-patterns-exceptions-scopes`, `guard-grep-binary-count-advise`, `guard-untrusted-download-reads`, `guard-running-binary-overwrite` and `stage-map-unknown-refusal`. Spec designs one `# rule:` attribute syntax for `check-text-shape-arm` and `msg-patterns-exceptions-scopes`, and rules whether check-text's per-id max length carries the width-only case. The acceptance cases on `check-text-shape-arm` (no repo, no knob files, a smoke outside a clone; the 272-char title refused) and `upgrade-impact-preview` (the scratch worktree) are adopter-confirmed.

  **The build order (2026-12-03, lead decision):** each batch lands test- and doc-complete; spec authors in the same order. 1, message gates: `commit-subject-width-only`, `commit-trailer-block-ban`, `commit-msg-historyless-records`, then `msg-patterns-exceptions-scopes` and `check-text-shape-arm` on one grammar. 2, tree walk: `tree-terms-prune-by-path`, `walk-non-utf8-pruned-find`, `action-pinning-tab-comment`. 3, runner: `runner-stall-bound`. 4, guard: the three guard rules. 5, `upgrade-impact-preview`. 6, `task-economics-exit-contract`, `stage-map-unknown-refusal`.

  **The pushes (2026-12-03, scope, inside the budget):** push need 2 against 2. One build-end push serves `runner-stall-bound` alone, since spec's detection for `guard-running-binary-overwrite` reads no host state (the spec escalations record below); then the closing push.

  **The spec escalations (2026-12-03, spec, lead decision):** four answers. `guard-running-binary-overwrite`: refuse an in-place `cp`/`install` onto any existing executable regular file and steer to temp-then-`mv`, wider than running on the ground that the swap is correct either way, a consumer-selectable calibration with `off` among it. `guard-untrusted-download-reads`: the handler allowlist as authored, the own member and the two filed gaps stand. `upgrade-impact-preview`: a new `impact` verb taking `--target <unpacked package dir>`, `npx checkwright@X impact` documented as the short path; a hermetic synthetic target package for the fixture pair, and the adopter's v0.65.0 case a validate witness against the published Release tarball, digest-verified, the per-ref tag build the fallback. The scratch is a shared clone under a consumer-chosen location defaulting to `GATE_SDK_TMP_DIR`, removed on exit, its path printed on failure, the current battery's reds on the same tree subtracted; the lead tells the adopter the shared clone stands in for the worktree.

  **The roadmap (2026-12-03, lead, status quo pending the operator's word, not a ruling):** `next` stays empty and `backlog-verdict-plan-gate` untagged; close re-asks, the guard trio the candidate `next` line if it defers.

---

## New Features

### commit-subject-width-only

[spec: SPEC-subject-width-only.md]

`check-commit-subject` reds on the subject grammar before any width is judged, so a consumer not on conventional commits cannot hold widths. Adopter-asked, measured 15 of 300 subjects with a path or crate prefix such as `ci.sh: x`. Distinct from `commit-width-every-line`, which widened the width read and kept the grammar.

**Deliverable:** feature: a knob turning the subject grammar off while the width bounds hold, or a width-only gate.

**Cost while deferred:** such a consumer holds no width at all. About a third of a build session, inferred. Filed 2026-12-03 by adopter-retire-pass' close from a lead-filed adopter ask. Owner lookup: `check-commit-subject`, `width-only` in this file and the disposed-findings record, none; owner gate-sdk/SPEC.md §check-commit-subject.

### commit-trailer-block-ban

[spec: SPEC-trailer-block-ban.md]

Banning trailers needs each key listed as an anchored pattern, so `Reviewed-by: x` in a final block passes unless listed. Adopter-asked.

**Deliverable:** feature: an option that reds any trailer block in the git-interpret-trailers sense, with a permitted-key allowlist empty by default, in hook and range modes.

**Cost while deferred:** a trailer key nobody listed ships. About half a build session, inferred. Filed 2026-12-03 by adopter-retire-pass' close from a lead-filed adopter ask. Owner lookup: `trailer` in this file and the disposed-findings record, none; owner gate-sdk/SPEC.md §check-commit-msg.

### commit-msg-historyless-records

[spec: SPEC-message-records.md]

`check-commit-msg` and `check-commit-subject` judge only a hook message file or a `--range` git resolves, so a `--run` battery over a parentless or exported tree judges nothing. Adopter-asked. Distinct from [fixture-suites-never-run-history-less](#fixture-suites-never-run-history-less), which is about the fixture legs, not the message gates' corpus.

**Deliverable:** feature: a knob naming a host-written file of NUL-separated `<sha>` newline `<message>` records, read by both gates (the width-only form included) in a plain `--run`, records reported in the range mode's redacted form.

**Cost while deferred:** a host that exports trees before gating them checks no message. About half a build session, inferred. Filed 2026-12-03 by adopter-retire-pass' close from a lead-filed adopter ask. Owner lookup: `historyless`, `history-less`, `message records` in this file and the disposed-findings record, [fixture-suites-never-run-history-less](#fixture-suites-never-run-history-less) (distinct, above); owner gate-sdk/SPEC.md §check-commit-msg.

### msg-patterns-exceptions-scopes

[spec: SPEC-rule-attributes.md]

The msg-patterns lists are bare POSIX ERE, so an exception (a placeholder user, a synthetic UUID, an allowed org) cannot be expressed, and no pattern can be scoped to a file class such as markdown only. Adopter-asked; repro: a pattern banning a user-path shape that must allow one placeholder.

**Deliverable:** feature: a per-rule-id exception list and a per-id file-class scope, read by both `check-commit-msg` and `check-tree-terms`.

**Cost while deferred:** a consumer widens or drops a pattern to pass its placeholders. About one spec and one build batch, inferred. Filed 2026-12-03 by adopter-retire-pass' close from a lead-filed adopter ask. Owner lookup: `msg-patterns`, `exception`, `file class` in this file and the disposed-findings record, none; owner gate-sdk/SPEC.md §check-commit-msg.

### check-text-shape-arm

[spec: SPEC-check-text.md]

No arm judges arbitrary text (stdin or a file) against a shape list, so a caller outside any checkout has nothing to run. Two adopters asked; repro: rule title-shape, max 100, `^[a-z0-9-]+: [a-z]`, a 272-char input passes today.

**Deliverable:** feature: `check-text --shapes FILE --id ID`, the list its own file in the msg-patterns grammar (`# rule:` ids, POSIX ERE) plus a max length per id and a per-id allowed-uppercase term list; exit 0 pass, 1 `<id>: <why>`, 2 usage, 3 unreadable or malformed list; it runs with no repo and no knob files when the list is named (a smoke case outside a clone). A separate file from msg-patterns on polarity: a deny line's match is a leak, a shape line's non-match is a defect.

**Cost while deferred:** each adopter scripts its own title and body shape check. One spec and half a build session, inferred. Filed 2026-12-03 by adopter-retire-pass' close from a lead-filed adopter ask. Owner lookup: `check-text`, `shape list` in this file and the disposed-findings record, none; owner gate-sdk/SPEC.md §check-commit-msg.

### tree-terms-prune-by-path

[spec: SPEC-tree-terms-prune-paths.md]

`check-tree-terms` prunes by basename only (`GATE_SDK_PRUNE_DIRS`, `GATE_SDK_PRUNE_EXTRA_DIRS`), so a re-vendor commit adding a kit's own lines under its vendored directory fails a consumer deny term naming the kit product. Adopter-asked. Distinct from `tree-terms-range-mode`, which added the range scan this would apply in.

**Deliverable:** feature: a knob naming directories by repo path, applied in the tip scan and `--range`, with a fixture case.

**Cost while deferred:** a consumer drops the deny term or the vendored directory's basename everywhere. About a third of a build session, inferred. Filed 2026-12-03 by adopter-retire-pass' close from a lead-filed adopter ask; re-verified by reading gate-sdk/SPEC.md's prune knobs, both basename sets. Owner lookup: `prune by path`, `PRUNE_DIRS` in this file and the disposed-findings record, none; owner gate-sdk/SPEC.md §check-tree-terms.

### runner-stall-bound

[spec: SPEC-runner-stall.md]

`--run` hangs on a member whose output stops growing. Adopter-asked; repro: a member that sleeps without output.

**Deliverable:** feature: a per-member stall bound, a knob naming N minutes of no log growth, after which the step is stopped and the run exits 3 naming it.

**Push need (2026-12-03, inside the budget):** the build-end push, the hosted Windows leg being the first run of its member-stop path.

**Cost while deferred:** a wedged member stalls the battery and any session expecting its verdict, and a manual kill is the only way out. About half a build session, inferred. Filed 2026-12-03 by adopter-retire-pass' close from a lead-filed adopter ask. Owner lookup: `stall`, `no log growth` in this file and the disposed-findings record, none; owner gate-sdk/SPEC.md §run-gates.

### guard-grep-binary-count-advise

[spec: SPEC-grep-binary-note.md]

A grep count or existence test (`-c`, `-q`, `-l`, `-L`, their long forms, or grep piped to `wc -l`) with no `-a`, `--text` or `--binary-files` silently reads 0 on input holding a NUL byte under a harness grep that skips binary input. Adopter-asked.

**Deliverable:** feature: a generic advise rule. Fires: `grep -c ERROR app.log`, `grep -q needle data.bin && echo hit`. Silent: `grep -ac ERROR app.log`, `command grep -c`, an absolute grep path, `grep -n foo f`, the remote payload of `ssh host grep -c`. With its decision-table rows.

**Cost while deferred:** a count on a binary-tainted log reads 0 and a session concludes absence. About a third of a build session, inferred. Filed 2026-12-03 by adopter-retire-pass' close from a lead-filed adopter ask; a verdict-moving guard change, so promoted rather than landed at a close. Owner lookup: `grep -c`, `binary-files`, `NUL` in this file and the disposed-findings record, none; owner guard-kit/SPEC.md §The generic ruleset.

### guard-untrusted-download-reads

[spec: SPEC-untrusted-reads.md]

Host-side reads of untrusted downloads go unrefused: an agent parsed downloaded manifests on the host with an isolated interpreter, a real adopter incident. Adopter-asked.

**Deliverable:** feature: a generic block rule plus a tool-guard lane. Refuse readers, parsers and archivers given a bundle path; a bundle file run or sourced; an interpreter whose command text names a bundle path (`-c` code or heredoc); `find BUNDLE -exec READER`; `xargs READER` fed a bundle path; Read and Grep tool calls on a bundle path. A bundle path is under a home Downloads directory, or has a component matching a consumer-knob prefix. Fires: `jq . ~/Downloads/a.json`, `bash ~/Downloads/x/install.sh`, `python3 -I -c` opening a Downloads path, a Read of a Downloads file. Silent: `ls`, `cp` to a sandbox, `sha256sum`.

**Cost while deferred:** untrusted bytes reach a host parser or interpreter unchecked, paid at each download an agent touches. About one build session, inferred. Filed 2026-12-03 by adopter-retire-pass' close from a lead-filed adopter ask; a verdict-moving guard change, so promoted rather than landed at a close. Owner lookup: `Downloads`, `untrusted download`, `bundle path` in this file and the disposed-findings record, none; owner guard-kit/SPEC.md §The generic ruleset.

### stage-map-unknown-refusal

[spec: SPEC-stage-map-refusal.md]

`DOCTRINE_KIT_STAGE_MAP` accepts a mapped stage no doctrine trailer names, so `code=biuld` passes every gate and yields no pointer: the table validator checks entry grammar only, and doctrine-kit/SPEC.md §stage-rules keeps stage names unvalidated on assertion D's ground. Adopter-asked.

**Deliverable:** feature: refuse at exit 2, wherever the knob file loads, a mapped stage outside the token set the doctrine file's `*Stages:*` trailers name (derivable, no lifecycle-kit dependency), amending the unvalidated-names bullet, with a red case and a fixture. A mapped stage no doctrine rule routes to, `align` included, refuses; the landing build owes the release-declarations Behavior bullet saying so (lead decision 2026-12-03, not a ruling).

**Cost while deferred:** a misspelled stage silently loses its craft rules; the adopter's stopgap is a per-phase empty-output check in its CI, retired when this ships. About a quarter of a build session, inferred. Filed 2026-12-03 by adopter-retire-pass' close from a lead-filed adopter ask. Owner lookup: `STAGE_MAP`, `unvalidated` in this file and the disposed-findings record, none; owner doctrine-kit/SPEC.md §stage-rules.

### guard-running-binary-overwrite

[spec: SPEC-exec-overwrite.md]

A write over a running executable path (`cp` or `install` onto an in-use binary) fails ETXTBSY or corrupts on some hosts. Adopter-asked; repro: `cp new-bin ./running-bin` while it runs.

**Deliverable:** feature: a generic rule refusing an in-place `cp` or `install` onto an existing executable regular file and steering write-to-temp then rename, a consumer-selectable calibration with `off` among it (the spec escalations record).

**Cost while deferred:** a failed or corrupt binary swap mid-session. About a third of a build session, inferred. Filed 2026-12-03 by adopter-retire-pass' close from a lead-filed adopter ask; a verdict-moving guard change, so promoted rather than landed at a close. Owner lookup: `ETXTBSY`, `running executable` in this file and the disposed-findings record, none; owner guard-kit/SPEC.md §The generic ruleset.

### upgrade-impact-preview

[spec: SPEC-upgrade-impact.md]

An adopter reading a release note hand-checks each bullet against its own `gates.list` and knobs: `update --dry-run` prints the file plan only, and `--upgrade-smoke` runs from a source clone only. Adopter-asked.

**Deliverable:** feature: an arm (the `impact` verb, `--target <unpacked package dir>`, the spec escalations record) taking a target version that prints only the changes reaching this consumer, each `red-until-fixed` or `silent` with its fix line, exiting non-zero on any `red-until-fixed`. The red half by oracle: the target's battery over the consumer tree in a scratch shared clone, its location consumer-chosen (`GATE_SDK_TMP_DIR` the default), removed on exit, its path printed on failure. The silent half: the note's declaration-bearing bullets filtered by the registered gates, set knobs and glob values, read off their lead tokens (§The upgrade contract's role table). Acceptance: the v0.65.0 note over a consumer registering no substrate-parity gate, image pinning off, no leading-slash glob and doctrine-kit vendored prints only `check-doctrine-registration` as `red-until-fixed`.

**Cost while deferred:** each adopter upgrade pays a hand reconciliation of the note. One spec and one build session, inferred. Filed 2026-12-03 by adopter-retire-pass' close from a lead-filed adopter ask, promoted from the gap inbox at the next scope. Owner lookup: `upgrade-impact`, `impact preview`, `update --dry-run` in this file and the disposed-findings record, none; owner installer/SPEC.md §The upgrade contract.

## Technical Debt

### walk-non-utf8-pruned-find

The pruned find walk (`walk_pruned` in native/src/walk.rs, under `find_files`, `find_with_prune` and `find_link_entries_with_prune`) and `glob_entries`' `expand_entries` drop a directory entry whose name is not UTF-8 without a word, which gate-sdk/SPEC.md §The crate's crosser refuses by name at exit 3. Distinct from `glob-walk-non-utf8-names`, which brought the glob walk alone under the rule; these are the other walks the rule covers.

**Deliverable:** debt: both walks refuse such a name at exit 3, the find walk judging its extension and name filters at byte level so an unread name is no refusal, with a case per walk.

**Cost while deferred:** a whole-tree member, and `check-memory-off`'s expansion, pass a file they never read where its name is not UTF-8. About half a build session, inferred; every kit's fixture suite reruns. Filed 2026-12-03 by adopter-retire-pass' close from an inbox bullet of its build; re-verified by reading both sites' `continue` and `if let Some` drops. Not fixed at the drain: the byte-level filter is a design call, not a mechanical fix. Owner lookup: `walk_pruned`, `expand_entries`, `non-utf8` in this file and the disposed-findings record, none; owner gate-sdk/SPEC.md §The crate's crosser.

### action-pinning-tab-comment

`uncommented()` in native/src/gates/action_pinning.rs splits only on ` #`, so `container: { image: node:20 }` followed by a tab and `# runtime` keeps its comment, `flow_image()` cannot strip the closing brace, and the unpinned image yields no finding under `GATE_SDK_IMAGE_PINNING=on`, against gate-sdk/SPEC.md §check-action-pinning's "a trailing comment falls away from either". Distinct from the landed flow-mapping trailing-comment fix, which handled the space spelling only.

**Deliverable:** debt: a comment after any whitespace falls away, with a tab-spelled bad case.

**Cost while deferred:** a tab-commented unpinned image passes. A tenth of a build session, inferred. Filed 2026-12-03 by adopter-retire-pass' close from a second-vendor review finding; reproduced at the next scope, a scratch bad case holding a tab-commented `{ image: node:19 }` drawing no finding. Owner lookup: `uncommented`, `flow_image` in this file and the disposed-findings record, none; owner gate-sdk/SPEC.md §check-action-pinning.

### task-economics-exit-contract

`--task-economics` exits non-zero beyond its usage error: a failed log write is a tool fault at exit 3 and a knob-resolution failure exits 2 with valid argv (native/src/emit/task_economics.rs), while drift-kit/SPEC.md §The task-economics arm calls the usage error the arm's one non-zero exit.

**Deliverable:** debt: the SPEC states the write fault at exit 3 and the knob fault at exit 2, as §The statistics view states its write fault, rather than the arm degrading a fault to a pass (lead decision 2026-12-03, not a ruling).

**Cost while deferred:** a caller reading the SPEC treats exit 3 as impossible. A tenth of a build session, inferred. Filed 2026-12-03 by adopter-retire-pass' close from a second-vendor review finding, source-verified by this scope reading the SPEC sentence. Owner lookup: `task-economics`, `one non-zero exit` in this file and the disposed-findings record, none; owner drift-kit/SPEC.md §The task-economics arm.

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

### liveness-reader-template

[cost: event/low] [surface: delegation-kit] [recurrence: 2026-12-03]

`DELEGATION_KIT_LIVENESS_CMD` lets a consumer read liveness beyond PIDs, and only the SPEC explains it: no template shows a reader over a batch-scheduler job or a remote CI run. Joined to it, on consult advice of 2026-11-14: a reader that ran and did not answer allows the turn end today, so the template's failure contract states the exit classes the hook reads and reports a failed sample as a tool error, never as nothing running. An adopter's reader maps exit code and first output token to live, dead or unknown, unknown refusing, and reads a CI run with `gh run view <id> --json status`. Refused there: a heartbeat grammar and a stale-watcher audit, since an age policy on a liveness record is refused where the record is defined (evidence-kit/SPEC.md §The producer-liveness lock).

**Deliverable:** design-pending, a feature: the template, its failure contract and the hook's read of an unanswered reader.

**Cost while deferred:** a consumer whose work runs off-host either writes its reader from the SPEC or leaves the hook blind to that work. Surfaced 2026-11-14 by a production adopter's handoff (ask 3); filed at liveness-arm-adoption-pass' scope. Owner lookup: `adapter template`, `LIVENESS_CMD` in this file, none; owner delegation-kit/SPEC.md §The turn-end liveness hook. Thawed 2026-12-03 at adopter-retire-pass' close on an adopter repro: a remote batch-scheduler step log stops growing while the job still holds its allocation, and no liveness signal reaches the session, since the local subagent-stop liveness record cannot see off-host work.

### external-state-owner-mode

[cost: event/low] [surface: lifecycle-kit] [not-icebox-eligible: 2026-11-25 carries the operator direction, 2026-11-25, keeping the entry deferred, held only in this entry]

A declared mode where an outside tool renders the queue file and the iteration header: the gates check consistency and a provenance stamp (generator, version, content hash) instead of hand transitions, a corrective message names the owner's command from config, and stage transitions get verbs with JSON results.

**Conflict, standing:** the lead decision of 2026-11-14 (operator-delegated) serves an adopter running its own work engine the checks and the session hooks only, with no lifecycle or queue read adapter, on the refusal's ground that a stamp is worth its being committed and naming HEAD. Operator direction, 2026-11-15, lead-relayed, not a ruling: that decision stands. **Kept deferred, operator direction, 2026-11-25, lead-relayed, not a ruling,** reversing a same-day reopen: the orchestrator adopter, asked, needs none of it, keeping its own lifecycle and queue gates over its own state and calling checkwright only as a verdict-returning step. **Reopens** when an adopter names a lifecycle or queue gate it wants read over its own engine's state.

**Deliverable:** design-pending, a feature, on reopening.

**Cost while deferred:** an outside state owner keeps the queue and stamps in step by hand. Surfaced 2026-11-15 by a design review the operator relayed at this scope. Owner lookup: `state owner`, `rendered by` in this file, none; owner lifecycle-kit/SPEC.md §The state machine.

### exit-status-funnel-typing

[cost: event/low] [surface: gate-sdk]

The String error funnels still collapse gate-sdk/SPEC.md §Output contract's absent-versus-unreadable cut: the knob loader (`native/src/knobs/mod.rs`) returns an unreadable knob file as a String that each `walk::knob_*` caller maps to refused at 2 where the rule gives input at 3; the spec corpus finders (`manifest_files`, `canonical_specs`, `governed_docs`, `amendments`) carry knob errors (2) and walk errors (3) in one String, mapped input; and the graph registry and vocab reads, `projection_roster`, `fresh::read_captured` and the support-table and llms read helpers do the same.

**Deliverable:** debt: retype those funnels onto `exit::Fault` so each caller receives the kind, with a case per funnel.

**Cost while deferred:** a present-but-unreadable knob file exits 2 instead of 3 and a malformed finder knob 3 instead of 2, so an outside engine retrying on 3 misses one retry or takes a futile one; no in-tree reader branches 2 against 3. About one edit-sweep session, the bulk being some 520 `walk::knob_*` call sites. Split from `exit-status-site-unification` (lead decision 2026-11-25, not a ruling). Filed 2026-11-26 by content-checks-pass' close from its inbox bullet. Owner lookup: `exit::Fault`, `knob loader`, `funnel` in this file and the disposed-findings record, none; owner gate-sdk/SPEC.md §Output contract.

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

### peer-request-wire-negotiation

[cost: event/low] [surface: lifecycle-kit]

An adopter engine's request, reply and inbox verbs carry the same protocol as lifecycle-kit/SPEC.md §The peer request channel (need, repro, wanted, evidence; filed, refused, landed), which already publishes `# peer-request v1`. The two cannot file to each other until one format serves both.

**Deliverable:** design-pending, negotiated with the adopter before any build: offer `peer-request v1` as the shared format, and spec whatever the adopter needs beyond it as a versioned revision.

**Cost while deferred:** each side's requests reach the other by hand. Two owners, so the first step is the adopter's answer, not a session. Filed 2026-11-30 by foreign-run-reap-pass' close from a lead-filed adopter ask, re-verified by reading the channel's request grammar. Owner lookup: `wire format`, `peer-request v` in this file and the disposed-findings record, none; owner lifecycle-kit/SPEC.md §The peer request channel.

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

### drift-kit-adopt-arm

[cost: event/low] [surface: drift-kit]

drift-kit/README.md's knowledge-friction step has the adopter add the capture bullet to the always-loaded file by hand, so the bullet drifts from the log path. One of the arms the roster `kit-adopt-arms` named, filed as its own entry as that roster asks.

**Deliverable:** feature: an `--install-drift` arm on gate-sdk/SPEC.md §The adopt-arm contract, its clause the bullet with the log path rendered from `DRIFT_KIT_KNOWLEDGE_LOG`, its parity gate `check-drift-clauses`.

**Cost while deferred:** each adopter of the loop keeps the bullet by hand. About half a build session with a spec stage, inferred. Filed 2026-12-03 by adopter-retire-pass' close from an inbox bullet of its spec; re-verified by reading the README's step 1. Owner lookup: `install-drift`, `capture bullet` in this file and the disposed-findings record, none; owner drift-kit/SPEC.md §The knowledge-friction loop.

### agent-execution-pointer-clause

[cost: event/low] [surface: delegation-kit]

delegation-kit/README.md step 2 has the adopter hand-write a `### Agent execution` block, a pre-authorization sentence and the `/agent-execution` pointer. One of the arms the roster `kit-adopt-arms` named, filed as its own entry.

**Deliverable:** feature: a clause on `--install-delegation` carrying the pointer, the pre-authorization sentence staying the consumer's own outside the block or riding a token, the always-loaded target placed by trim as delegation-kit/SPEC.md §install-delegation rules.

**Cost while deferred:** each adopter keeps the pointer block by hand. About a quarter of a build session with a spec stage, inferred. Filed 2026-12-03 by adopter-retire-pass' close from an inbox bullet of its spec; re-verified by reading the README's step 2. Owner lookup: `Agent execution` block, `agent-execution` clause in this file and the disposed-findings record, none; owner delegation-kit/SPEC.md §One template, a resident pointer.

### lifecycle-capture-lines-clause

[cost: event/low] [surface: lifecycle-kit]

This repo's agent file hand-writes the gap-capture, recurrence-stamping and survey-capture lines, and lifecycle-kit/README.md lists the arms but asks no adopter for the lines, so an adopter's mid-iteration sessions are never told the channels exist. One of the arms the roster `kit-adopt-arms` named, filed as its own entry.

**Deliverable:** feature: the three lines rendered into `--install-lifecycle`'s derived block, which predates the adopt-arm contract, with its parity case.

**Cost while deferred:** an adopter's non-stage sessions edit the queue or lose findings instead of filing them. About a third of a build session with a spec stage, inferred. Filed 2026-12-03 by adopter-retire-pass' close from an inbox bullet of its spec; re-verified by reading the README's Use block. Owner lookup: `capture line`, `file-gap` in this file and the disposed-findings record, none; owner lifecycle-kit/SPEC.md §The committed gap inbox.

### producer-record-clause

[cost: event/low] [surface: delegation-kit]

The producer-record half of the Background + notification, never poll rule (the `pid=<n> run=<key>` record, the observer exemption, the record-falsifies-my-condition check, delete-after-exit and the harness-moved call) rides two hand-written carriers, `.claude/agents/stage-session.md` and `.claude/agents/audit-sweep.md`, beside the installed wait-in-turn block. delegation-kit/templates/clauses.md has no clause for it, so `--install-delegation` cannot render it and the copies can drift.

**Deliverable:** feature: a clause for it in the clause template, rendered by `--install-delegation` into both carriers.

**Cost while deferred:** the two copies drift unseen. About a fifth of a build session, inferred. Filed 2026-12-03 by adopter-retire-pass' close from an inbox bullet of its build; re-verified by listing the template's five clause headings. Not fixed at the drain: the clause adds a governed name. Owner lookup: `producer record`, `clauses.md` in this file and the disposed-findings record, none; owner delegation-kit/SPEC.md §Operative residency.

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

## Done

