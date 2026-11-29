# SPEC amendment: foreign-run-workspace

Pairs `foreign-run-workspace`. `--foreign-run` always runs its adapter in a scratch clone of committed `HEAD`. So a caller whose outbound gate builds the exact directory a vendor may see, from a pinned commit plus named files each checked, cannot use the arm. This amendment adds `--workspace <dir>`. The caller's directory stands in for the clone, the run uses it read-only and as it is, and a sidecar record lists every byte the kit handed the vendor: the workspace's files and the prompt. The mode is the caller's alone. lifecycle-kit's host protocol and its consult frame keep the clone, so only delegation-kit's contract changes.

**What the tree does today**, each bullet with the probe that settled it:

- The arm takes no workspace operand, and its tree is always the clone (`grep -n 'fn clone\|"--mode"' native/src/emit/foreign_run.rs`; delegation-kit/SPEC.md §The foreign-vendor run, **The tree**). The surfaces stating the clone contract, and the frames that tell a foreign agent it stands in a clone, are the scope stage's survey of 2026-11-29, its witness re-run at this stage: the corpus is unchanged since its rev and the oracle still returns its 54 lines.
- The spawn's working directory is the clone. Its environment loses `GIT_DIR`, `GIT_WORK_TREE`, `GIT_INDEX_FILE` and `GIT_OBJECT_DIRECTORY` and gains nothing, since `Redirect` carries an `unset` list and no `set` (`grep -n 'GIT_LOCATION_VARS' native/src/emit/foreign_run.rs`; `grep -n 'pub struct Redirect' -A6 native/src/proc.rs`).
- A git run in a directory under this repository's work tree, with no `.git` of its own, resolves to this repository, and a `GIT_CEILING_DIRECTORIES` naming that directory's parent stops it. Probed with `git rev-parse --show-toplevel` in a fresh `.tmp/` subdirectory: it printed the toplevel bare, and `fatal: not a git repository` at exit 128 under the ceiling. The crate already heads a runner child's ceiling with its own path, joined to an inherited one (`grep -n 'GIT_CEILING' native/src/proc.rs`).
- The audit shape check reads the clone through `HEAD`, its refs and `git status` (`grep -n 'fn shape' -A14 native/src/emit/foreign_run.rs`), so it cannot read a plain directory.
- The crate carries its own SHA-256 (`grep -n '^pub fn' native/src/sha256.rs`: `hex`, `file_hex`), so a content hash adds no dependency.
- A new run clears `report.txt`, `stderr.txt`, `change.patch`, `refs.txt` and the rotated reports (`grep -n 'fn clear_returns' -A3 native/src/emit/foreign_run.rs`).
- Nothing outside the arm's own format site and its tests parses the run's line by field: `git grep -n -e '" report=' -e 'patch=' -- native/src lifecycle-kit delegation-kit gate-sdk`, less the arm and the SPEC's two line definitions, is empty. The line's other readers quote it whole.

## What changes

### (1) The workspace operand and its shape {design-bearing} {user-facing: the adopter's answer 3, relayed by the lead 2026-11-29 — a plain directory, `git archive` output with no `.git`, any `.git` present refused; its answer 4 — a symlink in the dir refused, never followed; the lead's note — the run's directory kept outside the workspace, one nested inside it refused; the adopter's confirmation 2026-11-29 — a directory failing its shape is `FAILED` at exit 2, the caller's input}

**Not yet applied** — delegation-kit/SPEC.md §The foreign-vendor run's synopsis gains `[--workspace <dir>]` after `[--key <key>]`. A new subsection, `### A caller-given workspace`, goes before §Resuming a session and opens:

> `--workspace <dir>` runs the adapter in a directory the caller built, in place of the clone. It is a caller's mode: a stage host and a project critique keep the clone, since their frames tell the agent it stands in one. The operand is resolved against the invocation directory to its physical path. **The workspace is a plain directory**, walked without following a link. Among the pre-spawn checks, after the occupied-key checks and before the budget read, the run fails as `FAILED (workspace: <why>)` with `budget=-` when:
>
> - the operand is not a readable directory;
> - an entry at any depth is named `.git`;
> - an entry is a link, or is neither a regular file nor a directory;
> - an entry's name is not valid UTF-8, or carries a line break;
> - an entry cannot be read;
> - the run's directory, `<GATE_SDK_TMP_DIR>/foreign/<key>/`, lies at or under the workspace.
>
> Each is the caller's defect, found before anything is written, so each fails as an unreadable prompt file does.

