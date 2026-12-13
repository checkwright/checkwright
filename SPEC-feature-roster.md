# SPEC amendment — the feature roster

No program-readable roster lists what ships with its purpose and its state in this tree. `--list` names gates, and `--emit knob-roster` names knobs. Hook members, arms and skill templates have no roster at all. So an adopter matching its work against the shipped set builds that table by hand. This amendment adds one derived arm over the binary's own tables and the kit roots, a closed state enum as its state column, and a view after an upgrade of what is new and still unarmed.

## What changes

### (1) `--emit feature-roster`, one row per shipped feature {design-bearing} {user-facing: the queue entry's deliverable; the classes are gate, hook, arm and skill, with knobs and KPIs pointed to their own rosters, by lead direction at spec}

gate-sdk/SPEC.md gains a section, `### The feature roster`, after §The non-gate arm. `--emit feature-roster` is an `Arm::Emit` member and takes no knob of its own. It prints one row per feature, in class order and then name order:

    <class>  <name>  <kit>  <state>  <purpose>

The columns are padded to the widest cell, and the purpose is one line.

| Class | Roster read | Purpose read |
|---|---|---|
| `gate` | `gates::REGISTRY` with each kit root's `checks/` descriptors | the descriptor's `# spec:` statement after its em-dash |
| `hook` | `hook::HOOKS` | the purpose table, delta 2 |
| `arm` | the arm table `ARMS` | the purpose table, delta 2 |
| `skill` | each `.md` under a kit root's `templates/` carrying a binding-slot placeholder (`*<name: …>*`), and each kit template a shim in `LIFECYCLE_KIT_SKILLS_DIR` names | the template's first sentence, after a leading consumer-binding paragraph |

Knobs and KPIs are not classes here. `--emit knob-roster` and `--emit drift-report` already list them, and a second list would be a copy to drift. The roster names both arms in a closing pointer line.

### (2) The purpose table {design-bearing}

`native/src/emit/feature_roster.rs` holds `PURPOSE`, one `(name, one line)` row for each `ARMS` row and each `HOOKS` row. A parallel table keeps both tuple shapes, and their source readers such as `check-front-door-verbs`, unchanged. A unit test reds three cases: a name missing from either table, a key naming no row, and a purpose that is empty, multi-line or longer than 120 characters.

### (3) The state enum {design-bearing} {user-facing: the verdict enum the queue entry's slice names}

The state column takes one closed set, defined in the new section. Every value is derived, and none is judged.

| State | Reading |
|---|---|
| `armed` | gate: registered, resolving, and its `# armed-by:` knob resolves non-empty or it declares none; hook: a settings file the tree's kits name (`CONTEXT_KIT_SETTINGS_FILE`, `GUARD_KIT_SETTINGS`, `GUARD_KIT_SETTINGS_LOCAL`) carries a command naming `--hook <member>`, or `user.lock` records it; skill: a shim in `LIFECYCLE_KIT_SKILLS_DIR` names its path |
| `not-configured` | gate: registered, and its `# armed-by:` knob resolves empty, read as `doctor` reads it (installer/SPEC.md §doctor) |
| `unresolved` | gate: a registry member no descriptor resolves |
| `omitted` | gate: a declared omission in the registry |
| `unarmed` | any class: shipped and not wired in this tree |
| `ambient` | arm: callable on demand, with nothing to wire |
| `asserted-nothing` | gate: under `--sarif`, its result is `notApplicable`, a member that ran and asserted nothing, a skipped member or a declared omission alike |
| `failed` | gate: under `--sarif`, its result is `fail` with `properties.exitStatus` 1, red with findings; a `fail` result carrying no `exitStatus` also reads `failed` |
| `could-not-run` | gate: under `--sarif`, its result is `fail` with `properties.exitStatus` 2 or 3, a member that refused or could not parse its input and reached no verdict |

**`--sarif <log>`** reads a battery's SARIF log (§run-gates). It overlays the three run-time states on `armed` gate rows. A log that does not parse refuses at exit 2. A `fail` result with no `exitStatus` is a log written before delta 7's field, and the arm prints one `note:` line saying the log predates it. The two readings of a red member stay apart because the log's result kinds do not tell them apart (§run-gates has no `error` kind) and the status does. The other states are static, so the arm runs no gate. The enum is closed, and a value is minted only with the reader that emits it. A survey judging rows the binary cannot derive extends the set in its own amendment.

### (4) The machine form {mechanical}

