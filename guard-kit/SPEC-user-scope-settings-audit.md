# SPEC amendment: the close audit reads the user-level settings file

Amends **guard-kit/SPEC.md** §compare-settings-allow and §The close-stage triage step, **context-kit/SPEC.md** and **gate-sdk/SPEC.md** §The hook contract for queue entry `user-scope-settings-audit`, so that defects in the user-level settings file are listed at each close, and a commit cannot carry an auto-mode block that the harness will not read.

**Stage decisions:**

- **The advisory extends; the gate is new.** The user-level file is off the tree and a verdict on it is not hermetic, so it is reported and never gated. The tracked file is hermetic, so its half is a gate.
- **The gate is a name of its own, `check-settings-scope`, in context-kit.** That kit owns the committed settings file as a gate subject. `check-settings-paths` asks whether a path resolves, and `check-settings-pins` asks whether a consumer's own expected value holds. Whether the harness reads a key at this scope is neither question, so widening either would blur its verdict.
- **The harness facts were read off its published documentation on 2026-12-24, not recalled.** The auto-mode page: the classifier reads the block from the user file, managed settings and a `--settings` value, and from neither project file. The entry named the first two. The settings reference: a per-model row replaces the top-level key of the same name in the same file. The prompt-caching page: the subagent cache setting outranks an agent definition's own field.
- **`find` is left out of the write-form class.** The permissions page states that a wildcard rule for it cannot approve its write, delete and execute actions.
- **A relative script path is counted, not judged.** A user-level rule reaches every project, so its absence from this tree proves nothing.

## What changes

### (1) `compare-settings-allow` reports on the user-level file {design-bearing} {user-facing: operator direction, 2026-12-11, for the extension and its five classes}

After its present sections the arm prints one more, headed `=== user-level settings (advisory — review candidates) ===`. It prints on the no-overlay path too, since a project with no overlay still runs under the user-level file. `--count` keeps its two integers and prints nothing of it.

§compare-settings-allow's opening reads (**Not yet applied**): "Advisory: the deterministic prune-candidate set for the close-stage audit, three questions over the local overlay and five over the user-level settings file. Read-only: it reports candidates and never mutates, and the operator prunes."

The section gains, before **`--count`** (**Not yet applied**):

> **The user-level file** is `GUARD_KIT_SETTINGS_USER`, by default the user-scope file (gate-sdk/SPEC.md §The hook contract). Every project its owner opens runs under it, and no commit shows it, so its defects have no other reader. The section prints whether or not a local overlay exists, one row per finding, grouped by class:
>
> - **Dead path** — an allow rule whose command token is a literal `.sh` path, by the overlay report's own extraction, that is absolute or `~/`-led and names no file. A relative token is counted as skipped, since a user-level rule reaches every project.
> - **Write form** — a shell rule holding a wildcard, the prefix idiom included, whose command word is a read-only tool with a declared write or execute form. The lookup is rule `ro_pipeline`'s: the consumer's `GUARD_KIT_RO_FORMS` entry, else the kit's table. A tool behind that rule's discriminator (`sed`, `awk`, `xargs`) has one by construction. The rule looks like a read and grants a write, as `sed -n` before a wildcard grants `-i`. `find` is excepted, because the harness withholds its write and execute actions from a wildcard rule. A rule that `GUARD_KIT_BREADTH_DECLARED` names prints with its reason instead.
> - **Lost defaults** — an auto-mode list that is set and does not hold the defaults splice, so it replaces the harness's built-in entries instead of adding to them. Each of the block's lists is judged alone.
> - **Shadowed** — a key whose value does not take effect where a reader expects it. A per-model row replaces the top-level key of the same name for its model, and is listed where the two values differ. The subagent cache setting outranks the cache lifetime each agent definition declares, and is listed with every definition in `DELEGATION_KIT_AGENT_DIR` that declares another.
> - **Project path** — an allow rule carrying an absolute or `~/`-led path inside a repository, where a `.git` entry stands in the path's directory or one above it. The rule belongs in that project's own settings. A repository holding the config home itself is no project here, so a home kept under version control lists nothing.
>
> With no finding the section prints one clean line, with the rules read, the script paths checked and the relative ones skipped. An absent file prints `no <path> — nothing to read`. A file that is unreadable or not JSON prints `cannot read <path>`, never the clean line. All of them exit 0.
>
> **The honest limits.** The section reads the allow list, the auto-mode block and the keys named above, and no other key. It reads one file, so a value that managed settings, an environment variable or a `--settings` value outranks is reported as written. A per-model row is often the harness's own, saved when a level is chosen for a model, so a shadowed row is a question and not a fault. A project path that no longer exists has no repository to find and is listed only where it names a script.

