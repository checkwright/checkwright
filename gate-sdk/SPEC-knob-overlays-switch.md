# SPEC amendment: knob-overlays-switch

Pairs `knob-overlay-off-switch`. A CI run wants a verdict decided by tracked files alone. Every static kit reads its gitignored local overlay above its tracked knob file, so an untracked overlay can narrow a gate. Today the only way to close that layer is to pin each kit's `<KIT>_LOCAL_KNOB_FILE` at an empty file, and that needs the caller to know every kit stem. This amendment adds one environment switch that turns the overlay layer off for every static kit in a run. An overlay present under the switch gets a note, not a refusal.

**Direction (queue entry, adopter-accepted):** one environment switch turning off every kit's overlay layer for the run. The spec names it and rules whether a present overlay under it is a note or a refusal. Both are ruled here: the name is `GATE_SDK_KNOB_OVERLAYS`, and a present overlay gets a note (delta 2). Policy-as-choice: the shipped default reads the overlay, so nothing changes for a consumer who does not set the switch.

**What the tree does today**, each bullet with the probe that settled it:

- The static precedence reads the overlay as layer 2 for every static kit. A set-but-missing `<KIT>_LOCAL_KNOB_FILE` is exit 2. Probe: `./native/target/release/checkwright-gates --emit md-section gate-sdk/SPEC.md "The knob file"`, item 2. Code: `layer_paths` in `native/src/knobs/mod.rs`.
- No switch exists. Probe: `git grep -n -e "KNOB_OVERLAYS" -e "LOCAL_KNOBS" -- . ':!*/SPEC-*.md'` returns nothing.
- Five readers resolve the overlay outside the crate's loader:
  - the hook launcher's `knob_read`/`knob_from` in `native/src/emit/hook_launcher.rs`, which builds the path from `local_knob_file_var()` and a `.local` infix;
  - the pre-binary accessor `_gate_prebinary_knob` in `gate-sdk/lib/gate.sh`;
  - its twin `Get-PrebinaryKnob` in `gate-sdk/bin/run-gates.ps1`;
  - `layer_files`, which feeds `gateSet` and §install-gate-sdk's `set_in`;
  - `host_binary` in `native/src/installer/mod.rs`, which formats `<seam>.local.knobs` and reads that overlay's binary line over the seam's. `doctor` and `prove` call it (installer/SPEC.md §The binary mode, §doctor and §prove).

  Probe: `git grep -n -e "config.local.knobs" -e "LOCAL_KNOB_FILE" -e "local\.knobs" -e "local_knob_file_var" -- . ':!*.md' ':!*/gate-tests/*'`, run over the tracked tree. The first two terms alone miss the launcher and `host_binary`, which spell the path by construction. The remaining hits are unit and integration tests, the two harness pins delta 4 names, a test of `host_binary`, the installer's overlay hint, a template comment, `.gitignore`, and this repository's two workflows, which write `EVIDENCE_KIT_LOCAL_KNOB_FILE`.
- §lib/test-hermetic.sh unsets every inherited `GATE_SDK_` name except `GATE_SDK_NATIVE_BIN`, so a suite never inherits the switch. Probe: `./native/target/release/checkwright-gates --emit md-section gate-sdk/SPEC.md "lib/test-hermetic.sh"`.
- §run-gate-tests removes each static kit's file-layer locators from a case invocation. It does not remove an environment switch, because none exists yet. Probe: `grep -n "fn case_unset" -A20 native/src/emit/run_gate_tests.rs`.
- gate-sdk's `env_only` list holds seven names. Probe: `grep -n "env_only" -A9 native/src/knobs/gate_sdk.rs`.

## What changes

### (1) The switch {design-bearing} {user-facing: the queue entry's direction, one environment switch turning off every kit's overlay layer, named by the spec}

**Not yet applied.** In gate-sdk/SPEC.md §The knob file, item 2 of the precedence list ends with one added sentence:

> `GATE_SDK_KNOB_OVERLAYS` set to `off` skips this layer for every kit (below).

After the three locator bullets, a new paragraph:

