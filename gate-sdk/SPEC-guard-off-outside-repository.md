# SPEC amendment: guard-off-outside-repository

A session enters a downloaded folder whose `core.worktree` names a missing directory. Each hook then declines, and a forced push passes with a notice. After this change the hook finds the session's project first and runs the ordinary rules, whatever git answers for the folder.

No rule is added or changed. guard-kit/SPEC.md §The generic ruleset already reads a target as unread where git gives no answer. A prototype judged 20 commands in each case below. Force push and a recursive delete of the home directory or `/` refused, and no harmless command did.

**The seam.** The behavior is kit mechanism in the hook arm and both front ends. It adds no knob and no rule content.

## What changes

### (1) A hook with a project named runs whatever git answers

**Not yet applied.** Where the harness names a project, `--hook` runs its member in each of the four cases that decline today. {design-bearing} {user-facing: the queue entry's Deliverable, find the project before declining and judge the call by the project's rules}

| The call's directory | The project and its configuration | The member runs in |
| :-- | :-- | :-- |
| No git on `PATH` | the named directory | the call's directory |
| Outside any repository | the named project's toplevel, or the directory as named where git answers none | the call's directory |
| A repository git refuses, or a nested one it skips | the same | the call's directory |
| A `core.worktree` naming a missing directory | the same | the call's directory |
| Any of the four, no project named | as today: a tree-free member runs, any other declines with the notice | as today |

- `hook::run` reads a toplevel that is no directory as an unanswered one, so the third and fourth cases take one path.
- `enter_project` takes whether git answered a tree. With none, `hook::run` calls it for every member, not only those `follows_project` names. It then runs no own-project test and holds the named project's toplevel, whether the call's directory is that project or a repository git skips inside it. *`walk::work_tree_at` answers the enclosing project for a skipped one, so the test would hold nothing and leave that folder's knob files to be read.*
- With a project's untrusted roots listed, the shell guard refuses a shell read of a download there, beside `untrusted-read-guard`. The prototype refused one from a plain directory.
- The run carries no tree-free mark, since the project supplies the root a relative path resolves against. The pipeline grant stays withheld, as in another repository.
- A named project that is no directory holds nothing where git answers no tree, so the call goes as with none named: a tree-free member runs and any other declines. In a repository it blocks at exit 2 as today.
- A working directory deleted under the session is a call with no answer, never a block.
- A `--binding` call with a project named runs too. With none named it keeps its decline.

*Grounds:* the folder chooses none of this. The project comes from the harness's variable, and the folder's own marker and knob files are not read.

### (2) The front ends look in the named project first

**Not yet applied.** For `--hook` and `--statusline` with a project named, each front end resolves that project's toplevel, exports `GATE_SDK_ROOT` absolute, looks for the binary there and starts it from the call's directory. It asks git nothing about the call's directory and holds none of the refusals. {design-bearing} {user-facing: the same Deliverable}

- `gate_project_top <named>` in `lib/gate.sh` prints the project's toplevel, or the path as named where git answers none. It clears the git locators first. The twin holds it as `Get-ProjectTop`.
- It replaces `gate_other_project` and `Get-OtherProject`, with their comparison of git directories and work-tree lists. The crate keeps its own-project test, which decides whose configuration applies.
- With no project named, and for every other arm, the lookup and each refusal stay as they are.
- Two texts change. A decline always names the project's path, where one from inside the project printed a `./` path. A session in a linked work tree of the project runs the project's binary, as an exec-form registration does today.

*Cost:* one git process for a hook start, as today inside the project, where a call elsewhere spent three or four. Measured over 30 to 100 starts: the binary alone is unchanged at 20 to 22 ms on this tree, and 7 to 10 ms in a small project. The bash front end goes from 34 to 36 ms inside the project and from 41 to 38 ms elsewhere. A plain directory costs a normal start where it declined in 9 ms.

### (3) A relative path of the project's configuration resolves in the project

**Not yet applied.** Three readers open or print a relative value as spelled, which names nothing in a plain directory. Each passes it through `hook::at_project`. {mechanical}

- `dispatch::tier_inputs`, for `DELEGATION_KIT_AGENT_DIR`.
- `brief_authority::load_rules`, for each `DELEGATION_KIT_BRIEF_RULES` word. Its argument becomes a function from the word to the path to open, and the gate passes the word unchanged.
- `gates::door_command` and the door `session_context` prints, for `GATE_SDK_NATIVE_BIN`.

### (4) The tests

**Not yet applied.** {mechanical}

- `--run-front-end-parity` gains, under `--hook` with a project named whose default path carries the running binary: a plain directory, a refused repository, a skipped nested one and a missing `core.worktree`. Each feeds a forced push on stdin and expects exit 2 with the guard's reason. A fifth runs `--statusline` in the plain directory. A sixth names a project that is no directory and expects the decline naming it. The existing cases with no project named keep their expected text. The two that name the project from inside it expect its full path.
- `native/tests/hook_tree_free.rs` gains each row of delta 1's table over the binary, with a harmless command that passes and one that refuses. The no-git row runs with a `PATH` holding no git. It also covers a deleted working directory, a named project that is no directory, and a repository git skips inside the named project, whose knob file would loosen the guard and is not read.
- `gate-sdk/gate-tests/run-gates-foreign-clone.test.sh` gains the no-git row through the bash front end.

## Producers and consumers

- **Producer of the held project:** the harness, which sets its project variable for every hook it starts. No configuration enables it.
- **Consumers:** `walk::designation` for the knob layers and each root-anchored path, `hook::at_project` for the rest, and `shell_guard` and `grant`, which read `other_project()` to withhold the grant.
- **`gate_project_top`:** called by each front end's fail-open arm. Its one output is read as the directory to look for the binary in.
- **Narrowed corpus:** with a project named, the notice envelope prints only where no binary or no such directory is found. Its readers are the operator and two crate tests, `hook_tree_free` and `hook_knobs`, whose cases name no project. Both pass over the prototype.

