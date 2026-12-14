# SPEC amendment — check-md-line-width holds out every kit's generated block

`check-md-line-width` has no exemption for generated content. A tree that installs doctrine-kit's digest into its instructions file and holds that file to a width reds on lines it did not author. The digest is one line per rule by doctrine-kit's design, and its block is regenerated whole on every install. The same holds for every adopt arm's clause blocks. This amendment rules that the gate skips **every kit's begin/end marker block**, read through canon-kit's one generated-region reader. The reader's name grammar widens to the adopt arms' `<kit>:<clause>` form so it reads that form at all.

The exempt set was ruled against two alternatives:
- Doctrine-kit's markers alone would put another kit's literal in canon-kit, the cross-kit literal the provenance seam bars (gate-sdk/SPEC.md §The provenance seam).
- No aggregate marker roster exists to read. Each adopt member derives its own clauses, and the doctrine and lifecycle blocks predate the adopt contract (gate-sdk/SPEC.md §The adopt-arm contract). The marker grammar is the one property every installer's block shares.

## What changes

### (1) The generated-region reader owns one marker grammar, `<kit>:<clause>` names included {design-bearing} {user-facing: an adopt arm's clause blocks are now held out of the prose gates, as a single-name block already is}

canon-kit/SPEC.md §The shared spec adapters gains, before **The prose unit, the sentence split and the phrase stream** (**Not yet applied**):

> - **The generated region.** A **marker** is a line whose whole trimmed content is `<!-- <name>:begin -->` or `<!-- <name>:end -->`. A `<name>` is one or more segments of ASCII letters, digits, `_` and `-`, joined by single `:`, so a single-name installer's block (`<!-- <kit>:begin -->`) and an adopt arm's clause block (`<!-- <kit>:<clause>:begin -->`, gate-sdk/SPEC.md §The adopt-arm contract) are both regions. A region runs from a begin marker through the next end marker, both markers included. Prose naming a marker inside a sentence opens nothing. Every gate holding generated regions out reads them through `spec::is_gen_marker`, so no two gates disagree on what a region is. A region is its emitter's to fix: a gate grading it would force an edit the next regeneration reverts.

- **Why the grammar widens.** The reader admitted `[A-Za-z0-9_-]` names only, so a clause marker, whose name carries `:`, was prose to every gate. The gate sections already spell the region as `<!-- name:begin -->` with no restriction on the name. The code was narrower than its owner doc, and the doc now states the grammar the code will take.
- **The readers the widening reaches.** These are §check-prose-tells, §check-prose-bounds and §check-duplicate-text through the prose unit, and §check-command-liveness, §check-citation-link and §check-restatement-patterns through their own line loops. Each section's region sentence then points at this bullet instead of restating the marker form.
- **Honest limit.** A begin marker with no end holds out the rest of its file. A hand-typed lone begin can therefore hide prose from every gate reading regions. A writer through gate-sdk's marker module refuses such a target (gate-sdk/SPEC.md §lib/inject.sh), so only a hand edit produces one.

### (2) `check-md-line-width` exempts a generated region {design-bearing} {user-facing: a width-gated file carrying an installed block reads green on that block}

canon-kit/SPEC.md §check-md-line-width, the exempt list, gains after the front-matter bullet (**Not yet applied**):

> - a line inside a generated region, its markers included (§The shared spec adapters), since a region is regenerated whole and its line shape is its emitter's: doctrine-kit's digest is one line per rule by design, and an adopt arm's clause is the kit's text verbatim. The width a consumer sets binds the prose it authors.

- **No knob.** The exemption is every consumer's. A width-gating consumer who wants a generated block wrapped asks its emitter, the owner of the line shape, rather than reddening on lines no edit of its own can keep.
- **The reader.** `scan` in `native/src/gates/md_line_width.rs` tracks a region through `spec::is_gen_marker` beside its fence and front-matter tracking. A marker inside a fence is fence content, as every other region reader treats it.