The placement ruling, "This is the criterion's home rather than a gate", names both files (**Not yet applied**): "The subjects are a gitignored per-machine file and a file outside the tree. CI can see neither, and the verdict depends on operator intent".

The member's roster becomes the four knobs plus `GUARD_KIT_SETTINGS_USER`, `GUARD_KIT_RO_FORMS` and `DELEGATION_KIT_AGENT_DIR`, and the sentence that counts them names them. The usage line, the exit set and the empty spawned-program set are unchanged. The arm's purpose line in `native/src/emit/feature_roster.rs` names the user-level report too. context-kit/SPEC.md §check-settings-paths' sentence on the second reader of its predicate names the user-level *dead path* class, which takes the extraction, beside the local overlay.

### (2) `GUARD_KIT_SETTINGS_USER` names the file, or turns the read off {design-bearing} {user-facing: operator direction, 2026-12-11, for the extension; the off value is the kit's policy-as-choice rule}

A scalar row beside `GUARD_KIT_SETTINGS_LOCAL`, empty by default. §Layout and configuration gains (**Not yet applied**):

> - `GUARD_KIT_SETTINGS_USER` — the user-level settings file `compare-settings-allow` reads (§compare-settings-allow). Default empty, which reads the user-scope file in the config home; `off` reads none and omits the section; any other value is the path, `~/`-led or relative to the toplevel included.

### (3) The edit classes cover the user-level file {design-bearing} {user-facing: operator direction, 2026-12-11, for the extension; the classes are the section's own, extended to the file it now reads}

§compare-settings-allow's impact bullets read "in either file". They read (**Not yet applied**) "in any of the files", and the widening bullet gains: "In **the user-level file** it is high-impact, since every project its owner opens runs under it. So is any edit to that file's auto-mode block, which sets what the classifier blocks." Restoring a lost defaults splice is therefore confirmed first, because it restores built-in allow entries as well as built-in refusals.

### (4) The triage step takes the new section {mechanical}

§The close-stage triage step, item 4 gains (**Not yet applied**): "Then read the user-level section and dispose of each row by its class: remove or repoint a dead path; narrow a write form, or declare it intended; restore the defaults splice; drop whichever of two shadowing values is not meant; move a project path to that project's settings."

`guard-kit/templates/close-triage.md` step 5 gains one bullet, instruction only (**Not yet applied**):

> - **User level**: read the user-level section, which covers the settings file every project runs under. Remove or repoint a *dead path*. Narrow a *write form*, or declare it like a too-broad entry. Add the defaults splice back to a list under *lost defaults*, unless replacing the built-in entries is meant. For a *shadowed* value, keep the one that is meant. Move a *project path* rule into that project's own settings. Each edit but a removal or a narrowing waits for the consumer's explicit confirmation.

Step 5's title reads "**Prune and narrow the local overlay, and review the user level.**", and "it reports three sets" reads "it reports three sets over the overlay and one section over the user-level file".

### (5) `check-settings-scope` refuses an auto-mode block in the tracked file {design-bearing} {user-facing: operator direction, 2026-12-11, for the hermetic gate}

A native member on `check-settings-paths`' shape: the knob `CONTEXT_KIT_SETTINGS_FILE`, `dir=one`, `valve=none`, `tier=precommit`, `install: on-surface`, no walk and no spawn. context-kit/SPEC.md gains a section after §check-settings-paths (**Not yet applied**):

