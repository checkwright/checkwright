# SPEC amendment: update-measures-new-gate

Pairs `update-measures-new-gate`. A consumer that edited its `gates.list` keeps it across `update` (§Payload recipes), and when that registry registers `check-gate-substrate-parity`, a release adding a gate makes `update` exit 1 at its own commit. Assertion I finds the new member neither registered nor declared, and the adopter has to run the gate by hand and write the `# unregistered:` line before the commit can land. This amendment has `init`, which `update` is, run each member the run adds against the tree before its commit. It writes the declaration carrying the measured result where the kept registry registers that declaration's reader, and prints the result otherwise. The cause is removed, and the register-or-keep choice stays the adopter's.

**Direction (queue entry, a cause removal):** `update` runs each gate the release adds against the consumer's tree before its commit and prints or writes the register line, or the `# unregistered:` line carrying the measured exit and result. Spec settles which it writes and when it asks. Settled here: it writes the `# unregistered:` line where the kept registry registers that line's reader and prints it otherwise. It never writes the register line, and it never asks.

**What the tree does today**, each bullet with the probe that settled it:

- `update` is `init` plus the lock precondition, so a behavior of `update` lives in `init`. Probe: `grep -n "super::init::run" native/src/installer/update.rs`.
- A kept registry `init` wrote gets a report of `--with-gate` adds, drops, retired and unlisted members, and nothing about a member the release adds. One `init` never wrote gets an `add:` line for each member this run's own registry carries and it lacks, so an `on-surface` member the release adds, which no default registry carries, is named by neither. Probe: `grep -n "payload_recipe::report_kept" native/src/installer/init.rs`, read against the `report_kept` arguments in `native/src/installer/payload_recipe.rs`.
- The installer writes no `# unregistered:` line, and the crate's only reader of the form is `check-gate-substrate-parity`. Probe: `git grep -n "unregistered_declarations" -- native/src` names `registry.rs` and two calls in `gates/gate_substrate_parity.rs`. `git grep -n "unregistered" -- native/src/installer` finds nothing.
- A `--only` naming one member the registry does not hold runs it through the check dirs and reports its kind and exit. Probe: `checkwright-gates --run --json --only check-md-line-width` on this tree prints one member, `"kind":"notApplicable"`, `"exit":0`, journaled at this stage. The rule is gate-sdk/SPEC.md §run-gates, *A sole name the registry does not hold*.
- `check-gate-substrate-parity` is `on-surface`, so only a consumer that registered it by hand or by `--with-gate` meets the abort. Probe: `grep -n "^# install:" gate-sdk/checks/check-gate-substrate-parity.gate`.
- Every kit gate is a `.gate` declaration, with no shell member under any kit's `checks/`. Probe: `ls */checks/*.sh` lists nothing.

## What changes

### (1) A kept registry's new members are measured, and declared where their reader is registered {design-bearing} {user-facing: the queue entry's direction, update running each gate the release adds before its commit and writing the `# unregistered:` line carrying the measured exit and result}

**Not yet applied.** In installer/SPEC.md §Payload recipes, the lead sentence "**A kept file is reported, never merged into.**" becomes "**A kept file is reported, and merged into at one line form alone.**" The list beneath it is unchanged. The closing sentence of the remedy paragraph, "Merging into a file `init` does not own is the overwrite the ownership contract forbids.", becomes "Merging into a file `init` does not own is the overwrite the ownership contract forbids, with one exception, which follows." A new paragraph follows that one:

