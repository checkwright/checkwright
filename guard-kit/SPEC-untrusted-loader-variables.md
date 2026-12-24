# SPEC amendment: a loader variable naming a download is refused ahead of a handler

Amends **guard-kit/SPEC.md** §The generic ruleset for queue entry `untrusted-loader-variables`, so that `cp` or `ls` cannot be made to load a downloaded library, or to resolve to a downloaded program, by a variable set in front of it.

**Stage decisions:**

- **The gap is narrower than the entry states.** Asked through §guard-verdict, `LD_PRELOAD=<bundle path> make`, the bare assignment, `export`, `declare` and an `env` prefix are all refused today, because each segment's program is a reader and the assignment is one of its words. Only a segment led by a handler passes. The verdict therefore moves for handlers alone.
- **The variables are a kit table, not a knob.** Which variables a loader or a shell reads is a fact about the platform. The policy half, what counts as a download and which programs are handlers, already has its knobs.
- **`PATH` is judged by its elements.** Setting `PATH` in front of a command is ordinary work, so the assignment alone means nothing. The rule fires only where one element is a bundle path.
- **`ENV` is left out.** Only an interactive shell reads it, and it is a common name for an application's own setting.
- **The names come from the platforms' manuals, read 2026-12-24:** ld.so(8) and bash(1) on a Linux host, and the published dyld(1) manual and zsh startup-file page. No macOS host was at hand to run the `DYLD_` half.

## What changes

### (1) A loader variable's value is read ahead of the program {design-bearing} {user-facing: lead decision, 2026-12-24, for the tightening, held to the untrusted-directory risk}

§The generic ruleset, rule `untrusted_bundle_read`, gains after the option table's bullets (**Not yet applied**):

> **A loader variable** is one the loader or a shell reads before any program's own code runs, so it reaches a handler as it reaches a reader. The rule reads one where a leading assignment of the segment sets it, whatever the segment's program is, and fires when an element of its value is a bundle path:
>
> | variables | the value |
> | --- | --- |
> | `LD_PRELOAD`, `LD_AUDIT`, `DYLD_INSERT_LIBRARIES` | libraries, apart by `:`, and by a blank in `LD_PRELOAD` |
> | `PATH`, `LD_LIBRARY_PATH`, `DYLD_LIBRARY_PATH`, `DYLD_FALLBACK_LIBRARY_PATH`, `DYLD_VERSIONED_LIBRARY_PATH`, `DYLD_FRAMEWORK_PATH`, `DYLD_FALLBACK_FRAMEWORK_PATH`, `DYLD_VERSIONED_FRAMEWORK_PATH` | directories, apart by `:`, and by `;` in `LD_LIBRARY_PATH` |
> | `BASH_ENV`, `ZDOTDIR` | one file, and one directory |
>
> - An element's position in the list does not matter, since a name the earlier directories lack is resolved in a later one.
> - An empty element of a directory list that holds another element is the working directory. An empty value names nothing.
> - A library with no `/` is searched for by the loader and is not read as a path.
> - An element holding an expansion names nothing here.
>
> So `PATH=/opt/tool/bin:/usr/bin ls` passes, and the same call with a directory under an untrusted root in the list is refused.

The read sits in the bash arm ahead of the program's own judgement, over the words the option table's variables are read from. It covers a wrapper between the assignment and the program, and a segment whose program is `find` or `xargs`.

**What moves from allow to block.** One shape does: a listed variable leads the segment, one of its elements is a bundle path, and the segment's program is a handler. Examples are `LD_PRELOAD=<bundle path> cp a b`, `PATH=<bundle directory>:/usr/bin ls` and `BASH_ENV=<bundle path> timeout 5 ls`. The same holds ahead of `find`, of `xargs <handler>` and of a consumer's own listed wrapper. Nothing else moves:

- A reader so led is refused today and stays refused.
- A variable off the table, ahead of a handler, passes as today.
- A value without a bundle path is never refused by this read.
- Under an empty handler roster every program is a reader, so nothing moves.

### (2) The block names the variable {mechanical} {user-facing: lead decision, 2026-12-24, as delta 1}

The block's paragraph gains (**Not yet applied**): "For a loader variable it names the variable and the program it stands ahead of, and does not call that program a reader." In `native/src/guard/untrusted.rs` that is one more `Carrier` value and its sentence, `It is loaded through '<variable>', ahead of '<program>'.` A reader led by such a variable gets this sentence in place of `judged a reader`, with the same verdict.

