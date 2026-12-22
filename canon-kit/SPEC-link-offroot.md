# SPEC amendment: the off-root link rule follows how the docs are served

Amends **canon-kit/SPEC.md** §Layout and configuration, §The reference-link grammar and §check-docs-link-convention for queue entry `docs-link-offroot-knob`, so that a consumer whose docs are served together with the rest of the tree can turn the off-root rule off.

The rule refuses a relative link from a docs page to a file outside the docs root, because that link 404s on a site serving the docs root alone. That is one way to serve docs. A consumer who reads them in the repository browser, or serves the whole tree, has working links there and must carry a valve on each one.

**Stage decisions:**

- **The knob names the serving model, and has two values.** `blob`, the default, is a docs root served alone, where a target outside it is cited by its blob link. `off` is a docs root served with its tree, where a relative link works.
- **`off` switches one rule.** The directory rule and the anchor rule say how a page cites, not where it is served, so both still apply to an off-root link.
- **No valve or per-page form is added.** The valve per link exists, and a site is served one way.

## What changes

### (1) `CANON_KIT_LINK_OFFROOT` selects the off-root rule {design-bearing} {user-facing: lead decision, 2026-12-22, accepting an adopter's ask as this one knob with its default unchanged}

A scalar row in `native/src/knobs/canon_kit.rs`, beside `CANON_KIT_LINK_ROOT`, takes `blob` (the default) or `off`. Any other value is malformed config, refused as `CANON_KIT_DOD_MODE`'s is. In `native/src/gates/docs_link_convention.rs` the off-root branch is taken only under `blob`. Under `off` the link goes on to the anchor rule.

One consequence is new under `off` and is meant: a kit page's anchorless back-link to its own `README.md` or spec outside the docs root was reported as off-root, and is now reported by the anchor rule.

canon-kit/SPEC.md §Layout and configuration gains two bullets before `CANON_KIT_MIRROR_ROOT` (**Not yet applied**):

> - `CANON_KIT_LINK_ROOT` — the docs tree `check-docs-link-convention` walks, default `docs`.
> - `CANON_KIT_LINK_OFFROOT` — how that tree is served: `blob` (the default), alone, so a target outside it is cited by its blob link; or `off`, together with the rest of the tree, where a relative link works and the off-root rule asserts nothing (§check-docs-link-convention).

The `CANON_KIT_MIRROR_ROOT` bullet says "so the mirror's links stay on-root, which `check-docs-link-convention`'s off-root rule holds". It reads (**Not yet applied**) "so the mirror's links stay on-root, which `check-docs-link-convention`'s off-root rule holds under `CANON_KIT_LINK_OFFROOT=blob`".

§The reference-link grammar, the source-reference bullet's sentence reads (**Not yet applied**): "A relative link into the unrendered tree would 404 on a site serving `docs/` alone, and `check-docs-link-convention`'s off-root rule holds that prescription. A site served with its whole tree sets `CANON_KIT_LINK_OFFROOT` to `off` and may cite a source relatively."

§check-docs-link-convention, the **No off-root relative link** bullet gains after its first sentence (**Not yet applied**): "The rule applies under `CANON_KIT_LINK_OFFROOT=blob`, the default. Under `off` an off-root link is judged by the other two rules alone, and `check-md-refs` still resolves it."

### (2) The report names the knob and claims only what it judged {mechanical} {user-facing: follows delta 1, whose knob it reports, lead decision, 2026-12-22}

The off-root rule's help line ends by naming the other remedy: a site served together with its tree sets `CANON_KIT_LINK_OFFROOT = off`. Under `off` the clean line says "off-root links not judged (CANON_KIT_LINK_OFFROOT=off)" where it says "no off-root relative target". Under `blob` the clean line keeps its bytes.

§check-docs-link-convention's paragraph **Each rule carries its own `help:` line** gains (**Not yet applied**): "The off-root rule's names `CANON_KIT_LINK_OFFROOT` too, since the adopter it first reds may serve the docs another way."

### (3) Cases and the declaration {mechanical}

`canon-kit/gate-tests/check-docs-link-convention.test.sh` gains, with the knob set to `off`: a relative link to an existing file outside the root is clean, and the clean line names the knob; a directory target outside the root is still the directory rule's one finding; an anchorless back-link from `docs/<kit>/index.md` to that kit's README outside the root is the anchor rule's finding, and an anchored one is clean. A value outside the two exits 2 naming both. With the knob unset, case A also asserts the help line's knob name. The two fixture trees do not change.

`.workflow/release-declarations.md` gains a behavior bullet in the building commit (gate-sdk/SPEC.md §upgrade-smoke), naming the knob, its two values and the unchanged default.

## Producers and consumers

- **The knob.** Producer: the consumer's `canon-config.knobs`, or the row's default. Consumer: `check-docs-link-convention`, whose declared roster in `native/src/gates/mod.rs` gains it. No other member applies the rule: `git grep` for the knob's sibling `CANON_KIT_LINK_ROOT` over `native/src` finds the row, that roster and the gate.
- **`check-md-refs`.** Unchanged. It resolves every relative link in either mode, so a broken off-root link is still found.

## Existing sections updated

- `canon-kit/SPEC.md` §Layout and configuration — the two new bullets and the mirror-root bullet (delta 1).
- `canon-kit/SPEC.md` §The reference-link grammar — the source-reference bullet (delta 1).
- `canon-kit/SPEC.md` §check-docs-link-convention — the off-root bullet (delta 1) and the help paragraph (delta 2).
- `native/src/knobs/canon_kit.rs` — the row and its validation (delta 1).
- `native/src/gates/docs_link_convention.rs` — the branch, the help line and the clean line (deltas 1 and 2).
- `native/src/gates/mod.rs` — the gate's knob roster (delta 1).
- `canon-kit/gate-tests/check-docs-link-convention.test.sh` — the cases (delta 3).
- `.workflow/release-declarations.md` — the behavior bullet (delta 3).
- `docs/canon-kit/SPEC.md` — the generated mirror, regenerated by the command its freshness gate prints (all deltas).

## Retired spellings

- None — the knob is new and the default keeps every finding.

## Definition of Done

- [ ] **Causal completeness** — every point of canon-kit/SPEC.md §The causal-completeness check holds for the new knob.
- [ ] **Merged with no information lost** — every replaced sentence re-phrased in place, none appended beside the one it corrects.
- [ ] **Default unchanged** — with the knob unset, this repo's docs tree and both fixtures give the verdicts they gave before.
- [ ] **Behaviour pinned** — every case of delta 3 passes.
- [ ] **Declared** — the behavior bullet lands in the building commit.
- [ ] **Entry moved** — `docs-link-offroot-knob` moved to Done in a stage before the drain stage.
- [ ] **Amendment deleted** — this file removed on merge (`ls canon-kit/SPEC-*.md`).
- [ ] **Removals propagated** — no spelling retired.
- [ ] **Gaps filed** — cross-component gaps found during the work filed through `--emit file-gap`.
