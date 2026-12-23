# SPEC amendment: the load check reds a rule that never loads, and the brief prints a landed direction by name

Amends **context-kit/SPEC.md** §The load report, §The load limits, §Layout and configuration and §Testing, and **lifecycle-kit/SPEC.md** §The direction forms, for queue entry `context-load-residue`.

A rule can be written, committed and never reach a session: an import that names no file, a brief the harness cuts to its head, a hook that stays silent after a compaction. The harness reports none of these. The load check holds sizes and carried rules, and not these.

**Stage decisions:**

- **These findings need no limit bound.** They state how the harness loads a file, so they are no calibration, and no knob turns them off.
- **Another hook's output is reported, not gated.** What a hook printed is the state of a run, not of the tree. A gate would have to run a foreign command, whose side effects are unknown, or go red on an unchanged tree. The report reads what the harness recorded.
- **Only this kit's own registration owes the compaction source.** Another start hook may be meant for the first start alone, and nothing in the settings file says which.
- **An import the check cannot decide is not judged**: a home or absolute path, and a path git ignores, belong to one machine.
- **Preloaded skills count as the skill's own row counts them**, its template included, since the directive in the skill sends the agent there.

**Always-loaded cost:** none added. The brief shrinks by the text of each landed or closed direction: two of them take 639 of its 4,451 bytes in this tree, and print in about 200.

## What changes

### (1) An import that names no file reds {design-bearing} {user-facing: the queue entry's deliverable, lead decision, 2026-12-21}

§The load limits gains after **Red** (**Not yet applied**):

> **Red with no limit bound**, since each of these is a rule that does not load:
>
> - **An unresolved import** in a `CONTEXT_KIT_SURFACES` file, or in a file one of them imports, to the harness's depth of four. <!-- harness-binding: the import syntax and its depth --> An import is `@` and a path, at a line's start or after a blank, outside code spans, fenced blocks and block comments, the path ending at a blank no backslash escapes. It resolves against the file holding it, and reds where no file is there. The check reads as a path only text that starts with `./` or `../`, or whose last segment ends in an extension, so `@name` is a mention. A path that starts at the home directory or the filesystem root, or that git ignores, is one machine's and is not judged. The finding names the file, the line and the path; a mention that was meant goes in a code span. An imported file that is no surface is on no coupled path, so a commit that only removes it is reddened by the battery, not by the commit hook.

An extension is a dot followed by letters and digits. The code-span and fence reading is the crate's shared one, which the reference gates use.

### (2) A brief the harness would cut, and a registration that misses a restart {design-bearing} {user-facing: the queue entry's deliverable, lead decision, 2026-12-21}

The same list goes on (**Not yet applied**):

> - **A brief with no working bound:** `CONTEXT_KIT_BRIEF_BUDGET` above the harness's 10,000-character output limit, or `off`, while the settings file registers `--hook session-context`; and `CONTEXT_KIT_AGENT_BUDGET` the same way while `--hook agent-context` is registered. Past the limit the harness shows a head and a file path, and does not ask the session to read the file.
> - **A session-start registration that skips a restart.** Where the settings file registers `--hook session-context` on session-start, its groups' matchers together reach the `compact` and the `clear` sources. <!-- harness-binding: the start sources and the matcher grammar --> An empty or absent matcher or `*` reaches every source, and a list of words separated by `|` or `,` reaches the ones it names. A matcher holding any other character is a pattern the check does not evaluate: it is printed as unread and decides nothing. A `resume` keeps its context, so skipping that source is no finding.

The limit is one constant in the harness binding (`native/src/hook/binding.rs`), which the two budget rows of §Layout and configuration cite.

