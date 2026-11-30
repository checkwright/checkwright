# SPEC amendment: authority-claim

Pairs `ruling-claim-outside-ledger`, `disposition-basis-class` and `hotfix-ruler-literal-gate`. §The steering vocabulary defines six classes and says a ruling arrives only through the consult skill, so a "ruling" relayed from any other channel is misnamed. Nothing holds tracked prose to that. Three defects of one family sit in the tree or its history: prose labels as rulings what the ruling record never held, a release-disposition basis inflated a lead's call into an operator direction, and kit text fixed a hotfix ruler that the lead template's ruling-config slot binds. This amendment mints one gate, `check-authority-claim`, with an arm per defect. It states how a past disposition line is corrected, and it relabels every live instance.

**What the tree does today**, each bullet with the probe that settled it:

- The ruling record holds no ruling: `## The objectives` and `## The rulings` are empty (`git grep -n '^ruling:' -- TRAJECTORY.md`, no output). Its history added 32 `ruling:` lines, every one since retired (`git log -p --format= -- TRAJECTORY.md | grep -c '^+ruling:'`).
- Scope's census undercounted. The class's spellings over the repo corpus delta 5 binds hit 19 lines in 10 files. They are the queue (6), `scripts/guard-config.knobs` (5), `scripts/ci-build-artifact.sh`, `scripts/ci-macos-floor.sh`, `scripts/claim-classes.sh`, `scripts/install-transports.sh`, `scripts/payload-claims.sh`, `scripts/queue-config.knobs`, `native/targets.list` and `.claude/commands/close.md`, one each. Outside that corpus, `gate-sdk/bin/build-native.sh:3` and `native/src/sessions.rs:4` claim one each. The probe: delta 5's ruling-claim patterns through `git grep -c -i -E` over delta 5's globs.
- An operator direction spelled without its `, <date>` stamp sits on 20 lines of that corpus: the queue (20 matches on 17 lines, two inside inline code the gate holds out), `.workflow/disposed-findings.txt:9` and `:20`, and `.claude/commands/close.md:30`. The probe: `git grep -n -i -o -E "operator('s)? directions?.{0,16}"` over the same globs, less the stamped form.
- The v0.54.0 disposition line is gone from the live file, truncated at the next boundary (`git log --format=%h -S'release v0.54.0' -- .workflow/release-disposition.txt`, two commits). Its set record called the release a lead decision under the operator's delegation, not a ruling (`git show 298c27c36:TASK-QUEUE.md`, the set record).
- No hotfix-ruler literal remains in kit text. Delta 5's bound-authority patterns hit five lines in three files at the hotfix's parent, `doctrine-kit/DOCTRINE.md`, `lifecycle-kit/SPEC.md` and `lifecycle-kit/templates/lead.md`, and none at HEAD. The probe: `git grep -n -i -E` over the resolved kit roots less `gate-tests/`, at `8e94fa474^` and at HEAD.
- `check-provenance-seam`'s dated-attribution arm reads kit SPECs and the seam-surface globs only. A kit template, a README and the doctrine are outside its corpus, and an undated sentence passes it (canon-kit/SPEC.md §check-provenance-seam, its honest limits).

## What changes

### (1) The gate {design-bearing} {user-facing: the entries' deliverables — a gate reddening a ruling claim that names no ledger entry, an unstamped operator-direction basis, and a fixed hotfix ruler in kit text, inert until a consumer binds its patterns}

**Not yet applied** — lifecycle-kit/SPEC.md gains a section, `### check-authority-claim`, between §The ruling-staleness probe and §check-close-surfaces:

