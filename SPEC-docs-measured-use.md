# SPEC amendment: fewer words before a right answer

Amends **drift-kit/SPEC.md** §The docs reader measure and the pages under **docs/**, for queue entry `docs-measured-use`, so that a reader who starts at the front page reaches a right answer after fewer words, and a round shows whether that happened.

**Stage decisions:**

- **The measure is one question for each reader** (lead decision, 2026-12-27). Its questions, keys, prompt and rule for a gain are scripts/docs-reader-questions.md §The one-question round, committed before the first counted reader. No question, key or number there changes now.
- **The first figure is taken**, in `.workflow/docs-reader-record.txt` under the round `first`: 20 of 24 right, and these costs for the open eight.

  | Question | Right of 2 | Mean words read | Cost by the rule |
  | --- | --- | --- | --- |
  | q49 | 2 | 2,263 | 2,263 |
  | q50 | 2 | 3,551 | 3,551 |
  | q51 | 2 | 3,551 | 3,551 |
  | q52 | 2 | 2,543 | 2,543 |
  | q53 | 0 | 4,071 | 40,000 |
  | q54 | 0 | 10,850 | 40,000 |
  | q55 | 2 | 5,482 | 5,482 |
  | q56 | 2 | 9,906 | 9,906 |

- **What the readers paid for.** Each opened the front page, 735 words, then mostly the install page, 1,528, and the maintenance page, 1,288, whole, for a paragraph of either. A question about running checks led on through the kit pages to a README of 1,398 words. No page answers q54, and none says outright what q55 and q56 ask.
- **q53's key is too narrow.** Both readers gave `--only <check>` without `--run`, which works and is what the pages document. Both stand as wrong, since the rule lets no key change after a reader ran. A page that taught the key's spelling would turn that defect into a gain, so the pages keep `--only <check>` as the one spelling (delta 2), and the second round also reports its result with those answers counted right (lead decision, 2026-12-27).
- **The plan's author wrote the held-back questions.** The plan therefore rests on the table above and the pages' own structure, and whoever edits the pages has not seen the four.

## What changes

### (1) The maintenance and install pages are split by task {design-bearing} {user-facing: operator direction, 2026-12-25, fewest words, readable, split into sub-pages, never repeating each other}

Four new pages, each a nav child of the install page. Text moves and is shortened, and none is copied. Every word limit is a ceiling by `wc -w`.

| Page | Takes | Words |
| --- | --- | --- |
| `docs/profiles.md`, *Profiles* | from the install page: *Choosing a profile* with the kit and gate selection and `--dry-run`, and *On a project that does not adopt it* | 420 |
| `docs/running-checks.md`, *Running checks* | from the maintenance page: *What a commit checks* and *Failing and inert checks*; from the install page: *The git hooks*; and delta 2 | 500 |
| `docs/upgrade.md`, *Upgrading* | from the maintenance page: *Upgrading*, with the release-channel line and the `subject: upgrade` claim | 480 |
| `docs/uninstall.md`, *Uninstalling* | from the maintenance page: the uninstall paragraph and the removal of one kit | 230 |
| `docs/install.md` | keeps the routes, their blocks and *Prove it on your tree* | 950 |
| `docs/maintenance.md` | keeps the verbs, one line each, the CI check, what an install leaves to you and *Changing a setting* | 520 |

The uninstalling page keeps what the uninstall paragraph says of the files left behind: an agent file that stood before the install stays with `init`'s block taken out, and a settings file holding lines of your own stays, its `init` lines for you to delete. No published release does either yet, so both carry the words docs/page-authoring.md gives for unreleased behavior.

The install page keeps its headings *Choosing a profile* and *The git hooks*, each over one line that links the new page, since `install.html#choosing-a-profile` is printed in released packages. Every other inbound link moves to the page that took the text.

### (2) The pages say what no page said {design-bearing} {user-facing: operator direction, 2026-12-25, docs serve use}

`docs/running-checks.md` states, each once and each shown on the published release before it is written:

- how to run one check and how to run them all, with `./scripts/checkwright-gates --only <check>` as the one spelling for one;
- that a check reads all the files it covers, as they are on disk, and takes no option to read only your change, bar the checks whose subject is a change, such as `check-gate-tamper`; and what to do with old findings: fix them, or exclude the path where the check has a setting for it;
- that a commit and a full run contact no server, and which commands do;
- that linked worktrees of a clone share its hooks, and what a new clone runs;
- where the gate binary is kept out of git, how a fresh clone gets it. That fact moves here from `installer/README.md`, which links it.

`docs/authoring-gates.md` opens with the steps for a first shell gate, moved from gate-sdk/README.md §Quick start, which links them.

### (3) The front page sends a reader to one page {design-bearing} {user-facing: operator direction, 2026-12-25, docs serve use, not design}

`docs/index.md` is at most 450 words. It keeps the product statement, whom it is for in one sentence, the try and install lines and the `demo-proof` block, cut to the lines that show the refusal. After the install lines comes one list by task, which links the profiles, running, writing, upgrading, uninstalling, maintenance, requirements and kit pages, each named by what a reader does there. The essays about the design are one line of links at the end. No other section stays.

**The pages together do not grow:** `docs/index.md`, `docs/install.md`, `docs/maintenance.md` and the four new pages hold no more than 3,551 words, what the first three held when the first figure was taken.

### (4) The kit's measure gains the one-question form {design-bearing} {user-facing: lead decision, 2026-12-27, one question for each reader}

drift-kit/SPEC.md §The docs reader measure, after the paragraph on one reader for the whole set (**Not yet applied**):

> **Or each reader answers one question.** A reader of the whole set opens nearly every page, so its words do not say how hard one answer was to find. Here a reader starts at the front page alone, gets one question and stops once it can answer. The two rounds are compared with each other, so no no-docs arm runs. The rule for a gain is written before the first reader and prices a wrong or missing answer at the reading limit, so giving up early never reads as a gain. Its record keeps the set line and the notes below, and takes one line for each reader:
>
> ```
> <date> <round> <question> <reader> verdict=<letter> words=<n> pages=<n>
> ```
>
> A key is tried against every form the pages and the tool accept before the first reader, since a key that omits one scores a true answer wrong.

`templates/docs-reader.md` gains the same form as steps, with its cost: two readers for each question in each round and two scorers. Its step 2 rule against a question the tool's own help answers holds for the whole-set form alone. The template is rewritten to hold both and does not grow past its ratchet.

### (5) The second round {mechanical}

It runs once deltas 1 to 3 are committed, in a session that did not edit the pages, by scripts/docs-reader-questions.md §The one-question round.

- Before its first reader, `git diff` from the commit that fixed the rule shows no change to `CLAUDE.md`, `.claude/agents/docs-reader.md`, `scripts/carried-rules.md` or `CONTEXT_KIT_CARRY_ROLES`, and `--emit guard-primer` prints what it printed at that commit.
- The corpus is copied afresh. No producer's launch record is live.
- After the readers, the held-back file is committed byte for byte as `scripts/docs-reader-held-one-question.md`, its SHA-256 matching the one committed.
- The result goes to the record as the rule gives it, gain or miss, with the falls of the open eight beside those of the held-back four, and what it would be with q53's `--only` answers counted right in both rounds.
- No published text says the docs got easier before a gain is recorded, and none says it after a miss. On a miss the operator's aim is filed again as an entry of its own.

## Producers and consumers

- **The four pages** — producer: the batch that edits the pages. Consumers: the nav, by their front matter; the front page's list; the second round's readers.
- **The record's one-question lines** — producer: the session that runs a round. Consumer: the rule for a gain, worked by that session. No program parses them.
- **The held-back file** — producer: the spec stage, untracked. Consumer: the second round, which publishes it.
- **No corpus narrows.** The gates that read the install pages gain the new pages, and the channel line and the pin lines stay inside their set.

## Existing sections updated

The roster was drawn from `git grep -nE '(install|maintenance)\.(md|html)'` over the tracked tree, dated posts and generated pages aside.

- `docs/index.md`, `docs/install.md`, `docs/maintenance.md` — cut and split (deltas 1 and 3).
- `docs/profiles.md`, `docs/running-checks.md`, `docs/upgrade.md`, `docs/uninstall.md` — new (deltas 1 and 2).
- `docs/authoring-gates.md` — the first gate's steps (delta 2).
- `docs/choosing.md`, `docs/manual-install.md`, `installer/README.md`, `plugin/skills/install/SKILL.md` — links moved where their text did (delta 1). The links in `docs/binary-only.md` and `docs/spec-toolkits.md` go to the CI check, which stays.
- `plugin/SPEC.md` — the page it says the install skill sends its reader to for a profile (delta 1).
- `docs/site-architecture.md` §Page subjects — the subjects `profiles`, `running-checks` and `uninstall` (delta 1).
- `gate-sdk/README.md` §Quick start, `installer/README.md` — each links what moved (delta 2).
- `installer/SPEC.md` — §The release channel's page, the install pages and the front-door pages, wherever each names the maintenance page (delta 1).
- `scripts/gate-sdk-config.knobs` — `GATE_SDK_INSTALL_DOCS` gains the new pages (delta 1).
- `scripts/check-install-pin.gate`, `scripts/check-install-platforms.gate`, `scripts/check-install-toolchain.gate`, `scripts/check-release-channel-parity.gate`, `scripts/check-front-door-verbs.gate` — the new pages in the coupling, and in the last one's surfaces (delta 1).
- `drift-kit/SPEC.md` §The docs reader measure, `drift-kit/templates/docs-reader.md` — the one-question form (delta 4).
- `scripts/docs-reader-questions.md`, `.workflow/docs-reader-record.txt` — the held-back file's name and the second round (delta 5).
- `.workflow/release-declarations.md` — the kit files that ship (deltas 2 and 4).
- The generated pages and rosters — regenerated from their sources (all deltas).

**Refused:** collapsing the long pages in place, since a reader of the file pays for every word; a page for each question, which would fit the pages to the test; and changing q53's key, which the rule forbids.

## Retired spellings

- None — no page is renamed or withdrawn, and the install page's published anchors for profiles and hooks stay.

## Definition of Done

- [ ] **Causal completeness.** Each page, line and file above has the producer and the consumer named.
- [ ] **One home.** No fact stands on two of the pages above, read side by side once.
- [ ] **Under the ceilings.** `wc -w` holds each page and their total to the figures above.
- [ ] **Every new statement shown.** Delta 2's facts were each run on the published release, or carry the words docs/page-authoring.md gives for unreleased behavior.
- [ ] **Edited blind.** Whoever edited the pages had not seen the held-back questions and opened no question file.
- [ ] **The second round is recorded** as the rule gives it, and the held-back file is published with it.
- [ ] **Instruction surfaces: instruction only.** The template states steps and rules, with grounds only where a reader would otherwise undo the step.
- [ ] **Merged with no information lost.** The kit passage lands in the section it names, and that section reads as one text.
- [ ] **Gaps filed.** A gap found while building is filed, never noted in passing.
- [ ] **Amendment deleted.** This file is deleted in the merge commit: `ls SPEC-*.md` lists it no longer.
- [ ] **Entry moved.** `docs-measured-use` is moved to Done in a stage before the drain stage.
