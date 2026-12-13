# TASK-QUEUE.md — Checkwright work queue

## Iteration: agent-dir-adopter-pass

  **Set record**

  **The unit set (2026-12-13, lead ruling under the split posture):** set A, fifteen entries across lifecycle-kit, the `.claude` bindings, gate-sdk, the installer trio and native. Features, left Deferred for spec to author and promote: `scope-fixed-cost-sizing` (leads), `dispatch-pre-rulings`, `ci-wait-agent-variant`, `close-watch-wait-reaping`, `until-loop-trailing-command`, `lexicon-delegation-roles`, `tree-terms-tip-below-root`, `upgrade-view-empty-none`. Debt, promoted: `lead-close-binding-brevity`, `claude-dir-restatement-terms`, `path-dialect-unread-crate`, `append-only-newer-base`, `bootstrap-prefix-case`, `root-readme-upgrade-line`, `native-list-and-path-spellings` (mechanical class). Drain 15 against an inflow of 9.8. `release-pin-lag` stays deferred. The lead dropped the CI fail-fast and `walk::test_code` items from its guidance because both were already landed and pushed.

  **Push need (2026-12-13, lead ruling):** 2 against a budget of 2, accepted as stated: one mid-iteration push after the installer and gate-sdk batch, which also carries the local commits ahead of the remote, the v0.84.0 drain among them, with every run they trigger watched; then the closing push.

  **Spec obligations (2026-12-13, scope decision):** `close-watch-wait-reaping` spans lifecycle-kit and delegation-kit, so align is likely owed. `ci-wait-agent-variant` decides on option M, which reshapes `agent-tiers-frontmatter-reader`. `lexicon-delegation-roles` rules the "operator's grant" sense against the existing row. `append-only-newer-base` lands before `published-post-immutability`.

  **Next iteration's lead (2026-12-13, lead ruling):** the canon-kit adopter-ask batch, `per-gate-surface-knob`, `restatement-page-source-map`, `prose-tells-rate`, `surface-duplication-bold-colon` and `command-flag-liveness`, then a doctrine pass led by `decision-durability`.

---

## New Features

### upgrade-view-empty-none

[spec: SPEC-upgrade-view-empty-none.md]

installer/SPEC.md §update says an empty "new since" set prints nothing. An adopter upgrading v0.83.0 to v0.84.0, which adds no gate or skill, saw no view and could not tell it from the old bug that dropped new gates from the view.

**Deliverable:** feature: an empty set prints one token line, `new since v<old>, not armed: none`, per doctrine-kit/DOCTRINE.md, Absence statements; the SPEC line and the end-to-end test move with it.

**Cost while deferred:** an adopter cannot tell a view that ran empty from one that never ran. A tenth of a build session, inferred. Filed 2026-12-13 into the inbox at shared-language-pass' close from an adopter's report. Owner lookup: `new since`, `empty set` in this file and the disposed-findings record, none live; owner installer/SPEC.md §update.

### until-loop-trailing-command

[spec: SPEC-until-loop-trailing-command.md]

The shell guard refuses a backgrounded until-loop with a trailing command as an unrecorded producer, while the bare loop passes, so the off-turn watch spelling hits it.

**Deliverable:** feature: rule `background_no_record` reads such a loop as one observer, with guard-test rows, or the close binding spells the accepted form; spec settles which.

**Cost while deferred:** each off-turn watch spelled with a trailing command is refused and respelled. A tenth of a build session, inferred. Filed 2026-12-13 into the inbox at shared-language-pass' close from its own watch. Owner lookup: `until-loop`, `background_no_record` in this file and the disposed-findings record, none; owner guard-kit/SPEC.md §The rule roster.

### close-watch-wait-reaping

[spec: SPEC-close-watch-wait-reaping.md]

The first close under the off-turn watch met three frictions. The push-budget binding names neither the watcher's dispatch type nor its cleanup: `general-purpose` is refused by the dispatch guard as an undeclared mutating type, and `audit-sweep` with a worktree works but its worktree blocked the scope simulate until reaped. The post-tag `publish` run needs close to approve the npm-publish environment mid-run, so a watcher that decides nothing cannot own it. And close backgrounded `until <publish pending>; do sleep 60; done`, then approved in-turn, which made the condition impossible: the loop ran 2h43m after the handback and kept the agent live until the lead stopped it. An observer writes no run record, so `check-producer-liveness` cannot see it.

**Deliverable:** feature: the close binding names the watcher type and its reap step, and states that `publish` is watched in-turn until approval and off-turn after it, or the watcher wakes on the waiting-approval state; delegation-kit's wait rules add that a wait whose condition the session's own next act retires is killed by that act, and that a turn end reaps the session's own background observers.