> Invariant: on the consumer's bound surfaces, a claim of an authority class states that class as §The steering vocabulary defines it. There are three ways to break that, and each is an arm: a ruling claimed outside the ruling record, a direction claimed without its stamp, and kit text fixing an authority that a consumer binds through a slot. The relay failure §The steering vocabulary names, a lead's call inflated into the operator's, leaves exactly these residues in tracked prose.
>
> **Three arms and a valve.**
>
> - **A — a ruling claimed outside the record.** Red (exit 1) where a `LIFECYCLE_KIT_RULING_CLAIM_RE` pattern matches on a `LIFECYCLE_KIT_AUTHORITY_CLAIM_GLOBS` surface and the matching paragraph names no ruling the record declares or ever declared. A name is any `ruling:` name of §The ruling-staleness probe's grammar, read by that probe's parser and matched as a lowercased substring of the paragraph. The record itself is out of the corpus.
> - **B — a direction claimed without its stamp.** Red where a `LIFECYCLE_KIT_STAMPED_CLASS_RE` pattern matches on the same surfaces and the match is not followed immediately by `, <YYYY-MM-DD>`, the stamp §The steering vocabulary writes.
> - **C — a bound authority fixed in kit text.** Red where a `LIFECYCLE_KIT_BOUND_AUTHORITY_RE` pattern matches in a markdown file under a resolved kit root, excluding `gate-tests/` and the amendment set. There is no discharge. A kit names the slot a consumer binds, never the authority it binds (§templates/lead.md, the ruling-config slot).
> - **Valve** — `authority-claim-exempt: <reason>` on the flagged line or the one above, the shared exempt window (canon-kit/SPEC.md §The shared spec adapters), in whatever comment leader the surface takes. The reason is mandatory: a reasonless valve is red.
>
> Each finding names its arm, the file, the physical line the match starts on and the matched text. Its `help:` line names the arm's remedies. For A: name the ruling as the record declares it, or restate the claim as the class it is (a direction stamped, a decision unstamped, advice stamped `consult advice, <date>`). For B: write the stamp. For C: name the slot. A paragraph yields a finding per match, since one paragraph can hold two claims.
>
> **Matching is the paragraph's, whitespace-normalized and ASCII-lowercased**, on the reading check-unmarked-claim takes and for its reason: a claim wraps as readily as it fits on one line. Fenced blocks and inline code spans are held out, as check-prose-tells holds them out. A stamp quoted as grammar is shown, not made.
>
> **Arm A is an existence test, never a currency test.** It asks whether the record ever held the ruling a claim names: one lookup over the record's history and its live text, the reader the release-disposition step's discharge rule takes, since a retired ruling leaves the live record and a claim citing it as evidence about the past is correct prose. Whether such a citation restates a retired ruling as live stays the ruling-staleness probe's escalation. No syntactic tell separates those two, and §The committed gap inbox demotes that judgment for this reason. A ruling the record never held has no such ambiguity: only the record holds rulings, so the claim misnames its class.
>
> **Arm B holds the stamp, not the truth.** A decision spelled as a dated direction passes, and only the session record tells the two apart. The stamp makes a direction's claim checkable against that record and the class greppable as one spelling.
>
> **Arm C's corpus is derived, not configured.** Kit text is every markdown file under a resolved kit root (gate-sdk/SPEC.md §Layout and configuration). A kit's SPEC, its templates, its README and a doctrine all fix the same slot, so a corpus knob would only re-list the roots. The amendment set is out because an amendment quotes the spelling it retires.
>
> **The patterns are consumer config, and every pattern knob defaults empty**, which leaves the gate clean and inert (gate-sdk/SPEC.md §The provenance seam). Which phrasings a project's prose claims authority in is a fact about its vocabulary. This SPEC is itself governed prose, so a kit roster of claim phrasings would match its own description of them, the ground check-unmarked-claim's roster rests on. A pattern is authored so that its own source text does not match it, since the knob file holding it may be on the corpus.
>
> **Fail-closed.** A bound `LIFECYCLE_KIT_RULING_CLAIM_RE` with an empty `LIFECYCLE_KIT_RULING_RECORD` exits 2 naming both knobs: a consumer that claims rulings and keeps no record has a configuration that contradicts itself. A scan root that is not a directory also exits 2. These exit 3: an unreadable corpus file or record, a pattern that does not compile, and a `git log` of the record that fails inside a repository. Outside a repository the history half reads empty, which is the fixture capability.
>
> **Honest limits.** A claim spelled outside every bound pattern passes. So does a surface outside the globs: code comments, and a capture or history-bearing file, are left out on purpose. A substring match can take a ruling's name from an unrelated noun.
>
> **Two alternatives were refused.** A kit-path scope knob on check-prose-tells would put an authority class into a style gate's phrase ban, and phrase bans are discharged forever by deleting the phrase (canon-kit/SPEC.md §check-unmarked-claim). A separate kit-text gate would repeat the scan, the normalization and the valve that arms A and B already run.
>
> **Born native**: a module in the crate, a `.gate` descriptor and a `good/`+`bad/` pair holding one case per arm and the valve, the `bad/` A case wrapped across a newline. An optional scan-root argument is the fixture capability. `gate-tests/check-authority-claim.test.sh` holds what a pair cannot spell: a ruling declared and then retired in a sandbox repo's history still discharges a claim naming it, the exit-2 contradiction, and a reasonless valve. Tier `precommit`; the `# graph:` manifest couples the pattern and glob knobs, the record knob and the kit roots. The arms carry `assertion A:` through `assertion C:` markers for `check-gate-assertions`. Producer of nothing but a verdict, read by the committing session through the output contract, on the pre-commit hook, `run-gates.sh` and CI.

