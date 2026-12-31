# SPEC amendment: foreign-repository-hook-knobs

In a repository that is not the session's project, `workflow-state-guard` tells the agent to run the binary that repository's knob file names. `agent-dispatch-guard` and `context-size-advisory` take that repository's thresholds and switches. After this change every member takes the project's configuration.

**The seam.** The behavior is kit mechanism. It adds no knob.

## What changes

### (1) Every hook member keeps the project's configuration in another repository

**Not yet applied.** `hook::run` calls `enter_project` for every member, and `follows_project` is deleted with the unit test that lists its members. The own-project test stays `walk::other_project`, the one the shell guard uses. {mechanical} {user-facing: the queue entry's Deliverable, each hook takes the project's configuration}

This lands after the sibling unit `guard-off-outside-repository`, whose delta 3 resolves `DELEGATION_KIT_AGENT_DIR`, `DELEGATION_KIT_BRIEF_RULES` and the printed door in the project. Without it, `agent-dispatch-guard` would open the project's relative paths in the other repository.

What a user sees change in another repository:

- `agent-dispatch-guard` reads the project's rules, agent definitions and brief rule files.
- `context-size-advisory` uses the project's thresholds.
- `workflow-state-guard` protects the project's state file from any directory, and prints the project's binary. It no longer protects the other repository's own state file, which that repository's gates still check. *A session of one project does not run another's lifecycle.*

### (2) The test

**Not yet applied.** A case in `native/tests/hook_knobs.rs` runs `workflow-state-guard`, `agent-dispatch-guard` and `context-size-advisory` in a repository whose knob files name another binary, switch the dispatch rules off and move the threshold. It expects the project's door and the project's verdicts. A control with no project named expects the repository's own. {mechanical}

## Producers and consumers

- **Producer:** the harness's project variable, as for the members that already follow it.
- **Consumers:** `walk::designation` and `hook::at_project`, unchanged.
- **Obliged members:** the 14 rows of `HOOKS`. The guard-kit rows and the four whose slice names a program hold the project today, and `handback-guard` reads no knob. That leaves three: `agent-dispatch-guard` and `context-size-advisory` through the knob layers and the sibling's delta 3, and `workflow-state-guard` through the root-anchored state file.

## Existing sections updated

The roster comes from `git grep -n follows_project` and a read of gate-sdk/SPEC.md §The harness-integration arm.

- `gate-sdk/SPEC.md` — §The harness-integration arm: *The configuration is the project's* states every member, with no `_CMD` or `_COMMANDS` clause, and the honest limit on a member with neither property goes (delta 1).
- `gate-sdk/SPEC.md` — §Layout and configuration: the sentence naming *some hooks* that take the project as their root names every hook (delta 1).
- `native/src/hook/mod.rs` — `run`, `follows_project` and its unit test (delta 1).
- `native/tests/hook_knobs.rs` — the case (delta 2).
- `.workflow/release-declarations.md` — the entry on the programs a hook runs in another repository names every hook, and says `workflow-state-guard` protects your project's state file there and no longer that repository's; its Probe and Remedy also cover the knob values the three hooks now take from your project (delta 1).
- `TASK-QUEUE.md` — the unit's own entry names the function until its Done move (delta 1).

## Retired spellings

- `follows_project` — every member follows, so nothing is left to ask (delta 1).

## Definition of Done

- [ ] **Causal completeness** — every point of SPEC §The causal-completeness check holds for each new state, event, interface and obligation.
- [ ] **Instruction surfaces: instruction only** — replacement text for a template, agent definition or shim carries no grounds; a delta places them (the Content-tiering / SSOT rule).
- [ ] **Merged with no information lost** — each addition re-phrases the canonical-spec text it refines rather than appending to it; the merged spec reads as one document a reader who never saw the amendment can use alone.
- [ ] **Amendment deleted** — this file removed on merge; none remain for the component (`ls <component>/SPEC-*.md`).
- [ ] **Removals propagated** — every name this change retired is declared in `## Retired spellings` above, and `check-amendment-retired-spelling` runs each declaration against the whole tracked tree, not against the specs alone.
- [ ] **Gaps filed** — cross-component gaps discovered during the work filed as debt tasks (a build-time causal gap is resolved that session, not deferred).