> ## check-settings-scope
>
> `checks/check-settings-scope.gate` (hermetic, `precommit`, dispatched to the gate binary) holds a third invariant over the tracked settings file: it carries no key that the harness does not read there. The one such key it knows is the auto-mode block (gate-sdk/SPEC.md §The hook contract). The harness reads that block from the user-scope file, managed settings and a settings value given at launch. It ignores it in both project files, because a repository could otherwise write its own allow rules for the classifier. A tracked block therefore protects nothing and reads as if it did.
>
> - **Exit 1** names the file and the key wherever the key is present, whatever its value. The `help:` line says to move the block to the user-scope file or managed settings, or to delete it.
> - **Clean** says the file carries no auto-mode block.
> - **Exit 2** on a file that does not exist and **exit 3** on one that is unreadable or not JSON, as §check-settings-paths has them. `--fixture <dir>` reads `<dir>/settings.json`.
>
> **The honest limits.** The harness ignores other keys at this scope, and the gate names only the one whose silent loss weakens a permission decision. The untracked local settings file is ignored for the same key and no gate reads it. The gate asserts the harness's published contract, so a harness that starts to read the block there makes the red wrong until this section changes.
>
> **The gate is not the move.** On a tree whose file carries the block, the move lands before the registration, as §check-settings-paths' prune does.

The pair: `good/settings.json` holds a permissions block and a nested key spelled `autoMode` inside an `env` object, so the read is of the top level alone; `bad/settings.json` holds the block with one list. `check-settings-paths`' cross-references to "its sibling" and "both" name the third member where they count.

It registers in `scripts/gates.list` and in the kit's `smoke/install.sh` in the landing commit. This repo's file carries no such block, so no prune precedes it.

### (6) The binding table gains the settings the kits read {mechanical}

§The hook contract's roles gain, after the permission rules (**Not yet applied**): "**The settings keys.** The *auto-mode block* holds lists of plain rules for the harness's permission classifier. A set list replaces the built-in entries unless it holds the *defaults splice*. The *per-model map* holds rows by model, each key of which replaces the top-level key of the same name in that file. The *subagent cache setting* outranks the cache lifetime an agent definition declares. No hook member reads one: guard-kit's audit and context-kit's scope gate do."

The Claude Code table gains (**Not yet applied**): "Settings keys: auto-mode block `autoMode`, its lists `environment`, `allow`, `soft_deny` and `hard_deny`; defaults splice `$defaults`; per-model map `modelSettings`, its keys `effortLevel`, `maxEffortLevel` and `autoCompactWindow`; subagent cache setting `subagentPromptCacheTtl`." The line carries the table's marker. `native/src/hook/binding.rs` holds each spelling, its unit test holds the row and the module to one set, and both readers take them from there.

### (7) Cases and the declaration {mechanical}

- `guard-kit/gate-tests/compare-settings-allow.test.sh` sets `GUARD_KIT_SETTINGS_USER` in its `run` helper, so no case reads the machine's own file. New cases: each class firing and not firing; the section present with no overlay; `off`; an absent and an unparseable file; `--count` unchanged over a user-level file full of findings.
- In-crate tests hold the classes' pure halves: a wildcard against an exact rule, `find` excepted, a set list with and without the splice, equal and differing per-model values, a path inside and outside a repository, and one inside the repository that holds the config home.
- `.workflow/release-declarations.md` gains, in the building commit (§upgrade-smoke), a behavior bullet for the arm's new section and its knob, and a tightened-gates bullet for `check-settings-scope`: it reds a tracked settings file carrying `autoMode`, and `check-gate-substrate-parity` reds until the adopter's registry names it or declares it unregistered.

## Producers and consumers

