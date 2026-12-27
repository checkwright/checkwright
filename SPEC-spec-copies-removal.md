# SPEC amendment: the site stops carrying copies of the kit SPECs

Amends **canon-kit/SPEC.md**, **gate-sdk/SPEC.md**, **installer/SPEC.md**, **drift-kit/SPEC.md**, one lifecycle-kit template and the site's own rules, for queue entries `docs-beyond-install` and `site-documents-unreleased`. The generated copies `docs/<dir>/SPEC.md` leave the public site. The SPECs stay in the repository and in the kits.

**Why they go.** The rule was fixed before the first reader ran, and the record is `.workflow/docs-reader-record.txt`.

- Round one, right answers of 19, median of ten readers a side: 17 with the copies, 13 without. The copies won it. A writer then put the answers that were lost on hand-written pages, 711 words over eight subjects.
- The second look, against those pages: 17 with the copies, 16.5 without, no difference by the rule. Confidently wrong answers were 1 and 0, no difference. Words read for each right answer were 3,875 and 2,400, no difference.
- Held-back questions, which the writer never saw: median 5 on both sides in the second look, 5 and 4 in round one.
- One question was judged by two standards, so both sides were scored again on one mixed sheet: 18 and 16.5 right, held back 6 and 5. That is also a pass, by less, and it replaces no recorded figure.
- With these additions, readers were not shown to do worse without the copies. Nothing here shows that the site got better or that the copies were useless. The removal rests on the operator direction that docs serve use and not design (2026-12-25).

**Stage decisions:**

- **The mirror stays a kit feature, and the SPEC half becomes a choice.** An adopter may publish copies with canon-kit's emitter today. Removing that for everybody would settle their question with our readers. The default keeps their site as it is, and this repository turns the half off.
- **A failed check's link goes to the SPEC at the installed version, down to the section.** Nothing speaks against it. The copy it replaces showed master's text whatever version was installed.
- **An old address keeps working through 14 small pages**, kept because published packages print those addresses. One not-found page was refused, since it answers an agent with a 404. The redirect plugin was refused, since it drops the section.
- **`nav_suffix` goes.** Every page it named was a SPEC copy.
- **No hand-written page is rewritten whole.** The writer's additions, the three sentences of delta 6 and the moved links are the rewrite. No lost answer was traced to a page's wording. A further rewrite needs new questions, since these are spent.
- **`SITE_KIT_SINCE_PAGES` is not widened** (delta 7).
- **No gate is removed or added.** What leaves is 14 files, 21,638 lines and 777,462 words of copies (`wc -l -w` over `git ls-files 'docs/*/SPEC.md'`), one front-matter key, and the arms that read it in one gate, one include and one emitter.

**Landing order.** Deltas 1 and 2 are independent. Delta 3 needs both, and delta 5 lands with it or before it. The removal itself lands last, since every SPEC edit before it regenerates the copies.

## What changes

### (1) Whether the mirror carries the SPECs is a setting {design-bearing} {user-facing: operator direction, 2026-12-25, docs serve use and not design; the default leaves an adopter's site unchanged}

A new canon-kit knob, `CANON_KIT_MIRROR_SPECS`, takes `on` (the default) or `off`. Any other value is malformed config, exit 2. canon-kit/SPEC.md §Layout and configuration gains, after the `CANON_KIT_MIRROR_ROOT` row (**Not yet applied**):

> - `CANON_KIT_MIRROR_SPECS` — `on` (the default) or `off`: whether the mirror carries each `SPEC.md` beside its `README.md`. Under `off` a link to a SPEC in a mirrored page takes the blob form, and a copy left under the mirror root is an orphan `check-docs-mirror-fresh` names.

In `native/src/emit/docs_mirror.rs`, `is_mirrored` answers false for a `SPEC.md` under `off`, and `sources` leaves it out. Holding a `SPEC.md` stays the test that admits a directory, so the README and DOCTRINE copies do not move. `rewrite_target` needs no change: a target outside the mirrored set already becomes a blob link. `check-docs-mirror-fresh` needs none either, since its orphan sweep reds a leftover copy. The knob joins the emitter's and the gate's declared rosters.

§The reference-link grammar changes in two places (**Not yet applied**). The rendered-document bullet reads:

