# SPEC amendment: confined writes judged where they land

Amends **guard-kit/SPEC.md** §The declared confinement root, §guard-verdict, §The rule roster and §Layout and configuration, for queue entries `confined-write-follows-links`, `confinement-reach-selector` and `verdict-child-declared-root`, so that a confined child's file write is judged on where it lands, a consumer can hold a child to its own root, and the verdict arm answers for such a child.

**Stage decisions:**

- **One helper, two callers.** The resolution of delta 1 is one function in `native/src/guard/host.rs`. The hook on the file tools takes it here. The shell rule takes it in [guard-simplification](../TASK-QUEUE.md#guard-simplification), which rewrites that rule, and not in this unit.
- **A spelled and a resolved root both count as inside.** The entry has a write refused where either path lies in the main checkout outside the own root. Read bare, that refuses a child whose root is spelled through a link, `/tmp` on macOS among them. So the own root and each scratch member are held under both spellings, and a path under either is inside.
- **The reach selector takes no part in the shell rule**, as the entry rules.

## What changes

### (1) A write is judged on its spelled path and on where it lands {mechanical} {user-facing: lead decision, 2026-12-30}

In guard-kit/SPEC.md §The declared confinement root, the paragraph on `write-confinement-guard` gains, after the sentence on how the path is resolved (**Not yet applied**):

> The member judges two paths. The **spelled path** is the tool's path with `..` folded. The **landing path** is the spelled path with every link followed: its deepest existing ancestor is resolved on disk and the rest is appended. A last component that is itself a link is followed by its text, whether or not its target exists, for at most 40 links; past that the write is refused. The own root and each scratch member are held both as spelled and as resolved, and a path under either is inside them. The write is refused where the spelled path or the landing path lies in the main checkout, outside the own root and the scratch members. The refusal names the landing path where it differs from the spelled one.

The sentence *The test is lexical, so a symlink reaches past it, as it does for the shell rule* becomes (**Not yet applied**):

> The disk is read before the write runs, so a link made or moved in between is not seen.

- **Fields:** the landing path is read by the member's test and by its message.
- **Failure:** a component that cannot be read for a reason other than absence leaves the landing path unknown, and the spelled path alone decides, which is today's test.
- **Cases**, in guard-kit/gate-tests/write-confinement-guard.test.sh: a linked directory of the child's worktree that points into the main checkout is refused; a linked file is refused; a dangling link into the main checkout is refused; a link from the worktree to a scratch member passes; a root declared through a link passes a write under its resolved spelling; an undeclared child of a linked worktree meets the first case alike.

### (2) A selector for the reach {mechanical} {user-facing: lead decision, 2026-12-30}

guard-kit/SPEC.md §The declared confinement root gains, after the three sources of the roots (**Not yet applied**):

> **How far a declared child is held** is `GUARD_KIT_CONFINEMENT_REACH`:
>
> - **`main-checkout`**, the default, refuses a write into the main checkout alone, as above.
> - **`own-root`** refuses every write whose landing path is outside the child's own root and the `GUARD_KIT_SCRATCH_DIRS` members, a sibling worktree and the system temp dir included. A member may be absolute, so a report path outside the root is named there. A malformed declaration leaves no own root, so the scratch members are all that stays open.
>
> The selector reaches a child that declares a root, well or badly. An undeclared child of a linked worktree and an unread declaration keep the first reach, since neither named a root to be held to. It rules the file tools alone: rule `worktree_confinement` holds the main checkout whatever it says.

guard-kit/SPEC.md §Layout and configuration gains the knob's bullet beside `GUARD_KIT_UNREAD_ROOT` (**Not yet applied**):

> - `GUARD_KIT_CONFINEMENT_REACH` — how far the file tools hold a child that declares a root (§The declared confinement root), `main-checkout` or `own-root`; default `main-checkout`, and an empty value takes the default. The validator refuses any other value. A selector because the harness's own setting on writes outside its directories is one for the whole session, and whether a dispatched child is held closer is a calibration.

- The member reads the knob only where a declaration was read, so a fault in it never stops the repair of a knob file by an undeclared session. A refused read declines with an advise naming it, as the other two knobs' do.
- **Cases:** under `own-root`, a write to a sibling worktree, one beside the root and one to the system temp dir are refused, and one under an absolute scratch member passes; under the default the first three pass; a malformed declaration under `own-root` refuses a write outside the main checkout.

### (3) The verdict arm asks as a child under a declared root {mechanical} {user-facing: lead decision, 2026-12-30}

In guard-kit/SPEC.md §guard-verdict, the usage line reads `[--child [--confinement-root <path>]]`, and the sentence on `--child` becomes (**Not yet applied**):

> **`--child` sends the payload with a child id**, and the answer is the one a dispatched session with no declared root meets. **`--confinement-root <path>`**, taken only beside `--child`, makes that child declare `<path>`. The arm writes a transcript of one user record, holding the line `confinement-root: <path>`, under its own scratch, points the payload at it by the route the guard reads (§The declared confinement root), and removes it once the child process exits. The value takes the command's substitutions and is otherwise written as given, so a relative one asks what a malformed declaration meets. Without `--child` the payload names none and the answer is the main session's.

A `--confinement-root` with no value or with no `--child` joins the usage errors at exit 2. The payload builder shared with `--run-guard-tests` takes the root as a field, which that arm leaves empty until [guard-simplification](../TASK-QUEUE.md#guard-simplification)'s table fills it.

- **Cases**, in guard-kit/gate-tests/guard-verdict.test.sh: a redirect into the main checkout by a child declared to a linked worktree answers `block`; the same redirect under its own root does not; `--confinement-root` without `--child` exits 2; the arm leaves no transcript behind.

### (4) The roster names both checkouts {mechanical}

In guard-kit/SPEC.md §The rule roster, rule `worktree_confinement`'s first paragraph takes, for a declared root, the main working tree of the repository holding the working directory alone. It reads instead (**Not yet applied**): the main checkouts are those §The declared confinement root gives. The rule's text says no more on them, since that section owns the roots and the code already takes them from it.

## Producers and consumers

- **The landing path:** produced by the helper in `native/src/guard/host.rs` on each file-tool call the member judges, consumed by the member's test and message.
- **`GUARD_KIT_CONFINEMENT_REACH`:** set in a consumer's knob file, read by `native/src/hook/write_confinement.rs`. Its roster-holding readers are the knob table `native/src/knobs/guard_kit.rs`, the template `guard-kit/templates/guard-config.knobs`, and the generated hook page that lists the member's knobs, which `check-hook-knobs-fresh` holds.
- **`--confinement-root`:** passed by a person or by the replay of `guard-simplification`, consumed by `native/src/guard/confinement.rs` through the payload's transcript path. The arm's usage text and guard-kit/SPEC.md §guard-verdict are its two rosters.
- **No corpus narrows and no member is obliged.**

## Existing sections updated

From a search of tracked files outside docs/posts/ for `write-confinement-guard`, `--guard-verdict` and `The test is lexical`:

- `guard-kit/SPEC.md` §The declared confinement root (deltas 1, 2), §guard-verdict (delta 3), §The rule roster (delta 4), §Layout and configuration (delta 2).
- `guard-kit/README.md` and `guard-kit/templates/guard-config.knobs` — the new selector, one line each (delta 2).
- `docs/guard-kit/` and `docs/hooks/` — generated mirrors, refreshed by their own commands (all deltas).
- `.workflow/release-declarations.md` — a Knob changes bullet for the selector (delta 2), and Behavior changes bullets: a write through a link into the main checkout is refused, and the verdict arm's new flag (deltas 1, 3).

## Retired spellings

- None — nothing is renamed or removed; a limit narrows and a selector and a flag are added.

## Definition of Done

- [ ] **Causal completeness** — every point of SPEC §The causal-completeness check holds for each new state, event, interface and obligation.
- [ ] **Instruction surfaces: instruction only** — replacement text for a template, agent definition or shim carries no grounds; a delta places them (the Content-tiering / SSOT rule).
- [ ] **Merged with no information lost** — each addition re-phrases the canonical-spec text it refines rather than appending to it; the merged spec reads as one document a reader who never saw the amendment can use alone.
- [ ] **Amendment deleted** — this file removed on merge; none remain for the component (`ls <component>/SPEC-*.md`).
- [ ] **Removals propagated** — every name this change retired is declared in `## Retired spellings` above, and `check-amendment-retired-spelling` runs each declaration against the whole tracked tree, not against the specs alone.
- [ ] **Gaps filed** — cross-component gaps discovered during the work filed as debt tasks (a build-time causal gap is resolved that session, not deferred).
