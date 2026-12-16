The `install-note` audit class's prompt (lifecycle-kit/SPEC.md §The shipped classes). A sweep runs from it at the cadence its roster block names. It reads, and edits nothing.

## The sweep

1. **Read the corpus** the class's roster block names in `scope:` and `paths:`, at the revision the record will name. Read each note as its reader runs it: in order, in a tree that vendors the tool and that the earlier steps have already changed.
2. **Judge each step that edits, deletes or counts across the reader's tree.** Work out every path its command reaches, then look for a missing exclusion:
   - a vendored copy of the tool, whose own source may name what the step hunts;
   - a file the note itself made, such as a backup an earlier step left beside the original;
   - a record the reader must keep as written, such as a changelog or a lock file.

   A check that a count is 0 has the same reach as the edit it checks, so judge it too.
3. **Judge each skip condition.** List the steps it jumps. Each must be needless whenever the condition holds. One that is still owed is a finding, however far down the note it stands.
4. **Name each finding's step and what it lacks:** the exclusion the command needs, or the step the skip must not pass. A step that states its exclusion, or runs a command that cannot reach such a path, is clean. Whether the commands parse is not this class.
5. **Write a findings record** (lifecycle-kit/SPEC.md §The findings record), one `finding:` line per step, a skip condition's at its own line. Where `--emit knob-values LIFECYCLE_KIT_AUDIT_SEVERITIES` prints a set, open each note with one of its words, then a space.

The record is filed by `--audit-file` (lifecycle-kit/SPEC.md §The filing arm).

## The seed block

Copy this block into your audit roster to adopt the class, then edit `scope:` and `due:` and add `paths:` for your tree.

```
class: install-note
scope: the notes that tell a reader to change their own tree on install or upgrade; name yours here and list them in paths:
due: event:install-note-edit, event:release-prep
prompt: lifecycle-kit/templates/audit/install-note.md
last: never
```
