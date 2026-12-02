# SPEC amendment: doctrine-reference

Pairs `doctrine-reference-mode`. `init --doctrine-only` still vendors the `doctrine-kit/` directory, so a consumer wanting the doctrine's digest resident and nothing of the kit in its tree has no supported form. This amendment adds `init --doctrine-reference`. It writes the doctrine block alone, and the block's link points at the copy of `DOCTRINE.md` in the commit the payload was packed from, published by the package's own repository. The parity gate the entry weighed is refused: such a tree holds neither a doctrine file nor a binary for a gate to read, the honest limit `--doctrine-only` already carries. So the earlier blocker, a gate needing the binary to carry its release's doctrine, does not arise.

**What the tree does today**, each bullet with the probe that settled it:

- §The doctrine-only install writes the `doctrine-kit/` directory, the agent file's seed and block, and the manifest, whose `profile` key holds the reserved name `doctrine-only` (`RESERVED` in `native/src/installer/profile.rs`). Its honest limit says no gate holds the block on such a tree, and `update` rewrites it.
- The digest is derived from the doctrine file the block links (doctrine-kit/SPEC.md §install-doctrine). The caller hands over one spelling, which is both the link written and, joined under the base, the path read. `init` calls `doctrine::install_in(root, agent, "doctrine-kit/DOCTRINE.md")` (`native/src/installer/recipe.rs`).
- §The packer stamps the payload's `package.json` with the commit it was packed from, the full 40-hex name, and the version. The stamped `package.json` is the npm package's manifest, whose `repository.url` is the package's repository (`installer/package.json`).
- Each release commit is published on that repository's host: `git ls-tree v0.64.0 doctrine-kit/DOCTRINE.md` resolves, and the host serves a file at any published commit under `<repository>/blob/<commit>/<path>`.
- The earlier spec read of this entry found no release-pinned copy, because the site serves master, and no doctrine carried in the binary, which reads `DOCTRINE.md` from disk. A link pinned to the payload's commit needs neither.

## What changes

### (1) The mode {design-bearing} {user-facing: the entry's deliverable, a resident doctrine with no vendored kit file, settled as an `init --doctrine-reference` mode whose block links the doctrine at the payload's own commit on its repository, with no gate and the doctrine-only mode's refusals}

**Not yet applied** — §The doctrine-only install's opening sentence *`init --doctrine-only` vendors doctrine-kit alone.* is rephrased, and the section is retitled *The doctrine installs*:

> `init --doctrine-only` vendors doctrine-kit alone, and `init --doctrine-reference` vendors nothing of it.

A paragraph follows the section's first:

> **`--doctrine-reference` writes the block alone.** It seeds the agent file where absent, writes the doctrine block and writes the manifest, and nothing else: no `doctrine-kit/` directory. The block's digest is derived from the payload's own `DOCTRINE.md`. Its link is that file at the payload's commit, `<repository>/blob/<commit>/doctrine-kit/DOCTRINE.md`. `<repository>` is the stamped `package.json`'s `repository.url`, read with a `git+` prefix and a `.git` suffix dropped. `<commit>` is the stamped commit. So the linked bytes are the bytes the digest was derived from, whatever tag the version names. The manifest's `profile` key holds `doctrine-reference`, a second reserved name.
>
> - **What it shares with `--doctrine-only`.** Every bullet below holds for both modes, each with its own reserved name. The modes refuse each other at exit 2, beside each other in one run or as a re-run over the other's manifest: leaving one for the other is `uninstall`, then a fresh `init`.
> - **Its refusals, at exit 2, before any write.** A payload whose `package.json` carries no `repository.url`, and one whose host is not `github.com`, since `/blob/<commit>/` is that host's spelling and another forge spells a file at a commit its own way.
> - **Why the commit and not the tag.** The version comes from the newest reachable tag (§The packer), so a pack between two tags names a tag whose `DOCTRINE.md` may differ from the payload's. The commit names the packed bytes on every pack.
> - **Honest limit, the reader.** The craft rules sit behind a remote link, so a session that cannot fetch reaches only the digest. The stage-rules emitter reads a doctrine file, and such a tree holds none and no binary.
> - **Honest limit, the copy.** The link resolves once the commit is published. A payload packed from an unpublished commit, or by a redistributor whose `repository.url` names a repository not holding that commit, links a copy no reader can fetch. The published channels pack from pushed release commits.

The *Honest limit* bullet's *a hand edit to either drifts unnoticed* is rephrased to cover the reference mode, whose doctrine is fixed at the linked commit:

> - **Honest limit:** no gate holds the block on such a tree. `update` rewrites the block with the doctrine its payload carries, so the two agree after every run of it. A hand edit to the block, or to a vendored `DOCTRINE.md`, drifts unnoticed until the adopter registers `check-doctrine-registration`, which needs a profile.

`--doctrine-reference` joins `--doctrine-only` in `FLAGS` and the front-door flag table, for `init` and `update`, and §The binary mode's sentence *`--doctrine-only` beside it refuses* names both flags.

doctrine-kit/SPEC.md §install-doctrine's paragraph *The two paths are the block's spelling as well as its operands* gains a sentence after its last:

> A caller may also hand over a link spelling apart from the doctrine path it reads, which `init --doctrine-reference` does: the digest is derived from the payload's file and the link names that file's published copy.

doctrine-kit/SPEC.md §Layout and configuration's *or alone under `init --doctrine-only`* is rephrased *or alone under `init --doctrine-only`, or not at all under `init --doctrine-reference` (installer/SPEC.md §The doctrine installs)*.

### (2) The code {design-bearing} {user-facing: the lead's ruling on the audit, 2026-12-02 — `uninstall` trims the block on the reference profile name, the manifest recording no kit and an empty `files`}

