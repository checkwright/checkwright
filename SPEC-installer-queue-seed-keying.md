# SPEC amendment: installer-queue-seed-keying

Pairs `installer-queue-seed-keying`. `init` seeds the queue file for any selection holding canon-kit, lifecycle-kit or queue-kit, so a canon-kit selection without queue-kit gets a skeleton `TASK-QUEUE.md` no gate it registers needs: canon-kit's gates read an absent queue as an absent subject. This amendment keys the seed on its readers. A gate declares the paths it **requires**, those it cannot pass without, in a new header directive, and `init` seeds the queue only where the registry it writes holds a member requiring it, or a selected kit's own arm does. It also settles the deleted-seed question: `update` re-creates a recorded create-once seed the adopter deleted, and a decline stays the explicit `--without-seed`.

**What the tree does today**, each bullet with the probe that settled it:

- `recipe::needs_queue` is `canon-kit | lifecycle-kit | queue-kit`, and `queue_source` seeds when any selected kit matches; the agent file's own predicate, `needs_agent_file`, is `doctrine-kit` alone (`grep -n 'fn needs_' -A2 native/src/installer/recipe.rs`).
- With every queue knob pointed at an absent path, the gates that do not pass are queue-kit's `check-queue-hygiene`, `check-tag-lead-line`, `check-task-names`, `check-queue-prose-precondition` and `check-queue-wrap` (all `zero-config`), its `check-queue-sections`, `check-queue-entry-budget`, `check-deferred-board-tags`, `check-queue-slug-liveness` and `check-roadmap-fresh` (`on-surface`), and lifecycle-kit's `check-stage-entry` and `check-stage-evidence`. canon-kit's, gate-sdk's and evidence-kit's queue-coupling gates pass, `check-task-conservation` too (`QUEUE_KIT_QUEUE_FILE=<absent> CANON_KIT_QUEUE_FILE=<absent> LIFECYCLE_KIT_QUEUE_FILE=<absent> GATE_SDK_QUEUE_FILE=<absent> EVIDENCE_KIT_QUEUE_FILE=<absent> bash gate-sdk/bin/run-gates.sh --only <each registered gate coupling a queue knob>`, and `check-queue-wrap`, unregistered here, run directly as `checkwright-gates check-queue-wrap`).
- lifecycle-kit's `--enter-stage` exits 3 on an absent queue whatever the registry holds, and `--enter-stage` resolves its pre-flight members from the vendored kits' `checks/` (lifecycle-kit/SPEC.md §bin/enter-stage.sh, the exit codes; installer/SPEC.md §Profiles, *The profiles split two halves*). The `workflow` profile carries lifecycle-kit without queue-kit (installer/SPEC.md §Profiles).
- gate-sdk/SPEC.md §The install disposition's last paragraph states that header directives do not reach the installer's seeding decisions, which stay keyed by kit, a seeded surface being a property of the kit.
- A create-once seed `init` recorded and the adopter deleted is re-seeded and recorded at its new hash; `--without-seed` declines one, and the lock records the selection so a later run re-applies it (installer/SPEC.md §What init seeds, *Create-once surfaces*; §Selecting kits and gates, *A declined seed* and *The recorded selection*).

## What changes

### (1) The `# requires:` directive {design-bearing}

**Not yet applied** — gate-sdk/SPEC.md §The install disposition gains a paragraph after *The projection declaration*:

> **The requirement declaration.** A gate's header may carry one `# requires: <tokens>` line. It declares that the gate **does not pass on a tree where a path the tokens name is absent**: it exits non-zero there, a refusal or a tool error. Each comma-separated token is `knob:<NAME>`, a static knob of the declaring kit's own table, resolved by `registry::knob_paths` as `# projection:` resolves its tokens, and covered by the gate's own `couples=`. A gate reading an absent subject as not applicable declares nothing. The directive answers a third question beside the other two: `# install:` asks whether a gate can register on the tree `init` makes, `# armed-by:` whether a registered gate asserts anything yet, and `# requires:` what must exist for it to pass.
>
> - **Its reader is the installer's seeding**, which seeds a create-once surface where a member it registers requires it (installer/SPEC.md §What init seeds).
> - **Its verifier is `check-install-disposition` assertion E**, on assertion D's model: at most one line, every token a `knob:` token naming a static knob of the declaring kit's own table, and that knob covered by the member's `couples=`.
> - **Honest limit:** the verifier holds the token's shape, never the behaviour it declares. That behaviour is held by the census in delta 3.

