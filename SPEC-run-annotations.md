# SPEC amendment: run annotations

Pairs `run-annotation-reader`. No kit reads the check-run annotations of a watched CI run. A runner-image or deprecation notice on a green run goes unseen unless someone opens the run, and this repo's close binding reads them by hand with one API call per job. This amendment adds a read-only arm, `--run-annotations <run id>`, that lists a GitHub Actions run's annotations across its jobs. It also adds a sentence to the close template so the watch reads it on every watched run and files a notice that warrants work as a gap. The amendment spans gate-sdk, context-kit's toolchain roster and lifecycle-kit's close template, so it sits at the root.

**What the tree does today**, each bullet with the probe that settled it:

- This repo's close binding reads annotations by hand, per job, in its `push-budget` slot. Probe: `grep -n "annotations" .claude/commands/close.md`.
- The close template has no watch step of its own. A watch is the consumer's `push-budget` slot content, under step 13. Probe: `grep -n "push-budget" lifecycle-kit/templates/stages/close.md`.
- No arm spawns `gh`, and `gh` is in neither the program roster nor `PROBE_SET`. The roster's network members are `curl`, `npm` and `docker`. Probe: `grep -n '"gh"' native/src/programs.rs native/src/toolfloor.rs`, no hit.
- The toolchain table on `docs/requirements.md` is generated from `PROBE_SET` and context-kit/SPEC.md §bin/env-probe's per-member construct bullets. Probe: `grep -n "toolchain:begin" docs/requirements.md`.
- The crate parses JSON with `serde_json` already. Probe: `grep -n "serde_json" native/Cargo.toml`.

**`gh` and not `curl`.** The arm needs the repository's API host and a credential. `gh` resolves both from the clone and its own login, which is the state a consumer that watches runs with `gh run watch` already holds. A `curl` reader would need a token knob and a host knob, and would hold a credential in the arm. The arm is GitHub-specific. A consumer on another forge reads its own notices, and the template's sentence is conditional on a GitHub Actions remote.

**Read-only, and filing stays the session's.** The arm lists. Whether a notice warrants work is a judgment: a runner-image notice may be one the tree already rules, and a deprecation may be one an entry already holds. So the session reading the list files one that warrants work with `--emit file-gap`, and no sensor daemon or consumer notice system is the kit's.

## What changes

### (1) The arm {design-bearing} {user-facing: the deliverable as filed — a read-only arm listing a run's annotations, level, path and message, under the gh floor, with a fixture}

**Not yet applied.** In gate-sdk/SPEC.md §The non-gate arm, a paragraph follows the `--usage-poll` disposition:

> **`--run-annotations <run id>` lists a GitHub Actions run's check-run annotations.** It spawns `gh api` once for the run's job list, paginated, then once per job for that job's annotations, each a check run of the same id, resolving the repository from `gh`'s own context, the clone's remote or `GH_REPO`. It prints one line per annotation, in job order and then the API's order, `<level> <job>: <path>:<line> <message>`. `<level>` is the API's `notice`, `warning` or `failure`, and a message's line breaks print as spaces. It closes with `RUN-ANNOTATIONS: <n> annotation(s) across <j> job(s)`. It writes nothing and judges nothing: a session reads the lines.
>
> - **Exit 0** for any count. **Exit 2** for a run id that is not a positive decimal, a further operand or an unknown flag, and for `gh` not on `PATH`, naming it. **Exit 3** for a `gh` call that exits non-zero, as for an unauthenticated `gh`, an unknown run or an unreachable host, naming the call and relaying `gh`'s stderr. Exit 3 also covers a call that outlives `GATE_SDK_RUN_ANNOTATIONS_TIMEOUT` seconds, killed with its tree, and a reply that is not the JSON the call names.
> - It spawns a program that reaches the network, so it takes a bare-flag `Arm::Run` spelling and is one of the crate's network spawners. Its knob roster is `GATE_SDK_RUN_ANNOTATIONS_TIMEOUT`.
> - *Honest limit:* the arm reads what the API keeps. An annotation outside the API's retention, or past the per-check-run cap GitHub applies, is not listed.

