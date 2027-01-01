# SPEC amendment: docs-problem-examples

An evaluator reads what each kit is, and seldom which of their own problems it answers. After this change the kit list states each problem, and each kit's page opens on an example of it. The pages lose words on the way.

**The seam.** The page shape and its words are this site's, in docs/page-authoring.md. The check that holds the examples is canon-kit's `check-measured-claim`, as it ships, and the commands it runs are this repo's configuration. No kit gains mechanism.

## What changes

### (1) One home for the problem and one for the example

docs/kits.md holds the problem each kit answers. The kit's own page, docs/<kit>/index.md, holds the example. The kit's README holds the mechanism and links the page for the rest, since a README travels without the site. So no two of the three say the same thing. {design-bearing} {user-facing: operator direction, 2026-12-06, in the body of `docs-problem-examples`}

docs/kits.md becomes one line for each kit: the problem in the words of someone who has it, then the link. Its paragraph on where to start stays and shortens. docs/index.md and docs/choosing.md tell the product's problem and are not edited.

### (2) The kit page is replaced

Each of the 11 kit pages takes one shape, and its opening prose, *Install*, *Quick start* and *Contracts* sections go: {design-bearing} {user-facing: operator direction, 2026-12-25, in the body of `docs-problem-examples`}

- one sentence on what an agent did, naming the check or command that answers it in code;
- a `text` block of lines that program printed;
- one or two sentences on what the kit does;
- one line of links: the README's install section (*Quick start* in gate-sdk's), the SPEC and the kit list.

*Install* says the same on every page and points at the README. *Quick start* restates the README's command. The canon, evidence and doctrine READMEs run the same fence as their pages. The queue README runs its `--run-gate-tests` half, which tests `--emit queue-index`. The command on the drift page is the one delta 4 runs.

A fact that only a page states moves to the kit's README before the page drops it: context-kit's pointer to context-kit/SPEC.md §The consumer footprint, and queue-kit's line that the queue needs no credential and no network.

**Not yet applied.** docs/page-authoring.md gains one rule, after *Page length*:

> **Kit pages.** [The kit list](kits.md) states the problem each kit answers, one line for each, in the words of someone who has it. A kit's page opens on an example: one sentence on what an agent did, naming the check or command that answers it, then a `text` block of lines that program prints. One or two sentences say what the kit does, and one line links its README and SPEC. The README states the mechanism and links the page. `scripts/measured-claims.sh` runs each example's command and finds the block's lines in its output; a new kit page adds its command there.

**The bound on words.** The 12 files hold 2541 words today, by `wc -w docs/*-kit/index.md docs/gate-sdk/index.md docs/kits.md`. They end with fewer, and docs/kits.md ends no longer than its 213.

### (3) The examples

Each block is output of the built binary, run on 2027-01-01. A check runs in its own `bad/` fixture directory with the words of the case's `args` file. {design-bearing}

| Kit | The problem | The example's command |
| --- | --- | --- |
| gate-sdk | A path of your machine or a private name reaches a public repository. | `check-tree-terms` |
| lifecycle-kit | An agent closes work that was never validated. | `check-stage-entry` |
| queue-kit | An agent starts a task whose text says to wait for another. | `check-queue-prose-precondition` |
| canon-kit | A ticked task names a file that does not exist. | `check-task-path-claim` |
| guard-kit | An agent runs a command that destroys work git could have given back. | `--guard-verdict "git prune"` |
| delegation-kit | An agent weakens a check in the commit the check would have stopped. | `check-gate-tamper` |
| context-kit | The file every session loads grows, and no session sees it. | `check-surface-ratchet` |
| drift-kit | Work put off ages, and no session notices. | `--emit drift-report`, its `deferred age` line |
| evidence-kit | A failing test is written off as known, and nobody owns it. | `check-evidence-baseline` |
| site-kit | A page that reads well on GitHub is broken on the site. | `check-docs-collapsible` |
| doctrine-kit | You upgrade the delivery rules, and the agent's file still lacks the new one. | `check-doctrine-registration` |

The problems are the meaning each line carries, not its final words. A block quotes whole lines and may leave lines out. Where a line that matters runs past a screen's width, the page quotes the finding under it.

### (4) The examples are held by a check that exists

`scripts/measured-claims.sh` gains one key, `kit-examples`. It holds one command for each page under docs/<kit>/, runs each, and reads the page's first `text` block. The value is `held` where every page names its command in code and every line of its block stands in the output, in order. Otherwise it is `stale:` and the kits at fault, joined with `+`. A kit page with no command or no block is at fault too. A digit in the drift line matches any digits, since a day changes them. Every other line matches exactly. {design-bearing}

docs/kits.md carries the one marker, `<!-- measured: kit-examples=held -->`, after the sentence saying each page shows what its kit prints. So a changed message, a renamed check or a hand-edited block reds `check-measured-claim`, which commits touching a page and the battery both run.

**Honest limit.** A commit under native/ that rewords a finding does not start that check at the hook. The battery catches it.

**Refused:** generating the blocks, which needs a writer, a marker pair and a freshness check where one key does. Also a check of its own, since nothing in the rule is beyond this one.

### (5) The READMEs lose the problem

