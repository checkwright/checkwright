# SPEC amendment — per-family glob sets for check-rule-id-coverage

`check-rule-id-coverage` reads one declaring-glob set and one spec-glob set for every rule family, so one family's cite pattern runs over spec files only another family needs, and a consumer with several families reads false *cited twice* and *undeclared* findings. This amendment gives each side a keyed knob, keyed by family, whose pair replaces the shared set for that family. The shared knobs stay the default, so no existing verdict moves.

## What changes

### (1) Two keyed knobs, one per side, keyed by family {design-bearing} {user-facing: lead ruling 2026-12-14 in the set record, the filed contract kept and the names fixed here}

The table gains `CANON_KIT_RULE_ID_FAMILY_DECLARE_GLOBS` and `CANON_KIT_RULE_ID_FAMILY_SPEC_GLOBS`, both keyed and default empty, each row declaring the element packing `<family>=<globs>`: the separator `=`, a `family` field, and a `globs` field whose members are comma-separated. A pair is written `CANON_KIT_RULE_ID_FAMILY_SPEC_GLOBS[rule] = specs/rules/*.md,specs/index.md`. The packing is the shape `CANON_KIT_RESTATEMENT_SOURCES` declares for a keyed pair and `CANON_KIT_EMBED_LANGS` declares for a comma-listed field (`native/src/knobs/canon_kit.rs`, the two `Packing` consts), so the reads rows and `couples=` reach the globs through `knob:<NAME>.globs` (gate-sdk/SPEC.md §The `# graph:` manifest, a packed knob addressed by a declared field), the projection `check-reads-couples` already resolves (`native/src/gates/reads_couples.rs`, `resolve_filter`'s packed branch).

Replacement for canon-kit/SPEC.md §Layout and configuration, the `CANON_KIT_RULE_ID_*` bullet (**Not yet applied**):

> - `CANON_KIT_RULE_ID_DECLARE_GLOBS` and `CANON_KIT_RULE_ID_SPEC_GLOBS` — globs naming the declaring files and the spec files `check-rule-id-coverage` reads for every family, default empty. `CANON_KIT_RULE_ID_FAMILY_DECLARE_GLOBS` and `CANON_KIT_RULE_ID_FAMILY_SPEC_GLOBS` — keyed by family, default empty, each pair packed `<family>=<glob>[,<glob>…]` with a declared `globs` field: one family's own set on that side, replacing the shared one. `CANON_KIT_RULE_ID_DECLARES` and `CANON_KIT_RULE_ID_CITES` — keyed, default empty: per rule family, the one-group ERE that declares an id and the one that cites it. `CANON_KIT_RULE_ID_HOMES` — `one` (default) or `any`: how many spec files may cite a declared id. The table validator holds the two pattern knobs to one key set and each value to the one-group shape, holds each family-glob key to a family and its `globs` field to at least one glob, refuses a set family whose resolved glob set on either side is empty, and refuses any other home count (§check-rule-id-coverage). `check-comment-tier` reads each family's declaring set and declare pattern too, to bless a declaring comment (§check-comment-tier).

### (2) Each family reads its own resolved sets {design-bearing}

A family's **declaring set** is the files its own `CANON_KIT_RULE_ID_FAMILY_DECLARE_GLOBS` pair names, else the files `CANON_KIT_RULE_ID_DECLARE_GLOBS` names, and its **spec set** is resolved the same way on the spec side. A family pair **replaces** the shared set on its side and never unions with it, so a family narrowed to its own specs stops reading the others'. The two sides resolve independently. The three findings are judged per family over that family's two sets, so *cited twice* counts homes among the family's own spec files, and *undeclared* reads only the family's own declaring files. The clean line's file counts become the union over families.

Replacement for canon-kit/SPEC.md §check-rule-id-coverage, the paragraph opening **The two sides.** (**Not yet applied**):

> **The two sides.** A **rule family** is a key of `CANON_KIT_RULE_ID_DECLARES` and of `CANON_KIT_RULE_ID_CITES`. Its **declaring files** are those its pair in `CANON_KIT_RULE_ID_FAMILY_DECLARE_GLOBS` matches, else those `CANON_KIT_RULE_ID_DECLARE_GLOBS` matches, and its **spec files** are resolved the same way from `CANON_KIT_RULE_ID_FAMILY_SPEC_GLOBS` and `CANON_KIT_RULE_ID_SPEC_GLOBS`, each walked through the pruning walk. A family's own pair replaces the shared set on its side, never adding to it, so a family whose specs live apart reads only them. Each pattern is an ERE holding exactly one group, the one-group capture shape gate-sdk/SPEC.md §The POSIX ERE matcher admits, and the group's text is the **id**. A line of a family's declaring file matching its declare pattern **declares** the id, and a line of its spec file matching its cite pattern **cites** it. Each line is matched whole, each leftmost-longest match found in turn, as in §check-task-label-resolution. Fenced code is skipped in a markdown file on either side, since a quoted example neither declares nor cites, and the cite side is any file the glob names, since a consumer may keep its specs in another format. A file in both of a family's sets is read as both. **Honest limit:** a stale citation in a file outside its family's spec set goes unseen, the price of the narrowing.

And the **What reds.** lead sentence gains the scope: "Per family, over that family's own two sets, three findings, each naming the family and the id:" (**Not yet applied**).

### (3) The validator's refusals {design-bearing} {user-facing: lead ruling 2026-12-14 in the set record, the filed contract}

Three refusals join the validator at exit 2, each naming the knob and the key: a family-knob key naming no family (no key of `CANON_KIT_RULE_ID_DECLARES`); a pair whose `globs` field holds no glob; and a set family whose **resolved** declaring or spec glob set is empty, which replaces the current rule refusing a set family when either shared glob set is empty. So a consumer whose every family carries both pairs may leave the shared knobs empty.

Replacement for canon-kit/SPEC.md §check-rule-id-coverage, the paragraph opening **Configuration.** (**Not yet applied**):

> **Configuration.** Every family and glob knob defaults empty, and an empty `CANON_KIT_RULE_ID_DECLARES` is the clean skip, whose clean line says no rule family is configured. The table validator refuses at exit 2, naming the knob and the family (§Layout and configuration): unequal key sets in the two pattern knobs, a pattern outside the one-group shape, a `CANON_KIT_RULE_ID_HOMES` value other than `one` or `any`, a family-glob key naming no family, a family-glob pair whose `globs` field holds no glob, and a set family whose resolved declaring or spec glob set is empty. The crate's unit tests hold that path, which a `bad/` case held to exit 1 cannot express. An unreadable file exits 3.

### (4) check-comment-tier blesses a declaration in its own family's declaring set only {design-bearing}

The shared `Declaring` reader (`native/src/gates/rule_id_coverage.rs`) carries a declaring-file set per family, and a line is a rule-id declaration only where a family whose declaring set holds the file matches it. `check-comment-tier` keeps reading the gate's own reader, so the two gates cannot disagree about which comments declare.

Replacement for canon-kit/SPEC.md §check-comment-tier, the **rule-id declaration** bullet's first sentence (**Not yet applied**):

> - A **rule-id declaration** is a full-line comment §check-rule-id-coverage reads as declaring an id: a line of one of a family's own declaring files holding a match of that family's `CANON_KIT_RULE_ID_DECLARES` pattern.

The rest of the bullet is kept as written.

### (5) Reads rows, couples and knob rosters take the family knobs by projection {mechanical}

`native/src/gates/mod.rs`: the `check-rule-id-coverage` reads rows and `COMMENT_TIER_ROOTS` each gain `glob:knob:<NAME>.globs` rows beside their shared rows, and both members' knob slices gain the two names. `checks/check-rule-id-coverage.gate` gains `knob:CANON_KIT_RULE_ID_FAMILY_DECLARE_GLOBS.globs` and `knob:CANON_KIT_RULE_ID_FAMILY_SPEC_GLOBS.globs` in `couples=`, and `checks/check-comment-tier.gate` gains the declare-side token. The closing **Declared by** paragraph of §check-rule-id-coverage names the four tokens, and §check-comment-tier's names the declare-side pair (**Not yet applied**).

### (6) The fixture pair extends to a family-narrowed set {mechanical}

The family names stay the pair's neutral `rule` and `limit`. `good/` gains a `limit` family whose spec pair names a directory of its own, and a file in the shared spec set citing an id shaped like a `limit` id that only the narrowed family would otherwise read: green, where the shared set alone would red it *undeclared*. `bad/` gains a finding inside a narrowed family's own spec set, so the narrowing is shown reading, not skipping. The three refusals of delta 3 take unit tests beside the existing validator tests (`native/src/knobs/canon_kit.rs`), and a `Declaring` test holds a declaration in another family's declaring set unblessed. The closing paragraph's pair description names the new cases (**Not yet applied**).

## Producers and consumers

- **Producer:** the canon-kit knob table, two keyed rows with a declared packing; a consumer's knob file writes the pairs.
- **Consumers:** `check-rule-id-coverage` (per-family walks and judging), `check-comment-tier` (through the shared `Declaring` reader), `check-reads-couples` and `check-graph` (the reads rows and `couples=` through the `globs` field), `--emit-knob-roster` and `check-docs-cmd` (the rows, by projection), the canon-kit table validator.
- **Release surface:** the next release note's *Knob changes* names the two knobs, new and default empty; no existing knob's meaning moves.

## Existing sections updated

The roster is from `grep -rn 'RULE_ID' --include=*.rs --include=*.gate --include=*.knobs --include=*.md .` over the tree at the spec stage's entry, release posts excluded as dated records.

- `canon-kit/SPEC.md` §Layout and configuration — delta 1.
- `canon-kit/SPEC.md` §check-rule-id-coverage — deltas 2, 3, 5, 6.
- `canon-kit/SPEC.md` §check-comment-tier — deltas 4, 5.
- `docs/canon-kit/SPEC.md` — all deltas, by regenerating the mirror (docs/generated-projections.md).
- `native/src/knobs/canon_kit.rs` — deltas 1, 3.
- `native/src/gates/rule_id_coverage.rs` — deltas 2, 4.
- `native/src/gates/mod.rs` — delta 5.
- `canon-kit/checks/check-rule-id-coverage.gate` — delta 5.
- `canon-kit/checks/check-comment-tier.gate` — delta 5.
- `canon-kit/gate-tests/check-rule-id-coverage/` — delta 6.

## Retired spellings

- None — every name is new, and the shared knobs keep their names and meaning.

## Definition of Done

- [ ] The two keyed rows with their packing, the per-family resolution, the three refusals and the per-family `Declaring` reader land, each with its unit test.
- [ ] The SPEC passages above replace their originals, the mirror is regenerated, and every **Not yet applied** marker here is gone.
- [ ] The fixture pair holds the narrowed family green and its own-set finding red.
- [ ] Battery and suites — `bash gate-sdk/bin/build-native.sh`, the full battery green, and the canon-kit fixture suite run.
- [ ] The entry moves to Done at a stage before the drain stage, in the build commit that lands the last item.
