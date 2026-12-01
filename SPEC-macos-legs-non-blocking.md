# SPEC amendment: macos-legs-non-blocking

Pairs `macos-legs-non-blocking`. A hosted runner class that no job acquires for a while, the macOS arm64 class being the attested one, holds every install-smoke leg and the push's run with it: each leg `needs` the whole producer matrix, and a GitHub `needs` on a matrix job waits for every leg of it. This amendment adds a **runner class** to the target-to-runner map, `binding` by default and `advisory` by choice, and runs each class's platform jobs in a run of its own: the push-done read watches the binding run, and the release reads the advisory one. A triple's class is a runner fact, so it sits beside its runner and never beside its support state: `held` is a support state that also refuses the host at install, and an `advisory` triple stays published.

**What the tree does today**, each bullet with the probe that settled it:

- Every install-smoke leg declares `needs: [native-artifacts, native-artifacts-roster]`, and `native-artifacts` is one matrix over every declared triple, both darwin triples included (`grep -n 'needs:' .github/workflows/gates.yml`).
- A leg's `runs-on` and `continue-on-error` resolve from the roster step's `index` output at its own triple, and `held` is the only posture bit; `crate-tests-unix` and `crate-tests-windows` take `unix_legs` and `pwsh_legs` from the same step (`grep -n 'index\|held\|unix_legs\|pwsh_legs' .github/workflows/gates.yml`).
- The map's line grammar is `<target> <runner>`, read by `gate_native_runner` alone, which prints the first token after the target and ignores any later one (`gate-sdk/lib/gate.sh`, `gate_native_runner`; native/runners.list header).
- A leg's pack is steered at its host alone unless the caller sets `GATE_SDK_NATIVE_TARGETS_FILE`, so it needs no other triple's artifact; the Linux legs' fallback cases read a foreign Linux artifact where the hand-off carries one (`native/src/emit/installer_smoke/staging.rs`, the roster steer; installer/SPEC.md §The consumer smoke, the fallback cases).
- The push-done read lists every run a push triggers and watches each (`.claude/commands/close.md`, push-budget; CLAUDE.md, the master-push sentence), and the release tags after the `gates` run for the stamp SHA is green (RELEASING.md §The procedure, step 4).
- No workflow is called by another: the repository's `uses: ./` lines name composite actions alone (`grep -n 'workflow_call\|uses: ./' .github/workflows/*.yml`).

## What changes

### (1) The runner class {design-bearing} {user-facing: the entry's operator direction — the macOS legs stop gating the next stage step, non-blocking and still reported, read at release — and the lead's policy-as-choice constraint, the class off by default}

**Not yet applied** — gate-sdk/SPEC.md §Layout and configuration's `GATE_SDK_NATIVE_RUNNERS_FILE` row re-phrases its grammar: one `<target> <runner> [<class>]` line per live line. `<class>` is `binding`, the default when the token is absent, or `advisory`, and any other token is refused by the roster step, which names the line (the reader returns 1 and prints nothing, as every map reader does). A row's grounds sentence follows the runner-selection sentence:

> The class is when a run of the triple's platform jobs is read. A `binding` triple's jobs run in the run the push-done read watches. An `advisory` triple's jobs run in a run of their own, reported on the commit and read at release, so a runner class that stalls holds nothing but itself. It is a runner fact and not a support state: an advisory triple is published like any joined one, where a held triple is not.

`gate-sdk/lib/gate.sh` gains `gate_native_runner_class <target>`, the map's second reader beside `gate_native_runner`, printing `binding` or `advisory` and returning 1 on a target the map does not name or a class token it does not know. The native/runners.list header re-phrases its grammar line. This repo binds both darwin triples `advisory`.

### (2) The platform legs become one called workflow {design-bearing} {user-facing: as delta 1 — the operator direction that the macOS legs stop gating the next stage step; the workflow layout is the means}

**Not yet applied** — the platform jobs, `native-artifacts-roster`, `native-artifacts`, `crate-tests-windows`, `crate-tests-unix` and every install-smoke leg, move out of `.github/workflows/gates.yml` into `.github/workflows/platform-legs.yml`, a workflow run only through `on: workflow_call` with one input, `class`. Each job's body moves unchanged. The roster step reads the class of each declared triple through `gate_native_runner_class` and keeps only the triples of the called class in every output, `legs`, `index`, `pwsh_legs`, `pwsh_parts` and `unix_legs`. A leg whose triple is not in its class's `index` is skipped by a job-level `if:`, and a class with no triple skips its producer and every leg, where the roster step today refuses an empty `legs`; an empty declaration still reds, read over both classes, and so does the roster step's refusal of a declaration naming no Windows triple (`pwsh_legs`), which is read over both classes too; the Windows bootstrap jobs skip on an empty class. `gates.yml` calls it with `class: binding`. A new `.github/workflows/advisory.yml`, on `push` alone (a pull request does not trigger it), calls it with `class: advisory`. Moving a triple between classes is a map edit and no workflow edit, the property the held bit already has.

installer/SPEC.md §The consumer smoke re-phrases its CI-legs paragraph: the legs live in the called workflow, each class's run carries the legs of its class, and a leg needs only its class's producer. **Honest limit:** within one class a stalled producer leg still holds that class's other legs, since a `needs` cannot name one matrix leg, and splitting the producer per triple would spell each triple in a workflow. A binding runner class that stalls is moved to `advisory` in the map.

### (3) The push-done read and the release read {design-bearing} {user-facing: as delta 1 — non-blocking and still reported, read at release}

**Not yet applied** —

