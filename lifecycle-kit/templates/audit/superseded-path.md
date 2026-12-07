The `superseded-path` audit class's prompt (lifecycle-kit/SPEC.md §The shipped classes). A sweep runs from it at the cadence its roster block names. It reads, and edits nothing.

## The sweep

1. **Read the corpus** the class's roster block names in `scope:` and `paths:`, at the revision the record will name.
2. **Look for a path still wired beside its replacement:**
   - two arms answering one question;
   - a fallback whose trigger cannot fire;
   - a compatibility shim whose last caller moved.
3. **Skip what the supersession record declares.** Where `--emit knob-values CANON_KIT_SUPERSESSION_FILE` prints a path, read that record and leave out each subject it names, which its gate already holds (canon-kit/SPEC.md §check-supersession).
4. **Name each finding's survivor and the replacement it shadows.** Unreachable code is not this class: the toolchain's unused-code check owns it. Edit nothing: removing the path is the item's, never the sweep's.
5. **Write a findings record** (lifecycle-kit/SPEC.md §The findings record), one `finding:` line per survivor. Where `--emit knob-values LIFECYCLE_KIT_AUDIT_SEVERITIES` prints a set, open each note with one of its words, then a space.

The record is filed by `--audit-file` (lifecycle-kit/SPEC.md §The filing arm).

## The seed block

Copy this block into your audit roster to adopt the class, then edit `scope:` and `due:` and add `paths:` for your tree.

```
class: superseded-path
scope: the source trees and the specs that describe them; name yours here and list them in paths:
due: event:release-prep
prompt: lifecycle-kit/templates/audit/superseded-path.md
last: never
```