The child-start matcher reader (`matcher_words`) takes the same grammar, so `,`, blanks and `*` stop reading as unread there too (**Not yet applied** in §The load report's agent-type bullet).

**Applicability.** "while both `CONTEXT_KIT_LOAD_LIMITS` and `CONTEXT_KIT_CARRY_FILE` are empty the gate measures nothing and is not applicable" reads (**Not yet applied**): "with no limit and no carry file bound the gate measures no role, runs these alone, and its clean line counts the imports resolved and names the registrations read. A surface that does not exist then holds no import, as before; it is not applicable where there is no surface and no registration this list reads."

`SPEC-session-handover.md` delta 5 edits the same sentence and the same **Red** list, and in either order the merged text holds both. Its primer finding joins this list, and its condition, a posture other than `off`, stays the finding's own. The sentence above replaces its reading of the applicability sentence, the `CONTEXT_KIT_HANDOVER` clause included: a `--hook shell-guard` registration under a posture other than `off` is one the list reads.

### (3) The report shows what another start hook delivered {design-bearing} {user-facing: the queue entry's deliverable, reshaped from a red to a report line, this stage}

§The load report gains after **The rule block** (**Not yet applied**):

> **The delivery block** follows, read from the running session's transcript (gate-sdk/SPEC.md §The hook contract, the transcript row, whose session-start hook record `SPEC-session-handover.md` delta 3 adds; where this merges first it adds that record): one line for each session-start hook the harness recorded at the last start, `hook <command>: <n> characters`, with ` — cut: the session saw a head and a file path` where the output passes the harness's limit, or ` — a pointer: <text>` where a line of the output is an `@` import, or the whole output is one path that names a file. The harness expands no import in a hook's output, so either one names a rule the session did not receive. With no transcript the block is one line saying so.

The report runs no foreign command. That the harness leaves an import in hook output unexpanded is inferred from its documentation, which describes expansion for instruction files alone; build confirms it with one hook that prints an import, before the text merges.

### (4) A definition's preloaded skills are counted {design-bearing} {user-facing: lead direction, 2026-12-23}

§The load report's agent-type bullet gains (**Not yet applied**): "It carries each skill its `skills:` front matter names, as that skill's own row carries it: the file, and the template its directive names. The key's value is a list, in block or bracket form, or names separated by commas. A name that no file under `CONTEXT_KIT_SKILLS_DIR` answers, a plugin's or a user's skill, is not counted, and the row ends `+skills unread: <name>[, <name>]`."

The honest limit "A definition's preloaded skills are not counted, and its row is marked `+skills` where its front matter carries a `skills:` key" is removed. Two pieces of one row with the same path count once.

§The load limits, in the list delta 1 opens (**Not yet applied**):

> - **A preloaded skill that cannot be preloaded:** a definition's `skills:` names a file under `CONTEXT_KIT_SKILLS_DIR` whose front matter sets `disable-model-invocation: true`. The harness skips it and tells the debug log alone.

A consumer with an `agent` limit bound and a definition that preloads a skill sees its total grow by that skill, and may go red. The remedy is the gate's own: move a rule out, or re-bind the limit.

### (5) A landed or closed direction prints without its text {mechanical} {user-facing: the queue entry's widening, lead decision, 2026-12-23}

lifecycle-kit/SPEC.md §The direction forms, "The line is `direction open: **<name>** (<stamp>): <text>`, with `landed in <path>` or `closed` in place of `open`." reads (**Not yet applied**): "An open one is `direction open: **<name>** (<stamp>): <text>`, since nothing else holds its text. A landed one is `direction landed in <path>: **<name>** (<stamp>)` and a closed one `direction closed: **<name>** (<stamp>)`: the surface holds the first one's text, and the lead journal both." The paragraph's first sentence says "its state, name and stamp, an open one its text and a landed one its path".

### (6) Cases, rosters and the declaration {mechanical}

- `gate-tests/check-context-load/`: `bad/` gains a surface with an unresolved import, one inside an imported file, a budget above the limit, a session-start registration whose matcher names `startup` alone, and a definition preloading a skill that cannot be. `good/` gains a resolved import, a mention, an import in a code span, one git ignores, two groups that together reach both sources, and a counted preload. `off` with the hook registered, and the state with nothing bound, are cases of the module's unit tests.
- The report's delivery block and the direction lines are held in the crate's unit tests, over transcript lines written by the test.
- `.workflow/release-declarations.md`: the gate's new findings under `## New and tightened gates`, with the probe `--only check-context-load`; the report's new block, the counted preloads and the shorter direction lines in the sections their classes take.

## Producers and consumers

- **The findings.** Producers: the surfaces, the settings file, two budget knobs and the agent definitions, all in the tree. Consumer: the battery and the commit hook.
- **Red condition of the widened reading.** The gate was not applicable with nothing bound. It now reads the surfaces and the settings file there, and reds only on the four conditions above.
- **Satisfying value for each member obliged.** This repository's two registrations have no matcher, both budgets are `9000`, `CLAUDE.md` holds no import, and no definition carries `skills:` (`grep` over `.claude/settings.json`, `scripts/context-config.knobs`, `CLAUDE.md` and `.claude/agents/`). The kit's settings template registers with no matcher.
- **The delivery block.** Producer: the harness's `hook_success` attachment for a session start, which carries `command`, `content` and `stdout`; 981 such records are in this machine's transcripts, the largest 9,962 characters, so the form a cut output leaves was not seen and the block decides by length. Consumer: whoever runs the report, and the review the queue entry `layer-duplicate-review` adds.
- **The direction line.** Producer: the lead journal. Consumers: the session brief and the lead. `grep -rn -- '--directions'` over the tracked Markdown names no reader of a landed line's text.

## Existing sections updated

- `context-kit/SPEC.md` §The load limits (deltas 1, 2, 4), §The load report with its honest limits (deltas 2, 3, 4), §Layout and configuration's two budget rows and the layout tree's gate comment (delta 2), §Testing (delta 6).
- `lifecycle-kit/SPEC.md` §The direction forms (delta 5).
- `context-kit/README.md` and `lifecycle-kit/README.md`, where they describe the gate, the report or the `--directions` line (deltas 1, 3, 5).
- `.workflow/release-declarations.md` (delta 6).
- `docs/context-kit/SPEC.md`, `docs/lifecycle-kit/SPEC.md` and the other generated mirrors and catalogs that `docs/generated-projections.md` lists (all deltas).

## Retired spellings

- `A definition's preloaded skills are not counted` — prose (delta 4)

## Definition of Done

- [ ] `check-context-load` reds each of the four conditions with no limit bound, and is clean on this tree.
- [ ] The report counts a preloaded skill and names a hook output that was cut or points at a file.
- [ ] **Causal completeness** — every point of canon-kit/SPEC.md §The causal-completeness check holds.
- [ ] **Merged with no information lost** — the load sections are re-phrased, not appended to, and the shared sentence with `SPEC-session-handover.md` holds both edits.
- [ ] **Amendment deleted** — this file removed on merge.
- [ ] **Removals propagated** — each retired spelling is gone from the tree.
- [ ] **Gaps filed** — cross-component gaps found during the work are filed.
- [ ] The queue entry moved to Done in a stage before the drain stage.
