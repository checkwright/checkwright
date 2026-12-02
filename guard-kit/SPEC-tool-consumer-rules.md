# SPEC amendment: tool-consumer-rules

Pairs `guard-consumer-rules-non-shell`. A consumer's rule command runs ahead of the shell guard alone, so a project has no rule stage for a call to the read, search, edit or monitor tools. An adopter keeps its own context, edit, grep-advise and spawn guard arms beside the kit for that reason. This amendment adds a hook member, `tool-guard`, that runs a second consumer command, `GUARD_KIT_TOOL_RULES_CMD`, on any tool the consumer's matcher routes to it. It uses the shell guard's consumer protocol, and a table lane drives its rows.

**What the tree does today**, each bullet with the probe that settled it:

- `GUARD_KIT_CONSUMER_RULES_CMD` has two readers, the shell guard (`native/src/hook/shell_guard.rs`) and the consumer lane of `--run-guard-tests` (`native/src/emit/run_guard_tests.rs`). `git grep -n CONSUMER_RULES -- native/src`.
- `guard-kit/templates/settings-hooks.json` wires `shell-guard` on the shell tools, `wakeup-guard`, and lifecycle-kit's `workflow-state-guard` on `Write|Edit`. No guard-kit member runs on the read, search or monitor tools.
- The consumer protocol is the harness's hook protocol. Exit 2 blocks with stderr relayed, exit 0 with a JSON object on stdout is the consumer's decision, an empty stdout is no decision, and any other outcome is a fault that never stops the generic ruleset (guard-kit/SPEC.md §Consumer rules).
- `--guard-json field` already reads any payload path, the tool input's `file_path` or `pattern` and the top-level `agent_id` included. `view` and `words` print nothing for a tool no reader serves.
- The consumer lane feeds each row as a `Bash` payload (guard-kit/SPEC.md §Testing), so no row can name another tool or a child id.
- Each `HOOKS` row in `native/src/hook/mod.rs` carries its member's matcher, spelled from binding tool constants, and unit tests hold every before-tool-call row to a non-empty one and the wiring template to it (gate-sdk/SPEC.md §The harness-integration arm). The binding names no read, search or monitor tool, and lists `Grep` and `Glob` as unread.
- The harness fires every hook a matcher carries and blocks on any exit 2 (delegation-kit/SPEC.md §Layout and configuration, on `agent-dispatch-guard` beside the budget guard).

## What changes

### (1) The member and its command {design-bearing} {user-facing: the entry's deliverable, a consumer rule stage on the non-shell tool hooks with its knob, its decision classes and its payload fields; settled as a separate member and a sibling knob, off until wired and set, wired by the consumer from the README and never by the template or the plugin, and declining rather than blocking on a refused knob read}

**Not yet applied** — guard-kit/SPEC.md §Consumer rules gains a subsection after its honest limits:

> ### The tool guard
>
> **A consumer rule on any other tool is a second command, run by its own member.** `tool-guard` is a before-tool-call member that runs the argv `GUARD_KIT_TOOL_RULES_CMD` names on every call its registration routes to it, under the protocol above. Its matcher is the read, search, glob, edit, write and monitor tools, the set guard-kit/README.md prints. `init --user` registers tree-free members only and refuses this one. A consumer registering it on fewer or more tools edits its own entry's matcher, and the member reads whatever reaches it. The member is compiled and rule-free: it runs no generic ruleset, so the consumer's command is the whole decision. It runs inside a repository, as the shell guard does, since its command is the project's.
>
> - **Exit 2** blocks, the child's stderr relayed verbatim.
> - **Exit 0 with a JSON object on stdout** is relayed verbatim: an allow, an advise, a deny or an input rewrite, in whatever envelope the harness reads for that tool. `--guard-json advise` and `allow` print the first two.
> - **Exit 0 with empty stdout** is no decision. The member prints nothing and exits 0, and the harness's own permission system decides.
> - **A fault** is an advise naming the command and the fault, the shell guard's form for a call its ruleset leaves undecided. It never blocks, since a fault costs the consumer's rule for one call and nothing else.
> - **An empty knob** runs nothing, and the member exits 0 with no output. **A refused knob read** declines: the member exits 0 with an advise naming the knob file and the refusal, and never blocks. Its matcher includes Edit and Write, so a block would stop the edit that repairs the config. The shell guard can block on its refusal because the repair tool is a call it never sees (§The shell guard).
>
> **The payload reaches the command as received.** A rule reads the tool's name, its input and the child id with `--guard-json field` (`.tool_name`, `.tool_input.file_path`, `.tool_input.pattern`, `.agent_id`). The child id is present only inside a dispatched session. A rule keyed to the task a child works on reads the consumer's own tracker through its own verb, which the kit does not ship.
>
> - **Why a second member, not the shell guard on a wider matcher.** The shell guard's ruleset reads a command, and a tool carrying none would run the whole member for a stage the ruleset never reaches. Its consumer command is also written for shell payloads. A consumer wanting one command for both names the same argv in both knobs, and the command reads `tool_name`.
> - **Why no generic ruleset behind it.** The kit's rules on the other tools are members of their own, such as the dispatch guard and the workflow-state guard, each owning one subject. A ruleset here would be a third place a rule about a tool could live.
> - **Honest limit, beside another hook.** On a tool another member also guards, the two are siblings under the harness's matcher, as the dispatch and budget guards are. A consumer block there holds, and a consumer allow cannot overrule the sibling's block. The placement contract above, a consumer rule refining the generic one, holds in the shell guard alone.

