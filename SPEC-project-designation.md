# SPEC amendment: an explicit project designation

Amends `gate-sdk/SPEC.md` §Layout and configuration, §The harness-integration arm and §install-hooks, `installer/SPEC.md` §The front door's verbs, `context-kit/SPEC.md` §The session-context hook and §The agent brief, and `guard-kit/SPEC.md` §The rule roster (rule `bounded_wait`'s arm (B0)), for queue entry `project-designation`. Every root the gate binary reads is its working directory's git toplevel: the front end enters it, the hook arm enters it through `walk::toplevel_opt`, and `CLAUDE_PROJECT_DIR` is read only to spell registrations. A tooling repository working on a non-adopting work repository has no way to name the project its checks, hooks and brief serve, so the work repository's hooks find no configuration, its brief is empty, and a producer naming a work tree is never granted. The survey record's scope block for this iteration holds the audit, and its witness held at this stage.

**The ruled shape, kept.** The direction on the queue entry, verbatim: *the project is resolved from explicit configuration, never from the hook's repo; each task confines to its recorded tree.* An explicit setting or marker names the project, and each task's recorded tree is its confinement. One amendment, two build batches: first the designation in gate-sdk's layout resolution, splitting the configuration root from the subject tree; then its consumers, the hook placement and the installer, the context hooks, and the producer record with arm (B0).

**Rulings at this stage, the lead's on the questions this stage asked:**

- *Where nothing designates a project, the default stays the working directory's toplevel*, so a single-repository adopter meets no change. A designation, where one is set, always wins over the hook's repository. An adopter whose hook repository is not its project designates explicitly.
- *The precedence and names:* a `--project <absolute dir>` token, then `GATE_SDK_PROJECT`, then a marker in the git directory written by `--install-hooks --project`, then the toplevel. This is an env-var-plus-marker model.
- *`CLAUDE_PROJECT_DIR` is never read as a designation*: in the split layout it names the work repository, the subject tree rather than the project.
- *The release note names a split-layout adopter's migration step.*

**Stage decisions, inside the ruled envelope:**

- *The designation names a directory, never a repository.* The configuration root is the designated directory itself, so a project whose tooling sits in a subdirectory names that subdirectory. A designation naming no directory refuses at exit 2 where it is read, naming the source that set it. A missing project is a broken configuration, which the fail-closed contract refuses (gate-sdk/SPEC.md §Fail-closed contract), and is never a fall-through to the toplevel.
- *The subject tree stays the working directory's toplevel.* A gate reads the corpus it checks, the commit and the index, from the repository it runs in, so a work repository's hook gates that work repository's commit under the project's configuration.
- *The task's recorded tree is the declared confinement root.* A dispatch's `confinement-root:` line records the tree a task works in (guard-kit/SPEC.md §The declared confinement root), so arm (B0) grants a producer naming that tree, the direction's second clause, rather than a tree the designation names, which names the project.

## What changes

### (1) The designation and its resolution {design-bearing} {user-facing: the precedence, the names and the unchanged default are the lead's ruling on the questions this stage asked}

`gate-sdk/SPEC.md` §Layout and configuration gains after the **Environment overrides** paragraph (**Not yet applied**):

> **The project designation names the configuration root.** It is read in this order, the first that is set winning:
> - a `--project <absolute dir>` token, read by the hook arm and `--install-hooks` alone (delta 3 and delta 4);
> - `GATE_SDK_PROJECT`, an absolute directory;
> - the marker `gate-project` in the repository's common git directory, one line holding an absolute directory, which `--install-hooks --project` writes (§install-hooks);
> - else the working directory's toplevel, the root before the designation existed.
>
> A designated value that is not an absolute path to an existing directory refuses at exit 2 where it is read, naming the token, the knob or the marker file. `CLAUDE_PROJECT_DIR` is never a designation: it names the repository a harness session opened, which in a split layout is the subject tree.

`native/src/walk.rs` gains the resolver, one function answering the configuration root and the source that set it, read once per process.

### (2) The configuration root and the subject tree split {design-bearing}

`gate-sdk/SPEC.md` §Layout and configuration, the sentence "Paths are repo-root-relative; every front end `cd`s to `git rev-parse --show-toplevel` before resolving them" is replaced by (**Not yet applied**):

> Paths are relative to the configuration root, §The project designation's answer, and the corpus a gate reads is the subject tree's, the working directory's toplevel. Every front end `cd`s to the subject tree and resolves the layout's paths against the configuration root. Where nothing designates a project the two are one directory, as before the designation.