> - **A rendered-document reference** (a `SPEC.md`, its sibling `README.md`, or the doctrine deliverable) cites the on-site mirror of that document *relatively* where the site's mirror carries it. The mirror is a generated, freshness-gated projection under `<mirror root>/<dir>/` (`CANON_KIT_MIRROR_ROOT`, §Layout and configuration). It preserves the documents' cross-citation topology one-to-one, so a page uses the relative shape the source tree uses. Where no mirror is published, or `CANON_KIT_MIRROR_SPECS` leaves the SPECs out of it, the reference takes the source references' blob form: the mirror is a site's opt-in, not a precondition of the grammar.

The corpus paragraph's lead reads:

> **The mirror's corpus is every top-level directory holding a `SPEC.md`, not every kit root**, whether or not the SPEC itself is carried.

Tests: a unit case for `off` beside the module's own, covering a README's link to its SPEC, and the declared-knob checks.

### (2) A published address may name the installed version {design-bearing} {user-facing: lead decision, 2026-12-27, failed-check links reach the repository SPEC at the released version}

`GATE_SDK_SPEC_BASE_URL` takes two forms:

| Value | A pointer `<dir>/SPEC.md §<heading>` resolves to |
|---|---|
| holds no `{dir}` | `<base>/<dir>/SPEC#<anchor>`, as today |
| holds `{dir}` | the value with `{dir}` replaced, then `#<anchor>` |

`{version}` in either form stands for the version of the installed package. This repository's value becomes:

```text
GATE_SDK_SPEC_BASE_URL = https://github.com/checkwright/checkwright/blob/v{version}/{dir}/SPEC.md
```

So a tree that installed 0.111.0 prints `https://github.com/checkwright/checkwright/blob/v0.111.0/canon-kit/SPEC.md#check-md-refs` under a red `check-md-refs` in a run of the checks.

- **`{version}` is filled where an address prints, from `checkwright.lock`** (lead decision, 2026-12-27). The value keeps `{version}` and `{dir}` through the packer's stamp and the consumer's knob file. `update` leaves an edited knob file alone (installer/SPEC.md §Placement, unchanged), so a version written into it at pack time would stay at the old release; the lock moves with every upgrade.
- **The packed READMEs are still filled at pack time.** They are files, so the packer fills their links with the version it stamps, after `resolve_version`.
- **One reader of the version**, beside the schema in `native/src/installer/lock.rs`, over the `checkwright.lock` at the tree's top level. The runner's two printers, a red member's `spec:` line and a SARIF rule's help URI, go through it. No shell library and no `doctor` line prints an address. The commit-time hooks print none either: they hand the runner an empty base, so a red at commit time names the document and section, as today, and reads no lock. One path does not reach the reader: `--emit knob-values` prints the value as written, so the audit template below says how to fill it.
- **With no version to read, the pointer resolves in the tree**: no lock, one that cannot be read or parsed, one of a schema the build does not know, or one with no version. The red prints `spec: <dir>/SPEC.md §<heading>` and its SARIF rule carries no help URI, as under an empty value. No version is guessed and no gate fails over it. The publisher's own checkout is such a tree.
- **One function joins an address**, read by the runner and by the packer's README rewrite, so the two cannot spell one section two ways.
- **An adopter's own site loses nothing.** A plain value keeps its form and meaning, a `{dir}` value with no `{version}` reads no lock, and `init` writes the package's value into the knob file as it does today.
- **A tree whose edited file still holds the old site address** keeps a working link through the pages of delta 3. Those lead to the current SPEC, not to the installed version's, until that line is changed.
- **`check-packed-links` fills `{version}`** with a probe value of its own before it packs, since an unfilled one would rewrite nothing and leave assertion A nothing to judge.

gate-sdk/SPEC.md §Layout and configuration, the knob's row (**Not yet applied**):

> - `GATE_SDK_SPEC_BASE_URL` (default **empty**): where this project publishes the SPEC sections its shipped `# spec:` pointers name (§Consumer payload, §run-gates). A value holding `{dir}` is the address of one SPEC, `{dir}` standing for its directory; any other value is the base `<dir>/SPEC` is joined to. `{version}` stands for the installed package's version: the runner reads it from `checkwright.lock` when it prints an address, and the packer fills it in the README links it rewrites. Empty, or holding a `{version}` where no lock records one, means *resolve in the tree*, the live configuration for any tree holding the SPEC files, a hand-vendored one included. The value is the publisher's own and never a kit literal, so it sits in the publisher's own knob file beside `GATE_SDK_GRAPH_EXTERNAL_REFS`, which carries the same host for the same reason.