## Existing sections updated

The roster comes from `git grep -n` over the tracked tree for `gate_other_project`, `OtherProject`, `enter_project`, `other_project`, `outside a repository`, `outside any repository`, `no repository` and `in another repository`, dated posts left out.

- `gate-sdk/SPEC.md` — §The harness-integration arm: the *No repository* bullet and the dead-git limit narrow to a call with no project named; the tree-free column's paragraph says its members are the ones that run with neither a project nor a repository; the `--project` paragraph's decline; the block on a repository that is not the session's project, which now opens on a call away from the project; the fail-open paragraph and its two decline bullets (deltas 1, 2 and 3).
- `gate-sdk/SPEC.md` — §Layout and configuration: the sentence on the hooks that take the project as their root covers a call git answers no tree for (delta 1).
- `gate-sdk/SPEC.md` — §The knob file: *With no repository* narrows to a run under the tree-free mark (delta 1).
- `gate-sdk/SPEC.md` — §lib/gate.sh: the `gate_other_project` bullet becomes `gate_project_top`'s (delta 2).
- `gate-sdk/SPEC.md` — §run-gates: the front-end requires a checkout for every arm but a hook or a status line with a project named; the parity corpus list (deltas 2 and 4).
- `guard-kit/SPEC.md` — §Layout and configuration: the paragraph on another repository also covers a call git answers no tree for, and *the subject* says what the rules judge there (delta 1).
- `guard-kit/SPEC.md` — §Untrusted downloads: the limit on the shell half narrows to a call with no project named (delta 1).
- `guard-kit/SPEC.md` — §wakeup-guard and §Layout and configuration: the log must be absolute on a run under the tree-free mark, not on every run with no repository (delta 1).
- `context-kit/SPEC.md` — §The session-context hook: the member never starting where git answers no repository narrows to a call with no project named (delta 1).
- `delegation-kit/SPEC.md` — §The delegation model, §The turn-end liveness hook, §check-brief-authority and §Layout and configuration: the absolute-path condition, stated there for a hook with no repository, holds for a run under the tree-free mark (delta 1).
- `delegation-kit/templates/delegation-config.knobs` — the same condition in the brief-rules comment (delta 1).
- `delegation-kit/README.md` — the same condition on the liveness hook's two paths (delta 1).
- `docs/delegation-kit/README.md` — the generated mirror of that page, regenerated (delta 1).
- `plugin/SPEC.md` — §The guards: the shell guard no longer declines where git refuses or skips the repository the session stands in, under a harness that names the project; the prefix's own exit 0 where git answers no toplevel for the project stands (delta 1).
- `.workflow/release-declarations.md` — the two entries on another repository cover a call git answers no tree for, say a hook there refuses where it declined, and say a session in a linked work tree of the project runs the project's binary; one build commit writes them (deltas 1 and 2).
- `gate-sdk/lib/gate.sh` — the function (delta 2).
- `gate-sdk/bin/run-gates.sh` — the lookup moves ahead of the git question (delta 2).
- `gate-sdk/bin/run-gates.ps1` — the same, in the twin (delta 2).
- `native/src/hook/mod.rs` — `run` and `enter_project` (delta 1).
- `native/src/hook/statusline.rs` — its `enter_project` call (delta 1).
- `native/src/hook/dispatch.rs` — two readers (delta 3).
- `native/src/hook/session_context.rs` — the printed door (delta 3).
- `native/src/gates/brief_authority.rs` — `load_rules` (delta 3).
- `native/src/gates/mod.rs` — `door_command` (delta 3).
- `native/src/emit/front_end_parity.rs` — the corpus (delta 4).
- `native/tests/hook_tree_free.rs` — the cases (delta 4).
- `gate-sdk/gate-tests/run-gates-foreign-clone.test.sh` — the case (delta 4).
- `docs/hooks/subagent-stop-liveness.md` — the absolute-path condition holds for a run with no project named or under `--knobs` (delta 1).
- `docs/hooks/agent-dispatch-guard.md` — the same condition (deltas 1 and 3).
- `docs/hooks/agent-budget-guard.md` — the same condition (delta 1).
- `docs/hooks/wakeup-guard.md` — the same condition (delta 1).
- `docs/hooks/untrusted-read-guard.md` — the same condition, on its advice to spell a root absolute and on the paragraph saying the shell half needs a repository (delta 1).
- `docs/llms-full.txt` — the generated copy of those pages, regenerated (delta 1).

## Retired spellings

- `gate_other_project` — replaced by `gate_project_top` (delta 2).
- `Get-OtherProject` — replaced by `Get-ProjectTop` (delta 2).

## Definition of Done

- [ ] **Causal completeness** — every point of SPEC §The causal-completeness check holds for each new state, event, interface and obligation.
- [ ] **Instruction surfaces: instruction only** — replacement text for a template, agent definition or shim carries no grounds; a delta places them (the Content-tiering / SSOT rule).
- [ ] **Merged with no information lost** — each addition re-phrases the canonical-spec text it refines rather than appending to it; the merged spec reads as one document a reader who never saw the amendment can use alone.
- [ ] **Amendment deleted** — this file removed on merge; none remain for the component (`ls <component>/SPEC-*.md`).
- [ ] **Removals propagated** — every name this change retired is declared in `## Retired spellings` above, and `check-amendment-retired-spelling` runs each declaration against the whole tracked tree, not against the specs alone.
- [ ] **Gaps filed** — cross-component gaps discovered during the work filed as debt tasks (a build-time causal gap is resolved that session, not deferred).