- `.claude/commands/close.md`'s push-budget re-phrases "watched to green on every run it triggers" as "watched to green on every run it triggers but `advisory`'s, which the release reads".
- CLAUDE.md's master-push sentence re-phrases "watch every run it triggers to green" as "watch every binding run it triggers to green (the `advisory` run is read at release)".
- RELEASING.md step 4 re-phrases its watch: the `gates` run for the stamp SHA green, and the `advisory` run for that SHA concluded with every joined triple's legs green, before the tag. A stall is waited out or re-run there, never tagged past, since `publish.yml` builds the same triples on the tag.

### (4) The workflow's registrations {mechanical}

**Not yet applied** — `scripts/core-files.list` gains `.github/workflows/platform-legs.yml` and `.github/workflows/advisory.yml`. `scripts/gate-sdk-config.knobs`' `GATE_SDK_NATIVE_PUBLISH_WORKFLOW` names `.github/workflows/platform-legs.yml` in place of `gates.yml`, the producer's new home, and its comment re-phrases to match. docs/install-parity-contracts.md's join-state paragraph re-phrases "read at *job* level by the Intel leg" to name the called workflow's legs, and names the class beside the state word: the state word decides whether a leg binds, the class decides which run it binds.

## Producers and consumers

- **The class token.** Producer: the map's line (delta 1). Consumers: `gate_native_runner_class`, the roster step in the called workflow (delta 2). `gate_native_runner` and `publish.yml`'s roster job read the runner token only and are unchanged, so a release still builds every triple.
- **The `class` input.** Producers: `gates.yml` and `advisory.yml` (delta 2). Consumer: the roster step's filter and every job's skip condition (delta 2).
- **The advisory run.** Producer: `advisory.yml` on every push (delta 2). Consumers: RELEASING.md step 4 (delta 3) and the commit's check list, where it is reported.
- **Point 2, roster-holding readers.** The readers of the map's grammar, of the platform jobs' home and of the push-done read: the map header, the knob row, `gate.sh`, the consumer-smoke paragraph, the parity-contracts paragraph, the substrate-parity knob, the core-files list, close.md, CLAUDE.md and RELEASING.md (all deltas). Roster probe: `git grep -n -e 'runners.list' -e 'RUNNERS_FILE' -e 'native-artifacts' -e 'every run it triggers' -e 'gates. run' -- ':!docs/posts' ':!TASK-QUEUE.md'`.
- **Point 5, narrowing.** The push-done read narrows: a red advisory leg no longer reds a push. Its red moves to the release read (delta 3), so a joined darwin triple still never ships on a red leg. The advisory run triggers on the push alone, so a pull request loses the darwin legs and the advisory run is read at release, a lead decision.
- **Point 6, every member.** The class ranges over every platform job, so every one moves into the called workflow rather than the smoke legs alone; a crate-tests leg on a stalled runner would hold the binding run otherwise (delta 2).

## Existing sections updated

Roster probe: as point 2, over the tracked tree.

- `gate-sdk/SPEC.md` §Layout and configuration — the map's grammar and class (delta 1).
- `gate-sdk/SPEC.md` §lib/gate.sh — the second reader of the map (delta 1).
- `gate-sdk/lib/gate.sh` — `gate_native_runner_class` (delta 1).
- `native/runners.list` — the header and the two darwin lines (delta 1).
- `installer/SPEC.md` §The consumer smoke — the CI-legs paragraph and the honest limit (delta 2).
- `.github/workflows/gates.yml` — the platform jobs leave; one call remains (delta 2).
- `.github/workflows/platform-legs.yml`, `.github/workflows/advisory.yml` — new (delta 2).
- `.claude/commands/close.md`, `CLAUDE.md`, `RELEASING.md` — the reads (delta 3).
- `.claude/agents/hotfix-session.md` (the hotfix's watch of every run it triggers) and `lifecycle-kit/SPEC.md` §The hotfix policy (the same sentence), plus its `docs/lifecycle-kit/SPEC.md` mirror — the push-done read (delta 3).
- `native/targets.list` (the producer's home named at the join-state header and the roster job's prose) and the `native/runners.list` header prose naming `gates.yml` as the producer's home — the producer's new workflow (delta 2).
- `scripts/core-files.list`, `scripts/gate-sdk-config.knobs`, `docs/install-parity-contracts.md` — the registrations (delta 4).
- `.github/workflows/publish.yml` — unchanged: it builds every mapped triple whatever its class. <!-- update-target-exempt: reads the runner token alone -->
- `docs/requirements.md` — unchanged: every joined system is still built and installed on every push. <!-- update-target-exempt: the per-push claim still holds -->
- `docs/gate-sdk/SPEC.md`, `docs/installer/SPEC.md` — the generated mirrors (deltas 1 and 2).

## Retired spellings

- `pair per live line` — the map's two-token grammar, re-phrased as a line with an optional class (delta 1).
- `on every run it triggers,` — the push-budget's unqualified read (delta 3).

## Definition of Done

- [ ] **Causal completeness** — every point of canon-kit/SPEC.md §The causal-completeness check holds for each new state, event, interface and obligation.
- [ ] **Instruction surfaces: instruction only** — close.md and CLAUDE.md name the run read, never the grounds.
- [ ] **Merged with no information lost** — each addition re-phrases the canonical-spec text it refines rather than appending to it.
- [ ] **Amendment deleted** — this file removed on merge (`ls SPEC-*.md`).
- [ ] **Removals propagated** — `## Retired spellings` holds.
- [ ] **Deployed and run** — the build-end push shows a `gates` run carrying no darwin job and an `advisory` run carrying both darwin triples' producer, crate-tests and smoke legs, and the `gates` run concludes while the advisory one is still queued or running.
- [ ] **Entry moved** — `macos-legs-non-blocking` moves to Done before the drain stage.
- [ ] **Gaps filed** — cross-component gaps discovered during the work filed as debt tasks (a build-time causal gap is resolved that session, not deferred).
