# SPEC amendment: cleanup audit classes

Pairs `cleanup-audit-classes`. No cadence reads a refactoring opportunity, or a superseded path no declaration names. This amendment ships two opt-in audit classes, `refactor-opportunity` and `superseded-path`. Each is a prompt template plus a seed roster block a consumer copies in, and both are off until a consumer does. It adds a filing arm that routes a sweep's findings to the consumer's tracker above a consumer severity floor, and it adds a doctrine rule for the audit half of leftover removal. It spans lifecycle-kit, doctrine-kit and gate-sdk's arm rosters, so it sits at the root.

**What the tree does today**, each bullet with the probe that settled it:

- lifecycle-kit/SPEC.md §The audit roster closes its opening paragraph with *the kit ships no class*. Probe: `grep -n "kit ships no class" lifecycle-kit/SPEC.md`.
- The kit ships no audit prompt. Probe: `ls lifecycle-kit/templates`, which lists `consult.md`, `frames`, `host-protocol.md`, `lead.md`, `lifecycle-config.knobs`, `release-sweep.md`, `stages` and `upgrade.md`.
- Nothing files a findings record's `finding:` lines. Close step 8 narrates a sweep's findings into the roster commit message, and the record's only reader is `check-audit-findings`, which checks its shape. Probe: `grep -rn "audit_file\|AUDIT_FILE\|AUDIT_SEVERIT" native/src lifecycle-kit`, no hit.
- The gap inbox's shared append seeds the inbox's contract header when it is absent. Probe: `grep -n "cannot seed" native/src/emit/file_gap.rs`.
- Rule 45 routes to scope, spec and build, and no craft rule names a sweep for leftovers at close. Probe: `bash gate-sdk/bin/run-gates.sh --emit stage-rules close`, which lists rules 24, 25, 35, 38, 40, 41, 42 and 44.

**Classes ship as seeds, off among the set.** Which classes a tree runs stays consumer content. A class runs only once its block is in the consumer's roster, so shipping a block for a consumer to copy changes no consumer's review. The seed is mechanism: a prompt and a block grammar. What the consumer sweeps, its `paths:` and its standing readings are its own. A consumer copies the block, or leaves it out.

**Findings are filed, never refactored in the sweep.** A sweep that edits as it reads mixes an unreviewed change into a close. Each finding is a costed item for intake to rank. By default it goes to the kit's own capture surface, the gap inbox, whose drain disposes of it as any gap. A consumer whose tracker owns triage names a filing command in its place. Below the consumer's severity floor, a finding is reported in the sweep's commit message and not filed. The floor is the consumer's statement of what is no gap, so the Gap-disposition rule holds above it.

**Unused-code detection stays the toolchain's.** `superseded-path` reads for a path still wired beside its replacement, which an unused-code check cannot see. It does not hunt unreachable code, which a consumer gate already owns. No knob names a dead-code command.

## What changes

### (1) The shipped classes {design-bearing} {user-facing: the scope lead decision of 2026-12-07 — refactor-opportunity and superseded-path ship as opt-in prompt templates and seed roster blocks, off among the set, due at release prep}

**Not yet applied.** In lifecycle-kit/SPEC.md §The audit roster, the opening paragraph's last sentence becomes:

> Which classes a tree runs is consumer content: the blocks live in the consumer's file. The kit ships two classes as seeds, each off until a consumer copies its block in (§The shipped classes).

A subsection follows §The findings record:

