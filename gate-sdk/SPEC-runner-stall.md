# SPEC amendment: runner-stall

Pairs `runner-stall-bound`. `--run` waits on each member for as long as the member runs, so a member whose output stops growing holds the battery, and the session waiting on it, until someone kills it. This amendment adds a per-member stall bound: a knob naming N minutes without growth in the member's captured output. When the bound is reached, the member's whole process tree is stopped, and the run exits 3 naming the member.

**What the tree does today**, each bullet with the probe that settled it:

- A member is spawned through `proc::dispatch` from `runner::dispatch_one`, and the call blocks on the child's status. The child gets no process group of its own, and no runner timeout exists. Probe: `grep -n "fn dispatch_one" native/src/runner.rs` and `grep -n "fn dispatch" native/src/proc.rs`. The hook arm reuses `dispatch_one`, serially (§git-hook).
- A child's two streams merge into one capture file. Its size is the member's output, observable while the member runs. Probe: §run-gates, *A child's two streams merge into one capture file*.
- The crate already stops a whole process tree. `proc::Tree` spawns a unix process group, or a Windows job object, and stops it with a grace between the first signal and `SIGKILL`. Its callers are the update notice's bound and the foreign-vendor run. Probe: `grep -n "struct Tree\|struct Stop" native/src/proc.rs`, and installer/SPEC.md §The update notice and delegation-kit/SPEC.md §The foreign-vendor run, *The stop*.
- The tails a verdict line takes are cited, not counted, because a later dispatch shape may add one. The `--json` `error` causes are `notApplicable`, `refused` and `tool`, under contract `1.1.0`. Probe: §run-gates, the tail paragraph and the `members` object.

## What changes

### (1) The stall bound {design-bearing} {user-facing: the entry's deliverable, a knob naming N minutes of no log growth, after which the member is stopped and the run exits 3 naming it}

**Not yet applied** — §run-gates gains a paragraph after *A child killed by a signal reports `exit 128+n`*:

> **`GATE_SDK_STALL_MINUTES` bounds how long a member may run without output.** Empty, the default, sets no bound. Set to a positive integer N, it applies to every member that `--run` and the hook arm dispatch. Each member then spawns as its own process tree, a unix process group or a Windows job object, and the runner samples the size of the member's capture file. Once N minutes pass with no growth, the runner stops the tree: the first signal, a grace, then `SIGKILL` on unix, and the job's termination on Windows. The stop is the crate's process-tree stop, which the update notice's bound already uses. The member's verdict line ends with the tail `(stalled N min, exit 3)`, and its banner and capture print as any erroring member's do. The run composes as for any errored member: `error` at exit 3, or `fail` where another member failed. A value that is not a positive integer refuses at exit 2, naming the knob, before any member runs.
>
> - **Why output growth and not wall time.** A long member that is still printing is working, and a wall-clock bound would need tuning per member and per host. A member printing nothing for N minutes is the wedge the bound exists for. A member that is silent by design for longer than N is one the consumer bounds higher, or leaves unbounded.
> - **Why the whole tree.** A member is often a shell running a further program. Stopping only the direct child would leave the wedged grandchild holding the capture file and the worker.
> - **Why off by default.** A default bound would error a slow member on a slow host where every run today passes. The consumer sets the bound its own members fit.
> - **Honest limit.** Growth is sampled, so a stop lands up to one sampling interval after the bound. A member that prints a keep-alive line forever is never stalled. A stalled member's time enters the timings file as it ran, about the bound, so the file's total and its slowest-member row carry the stall (delta 4).

The tail paragraph's list gains `(stalled N min, exit 3)`.

### (2) The run document's cause {design-bearing} {user-facing: the entry's deliverable, the stop named in the `--json` verdict, a minor contract bump}

**Not yet applied** — §run-gates' `members` paragraph adds a fourth `error` cause: `stalled`, for a member stopped by the stall bound, whose `exit` is 3. The `contract` row's version becomes `1.2.0`, a minor, since a value is added. Every golden in `docs/contracts/run/v1/` carries the version, so all five move to `1.2.0`, and `error.json` also gains a stalled member. §run-gates' *The goldens* paragraph names the members of `error.json`, and gains the stalled one.

### (3) The knob row {mechanical}

