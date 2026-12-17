# SPEC amendment: non-blocking platforms

macOS and Windows stay supported and stop holding a release. Two things hold one today. The tag waits for every platform's test legs, and `publish.yml` packs only once all seven build legs have run. A hosted runner that never arrives stops both and says nothing about the tree.

After this change the tag waits for Linux and the battery. The publish run ships whatever built, once the host has given up on a runner for the rest. A platform that missed a release gets its binary in the next one. Until then its installer offers the last release that has one.

**What was measured.** In nine legs over six runs of this repository, the host cancelled a job that no runner took 15 minutes after creating it, to the second or the one after, with no step run. A macOS or Windows build leg that got a runner took under four minutes to build. So the host already bounds the wait.

## What changes

**Not yet applied** — every delta below is pending build.

### (1) The tag waits for Linux

The two Windows lines of `native/runners.list` take the `advisory` class the macOS line already has, so the binding run carries the battery and the Linux legs alone. {mechanical} {user-facing: operator direction, 2026-12-17}

- The tag waits for the `gates` run of its commit to go green, and for nothing else. The `advisory` run is read when it concludes (delta 3).
- The class keeps its meaning in gate-sdk/SPEC.md: it says when a run is read, and never whether the platform is published. Moving the class needs no workflow change, since every leg already resolves its class from the map.
- **Honest limit:** `advisory.yml` runs on a push alone, so a pull request is no longer tested on Windows. Delta 2 still compiles it there.
- **Honest limit, the shared producer:** the advisory run builds macOS and both Windows triples in one `native-artifacts` matrix, and the smoke jobs behind it take that job's whole result. A macOS runner that never arrives leaves the matrix cancelled, so the Windows install smoke then skips although its own artifact built. `crate-tests-windows` needs no producer and still runs. A skipped smoke owes no entry (delta 3), and a release passing without it names it in the note.

### (2) A compile failure is seen on Linux

The `gates` job's cross-check runs `cargo check` for every roster triple of the `advisory` class, derived from the two maps, in place of the one triple it spells. {mechanical}

- A crate that does not compile for macOS or Windows then reds the binding run, before the tag and on pull requests, with no scarce runner.
- **Inferred, cannot run before build (it needs the cross targets installed, and it is seen first at the push):** that the check passes for `aarch64-pc-windows-msvc` and `aarch64-apple-darwin` on a Linux runner. A check never links, and the crate's only dependencies are `serde_json` and `libc`. A triple that cannot be checked there is dropped from the loop by name, with the reason in the workflow.

### (3) A red is read, filed and fixed later

A macOS or Windows test failure never holds the tag by itself, and is never left to memory. {design-bearing} {user-facing: operator direction, 2026-12-17}

- **Who reads, and when.** Each close reads the newest concluded `advisory` run before its push, and again when it composes a release note. The legs run on every push, so a failure nobody fixed is red again at the next close.
- **What the read owes.** Every leg that ran and failed has a live queue entry. The reader files one with `--emit file-gap` where none does. A leg the host cancelled with no step run says nothing about the tree and owes no entry.
- **The one red that holds a tag** is a leg showing that an install or an upgrade damages the adopter's tree. That is a defect of the release on any platform.
- **The release note names what is known.** Its Upgrading section gains a *Known platform failures* slot, written only when there is something to say: the platform, what fails there, and what its adopter does about it. It also names a platform no test leg has run on since the previous release. The section is free prose that no gate compares, so the slot needs no roster change.

### (4) The shipped roster

A new arm, `--emit shipped-roster`, decides which targets this release ships and writes the roster the packer reads. {design-bearing}

`--emit shipped-roster --jobs <file> --releases <file> --version <X.Y.Z> --stalled-after <seconds> --out <file>` reads the publish run's jobs and the repository's published Releases, both as the host's API returns them, and the target roster and runner map through their knobs. It is a pure function of those inputs and calls no network. Per roster target it finds the one build job whose matrix names the triple:

| the target's build job | its class | outcome |
| --- | --- | --- |
| succeeded | either | ships |
| cancelled, no step run, at least the stall bound after its creation | `advisory` | absent |
| cancelled, no step run, at least the stall bound after its creation | `binding` | **refuse** |
| anything else: failed, timed out, cancelled sooner or after a step, still open, or no such job | either | **refuse** |

