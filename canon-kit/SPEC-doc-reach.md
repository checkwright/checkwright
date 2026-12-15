# SPEC amendment — `check-doc-reach`, and topic ownership as a named use of `check-rule-id-coverage`

No shipped gate reports a governed doc that no reference chain from a session's instructions reaches, so a doc can sit unlinked until a session names the wrong owner for its subject. This amendment adds `check-doc-reach`, a canon-kit gate of transitive reach from declared roots over a declared doc set, along edge kinds the consumer selects. The roots are the files a session loads first: the instructions file and the skill, command and agent files. A root set wider than the instructions file keeps Load-trigger residency's placement, since a doc reached through a load-triggered file needs no line in the always-loaded one. The joined ask, a declared subject with exactly one page in a declared docs tree, is met by naming the topic-ownership use of `check-rule-id-coverage` and adopting it here.

**The joined arm rides `check-rule-id-coverage`, not this gate (stage decision, not a ruling).** The joined ask's candidate was a second arm of this gate: a packed knob of subject and page rows, red on a subject with zero pages or two. `check-rule-id-coverage` under `CANON_KIT_RULE_ID_HOMES=one` already reds both cases. A subject a roster declares and no page claims is its *uncited* finding, and one that two pages claim is its *cited twice* finding. Its family-glob pair already scopes the claim to a declared docs tree. Extending a shipped gate's documented use outranks adding an arm. A packed knob would also hold the roster in config, where a page's own claim line holds it in the page. The asserted behavior is the ask's, and only the mechanism is changed.

**The edges are the deliverable's three, read by the gates that own them (stage decision).** A link is what `check-md-refs`' extractor yields. A citation is one of the two path-bearing forms of `check-spec-pointer`'s prose pass, since its third, bare `§` form names no file. A directive is a `spec:` or `contract:` pointer on that gate's directive surface. A bare path in prose, with no link, `§` or directive, is no edge, because the three readers already exist and each is held to resolve. A doc the build finds reached only by mention is linked from it.

## What changes

### (1) The `check-doc-reach` section {design-bearing} {user-facing: the entry's deliverable}

canon-kit/SPEC.md §Per-component contracts gains, after §check-rule-id-coverage (**Not yet applied**):

> ### check-doc-reach
>
> Invariant: every file of the declared doc set is reached from a declared root by a chain of the selected edge kinds. A **root** is a tracked file `CANON_KIT_REACH_ROOTS` matches; the **doc set** is the tracked files `CANON_KIT_REACH_GLOBS` matches, each walked through the pruning walk. `CANON_KIT_REACH_EDGES` selects the edge kinds from `link`, `citation` and `directive`, all three by default:
>
> - `link` — an internal markdown link, as §check-md-refs' extractor yields and resolves it. A directory target, which that gate resolves as a directory holding tracked files, reaches its tracked `README.md` here and no other file under it; the reading is this gate's own, and a directory with no tracked `README.md` is no edge.
> - `citation` — a path-qualified or link-qualified `§` citation, the first two of §check-spec-pointer's prose forms, resolved to its file; the bare `§` form names no file and is no edge.
> - `directive` — a `spec:` or `contract:` pointer on §check-spec-pointer's directive surface, resolved to its path.
>
> Reach is transitive through every reached tracked file, inside the doc set or not, so a chain may pass through a file the consumer does not hold to reach. A link and a citation are read from a reached markdown file, outside fences, and a directive from a reached file on the directive surface. A target that does not resolve is no edge, its red being the owning gate's.
>
> **What reds.** One finding per unreached member of the doc set, naming the file, with the `help:` line *link it from the doc that owns its subject, or mark it `reach-exempt: <reason>`*. The clean line is `DOC-REACH: clean (<n> doc(s), every one reached from <r> root(s) over <edges>; <x> exempt)`.
>
> **Valve:** `<!-- reach-exempt: <reason> -->` on any line of the unreached doc outside a fence, reason mandatory on the `comment-tier-exempt:` convention. It exempts that doc from the finding and is counted on the clean line. The exemption is for a doc no session needs to find, such as a fixture's prose or a record read by its own tool.
>
> **Configuration.** Each knob but the edge set defaults empty, and an empty doc set is the clean skip, whose clean line says no doc set is declared. A doc set with no root, an edge name outside the three, and a root glob matching no tracked file each refuse at exit 2 naming the knob, since a missing root would read every doc as unreached. An unreadable file exits 3. The edge set is a consumer-selectable calibration (doctrine-kit/DOCTRINE.md, Policy-as-choice): a consumer whose sessions follow only links selects `link` alone.
>
> **Not a generalisation of `check-docs-nav-reachable`.** That gate models a site menu, its subject the rendered navigation a reader clicks. This gate's subject is the reference graph a session follows, and the two share no reader.
>
> **Honest limits.** Reach is a path, not a read: a doc reached through a long chain counts as reached though no session may walk the chain. A bare path in prose is no edge, so a doc a session finds by a mentioned path alone is reported unreached until a link or citation names it. A directive is read from a reached file, and the directive surface is the comment lines of governed sources, so a directive adds reach only where a link or citation has already reached the source carrying it, or where a root is that source.
>
> Declared by `checks/check-doc-reach.gate`, `# install: zero-config`, `# armed-by: CANON_KIT_REACH_GLOBS`, dispatching to the binary, its `couples=` carrying `knob:CANON_KIT_REACH_ROOTS`, `knob:CANON_KIT_REACH_GLOBS` and `*.md`. The pair: `good/` holds a root reaching one doc by a link, a second through a path-qualified citation in the first, a third by a directive, a doc reached through a file outside the set, and an exempted unreached doc. `bad/` holds a doc reached by a bare path mention alone, a doc only another unreached doc links, and a doc a fenced link names. The crate's unit tests hold the three refusals. Tier `precommit`.