### (3) doctrine-kit states the width-gated install {mechanical}

doctrine-kit/SPEC.md §install-doctrine replaces "Each paragraph is one line, so a consumer gating unwrapped markdown installs green." with (**Not yet applied**):

> Each paragraph is one line, so a consumer gating unwrapped markdown installs green. A consumer holding the file to a width installs green too: the block is a generated region, which canon-kit's width gate holds out (canon-kit/SPEC.md §check-md-line-width).

### (4) The fixtures and unit tests hold the region {mechanical}

- **`is_gen_marker`'s unit test** in `native/src/spec.rs` admits `widget-kit:clause` and `widget-kit`. It refuses an empty segment (`a::b`, `:a`, `a:`), a name carrying a space, and a marker sharing its line with prose.
- **check-md-line-width `good/`** carries an over-width line inside a single-name region and one inside a two-segment region, both under generic `widget-kit` names, the fixture vocabulary.
- **check-md-line-width `bad/`** carries an over-width line after a begin marker named inside a sentence, which opens nothing and reds.
- **check-prose-tells `good/`** holds a tell inside a two-segment region, so the widening is shown on a prose gate as well.

## Producers and consumers

- **The marker grammar.** Producers: gate-sdk's marker module and every installer riding it: the adopt arms, `--install-doctrine`, `--install-lifecycle`, and the generators writing marked projections. Consumer: `spec::is_gen_marker`, read by the seven gates delta 1 and delta 2 name.
- **The width exemption.** Consumer: the width-gating adopter, whose installed blocks no longer red. Producer: the region reader.
- **Red conditions on the narrowing.** The widening narrows six prose gates' corpora by the lines inside clause blocks. A tell or a stale command inside a clause block now goes unread where it reddened before. That text is the kit's verbatim clause, held byte-for-byte by its parity gate, so the repair was always to the kit's clause source, which those gates read where a consumer's globs name it.

## Existing sections updated

- `canon-kit/SPEC.md` — §The shared spec adapters, the generated region bullet (delta 1). The region sentences of §check-command-liveness's Corpus bullet, §check-restatement-patterns, §check-citation-link and §check-prose-tells' hold-out list now point at it (delta 1). §check-md-line-width's exempt list and its fixture paragraph (deltas 2, 4).
- `doctrine-kit/SPEC.md` — §install-doctrine, the one-line-paragraph sentence (delta 3).
- `docs/canon-kit/SPEC.md`, `docs/doctrine-kit/SPEC.md` — the mirrors, regenerated (all deltas).
- `native/src/spec.rs` — `is_gen_marker`'s name grammar and its unit test (deltas 1, 4).
- `native/src/gates/md_line_width.rs` — the region tracking in `scan` (delta 2).
- `canon-kit/gate-tests/check-md-line-width/`, `canon-kit/gate-tests/check-prose-tells/good/` — the fixture cases (delta 4).

The reader roster is from `grep -rn "is_gen_marker" native/src` over the crate at rev b194fc9ef. The section roster is from `grep -n "name:begin" canon-kit/SPEC.md doctrine-kit/SPEC.md` at the same rev.

## Retired spellings

- None — every marker spelled today keeps its meaning; the grammar only admits a name it refused.

## Definition of Done

- [ ] **Causal completeness** — every point of canon-kit/SPEC.md §The causal-completeness check holds for the marker grammar and the exemption.
- [ ] **Merged with no information lost** — each addition re-phrases the canonical-spec text it refines rather than appending to it.
- [ ] **Amendment deleted** — this file removed on merge (`ls SPEC-*.md`).
- [ ] **Removals propagated** — none declared, and none made.
- [ ] **Battery and suites** — the full battery green, and the canon-kit and doctrine-kit fixture suites run, since `native/src/spec.rs` is shared by every canon-kit prose gate.
- [ ] **Gaps filed** — cross-component gaps discovered during the work filed as debt tasks.
