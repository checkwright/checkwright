# delegation-kit

Safe delegated-`Agent` execution for budget-bounded sessions. A supervisor dispatches sub-agents that are cheap to spawn and expensive to trust; this kit packages the supervisor-side protocol plus the pieces of it a machine can hold: a trustworthy budget verdict (`usage-verdict`), the gates and the opt-in hooks the [Install](#install) steps wire.

Why: three failure surfaces dominate delegation. **Shared mutable state** — two committing agents race the git index and one sweeps the other's staged files under the wrong message (the index and HEAD are shared for *every* committing agent, disjoint source files notwithstanding). **Interrupted long units** — a usage-window wall fires mid-flight and the uncommitted investigation dies with the session. **Untrustworthy self-reports** — a sub-agent's "passed" claim, or a gate quietly weakened to make its commit pass. The protocol closes all three, and those pieces are its mechanical floors. See [SPEC.md](SPEC.md) for the full contracts.

This file ships in the installer payload; what that payload withholds, and where this page's `SPEC.md` links then resolve, is [gate-sdk/SPEC.md §Consumer payload](../gate-sdk/SPEC.md#consumer-payload).

## Install

Procedure: steps

Vendor the kit beside [gate-sdk](../gate-sdk/), which it requires, or elsewhere [with the kit set declared](../gate-sdk/README.md#quick-start), then:

1. Register the gates — add to your `gates.list`:

   <!-- gate-roster:begin -->
   ```
   check-gate-tamper
   check-agent-tier-explicit   # every tracked agent definition states a model: tier
   check-brief-authority   # a brief names no forbidden grant and every required section
   check-delegation-clauses   # every installed clause block holds its rendered clause or a trim with a reason
   ```
   <!-- gate-roster:end -->

   They resolve through gate-sdk's registry path and the pre-commit hook runs those their `# graph:` manifests trigger, read at commit. `--install-hooks` on the gate binary `GATE_SDK_NATIVE_BIN` names places both hooks in a clone once, and a gate registered later is reached with no re-install.

2. Bind the protocol skill and add its resident pointer:
   - Create `agent-execution.md` in your agent-skill directory as a binding shim naming `templates/agent-execution.md` and binding its two slots — the shared-file roster and the validate battery ([SPEC.md §One template, a resident pointer](SPEC.md#one-template-a-resident-pointer)).
   - Write your delegation pre-authorization sentence into your `CLAUDE.md` under a heading of your own, then name `CLAUDE.md` in `DELEGATION_KIT_CLAUSE_TARGETS` and name `protocol-pointer` alone for it in `DELEGATION_KIT_TARGET_CLAUSES` (the optional clause install), so `--install-delegation` writes the `/agent-execution` pointer beside your sentence. The protocol loads behind that trigger, so the block stays a pointer, never a digest.

   <!-- harness-binding: the sentence that declares the binding to an adopter -->
3. Wire a `usage.txt` producer so `usage-verdict` has a snapshot to read — point your harness `statusLine` at `bash "<project-dir>/gate-sdk/bin/run-gates.sh" --statusline` (`<project-dir>` is your harness's project-directory variable, here and in the two hook registrations; Claude Code's is `${CLAUDE_PROJECT_DIR}`), point `DELEGATION_KIT_REFRESH_CMD` at the gate binary `GATE_SDK_NATIVE_BIN` names with its `--usage-poll` arm so every verdict call refreshes the snapshot on demand (or wire the same poller under a timer), keeping it fresh while a supervising session sits static, or have any producer honour the snapshot contract ([SPEC.md §The usage.txt contract](SPEC.md#the-usagetxt-contract)). The statusline producer also renders a status bar, whose field set is [SPEC.md §The statusline arm](SPEC.md#the-statusline-arm)'s; the three mandatory snapshot lines are the floor, and supplying the optional weekly keys arms the second (7-day) pause axis.

### Optional

1. Wire the Agent budget guard: register the gate binary `GATE_SDK_NATIVE_BIN` names, under `<project-dir>` and with no executable suffix, as a hook's `command` under `PreToolUse` matcher `Agent` in your harness settings file, with `--hook agent-budget-guard` as its `args`. There is nothing to copy: the guard is a binary arm, and the registration names it directly. It fires `usage-verdict` at every dispatch, blocking on a PAUSE verdict and advising otherwise ([SPEC.md §The delegation model](SPEC.md#the-delegation-model)). Unwired, it is inert. <!-- harness-binding: a wiring instruction an adopter pastes -->

2. Bind your tiers: set one `DELEGATION_KIT_TIER_MODEL[] = <class>=<model>[,<effort>]` element per class in your delegation config, an alias to follow the newest model or an exact model id to pin one, the classes being `judgment`, `routing` and `mechanical` unless `DELEGATION_KIT_TIER_CLASSES` names your own; declare each agent definition's `tier:` in its frontmatter, then run the gate binary `GATE_SDK_NATIVE_BIN` names with `--emit agent-tiers --write` to generate its `model:`, and its `effort:` where the class binds one ([SPEC.md §The tier binding](SPEC.md#the-tier-binding)). To bind each type's prompt-cache TTL and compaction window, set `DELEGATION_KIT_AGENT_CONTEXT[<type>] = <5m|1h>,<window>` for every type, chosen from drift-kit's `--cache-ttl`, and `DELEGATION_KIT_AGENT_VARIANT[<variant>] = <base>` for a role that binds apart from its type; the same `--write` generates both keys and each variant's file ([SPEC.md §The context binding](SPEC.md#the-context-binding)).

3. Wire the turn-end liveness hook: register the same binary as a hook's `command` under `SubagentStop` in your harness settings file (that event takes no matcher), with `--hook subagent-stop-liveness` as its `args`. It logs one line per subagent turn end saying whether any launch record named a live producer, and **refuses the turn end** — exit 2, its stderr the blocking reason — when that reading is a refusal verdict, or while the payload's live tasks show a running `shell` task of its own. The turn end of a subagent that works in a worktree of its own, or whose dispatch names one on a `turn-end-worktree:` line, is let go from runs in other work trees, under the conditions the section's *A firing is released* states. The hook emits no hook JSON on either path, except an operator-notice warning when a knob it reads cannot resolve and the turn end went unguarded ([SPEC.md §The turn-end liveness hook](SPEC.md#the-turn-end-liveness-hook); the roles are [gate-sdk/SPEC.md §The hook contract](../gate-sdk/SPEC.md#the-hook-contract)'s). No knob turns the refusal off and none overrides it per dispatch: `DELEGATION_KIT_STOP_WAIT` picks the waiting policy, one member of which suits a harness that resumes a session when its own background task completes, `DELEGATION_KIT_STOP_STALL_AGE`, in seconds, names a launch record older than it in the refusal and the log without changing any decision, and under that resuming member `DELEGATION_KIT_STOP_WAIT_WINDOW`, in seconds, refuses a turn end over the session's own running shell task once, naming the foreground wait to take with its timeout set to the window ([SPEC.md §Layout and configuration](SPEC.md#layout-and-configuration) owns all three). To trial it first, add `--observe` after the member in `args`: it then logs each refusal it would have issued to `GATE_SDK_HOOK_OBSERVE_LOG` and allows every turn end, until you remove the flag. Unwiring is the valve. Where your harness names no project directory and your sessions run outside any repository, set `GATE_SDK_TMP_DIR` and `DELEGATION_KIT_STOP_LOG` to absolute paths, or it declines with that notice. Where your producers run off the host, a CI run or a scheduler job, copy a reader out of `templates/liveness-reader.md` and name it in `DELEGATION_KIT_LIVENESS_CMD`. Unwired, it is inert; wiring it is a permission-surface change, so it is yours to make. <!-- harness-binding: a wiring instruction an adopter pastes -->

4. Retune: copy `templates/delegation-config.knobs` into your gates dir and override the budget thresholds, the gate-file globs, or the meta-layer prefixes. Defaults are this repo's single-operator layout.

5. Install the clauses: name each agent definition or agent file a dispatched agent loads in one `DELEGATION_KIT_CLAUSE_TARGETS[] = <path>` element of your delegation config, repo-root-relative or absolute, then run the gate binary `GATE_SDK_NATIVE_BIN` names with `--install-delegation`, from the tree's top level or through the `run-gates.sh` front end, since it reads the clauses off the kit roots `GATE_SDK_KIT_DIRS` or `GATE_SDK_ROOT` resolves from the working directory. It writes each clause of `templates/clauses.md` as its own marked block, and a re-run refreshes them. Name the clauses a target takes in one `DELEGATION_KIT_TARGET_CLAUSES[<path>] = <clause>,…` line; decline a single clause in one target by replacing its block's content with `<!-- delegation-kit-clause-trim: <reason> -->`, which every re-run keeps. `--clauses <name>[,<name>…]` narrows a run and `--remove` takes the blocks out again; run it before removing the kit, since `uninstall` leaves them ([SPEC.md §install-delegation](SPEC.md#install-delegation)).

6. Hold dispatched agents to a hand-off size: set `DELEGATION_KIT_CONTEXT_HANDOFF` to a token count in your delegation config, then register the same binary as a hook's `command` under `PreToolUse` with no matcher, with `--hook context-size-advisory` as its `args`. On a dispatched agent's tool call it advises, never blocks, once the agent's context passes the size and again at each band past it, a quarter of the size apart unless `DELEGATION_KIT_CONTEXT_HANDOFF_BANDS` says otherwise ([SPEC.md §The context-size check](SPEC.md#the-context-size-check)). With the knob empty it stays silent, and unwired it is inert. <!-- harness-binding: a wiring instruction an adopter pastes -->

7. Refuse a handback over running work: register the same binary as a hook's `command` under `PreToolUse` matcher `SubagentHandback`, with `--hook handback-guard` as its `args`. It reads the dispatched session's own transcript and refuses its handback while a background command, a monitor or an agent it launched has neither completed nor been stopped, naming each and its exits, await it or stop it ([SPEC.md §The handback guard](SPEC.md#the-handback-guard)). It reads no knob; where the transcript cannot be read it allows with an operator notice. Unwired, it is inert; wiring it is a permission-surface change, so it is yours to make. <!-- harness-binding: a wiring instruction an adopter pastes -->

## Use

Run these arms with the gate binary `GATE_SDK_NATIVE_BIN` names, where `init` places it. In PowerShell, spell each line `./scripts/checkwright-gates <arm>` at the repository root, with `.exe` on native Windows:

```sh
gates="${GATE_SDK_NATIVE_BIN:-./scripts/checkwright-gates}"
"$gates" --usage-verdict            # budget verdict: exit 0 OK/RESET-OK, 1 PAUSE, 2 STALE
"$gates" --usage-verdict <snapshot> # verdict for an explicit usage.txt (test injection)
"$gates" --model-verdict --expect judgment  # running-model verdict against the tier binding: exit 0 OK, 1 BELOW/UNBOUND, 2 UNKNOWN
"$gates" --foreign-run <adapter> <prompt-file>  # one audit on a configured foreign adapter, in a scratch clone: exit 0 OK, 1 REFUSED, 2 FAILED
"$gates" --foreign-run <adapter> <prompt-file> --commit <rev>  # the same audit at that commit of the repository, on this checkout's adapters and knobs; an adapter whose program, or whose interpreter's script, is a relative path is refused, and SPEC.md names the spellings no check reads
"$gates" --foreign-run <adapter> <prompt-file> --workspace <dir>  # one audit in a caller-built plain directory, read-only; sent.txt lists what it sent, and a configured outbound scan refuses a hit
"$gates" --foreign-run <adapter> --budget       # that adapter's budget verdict, spawning nothing: exit 0 OK/RESET-OK, 1 PAUSE, 2 STALE/OFF
"$gates" --foreign-run --preflight               # each configured program word that does not resolve, spawning nothing: exit 0 clean, 1 unresolved
"$gates" --foreign-resume <key> <prompt-file>  # the next turn of a session a resumable adapter opened: exit 0 OK, 1 REFUSED, 2 FAILED; --close ends it
"$gates" --emit usage-trend          # footprint trend over the sample log (needs DELEGATION_KIT_USAGE_HISTORY)
"$gates" --emit context-census --all --since 7d # per agent active in the window: peak context, per-class tokens, wall time, no-handoff past DELEGATION_KIT_CONTEXT_HANDOFF, and how many compacted short of it
"$gates" --wait-probe sweep          # wait-primitive probe: the harness-uninvolved reproducer (sleeps for its declared sweep)
"$gates" --wait-probe report         # classify the recorded trials and print the verdict (exit 1 when none are)
```

With `DELEGATION_KIT_USAGE_HISTORY` set, `usage-verdict` logs one sample per call; `--emit usage-trend` reads that log and reports per-window footprint evolution and weekly headroom (advisory — exit 0, 2 or 3, never a pause verdict).

`check-gate-tamper` runs from the pre-commit hook and the battery. A supervisor checks a range of commits it received with `checkwright-gates check-gate-tamper --range <base>..<head>`; `--fixture <dir>` is for testing.

`check-brief-authority` reads only the briefs named as its operands, so the battery's run skips it. A dispatcher runs `checkwright-gates check-brief-authority <brief>…` on a brief before handing it over, with `templates/brief-rules.list` copied into the gates dir and named in `DELEGATION_KIT_BRIEF_RULES`. A brief passed inline is read by rule D7 of `agent-dispatch-guard` once `DELEGATION_KIT_BRIEF_PAYLOAD` is `advise` or `deny`, with the same rule files ([delegation-kit/SPEC.md §The delegation model](SPEC.md#the-delegation-model)).

## Test

Run this arm the same way:

<!-- fence-runnable -->
```sh
gates="${GATE_SDK_NATIVE_BIN:-./scripts/checkwright-gates}"
"$gates" --run-gate-tests delegation-kit/gate-tests delegation-kit/checks  # every gate's fixture pair
```

The `usage-verdict` decision table and the `usage-trend` assertions are not shell runners: they live in the gate binary's crate test lane, where they read the same `usage-tests/` fixtures off disk and reach both subjects **in process** — no shell subject remains on either ([SPEC.md §Testing](SPEC.md#testing)).

## License

Licensed under Apache-2.0, with the text in `LICENSE` beside this file in an installed copy and at the repository root in the source tree.
