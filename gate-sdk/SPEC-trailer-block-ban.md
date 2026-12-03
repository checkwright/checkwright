# SPEC amendment: trailer-block-ban

Pairs `commit-trailer-block-ban`. To ban trailers today, a consumer lists each key as an anchored pattern in its msg-patterns copy, so a trailer under a key nobody listed passes. This amendment adds a setting that refuses every trailer in the message's trailer block, as git reads the block, except the keys a consumer permits. The permitted list is empty by default. The setting applies in the hook, range and records modes.

**What the tree does today**, each bullet with the probe that settled it:

- A trailer ban is a pattern choice. §check-commit-msg's paragraph *Banning the `Co-Authored-By` trailer is a consumer-selectable class the shipped default leaves unset* has the consumer add its own pattern. `git grep -n -i trailer -- gate-sdk/templates/msg-patterns.list` finds only the session-id trailer shape.
- The trailer block is git's to define. `git interpret-trailers --parse` reads a message on stdin and prints its trailers one per line, unfolded. It runs outside any repository (probed in a scratch directory). In a repository it reads that repository's `trailer.*` configuration.
- §check-commit-subject already reads trailer-shaped lines in the body's last paragraph, to exempt them from the body width. Probe: `trailer_shaped` in `native/src/gates/commit_subject.rs`.
- git's reading takes prose for a trailer when a body's last paragraph is `Word: text` lines. Probe: `git log -2000 --format='%(trailers:only,unfold)'` over this repository's history reports `Done`, `Basis` and `Minor` keys on commits whose bodies end with such a sentence.

## What changes

### (1) The trailer setting {design-bearing} {user-facing: the entry's deliverable, an option refusing any trailer in the git-interpret-trailers sense, with a permitted-key allowlist empty by default, in hook and range modes}

**Not yet applied** — §check-commit-subject gains a paragraph after the width paragraphs:

> **`GATE_SDK_COMMIT_TRAILERS` selects whether the trailer block is judged**: `any`, the default, judges nothing; `ban` refuses each trailer whose key is not in `GATE_SDK_COMMIT_TRAILER_KEYS`. That knob is a whitespace list of permitted keys, empty by default, compared case-insensitively as git compares trailer keys. The block is the one `git interpret-trailers --parse` reads in the message, under the repository's own trailer configuration. In hook mode the gate hands git the message as git's default cleanup would commit it, without its `#` lines and without anything from the scissors line on. Each refused trailer is one finding at the line where its key opens: `<file>:<line>: trailer <key> is not permitted` in hook mode, and `<short-sha>:<line>: a trailer outside the permitted keys` in the range and records modes, which print no key, since a key is message text. The help names both knobs. A setting other than `any` or `ban` refuses at exit 2, naming the knob, before any message is judged. Under `any`, git is never asked.
>
> - **Why git's reading.** A trailer block is git's notion, with git's separators and its rule for when a final paragraph counts as one. Re-implementing that rule would drift from the reader every forge and every `git log --format=%(trailers)` uses.
> - **Why on this gate.** It is the message-shape gate. It already reads the trailer block to exempt it from the body width, and a trailer refused for its key is a shape finding, not a leak. A leak in a trailer's value stays §check-commit-msg's pattern to catch.
> - **Honest limit.** git reads a final paragraph of `Word: text` lines as a trailer block, so under `ban` a body ending in such a sentence is refused. That is the reading the forge displays, so the remedy is to rewrite the sentence.

### (2) The Co-Authored-By paragraph {mechanical}

**Not yet applied** — §check-commit-msg's paragraph *Banning the `Co-Authored-By` trailer is a consumer-selectable class …* is rephrased:

> **Banning trailers is a consumer-selectable class the shipped default leaves unset, in either of two forms.** A consumer banning one key adds its own anchored pattern to its copy of the template. A consumer banning every trailer but a permitted few sets §check-commit-subject's trailer setting, which reads the whole block and needs no pattern per key.

### (3) The knob rows {mechanical}

**Not yet applied** — gate-sdk's table gains `GATE_SDK_COMMIT_TRAILERS`, a scalar with default `any` whose empty value takes the default, and `GATE_SDK_COMMIT_TRAILER_KEYS`, a whitespace list defaulting to empty. §Layout and configuration's knob list gains one bullet for each after the commit-width knobs. The gate's row list in `native/src/gates/mod.rs` gains both names.

## Producers and consumers

- **The setting and the allowlist.** Producer: a consumer's knob-file lines. Consumer: `check-commit-subject` in every mode, which reads both once before judging a message. It spawns `git interpret-trailers --parse` once per message, and only under `ban` (delta 1).
- **The findings.** Producer: the gate under `ban`. Consumer: the committer in hook mode, who rewrites the message. In the range and records modes, the CI log reader, who rewords the named commit.
- **Point 2, roster-holding readers.** gate-sdk's knob table and the gate's declared-knob row list (delta 3). The knob-file derivation reads the table and takes the rows with no edit. Probe: `git grep -n -l COMMIT_WIDTH_SPACELESS` over the tracked tree.
- **Point 5, narrowing.** None. The default `any` refuses nothing new, and `ban` widens the gate's refusals only for a consumer that sets it.
- **Fields.** The setting's value and the allowlist's keys, both read by the gate.

## Existing sections updated

Roster probe: `git grep -n -i -e "Co-Authored-By" -e "trailer block" -- '*.md' ':!TASK-QUEUE.md' ':!docs'` over the tracked tree, read for spec text.

- `gate-sdk/SPEC.md` §check-commit-subject — the trailer paragraph (delta 1).
- `gate-sdk/SPEC.md` §check-commit-msg — the rephrased ban paragraph (delta 2).
- `gate-sdk/SPEC.md` §Layout and configuration — the two knob bullets (delta 3).
- `gate-sdk/gate-tests/check-commit-subject/` — a red case under `ban` whose final block carries `Reviewed-by:` beside a permitted `Signed-off-by:`, and a clean case where a `Note:` line sits in a middle paragraph (delta 1). The range mode's case rides `commit-msg-range.test.sh` (delta 1).
- `docs/gate-sdk/SPEC.md` — the generated mirror (all deltas).

## Retired spellings

- `The default list matches nothing of it` — the single-key paragraph becomes the two-form class (delta 2).

## Definition of Done

- [ ] **Causal completeness** — every point of canon-kit/SPEC.md §The causal-completeness check holds for each new state, event, interface and obligation.
- [ ] **Instruction surfaces: instruction only** — the help names the knobs and values and carries no grounds.
- [ ] **Merged with no information lost** — the ban paragraph is rephrased, not appended to.
- [ ] **Amendment deleted** — this file removed on merge (`ls gate-sdk/SPEC-*.md`).
- [ ] **Removals propagated** — `## Retired spellings` holds.
- [ ] **Entry moved** — `commit-trailer-block-ban` moves to Done before the drain stage.
- [ ] **Gaps filed** — cross-component gaps discovered during the work filed as debt tasks (a build-time causal gap is resolved that session, not deferred).