The module is `native/src/gates/authority_claim.rs`, registered in `native/src/gates/mod.rs`. It reuses `spec::walk_prose` and `spec::flatten_para` for the paragraph reading and `emit::ruling_staleness::ruling_names` for the names. The pair lives at `lifecycle-kit/gate-tests/check-authority-claim/`, each case carrying its own `scripts/lifecycle-config.knobs`.

### (2) The knobs {mechanical}

**Not yet applied** — four rows join lifecycle-kit/SPEC.md's knob roster after `LIFECYCLE_KIT_RULING_ORACLE_TIMEOUT`, and the same four join `native/src/knobs/lifecycle_kit.rs`' table as indexed rows defaulting empty:

> - `LIFECYCLE_KIT_AUTHORITY_CLAIM_GLOBS` — array of path globs arms A and B of §check-authority-claim scan; **default empty**, since which surfaces record authority is a fact about the consumer's tree.
> - `LIFECYCLE_KIT_RULING_CLAIM_RE` — array of EREs, each a phrasing that claims a ruling (§check-authority-claim, arm A); **default empty**.
> - `LIFECYCLE_KIT_STAMPED_CLASS_RE` — array of EREs, each a phrasing of a class whose claim owes its `, <date>` stamp (arm B); **default empty**.
> - `LIFECYCLE_KIT_BOUND_AUTHORITY_RE` — array of EREs, each a phrasing that fixes an authority a consumer binds through a slot (arm C); **default empty**.

The paragraph at lifecycle-kit/SPEC.md:160, "**No knob carries the ruling-authority vocabulary.**", is rewritten, its ground narrowed to what still holds:

> **No knob carries the authority roster.** §The state machine obliges a stage session to record the class of a direction it lands. The authorities a project recognises are its own governance roles, named on the consumer's always-loaded surface. Nothing in this kit branches on them, so a knob holding them would have `check-knob-citation` as its only reader. The phrasings a class is claimed in do have a reader, `check-authority-claim`, so they are knobs. The grammar is queue-kit's (§The tag algebra owns the slot); this kit owns only the timing.

`LIFECYCLE_KIT_RULING_ORACLE_TIMEOUT`'s closing sentence reads "No knob carries a condition language or an authority roster, on the ruling-authority ground above."

### (3) The cross-references {mechanical}

**Not yet applied** —

- §The steering vocabulary's **Ruling** bullet keeps its last sentence and gains a clause: "…so a 'ruling' relayed from any other channel is misnamed, the claim `check-authority-claim` arm A reds."
- §The ruling-staleness probe's paragraph "**`ruling:` names the ruling in the words other surfaces use for it**" gains a closing sentence: "The same names, history and live, are what `check-authority-claim` arm A looks a ruling claim up by, so a ruling no `ruling:` line ever named is one no claim can cite."
- §templates/lead.md's ruling-config paragraph names arm C as the gate that holds kit text to the slot.

### (4) The disposition correction form {mechanical}

**Not yet applied** — lifecycle-kit/SPEC.md §templates/stages/, the release-disposition step:

- Its first paragraph's sentence "The file carries **one line per iteration**: …rewrites that iteration's line in place rather than appending a second." is followed by: "**A past iteration's line is corrected by re-stamping it in the live file**: same iteration, same value, corrected basis. The later commit's line supersedes the earlier one for the basis, and a correction never moves the value. A changed value is a new disposition, which only the iteration's own close writes." Every reader holds. The cardinality check sees one line for that iteration in the live file. `--enter-stage`'s require-check and the pinned-release readers key on the current iteration. The outstanding-deferral derivation reads an unchanged value, which a live line discharges as written and a tagged one discharges either way.
- The `deferred:<version>` bullet's "a release the criteria earn but an operator ruling holds back" becomes "a release the criteria earn but the consumer's cadence or an operator direction holds back". That spelling is the misnaming the steering vocabulary refuses.
- "**The kit wires no gate over the value**" gains: "A basis claiming an authority class is `check-authority-claim`'s, where the consumer puts the file on that gate's globs."

Applied to this repo: `.workflow/release-disposition.txt` gains the corrected line, its value unchanged:

    rust-orphan-test-scope-pass release v0.54.0 — lead decision: an adopter's ask pins the test-scope plan's 1.0.0 contract and the orphan gate; a minor preview prerelease, two gates, one knob and one behavior change

### (5) This repo's binding {mechanical}

**Not yet applied** — `scripts/lifecycle-config.knobs` binds:

- The globs: `TASK-QUEUE.md`, `CLAUDE.md`, `.claude/commands/*.md`, `.claude/agents/*.md`, `scripts/*.sh`, `scripts/*.knobs`, `native/targets.list`, `.workflow/release-disposition.txt`, `.workflow/disposed-findings.txt` and `.workflow/audit-roster.txt`. The record is excluded by the gate. The release posts, the survey record, the gap inbox and the consult inbox are history-bearing or capture, and stay out.
- The ruling-claim patterns: `operator[- ]ruled`, `ruled( on)? [0-9]{4}-[0-9]{2}-[0-9]{2}`, `ruled by (the )?operator`, `(operator|consult)('s)? rulings?` and `[0-9]{4}-[0-9]{2}-[0-9]{2},? rulings?`.
- The stamped-class pattern: `operator('s)? directions?`.
- The bound-authority patterns, sentence-bounded: `operator[- ]ruled[- ]hotfix`, `operator'?s hotfix rul`, `operator rules?[^.]*hotfix` and `hotfix[^.]*(ruled|rules) by (the )?operator`.

`check-authority-claim` registers in `scripts/gates.list` beside the lifecycle-kit gates. It joins lifecycle-kit/README.md's gate roster as `check-authority-claim  # inert until a claim pattern is bound`, and `lifecycle-kit/smoke/install.sh`'s registration list. The registration lands in the commit that runs delta 6's last edit, so no commit carries a red battery.

### (6) The relabel sweep {mechanical}

**Not yet applied** — each live instance is restated as its class. No site names a ruling the record holds, since it holds none. Two sites claim rulings the record once held, both discharged into an owner doc, and those lose the stamp and keep the pointer. Every other site is a direction, mostly relayed by a lead:

- `TASK-QUEUE.md`, `record-stamp-encoding-compression`. The tag becomes `[not-icebox-eligible: 2026-09-22 operator direction, 2026-09-01; evicting it would drop a standing direction]`, keeping the leading date queue-kit/SPEC.md §The tag algebra requires. The bold lead "Operator-ruled 2026-09-01, and the ruling picked…" becomes "Operator direction, 2026-09-01, and it picked…". "dropping it would re-scope an operator ruling" becomes "dropping it would revise that direction on no new facts".
- `native/targets.list:42`: "Ruled by the OPERATOR 2026-09-07, through the lead's question relay…" becomes "operator direction, 2026-09-07, lead-relayed". Its "reading a settled question" becomes "reopening that direction, which only a scoping stage may do, on new facts".
- `scripts/guard-config.knobs`: the four `GUARD_KIT_BREADTH_DECLARED` values open `operator direction, 2026-08-23, out of guard-grant-review`, and line 21's "operator rulings" becomes "recorded directions", the class phrase unstamped being arm B's own red. The edit moves no guard verdict: only the values' reason text changes.
- `scripts/ci-build-artifact.sh:3` and `scripts/ci-macos-floor.sh:3`: "ruled 2026-09-08 by the operator, asked and answered in a `/lead` session and lead-relayed" becomes "operator direction, 2026-09-08, lead-relayed".
- `scripts/queue-config.knobs:7`: "ruled 2026-07-31, operator-confirmed" becomes "operator direction, 2026-07-31".
- `.claude/commands/close.md:27`: "ruled 2026-08-31 by the operator through the lead" becomes "(operator direction, 2026-08-31, lead-relayed)", and "what the ruling bought" becomes "what the direction bought". Line 30's trigger becomes "**Directed by the operator** — the basis carries the direction's stamp, `operator direction, <date>`."
- `scripts/claim-classes.sh:3`, `scripts/install-transports.sh:3` and `scripts/payload-claims.sh:3` lose "operator-ruled 2026-08-24". The record held the vocabulary-half ruling, which is discharged into the provenance-seam rule the header already points at.
- `gate-sdk/bin/build-native.sh:3` loses "ruled 2026-09-05 by the operator in consult" and keeps its gate-sdk/SPEC.md §build-native pointer. A dated operator stamp in a kit-shipped file is provenance the seam bars.
- `native/src/sessions.rs:4`: "the 2026-09-05 ruling that both drift meters adopt one derivation" becomes "the rule that both drift meters adopt one derivation", and "the divergence the ruling refused" becomes "the divergence the rule refuses".
- Arm B's findings are restamped to `operator direction, <date>`. "of <date>" and a bare date take the comma form. "on consult" moves after the date as `, on consult advice`, and a "lead-relayed" before the date moves after it. "operator direction of that date" names the date. A direction that states no date of its own takes the date its landing commit carries, read from `git log -S`: the queue's "facts restated 2026-10-11 to the current floor, operator direction, lead-relayed" is 2026-10-11, and "Kept deferred 2026-11-25, operator direction, lead-relayed" is 2026-11-25. `.workflow/disposed-findings.txt:9` and `:20` take the same form.
- The three paired entries quote the defective spellings as their subject. Their move to Done removes the quotes, so it lands in the registering commit.

## Producers and consumers

- **The arm A, B and C findings.** Producer: `check-authority-claim` (delta 1), enabled by the four knobs (delta 2) and this repo's binding (delta 5). Consumers: the committing session, through the output contract on the pre-commit hook, `run-gates.sh` and CI. There is no persistent state: each paragraph is read at the single scan transition.
- **The declared ruling names.** Producer: the record's `ruling:` lines, history and live, which a recording session writes (§The ruling-staleness probe). Consumers: the probe's citing report, which already reads them, and arm A's lookup (delta 1). The probe's paragraph names the second reader (delta 3).
- **The corrected disposition line.** Producer: a close, or a session correcting a past basis (delta 4). Consumers: the readers delta 4 walks. The cardinality check is in `native/src/gates/release_bump.rs`. The require-check is in §bin/enter-stage.sh. `pinned_release::iteration_disposition` is read by check-front-door-verbs, check-install-platforms and check-plugin-parity, keyed by the queue header's iteration. Arm B reads the basis once the file is on the globs (delta 5).
- **Point 2, roster-holding readers.** The knob roster and `native/src/knobs/lifecycle_kit.rs` (delta 2), `scripts/gates.list`, lifecycle-kit/README.md's gate roster, `lifecycle-kit/smoke/install.sh`'s list (delta 5), and the generated projections docs/generated-projections.md rosters for a new gate and knob. Roster probe: `git grep -l check-close-surfaces` less `native/src`, `gate-tests` and `docs/posts`.
- **Point 5, narrowing.** The gate narrows what a commit to a bound surface may say. Its red conditions are delta 6's sites, which the sweep clears in the registering commit. Its adopters are clean until they bind a pattern, so no consumer reds on upgrade. The smoke registers it with every pattern unbound, as inert.
- **Point 6, every member.** Arm A ranges over every ruling claim on the globs, arm B over every stamped-class claim, and arm C over every kit-root markdown file. The probes in the opening list are the census each sweep bullet comes from.