`--json` prints one document, `{"contract":"feature-roster/v1","features":[…]}`, each member carrying `class`, `kit`, `name`, `purpose` and `state`. It is versioned under §run-gates' verdict-contract rule, with goldens under `docs/contracts/feature-roster/v1/` that a unit test byte-compares. Its named caller is delta 5.

### (5) The post-upgrade view {design-bearing} {user-facing: the queue entry's deliverable, the post-upgrade half}

installer/SPEC.md §update gains the view, run by `init` on an upgrade, which is a lock version below the payload's. Before it places the new binary, `init` runs the placed binary's `--emit feature-roster --json`, with stdin closed, and keeps its `(class, name)` set. After the install it prints:

    new since v<old>, not armed:
      <class>  <name>  <kit>  <state>  <purpose>

The rows are the new binary's, in-process, absent from the old set, with state `unarmed` or `not-configured`. An empty set prints nothing. A prior binary that is absent, refuses the arm or prints no parseable document gives one `note:` line instead, saying the prior binary carries no feature roster. The view never sets the exit status.

### (6) Tests {mechanical}

- **The arm.** A unit test in `feature_roster.rs` covers one row per class and per static state in a scratch tree, the `--sarif` overlay from a fixture log carrying a `notApplicable`, a `fail` with `exitStatus` 1, a `fail` with `exitStatus` 3 and a `fail` with none, and the goldens.
- **The log.** `sarif.rs`' unit test asserts `properties.exitStatus` on a fail result, and its byte-compared goldens carry it (delta 7).
- **The view.** An installer test runs an upgrade from a stub prior binary answering a smaller roster, and asserts the view's rows. A stub that refuses the arm must yield the note.

### (7) The log carries each member's exit status {design-bearing} {user-facing: an additive field of the SARIF verdict contract}

A `fail` result in the SARIF log gains `properties.exitStatus`, the member's exit status as an integer, in SARIF's own `properties` bag beside `ruleClass`. A fail result placed by a finding line carries both properties. The field is purely additive: a reader that does not know it ignores it, so the log's kinds, levels and fingerprints are unchanged. A member that resolved nowhere ran no process and carries none. gate-sdk/SPEC.md §run-gates names the field in the verdict contract's version rule as a property added, so the contract's minor rises to `1.4.0`, with an `1.4.0` migration note naming it and the goldens under `docs/contracts/verdict/v1/` re-rendered. The `--run --json` document's own contract is a separate key and does not move.

## Producers and consumers

- **The rows.** The producer is the arm in `native/src/emit/feature_roster.rs`.
- **Who reads them.** The consumers are three. The adopter reads the person form, matching filed work against the shipped set. `init`'s post-upgrade view reads the JSON form. A future survey reads the state column.
- **Inputs.** The run-time states come from §run-gates' SARIF log, through `native/src/sarif.rs`, which emits `properties.exitStatus` from the status the runner already holds per member. The static gate states come from the registry reader `doctor` already uses.

## Existing sections updated

- `gate-sdk/SPEC.md` — gains §The feature roster after §The non-gate arm (deltas 1–4). §The non-gate arm's pointer list names the arm beside `--list` and `--emit knob-roster` (delta 1). §run-gates' SARIF fail-result bullets and its verdict-contract version (`1.4.0`) and migration note name `properties.exitStatus` (delta 7).
- `native/src/sarif.rs` — emits `properties.exitStatus` on a fail result, and `CONTRACT` rises to `1.4.0`; `native/src/runner.rs` hands each member's status to `sarif::Member` (delta 7).
- `docs/contracts/verdict/v1/` — `red.sarif` and `failures.sarif` re-rendered with the field (delta 7).
- `installer/SPEC.md` — §update gains the post-upgrade view (delta 5).
- `native/src/emit/mod.rs` — the `ARMS` row for `--emit-feature-roster` (delta 1).
- `native/src/installer/init.rs` — the view's two reads and its print (delta 5).
- `docs/contracts/feature-roster/v1/` — the goldens (delta 4).

## Retired spellings

- None — the amendment adds an arm, a table and a view, renaming nothing.

## Definition of Done

- **The arm.** `--emit feature-roster` on this tree lists every gate, hook member, arm and skill template with a state from the enum, and `--json` matches its goldens.
- **The overlay.** `--sarif` over a `--run` log turns this tree's not-applicable members into `asserted-nothing`, a red member with status 1 into `failed` and one with status 2 or 3 into `could-not-run`.
- **The log.** A fail result carries `properties.exitStatus`, the contract reads `1.4.0`, and the goldens match.
- **The view.** An upgrade prints the new-and-unarmed rows, or the note.
- **Suites.** gate-sdk's and installer's suites are green, and so is the consumer smoke.
