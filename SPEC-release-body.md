# SPEC amendment: release-body

Pairs `machine-readable-release-body`. A consumer duty that watches this project's releases reads the GitHub Release through the unauthenticated Releases API, and today the body it finds is one prose sentence and a URL, so every such consumer scrapes the note page to learn what changed. This amendment fixes a **line-oriented record grammar** for a Release body, generic enough that any project can emit it and any consumer can read it without knowing whose release it is, and binds this repository's producer to it: a new `--emit release-body` arm derives the record from the tag, the release note and the packed assets; the `release` job writes it as the body and checks it before the Release exists; and a new consumer-declared gate, `check-release-body`, holds both the wiring and the grammar.

**What the tree does today**, each bullet with the probe that settled it:

- The `release` job's attach step writes the body with one `printf` of a prose sentence and the note URL into `$RUNNER_TEMP/release-body.md` (`grep -n 'Full release note' .github/workflows/publish.yml`, one hit). On a Release that already exists it edits the body only when the existing body lacks the URL (`grep -n '\*"\$url"\*' .github/workflows/publish.yml`), a containment test that leaves any other drift in place.
- The job's checkout is sparse, `/docs/posts/` and `/docs/CNAME` under non-cone mode, and it runs no gate binary: its steps call `gh`, `jq`, `awk` and shell alone (`grep -n 'sparse-checkout\|run-gates\|checkwright-gates' .github/workflows/publish.yml`). The downloaded `installer-package` artifact carries every Release asset, the per-target archives among them, each with a `.sha256` sidecar the `pack` job wrote, and the job verifies each non-sidecar asset's attestation before the Release exists (`grep -n 'gh attestation verify' .github/workflows/publish.yml`).
- Release tags are annotated (`git cat-file -t v0.51.0`, `tag`; RELEASING.md step 4 tags with `git tag -a`), so a tag carries a tagger date.
- The release note's declaration-bearing sections are read through one roster, `release_sections::roster()`, whose roles each carry a token rule (`grep -n 'fn token_rule' native/src/release_sections.rs`), and through the declaration holder's `section_bullets` (`grep -n 'pub fn section_bullets' native/src/declaration.rs`). The releases table's "Action on upgrade" rule is one predicate over those bullets (`grep -n 'fn needs_action' native/src/emit/release_table.rs`).
- A note's sections self-link by the fragment `check-md-refs` resolves, the crate's one slug holder (`grep -n 'pub fn anchor_slug' native/src/spec.rs`; `grep -n '](#new-and-tightened-gates)' docs/posts/2026-11-29-checkwright-v0-51-0.md`).
- The crate formats a UTC instant as `YYYY-MM-DDTHH:MM:SSZ` (`grep -n 'pub fn utc_stamp' native/src/hook/mod.rs`).
- `site-health.yml`'s release-body arm asserts the body *contains* the derived note URL and that every apex URL the body carries answers 200, extracting URLs with `grep -oE 'https?://[^[:space:]<>"]+'` (`grep -n 'grep -oE' .github/workflows/site-health.yml`). curl sends no fragment, so a URL carrying one is probed at its page (`curl -sS -m 15 -o /dev/null -w '%{http_code}' 'https://checkwright.dev/posts/2026-11-29-checkwright-v0-51-0#new-and-tightened-gates'` answers `200`).
- No surface names a Release body grammar: `git grep -n 'release-body:' -- ':!TASK-QUEUE.md' ':!ROADMAP.md' ':!SPEC-release-body.md'` hits only the `release-body:` log-line prefix `site-health.yml` and its template echo, a count line and no record.

## What changes

### (1) The release-body record grammar {design-bearing} {user-facing: a Release body becomes a parseable record, its grammar the contract a consumer duty builds a reader against; earlier Releases keep their prose body, which a reader reads as carrying no record}

**Not yet applied** — installer/SPEC.md, a new `### The release body` after §The releases table and before `## Docs`:

> ### The release body
>
> A Release's body is a **record**: one line per fact, in a grammar a consumer parses from the Releases API without fetching anything else. The grammar names no host and no project, so any project can emit it and one reader serves every project that does. Schema `1` is fixed here; this repository's producer binding follows it.
>
> **Encoding.** The body is UTF-8 text with LF line ends and no byte-order mark; a final newline is optional. A line is one or more **pairs** joined by a single space (U+0020), with no leading or trailing space. A pair is a **key**, a colon, a single space and a **value**. A key matches `[a-z][a-z0-9-]*`. A value is a non-empty run of bytes 0x21 to 0x7E. Any other byte of the value's UTF-8 spelling, and `%` itself, is written `%XX`, two uppercase hexadecimal digits; an emitter escapes nothing else, so every value has one spelling. A reader decodes `%XX` in either case. The first pair's key names the line's **kind**.
>
> **Line kinds**, each with its fixed pairs in order:
>
> | Kind | Fixed pairs | Value grammar | Cardinality |
> | --- | --- | --- | --- |
> | `release-body` | `release-body:` | the schema integer, decimal without a leading zero; `1` | exactly once, the first line |
> | `version` | `version:` | the release's tag name, verbatim | exactly once |
> | `commit` | `commit:` | the commit the tag names, 40 or 64 lowercase hexadecimal digits | exactly once |
> | `published` | `published:` | the release instant in UTC, `YYYY-MM-DDTHH:MM:SSZ`, a valid calendar date and time | exactly once |
> | `item` | `item:` `install:` `change:` | the item's id; a URL or a repository-relative path at `commit`; `additive` or `migrate` | any number |
> | `asset` | `asset:` `sha256:` `size:` | the asset's file name as attached; 64 lowercase hexadecimal digits; its byte length in decimal without a leading zero | any number |
> | `note` | `note:` | a URL | at most once |
>
> The lines run **header, scalars, items, assets, note**: the `release-body` line, then `version`, `commit` and `published` in that order, then every `item`, then every `asset`, then the `note` line if any. A **URL** is a value opening `<scheme>://` with `<scheme>` matching `[A-Za-z][A-Za-z0-9+.-]*`, followed by at least one byte. A **repository-relative path** is any other value: it opens with no `/`, holds no `\`, and has no `..` segment. An asset name holds no `/`. Each value grammar applies to the decoded value. An item id may repeat across lines, since one change can be taken in two places; an asset name may not.
>
> **What each field means.** `version` names the tag a consumer fetches by and is never parsed as a version: a project's tag scheme is its own. **Identity is `commit`**: two records naming one commit describe one release, whatever their tags say. `published` is the instant the producer declares as the release's, not the moment the host created the Release. An `item` is one change a consumer reconciles: `install` is where it reads how to take it, and `change` says whether taking the release needs an act of its own (`migrate`) or none (`additive`). An `asset` is one file attached to the Release, with the digest and size a consumer checks after download. `note` is the human-readable release note.
>
> **The reader rules**, applied in this order:
>
> 1. Read the API's raw `body` field, never a rendered page, and strip one trailing CR from each line, since a body edited in the host's web editor may come back with CRLF line ends.
> 2. A body whose first line does not open with the key `release-body` **carries no record**. That is not an error: a Release published before its project emitted the grammar carries prose.
> 3. A schema integer the reader does not implement is refused, as is one malformed.
> 4. A blank line after the first line is ignored wherever it sits; a blank first line is rule 2's case.
> 5. A line whose kind the reader does not know is ignored wherever it sits, and takes no part in the order rule.
> 6. A line that is not a run of pairs is refused, a malformed escape and a decoded value that is not UTF-8 among them.
> 7. On a known kind, the fixed pairs come first and in order. A missing, malformed or repeated fixed pair is refused. Pairs after the fixed ones whose keys the reader does not know are ignored.
> 8. A known kind out of order or outside its cardinality is refused, and so is an `asset` line repeating an earlier asset name.
> 9. A refusal refuses the whole record: a reader never acts on part of one.
>
> **Evolution.** Under one schema integer, a change is **additive** only: a new line kind, or a new trailing pair on a known kind, each of which rules 5 and 7 let an older reader ignore. A change to a fixed pair, a value grammar, the order or a field's meaning is a new schema integer, and a reader refusing an integer it does not know is what makes that safe.
>
> **This repository's producer.** `bash gate-sdk/bin/run-gates.sh --emit release-body --tag <tag> --note <file> --note-url <url> --dist <dir>` prints the record on stdout, and the `release` job of `.github/workflows/publish.yml` writes it as the body. The fields are derived, never authored:
>
> - **`version`** is `--tag`. The note's `release:` key must equal it.
> - **`commit`** is the object `<tag>^{commit}` names.
> - **`published`** is the tag's creation date in UTC: an annotated tag's tagger date.
> - **`item`** lines run in roster order over the declaration-bearing roles of `GATE_SDK_RELEASE_SECTIONS` (§The upgrade contract), then in bullet order within each section, one per bullet `declaration::section_bullets` returns, the reading the releases table's count cell and "Action on upgrade" rule take, so the record and the table cannot disagree on what a section holds. The id is the bullet's lead token as that role's token rule reads it, with any backtick dropped. `install` is `--note-url`, `#` and the section heading's fragment as the note spells the heading, alias or not. `change` is `migrate` where §The releases table's "Action on upgrade" rule holds for that bullet alone: a `gates` bullet, or a `knobs` bullet carrying `→` after its lead token. It is `additive` otherwise. So a record carries a `migrate` item exactly when the releases table's row reads `yes`. A section whose body is `None` and a roster section the note lacks carry no item, and the `brief` role carries none.
> - **`asset`** lines run one per file in `--dist` not ending `.sha256`, sorted by name byte order. The digest is copied from the file's `<name>.sha256` sidecar, which must hold one line of 64 lowercase hexadecimal digits, a separator and the file's bare name, and is never recomputed: the `pack` job is the digest's one producer (gate-sdk/SPEC.md §Consumer payload). `size` is the file's length.
> - **`note`** is `--note-url`.
>
> The arm writes no blank line and no pair outside the table. It exits 2 on a missing, repeated or unknown operand, on a `--tag` that resolves to no commit (gate-sdk/SPEC.md §Output contract puts an operand naming something absent at 2), and on a malformed or unset knob. It exits 3 on an unreadable note or directory, a note whose `release:` key differs from `--tag`, a commit that is neither 40 nor 64 lowercase hexadecimal digits, a declaration-bearing section the holder cannot parse, a missing or malformed sidecar, and a `--dist` holding no asset.