- **A build failure holds the release on every platform.** A leg that got a runner and failed is a defect in the tree or a fault one re-run clears, and delta 2 has already cleared the common cause. Only a missing runner is let through.
- **The written roster** is the tree's, with each absent target's line replaced by `# absent: <triple> <X.Y.Z>`. The version is the newest earlier published Release carrying that target's archive, under the name the release-assets declaration gives it, or `none`.
- **A published set is never changed.** Where the tag's own Release already carries archives, a computed set that differs from them is refused. So a later re-run that finally gets a runner cannot replace a published tarball with different bytes.
- A refusal is exit 1 naming each target and its job's state. Input that cannot be read or parsed is exit 3, and usage is exit 2.

### (5) The publish run

`pack` no longer needs every build leg to have succeeded; it asks the arm. {design-bearing}

- **`scripts/ci-shipped-roster.sh <run-id> <attempt> <tag> <out>`** fetches the two listings with `gh api`, calls the arm with a 14-minute stall bound, and prints the front-door seats, each distinct runner the shipped targets map to. A leg still open in the listing is read again for up to a minute, since the API can trail the job. It only reads, so it runs from any clone against any past run.
- **`pack` runs on `always()`** after `build`, with `actions: read` added to its permissions. It runs the script after building its gate binary. The rest of the job runs with `GATE_SDK_NATIVE_TARGETS_FILE` naming the written roster: the layout loop, the packer and `check-release-assets --dist`. It also outputs the seats. A run a person cancels is refused by the arm, since its legs stopped sooner than the bound.
- **`npm`, `release` and `front-door` each state their condition**: `always()` and the success of every job they need. Without it the host skips them all behind one cancelled ancestor. `release` needs `pack` alone.
- **`build` gains `timeout-minutes: 30`**, so a hung leg ends. It then reads as a failed one.
- **The wait this leaves** is the host's 15 minutes, once. **Honest limit:** the host does not document that figure. If it shortens, the arm refuses and the release is held as today, and `--stalled-after` is the one value to change. If it lengthens, the release waits longer.
- **A run that ends with no Release is re-run, never left.** RELEASING.md's publish watch says so: `gh run rerun <run-id> --failed` publishes the same tag. If a tag still gets no Release, its declarations were never delivered, so they go back on the declaration surface and the next note carries them.
- **Refused: a second publishing path.** Cross-building macOS or Windows on Linux ships a binary no leg tested. Attaching a late archive gives the Release a binary its npm package and its tarball do not carry, since the package cannot change once published.

### (6) What each check expects of a release with a platform absent

Every check ranges over the shipped roster, so a set that shipped is complete by its own list. {mechanical}

- **The checksums and the archives:** the packer verifies, archives and writes a sidecar for each shipped target, and nothing for an absent one.
- **`check-release-assets --dist`** expects exactly the shipped targets' archives. A shipped target with no archive, or an archive for an absent one, is red.
- **The attestations** cover what `dist` holds, as now, and `release` verifies each before it creates the Release.
- **The Release body** lists the assets in `dist`, so the absent archive has no line.
- **The payload** carries the shipped roster as its `artifact/targets.list`, so the installer reads the same answer.

### (7) The installer on an absent platform

Selection gains a sixth outcome in both bootstraps: a host none of whose candidates is rostered, its preferred triple on an `# absent:` line. {design-bearing} {user-facing: operator direction, 2026-12-17}

- **It refuses before any write**, at the retired refusal's status: `this host, detected as <shape>, maps to <triple>, which this release shipped without; <X.Y.Z> is the last release that carries it`.
- **The help** names the way on: set `CHECKWRIGHT_VERSION` to that version for the one-line install, or run `npx checkwright@<X.Y.Z>`. It says an installed tree is unchanged and keeps working, and that the next release is expected to carry the platform again. With `none`, it says no earlier release carries the platform and there is nothing to install yet.
- **It is told apart from the retired outcome** by that expectation. A retired platform gets no further release.
- **`update` is the same door.** It passes the bootstrap, so on that host it refuses with nothing written, and the installed release and its hooks go on working.
- **Honest limit:** the update notice compares versions and reads no roster, so it names the new release on that platform too, as it does on a retired one.