> **A member this run adds is measured, and declared where the kept registry reads the declaration.** A new member is one whose declaration this run vendors under a selected kit's `checks/` onto a path absent before the run, and which the kept registry neither registers nor declares `# unregistered:`. So it is a member a release adds, or a member of a kit this run selects for the first time. After every other write and before anything is staged, `init` runs each new member against the tree, one at a time in payload order. It runs `--run --json --only <gate>` with the gate binary running `init`, at the repository root, with no terminal. That is the sole-name door (gate-sdk/SPEC.md §run-gates), so the member runs with the consumer's knobs exactly as a registered one would. The result is the member's `kind` and `exit`. A run that yields no member record gives `not measured: exit <n>`, and a spawn that fails gives `not measured: <cause>`.
>
> Where the kept registry registers a reader of the `# unregistered:` form (gate-sdk/SPEC.md §Layout and configuration), `init` appends one line per new member, `# unregistered: <gate> — measured at v<version>: <result>`, and the run stages it with the rest. Without that line the commit's own battery would refuse the run. The appended line adds no member and moves none. The `files` row keeps the hash `init` last wrote, so the registry stays yours and is kept on every later run. Where no reader is registered, nothing is written, since nothing in the battery fails without the line. Either way the run prints `<n> new gate(s) declared unregistered in <registry>, measured on this tree:` or `<n> new gate(s) <registry> does not register, measured on this tree:`, then one indented `<gate> — <result>` line per member. A `help:` line closes the list: register a member by naming it on its own line in place of its declaration, or keep it out with your own reason in place of the measured one. `init` never registers a new member and never asks, so an unattended `update` lands. `--dry-run` vendors nothing, so it names the new members under the same heading with `not measured: dry run` and writes nothing. The run's exit is unchanged. Under `--personal` the write lands in the untracked registry as every personal write does.
>
> - **Why a declaration, not a registration.** A registration changes what the battery runs, and a member measured red would refuse the very commit the run exists to land. The declaration moves no member. Whether a gate runs on this tree stays the adopter's selection, and the measured result is what that selection is made from.
> - **Why the write is keyed on its reader.** The line exists for the assertion that refuses the commit without it. A registry that registers no reader is held by nothing the line feeds, so a note says the same thing without editing a file you own. This is the rule every create-once seed follows (§What init seeds).
> - **Why no prompt.** `update` runs in pipelines with no terminal, and each choice it would ask about is one line you edit afterwards.

The reader roster is the one gate-sdk/SPEC.md §Layout and configuration names for the form. The crate holds it beside the form's parser in `native/src/registry.rs`, so no gate name enters the installer (`check-install-disposition` assertion C). `native/src/installer/init.rs` records the `checks/` declarations on disk before `vendor_kits` and measures after the writes. `native/src/installer/payload_recipe.rs` formats the list beside `kept_report`.

### (2) The comment form names the installer as a writer {mechanical}

**Not yet applied.** In gate-sdk/SPEC.md §Layout and configuration, the paragraph opening "**One comment form is read rather than ignored.**" has its second sentence re-phrased:

> `# unregistered: <name> — <reason>` declares a member the binary carries that this consumer deliberately does not register. The consumer writes it, or `init` writes it for a member a release adds, the reason then being the member's measured result on this tree (installer/SPEC.md §Payload recipes).

The rest of the paragraph is unchanged.

### (3) The upgrade ritual reads the measured declarations {mechanical}

**Not yet applied.** In lifecycle-kit/templates/upgrade.md step 3, the sentence "Register every gate its New and tightened gates section names into *<gates-list: …>*" becomes:

> Register every gate its New and tightened gates section names into *<gates-list: …>* (or keep one out, your own reason in place of the `measured at` reason `update` wrote for it)

The slot and the rest of the step are unchanged. In installer/SPEC.md §The upgrade contract, the clause "to register the note's newly declared gates and disposition each red" becomes "to register or keep out the note's newly declared gates and disposition each red".

### (4) The install pages say a kept registry gets new members declared {mechanical} {user-facing: the queue entry's direction, as delta 1}

**Not yet applied.** In installer/README.md, the sentence "A registry or config file `init` never wrote is kept and reported the same way." gains a sentence after it:

> A gate the release adds is run on your tree, and where your registry registers `check-gate-substrate-parity` it is declared `# unregistered:` with its result, so the update's commit lands. Register it or keep it out.

In docs/maintenance.md, step 1 of the two upgrade phases gains, after "then run the commands it prints.":

> Where you keep your own `gates.list`, each gate the release adds is listed with its result on your tree, so you can register the ones you want.

### (5) The cases {mechanical}

**Not yet applied.**

- A unit test in `native/src/installer/init.rs` covers the new-member set. It takes a declaration on disk before the run, a member already registered, a member already declared and a member the payload adds, and names the last alone.
- A new arm of the installer consumer smoke (installer/SPEC.md §The consumer smoke), in a module of `native/src/emit/installer_smoke/` beside `queue_seed`, carries the end-to-end case, because it needs the real payload: `native/tests/installer_commit.rs`'s scratch package holds one toy kit with no gate and no registry. The arm installs a consumer, edits its registry to register the parity reader and declare every in-scope member, deletes one member's declaration from its kit's `checks/` and commits. A second `update` from the same package re-adds that member as new. The arm asserts the run exits 0 with its commit landed, the registry carries the member's `measured at` line, and the report lists it. A second case without the reader asserts the report and an unchanged registry. The arm reads every name off the package, as the selection arm does, and names no gate literally. §The consumer smoke gains a paragraph for it in the shape of its neighbours, each assertion a named failure.

