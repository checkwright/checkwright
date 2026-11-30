# SPEC amendment: close-surfaces-ignored-members

Pairs `close-surfaces-ignored-members`. The close-surface roster's second source, which exists so an undeclared capture surface reds instead of going missing, reads only the workflow-directory files that exist. A member the ignore file names before any run writes it has no row, so it owes no declaration until its first write, and from then every commit reds over a surface nobody wrote into the commit that added it. This amendment adds the ignore file's literal lines as a third input to source 2, so the commit declaring the member is the one that reds.

**What the tree does today**, each bullet with the probe that settled it:

- Source 2 walks the workflow directory's entries, skips any that is not a file or that is a declared log's drain companion, and keeps the ones `git check-ignore -q` matches (`native/src/emit/close_surfaces.rs`, `derive_fault`). If the directory is absent, source 2 adds nothing.
- `git check-ignore` decides a path that does not exist. It exits 0 on `.workflow/prior-art-hits.log`, which is absent from disk here and ignored by a literal line (`git check-ignore -q .workflow/prior-art-hits.log; echo $?`).
- This repo's ignore lines under the workflow directory are six literal paths and two drain globs (`.gitignore:37`–`53`). All six literal paths are declared rows, and two of them read `absent` (`--emit close-surfaces`). There is no `.gitignore` inside the workflow directory. So the fix moves no row of this repo's roster.
- Assertion A reds an `(undeclared)` row whatever its state. The sentence "The gate **never reds on `absent`**" (§check-close-surfaces) was written about declared rows, and it reads as broader than that.

## What changes

### (1) Source 2 reads the ignore file's literal lines {design-bearing} {user-facing: a consumer adding a workflow-directory ignore line with no `close-surface:` declaration meets the undeclared-surface red at that commit, before any run writes the file}

**Not yet applied** — lifecycle-kit/SPEC.md §The close-surface roster, the derivation paragraph. After "every **gitignored member of the workflow directory**, capture-tier and therefore close-inbound by definition (gate-sdk/SPEC.md §The workflow directory)" it adds:

> A member counts **whether or not it is written yet**. Each `.gitignore` on the workflow directory's path, from the base down to the directory itself, contributes its **literal lines**. A literal line has no glob character (`*`, `?`, `[`), no `\`, no leading `!` and no trailing `/`, and is not a comment or blank. It is read relative to its own file's directory, with a leading `/` stripped. It yields a candidate when it names a direct member of the workflow directory: it contains a `/` and resolves to one, or its file is the workflow directory's own and it is a bare name. A candidate joins the existing files, deduplicated and less drain companions, and is kept on the same `git check-ignore` verdict, which decides a path that does not exist and so honours a later negation. The ignore line is a tracked fact CI sees as well, so an undeclared member reds at the commit that declares it ignored, not at the first commit after a run writes it.

**Not yet applied** — the same section, beside its `forced=` honest limit, gains a second limit naming the gaps this leaves, stated once:

> **What the literal read misses.** A glob line is no member until a file matches it, since a pattern names no path, and this repo's drain-companion globs are exactly that class. A bare name in an ignore file above the workflow directory matches at any depth, so it is read as no member. So are the per-clone excludes (`.git/info/exclude`, `core.excludesFile`), which no other clone sees. Each of these is caught by the existing-file read once a run writes the member, as before.

`native/src/emit/close_surfaces.rs`, `derive_fault`: the candidate set is the workflow directory's files plus the literal-line candidates. The directory-exists guard moves onto the listing alone, and the per-path `git check-ignore -q` loop and the `(undeclared)` row are unchanged. An unreadable ignore file is the arm's existing exit-3 input fault.

### (2) The absent-state sentence is scoped {mechanical}

**Not yet applied** — §check-close-surfaces' "The gate **never reds on `absent`**: …" becomes:

> The gate **never reds on `absent` alone**: a declared capture-tier surface is gitignored and legitimately absent in CI and a fresh clone, so its absence is a closing session's finding, never a tree violation. An undeclared row reds under assertion A whatever its state, an unwritten one read off an ignore line included, because what it lacks is the declaration, not the file.