> ### The shipped classes
>
> The kit ships two classes under `templates/audit/`. Each file is a prompt a sweep runs from, and it closes with a seed roster block in a fence for a consumer to copy into its roster. The seed carries `class:`, `scope:`, `due: event:release-prep`, `prompt:` naming the vendored template and `last: never`. A consumer adopts a class by copying the block, and edits `scope:`, `due:` and `paths:` to its own tree. The template stays the kit's, so a re-vendor reaches it, as for a stage template's binding shim (§templates/stages/). Neither class runs until its block is in the roster.
>
> - **`refactor-opportunity`** reads the corpus for structure a change would simplify: one mechanism spelled twice, a helper that grew a second job, a seam carrying a parameter no caller varies, and a module that every change to one concept edits. Each finding names the site and the change that would remove it.
> - **`superseded-path`** reads the corpus for a path still wired beside its replacement. Examples are two arms answering one question, a fallback whose trigger can no longer fire, and a compatibility shim whose last caller moved. It reads the consumer's supersession record, where one is configured (canon-kit/SPEC.md §check-supersession), and skips what that record already declares. Each finding names the survivor and the replacement it shadows. It does not hunt unreachable code, which is the toolchain's unused-code check.
>
> Each prompt asks for a findings record (§The findings record), and asks the sweep to read only, editing nothing. Where `LIFECYCLE_KIT_AUDIT_SEVERITIES` is non-empty, it asks the sweep to open each note with one of its words, read off `--emit knob-values LIFECYCLE_KIT_AUDIT_SEVERITIES`. The record is filed by §The filing arm.

The two template files are written as the section states. Each cites its class's roster block for the corpus rather than restating `scope:`, per the `prompt` field's rule.

### (2) The filing arm and its knobs {design-bearing} {user-facing: the scope lead decision of 2026-12-07 — findings filed through a consumer filing command above a consumer severity floor, below it reported and not filed}

**Not yet applied.** lifecycle-kit/SPEC.md §Layout and configuration's knob list gains, after `LIFECYCLE_KIT_AUDIT_VERDICTS`:

> - `LIFECYCLE_KIT_AUDIT_SEVERITIES` — array of severity words, lowest first, each matching `[a-z][a-z0-9-]*` with none repeated (§The filing arm); **default empty**, no severity read.
> - `LIFECYCLE_KIT_AUDIT_FILE_FLOOR` — the lowest severity §The filing arm files; default empty, every finding filed. A value outside `LIFECYCLE_KIT_AUDIT_SEVERITIES` is refused at exit 2.
> - `LIFECYCLE_KIT_AUDIT_FILE_CMD` — a command knob, default empty: the consumer's filing command (§The filing arm). Empty, findings go to the gap inbox.
> - `LIFECYCLE_KIT_AUDIT_FILE_TIMEOUT` — positive integer seconds bounding each filing command; default `30`.

A subsection follows §The shipped classes:

> ### The filing arm
>
> `--audit-file <record>` reads one findings record and routes each `finding:` line. Every finding is filed unless it falls below the floor, in which case it is printed as `report: <class> <path>:<line> <note>` and filed nowhere. A finding's severity is its note's first word, read only when `LIFECYCLE_KIT_AUDIT_SEVERITIES` is non-empty. A finding falls below the floor when its severity ranks under `LIFECYCLE_KIT_AUDIT_FILE_FLOOR` in that order.
>
> - **No command:** the arm appends one gap-inbox bullet per filed finding, `audit <class>: <path>:<line> <note> (rev <12-hex>)`, through the capture arms' shared append, which seeds the inbox when absent (§The committed gap inbox). A bullet the inbox already carries verbatim is skipped, so a re-run files nothing twice. The bullets are ordinary gap captures, and the drain disposes of each one.
> - **A command:** the arm spawns `LIFECYCLE_KIT_AUDIT_FILE_CMD` once per filed finding. The operands are the class, the record's `rev`, `<path>:<line>` and the note, appended after the argv's last element. It runs with no shell, standard input null, the repository's toplevel as working directory, and is killed with every process it started at `LIFECYCLE_KIT_AUDIT_FILE_TIMEOUT` seconds. Deduplication is the tracker's.
>
> It prints `filed: <class> <path>:<line>` per filed finding and a closing count of filed and reported findings. **Exit 2:** no operand, a record that §check-audit-findings's A or B refuses (read through that gate's parser, against the class's set), `LIFECYCLE_KIT_GAP_INBOX_FILE` empty with no command, or a linked worktree with no command, where the capture arms refuse (§The committed gap inbox, *An isolated child files nothing*). **Exit 3:** an unreadable record or inbox, and a command that cannot run, exits non-zero or outlives its bound. The error names the finding it stopped at, and the findings filed before it stand.
>
> The arm spawns a consumer's command, so it takes a bare-flag `Arm::Run` spelling and is a network spawner (gate-sdk/SPEC.md §The non-gate arm). Its knob roster is the four knobs above, `LIFECYCLE_KIT_AUDIT_VERDICTS`, `LIFECYCLE_KIT_AUDIT_ROSTER_FILE` and `LIFECYCLE_KIT_GAP_INBOX_FILE`.
>
> *Honest limit:* a severity is the sweep's word, so the floor sorts what the sweep ranked, not what it found.

