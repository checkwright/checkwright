# SPEC amendment: commit-msg-range-scan

Pairs `commit-msg-range-scan`. `check-commit-msg` and `check-commit-subject` each judge one prospective message, the `commit-msg` hook's file. So a consumer that places no hooks never runs either gate, and a message a rebase or cherry-pick rewrites never meets the hook. This amendment gives both gates a **range mode**, `--range <range>`, which judges the message of every commit in a git revision range with the exit contract of the hook mode and the output contract narrowed to what a CI log may publish (the records and the rewrite help below). Its records name the commit and the line, never the line's text, because a range is judged where a CI log publishes it. This repo binds the mode in its gates job over each push's commits.

**What the tree does today**, each bullet with the probe that settled it:

- `check-commit-msg` takes one message-file argument, and a no-argument run is a clean skip whose clean line says the hook surface is not a whole-tree target. The section defers the history-scan backstop to the hosted-attestation rung (gate-sdk/SPEC.md §check-commit-msg, the edges paragraph).
- A finding prints `<file>:<line>:<line text>` for each matching line, then the help and the shared re-issue remedy (`native/src/gates/commit_msg.rs`, the hits block).
- `check-commit-subject` has the same edges, and its roster is `GATE_SDK_COMMIT_TYPES` (gate-sdk/SPEC.md §check-commit-subject).
- A finding that reads a private list never prints a term, a line holding one or the list's contents, because a verdict is published wherever a CI log is. A record that must tell two entries apart prints the entry's position (gate-sdk/SPEC.md §The deny-term list).
- This repo's `gates` job checks out with `fetch-depth: 0` on `push` and `pull_request` (`grep -n 'fetch-depth' .github/workflows/gates.yml`).

## What changes

### (1) The range mode {design-bearing} {user-facing: the entry's adopter ask as the lead relayed it, 2026-12-01 — a range mode on both gates, output and exit contracts unchanged, each record keeping the no-echo rule in a CI log}

**Not yet applied** — gate-sdk/SPEC.md §check-commit-msg gains a paragraph after its edges paragraph, and §check-commit-subject points to it:

> **`--range <range>` judges every commit message in a revision range.** The value is one argument handed to `git rev-list --reverse`, so `<base>..<head>`, a single commit and every other rev-list range spelling work. A value opening `-` is refused at exit 2, so it can never be read as a rev-list option. A range git cannot resolve is refused at exit 2, naming it. Each commit's message is its stored message, `git log -1 --format=%B <commit>`, and is judged by the gate's own rule as a message file would be. The patterns are resolved as for a message file, and so is the roster. An empty range is a clean skip, `(not applicable: 0 commits in <range>)`. The form is `--range <range> [<pattern-file>…]` after the gate's own name, run through the one-gate form `bash gate-sdk/bin/run-gates.sh --only <gate> -- --range <range>`, so each gate is one invocation and a positional beyond the range is a pattern file as the hook mode's is.
>
> - **A record names the commit and the line, never the text.** `check-commit-msg` prints `<short-sha>:<line>: pattern <position>`, where `<position>` is the matching pattern's 1-based ordinal among the live patterns of the pattern files in knob order. `check-commit-subject` prints `<short-sha>: the subject does not parse as <type>(<scope>)?!?: <summary>`. Its help names `GATE_SDK_COMMIT_TYPES`, never the subject. The hook mode keeps printing the line: its reader is the author at their own terminal.
> - **Its help names the rewrite, not the re-issue.** These commits already exist, so the hook mode's re-issue remedy does not apply. The help says: reword each named commit before it is pushed (`git rebase -i <base>`), and for a commit already pushed, follow the repository's own history-rewrite process.
> - **The exit contract is the gate's own:** 0 clean, 1 a finding in any commit, 2 a refused argument, a refused range or a missing required pattern file, 3 an unreadable file or a git that cannot run.

The edges paragraph's deferral sentence re-phrases. A no-argument run is still a clean skip, since the whole-tree battery names no message. The range mode is the history scan, over whatever range its caller names, a push's commits among them. What stays deferred to the hosted-attestation rung is only a scan the consumer does not run.

### (2) This repo's binding {design-bearing}