**Not yet applied** — installer/SPEC.md §The upgrade contract's closing paragraph, the one opening "Release notes are dated posts under `docs/posts/`", gains, as its last sentence: "§The release body is the machine-readable twin of the note's declaration-bearing sections, one `item` line per bullet."

### (2) The emitter arm {design-bearing} {user-facing: the same direction as delta 1; the shipped binary gains the `--emit release-body` arm}

**Not yet applied** — `native/src/emit/release_body.rs`, registered in `native/src/emit/mod.rs`'s arm table as `--emit-release-body` with a parsed grammar carrying its `USAGE` and a knob list naming the roster's two knobs, `GATE_SDK_RELEASE_SECTIONS` and `GATE_SDK_RELEASE_SECTION_ALIASES`, implementing delta 1's producer. The record grammar's writer and reader live in one crate module, `native/src/release_body.rs`, which the arm and delta 4's gate both call, so the emitter and the gate cannot hold two dialects:

- **The writer** percent-encodes each value under delta 1's rule and joins pairs with one space.
- **The reader** implements delta 1's reader rules and returns either the record's fields or the list of violations, each with its 1-based line number.
- **The arm** parses the four operands, reads the roster through `release_sections::roster()`, the note's sections through `declaration::section_bullets`, the commit through `git rev-parse --verify <tag>^{commit}` and the date through `git for-each-ref --format='%(creatordate:unix)' refs/tags/<tag>`, formats the date through `hook::utc_stamp`, slugs each heading through `spec::anchor_slug`, and reads the change rule through the per-bullet predicate the releases table's `needs_action` is refactored onto, so both read one rule. It runs its own output through the reader before printing and exits 3, naming the violation, on any refusal: an arm emitting a record its own reader refuses is a defect the release must not publish.

`native/src/emit/release_table.rs` — `needs_action` is re-expressed over a per-bullet predicate the release-body arm calls; the table's output does not move.