### (8) A shared tree that loses a platform

Under the `untracked` binary mode, one host's upgrade moves the lock for clones on every platform. `init` and `update` therefore print one line per target the lock's `digests` held and the new payload lacks. {design-bearing} {user-facing: operator direction, 2026-12-17}

- The line names the triple, says a clone on it cannot fetch its gate binary at this version, and gives the way out: leave the upgrade uncommitted until a release carries that platform. It prints under `--dry-run` too.
- **It warns and does not refuse.** The lock records every platform the release had and not which ones the team uses, so a refusal would stop every Linux team from upgrading over a platform it may not have.

### (9) The front-door seats

`front-door` runs on the seats `pack` outputs, so an absent platform has no seat. {mechanical}

- A seat on an `advisory` runner that the host cancelled with no step run is **unproven**, not red. It is filed with `--emit file-gap` and holds neither the drain commit's push nor the catalog refresh. A `binding` seat is re-run as today.
- A seat that ran and failed is judged by the red-leg rule as it stands.

### (10) What the close does when a platform was absent

The drain commit adds the platform to the note's *Known platform failures* slot: the triple, and the last release that carries it. {mechanical}

- The publish watch reads the absent targets from `pack`'s log, where the script prints them.
- The legend of docs/requirements.md's support table says that a release can ship without a macOS or Windows binary, that its note says so, and that the previous release stays installable.
- Nobody re-runs the publish run to add the platform. The next release carries it.

### (11) The proof before a release relies on it

Three checks exercise the path with a platform missing, and none needs a tag. {design-bearing}

- **Unit tests of the arm** over trimmed copies of real job listings: the attempt that lost its macOS runner, the one a person cancelled after four minutes, and the one whose seven legs all ran. They hold each row of delta 4's table, the `none` version and the refusal to change a published set.
- **The installer smoke's artifact arm**, beside its retired case, on every leg that runs the smoke, Windows among them. From a job listing with one foreign target stalled, the arm writes a roster, the real packer packs it and `check-release-assets --dist` passes. From a listing with the host's own target stalled, the bootstrap refuses with delta 7's text, writes nothing in an empty consumer, and leaves an installed one byte-identical.
- **A read-only run of `scripts/ci-shipped-roster.sh`** by the build session, from this tree against two past attempts of one publish run: the one with a missing macOS runner must print macOS as absent, and the one where every leg ran must print all seven as shipped.

**What stays unproven until a tag:** the workflow's own wiring, which is the job conditions, the added permission and the roster passed between steps. `pack` runs that wiring at every tag, missing platform or not, so the next release tests all of it but the skip itself. A wiring fault before the Release exists publishes nothing, and the release is then held as it would be today.

## Producers and consumers

- **The `# absent:` line.** Producer: delta 4's arm, run by `pack` at every tag. Consumers: both bootstraps' absent lookup. Every other reader of a roster strips comments, as they already do for `# retired:`.
- **Its version field** is read by the refusal's message and its help. `none` selects the second help text.
- **The arm's inputs.** The job listing is read for each job's name, status, conclusion, creation and completion times and step count. The Releases listing is read for tag, draft flag and asset names. `--version` finds the tag's own Release and spells archive names.
- **The seats output.** Producer: `pack`. Consumer: `front-door`'s matrix. `roster` drops its second output with its reader.
- **The shipped roster file.** Consumers: `pack`'s layout loop, the packer and `check-release-assets --dist`, through the one knob. The installer smoke already steers that knob outside the tree.
- **The new arm's name** lands on the emit table, the arm documentation and the generated rosters, whose gates red until it is documented and regenerated.
- **Narrowed corpora.** The binding run's legs lose Windows: its red condition there becomes delta 2's compile check, and the test reds move to the `advisory` run, which delta 3 reads. The shipped set loses an absent target: `check-release-assets` then reds on an archive for it, where it would have redded on none.
- **Delta 3's obligation** ranges over the `advisory` run's legs. A leg that passed owes nothing, one that ran and failed owes an entry, and one with no runner owes nothing until a release passes without it, when the note names it.

## Existing sections updated