## Existing sections updated

Roster probe: `git grep -n -i -E` with delta 5's three pattern sets over delta 5's globs and the kit roots, plus `git grep -l check-close-surfaces` for the gate rosters.

- lifecycle-kit/SPEC.md §check-authority-claim — the new section (delta 1).
- lifecycle-kit/SPEC.md §Layout and configuration — the four knob rows, the no-knob paragraph and the timeout row's closing sentence (delta 2).
- lifecycle-kit/SPEC.md §The steering vocabulary — the Ruling bullet's clause (delta 3).
- lifecycle-kit/SPEC.md §The ruling-staleness probe — the names paragraph's closing sentence (delta 3).
- lifecycle-kit/SPEC.md §templates/lead.md — arm C named beside the ruling-config slot (delta 3).
- lifecycle-kit/SPEC.md §templates/stages/ — the release-disposition step's correction form, the deferral bullet and the no-gate paragraph (delta 4).
- lifecycle-kit/README.md — the gate roster line (delta 5).
- lifecycle-kit/smoke/install.sh — the registration list (delta 5).
- lifecycle-kit/checks/check-authority-claim.gate — the descriptor (delta 1).
- lifecycle-kit/gate-tests/ — the pair and the test script (delta 1).
- native/src/gates/ — the module and its registry entry (delta 1).
- native/src/knobs/lifecycle_kit.rs — the four rows (delta 2).
- native/src/sessions.rs — the comment (delta 6).
- scripts/lifecycle-config.knobs — the binding (delta 5).
- scripts/gates.list — the registration (delta 5).
- scripts/guard-config.knobs, scripts/queue-config.knobs and the five `scripts/*.sh` headers — the relabels (delta 6).
- gate-sdk/bin/build-native.sh — the header (delta 6).
- native/targets.list — the comment (delta 6).
- .claude/commands/close.md — the elapsed-time limb and the operator trigger (delta 6).
- TASK-QUEUE.md — the relabels and restamps, and the three entries' Done move (delta 6).
- .workflow/disposed-findings.txt — two restamps (delta 6).
- .workflow/release-disposition.txt — the corrected line (delta 4).
- canon-kit/SPEC.md — unchanged: check-unmarked-claim and check-prose-tells are cited for their reading, not altered. <!-- update-target-exempt: cited, not changed -->
- doctrine-kit/DOCTRINE.md — unchanged: arm C's corpus, clean at HEAD. <!-- update-target-exempt: in the corpus, already clean -->
- docs/lifecycle-kit/SPEC.md and docs/lifecycle-kit/README.md — the generated mirrors (all deltas).

## Retired spellings

- None — the sweep retires a class across varied phrasings, not a literal, and arm A and arm B hold the class on the bound corpus after it lands (deltas 1 and 6).

## Definition of Done

- [ ] **Causal completeness** — every point of canon-kit/SPEC.md §The causal-completeness check holds for each new state, event, interface and obligation.
- [ ] **Instruction surfaces: instruction only** — each finding's help carries the remedies, never the grounds.
- [ ] **Merged with no information lost** — each addition re-phrases the canonical-spec text it refines rather than appending to it.
- [ ] **Amendment deleted** — this file removed on merge (`ls lifecycle-kit/SPEC-*.md`).
- [ ] **Removals propagated** — `## Retired spellings` holds.
- [ ] **Deployed and run** — the gate registered and green over this repo. Its pair and test script pass under `--run-gate-tests`. Run against `8e94fa474^` in a scratch worktree with this repo's binding, arm C names the five kit-text lines the opening list counts.
- [ ] **Entries moved** — `ruling-claim-outside-ledger`, `disposition-basis-class` and `hotfix-ruler-literal-gate` move to Done before the drain stage, in the registering commit.
- [ ] **Gaps filed** — cross-component gaps discovered during the work filed as debt tasks (a build-time causal gap is resolved that session, not deferred).