§Consumer payload, the first sentence of *The published resolution* and the whole of *Its honest bound* (**Not yet applied**):

> **The published resolution.** Where `GATE_SDK_SPEC_BASE_URL` is set, a pointer `<dir>/SPEC.md §<heading>` resolves to the address the value spells for `<dir>` (§Layout and configuration), then `#<anchor>`, the anchor being the heading's auto-generated id.

> **Its honest bound, stated wherever the resolution is:** an address with no `{version}` serves the *current* statement of an invariant, not the statement at the commit a tree was vendored from, and no surface may present it as version-pinned. One with `{version}` serves the statement at the installed release. The manifest's `commit`, against the public repository, resolves either exactly.

In the README paragraphs after it, `<base>/<leaf>/SPEC` and `<base>/<leaf>/SPEC#<fragment>` become "the address the value spells for `<leaf>`, with the fragment kept", and "The site mirror is also a byte projection of those READMEs" becomes "A site's mirror also projects those READMEs". installer/SPEC.md §The packer's *A third value joins the stamp* says the packer records the value as configured, `{dir}` and `{version}` kept, fills `{version}` only in the README links it rewrites, and records nothing where the value is empty. Its footprint paragraph says a withheld `SPEC.md` is the text a shipped pointer resolves to, and drops the words on the on-site mirror.

`lifecycle-kit/templates/audit/feature-adoption.md`, the bullet on a gate of a kit the tree does not vendor (**Not yet applied**):

> - A gate of a kit this tree does not vendor has an empty `purpose`. Go by its name, then read the section of that name in that kit's published SPEC. `<gates> --emit knob-values GATE_SDK_SPEC_BASE_URL` always prints one line, with the address in its third column. Put the kit's name in place of `{dir}`, or add `/<kit>/SPEC` where there is no `{dir}`. Where the address holds `{version}`, put the version `checkwright.lock` records in its place. Where the third column is empty, or no version is recorded, go by the name alone.

Tests:

- The version reader: no lock, a lock that cannot be parsed, and one with no version each give no version.
- `resolved_location`: the template with a version and without one, an adopter's plain base URL unchanged, and an adopter's own `{dir}` value with no `{version}`.
- An edited knob file followed by `update` to a new version prints the new version.
- `resolve_spec_links` gains the template and the plain form, the packer's stamp test holds a value with `{version}` kept, and the `check-packed-links` fixture pair gains a template in its `good/`.

**Shown before this was written.** `blob/v0.110.0/<dir>/SPEC.md#<slug>` opened in a headless browser scrolled to the heading for gate-sdk, guard-kit, lifecycle-kit and queue-kit. `anchor_slug` equals GitHub's own anchor for all 228 headings of gate-sdk, guard-kit and queue-kit.

### (3) The copies leave the site, and their old addresses lead to the repository {mechanical} {user-facing: operator direction, 2026-12-25, SPECs are not wanted as docs; lead decision, 2026-12-27, old public addresses still lead somewhere useful}

`scripts/canon-config.knobs` binds `CANON_KIT_MIRROR_SPECS = off`, the 14 files `docs/<dir>/SPEC.md` are deleted, and the projections regenerate. `llms.txt` loses its 14 SPEC lines.

Fourteen files `docs/<dir>/SPEC.html` take their place, for canon-kit, companion, context-kit, delegation-kit, doctrine-kit, drift-kit, evidence-kit, gate-sdk, guard-kit, installer, lifecycle-kit, plugin, queue-kit and site-kit. Each is this and nothing more:

```text
---
layout: moved
sitemap: false
---
```

`docs/_layouts/moved.html` derives the directory from `page.url`. It shows one plain link to `https://github.com/checkwright/checkwright/blob/master/<dir>/SPEC.md`, and a script replaces the address with that link and the section the reader came with. It carries no meta refresh, which would drop the section. The stubs have no `title:`, so the site's search, which lists titled pages, leaves them out.

