# SPEC amendment: init-unwritten-config

Pairs `init-lockless-config-claim`. `init` claims an every-run surface against the hash its manifest records, and a path with no recorded row is written unclaimed. On a tree vendored by hand, with no `checkwright.lock`, every config seam and the registry have no row, so a first `init` replaces an edited kit config seam with its template and rewrites a hand-written `gates.list` from the derivation, dropping each gate registered by hand. `--dry-run` names neither. This amendment makes a file `init` never wrote the adopter's: kept and reported, `--force` taking `init`'s, and gives §Vendoring without the installer the move onto the installer.

**What the tree does today**, each bullet with the probe that settled it:

- The claim takes any path the manifest records no row for: `claim_known` returns at its first `let … else` (`grep -n 'fn claim_known' -A12 native/src/installer/init.rs`). The registry, each kit config seam and the seeded `msg-patterns.list` reach it through `claim`, `write_in` and `copy_in` (`grep -n 'claim(&root, &gates_list\|config_seam_plan\|Seeded::Plan' native/src/installer/init.rs`).
- The gate-sdk seam is claimed by the placement op, which takes a row-less seam and rewrites it through `seam_text_with`, keeping every line not naming an owned knob (`grep -n 'fn claim(' -A13 native/src/install.rs`; installer/SPEC.md §Placement).
- The kept-file report is `report_kept`, one block per file with `add:`, `drop:` and `retire:` lines (`grep -n 'pub fn report_kept' -A22 native/src/installer/payload_recipe.rs`), and the changed-file list prints under `would leave N changed file(s) alone` and `N file(s) have changed since init wrote them` (`grep -n 'r.changed' native/src/installer/init.rs`).
- Three readers find the registry only through the manifest's row and print `none recorded` without one (`grep -n 'own_file(&format!("{}/gates.list"' native/src/installer/*.rs`: `doctor.rs` twice, `prove.rs` once).
- `init`'s `doctor` precondition already unions the on-disk registry's members into its gate set (installer/SPEC.md §doctor, the `init` bullet), so a hand-registered gate's toolchain is owed today; its stated ground, that `init` protects an edited registry, holds only for a registry `init` wrote.
- A hand-copied kit directory keeps its `SPEC.md` and `smoke/` across an install, since `init` never deletes (installer/SPEC.md §What init seeds), and the source-tree precondition does not refuse it without the crate mark (§init, *The limit of the marks*).

## What changes

### (1) A file init never wrote is yours {design-bearing} {user-facing: the entry's deliverable — a first install keeps a registry or config file it did not write and reports it, `--force` taking init's file}

**Not yet applied** — installer/SPEC.md §init gains a paragraph after **Re-running is idempotent and non-destructive**:

> **A file `init` never wrote is yours too.** An every-run surface outside the kit directories (§What init seeds) that the manifest records no row for, and that is on disk with bytes other than the ones this run would write, is kept and reported, never written, and gets no row, since a row records what `init` wrote. Bytes equal to this run's are taken and recorded, and an absent file is written. `--force` takes `init`'s file, as it does for an edited one. So a tree vendored without the installer, or holding a config file written ahead of the kit that reads it, keeps the adopter's registry and config on its first install, and every later run reads the path the same way until the file is deleted, matches, or is forced.
>
> - **Why per path, not per install.** A manifest can exist and still lack a row for a seam, when a re-run selects a kit whose config file the adopter wrote first. The ownership question is one per file, so the rule is too.
> - **Why the kit directories are not covered.** A kit file is the package's and never an edit seam: configuration lives outside the kit directories (§Vendoring without the installer, step 3). A hand-copied kit differing from the payload is another release's copy, which a first install replaces, as an upgrade does.
> - **The gate-sdk seam is merged instead.** The placement cannot finish without the knobs it owns, so a row-less seam is rewritten preserving every line except those naming an owned knob, as every run already rewrites it (§Placement), and reported as merged (delta 3).

§What init seeds' every-run bullet, "**claimed before they are written**, on the non-destructive path of any vendored file", becomes "claimed before they are written: one `init` wrote is compared against its recorded hash, and one it never wrote is yours unless its bytes are this run's (§init)". The grounds sentence after it is unchanged.

`native/src/installer/init.rs`: the claim takes a path with no row only when the file is absent or its bytes are this run's, and otherwise keeps it, unrecorded, on a list of its own beside the changed list. `copy_in` compares against the source's bytes and `write_in` against the composed text, and the registry branch against `planned_registry`. Crate tests hold the four cases: no row and absent writes and records, no row and equal bytes records, no row and other bytes keeps with no row, and that case under `--force` writes and records; the row-carrying cases stand.

### (2) What a kept file the run never wrote reports {design-bearing} {user-facing: the entry's deliverable — `--dry-run` and the run each name every file init did not write and kept, with what the kept registry or seam lacks, the `unlisted:` and `add:` lines calibrating that report (lead decision, 2026-12-01)}

**Not yet applied** — installer/SPEC.md §Payload recipes' **A kept file is reported, never merged into** paragraph opens "When you have edited a seam file or the registry, or wrote one `init` never wrote, `init` keeps it (§init)". The list gains a line class after the retired one:

> - each **unlisted** member, which a kept registry `init` never wrote carries and this run's registry does not, so `--force` alone would drop it. It names the member's `# install:` disposition as a retired line does.

For a kept registry `init` never wrote, the first line class reads each member this run's registry carries and the kept one lacks, the whole derivation's, since nothing was recorded to narrow it to a selection's additions. The retired class has no last-written registry to read and prints none. The remedy sentence gains: "keep an unlisted gate with `--with-gate <gate>` before `--force`, adding its kit with `--with-kit` where the selection does not carry it (named only when an unlisted line prints)".

§init's **Re-running is idempotent and non-destructive** paragraph gains a closing sentence:

> Both reports list the file under a heading of its own: a file changed since `init` wrote it, and a file `init` never wrote, each with `--force` as the remedy. `--dry-run` prints both headings from the same walk, so the plan names every file the run would keep.

`native/src/installer/init.rs` prints the second heading beside the changed-file one in both modes, and `payload_recipe::report_kept` takes the unlisted class. Wording is build's.

### (3) The gate-sdk seam merged on a first install {design-bearing} {user-facing: the entry's deliverable, which merges under the rule the spec settles — a row-less `gate-sdk-config.knobs` is named as merged, with the owned knobs init set in it (lead decision, 2026-12-01)}

**Not yet applied** — installer/SPEC.md §Placement's **The install location has one owner** paragraph gains, after "so an adopter's own knobs in that file survive every re-run":

> A seam on disk that the manifest records no row for, on a first install over a tree vendored by hand, is rewritten the same way, and `init` reports it as merged: the file, then each owned knob whose line it set or replaced. `init` reads the seam before the op runs and composes the same text the op writes, so the report needs no third verb.

The `--lock` key bullet, "absent on a first install, where nothing is claimed", becomes "absent on a first install, where nothing is claimed and a seam already on disk is merged". The **A third verb … is deliberately absent** sentence stands.

### (4) The registry the battery runs from, recorded or not {design-bearing} {user-facing: the entry's deliverable, the read side of reporting a kept file — doctor and prove name a kept registry init never wrote instead of `none recorded` (lead decision, 2026-12-01)}

**Not yet applied** — installer/SPEC.md §doctor's identity-block paragraph's last sentence, "A recorded registry missing from disk is named as such, and a manifest recording none says so, both with the same remedy: a re-run of `init`", becomes:

> A recorded registry missing from disk is named as such, with a re-run of `init` as the remedy. A manifest recording none names `<gates-dir>/gates.list` where it is on disk, marked as a file `init` did not write, and says so with that remedy where it is not.

The **Bare `doctor` inside an install** bullet reads the gate set "from the members of the registry the manifest records, or, where it records none, of `<gates-dir>/gates.list` on disk". §prove's `configured` block reads its registry the same way. §The manifest's **Resolving one of your own seam files is an exact-path question** paragraph gains, after "returns it or nothing": "Where the answer is nothing, `doctor` and `prove` read `<gates-dir>/gates.list` itself when it is on disk, an exact path and never a search, so the fallback owes no predicate over the kit set." In code, `installed_selection` and the registry line in `native/src/installer/doctor.rs` and `report` in `native/src/installer/prove.rs` fall back to the gates directory's `gates.list` when `own_file` returns empty.

### (5) The hand-vendored arm {design-bearing}

**Not yet applied** — installer/SPEC.md §The consumer smoke gains an arm, a paragraph beside **The source-tree arm**:

> **The hand-vendored arm** holds §init's rule for a file `init` never wrote on a fresh consumer at the `full` profile, with no `checkwright.lock`. It copies each kit the profile vendors from the source tree under test, its `SPEC.md` and `smoke/` included, as §Vendoring without the installer's first step does. It writes a `gates.list` holding the registry a fresh install at that profile writes, less its first member, plus one `on-surface` member a vendored kit ships, read off its declaration's `# install:` line and chosen among those whose requirement (`--needs`, gate-sdk/SPEC.md §The `# graph:` manifest) names no `registered` toolchain member, since `init`'s `doctor` precondition owes the toolchain of every member the on-disk registry lists (§doctor) and would refuse the run on a host lacking it. It appends a comment line to one kit config seam the plan writes and to `msg-patterns.list`, writes a `gate-sdk-config.knobs` carrying a comment line and a stale `GATE_SDK_NATIVE_BIN`, and commits. Each step is a named failure:
>
> 1. `init --dry-run` exits 0 with the tree object, porcelain and `HEAD` unchanged, and names the registry, the seam and `msg-patterns.list` under the heading for files `init` never wrote, and the gate-sdk seam as merged.
> 2. `init` exits 0. Each kept file is byte-identical to its committed bytes, and `files` records no row for it. The gate-sdk seam keeps its comment and names the placed binary. The registry report carries an `add:` line for the member left out and an `unlisted:` line for the hand-registered member, with `--with-gate` in its help. Each kit's `SPEC.md` and `smoke/` are still on disk.
> 3. `doctor` names `<gates-dir>/gates.list` as the registry, marked as a file `init` did not write.
> 4. A second `init` leaves the tree object unchanged.
> 5. `init --force --with-gate <the hand-registered member>` writes `init`'s bytes to each kept file, records a row for each, and the registry carries the member.
>
> It asserts no battery verdict: the hand-registered member's surface does not exist, and the kit `SPEC.md` files sit on the tree's prose surface.

The arm reads every gate name and seam path off the tree or the plan and spells none. A row in `native/src/emit/installer_smoke/roster.rs` places it in an existing part; its driver sits with the other arm modules there.

### (6) Moving onto the installer {design-bearing} {user-facing: a tree vendored by hand has a stated route onto the installer, naming what stays behind}

**Not yet applied** — installer/SPEC.md §Vendoring without the installer gains a subsection after its four steps and the skills paragraphs, before **What a gate discloses**:

> ### Moving onto the installer
>
> A tree vendored by hand moves onto the installer with one `init` from its root, through `docs/install.sh` (§The install boundary), or `npx checkwright init` with Node:
>
> 1. **Select every kit you vendored.** Pass the profile that carries them, or `--with-kit` for each the profile lacks. A kit directory the selection leaves out stays on disk outside `GATE_SDK_KIT_DIRS`, so each of its gates your registry lists is the runner's unresolved red (gate-sdk/SPEC.md §Layout and configuration).
> 2. **Run `--dry-run` first.** It names each file `init` never wrote that it will keep: your `gates.list`, each config seam you wrote and `msg-patterns.list`, and the gate-sdk seam it will merge.
> 3. **Run `init`, then adopt `init`'s files where you want them.** Each kept file stays yours, and the report says what it lacks. Keep a gate you registered by hand with `--with-gate`, then pass `--force` to take `init`'s registry and seams.
> 4. **Remove what the installer does not ship**, with `git rm -r`: each kit's `SPEC.md`, `SPEC-*.md` and `smoke/` (gate-sdk/SPEC.md §Consumer payload), and any file your copy carried that this release no longer ships. `init` never deletes, so they stay until you do. `checkwright diff` reads only what `init` recorded, so a file `init` did not write is one it never names.

`docs/install.md`'s **Vendoring by hand** link line names the move beside the manual path (delta 7 words it).

### (7) The install page's re-run sentence {mechanical} {user-facing: the install page states that init keeps config it did not write}

**Not yet applied** — `docs/install.md` §Choosing a profile: "Re-running is safe: it reports files you edited instead of overwriting them, unless you pass `--force`." becomes "Running it is safe on a tree that already has configuration: it keeps a registry or config file it did not write, and any it wrote that you edited, and reports each instead of overwriting it, unless you pass `--force`." The **Vendoring by hand** bullet under §Going further becomes "**Vendoring by hand**, moving a hand-vendored tree onto the installer, and what a compiled gate discloses", its link unchanged. `installer/README.md`'s re-run paragraph, "Re-running is idempotent and non-destructive. … reported rather than overwritten unless you pass `--force`.", gains a sentence after the `--force` clause: "A registry or config file `init` never wrote is kept and reported the same way."

## Producers and consumers

- **The unwritten-file keep.** Producer: the claim in `init`, on a row-less every-run surface whose bytes differ from the run's (delta 1). The enabling configuration is none: any tree holding such a file reaches it, the hand-vendored tree first. Consumers: the run, which writes nothing there and records no row; the report (delta 2); and the next run, which reads the same predicate.
- **The unwritten-file heading.** Producer: `init`, in both modes, from the keep list (delta 2). Consumer: the adopter reading the plan or the run, and the hand-vendored arm's first two steps (delta 5).
- **The unlisted line class.** Producer: `report_kept` for a kept registry `init` never wrote (delta 2). Consumers: the adopter, whose remedy is `--with-gate`, and step 2 of the arm (delta 5). A kept registry `init` wrote prints none: a member there that this run's registry lacks is a drop, a retirement, or one the adopter added, which the existing classes and `--with-gate` already serve.
- **The merged-seam report.** Producer: `init`, reading the row-less gate-sdk seam before the placement op and composing its text (delta 3). Consumer: the adopter, and the arm's first step (delta 5). No field joins the op's wire form.
- **The registry fallback.** Producer: the gates directory's `gates.list` on disk, read when the manifest records no row (delta 4). Consumers: bare `doctor`'s selection, which sets the owed toolchain, doctor's registry line, prove's `configured` block and its disarmed block, and the arm's third step.
- **Point 2, roster-holding readers.** The changed-file headings, the `report_kept` line classes, the registry readers and §Placement's verb table (deltas 1 to 4). Roster probe: `git grep -n -e 'own_file(&format!("{}/gates.list"' -e 'report_kept' -e 'r.changed' -- native/src` and `git grep -n -e 'none recorded' -e 'nothing is claimed' -e 'is yours, so init' -- installer native/src docs/install.md`.
- **Point 5, narrowing.** The rule narrows what `init` writes: a row-less file with other bytes, which a first install overwrote, is kept. Its red condition is an arm that installs over a row-less seam or registry and asserts `init`'s bytes there. No arm does: the one arm writing a registry ahead of `init` is the personal arm's tracked-path case, refused before any claim, and every other write follows an `init` that recorded the path (`git grep -n 'gates.list' -- native/src/emit/installer_smoke`). A tree that relied on the overwrite to repair a stale hand registry now keeps it and is told, with `--force` as the route.
- **Point 6, every member.** The obligation ranges over every every-run surface outside the kit directories: the registry, each kit config seam the plan writes, and `msg-patterns.list`, each a claim site in `init` (delta 1); the gate-sdk seam takes the merge instead (delta 3). Outside the range, each with its reason: kit files (the package's, delta 1's grounds), the gate binary (§The gate binary's own exception), the coupling-graph projection (regenerated every run, §init), and the create-once seeds, written only when absent and so never over an adopter's file.

## Existing sections updated

Roster probe: `git grep -n -i -e 'none recorded' -e 'nothing is claimed' -e 'files you edited' -e 'vendored by hand' -e 'hand-vendored' -e 'is yours, so init' -- ':!docs/posts' ':!TASK-QUEUE.md'` over the tracked tree, less the generated mirrors.

- installer/SPEC.md §init — the new paragraph and the re-run paragraph's closing sentence (deltas 1 and 2).
- installer/SPEC.md §What init seeds — the every-run bullet (delta 1).
- installer/SPEC.md §Payload recipes — the kept-file paragraph, the unlisted class and its remedy (delta 2).
- installer/SPEC.md §Placement — the seam paragraph and the `--lock` bullet (delta 3).
- installer/SPEC.md §doctor — the identity-block sentence and the bare-`doctor` bullet (delta 4).
- installer/SPEC.md §prove — the `configured` block's registry (delta 4).
- installer/SPEC.md §The manifest — the exact-path paragraph (delta 4).
- installer/SPEC.md §The consumer smoke — the hand-vendored arm (delta 5).
- installer/SPEC.md §Vendoring without the installer — the new subsection (delta 6).
- native/src/installer/init.rs — the claim, the keep list, its heading and the seam report (deltas 1, 2 and 3).
- native/src/installer/payload_recipe.rs — the unlisted class (delta 2).
- native/src/installer/doctor.rs and native/src/installer/prove.rs — the registry fallback (delta 4).
- native/src/emit/installer_smoke/ — the arm's row and driver (delta 5).
- docs/install.md — the re-run sentence and the link line (deltas 6 and 7).
- installer/README.md — the re-run paragraph (delta 7).
- docs/llms-full.txt — the generated agent index, which carries docs/install.md in full (delta 7).
- docs/installer/SPEC.md and docs/installer/README.md — the generated mirrors (all deltas).
- gate-sdk/SPEC.md — unchanged: its hand-vendored mentions are about the binary and the stamp, which this change does not move. <!-- update-target-exempt: mentions of a hand-vendored tree this change leaves true -->
- drift-kit/README.md — unchanged: its hand-vendored copy runs a smoke arm, not `init`. <!-- update-target-exempt: a hand-vendored copy running a kit smoke, not init -->

## Retired spellings

- None — the change adds a keep rule, a line class and an arm, and retires no name.

## Definition of Done

- [ ] **Causal completeness** — every point of canon-kit/SPEC.md §The causal-completeness check holds for each new state, event, interface and obligation.
- [ ] **Instruction surfaces: instruction only** — the report's help lines carry the remedy, never the grounds.
- [ ] **Merged with no information lost** — each addition re-phrases the canonical-spec text it refines rather than appending to it.
- [ ] **Amendment deleted** — this file removed on merge (`ls installer/SPEC-*.md`).
- [ ] **Removals propagated** — `## Retired spellings` holds.
- [ ] **Deployed and run** — the hand-vendored arm green on its legs, the hosted macOS and Windows ones included at the mid-iteration push, and a packed `init --dry-run` over a scratch tree vendored by hand, with an edited kit config seam and a hand-written registry, names both under the never-written heading and leaves the tree unchanged.
- [ ] **Entry moved** — `init-lockless-config-claim` moves to Done before the drain stage.
- [ ] **Gaps filed** — cross-component gaps discovered during the work filed as debt tasks (a build-time causal gap is resolved that session, not deferred).