> **`GATE_SDK_KNOB_OVERLAYS` switches the overlay layer for every static kit at once.** With it off, a run's knob values come from the environment, the tracked files and the defaults alone. It is read from the environment only.
>
> - `on`, the default, reads the overlay as item 2 says. Unset or empty reads as `on`.
> - `off` skips layer 2 for every static kit. The loader opens and tests neither the default path nor a path `<KIT>_LOCAL_KNOB_FILE` names, and the refusals that belong to the layer are skipped with it: a set-but-missing locator, the tree-free relative-locator refusal and the legacy `<stem>-config.local.sh` refusal. The note below is the one place a run looks at those files, and it only tests that they exist.
> - Any other value is refused at exit 2, naming the switch. The runner refuses it before its first member, and any other reader at its first knob read.
>
> The tracked layer, its locator and its refusals are unchanged. Under `--hook --knobs <file>` no overlay is read anyway, and the switch changes nothing there.
>
> - **Why one switch and not a per-kit locator.** Pinning each `<KIT>_LOCAL_KNOB_FILE` at an empty file closes the layer too, but the caller must know every kit stem, and a kit added later reads its overlay unpinned.
> - **Honest limits.** The switch decides which knob files are read, never which files a knob's value names. A list a value points at is read wherever it sits, tracked or not. A value exported into the run's environment still outranks the tracked file, and in CI that environment is the workflow file's. A seat that places its gate binary through the overlay's `GATE_SDK_NATIVE_BIN` runs the default binary path under `off`, and where that binary is absent the refusal names the switch (delta 3). A launcher placed before this change ignores the switch until the clone's hooks are refreshed (§git-hook). A consumer's own gate that reads an untracked file of its own is outside the switch.

§Layout and configuration's *Execution* list gains a bullet after `GATE_SDK_REQUIRE_APPLICABLE`:

> - `GATE_SDK_KNOB_OVERLAYS` (default unset = `on`): `off` skips every static kit's local knob overlay for the run, so the tracked files decide (§The knob file). It is environment-only, because it decides which knob files are read. A value other than `on`, `off` or empty refuses at exit 2, naming the knob.

The environment-only roster grows from seven names to eight:

- In the gate-sdk knob paragraph that closes §Layout and configuration, just before §The knob file, "Seven names are set in the environment only" becomes "Eight", and `GATE_SDK_KNOB_OVERLAYS` joins the closing list.
- In §The knob file's environment-only paragraph, "gate-sdk lists seven: … and the five execution settings the runner reads from its own environment, …" becomes "gate-sdk lists eight: the two locators, the five execution settings the runner reads from its own environment, …, and the layer switch `GATE_SDK_KNOB_OVERLAYS`, which every knob read takes from its own environment."

`native/src/knobs/gate_sdk.rs`'s `env_only` list gains the name. `knobs::load`, `layer_paths` and `layer_files` read the switch, and the crate's per-kit cache key carries its value. So `gateSet`'s knob-layer lines (§run-gates) follow the layers the run read, and §install-gate-sdk never names a local origin under `off`. The `gateSet` row's own wording, "the knob layers as the run resolves them", already covers this and does not change.

### (2) An overlay present under `off` gets a note, not a refusal {design-bearing} {user-facing: the queue entry's direction, the spec ruling a present overlay a note or a refusal}

**Not yet applied.** §The knob file's new paragraph (delta 1) gains a bullet, before *Why one switch*:

> - **An overlay present under `off` gets a note, not a refusal.** A refusal would let an untracked file decide the run's outcome again, which is what the switch removes. It would also stop a contributor reproducing a tracked-only verdict on a seat that keeps an overlay. Each battery run, `--run` and the `--git-hook` arm, prints the note on stderr before its first member. It prints one line per static kit whose overlay file exists at its default path or its named path: `note: <path> is a local knob overlay, unread under GATE_SDK_KNOB_OVERLAYS=off`. The note changes no exit status, and it leaves stdout alone, so `--json` and the SARIF log are unchanged.

### (3) The readers outside the loader honour the switch {mechanical} {user-facing: the queue entry's direction, one switch turning off every kit's overlay layer, read here by the author as reaching a placed hook, the pre-binary front-ends and the installer's binary read; a refusal under `off` naming the switch as a cause is the lead's ruling}

**Not yet applied.**

