# SPEC amendment — the enforcement-catalog census asks first whether a rule's cause can go

Amends `lifecycle-kit/SPEC.md`, `lifecycle-kit/templates/audit/enforcement-catalog.md` and `doctrine-kit/DOCTRINE.md` for queue entry `always-loaded-rules-census`. An adopter asked for a recurring audit that sorts each always-loaded agent rule as gated, formalizable or guidance, so the formalizable ones become gate candidates. lifecycle-kit's `enforcement-catalog` class already is that census: it sorts each instruction-surface rule as enforced, enforceable or guidance against the catalogs of the checks an owner runs. Two things are missing. It never asks the question Enforcement-first ranks above a gate, whether the rule's cause could be removed. And the doctrine names no census, so an adopter looking for one from Enforcement-first does not reach it.

**The host is the shipped class (stage decision, not a ruling).** The entry offers a lifecycle-kit seed class or a drift-kit arm. The class exists and its sorts are the adopter's three, so a second census would be a second spelling of one question. An arm cannot judge whether a rule could be gated or its cause removed, and the class's judged sweep can. The sort list lives in lifecycle-kit/SPEC.md §The shipped classes, so the amendment cannot stay out of that file.

Refused:

- *Running the removal question without a catalog.* The class stops when no catalog is configured, and stays so. A rule's removability needs no catalog, but a census that sorted only removal would be a second class under one name.

## What changes

### (1) The `removable` sort {design-bearing} {user-facing: the enforcement-catalog audit reports each rule whose cause a change could remove, before it asks whether a gate holds the rule}

`lifecycle-kit/SPEC.md` §The shipped classes, the `enforcement-catalog` bullet, replaces "It sorts each rule it finds into one of three:" and its first sort with (**Not yet applied**):

> It sorts each rule it finds into one of four, asking them in order:
>
> - **removable** — a change to the consumer's tree would remove what makes the rule needed, such as a copy to delete, a surface to collapse or a convention to drop (doctrine-kit/DOCTRINE.md, Enforcement-first), so the rule goes with its cause and no check is owed. This sort comes first, whether or not a check holds the rule;
> - **enforced** — a check whose mode is `block` or `advise` holds the rule at the event the rule names, so the surface's statement is cut;

The **enforceable** and **guidance** sorts stand. Its sentence "Each finding names its sort, the owner, and the check's id where one holds the rule." gains "and, for a **removable** rule, the change that removes its cause."

### (2) The template asks it first {mechanical}

`lifecycle-kit/templates/audit/enforcement-catalog.md` step 4 becomes (**Not yet applied**):

> 4. **Sort each rule** as the class's entry in lifecycle-kit/SPEC.md §The shipped classes says, asking first whether a change would remove its cause: removable, enforced, enforceable or guidance. Skip a line `check-restatement-patterns` already reds. Edit nothing: cutting a statement, removing a cause or asking an owner is the item's, never the sweep's.

Step 5's "one `finding:` line per enforced or enforceable rule" becomes "one `finding:` line per removable, enforced or enforceable rule", and its naming clause gains "and the change that removes a removable rule's cause".

### (3) Enforcement-first names its census {mechanical}

`doctrine-kit/DOCTRINE.md`, Enforcement-first, its second paragraph, gains after the sentence naming the audit roster (**Not yet applied**):

> Its census over the always-loaded rules is lifecycle-kit's `enforcement-catalog` audit class, which asks of each rule first whether its cause can go and then whether a check holds it.

## Producers and consumers

- **Producers:** the sweep that runs from the template; the catalogs its owner writes, unchanged.
- **Consumers:** the findings record and the filing arm, which read the sort word as note prose and take a fourth word with no change (§The findings record, which checks a record's shape and holds a note to non-empty text alone); the item a finding becomes; an adopter reading Enforcement-first for its census.
- **Red on narrowing:** none. A sort is added, and the record's grammar is unchanged.
- **Release surface:** `.workflow/release-declarations.md` gains one `behavior` bullet for the sort.

## Existing sections updated

The roster is from `git grep -n -E "enforced, enforceable|enforceable or guidance|enforcement-catalog\b"` over the tracked tree outside `docs/posts`, read for each statement of the sort list.

- `lifecycle-kit/SPEC.md` §The shipped classes — delta 1.
- `lifecycle-kit/templates/audit/enforcement-catalog.md` — delta 2.
- `doctrine-kit/DOCTRINE.md`, Enforcement-first — delta 3.
- `.workflow/release-declarations.md` — delta 1.
- `docs/lifecycle-kit/SPEC.md`, `docs/doctrine-kit/DOCTRINE.md` and `docs/llms-full.txt` — deltas 1 and 3, regenerated.
- `docs/footprint.md` and `docs/value.md` — delta 2, regenerated, since the template is in the footprint's measured set (docs/generated-projections.md).

## Retired spellings

- None — "one of three" leaves with its sentence, and no name is retired.

## Definition of Done

- [ ] Deltas 1 to 3 merged with no information lost.
- [ ] The template's step 4 and the SPEC's sort list name the same four sorts in the same order.
- [ ] Battery and the lifecycle-kit and doctrine-kit suites green.
- [ ] No SPEC carries a date, a version history or this unit's slug.
- [ ] Markers gone, amendment deleted, gaps filed.
