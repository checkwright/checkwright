# SPEC amendment: payload-release-notes

Pairs `release-changelog-in-payload`. A release's package carries kits, recipes, the profiles and the license, but no release note. The dated note sits in the tree at the tag, and its machine-readable twin is the Release body. An adopter reading what an upgrade changes goes to the site, not to the package it installed. This amendment adds `GATE_SDK_PAYLOAD_NOTES`, a directory of release notes the packer carries into the package's `release-notes/`, and binds it here to the posts directory.

**What the tree does today**, each bullet with the probe that settled it:

- `installer/package.json`'s `files` roster is `bin/`, `payload/`, `recipes/`, `profiles.list`, `README.md` and `LICENSE`. installer/SPEC.md §Layout names no note, and `git grep -n -i changelog -- installer native/src/emit/pack_installer.rs` finds none.
- `pack` in `native/src/emit/pack_installer.rs` extracts each `GATE_SDK_PAYLOAD_RECIPES` directory from the stamped commit with `git archive` (`recipe_plan`, `tracked_under`), refusing a directory with no tracked file. It places the license text from the commit's bytes (`license_text`).
- A note is a file under the posts directory carrying a non-empty `release:` key, read through `front_matter_release` (`notes` in `native/src/emit/release_table.rs`). This repo's posts directory, `docs/posts` (`GATE_LOCAL_RELEASE_POSTS_DIR`), holds 65 notes and one post that is not a note. Together they are 809 kB, or 225 kB gzipped (`cat docs/posts/*.md | wc -c`, and `gzip -9` over the same stream).
- The release body cannot ride the package, since it digests the Release's assets, the package among them (installer/SPEC.md §The release body).
- Six of the notes' links are relative paths reaching outside the posts directory, such as `../installer/SPEC.md` (a grep of the notes for a markdown link opening with neither `#` nor `h`).
- The consumer smoke holds the package-root license in `native/src/emit/installer_smoke/masked.rs`.

## What changes

### (1) The knob and the carried notes {design-bearing} {user-facing: the entry left the name, the scope and any machine-readable twin to spec; settled as `release-notes/<note's file name>` at the package root, every note at the stamped commit, verbatim, and no machine-readable twin in the package}

**Not yet applied** — gate-sdk/SPEC.md §Layout and configuration gains a knob bullet after `GATE_SDK_PAYLOAD_RECIPES`:

> - `GATE_SDK_PAYLOAD_NOTES` (default empty): the repo-relative directory of release notes the packer carries to the package root's `release-notes/` (installer/SPEC.md §The packer). A note is a file directly in it carrying a non-empty `release:` front-matter key. Empty carries none. A directory holding no note at the stamped commit refuses the pack at exit 2.

gate-sdk/SPEC.md §Consumer payload's recipes paragraph is followed by:

> **The package may also carry the publisher's release notes**, from the directory `GATE_SDK_PAYLOAD_NOTES` names. They ride the package root beside the recipes, for the reason the recipes do: every directory under the payload is a kit to its readers.

installer/SPEC.md §Layout gains, after `recipes/`:

> - `release-notes/` — every release note at the packed commit, carried at pack time from the directory `GATE_SDK_PAYLOAD_NOTES` names (§The packer), never tracked here. It is absent from a package packed with the knob empty.

installer/SPEC.md §The packer's paragraph *Recipes are extracted, like kits, from the stamped commit* is rewritten:

> **Recipes and notes are extracted, like kits, from the stamped commit.** For each `GATE_SDK_PAYLOAD_RECIPES` pair the packer extracts the directory's tracked files with `git archive` into `{asm}/recipes/<name>/` (§Payload recipes). It refuses at exit 2 a name outside the knob's grammar, and a directory with no tracked file at that commit, since a recipe the package cannot carry is a broken payload. From the directory `GATE_SDK_PAYLOAD_NOTES` names, it extracts each tracked file directly in it whose front matter carries a non-empty `release:` key, byte for byte under its own name, into `{asm}/release-notes/`. The key is read with the reader the releases table reads it with. A directory holding no note at that commit refuses at exit 2. Extraction is not a write into packed content, so the write set stays four.

and a bullet set follows it:

> - **Why every note, not this release's.** An adopter upgrading across several releases reconciles each one's note, and a package carrying only its own would send them back to the site for the rest. The whole set is about a quarter of a megabyte compressed, against per-target binaries many times that.
> - **Why verbatim.** Each note keeps its file name, which opens with its date, and its `release:` key, so the carried set is the corpus every release gate reads. A composed single file would be a second rendering of it with a format of its own.
> - **Why no machine-readable twin rides.** The release body is the twin, and it digests the package, so it cannot ride inside it. Each note's declaration-bearing sections are already read by machine through the declaration holder, so a carried note is as machine-readable as the published one.
> - **Honest limit.** A note's relative link reaching outside the posts directory does not resolve in the package. The note's published copy, which the release body's `note` line names, resolves it.