The network-spawner paragraph gains `--run-annotations` (`gh`). §Layout and configuration gains:

> - `GATE_SDK_RUN_ANNOTATIONS_TIMEOUT` (default `60`): positive integer seconds bounding each `gh` call `--run-annotations` makes; the validator refuses any other value.

In code:

- `native/src/emit/run_annotations.rs` holds the two reply parsers and the line renderer as pure functions. Unit cases run on canned replies: a job list across two pages, jobs with zero, one and several annotations, a multi-line message, an annotation with no path, and a reply that is not the shape named.
- The spawn is `proc::run_bounded_capture` on the new `programs::GH`.
- The arm-table row is `Arm::Run`, with the knob roster above. The crate's fence-safe disjointness test lists it.
- `native/src/knobs/gate_sdk.rs` gains `Row::scalar("GATE_SDK_RUN_ANNOTATIONS_TIMEOUT", "60")` and the validator's case.
- `gate-sdk/gate-tests/run-annotations.test.sh` puts a stub `gh` first on `PATH` and covers:
  - a two-job run printing in order;
  - a run with no annotations;
  - a `gh` exiting 1 with a message;
  - a hanging `gh` under a one-second bound;
  - a malformed reply;
  - no `gh` on `PATH`, and a bad operand.

### (2) `gh` joins the program roster and the probe set {design-bearing}

**Not yet applied.** `native/src/programs.rs`'s roster gains `GH = "gh", "lifecycle-kit";`, and `probed()` gains `GH`. `native/src/toolfloor.rs`'s `PROBE_SET` gains a `gh` element with audience `lifecycle-kit`, since its reader is the close template. Its floor is set by the construct survey context-kit/SPEC.md §bin/env-probe requires at a new spawn. The surveyed constructs are `api --paginate` and the `{owner}/{repo}` placeholder. A survey that finds no versioned construct gives the element no floor, and the page renders `any`.

context-kit/SPEC.md §bin/env-probe's member bullets gain the `gh` element with its construct and source, in the shape of the `curl` bullet. `docs/requirements.md`'s generated toolchain table regenerates, gaining the `gh` row as optional for a profile including lifecycle-kit.

**Inferred, cannot run before build:** — the floor is the survey's answer, which build runs against gh's release notes.

### (3) Close reads annotations on every watched run {design-bearing} {user-facing: the deliverable as filed — the close template's watch reading the arm on every watched run and filing a non-trivial notice as a gap}

**Not yet applied.** In `lifecycle-kit/templates/stages/close.md` step 13, after the `push-budget` slot, a sentence follows:

> Where a watched run is a GitHub Actions run, read its annotations once it finishes, green or red, with `--run-annotations <run id>` on the gate binary `GATE_SDK_NATIVE_BIN` names, and file each that warrants work with `--emit file-gap`, never one the tree already rules.

This repo's binding, `.claude/commands/close.md`'s `push-budget` slot, has its sentence *Read a green run's warnings too (… per job) and file one that warrants work with `--emit file-gap`, never one the tree rules (a runner-image notice: native/runners.list).* replaced by *A runner-image notice is one the tree rules (native/runners.list).* The template carries the read.

**The live read is this unit's outcome check.** Build lands the arm, pushes once mid-iteration within the scope stage's push need of 2, and runs `--run-annotations` on the run that push triggers. The arm's lines must match the per-job hand read of the same run. The match is the evidence, recorded in the build commit that lands the binding's edit.

### (4) A release declaration {mechanical}

**Not yet applied.** `.workflow/release-declarations.md` gains these bullets:

