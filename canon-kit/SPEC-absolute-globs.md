# SPEC amendment: absolute-globs

Pairs `canon-glob-absolute-paths`. A glob knob's value is joined under the repository root before it is expanded, so an absolute glob matches nothing. The gate then passes as having nothing to read, and the consumer believes files are governed that no gate reads. An adopter whose always-loaded instruction files live untracked outside any repository symlinks each one into the root for that reason. This amendment expands an absolute glob where it points. The choice is made once, in the shared expansion, so every glob knob of every kit takes it, canon-kit's among them.

**What the tree does today**, each bullet with the probe that settled it:

- `glob_files_pruned` in `native/src/walk.rs` splits each glob on `/`, drops the empty components and expands the rest from `root`, so `/abs/dir/*.md` expands as `<root>/abs/dir/*.md`. `glob_corpus` and `glob_files` both call it, and about forty modules call those (`git grep -n -e glob_corpus -e glob_files_pruned -e 'glob_files(' -- native/src`).
- `glob_entries`, the expansion `check-memory-off` reads, already anchors a glob opening with `/` at the filesystem root, and `CONTEXT_KIT_SURFACES` takes an absolute path.
- The canon gates relativize a hit through `walk::rel_under`, and keep the full spelling where it answers none (`expand` in `native/src/gates/duplicate_text.rs`). No caller of the expansion unwraps a hit's strip under the root outside `walk.rs`' own tests (a grep of the callers for `strip_prefix(` beside `unwrap()` or `expect(`).
- `walk::path_root` reads a path's root, answering in both dialects: `Some("")` for `/`, `\` and a UNC prefix, and `Some("C:")` for a drive. `walk::host_absolute` asks the host's own question instead, which gate-sdk/SPEC.md §The crate's crosser holds for a value opened as given.
- gate-sdk/SPEC.md §The port-candidate criteria commits the glob semantics once for every port, and canon-kit/SPEC.md §Layout and configuration's glob-array rule points every canon glob knob at `walk::glob_files`.
- The verdict key's honest limit already names an untracked file a member reads as outside `treeId` (gate-sdk/SPEC.md §run-gates).

## What changes

### (1) An absolute glob expands where it points {design-bearing} {user-facing: the entry's choice between expanding and refusing, settled as expanding, in the shared walk, so every kit's glob knob takes it}

**Not yet applied** — gate-sdk/SPEC.md §The port-candidate criteria's paragraph *Glob semantics, committed once here* gains, after its globstar sentence:

> **An absolute glob is expanded from its own root**, a glob `walk::host_absolute` answers for, and a relative one from the walk's root. A glob knob may so name files outside the repository, as a path knob may. A hit outside the walk's root keeps its absolute spelling wherever a reader would print a root-relative one. The prune set and the scratch directory's prune bound its `**` as they bound a relative glob's.
>
> - **Why expand rather than refuse.** The consumer's files are where they are, and a gate exists to read them. A refusal would only force the symlink this replaces.
> - **Honest limit, the host.** An absolute path names one host's files. Written in a tracked knob file, it matches nothing on another host, a clean pass over no files. It belongs in the gitignored `.local` overlay (§The knob file), where only the host it names reads it.
> - **Behaviour, the leading slash.** A glob opening with `/` names the filesystem root, never the repository's. A spelling that once relied on the slash being dropped, `/docs/**` for the repository's `docs/`, matches nothing and passes clean, so it drops the slash. Which root a glob names never depends on whether a directory exists.
> - **Honest limit, the triggers.** A file outside the tree is in no commit, so editing it stages nothing, and a selective run never selects its gate for that edit. It is also outside `treeId`, an untracked file in the verdict key's honest limit (§run-gates). A full `--run` reads it as it stands.

canon-kit/SPEC.md §Layout and configuration's glob-array rule gains a sentence after its first:

> An absolute member expands from its own root (gate-sdk/SPEC.md §The port-candidate criteria), so a canon glob knob can govern a file outside the repository.

### (2) The walk {mechanical}

**Not yet applied** — `glob_files_pruned` asks `walk::host_absolute` of each glob. Where it holds, the expansion splits the root off with `walk::path_root`, starts from that root and takes the components after it. The `Descent` is built per glob root rather than once per call, so the scratch directory's prune bounds an absolute glob's `**` as it bounds a relative one's (gate-sdk/SPEC.md §Layout and configuration, on the resolved directory). A relative glob's expansion is as today.