The configuration root resolves the gates directory and its registry, manifests and knob files, the kit set and `GATE_SDK_ROOT`, the tests directory, the workflow directory and the tmp directory. The subject tree keeps the corpus walks, `git ls-files`, the index, HEAD and the hooks' git directory. In `native/src`, the knob locator (`knobs::locator` and `gates_dir`), `walk::sdk_root` and `walk::roots_at`, and the tmp and workflow directory resolvers read the configuration root; the members' corpus reads are unchanged. A unit case per resolver: with no designation each answers the toplevel; with one, the designated directory.

### (3) The hook arm and the front end carry the designation {mechanical}

`gate-sdk/SPEC.md` §The harness-integration arm, the arm's grammar gains `[--project <absolute dir>]` beside `[--knobs <absolute file>]` (**Not yet applied**):

> `--project <absolute dir>` names the configuration root for this invocation, ahead of every other source (§Layout and configuration). The arm still enters the subject tree, the payload's working directory's toplevel, and refuses outside a repository as before. `--knobs`, which runs the arm tree-free, takes no `--project`, and the pair refuses at exit 2.

`native/src/hook/mod.rs`' `tail` parses the token, and `run` resolves the designation before entering the toplevel. `gate-sdk/bin/run-gates.sh` and its PowerShell twin pass `GATE_SDK_PROJECT` through unchanged, needing no edit (inferred: the front end exports the environment it receives, which the build batch's seam case settles).

### (4) The placed hooks and the installer take a project {design-bearing} {user-facing: the `--project` spelling on install-hooks and init is the lead's ruling on the questions this stage asked}

`gate-sdk/SPEC.md` §install-hooks gains (**Not yet applied**):

> **`--install-hooks --project <absolute dir>` places the hooks in a clone that is not the project**, and writes the designated directory into the marker `gate-project` beside the hooks directory, in the common git directory. It refuses at exit 2, placing nothing, where the directory carries no registry under its gates directory. The placed launcher reads the marker at each start, so the clone's commits run the project's battery over the clone's own corpus. A bare re-run keeps a marker it finds, and `--project` replaces it. `git config --unset core.hooksPath` remains the off switch, and the receipt names the marker as the second thing to remove.

`installer/SPEC.md` §The front door's verbs: `init --project <dir>` in a clone places the hooks and the marker there through `--install-hooks --project` and vendors nothing (**Not yet applied**). `installer/README.md`'s flag table gains the row, which its tables gate holds in lockstep with the binary's roster.

### (5) The context hooks read the configuration root {mechanical}

`context-kit/SPEC.md` §The session-context hook and §The agent brief: the queue, the brief file, the stage cursor and the environment profile are read from the configuration root (**Not yet applied**), and so is the working directory a configured brief command (`CONTEXT_KIT_BRIEF_COMMANDS`) runs in, since such a command is spelled relative to the project. In `native/src/hook`, the session-context and agent-context members resolve those paths through delta 1's resolver. A seam case: a hook started in a work repository whose marker designates a project prints the project's brief and cursor.

### (6) The producer record lives in the project and arm (B0) grants the recorded tree {design-bearing} {user-facing: granting a producer the task's recorded tree is the lead's direction on the queue entry, its second clause}

`guard-kit/SPEC.md` §The rule roster, rule `bounded_wait`'s arm (B0), the tree statement's grant sentence is replaced by (**Not yet applied**):

> A rooted one is granted only where git answers one work tree for `<path>`, and that work tree is the payload's working directory's or, under a declared confinement root, the root's, the task's recorded tree. Each pair is compared by git dir and by toplevel through file identity, as rule `git_mutation_under_producer` compares them, and where git answers none or two the arm grants nothing.

`guard-kit/SPEC.md` §Layout and configuration, `GUARD_KIT_SCRATCH_DIRS`: the scratch directories that hold producer records resolve against the configuration root, so a session working in a work repository writes its records where its project's readers look. Under a designation this replaces the working-directory key `confinement-root-repo-keying` gives the homes, and with none the two agree. Both acts land: that unit sets the key, this one replaces it where a project is designated (**Not yet applied**). In `native/src/guard/rules/liveness.rs`, `recorded_launch` compares the tree to the declared root's work tree as a second candidate. `guard-kit/guard-tests/cases.tsv` gains no row, since a declared root needs a transcript; `guard-kit/gate-tests/worktree-confinement.test.sh`, the declared-root cases, gains a recorded launch naming the declared root's tree granted, and one naming a third tree withheld.