- **The hook launcher.** In §git-hook, the launcher's read list gains "`GATE_SDK_KNOB_OVERLAYS` from the environment alone". *The read keeps a scalar's precedence* reads: "the environment, the gitignored `.local` overlay or the one `GATE_SDK_LOCAL_KNOB_FILE` names (skipped when `GATE_SDK_KNOB_OVERLAYS` is exactly `off`), then the tracked knob file …". A value other than `on`, `off` or empty is left to the started binary to refuse, like every other value the launcher does not judge.
- **The pre-binary accessors.** In §lib/gate.sh's pre-binary paragraph, the static precedence `_gate_prebinary_knob` reads becomes "the environment, the local overlay unless `GATE_SDK_KNOB_OVERLAYS` is exactly `off`, the tracked file, …". *The accessor refuses nothing* holds: any other value reads the overlay, and the binary refuses the value at its first read. `gate-sdk/lib/gate.sh` and `gate-sdk/bin/run-gates.ps1`'s `Get-PrebinaryKnob` both change.
- **The installer's binary read.** In installer/SPEC.md §The binary mode, §doctor and §prove, the sentences that read the binary at "the path its local overlay or seam names" gain "unless `GATE_SDK_KNOB_OVERLAYS` is exactly `off`, when the seam alone names it". `host_binary` in `native/src/installer/mod.rs` skips the overlay line under that value, so `doctor` and `prove` verify the binary the battery would run. installer/SPEC.md's sentence that `init` resolves the agent file "as the battery resolves it, ... its local overlay" already follows the switch through `knobs::load` and stays.
- **The missing-binary refusal names the switch.** Under `off`, when the refusal is for a gate binary at the default path or the seam's path, and an overlay exists at its default path or its named path with a `GATE_SDK_NATIVE_BIN` line, the refusal's help gains one line: `help: GATE_SDK_KNOB_OVERLAYS=off skips <path>, which sets GATE_SDK_NATIVE_BIN`. The hook launcher's refusal (`hook_launcher.rs`) and the two front-ends' equivalents carry it, exit status unchanged. Without the switch or without such an overlay, the refusal is as it is today.
- **The parity corpus.** `native/src/emit/front_end_parity.rs` gains two cases. `GATE_SDK_NATIVE_BIN` set in both the overlay and the tracked file, under `GATE_SDK_KNOB_OVERLAYS=off`, resolves the tracked file's value. The same under `Off` resolves the overlay's, because the match is case-sensitive and the PowerShell twin compares with `-ceq`. §run-gates' corpus sentence, "each precedence tier of `GATE_SDK_NATIVE_BIN`", already covers both.

### (4) The harnesses that pin knob layers {mechanical} {user-facing: the lead's ruling that the `note:` line and the stripped switch are inside the queue entry's envelope}

**Not yet applied.**

- **§run-gate-tests.** The locators the runner removes from the resolving shell and the case invocation now include `GATE_SDK_KNOB_OVERLAYS`. A fixture case's own `.local.knobs` file is tracked fixture content, so it is read whatever the invoker set. `case_unset` in `native/src/emit/run_gate_tests.rs` pushes the name.
- **§run-config-variant.** The *Honest limits* bullet gains: "An inherited `GATE_SDK_KNOB_OVERLAYS=off` reaches both runs, so a variant's `*-config.local.knobs` file goes unread, and the arm prints one `note:` line naming the switch beside its locator notes." The change is made in `native/src/emit/run_config_variant.rs`'s `notes`.
- **§lib/test-hermetic.sh.** No change. Its first act unsets every inherited `GATE_SDK_` name except `GATE_SDK_NATIVE_BIN`, so the switch is cleared.

### (5) The tests {mechanical}

**Not yet applied.** The tests are unit tests in `native/src/knobs/mod.rs`:

- under `off`, a scalar set in both the default-path overlay and the tracked file resolves the tracked file's value;
- under `off`, a `<KIT>_LOCAL_KNOB_FILE` naming a missing file is not refused, a relative one in a tree-free read is not refused, and a legacy `<stem>-config.local.sh` is not refused;
- `on` and empty read the overlay;
- any other value is refused, naming the switch;
- `layer_files` under `off` lists no `local` layer;
- the cache key separates a read under `off` from one under `on`.

`native/src/emit/hook_launcher.rs` gains a `knob_from` case for the launcher's skip and one for the refusal's added help line. `native/src/installer/mod.rs` gains a `host_binary` case: under `off` the overlay's binary line goes unread. `gate-sdk/gate-tests/verdict-store.test.sh`, or a runner unit test, holds the note: one line per present overlay, nothing for an absent one, and exit status and stdout unchanged.

The switch is also kept out of the tests' own environment, in four places:

- the accessor parity test in `native/src/knobs/gate_sdk.rs` gains an `off` case beside its nothing, environment, overlay, tracked and empty cases, and its `clear` list takes the name;
- `clean()` in `native/src/knobs/mod.rs` removes the name;
- the `hook_launcher` and `front_end_parity` test setups remove it;
- `knobenv::lock` clears nothing itself, so a shell exporting `off` would otherwise flip every test that writes an overlay.

## The seam

The switch, its values, its refusal, the note and every reader's skip are kit mechanism, and the switch is one generic name for every static kit. Whether a run sets the switch is consumer config: a workflow `env:` line, never a knob file and never a kit default. `templates/gates-workflow.yml` does not set it. A fresh CI checkout holds no overlay, and a consumer whose runner keeps one opts in. This repository's own `gates` and platform-leg jobs write an evidence-kit overlay on purpose, and the `gates` job also writes a gate-sdk overlay for its PowerShell setting, so they do not set the switch either.

## Producers and consumers

