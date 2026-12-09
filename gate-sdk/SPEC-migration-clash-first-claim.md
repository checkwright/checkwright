# SPEC amendment: migration-clash-first-claim

Pairs `migration-clash-first-claim`. gate-sdk/SPEC.md §check-migration-guard's **No clash** reds every branch adding a migration number another unmerged ref adds, so two branches claiming one number both red. An adopter's own migration lint reds only the later claim by author time. This amendment makes the clash policy a consumer-selectable set: `both`, today's behavior and the default, or `first-by-author-time`, under which the earlier claim passes and the later one reds.

**Direction (the entry's deliverable, scope, not a ruling):** a selectable clash policy per Policy-as-choice, `both` the default and `first-by-author-time`, with its knob, the author-time read and its tie rule stated, and a fixture pair per policy. **The set's `off`** is the existing `GATE_SDK_MIGRATION_REFS=none`, which turns the clash check off; no third value restates it.

**What the tree does today**, each bullet with the probe that settles it:

- `judge` in `native/src/gates/migration_guard.rs` pushes one `[MIGRATION-CLASH]` record per ref whose additions share a number with an added file under another name, with no order between the claimants. Probe: `git grep -n "MIGRATION-CLASH" -- native/src/gates/migration_guard.rs`.
- A ref's additions are read as names alone, by `git diff --name-only -z --no-renames --diff-filter=A <its merge base> <ref> -- <dir>`; no commit is read. Probe: `git grep -n "diff-filter=A" -- native/src/gates/migration_guard.rs`.
- `GATE_SDK_MIGRATION_UNRELATED_REFS` is the precedent scalar: a row defaulting `off` with `empty_takes_default`, a validator refusing any other value at 2 with `must be off|error (got '<v>')`, and the gate's declared knob list. Probe: `git grep -n "GATE_SDK_MIGRATION_UNRELATED_REFS" -- native/src`.
- `--base-dir` turns the clash check off, so the fixture pair cannot reach it, and the clash cases live in `check-migration-guard.test.sh`. Probe: `git grep -n "base-dir" -- gate-sdk/SPEC.md | grep -i clash`.

## What changes

### (1) The knob {mechanical} {user-facing: the entry's deliverable, a `GATE_SDK_MIGRATION_CLASH_POLICY` knob defaulting to `both`}

**Not yet applied.** gate-sdk/SPEC.md §Layout and configuration gains, after the `GATE_SDK_MIGRATION_UNRELATED_REFS` bullet:

> - `GATE_SDK_MIGRATION_CLASH_POLICY` (default `both`): which claimant of a shared migration number that member reds, `both` every one, `first-by-author-time` all but the earliest by author time (see there); empty takes the default. Any other value refuses at exit 2.

The row is a scalar at `both` with `empty_takes_default`, validated as `GATE_SDK_MIGRATION_UNRELATED_REFS` is, with `must be both|first-by-author-time (got '<v>')`, and the gate's declared knob list gains it.

### (2) The first-claim policy {design-bearing} {user-facing: the entry's deliverable, the earlier claim of a number passes under `first-by-author-time`}

**Not yet applied.** gate-sdk/SPEC.md §check-migration-guard, after the **No clash** bullet and before the precedence paragraph, gains:

> **The clash policy** is `GATE_SDK_MIGRATION_CLASH_POLICY`. Under `both`, **No clash** reds every added file it finds, so both claimants of a number red. Under `first-by-author-time`, an added file reds against a ref only where that ref claimed the number first:
>
> - **A claim's time** is the least author time, in whole seconds, of a commit adding a file at that number under the claimant's name. For this branch it is read over `<merge base>..HEAD` for the added file's path, with `git log --no-renames --diff-filter=A --format=%at`. An addition no commit holds yet, an uncommitted file, has no time and is later than every committed claim. For a ref it is read over `<its merge base with the base ref>..<ref>` for each of its files at that number under another name, and the earliest counts.
> - **The earlier claim wins.** The added file reds, with the record **No clash** prints, only where the ref's claim time is strictly before this branch's. The ref claiming later passes this branch's file, and its own run reds it.
> - **A tie reds both**, as under `both`. Two claims in the same second have no order both sides read alike, and a tie broken by ref name would turn on a name the detached or renamed side does not hold.
>
> The clean line names a non-default policy after the refs read, `; clash policy first-by-author-time`. A file the policy passes is clean: nothing about it prints.
>
> - **Why author time.** It is the time the claim was written, and a rebase, a cherry-pick and an amend keep it, so a branch rebased onto its base keeps its place in line, where committer time would hand the number to whichever branch rebased last.
> - **Why per ref and not per number.** Each ref is read against this branch alone, so the record set is the same function of two claims whichever side runs the gate, and two branches judging each other agree on which one reds.

The precedence paragraph is unchanged: a file **Order** or **No duplicate** reds never reaches **No clash**, under either policy.

The honest limit gains: an author time is the writer's own clock and a `--date` or `rebase --ignore-date` moves it, so under `first-by-author-time` a skewed clock or a re-dated commit can hand a number to the later writer. The per-claim read spawns one `git log` per clashing number per side, a cost that grows with the clashes found, never with the history.

`judge` takes the policy and, for each clash it finds, the two claim times; the ref side's read joins `ref_additions`' per-ref loop, and this branch's is read once per clashing path.

### (3) The cases {mechanical}

**Not yet applied.** The pair cannot reach the clash check (`--base-dir` turns it off), so the per-policy cases ride `check-migration-guard.test.sh`, which already drives the clash in sandbox repositories. This is the deliverable's "fixture pair per policy" met where the check is reachable: a fixture pair the injection cannot red holds nothing. The test gains, each with commits at set author times (`GIT_AUTHOR_DATE`):

- under `both`, the existing clash case, unchanged;
- under `first-by-author-time`: this branch earlier than the sibling, clean; the sibling earlier, red with the `both` record; a tie in the same second, red; an uncommitted addition against a committed sibling, red; a sibling with two files at the number, the earlier of them read;
- the clean line's policy clause, and an unknown value at 2 naming the knob.

`migration_guard.rs`' unit tests hold `judge` over each ordering with the times given, beside the existing clash test. gate-sdk/SPEC.md §check-migration-guard's case list gains the bullet: "the clash under each policy: earlier, later, tied and uncommitted claims under `first-by-author-time`, and its unknown value at 2".

## Producers and consumers

- **`GATE_SDK_MIGRATION_CLASH_POLICY`.** Producer: the consumer's knob file, or the row's default `both`. Consumers: the gate's `judge`; the knob table's validator; `--emit knob-roster`, through the declared knob list.
- **A claim time.** Producer: `git log --format=%at` over each side's range, read by the gate. Consumer: the policy's comparison alone; no record prints it.
- **Point 2, roster-holding readers.** The knob table, the gate's declared knob list and gate-sdk/SPEC.md §Layout and configuration's knob bullets. Probe: `git grep -n "GATE_SDK_MIGRATION_UNRELATED_REFS" -- native/src gate-sdk/SPEC.md`.
- **Point 5, narrowing.** None at the default: `both` reds what it reds today. `first-by-author-time` narrows the reds to the later claimant, the consumer's own selection.

## Existing sections updated

Roster probe: `git grep -l "GATE_SDK_MIGRATION_UNRELATED_REFS\|MIGRATION-CLASH" -- . ':!TASK-QUEUE.md' ':!.workflow' ':!docs/posts' ':!CHANGELOG.md'`.

- `gate-sdk/SPEC.md` §Layout and configuration — the knob bullet (delta 1).
- `gate-sdk/SPEC.md` §check-migration-guard — the clash policy, its honest limit and the case bullet (deltas 2 and 3).
- `native/src/knobs/gate_sdk.rs` — the row, its validation and its tests (delta 1).
- `native/src/gates/mod.rs` — the gate's declared knob list (delta 1).
- `native/src/gates/migration_guard.rs` — the policy read, the claim times and the unit tests (deltas 2 and 3).
- `gate-sdk/gate-tests/check-migration-guard.test.sh` — the per-policy cases (delta 3).
- `.workflow/release-declarations.md`, Knob changes: `GATE_SDK_MIGRATION_CLASH_POLICY` — new, default `both`. Problem: two branches claiming one migration number both red. Probe: none decides it, since the default keeps the verdicts (delta 1).
- `docs/gate-sdk/SPEC.md` — the generated mirror (all deltas).
- `docs/llms-full.txt` — the generated projection, regenerated with `--emit llms --write` (deltas 1 and 2).

## Retired spellings

- None — the policy is added beside **No clash**, whose rule and record stand as the `both` policy.

## Definition of Done

- [ ] **Causal completeness** — every point of canon-kit/SPEC.md §The causal-completeness check holds for each new state, event, interface and obligation.
- [ ] **Instruction surfaces: instruction only** — the knob bullet states its values and default alone, and the gate's `help:` lines are unchanged.
- [ ] **Merged with no information lost** — the policy, its tie rule and its grounds are stated once, in §check-migration-guard.
- [ ] **Amendment deleted** — this file removed on merge (`ls gate-sdk/SPEC-*.md`).
- [ ] **Removals propagated** — `## Retired spellings` holds, and `check-amendment-retired-spelling` runs green.
- [ ] **Entry moved** — `migration-clash-first-claim` moves to Done before the drain stage.
- [ ] **Gaps filed** — cross-component gaps discovered during the work filed as debt tasks (a build-time causal gap is resolved that session, not deferred).
