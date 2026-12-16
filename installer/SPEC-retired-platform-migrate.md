# SPEC amendment — a platform a release drops reads as an act owed

The queue entry `retired-platform-class` reports that the machine-readable release record classes a retired platform `additive`, and the releases table's "Action on upgrade" cell reads the same rule. A consumer on that platform is refused by the release, and both surfaces tell it nothing is owed.

**A dropped platform takes `migrate` (stage decision, not a ruling).** `change` says whether taking the release needs an act of its own. A consumer on a dropped platform must act: it stays on the last release that carried it, or it moves host.

- A new value, such as `retired`, was refused. Schema `1` is frozen, so a third value is schema `2`, and every reader built on `1` would refuse the whole record to learn one more word.
- Classing every platforms bullet `migrate` was refused. An added platform asks nothing of anyone already installed.

**The rule reads the text composition derives.** A platforms bullet is transcribed from `check-release-declaration-parity`'s table diff, and that text already opens with what happened: `added:`, `removed (was …)`, `Minimum <old> → <new>` or `Status <old> → <new>`. Nothing new is written for the rule to read.

- A keyword in the authored behavior bullet was refused. It is prose, and the one derived fact sits two sections above it.
- Re-reading the platforms table at the cut was refused. The note is the record's one source, and the table is another file at another commit.

**A raised minimum takes `migrate` with it (stage decision, not a ruling).** It ends support for a host the last release ran on, the same harm by a smaller step. The derived text does not say which way a minimum moved, so a lowered one reads `migrate` too. That costs a reader one needless look, where the other error costs a broken upgrade. A moved Status is `additive`: it says how a platform is proven, and no host gains or loses the release by it.

**Published bodies stay as they are (stage decision, not a ruling).** A body is derived at its cut by that tag's own binary. Correcting one by hand would put on the host a record no producer wrote, and a re-run of that tag's workflow would write the old one back. The one published note that drops a platform already reads `yes` in the table and already carries `migrate` items, so no consumer reading either one was told the release is free.

## What changes

### (1) The action rule reads a platforms bullet {design-bearing} {user-facing: the 2026-12-16 lead decision that the unit covers the body's class and the table's cell}

`bullet_needs_action` in `native/src/emit/release_table.rs` answers true for a `platforms` bullet whose text after the lead token and its dash opens `removed` or `Minimum`. The two openings become constants in `native/src/declaration.rs`, and `changed()` in `native/src/gates/release_declaration_parity.rs`, which spells them inline today, writes its text from them, so the writer and the reader share one spelling. `after_lead_token` there returns the text with its leading dash, so the reader strips the dash and the whitespace before it compares. `native/src/emit/release_body.rs` calls the same function and needs no edit of its own.

`installer/SPEC.md` §The releases table, bullet **Action on upgrade**, re-phrases (**Not yet applied**):

> - **Action on upgrade** is `yes` where one bullet of the note asks for an act: any `gates` bullet; a `knobs` bullet that is a rename or removal, carrying `→` after its lead token and before its `Problem:` label, so a removal naming several knobs before one arrow counts; or a `platforms` bullet whose derived text opens `removed` or `Minimum`, a platform dropped or its minimum moved. Otherwise it is `no`. **Honest limit:** the derived text does not say which way a minimum moved, so a lowered one reads `yes`.

`installer/SPEC.md` §The release body, the **`item`** bullet's sentence on `change` re-phrases (**Not yet applied**):

> `change` is `migrate` where §The releases table's "Action on upgrade" rule holds for that bullet alone, and `additive` otherwise.

Its next sentence, that a record carries a `migrate` item exactly when the table's row reads `yes`, stays true and stays.

`docs/releases.md`'s sentence on the column re-phrases (**Not yet applied**):

> **Action on upgrade** says whether a clean upgrade may turn a gate red, leave a knob you set renamed or removed, or stop supporting a system you run on.