**Not yet applied** — `native/src/doctrine.rs`' `install_in` takes an optional link spelling apart from the read path. `native/src/installer/profile.rs`' `RESERVED` becomes the two names. `native/src/installer/mod.rs`' flag table, `init.rs` and `update.rs` take the mode: the link composed from the stamped `package.json`, the refusals, and the modes' mutual refusal. The manifest this mode writes records no kit and an empty `files`, since nothing is vendored. The readers that branch on the profile name are `init` and `update`, which re-apply the recorded mode on a re-run, and the profile module's reserved-name drop, and each takes both names. `native/src/installer/uninstall.rs` trims the doctrine block today only where the manifest's `kits` holds `doctrine-kit`, so it gains a branch trimming it on the `doctrine-reference` profile name. `doctor` and `prove` branch on neither name (a grep of `native/src/installer` for the profile name finds `init`, `mod`, `profile` and `update` alone), and the smoke's uninstall assertion holds them to it.

### (3) The cases {mechanical}

**Not yet applied** — `native/src/installer/` unit tests cover the link composition (a `git+…​.git` URL, a bare one, an absent one and a foreign host) and the two modes' mutual refusal. The consumer smoke gains a `doctrine-reference arm` row beside `doctrine-only arm`, in `native/src/emit/installer_smoke/doctrine_reference.rs`. It asserts `init --doctrine-reference` stages the agent file and the manifest and no `doctrine-kit/` path, and that the block links the stamped commit's URL with the payload's digest. It also asserts that a re-run is unchanged, that `--doctrine-only` over it is refused, and that `uninstall` removes the block.

## Producers and consumers

- **The link.** Producer: the mode (delta 1), from the stamped `package.json`. Consumers: a session reading the agent file. `check-doctrine-registration` does not run on such a tree.
- **The reserved name.** Producer: the manifest write. Consumers: `init`, `update` and `uninstall`, which branch on `profile`, and the profile module's reserved-name drop.
- **The stamp.** Producer: §The packer, unchanged. Consumer: the mode (delta 2).
- **Point 2, roster-holding readers.** The flag table and its README table, read by `check-front-door-verbs`. The consumer smoke's roster. `RESERVED`. Roster probe: `git grep -n -l -e doctrine-only -e doctrine_only -- ':!docs/posts' ':!TASK-QUEUE.md'`.
- **Point 5, narrowing.** None: no existing run reads differently.

## Existing sections updated

Roster probe: as point 2, over the tracked tree.

- `installer/SPEC.md` §The doctrine-only install — retitled, the opening, the mode's paragraph and the honest limit (delta 1).
- `installer/SPEC.md` §The binary mode — the refusal sentence names both flags (delta 1).
- `installer/SPEC.md` §The manifest — the `profile` row's citation, naming both reserved names (delta 1).
- `installer/SPEC.md` §The consumer smoke — the doctrine-only arm's citation, and the doctrine-reference arm beside it (deltas 1 and 3).
- `doctrine-kit/SPEC.md` §install-doctrine — the link-spelling sentence (delta 1).
- `doctrine-kit/SPEC.md` §Layout and configuration — the install clause (delta 1).
- `installer/README.md` — the flag row and the mode's line, its section citation retitled (delta 1).
- `doctrine-kit/README.md` — the install line naming both modes, its section citation retitled (delta 1).
- `docs/kits.md` — the sentence naming the doctrine-only install (delta 1).
- `native/src/doctrine.rs` — the link spelling (delta 2).
- `native/src/installer/profile.rs` — the reserved names (delta 2).
- `native/src/installer/mod.rs` — the flag row (delta 2).
- `native/src/installer/init.rs` — the mode, and its `spec:` citations retitled (delta 2).
- `native/src/emit/installer_smoke/doctrine_only.rs` — its `spec:` citations retitled (delta 3).
- `native/src/installer/update.rs` — the mode and its usage (delta 2).
- `native/src/installer/uninstall.rs` — the block trimmed on the reference profile name (delta 2).
- `native/src/emit/installer_smoke/roster.rs` — the row (delta 3).
- `native/src/emit/installer_smoke/doctrine_reference.rs` — the case (delta 3).
- `native/src/emit/installer_smoke/mod.rs` — the module (delta 3).
- `scripts/gate-tests/check-front-door-verbs/good/head/installer/README.md` — the fixture's README copy, where its flag table must stay in step (delta 1).
- `.workflow/release-declarations.md` — a new-flag bullet (delta 1).
- `docs/installer/SPEC.md` — the generated mirror (all deltas).
- `docs/doctrine-kit/SPEC.md` — the generated mirror (all deltas).
- `docs/installer/README.md` — the generated mirror (delta 1).
- `docs/doctrine-kit/README.md` — the generated mirror (delta 1).
- `docs/llms-full.txt` — the generated corpus (all deltas).

## Retired spellings

<!-- retired-spelling-exempt: a dated release post is history and keeps the title it shipped under -->
- `§The doctrine-only install`, the section citation, becomes `§The doctrine installs` (delta 1).

## Definition of Done

- [ ] **Causal completeness** — every point of canon-kit/SPEC.md §The causal-completeness check holds for each new state, event, interface and obligation.
- [ ] **Instruction surfaces: instruction only** — each refusal names the flag, the field or the host at fault.
- [ ] **Merged with no information lost** — the opening and the honest limit are rephrased, not appended to.
- [ ] **Amendment deleted** — this file removed on merge (`ls installer/SPEC-*.md`).
- [ ] **Removals propagated** — `## Retired spellings` holds.
- [ ] **Entry moved** — `doctrine-reference-mode` moves to Done before the drain stage.
- [ ] **Gaps filed** — cross-component gaps discovered during the work filed as debt tasks (a build-time causal gap is resolved that session, not deferred).