### (3) The cases {mechanical}

**Not yet applied** — `walk.rs`' unit tests gain an absolute glob into a temporary directory outside the walk's root, which matches its files, with a `**` member pruned by the prune set. The temporary directory's own path is drive-rooted on Windows, so the same test exercises the drive root on that leg. `gate-tests/check-duplicate-text.test.sh` and `check-command-liveness.test.sh` each gain a case whose corpus sits in a scratch directory outside the fixture root, named by an absolute glob in an exported knob: a red one, asserting the finding names the absolute path, and a green one. The arms' code does not change, so their fixture pairs keep their content.

## Producers and consumers

- **An absolute glob.** Producer: the consumer's knob, typically its overlay (delta 1). Consumers: every reader of `glob_files`, `glob_files_pruned` and `glob_corpus` (delta 2).
- **A hit's absolute spelling.** Producer: the walk (delta 2). Consumers: each reader's finding text and sort, through `rel_under`'s fallback.
- **Point 2, roster-holding readers.** The knob bullets that spell a glob's anchor as repo-root-relative. Probe: `git grep -n 'repo-root-relative glob' -- canon-kit queue-kit` and the first bullet above.
- **Point 5, narrowing.** One glob shape narrows. `glob_files_pruned` drops empty components today, so a leading-slash glob such as `/docs/**` is repo-anchored and matches the repository's `docs/`. After the change it reads the filesystem root and matches nothing, a clean pass over no files, and a spelling that asks for the repository's directory must drop its slash. A directory-existence fallback, by which the meaning would depend on the host's tree, is refused. No tracked `*.knobs` file of this repo carries one. Every other change widens: a glob that matched nothing now reads files, so a gate may report findings it could not before. That is the fix.

## Existing sections updated

Roster probe: as the first bullet above, over the tracked tree.

- `gate-sdk/SPEC.md` §The port-candidate criteria — the sentence and its bullets (delta 1).
- `canon-kit/SPEC.md` §Layout and configuration — the glob-array rule's sentence (delta 1), and the three knob bullets spelling their globs `repo-root-relative` (`CANON_KIT_SEAM_SURFACE_GLOBS`, `CANON_KIT_PROSE_TELL_GLOBS`, `CANON_KIT_PROSE_TELL_ABSENCE_GLOBS`), which read `repo-root-relative or absolute` (delta 1).
- `queue-kit/SPEC.md` §Layout and configuration — the two surface-glob bullets spelling `repo-root-relative` read `repo-root-relative or absolute` (delta 1).
- `native/src/walk.rs` — the anchor and its unit tests (deltas 2 and 3).
- `canon-kit/gate-tests/check-duplicate-text.test.sh` and `canon-kit/gate-tests/check-command-liveness.test.sh` — the cases (delta 3).
- `.workflow/release-declarations.md` — a behaviour-change bullet: an absolute glob in any glob knob now expands (delta 1), and a second naming the narrowing, a leading-slash glob in an adopter's knobs changing meaning from repo-anchored to the filesystem root, which the adopter reconciles by dropping the slash (delta 2).
- `docs/gate-sdk/SPEC.md`, `docs/canon-kit/SPEC.md` and `docs/queue-kit/SPEC.md` — the generated mirrors (all deltas).

## Retired spellings

- None — no name changes, and a relative glob expands as today.

## Definition of Done

- [ ] **Causal completeness** — every point of canon-kit/SPEC.md §The causal-completeness check holds for each new state, event, interface and obligation.
- [ ] **Instruction surfaces: instruction only** — no new message.
- [ ] **Merged with no information lost** — the glob paragraph gains a sentence and bullets, not a restatement.
- [ ] **Amendment deleted** — this file removed on merge (`ls canon-kit/SPEC-*.md`).
- [ ] **Removals propagated** — `## Retired spellings` holds.
- [ ] **Hosted legs read** — the walk's unit test green on the hosted Windows leg of the build-end push, which validate reads.
- [ ] **Entry moved** — `canon-glob-absolute-paths` moves to Done before the drain stage, once the hosted legs read green.
- [ ] **Gaps filed** — cross-component gaps discovered during the work filed as debt tasks (a build-time causal gap is resolved that session, not deferred).