The unit test beside the rule gains the four derived texts, two true and two false. The body's test gains a note that drops one platform and adds another, its two items classed apart. No published row moves, so `check-release-table-fresh` stays green without a rewrite.

### (2) The parity gate holds the text the rule reads {design-bearing} {user-facing: the same decision, as the rule's producer}

Arm P of `check-release-declaration-parity` holds the note's triples alone, so a note could name a dropped triple and say nothing the rule reads. For each triple on both sides, the arm now holds that the bullet's text after its lead token and dash **opens with** the text the diff derives. Prose after it stays free.

A bullet that opens otherwise is a finding naming the triple, under the same printed list of derived bullets to transcribe. The finding line reads *on both, the note's text does not open with the derived one*.

`gate-sdk/SPEC.md` §check-release-declaration-parity, paragraph **Arm P derives Platforms**, gains after its sentence on the triples (**Not yet applied**):

> Each shared triple's bullet opens with the text the diff derives, which the releases table and the release record read for their action rule (installer/SPEC.md §The releases table). What follows that text is the composing session's.

`installer/SPEC.md` §The upgrade contract, bullet **Platforms**, gains: *The bullet opens with the text the gate prints, and any prose follows it.*

The fixture's `bad/` note carries `None.` in Platforms, which is the dropped case and stays. A unit test holds the new finding on a bullet with the right triple and another text, and on one that adds prose after the derived text. The `good/` pair already transcribes both moved rows, so it proves the passing value.

### (3) The release declaration {mechanical} {user-facing: the same decision}

`.workflow/release-declarations.md` gains two entries:

- under `behavior`, the release record and the releases table: a dropped platform or a moved minimum now reads `migrate` and `yes`. Its probe is `none`, since the record of the next release is the first to carry it;
- under `gates`, `check-release-declaration-parity`: a platforms bullet that does not open with the derived text reds. Its probe is the installer's `impact`.

## Producers and consumers

- **Producers:** `changed()` in the parity gate writes the derived text, and the composing session transcribes it.
- **Consumers:** `bullet_needs_action`, read by the releases table and by the release-body arm. A reader of the Releases API acts on `change`, whose two values stay. `check-release-body` validates the value against the same pair.
- **Red on narrowing:** arm P narrows what a note under composition may say. It is dormant while every note is tagged, so nothing reds here at landing. The passing value is the printed bullet.
- **Release surface:** delta 3.

## Existing sections updated

The roster is from `git grep -n -E "Action on upgrade|bullet_needs_action|platforms-table diff"` over the tracked tree outside `docs/posts`.

- `installer/SPEC.md` §The upgrade contract — delta 2.
- `installer/SPEC.md` §The releases table and §The release body — delta 1.
- `gate-sdk/SPEC.md` §check-release-declaration-parity — delta 2.
- `docs/releases.md` — delta 1, its prose alone.
- `native/src/emit/release_table.rs` and `native/src/emit/release_body.rs` — delta 1, the second in its tests.
- `native/src/declaration.rs` — delta 1.
- `native/src/gates/release_declaration_parity.rs` — deltas 1 and 2.
- `.workflow/release-declarations.md` — delta 3.
- `.workflow/surface-ceiling.txt` — deltas 1 and 2, re-stamped by `--emit always-loaded --ceiling` in the commit that grows a governed SPEC, since `check-surface-ratchet` reds on growth until it is.
- `docs/installer/SPEC.md`, `docs/gate-sdk/SPEC.md` and `docs/llms-full.txt` — deltas 1 and 2, regenerated.

## Retired spellings

- None — no name is retired; a rule gains a role.

## Definition of Done

- [ ] Deltas 1 to 3 merged with no information lost: the two contracts, the rule, the gate, their tests, the page's sentence and the declarations.
- [ ] `--emit release-table` prints the page's block unchanged.
- [ ] No published Release body is written.
- [ ] No SPEC carries a date, a version history or this unit's slug.
- [ ] Markers gone, amendment deleted, battery and the gate-sdk suite green, gaps filed.