- **The list is frozen.** It is the set of addresses published packages can print. A kit added later prints a repository address from its first release, so no generator or gate holds the set. The layout's one comment line says so, and names what retires it: no supported release prints a site address.
- **`CANON_KIT_PAGE_REPEAT_CHROME`** narrows from `docs/_layouts/*.html` to `docs/_layouts/default.html`, since the new layout renders round no page that knob governs.

**Inferred, cannot run before build:** Pages serves a stub at both `/<dir>/SPEC` and `/<dir>/SPEC.html` with a 200 — the stubs are served only after the push that carries them, and a `curl` of both forms for two directories then settles it. The Liquid that derives the directory was rendered here with the installed `liquid` gem and gave the right address.

### (4) The `nav_suffix` key is deleted {mechanical} {user-facing: operator direction, 2026-12-25, SPECs are not wanted as docs}

Its three pairs, on `docs/install.md` and `docs/spec-toolkits.md`, all name SPEC copies. The key leaves the two pages, `docs/_includes/nav.html`, `native/src/nav.rs`, `native/src/emit/llms.rs` and `native/src/gates/docs_nav_reachable.rs`, with its fixture lines, its unit test and its prose. A kit page's derived links to its README and DOCTRINE copies stay.

docs/site-architecture.md §Site chrome and the nav contract drops the sentence that opens "A nav page's `nav_suffix` names further pages", the words "or a `nav_suffix` pair" and "a `nav_suffix` pair naming no docs page, and"; "both suffix rules" becomes "the suffix rule", and "the README and SPEC mirrors both" becomes "its README and DOCTRINE mirrors" (**Not yet applied**).

### (5) A page cites a SPEC in the repository {mechanical} {user-facing: operator direction, 2026-12-25, docs serve use and not design}

The 186 relative links to a `SPEC.md` on 38 hand-written pages and posts become self-repo blob links to the same file and section. Three of them are in two dated posts, which the page rules allow for a retired target. `check-md-refs` reds a relative link left behind, since its target is gone, and resolves each blob link's file and anchor, so no page keeps a dead link. The kits' own READMEs keep their relative links, and the emitter turns them into blob links in the copies.

