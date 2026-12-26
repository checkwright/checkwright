# SPEC amendment: a clean page-length run names what it did not measure

Amends **canon-kit/SPEC.md** §check-docs-page-length and §Layout and configuration, and **gate-sdk/SPEC.md** §The exemption-width policy, for queue entry `page-length-exclusion-report`, so that a long page cannot stand behind an exclusion or outside every pattern without the clean line saying so.

**Stage decisions:**

- **Two populations are reported apart.** A page an exclude entry drops was left out by a decision. A published page no pattern matches was left out by nobody. One number for both would hide the second behind the first.
- **"Published" is `CANON_KIT_LINK_ROOT`'s tree.** The kit already takes that knob as the docs tree, so no second one names it. A page whose front matter marks it `generated: true` is left out of the unmatched count: its length is its source's, and a tree of generated mirrors would drown the one page that matters. The mark is the one the kit's other readers take.
- **The report asserts nothing.** The counts move no verdict, and a page the report alone reads, unreadable, is counted with no length rather than turned into exit 3. The gate's subject stays the declared pages.
- **Judging an exclude entry is off by default.** An adopter may exclude a short generated page for good reason, and a kit default that reds it would refuse a tree for a choice the kit cannot read. This tree turns it on, with its generated pages bound.
- **`permanent:` is the one answer to the judgement.** It is the form the exemption arrays carry already. A `task:` binding does not exempt: the entry was meant for one rewrite, and a page back inside the bound is that rewrite done.
- **The binding is read by one new reader and still stripped for every other.** The exemption-width policy's promise, that a gate reading the knob meets the value alone, holds.

## What changes

### (1) The clean line reports what was left out {design-bearing} {user-facing: lead decision, 2026-12-25, accepting the ask as one unit}

§check-docs-page-length, the clean line's paragraph gains (**Not yet applied**):

> It then reports what the bound did not reach, in both its forms. **Excluded** pages are those a pattern matches and an exclude entry drops. **Unmatched** pages are the `*.md` files under `CANON_KIT_LINK_ROOT` no pattern matches, less those whose front matter carries `generated: true`. It gives each count, and names the longest page of each with its words. Exclude entries that drop no declared page are counted where there are any. None of it moves the verdict: a page only the report reads is counted without a length where it cannot be read, and an absent `CANON_KIT_LINK_ROOT` holds no page.

The line reads, the ceiling form taking the same tail:

> `DOCS-PAGE-LENGTH: clean (12 page(s), none past 1500 word(s), the longest docs/a.md at 1401; 2 excluded, the longest docs/b.md at 8281; 3 published outside every pattern, the longest docs/c.md at 2100; 1 exclude entry drops no page)`

With the bound `off` the line stays as it is, since nothing was measured.

`--emit lower-ceiling` shares the gate's measure of the declared pages and none of the report, so it reads no page more.

### (2) An exclusion that has done its work is a finding, where selected {design-bearing} {user-facing: lead decision, 2026-12-25, as delta 1, off by default}

§Layout and configuration, the knob row gains (**Not yet applied**): "`CANON_KIT_PAGE_LENGTH_STALE_EXCLUDE` — `off` (the default) or `on`: whether an exclude entry whose dropped pages are all within the bound is a finding."

§check-docs-page-length gains a bullet behind *The ceiling* (**Not yet applied**):

> - **A finished exclusion.** Under `CANON_KIT_PAGE_LENGTH_STALE_EXCLUDE` `on`, an exclude entry that drops at least one page, every one of them within the bound, is red: delete the entry, and the bound holds the page. One bound `permanent:<reason>` (gate-sdk/SPEC.md §The exemption-width policy) is never judged, a generated page's among them. One bound `task:<slug>` is, since the page back within the bound is the task done. An entry dropping no page is only counted, and a bound of `off` judges nothing. A page two entries drop is read for each.

- **Red** is one finding per entry, naming the entry as written without its binding, each page it drops with its words, and the bound. The help line is *delete the entry, or bind it with `permanent:<reason>` where the page is left out for good*. These findings print beside the pages' own.
- **Exit 3** gains, under `on` alone, a page an entry drops that cannot be read, since the entry could not be judged.
- **Exit 2** gains a value other than `off` or `on`, refused by the kit's table validator.

### (3) One gate reads a binding {design-bearing}

gate-sdk/SPEC.md §The exemption-width policy, the paragraph opening "The binding is read and stripped" gains its exception (**Not yet applied**): "so a gate reading the knob, in process or over the wire, meets the value alone, and a binding can be written before the policy is chosen. A gate whose subject is the exemption itself reads the binding through the crate's one binding reader: §check-gate-exemption-tasks reads `task:`, and canon-kit/SPEC.md §check-docs-page-length reads `permanent:`." The sentence "A `permanent:` value is never read for liveness." stands, since neither reading asks whether a reason is live.

In `native/src/knobs/mod.rs`, `task_bindings` becomes one filter over a reader that yields each class value with its binding, and the gate is the reader's second caller. No second parse of the forms is written.

