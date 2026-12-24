The `gate-retirement` audit class's prompt (lifecycle-kit/SPEC.md §The shipped classes). A sweep runs from it at the cadence its roster block names. It reads, and edits nothing.

In the commands below, `<gates>` is the path of the gate binary `GATE_SDK_NATIVE_BIN` names. `init` places it beside your gate registry.

## The sweep

1. **List the registered gates.** Run `<gates> --emit feature-roster --json` and keep each `gate` row whose state is neither `unarmed`, `omitted` nor `unresolved`. A row whose `kit` is `-` is a gate of this tree's own.
2. **Order them by what they cost.** Take this tree's own gates first, since you maintain those. Within each group take the slowest first, by `gate-timings.txt` in the directory `<gates> --emit knob-values GATE_SDK_TMP_DIR` prints. With no such file, run `<gates> --run` once. The roster block's `declined:` line names what the last sweep left, so start there where it does.
3. **Name each gate's cause.** Read its `purpose`, then the section its descriptor's `# spec:` line names. Write in one line the mistake it stops and what in this tree makes that mistake possible.
4. **Ask these in order, and stop at the first yes:**
   - **removable** — could a change to this tree make the mistake impossible? Examples are a copy to delete, a surface to collapse, a convention to drop, or a value to generate instead of keep.
   - **covered** — does another registered gate, or the toolchain, already refuse the same mistake? Show it with one input that both refuse, and check that nothing the gate refuses gets past the other.
   - **hollow** — can what it checks no longer go wrong here at all? Examples are a file nothing edits any more, or a heading checked while its content is what drifts.
5. **Leave these out.** They are no findings:
   - a gate that answers no to all three;
   - a gate whose only mark is that it was never red, since a gate that stops a mistake is quiet;
   - a gate with nothing to read here yet, and a tool of this tree's own doing a kit gate's job, which are both the `feature-adoption` class's.
6. **Write a findings record** (lifecycle-kit/SPEC.md §The findings record), one `finding:` line per gate, its subject `feature:gate/<name>`. Open the note with the sort. Then name the change that removes the cause, or the check that covers it with the input you tried, or why it cannot go wrong. Say what goes with the gate: for one of this tree's own, its registry line, declaration, fixtures and section; for a kit's, its registry line, which becomes `# unregistered: <name> — <reason>`. Where the cause sits in the kit and not in this tree, say so, since that finding is for the kit's owner. `<gates> --emit knob-values LIFECYCLE_KIT_AUDIT_SEVERITIES` always prints one line, with the set in its third column. Where that column is not empty, put one of its words and a space before the sort.

You need not reach every gate in one sweep. Name the ones you did not reach in the report, so the block's `declined:` line can carry them.

The record is filed by `--audit-file` (lifecycle-kit/SPEC.md §The filing arm).

## The seed block

Copy this block into your audit roster to adopt the class, then edit `scope:` and `due:` for your tree. Pass `event:gate-budget` when check-gate-budget reds (gate-sdk/SPEC.md §check-gate-budget).

```
class: gate-retirement
scope: one finding per registered gate whose cause can go, that another check covers, or that can no longer fail; name here any gate you keep on purpose
due: event:gate-budget, event:release-prep
prompt: lifecycle-kit/templates/audit/gate-retirement.md
last: never
```
