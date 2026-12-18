# TASK-QUEUE.md — Checkwright work queue

## Iteration: adopter-defect-pass

  **Set record**

  **The unit set (operator direction, 2026-12-18, lead-relayed: adopters' asks and fixes first, then other useful work, closing on a release; set decided at scope on the lead's grant, 2026-12-18):** 16 units, about 4.75 build sessions by the entries' figures, plus a spec stage. Debt, promoted here: `confinement-shared-readers`, `crate-arms-worktree-key`, `ordered-list-marker`, `gate-output-shared-registry`, `audit-findings-no-history`, `audit-due-gates-dir`, `enforcement-file-collision`, `stage-entry-unstamped-inert`, `declaration-cohort-exit-class`, `exemption-interior-binding` and `valve-token-inline-code`. Left Deferred for spec to author and promote: `unread-root-selector`, `direction-reach-selector`, `count-collections-append`, `surface-dup-inner-colon` and `readonly-child-gate-arms`. Adopters asked for or reported `unread-root-selector`, `direction-reach-selector`, `ordered-list-marker` and the five lead-ruled defects (lead decision, 2026-12-18). The three feature asks the judge weighed add no unit (lead decision, 2026-12-18).

  **Left out (2026-12-18, scope decision):** `suite-reuse-reach`, on its measured 33 of 260 fix commits, leads the next evidence-kit set. `configured-read-exit-sweep` spans 59 crate files across the gate-sdk and lifecycle-kit batches and would serialize them. `test-path-spelling-lint` and `published-post-immutability` share no surface with the set. `windows-config-hook-double-run` and `publish-run-edge-cases` need a Windows push or remote runs mid-iteration. `docs-cochange-gate` and `tree-terms-prune-retire` wait on their own start conditions, and `adoption-health-survey` is several iterations' work. `site-documents-unreleased` was weighed on its recurrence, stamped here because an adopter asked for the pinned SPEC the lockfile's commit already gives (lead decision, 2026-12-18): it carries one date against a threshold of 2 and is a design-pending site question with no adopter blocked. `external-state-owner-mode` stays closed, since no adopter wants a gate to read its own engine's state, so its reopen trigger is unmet (lead decision, 2026-12-18, corrected the same day).

  **Composition (2026-12-18, scope):** bundled — two adopter features on guard-kit and doctrine-kit, the adopter-reported defects on canon-kit, gate-sdk and lifecycle-kit, and same-surface debt on each; drain 16 against inflow 4.6; fixed 36.48 per-unit 5.11 floor 8.

  **Supersession (2026-12-18, scope):** `unread-root-selector` — ordered by `confinement-shared-readers`, which lands first, since without it `refuse` denies every nested child. `direction-reach-selector` — ordered by `ordered-list-marker`: both change `check-direction-entries`, so the marker fix lands first and the selector's cases read it. `count-collections-append` — shares `native/src/spec.rs` with `ordered-list-marker`, so one batch carries both. `configured-read-exit-sweep` — adjacent to `enforcement-file-collision` at `enforcement_fresh.rs`; the sweep is left out, and that site's exit is the sweep's. Names searched: child_transcript, list_marker_end, is_list_item, COUNT_COLLECTIONS, DIRECTION_REACH, registry::resolve, ENFORCEMENT_FILE, audit-due, valve_reason, gate_verdict_bin.

  **Push need (2026-12-18, inside the budget):** 1 against a budget of 1 to 2, the closing push. No unit reads a remote run before close. The release spends the post-tag push.

  **Spec obligations (2026-12-18, scope decision):**

  - Author and promote the five features: `unread-root-selector` (guard-kit/SPEC.md), `direction-reach-selector` (doctrine-kit/SPEC.md), `count-collections-append` (canon-kit/SPEC.md), `surface-dup-inner-colon` (canon-kit/SPEC.md) and `readonly-child-gate-arms`' design half (delegation-kit/SPEC.md), sizing that half against the saving.
  - Rule the open questions the debt entries name: `audit-findings-no-history`, `enforcement-file-collision`, `valve-token-inline-code`, `declaration-cohort-exit-class` and `exemption-interior-binding`.
  - The set spans guard-kit, doctrine-kit, canon-kit, gate-sdk, lifecycle-kit and delegation-kit, so the audit stage runs.

  **Unit-set change (lead decision, 2026-12-18, landed at spec):** the adopter's answer showed `gate-output-shared-registry` misread their report, so it is split. `gate-output-literal-lines` carries their defect, the static half's member-file-only read stated and its refusal naming the rule; the parent keeps the registry copies, which stand on their own. 17 units, the child a small mechanical addition to S.

  **Build obligations (2026-12-18, scope decision):** six batches in two waves; each batch's file set is read from its entries, so the lead orders a batch after another where a landing finds an overlap.

  - **G, guard-kit, design-bearing:** `confinement-shared-readers`, then `unread-root-selector`.
  - **C1, the shared spec reader, design-bearing:** `ordered-list-marker`, then `direction-reach-selector` and `count-collections-append`; it runs the canon-kit and doctrine-kit fixture suites and the crate's tests.
  - **L, lifecycle-kit, design-bearing:** `audit-findings-no-history`, `audit-due-gates-dir` and `stage-entry-unstamped-inert`.
  - **W, worktree reach, design-bearing:** `crate-arms-worktree-key`, a diagnosis first, and `readonly-child-gate-arms`; after G (lead decision, 2026-12-18, at align), since both edit `native/src/guard/rules/reach.rs`' `worktree_confinement` arms, guard-kit/SPEC.md §The generic ruleset and `guard-kit/gate-tests/worktree-confinement.test.sh`, so G and W land in that order though both run in wave one.
  - **C2, canon-kit, design-bearing:** `valve-token-inline-code` and `surface-dup-inner-colon`; after C1, since both edit canon-kit/SPEC.md.
  - **S, gate-sdk, mechanical for `gate-output-shared-registry` and `gate-output-literal-lines` and design-bearing for the rest:** `gate-output-shared-registry`, `gate-output-literal-lines`, `enforcement-file-collision`, `declaration-cohort-exit-class` and `exemption-interior-binding`; after W, since both edit gate-sdk/SPEC.md.
  - **Side by side:** wave one runs G, C1, L and W; wave two runs C2 and S.

  **Close obligations (2026-12-18, scope decision):** this close releases (operator direction, 2026-12-18, lead-relayed), since every batch changes shipped mechanism that adopters run or read.

---

## New Features

### unread-root-selector

[spec: SPEC-unread-root-selector.md]