In code:

- `native/src/knobs/lifecycle_kit.rs` gains the four rows. Its validator gains the severity grammar, the floor's membership, an empty severity set beside a set floor, and the timeout's shape, each with a unit case.
- `native/src/audit_file.rs` holds the router as a pure function from a parsed record, the severity set and the floor to filed and reported lists, with unit cases: no severities, a floor at the lowest word, a floor mid-set, a note opening with no set word, and a record with no findings.
- The spawn is `proc::run_bounded_capture` under `Program::consumer("LIFECYCLE_KIT_AUDIT_FILE_CMD", …)`.
- The arm-table row is `Arm::Run`. gate-sdk/SPEC.md's network-spawner paragraph gains `--audit-file` (a consumer's `LIFECYCLE_KIT_AUDIT_FILE_CMD`, where set), and the crate's disjointness test lists it.
- `lifecycle-kit/gate-tests/audit-file.test.sh` drives the arm in a sandbox repo:
  - the inbox route, with a seeded and an absent inbox and a re-run filing nothing;
  - a stub command receiving the four operands;
  - a failing, a hanging and a missing command;
  - a floor splitting filed from reported;
  - each exit-2 refusal.

### (3) The severity word is part of the record's shape {design-bearing}

**Not yet applied.** In lifecycle-kit/SPEC.md §check-audit-findings, assertion A, the shape of a finding, gains a sentence: *Where `LIFECYCLE_KIT_AUDIT_SEVERITIES` is non-empty, each finding's note opens with one of its words, then a space.* Assertion B keeps the verdict alone. The assertion runs in every mode. The fixture pair runs at the default empty set, so `check-audit-findings.test.sh` gains a case with a set severity list: a note with a word, a note without one, and a word outside the set.

The gate reads the knob, so its `# graph:` line and the sentence in §check-audit-findings that lists what it couples gain `LIFECYCLE_KIT_AUDIT_SEVERITIES`, as does the knob declaration on the member's row in `native/src/gates/mod.rs`.

§The findings record's grammar stands. The severity is the note's first word, not a field, so a consumer with no severity set writes the record as before.

### (4) Close files the findings {mechanical}

**Not yet applied.** In `lifecycle-kit/templates/stages/close.md` step 8, after *its findings record must pass `check-audit-findings --tree <file>`*, the sentence continues: *and is filed with `--audit-file <file>` on the gate binary `GATE_SDK_NATIVE_BIN` names, whose `report:` lines go into the roster commit message beside the narration*. A sweep whose class carries no `prompt:` writes no record, and its findings are filed with `--emit file-gap` as before.

### (5) A doctrine rule for the sweep {design-bearing} {user-facing: the scope lead decision of 2026-12-07 — a doctrine rule for the audit half, and rule 45's enforcement line updated}

**Not yet applied.** doctrine-kit/DOCTRINE.md gains rule 46 after rule 45:

> 46. **A cadence sweeps for what units left behind.** A unit removes its own leavings (*A unit deletes what it leaves behind*). What escapes it is swept on a cadence the adopter names: structure a change would now simplify, and a path still wired beside its replacement that no declaration named. A sweep reads and files and edits nothing. Each finding becomes a costed item that intake ranks against the rest, so a refactor competes as work rather than riding a close. A consumer may set a floor below which a finding is reported and not filed; the floor is its statement of what is no gap. Which classes a tree sweeps, and their cadence, is the adopter's calibration.
>
>     *Under agent work:* an agent asked to look for improvement while closing a unit makes the improvement, in a change no one planned or reviewed as one. One that is never asked looks only where its task points, so a structure every task touches and none owns is read by no one.
>
>     *Enforced by:* lifecycle-kit's audit roster, which makes a class due at its events and records each sweep ([lifecycle-kit/SPEC.md](../lifecycle-kit/SPEC.md) §The audit roster), and `check-audit-findings` on the record a sweep files. Whether a sweep read well, and whether a finding is true, are the review's.
>
>     *Stages:* close

Rule 45's *Enforced by* paragraph, as the sibling `declared-supersession-gate` unit leaves it, gains a sentence after its first:

> What a unit superseded without declaring it is swept on a cadence, under *A cadence sweeps for what units left behind*.

Its last sentence, which names what leaves nothing a check reads, is unchanged: a cadence finds an undeclared supersession, and no check does. Build lands this delta after that unit's rule 45 delta.

### (6) This repo adopts both classes {mechanical}

**Not yet applied.**

- `.workflow/audit-roster.txt` gains the two seed blocks. Each `scope:` is rephrased to this tree:
  - `refactor-opportunity` sweeps `native/src` and the kit `bin/` and `checks/` trees.
  - `superseded-path` sweeps the same, plus the kit SPECs and templates.
- `scripts/lifecycle-config.knobs` sets none of the four knobs. Every finding goes to the gap inbox, and none falls below a floor. This repo's Gap-disposition rule files every gap, so it binds no floor.

### (7) The kit's surfaces name the additions {mechanical}

**Not yet applied.**

- `lifecycle-kit/README.md` names `templates/audit/` in its adoption steps, beside the audit roster: copy a block to adopt a class.
- `.workflow/release-declarations.md` gains these bullets, each carrying its Problem and Probe fields:
  - Under New and tightened gates, `` `check-audit-findings` ``: a severity word is required under a non-empty severity set. Probe: none, since no consumer has a severity set until it opts in.
  - Under Knob changes, the four knobs, `— new`, each with Probe none, since each is opt-in.
  - Under Behavior changes, **`--audit-file`** and **`templates/audit/`**, each with Probe none, since each is opt-in.

## Producers and consumers

- **The templates.** Producer: the kit. Consumers: a sweep given the prompt, and the consumer copying the seed block. `check-audit-roster` assertion E reads a block's `prompt:` path. This repo's two blocks reach both readers (delta 6).
- **The seed block.** Producer: the template. Consumers: `check-audit-roster` once the block is copied, the due query on `event:release-prep`, and close step 8.
- **The findings record's severity word.** Producer: the sweep, under a non-empty set. Consumers: `check-audit-findings` A (delta 3) and the filing arm's router (delta 2).
- **The filing arm.** Producer: close step 8 (delta 4), or a consumer's scheduler after `check-audit-findings --tree`. Consumers:
  - with no command, the gap inbox, read by the drain and by `check-gap-inbox-neutrality`, whose grammar the bullet meets;
  - with a command, the consumer's tracker.
- **The four knobs.** Producer: the consumer. Consumers:
  - the validator (delta 2);
  - the arm (delta 2);
  - `check-audit-findings` A, for the severity set (delta 3);
  - the prompts, which read the severity set (delta 1).
