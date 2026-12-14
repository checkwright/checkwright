# SPEC amendment — a restating page may name its source

`check-docs-restatement-parity` pairs each declared page with the `README.md` in its own directory. A page restating a README elsewhere, such as a setup page under the docs tree restating the root README's flags, has no such sibling, and declaring it exits 2 as a configuration error. This amendment adds a keyed knob mapping a page to its source file. The sibling README stays the default pairing.

## What changes

### (1) `CANON_KIT_RESTATEMENT_SOURCES` maps a declared page to its source {design-bearing} {user-facing: a new keyed knob, default empty, under which every page pairs as today}

canon-kit/SPEC.md §check-docs-restatement-parity, the **Source** bullet, is replaced with (**Not yet applied**):

> - **Source:** the file `CANON_KIT_RESTATEMENT_SOURCES` maps the page to, else the `README.md` in the page's own directory. The knob is keyed by the page's repo-relative path, as the page glob's walk spells it, and its value is the source's repo-relative path. The default pairing needs no layout knowledge beyond the page glob. Under the reference-link mirror topology (§The reference-link grammar) that sibling is the generated mirror of the kit-root README. A page restating a file elsewhere, such as the root README, names it in the map. **A declared page with no source is exit 2**, naming the page: one the map does not name and with no `README.md` beside it, or one the map names with a source that is not a file. A declared restating page with no source is a configuration error rather than a pass. A `bad/` fixture is held to exit 1, so the module's unit test asserts this arm.

- **Keyed by page path, not by glob.** A source is per page, and a glob key would let two keys match one page with no rule for which wins. A page path is a key the keyed-knob grammar admits (gate-sdk/SPEC.md §The knob file), and the map stays a list a reader can check line by line.
- **A key naming no declared page.** The gate refuses it at exit 2, naming the key. A stale key would otherwise sit unread after its page was renamed or dropped from the glob. The check runs in the gate, since only the gate's page walk knows the declared set; the table validator refuses an empty key or value.

canon-kit/SPEC.md §Layout and configuration gains, after the `CANON_KIT_RESTATEMENT_PAGES` bullet (**Not yet applied**):

> - `CANON_KIT_RESTATEMENT_SOURCES` — keyed, page path to source path, default empty: the source `check-docs-restatement-parity` holds a declared page to where it is not the `README.md` beside the page.

### (2) The gate's declaration couples the mapped sources {mechanical}

- **The row.** `native/src/knobs/canon_kit.rs` declares `CANON_KIT_RESTATEMENT_SOURCES` as a keyed row packed on `=` into the fields `page` and `source` (gate-sdk/SPEC.md §The `# graph:` manifest, the packed keyed row).
- **Couples.** `canon-kit/checks/check-docs-restatement-parity.gate` adds `knob:CANON_KIT_RESTATEMENT_SOURCES.source`, so an edit to a mapped source fires the gate as an edit to a sibling README does. A packed knob is addressed by a field, never whole (gate-sdk/SPEC.md §The `# graph:` manifest), and the `page` field's members are pages `knob:CANON_KIT_RESTATEMENT_PAGES` already couples.
- **Registry.** The member's row in `native/src/gates/mod.rs` declares the knob among those it reads. A mapped source is read as one file, not walked, so the read roots are unchanged.
- **SPEC.** The **Red** paragraph's descriptor sentence names the new couple beside `knob:CANON_KIT_RESTATEMENT_PAGES` and `*/README.md`.

### (3) The fixture and unit cases hold the map {mechanical}

- **good/** declares a page in a directory with no README and maps it to a source holding every token the page carries.
- **bad/** maps a page to a source missing one of the page's tokens, red on the existing missing-token finding.
- **Unit tests** in `native/src/gates/docs_restatement_parity.rs` assert exit 2 for a key naming no declared page and for a mapped source that is not a file, and that a mapped page with a README beside it is held to the mapped source.

## Producers and consumers

- **The map.** Producer: the consumer's canon-kit config. Consumers: `check-docs-restatement-parity`, which pairs each page through it and refuses a stale key; `check-graph` and the commit-time hook through the `.source` couple; the knob roster.
- **The source file.** Producer: the consumer's tree. Consumer: the gate, reading it whole as it reads a sibling README today.
- **Red conditions on the narrowing.** None narrows: a page the map names is held to a file it could not be held to before, and an unmapped page pairs as today.

## Existing sections updated

- `canon-kit/SPEC.md` — §check-docs-restatement-parity's **Source** bullet and **Red** paragraph, §Layout and configuration's knob roster (deltas 1, 2).
- `docs/canon-kit/SPEC.md` — the mirror, regenerated (deltas 1, 2).
- `native/src/knobs/canon_kit.rs` — the keyed packed row (delta 2).
- `native/src/gates/docs_restatement_parity.rs` — the pairing, the stale-key refusal and the unit tests (deltas 1, 3).
- `native/src/gates/mod.rs` — the member's declared knobs (delta 2).
- `canon-kit/checks/check-docs-restatement-parity.gate` — `couples=` (delta 2).
- `canon-kit/gate-tests/check-docs-restatement-parity/` — the `good/` and `bad/` cases (delta 3).
- `docs/check-graph.html` and any knob-roster projection — regenerated by their owning commands, as `docs/generated-projections.md` rosters them (all deltas).

The roster is from `grep -rn "RESTATEMENT_PAGES" --include=*.rs --include=*.gate --include=*.md .` over the tree at rev 78c5aed07.

## Retired spellings

- None — the sibling-README pairing stays the default and no knob or field is renamed.

## Definition of Done

- [ ] **Causal completeness** — every point of canon-kit/SPEC.md §The causal-completeness check holds for the map.
- [ ] **Merged with no information lost** — each addition re-phrases the canonical-spec text it refines rather than appending to it.
- [ ] **Amendment deleted** — this file removed on merge (`ls canon-kit/SPEC-*.md`).
- [ ] **Removals propagated** — none declared, and none made.
- [ ] **Battery and suites** — the full battery green and the canon-kit fixture suite run.
- [ ] **Gaps filed** — cross-component gaps discovered during the work filed as debt tasks.