The roster comes from `grep -rln "advisory"` over the tree's Markdown, YAML, list, shell and Rust files read for the runner class, `grep -rn "retired"` over `installer/` and the smoke, `grep -n "five" installer/SPEC.md`, and a whole read of `publish.yml` and RELEASING.md §The procedure and §The front-door rehearsal.

- `native/runners.list` — the two Windows lines' class, and the header's words on which lines are advisory (delta 1).
- `.github/workflows/gates.yml` — the cross-check loop (delta 2).
- `CLAUDE.md` and `.claude/agents/hotfix-session.md` — the push-watch line's reading of the `advisory` run, from "read at release" to read at each close (delta 3).
- `.github/workflows/advisory.yml` — its header's "read at release", which delta 3 makes a read at each close.
- `.github/workflows/platform-legs.yml` — step comments that call a step *binding* where they mean the step fails its leg, read against the class change (delta 1).
- `.github/workflows/publish.yml` — `roster`'s second output, `build`'s timeout, `pack`, and the conditions of `npm`, `release` and `front-door` (deltas 5, 9).
- `scripts/ci-shipped-roster.sh` — new (delta 5).
- `native/src/emit/shipped_roster.rs` — new, with its emit-table row and its unit tests' listings (deltas 4, 11).
- `gate-sdk/SPEC.md` — §Layout and configuration, what an `advisory` class means for a tag and for publishing (deltas 1, 4); §Consumer payload, that a target no build leg produced fails the release, and the new arm (deltas 4, 5); §check-release-assets, the roster it ranges over (delta 6); §check-crate-arms, the cross-check (delta 2); the native-Windows oracle paragraph that calls the PowerShell legs binding (delta 1).
- `installer/SPEC.md` — §Selection, its table, its count and its oracle roster, and the bootstrap-parity table's selection row (delta 7); §The binary mode (delta 8); §update and §The update notice, where the retired host is described (delta 7); §The consumer smoke, the CI legs' posture and the artifact arm's cases (deltas 1, 11).
- `installer/bin/checkwright.sh` — the absent lookup and its refusal (delta 7).
- `installer/bin/checkwright.ps1` — the same, its twin (delta 7).
- `native/src/installer/init.rs` — the lost-target lines (delta 8).
- `native/src/emit/installer_smoke/artifact.rs` — the absent case (delta 11).
- `native/src/emit/installer_smoke/untracked.rs` — the lost-target assertion (deltas 8, 11).
- `RELEASING.md` — §The procedure: step 1's note skeleton (delta 3), step 4's wait, its stall rule and its drain paragraph (deltas 1, 9, 10), step 5's build-leg rule and the run with no Release (delta 5) and step 8's condition (delta 9); §The front-door rehearsal, the seats and the reds that are no finding (delta 9).
- `.claude/commands/close.md` — the push-budget binding gains the `advisory` read (delta 3).
- `docs/requirements.md` — the support table's legend (delta 10).
- `.workflow/release-declarations.md` — the behavior bullets for the new outcome and the lost-target lines (deltas 7, 8).
- `docs/installer/SPEC.md` and `docs/gate-sdk/SPEC.md` — generated mirrors, with the other projections the freshness gates name (all deltas).

## Retired spellings

- `with every joined triple's legs green` — the tag's condition on the `advisory` run (delta 1)
- `An advisory stall is waited out` — the rule that a missing runner holds the tag (delta 1)
- `which of the five outcomes` — selection has six (delta 7)

## Definition of Done

- [ ] **Causal completeness** — every point of SPEC §The causal-completeness check holds for each new state, event, interface and obligation.
- [ ] **Instruction surfaces: instruction only** — replacement text for a template, agent definition or shim carries no grounds; a delta places them (the Content-tiering / SSOT rule).
- [ ] **Merged with no information lost** — each addition re-phrases the canonical-spec text it refines rather than appending to it; the merged spec reads as one document a reader who never saw the amendment can use alone.
- [ ] **Amendment deleted** — this file removed on merge; none remain for the component (`ls SPEC-*.md`).
- [ ] **Removals propagated** — every name this change retired is declared in `## Retired spellings` above, and `check-amendment-retired-spelling` runs each declaration against the whole tracked tree, not against the specs alone.
- [ ] **Gaps filed** — cross-component gaps discovered during the work filed as debt tasks (a build-time causal gap is resolved that session, not deferred).
