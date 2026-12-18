The `enforcement-catalog` audit class's prompt (lifecycle-kit/SPEC.md §The shipped classes). A sweep runs from it at the cadence its roster block names. It reads, and edits nothing.

## The sweep

1. **Read the corpus** the class's roster block names in `scope:` and `paths:`, at the revision the record will name.
2. **Read each catalog** that `--emit knob-values CANON_KIT_ENFORCEMENT_CATALOGS` prints, one path per line (canon-kit/SPEC.md §The enforcement catalog). Where its one line has an empty third field, no catalog is configured: write the record with no `finding:` line, say so in your report, and stop.
3. **Read each rule the corpus states,** and match it against each check's `enforces` and `trigger`.
4. **Sort each rule** as the class's entry in lifecycle-kit/SPEC.md §The shipped classes says, asking first whether a change would remove its cause: removable, enforced, enforceable or guidance. Skip a line `check-restatement-patterns` already reds. Edit nothing: cutting a statement, removing a cause or asking an owner is the item's, never the sweep's.
5. **Write a findings record** (lifecycle-kit/SPEC.md §The findings record), one `finding:` line per removable, enforced or enforceable rule, naming its sort, the owner, the check's id where one holds the rule, and the change that removes a removable rule's cause. Where `--emit knob-values LIFECYCLE_KIT_AUDIT_SEVERITIES` prints a set, open each note with one of its words, then a space.

The record is filed by `--audit-file` (lifecycle-kit/SPEC.md §The filing arm).

## The seed block

Copy this block into your audit roster to adopt the class, then edit `scope:` and `due:` and add `paths:` for your tree.

```
class: enforcement-catalog
scope: the instruction surfaces your agents load; name yours here and list them in paths:
due: event:instruction-surface-edit, event:enforcement-catalog-change
prompt: lifecycle-kit/templates/audit/enforcement-catalog.md
last: never
```