### (2) The knobs {mechanical}

canon-kit/SPEC.md §Layout and configuration gains the three knobs on delta 1's terms (**Not yet applied**): `CANON_KIT_REACH_ROOTS` and `CANON_KIT_REACH_GLOBS`, arrays of globs, default empty; `CANON_KIT_REACH_EDGES`, a whitespace set over `link`, `citation` and `directive`, default all three. `canon-kit/templates/canon-config.knobs` gains the three commented, and `native/src/knobs/canon_kit.rs` declares them with their table validation.

### (3) The gate's module, descriptor, pair and registration {design-bearing}

A new `native/src/gates/doc_reach.rs` walks the graph breadth-first from the roots. It takes its link edges from `check-md-refs`' line extractor and resolution, and its citation and directive edges from `check-spec-pointer`'s site reader and shared resolver, exposed rather than re-spelled. Probed at align: `md_refs::line_link_targets` and `spec_pointer`'s `sites`, `paragraphs`, `link_path`, `resolve` and `resolve_bare` are already `pub(crate)`, so what the build exposes is the directive reader alone, `directive_body` and the pointer-path extraction beside it, which are private. The directive surface itself is `spec::comment_surface` over `spec::COMMENT_SURFACE`, as `check-spec-pointer` reads it, and the gate keeps the directives of reached files. It needs `checks/check-doc-reach.gate`, the pair under `canon-kit/gate-tests/check-doc-reach/`, the roster line in `canon-kit/README.md` and the registration in `scripts/gates.list`. Every generated projection the registration moves is regenerated by the command its freshness gate prints (docs/generated-projections.md).

### (4) Topic ownership, a named use of `check-rule-id-coverage` {design-bearing} {user-facing: the joined ask, a declared subject with exactly one page in a declared docs tree}

canon-kit/SPEC.md §check-rule-id-coverage gains, before its **A gate of its own** paragraph (**Not yet applied**):

> **A named use: topic ownership.** A subject is an id, so a consumer holds a docs tree to one page per subject with a family of its own. Its declaring file is a subject roster, its declare pattern a roster line's one-group shape, its spec pair the docs tree, and its cite pattern a claim line a page carries, such as `<!-- subject: <name> -->`. Under `CANON_KIT_RULE_ID_HOMES=one` a subject no page claims is *uncited*, a subject two pages claim is *cited twice*, and a page claiming a subject the roster lacks is *undeclared*. Several claim lines in one page count as one home. **Honest limit:** `CANON_KIT_RULE_ID_HOMES` is one setting for every family, so a consumer whose rule ids run under `any` cannot hold its subjects to one page in the same tree.

### (5) This repo binds the reach gate {design-bearing}

