# SPEC amendment: a set path that names nothing is said

Amends **gate-sdk/SPEC.md** §The knob file, §Layout and configuration, §Output contract and §run-gates, **installer/SPEC.md** §doctor, **context-kit/SPEC.md** §The session-context hook and **doctrine-kit/DOCTRINE.md** rule 41 for queue entry `set-knob-no-effect`, so that a mistyped path in a knob no longer turns a check off behind a green line.

**Stage decisions:**

- **The refusal stands at a gate's dispatch, not in its kit's validator.** A validator refusal takes every member of the kit down, its hooks included. The shell guard then blocks every shell command. The binary already refuses a bad kit root between looking a gate up and calling it, and each gate's row already names the knobs it reads. So one check there covers every compiled gate, and no gate's own code moves.
- **The opt-out is the local overlay, and it takes no new spelling.** A path only one host holds is named in `<stem>-config.local.knobs`. A clone without that file resolves the kit default, where absence is allowed. A marker on the value is refused as a second grammar, and asking git whether the path is ignored is refused because a mistyped name is not ignored either.
- **What a path knob's value names is said on its row**, one word of five, and a test makes a new path knob say it. The integration test reads its roster from there.
- **A knob whose reader already refuses keeps that refusal**, message and exit code. The shared check adds nothing there and would move some thirty verdicts.
- **A file the kit writes, and an absence a SPEC gives a meaning, are not refused.** The row carries the reason.
- **An arm with no verdict is left alone**, drift-kit's report included: it degrades a row to `n/a` and turns no check off. `doctor` names its dead path.
- **Two inputs are reported, not refused** (lead ruling, 2026-12-26). `CANON_KIT_QUEUE_FILE` and `CANON_KIT_DELTA_BASE_DIR` each have an absence their reader gives a meaning, so a refusal would red a tree that is right. A set value that names nothing is still said by the knob's name, as a glob is, and `doctor` lists it.

## What changes

### (1) What a path value names {design-bearing} {user-facing: lead decision, 2026-12-26, a path is optional at the kit default and required once set; an absent file or directory refuses; a glob matching nothing is reported by its knob's name and never refused; lead ruling, 2026-12-26, `CANON_KIT_QUEUE_FILE` and `CANON_KIT_DELTA_BASE_DIR` are reported as a glob is and never refused}

§The knob file gains, after the validator paragraph (**Not yet applied**):

> **A path is optional at the kit default and required once a consumer sets it.** A default that names no file is the consumer's way to leave a feature off. A value someone wrote that names nothing is a mistake, and a check that reads it as *off* passes unseen. Each row whose value is a path says what the value names:
>
> - **an input**: a file or directory a member opens. A set value that is absent refuses.
> - **an input its reader refuses**: the same, in the reader's own words and at its own exit.
> - **an input reported**: a file or directory whose absence its reader gives a meaning. A set value that is absent is said by the knob's name and never refused.
> - **a corpus glob**: repo-relative patterns choosing what a member reads. A set pattern that matches no file is reported and never refused, since a corpus can be empty between two pieces of work.
> - **silent**, with the reason in the table: a file the kit or an earlier step writes, an exclusion, a name that is compared and never opened, or an absence its SPEC section gives a meaning.
>
> **The refusal and the report stand at a gate's dispatch.** Before a compiled gate runs, the binary reads the knobs the gate's row declares. For an input that is set, from any layer, each value that is not on disk is a finding, and one or more exit 2:
>
> ```text
> check-path-names: GATE_SDK_DENY_TERMS names nothing on disk: scripts/deny-term.list (set in scripts/gate-sdk-config.knobs)
>   help: correct the path, add the file or delete the line. A file only this host holds is named in scripts/gate-sdk-config.local.knobs, so a clone without it takes the kit default
> ```
>
> The kit's validator does not hold this rule. It would refuse every member of the kit for one member's input, and a guard hook that cannot read its config blocks every shell command until it is repaired.
>
> An input reported that is set and absent prints a line above the gate's own output, and the exit code is the gate's:
>
> ```text
> note: check-delta-agreement: CANON_KIT_DELTA_BASE_DIR names nothing on disk: openspec/specs
> ```
>
> For a corpus glob that is set, each pattern matching no file prints a line above the gate's own output, and the exit code is the gate's:
>
> ```text
> note: check-exec-write: GATE_SDK_EXEC_WRITE_PATHS matches no file: deploy/*.sh
> ```
>
> Where no pattern of the knob matches, one line names them all and reads `matches no file at all:`. A pattern is matched as the trigger reads it, against the tracked files and then the disk, and one naming a file or directory that exists matches. That reading is wider than any member's own, so a reported pattern matches nothing for the member either, and a pattern the member alone rejects is not reported. An exclude pathspec is skipped, and outside a repository nothing is reported.
>
> **A file absent in CI or a fresh clone is named in the local overlay.** The kit default applies wherever the overlay is absent or switched off (above). An overlay value replaces the tracked one whole, so it repeats the tracked paths beside its own.
>
> **Honest limits.** The words are declared by hand. A unit test reds a row whose name ends in a path word, or whose default holds a `/`, and that says none, so a path knob named otherwise is review's. A regular expression over paths is silent, being no glob. A present file of the wrong kind stays its reader's to refuse. A shell reader of gate-sdk's library, and a gate a consumer writes, read their own paths.