guard-kit/SPEC.md §Layout and configuration gains a knob bullet after `GUARD_KIT_CONSUMER_RULES_CMD`:

> - `GUARD_KIT_TOOL_RULES_CMD` — the consumer's rule command for the tool guard (§The tool guard), a command knob like `GUARD_KIT_CONSUMER_RULES_CMD`; default empty, which runs nothing.

**The wiring is documented in guard-kit/README.md and is no block of `templates/settings-hooks.json`.** The README's consumer-rules step prints the `--hook tool-guard` entry with its matcher, for a consumer to register in its own settings. The template and the plugin's hooks stay as they are, because the plugin's parity with the template (plugin/SPEC.md §The guards) would otherwise impose a six-tool hook on every repository that enables the plugin. `templates/guard-config.knobs` gains the knob's commented example beside the shell command's.

This repo wires no tool guard and leaves the knob empty. Its non-shell rules are the kit's own members.

### (2) The table lane {design-bearing} {user-facing: the entry's guard-tests rows per class, as a consumer table beside the shell one, its rows carrying a child-id column, where `-` is an absent id, and a JSON-object input cell taking the line's remainder}

**Not yet applied** — guard-kit/SPEC.md §Testing's consumer lane gains:

> **The tool lane** runs where `GUARD_KIT_TOOL_CASES` names a table, after the consumer lane. Its grammar is `<decision> <TAB> <tool> <TAB> <child id> <TAB> <tool input>`, the last a JSON object taking the line's remainder, `-` an absent child id. Each row is fed to the argv `GUARD_KIT_TOOL_RULES_CMD` names as a before-tool-call payload carrying `tool_name`, `tool_input` and, where given, `agent_id`. The working directory, environment, substitutions in the input cell, classification ladder and mismatch form are the consumer lane's. A table set with no rule command is exit 2, as is one naming no regular file. A row whose input is no JSON object is exit 3. No re-spelling is derived, since the input is not a shell word.

The knob joins §Layout and configuration after `GUARD_KIT_CONSUMER_CASES`, a repository-relative path, empty by default. The arm's declared roster gains both tool knobs.

### (3) The code {mechanical}

**Not yet applied** — `native/src/hook/tool_guard.rs` is the member, sharing the shell guard's consumer-stage spawn and its outcome reading, factored out of `shell_guard.rs` into one function both members call. Its `HOOKS` row names guard-kit its owner, the tool knob its knob slice, the before-tool-call event, and `tree_free` false with a row comment saying its command is the project's. Its matcher is spelled from binding constants, `native/src/hook/binding.rs` gaining `TOOL_READ`, `TOOL_GREP`, `TOOL_GLOB` and `TOOL_MONITOR`, and `Grep` and `Glob` leaving `UNREAD`. gate-sdk/SPEC.md §The harness-integration arm's `tree_free` paragraph names four tree-bound members, the new one with its reason, and §The hook contract's Claude Code `Tools:` bullet names the four tools, its abstract list *The tools a matcher names* gaining the read and monitor classes. `native/src/knobs/guard_kit.rs` gains `Row::indexed("GUARD_KIT_TOOL_RULES_CMD", &[])` and the cases row. `native/src/guard/host.rs` gains a `tool_cmd()` reader beside `consumer_cmd()`, and the knob stays out of `host::KNOBS`, the shell guard's own slice. `run_guard_tests.rs` gains the tool lane.

### (4) The cases {mechanical}