**Not yet applied** — `.github/workflows/gates.yml`'s `gates` job gains a step after the battery. On a `push` whose `github.event.before` is not all zeros, it runs both gates with `--range ${{ github.event.before }}..${{ github.sha }}`. On a `pull_request`, it runs them with `--range ${{ github.event.pull_request.base.sha }}..${{ github.event.pull_request.head.sha }}`. A branch's first push names no base and skips the step. The job's `fetch-depth: 0` already holds the range's objects.

### (3) The cases {design-bearing}

**Not yet applied** — `gate-tests/commit-msg-range.test.sh` builds a scratch repository of three commits. One message carries a pattern from a fixture pattern file, and one subject does not parse.

- `check-commit-msg --range <root>..HEAD` exits 1 with one record naming that commit, its line and the pattern's position. Its stdout does not contain the matched text.
- `check-commit-subject --range` exits 1 naming the other commit.
- A clean range exits 0, an empty range exits 0 with the not-applicable line, `--range -x` and an unresolvable range exit 2.

These are the entry's per-gate fixture cases, carried by a scenario because a fixture tree cannot hold a repository's history. Each gate's unit tests hold the record format. The `good/` and `bad/` pairs keep their message-file form.

## Producers and consumers

- **`--range`.** Producer: the caller, here the workflow step (delta 2). Consumers: both gates' range arms (delta 1).
- **The range records.** Producer: both gates (delta 1). Consumer: the CI log's reader. The one-gate form is a `--run`, so `--json` and the SARIF file reach it as for any `--only` run.
- **Point 2, roster-holding readers.** The surfaces that state what the commit-message gates cover, and the workflow (all deltas). Roster probe: `git grep -n -e 'history-scan backstop' -e 'hosted-attestation rung' -- gate-sdk/SPEC.md; git grep -n -e 'check-commit-msg' -- .github/workflows`.
- **Point 5, narrowing.** None: the hook mode and the no-argument skip are unchanged.
- **Point 6, every member.** The mode covers the two `commit-msg`-tier gates that judge a message alone. `check-stamp-subject` and `check-dispatch-entry` are also `commit-msg`-tier but judge the message against staged state a past commit lacks, so they are left out. `commit-msg-width-knob`'s bounds ride the subject gate's rule, so the range mode judges them too (gate-sdk/SPEC-commit-msg-width-knob.md).

## Existing sections updated

Roster probe: as point 2, over the tracked tree.

- `gate-sdk/SPEC.md` §check-commit-msg — the range paragraph and the re-phrased deferral (delta 1).
- `gate-sdk/SPEC.md` §check-commit-subject — the pointer to the range mode, and its "refusal ends with the shared re-issue remedy" sentence and §check-commit-msg's re-issue remedy paragraph, each scoped to the hook mode (delta 1).
- `native/src/gates/commit_msg.rs`, `native/src/gates/commit_subject.rs` — the arm, the records and the unit tests (deltas 1 and 3).
- `.github/workflows/gates.yml` — the range step (delta 2).
- `gate-sdk/gate-tests/commit-msg-range.test.sh` — the scenario (delta 3).
- `docs/gate-sdk/SPEC.md` — the generated mirror (delta 1).

## Retired spellings

- `the history-scan backstop is deferred to the hosted-attestation rung` — the deferral sentence, re-phrased (delta 1).

## Definition of Done

- [ ] **Causal completeness** — every point of canon-kit/SPEC.md §The causal-completeness check holds for each new state, event, interface and obligation.
- [ ] **Instruction surfaces: instruction only** — the range help names the rewrite, never the grounds.
- [ ] **Merged with no information lost** — each addition re-phrases the canonical-spec text it refines rather than appending to it.
- [ ] **Amendment deleted** — this file removed on merge (`ls SPEC-*.md`).
- [ ] **Removals propagated** — `## Retired spellings` holds.
- [ ] **Deployed and run** — the build-end push's `gates` job runs the range step over that push's commits, green.
- [ ] **Entry moved** — `commit-msg-range-scan` moves to Done before the drain stage.
- [ ] **Gaps filed** — cross-component gaps discovered during the work filed as debt tasks (a build-time causal gap is resolved that session, not deferred).