§Layout and configuration's list-file rows read "**optional** at the default, and required once set (§The knob file)" where they read "**optional**". `GATE_SDK_MSG_PATTERN_FILES_LOCAL`'s row keeps that a fresh clone without the operator's list still commits, now said of the default path.

### (2) The knobs in reach {design-bearing}

These rows become inputs. On a dead path today, at least one reader of each passes, or reds without naming the knob:

| Kit | Knobs that now refuse |
| --- | --- |
| gate-sdk | `GATE_SDK_CORE_FILES_FILE`, `GATE_SDK_DENY_TERMS`, `GATE_SDK_GH_HOSTS_FILE`, `GATE_SDK_GIT_EMAIL_FILE`, `GATE_SDK_GIT_IDENTS_FILE`, `GATE_SDK_GIT_REMOTES_FILE`, `GATE_SDK_GRAPH_THEME_DIR`, `GATE_SDK_GRAPH_VOCAB`, `GATE_SDK_IDENTITY_FILE`, `GATE_SDK_LEXICONS`, `GATE_SDK_LINT_EXTRA_DIRS`, `GATE_SDK_MIGRATION_DESTRUCTIVE`, `GATE_SDK_MIGRATION_DIR`, `GATE_SDK_MSG_PATTERN_FILES_LOCAL`, `GATE_SDK_NATIVE_TARGETS_FILE`, `GATE_SDK_PORTABILITY_PATTERNS`, `GATE_SDK_ROOT_ALLOWLIST`, `GATE_SDK_SITE_RULES`, `GATE_SDK_STRINGS_SHAPES`, `GATE_SDK_TESTS_DIR` |
| canon-kit | `CANON_KIT_DUP_SURFACES`, `CANON_KIT_LINK_ROOT` |
| context-kit | `CONTEXT_KIT_AGENT_DIR`, `CONTEXT_KIT_SETTINGS_PINS`, `CONTEXT_KIT_SKILLS_DIR` |
| delegation-kit | `DELEGATION_KIT_BRIEF_RULES` |
| drift-kit | `DRIFT_KIT_GATES_FILE` |
| lifecycle-kit | `LIFECYCLE_KIT_AGENT_FILE`, `LIFECYCLE_KIT_AUDIT_ROSTER_FILE`, `LIFECYCLE_KIT_QUEUE_FILE`, `LIFECYCLE_KIT_SHIM_DEDUP_CORPUS` |
| queue-kit | `QUEUE_KIT_QUEUE_FILE` |
| site-kit | `SITE_KIT_SCAN_ROOT` |