- **The switch's value.** Producer: the invoking environment, from a CI workflow's `env:` or a contributor's shell. Consumers, each reading it from its own environment:
  - `knobs::load`, `layer_paths` and `layer_files`;
  - the runner's validation and its note;
  - the hook launcher;
  - `_gate_prebinary_knob` and `Get-PrebinaryKnob`;
  - `host_binary`, for `doctor` and `prove`;
  - `run-config-variant`'s note.

  Its enabling configuration: an adopter's CI job, the deployed setting that motivated the change.
- **The note.** Producer: `--run` and the `--git-hook` arm. Consumer: the person reading the CI log, who learns that a file present on the runner was not read.
- **The refusal of a bad value.** Producer: the runner, and the loader at any other first read. Consumer: the invoker, who reads the named switch and its two values.
- **Point 2, roster-holding readers.**
  - gate-sdk's `env_only` list holds the name, so a file line naming it is refused.
  - `check-docs-cmd` counts the `env_only` names among its static names, so the SPEC's mention resolves.
  - The two environment-only sentences in gate-sdk/SPEC.md are rosters, and delta 1 updates both.

  Probe: `git grep -n "GATE_SDK_VERDICT_STORE" -- gate-sdk/SPEC.md native/src`, run at merge for every roster that spells the seven names.
- **Point 4, fields.** The note's `<path>` is read by the person fixing the runner. The switch carries no other field.
- **Point 5, narrowing.** The switch narrows the knob-file corpus a run reads. Under `off`, a gate whose value came from an overlay reads the tracked value instead. That can turn the run red, which is the intent: the CI verdict becomes the tracked tree's. Unset, nothing narrows.
- **Point 6, every overlay reader.** Each reader the probe in *What the tree does today* returns has a satisfying value:
  - the loader, the launcher, both accessors and `host_binary` skip the overlay;
  - `layer_files` omits it;
  - `run-gate-tests` strips the switch;
  - `run-config-variant` notes it;
  - test-hermetic already clears it.

## Existing sections updated

Roster probe: `git grep -n -e "local overlay" -e "LOCAL_KNOB_FILE" -e "Seven names" -e "lists seven" -- gate-sdk/SPEC.md`, run over gate-sdk/SPEC.md, and `git grep -n -e "local overlay" -e "its overlay" -- installer/SPEC.md`, run over installer/SPEC.md.

- `gate-sdk/SPEC.md`:
  - §Layout and configuration, the *Execution* bullet and the environment-only sentence (delta 1);
  - §The knob file, precedence item 2, the switch paragraph and the environment-only roster (deltas 1 and 2);
  - §lib/gate.sh, the pre-binary accessor paragraph (delta 3);
  - §git-hook, the launcher's read list and *The read keeps a scalar's precedence* (delta 3);
  - §run-gate-tests, the removed locators (delta 4);
  - §run-config-variant, *Honest limits* (delta 4);
  - §git-hook, the stale-launcher limit, and the missing-binary refusal's added help line (deltas 1 and 3).
- `installer/SPEC.md`, §The binary mode, §doctor and §prove, the sentences reading the binary through the local overlay (delta 3).
- `native/src/installer/mod.rs`, `host_binary` (deltas 3 and 5).
- `native/src/knobs/mod.rs` and `native/src/knobs/gate_sdk.rs` (deltas 1 and 5).
- `native/src/runner.rs`, the bad-value refusal and the note (deltas 1 and 2).
- `native/src/emit/hook_launcher.rs`, `gate-sdk/lib/gate.sh`, `gate-sdk/bin/run-gates.ps1` and `native/src/emit/front_end_parity.rs` (delta 3).
- `native/src/emit/run_gate_tests.rs` and `native/src/emit/run_config_variant.rs` (delta 4).
- `.workflow/release-declarations.md`, under Knob changes a bullet ``- `GATE_SDK_KNOB_OVERLAYS` — new`` (deltas 1 and 2).
- `docs/gate-sdk/SPEC.md` and `docs/installer/SPEC.md`, the generated mirrors (all deltas).

## Retired spellings

- None — the change adds a name and renames or removes none.

## Definition of Done

- [ ] **Causal completeness:** every point of canon-kit/SPEC.md §The causal-completeness check holds for each new state, event, interface and obligation.
- [ ] **Instruction surfaces: instruction only:** the note and the refusal name the switch, the path and the values, and carry no grounds.
- [ ] **Merged with no information lost:** precedence item 2 and the environment-only rosters read as one document with the switch in them.
- [ ] **Amendment deleted:** this file is removed on merge (`ls gate-sdk/SPEC-*.md`).
- [ ] **Removals propagated:** `## Retired spellings` holds.
- [ ] **Entry moved:** `knob-overlay-off-switch` moves to Done before the drain stage.
- [ ] **Gaps filed:** cross-component gaps discovered during the work are filed as debt tasks. A causal gap found at build time is resolved in that session, not deferred.
