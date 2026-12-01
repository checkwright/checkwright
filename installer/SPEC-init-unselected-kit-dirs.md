# SPEC amendment: init-unselected-kit-dirs

Pairs `init-unselected-kit-dirs`. On a tree vendored by hand, a kit directory the profile and `--with-kit` leave out stays on disk outside `GATE_SDK_KIT_DIRS`, so each of its gates a kept registry lists is the runner's unresolved red at the next battery, and neither `init --dry-run` nor the run names the directory. installer/SPEC.md §Moving onto the installer tells the adopter to select every hand-vendored kit, and nothing checks it. This amendment has `init` and its dry run name each such directory with the flag that selects it, as a note rather than a refusal.

**What the tree does today**, each bullet with the probe that settled it:

- The vendored kit set is the profile's, plus each `--with-kit`, less each `--without-kit`, and it alone is declared in `GATE_SDK_KIT_DIRS` (installer/SPEC.md §Selecting kits and gates, the composition; `grep -n 'pub fn kit_set' -A20 native/src/installer/selection.rs`).
- A kit removed on a re-run leaves its files on disk and on the roster, since `init` never deletes (installer/SPEC.md §Selecting kits and gates, the closing paragraph).
- Nothing in `init` reads a toplevel directory against the payload's kit roster outside the selected set (`grep -rn 'payload_kits' native/src/installer`, whose callers read the roster for the help, the selection's refusals, an unlisted member's kit, the toolchain audience and the source-tree mark, never a directory of the consumer's against the selected set).
- A member the registry lists that resolves nowhere is the runner's unresolved red (gate-sdk/SPEC.md §Layout and configuration).
- The dry run and the run report kept files under a heading of their own, each line indented, closed by a `help:` line (`grep -n 'init did not write were kept' -A4 native/src/installer/init.rs`).

## What changes

### (1) The note {design-bearing} {user-facing: the entry's deliverable — `init` and its dry run name each kit directory on disk the selection leaves out, with the flag that selects it}

**Not yet applied** — installer/SPEC.md §Selecting kits and gates' closing paragraph, after "since `init` never deletes (§The manifest).", gains:

> **A kit directory outside the selection is named.** A toplevel directory that the payload's kit roster names, that is on disk, and that the selected kit set leaves out is listed by `init` and by its `--dry-run` plan, under the heading `<n> kit director(y|ies) on disk outside the selection:`. Each line is `  <kit>/`, with ` (removed by --without-kit)` where the recorded selection carries that removal, and a `help:` line closes the list: select one with `--with-kit <kit>`, or remove it with `git rm -r <kit>`, since `init` never deletes. It is a note: the run proceeds and its exit is unchanged.

The grounds, as a bullet list under the paragraph:

- **Why a note, not a refusal.** A narrowing re-run and a `--without-kit` leave the directory on purpose, and a refusal would block both until the adopter deleted files `init` itself vendored. The note names the state and its two remedies, and the battery's unresolved red stays the enforcement.
- **Why the payload's roster.** A directory is read as a kit by its name in the package the run installs from, the one roster that needs no tree predicate, so a consumer directory of another name is never named.

### (2) The move onto the installer {mechanical}

**Not yet applied** — installer/SPEC.md §Moving onto the installer, step 1: "A kit directory the selection leaves out stays on disk outside `GATE_SDK_KIT_DIRS`, so each of its gates your registry lists is the runner's unresolved red" gains "; the `--dry-run` of step 2 names each such directory and the flag that selects it". Step 2's list of what the dry run names gains "each kit directory the selection leaves out".

### (3) The case {design-bearing}

**Not yet applied** — installer/SPEC.md §The consumer smoke's selection arm: before the `--no-selection` re-run, a `--no-selection --dry-run` must name the added kit's directory under the note's heading with `--with-kit <kit>` on its help line, and the re-run must print the same. The arm's first `init`, whose selection carries the added kit, must print no such heading. Each is a named failure.

## Producers and consumers

- **The note.** Producer: `init`'s plan, after the kit set resolves, over the payload's kit roster and the toplevel (delta 1). The enabling configuration is a directory on disk under a kit name the selected set leaves out, which a hand-vendored tree, a narrowing re-run and a `--without-kit` each produce. Consumers: the adopter reading the run or the plan, §Moving onto the installer's steps (delta 2), and the selection arm (delta 3).
- **Point 2, roster-holding readers.** The selection section's closing paragraph and §Moving onto the installer's steps 1 and 2 (deltas 1 and 2). Roster probe: `git grep -n -i -e 'leaves out stays on disk' -e 'its files stay on disk' -e 'names each file .init. never wrote' -- ':!docs/posts'`.
- **Point 5, narrowing.** None: the note adds output and refuses nothing, and no smoke arm reads `init`'s output for the absence of an unknown heading (`grep -rn 'outside the selection' native/src/emit/installer_smoke`, empty before build).
- **Point 6, every member.** The note ranges over every payload kit outside the selected set on every run reaching the plan, `init` and `update` under every flag, `--personal` and `--dry-run` included. `--user` vendors no kit and is outside the range.

## Existing sections updated

Roster probe: `git grep -n -l -i -e 'leaves out stays on disk' -e 'its files stay on disk'` over the tracked tree, less `docs/posts/`.

- `installer/SPEC.md` §Selecting kits and gates — the note and its grounds (delta 1).
- `installer/SPEC.md` §Moving onto the installer — steps 1 and 2 (delta 2).
- `installer/SPEC.md` §The consumer smoke — the selection arm (delta 3).
- `native/src/installer/init.rs` — the note in the plan and the run (delta 1).
- `native/src/emit/installer_smoke/` — the selection arm's assertions (delta 3).
- `docs/installer/SPEC.md` — the generated mirror (all deltas).

## Retired spellings

- None — the change adds a note and retires no name.

## Definition of Done

- [ ] **Causal completeness** — every point of canon-kit/SPEC.md §The causal-completeness check holds for each new state, event, interface and obligation.
- [ ] **Instruction surfaces: instruction only** — the note's help carries the remedies, never the grounds.
- [ ] **Merged with no information lost** — each addition re-phrases the canonical-spec text it refines rather than appending to it.
- [ ] **Amendment deleted** — this file removed on merge (`ls installer/SPEC-*.md`).
- [ ] **Removals propagated** — `## Retired spellings` holds.
- [ ] **Deployed and run** — the consumer smoke's selection arm green on its legs, and a packed `init --dry-run` in a scratch consumer holding a kit directory the profile leaves out names it.
- [ ] **Entry moved** — `init-unselected-kit-dirs` moves to Done before the drain stage.
- [ ] **Gaps filed** — cross-component gaps discovered during the work filed as debt tasks (a build-time causal gap is resolved that session, not deferred).