No gate reads four more context-kit inputs: `CONTEXT_KIT_BRIEF_FOOTER_FILE`, `CONTEXT_KIT_BRIEF_NUDGES` and `CONTEXT_KIT_COMPACT_SPELLINGS_FILE` take delta 4, and `CONTEXT_KIT_PUB_LANG_DIR` is `doctor`'s alone (delta 3).

These path rows are silent, each on a contract that stands:

- `GATE_SDK_QUEUE_FILE` and `GATE_SDK_AGENT_FILE` are names the root tiering compares.
- `GATE_SDK_NATIVE_CRATE`, `GATE_SDK_NATIVE_SRC`, `GATE_SDK_NATIVE_PUBLISH_WORKFLOW` and the keys of `GATE_SDK_PAYLOAD_RECIPES`: a vendored tree holds none of them, and a fixture names a workflow that is not there on purpose.
- `CANON_KIT_MIRROR_ROOT`, which an arm writes, and `CANON_KIT_SEAM_PRIVATE_SURFACES`, whose names are searched for.
- The lifecycle state and the queue as context-kit, drift-kit and evidence-kit read them, `EVIDENCE_KIT_SKIP_FILE`, and guard-kit's settings and roots: their SPECs say what absence means.
- `CONTEXT_KIT_MEMORY_DIRS`, whose absence is the state its gate wants.

Two path rows are reported and never refused:

- `CANON_KIT_QUEUE_FILE`: an absent queue is an absent subject, for a consumer tracking work elsewhere.
- `CANON_KIT_DELTA_BASE_DIR`: a tree whose changes have not yet merged a first spec has no base directory, git keeps no empty one, and the shipped OpenSpec recipe sets the knob.

Every row that names corpus patterns takes the glob word, in every kit. The build session assigns the rest of the words by reading each row's reader, and a row whose reader contradicts this section is a question to the lead, not a call it makes.

### (3) `doctor` lists every one {design-bearing}

installer/SPEC.md §doctor gains, after the disarmed count (**Not yet applied**):

> **It then names each set path that names nothing**, over every static kit's table rather than the registry, so a knob no registered gate reads is named too. An input renders `dead path    <KNOB> names nothing on disk: <path>`, an input reported `unmatched    <KNOB> names nothing on disk: <path>`, and a corpus glob `unmatched    <KNOB> matches no file: <pattern>`, each by the rule of gate-sdk/SPEC.md §The knob file. The lines change no exit status. An upgrading tree reads there, in one run, every value a gate will refuse.

### (4) The session brief says it and never fails {mechanical}

context-kit/SPEC.md §The session-context hook gains (**Not yet applied**):

> **A set path among the brief's own knobs that names nothing prints one line** in the piece's place: `context-kit: <KNOB> names nothing on disk: <path>`. The footer then keeps its built-in text. The hook's exit is unmoved.

### (5) The battery's line {design-bearing}

A passing gate's output is shown only on a verbose run, so the note alone would stay unseen. §run-gates gains, beside the inert line (**Not yet applied**):

> **The unmatched line names the knobs whose whole corpus is gone.** Where a green member printed a `matches no file at all:` note or an input reported's `names nothing on disk:` note, `--run` prints one line after the inert line, `unmatched: <n> knob(s) match no file at all: <NAME>, <NAME>, …`, each name once, in registry order. A single dead pattern beside a live one is left to the gate's own note and to `doctor`, since a pattern written ahead of its files is common and a line on every run would stop being read. The pre-commit hook arm prints none.

### (6) The rule's paragraphs {mechanical}

doctrine-kit/DOCTRINE.md rule 41, *A tool obtains what it can, and names the repair for what it cannot*, gains three passages (**Not yet applied**). No rule number and no digest line is added.

Ending the statement:

> A feature its consumer turned on that can have no effect, because a part it depends on is `off`, unset or unwired, lacks a prerequisite too. The tool that accepts the setup reports it, naming the feature and the part. A part the tool cannot see it names as unchecked, and it never reports the feature as working. This is a report and no refusal, since a setup may be half built. A feature left off owes none, and neither does a check with nothing in the tree to judge.

Ending *Under agent work*:

> An agent also reads an accepted config as a working feature, so one wired to nothing is found only after the event it should have reported was missed.

Ending *Enforced by*:

> Whether a feature turned on can have its effect is judged at review too, except for a gate, whose inert verdict says it asserted nothing ([gate-sdk/SPEC.md](../gate-sdk/SPEC.md) §Output contract).

A path knob is narrower than the first passage: a value naming a file that is not there is a wrong value and not a setup half built, so the gate refuses it.

### (7) The crate {mechanical}

- `native/src/knobs/mod.rs`: the row's word, its builders, and one function returning a member's dead inputs, reported inputs and dead patterns from its declared knobs. `set_but_missing` and its three validator calls stand, as inputs whose reader refuses.
- `native/src/knobs/`: every kit's table says its words.
- `native/src/main.rs`: the check, beside the kit-root refusal.
- `native/src/runner.rs`, `native/src/installer/doctor.rs` and `native/src/hook/session_context.rs`: the three other readers of that function or its note.

### (8) Tests and declaration {mechanical}

- **The integration test**, `native/tests/dead_path_knobs.rs`. For each row the shared check refuses and each gate declaring it, it points the knob at nothing in a scratch tree and holds that the gate exits 2 naming the knob. A row its reader refuses is held by a non-zero exit of one declaring gate in a tree that arms that gate, set up on the test's own list, and such a row with no entry there reds. For each glob row and each input reported it holds the exit unchanged and the note. An input no gate declares is on a second list in the test with its reader. A new knob the shared check refuses, and a new glob, are held with no edit here.
- **Crate tests**: a row with a path-shaped name and no word reds; a default that names nothing passes; the same path set in the environment, the tracked file and the overlay each refuses and names its layer; an overlay naming a present file passes; `GATE_SDK_KNOB_OVERLAYS=off` with an overlay naming the only path reads the default and passes; a scalar word list and a keyed value are judged per element.
- **Moved cases**: `check-portability-floor.test.sh` and `check-migration-guard.test.sh` pin a set and absent list as clean, `check-identity.test.sh` a set and absent hosts file, and `check-docs-page-length.test.sh` a set and absent published root. Each becomes a refusal, beside a case where the default is absent and the line stays as it is. `check-tree-terms.test.sh` expects the reader's words for a set lexicon that is missing, and takes the shared refusal's, at the same exit. The kits' whole fixture suites are run for any other.
- **The hook case**: a brief with a dead footer path prints the line, the built-in footer and exits 0. A shell-guard case in the integration test holds that a dead input of a gate blocks no command.
- **The declaration** lists every name in delta 2's table, one bullet for each kit, under the red-until-fixed heading and under the knobs section. It names the two reported rows and their line. It says that a gate reading a set path that names nothing goes from green to exit 2, that check-stage-evidence goes from 1 to 2 for a dead queue path, that `doctor` from the new binary lists every such value before the battery is run, and that the repair is to correct the path, delete the line, or move it to the local overlay.

**Inferred, cannot run before build:** the check adds under a second to a battery — each gate lists the tree only where a glob knob it declares is set.

## Producers and consumers

- **The word on a row** — producer: the kit's author, in the table. Consumers: the dispatch check, `doctor`, the brief and the integration test.
- **The refusal and the note** — producer: the dispatch check. Consumers: the person or agent running the gate, the battery's failure output, and, for the whole-knob note, the `unmatched:` line.
- **The layer named in a refusal** — producer: the resolver's origin for the value. Consumer: the reader choosing between the tracked file and the overlay.
- **Red condition.** New at exit 2: a gate whose row declares an input knob that is set and absent. No glob and no input reported reds anything.
- **No corpus narrows.** What a gate reads on a live path is unmoved.