The section's last paragraph re-phrases: the seeding decisions read `# requires:` and a kit's own arm, never `# install:` or `# armed-by:`, since a seed answers what a registered reader cannot pass without, and that is a fact about each reader, gate or arm.

Every gate listed in the second bullet above gains the line naming its kit's queue-file knob: `knob:QUEUE_KIT_QUEUE_FILE` for queue-kit's ten, `knob:LIFECYCLE_KIT_QUEUE_FILE` for lifecycle-kit's two. `check-install-disposition` gains assertion E and its fixture pair a good and a bad case for it.

### (2) The queue seed keyed on its readers {design-bearing} {user-facing: the entry's lead direction, 2026-12-01 — the seed keyed on a gate registered at install that reads the file, and spec settles the deleted-seed question}

**Not yet applied** — installer/SPEC.md §What init seeds re-phrases its queue paragraph's opening: the queue file is seeded **where a reader that runs on the installed tree cannot pass without it**. A reader is either a member of the registry `init` writes, after the selection's adjustments, whose `# requires:` line names a knob resolving to the queue's seed path (gate-sdk/SPEC.md §The install disposition), or a selected kit whose own arm reads the queue and refuses its absence, which is lifecycle-kit alone: its stage arm reads the iteration header and runs pre-flight members outside the registry. canon-kit reads an absent queue as not applicable and is no reader. The source resolution, the first selected kit shipping `templates/TASK-QUEUE.md` and else the inline skeleton, is unchanged. Its grounds follow:

> **Why a reader and not a kit.** A selection drops and adds gates as well as kits, so a kit in the set says nothing about what will run: canon-kit reads the queue without needing it, and a queue-kit selection whose every queue gate is dropped needs nothing. The reader that cannot pass without the file is the only one whose absence-red the seed prevents.

`recipe::needs_queue` becomes `arm_needs_queue`, `lifecycle-kit` alone, and `queue_source` takes the written registry's members beside the kit set. The `--dry-run` plan's queue line in `init.rs` reads the same predicate, so the plan and the run cannot disagree. The agent file's `needs_agent_file` is unchanged.

**The deleted seed.** The paragraph's *Create-once surfaces* bullet gains one sentence and its report line: a recorded create-once seed the adopter deleted is re-created, since under this keying it is seeded only where a reader cannot pass without it, so the deletion is a red that the re-creation repairs. The run prints `init: <path> re-seeded — <reader> requires it; --without-seed <path> declines it.`, where `<reader>` names one requiring member or arm. A deletion is never read as a decline: a decline is part of the recorded selection, and the command line that made an install states its whole selection (§Selecting kits and gates, *The recorded selection*). A deletion is not on that command line.

### (3) The census and the cases {design-bearing}

**Not yet applied** —

- A crate unit test in `native/src/installer/recipe.rs` is the census holding the declaration's behaviour. For every `checks/` member of the payload's kits that couples a knob resolving to the queue's seed path (the census is the queue's alone, a lead decision; keying the evidence manifests on the directive is filed as a gap), it runs the member on a scratch tree without that path. It asserts that a member declaring `# requires:` there does not pass, and that a `zero-config` member declaring nothing does.

  **Inferred, cannot run before build:** — every such member runs on a scratch tree inside a unit test; where a member's input is out of a unit test's reach, the census names it in a skip list the test holds to the members it cannot run.
- `--installer-smoke` gains three cases: a `starter` selection `--with-kit canon-kit` seeds no queue and its battery is green; the `workflow` profile seeds the queue; and a run after the seeded queue is deleted re-creates it and prints the re-seeded line naming its reader.

## Producers and consumers

- **The `# requires:` line.** Producer: each declaring gate's header (delta 1). Consumers: the seeding predicate (delta 2), assertion E and the census (deltas 1 and 3).
- **The arm predicate `arm_needs_queue`.** Producer: the recipe (delta 2). Consumer: `queue_source` and the dry plan.
- **The re-seeded line.** Producer: `init` on a recorded seed it re-creates (delta 2). Consumer: the adopter reading the run, and the consumer smoke's case.
- **Point 2, roster-holding readers.** The readers of the seeding key: `queue_source`, the dry plan, §What init seeds and §The install disposition's last paragraph (deltas 1 and 2). Roster probe: `git grep -n -e 'needs_queue' -e 'queue_source' -e 'keyed by kit' -- native installer gate-sdk`.
- **Point 5, narrowing.** The queue is no longer seeded for a canon-kit selection without lifecycle-kit or a registered requiring member. Such a tree has no reader that cannot pass without it, so nothing reds; an adopter wanting the queue anyway writes it or adds queue-kit.
- **Point 6, every member.** The rule ranges over the create-once seeds. The queue is keyed by it here. The evidence manifests and the workflow-state file are per-kit payload seeds, read by their own kit's gates. The CI workflow is keyed on a GitHub remote. The agent file is keyed by `needs_agent_file`, doctrine-kit's, whose zero-config gate requires it; moving that key onto the directive is filed as a gap rather than widened here, since it meets the agent-file knob debt in the same batch.

