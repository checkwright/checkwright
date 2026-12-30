# guard-kit

Permission-friction reduction for coding-agent sessions. A before-tool-call guard ([gate-sdk/SPEC.md §The hook contract](../gate-sdk/SPEC.md#the-hook-contract)) decides at call time — **block** with a corrective message, **steer** to a better form, **rewrite** to the allowlisted spelling, **auto-allow** the provably safe, or log the fall-through — a scanner ranks what the allowlist failed to cover, a curation tool finds the redundant local overrides, and a close-stage triage step makes the whole loop a habit.

Why: a command no allowlist entry matches is decided **out of band** — by interrupting a human, or by a model asked to judge the call — and that decision is invisible to the agent either way, so it cannot notice, count, or fix the friction it causes. The cost is paid per call, out of the operator's attention or out of latency and tokens, and compounds as the command surface grows. The kit closes the loop by making the fall-through set — exactly the commands nothing granted — the one thing that *is* recorded. See [SPEC.md](SPEC.md) for the framework, the generic ruleset, what the steering buys, and the triage criterion.

This file ships in the installer payload; what that payload withholds, and where this page's `SPEC.md` links then resolve, is [gate-sdk/SPEC.md §Consumer payload](../gate-sdk/SPEC.md#consumer-payload).

Most of what guard-kit ships is not a gate: its surfaces are hook members of the gate binary and templates. It registers exactly one, which holds the door binding its own steer messages and its settings templates depend on — and, over the surfaces `GUARD_KIT_DOOR_ROOTS` names, holds a door on your own pages to a declared audience.

## Install

Procedure: steps

Vendor the kit beside [gate-sdk](../gate-sdk/) or elsewhere [with the kit set declared](../gate-sdk/README.md#quick-start), then:

1. Copy the config template into your gates dir (default `scripts/`):

   ```bash
   cp guard-kit/templates/guard-config.knobs scripts/guard-config.knobs
   ```

   Register the gate it ships in your `gates.list`:

   <!-- gate-roster:begin -->
   ```
   check-door-binding
   ```
   <!-- gate-roster:end -->

   It resolves through gate-sdk's registry path (your gates dir first, then each kit's `checks/`), and the pre-commit hook runs it when its `# graph:` manifest triggers, read at commit.

   No guard script is copied: the shell guard, the optional wakeup-guard and escalation-guard are binary arms, wired by pointing a hook's `command` field at the gate binary `GATE_SDK_NATIVE_BIN` names, under `<project-dir>`, with `--hook shell-guard` as its `args` (or `--hook wakeup-guard`, `--hook escalation-guard`). `<project-dir>` is your harness's project-directory variable, which `templates/settings-hooks.json` spells for Claude Code; the template carries the binary as a placeholder you replace at the merge, as its note says ([guard-kit/SPEC.md §The shell guard](SPEC.md#the-shell-guard)). Where the binary is absent the harness cannot start the hook, lets the call through, and the guard steers nothing.

   Your project's own block/steer/allow rules are a command you write, named by `GUARD_KIT_CONSUMER_RULES_CMD` in `guard-config.knobs`: the shell guard runs it before the generic ruleset, on the harness's own hook protocol, and `--guard-json` on the gate binary is its toolkit ([guard-kit/SPEC.md §Consumer rules](SPEC.md#consumer-rules)). A rule that should remind without deciding prints `--guard-json note <msg>`, and the generic rules still run. The shipped rules let `git commit --no-verify` through, so an agent can skip the commit checks until a rule of yours blocks it.

   To meet a search of past runs' evidence with the documentation section owning the procedure, name the evidence directories in `GUARD_KIT_PRIOR_ART_ROOTS` and map each procedure verb to its `<file>§<heading>` in `GUARD_KIT_PRIOR_ART_MAP`; the shell guard then carries that section's declared command as a note ([guard-kit/SPEC.md §The prior-art advisory](SPEC.md#the-prior-art-advisory)).

   Rules on the read, search, edit and monitor tools are a second command, named by `GUARD_KIT_TOOL_RULES_CMD`: the `tool-guard` member runs it with no generic ruleset behind it ([guard-kit/SPEC.md §The tool guard](SPEC.md#the-tool-guard)). The template does not wire it; add this entry to your settings file's `PreToolUse` list, replacing the placeholder as the template's note says, and narrow the matcher to the tools your rules read: `{ "matcher": "Read|Grep|Glob|Edit|Write|Monitor", "hooks": [ { "type": "command", "command": "${CLAUDE_PROJECT_DIR}/@GATE_SDK_NATIVE_BIN@", "args": ["--hook", "tool-guard"] } ] }` <!-- harness-binding: a wiring instruction an adopter pastes -->

2. Wire the hooks — merge `templates/settings-hooks.json` into your harness settings file, `GUARD_KIT_SETTINGS` (the `shell-guard` on `PreToolUse(Bash|PowerShell|Monitor)`; the optional `wakeup-guard` on `ScheduleWakeup|CronCreate`; the optional `untrusted-read-guard` on `Read|Grep|Glob`, which refuses a read of an untrusted download ([guard-kit/SPEC.md §Untrusted downloads](SPEC.md#untrusted-downloads)); the optional `write-confinement-guard` on `Edit|Write|NotebookEdit|MultiEdit`, which refuses a file-tool write into the main checkout from a linked worktree or a child whose dispatch declares `confinement-root:`, and under `GUARD_KIT_CONFINEMENT_REACH = own-root` such a child's every write outside that root and your scratch dirs ([guard-kit/SPEC.md §The declared confinement root](SPEC.md#the-declared-confinement-root)); and an optional fifth block showing the path-shaped shape a consumer kit's own guard registers under — lifecycle-kit's `workflow-state-guard` is the shipped instance). <!-- harness-binding: a wiring instruction an adopter pastes -->

   Then review `templates/settings-allow.json` against [guard-kit/SPEC.md §The recommended allowlist](SPEC.md#the-recommended-allowlist), and union the entries you accept into that file's `permissions.allow`. <!-- harness-binding: a wiring instruction an adopter pastes -->

3. Gitignore the scratch logs (`.workflow/prompt-friction.log`, `.workflow/wakeup-attempts.log`, `.workflow/prior-art-hits.log`, `.workflow/unread-calls.log`) and their drain companions (`.workflow/*.drain`, `.workflow/*.drain.part`) — each log is per-iteration, drained at close.

4. Splice `templates/close-triage.md` into your close-stage skill (it fills lifecycle-kit's `housekeeping` slot, close step 4).

Configuration is a knob file — override any knob in `guard-config.knobs`, one `NAME = value`, `NAME[] = element` or `NAME[key] = value` line each ([gate-sdk/SPEC.md §The knob file](../gate-sdk/SPEC.md#the-knob-file)). `--emit knob-roster` on the gate binary `GATE_SDK_NATIVE_BIN` names prints every default, and [guard-kit/SPEC.md §Layout and configuration](SPEC.md#layout-and-configuration) owns each. Defaults are this repo's layout; a knob whose contents are your project's vocabulary defaults to empty. Drop a tool from `GUARD_KIT_SEARCH_TOOLS` when your harness build does not carry it, so the `find` and `git grep` steers never name a tool that is not there. A member you add to `GUARD_KIT_RO_BINS` also takes a `GUARD_KIT_RO_FORMS` declaration of its write and execute forms ([guard-kit/SPEC.md §The generic ruleset](SPEC.md#the-generic-ruleset), rule `ro_pipeline`), or the read-only pipeline grant withholds it.

### Turning off one rule

The rule that refuses `cd src && ls` is `cd_compound`. To allow it and keep every other rule, add this to `scripts/guard-config.knobs`:

```text
GUARD_KIT_OFF_RULES[] = cd_compound
```

It applies at once, and your agent's own permission settings then decide on the command. Add a line for each further rule, such as `cat_file`, `sed_file`, `find_glob`, `git_grep` or `expansion` (`$VAR`). To keep a rule for dispatched agents alone, list it under `GUARD_KIT_CHILD_ONLY_RULES[]` instead.

Rules that protect work, such as `git_stash`, cannot be turned off. Naming one, or mistyping a name, blocks every command until you fix it.

## Use

Run these arms with the gate binary `GATE_SDK_NATIVE_BIN` names, where `init` places it. In PowerShell, spell each line `./scripts/checkwright-gates <arm>` at the repository root, with `.exe` on native Windows:

```sh
gates="${GATE_SDK_NATIVE_BIN:-./scripts/checkwright-gates}"
"$gates" --emit scan-prompts          # rank what nothing granted, filtered by the allowlist
"$gates" --emit scan-prompts --count  # <patterns>/<occurrences> token (drift KPI)
"$gates" --emit guard-primer          # the most-hit refused forms with their allowed forms, a brief command
"$gates" --emit compare-settings-allow  # local-overlay entries a committed glob already grants, those a probe proves too broad and those naming a script that does not exist; then dead, over-granting, shadowed and misplaced entries of your user-level settings file
"$gates" --rewrite [--regex] [--expect <n>] [--] <find> <replace> <file>…  # replace text in tracked files, printing every changed span
```

`--emit scan-prompts` takes an optional log path, which overrides `GUARD_KIT_LOG` and composes with `--count` in either order; `--` ends option processing, so a log path spelled with a leading dash is still reachable. An unrecognized `-`-prefixed argument, `--help` included, is a refusal that prints the arm's usage at exit 2.

## Test

Run this arm the same way:

```sh
gates="${GATE_SDK_NATIVE_BIN:-./scripts/checkwright-gates}"
"$gates" --run-guard-tests    # decision-table over the generic ruleset, its bash and PowerShell rows' re-spellings, each bash row under an added write and each refused row beside a harmless statement, then your own rules' table
"$gates" --guard-verdict [--sandbox] [--child [--confinement-root <path>]] -- '<command>'    # the decision the shell guard returns for one command, asked as a dispatched child and under a root it declares
```

`--guard-verdict --sandbox --bin <binary>` asks another build, such as a release's binary from its per-target archive, the same question in the decision table's sandbox ([guard-kit/SPEC.md §guard-verdict](SPEC.md#guard-verdict)).

To test your own rules, name a table in `cases.tsv`'s grammar with `GUARD_KIT_CONSUMER_CASES`, a firing and a non-firing row per rule; the arm runs its rows against your rule command. Name a limits table with `GUARD_KIT_CONSUMER_VARIANT_LIMITS` to have those rows' re-spellings derived and held to it ([guard-kit/SPEC.md §Testing](SPEC.md#testing)).

## License

Licensed under Apache-2.0, with the text in `LICENSE` beside this file in an installed copy and at the repository root in the source tree.
