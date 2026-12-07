# SPEC amendment: wall-clock cap

Pairs `runner-wall-clock-cap`. `GATE_SDK_STALL_MINUTES` stops only a battery member that has gone silent. A member that hangs while still printing runs unbounded, so an adopter keeps an outer timeout around its battery. This amendment adds a per-member wall-clock cap beside the stall bound. It stops a member at the cap through the same process-tree stop, with a named tail and exit 3, and the run document gains the cause word.

**What the tree does today**, each bullet with the probe that settled it:

- The stall bound is the only per-member stop. `proc::dispatch` takes `stall: Option<Stall>`, a growth due and a `Stop`, and reports `stalled`. Probe: `grep -n "pub fn dispatch" -A10 native/src/proc.rs`.
- A stopped member's tail is `(stalled N min, exit 3)`, and its run-document entry is `kind` `error` with `error` `stalled` at `exit` 3. Probe: `grep -n "fn stalled_tail\|STALLED_CAUSE" native/src/runner.rs`.
- The run document is at contract `1.2.0`, and its five goldens in `docs/contracts/run/v1/` carry that version. Probe: `grep -c '"contract":"1.2.0"' docs/contracts/run/v1/*.json`.
- The stall section's grounds bullet *Why output growth and not wall time* rules a wall-clock bound out as needing tuning per member and per host. Probe: `grep -n "Why output growth" gate-sdk/SPEC.md`.
- The adopter's report: on v0.70.0 with the stall knob at 1, a silent member stopped at 60s with exit 3. A member printing every 5s ran 150s, exited 0, and was never stopped. The mechanism it reports is the sampled-growth rule the stall section states, and the crate's own case `a member still printing was stopped` holds it. Probe: `grep -n "a member still printing was stopped" native/src/proc.rs`.

**A cap and a stall bound answer different wedges.** The stall bound stops a member that stopped working. The cap stops one that is working on the wrong thing for too long, such as a retry loop that logs each attempt or a watcher that never sees its condition. Neither replaces the other, and both are off by default for the stall bound's reason: a default would error a slow member on a slow host where every run passes today. A consumer sets a cap above its slowest member's time on its slowest host, so the stall bound's case against wall time, tuning per member and per host, is the consumer's one number. It stops being the reason no bound exists.

## What changes

### (1) The cap knob and its stop {design-bearing} {user-facing: the deliverable as filed — a per-member wall-clock cap beside the stall knob, stopping a member at the cap with a named stop line and exit 3, so a caller drops its outer timeout}

**Not yet applied.** In gate-sdk/SPEC.md §Layout and configuration, after the `GATE_SDK_STALL_MINUTES` bullet:

> - `GATE_SDK_CAP_MINUTES` (default empty, no cap): the minutes a member may run in all before the runner stops it and errors the run (§run-gates). It is a table row for the stall bound's reason.

In §run-gates, the stall paragraph's second and third sentences become *Set to a positive integer N, it applies to every member that `--run` and the hook arm dispatch. While it or `GATE_SDK_CAP_MINUTES` is set, each member spawns as its own process tree, a unix process group or a Windows job object, and the runner samples the size of the member's capture file through its own handle on it.* The rest of the paragraph stands. A paragraph follows it:

> **`GATE_SDK_CAP_MINUTES` bounds how long a member may run in all.** Empty, the default, sets no cap. Set to a positive integer N, it applies to the members the stall bound reaches, and it is checked on the same sampling tick. Once N minutes pass from the member's start, the runner stops its tree with the stall bound's stop. The member's verdict line ends with the tail `(capped N min, exit 3)`, and the run composes as for a stalled member. Under both bounds, the first to fall due stops the member and names its own tail. A value that is not a positive integer refuses at exit 2, naming the knob, before any member runs.

The grounds bullet *Why output growth and not wall time* is replaced by:

> - **Why two bounds.** Output growth tells a wedged member from a long one, so the stall bound needs no tuning per member. A member that hangs while it prints still grows, and only a wall-clock cap stops it. A cap is a number per tree, above the slowest member on the slowest host, so a consumer sets the stall bound alone, the cap alone, or both.

The *Why off by default* bullet reads *A default bound or cap would error …*. The *Honest limit* bullet's first sentence becomes *Growth and the clock are sampled, so a stop lands up to one sampling interval after either bound.* Its keep-alive sentence becomes *A member that prints a keep-alive line forever is never stalled, and only the cap stops it.* The tails sentence in the paragraph above the stall bound gains `(capped N min, exit 3)` after `(stalled N min, exit 3)`.

In code:

- `native/src/knobs/gate_sdk.rs` gains `Row::scalar("GATE_SDK_CAP_MINUTES", "")`, with the stall knob's validation cases.
- `native/src/runner.rs` reads it beside `stall_minutes` and refuses a malformed value with the same message shape. It adds `capped_tail` and a `capped` cause beside `stalled_tail` and `STALLED_CAUSE`.
- `native/src/proc.rs`'s `dispatch` takes the cap as a deadline from the spawn, checked on the poll that samples growth. It reports which bound fired, in place of the `stalled` flag. Its unit cases sit beside the stall cases, on millisecond bounds:
  - a member printing past the cap is stopped and reported capped;
  - a member finishing under the cap is not stopped;
  - under both bounds, a silent member reports stalled and a printing one reports capped.