`native/src/declaration.rs` — the holder keeps two reads the arm needs private (`grep -n 'fn rule_token\|fn heading_names' native/src/declaration.rs`), so it exposes them: one bullet's lead token under a role's token rule, and the first container heading that names a section, as the note spells it. The arm reads each id and each heading fragment through them, never through a second parse of the note. gate-sdk/SPEC.md §lib/declaration.sh's container-arm bullet names the two.

### (3) The `release` job writes and checks the record {design-bearing} {user-facing: the same direction as delta 1}

**Not yet applied** — `.github/workflows/publish.yml`, the `release` job:

- **The checkout's sparse list** gains every tracked file the arm reads at run time beyond the note, settled by delta 5's local run in a sparse clone carrying only that list (inferred: the kit knob layers resolving `GATE_SDK_RELEASE_SECTIONS`).
- **The tag object** is fetched after the checkout with `git fetch --depth=1 --force origin "+refs/tags/$TAG:refs/tags/$TAG"`, so the annotated tag's tagger date is present rather than a lightweight ref the checkout may write in its place (inferred from actions/checkout's tag-fetch refspec, unprobed on a runner; delta 5's local run cannot settle it, so the first tag's run is the oracle, and a `published` line carrying the release commit's committer date rather than its tagger date is the red to read).
- **The prose `printf` is removed.** After the attestation-verify loop, the step extracts the per-target archives in `dist` in name order until one yields a `checkwright-gates` that runs `--list` with exit 0 on the runner, and prints which; none doing so fails the job. That keeps the job spelling no platform, as RELEASING.md §The front-door rehearsal holds the workflow to, and runs a binary the job has just verified, so no further artifact or build is needed. It then runs `"$bin" --emit release-body --tag "$TAG" --note "${matches[0]}" --note-url "$url" --dist dist > "$body"` and `"$bin" check-release-body --body "$body"`, each under a `# spec:` line citing installer/SPEC.md §The release body. A refusal of either fails the job before the Release exists.
- **The edit test becomes equality.** On a Release that already exists, the existing body, with one trailing CR stripped from each line, is compared with the record; a body differing in any byte is rewritten with `gh release edit --notes-file "$body"`, and an equal one is left. Containment of the URL no longer suffices, since a body carrying the URL and a stale record would pass it.

The `RELEASE_NOTE_*` env and its keep-equal comment stand: the arm's `--note-url` is the URL the step already derives, and site-health derives the same one.

### (4) `check-release-body`, the wiring and the grammar {design-bearing} {user-facing: the same direction as delta 1; the shipped binary gains the `check-release-body` gate, which a consumer may register}

**Not yet applied** — installer/SPEC.md §The release body gains, after the producer's paragraph:

> `check-release-body` (this repo's `scripts/`, at `tier=precommit`) holds the record at two points:
>
> - **Battery half**, the run without `--body`. The workflows `GATE_SDK_NATIVE_PUBLISH_WORKFLOW` names carry, pooled across the set as `check-release-assets` pools its wiring, a line invoking `--emit release-body` and a line invoking `check-release-body --body`, a `#`-led line counting for neither. Each call no workflow carries is a finding naming the set and the remedy.
> - **Body half**, the run with `--body`. `check-release-body --body <file>` reads the file through the record reader and reads no workflow, so the `release` job's sparse checkout runs it with no workflow present. Each violation is a finding naming the file, its line and the rule it breaks, and a body carrying no record is a finding here, since this repository's producer always writes one. The clean line counts the items and assets read. `--body` may repeat, each file read as its own record.
>
> It exits 2 on a malformed or unset knob, on an unknown operand and on a positional workflow given beside `--body`, and 3 on an unreadable workflow or body file. **Argument mode (fixture capability):** `check-release-body [<workflow>...]` runs the battery half, positional workflows replacing the knob's set; `check-release-body --body <file>...` runs the body half. The fixture pair runs the body half, whose grammar carries the cases. `good/` holds a body exercising every kind with a 40-digit commit, an escaped id, a repeated id, a trailing unknown pair and an unknown line kind, and a second body with a 64-digit commit. `bad/` holds a body with an asset line before an item line and a malformed escape, a body with a 63-digit commit and one with a 65-digit commit. The battery half's wired and unwired workflows (the emitter call alone, a second call commented out, the two calls split across two workflows), the no-record body, a CRLF body, an unknown schema integer, a missing fixed pair and each exit-2 and exit-3 path are pinned by the module's unit tests, since a case can hold one verdict. **Honest limit:** the battery half checks the workflow's text, not that the step runs; a step that runs and refuses fails the tag's `release` job before the Release exists.
>
> Consumer-declared, because the producer is this repository's release job; a project emitting the grammar from its own pipeline brings its own check, and the reader rules are the contract it checks against.

`native/src/gates/release_body.rs`, registered in `native/src/gates/mod.rs`'s table with the knob `GATE_SDK_NATIVE_PUBLISH_WORKFLOW`; `scripts/check-release-body.gate`, couples `.github/workflows/publish.yml`, its `# spec:` line citing installer/SPEC.md §The release body; `scripts/gates.list`, the name after `check-release-assets`.

### (5) The fixtures, the unit tests and the local run {mechanical}

- `scripts/gate-tests/check-release-body/good/` and `bad/` — the cases delta 4 names, each with `args` and `expect.txt`.
- `native/src/release_body.rs` unit tests — each reader rule, the writer's escape set (a space, a non-ASCII byte and `%` escaped; `:` and `#` not), and a writer-then-reader round trip.
- `native/src/emit/release_body.rs` unit tests — over a temporary repository carrying an annotated tag, a note and a `dist` of two assets with sidecars: the record's lines and order, an alias heading's fragment, a `None` section, the `change` mapping per role, the sorted assets, and each exit-3 path.
- **The local run**, the completion check's third leg: the arm run against the newest release tag, its note and a `dist` assembled from that Release's assets, its output accepted by `check-release-body --body`, and the arm and `check-release-body --body` run again from a sparse clone carrying only the job's sparse list, the arm printing the same record and the gate accepting it, so the job's sparse checkout is proven before the tag's run.

### (6) The prose surfaces {mechanical} {user-facing: the same direction as delta 1}

**Not yet applied** — RELEASING.md §The procedure, step 5: "and writes the Release body *Verify the GitHub Release body* verifies" becomes "and writes the Release body, the record installer/SPEC.md §The release body fixes, which *Verify the GitHub Release body* verifies".

**Not yet applied** — RELEASING.md §The procedure, step 6: "one pointer sentence and the post's `https://checkwright.dev/` URL, derived from the note whose `release:` key names the tag. The post is the note's single home, and the Release is a pointer to it." becomes "the record [installer/SPEC.md §The release body](installer/SPEC.md#the-release-body) fixes, derived from the tag, the note whose `release:` key names the tag and the attached assets, the job refusing a record its own reader refuses. The post is the note's single home: the record's `note:` line points at it, and each `item:` line at the note section declaring it." and "Open the Release and follow the link." becomes "Open the Release and follow its `note:` link."

**Not yet applied** — docs/maintenance.md §Upgrading, after "The [releases page](releases.md) tabulates every note, with whether each needs action on upgrade.": "From the first release after v0.51.0, each GitHub Release's body is a machine-readable record of the same changes and assets, its grammar in [The release body](installer/SPEC.md#the-release-body)."

`.workflow/release-declarations.md` — a `## Behavior changes` bullet naming the Release body's record and the new arm.

## Producers and consumers

- **The record.** Producer: the `release` job, on every tag push, through the arm. Consumers: the job's own `check-release-body --body` before the Release exists; `site-health.yml`'s release-body arm, whose presence test holds because the `note:` value is the note URL it derives and whose resolution test probes each `install:` URL at its page; a consumer duty reading the body through the API under delta 1's reader rules. Each field's reader: `release-body`, every reader's rule 2 and 3; `version`, a consumer fetching assets by tag; `commit`, a consumer's identity key; `published`, a consumer ordering releases; `item`, a consumer's worklist, `change` its act-or-not; `asset`, a consumer's download check; `note`, a human following the link and site-health.
- **Earlier Releases.** No producer rewrites them: their bodies stay prose, and reader rule 2 reads them as carrying no record. site-health's two assertions hold over them unchanged.
- **The arm's operands.** Producer: the `release` job's step, from values it already derives. Consumer: the arm. The arm's knob reads are the roster's.
- **The gate's battery half.** Producer: the gate, at precommit and in the battery. Red: a publish workflow missing either call. **The body half.** Producer: the `release` job. Red: any reader refusal, or no record.
- **Point 2, roster-holding readers.** The arm joins the arm table, which `check-front-door-verbs` reads at HEAD and at the pinned tag (installer/SPEC.md §The front door's verbs). No front-door page advertises it (delta 6 adds a link and no code span), so invariant B has nothing to red; were one to, the pending admission admits an arm HEAD carries while the iteration has no disposition line or its line names a release, and the set record names one at this iteration's close. The gate joins `scripts/gates.list` and the gate table, whose generated readers are each regenerated by the command its freshness gate prints on red.
- **Point 6, every member.** The declaration-bearing roles after delta 1 are `gates`, `knobs`, `authoring`, `platforms` and `behavior` (`grep -n 'fn token_rule' -A8 native/src/release_sections.rs`): each yields items with `change` as delta 1 maps it, `gates` always `migrate`, `knobs` `migrate` on an arrow, the other three always `additive`.

## Existing sections updated

Roster probe: `git grep -n -i 'release body\|release-body\|notes-file\|needs_action' -- ':!docs/llms-full.txt' ':!docs/*/SPEC.md' ':!docs/posts' ':!TASK-QUEUE.md' ':!ROADMAP.md' ':!.workflow/survey-record.md' ':!docs/check-graph.html'`, read hit by hit. The site-health workflow and template, site-kit's SPEC and READMEs and the guard-kit breadth row name the release-body arm's contract, which holds unchanged over a record, so none moves; the workflow-state and audit-roster hits are iteration names.

- `installer/SPEC.md` — the new §The release body and §The upgrade contract's closing paragraph (delta 1), the gate's paragraphs (delta 4).
- `native/src/release_body.rs` — the writer and the reader (delta 2), their unit tests (delta 5).
- `native/src/emit/release_body.rs` and `native/src/emit/mod.rs` — the arm and its table row (delta 2), its unit tests (delta 5).
- `native/src/emit/release_table.rs` — the per-bullet action predicate (delta 2).
- `native/src/declaration.rs` and `gate-sdk/SPEC.md` §lib/declaration.sh — the exposed token and heading reads, and the container-arm bullet naming them (delta 2).
- `.github/workflows/publish.yml` — the `release` job's checkout, tag fetch, emit, check and edit test (delta 3).
- `native/src/gates/release_body.rs` and `native/src/gates/mod.rs` — the gate and its table row (delta 4).
- `scripts/check-release-body.gate` and `scripts/gates.list` — the descriptor and the registration (delta 4).
- `scripts/gate-tests/check-release-body/` — both cases (delta 5).
- `RELEASING.md` — §The procedure, steps 5 and 6 (delta 6).
- `docs/maintenance.md` — §Upgrading (delta 6).
- `.workflow/release-declarations.md` — the behavior bullet (delta 6).
- `docs/installer/SPEC.md` and `docs/gate-sdk/SPEC.md` — generated mirrors (all deltas).
- `docs/llms-full.txt`, `docs/enforcement.md`, `docs/value.md` and `docs/check-graph.html` — generated, each regenerated by the command its freshness gate prints on red (all deltas).

## Retired spellings

- `Full release note, including the allowed-red set and every behavior change:` — delta 3 removes the release job's prose pointer sentence, which the record replaces.

## Definition of Done

- [ ] **Causal completeness** — every point of canon-kit/SPEC.md §The causal-completeness check holds for the record, the arm, the job's wiring and the gate.
- [ ] **The completion check is a tree state** — the arm and the gate's fixture pair green, the `release` job wired, and delta 5's local run recorded in the build's journal. No observe half is owed.
- [ ] **Instruction surfaces: instruction only** — the workflow's `# spec:` lines name the step's rule, the grounds staying in §The release body.
- [ ] **Merged with no information lost** — §The release body lands whole; the edited passages are re-phrased in place, not appended to.
- [ ] **Amendment deleted** — this file removed on merge (`ls SPEC-*.md`).
- [ ] **Removals propagated** — `## Retired spellings` holds.
- [ ] **Done move** — `machine-readable-release-body` moves to Done at the build that merges this, a stage before the drain stage.