## Producers and consumers

- **The designation** (new). Producers: the `--project` token, `GATE_SDK_PROJECT` in the consumer's environment or knob file, and the marker `--install-hooks --project` writes. Unset, nothing changes. Consumers: every path resolver delta 2 names, found by `git grep -n "toplevel\|sdk_root\|gates_dir" native/src/walk.rs native/src/knobs/mod.rs`, and through them every member and arm.
- **The marker** (new file). Writer: `--install-hooks --project`; readers: the placed launcher and delta 1's resolver; remover: the adopter, named by the receipt.
- **The `--project` token** (new grammar). Readers: the hook arm's `tail` and `--install-hooks`. Roster-holding readers: the arm's usage text, `installer/README.md`'s flag table and the front-door verb roster gate reading it.
- **Arm (B0)'s second candidate.** Reader: `recorded_launch`. Its producer is a dispatch's `confinement-root:` line.
- **Point 5, narrowing.** None narrows. Arm (B0) widens by one candidate tree, held to the same file-identity test.

## Existing sections updated

- `gate-sdk/SPEC.md` §Layout and configuration — the designation and the split (deltas 1 and 2).
- `gate-sdk/SPEC.md` §The harness-integration arm — the token (delta 3).
- `gate-sdk/SPEC.md` §install-hooks — the project placement and the marker (delta 4).
- `installer/SPEC.md` §The front door's verbs — `init --project` (delta 4).
- `installer/README.md` — the flag table row (delta 4).
- `context-kit/SPEC.md` §The session-context hook and §The agent brief — the configuration root's reads (delta 5).
- `guard-kit/SPEC.md` §The rule roster and §Layout and configuration — arm (B0)'s grant sentence, and `GUARD_KIT_SCRATCH_DIRS` resolving against the configuration root, which replaces the working-directory key `confinement-root-repo-keying`'s delta 2 sets (delta 6).
- `native/src/walk.rs` — the resolver and the root readers (deltas 1 and 2).
- `native/src/knobs/mod.rs` — the locator (delta 2).
- `native/src/hook/mod.rs` — the token and the resolution order (delta 3).
- `native/src/emit/install_hooks.rs` — the `--project` token and the marker write (delta 4).
- `native/src/emit/hook_launcher.rs` and `native/src/emit/git_hook.rs` — the placed launcher's start, which reads the marker, the gates directory and the knob file before it runs a gate (delta 4).
- `native/src/installer/init.rs` and `native/src/installer/mod.rs` — the `init --project` verb and its roster (delta 4).
- `native/src/hook/session_context.rs`, `native/src/hook/agent_context.rs`, `native/src/hook/statusline.rs` and `native/src/hook/workflow_state.rs` — the queue, brief file, stage cursor and workflow-directory reads, hard-coded relative to the working directory today (delta 5).
- `native/src/guard/rules/liveness.rs` — `recorded_launch` (delta 6).
- `guard-kit/gate-tests/worktree-confinement.test.sh` — the recorded-tree cases (delta 6).
- `docs/gate-sdk/SPEC.md` — the generated SPEC mirror, regenerated by the command its freshness gate prints (all deltas).
- `docs/installer/SPEC.md` — the generated SPEC mirror (delta 4).
- `docs/context-kit/SPEC.md` — the generated SPEC mirror (delta 5).
- `docs/guard-kit/SPEC.md` — the generated SPEC mirror (delta 6).

## Retired spellings

- None — the deltas add a designation and rename nothing.

## Definition of Done

- [ ] **Causal completeness** — every point of canon-kit/SPEC.md §The causal-completeness check holds for the designation, the marker, the token and arm (B0)'s candidate.
- [ ] **Merged with no information lost** — the layout sentence and arm (B0)'s grant sentence re-phrased in place.
- [ ] **Behaviour pinned** — the resolver's unit cases, the placement and context seam cases and the recorded-tree cases pass, on the Windows crate legs at the mid-iteration push after the consumer batch.
- [ ] **Migration named** — the release declaration's behaviour bullet names a split-layout adopter's step: in the work repository, `--install-hooks --project <project dir>`, or `GATE_SDK_PROJECT` for a session.
- [ ] **Entry moved** — `project-designation` moved to Done in a stage before the drain stage, once that push's runs are green.
- [ ] **Amendment deleted** — this file removed on merge (`ls SPEC-*.md`).
- [ ] **Removals propagated** — no spelling retired.
- [ ] **Gaps filed** — cross-component gaps found during the work filed through `--emit file-gap`.
