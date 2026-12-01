# contract: gate-sdk/SPEC.md §upgrade-smoke — the accumulating release declaration surface; the note's declaration-bearing sections in the note's grammar, Platforms excepted since composition derives it, appended by the session landing a kit-shipped change or the one discovering its omission, composed into the release note and drained to this header at the tag.

## New and tightened gates

- `check-audit-findings` — new, `install: on-surface`: a findings record a scheduled or session sweep of an audit-roster class returns has its shape, a verdict of its class's set, and, under `--tree <file>` or bare mode, a class your roster names, a rev that exists and every cited `<path>:<line>` inside that file at the rev. Bare mode is inert until `LIFECYCLE_KIT_AUDIT_FINDINGS_GLOBS` names committed records. Register it if you vendor lifecycle-kit, or declare it `# unregistered:` (lifecycle-kit/SPEC.md §check-audit-findings).
- `check-audit-roster` — reads three optional block keys (`prompt:`, `paths:`, `verdicts:`), a machine `due:` form and a timed `last:` whose stage may be `-`, and gains assertion E: in bare mode a `prompt:` must be tracked and each `paths:` pathspec must match a tracked path. A `due:` opening with a term like `48h` or `event:<name>` must now parse whole. Nothing to do unless a block's `due:` opens with such a term in prose; reword it or complete the machine form (lifecycle-kit/SPEC.md §check-audit-roster).
- `check-gate-substrate-parity` — reds after upgrading through assertion I if you vendor lifecycle-kit, since the binary now carries `check-audit-findings` for it. Register it, since its battery run is a clean inert line until `LIFECYCLE_KIT_AUDIT_FINDINGS_GLOBS` names records, or declare `# unregistered: check-audit-findings — <reason>` (gate-sdk/SPEC.md §check-gate-substrate-parity).

## Knob changes

- `LIFECYCLE_KIT_AUDIT_FINDINGS_GLOBS` — new: the path globs naming tracked findings records `check-audit-findings` reads in bare mode. Default empty. Nothing to do (lifecycle-kit/SPEC.md §check-audit-findings).
- `LIFECYCLE_KIT_AUDIT_VERDICTS` — new: the verdict words a class without `verdicts:` takes; the table validator refuses an empty set, a word off `[a-z][a-z0-9-]*` and a repeated word at exit 2. Default `clear`, `findings`, `declined`. Nothing to do (lifecycle-kit/SPEC.md §The findings record).

## Behavior changes

- **inline code spans** — `check-authority-claim`, `check-prose-tells`, `check-manifest-count`, `check-comment-tier` and `check-manifest-temporal` read a code span as a backtick run closed by the next run of its length, so a span opened by two backticks around a single one is held out whole, where its body was read as prose before. Nothing to do; a valve you placed for such a span may now be unneeded (canon-kit/SPEC.md §The shared spec adapters).
- **command segments** — `check-docs-cmd` (A), `check-action-run-path` and `check-procedure-declaration` arm D cut a command line at `;`, `&`, `&&`, `||`, `|` and `|&` only outside quotes and escapes, so a separator a string quotes, as in `echo "a; bash bin/x.sh"`, no longer opens a segment read as an invocation. Nothing to do (canon-kit/SPEC.md §check-docs-cmd).

- **close template, step 8** — the audit-roster review asks `--emit audit-due` which machine-due classes are due, sweeps a class carrying `prompt:` from that prompt, holds its findings record to `check-audit-findings --tree`, and restamps an interval class with its time. Nothing to do until a roster block takes the machine form; re-vendor the template to pick it up (lifecycle-kit/SPEC.md §The due query).
- **`--emit audit-due`** — new arm: `--now <at> [--event <name>]...` prints one JSON line per roster class whose machine `due:` fires, under the published contract `docs/contracts/audit-due/v1/`, and nothing when none is due. Nothing to do; a scheduler you run outside any session reads it (lifecycle-kit/SPEC.md §The due query).