**Not yet applied** — `gate-tests/consumer-rules.test.sh` drives the member with a scratch rule command per class: a block on a `Read` of a named path, an advise on a `Grep` pattern, an allow, a silent pass, a fault by a non-zero exit, a fault by stdout that is not a JSON object, an empty knob and a malformed knob, which advises and exits 0. Each asserts the member's exit and output class. A rule keyed to `agent_id` blocks a row carrying the child id and passes one without it. The tool lane gains a green table of one row per class and a red table with one mismatched row, asserting exit 1 and the row's label.

## Producers and consumers

- **`GUARD_KIT_TOOL_RULES_CMD`.** Producer: the consumer's knob file (delta 1). Consumers: `tool-guard` and the tool lane (deltas 1 and 2).
- **`GUARD_KIT_TOOL_CASES`.** Producer: the consumer (delta 2). Consumer: `--run-guard-tests`.
- **The member's verdicts.** Producer: `tool-guard` (delta 1). Consumer: the harness, which combines them with any sibling hook's.
- **Point 2, roster-holding readers.** The knob table and the SPEC's knob roster, read by `check-knob-citation` and `check-knob-default-coupling`. The `HOOKS` member table and its readers (gate-sdk/SPEC.md §The harness-integration arm): the arm's dispatch and unknown-member refusal, `EVERY_HOOK_KNOB`, `check-settings-paths`, the enforcement map, `init --user`'s registration, and the unit tests holding the tree-bound roster, each before-tool-call row's matcher and the wiring template's matchers. The binding table's held set. The arm's declared roster. Roster probe: `git grep -n -e GUARD_KIT_CONSUMER_RULES_CMD -e '"wakeup-guard"' -- guard-kit native/src gate-sdk/SPEC.md`.
- **Point 5, narrowing.** None. With the knob empty or the member unwired, every call reads as today.

## Existing sections updated

Roster probe: as point 2, over the tracked tree.

- `guard-kit/SPEC.md` §Consumer rules — the new subsection (delta 1).
- `guard-kit/SPEC.md` §Layout and configuration — the two knob bullets and the layout block's test lines (deltas 1 and 2).
- `guard-kit/SPEC.md` §Testing — the tool lane and the declared roster (delta 2).
- `guard-kit/README.md` — the consumer-rules step gains the tool command and the member's wiring entry (delta 1).
- `guard-kit/templates/guard-config.knobs` — the example (delta 1).
- `guard-kit/SPEC.md` §The fail-open postures, the sentence naming the refused knob read and the control-byte refusal as the shell guard's two blocks — gains that the tool guard declines on its refused read instead (delta 1).
- `native/src/hook/tool_guard.rs`, `native/src/hook/shell_guard.rs`, `native/src/hook/mod.rs` and `native/src/hook/binding.rs` — the member, the shared stage, the row and its tests, and the tool constants (delta 3).
- `gate-sdk/SPEC.md` §The harness-integration arm and §The hook contract — the tree-bound roster, the `Tools:` bullet and the abstract list of the tools a matcher names (delta 3).
- `native/src/knobs/guard_kit.rs`, `native/src/guard/host.rs` and `native/src/emit/run_guard_tests.rs` — the rows, the knob list and the lane (delta 3).
- `guard-kit/gate-tests/consumer-rules.test.sh` — the cases (delta 4).
- `.workflow/release-declarations.md` — a knobs bullet for each knob and a behaviour-change bullet for the member (deltas 1 and 2).
- `docs/guard-kit/SPEC.md` and `docs/gate-sdk/SPEC.md` — the generated mirrors (all deltas).

## Retired spellings

- None — the member and both knobs are additions, and the shell guard's consumer stage keeps its text.

## Definition of Done

- [ ] **Causal completeness** — every point of canon-kit/SPEC.md §The causal-completeness check holds for each new state, event, interface and obligation.
- [ ] **Instruction surfaces: instruction only** — the fault advise names the command and the fault, never the grounds.
- [ ] **Merged with no information lost** — §Consumer rules gains a subsection without restating the protocol it points at.
- [ ] **Amendment deleted** — this file removed on merge (`ls guard-kit/SPEC-*.md`).
- [ ] **Removals propagated** — `## Retired spellings` holds.
- [ ] **Entry moved** — `guard-consumer-rules-non-shell` moves to Done before the drain stage.
- [ ] **Gaps filed** — cross-component gaps discovered during the work filed as debt tasks (a build-time causal gap is resolved that session, not deferred).
