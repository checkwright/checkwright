# SPEC amendment: foreign-run-group-kill

Pairs `foreign-run-group-kill`. An adopter engine launching unattended agent tasks through `--foreign-run` asks that the adapter's bound reach what the adapter started, and that what it started be asked to stop before it is killed: its CI script traps `SIGTERM` to stop its container and pool job and close its log. Today only the adapter's own process is killed, and only when the bound expires or the wait fails. This amendment runs every program the two foreign arms spawn as a process group or a Windows job, and stops that whole group at the program's exit as well as at its bound: `SIGTERM` to the group, a configured grace, then `SIGKILL`. It lands before `foreign-run-post-turn-command`, whose place in the turn is set against this stop (the set record's order). The change is delegation-kit's contract, with gate-sdk's record of the crate's `libc` calls moving with it.

**What the tree does today**, each bullet with the probe that settled it:

- The adapter is spawned by `proc::run_bounded_redirected`, and the usage producer by `proc::run_bounded_in`. Each kills its child alone, with `child.kill()`, on the bound's expiry or a wait error, and does nothing at the child's exit. The spend extractor rides `proc::run_bounded_capture`, which spawns a `proc::Tree`, a unix process group led by the child or a Windows job object, and kills the tree only on expiry or a wait error. This is the scope stage's survey of 2026-11-30 (`.workflow/survey-record.md`, "Which foreign-run spawns does the bound kill as a process tree"), whose witness was re-run here: the corpus diff since its rev is empty, and its oracle `grep -n 'Tree::spawn\|child.kill()' native/src/proc.rs` returns one `Tree::spawn` beside the child-only kills.
- `Tree::kill` sends `SIGKILL` to `-pgid` and then kills and reaps the child, so the group is signalled while its leader is unreaped. A leader already reaped, as `reaped_already` reads `ECHILD`, skips the kill (`grep -n 'fn kill' -A15 native/src/proc.rs`; `grep -n 'fn reaped_already' -A10 native/src/proc.rs`). Every poll loop observes an exit with `try_wait`, which reaps.
- `run_bounded_capture`'s other callers are the price-coverage page fetch, the ruling-staleness probe, the agent-selection probe, the update notice and `check-command-liveness`. `run_bounded_in`'s other caller is `run_bounded`, the turn-end liveness hook's reader (`git grep -n 'run_bounded_capture\|run_bounded(\|run_bounded_in' -- native/src`).
- The crate installs no signal handler. Only a test sets `SIGCHLD` to `SIG_IGN`, in a child process (`grep -rn 'SIGCHLD\|sigaction\|SIGINT' native/src`).
- The pinned `libc` 0.2.189 declares `waitid`, `P_PID` and `WNOWAIT` on both linux and apple (`grep -n 'WNOWAIT\|P_PID\|fn waitid'` over its `unix/linux_like/mod.rs` and `unix/bsd/apple/mod.rs`). So an exit can be observed without reaping, and no dependency is added.
- The Windows tree joins the child to a fresh job after `spawn` returns and terminates the job with `TerminateJobObject`. A job that cannot be made or joined leaves the child-only kill (`grep -n 'fn joined' -A15 native/src/proc.rs`).

## What changes

### (1) One spawn discipline: every program the arms spawn is stopped as a group {design-bearing} {user-facing: the entry's Reach decision (scope, 2026-11-30) — the group is stopped at every turn end, before the shape check and the workspace walk, as well as on expiry and on a wait error; the entry's leaning, taken — the usage producer joins the discipline}

**Not yet applied** — delegation-kit/SPEC.md §The foreign-vendor run, step 2, ends "…both in the run's directory, bounded by `DELEGATION_KIT_FOREIGN_TIMEOUT` and stopped as **The stop** says." A new paragraph follows step 4:

> **The stop.** Every program the two arms spawn, the adapter, the spend extractor and the usage producer, runs as its own group: on unix it leads a new process group, and on Windows it joins a new job object. The group is stopped when the program exits, when its bound expires and when a wait for it fails, so nothing it started outlives it. A turn's shape check, its walk and its cleanup therefore read a tree nothing of the turn is still writing. The report and the standard error are final when the line prints, since every member of the group that held them has stopped.

The spend extractor's sentence "and is bounded by `DELEGATION_KIT_FOREIGN_TIMEOUT`, which bounds everything the two arms spawn" becomes "and is bounded by `DELEGATION_KIT_FOREIGN_TIMEOUT` and stopped as a group, as everything the two arms spawn is". §The keyed verdict's "Its bound is `DELEGATION_KIT_FOREIGN_TIMEOUT`, the bound on everything the two arms spawn" gains ", and it is stopped as a group (§The foreign-vendor run, **The stop**)".

- **Why at every exit and not only at the bound.** A turn's end is where the kit reads the tree: the shape check, the patch, the workspace's second walk, and the clone's removal. A child the adapter left running at a clean exit writes through all of them, which is the late-write limit this closes. An exit-only stop is how a vendor CLI that backgrounds a helper and exits 0 leaves it behind.
- **Why every program, the producer included.** The extractor already rides a group. The producer is the same kind of consumer command, run between the same reads. One discipline means a consumer reasons about one rule for everything the arm runs.
- **Why the arm's other bounded spawns keep their kill.** The price-coverage fetch, the ruling-staleness probe, the agent-selection probe, the update notice, `check-command-liveness` and the liveness hook's reader each read one output and write nothing a later read depends on. Each keeps `SIGKILL` on expiry alone, as installer/SPEC.md §The update notice states for the probe.

### (2) The stop's order: `SIGTERM`, a grace, `SIGKILL` {design-bearing} {user-facing: the lead's direction (2026-11-30), from an adopter engine's ask — `SIGTERM` to the group, a grace whose default and bound the spec stage sets, then `SIGKILL`; set here as a `30` second default within `0` to `300`}

**Not yet applied** — **The stop** continues:

> On unix the executor signals the group `SIGTERM`, waits up to `DELEGATION_KIT_FOREIGN_KILL_GRACE` seconds for it to empty, and signals what remains `SIGKILL`. A grace of `0` sends `SIGKILL` alone. A group whose members all exit on `SIGTERM` ends the wait at once, so a program that leaves nothing behind costs no grace.
>
> **No reused id is signalled.** The group's id is its leader's pid, which stays reserved while the leader is unreaped. The executor observes the leader's exit without reaping it, signals the group `SIGTERM`, and only then reaps. It probes the group every poll interval until it is empty or the grace ends. While any member remains, the id stays reserved, and the executor sends `SIGKILL` only right after a probe that found the group live. A bound that expires signals the live leader's group the same way, and the reap follows the leader's exit.

The `wall_ms` sentence becomes: "`wall_ms` is how long the adapter ran, in whole milliseconds on a monotonic clock, from its spawn to its exit, to the wait error, or, on a timeout, to its reap after the stop's signal. So a timed-out run reads at or past the bound. The wait for the rest of its group is not counted." The list of what `wall_ms` never times gains "the stop's wait for the group".

The `DELEGATION_KIT_FOREIGN_TIMEOUT` row's last sentence becomes "A run outliving it is stopped (§The foreign-vendor run, **The stop**) and reads as failed." A new row follows it:

> - `DELEGATION_KIT_FOREIGN_KILL_GRACE` — the seconds **The stop** waits between `SIGTERM` and `SIGKILL` (§The foreign-vendor run); default `30`, validated an integer from `0` to `300` by the table validator. `0` sends `SIGKILL` alone. It is read on unix only.

- **Why `SIGTERM` first.** It is the signal a program traps to clean up: a CI script stops its container, frees its job and closes its log. `SIGKILL` cannot be trapped, so a stop that sends it alone leaves whatever the trap would have freed.
- **Why `30`.** A container stop grants its own process a ten-second grace before it kills. A trap that stops a container needs that grace and its own work to fit inside the kit's, with room to spare. The grace costs nothing unless a member outlives `SIGTERM`.
- **Why a bound of `300`.** The grace runs at every turn end that leaves a member ignoring `SIGTERM`, and on top of the timeout. A cleanup that needs more than five minutes is a job for the caller's own reaper, not for a turn's end.
- **Why one knob for every program the arms spawn.** A consumer's extractor or producer that starts a helper traps the same signal. A second knob would be a calibration no one has asked to set apart.

### (3) The leader is never auto-reaped {design-bearing} {user-facing: the entry's settle list — a unix leader killed before its reap, so no reused pid is signalled}

**Not yet applied** — the `exit` paragraph's second sentence becomes:

> A lost status is a wait that failed. The executor then stops the adapter's group first, so no turn leaves a child running. Each arm restores `SIGCHLD`'s default disposition at its entry, so a status a caller's ignored `SIGCHLD` would let the kernel reap is read rather than lost. Where the kernel reaped the leader anyway, the executor signals no group, since its id may then name another process's.

- **Why restore the default.** Under an ignored `SIGCHLD` the kernel reaps the leader as it exits. Its pid then frees for reuse while the executor still means to signal its group, and its status is lost. Restoring the disposition makes delta 2's order hold however the caller was launched. The disposition is process-wide and the arm is the process, so nothing else is touched. Each child inherits the default too.

### (4) An interrupt stops the running group {design-bearing} {user-facing: the entry's settle list — the interrupt an own-group adapter no longer receives from the terminal}

**Not yet applied** — **The stop** continues:

> **An interrupt is forwarded, and ends the arm.** A program leading its own group no longer receives a terminal's interrupt, which reaches only the terminal's foreground group. So each arm, on unix, catches `SIGINT`, `SIGTERM` and `SIGHUP`. On one of them it sends that same signal to the running group, waits out the grace, and sends `SIGKILL` to what remains. It then ends by that signal with its default disposition, printing no line. Nothing after the stop runs: no shape check, no extractor, no producer and no cleanup. A one-shot clone stays under its key, as a killed run's scratch does, and the scratch dir's reset reclaims it.

- **Why forward the signal received rather than `SIGTERM`.** A terminal's interrupt today reaches the adapter and everything in its group as `SIGINT`, and a vendor CLI may treat that as "cancel the turn" rather than "terminate". Forwarding it keeps what the adapter met before this change. The grace and `SIGKILL` add the bound that was missing. A supervisor's `SIGTERM` to the executor alone used to leave the adapter running, and now stops it.
- **Why end by the signal and print no line.** The turn did not end, so there is no verdict to print. A caller reading the exit status sees the signal, the reading its shell gives any interrupted command.

### (5) Windows: the job, terminated at every stop {design-bearing} {user-facing: the lead's direction (2026-11-30) — the spec stage decides whether `CTRL_BREAK` is worth its console-only reach, and the missing trap is an honest limit either way; decided here as no `CTRL_BREAK`}

**Not yet applied** — **The stop** continues:

> On Windows the executor terminates the job at every stop, and there is no grace: `DELEGATION_KIT_FOREIGN_KILL_GRACE` is not read. A job that cannot be made or joined leaves the program's own process the only one stopped.

- **Why no `CTRL_BREAK`.** It reaches only the processes attached to the executor's console. It needs the program spawned in a new console process group, which also turns off its `Ctrl+C`, so the interrupt delta 4 keeps on unix would be lost here. An executor with no console, under a scheduler or a service, cannot send it at all. A stop signal that works only sometimes would leave a consumer's trap untested in exactly the runs that matter.

### (6) The honest limits {design-bearing}

**Not yet applied** — §The foreign-vendor run's limit **The kill** is replaced by:

> - **What leaves the group.** A program the turn started that moved itself out of the group, as a daemon, a `setsid` or a container a service runs does, is out of reach of the stop. Its late write reads as the turn's, or lands in a removed or kept clone. No portable mechanism tells the executor that such a process exists, so the line cannot name one and the kit reports nothing. Stopping it is the caller's, by whatever key it tagged it with.
> - **An executor killed outright.** `SIGKILL` to the executor runs no handler, so its running group is left as it was. On Windows that holds for any end of the executor, `Ctrl+C` included, since the job is not closed on exit.
> - **Windows has no stop signal.** A program cannot trap the job's termination, so a cleanup a consumer's trap performs on unix does not run there. A process the program starts before it joins the job is outside the job. A vendor CLI that makes a job of its own nests it inside the kit's, which still terminates it, but no test here runs one (inferred).
> - **The id after the leader's reap.** Between the probe that found the group live and the `SIGKILL` that follows it, the group can empty and its id be reissued to a new group. The window is one system call wide.
> - **A member in an uninterruptible wait** takes `SIGKILL` when the wait returns. The executor does not wait for that.

- **Why the escape is a limit and not a failure.** A process escaping the group could be made a tool error. The executor sees the group, and only the group: nothing it can read portably says a process left it. A verdict that could be emitted only where an escape happened to be visible would read `OK` for every escape it missed, so the stated limit is the honest reading.
- **Why the post-kill survivor is not named.** A member the probe still finds after `SIGKILL` is either a zombie its own parent has yet to reap or one in an uninterruptible wait, and neither runs user code again. Naming it would report a transient state as a defect.

### (7) gate-sdk's record of the `libc` calls {mechanical}

**Not yet applied** — gate-sdk/SPEC.md §The second dependency's use list "kills a bounded child's process group (installer/SPEC.md §The update notice)" becomes "kills a bounded child's process group (installer/SPEC.md §The update notice) and stops a foreign run's (delegation-kit/SPEC.md §The foreign-vendor run)", and its sentence on the `unsafe` calls is rewritten:

> Its `unsafe` calls are `kill` to a pid or a group, with `0`, `SIGTERM`, `SIGKILL` or a forwarded signal; `waitid` with `WNOWAIT` over a zeroed stack-local `siginfo_t`; `sigaction` installing a handler that only stores the signal's number in an atomic; `signal` restoring a default disposition; `raise`; `geteuid`; `statvfs` over a zeroed stack-local `statvfs`; and `localtime_r` and `mktime`, each over a zeroed stack-local `tm`. None touches memory the crate owns beyond its stack-local argument. The group a kill names is an unreaped leader's own pid or one a probe has just found live (delegation-kit/SPEC.md §The foreign-vendor run, **The stop**).

### (8) The knob, its rosters and the help {mechanical} {user-facing: delta 2's direction, which the knob row and the help restate}

**Not yet applied** —

- §The foreign-vendor run's declared knob list gains `DELEGATION_KIT_FOREIGN_KILL_GRACE` after `DELEGATION_KIT_FOREIGN_TIMEOUT`, and so does `foreign_run::KNOBS`.
- `native/src/knobs/delegation_kit.rs` gains the scalar row, default `30`, and the validator its range.
- delegation-kit/templates/delegation-config.knobs gains a commented row with its `spec:` line.
- `native/src/runner.rs`' `--foreign-run` help gains one sentence: "What the adapter started is stopped with it at its exit and at its bound: SIGTERM to its group, DELEGATION_KIT_FOREIGN_KILL_GRACE seconds, then SIGKILL." The README arm block's `--foreign-run` comment is not lengthened, since its line already carries the exits.

### (9) The rows that hold the stop {design-bearing}

**Not yet applied** — §Testing's foreign-vendor list gains:

> - the stop: a stub adapter that backgrounds a writer and exits 0 leaves no writer behind after an `OK`. The same writer under the one-second timeout row never writes. A writer trapping `SIGTERM` writes its trap's marker within the grace, and one ignoring it is killed when the grace ends, a grace of `0` leaving no trap marker. A spend extractor's and a usage producer's backgrounded writer are stopped the same way. On a unix host, a child process running the arm under an inherited ignored `SIGCHLD` reads the adapter's real status, and one sent `SIGINT` during the turn forwards it to the group, ends by it and prints no line. Each case runs on every host the crate tests on, the Windows leg asserting the job's termination and no trap.

The `proc` rows gain a unit test that an exit observed without a reap leaves the group signallable, and that the arm's other bounded spawns keep their expiry-only kill.

## Producers and consumers

- **The stop at a program's exit.** Producer: each foreign arm, after every program it spawns, at that program's exit, its bound or a failed wait (deltas 1 and 2). Consumer: the program's group, whose members receive `SIGTERM` and then `SIGKILL`, and on Windows the job's termination. The enabling configuration is any configured adapter. No knob turns the stop off, and a grace of `0` keeps it as `SIGKILL` alone.
- **`DELEGATION_KIT_FOREIGN_KILL_GRACE`.** Producer: the consumer's knob file, defaulting to `30`. Consumers: the stop on unix (delta 2), the table validator (delta 8), the arm's declared knob roster and `--emit knob-values`. On Windows nothing reads it (delta 5).
- **`SIGCHLD`'s restored disposition.** Producer: each arm's entry (delta 3). Consumer: the kernel, which then leaves every exited child a zombie for the executor to observe, and every child, which inherits it.
- **The forwarded interrupt.** Producer: the arm's handler, on `SIGINT`, `SIGTERM` or `SIGHUP` (delta 4). Consumers: the running group, and the arm's caller, which reads the signal as the exit status with no line on stdout. The caller's own stop-by-key is the consumer of what the arm leaves, a one-shot clone included.
- **The `libc` call roster.** Producer: the commit that lands the stop. Consumer: gate-sdk/SPEC.md §The second dependency's soundness record (delta 7), read by whoever admits the next `unsafe` call.
- **Point 2, roster-holding readers.** The knob lands in the arm's declared knob list, `foreign_run::KNOBS`, the knob table, the template knob file and the help (delta 8). Roster probe: `git grep -n -e 'FOREIGN_TIMEOUT' -e 'FOREIGN_SPEND_CMD'` over the tracked tree, which names every surface rostering the arm's knobs. gate-sdk/SPEC.md §The non-gate arm's spawner paragraphs name what the arms spawn, not how they stop it, so neither moves.
- **Point 5, narrowing.** None. Nothing a caller received is withdrawn. What it gains is a stopped group at each end, and a status an ignored `SIGCHLD` used to lose.
- **Point 6, every member.** The obligation is over the programs the two arms spawn. The adapter rides `run_bounded_redirected`, and the extractor `run_bounded_capture`. The producer rides `run_bounded_in` through `verdict::produce`, which only `verdict::keyed` and `after_failed_turn` call (`git grep -n 'produce(' -- native/src/hook/verdict.rs native/src/emit/foreign_run.rs`). Each takes the stop (delta 1). The post-turn command `foreign-run-post-turn-command` adds joins it there. Where that command has landed first, its spawn takes the stop with the three above, and **The stop**'s list of programs names it.

## Existing sections updated

Roster probe: `git grep -n -i -e 'process group' -e 'job object' -e 'kills the adapter' -e "adapter's own process" -e 'is killed and reads' -e 'SIGCHLD' -e 'kill(-pgid'` over the tracked tree, less `docs/posts/`.

- delegation-kit/SPEC.md §The foreign-vendor run — step 2's bound clause, the new **The stop** paragraph, the `exit` and `wall_ms` paragraph, the extractor's bound sentence, the limit **The kill** and its four new neighbours, and the declared knob list (deltas 1, 2, 3, 4, 5, 6 and 8).
- delegation-kit/SPEC.md §The keyed verdict — the producer's bound sentence (delta 1).
- delegation-kit/SPEC.md §Layout and configuration — the `DELEGATION_KIT_FOREIGN_TIMEOUT` row and the new `DELEGATION_KIT_FOREIGN_KILL_GRACE` row (delta 2).
- delegation-kit/SPEC.md §Testing — the stop bullet (delta 9). The lost-status bullet stands: it runs `proc`'s spawn under an ignored `SIGCHLD` in a child process and never enters the arm, so delta 3's restore does not reach it.
- delegation-kit/templates/delegation-config.knobs — the commented grace row (delta 8).
- gate-sdk/SPEC.md §The second dependency — the `unsafe` call roster (delta 7).
- native/src/proc.rs — `Tree` gains the observed-unreaped exit, the stop's order and the interrupt check. `run_bounded_redirected` spawns a `Tree`, `run_bounded_capture` takes the stop for its foreign caller and keeps the expiry-only kill for the rest, and the producer's spawn takes the stop. The unit tests follow (deltas 1, 2, 3, 4, 5 and 9).
- native/src/emit/foreign_run.rs — the arm entries' `SIGCHLD` restore and handler install, `KNOBS`, and the stop rows (deltas 3, 4, 8 and 9).
- native/src/hook/verdict.rs — `produce`'s spawn (delta 1).
- native/src/knobs/delegation_kit.rs — the grace row and its range check (delta 8).
- native/src/runner.rs — the `--foreign-run` help sentence (delta 8).
- docs/delegation-kit/SPEC.md, docs/gate-sdk/SPEC.md — the generated mirrors (all deltas).
- installer/SPEC.md §The update notice — unchanged: its probe keeps the expiry-only `SIGKILL`, which delta 1's last ground states. <!-- update-target-exempt: named so the probe's hit is accounted for; no text moves -->

## Retired spellings

- None — the change adds a knob, a stop order and a handler, and retires no name.

## Definition of Done

- [ ] **Causal completeness** — every point of canon-kit/SPEC.md §The causal-completeness check holds for each new state, event, interface and obligation.
- [ ] **Instruction surfaces: instruction only** — the help line and the template knob row carry the stop's shape, never its grounds.
- [ ] **Merged with no information lost** — each addition re-phrases the canonical-spec text it refines rather than appending to it.
- [ ] **Amendment deleted** — this file removed on merge (`ls delegation-kit/SPEC-*.md`).
- [ ] **Removals propagated** — `## Retired spellings` holds.
- [ ] **Deployed and run** — one live `--foreign-run` on an adapter this repo's overlay configures prints its line, and no process of the turn's group survives it (`pgrep -g <pgid>` empty after the call, the pgid read from a stub's own `ps -o pgid=` written into the report).
- [ ] **Remote oracle** — the Windows crate leg is green on the mid-iteration push the set record budgets, since only it runs the job's termination at a program's exit.
- [ ] **Entry moved** — `foreign-run-group-kill` moves to Done before the drain stage, once the remote oracle above is green, per build's remote-oracle rule.
- [ ] **Gaps filed** — cross-component gaps discovered during the work filed as debt tasks.
