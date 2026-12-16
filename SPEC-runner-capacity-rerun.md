# SPEC amendment — a release-day leg no runner acquired is re-run, never read as a failure

The queue entry `release-runner-capacity-cancel` asks whether the advisory read tells a runner shortage from a failure, and whether `publish`'s arm64 build leg retries one by itself. This amendment answers with one written rule and refuses the mechanism. The component is the release runbook, `RELEASING.md`, which no kit owns.

**What the host already offers is enough (stage decision, not a ruling).** Read off the job records of three release-day runs, a leg no hosted runner acquired concludes `cancelled`, holds no step and names no runner. No leg that started has that shape. `gh run rerun <run-id> --failed` re-runs exactly those legs and the jobs that depend on them, and keeps every other job's result. One of the three runs needed it three times before its macOS arm64 legs all ran, so one retry would not have closed it.

- **An automatic retry was refused.** A job cannot retry its own acquisition, since no step of it ran. The retry is therefore a second workflow holding `actions: write`, started by the failed run. It could be exercised only on a day the hosted pool is short, so its first real run would be on a release.
- **A read arm or script was refused.** The discriminator is one `gh` read the rule can spell, and an arm would wrap one host's API in the gate binary.
- **Another macOS arm64 label was refused.** The host publishes several, and nothing it documents gives one a capacity the others lack. That they draw on one pool is inferred.
- **A job timeout was refused.** `timeout-minutes` runs from a job's start, and the host offers no setting for the time a job waits for a runner.

The front-door rehearsal already classes such a leg as no finding. So the rule moves to the first step that meets one, and the other two places point at it.

## What changes

### (1) Step 4 owns the rule {mechanical}

`RELEASING.md` §The procedure, step *Tag the stamp commit, then drain the release declaration surface*: the sentence opening *An advisory stall is waited out or re-run there* keeps its text, and this follows it (**Not yet applied**):

> **A leg no hosted runner acquired is a stall and never a failure.** Its job concludes `cancelled` with no step run, so it says nothing about the tree. `gh run view <run-id> --json jobs --jq '.jobs[]|select(.conclusion=="cancelled" and (.steps|length)==0)|.name'` names every such leg. Once the run has concluded, `gh run rerun <run-id> --failed` re-runs them with the jobs that were skipped behind them, and keeps every other result. A re-run can meet the same shortage, so it is repeated until each leg has run. A cancelled leg that ran a step is read by its output like any red one.

### (2) Step 5 and the rehearsal point at it {mechanical}

`RELEASING.md` §The procedure, step *Watch the publish workflow — both channels*: the clause *a red channel job is fixed and the tag re-pushed, never worked around by publishing locally* gains after its sentence (**Not yet applied**):

> A build leg no runner acquired skips both channel jobs behind it. It is re-run by step 4's rule, and the tag is never re-pushed for it.

`RELEASING.md` §The front-door rehearsal, paragraph **A red leg is a finding on a published release**: its sentence on an unacquired leg re-phrases (**Not yet applied**):

> A leg no hosted runner acquired is re-run by step 4's rule ([§The procedure](#the-procedure)).

The count of four reds that are no finding stands.

## Producers and consumers

- **Producers:** the host, which writes a job's conclusion and its step list. Both fields are read above off real runs.
- **Consumers:** the closing session, at the advisory watch, the publish watch and the front-door read. No gate and no arm reads the rule.
- **Red on narrowing:** none. No roster moves, and no workflow file changes, so the mid-iteration push owes this unit nothing.
- **Honest limit:** a session that reads only a run's conclusion still sees a red. The rule tells it where to look, and nothing reds where it does not.
- **Release surface:** none, the runbook being this project's own and never vendored.

## Existing sections updated

The roster is from `git grep -n -i -E "not acquired|no hosted runner|advisory stall|rerun|re-run"` over `RELEASING.md`, `.claude/`, `.github/`, `CLAUDE.md` and `docs/*.md`.

- `RELEASING.md` §The procedure — deltas 1 and 2.
- `RELEASING.md` §The front-door rehearsal — delta 2.

## Retired spellings

- None — the rule is added, and the one re-phrased sentence names no identifier.

## Definition of Done

- [ ] Deltas 1 and 2 merged into `RELEASING.md` with no information lost.
- [ ] The spelled `gh run view` read is run once against a concluded run and prints leg names or nothing.
- [ ] `RELEASING.md` carries instruction only: no dated stamp, run id or refused alternative from this file.
- [ ] Markers gone, amendment deleted, battery green, gaps filed.