## Existing sections updated

Roster probe: as point 2, over the tracked tree.

- `gate-sdk/SPEC.md` §The install disposition — the requirement declaration and the re-phrased last paragraph (delta 1).
- `gate-sdk/SPEC.md` §check-install-disposition — assertion E, the count of assertions re-phrased (delta 1).
- `native/src/gates/install_disposition.rs`, `gate-sdk/gate-tests/check-install-disposition/` — assertion E and its cases (delta 1).
- `queue-kit/checks/*.gate` (ten, all but `check-task-conservation`) and `lifecycle-kit/checks/check-stage-entry.gate`, `lifecycle-kit/checks/check-stage-evidence.gate` — the declaration lines (delta 1).
- `installer/SPEC.md` §What init seeds — the queue paragraph, its grounds and the deleted-seed sentence (delta 2).
- `native/src/installer/recipe.rs`, `native/src/installer/init.rs` — the predicate, the dry plan and the re-seeded line (delta 2), the census (delta 3).
- `installer/SPEC.md` §The consumer smoke and `native/src/emit/installer_smoke/` — the three cases (delta 3).
- `native/src/install.rs` (the `queue-source` op, which takes `--kits` only) and `installer/SPEC.md`'s account of it, with `native/src/emit/installer_smoke/profiles.rs` and the smoke's queue post-condition ("a profile whose kit set reads the queue file must have one") — the op reads the same predicate and takes the registry operand, or the post-condition goes stale (delta 2).
- `companion/SPEC.md`'s `prose` profile sentence ("seeds only a task-queue skeleton") and `installer/SPEC.md` §Profiles' "`prose` reads the queue and ships no template" — `prose` no longer seeds a queue (delta 2).
- The directive's registration as a header directive: `native/src/gates/comment_tier.rs`'s `SHELL_COLON` (a `# requires:` header line must not red `check-comment-tier`), `native/src/registry.rs`'s header-directive readers beside `PROJECTION` (a `REQUIRES` reader), `canon-kit/SPEC.md`'s reader list of header directives, and `gate-sdk/SPEC.md`'s "All three are ruled at §The install disposition" sentence, its `couples_knob_names` sentence and §check-install-disposition's assertion count (delta 1).
- `installer/SPEC.md` §Selecting kits and gates — unchanged: the decline and the recorded selection already hold. <!-- update-target-exempt: decline semantics unchanged -->
- `canon-kit/SPEC.md` §check-amendment-queue — unchanged: its absent-subject rule is why it declares nothing. <!-- update-target-exempt: declares no requirement -->
- `docs/gate-sdk/SPEC.md`, `docs/installer/SPEC.md` — the generated mirrors (deltas 1 and 2).

## Retired spellings

- `stay keyed by kit` — §The install disposition's claim that seeding reads no header directive (delta 1).
- `needs_queue` — the kit predicate, renamed to the arm predicate (delta 2).

## Definition of Done

- [ ] **Causal completeness** — every point of canon-kit/SPEC.md §The causal-completeness check holds for each new state, event, interface and obligation.
- [ ] **Instruction surfaces: instruction only** — the re-seeded line names the reader and the decline, never the grounds.
- [ ] **Merged with no information lost** — each addition re-phrases the canonical-spec text it refines rather than appending to it.
- [ ] **Amendment deleted** — this file removed on merge (`ls SPEC-*.md`).
- [ ] **Removals propagated** — `## Retired spellings` holds.
- [ ] **Deployed and run** — the build-end push's install-smoke legs run the three cases green.
- [ ] **Entry moved** — `installer-queue-seed-keying` moves to Done before the drain stage.
- [ ] **Gaps filed** — cross-component gaps discovered during the work filed as debt tasks (a build-time causal gap is resolved that session, not deferred).