In §The foreign-vendor run, the `budget` sentence's list of lines that took no reading gains "a workspace that fails its shape", and the exit-2 `FAILED (<why>)` bullet's list gains "a workspace that fails its shape, or a record of what was sent that cannot be written".

- **Why a plain directory.** A `.git` hands the vendor an object store the caller's gate never checked, which no record of files sent can list. `git archive` output carries none.
- **Why a link fails rather than being skipped or followed.** A followed link sends bytes from outside the directory, and a skipped one leaves an entry the vendor can still follow. Failing keeps the record total.
- **Why the run's directory may not sit inside.** The kit writes the report, the standard error and the record there while the agent runs, so delta 2's second walk would read the kit's own writes as the agent's.
- **Why `FAILED` and not `REFUSED`.** Exit 1 says the agent broke the run's shape and its evidence stands. Each of these is found before any spawn, the reading the arm already gives an unreadable prompt file.
- **Why the name rule.** The record is one entry per line, so a name carrying a line break would forge a second entry, and a name that is not UTF-8 has no spelling every host reads.

### (2) Read-only is a walk before and after {design-bearing} {user-facing: the adopter's answer 3 — the directory stays byte-identical; any write under it, a create, a delete or an mtime change included, is REFUSED}

**Not yet applied** — the subsection delta 1 opens continues:

> **Read-only is checked, never trusted.** The shape walk also takes the workspace's **snapshot**: each entry's path relative to the workspace, its kind, size, modification time and permission bits, and each file's SHA-256, the workspace's own directory included. After every spawn that started, a timeout or a non-zero exit included, the executor walks the workspace again. Any difference is `REFUSED (workspace wrote: <path>)` at exit 1:
>
> - an entry added or removed;
> - an entry whose kind, size, modification time, permission bits or content changed;
> - a link or another entry delta 1 refuses, newly present;
> - an entry the second walk cannot read.
>
> `<path>` is the first differing path in byte order, and `.` names the workspace itself. A refusal outranks a failure, as **The shape** says. The executor writes nothing under the workspace and removes nothing from it, whatever the verdict, so the directory stands as a refusal's evidence.

In §The foreign-vendor run, the exit-1 bullet becomes "**1 `REFUSED (<why>)`** — the shape broke: `committed`, or `audit wrote`, followed by `— clone kept at <path>`, or a workspace's `workspace wrote: <path>`, which keeps nothing, since the kit never touched it."

- **Why a walk.** The vendor's sandbox is the only confinement there is, and the kit cannot see what it allowed. The walk is what the kit can check, so a write the sandbox let through is caught at the turn's end.
- **Why the directories' times.** A file created and then deleted leaves the entry set as it was and its directory's modification time moved. The caller counts that as a write.
- **Why a hash beside the times.** A rewrite that restores a file's size and time is a content change the times miss.
- **Why one walk for the shape and the snapshot, ahead of the budget read.** It only reads, so the pre-spawn checks still write nothing. A second walk would open a window in which the record and the bytes the vendor meets could part.

### (3) The record of what was sent {design-bearing} {user-facing: the adopter's answer 4 — in the verdict record, one list of path relative to the dir, sha256 and size, the prompt listed separately with its sha256 and size; the lead's note — a sidecar file the verdict line points to}

**Not yet applied** — the subsection continues:

> **The record of what was sent** is `sent.txt` in the run's directory, written from the snapshot after the budget read and before the spawn. Its first line is `prompt <sha256> <size>`, for the prompt file's bytes. Each further line is `file <sha256> <size> <path>`, one per regular file in the workspace, in byte order of `<path>`, which is relative to the workspace with `/` separators on every host. A hash is lowercase hex and a size a decimal byte count. A directory carries no bytes and is not listed. A prompt file inside the workspace is listed twice, since the vendor can read it there too. A record the executor cannot write fails the run before the spawn, so no adapter runs unrecorded. Its reader is the caller's outbound gate, which compares it with what it built.

**Not yet applied** — §The foreign-vendor run's verdict line ends `… report=<path|none> patch=<path|none> sent=<path|none> -> <VERDICT>`. After the sentence on `budget`'s reader:

> `sent` names `sent.txt` wherever a workspace run's `report` names a path, and reads `none` on a clone run and wherever nothing was spawned.

§Resuming a session's line is unchanged, since no turn it runs has a workspace. In the paragraph **It is the verb a second-opinion caller runs.**, the sentence "A second format is minted only for a named reader that needs a field the line cannot carry." becomes "A second format is minted only for a named reader that needs a field the line cannot carry, as a workspace run's record of what it sent is (§A caller-given workspace)."

- **Why a sidecar.** The list is as long as the workspace and the line is one line. The line names it as it names the report, so a caller still reads every field it acts on from the line.
- **Why the prompt apart.** It reaches the vendor on standard input, not from the directory, so it has no path there.
- **Why a record written before the spawn.** It is what the kit handed over. A turn that timed out or failed was still sent those bytes, and a run that never spawned sent nothing.

### (4) The spawn in a workspace, and the invariant {design-bearing} {user-facing: the lead's decision 2026-11-29 carried on the entry — a workspace run reaches no object store of this repository}

**Not yet applied** — the subsection continues:

> **The spawn** runs as step 2 says, with its working directory the workspace. Beside the `GIT_*` location variables it removes, it sets `GIT_CEILING_DIRECTORIES` to the workspace's parent, ahead of any inherited value. So a git the vendor runs in the workspace finds no repository: none is under it, and none above it is discovered. **A workspace run reaches no object store of this repository.** No clone is made, the executor runs no git in the workspace, and the spawn's environment neither names a repository nor lets one be found. No cleanup step runs, since the workspace is the caller's.

`native/src/proc.rs`'s `Redirect` gains a `set` list beside `unset`, which the clone's spawn passes empty.

- **Why a ceiling rather than refusing a workspace under a work tree.** A caller's scratch directory commonly sits inside its own repository, as this repo's `.tmp/` does, so the refusal would bar the commonest place to build one. The probe above shows the ceiling stops the discovery.

### (5) Audit only, and one-shot {design-bearing} {user-facing: the adopter's answer 1 — audit only, a sweep in workspace mode refused as usage; its answer 2 — one-shot, no `--foreign-resume`; the lead's note — a resumable adapter's open form refused or run one-shot, decided here as run one-shot, and confirmed by the adopter 2026-11-29; the lead's ruling 2026-11-29 on the extractor — a walk after it, a write first seen there `FAILED` at exit 2 as the caller's configuration, never charged to the agent}

**Not yet applied** — the subsection closes:

> **A workspace run is an audit, and one-shot.** `--workspace` beside `--mode sweep` or `--budget` is a shape refusal at exit 2. A workspace run opens no session. On an adapter with a resume form, its open form runs as a one-shot adapter's does, and an `OK` carries `— not resumable (a workspace run opens no session)`. An open session or a kept clone under the key fails the run as it fails any open, since each occupies the run's directory. The spend extractor runs as after any turn, after the second walk. Where one is configured and the second walk held, the executor walks the workspace a third time after it, and a difference first seen there is `FAILED (workspace: extractor wrote <path>)` at exit 2, `<path>` and the differences as the second walk's. A turn that already failed carries it after its own reason, as `<why>; and workspace: extractor wrote <path>`.

In §The foreign-vendor run, the malformed-argv sentence gains "`--workspace` beside `--mode sweep`", and §The keyed verdict's list of what `--budget` may not stand beside gains `--workspace`.

- **Why audit only.** A sweep's change is a patch against a commit, and a workspace has none. A sweep's write would also break the byte identity delta 2 checks.
- **Why one-shot.** A resumed turn sends a prompt the open's record does not list, and its kept conversation carries the open's context into a run the caller's gate never checked.
- **Why a walk after the extractor, and why `FAILED`.** The extractor runs while the workspace is still the caller's evidence, so its write would otherwise pass unseen. It is the caller's configuration, never the agent's, so its write is charged to the caller at exit 2, the reading exit 2 gives every caller defect, and never as the agent's refusal. Running it with its working directory in the run's directory does not close the window, since it can still write by an absolute path.
- **Why run a resumable adapter's open form rather than refuse it.** A consumer binds one adapter per vendor and model. A refusal would make each one a workspace trial uses take a second, one-shot name over the same argv. The `not resumable` clause already reads a turn that opened no session. A session the vendor keeps in its own store is the vendor's, and one it writes into the workspace is a write delta 2 refuses.