### (4) This tree selects the judgement {mechanical}

`scripts/canon-config.knobs` sets the knob `on`. Its five excluded pages are generated, so each entry gains `permanent:generated`. Two of them are within the bound today, and unbound would be findings.

### (5) Cases and the declaration {mechanical}

- `canon-kit/gate-tests/check-docs-page-length.test.sh`:
  - The clean line, compared whole in both forms, with an excluded page and an unmatched one; a generated page left out of the unmatched count; an entry dropping no page; no `CANON_KIT_LINK_ROOT` on disk; an unreadable unmatched page, the verdict clean.
  - Under `on`: an entry whose page is within the bound reds and names it; a glob entry with one page past the bound passes; a page at exactly the bound counts as within it; `permanent:` passes and `task:` reds; an entry dropping no page passes; a bound of `off` passes; an unreadable dropped page is exit 3; the finding beside an over-long declared page.
  - The knob at another value is exit 2. At its default, every case that is clean today stays clean.
- The fixture pair's `good/expect.txt` takes the new line.
- In-crate tests hold the binding reader: a bound, an unbound and a defaulted value, and `task_bindings` unchanged over the same rows.
- `.workflow/release-declarations.md` gains, in the building commit, the clean line's new text and the new knob. No verdict moves at the default.

## Producers and consumers

- **The report.** Producer: the gate, over the two globs and `CANON_KIT_LINK_ROOT`. Consumer: whoever reads the battery's verbose line. No program parses it, by `grep -rn "DOCS-PAGE-LENGTH"` over the tree, which finds the gate, its suite and its fixture.
- **`CANON_KIT_PAGE_LENGTH_STALE_EXCLUDE`.** Producer: consumer config, else `off`. Consumers: the table validator and the gate.
- **The binding.** Producer: consumer config, on an exemption-class value. Consumers: `check-gate-exemption-tasks` for `task:` and this gate for `permanent:`.
- **The red.** Producer: the gate under `on`. Consumer: the author, who deletes the entry or binds it.
- **Reader roster.** From `grep -rn "CANON_KIT_PAGE_LENGTH"` over the tree: this SPEC, its mirror, the gate, its descriptor, its registry row, the knob table, `--emit lower-ceiling`, the suite, the fixture pair, `scripts/canon-config.knobs` and `docs/page-authoring.md`, whose rule names the bound alone and stands.
- **Red condition.** Observed: the clean line in this tree names 1 longest page and neither the five excluded pages nor the posts, and an excluded page of 234 words stands under a bound of 1500 with no finding.
- **No corpus narrows.** The declared pages are measured as today.

## Existing sections updated

- `canon-kit/SPEC.md` §check-docs-page-length — the clean line's paragraph (delta 1), the bullet, the red and the exits (delta 2).
- `canon-kit/SPEC.md` §check-docs-page-length, *No valve* — its last sentence adds that the entry is bound `permanent:` where the judgement is on (delta 2).
- `canon-kit/SPEC.md` §Layout and configuration — the knob (delta 2), and `CANON_KIT_LINK_ROOT`'s second reader (delta 1).
- `gate-sdk/SPEC.md` §The exemption-width policy — the exception (delta 3).
- `native/src/gates/docs_page_length.rs` and its registry row in `native/src/gates/mod.rs` — the walk and the two knobs joining the declared reads (deltas 1 and 2).
- `native/src/knobs/mod.rs` and `native/src/knobs/canon_kit.rs` — the binding reader, the row and its validator (deltas 2 and 3).
- `canon-kit/templates/canon-config.knobs` — the knob beside its siblings where the template lists them (delta 2).
- `scripts/canon-config.knobs` — the setting and the bindings (delta 4).
- `canon-kit/gate-tests/check-docs-page-length.test.sh` and the fixture pair — the cases (delta 5).
- `.workflow/release-declarations.md` — the bullets (delta 5).
- `.workflow/surface-ceiling.txt` — a re-stamp where a SPEC outgrows its ceiling (deltas 1, 2 and 3).
- `docs/` — both SPECs' mirrors and the projections that list a knob, each regenerated by the command its freshness gate prints (deltas 1, 2 and 3).

## Retired spellings

- None — the clean line keeps its lead word and its opening, and no name is dropped.

## Definition of Done

- [ ] **Causal completeness** — the knob, the binding and the report each have a producer and a consumer on the gate's ordinary run.
- [ ] **Instruction only** — the merged text states what is counted, what is judged and the remedy.
- [ ] **Declared** — the new line and the new knob stand in the release declarations.
- [ ] **Merged with no information lost** — each replaced sentence keeps what it held.
- [ ] **Behaviour pinned** — every case of delta 5 stands, and the fixture suites of canon-kit and gate-sdk are green.
- [ ] **Removals propagated** — none owed.
- [ ] **Gaps filed** — a finding outside this contract goes to the gap inbox.
- [ ] **Amendment deleted** — `ls canon-kit/SPEC-*.md` no longer lists this file.
- [ ] **Entry moved** — `page-length-exclusion-report` moved to Done in a stage before the drain stage.