An adopter asked that a confinement-root declaration the hook could not read refuse rather than advise. Today an unread dispatch prompt only advises, and a linked worktree's roots alone apply.

**Deliverable:** feature: a selector `GUARD_KIT_UNREAD_ROOT` over `off`, `advise` and `refuse`, default `advise`. Under `refuse`, an unread declaration reads as malformed where no linked worktree gives roots, in both `write-confinement-guard` and rule `worktree_confinement`, through `host::confinement_for` and a `Source::Unread` refusal naming the unread path and its remedies. It is a selector apart from `GUARD_KIT_UNREAD_POSTURE`, because the marked-sites principle excludes a decline no form of the call removes.

**Cost while deferred:** an adopter wanting a fail-closed confinement gets an advisory. About one build session with its prerequisite [confinement-shared-readers](#confinement-shared-readers), without which `refuse` denies every nested child, inferred. Filed 2026-12-18 by adopter-efficiency-pass' close from its inbox bullet, the adopter's ask judged accept-reshaped (lead decision, 2026-12-18). Owner lookup: `UNREAD_ROOT`, `unread declaration` in this file and the disposed-findings record, none; owner guard-kit/SPEC.md §The declared confinement root.

### direction-reach-selector

[spec: SPEC-direction-reach-selector.md]

An adopter asked to arm `check-direction-entries` without its assertion A reading every class match outside a named entry as an unrecorded direction; the ask was judged accept-reshaped (lead decision, 2026-12-18).

**Deliverable:** feature: a selector `DOCTRINE_KIT_DIRECTION_REACH` over `every`, `dated` and `off`, default `every`. Under `dated`, a class match outside a named entry is a stamp only where `, ` and a digit follow it, the predicate the code-span reading already applies. `off` skips A while B and C still run, and an unknown value exits 2. Honest limit under `dated`: a mistyped separator goes unseen. Three cases join `check-direction-entries.test.sh`.

**Cost while deferred:** the adopter cannot arm the gate. Small, inferred. Filed 2026-12-18 from a gap-inbox bullet the lead wrote after adopter-efficiency-pass' close. Owner lookup: `DIRECTION_REACH`, `assertion A` in this file and the disposed-findings record, none; owner doctrine-kit/SPEC.md §check-direction-entries and §Knob defaults.

### count-collections-append

[spec: SPEC-count-collections-append.md]

canon-kit/SPEC.md says a consumer appends its plurals to `CANON_KIT_COUNT_COLLECTIONS`, but setting the knob replaces the seven defaults: an adopter's planted "two rules" passed with only `panels` set.

**Deliverable:** feature: the SPEC says the knob replaces, and `CANON_KIT_COUNT_COLLECTIONS_EXTRA` appends, as `GATE_SDK_PRUNE_EXTRA_DIRS` does for the prune set, so a consumer may both drop a default plural and add its own (Policy-as-choice; scope decision, 2026-12-18, on the lead's grant of the choice). Every reader of the count adapter takes the union, with a fixture case and a release declaration.

**Cost while deferred:** a consumer following the SPEC silently loses the default nouns. Small, inferred. Surfaced 2026-12-18 by an adopter's report, ruled a defect (lead decision, 2026-12-18). Owner lookup: `COUNT_COLLECTIONS` in this file and the disposed-findings record, none; owner canon-kit/SPEC.md §check-manifest-count.

### surface-dup-inner-colon

[spec: SPEC-surface-dup-inner-colon.md]

`check-surface-duplication` reads four definition lead-ins, `**Term.**`, `**Term**:`, `**Term** —` and `**Term** -`, and not `**Term:**`, the colon inside the bold run and the colon analogue of the dotted form. `surface-duplication-bold-colon` widened the set to `**Term**:` alone, as its contract named; `definition_lead_in` in `native/src/gates/surface_duplication.rs` tests the byte before the closing `**` for `.` only.

**Deliverable:** feature: spec rules whether the inner colon joins the lead-in set; if it does, the reader, a `bad/` fixture case and a release declaration.

**Cost while deferred:** a definition duplicated in that form passes. Under an hour of build, inferred. Filed 2026-12-14 by canon-adopter-ask-pass' close from its spec's inbox bullet. Owner lookup: `Term:`, `bold-colon` in this file and the disposed-findings record, the done slug only; owner canon-kit/SPEC.md §check-surface-duplication.

### readonly-child-gate-arms

[spec: SPEC-readonly-child-gate-arms.md] [recurrence: 2026-12-17]

A read-only child isolated in a worktree does not reach the gate binary, though a route exists. The front end, `bash gate-sdk/bin/run-gates.sh`, links the main checkout's binary into the worktree where the two source stamps agree (gate-sdk/SPEC.md §lib/gate.sh, `gate_verdict_bin`); run from a worktree of a clean head on 2026-12-17, it linked and answered. A child that calls the main checkout's binary by absolute path is refused by the shell guard. One derived the command-knob roster by grep, and each judge and reviewer of hook-loop-adopter-pass compiled its own copy, several minutes of build time apiece. Two causes are open: nothing the refused child reads names the front end, and under a stamp that differs, as in the middle of a build batch, no route exists.

**Deliverable:** feature, per the amendment: the refusal, the `isolated-child` clause and isolation cost (4) name the front end, mechanical; under a differing stamp the dispatcher runs the arms in the main checkout and carries their output in the prompt, design-bearing and adding no mechanism (spec decision, 2026-12-18, sized against minutes of build per reviewer).

**Cost while deferred:** minutes of compiling per reviewer, or an oracle emulated by grep (Oracle-first). A quarter of a build session, inferred. Surfaced 2026-11-14 by a consultation's dispatcher; recurred 2026-12-17 at hook-loop-adopter-pass, folded at its close. Owner lookup: `READONLY`, `isolated`, `gate_verdict_bin` in this file and the disposed-findings record, this entry alone; owner delegation-kit/SPEC.md.

## Technical Debt

### confinement-shared-readers

Two inputs of guard-kit/SPEC.md §The declared confinement root are read on private paths beside the shared readers.

- `native/src/guard/confinement.rs` derives a child's transcript itself, `agent-<id>.jsonl` under the session's `subagents/` dir, beside `hook::binding::child_transcript`. It takes neither the payload's child-transcript key nor the nested-agent route, so a child dispatched by an agent that declared a root reads as undeclared.
- `native/src/hook/write_confinement.rs` accepts the payload's working directory through `walk::path_root`, which roots a leading backslash on every host, where the fold roots one on Windows alone (`host::rooted`). On a Unix host a backslash-led payload cwd with a relative path is read against that cwd rather than the hook's own.

**Deliverable:** fix: fold the transcript read onto `hook::binding::child_transcript` and the cwd test onto `host::rooted`, with unit tests pinning the nested child and the backslash-led Unix cwd.

Honest limit: whether the harness ever sends a backslash-led cwd on Unix is unknown, since none was seen; the fold is owed either way.

**Cost while deferred:** a nested child under a declared root is unconfined, and the selector [unread-root-selector](#unread-root-selector) cannot land before this. About a quarter of a build session, inferred. Filed 2026-12-18 by adopter-efficiency-pass' close from two inbox bullets. Not fixed at the drain: both move a confinement verdict, a nested child's write from allowed to refused and a backslash-led cwd's relative write from allowed to judged, and the close binding promotes a verdict-moving guard change rather than landing it. Owner lookup: `child_transcript`, `confinement root`, `path_root` in this file and the disposed-findings record, none; owner guard-kit/SPEC.md §The declared confinement root.

### crate-arms-worktree-key

`check-crate-arms` in a linked worktree refused at exit 2 although the worktree's crate source matched the main checkout's HEAD and the main checkout's scratch dir held a record under the same name that its own run accepted, so the worktree computes a different key than the record carries. It was measured in a detached worktree at HEAD with no crate edit. The toolchain and untracked probes read the same by hand; the source stamp was not recomputed. The record path itself resolves against the main checkout's root (gate-sdk/SPEC.md §check-crate-arms).

**Deliverable:** fix: find which half of the key differs in a worktree holding the main checkout's source and make the main checkout's record answer for it, with a case beside the linked-worktree tests.

The cause is unfound; finding it is the deliverable's first step.

**Cost while deferred:** a parallel batch reads the gate as not yet run, which costs nothing at landing since the batch lands from the main checkout, but the record-from-main path answers for no identical source. About half a build session, inferred. Filed 2026-12-18 by adopter-efficiency-pass' close from its inbox bullet. Not fixed at the drain: the cause is unfound. Owner lookup: `check-crate-arms` in this file and the disposed-findings record, the set record's batch-order mentions only; owner gate-sdk/SPEC.md §check-crate-arms.

### ordered-list-marker

`list_marker_end` in `native/src/spec.rs` takes `-`, `*`, `+` and `N.` but not CommonMark's other ordered marker `N)`, so a bolded named direction entry under `1)` is refused [A] by `check-direction-entries`. doctrine-kit/SPEC.md says only "a list item". The reader is shared: `is_list_item` rides on it, and canon-kit's `check-command-liveness`, `check-docs-cmd`, `check-docs-page-repeat`, `check-manifest-count`, `check-prose-bounds`, `check-prose-tells` and `check-task-path-claim` call it, as do the paragraph splitters in `spec.rs`.

**Deliverable:** fix: the reader takes `N)`; canon-kit/SPEC.md §The shared spec adapters names the markers; a unit case in `spec.rs`, a `bad/` case for the direction entry, and the fixture suite of every kit whose gates read the shared paragraph units.

**Cost while deferred:** an adopter's `1)` list reds a gate on a well-formed entry, and every list reader splits such a list as one paragraph. Small, inferred. Filed 2026-12-18 from a gap-inbox bullet the lead wrote after adopter-efficiency-pass' close. Owner lookup: `list_marker_end`, `ordered marker` in this file and the disposed-findings record, none; owner canon-kit/SPEC.md §The shared spec adapters.

### gate-output-shared-registry

`native/src/gates/gate_output.rs` keeps private copies of the registry layer: its own `members` beside `registry::members`, its own `resolve_declaration` (which `check-gate-assertions` also calls) beside `registry::resolve`, and resolve dirs built from `walk::kit_roots_abs` rather than `registry::resolve_dirs`. `registry.rs` exists so no reader keeps such a copy. Read side by side, each copy is the shared logic, `resolve_dirs` alone trimming a kit root's trailing `/`, so no verdict differs today; the debt is the drift a later edit to one side opens. The adopter's report this entry first read as naming this layer named another defect, [gate-output-literal-lines](#gate-output-literal-lines).

**Deliverable:** fix: both gates read through `registry` and the private copies go; no verdict moves, so the fixture pairs and `gate-tests/check-gate-output.test.sh` are the oracle and no case is added.

**Cost while deferred:** a later edit to the registry layer leaves check-gate-output resolving a member differently from the runner that runs it. Small and mechanical. Found 2026-12-18 at scope; kept as its own unit because the copies stand apart from the adopter's defect (lead decision, 2026-12-18). Owner lookup: `gate_output`, `resolve_declaration` in this file and the disposed-findings record, none; owner gate-sdk/SPEC.md §check-gate-output.

### gate-output-literal-lines

`check-gate-output`'s static half reads a `# no-fixture:` member's own file alone (gate-sdk/SPEC.md §check-gate-output), so a member that is a thin wrapper, `exec`ing or sourcing a shared helper that prints the `<NAME>: clean (…)` and `help:` lines, is refused as carrying neither, though running it prints both. The section never says the lines must be literal in the member file. Split from [gate-output-shared-registry](#gate-output-shared-registry), whose reading of the adopter's report this replaces.

**Deliverable:** fix: §check-gate-output states that the static half reads the member's own file and never a helper it sources or execs, so a no-fixture member carries both lines literally or takes a fixture pair, whose runner asserts on real output; both refusal blocks name that rule and the two remedies, a unit case pins the text, and a Gate-authoring changes declaration states the rule. Following the helper is refused: a wrapper names it through a shell expansion a lexical reader cannot resolve, and a knob naming helpers would be a second registry. No verdict moves (lead decision, 2026-12-18).

**Cost while deferred:** an adopter whose wrapper gates print both lines is refused by a message that does not say why. Small and mechanical: one SPEC paragraph and two refusal blocks. Surfaced 2026-12-18 by an adopter's report, re-read on the adopter's answer (lead decision, 2026-12-18). Owner lookup: `gate_output`, `literal` in this file and the disposed-findings record, none; owner gate-sdk/SPEC.md §check-gate-output.

### audit-findings-no-history

`check-audit-findings --tree` fails where the judged tree has no git history, which is the tree a judged run produces. With no repository it exits 2, "not a git repository — the tree assertion reads rev's tree"; in a repository whose history lacks `rev`, every record reds as "rev names no commit".

**Deliverable:** fix: where there is no history to read, meaning no git repository, an unborn `HEAD`, or a shallow repository whose history lacks `rev`, assertion C reads each cited `path:line` against the working tree, holds `rev` to its 40-hex shape alone, and the clean line names `rev` unchecked and why. A full history lacking `rev` stays red, since there the absence is evidence. lifecycle-kit/SPEC.md §check-audit-findings states it and drops *no git repository in a mode running C* from its exit-3 list, and `gate-tests/check-audit-findings.test.sh` pins the three readings and the red. Ruled over the inert reading because the working-tree read keeps the location check on the tree a judged run produced, which is `rev`'s; its honest limit is a working tree moved past `rev` (spec decision, 2026-12-18).

**Cost while deferred:** a run judging a history-less tree cannot use the tree check. Small, inferred. Surfaced 2026-12-18 by an adopter's report, ruled a defect (lead decision, 2026-12-18). Owner lookup: `check-audit-findings`, `rev` in this file and the disposed-findings record, none; owner lifecycle-kit/SPEC.md §check-audit-findings.

### audit-due-gates-dir

`--emit audit-due` reads `LIFECYCLE_KIT_AUDIT_ROSTER_FILE` from the knob file under the gates directory, whose locator `GATE_SDK_GATES_DIR` defaults to `scripts` and no file can set. A scheduler calling the arm in a tree whose gates directory is elsewhere reads no knob file, and the refusal names the empty roster knob, never the locator. lifecycle-kit/SPEC.md §The due query says nothing of it.

**Deliverable:** fix: §The due query names the locator a machine caller exports, and the empty-roster refusal names the knob file it read or found absent and the locator as the remedy; the `error.json` golden is unchanged, the message being stderr.

**Cost while deferred:** an adopter's scheduler meets a refusal pointing at the wrong knob. Small, inferred. Surfaced 2026-12-18 by an adopter's report, ruled a defect (lead decision, 2026-12-18). Owner lookup: `audit-due`, `GATE_SDK_GATES_DIR` in this file and the disposed-findings record, none; owner lifecycle-kit/SPEC.md §The due query.

### enforcement-file-collision

`GATE_SDK_ENFORCEMENT_FILE` defaults to `docs/enforcement.md`, a path an adopter may already hold as an ordinary page: selecting `check-enforcement-fresh` reds it as stale, and the regeneration it names overwrites it. The emitted head also carries this site's navigation front matter (`nav_parent: value`), a kit literal of this repo's site.

**Deliverable:** fix: the gate refuses a page that lacks the emitter's generated line at exit 2, naming the page and `GATE_SDK_ENFORCEMENT_FILE` as the remedy, and never prints the overwriting regeneration for it; the default path stays, so this repo binds nothing new. The front matter moves to consumer config: an indexed `GATE_SDK_ENFORCEMENT_FRONT_MATTER`, one front-matter line per element, default empty for no front-matter block, which this repo binds to its three lines with a Knob changes declaration. A `gate-tests/` case pins the refusal. Ruled over the namespaced default because a refusal guards every path an adopter may bind, the default included, where a new default only makes the collision rarer (spec decision, 2026-12-18).

**Cost while deferred:** an adopter selecting the gate risks its own page. About a third of a build session, inferred. Surfaced 2026-12-18 by an adopter's report, ruled a defect (lead decision, 2026-12-18). Owner lookup: `ENFORCEMENT_FILE`, `enforcement.md` in this file and the disposed-findings record, none; owner gate-sdk/SPEC.md §check-enforcement-fresh.

### stage-entry-unstamped-inert

`check-stage-entry` and `check-stage-evidence` red at exit 1 on the unstamped state file init seeds, naming the file but not `LIFECYCLE_KIT_STATE_FILE`. `inert-gate-verdict`'s optional-subject reading (gate-sdk/SPEC.md §Output contract) would read an unstamped file as not applicable. Distinct from `inert-gate-verdict`: the follow-on its diagnosis split off.

**Deliverable:** fix: both gates read an unstamped state file as not applicable, naming the knob, with their lifecycle-kit SPEC sections and a fixture case each.

**Cost while deferred:** a tree that installs the state file without running the machine carries two reds it cannot act on; init registers neither gate today. About half a build session, inferred. Filed 2026-12-13 by adopter-verdict-pass' close from its inbox bullet; →fix failed because it moves a lifecycle-kit verdict, more than a cause line. Owner lookup: `unstamped`, `check-stage-entry` in this file, none live; owner lifecycle-kit/SPEC.md §The stamp protocol.

### declaration-cohort-exit-class

Two statements of gate-sdk/SPEC.md give one fault two exit codes. §Output contract makes a grammar error in a file its reader wrote a 2. §The declaration cohort has `check-release-bump` refuse an unparsable version at 3, and `check-release-declaration-parity` returns 3 for a note's grammar; each has a test pinning it.

**Deliverable:** debt: the cohort is no exception. A version token and a note's grammar sit in files the caller wrote, which §Output contract puts at 2, and its exit 3 was the shell port's parity, never a ruling. Move every grammar refusal of both gates to 2 with their tests: each `parse_version` site, a tag's included, a newest note missing a roster section, the declaration surface's missing header line and `note_tokens`, while a file that cannot be read stays at 3. Then rewrite §The declaration cohort's *at exit 3* sentence, and declare the moved exit under Behavior changes (spec decision, 2026-12-18).

**Cost while deferred:** a caller reads 3, could not run, where the fault is its own to fix. An hour, inferred. Filed 2026-12-17 by direction-capture-pass' close from the build's bullet; its two repo-only sites were fixed at the drain, and this remainder was not, because two spec statements contradict and a shipped gate's exit would move. Owner lookup: `declaration cohort`, `exit class` in this file and the disposed-findings record, none live; owner gate-sdk/SPEC.md §Output contract.

### exemption-interior-binding

An indexed exemption element whose last word is not a binding but whose interior holds a binding-shaped word (`docs/a.md task:closed junk`) loads as one value, the stray binding silently unread. gate-sdk/SPEC.md §The exemption-width policy refuses a binding-shaped head word only where the last word binds, so this shape is unruled.

**Deliverable:** fix: any binding-shaped word before an indexed element's last word is refused at config load under every policy, whether or not the last word binds, with a row in `gate-tests/exemption-width.test.sh` and §The exemption-width policy's sentence widened to say so. Ruled over a stated limit because the shape is a mistyped binding whose silent reading is wider or unexempted; the refusal's honest limit is a literal path holding a space then a word opening `task:` or `permanent:`, refused though it names a file (spec decision, 2026-12-18).

**Cost while deferred:** a mistyped bound exemption is read as an unbound value, unexempted under `file` or silently wider elsewhere. A refusal arm plus a row, inferred. Filed 2026-12-11 by adopter-order-pass' close from the build's inbox bullet on `exemption-binding-head-word`, a residual shape and not a recurrence. Owner lookup: `binding-shaped`, `interior` in this file and the disposed-findings record, none; owner gate-sdk/SPEC.md §The exemption-width policy.

### valve-token-inline-code

The per-line exemption readers take a valve token anywhere on a line, inline code included, so a doc line that only mentions a valve, as in a backticked `reach-exempt: <reason>`, exempts itself. `valve_reason` in `native/src/gates/task_path_claim.rs` is the reader `check-doc-reach`, `check-rule-id-coverage`, `check-task-label-resolution`, `check-restatement-patterns` and `check-task-path-claim` share; `citation_link.rs`, `docs_page_repeat.rs` and `pendency_contradiction.rs` carry the same body, and `harness_literal.rs` and `portability_floor.rs` read the same raw line through `token_reason`.

**Deliverable:** debt: a valve token inside a code span, as the shared `code_spans` reader finds one, is a mention and never a valve, on a markdown file; on any other file the line is read whole, since a code comment has no code-span form, and a token in a string literal there stays a valve, the honest limit. One shared reader in the crate's shared adapters takes the token and the file's kind, finds the first occurrence outside a span, and ends the reason at an HTML comment's closer; every copy above folds onto it, with a unit case per caller, a `bad/` fixture case, canon-kit/SPEC.md §The shared spec adapters naming the reader, and a New and tightened gates row per gate it can newly red (spec decision, 2026-12-18).

**Cost while deferred:** a line documenting a valve escapes the gate the valve belongs to. About half a build session, inferred. Filed 2026-12-15 by receiver-trust-pass' close from its inbox bullet. Owner lookup: `valve_reason`, `inline code` in this file and the disposed-findings record, none; owner canon-kit/SPEC.md §check-doc-reach.

## Deferred

### domain-term-qualify

[cost: event/low] [surface: docs]

Existing prose uses scope, stage, track, lane, grant and queue bare where the domain model page, docs/domain-model.md, has them qualified. The scope survey of 2026-12-13 (survey record) counted, over 781 tracked markdown files, bare stage 4125, queue 2733, scope 1149, grant 601, lane 129 and track 37 hits, most of them compounds or mechanism names that stay.

**Deliverable:** debt: qualify each bare use carrying the delivery-tool sense, "scope stage", "iteration stage", "roadmap track", "test lane", "operator grant", "queue file", across SPECs, templates and docs pages, batched per kit; identifiers, skill names, stamp grammar and knobs stay. The `.claude/` directory is already qualified and out of this sweep. A judged sweep: which sense a hit carries is not decidable from its text, so no gate holds it.

**Cost while deferred:** a reader arriving from a delivery tool's vocabulary meets the bare words in the other sense. Several build sessions of judged reading, inferred from the counts. Filed 2026-12-13 at scope, split off the domain model page's unit when its sweep measured wide. Owner lookup: `qualif`, `scope stage` in this file, none; owner docs/domain-model.md.

**Detached from its landed slice (2026-12-14, lead triage ruling, option a):** this body no longer cites that slice, so the roadmap-lag arm reads no row for it, and its per-kit batches land as build batches of this one entry, never as queue splits; it stays untagged debt.

### task-id-source

[cost: event/high] [surface: canon-kit]

Eleven gates outside queue-kit read the queue file only to resolve a task slug: amendment-queue, deprecation-task, supersession, todo-task-liveness, provenance-seam's queue-slug arm, evidence-baseline, evidence-manifest, test-control and gate-exemption-tasks, and line-width and fence-balance as exemptions. A tree tracking work in a delivery tool keeps a stand-in queue file for them alone. The count is an adopter's, not re-run here.

**Deliverable:** feature, design-pending: a task-liveness command knob a delivery tool answers, as an alternative to the queue file, read by every one of those gates; spec settles the command's contract and whether one knob serves three kits.

**Cost while deferred:** an adopter with its own delivery tool maintains a second work record for these gates. About a spec session and a build session across canon-kit, evidence-kit and gate-sdk, inferred. Filed 2026-12-13 into the inbox after adopter-verdict-pass' close from an adopter's domain-model review. Owner lookup: `task-liveness`, `stand-in queue` in this file and the disposed-findings record, none live; `per-gate-surface-knob` is adjacent and distinct, its subject the source corpus; owner queue-kit/SPEC.md §The queue format.

**Amended 2026-12-17 (lead decision on a second ask):** todo-task-liveness, deprecation-task and supersession already take `CANON_KIT_TASK_LOOKUP_CMD`, so eight of the eleven remain, and the second ask names `check-gate-exemption-tasks`. Proposed home: `GATE_SDK_TASK_LOOKUP_CMD` with a timeout knob, default empty, under the canon-kit resolver's answer contract, the canon-kit knob deriving its default from it as the queue-file knobs do. An extension, not a recurrence.

### marker-block-freshness

[cost: event/low] [surface: gate-sdk]

No shipped gate byte-compares a marked block in a hand-written page against a consumer-declared emitter command, so each adopter writes its own freshness gate, and this tree's fresh-gates repeat that shape.

**Deliverable:** feature, design-pending: one gate over a packed knob of rows (page, block key, command, input globs) that declares `# projection:` through the knob and couples on the input globs, weighed against the shell escape hatch that already serves a consumer.

**Cost while deferred:** each adopter hand-writes one gate per generated block. About a build session with a spec ruling, inferred. Filed 2026-12-13 into the inbox after adopter-verdict-pass' close from an adopter's ask. Owner lookup: `marker block`, `freshness` in this file and the disposed-findings record, none live; owner gate-sdk/SPEC.md §check-projection-roster, the projection declaration it reads.

### brief-budget-hold-overclaim

[cost: event/low] [surface: context-kit]

context-kit/SPEC.md §Testing says a worst-case brief at every block's largest realistic size fits the default budget, so a fold that stops fitting reds at build time. The unit test in `native/src/hook/session_context.rs` builds hand-sized blocks and calls `fit`, never `brief`, so a production command, frame or added block growing past the budget stays green.

**Deliverable:** fix: spec rules between driving `brief` with controlled command outputs and narrowing the claim, then the test or the SPEC sentence lands.

**Cost while deferred:** the SPEC asserts a hold no test makes. A fifth of a build session, inferred. Filed 2026-12-13 by adopter-verdict-pass' close from the second vendor's review. Owner lookup: `worst-case brief`, `budget` in this file and the disposed-findings record, none live; owner context-kit/SPEC.md §Testing.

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

### test-path-spelling-lint

[cost: event/low] [surface: native]

A Windows-only test-path defect recurred two iterations running (a748c10a4, then 439f64df9): production built a run dir with `walk::child`, which joins with a forward slash, while its tests built the expectation with `Path::join`, a backslash on Windows. Both went red only on the remote `crate-tests-windows` legs (gates runs 49116565915 and 49164942338), each costing a push to find.

**Deliverable:** debt: one shared expected-path constructor the crate tests call wherever production composes through `walk::child`, or a lint (a `check-path-dialect` arm or a sibling) flagging a test comparing a `walk::child`-built path against a `Path::join`-built expectation, with a fixture pair.

**Cost while deferred:** each recurrence costs a remote round and a push. About a third of a build session, inferred. Filed 2026-12-14 by agent-dir-adopter-pass' close drain from a 2026-12-14 build bullet; re-verified: both commits exist and `walk::child` joins with `/` in native/src/walk.rs. Not fixed at the drain: a lint is a born-native gate with a fixture pair. Owner lookup: `walk::child`, `Path::join` in this file and the disposed-findings record, none; owner gate-sdk/SPEC.md §check-path-dialect.

### cache-ttl-writeless-request

[cost: event/low] [surface: drift-kit]

The cache-TTL arm gives a request that writes nothing no recorded TTL, so it prices as recorded at both TTLs (drift-kit/SPEC.md §The cache-TTL arm, the as-recorded clause): a pure cache read after a ten-minute gap stays a read at 5m, where the prefix would have expired and been rewritten. The suggestion leans to 5m for a type whose turns mostly read.

**Deliverable:** debt: carry the chain's last recorded TTL onto a write-free request, or state the bias as the arm's honest limit; spec settles which.

**Inferred, not run:** the bias's size — one 1h write then two pure reads ten minutes apart prices 400 against 700 as landed and 900 against 700 rewritten, at write 3/6 and read 0.5; a fixture transcript of that shape through `--cache-ttl`.

**Cost while deferred:** a read-heavy type's suggestion understates 1h. About a tenth of a build session, inferred. Filed 2026-12-11 from cache-ttl-binding's close, from its second-vendor review's inbox bullet. Owner lookup: `as-recorded`, `cache-ttl`, `write-free` in this file and the disposed-findings record, none; owner drift-kit/SPEC.md §The cache-TTL arm.

### user-scope-settings-audit

[cost: event/high] [surface: guard-kit]

A manual cleanup found five live defects in an operator's user-level settings that nothing reads: allow rules naming an absent script, a read-looking allow that can write (`sed -n`), an `autoMode` list missing the defaults splice so the built-in environment entries were silently replaced, shadowing (per-model `modelSettings` keys over the top-level key; a user-level `subagentPromptCacheTtl` while the tree's agents declare `cacheTtl`), and project-specific absolute paths at user scope.

**Deliverable:** feature: `compare-settings-allow` (advisory, close audit) extended to read the user-level settings file for those five classes, advisory because user scope is off-tree and not hermetic; and one hermetic gate refusing a tracked project settings file carrying `autoMode`, which the harness ignores at project scope.

**Operator direction, 2026-12-11 (lead-relayed, not a ruling):** the extension and the hermetic gate.

**Cost while deferred:** each such defect lives until a manual audit finds it. One spec amendment plus half a build session, inferred. Filed 2026-12-11 by the lead's gap bullet after price-class-pass' close, promoted at the next scope. Owner lookup: `compare-settings-allow`, `autoMode`, `user-level`, `user scope` in this file and the disposed-findings record, none; owner guard-kit/SPEC.md §compare-settings-allow.

### kpi-loop-doctrine

[cost: event/low] [surface: doctrine-kit]

The craft rule *Name the revert signal first* names a baseline and a revert signal before a process change lands and leaves the rest to the adopter. Nothing holds a measure to a target or schedules its re-measure, and this repo's drift report carries measures with no baseline, target or decision count. Adopter evidence: a one-shot triage notice ignored for five days, an advisory hint ignored 85 times in 157.

**Deliverable:** feature: extend *Name the revert signal first* into the loop (operator aligns objectives; the session sets KPIs, targets and means, re-measures and adjusts) rather than adding a rule. Each consumer binds its KPIs under Policy-as-choice. No default period: re-measure on the counted event and decide after N events sized from the measured rate, a daily read the floor, a KPI pausing with its objective. The re-measure is a tool's or a duty's, never memory's. Means rank: remove the cause, derive, deterministic check, read. This repo binds three or four drift measures with baselines and targets, governance share priced before it leads (today a byte proxy).

**Operator direction, 2026-12-11 (lead-relayed, not a ruling):** the loop, its home in *Name the revert signal first*, and running it here.

**Cost while deferred:** this repo's drift measures move with nothing deciding on them. One doctrine amendment, a drift-kit binding and this repo's KPI set, inferred at a build session; the priced share reads the weighted reading the landed `price-class-grammar` ships. Filed 2026-12-11 by the lead's gap bullet after adopter-order-pass' close, promoted at the next scope. Owner lookup: `revert signal`, `baseline` in this file and the disposed-findings record, the iceboxed [kpi-cost-per-unit](#kpi-cost-per-unit) only, a different measure; owner doctrine-kit/DOCTRINE.md, *Name the revert signal first*.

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

**Held out of platform-retire-adopter-pass (2026-12-16, lead ruling):** the one adopter asking ranks it last of its four asks and reports that its own landing step already refuses a wrong author or committer, so half a session buys little now.

### gate-budget-retirement-review

[cost: event/low] [surface: gate-sdk]

Enforcement-first buys a gate against a budget of count, runtime and maintenance, and nothing measures or holds the count: this repo's `scripts/gates.list` grows each iteration, and no audit-roster class asks whether a gate's cause can now be removed.

**Deliverable:** feature, design-pending: a kit check holding a consumer-calibrated gate-count budget, off among its settings (doctrine-kit/DOCTRINE.md, Policy-as-choice), and/or a cadence-keyed retirement review asking per gate whether its cause can be removed, either a shipped seed class under lifecycle-kit's `templates/audit/` or an arm; spec places it and settles the budget's unit.

**Adopter weight (2026-12-11, lead-relayed, not a ruling):** an adopter would adopt both halves if shipped as a kit check.

**Cost while deferred:** the battery grows with no review of what could retire. About half a build session with a spec stage, inferred. Filed 2026-12-11 by adopter-order-pass' close from the lead's inbox bullet. Owner lookup: `gate count`, `gate-count`, `retirement review` in this file, the disposed-findings record and the kit SPECs, none; owner gate-sdk/SPEC.md, lifecycle-kit/SPEC.md §The audit roster.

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

### task-economics-usage-source

[cost: event/low] [surface: drift-kit] [not-icebox-eligible: 2026-12-17 an adopter's ranked ask, ranked below the 2026-12-17 set since it gates nothing there; the next scope ranks it again]

drift-kit's `--task-economics` measures per-task tokens and cost from transcripts. An adopter already holds that measure as task rows in its own store, so the kit measures twice and the two figures can disagree.

**Deliverable:** amendment: a command knob sourcing per-task usage from the consumer, the transcript measure the default.

**Demoted (2026-12-09, adopter relay, lead decision):** the asking adopter reports it gates nothing there, so it ranks below that adopter's lint remainders.

**Adopter weight (2026-12-11, lead-relayed, not a ruling):** fourth in adopter A's order, on hold until 2026-12-17.

**Cost while deferred:** double measurement and divergent figures for that adopter. One spec amendment plus one build unit, inferred. Filed 2026-12-09 by enforcement-catalog-pass' close from the lead's inbox bullet; re-verified: drift-kit/SPEC.md §The task-economics arm takes its keys from `DRIFT_KIT_TASK_KEY_CMD` and its usage from transcripts alone. Not fixed at the drain, since it adds a knob. Owner lookup: `task-economics` in this file and the disposed-findings record, none; owner drift-kit/SPEC.md §The task-economics arm.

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

### adoption-health-survey

[cost: event/high] [surface: drift-kit]

Adopters and this project under-adopt shipped features, and convention capture does not fill: the knowledge-friction log held two lines at this close and no adoption-report filing exists.

**Deliverable:** feature, design-pending: a versioned failure-pattern catalog contract each product publishes (id, symptom, portable transcript probe, addressing feature, fix, a product-fault verdict), with a base set: owner-correction phrases first; a reinvented shipped feature; an absence claimed after a partial search; a waiver by opinion; adopted but never run; a bypassed product verb; repeated refusal of one shape; a habit left after a feature ships; an ignored adoption notice; dropped duty output; a guessed flag; an exemption over vendored text; an unanswered owner ask. A binary arm scans local transcripts in under ten seconds at close, then one batched clean-context judge. Findings leave only as closed fields (pattern id, version, count band, verdict), off by default, with a dry run of the exact bytes, approval per send, unknown fields refused, the judge skippable and toolless, and a private route over the peer request channel. A self-survey reads the product's own catalog. One adopter publishes its catalog once the schema exists, with a version field and one worked entry.

**Cost while deferred:** under-adoption is found only when someone notices it. Several iterations, inferred. Filed 2026-12-12 by self-provisioning-pass' close (operator direction, 2026-12-12). Owner lookup: `adoption-health`, `failure-pattern` in this file and the disposed-findings record, none; owner drift-kit/SPEC.md §The knowledge-friction loop.

**Extended 2026-12-13 (adopter evidence, filed after release-readiness-pass' close):** an adopter's data-free 200-row verdict table on 0.81.0 is the survey's first real example: armed 23, ready but unarmed 10, needs work 142, covered by its own tool 9, refused as subject absent 16. The 10 ready gates stayed unarmed because nothing turned a verdict into a task, so the survey closes only when each row is armed, has a live task, or is refused with measured proof, never as a table. Its result classes (does not resolve, not applicable until configured, asserted nothing, could not run, compared by name only) seed the verdict enum. **Slice taken (2026-12-13, lead decision):** that enum alone was authored as the feature roster's state column (gate-sdk/SPEC.md §The feature roster), and the rest of this entry stays deferred, citing it.

**Draft catalog format (operator direction, 2026-12-16, on lead proposal):** sent to one adopter, non-binding. Schema `failure-pattern-catalog/v1`: product, product_version, and patterns of id, symptom, probe (on: operator-turn, agent-text, tool-call or tool-result; match; exclude), addressed_by, since, fix, product_fault. **Adopter input for the spec:** a second, opt-in probe form for adopted-but-never-run, naming a read-only product command (fixed argv, no shell, a timeout, a closed JSON answer, a failure read as unknown); a dialect without lookaround or backreferences, its match per line or whole text stated; a hook-output source, never counted as operator words; an optional `min_hits` per session, default 1; an optional tool name on tool-call. The adopter ships no entries until the spec lands.

**First slice split out (2026-12-17, spec):** a shipped audit class over the feature roster landed as `feature-adoption-audit`; whether an arm is used stays here.

### discard-exit-verb

[cost: event/low] [surface: queue-kit]

A deferred entry discarded rather than landed has no exit but `--queue done`, since `check-task-conservation` reds a vanished live slug. The done section is no delivery claim (queue-kit/SPEC.md §The queue format), yet `--emit queue-shipped` reads a slug's newest move into it as its landing and reports it `shipped-in` the first tag holding that move, and the close's `peer-reply --landed` step marks its requests landed. `manifest-count-wrapped-line` left that way at canon-adopter-ask-pass' scope, and the arm reads it `unshipped 18268afb` today.

**Deliverable:** feature: a discard exit, a verb or a done-line marker, that `--emit queue-shipped` reads as no landing and the close's `peer-reply --landed` step skips; spec weighs a marker against the done section's no-disposition-token rule.

**Cost while deferred:** each discarded entry reads as shipped to the arm and its peer replies. A spec ruling and a third of a build session, inferred. Filed 2026-12-14 by canon-adopter-ask-pass' close from its scope's inbox bullet. Owner lookup: `discard verb`, `queue-shipped` in this file and the disposed-findings record, none; owner queue-kit/SPEC.md §The queue verbs and §The queue-shipped arm.

### command-liveness-tree-arming

[cost: event/low] [surface: canon-kit]

`check-command-liveness`'s flag arms landed inert, and this tree binds none of `CANON_KIT_COMMAND_LIVENESS_FLAGS`, `CANON_KIT_COMMAND_LIVENESS_FLAG_ROOT` or a verb source, so a renamed arm or flag of the gate binary keeps its old spelling in the queue and the governed prose until a reader runs it.

**Deliverable:** debt: generate a verb source from the gate binary's arms with every flag per path (a list file with a freshness gate comparing it to the generator, or the command knob); set `CANON_KIT_COMMAND_LIVENESS_FLAGS=closed` and `CANON_KIT_COMMAND_LIVENESS_FLAG_ROOT` to the binary's root; widen `CANON_KIT_COMMAND_LIVENESS_GLOBS` over the queue and the governed prose; drain the hits.

**Cost while deferred:** a stale arm spelling survives until a reader runs it. One generator arm, a freshness gate or command binding, a knob edit and a drain of unknown size, about one build session, inferred. Filed 2026-12-14 by canon-adopter-ask-pass' close from three inbox bullets, the lead's split of this tree's arming off `flag-span-arm-liveness`. Owner lookup: `FLAG_ROOT`, `verb source` in this file and the disposed-findings record, none; adjacent iceboxed [command-liveness-flags-fences](#command-liveness-flags-fences), the kit grammar rather than this tree's arming; owner canon-kit/SPEC.md §check-command-liveness.

### docs-cochange-gate

[cost: event/low] [surface: canon-kit]

An adopter asked for a gate holding a documentation page to co-change with its source. The flag-name case is already served by `check-docs-restatement-parity` and `check-command-liveness`'s flag arms; the residual was ruled accept-reshaped.

**Do not start** until an adopter reports, with a repro, a recurring miss the content recipe leaves.

**Deliverable:** feature, about one build session: canon-kit's `check-docs-cochange`. `CANON_KIT_COCHANGE_PAIRS[] = <source-glob> => <page>`, the page a tracked file, empty dormant; `CANON_KIT_COCHANGE_RANGE`, `staged` (the default, the index against HEAD) or `branch` (the merge base with `GATE_SDK_BASE_REF`); any source status counts, a page only on a non-whitespace diff; commit-msg tier; a valve trailer `Docs-Exempt: <page>: <reason>`, its key a knob and its reason mandatory, read through git's trailer parser, branch mode reading trailers across the range; exit 2 on a malformed element, an untracked page, a glob matching nothing or no merge base. Honest limits: it proves a touch, not correctness, and a squash drops trailers.

**Cost while deferred:** none until the start condition holds; meanwhile the content recipe catches a page drifting from its source. Filed 2026-12-14 by canon-adopter-ask-pass' close from the lead's adopter ruling. Owner lookup: `cochange`, `co-change` in this file and the disposed-findings record, none; owner canon-kit/SPEC.md.

### tree-terms-prune-retire

[cost: event/low] [surface: gate-sdk]

`GATE_SDK_TREE_TERMS_PRUNE_PATHS` stays live, documented as superseded by `GATE_SDK_PRUNE_PATHS`, which every walk reads; it is kept unchanged rather than aliased, since an alias would widen an existing binding from one gate to every walk.

**Do not start** until no known consumer binds it; an adopter moves its binding to the new knob on taking the release that ships it.

**Deliverable:** debt: retire the knob: a release Knob changes declaration (old to none), its knob row, the tree-terms reader and its gate-sdk/SPEC.md text removed, and a `.workflow/supersessions.txt` `task:` block naming the spelling.

**Cost while deferred:** one superseded knob carried in the reader and the SPEC. A tenth of a build session, inferred. Filed 2026-12-14 by prune-ledger-adopter-pass' close from its build's inbox bullet, the retirement following `prune-paths-knob` and not a re-filing of it. Owner lookup: `TREE_TERMS_PRUNE_PATHS`, `prune` in this file and the disposed-findings record, none live; owner gate-sdk/SPEC.md §check-tree-terms.

### windows-config-hook-double-run

[cost: event/low] [surface: gate-sdk]

On Windows the gate binary starts a chained prior hook through `git hook run`. That command also runs the hooks git's own configuration defines for the event, so one commit may run them twice: once from git and once from the nested start. The same command run on Linux at git 2.56.1 did run a config-defined hook twice; no Windows host has run it (inferred).

**Deliverable:** fix: reproduce it on a Windows host first. Then the nested start runs the chained directory's hook alone, disabling each configured hook that `git hook list` names, with a test on the Windows leg.

**Cost while deferred:** an adopter on Windows with both a chained tool and config-defined hooks pays a second run of those hooks, and a hook that is not idempotent acts twice. Half a build session, inferred. Filed 2026-12-17 by hook-loop-adopter-pass' close from its inbox bullet; distinct from `install-hooks-chain-loop`, which ended the chain's re-entry into itself. Owner lookup: `git hook run`, `config-defined` in this file and the disposed-findings record, none live; owner gate-sdk/SPEC.md §git-hook.

### suite-reuse-reach

[cost: iteration/low] [surface: evidence-kit]

`--run-validate` reuses a suite only over content equal outside one global list of ignored paths, so a fix anywhere else reruns every suite.

**Deliverable:** feature, design-pending: a suite may declare the paths it reads, and its line is reused while those hold still. Spec starts from the measured limit: of the last 260 fix commits here 227 touch `native/`, the crate every suite runs through, so a declared reach would have spared reruns on 33. A narrower reach has to come from the crate's own module edges. `--emit test-scope-plan` is the nearest mechanism and orders a workspace by package, where the crate is one.

**Cost while deferred:** a fix after a full pass reruns about 17 minutes of suites. No fix landed between a validate stamp and its evidence in the last five iterations, so the rerun is paid at close. Half to one build session with a spec ruling, inferred. Filed 2026-12-17 at scope (operator direction, 2026-12-17, lead-relayed). Owner lookup: `EVIDENCE_KIT_REUSE_IGNORE`, `reach` in this file and the disposed-findings record, the iceboxed [gate-battery-result-cache](#gate-battery-result-cache) alone, the battery's side; owner evidence-kit/SPEC.md §bin/run-validate.sh.

### publish-run-edge-cases

[cost: event/low] [surface: gate-sdk]

Two edges of the publish run are left standing. gate-sdk/SPEC.md §The shipped roster owns both.

- `pack`, `release` and `npm` run on `always()`, so an ordinary cancel given after the build legs end does not stop a publish. `!cancelled()` would, if it still holds where only a needed job was cancelled and the run was not.
- Re-running `pack` alone, with no Release yet and a stalled leg carried over from the attempt before, is refused, since the carried leg no longer reads as a stall. It fails safe, and `gh run rerun --failed` is the way on.

**Deliverable:** fix. For the first, an advisory run with a macOS stall whose `install-smoke-pwsh-windows` job runs behind the cancelled leg licenses `!cancelled()` in the publish jobs, and the force-cancel lines in that section and in RELEASING.md §The procedure go. For the second, the listing is in hand: a later attempt lists a carried leg with that attempt's creation instant and the earlier one's completion, so its wait reads negative. The arm then reads such a leg from the attempt that ran it.

**Cost while deferred:** a publish is stopped only by a force cancel, and a lone `pack` re-run costs one more wait for a runner. A quarter of a build session, inferred. Filed 2026-12-17 by cheaper-release-pass' close from two inbox bullets. Owner lookup: `cancelled()`, `always()`, `rerun` in this file and the disposed-findings record, none live; owner gate-sdk/SPEC.md §The shipped roster.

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

## Done