- **The user-level section.** Producer: the arm, on every run. Consumer: the session at the close-stage triage step (delta 4). The operator applies or confirms each edit.
- **`GUARD_KIT_SETTINGS_USER`.** Producer: the consumer's knob file or environment. Consumer: the arm alone.
- **`check-settings-scope`.** Producer: a commit touching the settings file. Consumer: the pre-commit hook, the battery and CI.
- **Reader rosters.** The arm's readers were read from `git grep -l compare-settings-allow`, and the settings gates' from `git grep -l check-settings-paths`, both over the tracked tree less `docs/` and `TASK-QUEUE.md`.
- **Red condition.** The new gate's subject is one key of one file. Observed: this repo's file carries it nowhere (`grep -c autoMode .claude/settings.json` gives 0).

## Existing sections updated

- `guard-kit/SPEC.md` §compare-settings-allow — the opening, the new block, the placement ruling, the roster sentence and the edit classes (deltas 1 and 3), with a cite of the new gate beside §check-settings-paths' (delta 5).
- `guard-kit/SPEC.md` §The close-stage triage step — item 4 (delta 4).
- `guard-kit/SPEC.md` §Layout and configuration — the knob (delta 2), and §Testing — the case list (delta 7).
- `guard-kit/templates/close-triage.md` — step 5 (delta 4).
- `guard-kit/README.md` — the arm's comment line (delta 1).
- `context-kit/SPEC.md` — the new section, the kit's file tree, the `CONTEXT_KIT_SETTINGS_FILE` bullet and §Testing's fixture-pair list (delta 5), and §check-settings-paths' second-reader sentence (delta 1).
- `context-kit/README.md` — the gate roster (delta 5).
- `context-kit/checks/check-settings-scope.gate` — the descriptor (delta 5).
- `context-kit/gate-tests/check-settings-scope/` — the pair (delta 5).
- `context-kit/smoke/install.sh` — the registration (delta 5).
- `scripts/gates.list` — the registration (delta 5).
- `gate-sdk/SPEC.md` §The hook contract — the role and the table row (delta 6), and §The settings cohort's member sentence, which names the later third member (delta 5).
- `native/src/hook/binding.rs` — the spellings and their test (delta 6).
- `native/src/emit/compare_settings_allow.rs` — the section, its roster and tests (deltas 1, 2 and 7).
- `native/src/emit/mod.rs` — the arm's row, where its roster is held (delta 1).
- `native/src/emit/feature_roster.rs` — the arm's purpose line (delta 1).
- `native/src/knobs/guard_kit.rs` — the row (delta 2).
- `native/src/guard/rules/mod.rs` — the forms lookup, opened to the arm (delta 1).
- `native/src/gates/settings_scope.rs` and `native/src/gates/mod.rs` — the member and its table row (delta 5).
- `guard-kit/gate-tests/compare-settings-allow.test.sh` — the cases (delta 7).
- `.workflow/release-declarations.md` — the two bullets (delta 7).
- `.workflow/surface-ceiling.txt` — a re-stamp where a SPEC outgrows its ceiling (deltas 1, 5 and 6).
- `docs/` — the SPEC and README mirrors, the enforcement page and the gate graph, regenerated by the command each freshness gate prints (all deltas).

## Retired spellings

- None — the knob, the gate and the section are new, and every existing name keeps its meaning.

## Definition of Done

- [ ] **Causal completeness** — every point of canon-kit/SPEC.md §The causal-completeness check holds for the knob, the section and the gate.
- [ ] **Instruction surfaces: instruction only** — the triage template's bullet carries no grounds.
- [ ] **Merged with no information lost** — every replaced sentence re-phrased in place, none appended beside the one it corrects.
- [ ] **Existing answers unchanged** — over one overlay, the present sections and `--count` print what they printed before.
- [ ] **Behaviour pinned** — every case of delta 7 passes, and the gate's pair holds.
- [ ] **Declared** — both bullets land in the building commit.
- [ ] **Entry moved** — `user-scope-settings-audit` moved to Done in a stage before the drain stage.
- [ ] **Amendment deleted** — this file removed on merge (`ls guard-kit/SPEC-*.md`).
- [ ] **Removals propagated** — no spelling retired.
- [ ] **Gaps filed** — cross-component gaps found during the work filed through `--emit file-gap`.