## Existing sections updated

The roster was drawn from two read-only surveys of every kit's path knobs, each value pointed at nothing, and from `git grep -n 'set_but_missing'` and `git grep -n 'absent file' -- '*/SPEC.md'`.

- `gate-sdk/SPEC.md` §The knob file — the rule, the words, the dispatch check and the opt-out (delta 1).
- `gate-sdk/SPEC.md` §Layout and configuration — the rows reading *optional* (deltas 1 and 2).
- `gate-sdk/SPEC.md` §The deny-term list, §check-portability-floor, §check-site-count, §check-migration-guard, §check-core-files, §check-identity, §check-root-tiering and §check-graph — *an absent file* becomes *an absent file at the default path* (deltas 1 and 2).
- `gate-sdk/SPEC.md` §Output contract — the note above a gate's output (delta 1).
- `gate-sdk/SPEC.md` §run-gates — the unmatched line (delta 5).
- `installer/SPEC.md` §doctor — the two lines (delta 3).
- `context-kit/SPEC.md` §The session-context hook and §check-settings-pins — the brief's line, and pins absent at the default (deltas 2 and 4).
- `delegation-kit/SPEC.md` §check-brief-authority — a set rule file that is absent refuses with no operand too (delta 2).
- `canon-kit/SPEC.md` §check-docs-page-length and `site-kit/SPEC.md` §check-docs-cname-parity — a set root that is absent refuses (delta 2).
- `lifecycle-kit/SPEC.md` §Layout and configuration and §The audit roster — a set roster is required (delta 2).
- `doctrine-kit/DOCTRINE.md` rule 41 — the three passages (delta 6).
- `native/src/knobs/mod.rs`, every table beside it, `native/src/main.rs`, `native/src/runner.rs`, `native/src/installer/doctor.rs` and `native/src/hook/session_context.rs` — the code (delta 7).
- `native/tests/dead_path_knobs.rs` — the new test (delta 8).
- `gate-sdk/gate-tests/check-portability-floor.test.sh`, `check-migration-guard.test.sh`, `check-identity.test.sh` and `check-tree-terms.test.sh` beside it, and `canon-kit/gate-tests/check-docs-page-length.test.sh` — the moved cases (delta 8).
- `.workflow/release-declarations.md` — the declaration (delta 8).
- `docs/doctrine-kit/DOCTRINE.md` and the site copies of each SPEC above — regenerated from their sources (all deltas).

**Refused:** the check in each reader, some forty edits that a new gate could forget; the check inside the knob read itself, since the trigger expansion, the roster and the reports read a path as text; and an exemption for a value that spells the kit default, a second rule where deleting the line does the same.

## Retired spellings

- None — no knob, arm or line is renamed, and a dead value's repair is an edit to the value.

## Definition of Done

- [ ] **Causal completeness.** Each word on a row reaches the four readers above, and each new line has a named reader.
- [ ] **Instruction surfaces: instruction only.** The merged text states the rule and its engineering grounds, with no date and no survey count.
- [ ] **No reader left silent.** The integration test covers every input row and every input reported, and its second list holds only knobs no gate declares.
- [ ] **This tree is clean under it.** The battery is green here with no value moved to an overlay to pass.
- [ ] **Declared.** The declaration lands in the building commit and names every knob that now refuses.
- [ ] **Merged with no information lost.** Every passage above lands in the section it names, and that section reads as one text.
- [ ] **Behaviour pinned.** The crate tests, the integration test and the moved cases hold.
- [ ] **Removals propagated.** No sentence in a kit SPEC still says a set path may be absent for a knob in delta 2.
- [ ] **Gaps filed.** A gap found while building is filed, never noted in passing.
- [ ] **Amendment deleted.** This file is deleted in the merge commit: `ls gate-sdk/SPEC-*.md` lists it no longer.
- [ ] **Entry moved.** `set-knob-no-effect` is moved to Done in a stage before the drain stage.