**Not yet applied** — gate-sdk's table gains `GATE_SDK_STALL_MINUTES`, a scalar defaulting to empty, refused through the table's floor refusals when set to anything but a positive integer. §Layout and configuration's knob list gains its bullet after `GATE_SDK_JOBS`: *`GATE_SDK_STALL_MINUTES` (default empty, no bound): the minutes a member may run without output before the runner stops it and errors the run (§run-gates).* It is a table row and not environment-only, because a consumer persists the bound its members fit.

### (4) The timings reader {mechanical}

**Not yet applied** — drift-kit/SPEC.md §Bundled KPIs, kpi-gate-runtime's paragraph gains a closing sentence: *A battery that stopped a stalled member (gate-sdk/SPEC.md §run-gates) records that member at about its stall bound, so `TOTAL` and the slowest-gate rows carry the stall and read as a wedge, not as the gate's cost.*

## Producers and consumers

- **The knob.** Producer: a consumer's knob file, or an exported scalar, set by an adopter whose battery has wedged. Consumers: `--run`'s dispatcher and the hook arm's, which spawn under the bound (delta 1).
- **The stalled verdict.** Producer: the runner's stop. Consumers: the transcript's verdict line and its tail grammar, read by `--emit-parse-gates-log`, which reads `(…, exit 3)` tails by their exit; the `--json` document's `error` cause (delta 2); and the SARIF log, which writes an errored member as `fail` and takes no change.
- **The timings file.** Producer: the runner, which records a stalled member's elapsed time as it ran, as for any member. Consumer: drift-kit's `kpi-gate-runtime`, which reads the file unchanged (delta 4).
- **Point 2, roster-holding readers.** The tail list in §run-gates and the run document's cause set (deltas 1 and 2). `--emit-parse-gates-log` parses tails by their closing `exit N)`. Probe: `git grep -n "dispatch harness error" -- native/src gate-sdk` over the crate and the kit, read for tail parsers. The five goldens in `docs/contracts/run/v1/` (delta 2). Probe: `grep -c '"contract":"1.1.0"' docs/contracts/run/v1/*.json` counts one in each.
- **Point 5, narrowing.** None by default. Under a set bound, a member that would have hung forever now errors at exit 3 instead.
- **Fields.** The knob's value, read by the dispatcher. The cause `stalled`, read by a `--json` caller that branches on `error`.

## Existing sections updated

Roster probe: `git grep -n -e "dispatch harness error" -e "1\.1\.0" -- gate-sdk/SPEC.md docs/contracts` over the tracked tree.

- `gate-sdk/SPEC.md` §run-gates — the stall paragraph, the tail list (delta 1), the cause and the contract version (delta 2).
- `gate-sdk/SPEC.md` §git-hook — the hook arm's dispatch applies the bound (delta 1).
- `gate-sdk/SPEC.md` §Layout and configuration — the knob bullet (delta 3).
- `gate-sdk/SPEC.md` §run-gates' *The goldens* paragraph — `error.json`'s member list gains the stalled member (delta 2).
- `docs/contracts/run/v1/` — all five goldens carry the version, so each moves to `1.2.0`, and `error.json` gains the stalled member (delta 2). `native/src/runner.rs`' `CONTRACT` and `gate-sdk/gate-tests/run-json.test.sh`' two `1.1.0` literals move with them (delta 2).
- `native/src/proc.rs` unit tests — a child that sleeps without output, stopped after a short bound through the same stop function, on every host the crate tests run on, Windows included (delta 1). `gate-sdk/gate-tests/run-ordering.test.sh` — a refused bound at exit 2 (delta 3).
- `drift-kit/SPEC.md` §Bundled KPIs — the kpi-gate-runtime sentence (delta 4).
- `docs/gate-sdk/SPEC.md` and `docs/drift-kit/SPEC.md` — the generated mirrors (all deltas).

## Retired spellings

- None — the tail list is cited, not closed, so adding a tail retires nothing.

## Definition of Done

- [ ] **Causal completeness** — every point of canon-kit/SPEC.md §The causal-completeness check holds for each new state, event, interface and obligation.
- [ ] **Instruction surfaces: instruction only** — no new instruction surface.
- [ ] **Merged with no information lost** — the tail list and the cause set are rephrased in place.
- [ ] **Amendment deleted** — this file removed on merge (`ls gate-sdk/SPEC-*.md`).
- [ ] **Removals propagated** — `## Retired spellings` holds.
- [ ] **Entry moved** — `runner-stall-bound` moves to Done before the drain stage.
- [ ] **Gaps filed** — cross-component gaps discovered during the work filed as debt tasks (a build-time causal gap is resolved that session, not deferred).