docs/page-authoring.md, *Section citations are links* (**Not yet applied**): the example becomes a README citation, `` [`gate-sdk/README.md` §Quick start](gate-sdk/README.md#quick-start) ``; and "A kit's SPEC or README is cited at its on-site mirror. Any other file off the site takes a self-repo blob link." becomes:

> A kit's README is cited at its on-site copy. A SPEC, like any other file off the site, takes a self-repo blob link.

Its *Which parser serves which file* says the mirror's source set is kit README and DOCTRINE.

### (6) Three sentences for answers readers still lost {mechanical} {user-facing: lead decision, 2026-12-27, a sentence each for q43 and q46; q25 by the same test}

`q43` and `q46` did not come back in the second look. `q25` fell from 10 right in ten runs with the copies to 6 without them, and no install page states its answer. Each text below passed `check-prose-tells` in place, and the install page stays within its 1,500 words (**Not yet applied**).

docs/install.md §Install, the first sentence becomes:

> Run your system's one line anywhere inside your repository, new or existing, with every change committed: the files land at its top level, and the checks cover all of it.

The commands `init` prints are relative to the top level and do not resolve from a subdirectory, so the section's third paragraph opens (**Not yet applied**):

> At the top level, run what `init` prints. One [places the git hooks](#the-git-hooks) in each clone.

docs/maintenance.md §Failing and inert checks, the first sentence becomes:

> A failing check prints what it found, a `help:` line and where its rule is written. A commit names a document and section; a check you run yourself gives a web address. The address comes from `GATE_SDK_SPEC_BASE_URL` in `scripts/gate-sdk-config.knobs`. Empty that setting, and your own runs name the document and section too; `update` keeps your edit.

evidence-kit/README.md, a new last paragraph of §Recording a first test run:

> A suite runs again after every commit. To reuse a clean result, that day, across a commit to paths your tests do not read, add `EVIDENCE_KIT_REUSE_SUITES[] = unit` and an `EVIDENCE_KIT_REUSE_IGNORE[]` line for each such path, `README.md` and `.workflow` among them.

`scripts/docs-reader-questions.md` marks all three as used up, in this amendment's own commit.

### (7) Which hand-written pages owe a release status {mechanical} {user-facing: the entry's own question, settled with no change to what a page shows}

None but the `docs/hooks/` pages. `since:` is one value for a whole page, and at a release `--emit docs-since` turns `unreleased` into that version. On a page whose statements come from many releases, the layout would then print a "since" note that is false of most of them. The case the entry was filed for, a SPEC copy describing master, is gone with the copies, and a failed check's link now shows the installed version's text (delta 2).

docs/page-authoring.md gains a rule after *One statement, one home* (**Not yet applied**):

> **Unreleased behavior.** The site is served from master, ahead of the published release. On a page with no `since:` key, a statement true of no published release names the release it starts with: "From the first release after vX.Y.Z, …". The next edit of that statement after the release drops the words. The rule is review's. A kit README ships with its release and owes no such words.

In docs/site-architecture.md §Site chrome and the nav contract, the release-status paragraph ends "The banner reaches the governed pages alone; every other page follows the page-authoring rule *Unreleased behavior*", linked, in place of "every other page still describes master". The build session reads the pages changed since the last release against the rule once, and corrects what it finds.

### (8) The reader measure's readers hold one tool, and a comparison is scored on one sheet {design-bearing}

Two lessons of these rounds go into the method. In a voided round 4 of 15 docs readers strayed, once each, because a general agent held a shell. And one question was scored to two standards, because the two sides were scored on separate sheets.

`drift-kit/templates/docs-reader.md`, step 7's lead and the split of step 8 (**Not yet applied**):

> 7. **Run five docs readers and five no-docs readers**, each a fresh read-only agent of the bound class. Where your harness has agent types, dispatch both as a type whose one tool is the file-read tool. Tell no reader of the other arm, of the measure or of an expected result. Run `n` starts the set at question `1 + 5(n - 1)` and wraps round.

The run-on "8. **Throw out a run that strayed.**" at the end of step 7's last bullet starts its own line. Step 9 gains a bullet, and step 11's "score them by the same steps" becomes "score them on one sheet with the first round's docs answers, by the same steps":

> - Where you compare two versions of the pages, put both versions' answers on one sheet, shuffled together. Scorers who see one version alone each settle on a standard of their own.

A first round's docs answers are therefore kept in scratch until the second is scored; where they are gone, the record says that the sheets were separate.

drift-kit/SPEC.md §The docs reader measure, *Two arms of readers*, gains (**Not yet applied**):

> Readers run as an agent type holding the file-read tool alone, where the harness has such types, since a reader with a shell reaches for it. The bounds test still reads every transcript, because the type is the consumer's to define.

and *Honest limits* gains:

> Two sets of answers scored on separate sheets can be held to different standards, so a comparison is scored on one mixed sheet.

This repository already runs its readers as `.claude/agents/docs-reader.md`, whose one tool is `Read`. Its `description` reserves the type for docs readers and has it answer from pages, so it widens to the measure's readers of both arms. That closes the gap filed 2026-12-27 on the measure's stray readers.

## Producers and consumers

- **`CANON_KIT_MIRROR_SPECS`** — produced by the consumer's canon-kit knob file, `off` in this repository's. Consumed by the docs-mirror emitter, which `--write` and `check-docs-mirror-fresh` both run.
- **The template form of `GATE_SDK_SPEC_BASE_URL`** — produced by the publisher's gate-sdk knob file. Consumers: the packer, which rewrites README links and stamps the value; `check-packed-links`, which replays the rewrite; `init` and `update`, which copy the stamped value into the consumer's knob file; the runner, at each red member's `spec:` line and each SARIF rule's help URI; and an audit session, through `--emit knob-values`.
- **`{version}`** — two producers. At print time it is `checkwright.lock`'s `version`, written by `init` and `update` from the package and consumed by the runner through the one reader. At pack time it is `resolve_version`, consumed by the packer's README rewrite. A tree with no lock has no producer, and the runner resolves such a pointer in the tree.
- **`{dir}`** — produced by the pointer or the README link being resolved, consumed by the one join function.
- **A stub page** — produced by Pages from the 14 files, consumed by a reader or agent following an address an installed package printed.
- **Narrowed corpus: the mirror** (delta 1). `check-docs-mirror-fresh` reds a stale, missing or orphaned copy; SPEC copies leave its set in this tree, and the README and DOCTRINE copies stay. `check-llms-fresh` and `check-docs-nav-reachable` read the site's markdown pages, and each loses the 14.
- **Narrowed corpus: SPEC links in blob form** (delta 5). `check-md-refs` and `check-citation-link` still judge them. Two arms skip a target with a scheme and so judge them no longer: the anchorless kit back-link rule of `check-docs-link-convention`, and the repeated-link arm of `check-docs-page-repeat`. Accepted: neither is widened to read blob links, which would change adopters' verdicts (lead decision, 2026-12-27).
- **Narrowed corpus: heading literals** (delta 3). `check-consumer-value-literal` reads the headings of tracked pages outside every kit root, so the headings only a SPEC copy holds leave it with the copies, and the `consumer-value-exempt` declarations that answered them go.
- **Narrowed corpus: `CANON_KIT_PAGE_REPEAT_CHROME`** (delta 3). `check-docs-page-repeat` reds a page restating the chrome that renders round it. The dropped file renders round no such page.

## Existing sections updated

The rosters come from these probes over the tracked tree at this amendment's parent commit: `git grep -n nav_suffix`; `git grep -nE 'docs/\*/SPEC|docs/[a-z-]+/SPEC\.md'`; `git grep -n SPEC_BASE_URL`; `git grep -n MIRROR_ROOT`; and `git grep -niE 'SPEC (mirror|copy|copies)|on-site (mirror|SPEC)|mirrored SPEC'`.

- `canon-kit/SPEC.md` — §Layout and configuration, the new row; §The reference-link grammar, the rendered-document bullet, the corpus paragraph and the citation paragraph, which says "in a mirrored SPEC" and holds only where one is mirrored (delta 1).
- `gate-sdk/SPEC.md` — §Layout and configuration, §Consumer payload, §run-gates and its SARIF bullet, §check-packed-links (delta 2).
- `installer/SPEC.md` — the seeded-knob row, the stamp and footprint paragraphs of §The packer, and the runner as a reader of the manifest's version (delta 2).
- `drift-kit/SPEC.md` — §The docs reader measure (delta 8).
- `drift-kit/templates/docs-reader.md` — steps 7, 8, 9 and 11 (delta 8).
- `lifecycle-kit/templates/audit/feature-adoption.md` — the unvendored-gate bullet (delta 2).
- `evidence-kit/README.md` — §Recording a first test run (delta 6).
- `native/src/emit/docs_mirror.rs` — the source set, its usage text and the header that says the emitter has one knob (delta 1).
- `native/src/knobs/canon_kit.rs` — the row and its value check (delta 1).
- `native/src/emit/mod.rs` — the emitter's declared knobs (delta 1).
- `native/src/gates/mod.rs` — the freshness gate's declared knobs (delta 1).
- `native/src/emit/feature_roster.rs` — the arm's description, which names a SPEC mirror (delta 1).
- `native/src/gates/docs_mirror_fresh.rs` — the header and the red's heading, which call the mirror a SPEC mirror (delta 1).
- `native/src/gates/guard_registration.rs`, `rule_citation.rs`, `path_dialect.rs` and `gate_substrate_parity.rs` in `native/src/gates/` — the `consumer-value-exempt` declarations on headings only a SPEC copy holds, and the words on the docs mirror carrying them (delta 3).
- `.claude/agents/docs-reader.md` — the type's description (delta 8).
- `native/src/runner.rs` — `resolved_location`, its fill of `{version}` and their tests (delta 2).
- `native/src/installer/lock.rs` — the version reader (delta 2).
- `native/src/emit/pack_installer.rs` — the README links' fill, `resolve_spec_links`, the stamp and their tests (delta 2).
- `native/src/gates/packed_links.rs` — the probe version (delta 2).
- `scripts/gate-tests/check-packed-links/good` — a template value (delta 2).
- `scripts/gate-sdk-config.knobs` — the value and its directive (delta 2).
- `scripts/canon-config.knobs` — the new binding, the chrome glob, and the comments that say a SPEC is published on the docs mirror (deltas 1, 3).
- `scripts/context-config.knobs` — the ratchet's exclusion of the copies and two comments (delta 3).
- `scripts/lifecycle-config.knobs` — the comment on mirrors of the kit SPECs; the root stays, for the README copies (delta 3).
- `scripts/check-docs-mirror-fresh.gate` — the `# projection:` outputs (delta 3).
- `scripts/check-docs-nav-reachable.gate` — its couplings and its invariant line (deltas 3, 4).
- `scripts/check-llms-fresh.gate` — its couplings (delta 3).
- `scripts/core-files.list` — the layout and the stubs, where the gate asks for them (delta 3).
- `scripts/docs-offnav.list` — the comment on the sibling SPEC page (delta 4).
- `docs/_layouts/moved.html` — new (delta 3).
- `docs/_includes/nav.html` — the two loops over the key (delta 4).
- `native/src/nav.rs` — the key's parse, `suffix_target` and its test (delta 4).
- `native/src/emit/llms.rs` — the pair lookup (delta 4).
- `native/src/gates/docs_nav_reachable.rs` — the pair findings, the help line and the clean line (delta 4).
- `scripts/gate-tests/check-docs-nav-reachable` — the fixture lines that carry the key (delta 4).
- `docs/agent-index.md` — the two sentences on the key's pairs, and its link (deltas 4, 5).
- `docs/site-architecture.md` — the nav contract, the closing sentence on release status, and links (deltas 4, 5, 7).
- `docs/install.md` — the key and the first sentence (deltas 4, 6).
- `docs/spec-toolkits.md` — the key and links (deltas 4, 5).
- `docs/maintenance.md` — §Failing and inert checks (delta 6).
- `docs/page-authoring.md` — the citation rule, the parser paragraph and the new rule (deltas 5, 7).
- `docs/generated-projections.md` — the mirror's row, which lists `docs/<dir>/SPEC.md`, and links (deltas 3, 5).
- `docs/projection-fan-outs.md` — the KPI fan-out goes from four surfaces to three; the new-gate list drops the SPEC mirror; "A prose-only SPEC edit reds the on-site mirror alone" goes (delta 3).
- `docs/*.md`, `docs/hooks/*.md`, `docs/*/index.md`, `docs/posts/*.md` — the relative SPEC links (delta 5).
- `.workflow/surface-ceiling.txt` — re-stamped, since a blob link is longer than a relative one (deltas 5, 6).
- `docs/llms.txt`, `docs/llms-full.txt`, `docs/check-graph.html`, `docs/*/README.md`, `docs/doctrine-kit/DOCTRINE.md` — generated, regenerated (all deltas).
- `docs/check-graph.html` — generated; it spells the couplings the three descriptors drop (delta 3).

## Retired spellings

- `nav_suffix` — the front-matter key naming a component's SPEC copy (delta 4)
- `docs/*/SPEC.md` — the glob over the copies, in three descriptors and one knob file (delta 3)

## Definition of Done

- [ ] **Causal completeness** — every point of canon-kit/SPEC.md §The causal-completeness check holds for the new knob, the template form, its two placeholders and the stub pages.
- [ ] **Instruction surfaces: instruction only** — the reader template and the audit template carry no grounds; delta 8 places its grounds in the SPEC.
- [ ] **Merged with no information lost** — each addition re-phrases the canonical-spec text it refines rather than appending to it; the merged spec reads as one document a reader who never saw the amendment can use alone.
- [ ] **Released changes declared** — `.workflow/release-declarations.md` names the new knob, the template form of `GATE_SDK_SPEC_BASE_URL`, and that a failed check's link now opens the SPEC in the repository at the installed version.
- [ ] **Old addresses answer** — after the push that carries the stubs, both address forms of two directories answer 200 and land on the section, checked by command.
- [ ] **Amendment deleted** — this file removed on merge; none remain at the repository root (`ls SPEC-*.md`).
- [ ] **Removals propagated** — every name this change retired is declared in `## Retired spellings` above, and `check-amendment-retired-spelling` runs each declaration against the whole tracked tree, not against the specs alone.
- [ ] **Gaps filed** — cross-component gaps discovered during the work filed as debt tasks (a build-time causal gap is resolved that session, not deferred).

**Known limits.** A pack given `--version` by hand, for a version with no tag, prints links that answer 404. Nothing gates a stub's link. GitHub shows the largest SPECs only with scripts on, so a client without them gets no text from the page and must read the raw file. A person reading may find a SPEC on GitHub harder to move through than the site's copy; the readers here were models, had no site search and could not leave the site. That a hand-written page became easier to use is not shown.
