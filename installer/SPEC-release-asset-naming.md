# SPEC amendment: release-asset-naming

Pairs `release-asset-naming-contract`. An adopter fetching a release by URL derives each asset's address from the pinned version, and this SPEC promises only that each printed download URL names its version. The release-assets declaration already lists the names, and `check-install-pin` holds the fetch surfaces to them. The producing side is the gap: the per-target archives and every sidecar are named in `publish.yml`'s shell, and the one check holding those names to the declaration runs in that job, so a break first shows at a publish. This amendment states the address as a contract and moves the archives and their sidecars into the packer, which holds the names it writes to the declaration at every pack, on a contributor's tree and in the consumer smoke.

**Direction (lead, 2026-12-03, not a ruling):** the check runs at pack time over the packer's own asset names, both locally and in the consumer smoke, so no publish run observes it; the repository identity stays config.

**Decision (lead, 2026-12-03, not a ruling):** archive cutting and sidecar hashing move into `--pack-installer --artifacts`, the packer being the single hashing site for what it writes (delta 2), the extension packer still hashing its own archive's sidecar as gate-sdk/SPEC.md §Consumer payload's one-producer paragraph says. The companion archive stays checked by `--dist` at publish.

**What the tree does today**, each bullet with the probe that settled it:

- The address is stated nowhere as a contract. The only promise is that every explicit download URL the install pages print names its version. Probe: `grep -n "every explicit download URL" installer/SPEC.md`.
- The names are declared once, a template line under gate-sdk/SPEC.md §Consumer payload. Probe: `grep -n "release-assets:" gate-sdk/SPEC.md`.
- `check-install-pin` invariant C holds every fetch surface's asset token to that declaration at the pinned tag. Probe: installer/SPEC.md §The hosted install pin.
- `--pack-installer` writes the tarball alone. `npm pack` names it from the stamped `package.json`. Probe: `grep -n '"--out"' native/src/emit/pack_installer.rs`.
- `publish.yml`'s `pack` job cuts each per-target archive and every sidecar in shell. It then runs `check-release-assets --dist` over the output directory, the only check of the produced names. Probe: `grep -n "tar -czf\|sha256sum\|--dist" .github/workflows/publish.yml`.
- The consumer smoke packs with `--artifacts`, so it already holds the binaries the archives carry. Probe: `grep -n "fn pack_with" -A14 native/src/emit/installer_smoke/staging.rs`.
- The stamped `package.json`'s `repository.url` already resolves a repository address, and `--doctrine-reference` refuses a non-`https://github.com/` value. Probe: installer/SPEC.md §The doctrine installs.

## What changes

### (1) The address contract {design-bearing} {user-facing: an adopter derives each asset's URL from a stated contract rather than an observed shape}

**Not yet applied.** installer/SPEC.md §Versioning gains a subsection after §The release channel:

> ### The release asset addresses
>
> **Every asset of a Release is at `<repository>/releases/download/v<version>/<asset>`.** `<repository>` is the stamped `package.json`'s `repository.url`, read as §The doctrine installs reads it. `<version>` is that file's stamped version. `<asset>` is one expansion of the release-assets declaration (gate-sdk/SPEC.md §Consumer payload) over that version and the payload's target roster. The declaration's templates are the contract's names. An adopter holding the payload derives every address from it, and one holding only a version derives it from the declaration at the tag `v<version>`.
>
> **A name change is a contract change.** A commit that edits the declaration line declares the change on the release declaration surface's Behavior changes section, led by the old template. `check-install-pin` invariant C then reds every fetch surface still spelling the old name.
>
> **Held on both sides.** The packer holds what it writes to the declaration at every pack (§The packer). `check-install-pin` holds what each fetch surface reads (§The hosted install pin). `check-release-assets` holds the whole set at the tag.

The sentence "every explicit download URL it prints names its version" under §The release channel is unchanged. §The gate binary's *honest bound* paragraph, which names "a versioned archive per target", gains a pointer to the new subsection.

### (2) The packer writes the release's own assets and holds their names {design-bearing} {user-facing: a pack whose asset names break the declaration goes from pass to refused, on every pack rather than at publish}

**Not yet applied.** installer/SPEC.md §The packer gains, after the four-writes list:

> **Into `--out` the packer writes the assets it produces, and nothing else.** It writes the tarball. Given `--artifacts`, it also writes each roster target's archive, `<binary>-<version>-<target>.tar.gz`, cut from the assembled payload's `payload/artifact/<target>/`, so the archive carries the bytes and mode the packer placed. `<binary>` is the gate binary's name, as the packer already resolves it. Beside each asset it writes `<asset>.sha256`, hashed in process at the one site that wrote the asset.
>
> **Then it holds those names to the release-assets declaration**, read from the declaring doc `check-release-assets` reads by default, in the packed tree. Two assertions, each over the version and roster the pack used:
>
> - every name written expands from a declared template;
> - every expansion of a template the packer owns was written. The packer owns the template its tarball expands from and every `{target}` template, and the `.sha256` template of each.
>
> A failure of either refuses at exit 1, naming the name or the expansion and the declaration line, and leaves `--out` holding what was written for the reader. A template the packer does not own is another producer's, such as the companion archive, and the pack demands nothing of it. A packed tree carrying no declaring doc is checked against nothing, and the clean line says so. This repository's battery holds the declaration present (gate-sdk/SPEC.md §check-release-assets).