**Cost while deferred:** each close can leave a live observer behind and re-derive the watcher type. About a third of a build session with a spec stage, inferred. Filed 2026-12-13 into the inbox at shared-language-pass' close from its own watch, joined at scope by the lead's relay of the orphaned loop. Owner lookup: `watcher`, `reap`, `observer` in this file and the disposed-findings record, none; adjacent the iceboxed [wait-primitive-and-record-compose-to-false-completion](#wait-primitive-and-record-compose-to-false-completion), its waiters exiting early, distinct; owners `.claude/commands/close.md`'s push-budget binding and delegation-kit/templates/agent-execution.md.

### ci-wait-agent-variant

[spec: delegation-kit/SPEC-ci-wait-agent-variant.md]

The agent type `stage-session-closing` differs from `stage-session` only in `cacheTtl` 1h against 5m, plus `name:` and `variant-of:`; `--emit agent-tiers --write` generates it from `DELEGATION_KIT_AGENT_VARIANT` (delegation-kit/SPEC.md §The context binding), so its description is the base's word for word. "Closing" is wrong: validate rides it, and a build batch that owns a push and its watch rides the 5m type, so each CI wait over five minutes rewrites its context; the last build wrote 1.4% of its cache reads only because its second watch was handed back.

**Deliverable:** feature: rename the variant after its property (candidate `stage-session-ci-wait`) across `scripts/delegation-config.knobs`, `lifecycle-config.knobs`, `context-config.knobs`, `.claude/commands/lead.md` and the regenerated `docs/check-graph.html`, with `--write` run; the lead binding's per-batch build tiering dispatches a batch owning a push and its watch as that type. Option M: a variant carries its own `description:` line.

**Cost while deferred:** a pushing build pays a context rewrite per long CI wait, and the type's name misleads its dispatcher. About a third of a build session, or more with option M, inferred. Filed 2026-12-13 into the inbox at shared-language-pass' close from the agent-directory audit and the lead's cache reading. Owner lookup: `stage-session-closing`, `cacheTtl` in this file and the disposed-findings record, none live; owner delegation-kit/SPEC.md §The context binding.

### tree-terms-tip-below-root

[spec: gate-sdk/SPEC-tree-terms-tip-below-root.md] [not-icebox-eligible: 2026-12-13 adopter-reported and declined by this iteration's set as its cut, so the next gate-sdk scope weighs it]

`check-tree-terms`' tip scan, run below the repository root, resolves `GATE_SDK_TREE_TERMS_PATTERN_FILES` and its kin against the working directory, so a root-relative knob pattern file is refused at exit 2 (missing) where a root run finds it. gate-sdk/SPEC.md §Layout and configuration names each such file "a path from the repository root", and the range mode now enters the root first (`tree_terms::enter_root`). The tip scan cannot simply do the same: every fixture case runs it in a case dir below the root, reading that case's own `scripts/gate-sdk-config.knobs` and pattern files relative to the case dir (§check-tree-terms, "A case dir is not its own repository").

**Deliverable:** design-pending: a below-root tip scan resolves knob-named files from the root while the fixture runner's case-dir knob layer stays hermetic, or the knob roster's sentence says the tip scan reads them from the working directory; the native change, a case, and the sentence in §check-tree-terms.

**Cost while deferred:** a direct binary run of the tip scan below the root is exit 2 on a knob file a root run finds; the battery front-end enters the root first, so a battery run is unaffected. About a tenth of a build session with a spec decision, inferred. Filed 2026-12-05 by lexicon-hardening-pass' close from its build's inbox bullet; re-verified by running the binary from `gate-sdk/` with the knob naming `gate-sdk/templates/msg-patterns.list` (exit 2, missing) and from the root (clean). Not fixed at the drain: entering the root breaks the fixture cases' cwd-relative config. Owner lookup: `below the root`, `root-relative knob` in this file and the disposed-findings record, none; owner gate-sdk/SPEC.md §check-tree-terms.

### lexicon-delegation-roles

[spec: SPEC-lexicon-delegation-roles.md]

`gate-sdk/templates/lexicon.list` has no row for `lead`, `stage session` or `hotfix session`. The audit's premise that `supervisor` and the iteration-scoped `operator grant` lack rows fell at scope: both are rows. What stands is the `/lead` invocation's "operator's grant" sense, which needs one ruling against that row.

**Deliverable:** feature: the three role rows, each checked against lifecycle-kit/SPEC.md's usage, and the grant sense ruled, a second row or a respelling at the invocation; offered to the adopter as part of the term table.

**Cost while deferred:** an adopter's term table and this tree's prose name the roles with no shared definition. About a quarter of a build session, inferred. Filed 2026-12-13 into the inbox at shared-language-pass' close from the agent-directory audit. Owner lookup: `lexicon`, `stage session` in this file and the disposed-findings record, none live; owner gate-sdk/SPEC.md §The lexicon.

### dispatch-pre-rulings

[spec: lifecycle-kit/SPEC-dispatch-pre-rulings.md]

Scope, spec and align each paused once per iteration for a lead ruling and resumed, each resume a full context re-read, and most questions fell in predictable classes: unit-set confirmation, push need, a name, an envelope call the lead had already ruled.

**Deliverable:** feature, design-pending: the lead template's dispatch carries pre-rulings for the predictable classes and a stage escalates only what they do not cover; the measure is resumes per stage per iteration.

**Cost while deferred:** about one resume per early stage per iteration. A lead-template edit, a quarter of a build session, inferred. Filed 2026-12-12 by update-verb-confinement-pass' close from the lead's delivery-efficiency inbox bullet; not fixed at the drain, since it changes the escalation contract. Owner lookup: `pre-ruling`, `predictable` in this file, lifecycle-kit/templates/lead.md and the disposed-findings record, none; owner lifecycle-kit/templates/lead.md §Economics.

### scope-fixed-cost-sizing

[spec: SPEC-scope-fixed-cost-sizing.md]

Measured over three iterations, scope, spec, align, close and supervision cost about USD 25 of about USD 45 per iteration while build cost 16 to 22, so a six-unit iteration pays most of its spend as fixed overhead; scope's economic composition test weighs that cost in prose and reads no figure.

**Deliverable:** feature, design-pending: scope reads the measured fixed cost per iteration and the cost per unit from the stage-economics log and sizes the set against them, with a batch floor a consumer binds, off by default (doctrine-kit/DOCTRINE.md, Policy-as-choice).

The three-iteration figures were re-read at spec from the stage-economics log, measured; the amendment carries them.

**Cost while deferred:** each iteration sized below its amortization point pays the fixed cost again. Half a spec session plus a scope-template and drift-kit arm edit, inferred. Filed 2026-12-12 by update-verb-confinement-pass' close from the lead's delivery-efficiency inbox bullet; not fixed at the drain, since it adds a calibration. Owner lookup: `fixed cost`, `batch floor` in this file and the disposed-findings record, none; owners lifecycle-kit/templates/stages/scope.md's economic composition test and drift-kit/SPEC.md §The stage-economics meter.

## Technical Debt

### lead-close-binding-brevity

The lead and close bindings carry history narration: in `.claude/commands/lead.md`, the closed lead-split measurement, the twenty-one-point narration, "Nothing re-opens this" repeating the posture line, and the "Wiring is now" change narration; in `.claude/commands/close.md`, the fourteen-deferrals history. lead.md's ruling-config binding is one paragraph of about 3.5 KB mixing directions that are not ruling-config.

**Deliverable:** debt: drop the narration, keep every dated stamp on an operator-authority claim (`.claude/commands/*.md` is in `LIFECYCLE_KIT_AUTHORITY_CLAIM_GLOBS`, so `check-authority-claim` holds them), split the ruling-config binding into bullets and move its other directions to their own binding; the surface ceiling re-baselines.

**Cost while deferred:** each lead session and each close re-reads the narration. About a third of a build session, inferred. Filed 2026-12-13 into the inbox at shared-language-pass' close from the agent-directory audit. Owner lookup: `brevity pass`, `ruling-config` in this file and the disposed-findings record, none; owners the two bindings.

### claude-dir-restatement-terms

`.claude/agents/hotfix-session.md` cites "DOCTRINE.md, rule 11" by position, and `audit-sweep.md` and `edit-sweep.md` carry a `## Tier` section repeating the generated frontmatter, wrong when a dispatch names another class. The directory also carries bare delivery terms: a scope survey counted stage 86, queue 46, scope 13, grant 7 and lane 7 hits over `.claude/agents` and `.claude/commands`, most of them compounds, among them `stage-session.md`'s "a grant" and "queue change", lead.md's "until scope finds" and "every stage", and scope.md's intake "lanes", which clash with the lexicon's test lane.

**Deliverable:** debt: cite the rule by name (Scope-gated intake); delete both `## Tier` sections; qualify each bare use carrying the delivery-tool sense in `.claude/`, the bounded slice of [domain-term-qualify](#domain-term-qualify) this directory is.

**Cost while deferred:** a positional citation stales on a renumber, and a Tier section misleads a dispatch on another class. About a quarter of a build session, inferred. Filed 2026-12-13 into the inbox at shared-language-pass' close from the agent-directory audit. Owner lookup: `rule 11`, `## Tier` in this file and the disposed-findings record, none; owner docs/domain-model.md for the terms.

### path-dialect-unread-crate

Four adopter-facing gaps in `check-path-dialect`. gate-sdk/README.md rows the gate without its crate-half corpus knob `GATE_SDK_NATIVE_SRC`, so an adopter with about 1958 literal `.join` calls in its own crates could not tell whether the gate reads them. With that knob naming no directory, the gate exits 0 on `PATH-DIALECT: clean (40 shell file(s), 0 Rust file(s) scanned; ...)`, naming neither the knob nor the absent directory, and since the line does not open `not applicable:`, `--run`'s inert line omits it. `literal_child` needs the quote right after `.join(` and the paren right after the literal, so `dir.join( "checks" )` escapes the arm the SPEC states for any literal relative path. And the shipped-line test given `walk::test_code`'s start line is spelled three times: in `gates/path_dialect.rs`'s `scan_locality`, in `emit/stale_literals.rs`'s `shipped` and in `gates/site_count.rs`.

**Deliverable:** debt: the README row names the knob and says an absent directory leaves the crate half unread; that run's verdict line says the crate half read nothing and names the knob, per gate-sdk/SPEC.md §Output contract's optional-subject reading, with a fixture case; the literal-child reader skips whitespace inside the call, with a unit case and any newly matched site migrated; one `walk::shipped_line` beside `test_code`, called at the three sites.

**Cost while deferred:** an adopter tree with no crate at the default path reads a bare pass and cannot tell its crates went unread. About a third of a build session, inferred. Filed 2026-12-13 into the inbox at shared-language-pass' close from the lead's adopter relay, the second vendor's review and the close audit (refactor-opportunity, rev 006e967fecbe); re-verified at scope by reading the README row. Owner lookup: `NATIVE_SRC`, `literal_child`, `shipped_line` in this file and the disposed-findings record, none; owner gate-sdk/SPEC.md §check-path-dialect.

**Push need (2026-12-13, inside the budget):** the mid-iteration push, shared with [bootstrap-prefix-case](#bootstrap-prefix-case): a wider literal-child match may migrate sites only the Windows crate-test legs judge.

### append-only-newer-base

gate-sdk/SPEC.md §check-append-only-rows claims its upstream fallback refuses more, never less. A feature branch that merged newer default-branch commits before pushing keeps an older upstream, so its merge base predates those rows and an edit to them passes where the sole remote's HEAD would protect them. In the same module, `Git::commit` re-spells `since_base::commit_of` and folds its absent-versus-git-failure split into `None`, and `DEFAULT_BASE` is a second home for the `GATE_SDK_APPEND_ONLY_BASE` default `native/src/knobs/gate_sdk.rs` holds.

**Deliverable:** debt: take the newer of the two merge bases, so the claim holds, with a unit case of the merged-branch shape; the trait method calls `since_base::commit_of`; the default is read from the knobs module.

**Cost while deferred:** an edit to a row merged in after the upstream was set passes the gate. About a quarter of a build session, inferred. Filed 2026-12-13 into the inbox at shared-language-pass' close from the second vendor's review and the close audit (refactor-opportunity, rev 006e967fecbe). Owner lookup: `commit_of`, `DEFAULT_BASE`, `upstream fallback` in this file and the disposed-findings record, none; [published-post-immutability](#published-post-immutability) registers the same gate, distinct; owner gate-sdk/SPEC.md §check-append-only-rows.

### bootstrap-prefix-case

The bootstraps strip the `CHECKWRIGHT_VERSION` prefix differently: `docs/install.ps1`'s `-replace '^v'` is case-insensitive, while `docs/install.sh`'s `${cw_version#v}` is case-sensitive, so `V0.84.0` installs under PowerShell and builds a bad path under sh. Re-verified at scope by reading both lines.

**Deliverable:** debt: both strip one leading lowercase `v` alone, the form installer/SPEC.md's override bullet names, PowerShell through `-creplace`, with the uppercase arm added to the one-liner witness for each script.

**Cost while deferred:** the same override installs under one bootstrap and 404s under the other. A tenth of a build session plus the Windows leg's judgment, inferred. Filed 2026-12-13 into the inbox at shared-language-pass' close from its audit sweep. Owner lookup: `CHECKWRIGHT_VERSION`, `-replace` in this file and the disposed-findings record, none live; owner installer/SPEC.md §The hosted install pin.

**Push need (2026-12-13, inside the budget):** the mid-iteration push, shared with [path-dialect-unread-crate](#path-dialect-unread-crate): only the Windows legs run the PowerShell bootstrap, and no local host has PowerShell.

### root-readme-upgrade-line

The root README's quickstart shows `init`, `demo` and `--upgrade-smoke` alone, so an adopter that vendored at v0.83.0 could not find the upgrade command. Re-verified at scope: README.md names no update verb.

**Deliverable:** debt: the quickstart names `npx checkwright@<version> update` and `impact`, with a pointer to installer/README.md §What you can run.

**Cost while deferred:** an upgrading adopter hunts for the verb. A twentieth of a build session, inferred. Filed 2026-12-13 into the inbox at shared-language-pass' close from an adopter's report. Owner lookup: `upgrade line`, `quickstart` in this file and the disposed-findings record, none; owner installer/README.md §What you can run.

### native-list-and-path-spellings

Five second spellings shared-language-pass' close audit found in `native/src` (rev 006e967fecbe): `deny_terms.rs`'s `spoken` joins ids as "a, b or c", a third list phrasing beside `gates/install_toolchain.rs`'s `LAST_SEP` and `installer/init.rs`'s `profile_phrase`, and the `spec:` comment above `spoken` belongs to `described`; `emit/foreign_run.rs` composes the run dir `base/foreign/key` at four sites; the installer payload dir is rebuilt by `child(root, "payload")` at seven sites in `impact.rs`, `init.rs`, `payload_recipe.rs`, `profile.rs` and `selection.rs` although `Package.payload` holds it; `lexicon.rs`'s `parse_accepted`, `ListWhy` and `described_list` copy `parse`, `Why` and `described` row for row; and "same term and context, different meaning" is spelled in `emit/term_overlap.rs`'s `tool_against_tool` and twice in `lexicon.rs`.

**Deliverable:** debt: one list-phrase helper taking the conjunction, the comment moved to `described`; one `run_dir(cfg, key)`; the payload path passed, or one `payload_of(root)`; one shared row-line reader with shared refusal text; one `Row::conflicts` owned by `lexicon.rs`.

**Cost while deferred:** each second spelling drifts on its next edit. About a third of a build session, mechanical, inferred. Surfaced 2026-12-13 by shared-language-pass' close audit (refactor-opportunity), promoted at the next scope. Kept apart from [native-audit-single-spellings](#native-audit-single-spellings), whose body is near the cap. Owner lookup: `run_dir`, `payload_of`, `parse_accepted` in this file and the disposed-findings record, none; owners the named modules' SPEC sections.

## Deferred

### domain-term-qualify

[cost: event/low] [surface: docs]

Existing prose uses scope, stage, track, lane, grant and queue bare where the domain model page, docs/domain-model.md, has them qualified. The scope survey of 2026-12-13 (survey record) counted, over 781 tracked markdown files, bare stage 4125, queue 2733, scope 1149, grant 601, lane 129 and track 37 hits, most of them compounds or mechanism names that stay.

**Deliverable:** debt: qualify each bare use carrying the delivery-tool sense, "scope stage", "iteration stage", "roadmap track", "test lane", "operator grant", "queue file", across SPECs, templates and docs pages, batched per kit; identifiers, skill names, stamp grammar and knobs stay. The `.claude/` slice rides [claude-dir-restatement-terms](#claude-dir-restatement-terms). A judged sweep: which sense a hit carries is not decidable from its text, so no gate holds it.

**Cost while deferred:** a reader arriving from a delivery tool's vocabulary meets the bare words in the other sense. Several build sessions of judged reading, inferred from the counts. Filed 2026-12-13 at scope, split off the domain model page's unit when its sweep measured wide. Owner lookup: `qualif`, `scope stage` in this file, none; owner docs/domain-model.md.

### task-id-source

[cost: event/high] [surface: canon-kit]

Eleven gates outside queue-kit read the queue file only to resolve a task slug: amendment-queue, deprecation-task, supersession, todo-task-liveness, provenance-seam's queue-slug arm, evidence-baseline, evidence-manifest, test-control and gate-exemption-tasks, and line-width and fence-balance as exemptions. A tree tracking work in a delivery tool keeps a stand-in queue file for them alone. The count is an adopter's, not re-run here.

**Deliverable:** feature, design-pending: a task-liveness command knob a delivery tool answers, as an alternative to the queue file, read by every one of those gates; spec settles the command's contract and whether one knob serves three kits.

**Cost while deferred:** an adopter with its own delivery tool maintains a second work record for these gates. About a spec session and a build session across canon-kit, evidence-kit and gate-sdk, inferred. Filed 2026-12-13 into the inbox after adopter-verdict-pass' close from an adopter's domain-model review. Owner lookup: `task-liveness`, `stand-in queue` in this file and the disposed-findings record, none live; [per-gate-surface-knob](#per-gate-surface-knob) is adjacent and distinct, its subject the source corpus; owner queue-kit/SPEC.md §The queue format.

### marker-block-freshness

[cost: event/low] [surface: gate-sdk]

No shipped gate byte-compares a marked block in a hand-written page against a consumer-declared emitter command, so each adopter writes its own freshness gate, and this tree's fresh-gates repeat that shape.

**Deliverable:** feature, design-pending: one gate over a packed knob of rows (page, block key, command, input globs) that declares `# projection:` through the knob and couples on the input globs, weighed against the shell escape hatch that already serves a consumer.

**Cost while deferred:** each adopter hand-writes one gate per generated block. About a build session with a spec ruling, inferred. Filed 2026-12-13 into the inbox after adopter-verdict-pass' close from an adopter's ask. Owner lookup: `marker block`, `freshness` in this file and the disposed-findings record, none live; owner gate-sdk/SPEC.md §check-projection-roster, the projection declaration it reads.

### command-flag-liveness

[cost: event/low] [surface: canon-kit]

`check-command-liveness` ends its walk at a flag unless the verb source spells that flag, so a retired `--flag` after a live verb passes.

**Deliverable:** feature: flags are held to a per-verb flag source when the consumer binds one, and the gate's limits state it stays inert otherwise, with a fixture case.

**Cost while deferred:** a doc naming a retired flag passes the gate. A third of a build session, inferred. Filed 2026-12-13 into the inbox after adopter-verdict-pass' close from an adopter's domain-model review. Owner lookup: `flag source`, `check-command-liveness` in this file and the disposed-findings record, none live; [flag-span-arm-liveness](#flag-span-arm-liveness) is adjacent and distinct, its subject a gate-binary arm's spelling; owner canon-kit/SPEC.md §check-command-liveness.

### settings-env-after-assign

[cost: event/low] [surface: context-kit]

`native/src/hook/mod.rs`'s `command_index` recognizes `env` only at token zero, so `A=1 env B=2 bash tools/removed.sh` returns `env` as the command token and `check-settings-paths` skips the missing script, against context-kit/SPEC.md §check-settings-paths' assignment reading. Re-verified at scope by reading `command_index`.

**Deliverable:** fix: skip leading assignments, then an optional `env` word and its assignments, with a unit assert and a `bad/` fixture case.

**Cost while deferred:** a settings command spelled that way hides a missing script from the gate. A tenth of a build session, inferred. Filed 2026-12-13 by adopter-verdict-pass' close from the second vendor's review. Owner lookup: `command_index`, `env` in this file and the disposed-findings record, none live; owner context-kit/SPEC.md §check-settings-paths.

### brief-budget-hold-overclaim

[cost: event/low] [surface: context-kit]

context-kit/SPEC.md §Testing says a worst-case brief at every block's largest realistic size fits the default budget, so a fold that stops fitting reds at build time. The unit test in `native/src/hook/session_context.rs` builds hand-sized blocks and calls `fit`, never `brief`, so a production command, frame or added block growing past the budget stays green.

**Deliverable:** fix: spec rules between driving `brief` with controlled command outputs and narrowing the claim, then the test or the SPEC sentence lands.

**Cost while deferred:** the SPEC asserts a hold no test makes. A fifth of a build session, inferred. Filed 2026-12-13 by adopter-verdict-pass' close from the second vendor's review. Owner lookup: `worst-case brief`, `budget` in this file and the disposed-findings record, none live; owner context-kit/SPEC.md §Testing.

### native-helper-reuse

[cost: event/low] [surface: native]

Six second spellings adopter-verdict-pass' close audit found in `native/src` (rev 1f378a1d7f4e), each beside a helper that already owns the shape: `emit/feature_roster.rs`'s `shim_targets` hand-parses the shim header `skill_binding::template_of` owns, whose `LEAD` and `TAIL` `shim_restatement.rs` repeats; its `has_slot` re-spells `skill_binding::slots_of` and already diverges on a slot's first character and colon; `toolfloor.rs` and `gates/smoke_entry_guard.rs` re-spell `provenance::kit_name`, the second splitting on `/` alone; `feature_roster.rs`'s `gate_rows` re-spells `runner.rs`'s `member_kit`; the empty-posts not-applicable return in `gates/release_bump.rs` is spelled again in `release_declaration_parity.rs` and `tightened_gates_grammar.rs`; and `gates/migration_guard.rs` maps the merge-base outcome beside `since_base::merge_base`.

**Deliverable:** debt: one `LEAD`/`TAIL` home and `template_of` called; `slots_of` made `pub(crate)` and `has_slot` defined over it; both `kit_name` copies folded into `provenance::kit_name`; `member_kit` made `pub(crate)` and called; one `release_table` helper returning the posts dir or the inert skip, its clean line spelled from `output::NOT_APPLICABLE`; `since_base::merge_base` called.

**Cost while deferred:** each second spelling drifts on its next edit, `has_slot` already has. A third of a build session, inferred. Filed 2026-12-13 by adopter-verdict-pass' close audit (refactor-opportunity). Kept apart from [native-audit-single-spellings](#native-audit-single-spellings), whose body is near the entry cap: these six each call an existing helper, a cheaper class of edit. Owner lookup: `template_of`, `kit_name`, `member_kit` in this file and the disposed-findings record, none live; owners the named modules' SPEC sections.

### line-width-digest-exempt

[cost: event/low] [surface: canon-kit]

`check-md-line-width` has no exemption for the doctrine digest lines the renderer writes into an instructions file, so a tree vendoring the doctrine block and holding that file to a width reds on lines it did not author. Reported by an adopter on 0.81.0, not run here. The digest's one-line-per-rule shape is doctrine-kit's, so the lines are long by design.

**Deliverable:** fix: spec rules which generated blocks the gate skips, doctrine-kit's digest markers alone or every kit's begin/end marker block, then the gate reads them through the marker roster the adopt arms already own, with a fixture case.

**Cost while deferred:** an adopter holding its instructions file to a width either excludes the whole file or carries a red. A quarter of a build session, inferred. Filed 2026-12-13 by adopter-verdict-pass' close from its inbox bullet `line-width-digest-exempt`; →fix failed because the exempt set is a design ruling across canon-kit and doctrine-kit, and naming another kit's markers in canon-kit is a cross-kit literal. Owner lookup: `digest`, `line-width` in this file, none live; owner canon-kit/SPEC.md §check-md-line-width.

### manifest-count-wrapped-line

[cost: event/low] [surface: canon-kit]

An adopter reports that `check-manifest-count` names the wrong line when the matched phrase wraps over two lines, measured on 0.81.0. Not reproduced here: five wrap shapes (plain paragraph, list item, indented item, mid-paragraph, second paragraph) each reported the phrase's first line, and the gate's code is unchanged since 0.81.0.

**Deliverable:** fix: obtain the adopter's failing shape as a data-free repro, then fix the line arithmetic with that shape as a fixture case, or discard the entry if the shape is clean on the current release.

**Cost while deferred:** a misplaced line number on one gate's finding, the verdict itself right. Under an hour once the shape is in hand, inferred. Filed 2026-12-13 by adopter-verdict-pass' close from its inbox bullet; →fix failed because the reported defect did not reproduce on five shapes, so no fixture could pin it. Owner lookup: `check-manifest-count` in this file, none live; owner canon-kit/SPEC.md §check-manifest-count.

### clause-pointer-vendored-root

[cost: event/low] [surface: delegation-kit]

An adopter reports that the whole-slice-review clause points at a kit path a tree vendoring only the doctrine lacks. Not reproduced as stated: clauses install only from a vendored delegation-kit, doctrine-kit carries no whole-slice text, and every clause shares one `(delegation-kit/templates/agent-execution.md, the **X** rule)` pointer form. The residue is general: that pointer resolves only where the kit sits at the repo root, inferred for any tree vendoring it under a prefix.

**Deliverable:** fix: spec rules the clause pointer's form across every clause, a path rooted at the vendored kit, the published URL, or a pointer-free clause, and the clause blocks and their parity fixtures move together.

**Cost while deferred:** a clause pointer that misses in a tree vendoring kits under a prefix sends the agent to a missing file. A quarter of a build session, inferred. Filed 2026-12-13 by adopter-verdict-pass' close from its inbox bullet `whole-slice-clause-pointer`; →fix failed because the reported premise did not reproduce and the residue changes every clause's text, a spec ruling. Owner lookup: `whole-slice`, `clause pointer` in this file, none live; owner delegation-kit/SPEC.md §install-delegation.

### surface-duplication-bold-colon

[cost: event/low] [surface: canon-kit]

An adopter reports that `check-surface-duplication` does not see a definition written `**Term**: text`, so two pages defining one term in that form pass. Measured on 0.81.0, not run here.

**Deliverable:** feature: the definition shapes the gate reads widen to the bold-then-colon form, with a fixture case per shape and the SPEC's shape list moved with it.

**Cost while deferred:** a duplicated definition in that form passes. A quarter of a build session, inferred. Filed 2026-12-13 by adopter-verdict-pass' close from its inbox bullet; →fix failed because widening the definition shapes widens a shipped gate's verdict, which the close's drain list did not take. Owner lookup: `check-surface-duplication`, `bold` in this file, none live; owner canon-kit/SPEC.md §check-surface-duplication.

### stage-entry-unstamped-inert

[cost: event/low] [surface: lifecycle-kit]

`check-stage-entry` and `check-stage-evidence` red at exit 1 on the unstamped state file init seeds, naming the file but not `LIFECYCLE_KIT_STATE_FILE`. `inert-gate-verdict`'s optional-subject reading (gate-sdk/SPEC.md §Output contract) would read an unstamped file as not applicable. Distinct from `inert-gate-verdict`: the follow-on its diagnosis split off.

**Deliverable:** fix: both gates read an unstamped state file as not applicable, naming the knob, with their lifecycle-kit SPEC sections and a fixture case each.

**Cost while deferred:** a tree that installs the state file without running the machine carries two reds it cannot act on; init registers neither gate today. About half a build session, inferred. Filed 2026-12-13 by adopter-verdict-pass' close from its inbox bullet; →fix failed because it moves a lifecycle-kit verdict, more than a cause line. Owner lookup: `unstamped`, `check-stage-entry` in this file, none live; owner lifecycle-kit/SPEC.md §The stamp protocol.

### member-command-workspace-build

[cost: event/high] [surface: gate-sdk]

`check-member-command` builds each member crate, about seven builds for a seven-crate workspace in a pre-CI battery, so an adopter deferred registering it for cost.

**Deliverable:** feature: one workspace build, or a knob naming an existing target dir whose artifacts the gate reads, checking every member's command against that single build.

**Cost while deferred:** a multi-crate adopter pays one build per member or leaves the gate off. Half a build session, inferred. Filed 2026-12-13 by adopter-verdict-pass' close from an adopter's ask; →fix failed because it is a feature that mints a knob. Owner lookup: `workspace`, `check-member-command` in this file, none live; owner gate-sdk/SPEC.md §check-member-command.

### per-gate-surface-knob

[cost: event/low] [surface: canon-kit]

`check-deprecation-task` and `check-todo-task-liveness` read the shared surface knob, so widening it for them makes `check-comment-tier` and `check-spec-pointer` judge sources they should not.

**Deliverable:** feature: a per-gate surface knob for each of the two, falling back to the shared one, rostered in canon-kit's and drift-kit's knob sections.

**Cost while deferred:** an adopter widening the two gates' corpus widens two unrelated gates with it. A quarter of a build session, inferred. Filed 2026-12-13 by adopter-verdict-pass' close from an adopter's ask; →fix failed because it is a feature that mints knobs. Owner lookup: `surface knob`, `check-todo-task-liveness` in this file, none live; owner canon-kit/SPEC.md §Layout and configuration.

### restatement-page-source-map

[cost: event/low] [surface: canon-kit]

`check-docs-restatement-parity` cannot bind a page that restates a root README's flags to that README; `CANON_KIT_RESTATEMENT_PAGES[] = docs/setup.md` exits 2.

**Deliverable:** feature: a knob mapping a restating page to its source file, with a fixture case.

**Cost while deferred:** a page restating a README goes unheld. A quarter of a build session, inferred. Filed 2026-12-13 by adopter-verdict-pass' close from an adopter's ask; →fix failed because it is a feature that mints a knob. Owner lookup: `RESTATEMENT_PAGES` in this file, none live; owner canon-kit/SPEC.md §check-docs-restatement-parity.

### prose-tells-rate

[cost: event/low] [surface: canon-kit]

`check-prose-tells` judges lists of three per file, so a long reference page trips it by length alone.

**Deliverable:** feature: a rate per N words as a consumer-selectable calibration beside the per-file count, the count staying the default.

**Cost while deferred:** a long page reds where a short one with the same density passes. A quarter of a build session, inferred. Filed 2026-12-13 by adopter-verdict-pass' close from an adopter's ask; →fix failed because it is a feature that mints a calibration. Owner lookup: `check-prose-tells` in this file, none live; owner canon-kit/SPEC.md §check-prose-tells.

### post-compact-after-reading

[cost: once/low] [surface: context-kit]

`post-compact-cold-start` landed a fix against a measured before: first-ten-tool-results error rate 6.1% against 3.8% for the rest, over 51 compactions, the command recorded in the landing commit's message.

**Deliverable:** fix: once at least twenty further compaction records exist past the landing, re-run that command over the repo's top-level transcripts and compare against the before reading in two lines.

**Cost while deferred:** the fix's effect stays unmeasured. Under ten minutes. Filed 2026-12-13 by adopter-verdict-pass' close from its inbox bullet; →fix failed because the twenty records do not exist yet. Owner lookup: `post-compact`, `cold-start` in this file, none live beyond the Done row; owner context-kit/SPEC.md §The session-context hook.

### published-post-immutability

[cost: event/low] [surface: gate-sdk]

No gate refuses an edit to a published release post under `docs/posts/`: a respelling sweep this iteration rewrote four, caught by the second-vendor review and restored at close. canon-config's posts valves state the prose immutable, and `check-append-only-rows` already holds declared rows against a base.

**Deliverable:** feature: register `check-append-only-rows` with a `docs/posts/*` member of `GATE_SDK_APPEND_ONLY_FILES` read whole-file, after reading how `GATE_SDK_APPEND_ONLY_BASE` resolves on a CI checkout, with the citation-repair edit canon-kit permits given a path.

**Cost while deferred:** a sweep can rewrite shipped history under a green battery, caught only by review. A tenth of a build session, inferred. Filed 2026-12-12 by release-readiness-pass' close from its own inbox bullet; →fix failed because the base's resolution on CI is unread and a new registration can red the push. Owner lookup: `posts`, `immutable`, `append-only` in this file, none live; owner gate-sdk/SPEC.md §check-append-only-rows.

### mutation-bound-setsid-escape

[cost: event/low] [surface: evidence-kit]

evidence-kit/SPEC.md §Surviving mutants says an expired mutation run is killed with every process it started, but the bound signals only the run's own process group (`kill(-group)` in `native/src/proc.rs`), so a descendant that calls `setsid()` survives and keeps working after the run records failure. The same runner bounds `check-break-declared` and `check-member-command`. Second-vendor close review; the group signal re-verified by grep.

**Deliverable:** fix: spec rules between stating the process-group limit in each bounded spawn's SPEC section and reaping past it, then the SPEC text, or the reaper and its test, lands.

**Cost while deferred:** a mutation tool that daemonizes keeps writing after its run is recorded failed; the SPEC overstates the bound. A spec line, or a build session if reaping is ruled, inferred. Filed 2026-12-12 by release-readiness-pass' close from the second vendor's review; →fix failed because narrowing a SPEC's asserted behavior is a spec ruling. Owner lookup: `setsid`, `process group`, `MUTATION_TIMEOUT` in this file, none live; owner evidence-kit/SPEC.md §Surviving mutants.

### run-validate-suite-bound

[cost: event/low] [surface: evidence-kit]

`--run-validate` bounds the mutation spawn (`EVIDENCE_KIT_MUTATION_TIMEOUT`) but no suite or control spawn: a hung suite holds the run open, and killing it discards every earlier suite's row, since the fold is the only write (evidence-kit/SPEC.md §Evidence manifest). Re-verified by grepping `native/src/emit/run_validate.rs`: `run_bounded_to_files` is called for the mutation command alone.

**Deliverable:** feature: spec rules a per-suite bound knob, or an incremental row write that survives a kill, in evidence-kit/SPEC.md §bin/run-validate.sh; the build lands it with a fixture of a suite outliving its bound.

**Cost while deferred:** a hung suite loses the whole run's evidence. About a quarter of a build session plus a spec ruling, inferred. Filed 2026-12-12 by release-readiness-pass' close from spec's inbox bullet; →fix failed because it adds a governed knob. Owner lookup: `hung`, `suite bound`, `SUITE_TIMEOUT` in this file, none; the disposed record of 2026-11-25 on `--run-validate` shares the term only; owner evidence-kit/SPEC.md §bin/run-validate.sh.

### agent-tiers-frontmatter-reader

[cost: event/low] [surface: delegation-kit]

The `experimental:` map's direct-child indent is set by its first indented non-blank line, a comment included: the reader (`experimental` in `native/src/emit/agent_tiers.rs`) and the `--write` writer (`contextualize`) both take it, so `experimental:`, a four-space comment, a two-space `nested:` and a four-space `cacheTtl:` read the nested key as the map's own, and `--write` rewrites it in place, against delegation-kit/SPEC.md §The context binding's first-entry rule. Re-verified by reading both sites. The same close's audit found the module's reads spelled more than once: `agent_tier_explicit`'s run loop re-walks the agent dir `agent_tiers::definitions` already walks; the first-frontmatter-block opener is spelled in `field`, `experimental`, `block`, `has_explicit_model` and `defined_type`; reader and writer each locate the map and compute its child indent; the unnamed-type message is spelled three times.

**Deliverable:** debt: one map-span helper returning the direct-child line indices, skipping comment lines when it fixes the indent, called by reader and writer, with a red fixture; one frontmatter-lines iterator the readers share; `agent_tier_explicit` over `definitions`, keeping its absent and empty inert branches; one `Bindings` method for the unnamed-type text.

**Inferred, not run:** the gates' end-to-end verdict on the commented shape — `./native/target/release/checkwright-gates --emit agent-tiers --write` over a scratch agent dir holding a definition of that shape, then the context binding reader's verdict on the result.

**Cost while deferred:** a commented map misreads a nested key and `--write` rewrites it; each second spelling drifts on its next edit. About a third of a build session, inferred. Surfaced 2026-12-12 by confinement-correctness-pass' close second-vendor review and audit (refactor-opportunity, rev 18f343aed107), promoted at the next scope. Owner lookup: `experimental:`, `agent_tiers`, `direct child` in this file and the disposed-findings record, none; owner delegation-kit/SPEC.md §The context binding.

### cache-ttl-writeless-request

[cost: event/low] [surface: drift-kit]

The cache-TTL arm gives a request that writes nothing no recorded TTL, so it prices as recorded at both TTLs (drift-kit/SPEC.md §The cache-TTL arm, the as-recorded clause): a pure cache read after a ten-minute gap stays a read at 5m, where the prefix would have expired and been rewritten. The suggestion leans to 5m for a type whose turns mostly read.

**Deliverable:** debt: carry the chain's last recorded TTL onto a write-free request, or state the bias as the arm's honest limit; spec settles which.

**Inferred, not run:** the bias's size — one 1h write then two pure reads ten minutes apart prices 400 against 700 as landed and 900 against 700 rewritten, at write 3/6 and read 0.5; a fixture transcript of that shape through `--cache-ttl`.

**Cost while deferred:** a read-heavy type's suggestion understates 1h. About a tenth of a build session, inferred. Filed 2026-12-11 from cache-ttl-binding's close, from its second-vendor review's inbox bullet. Owner lookup: `as-recorded`, `cache-ttl`, `write-free` in this file and the disposed-findings record, none; owner drift-kit/SPEC.md §The cache-TTL arm.

### one-shot-artifact-doctrine

[cost: event/low] [surface: doctrine-kit]

No doctrine rule governs a one-shot artifact's lifetime. A script, note or copy an agent makes for one task outlives the task in an ignored scratch dir, and a later session reads it as precedent and re-edits it in place of the tool's current verb, reviving workarounds for defects since fixed. Adopter measurement: 794 scratch scripts, 788 obsolete. Rule 9 (*Spec-over-precedent*) bars mining prior artifacts and rule 25 names scratch outliving its session for commit messages alone; neither sets a lifetime.

**Deliverable:** feature: a rule that one-shot artifacts die with their run and a kept one names what cites or retires it, with its *Under agent work* paragraph (any visible artifact is read as precedent) and its digest line; *Enforced by* names the construction where a tool provides it (context-kit's session-start scratch sweep, lifecycle-kit's iteration-boundary wipe), else convention. Spec settles a standalone rule against a clause; the lead leans standalone, rule 41 governing the tool's domain rather than artifact lifetime.

**Cost while deferred:** an adopter's scratch keeps reviving retired workarounds. One doctrine amendment, a third of a spec stage, inferred. Filed 2026-12-11 by cache-ttl-binding's close from an adopter-reported inbox bullet. Owner lookup: `one-shot`, `scratch`, `precedent`, `outlive` in this file, the disposed-findings record and doctrine-kit/DOCTRINE.md, rules 9 and 25 adjacent and distinct; owner doctrine-kit/DOCTRINE.md.

### user-scope-settings-audit

[cost: event/high] [surface: guard-kit]

A manual cleanup found five live defects in an operator's user-level settings that nothing reads: allow rules naming an absent script, a read-looking allow that can write (`sed -n`), an `autoMode` list missing the defaults splice so the built-in environment entries were silently replaced, shadowing (per-model `modelSettings` keys over the top-level key; a user-level `subagentPromptCacheTtl` while the tree's agents declare `cacheTtl`), and project-specific absolute paths at user scope.

**Deliverable:** feature: `compare-settings-allow` (advisory, close audit) extended to read the user-level settings file for those five classes, advisory because user scope is off-tree and not hermetic; and one hermetic gate refusing a tracked project settings file carrying `autoMode`, which the harness ignores at project scope.

**Operator direction, 2026-12-11 (lead-relayed, not a ruling):** the extension and the hermetic gate.

**Cost while deferred:** each such defect lives until a manual audit finds it. One spec amendment plus half a build session, inferred. Filed 2026-12-11 by the lead's gap bullet after price-class-pass' close, promoted at the next scope. Owner lookup: `compare-settings-allow`, `autoMode`, `user-level`, `user scope` in this file and the disposed-findings record, none; owner guard-kit/SPEC.md §compare-settings-allow.

### kpi-loop-doctrine

[cost: event/low] [surface: doctrine-kit]

Craft rule 36 (*Name the revert signal first*) names a baseline and a revert signal before a process change lands and leaves the rest to the adopter. Nothing holds a measure to a target or schedules its re-measure, and this repo's drift report carries measures with no baseline, target or decision count. Adopter evidence: a one-shot triage notice ignored for five days, an advisory hint ignored 85 times in 157.

**Deliverable:** feature: extend rule 36 into the loop (operator aligns objectives; the session sets KPIs, targets and means, re-measures and adjusts) rather than adding a rule. Each consumer binds its KPIs under Policy-as-choice. No default period: re-measure on the counted event and decide after N events sized from the measured rate, a daily read the floor, a KPI pausing with its objective. The re-measure is a tool's or a duty's, never memory's. Means rank: remove the cause, derive, deterministic check, read. This repo binds three or four drift measures with baselines and targets, governance share priced before it leads (today a byte proxy).

**Operator direction, 2026-12-11 (lead-relayed, not a ruling):** the loop, its home in rule 36, and running it here.

**Cost while deferred:** this repo's drift measures move with nothing deciding on them. One doctrine amendment, a drift-kit binding and this repo's KPI set, inferred at a build session; the priced share reads the weighted reading the landed `price-class-grammar` ships. Filed 2026-12-11 by the lead's gap bullet after adopter-order-pass' close, promoted at the next scope. Owner lookup: `revert signal`, `baseline` in this file and the disposed-findings record, the iceboxed [kpi-cost-per-unit](#kpi-cost-per-unit) only, a different measure; owner doctrine-kit/DOCTRINE.md, rule 36.

### item-spend-limit

[cost: event/low] [surface: drift-kit]

drift-kit's task-economics arm reads spend per consumer work item, and no limit exists. Data-free adopter ask: a declared per-item limit on priced spend (the weighted reading or `cost=`, never raw tokens) and on failed rounds (a revise or a red gate), severity-weighted, over a window opening at the item's design decision; on breach a notice to the human, or a consult filed where the actor is an agent under a deterministic rule; never a block.

**Deliverable:** feature: the limit as the per-item instance of [kpi-loop-doctrine](#kpi-loop-doctrine), re-measured per round event; spec places the notice and the consult route (delegation-kit carries the agent half).

**Adopter weight (2026-12-11, lead-relayed, not a ruling):** lower; it needs the weighted reading first.

**Cost while deferred:** an item's overrun is seen only by reading the arm. One spec amendment plus half a build session, inferred; the weighted reading it needs landed with `price-class-grammar`. Filed 2026-12-11 by the lead's gap bullet after adopter-order-pass' close, promoted at the next scope. Owner lookup: `spend limit`, `per-item` in this file and the disposed-findings record, none; owner drift-kit/SPEC.md §The task-economics arm.

### identity-commit-kind-hook

[cost: event/low] [surface: gate-sdk]

check-identity's author and committer kinds are not read by an ordinary commit's pre-commit hook: `gate-sdk/checks/check-identity.gate` couples only `knob:GATE_SDK_IDENTITY_FILE` and the hook selects by staged path, so `git commit --author=x` passes unless the manifest is staged, while the consumed amendment said the hooks refuse another ident. The v0.79.0 note states the hook's scope. Audit at the same close: the kind roster is bare literals in `native/src/gates/identity.rs` with the account kind an unnamed `_ =>` arm, and `native/src/emit/install_hooks.rs` copies the gate's knob roster by hand.

**Deliverable:** feature: a commit-msg-tier member or an always-selected trigger for the commit kinds, spec deciding; a `Kind` enum carrying arity, `git var` name and ident field; the install-hooks roster derived from the registry entry.

**Adopter weight (2026-12-11, lead-relayed, not a ruling):** an adopter asked for the per-commit selection.

**Cost while deferred:** a commit carrying another ident passes the hook. Half a build session with a spec stage, inferred. Surfaced 2026-12-11 by adopter-order-pass' close second-vendor review and audit, promoted at the next scope. Owner lookup: `commit kind`, `--author` in this file and the disposed-findings record, none; owner gate-sdk/SPEC.md §check-identity.

### native-audit-single-spellings

[cost: event/low] [surface: native]

Four second spellings adopter-order-pass' close audit found in `native/src`: the libc remedy sentence hand-spelled at `installer/prove.rs`, `init.rs` and `doctor.rs` with three conditions, `init.rs` round-tripping the `musl` bool through the lock string; the `Commit` record literal spelled six times in `gates/commit_msg.rs` beside a positional rev-list field order; `gates/authority_claim.rs`'s `valves`, a fourth walk of the reasoned-valve window `task_path_claim::valve_windows` already owns; and `emit/diff_baseline.rs` probing log presence itself where `emit::read_log` owns the refusal. Two more from confinement-correctness-pass' close audit (rev 18f343aed107): `emit/cache_ttl.rs` carries a third copy of the local knob wrapper `stage_economics.rs` and `task_economics.rs` spell, and `installer/doctor.rs`'s verdict restates the kit-root refusal as a second literal for any `tree_kit_roots` error while the kit roots line above prints the cause. One more from release-unblock-pass' close audit (rev 5df746ca02d0): a sixth relative-segment fold, `gates/md_line_width.rs`'s `queue_path`, beside `walk::fold_from` and the folds in `emit/llms.rs`, `gates/docs_link_convention.rs`, `gates/spec_pointer.rs`, `gates/packed_links.rs` and `guard/prior_art.rs`. Five more from release-readiness-pass' close audit (rev 2f784536d767): the gate `run` prefix-and-report wrapper in 13 gate files, which `emit/mod.rs` centralises for arms; the positive-seconds knob parse six times (`member_command`, `break_declared`, `run_annotations`, `audit_file`, `selection_probe`, `price_coverage`'s `page_timeout`) beside `knobs/gate_sdk.rs`' `positive_of`; `break_declared`'s bounded-capture outcome mapping again in `run_annotations::call`; `cache_ttl::attempt` respelling `price_refresh::refresh`'s fetch-and-parse pair; and `cache_ttl` pricing every request twice behind a `secs = 0` sentinel.

**Deliverable:** debt: one walk helper folding a relative path on given separators, returning None on a climb out of its base, called at each fold site; one `libc_remedy` beside `install::placed_target`; a `Commit::record` constructor and one field table; `valves` over `valve_windows`; a `require_log` split out of `read_log` and called from `diff_baseline`; one walk-side knob-to-`Fault` helper the three economics arms call; doctor's verdict set from the cause, so a reworded refusal or another error cannot read as not a directory; one exit-side `finish(NAME, result)` each gate calls; one `walk::knob_secs` on `positive_of`; one proc-side outcome helper over `Captured` given the knob name; one `price_coverage` fetch-and-parse naming its failed stage; `cache_ttl` tallying once and re-pricing only after a fetch changed the table.

**Cost while deferred:** each second spelling drifts on its next edit. About a build session, inferred. Surfaced 2026-12-11 by adopter-order-pass' close audit (refactor-opportunity, superseded-path), promoted at the next scope; joined 2026-12-12 by two findings of confinement-correctness-pass' close audit at the next scope, 2026-12-12 by one of release-unblock-pass' at the next scope, and 2026-12-12 by five of release-readiness-pass' at the next scope. Owner lookup: `libc`, `valve_windows`, `read_log` in this file and the disposed-findings record, none; owners the named modules' SPEC sections.

### cause-removal-outranks-gate

[cost: event/high] [surface: doctrine-kit]

Doctrine's Enforcement-first ranks only removing a duplication above gating it, in its ranking sentence, its Digest and this repo's always-loaded line. A cause that is a convention or a surface, not a duplication, falls outside the ranking, so a session answers it with a gate: an adopter's review handbacks carried a wrap finding in 43 of 189, the cause was a hard-wrap convention, and both that adopter and this repo's lead answered it with a width gate before an unwrap convention removed it.

**Deliverable:** doctrine amendment: removing the cause outranks gating it, duplication, a surface and a convention named as instances; the Digest and the always-loaded line follow it. Spec reads whether the false-positive carve-out and the sibling rules citing the ranking (*A unit removes what it supersedes*) move with it.

**Adopter weight (2026-12-11, lead-relayed, not a ruling):** high; an adopter's own audit asks for the same change independently and will vendor the release carrying it.

**Cost while deferred:** each convention-caused finding is answered with a gate the budget pays for, at every adopter vendoring the rule. About a third of a build session with a spec stage, inferred. Filed 2026-12-11 by adopter-order-pass' close from the lead's inbox bullet. Owner lookup: `removing the cause`, `Enforcement-first` in this file and the disposed-findings record, the iceboxed [enforcement-first-behavioral-regressions](#enforcement-first-behavioral-regressions) only, a different ask; owner doctrine-kit/DOCTRINE.md, Enforcement-first.

### gate-budget-retirement-review

[cost: event/low] [surface: gate-sdk]

Enforcement-first buys a gate against a budget of count, runtime and maintenance, and nothing measures or holds the count: this repo registers 182 gates in `scripts/gates.list`, and no audit-roster class asks whether a gate's cause can now be removed.

**Deliverable:** feature, design-pending: a kit check holding a consumer-calibrated gate-count budget, off among its settings (doctrine-kit/DOCTRINE.md, Policy-as-choice), and/or a cadence-keyed retirement review asking per gate whether its cause can be removed, either a shipped seed class under lifecycle-kit's `templates/audit/` or an arm; spec places it and settles the budget's unit.

**Adopter weight (2026-12-11, lead-relayed, not a ruling):** an adopter would adopt both halves if shipped as a kit check.

**Cost while deferred:** the battery grows with no review of what could retire. About half a build session with a spec stage, inferred. Filed 2026-12-11 by adopter-order-pass' close from the lead's inbox bullet. Owner lookup: `gate count`, `gate-count`, `retirement review` in this file, the disposed-findings record and the kit SPECs, none; owner gate-sdk/SPEC.md, lifecycle-kit/SPEC.md §The audit roster.

### brief-rule-kind-scope

[cost: event/low] [surface: delegation-kit]

Rule D7 of `agent-dispatch-guard` reads every inline dispatch prompt against every rule file `DELEGATION_KIT_BRIEF_RULES` names, so a `require` line only one kind of brief carries, a review's scope line or a build's adopts line, cannot be held over an inline brief. delegation-kit/SPEC.md §check-brief-authority states it as a limit; file mode works per kind through the knob's environment override.

**Deliverable:** feature: a per-file `when <ERE>` directive limiting a file's rules to briefs carrying a matching line, a matcher pass and fixture rows; spec settles the directive's grammar.

**Cost while deferred:** an adopter wanting its dispatcher to refuse a review brief lacking its scope line, or a build brief lacking its adopts line, writes briefs to files. Small, inferred. Filed 2026-12-11 by adopter-order-pass' close from its spec's inbox bullet. Owner lookup: `kind scop`, `inline brief` in this file and the disposed-findings record, none; owner delegation-kit/SPEC.md §check-brief-authority.

### exemption-interior-binding

[cost: event/low] [surface: gate-sdk]

An indexed exemption element whose last word is not a binding but whose interior holds a binding-shaped word (`docs/a.md task:closed junk`) loads as one value, the stray binding silently unread. gate-sdk/SPEC.md §The exemption-width policy refuses a binding-shaped head word only where the last word binds, so this shape is unruled.

**Deliverable:** a spec decision, then its build: refuse any binding-shaped non-final word at config load, with a row in `gate-tests/exemption-width.test.sh`, or state the shape left as a limit.

**Cost while deferred:** a mistyped bound exemption is read as an unbound value, unexempted under `file` or silently wider elsewhere. A refusal arm plus a row, inferred. Filed 2026-12-11 by adopter-order-pass' close from the build's inbox bullet on `exemption-binding-head-word`, a residual shape and not a recurrence. Owner lookup: `binding-shaped`, `interior` in this file and the disposed-findings record, none; owner gate-sdk/SPEC.md §The exemption-width policy.

### install-note-audit-class

[cost: event/low] [surface: lifecycle-kit]

A judged install-note check: a note step that edits or counts across the adopter's tree (rename every hit, then check the count is 0) must exclude any vendored copy of the tool and the backup files the note itself creates; the verdict names the step and the missing exclusion. Data-free repro: a tree vendors T under `t/`, T's source names a retired name V, a note says grep the tree for V, rename each hit, the count must print 0, and step 1 leaves `F.pre-x` backups.

**Deliverable:** feature: a fourth shipped seed class under lifecycle-kit's `templates/audit/` (three ship today, lifecycle-kit/SPEC.md §The audit roster), due on an install or upgrade note edit or release prep, its prompt the rubric; this repo binds it for its own release notes. Not deterministically gateable, the subject being a prose shell recipe.

**Cost while deferred:** each release's close reads its notes for the class by hand. About a third of a build session, inferred. Filed 2026-12-11 by retired-names-pass' close from the lead's adopter-ask bullet. Owner lookup: `install note`, `upgrade note` in this file and the disposed-findings record, none; owner lifecycle-kit/SPEC.md §The audit roster.

### release-pin-lag

[cost: event/high] [surface: installer]

After a release, the published `docs/install.sh`, `docs/install.ps1` and the npx default keep installing the previous version until close's post-tag pin commit rides the next push, which may be an iteration later. An adopter told a release was out ran the documented one-liner and would have installed the release before it; the workaround is `CHECKWRIGHT_VERSION`, or `@<version>` on npx.

**Deliverable:** debt, release machinery: close pushes the pin-moving commit once the tag's `publish` run is green, so the pin trails the tag by one watched push rather than by an iteration. installer/SPEC.md §The hosted install pin keeps its ordering (the pin never leads the tag) and states the bound on the lag; RELEASING.md and the close binding carry the step and its cost against `push-budget`. Spec reads whether that push needs the budget widened.

**Cost while deferred:** every release, adopters following the front door install the previous version until the next push. About a third of a build session, inferred, plus one push per release. Filed 2026-12-11 by the lead at adopter-order-pass' scope, from an adopter's observation after v0.78.0. Owner lookup: `pin commit`, `post-tag`, `CHECKWRIGHT_VERSION` in this file, none; owner installer/SPEC.md §The hosted install pin.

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

### powershell-untrusted-reach

[cost: event/low] [surface: guard-kit] [not-icebox-eligible: 2026-12-12 ranked eighth in an adopter's order, 2026-12-11, lead-relayed]

Rule `untrusted_bundle_read`'s PowerShell arm sees a download path only as a literal word (guard-kit/SPEC.md §The rule roster, its PowerShell honest limits). Left out by `powershell-untrusted-read`: the home anchors (`~\`, `$HOME`, `$env:HOME`, `$env:USERPROFILE`) with the path-shaped run's drive-letter and env cut, here-strings read by spelling with the narrowed heredoc interpreter and output-redirect test ported, subexpressions, script blocks and the `*>` stream operators.

**Deliverable:** feature: those reaches, each with its guard-test rows, and the two-part test's part 2 and the class text in guard-kit/SPEC.md §The generic ruleset amended to match.

**Trigger:** a PowerShell section in the prompt-friction log, or an adopter's PowerShell repro.

**Adopter weight (2026-12-11, lead-relayed, not a ruling):** eighth in adopter A's order.

**Cost while deferred:** a PowerShell read of a download through a variable or a here-string passes unchecked. About a third of a build session, inferred. Filed 2026-12-04 by adopter-edges-pass' close from an inbox bullet of its build; re-verified by reading that honest-limits line. Not fixed at the drain: it moves the guard's verdict from allow to block on those spellings. Owner lookup: `here-string`, `PowerShell read` in this file and the disposed-findings record, none; owner guard-kit/SPEC.md §The generic ruleset.

### guard-rule-session-scope

[cost: event/low] [surface: guard-kit] [not-icebox-eligible: 2026-12-12 ranked seventh in an adopter's order, 2026-12-11, lead-relayed, a requirement holder]

An adopter asked for a per-rule session-class scope, so that rules such as `expansion` and `cd_compound` judge dispatched sessions and leave the main session alone. No knob scopes a rule by session. The ask's second premise fell in part: a consumer rule command reading `.agent_id` can pre-empt the generic ruleset (guard-kit/SPEC.md §Consumer rules), but only by deciding in its place, never by abstaining from one rule.

**Deliverable:** feature, design-pending: a session-class selector per generic rule, keyed on the payload's child id, with guard-test rows in both classes, or a consumer-rule protocol verdict that skips named rules.

**Cost while deferred:** a consumer wanting a rule for children only either keeps it in the main session or writes a replacement decision. About half a build session with a spec stage, inferred. Filed 2026-12-04 by adopter-edges-pass' close from an adopter ask in its inbox; re-verified by reading §Consumer rules' exit protocol. Not fixed at the drain: it moves the guard's verdict for a main-session call. Owner lookup: `agent_id`, `session class` in this file and the disposed-findings record, none; owner guard-kit/SPEC.md §Consumer rules.

**Unclaimed (2026-12-04 adopter poll, lead-relayed):** no polled adopter claims it, and the one that probed configures no guard-kit rules, so no requirement holder exists to spec it against; held out of adopter-protocol-pass (lead decision).

**Adopter weight (2026-12-11, lead-relayed, not a ruling):** seventh in adopter A's order, so a requirement holder now exists.

### packer-declaration-source

[cost: event/high] [surface: installer]

The packer holds the names it writes to the release-assets declaration read from the packed tree's `gate-sdk/SPEC.md` (installer/SPEC.md §The packer), a kit SPEC carrying this publisher's templates. A consumer vendoring gate-sdk with its SPEC and packing its own payload under another package name is refused at exit 1 by templates it may not edit.

**Deliverable:** design-pending: the declaring doc as a knob, as `check-release-assets`' positional already allows, or the declaration moved out of the kit SPEC; a native change, its case, and the sentence in installer/SPEC.md §The packer.

**Cost while deferred:** every pack of such a consumer refuses until it edits a vendored kit file; no adopter is known to pack its own payload, inferred. About a third of a build session. Filed 2026-12-04 by adopter-edges-pass' close from an inbox bullet of its build; re-verified by reading §The packer's declaration read and `native/src/release_decl.rs`. Not fixed at the drain: it chooses between two contract shapes. Owner lookup: `declaring doc`, `release-assets` in this file and the disposed-findings record, none; owner installer/SPEC.md §The packer.

### speckit-default-catalog

[cost: event/low] [surface: companion] [not-icebox-eligible: 2026-12-13 catalog-refresh-arm names it as its trigger; evicting it would orphan that trigger]

The Spec Kit extension is listed in Spec Kit's community catalog, which is discovery-only, so `specify extension add checkwright` installs nothing without `--from` and an archive URL. A listing in Spec Kit's default catalog, the built-in install-allowed source, would make the bare form install. That catalog may be maintainer-curated and closed to community extensions.

**Deliverable:** the owner's answer first: ask the catalog's maintainers whether a community extension can enter the default catalog; then the listing and its refresh step in RELEASING.md step 8, or a refusal recorded in companion/SPEC.md.

**Trigger:** the operator's go-ahead for the ask, a new outward request rather than RELEASING.md step 8's per-release refresh. Held until the first observed adopter install (lead decision at the 2026-12-05 scope, not a ruling).

**Cost while deferred:** a catalog reader takes two extra steps, `info` then `add --from`, and the install form names an archive URL. About a tenth of a session for the ask, inferred. Filed 2026-12-05 by lexicon-catalog-pass' close from its build's inbox bullet; distinct from the done `companion-toolkit-profile`, whose community-catalog listing landed. Not fixed or forwarded at the drain: the first step is an outward ask the drain may not make. Owner lookup: `default catalog`, `catalog.json` in this file and the disposed-findings record, none; owner companion/SPEC.md.

### fault-message-allowed-form

[cost: once/low] [surface: gate-sdk] [not-icebox-eligible: 2026-12-13 configured-read-exit-sweep names it as its trigger; evicting it would orphan that trigger]

No sweep has read whether the crate's exit-2 and exit-3 refusals name a form that would pass, doctrine-kit/DOCTRINE.md's *A tool obtains what it can, and names the repair for what it cannot*. A `Fault` carries one message line and no `help:` line, so the help-line grep over `native/src/gates` sees gate source only; the subject is each `Fault` constructor's text. Distinct from the done `doctrine-adopter-rules`, whose audit settled the four files that grep lists.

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

The stricter form of doctrine-kit/DOCTRINE.md's *A unit deletes what it leaves behind*: a later stage revising a direction returns the revision to the direction's giver before work proceeds on it. As landed, the rule only states the revision in the handback for relay, and lifecycle-kit/SPEC.md §The steering vocabulary lets a later scoping or authoring stage revise a direction on better facts with no return. Lead decision, 2026-12-06, to file it as its own amendment, not a ruling.

**Deliverable:** amendment, design-pending: §The steering vocabulary narrows a later stage's revision of a direction to one returned to its giver, and the doctrine rule's handback clause points at it.

**Cost while deferred:** a revision proceeds on the revising stage's judgment and its giver learns of it only from the relayed handback, after work has run on it. About a third of a spec-and-build pass, inferred. Filed 2026-12-06 by problem-probe-pass' close, merging two inbox bullets, one from its spec and one from its build. Owner lookup: `giver`, `revision to the` in this file and the disposed-findings record, none; owner lifecycle-kit/SPEC.md §The steering vocabulary.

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

### task-economics-usage-source

[cost: event/low] [surface: drift-kit]

drift-kit's `--task-economics` measures per-task tokens and cost from transcripts. An adopter already holds that measure as task rows in its own store, so the kit measures twice and the two figures can disagree.

**Deliverable:** amendment: a command knob sourcing per-task usage from the consumer, the transcript measure the default.

**Demoted (2026-12-09, adopter relay, lead decision):** the asking adopter reports it gates nothing there, so it ranks below that adopter's lint remainders.

**Adopter weight (2026-12-11, lead-relayed, not a ruling):** fourth in adopter A's order, on hold until 2026-12-17.

**Cost while deferred:** double measurement and divergent figures for that adopter. One spec amendment plus one build unit, inferred. Filed 2026-12-09 by enforcement-catalog-pass' close from the lead's inbox bullet; re-verified: drift-kit/SPEC.md §The task-economics arm takes its keys from `DRIFT_KIT_TASK_KEY_CMD` and its usage from transcripts alone. Not fixed at the drain, since it adds a knob. Owner lookup: `task-economics` in this file and the disposed-findings record, none; owner drift-kit/SPEC.md §The task-economics arm.

### crate-tests-intel-floor

[cost: iteration/low] [surface: scripts]

The `crate-tests-unix` leg on `x86_64-apple-darwin` (`macos-15-intel`) still runs `scripts/ci-macos-floor.sh`, whose `brew install bash coreutils gawk` source-builds on the bottle-less Intel image: 20 minutes of advisory run 48931577281 against 18 seconds on the arm64 leg, exposed to the GNU source-fetch timeouts and gawk `make check` failure that redded the build legs before `macos-intel-floor`, whose deliverable named the build legs and the Intel smoke and left this leg on the floor.

**Deliverable:** debt: narrow the floor to what the crate tests owe, bash at the declared floor alone where no crate test reaches GNU coreutils or gawk, measured on the Intel leg; else keep the GNU tools on arm64 only and state the Intel leg's reach in gate-sdk/SPEC.md §check-crate-arms.

**Inferred, not run:** that no crate test reaches GNU coreutils or gawk; the measurement is the Intel leg itself.

**Cost while deferred:** about 20 minutes per advisory run and a latent advisory red, never a release input. About a tenth of a build session plus a remote-judged push, inferred. Filed 2026-12-12 by release-unblock-pass' close from two inbox bullets merged, one from `macos-intel-floor`'s spec, one from this iteration's build; re-verified: the step runs on every macOS leg, and the run's step timings are as above. Not fixed at the drain, since the narrowing is measured on a remote leg this close's one push cannot spend. Owner lookup: `ci-macos-floor`, `crate-tests-unix` in this file and the disposed-findings record, none; owner gate-sdk/SPEC.md §check-crate-arms.

### bash-floor-rederive

[cost: event/low] [surface: installer]

The declared bash floor stays at 4.3 with no construct forcing it: the nameref in `_gate_prebinary_file_value` is gone, and the highest construct the shipped shell runs reads as bash 4.0 (associative arrays, `mapfile` in the test harness, lowercasing case expansion).

**Deliverable:** amendment: re-derive the floor and lower it if the battery runs below 4.3, with a release-declaration bullet, across installer/SPEC.md §Requirements' `bash` floor and macOS remedy bullets, context-kit/SPEC.md §bin/env-probe's `bash:4.3::derived`, `native/src/toolfloor.rs`'s roster element and its unit-test pins, docs/requirements.md's bash row and the generated docs mirrors; weigh context-kit's fail-open argument (a 4.0 floor reads ok on a 4.2 box the battery then fails) against a re-measure of what the battery runs.

**Inferred, not run:** the 4.0 ceiling; this close's probe found no nameref, `wait -n`, `declare -g` or `@` transform in a tracked `.sh` file, short of a run under bash 4.0.

**Cost while deferred:** a host with bash 4.0 to 4.2 is refused a floor it may meet. About a quarter of a build session across six surfaces plus the regenerations, inferred. Filed 2026-12-12 by release-unblock-pass' close from `macos-intel-floor`'s align audit bullet. Not fixed at the drain, since it lowers a user-facing floor and needs its own scope. Owner lookup: `bash floor`, `4.0` in this file and the disposed-findings record, none; owner installer/SPEC.md §Requirements, its `bash` floor bullet.

### init-derived-parity-declare

[cost: event/low] [surface: installer]

A registry `init` derives and that carries `check-gate-substrate-parity` through `--with-gate` reds the parity gate's assertion I on every on-surface member the selected kits ship and the registry leaves out, since `init` writes it with no `# unregistered:` line for those members. Distinct from the done `update-measures-new-gate`, which declares a kept registry's new members only.

**Deliverable:** fix: `init` declares each in-scope member its derived registry omits wherever that registry registers the declaration's reader, the reason naming the install disposition; installer/SPEC.md §Selecting kits and gates states it, with a consumer-smoke case.

**Inferred, not run:** the red itself; a scratch `init --with-gate check-gate-substrate-parity` then `--run --only check-gate-substrate-parity` settles it, and needs a packed payload. Re-verified at the drain: both that gate and `check-config-surface` declare `# install: on-surface`.

**Cost while deferred:** a fresh `--with-gate` parity install is red until its members are declared by hand. About a third of a build session, inferred. Filed 2026-12-12 by update-verb-confinement-pass' close from spec's inbox bullet; not fixed at the drain, since it changes `init`'s derived output and needs an amendment. Owner lookup: `derived registry`, `unregistered:` in this file and the disposed-findings record, none; owners installer/SPEC.md §Selecting kits and gates and gate-sdk/SPEC.md §check-gate-substrate-parity.

### always-loaded-rules-census

[cost: event/low] [surface: doctrine-kit]

An adopter asked for a recurring audit that classes each always-loaded agent rule as gated (a gate enforces it), formalizable (a gate could) or guidance, so formalizable rules become gate candidates; Enforcement-first has no census behind it.

**Deliverable:** feature, design-pending: the audit, likely a shipped seed class under lifecycle-kit's `templates/audit/` (lifecycle-kit/SPEC.md §The audit roster) or a drift-kit arm; spec settles the kit.

**Cost while deferred:** formalizable rules stay prose a session may skip. About half a build session, inferred. Filed 2026-12-12 by update-verb-confinement-pass' close from an adopter tooling request in the inbox. Owner lookup: `formalizable`, `rules audit` in this file, doctrine-kit and drift-kit/SPEC.md and the disposed-findings record, none; owners doctrine-kit/DOCTRINE.md, Enforcement-first, and lifecycle-kit/SPEC.md §The audit roster.

### price-table-preset

[cost: event/low] [surface: drift-kit]

Price fetching needs a hand-set page command, section and parser before `--price-refresh` can fill `DRIFT_KIT_PRICE_TABLE`, so an adopter running a priced arm with nothing set meets the setup first.

**Deliverable:** feature, design-pending: an opt-in preset for one provider's public pricing page (page command, section and parser), consumer-selectable at install or later and off unless chosen (doctrine-kit/DOCTRINE.md, Policy-as-choice). **Spec first settles where the provider literal may live without crossing gate-sdk/SPEC.md §The provenance seam.** If no placement holds, the entry is deferred with that reason and the set does not backfill it.

**Placement ruled at spec (2026-12-12, spec decision):** no placement holds, so the entry stays deferred and the set does not backfill it. A preset is inert without its parser, and the parser encodes the provider's page format, which drift-kit/SPEC.md §The price-refresh arm already rules provider content the provenance seam keeps out of a kit. A shipped parser would also owe sh and ps1 twins under the adopter constraints, or a native page reader breaking that arm's "the consumer parses" contract. A URL-only preset delivers nothing, since `--price-refresh` exits 2 on an empty parse knob. The setup step it would save is what DOCTRINE.md's *A tool obtains what it can*, as `self-provisioning-doctrine` widened it, classes as a substantial consumer choice, now met by an alert naming the repair. Reopen on a provider-neutral price feed whose format a kit could read without encoding one provider's page.

**A parser-free alternative (lead, 2026-12-12), unsettled:** ship the preset as dated price rows transcribed from a provider's public page, seeded at install when selected and refreshed at each release with the catalog refresh, off unless chosen. It needs no parser, so the twin and page-reader grounds above do not reach it. What it must settle is drift-kit/SPEC.md §The stage-economics meter's "consumer config, never a kit literal" for the price table: whether public price rows are a kit calibration Policy-as-choice admits or the provenance seam's barred class.

**Cost while deferred:** each adopter hand-configures the fetch, or reads `n/a` until it does. About half a build session, inferred. Filed 2026-12-12 into the inbox after update-verb-confinement-pass' close (operator direction, 2026-12-12). Owner lookup: `preset`, `PRICE_PAGE` in this file and the disposed-findings record, none; owner drift-kit/SPEC.md §The price-refresh arm.

### degraded-cell-cause-gate

[cost: event/low] [surface: gate-sdk]

DOCTRINE.md's *A tool obtains what it can*, as `self-provisioning-doctrine` widened it, requires a degraded row to name its cause, and no gate holds a bare `n/a` cell (no parenthesised cause) in a native arm's output. Bare literals sit in several emit modules, among them the stage-economics meter's pinned `cost=n/a` cell, so the gate is a format migration across arms plus a source scan in `check-gate-output-style`.

**Deliverable:** feature: every degraded cell names its cause, the pinned cells migrated, and a source scan reds a bare `n/a`. Spec settles the cell grammar and the scan's reach.

**Inferred, not run:** the module set. The filer's probe, `grep -rnoE '"[^"]*n/a[^"]*"' native/src | grep -v 'n/a ('`, matched 26 files at this close, wider than the five the filer named, since it also catches strings that only contain `n/a`.

**Cost while deferred:** a degrade may still print with no cause. About a build session, inferred. Filed 2026-12-12 by self-provisioning-pass' close from its spec's inbox bullet. Owner lookup: `bare n/a`, `degraded row` in this file and the disposed-findings record, none; owner gate-sdk/SPEC.md §check-gate-output.

### drift-all-degraded-exit

[cost: event/low] [surface: drift-kit]

DOCTRINE.md's *A tool obtains what it can* says an output in which every row degrades measured nothing and is a failure. drift-kit's report and its arms other than `--cache-ttl` still exit 0 when every row degrades, and drift-kit/SPEC.md §The report skeleton says the report never fails a session.

**Deliverable:** amendment: a per-arm exit-1 verdict on an all-degraded output, with the report's "never fails a session" contract re-ruled at spec, whose exit 1 is advisory to a session yet visible to a caller.

**Cost while deferred:** an all-`n/a` report still reads clean. About half a build session per arm family, inferred. Filed 2026-12-12 by self-provisioning-pass' close from its spec's inbox bullet. Owner lookup: `all-degraded`, `every row degrades` in this file and the disposed-findings record, none; owner drift-kit/SPEC.md §The report skeleton.

### clean-context-judgement

[cost: iteration/low] [surface: doctrine-kit]

Under context pressure, quality judgement belongs in a clean-context agent type, not a skill or an inline reminder. A loaded skill re-attaches after every compaction and never unloads, so skills pile up in a lead session, and a judgement made in a crowded context is weaker than one made in a context holding only its instructions.

**Deliverable:** amendment: a doctrine rule (new, or widening *Load-trigger residency*) plus delegation-kit template mechanism. Delegate a judgement class to an agent type when it is verdict-bearing (others act on it), briefable (inputs nameable without conversation state), anchor-prone (the session holds a view or a crowded context), and heavy or recurring (its procedure would otherwise stay resident). Keep inline: live unbriefable state, a short lookup, a one-shot tiny procedure. Bounds: gate first (Enforcement-first), extend before adding, a trigger fires it, a measure with retirement (*Name the revert signal first*). Repeated correction is one trigger to write a type, not the only one. Audit this repo's lead-loaded skills as move candidates. The lead binding's adopter-ask brief is the first instance.

**Inferred, not run:** that a crowded context judges worse. An adopter brings a correction count after about twenty judged items, the measure the rule names.

**Cost while deferred:** each lead session judges with every skill it loaded still resident. One doctrine amendment and a template paragraph, inferred at a spec stage plus a third of a build session. Filed 2026-12-12 by self-provisioning-pass' close (operator direction, 2026-12-12), superseding an adopter's narrower repeated-misjudgement proposal. Owner lookup: `clean context`, `misjudge` in this file and the disposed-findings record, none; owners doctrine-kit/DOCTRINE.md *Load-trigger residency*, and delegation-kit/templates/agent-execution.md.

### decision-durability

[cost: iteration/high] [surface: doctrine-kit]

Already-agreed operator turns run 5 to 8% at every compaction index. One lead journal held 16 directions the operator gave that never landed on a tracked binding, though lifecycle-kit/SPEC.md §The steering vocabulary requires it. Two adopters say most repeats were already written, so the failure is adherence after a cold start more than landing, and one showed directions misattributed to the operator.

**Deliverable:** feature, design-pending, shipped to adopters: (1) a doctrine-kit rule: a direction lands on its owner surface under a short stable name, attributed by origin (agent decided; agent proposed and operator approved, stamped `on <role> proposal`; operator originated, suggested or enforced), preferring an action-time guard, gate or required field to prose; (2) a kit-agnostic arm, `direction add TEXT --origin <class>`, proposing the nearest existing rule line, landing due at close, the stamp grammar consumer-selectable; (3) a gate outside lifecycle-kit: stamps parse, same-name duplicates, an operator stamp the capture log contradicts; (4) a context-kit post-compact section of recently changed directions and an opt-in prompt counter that nudges, never writes; (5) a lifecycle-kit close drain for opted-in journals; (6) private decisions may live in an untracked local binding; (7) revisability follows origin. Measure per adopter by failure class: never written, written not loaded, loaded but ignored, misattributed.

**Inferred, not run:** the repeat rate and the adopters' readings.

**Cost while deferred:** the operator re-states settled directions after each compaction, and a misattributed one binds as the operator's. Several iterations across four kits, inferred. Filed 2026-12-12 by self-provisioning-pass' close (operator direction, 2026-12-12). Owner lookup: `durability`, `misattribut` in this file and the disposed-findings record, none; owner lifecycle-kit/SPEC.md §The steering vocabulary.

### adoption-health-survey

[cost: event/high] [surface: drift-kit]

Adopters and this project under-adopt shipped features, and convention capture does not fill: the knowledge-friction log held two lines at this close and no adoption-report filing exists.

**Deliverable:** feature, design-pending: a versioned failure-pattern catalog contract each product publishes (id, symptom, portable transcript probe, addressing feature, fix, a product-fault verdict), with a base set: owner-correction phrases first; a reinvented shipped feature; an absence claimed after a partial search; a waiver by opinion; adopted but never run; a bypassed product verb; repeated refusal of one shape; a habit left after a feature ships; an ignored adoption notice; dropped duty output; a guessed flag; an exemption over vendored text; an unanswered owner ask. A binary arm scans local transcripts in under ten seconds at close, then one batched clean-context judge. Findings leave only as closed fields (pattern id, version, count band, verdict), off by default, with a dry run of the exact bytes, approval per send, unknown fields refused, the judge skippable and toolless, and a private route over the peer request channel. A self-survey reads the product's own catalog. One adopter publishes its catalog once the schema exists, with a version field and one worked entry.

**Cost while deferred:** under-adoption is found only when someone notices it. Several iterations, inferred. Filed 2026-12-12 by self-provisioning-pass' close (operator direction, 2026-12-12). Owner lookup: `adoption-health`, `failure-pattern` in this file and the disposed-findings record, none; owner drift-kit/SPEC.md §The knowledge-friction loop.

**Extended 2026-12-13 (adopter evidence, filed after release-readiness-pass' close):** an adopter's data-free 200-row verdict table on 0.81.0 is the survey's first real example: armed 23, ready but unarmed 10, needs work 142, covered by its own tool 9, refused as subject absent 16. The 10 ready gates stayed unarmed because nothing turned a verdict into a task, so the survey closes only when each row is armed, has a live task, or is refused with measured proof, never as a table. Its result classes (does not resolve, not applicable until configured, asserted nothing, could not run, compared by name only) seed the verdict enum. **Slice taken (2026-12-13, lead decision):** that enum alone was authored as the feature roster's state column (gate-sdk/SPEC.md §The feature roster), and the rest of this entry stays deferred, citing it.

### doc-reach-gate

[cost: event/low] [surface: canon-kit]

No shipped gate reports a governed doc that no reference chain from the instructions root reaches, and an adopter's session named the wrong owner doc because nothing linked it.

**Deliverable:** feature: a canon-kit gate of transitive reach over configurable edge kinds (markdown links through `check-md-refs`' extractor, path.md section citations through `check-spec-pointer`'s reader, `spec:` directives), from declared roots (the instructions file plus skill, command and agent files, so Load-trigger residency is not pushed into the always-loaded file) over declared doc-set globs; an empty set is a clean skip, with a mandatory-reason valve. `check-docs-nav-reachable` is a site-menu model and is not generalised. Also: document topic ownership as a named use of `check-rule-id-coverage` and adopt it here, with a later arm checking a row's link matches the claiming doc; and, pending an adopter's confirmed case, per-family glob keys for `check-rule-id-coverage`, whose shared globs count a second family's mentions as second homes (cost S).

**Inferred, not run:** the trial on this tree, links only, 13 of 170 docs unreached, and with citations, 1.

**Joined 2026-12-13 (an adopter's ask, filed after adopter-verdict-pass' close):** no gate holds that a declared subject has exactly one page in a declared docs tree; candidate, a packed knob of subject and page rows, red on a subject with zero pages or two. It rides this gate's doc-set globs as a second arm (cost S), since the topic-ownership use of `check-rule-id-coverage` above is its nearest shipped reading.

**Cost while deferred:** an unreached doc is found when a session misnames an owner. About a build session, inferred. Filed 2026-12-12 by self-provisioning-pass' close from the lead's gap bullet. Owner lookup: `unreached`, `reference chain`, `rule-id-coverage` in this file and the disposed-findings record, none; owner canon-kit/SPEC.md.

### adopter-support-gaps

[cost: event/low] [surface: CONTRIBUTING.md]

Three gaps found answering an adopter: (1) no owner notifies a GitHub issue reporter when the fix lands or ships, since scope's boundary sweep comments only at promote or close and only the peer request channel carries landed and shipped; (2) CONTRIBUTING.md §Support says stale-thread automation may close inactive issues and PRs, and no workflow in `.github/workflows` does; (3) the paid-support address in CONTRIBUTING.md §Support has no intake owner saying how its mail becomes work.

**Deliverable:** fix: (2) delete the claim or own it with a workflow; (1) an owner for landed and shipped notices on an issue; (3) an intake owner for the support address. Spec settles (1) and (3).

**Cost while deferred:** a reporter is not told the fix shipped, and a reader trusts automation that does not run. A small unit each, inferred. Filed 2026-12-12 by self-provisioning-pass' close from the lead's gap bullet; re-verified that no workflow names stale threads. Owner lookup: `stale-thread`, `paid support` in this file and the disposed-findings record, none; owner CONTRIBUTING.md §Support.

### output-contract-grammar-exit

[cost: event/low] [surface: gate-sdk]

gate-sdk/SPEC.md §Output contract is ambiguous for a grammar error in a caller-written declared file. Its exit-3 roster lists a file that does not parse, its exit-2 roster a malformed config value, and its configured-file paragraph a file that cannot be decoded at 3. `check-supersession` and its peers refuse such a record at 2 on the who-could-fix-it ground. Separately, the human run transcript opens with a blank line (the section header in `native/src/runner.rs`), so a client printing the first line shows nothing.

**Deliverable:** debt: state that a caller-written declaration's grammar error is 2 and an undecodable file 3; drop the transcript's leading newline, which no contract pins and `--emit parse-gates-log` tolerates.

**Cost while deferred:** a new member may pick either status for the same fault, and a client's first line is blank. A tenth of a build session, inferred; deferred at the drain because the transcript change runs every kit's fixture suite. Filed 2026-12-12 by self-provisioning-pass' close from the lead's gap bullet. Owner lookup: `grammar error`, `leading newline` in this file and the disposed-findings record, none; adjacent and distinct [configured-read-exit-sweep](#configured-read-exit-sweep), the unreached-file split; owner gate-sdk/SPEC.md §Output contract.

### flag-span-arm-liveness

[cost: event/low] [surface: canon-kit]

A prose span naming a gate-binary arm by a retired spelling survives every check. This close found a queue body still naming `--emit cache-ttl` after the arm was respelled `--cache-ttl`, and fixed it inline. `check-command-liveness` never reads a span opening with a flag, by design, and this tree leaves it unconfigured.

**Deliverable:** a consumer-selected program whose flag-led spans (`--emit <arm>`, `--<arm>`) resolve against that program's arm roster, read over the queue and the governed prose. It is either a new arm of `check-command-liveness` or a sibling member.

**Cost while deferred:** a renamed arm's old spelling survives in prose until a reader runs it and gets a usage error. About half a build session, inferred. Filed 2026-12-12 by self-provisioning-pass' close from its own staleness read. Owner lookup: `flag-led`, `arm roster`, `arm spelling` in this file and the disposed-findings record, none; owner canon-kit/SPEC.md §check-command-liveness.

**Left deferred at scope (2026-12-12, scope decision under the lead's promote-if-small pre-ruling):** sized medium, not small. It owes a spec ruling on arm versus sibling and a new knob, and it buys nothing here until this tree arms the gate: a verb source for the gate binary's arms with its freshness gate, then a drain of whatever the tree arm finds across the queue and governed prose.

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

### path-names-manifest-names

the asking adopter retired its names lint on check-tree-terms (manifest and file contents) and check-path-names (paths), and no other consumer asks.

### backlog-verdict-plan-gate

A doctrine-kit check refusing an audit plan whose verdict lacks per-item evidence, design-pending on a plan grammar and home kit, dormant since no adopter ranks it.

### release-body-existing-compare

The release job's existing-Release branch, the byte-exact body compare and rewrite of installer/SPEC.md §The release body, has never run live; read its log on the next natural re-run of a tag's release job, never forcing one.

### release-runner-capacity-cancel

macOS arm64 hosted-runner capacity cancels on a release day read as reds in advisory and forced publish leg re-runs; a retry or a cancel-aware advisory read would absorb them.

### brevity-kit-block-exemption

check-brevity cannot be exempted for an over-cap kit-written bullet inside an adopt block, since the marker line above is the block's begin marker and in-block edits revert.

### dispatch-write-rights-guard

A launch-time guard checking a dispatch's declared writes against the agent type's write rights, the mechanism half of the doctrine rule the typed sweep agents now hold by convention.

## Done