- **The four knobs in this repo.** This repo sets none of them. The command, floor and severity arms are reached by `audit-file.test.sh` and the `check-audit-findings` case. That holds Point 1 for each knob, as for any adopter setting one.
- **Rule 46.** Producer: doctrine-kit. Consumers: `--emit stage-rules close`, and `check-doctrine-registration` assertion D, which reads its trailer.
- **Point 5.** Delta 3 narrows what A accepts, but only under a non-empty severity set. `check-audit-findings`, the one reader, holds this repo's records: its globs are empty and its set is empty, so nothing reds. A consumer opting in writes its records to the new shape from its first sweep.
- **Point 6.** The seed's members are the two classes. Each one's satisfying value is a template at `lifecycle-kit/templates/audit/<class>.md`, a fenced seed block in it passing `check-audit-roster` once copied, and a copied block in this repo's roster. The knob members are the four rows, each with its default in delta 2.

**Inferred, cannot run before build:** — the arm, the templates and the doctrine rule are unbuilt.

- A foreign audit-mode run can execute the `--emit knob-values` read the prompt asks of it. Where it cannot, the scheduler appends the set to the prompt it hands over.
- The gap inbox bullet `audit <class>: …` passes `check-gap-inbox-neutrality` A and B.
- `--emit stage-rules close` lists rule 46.

## Existing sections updated

Roster probe: `grep -n "kit ships no class\|AUDIT_VERDICTS\|(A) Shape" lifecycle-kit/SPEC.md`; `grep -n "Review the audit roster" lifecycle-kit/templates/stages/close.md`; `grep -n "network spawners" gate-sdk/SPEC.md`; `grep -n "^45\." doctrine-kit/DOCTRINE.md`.

- `lifecycle-kit/SPEC.md` §The audit roster and the new §The shipped classes (delta 1), §Layout and configuration and the new §The filing arm (delta 2), §check-audit-findings (delta 3).
- `docs/lifecycle-kit/SPEC.md`, the docs mirror (deltas 1-3).
- `lifecycle-kit/templates/audit/refactor-opportunity.md` and `lifecycle-kit/templates/audit/superseded-path.md` (delta 1).
- `native/src/knobs/lifecycle_kit.rs`, `native/src/audit_file.rs`, the arm table, `gate-sdk/SPEC.md` §The non-gate arm and its docs mirror, and `lifecycle-kit/gate-tests/audit-file.test.sh` (delta 2).
- `native/src/gates/audit_findings.rs`, `native/src/gates/mod.rs`, `lifecycle-kit/checks/check-audit-findings.gate` and `lifecycle-kit/gate-tests/check-audit-findings.test.sh` (delta 3).
- The projections the new template files move, each regenerated by its freshness gate's printed command (docs/generated-projections.md): `docs/footprint.md` and the `docs/value.md` rollup that joins it (delta 1), and `docs/check-graph.html` (delta 3).
- `lifecycle-kit/templates/stages/close.md` (delta 4).
- `doctrine-kit/DOCTRINE.md` and its docs mirror (delta 5).
- `.workflow/audit-roster.txt` (delta 6).
- `lifecycle-kit/README.md` and its docs mirror, and `.workflow/release-declarations.md` (delta 7).

## Retired spellings

- `the kit ships no class` (delta 1).

## Definition of Done

- [ ] **Causal completeness** — every point of canon-kit/SPEC.md §The causal-completeness check holds for each new state, event, interface and obligation.
- [ ] **Instruction surfaces: instruction only** — the merged sections state the classes, the arm and the rule; the grounds above stay in history.
- [ ] **Merged with no information lost** — §The shipped classes and §The filing arm read as one document with §The audit roster.
- [ ] **Amendment deleted** — this file removed on merge (`ls SPEC-*.md`).
- [ ] **Removals propagated** — `## Retired spellings` holds.
- [ ] **Entry moved** — `cleanup-audit-classes` moves to Done at the merge, a stage before the drain stage.
- [ ] **Gaps filed** — cross-component gaps discovered during the work filed as debt tasks (a build-time causal gap is resolved that session, not deferred).
