# SPEC amendment — an audit finding can name a feature, and a shipped class audits which ones are adopted

Amends `lifecycle-kit/SPEC.md` for queue entries `audit-feature-subject` and `feature-adoption-audit`. A finding names its subject as `<path>:<line>`. A hook or an arm of the gate binary has no such line in a consumer's tree, so an audit of shipped features cannot record what it found. Deltas 1 to 3 give the record a second subject. Deltas 4 and 5 ship the audit that needs it.

**The record stays at v1 (stage decision, not a ruling).** Every valid record stays valid. An older reader splits the new form at its last colon, finds no positive decimal there and refuses the record. A refusal is the outcome a version bump would buy, so a bump would only make every record in hand invalid. No other reader of the record exists in the tree.

**A location ending in a positive decimal is a path first (stage decision, not a ruling).** So a file named with the new prefix keeps the meaning it has. A feature name never ends in a colon and a decimal, since the roster's names are gate and template stems, hook names and arm spellings.

Refused:

- *A `feature:` key beside `finding:`.* An older reader would call it a stray line, and each tool that counts findings would count one kind.
- *The feature's shipped file as the path.* An arm has none, and a vendored path names the kit's line where the finding is about the consumer's tree.
- *Holding the name to the roster at `rev`.* It needs that commit's binary, which the tree seldom holds.
- *A new class in this repository's own roster.* It upgrades no kit, so the class would never be due.

## What changes

### (1) The feature subject {design-bearing} {user-facing: a finding may name a gate, hook, arm or skill in place of a file and line}

`lifecycle-kit/SPEC.md` §The findings record: the grammar block's last line becomes `finding: <subject> <note>`, and after the paragraph on the record's shape (**Not yet applied**):

> **A subject is a location or a feature.** A location is `<path>:<line>`, with `<line>` a positive decimal, and it is read first. A subject that is not one and opens `feature:` is a feature, `feature:<class>/<name>`, its class one of `gate`, `hook`, `arm` and `skill` and its name as `--emit feature-roster` prints it (gate-sdk/SPEC.md §The feature roster), each blank written `%20`, the only escape. Anything else is no subject. So the audit-due arm is `feature:arm/--emit%20audit-due`. A reader older than the form refuses the record and never misreads it.

### (2) The gate resolves it {design-bearing} {user-facing: a finding naming a feature the tree does not ship is red where the tree is read}

§check-audit-findings: assertion A admits the form, and a subject that is neither form is the finding it is today. Assertion C gains (**Not yet applied**):

> A feature subject is a row of the feature roster with that class and name. Skill names are template stems and may repeat across kits, so one matching row is enough.
>
> **Honest limit:** the roster is the running binary's and the working tree's, never `rev`'s. A record swept before an upgrade that removed the feature reds after it. The path form is read at `rev` as before.

File arguments stay hermetic and check the form alone. A roster whose knobs do not resolve is exit 2, as an unresolvable knob is for the gate today.

### (3) The filing arm carries it {mechanical} {user-facing: a feature finding is filed, reported and deduplicated as a file finding is}

§The filing arm says `<subject>` where it says `<path>:<line>`: the `report:`, `filed:` and `already filed:` lines, the inbox bullet, and the command's third operand. The spelling is the record's own, `%20` included, so a tracker's command reads one word and a re-run matches the bullet it wrote.

A consumer whose command splits that operand at its colon meets a new shape only from a record that uses it. The release row says so.

### (4) The shipped class {design-bearing} {user-facing: a consumer can schedule an audit of which shipped features it uses}

§The shipped classes names `templates/audit/feature-adoption.md` in its list and gains (**Not yet applied**):

> - **`feature-adoption`** reads what a vendored release ships against what the tree uses. It sweeps the gate, hook and skill rows of `--emit feature-roster --json --sarif <log>`, `<log>` a battery run the sweep makes first. It reads an arm's row for one question, whether the tree carries its own tool for the same job. Each feature that needs an act is one finding, its subject the feature and its note opening with one sort:
>   - **unused** — not registered, wired or installed, with nothing in the tree saying why;
>   - **inert** — registered, and its last run judged nothing;
>   - **weakened** — running under an exclusion or a setting that leaves out what the tree holds;
>   - **duplicated** — the tree carries its own tool for the job;
>   - **refused** — declined on a stated reason that no longer holds.
>
>   The note then gives the command that shows it, that command's result, and the local file the feature replaces where there is one. A feature whose stated reason still holds is no finding. Its seed is due on `event:kit-upgrade`, an event the consumer's scheduler or upgrade walk passes. Whether an arm is ever run is not read: no tracked surface records it.