The `Why:` paragraphs of the canon, context, delegation, guard, lifecycle and queue READMEs go. So do the sentences that tell a problem at the head of the gate-sdk, drift, evidence, site and doctrine READMEs, where there are any. One link to the kit's page on the site stands in their place. A sentence among them that states mechanism stays. The mirrors under docs/ follow by their generator. {design-bearing} {user-facing: operator direction, 2026-12-25, in the body of `docs-problem-examples`}

### (6) The round that measures it

The one-question round of scripts/docs-reader-questions.md runs again, with its prompt, its scoring and its rule for a gain as they stand there. A new section of that file holds what differs: {design-bearing}

- **Rounds:** `problem-first`, before any page or README changes, and `problem-second`, after.
- **Questions:** `q61` to `q72`. Each states a problem in an adopter's words and asks which kit or check answers it. The key is shown by running the kit.
- **Who writes them:** a fresh agent that is told not to open this amendment or the pages under test. The table of delta 3 would otherwise write the questions. Lots draw four of the twelve, and those are held back untracked, their SHA-256 committed with the rest. They are written one line for each paragraph, so the file is published as it stands.
- **Who runs it:** a build session of its own, resumed for the second round. The session that edits the pages gets the eight open questions and their first results, and never the four.
- **Order:** the questions, key, hash and rule are one commit, before the first reader. The first round's record is a commit before any page edit.
- **When:** the reader rule starts readers only while no job's launch record is live in the project (drift-kit/templates/docs-reader.md). So each round falls where the crate batch beside this one has no suite running.

**What the bar asks.** Every reader opens the front page first, and it does not change: 410 words by `wc`. With docs/kits.md and one kit page that path is about 820 words, and a reader who stops at docs/kits.md reads about 620, which is a fall of about 24%. So the bar of 20% is met mostly by readers who no longer open a README or a SPEC, and it can be missed. These figures are `wc` counts of the files and not a reader's. A miss is recorded as a miss, and the pages stand on their other grounds unless a right answer was lost.

## Producers and consumers

- **The problem line and the example.** Producer: whoever lands a kit page, under the rule of delta 2. Consumers: an evaluator at docs/kits.md, and `check-kit-registration`, which wants one link into each kit there and leaves the wording free.
- **`kit-examples`.** Producer: `scripts/measured-claims.sh`, which `CANON_KIT_MEASURED_CLAIMS_CMD` names already. Consumer: `check-measured-claim`, whose page list `CANON_KIT_MEASURED_SURFACE_GLOBS` holds docs/kits.md already. Its red condition is a value other than the marker's.
- **Every member's satisfying value.** The corpus is the 11 pages that `docs/*/index.md` finds beside a kit directory. Each has a command in delta 3 that printed its finding on 2027-01-01.
- **Readers of the sections that go.** `check-docs-kit-parity` reads the front matter, which stays. `check-docs-restatement-parity` wants each `--` token in a page's code to stand in the README beside it: `--guard-verdict` and `--emit` do. No tracked file links an anchor on a kit page.
- **The round's record.** Producer: the round's session. Consumer: the close of this iteration, which reports the verdict, and the next round, which starts at the next free question.

## Existing sections updated

Roster from `git ls-files 'docs/*/index.md' '*-kit/README.md' gate-sdk/README.md`, and from `git grep -l` for `docs-reader-questions` and `measured-claims.sh`.

- `docs/kits.md` — the problem lines and the marker (deltas 1, 3 and 4).
- `docs/gate-sdk/index.md` and its ten sibling kit pages (deltas 2 and 3).
- `docs/page-authoring.md` — the kit-page rule (delta 2).
- `scripts/measured-claims.sh` — the key (delta 4).
- `gate-sdk/README.md` and the README of each of the ten other kits (delta 5).
- `docs/gate-sdk/README.md` and its ten sibling mirrors, `docs/llms.txt` and `docs/llms-full.txt`, regenerated (deltas 1, 2 and 5).
- `docs/requirements.md` — the install-size block, regenerated where the shorter READMEs move it (delta 5).
- `scripts/docs-reader-questions.md`, `scripts/docs-reader-held-problem.md` and `.workflow/docs-reader-record.txt` — the round (delta 6).

## Retired spellings

- None — no name goes. Sections and paragraphs are removed, and nothing links them.

## Definition of Done

- [ ] **Causal completeness** — every point of SPEC §The causal-completeness check holds for each new state, event, interface and obligation.
- [ ] **Instruction surfaces: instruction only** — replacement text for a template, agent definition or shim carries no grounds; a delta places them (the Content-tiering / SSOT rule).
- [ ] **Merged with no information lost** — each addition re-phrases the canonical-spec text it refines rather than appending to it; the merged spec reads as one document a reader who never saw the amendment can use alone.
- [ ] **Amendment deleted** — this file removed on merge; none remain for the component (`ls <component>/SPEC-*.md`).
- [ ] **Removals propagated** — every name this change retired is declared in `## Retired spellings` above, and `check-amendment-retired-spelling` runs each declaration against the whole tracked tree, not against the specs alone.
- [ ] **Gaps filed** — cross-component gaps discovered during the work filed as debt tasks (a build-time causal gap is resolved that session, not deferred).