The footprint's first member, the tracked set at the stamped commit, gains the notes directory, so a dirty note refuses the pack as a dirty recipe does.

`installer/package.json`'s `files` roster gains `release-notes/`, since this repo's packs always carry notes. This repo binds `GATE_SDK_PAYLOAD_NOTES = docs/posts` in `scripts/gate-sdk-config.knobs`. `GATE_LOCAL_RELEASE_POSTS_DIR` holds the same value for this repo's release gates. The two are separate knobs, because the packer is kit mechanism and reads no consumer-declared gate's knob.

### (2) The packer's code {mechanical}

**Not yet applied** — `pack` gains a notes step beside `recipe_plan`, reading `GATE_SDK_PAYLOAD_NOTES` through the knob table. It lists the directory's files at the commit with `git ls-tree`, reads each through `tracked_file`, and keeps those for which `front_matter_release` answers non-empty. `footprint` adds the directory to the first member's pathspec. The row is `Row::scalar("GATE_SDK_PAYLOAD_NOTES", "")` in `native/src/knobs/gate_sdk.rs`, and the arm's `KNOBS` roster gains the name.

### (3) The cases {mechanical}

**Not yet applied** — the consumer smoke's license check in `native/src/emit/installer_smoke/masked.rs` gains its neighbour. The packed package's `release-notes/` holds exactly the files under the bound directory carrying a non-empty `release:` key, each byte-equal to its tracked copy, and a post with no key is absent. `pack_installer.rs`' unit tests gain: a directory holding only a post with no `release:` key refuses at 2, and an empty knob carries no directory.

## Producers and consumers

- **`GATE_SDK_PAYLOAD_NOTES`.** Producer: the publisher's knob file (delta 1). Consumers: the packer and its footprint (delta 2).
- **`release-notes/`.** Producer: the packer (delta 2). Consumers: the adopter reading the installed package, the tarball or the npm package directory. No verb reads it and `init` copies none of it into a consumer tree, since a note is the publisher's prose and not a kit.
- **The refusal at 2.** Producer: the packer (delta 2). Consumers: the pack call sites, the consumer smoke and `publish.yml`'s `pack:` job, each failing on a non-zero exit.
- **Point 2, roster-holding readers.** `installer/package.json`'s `files` roster, installer/SPEC.md §Layout, the knob table and the SPEC's knob roster. Roster probe: `git grep -n -e GATE_SDK_PAYLOAD_RECIPES -e 'recipes/' -- gate-sdk/SPEC.md installer native/src scripts`.
- **Point 5, narrowing.** None. A package gains a directory, and no consumer reads it.

## Existing sections updated

Roster probe: as point 2, over the tracked tree.

- `gate-sdk/SPEC.md` §Layout and configuration and §Consumer payload — the knob bullet and the paragraph (delta 1).
- `installer/SPEC.md` §Layout and §The packer — the bullet, the rewritten paragraph, its bullets and the footprint member (delta 1).
- `gate-sdk/SPEC.md` bullet *Partial, on the same ground* — `--pack-installer`'s declared-knob list gains `GATE_SDK_PAYLOAD_NOTES` (delta 2).
- `installer/package.json` — the `files` entry (delta 1).
- `scripts/gate-sdk-config.knobs` — this repo's binding (delta 1).
- `native/src/emit/pack_installer.rs` — the notes step, the footprint and the unit tests (deltas 2 and 3).
- `native/src/knobs/gate_sdk.rs` — the row (delta 2).
- `native/src/emit/installer_smoke/masked.rs` — the smoke case (delta 3).
- `.workflow/release-declarations.md` — a knobs bullet and a behaviour-change bullet for the package's new directory (delta 1).
- `docs/gate-sdk/SPEC.md` and `docs/installer/SPEC.md` — the generated mirrors (all deltas).

## Retired spellings

- None — the knob and the directory are additions, and the recipes paragraph keeps its sentences.

## Definition of Done

- [ ] **Causal completeness** — every point of canon-kit/SPEC.md §The causal-completeness check holds for each new state, event, interface and obligation.
- [ ] **Instruction surfaces: instruction only** — the refusal names the knob and the directory, never the grounds.
- [ ] **Merged with no information lost** — the packer's recipes paragraph is rewritten, not appended to.
- [ ] **Amendment deleted** — this file removed on merge (`ls installer/SPEC-*.md`).
- [ ] **Removals propagated** — `## Retired spellings` holds.
- [ ] **Hosted legs read** — the consumer smoke green on the hosted legs of the build-end push, which validate reads.
- [ ] **Entry moved** — `release-changelog-in-payload` moves to Done before the drain stage, once the hosted legs read green.
- [ ] **Gaps filed** — cross-component gaps discovered during the work filed as debt tasks (a build-time causal gap is resolved that session, not deferred).
