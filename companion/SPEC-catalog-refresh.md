# SPEC amendment — an arm prints the catalog refresh, and a session files it

Amends `companion/SPEC.md` for queue entry `catalog-refresh-arm`. The release runbook's catalog step has a session compose the Spec Kit catalog's version update by hand: the title, and each line of the submission the release moves. The version, the archive's URL and the changelog URL each recur in the form, in the install example and in the proposed catalog entry, so the step is several edits that must agree.

**The arm prints and never posts (lead decision, not a ruling).** Its output is a prepared submission. It opens no connection and takes no credential. The session reads it, completes the issue and files it under the runbook's account step.

**It prints each moved line and nothing else (stage decision, not a ruling).** Three designs are refused:

- *Rewriting the previous refresh's body.* The body carries testing claims about one release. A substitution would carry last release's rehearsal under this release's version, in a form that reads as checked.
- *Printing the whole form.* Its fixed sections are the listing's, stated upstream in the previous refresh. A copy here would be a second home that drifts.
- *Fetching the sidecar itself.* The session holds the host tool and the arm would gain a network path for one small file.

## What changes

### (1) The arm {design-bearing} {user-facing: the arm prints a prepared submission for a session to file, and posts nothing}

`companion/SPEC.md` gains a section after §Packing the extension (**Not yet applied**):

> ## The catalog refresh
>
> `run-gates.sh --emit catalog-refresh --tag <tag> --sidecar <file>` prints the version update the Spec Kit community catalog takes for one release: the issue's title, then each line of the submission that moves with the release. It posts nothing and opens no connection. A session copies the rest of the form from the previous refresh, writes the testing details and the entry's `updated_at` for this release, and files it.
>
> - **The title** is `[Extension]: Update <name> to <version>`. `<version>` is the tag less its leading `v`.
> - **The form's fields** follow under the form's own headings: the version, the download URL and the changelog URL. After them come the line stating the archive's digest, the install example's line and the `version`, `download_url` and `changelog` members of the proposed entry.
> - **Its sources.** `<name>`, the extension's id and the repository URL are read from `speckit/extension.yml` under `GATE_LOCAL_COMPANION_DIR`. Both URLs are composed from the repository URL and the tag. The digest is copied from the sidecar and never recomputed.
> - **Refusals, exit 2 with nothing printed:** an operand missing, repeated or unknown; a tag that is not `v` followed by a release version; a manifest with no name, id or repository; a sidecar that names nothing on disk, is not one digest line, or names another file than `checkwright-companion-<version>.zip`. The last one is a sidecar from another release, the error a hand-composed refresh hides.
>
> **Honest limit.** The arm checks that the sidecar is the tag's by name. Whether the published archive hashes to that digest is `check-release-assets`' and the `front-door` job's finding. The form's headings are Spec Kit's, so a change to its form is met at the next filing.

Implementation notes for the build, none of them contract:

- The module is `native/src/emit/catalog_refresh.rs`, its arm-table row `Grammar::Parsed` beside `--emit-support-table`, its purpose line in `feature_roster.rs`.
- The sidecar line is read by `release_assets::sidecar_line`, the one reader. The operand loop is the shape `release_body.rs` holds. Where the two would be copies, the loop is lifted into one helper both call.
- The tag's version shape is tested by `release_bump::parse_version`, the parser the release arms already call. A tag it refuses is the arm's refusal.
- Unit tests hold the rendered text for a synthetic manifest, tag and sidecar, and each refusal. The arm is advisory tooling, so it owes no fixture pair.

### (2) The runbook runs the arm {mechanical} {user-facing: the same decision}

`RELEASING.md` step 8 keeps its duty, its timing, its account step and its list of four fields. After the list it gains (**Not yet applied**):

> Fetch the sidecar into scratch with `gh release download <tag> --pattern 'checkwright-companion-*.sha256'`, then run `bash gate-sdk/bin/run-gates.sh --emit catalog-refresh --tag <tag> --sidecar <file>`, which prints the title and every line the release moves ([companion/SPEC.md §The catalog refresh](companion/SPEC.md#the-catalog-refresh)). The testing details are this release's own and are written by hand.

## Producers and consumers

- **Producers:** `speckit/extension.yml`, tracked; the release's tag; the `.sha256` sidecar `scripts/ci-pack-extension.sh` writes and the publish run attaches.
- **Consumers:** the closing session, at runbook step 8. The feature roster reads the arm's purpose line. Nothing parses the output.
- **Red on narrowing:** none. No gate reads the arm, and no state it writes exists.
- **Release surface:** none. The arm serves this repository's release and changes nothing an adopter runs, so the release declarations take no entry.

## Existing sections updated

The roster is from `git grep -n -E "Extension\]: Update|emit-support-table|community catalog"` over the tracked tree outside `docs/posts`. Its hits in `companion/speckit/README.md` and `docs/speckit.md` describe the listing alone and stay as they are.

- `companion/SPEC.md` — delta 1, the new section.
- `RELEASING.md` step 8 — delta 2.
- `native/src/emit/mod.rs` and `native/src/emit/feature_roster.rs` — delta 1, the arm's row and purpose.
- `.workflow/surface-ceiling.txt` — delta 1, re-stamped by `--emit always-loaded --ceiling` in the commit that grows `companion/SPEC.md`, since `check-surface-ratchet` reds on growth until it is.
- `docs/companion/SPEC.md` and `docs/llms-full.txt` — delta 1, regenerated.
## Retired spellings

- None — a hand step gains an arm, and no name is retired.

## Definition of Done

- [ ] Deltas 1 and 2 merged with no information lost: the section, the arm, its tests and the runbook step.
- [ ] The arm, run on the last tag with its published sidecar, prints values equal to that release's filed refresh.
- [ ] No issue is filed and no other GitHub write is made by this unit.
- [ ] No SPEC carries a date, a version history or this unit's slug.
- [ ] Markers gone, amendment deleted, battery and the crate's tests green, gaps filed.