`scripts/canon-config.knobs` binds `CANON_KIT_REACH_ROOTS` to `CLAUDE.md`, `.claude/commands/*.md` and `.claude/agents/*.md`. It binds `CANON_KIT_REACH_GLOBS` to globs naming every tracked markdown file outside `docs/`, the gate-test and smoke trees and the amendments, and leaves the edge set at its default. The site's own pages are the navigation gate's. The build runs the gate and disposes of each unreached doc: a doc a session needs is linked from the doc owning its subject, and any other carries the valve with its reason. The trial's figures are *inferred, not run*: 13 of 170 docs were unreached by links alone and 1 once citations counted. The build's first run is the measurement.

### (6) This repo adopts topic ownership over its site pages {design-bearing}

`docs/site-architecture.md`, the owner of the site's page-authoring rules, gains a page-subjects roster, one `- subject: <name>` line per subject a top-level site page owns. Each such page carries its `<!-- subject: <name> -->` claim line. `scripts/canon-config.knobs` arms a `subject` family on delta 4's shape, its declaring glob that file and its spec pair `docs/*.md`. The roster names the subjects a reader arrives with, such as installing, upgrading and choosing a kit; it does not restate the page list. A subject two pages share is resolved by keeping one owner and linking the other to it. One reading binds the arming. The roster file `docs/site-architecture.md` is also a page of the `docs/*.md` spec set, and a file in both of a family's sets is read as both, so the family's declare pattern (`- subject: <name>`) and cite pattern (`<!-- subject: <name> -->`) are distinct, and the page's own prose describing the claim line sits in a fenced block, since the gate skips fences and reads inline code.

## Producers and consumers

- **Producers:** a consumer's three reach knobs and its topic family's knobs; the roots' and reached files' links, citations and directives; a roster's subject lines and a page's claim lines.
- **Consumers:** `check-doc-reach`; `check-rule-id-coverage` for the topic family; `doctor`, reading the descriptor's armed-by line (gate-sdk/SPEC.md §The install disposition).
- **Red on narrowing:** none for an adopter, the gate being zero-config with an empty doc set. In this repo the binding reds every unreached doc until delta 5 disposes of it, in the same commit.
- **Release surface:** the release note names the gate, its three knobs and the topic-ownership use.

## Existing sections updated

The roster is from `git grep -n "check-rule-id-coverage" canon-kit/README.md scripts/gates.list docs/` and `ls native/src/gates` at the spec stage's entry.

- `canon-kit/SPEC.md` §Per-component contracts — delta 1.
- `canon-kit/SPEC.md` §Layout and configuration — delta 2.
- `canon-kit/SPEC.md` §check-rule-id-coverage — delta 4.
- `canon-kit/templates/canon-config.knobs` — delta 2.
- `native/src/knobs/canon_kit.rs` — delta 2.
- `native/src/gates/doc_reach.rs` — delta 3.
- `native/src/gates/md_refs.rs` — delta 3.
- `native/src/gates/spec_pointer.rs` — delta 3.
- `canon-kit/checks/check-doc-reach.gate` — delta 3.
- `canon-kit/gate-tests/check-doc-reach/` — delta 3.
- `canon-kit/README.md` — delta 3.
- `scripts/gates.list` — delta 3.
- `docs/enforcement.md` — delta 3, by regenerating its projection.
- `docs/llms-full.txt`, `docs/check-graph.html` — delta 3, by regenerating each projection a new registration moves (`git grep -n "check-rule-id-coverage" -- docs` lists them beside `docs/enforcement.md`); `docs/value.md` and `docs/install-evidence.md` likewise where their freshness gates go red.
- `scripts/canon-config.knobs` — deltas 5 and 6.
- `docs/site-architecture.md` — delta 6.
- `docs/canon-kit/SPEC.md` — deltas 1, 2 and 4, by regenerating the mirror.
- `docs/canon-kit/README.md` — delta 3, by regenerating the mirror.

## Retired spellings

- None — every delta adds text, and no spelling is replaced.

## Definition of Done

- [ ] §check-doc-reach, §Layout and configuration and §check-rule-id-coverage carry the text, and every **Not yet applied** marker here is gone.
- [ ] `native/src/gates/doc_reach.rs` holds delta 1's edges, findings and refusals, reusing the two owning readers, with its pair, descriptor, roster line and registration.
- [ ] This repo's reach binding is green, each unreached doc of its first run linked or valved, and its topic family green over the site pages.
- [ ] Battery and suites — the full battery green and the canon-kit fixture suite run, plus the suite of every kit whose gates `md_refs.rs` and `spec_pointer.rs` implement.
- [ ] The entry moves to Done at a stage before the drain stage, in the build commit that lands the last item.