### (3) The sandbox case {mechanical}

**Not yet applied** — `gate-tests/check-close-surfaces.test.sh` gains a scenario, and §check-close-surfaces' list of what the script covers names it. In a sandbox repo, a `.gitignore` line naming a workflow-directory member with no file on disk and no declaration reds assertion A, and the row reads `absent` and `ignored`. With a declaration carrying a rotating reclaim, the same tree is green. Two more lines are read as no candidate, which pins the literal-line filter: a glob line, and a bare name in the root ignore file.

## Producers and consumers

- **The candidate rows.** Producer: the `close-surfaces` emit arm's source 2 (delta 1), reading the ignore files the consumer writes. Consumers: `check-close-surfaces`, which calls the derivation in process and reds an `(undeclared)` row (delta 2), and close's inbound-triage sweep, which reads the emitted roster and takes an `absent` declared row as a finding, as it does today. There is no new state or knob. The ignore files are read at the single derivation transition.
- **Point 2, roster-holding readers.** The two smoke scenarios that plant a workflow-directory ignore line. `native/src/emit/installer_smoke/carry.rs` writes the file with its line and expects the undeclared red, which the candidate read reaches too. `guard-kit/smoke/install.sh` appends four lines, two literal ones guard-kit declares and two drain globs. Roster probe: `git grep -n -E "\.workflow/[^ ]*" -- '*/smoke/*' native/src/emit/installer_smoke`.
- **Point 5, narrowing.** A consumer with an undeclared literal ignore line under its workflow directory reds on upgrade. That is the gap closing, and the remedy is the declaration the red's help line already names. This repo has none (the opening probe).
- **Point 6, every member.** Every ignore file on the workflow directory's path, and every literal line in it, is a source. The honest limit names the members the read cannot see.

## Existing sections updated

Roster probe: `grep -n "absent\|source 2\|second source" lifecycle-kit/SPEC.md`, over §The close-surface roster, §The close-surfaces emit arm and §check-close-surfaces.

- lifecycle-kit/SPEC.md §The close-surface roster — the candidate read and its honest limit (delta 1).
- lifecycle-kit/SPEC.md §check-close-surfaces — the absent-state sentence and the sandbox coverage list (deltas 2 and 3).
- lifecycle-kit/SPEC.md §The close-surfaces emit arm — unchanged: its row grammar already reads an unwritten row as `absent` and `ignored`. <!-- update-target-exempt: row grammar already covers the unwritten row -->
- native/src/emit/close_surfaces.rs — the candidate set (delta 1).
- lifecycle-kit/gate-tests/check-close-surfaces.test.sh — the scenario (delta 3).
- docs/lifecycle-kit/SPEC.md — the generated mirror (all deltas).

## Retired spellings

- None — the one rewritten sentence is scoped, not retired, and no other surface quotes it.

## Definition of Done

- [ ] **Causal completeness** — every point of canon-kit/SPEC.md §The causal-completeness check holds for each new state, event, interface and obligation.
- [ ] **Instruction surfaces: instruction only** — the red's help line names the declaration, never the grounds.
- [ ] **Merged with no information lost** — each addition re-phrases the canonical-spec text it refines rather than appending to it.
- [ ] **Amendment deleted** — this file removed on merge (`ls lifecycle-kit/SPEC-*.md`).
- [ ] **Removals propagated** — `## Retired spellings` holds.
- [ ] **Deployed and run** — `--emit close-surfaces` over this repo prints the roster unchanged. The sandbox scenario passes under `--run-gate-tests`, and the lifecycle-kit and guard-kit smokes pass.
- [ ] **Entry moved** — `close-surfaces-ignored-members` moves to Done before the drain stage.
- [ ] **Gaps filed** — cross-component gaps discovered during the work filed as debt tasks (a build-time causal gap is resolved that session, not deferred).