### (6) The honest limits {design-bearing}

**Not yet applied** — §The foreign-vendor run's **Honest limits.** list:

- **Confinement.** "The clone is the agent's working directory, not a sandbox." becomes "The clone, or the workspace, is the agent's working directory, not a sandbox."
- **The kill.** "and the clone is removed beneath it" becomes "and the clone is removed beneath it, or a workspace's second walk misses its write".
- A new bullet after **Confinement.**:

> - **What the record lists.** `sent.txt` lists what the kit handed the vendor: the workspace's files and the prompt on standard input. What the vendor's program reads or uploads is not listed: its own configuration and credentials, its environment, its argv, and any path outside the workspace it can reach. That is its sandbox's to confine. A listed file may never have been read. The ceiling binds git's own discovery, so a program opening a repository by its path is the sandbox's to confine too.
> - **The caller is the workspace's one writer.** Nothing locks it, so a write any other program makes while the run lasts reads as the agent's.

### (7) The help, the README arm line and the cleared returns {mechanical} {user-facing: deltas 1, 3 and 5's directions, which the help restates}

**Not yet applied:**

- `native/src/emit/foreign_run.rs`'s `USAGE` gains `[--workspace <dir>]` after `[--key <key>]`, and one sentence: "With --workspace it runs an audit in that plain directory, read-only and one-shot, and lists what it sent in sent.txt, named by the line's sent=."
- `native/src/runner.rs`'s synopsis line gains `[--workspace <dir>]`, and its `--foreign-run` help gains, after the sentence on the report's landing: "With --workspace <dir> it runs an audit in that plain directory in place of the clone: a .git, a link or a write under it fails or refuses the run, and sent.txt, named by sent=, lists the prompt and every file it holds."
- delegation-kit/README.md's arm block gains, after the `--foreign-run <adapter> <prompt-file>` line: `"$gates" --foreign-run <adapter> <prompt-file> --workspace <dir>  # one audit in a caller-built plain directory, read-only; sent.txt lists what it sent`.
- `clear_returns` adds `sent.txt`, so a clone run under a key a workspace run used leaves no record beside its `sent=none`.

### (8) The rows that hold the mode {mechanical}

**Not yet applied** — delegation-kit/SPEC.md §Testing's foreign-vendor list gains one bullet after the lost-status bullet:

> - **The workspace.** A stub audit over a built directory is `OK`, with `sent.txt` listing the prompt and each file's hash and size in byte order, a nested file included, and `sent=` naming it. The stub's working directory is the workspace, and a git it runs there finds no repository under a workspace inside the source repository. A `.git` directory, a `.git` file, a symbolic link, a name carrying a line break and a run directory inside the workspace each fail before the budget read with `budget=-` and no record. A stub creating a file, deleting one, rewriting one at its size, creating and removing a file, and only moving a file's modification time each refuse as `workspace wrote` with that path, and the workspace is left as the stub left it. `--workspace` beside `--mode sweep` and beside `--budget` is a shape refusal. A resumable adapter's `OK` writes no `session.txt` and carries the `not resumable` clause. A spend extractor writing into the workspace after a clean turn fails as `extractor wrote` with that path at exit 2. A clone run prints `sent=none`.

`native/src/proc.rs` holds `Redirect`'s `set` list with a unit test that a set variable reaches the child.

## Producers and consumers

