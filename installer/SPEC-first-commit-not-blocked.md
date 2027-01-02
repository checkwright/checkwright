# SPEC amendment: first-commit-not-blocked

A new install's first refusal is about the kit's own coupling-graph page, and the seeded pattern list would red ordinary text once a check reads it. After this change no page is seeded unless a check reads it, the list holds two live patterns, and `init` names the checks that read the user's own work.

**The seam.** All of it is kit mechanism: one gate's declared disposition, one template's defaults and `init`'s behaviour. A project chooses by its registry and its own pattern list, and no knob is added.

## What changes

### (1) `check-graph` is `on-surface`, and the page follows the registry

**Not yet applied.** `check-graph.gate` declares `# install: on-surface`, so no profile registers it, and `init` writes the page only where a registered gate reads it. {design-bearing} {user-facing: the lead's ruling that `check-graph` leaves the default set everywhere and is selected by whoever wants it}

**The test.** `init` takes the registry the run leaves on disk: the kept one where the user edited it, else the one it writes. The page is read where a member's declaration carries `# projection: knob:GATE_SDK_GRAPH_ARTIFACT`. `registry::projection` already reads that line, and the walk is `requires_seed`'s, so no gate name is spelled. Where no member reads it, the run generates, writes, plans and records no page.

**An edited registry that still lists `check-graph`** keeps its page regenerated, and the existing `retire:` report names the gate.

**The upgrade routine.** `phase_a::regenerate` writes the page unconditionally today, so `impact` and the upgrade smoke would give a tree a page it does not have. It returns without writing where no file is at the page's path, after the check that the path stays inside the clone.

### (2) A re-run says what left

**Not yet applied.** Over an unedited registry a re-run takes the new default, as it does now, and prints what that removed. {design-bearing} {user-facing: the lead's ruling that a re-run takes the new default and says so, one line for each check that left and that the page can be deleted}

- **One line for each check that left:** `init: <gate> left <registry> — this release does not register it by default; --with-gate <gate> keeps it.` A gate left when the registry on disk lists it, the one written does not, no `--without-gate` of this run or the recorded selection names it, and no kit this run leaves out ships it. `payload_recipe::retired` gives the set, given the text on disk as both the kept and the last-written registry. A gate of a kit the run no longer selects is already named by the kit-directory report, and one the release no longer ships gets the line without its `--with-gate` half.
- **One line for the page,** where no member reads it, the manifest holds its row and the file is there: `init: <page> — no registered check reads it and init no longer regenerates it; it can be deleted.` The run that prints it also drops the row, by leaving the path out of what the carry-forward walks, so `diff` does not report the deletion as a loss and no later run prints the line.
- Both print under `--dry-run`, whose planned manifest already lacks the row.

*Honest limit: a page the user does not delete stays after `uninstall`. A gate that reads it, registered later, finds a file with no row and other bytes, which `init` keeps as the user's (§init), so that file is deleted or forced first.*

### (3) The pattern list is written once, with two live patterns

**Not yet applied.** `msg-patterns.list` becomes a create-once surface, and the template comments out three of its five patterns. {design-bearing} {user-facing: the lead's ruling that a pattern file already there is never weakened by a re-run or an upgrade}

- gate-sdk's seed plan names the list only where the tree lacks it. A re-run, an upgrade and `--force` leave a list already there alone, edited or not, and name it in no report. Its row is carried. A list the user deleted is seeded again.
- It is seeded on every install, whether or not a registered gate reads it, so a check registered later has a list. It is not declinable, since its plan copies a payload file.
- The template keeps `claude\.com/claude-code` and `claude\.ai/` live. The home path, the session-id trailer and the account pattern stay in it under the reasons they have today, each behind a `#` with no space after it. One line says to delete that `#` to switch a pattern on.

*Grounds: the other three hit documentation, fixtures and prose in public repositories, so a user who registers a check that reads the list is refused over text that is not wrong. Rewriting an unedited list on upgrade would drop live patterns from an install that relies on them.*

*Honest limit, for the release note: a pattern a later release adds or repairs does not reach an existing list. An existing install that registers `check-tree-terms` still has its live home-path pattern.*

### (4) `init` names the checks for the user's own work

**Not yet applied.** After the `then:` line `init` prints one unindented line for the checks among `check-commit-msg`, `check-tree-terms` and `check-shellcheck` the registry lacks. {mechanical} {user-facing: the lead's ruling that the line names three checks, with ShellCheck's need stated, and leaves the executable-bit check out}

`to check your own work: run init again with <flags> — commit messages and tracked files are held to scripts/msg-patterns.list, and the scripts directly under scripts/ to ShellCheck, which must be installed first.`

- `<flags>` is the recorded selection's command-line rendering with a `--with-gate` for each missing check, so §Selecting kits and gates' drop refusal passes it as printed.
- A check registered, declined by `--without-gate` or absent from the vendored kits is left out, and its clause with it. With none left, no line prints.
- It prints wherever the follow-up block does, a personal install and a failed commit included. It is no command of the block.
- The paths are the gates directory and the list as the knobs resolve them. The three names live in `init.rs`, since `check-install-disposition` bars a gate name only from the recipe module.

### (5) The tests

**Not yet applied.** Each case of the first list fails on the binary of today. {mechanical}

1. A fresh `starter` install registers no `check-graph` and has no page. With the hooks placed, deleting one line of `gates.list` commits.
2. `--with-gate check-graph` seeds the page and records it.
3. A re-run over an unedited registry that lists `check-graph`, its page and a list with five live patterns prints both lines of delta 2, keeps the list byte for byte and reports it nowhere. `--force` keeps it too, as both do a list since edited.
4. The printed line, followed as printed, registers the three checks. Then a planted session link in a commit message, the same link in a tracked file, and a ShellCheck fault in `scripts/deploy.sh` are each red.
5. On that install, a README with an example home path and a script meant to be sourced commit clean. So does the untouched tree's first battery.
6. `phase_a::regenerate` over a tree with no page writes none.
7. The re-run of case 3 leaves no `files` row for the page, and with the page then deleted `diff` does not name it.

These existing tests change with the behaviour:

- `commit_msg.rs`'s unit test reads the template's live lines and expects the home path, the session id and the account to hit. It reads each line that opens `#` with no space after it as a pattern too, so each shape stays tested.
- `tests/installer_commit.rs` and `tests/installer_upgrade.rs` use the page over fixture payloads. Those payloads gain a gate whose declaration names the page's knob.
- The smoke arms, as §The consumer smoke's new text below says.

## Producers and consumers

- **The `# projection:` line** is produced by the gate's declaration. `check-projection-roster` and the hook read it today. `init` becomes the third reader, and a gate with no such line reads no page.
- **The page** has as readers `check-graph`, `diff` and `uninstall` by its row, `phase_a::regenerate`, and a person. With none written, the first is not registered and the others find no row or no file. Over an earlier install the run that drops the row leaves the page to a person, and to `phase_a::regenerate`, which writes only where the file is.
- **The list** has as readers `check-commit-msg` and `check-tree-terms`, which refuse a required list that is absent. Seeding it on every install keeps that satisfied. `diff` and `uninstall` read its row as before.
- **The two new lines** are for a person. No program parses them but the smoke arms.
- **The disposition** is read by `init`'s derivation, `check-install-disposition` and the accounting of `--run-consumer-smoke`. gate-sdk's own smoke registers `check-graph` by hand, so its roster still holds it, and this repo's registry does.
- **Narrowed corpus:** none. Fewer registered gates read a starter tree, and no gate asserts how many are registered.

## Existing sections updated

The roster is from `git grep -n "check-graph\|CHECK-GRAPH\|msg-patterns\|coupling graph" -- '*.md'`, less the release posts, and from the same pattern over `native/` and `gate-sdk/`. Applied to a copy, the text below and the other amendment of this set together leave each SPEC no longer than it is.

- `installer/SPEC.md` §init, the paragraph on what `init` writes (delta 4). After the sentence on the `then:` line, add: "One more unindented line gives the flags that add whichever of `check-commit-msg`, `check-tree-terms` and `check-shellcheck` the registry lacks and the selection does not decline, with the recorded selection's own, and names ShellCheck as owed." Delete "The commands are not spelled on this page: what `init` prints is `init`'s to say."
- `installer/SPEC.md` §init, **A file `init` never wrote is yours too** (delta 3). Delete the sentence "So a tree vendored without the installer keeps the adopter's registry and config on its first install, as a tree holding a config file written ahead of the kit that reads it does." It repeats the rule before it.
- `installer/SPEC.md` §init, **The coupling graph meets the rule until it holds a row** (deltas 1 and 2). The heading sentence becomes: "**The coupling graph is written only where a registered gate reads it**, a member of the registry the run leaves on disk whose `# projection:` line names `GATE_SDK_GRAPH_ARTIFACT`. It meets the rule until it holds a row." The sentence "An install an earlier release made holds that row, so its next `update` regenerates the page." becomes: "Where no gate reads a recorded page still on disk, the run says it can be deleted and drops its row."
- `installer/SPEC.md` §init, **The projection lands where your knob puts it** (delta 1). Delete "A re-run so writes, records and stages the file your `check-graph` reads." and "A file of yours already at either path is kept instead (above)."
- `installer/SPEC.md` §The manifest, **A path leaves the roster** (delta 2). "and at no other moment" becomes "and at one other: `init` drops the row of a graph page it says may be deleted (§init), which exposes nothing, since a page with no row is kept." The `files` row of the key table, "until the file leaves the tree", becomes "until the path leaves the roster".
- `installer/SPEC.md` §What init seeds, **Create-once surfaces** (delta 3). The list gains `msg-patterns.list`.
- `installer/SPEC.md` §What init seeds, **Every-run surfaces** (delta 3). "each kit's config seam and gate-sdk's `msg-patterns.list`, are" becomes "each kit's config seam, are".
- `installer/SPEC.md` §What init seeds, **Each create-once seed a gate reads** (delta 3). Add: "`msg-patterns.list` is keyed on no reader: every install seeds it, so a gate registered later finds one."
- `installer/SPEC.md` §What init seeds, **A disposition change reaches trees already installed** (delta 2). "A gate moving the other way leaves an unedited `gates.list` at that run." becomes "A gate moving the other way leaves an unedited `gates.list` at that run, which names it and the flag that keeps it."
- `installer/SPEC.md` §Selecting kits and gates, **A declined seed** (delta 3). "so the every-run `msg-patterns.list` is no member" becomes "so `msg-patterns.list`, a copy, is no member". Delete ", and it is never listed a second time".
- `installer/SPEC.md` §What runs behind the invoke, **The generation step** (delta 1). The sentence from "`check-graph` is `install: zero-config`" to "cannot be dropped." becomes: "It runs only where a registered gate reads the page (§init)." Delete "The front-end's only other duties, changing to the root and locating the binary, are ones `init` already holds."
- `installer/SPEC.md` §impact, **Phase A** (delta 1). "and the regen runs with it" becomes "and the regen runs with it where the clone holds a graph page".
- `installer/SPEC.md` §The consumer smoke, **The hand-vendored arm** (deltas 1 and 3). Both installs select the gate whose `# projection:` line names the page, read off the payload. Step 1 names the registry, the seam and the page. Step 2 asserts the pattern list is byte-identical and named nowhere. Step 5 writes the reference's bytes to the seam alone and leaves the list.
- `installer/SPEC.md` §The consumer smoke, **The upgrade arm** (deltas 1 and 2). It installs `starter` with that gate selected, so its fourth behaviour still has a page. Its second package leaves the gate `on-surface`. A second consumer installs from a copy of the first package whose descriptor declares the gate `zero-config`, so its registry was recorded with it, and its run of the second package holds delta 2's two lines and the dropped row.
- `installer/SPEC.md` §The consumer smoke, **The seam arm** (delta 3). It covers "the surface `init` rewrites on every run, a kit's config seam", and its two subjects become two kits' seams, so the protection branch keeps its two paths.
- `installer/SPEC.md` §Moving onto the installer, step 2 (delta 3). "each config seam you wrote and `msg-patterns.list`, and the gate-sdk seam" becomes "each config seam you wrote, and the gate-sdk seam".
- `gate-sdk/SPEC.md` §check-commit-msg, **The shipped defaults** (delta 3). Its opening becomes: "**The shipped defaults** in `templates/msg-patterns.list` are generic mechanism, a public host or a shape and no private term, so they ship tracked, not local. The promo URL and the session-share host are live. The rest ship commented out for a consumer to switch on, since public trees hold them in documentation and prose:"
- `gate-sdk/checks/check-graph.gate`, `gate-sdk/templates/msg-patterns.list` (deltas 1 and 3).
- `docs/authoring-gates.md` step 6 (delta 1). It becomes the last words of step 7: "If you registered `check-graph`, run the command it prints first."
- `docs/maintenance.md`, the line on a stale `scripts/CHECK-GRAPH.html` (delta 1). Deleted: `check-graph` prints the command.
- `docs/enforcement.md`, `docs/llms-full.txt` and the kit mirrors regenerate; each freshness gate prints its command. <!-- update-target-exempt: generated projections of the files above -->

## Retired spellings

- None — no name is retired. `check-graph`, the page's path and every pattern keep their spellings.

## Definition of Done

- [ ] **Causal completeness** — every point of SPEC §The causal-completeness check holds for each new state, event, interface and obligation.
- [ ] **Instruction surfaces: instruction only** — replacement text for a template, agent definition or shim carries no grounds; a delta places them (the Content-tiering / SSOT rule).
- [ ] **Merged with no information lost** — each addition re-phrases the canonical-spec text it refines rather than appending to it; the merged spec reads as one document a reader who never saw the amendment can use alone.
- [ ] **Amendment deleted** — this file removed on merge; none remain for the component (`ls <component>/SPEC-*.md`).
- [ ] **Removals propagated** — every name this change retired is declared in `## Retired spellings` above, and `check-amendment-retired-spelling` runs each declaration against the whole tracked tree, not against the specs alone.
- [ ] **Gaps filed** — cross-component gaps discovered during the work filed as debt tasks (a build-time causal gap is resolved that session, not deferred).