## The seam

The trigger, the measure, the line and the report are kit mechanism, installer-owned. The declaration grammar and its reader are gate-sdk's. Which members a consumer registers, and the reason it keeps one out, are the consumer's, and the measured reason is a fact about that consumer's tree written into that consumer's file. No gate name, adopter or tree enters the SPEC.

## Producers and consumers

- **The measurement.** Producer: `init` at a kept registry, for each new member. Its enabling configuration is any edited or never-written `gates.list` on a release that adds a gate, which is every customized consumer on every gate-adding release. Consumers: the declaration write, and the report.
- **The declaration line.** Producer: `init`, where the kept registry registers a reader of the form. Consumers: `check-gate-substrate-parity` assertion I, which reads both fields, the name to join the rosters and the reason to be non-empty. A measured reason is never empty, since an unmeasured member reads `not measured: …`. The adopter and the upgrade ritual (delta 3) read the result to choose.
- **The report lines.** Producer: `init` on every run with a new member, `--dry-run` included. Consumer: the adopter.
- **Point 2, roster-holding readers.** The `# unregistered:` form is parsed by `registry::unregistered_declarations`, called twice in `gates/gate_substrate_parity.rs` (assertions I and J). Every other reader of `gates.list` drops comment lines. Probe: `git grep -n -e "unregistered_declarations" -e "fn members" -- native/src`. Assertion J reads kit smoke heredocs, never a consumer registry, so the write never reaches it.
- **Point 5, narrowing.** No reader's corpus narrows. Assertion I's stale shape, a declaration naming a member the file also registers, reds an adopter who registers a measured member without removing its line. That is the existing red and its existing remedy, which the `help:` line states.
- **Point 6, every member of the corpus.** Each new member gets a result: its kind and exit, or a `not measured:` cause.
- **Fields.** The reason's version names the release that added the member, and its result is read by the adopter. Nothing else reads either.

## Existing sections updated

Roster probe: `git grep -n -e "never merged" -e "kept and reported" -e "Merging into a file" -e "newly declared gates" -e "Register every gate" -e "One comment form is read" -- installer/SPEC.md installer/README.md docs/maintenance.md lifecycle-kit/templates/upgrade.md gate-sdk/SPEC.md`, run over those files.

- `installer/SPEC.md`:
  - §Payload recipes, the lead sentence, the remedy paragraph's close and the new paragraph (delta 1);
  - §The upgrade contract, the upgrade-skill clause (delta 3).
- `gate-sdk/SPEC.md` §Layout and configuration, the comment-form paragraph (delta 2).
- `lifecycle-kit/templates/upgrade.md` step 3 (delta 3).
- `installer/README.md` and `docs/maintenance.md` (delta 4).
- `native/src/installer/init.rs`, `native/src/installer/payload_recipe.rs` and `native/src/registry.rs` (deltas 1 and 5).
- `installer/SPEC.md` §The consumer smoke, the new arm's paragraph, and the arm's module under `native/src/emit/installer_smoke/` (delta 5).
- `.workflow/release-declarations.md`: a Behavior changes bullet led by `update`, with its Problem: and Probe: fields (delta 1).
- `docs/installer/SPEC.md`, `docs/gate-sdk/SPEC.md` and `docs/installer/README.md`, the generated mirror (all deltas).

## Retired spellings

- None — no verb, flag, file or line form is renamed; the §Payload recipes lead sentence is re-phrased in place, and the `# unregistered:` grammar is unchanged.

## Definition of Done

- [ ] **Causal completeness:** every point of canon-kit/SPEC.md §The causal-completeness check holds for each new state, event, interface and obligation.
- [ ] **Instruction surfaces: instruction only:** the upgrade template's step 3 and the `help:` line carry no grounds.
- [ ] **Merged with no information lost:** §Payload recipes reads as one document with the measured declaration in it.
- [ ] **Amendment deleted:** this file is removed on merge (`ls installer/SPEC-*.md`).
- [ ] **Removals propagated:** `## Retired spellings` holds.
- [ ] **Lands first:** this amendment merges before `config-surface-key-ratchet`'s new member is registered, so the new member rides it.
- [ ] **Entry moved:** `update-measures-new-gate` moves to Done before the drain stage.
- [ ] **Gaps filed:** cross-component gaps discovered during the work are filed as debt tasks. A causal gap found at build time is resolved in that session, not deferred.
