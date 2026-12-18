# SPEC amendment — check-member-command runs one shared build before its members

Amends `gate-sdk/SPEC.md` §check-member-command for queue entry `member-command-workspace-build`. The gate runs the consumer's command once per member, and a command that builds pays a build per member, about seven for a seven-crate workspace in a pre-CI battery. An adopter deferred registering the gate for that cost.

**A once-run build command, not a single workspace build (stage decision, not a ruling).** The entry offers two forms. Checking every member against one unified build would remove what the gate checks: a build that unifies its members' settings hides a member that works only beside a sibling. And a knob naming a target directory would put one toolchain's vocabulary in a kit gate that names none. So the gate gains a command it runs once, before the members, from the toplevel. The consumer points it at the shared build, and each member's command then reads what that build left and builds only where its own settings differ.

Refused:

- *Running members in parallel.* A toolchain that locks its build directory serializes them anyway, and one that does not would race on it.
- *Appending every member path to one run.* A red would no longer name its member, which is the gate's finding.

## What changes

### (1) `GATE_SDK_MEMBER_BUILD_CMD` {design-bearing} {user-facing: an adopter's member battery may build once and check each member against that build}

`gate-sdk/SPEC.md` §check-member-command gains a bullet before **The spawn** (**Not yet applied**):

> - **The shared build.** `GATE_SDK_MEMBER_BUILD_CMD` is a command knob, empty by default. Set, it runs once from the toplevel before the first member, its argv split as every command knob is, with no path appended, under the same bound and the same kill. Its non-zero exit or timeout is one finding, `member build failed: (exit <n>|timed out after <n>s)`, with its last 20 stderr lines and a `help:` line naming the command, and no member runs after it. A spawn failure is exit 3. It is read only where `GATE_SDK_MEMBER_CMD` is set, so the gate stays dormant without the member command.

The section's knob list gains `GATE_SDK_MEMBER_BUILD_CMD`. Its honest limit gains (**Not yet applied**):

> The shared build saves only what the members' own settings leave unchanged: a member whose command builds with settings of its own still pays for the difference.

The command knob is no couple, as `GATE_SDK_MEMBER_CMD` is none (§The `# graph:` manifest).

## Producers and consumers

- **Producers:** the consumer, who sets the knob in its tracked knob layer.
- **Consumers:** the gate, which runs it before the members; `--emit knob-roster`, `--emit hook-knobs` and the docs knob tables, which list it from the table.
- **Red on narrowing:** none. The knob defaults empty, and a tree that leaves it so runs as before.
- **Release surface:** `.workflow/release-declarations.md` gains one `added` bullet naming the knob.

## Existing sections updated

The roster is from `git grep -n -E "GATE_SDK_MEMBER_(CMD|GLOB|TIMEOUT)"` over the tracked tree outside `docs/posts`.

- `gate-sdk/SPEC.md` §check-member-command and §Layout and configuration's knob list, where the member knobs are listed — delta 1.
- `native/src/knobs/gate_sdk.rs` — delta 1, the row beside `GATE_SDK_MEMBER_CMD`.
- `gate-sdk/SPEC.md` §The non-gate arm, the two passages naming the consumer commands gates spawn (the arm-roster paragraph and the *Changeable by a consumer's delegation knob or a gate's command knob* bullet) — delta 1, `check-member-command` spawning whatever either of its command knobs names.
- `native/src/gates/member_command.rs` — delta 1, the run and its finding, held by its unit test.
- `native/src/gates/mod.rs` — delta 1, the gate's registry row: its declared knobs and its spawn roster gain the knob.
- `gate-sdk/gate-tests/check-member-command/good/` — delta 1, its knob file setting a shared build its members read; the failing build is held by the module's unit test, as the dormant and refused arms are.
- `.workflow/release-declarations.md` — delta 1.
- `docs/gate-sdk/SPEC.md` and `docs/llms-full.txt` — delta 1, regenerated.

## Retired spellings

- None — a knob is added and nothing is renamed.

## Definition of Done

- [ ] Delta 1 merged with no information lost.
- [ ] The registry's declared-knob test and the spawn-roster test stay green with the knob added.
- [ ] Tests hold the build run once before every member, its failure as the one finding with no member run, its timeout, and the knob ignored while the member command is empty.
- [ ] Battery and the gate-sdk suite green.
- [ ] No SPEC carries a date, a version history or this unit's slug, and no kit file names a toolchain's build directory.
- [ ] Markers gone, amendment deleted, gaps filed.