gate-sdk/SPEC.md §Consumer payload's one-producer paragraph changes from "The `pack` job hashes what it cuts, the tarball and each per-target archive, at one site" to "The packer hashes what it writes, the tarball and each per-target archive, in process at one site". Its archive paragraph changes from "Each archive is drawn from the packed tarball's `payload/artifact/<target>/` rather than from the downloaded artifact" to "The packer cuts each archive from the payload it assembled rather than from the downloaded artifact". gate-sdk/SPEC.md §check-release-assets' publish-half bullet changes from "after the per-target archives are written" to "after the packer and the extension packer write their assets".

**The ownership rule is derived, not listed.** A packer that stops writing archives still owns the `{target}` templates, so their absence is a refusal rather than a quietly smaller set.

### (3) The release path and the smoke follow {mechanical}

**Not yet applied.** In `publish.yml`'s `pack` job, the archive loop and the `sha256sum` line are deleted. The job keeps the version-stamp check, the extension packer and the `--dist` call. The `--dist` call still holds the whole set, the companion archive included, as the last read before attestation. The job's own shell then holds no hasher beside the extension packer's, so §check-gate-substrate-parity assertion F, which reads each workflow's text for hashing sites, is run over the edit and must stay green.

In the consumer smoke, the tarball hand-out under `INSTALLER_SMOKE_TARBALL_OUT` copies the packer's sidecar rather than emitting its own, since the packer is now the digest's one producer. Every smoke pack that passes `--artifacts` runs both assertions.

### (4) The tests {mechanical}

**Not yet applied.** `native/src/emit/pack_installer.rs` gains unit tests:

- a written name no template expands to refuses;
- an owned `{target}` expansion missing for one roster line refuses;
- an unowned template's absence passes;
- a packed tree with no declaring doc passes and says so.

The declaration reader moves to a module both `pack_installer.rs` and `native/src/gates/release_assets.rs` read, so the grammar has one reader. The smoke's artifact arm asserts that `--out` holds one archive and one sidecar per roster line it packed.

## The seam

The packer's asset writes, the ownership rule and the check are kit mechanism: gate-sdk/SPEC.md §Consumer payload owns the payload assembler for any consumer that redistributes kits.

Consumer config is everything that names a product or a place:

- the declaration line's templates;
- the binary's name knob;
- the stamped `package.json`'s `name` and `repository.url`, so the repository identity is a field of the payload, never a kit literal;
- which job of which workflow invokes the packer, which stays §The packer's disposition.

## Producers and consumers

- **The asset set in `--out`.** Producer: the packer. Consumers: the `pack` job's `--dist` call and attest steps, and the smoke's hand-out.
- **The refusal on a broken name.** Producer: the packer. Consumer: the contributor or the smoke leg, which reads the name and the declaration line.
- **The address contract.** Producer: this SPEC, from the declaration and the stamped `package.json`. Consumer: an adopter deriving a URL.
- **Point 2, roster-holding readers.** The declaration's readers, `check-release-assets`, `check-install-pin` and now the packer, read through one module (delta 4). Probe: `git grep -n "release-assets:" -- native/src`.
- **Point 5, widening, no narrowing.** New red: a pack whose written names break the declaration. No pack that matched the declaration starts failing. Probe: `bash gate-sdk/bin/run-gates.sh --installer-smoke` at merge.
- **Fields.** None added. `repository.url` is already a stamped field.

## Existing sections updated

Roster probe: `git grep -n -e "per-target archive" -e "release-assets" -e "every explicit download URL" -- . ':!docs' ':!*/SPEC-*.md'`, run over the tracked tree.

- `installer/SPEC.md`:
  - §Versioning, the new subsection (delta 1);
  - §The gate binary, the pointer (delta 1);
  - §The packer (delta 2).
- `gate-sdk/SPEC.md`:
  - §Consumer payload, the one-producer and archive paragraphs (delta 2);
  - §check-release-assets, the publish-half bullet (delta 2).
- `native/src/emit/pack_installer.rs` and `native/src/gates/release_assets.rs` (deltas 2 and 4).
- `.github/workflows/publish.yml` (delta 3).
- `native/src/emit/installer_smoke/` (deltas 3 and 4).
- `installer/README.md`, whose per-target archive sentence keeps its claim (delta 2).
- `.workflow/release-declarations.md`, a Behavior changes bullet led by `--pack-installer` (delta 2).
- `docs/installer/SPEC.md` and `docs/gate-sdk/SPEC.md`, the generated mirrors (all deltas).

## Retired spellings

- None — no asset, gate or knob is renamed, and the archive's name is unchanged.

## Definition of Done

- [ ] **Causal completeness:** every point of canon-kit/SPEC.md §The causal-completeness check holds for each new state, event, interface and obligation.
- [ ] **Instruction surfaces: instruction only:** the refusal names the name, the expansion and the declaration line, and carries no grounds.
- [ ] **Merged with no information lost:** the names stay the declaration's alone, and the contract points at them.
- [ ] **Amendment deleted:** this file is removed on merge (`ls installer/SPEC-*.md`).
- [ ] **Removals propagated:** `## Retired spellings` holds.
- [ ] **Entry moved:** `release-asset-naming-contract` moves to Done before the drain stage.
- [ ] **Gaps filed:** cross-component gaps discovered during the work are filed as debt tasks. A causal gap found at build time is resolved in that session, not deferred.
