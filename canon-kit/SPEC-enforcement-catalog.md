# SPEC amendment: enforcement-catalog

Pairs `enforcement-catalog-audit`. An owner's checks enforce rules that its instruction surfaces still restate, so every session loads a rule that a hook or a gate already holds. This amendment does three things. It publishes a contract in which an owner describes its checks: the enforcement catalog, owned by canon-kit. It feeds each catalog's anchors to `check-restatement-patterns` as a second pattern source, so a restatement of an enforced rule reds. And it ships a lifecycle-kit audit class that sorts each instruction-surface rule against the catalogs as enforced, enforceable or guidance.

**Direction (the entry's deliverable, scope, not a ruling):** this amendment carries unchanged the relayed format rulings as the lead amended them on the entry:

- one versioned JSON document per owner, `schema`, `owner` and `checks[id, kind, mode, enforces, trigger, source, anchors]`;
- `kind` is a closed set by mechanism, `hook`, `change-gate`, `brief-rule`, `record-check` and `other`, an unknown value refused, and the event goes in `trigger`;
- anchors are case-sensitive per-line POSIX EREs, read by `check-restatement-patterns` directly from the catalogs a list knob names, beside `CANON_KIT_RESTATEMENT_PATTERNS`, with no derive arm;
- the contract is published at `docs/contracts/enforcement-catalog/v1/` with an owning SPEC section.

**The lead's answers at spec (lead decision, not a ruling):**

- `schema` keeps the relayed literal form, `"enforcement-catalog/v1"`: the contract's name and major. A reader refuses an unknown name or major and ignores unknown fields.
- `mode` is the closed set `block`, `advise`, `off`. The gate reads anchors from `block` and `advise` checks only, and the audit sorts an `off` check as enforceable.

**Fills spec settles inside that envelope** (relayed to the adopter):

- the rules each field holds;
- the exit class of each refusal;
- the owning section, canon-kit/SPEC.md §The enforcement catalog, a sibling just before §check-restatement-patterns.

**What the tree does today**, each bullet with the probe that settles it:

- `check-restatement-patterns` reads one pattern source, `CANON_KIT_RESTATEMENT_PATTERNS`. The kit's table validator refuses a pattern the engine refuses, at exit 2, and each finding names the knob and the index. Probe: `git grep -n "PATTERNS_KNOB\|restatement_pattern_refusals" -- native/src`.
- An empty pattern knob is a clean skip, `not applicable: no pattern declared`, read after the corpus skip. Probe: `not_applicable` in `native/src/gates/restatement_patterns.rs`.
- No published contract describes a check. Probe: `ls docs/contracts/`.
- lifecycle-kit ships two audit classes, and each seed is due on `event:release-prep`. Probe: `ls lifecycle-kit/templates/audit/`, and `git grep -n "^due:" -- lifecycle-kit/templates/audit`.
- A lifecycle-kit prompt already reads a canon-kit knob through `--emit knob-values`. This is the precedent the new class follows. Probe: `git grep -n "knob-values CANON_KIT" -- lifecycle-kit/templates/audit`.
- The crate's schema-rules reader holds each published contract's malformed set. Probe: `git grep -n "mod rules" -- native/src/emit/test_shard_plan.rs`.

## What changes

### (1) The enforcement catalog contract {design-bearing} {user-facing: the relayed rulings as the lead amended them on the entry; the `schema` literal and the `mode` set per the lead's answers above}

**Not yet applied.** canon-kit/SPEC.md gains `### The enforcement catalog` under §Per-component contracts, just before §check-restatement-patterns:

> An **enforcement catalog** is one JSON document in which an owner says which checks it runs and what each enforces. It has two readers. §check-restatement-patterns reads each check's anchors as patterns, so a surface that restates a rule a check already enforces reds. lifecycle-kit's `enforcement-catalog` audit class (lifecycle-kit/SPEC.md §The shipped classes) sorts each instruction-surface rule against the catalogs. The kit never writes a catalog: its owner does, by hand or from its own check roster.
>
> - **Where:** `CANON_KIT_ENFORCEMENT_CATALOGS` holds an array of paths relative to the scan root, one per owner, and defaults to empty.
> - **The document** is one JSON object:
>   - `schema` — the literal `enforcement-catalog/v1`: the contract's name and its major. A reader refuses a name or a major it does not know, and ignores fields it does not know, so a minor addition stays additive within the major. The grounds are gate-sdk/SPEC.md §run-gates, *The verdict contract's version*: a removal or rename, or a narrowed value set, takes a new major and a new value here; an added field or value does not.
>   - `owner` — a non-empty string naming who runs the checks. No two catalogs the knob names carry the same owner.
>   - `checks` — an array of check objects. It may be empty. Each check carries:
>     - `id` — non-empty, and unique within the catalog.
>     - `kind` — the mechanism, one of:
>       - `hook`, a harness tool-call or event hook;
>       - `change-gate`, a check gating a change landing, such as a commit, a push or a merge;
>       - `brief-rule`, a rule a dispatch brief carries (delegation-kit/SPEC.md);
>       - `record-check`, a check over tracked records or items;
>       - `other`.
>
>       The event a check runs on goes in `trigger`, never in its kind. A value outside the set is refused. A new kind is a minor addition within the major.
>     - `mode` — `block`, `advise` or `off`: the check stops the action, lets it through with a notice, or is defined but not running. A value outside the set is refused.
>     - `enforces` — non-empty prose: the rule the check holds, worded as an instruction surface would state it.
>     - `trigger` — non-empty: the event the check runs on, in the owner's vocabulary.
>     - `source` — non-empty: the path or URL of the check's definition. A restatement points here instead.
>     - `anchors` — an array of POSIX EREs (gate-sdk/SPEC.md §The POSIX ERE matcher), possibly empty. Each is a case-sensitive search over one line, matching a restatement of `enforces`.
> - **Read strictly, by one reader.** `native/src/enforcement_catalog.rs` reads a catalog for every reader the crate has.
>   - Exit 2, on gate-sdk/SPEC.md §Output contract's split: a member naming no file, an empty member, or two catalogs carrying one owner, which names both.
>   - Exit 3: a file that cannot be read, is not JSON, or breaks any other rule above, the error naming the catalog, the rule, and the check's id for a check's field. The rules are a missing field or one of the wrong type, an empty required string, an unknown `schema` name or major, a kind or mode outside its set, a repeated id, and an anchor the engine refuses.
> - **The published contract** is `docs/contracts/enforcement-catalog/v1/`, served at `/contracts/enforcement-catalog/v1/`. It holds:
>   - `schema.json`;
>   - `catalog.json`, a catalog holding every kind and every mode, with one check that has no anchor;
>   - `malformed/`, each file breaking the rule its name says: `schema-unknown.json` (a `schema` naming another major), `kind-unknown.json`, `mode-unknown.json`, `id-repeated.json`, `anchor-invalid.json` and `field-missing.json`.
>
>   The reader's unit test holds the schema's property names and `required` sets equal to the fields the reader reads. It reads the golden clean, and refuses each malformed file at exit 3 naming its rule. A sibling test checks the golden and every malformed file with the crate's schema-rules reader (evidence-kit/SPEC.md §The test shards). So each malformed file breaks exactly its named rule and the golden breaks none, and the two rules no schema states, the repeated id and the anchor, fall to the reader alone.
> - **Why the kit publishes a contract it never writes.** The owner's writer is the one writer the kit cannot test, so the malformed set is what that writer is tested against, as for evidence-kit's shard result.
> - **Why `kind` names the mechanism.** An auditor asks an owner to change a mechanism, so the mechanism is what the audit reads. The event is the owner's own vocabulary and goes in `trigger`.
> - **Why the anchors live in the catalog.** Each anchor is read at use time from the check it describes. A copy in `CANON_KIT_RESTATEMENT_PATTERNS` would drift from that check (Derivation-first).
> - **Honest limit.** A catalog states what its owner claims. Nothing here proves that a check enforces what `enforces` says, or that it runs in the `mode` it declares.

canon-kit/SPEC.md §Layout and configuration gains, after the `CANON_KIT_RESTATEMENT_PATTERNS` bullet:

> - `CANON_KIT_ENFORCEMENT_CATALOGS` — array of paths, default empty: the enforcement catalogs (§The enforcement catalog), read by `check-restatement-patterns` and by lifecycle-kit's `enforcement-catalog` audit class.

The knob is an indexed row in canon-kit's knob table, at its empty default. The table validator refuses an empty member, naming it. New files: `native/src/enforcement_catalog.rs` with its tests, declared in `native/src/main.rs`, and the contract directory with its schema, golden and malformed set, each schema `$id` under `https://checkwright.dev/contracts/enforcement-catalog/v1/`.

### (2) The anchors as a second pattern source {design-bearing} {user-facing: the relayed rulings as the lead amended them on the entry — anchors read directly from the catalogs the list knob names}

**Not yet applied.** canon-kit/SPEC.md §check-restatement-patterns changes in four places.

**The *Patterns* bullet** gains a second source:

> - **Patterns:** two sources.
>   - `CANON_KIT_RESTATEMENT_PATTERNS`, an array of POSIX EREs (gate-sdk/SPEC.md §The POSIX ERE matcher), default empty. A pattern the engine refuses is malformed config, refused at exit 2 by the kit's table validator.
>   - The anchors of each check in each catalog `CANON_KIT_ENFORCEMENT_CATALOGS` names (§The enforcement catalog), unless the check's mode is `off`. An `off` check enforces nothing, so a surface stating its rule restates nothing.
>
>   Each pattern and each anchor is a case-sensitive search over one line.

**The *Red* paragraph** keeps the knob finding as it stands. It adds the catalog finding and re-phrases the skip:

> A catalog finding is `<file>:<line>: <catalog> <id> anchors[<n>]`, followed by any reasonless valve's note, a colon and the trimmed line. When one prints, the help adds a line: the line restates a rule that the named check enforces, so cut it or point to the check's `source`. The clean line counts files, lines, patterns, anchors and catalogs.
>
> The catalogs are read first, so a broken catalog is refused even where no surface is declared: this gate is the catalog's one machine reader. The skips follow in order:
>
> - an empty corpus knob is `not applicable: no surface declared`;
> - no pattern from either source is `not applicable: no pattern declared`.
>
> **Exit 2 and 3:** a catalog the reader refuses (§The enforcement catalog), and **exit 3** for an unreadable file.

**The descriptor paragraph** couples `knob:CANON_KIT_RESTATEMENT_PATTERN_GLOBS` and `knob:CANON_KIT_ENFORCEMENT_CATALOGS`, so a catalog edit triggers the gate. `install: zero-config` and the `armed-by:` line stand: `doctor` still names the gate disarmed while no surface is declared, since the line's one reader asks about the surface. A configured catalog is read and refused even then, as the *Red* paragraph says. An empty pattern knob beside empty catalogs is the clean line's `no pattern declared`.

**The honest limit** adds that the gate holds a catalog's anchors, never its `enforces` prose. A restatement the owner wrote no anchor for stays the audit class's to find.

**The code.** `native/src/gates/restatement_patterns.rs` reads the catalogs through the delta 1 reader and builds one pattern list: the knob's patterns, then each catalog's live anchors in knob order, check order and anchor order. Each pattern keeps its own label for the finding. `canon-kit/checks/check-restatement-patterns.gate` adds the couples token and names both pattern sources in its `# spec:` line. The registry row in `native/src/gates/mod.rs` declares `CANON_KIT_ENFORCEMENT_CATALOGS` in its knob list, which is what makes the couples token admissible.

**The pair:**

- `good/` adds a catalog with two kinds of anchor: one that matches no line, and one, on an `off` check, that matches a line, which proves `off` is not read.
- `bad/` adds a catalog whose anchor matches a line, and its `expect.txt` gains the catalog finding.

The crate tests in `restatement_patterns.rs` cover:

- a member naming no file, at 2;
- a malformed catalog, at 3, with the surface knob empty, which proves the catalogs are read first;
- an empty knob beside a catalog with anchors, which proves "no pattern declared" reads both sources.

`canon-kit/README.md`'s gate line reads "needs declared surfaces, and patterns or catalogs (no line matches a declared restatement or a catalog anchor)".

### (3) The `enforcement-catalog` audit class {design-bearing} {user-facing: the entry's deliverable, a seed class and its shipped prompt sorting each rule as enforced, enforceable or guidance}

**Not yet applied.** lifecycle-kit/SPEC.md §The audit roster's lead sentence "The kit ships two classes as seeds" becomes "The kit ships three classes as seeds". §The shipped classes' lead is re-phrased:

> The kit ships three classes under `templates/audit/`. Each file is a prompt that a sweep runs from, and it closes with a seed roster block in a fence for a consumer to copy into its roster. The seed carries `class:`, `scope:`, a machine `due:` naming the events that make the class due, `prompt:` naming the vendored template, and `last: never`. A consumer adopts a class by copying the block, then edits `scope:`, `due:` and `paths:` to its own tree. The template stays the kit's, so a re-vendor reaches it, as it does for a stage template's binding shim (§templates/stages/). No class runs until its block is in the roster.

A third bullet follows `superseded-path`:

> - **`enforcement-catalog`** reads the instruction surfaces against the enforcement catalogs `CANON_KIT_ENFORCEMENT_CATALOGS` names (canon-kit/SPEC.md §The enforcement catalog). It sorts each rule it finds into one of three:
>   - **enforced** — a check whose mode is `block` or `advise` holds the rule at the event the rule names, so the surface's statement is cut;
>   - **enforceable** — a check whose mode is `off` holds it, or the owner runs a mechanism of a kind that could, so the owner is asked;
>   - **guidance** — no check could hold it, so it is kept. Guidance is no finding.
>
>   Each finding names its sort, the owner, and the check's id where one holds the rule. A line `check-restatement-patterns` already reds belongs to that gate and is skipped. With no catalog configured, the class has nothing to sort against, and the sweep writes a findings record with no `finding:` line and says in its report that no catalog is configured. Its seed is due on `event:instruction-surface-edit` and `event:enforcement-catalog-change`, which are events the consumer's scheduler passes.

The new file is `lifecycle-kit/templates/audit/enforcement-catalog.md`, shaped like `superseded-path.md`: an intro line, `## The sweep` with numbered steps, the filing line, and `## The seed block`. The sweep's steps:

1. Read the corpus the block names in `scope:` and `paths:`.
2. Read each catalog that `--emit knob-values CANON_KIT_ENFORCEMENT_CATALOGS` prints, one path per line. Where its one line has an empty third field, no catalog is configured: write the record with no `finding:` line, say so in the report, and stop.
3. Read each rule the corpus states, and match it against each check's `enforces` and `trigger`.
4. Sort each rule as above, skipping a line the gate's anchors already match.
5. Write the findings record, one `finding:` line per enforced or enforceable rule, with the severity word first where `--emit knob-values LIFECYCLE_KIT_AUDIT_SEVERITIES` prints a set.

The sweep edits nothing: cutting a statement or asking an owner is the item's work, never the sweep's. The seed block:

```
class: enforcement-catalog
scope: the instruction surfaces your agents load; name yours here and list them in paths:
due: event:instruction-surface-edit, event:enforcement-catalog-change
prompt: lifecycle-kit/templates/audit/enforcement-catalog.md
last: never
```

This repo configures no catalog, so it leaves the class unadopted, as it does any class it has no corpus for.

## Producers and consumers

- **A catalog.** Producer: its owner, outside the kit, by hand or from its own roster. Consumers: the delta 1 reader, for the gate and its tests; the audit class's sweep, which reads the JSON directly after the battery has validated it; and a human reading `source`.
- **Each field.**
  - `schema`: the reader, for the name and the major.
  - `owner`: the reader's one-owner rule and the audit's ask.
  - `id`: the gate's finding and the audit's finding.
  - `kind`: the audit's enforceable sort.
  - `mode`: the gate, which skips `off`, and the audit's sort.
  - `enforces` and `trigger`: the audit's match.
  - `source`: the audit's cut, and a human reading the finding's catalog. The reader holds it non-empty.
  - `anchors`: the gate.
- **`CANON_KIT_ENFORCEMENT_CATALOGS`.** Producer: the consumer's knob file, defaulting to empty. Consumers:
  - the table validator;
  - `check-restatement-patterns`, through its registry row and its descriptor's couples;
  - the audit prompt, through `--emit knob-values`;
  - `--emit knob-roster`.
- **The catalog finding.** Producer: the gate. Consumers: the battery's report, and the audit's skip.
- **Point 2, roster-holding readers.** The registry row's knob list, the knob table, the descriptor's couples, §The shipped classes' count, and the canon-kit README line. Probe: `git grep -n -e "CANON_KIT_RESTATEMENT_PATTERNS" -e "ships two classes" -e "needs declared surfaces" -- . ':!TASK-QUEUE.md' ':!.workflow' ':!docs/posts'`.
- **Point 5, narrowing.** None for a tree that sets no catalog: the knob defaults empty, and "no pattern declared" reads the same over an empty second source.

## Existing sections updated

Roster probe: `git grep -l -e "ships two classes" -e "Neither class runs until" -e "needs declared surfaces and patterns" -e "an empty pattern knob is a clean skip" -e "CANON_KIT_RESTATEMENT_PATTERNS" -- . ':!TASK-QUEUE.md' ':!.workflow' ':!docs/posts'`.

- `canon-kit/SPEC.md` §The enforcement catalog, new — the contract (delta 1).
- `canon-kit/SPEC.md` §Layout and configuration — the knob bullet (delta 1).
- `canon-kit/SPEC.md` §check-restatement-patterns — the pattern sources, the finding, the skips, the couples and the limit (delta 2).
- `canon-kit/README.md` — the gate's line (delta 2).
- `canon-kit/checks/check-restatement-patterns.gate` — the couples token and the `# spec:` line (delta 2).
- `canon-kit/gate-tests/check-restatement-patterns/good/` — the catalog with a missing match and an `off` match (delta 2).
- `canon-kit/gate-tests/check-restatement-patterns/bad/` — the catalog finding (delta 2).
- `native/src/knobs/canon_kit.rs` — the row and its empty-member refusal (delta 1).
- `native/src/main.rs` — the reader module's declaration (delta 1).
- `native/src/gates/restatement_patterns.rs` — the second source, the finding, the help line, the skip order and the tests (delta 2).
- `native/src/gates/mod.rs` — the row's knob list (delta 2).
- `lifecycle-kit/SPEC.md` §The audit roster — the class count (delta 3).
- `lifecycle-kit/SPEC.md` §The shipped classes — the lead and the third bullet (delta 3).
- `.workflow/release-declarations.md`, Knob changes: `CANON_KIT_ENFORCEMENT_CATALOGS` — new, default empty, the enforcement catalogs `check-restatement-patterns` reads anchors from and the `enforcement-catalog` audit class sorts against. Problem: a rule an owner's check enforces stayed restated in the surfaces each session loads. Probe: none decides it, since an empty knob changes nothing (deltas 1 and 2).
- `.workflow/surface-ceiling.txt` — the rows for canon-kit/SPEC.md, lifecycle-kit/SPEC.md and the new template, re-stamped with `--emit always-loaded --ceiling` (deltas 1, 2 and 3).
- `docs/check-graph.html` — the generated graph, regenerated for the descriptor's new couples token (delta 2).
- `docs/canon-kit/SPEC.md` — the generated mirror (deltas 1 and 2).
- `docs/canon-kit/README.md` — the generated mirror (delta 2).
- `docs/lifecycle-kit/SPEC.md` — the generated mirror (delta 3).

## Retired spellings

- `ships two classes` — the class count in §The audit roster and §The shipped classes (delta 3).
- `Neither class runs until` — §The shipped classes' two-class closing sentence (delta 3).
- `needs declared surfaces and patterns` — the canon-kit README's gate line (delta 2).
- `an empty pattern knob is a clean skip` — the one-source skip (delta 2).

## Definition of Done

- [ ] **Causal completeness** — every point of canon-kit/SPEC.md §The causal-completeness check holds for each new state, event, interface and obligation.
- [ ] **Instruction surfaces: instruction only** — the audit prompt states its steps and cites the owning sections. It restates neither the catalog's fields nor the sort's grounds.
- [ ] **Merged with no information lost** — the contract is stated once, in canon-kit/SPEC.md §The enforcement catalog. The gate section and the audit class cite it.
- [ ] **Run the system** — the fixture pair, the crate's reader and gate tests, and the contract's golden and malformed tests run green, and the battery runs green.
- [ ] **Amendment deleted** — this file removed on merge (`ls canon-kit/SPEC-*.md`).
- [ ] **Removals propagated** — `## Retired spellings` holds, and `check-amendment-retired-spelling` runs green.
- [ ] **Entry moved** — `enforcement-catalog-audit` moves to Done before the drain stage.
- [ ] **Gaps filed** — cross-component gaps discovered during the work filed as debt tasks (a build-time causal gap is resolved that session, not deferred).