### (3) The honest limit narrows {mechanical}

In the option table's honest limits, the item naming `LD_PRELOAD` and `PATH` reads (**Not yet applied**): "a variable the call does not set, held by the session's environment or set by a file the call sources, and a variable neither table names, such as an interpreter's own module path ahead of a listed wrapper;".

The PowerShell arm's sentence "Its variables are not read" covers the loader table too and stands.

### (4) Cases and the declaration {mechanical}

- `guard-kit/guard-tests/cases.tsv`, in the rule's block.
  - Blocking: `LD_PRELOAD` ahead of `cp`; `PATH` ahead of `ls` with the bundle directory first and last; `PATH+=`; `LD_LIBRARY_PATH` with a `;`; `BASH_ENV` ahead of `timeout 5 ls`; a listed variable ahead of `find` and of `xargs ls`.
  - Passing: `PATH=/usr/bin ls`; an empty `LD_PRELOAD`; `FOO=<bundle path> ls`.
  - Controls that block today: `LD_PRELOAD` ahead of `make`, and `export PATH=<bundle directory>`.
- In-crate tests hold the element read: each separator, an empty element against an empty value, a library with and without a `/`, an element holding an expansion, and a relative directory from a working directory under a root.
- `.workflow/release-declarations.md` gains, in the building commit (§upgrade-smoke), a tightened-gates bullet carrying delta 1's allow-to-block paragraph and the remedy: drop the element, or run the program in the isolated environment. The sibling entry `xargs-find-old-read` edits the same source file and owes its own block-to-allow bullet. The two moves go opposite ways, so each keeps its own bullet, whichever lands first.

## Producers and consumers

- **The table.** Producer: the crate, beside the option table's rows. Consumer: the bash arm of rule `untrusted_bundle_read` alone.
- **The red.** Producer: a Bash call the shell guard judges. Consumer: the session, which reads the variable's name and the remedy.
- **Reader roster.** From `grep -rln` over the tree for `untrusted_bundle_read`, and for `LD_PRELOAD`, `DYLD_` and `BASH_ENV`, which finds this SPEC, its mirror and the queue.
- **Red condition.** Observed through §guard-verdict: `LD_PRELOAD=<bundle path> cp a b`, `PATH=/usr/bin:<bundle directory> ls` and `BASH_ENV=<bundle path> timeout 5 ls` each fall through today.

## Existing sections updated

- `guard-kit/SPEC.md` §The generic ruleset — the table and its bullets (delta 1), the block's paragraph (delta 2) and the honest limit (delta 3).
- `guard-kit/SPEC.md` §Testing — the sentence on the rule's block of cases (delta 4).
- `native/src/guard/untrusted.rs` — the table, the element read, the carrier with its message, and tests (deltas 1, 2 and 4).
- `native/src/guard/rules/bundle.rs` — the read ahead of `judge` (delta 1).
- `guard-kit/guard-tests/cases.tsv` — the rows (delta 4).
- `.workflow/release-declarations.md` — the bullet (delta 4).
- `.workflow/surface-ceiling.txt` — a re-stamp where the SPEC outgrows its ceiling (delta 1).
- `docs/` — the SPEC's mirror, regenerated by the command its freshness gate prints (deltas 1, 2 and 3).

## Retired spellings

- None — the table and the carrier are new, and the honest limit is re-phrased in place.

## Definition of Done

- [ ] **Causal completeness** — every point of canon-kit/SPEC.md §The causal-completeness check holds for the table and its read.
- [ ] **Merged with no information lost** — the honest limit and the block's paragraph are re-phrased in place, none appended beside the text it corrects.
- [ ] **Nothing else moves** — every row of `cases.tsv` that stood before keeps its verdict under this change.
- [ ] **Behaviour pinned** — every case of delta 4 passes.
- [ ] **Declared** — the allow-to-block bullet lands in the building commit.
- [ ] **Entry moved** — `untrusted-loader-variables` moved to Done in a stage before the drain stage.
- [ ] **Amendment deleted** — this file removed on merge (`ls guard-kit/SPEC-*.md`).
- [ ] **Removals propagated** — no spelling retired.
- [ ] **Gaps filed** — cross-component gaps found during the work filed through `--emit file-gap`.