- Under Behavior changes, **`--run-annotations`** — new. Problem: a notice on a green CI run went unseen unless a reader opened each job. Probe: `git remote get-url origin`, where a GitHub remote is the one the arm reads.
- Under Knob changes, `GATE_SDK_RUN_ANNOTATIONS_TIMEOUT` — new. Probe: none, since it bounds a new arm only.
- Under Behavior changes, **`gh` on the toolchain table**. Probe: none, since it is optional and owed only where a session runs the arm.

## Producers and consumers

- **The arm's lines.** Producer: the arm (delta 1). Consumer: the close session (delta 3), which reads every line and files a judged one through the gap inbox. Under the gap disposition, the drain disposes of what it filed.
- **The job list and annotation replies.** Producer: the GitHub API through `gh`. Consumer: the arm's parsers (delta 1).
- **The timeout knob.** Producer: the consumer. Consumers: the arm, and the knob validator (delta 1).
- **The `gh` roster member.** Producer: delta 2. Consumers:
  - `--emit env-probe`, whose roster is `PROBE_SET`;
  - `doctor`'s floor check;
  - the requirements page's generated table, and `check-install-toolchain`, which holds each toolchain table to the probe roster with each row on its audience's page (docs/install-parity-contracts.md §The install-toolchain parity contract);
  - the crate's roster-and-probe-set unit test, which holds the audience on both.
- **The mid-iteration push.** Producer: build (delta 3). Consumer: the arm's live read, the outcome check.
- **Point 5.** No delta narrows a corpus.
- **Point 6.** The annotation level set is the API's `notice`, `warning` and `failure`, each printed verbatim. A level outside it prints verbatim too, since the arm judges nothing.

## Existing sections updated

Roster probe: `grep -n "usage-poll\|network spawners" gate-sdk/SPEC.md`; `grep -n "curl:5.9" context-kit/SPEC.md`; `grep -n "push-budget" lifecycle-kit/templates/stages/close.md .claude/commands/close.md`.

- `gate-sdk/SPEC.md` §The non-gate arm and §Layout and configuration (delta 1).
- `docs/gate-sdk/SPEC.md`, the docs mirror (delta 1).
- `native/src/emit/run_annotations.rs`, the arm table, `native/src/knobs/gate_sdk.rs`, `gate-sdk/gate-tests/run-annotations.test.sh` (delta 1).
- `native/src/programs.rs`, `native/src/toolfloor.rs`, `context-kit/SPEC.md` §bin/env-probe and its docs mirror, `docs/requirements.md` (delta 2).
- The unit cases that spell the roster's contents move with the new element: `a_conditional_member_is_owed_only_where_the_selection_reaches_it` in `native/src/toolfloor.rs`, and the toolchain-block cases in `native/src/installer/doctor.rs` (delta 2). Probe: `grep -n '"bash", "curl", "shellcheck"\|vec!\["git"\]' native/src/toolfloor.rs`.- `lifecycle-kit/templates/stages/close.md` (delta 3).
- `.claude/commands/close.md` (delta 3).
- `.workflow/release-declarations.md` (delta 4).

## Retired spellings

- `check-runs/<job id>/annotations` (delta 3).

## Definition of Done

- [ ] **Causal completeness** — every point of canon-kit/SPEC.md §The causal-completeness check holds for each new state, event, interface and obligation.
- [ ] **Instruction surfaces: instruction only** — the merged paragraph states the arm; the grounds above stay in history.
- [ ] **Merged with no information lost** — the arm's paragraph reads as one document with §The non-gate arm.
- [ ] **Amendment deleted** — this file removed on merge (`ls SPEC-*.md`).
- [ ] **Removals propagated** — `## Retired spellings` holds.
- [ ] **Entry moved** — `run-annotation-reader` moves to Done at the merge, a stage before the drain stage.
- [ ] **Gaps filed** — cross-component gaps discovered during the work filed as debt tasks (a build-time causal gap is resolved that session, not deferred).