Where `LIFECYCLE_KIT_AUDIT_SEVERITIES` is set the severity word comes first and the sort follows it.

### (5) The template {design-bearing} {user-facing: the prompt that audit runs from}

`lifecycle-kit/templates/audit/feature-adoption.md` mirrors `enforcement-catalog.md`: the opening line naming its class section, `## The sweep` in numbered steps, the record and filing paragraph, and `## The seed block`. It carries the five sorts by pointer to the class section where a step need not restate them. Its seed reads `due: event:kit-upgrade`, `last: never`, with `scope:` one finding per feature needing an act.

Implementation notes for the build, none of them contract:

- `audit_findings.rs`'s `Cite` gains a subject enum with one spelling function, and `audit_file.rs` calls it at its five sites.
- Resolve through a names-only read of the roster. The arming probe in `feature_roster::gate_rows`, the settings read and the recorded-hooks read set a row's state alone, and the set of rows depends on none of them, so lift the row enumeration out of `rows_at` and skip all three.
- The gate then reads the gates dir, the kit roots and the skills dir, so its registry row and its `couples=` gain `GATE_SDK_GATES_DIR`, `GATE_SDK_KIT_DIRS` and `LIFECYCLE_KIT_SKILLS_DIR`, and the walks over the kit roots' `checks/` and `templates/` and over the skills dir are declared as `check-shim-restatement`'s are (gate-sdk/SPEC.md §check-reads-couples). Settle the roster against what the enumeration reads, with the crate's arm-knob and reads-couples tests as the oracle.
- Batch A corrects which gates the roster lists, so this batch follows it.

## Producers and consumers

- **Producers**: an audit sweep writing a record; `feature-adoption`'s sweep is the first that writes the feature form. The seed's event is passed to `--emit audit-due` by the consumer's scheduler or whoever runs its upgrade.
- **Consumers**: `check-audit-findings`, `--audit-file`, the consumer's filing command, and the gap inbox's drain, which reads prose and needs no change. `--emit audit-due` reads the seed block like any other.
- **Fields**: class and name are read by assertion C and by the filing spelling. The five sorts are read by whoever disposes of the finding, and no code reads them.
- **Red on narrowing**: a path finding with a missing or zero line stays red, its fixture unedited. An unknown feature class, an empty name and a name with no roster row red.
- **Honest limit**: stated in delta 2, and in delta 4 for an arm's use.
- **Release surface**: a Behavior changes row for the second subject and the command's operand. The class needs a line in the same row and no act.

## Existing sections updated

The roster is from `git grep` for `check-audit-findings`, `audit-file` and `templates/audit` over the tracked tree outside `docs/posts`.

- `lifecycle-kit/SPEC.md` §The findings record (delta 1), §check-audit-findings with its fixture and knob paragraphs (delta 2), §The filing arm (delta 3) and §The shipped classes (delta 4).
- `lifecycle-kit/templates/audit/feature-adoption.md`, new (delta 5).
- `native/src/gates/audit_findings.rs` (deltas 1 and 2), `native/src/emit/audit_file.rs` (delta 3), `native/src/emit/feature_roster.rs` if the enumeration is lifted (delta 2).
- `native/src/gates/mod.rs` and `lifecycle-kit/checks/check-audit-findings.gate`, the added reads (delta 2).
- `lifecycle-kit/gate-tests/check-audit-findings.test.sh` and its fixture pair (deltas 1 and 2), `lifecycle-kit/gate-tests/audit-file.test.sh` (delta 3).
- `.workflow/surface-ceiling.txt`, a row for the template where the ceiling governs it (delta 5).
- `docs/lifecycle-kit/SPEC.md`, `docs/llms-full.txt` and the graph artifact, regenerated (all deltas).
- `.workflow/release-declarations.md`, the row named above (deltas 1, 3 and 4).

## Retired spellings

- None — the location form and the record's version line both stay.

## Definition of Done

- [ ] Every delta is merged into its owning section with no information lost, and one record holding both subjects passes the gate and is filed whole.
- [ ] A sweep run from the template over a scratch consumer writes a record the gate accepts under `--tree`.
- [ ] No SPEC carries a date, a version history or these units' slugs.
- [ ] The markers are gone, this amendment is deleted, the battery and lifecycle-kit's suites are green, and what a batch leaves undone is filed.
