# SPEC amendment: stage-map-refusal

Pairs `stage-map-unknown-refusal`. `DOCTRINE_KIT_STAGE_MAP` accepts a mapped stage that no doctrine trailer names. So a misspelled `code=biuld` passes every gate, and the phase silently gets no craft-rule pointer. This amendment refuses such an entry at exit 2. The known stages are derived from the doctrine file's own `*Stages:*` trailers, so doctrine-kit still reads no other kit's stage config.

**What the tree does today**, each bullet with the probe that settled it:

- A mapped stage no trailer names passes. Probe, run this session: a local overlay holding `DOCTRINE_KIT_STAGE_MAP[] = code=biuld` makes `--emit stage-rules code` print nothing at exit 0, and `--run` passes every gate. The same overlay holding `code=build` prints the build pointers.
- The kit's table validator parses the entry grammar alone, through `stage_rules::parse_map`, and sees knob values, not files. Probe: `native/src/knobs/doctrine_kit.rs`, `fn validate`.
- The validator runs once per process per kit, at the kit's first resolution, so it runs wherever doctrine-kit's knobs load. Probe: `grep -n "fn validated" native/src/knobs/mod.rs`, and its comment.
- The trailer reader is `stage_rules::stages_trailer`, and `*Stages:* —` routes a rule to no stage. Probe: doctrine-kit/SPEC.md §stage-rules, *The tag grammar*.
- The kit's own doctrine names five stage tokens: `build`, `close`, `scope`, `spec` and `validate`. Probe: `grep -o "\*Stages:\*[^.]*" doctrine-kit/DOCTRINE.md`, its tokens counted.
- A unit test pins a mapped unknown stage to empty output. Probe: `grep -n "ship=deploy" native/src/emit/stage_rules.rs`.

## What changes

### (1) The refusal {design-bearing} {user-facing: the entry's deliverable, a mapped stage outside the doctrine file's trailer tokens refused at exit 2 wherever the knob file loads}

**Not yet applied** — doctrine-kit/SPEC.md §stage-rules' bullet *Stage names stay unvalidated* is replaced:

> - **A mapped stage must be one a trailer names.** The known stages are every token that the doctrine file's `*Stages:*` trailers name under `## Engineering-craft rules`, with `—` excluded. They are derived on each read and never configured. The kit's table validator reads the file `DOCTRINE_KIT_DOCTRINE_FILE` names and refuses at exit 2 an entry mapping a stage outside that set. The refusal names the entry by its index and the known stages, as a malformed entry is named. Because the validator runs at the kit's first resolution, a typo stops every arm and gate that loads the kit's knobs, so `--run` reds on it. A doctrine file that is missing or has no craft section skips the check, since the arm reading it owns that failure. The emitter given a `[doctrine-file]` positional checks the map again against that file, because the positional is what the emitter reads.
>   - **Why derived and not configured.** A list of stages kept beside the trailers would be a second copy, drifting at each re-vendor. The trailers are the routing, so they are the vocabulary. doctrine-kit still reads nothing of lifecycle-kit, which assertion D's ground requires.
>   - **Why a stage no rule routes to is refused.** Mapping a phase to such a stage yields no pointer, which is the silent loss the refusal exists to catch, whether the name is misspelled or merely unrouted. A consumer whose doctrine routes a rule to a new stage adds that stage to the rule's trailer, and the map then accepts it.

The emitter paragraph's sentence *An unknown stage name yields empty output* keeps its meaning for a phase the map does not name, which still stands for itself.

### (2) The tests {mechanical} {user-facing: the entry's deliverable, a red case and a fixture}

**Not yet applied** — the tests are:

- **`doctrine-kit/gate-tests/stage-rules-map.test.sh`** gains a red case: a sandbox knob file mapping `implement=biuld` refuses `--emit stage-rules implement DOCTRINE.md` at exit 2, naming the entry and the known stages.
- **`doctrine-kit/gate-tests/check-doctrine-registration.test.sh`** gains a red case: the gate run with that knob file over its `good/` fixture tree refuses at exit 2. This holds the battery's half.
- **In `native/src/emit/stage_rules.rs`**, the unit test pinning `ship=deploy` to empty output becomes a refusal test over the known-stage check. A mapped stage named only by a `*Stages:* —` rule is refused.

### (3) The release declaration {mechanical}

**Not yet applied** — the build commit that lands the refusal appends one Behavior changes bullet to `.workflow/release-declarations.md`, since the build stage is that surface's producer (gate-sdk/SPEC.md §upgrade-smoke). Its lead token is bolded and its prose says a mapped stage that no doctrine rule routes to, `align` included, now refuses at exit 2 where `DOCTRINE_KIT_STAGE_MAP` loads, cleared by mapping the phase to a stage a `*Stages:*` trailer names or by adding that stage to a rule's trailer.

## Producers and consumers

- **The known stages.** Producer: the doctrine file's trailers, read by `stage_rules::stages_trailer`. Consumers: the table validator and the emitter's positional check (delta 1), through one function in `native/src/emit/stage_rules.rs` beside `parse_map`.
- **The refusal.** Producer: the validator. Consumers: every arm and gate resolving doctrine-kit's knobs, which exit 2. context-kit's session-context hook reports the emitter's non-zero exit as its one warning line (context-kit/SPEC.md §The session-context hook), so a session brief names the refusal rather than dropping the block.
- **Point 2, roster-holding readers.** None hold the stage set. It is derived on each read. Probe: `git grep -n "STAGE_MAP" -- native/src doctrine-kit` over the crate and the kit.
- **Point 5, narrowing.** A new red condition: a map entry naming a stage no trailer names, which passed before. This repository maps nothing. Probe: `./native/target/release/checkwright-gates --emit knob-values DOCTRINE_KIT_STAGE_MAP` prints an empty value.
- **Fields.** Each mapped stage token, read by the check, and the trailer tokens, read from the doctrine file.

## Existing sections updated

Roster probe: `git grep -n -i -e "unvalidated" -e "yields no pointer" -- '*.md' ':!docs' ':!TASK-QUEUE.md'` over the tracked tree.

- `doctrine-kit/SPEC.md` §stage-rules — the replaced bullet (delta 1).
- `doctrine-kit/gate-tests/stage-rules-map.test.sh`, `doctrine-kit/gate-tests/check-doctrine-registration.test.sh` and `native/src/emit/stage_rules.rs` unit tests (delta 2).
- `.workflow/release-declarations.md` — the Behavior bullet, appended by the landing build (delta 3).
- `docs/doctrine-kit/SPEC.md` — the generated mirror (all deltas).

## Retired spellings

- `Stage names stay unvalidated` — the bullet is replaced (delta 1).

## Definition of Done

- [ ] **Causal completeness** — every point of canon-kit/SPEC.md §The causal-completeness check holds for each new state, event, interface and obligation.
- [ ] **Instruction surfaces: instruction only** — the refusal names the entry and the known stages and carries no grounds.
- [ ] **Merged with no information lost** — the bullet is replaced in place.
- [ ] **Amendment deleted** — this file removed on merge (`ls doctrine-kit/SPEC-*.md`).
- [ ] **Removals propagated** — `## Retired spellings` holds.
- [ ] **Entry moved** — `stage-map-unknown-refusal` moves to Done before the drain stage.
- [ ] **Gaps filed** — cross-component gaps discovered during the work filed as debt tasks (a build-time causal gap is resolved that session, not deferred).