- **`--workspace <dir>`.** Producer: a caller of `--foreign-run`, which is the adopter's outbound gate. No stage host or consultation passes it, since lifecycle-kit's host protocol and its consult frame build their runs on the clone. Consumer: the arm's parse, its shape walk and its spawn (deltas 1, 4 and 5).
- **The snapshot.** Producer: the shape walk, before the budget read (delta 2). Consumers: the second walk's comparison after the spawn, and the record's writer (deltas 2 and 3). It is held in memory and written nowhere but through the record.
- **`sent.txt`.** Producer: the arm, before a workspace run's spawn (delta 3). Consumer: the caller's outbound gate, which compares it with the directory and the prompt it built. A dispatcher reading the run's directory finds it beside the report. It is cleared by the next run under its key (delta 7).
- **`sent=`.** Producer: the `--foreign-run` line, at every print. Consumers: the caller, which reads the record's path from the line as it reads `report=`, and the commit message that lands a foreign run's work, which quotes the line whole. On a clone run it reads `none` and no reader acts on it.
- **`REFUSED (workspace wrote: <path>)`.** Producer: the second walk (delta 2). Consumer: the caller, which reads exit 1 and the path, and inspects the workspace left as it stands.
- **`FAILED (workspace: <why>)`.** Producer: the shape walk, among the pre-spawn checks (delta 1), the record's writer (delta 3), and the walk after the spend extractor (delta 5). Consumer: the caller at exit 2, whose remedy is the directory it built.
- **The `not resumable (a workspace run opens no session)` clause.** Producer: a workspace run's `OK` on an adapter with a resume form (delta 5). Consumer: the dispatcher, told that no `--foreign-resume` follows.
- **`GIT_CEILING_DIRECTORIES` in the spawn's environment.** Producer: the workspace spawn (delta 4). Consumer: any git the vendor's program runs in the workspace.
- **Point 2, roster-holding readers.** The flag lands on the arm's two usage texts, the runner's synopsis and help, and the README's arm block (delta 7). The field lands on the line definition in §The foreign-vendor run and its generated mirror. Roster probe: `git grep -n -e '--foreign-run' -e 'patch=<path'` over the tracked tree, which names every surface showing the arm's synopsis or its line. The lifecycle-kit surfaces it names run the clone and pass no workspace, so none moves. Nor does delegation-kit/templates/agent-execution.md's foreign-run bullet, whose reader is a dispatching session, which runs the clone. Its dated posts under `docs/posts/` are history and are not moved.
- **Point 5, narrowing.** None. A run without `--workspace` behaves as it does today, `sent=none` aside.
- **Point 6, every member.** None: the mode obliges no corpus.

## Existing sections updated

Roster probe: `git grep -n -e '--foreign-run' -e 'patch=<path' -e 'clone is the agent' -e 'removed beneath it' -e 'A second format is minted'` over the tracked tree.

- delegation-kit/SPEC.md §The foreign-vendor run — the synopsis, the verb paragraph's second-format sentence, the verdict line and its `sent` sentence, the `budget` sentence, the exit-1 and exit-2 bullets, the malformed-argv sentence, the confinement and kill limits, the two new limits, and the new subsection `### A caller-given workspace` (deltas 1, 2, 3, 4, 5 and 6).
- delegation-kit/SPEC.md §The keyed verdict — the `--budget` exclusion list (delta 5).
- delegation-kit/SPEC.md §Testing — the workspace bullet (delta 8).
- delegation-kit/README.md — the arm block's workspace line (delta 7).
- native/src/emit/foreign_run.rs — the parse, the shape walk and snapshot, the record, the second walk, the spawn's environment, the one-shot path, `USAGE`, `clear_returns` and the unit tests (deltas 1, 2, 3, 4, 5, 7 and 8).
- native/src/proc.rs — `Redirect`'s `set` list and its unit test (deltas 4 and 8).
- native/src/runner.rs — the synopsis and the `--foreign-run` help (delta 7).
- docs/delegation-kit/SPEC.md, docs/delegation-kit/README.md — the generated mirrors (all deltas).

## Retired spellings

- None — the change adds a flag, a field, a record, a refusal reason and a clause, and retires no name.

## Definition of Done

- [ ] **Causal completeness** — every point of canon-kit/SPEC.md §The causal-completeness check holds for each new state, event, interface and obligation.
- [ ] **Instruction surfaces: instruction only** — the help and README lines carry the mode's shape, never its grounds.
- [ ] **Merged with no information lost** — each addition re-phrases the canonical-spec text it refines rather than appending to it.
- [ ] **Amendment deleted** — this file removed on merge (`ls delegation-kit/SPEC-*.md`).
- [ ] **Removals propagated** — `## Retired spellings` holds.
- [ ] **Deployed and run** — one live `--foreign-run <adapter> <prompt-file> --workspace <dir>` on an adapter this repo's overlay configures, over a `git archive` extraction outside the run's directory, prints `OK` with `sent=` naming a record that lists every file the extraction holds.
- [ ] **Entry moved** — `foreign-run-workspace` moves to Done before the drain stage, in the commit that lands the merge.
- [ ] **Gaps filed** — cross-component gaps discovered during the work filed as debt tasks.