- `native/src/emit/git_hook.rs` passes the cap where it passes the stall bound.
- `gate-sdk/gate-tests/run-ordering.test.sh` holds the knob end to end beside the stall bound's cases: a registry run under `GATE_SDK_CAP_MINUTES=5` passes, and a value of `0` refuses at exit 2 naming the knob with no member run.
- Coverage is the unit cases above and those two. No fixture pair applies to a runner knob, since a fixture pair holds a gate, and no smoke case is owed: a stop at the cap needs a run of at least a minute.

### (2) The run document names the cap {design-bearing}

**Not yet applied.** In gate-sdk/SPEC.md §run-gates' run-document section:

- The `contract` row reads `1.3.0`.
- The member paragraph's error list reads *was stopped for a stall or at the cap* in place of *was stopped for a stall*. It reads *`stalled` for a member stopped for a stall, `capped` for one stopped at the cap* in place of *`stalled` for a stopped member*, and *A member that could not be started or was stopped carries `exit` 3*.
- The goldens paragraph's `error.json` gains a member stopped at the cap.

Under the verdict-contract rule a new value is a minor, so every golden's `contract` moves to `1.3.0`. `error.json` gains `{"error":"capped","exit":3,"kind":"error","name":"check-d"}`. The runner's unit test on `member_entry` gains the capped case.

### (3) A release declaration {mechanical}

**Not yet applied.** `.workflow/release-declarations.md` gains these bullets:

- Under Knob changes, `GATE_SDK_CAP_MINUTES` — new. Problem: a battery member that hangs while printing ran unbounded, past the stall bound, so an adopter wrapped its battery in an outer timeout. Probe: none, since the cap is off until set. An adopter with such a wrapper sets the knob and drops the wrapper.
- Under Behavior changes, **the run document's contract `1.3.0`**, adding the `capped` error word. Probe: `grep -rn '"stalled"' <your run-document readers>`. A reader that branches on the error word meets the new value only where the cap is set.

## Producers and consumers

- **The knob.** Producer: the consumer. Consumers: the runner's read and its validator (delta 1), the battery and the hook arm's dispatch (delta 1).
- **The capped stop.** Producer: `proc::dispatch` (delta 1). Consumers:
  - the runner's verdict tail;
  - the run document's member entry (delta 2);
  - the timings file, which records the member's time as it ran, about the cap, as for a stall.
- **The tail `(capped N min, exit 3)`.** Consumer: `--emit-parse-gates-log`, which reads the verdict prefix and the member name and nothing inside the parentheses. A capped member reads `fail` there, as a stalled one does. Probe: `tail` in `native/src/emit/parse_gates_log.rs`.
- **The `capped` word.** Consumers: run-document readers, an adopter's CI among them. No in-tree reader branches on the error word. Probe: `grep -rn '"stalled"' native/src`, which hits the runner and the turn-end liveness hook. The hook's `stalled` is a field name of its own log line, unrelated to the run document.
- **Point 5.** No delta narrows a corpus.
- **Point 6.** The bound set's members are the stall bound and the cap, each satisfied by its own tail and cause word. The golden set's members are the five files, each satisfied by `1.3.0`.

## Existing sections updated

Roster probe: `grep -n "STALL_MINUTES\|stalled N min\|Why output growth\|1\.2\.0" gate-sdk/SPEC.md`; `grep -rln "1\.2\.0" docs/contracts/run`.

- `gate-sdk/SPEC.md` §Layout and configuration, §run-gates and its run-document section (deltas 1 and 2).
- `docs/gate-sdk/SPEC.md`, the docs mirror (deltas 1 and 2).
- `native/src/knobs/gate_sdk.rs`, `native/src/runner.rs`, `native/src/proc.rs`, `native/src/emit/git_hook.rs`, `gate-sdk/gate-tests/run-ordering.test.sh` (delta 1).
- `docs/contracts/run/v1/` and its five goldens (delta 2).
- `.workflow/release-declarations.md` (delta 3).

## Retired spellings

- `Why output growth and not wall time` (delta 1).

## Definition of Done

- [ ] **Causal completeness** — every point of canon-kit/SPEC.md §The causal-completeness check holds for each new state, event, interface and obligation.
- [ ] **Instruction surfaces: instruction only** — the merged paragraph states the cap and its tail; the grounds above stay in history.
- [ ] **Merged with no information lost** — the cap paragraph reads as one document with the stall bound's.
- [ ] **Amendment deleted** — this file removed on merge (`ls gate-sdk/SPEC-*.md`).
- [ ] **Removals propagated** — `## Retired spellings` holds.
- [ ] **Entry moved** — `runner-wall-clock-cap` moves to Done at the merge, a stage before the drain stage.
- [ ] **Gaps filed** — cross-component gaps discovered during the work filed as debt tasks (a build-time causal gap is resolved that session, not deferred).
