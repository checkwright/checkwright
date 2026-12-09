# SPEC amendment: shell-guard-monitor-tool

Pairs `shell-guard-monitor-tool`. guard-kit's shell guard serves the Bash and PowerShell tools. The harness's Monitor tool runs a shell command too, a script whose stdout lines stream back as events, and no generic rule ever reads it: `tool-guard`'s matcher names Monitor, but that member runs only the consumer's own command. This amendment registers the shell guard on Monitor's `command` field, read by the bash reader through the same rule set, behind a selector whose values are `off`, `foreground` and `background`.

**Direction (the entry's deliverable, scope, not a ruling):** shell-guard registered on Monitor's command field with the same rule set and its decision-table rows, or a stated reason in guard-kit/SPEC.md it cannot be. It can be: the payload carries the command where the readers read it.

**What the tree does today**, each bullet with the probe that settles it:

- The member's row registers on the Bash and PowerShell tools, and `reader_for` maps those two tool names alone; any other tool exits 0 with the advisory naming the tool guard. Probe: `git grep -n "TOOL_BASH, binding::TOOL_POWERSHELL\|fn reader_for" -- native/src/hook/mod.rs native/src/guard/mod.rs`.
- The command the rules read is `tool_input.command`, and Monitor's input carries its script there, beside `description` and `timeout_ms`, or a `ws` object in its place, which opens a socket and runs no shell. The harness's own tool description states the script "runs in the same shell environment as Bash". Probe: `git grep -n "fn command_of" -A 4 -- native/src/guard/mod.rs`; the Monitor field names are read off the harness's tool schema, out of reach of a tree probe.
- The background flag is read off the payload's `run_in_background`, and rule `background_no_record` blocks a backgrounded call that writes no liveness record. A `while true` poll, the harness's own documented Monitor shape, is blocked under it, and a read-only `tail -f … | grep` pipeline is allowed. Run: `--guard-verdict --background -- 'while true; do gh api repos/o/r/issues/1/comments --jq .[].body; sleep 30; done'` printed `block` (`background_no_record`), and the same with `'tail -f .tmp/x.log | grep --line-buffered ERROR'` printed `allow`. Probe: those two commands.
- A rewrite verdict renders `updatedInput` holding `command` alone. Probe: `git grep -n "UPDATED_INPUT, COMMAND" -- native/src/hook/binding.rs`.
- The shipped wiring, the plugin's and the install smoke's assertion all spell the matcher `Bash|PowerShell`. Probe: `git grep -n "Bash|PowerShell" -- guard-kit plugin native/src`.

## What changes

### (1) The selector {mechanical} {user-facing: the entry's deliverable, a `GUARD_KIT_MONITOR` selector, default `foreground`}

**Not yet applied.** guard-kit/SPEC.md §Layout and configuration gains, after the `GUARD_KIT_UNREAD_POSTURE` bullet:

> - `GUARD_KIT_MONITOR` — how the shell guard reads a Monitor call (§The shell guard), `off`, `foreground` or `background`; default `foreground`, and an empty value takes the default. The kit's validator refuses any other value. A selector on `GUARD_KIT_WORKTREE_READS`' ground: whether the event-stream tool meets the shell rules, and whether its long-lived child owes a liveness record, is a calibration.

The row is a scalar at `foreground` with `empty_takes_default` in `native/src/knobs/guard_kit.rs`, validated as `GUARD_KIT_EXEC_OVERWRITE` is, and joins the member's knob slice. `templates/guard-config.knobs` gains it, commented at its default.

### (2) Monitor read by the shell guard {design-bearing} {user-facing: the entry's deliverable, a Monitor command meets the shell rules}

**Not yet applied.** guard-kit/SPEC.md §The shell guard, **The call**, step 3 becomes:

> 3. The payload's tool name selects a **shell reader**: the bash shell tool and the Monitor tool select the bash reader, and the PowerShell one the PowerShell reader. A Monitor call under `GUARD_KIT_MONITOR=off` exits 0 with nothing written, before the consumer stage, so `off` is the guard as it stood before it read Monitor. A Monitor call carrying no command string, its `ws` form, exits 0 with nothing written: it runs no shell. Any other tool name exits 0 with an advisory naming the tool. The advisory says the shell guard serves the bash, PowerShell and Monitor tools, and that a matcher reaching another tool is wired to the tool guard (§The tool guard). A shell tool's payload whose tool input carries no command string exits 0 with an advisory naming the missing field. Neither is logged. A consumer-stage fault rides either advisory. The command the rules read is the tool input's command with its trailing newlines stripped.

Step 2's "whatever the tool" gains "bar a Monitor call under `off`", and the steps after 3 gain one paragraph, *A Monitor call*:

> **A Monitor call** meets every rule whose shells clause names `bash`, as the same command through the bash tool does, with two differences:
>
> - **Its background flag is the selector's.** Under `foreground`, the default, the rules read it as a foreground call, so a Monitor command and the same command through the bash tool take one verdict. Under `background` they read it as the harness form of a backgrounded call, so rule `background_no_record` and the rules keyed to a backgrounded call reach it: its child outlives the call, as a backgrounded one does. `background` blocks the unrecorded `while true` poll the harness documents as the tool's own shape, so it is a consumer's selection, never the default.
> - **It is never logged as a fall-through.** The friction log's lines are the bash and PowerShell tools' calls, which §scan-prompts turns into allowlist candidates spelled for those tools, and a Monitor call's grant is the harness's own form, never measured here.
>
> A rewrite on a Monitor call carries the payload's whole tool input with its command replaced, so `description` and `timeout_ms` reach the harness whether it merges a rewrite into the input or replaces the input with it.

`templates/settings-hooks.json`' shell-guard group's matcher becomes `Bash|PowerShell|Monitor`, and its `//` note says the shell guard reads the Monitor tool's command too, `GUARD_KIT_MONITOR` its selector. The §The shell guard opening sentence naming the `Bash|PowerShell` matcher group names `Bash|PowerShell|Monitor`. `tool-guard`'s matcher keeps Monitor: the two members are siblings there, under §The tool guard's existing honest limit.

**Honest limit.** The bash reader reads a Monitor command on every host, on the harness's statement that the script runs in the bash tool's shell environment. A host where the harness runs Monitor under PowerShell would have it read by the wrong reader; no Windows harness runs here to measure it.

In the crate: the row's tool list gains `binding::TOOL_MONITOR`; `reader_for` maps Monitor to the bash reader; the member reads the selector before the consumer stage on a Monitor payload, skips the missing-command advisory for Monitor, passes the selector's background reading to `Host::load`, skips `log_fallthrough` for Monitor, and renders a Monitor rewrite through an envelope carrying the whole input. `unserved`'s advisory names the three tools.

### (3) The wiring and its checks {mechanical}

**Not yet applied.** Every surface spelling the shell guard's matcher moves with it:

- `guard-kit/templates/settings-hooks.json` and `plugin/hooks/hooks.json` — `Bash|PowerShell|Monitor`; `native/src/gates/plugin_parity.rs`' expected group follows.
- `guard-kit/smoke/install.sh` — the merged wiring's matcher assertion and its message.
- `guard-kit/README.md` step 2 — `PreToolUse(Bash|PowerShell|Monitor)`.
- guard-kit/SPEC.md §Testing's smoke bullet naming the `Bash|PowerShell` matcher group.
- This repo's own `.claude/settings.json` registers the shell guard on `Bash` alone. That file is a permission-settings surface, so the build prepares its matcher diff and the operator applies it (guard-kit/SPEC.md §compare-settings-allow); the kit's own checks hold the template, never this repo's copy.

### (4) The cases {mechanical}

**Not yet applied.** The decision table gains a sixth table, `guard-tests/monitor-cases.tsv`, columns `<expected-decision> <TAB> <selector> <TAB> <command>`, each row fed by `--emit run-guard-tests` as a Monitor payload under that selector: a `cd` compound blocked by `cd_compound` as through the bash tool; a read-only `tail -f` pipeline allowed; the `while true` poll passing under `foreground` and blocked by `background_no_record` under `background`; and a blocked command under `off`, silent. The `ws` payload, which carries no command a row could hold, is a unit test of the member. §Layout and configuration's file list names the file, and §Testing's payload bullet, whose `tool_name` reads `Bash` on every row but the fourth and fifth tables', gains the sixth's `Monitor`. `--guard-verdict` gains `--monitor`, sending the command as a Monitor payload, so the table's rows and a session's own probe reach the same path; guard-kit/SPEC.md §guard-verdict names the flag. The member's unit tests hold the selector's three values and its refusal of another, the whole-input rewrite envelope, and `unserved`'s three tool names. `native/src/hook/mod.rs`' matcher test reads `Bash|PowerShell|Monitor`.

## Producers and consumers

- **`GUARD_KIT_MONITOR`.** Producer: the consumer's knob file, or the row's default `foreground`. Consumers: the shell guard's member; the knob table's validator; `--emit knob-roster` and `--emit hook-knobs`, through the member's knob slice.
- **A Monitor payload.** Producer: the harness, through the matcher group the consumer merged. Consumer: the shell guard, then the consumer stage and the rules as for a bash call.
- **Point 2, roster-holding readers.** The member row's tool list, the template, the plugin wiring, the parity gate's expected group, the install smoke, the README step and the SPEC's matcher sentences. Probe: `git grep -n "Bash|PowerShell\|TOOL_BASH, binding::TOOL_POWERSHELL" -- . ':!docs/posts' ':!CHANGELOG.md'`.
- **Point 5, narrowing.** A Monitor command that ran unread now meets the rules: a widening of the guard's reach, every verdict it moves one the same command takes through the bash tool under the default. `off` keeps a re-merged wiring's verdicts as they stood.

## Existing sections updated

Roster probe: `git grep -l "Bash|PowerShell\|serves the bash and PowerShell" -- . ':!docs/posts' ':!CHANGELOG.md'`.

- `guard-kit/SPEC.md` §The shell guard — the matcher sentence, steps 2 and 3, *A Monitor call* and its honest limit (delta 2).
- `guard-kit/SPEC.md` §Layout and configuration — the selector bullet (delta 1).
- `guard-kit/SPEC.md` §guard-verdict — the `--monitor` flag (delta 4).
- `guard-kit/SPEC.md` §Layout and configuration — the `guard-tests/` file list gains `monitor-cases.tsv` (delta 4).
- `guard-kit/SPEC.md` §Testing — the smoke's matcher bullet, the payload bullet and the Monitor rows (deltas 3 and 4).
- `guard-kit/SPEC.md` §The shell guard's PowerShell paragraph, "The shipped `Bash|PowerShell` matcher hands its calls to the member" — the matcher spelling (delta 3).
- `guard-kit/README.md` — step 2's matcher (delta 3).
- `guard-kit/templates/settings-hooks.json` — the matcher and its note (delta 2).
- `guard-kit/templates/guard-config.knobs` — the selector, commented at its default (delta 1).
- `guard-kit/smoke/install.sh` — the matcher assertion (delta 3).
- `plugin/hooks/hooks.json` — the matcher (delta 3).
- `native/src/gates/plugin_parity.rs` — the expected group (delta 3).
- `native/src/knobs/guard_kit.rs` — the row, its validation and its tests (delta 1).
- `native/src/hook/mod.rs` — the row's tools and knob slice and the matcher test (deltas 1, 2 and 4).
- `native/src/hook/shell_guard.rs` — the selector read, the `ws` and `off` exits, the background reading, the unlogged fall-through and `unserved` (delta 2).
- `native/src/guard/mod.rs` — `reader_for`'s Monitor arm and the whole-input rewrite envelope (delta 2).
- `guard-kit/guard-tests/monitor-cases.tsv` — the Monitor rows, new (delta 4).
- `native/src/emit/run_guard_tests.rs` — the fifth table's read and its payload (delta 4).
- `native/src/emit/guard_verdict.rs` — the `--monitor` flag (delta 4).
- `.workflow/release-declarations.md`, Knob changes: `GUARD_KIT_MONITOR` — new, default `foreground`. Problem: a Monitor command met no shell rule. Probe: `--guard-verdict --monitor -- 'cd x && ls'` blocks (delta 1).
- `docs/guard-kit/SPEC.md`, `docs/guard-kit/README.md` — the generated mirrors (all deltas).
- `docs/llms-full.txt` — the generated projection, regenerated with `--emit llms --write` (deltas 2 and 3).

## Retired spellings

<!-- retired-spelling-exempt: dated release posts record the matcher each release shipped, history the build leaves standing -->
- `Bash|PowerShell` — the shell guard's matcher, which gains Monitor (deltas 2 and 3).
- `serves the bash and PowerShell tools` — step 3's advisory sentence (delta 2).

## Definition of Done

- [ ] **Causal completeness** — every point of canon-kit/SPEC.md §The causal-completeness check holds for each new state, event, interface and obligation.
- [ ] **Instruction surfaces: instruction only** — the template note states what the group reads and names the selector, nothing else.
- [ ] **Merged with no information lost** — the Monitor reading is stated once, in §The shell guard, and the selector bullet points at it.
- [ ] **Operator wiring prepared** — this repo's `.claude/settings.json` matcher diff handed to the operator, never applied by the session.
- [ ] **Amendment deleted** — this file removed on merge (`ls guard-kit/SPEC-*.md`).
- [ ] **Removals propagated** — `## Retired spellings` holds, and `check-amendment-retired-spelling` runs green.
- [ ] **Entry moved** — `shell-guard-monitor-tool` moves to Done before the drain stage.
- [ ] **Gaps filed** — cross-component gaps discovered during the work filed as debt tasks (a build-time causal gap is resolved that session, not deferred).
