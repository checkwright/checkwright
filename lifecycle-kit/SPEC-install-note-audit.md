# SPEC amendment — a shipped audit class reads install and upgrade notes

A note that tells a reader to edit or count across their own tree can be wrong in a way no check sees. A step renames every hit of a retired name and then asks for a count of 0. The reader's tree vendors the tool, whose source names the retired name, and the note's own first step left backups holding it. The rename damages the vendored copy, or the count never reaches 0. A skip condition fails the other way: a note says *no hits, skip to the end*, and the jump passes a step the hits had nothing to do with. Adopters have met both.

**A judged class, not a gate (stage decision, not a ruling).** The subject is a shell recipe written in prose. Whether its reach takes in a vendored copy, and whether a step depends on the condition ahead of it, are readings of the recipe. A pattern over the prose would red correct notes and pass wrong ones. So it ships as a fourth seed under `templates/audit/`, off until a consumer copies its block.

**One class holds both arms (stage decision, not a ruling).** Both ask one question of one corpus: does this step touch what it should and no more. Two classes would read the same notes twice on the same event.

## What changes

### (1) The kit ships a fourth audit class, `install-note` {design-bearing} {user-facing: the queue entry's deliverable, a fourth shipped seed class, widened 2026-12-16 to the skip condition}

`lifecycle-kit/templates/audit/install-note.md` is new, in the shape of its three siblings (**Not yet applied**):

> The `install-note` audit class's prompt (lifecycle-kit/SPEC.md §The shipped classes). A sweep runs from it at the cadence its roster block names. It reads, and edits nothing.
>
> ## The sweep
>
> 1. **Read the corpus** the class's roster block names in `scope:` and `paths:`, at the revision the record will name. Read each note as its reader runs it: in order, in a tree that vendors the tool and that the earlier steps have already changed.
> 2. **Judge each step that edits, deletes or counts across the reader's tree.** Work out every path its command reaches, then look for a missing exclusion:
>    - a vendored copy of the tool, whose own source may name what the step hunts;
>    - a file the note itself made, such as a backup an earlier step left beside the original;
>    - a record the reader must keep as written, such as a changelog or a lock file.
>
>    A check that a count is 0 has the same reach as the edit it checks, so judge it too.
> 3. **Judge each skip condition.** List the steps it jumps. Each must be needless whenever the condition holds. One that is still owed is a finding, however far down the note it stands.
> 4. **Name each finding's step and what it lacks:** the exclusion the command needs, or the step the skip must not pass. A step that states its exclusion, or runs a command that cannot reach such a path, is clean. Whether the commands parse is not this class.
> 5. **Write a findings record** (lifecycle-kit/SPEC.md §The findings record), one `finding:` line per step. Where `--emit knob-values LIFECYCLE_KIT_AUDIT_SEVERITIES` prints a set, open each note with one of its words, then a space.
>
> The record is filed by `--audit-file` (lifecycle-kit/SPEC.md §The filing arm).
>
> ## The seed block
>
> Copy this block into your audit roster to adopt the class, then edit `scope:` and `due:` and add `paths:` for your tree.
>
> ```
> class: install-note
> scope: the notes that tell a reader to change their own tree on install or upgrade; name yours here and list them in paths:
> due: event:install-note-edit, event:release-prep
> prompt: lifecycle-kit/templates/audit/install-note.md
> last: never
> ```

lifecycle-kit/SPEC.md §The shipped classes: the opening sentence names the fourth file beside the three, and its count goes, the list being the roster. The bullets gain, after `superseded-path` (**Not yet applied**):

> - **`install-note`** reads the notes that tell a reader to change their own tree, and judges two things. A step that edits, deletes or counts across the tree must exclude any vendored copy of the tool and every file the note itself made. A skip condition must jump only steps that are needless whenever it holds. Each finding names the step and the missing exclusion, or the step wrongly skipped. Its seed is due on `event:install-note-edit` and `event:release-prep`, the first an event the consumer's scheduler or review passes. It is a judged class because its subject is a recipe in prose, whose reach no pattern reads.

§The audit roster's intro sentence on the seeds drops its count in the same way: the kit ships classes as seeds, each off until a consumer copies its block in.

### (2) This repo binds the class to its own notes {mechanical}

`.workflow/audit-roster.txt` gains one block (**Not yet applied**), with the seed's `class:` and `prompt:`, `due: event:install-note-edit, event:release-prep`, `last: never`, a `scope:` naming the notes below and the range rule (a release post is judged once, at the release that ships it), and these paths:

> paths: docs/posts docs/install.md docs/manual-install.md installer/README.md gate-sdk/templates/adopt.md lifecycle-kit/templates/upgrade.md

`.workflow/surface-ceiling.txt` is re-stamped for the new template, as each sibling template has a row.

## Producers and consumers

- **Producers.** The kit ships the template and its seed. A consumer's hand copy puts the block in the roster. The sweep writes the findings record.
- **Consumers.** The close-stage review and the due query read the block; the sweep reads the prompt and `paths:`; `check-audit-roster` grades the block, its assertion E the prompt and paths; `check-audit-findings` and the filing arm read the record. No reader holds a roster of the shipped classes: `git grep -n 'superseded-path'` finds the template, the SPEC, this repo's roster and the ceiling file, posts and generated text aside.
- **Red on narrowing.** None is narrowed. A `prompt:` path that stops resolving reds assertion E in a tree that adopted the class, as for its siblings.
- **Release surface.** One new template, opt-in. No verdict moves for a consumer that copies nothing.

## Existing sections updated

Read off `git grep -n 'templates/audit\|three classes' -- '*.md' .workflow`, posts and generated text aside:

- `lifecycle-kit/SPEC.md` §The shipped classes — delta 1.
- `lifecycle-kit/SPEC.md` §The audit roster — delta 1.
- `.workflow/audit-roster.txt` — delta 2.
- `.workflow/surface-ceiling.txt` — delta 2.
- `docs/lifecycle-kit/SPEC.md` — delta 1, by regenerating the mirror.

## Retired spellings

- None — a new class and a re-phrased count; no name leaves the tree.

## Definition of Done

- [ ] The template and the spec text above are in place and every **Not yet applied** marker is gone.
- [ ] A sweep run from the template against a scratch note finds both planted faults: a rename whose count can never reach 0 because a vendored copy and a backup hold the name, and a no-hits shortcut that jumps an unrelated step. It finds nothing in the same note corrected.
- [ ] This repo's roster carries the block, and the due query prints the class for `--event release-prep`.
- [ ] The battery is green, and so is lifecycle-kit's fixture suite.
- [ ] The Done move lands at a stage before the drain stage.
