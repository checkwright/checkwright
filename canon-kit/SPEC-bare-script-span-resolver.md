# SPEC amendment: bare-script-span-resolver

Pairs `bare-script-span-resolver`. canon-kit/SPEC.md §check-command-liveness never reads a span whose first token is a bare script name such as `attach.sh`: the token carries a `.` before a non-digit, so it is not program-shaped, and it has one segment, so it is not path-shaped and §check-docs-cmd and §check-md-refs pass it by too. A session doc telling an agent to run a deleted script passed every gate in an adopter's tree. This amendment adds a third resolver, a consumer-selected set of script directories a bare `*.sh` or `*.ps1` name resolves against, off by default.

**Direction (the entry's deliverable, scope, not a ruling):** a consumer-selected script-dir resolver, a knob naming the directories a bare `*.sh` or `*.ps1` span resolves against, off by default per Policy-as-choice; set with `exemption-width-policy`.

**What the tree does today**, each bullet with the probe that settles it:

- The `PATH` arm reads a first token only when it is program-shaped, lowercase letters, digits, `+` and `-` with dot-led digit runs, so `attach.sh` is never read. Probe: `git grep -n -A 7 "fn program_shaped" -- native/src/gates/command_liveness.rs`.
- §check-command-liveness's never-read bullet holds out a path-shaped token and every first token neither a root nor program-shaped. Probe: `git grep -n "Never read:" -- canon-kit/SPEC.md`.
- §check-docs-cmd (C) calls a token path-shaped only with two or more `/`-separated segments, so a bare script name is not one, and (A) reads invocation position inside fences only. Probe: `git grep -n "segments of" -- canon-kit/SPEC.md`.
- A `knob:` token may carry a path suffix, so a directory-valued knob couples the files under it. Probe: `git grep -n "knob:GATE_SDK_HOOK_PAGES_DIR/" -- gate-sdk/checks`.
- The exit-2 refusal for a corpus no resolver can judge names the two resolvers that exist today. Probe: `git grep -n "a corpus set with no verb source" -- canon-kit/SPEC.md`.

## What changes

### (1) The knob {mechanical} {user-facing: the entry's deliverable, a `CANON_KIT_COMMAND_LIVENESS_SCRIPT_DIRS` knob, empty and so off by default}

**Not yet applied.** canon-kit/SPEC.md §Layout and configuration's command-liveness knob bullet gains, after the `PATH` mode:

> `CANON_KIT_COMMAND_LIVENESS_SCRIPT_DIRS` — a space-separated list of repository-root-relative directories, default empty: the places §check-command-liveness's script arm resolves a bare script name against, empty being the arm off.

**The row's shape (lead decision, not a ruling):** the row is a word-list scalar with an empty default, as `GATE_SDK_PRUNE_DIRS` is, not an indexed row. A `knob:<NAME>/<glob>` coupling roots a glob at each word of a word-list knob and refuses an indexed one, so only this shape lets delta 3's coupling hold; a directory with whitespace in its name is unexpressible, which the same rooted-token rule already holds. The table validator refuses at exit 2, naming the knob and the word, a word that is rooted or carries a `..` segment. An empty value is the arm off, never a refusal.

### (2) The script arm {design-bearing} {user-facing: the entry's deliverable, a bare script name in a span reds when no named directory tracks it}

**Not yet applied.** canon-kit/SPEC.md §check-command-liveness gains a bullet after **The `PATH` arm**:

> - **The script arm** reads, while `CANON_KIT_COMMAND_LIVENESS_SCRIPT_DIRS` names a directory, a span's **script token**: its first token, or, where that token is `bash`, `sh`, `source` or `.`, the first token after it not opening with `-`, the invocation position §check-docs-cmd (A) reads in a fence. The token is a script token when, a leading `./` stripped, it is one segment of `[A-Za-z0-9._-]` ending `.sh` or `.ps1`. It resolves when some named directory holds a tracked file of that name directly, as (A) resolves an invoked path, and otherwise reds, naming the token and the directories read. A token carrying `/` stays path-shaped and unread here, §check-docs-cmd (C) and §check-md-refs owning it.

The never-read bullet is re-phrased so the script token is named as the one dotted first token a consumer can select: *Nor is any other first token neither a root, program-shaped nor, under the script arm, a script token.* The tree arm and the `PATH` arm are unchanged: a first token that is a script token is neither a root nor program-shaped, so neither reads it, and a host word ahead of one stays the `PATH` arm's to read.

The red paragraph gains: a script finding names the token and the directories the arm read. The `help:` line is re-phrased: *correct the span to a command the tool carries or a script a named directory holds, or regenerate the list; a span that is no command takes the valve*. The clean line counts the spans the script arm read beside the other two arms', so a selected arm that read nothing shows as zero.

The exit-2 paragraph is re-phrased: a corpus set with no verb source, the `PATH` arm off and no script directory judges nothing it reads and is refused. A named directory that is not a directory on disk refuses at exit 2 too, naming the knob and the path, since a misspelled directory would red every script it should hold.

- **Why directories and not the tree.** A bare name is resolved the way the reader resolves it, against the places the consumer runs scripts from; the whole tree would admit any same-named file anywhere, a fixture's included, and hold nothing.
- **Why off by default.** Which directories a consumer's prose means by a bare name is the consumer's fact, and a bare `*.sh` in prose is as often a filename mentioned as a command run (doctrine-kit/DOCTRINE.md, Policy-as-choice).

The honest limits gain: a script invoked through `pwsh -File` or any other host than (A)'s four is unread, and a script name reached through a variable or a glob is no script token.

### (3) The coupling and the cases {mechanical}

**Not yet applied.** `checks/check-command-liveness.gate`'s `couples=` gains `knob:CANON_KIT_COMMAND_LIVENESS_SCRIPT_DIRS/*.sh` and `knob:CANON_KIT_COMMAND_LIVENESS_SCRIPT_DIRS/*.ps1`, so deleting or renaming a script under a named directory re-fires the gate; the rooted form roots each glob at each word of the word-list knob, the shape delta 1 gives the row, and `check-graph` settles the tokens at build. `native/src/gates/mod.rs`' registry row for `check-command-liveness` declares the knob, since `check-graph` admits a `knob:` token only for a declared knob (gate-sdk/SPEC.md §The `# graph:` manifest). The declaration paragraph names the token.

The pair binds `CANON_KIT_COMMAND_LIVENESS_SCRIPT_DIRS = bin` over a case `bin/` holding `attach.sh` and `attach.ps1`:

- `good/` gains spans `attach.sh`, `./attach.ps1 --dry-run`, `bash attach.sh`, and a bare `notes.sh` mention under a valve;
- `bad/` gains a span `detach.sh` and a span `bash detach.sh`, each naming the token and `bin`.

`check-command-liveness.test.sh` gains the residue: the knob empty with the other two arms off and a corpus set at 2, a named directory absent at 2, a rooted and a `..` word at 2, and the script arm alone, with no verb source and the `PATH` arm off, judging its spans. canon-kit/SPEC.md §check-command-liveness's pair and test paragraphs name the new cases.

## Producers and consumers

- **`CANON_KIT_COMMAND_LIVENESS_SCRIPT_DIRS`.** Producer: the consumer's knob file, else the empty default. Consumers: the script arm; the table validator; the gate's `couples=`; `--emit knob-roster`.
- **The tracked listing under each named directory.** Producer: `git`, read once per process. Consumer: the script arm alone.
- **Point 2, roster-holding readers.** canon-kit/SPEC.md §Layout and configuration's knob bullets, the knob table in `native/src/knobs/canon_kit.rs`, and the descriptor's `couples=`. Probe: `git grep -n "COMMAND_LIVENESS_PATH" -- canon-kit/SPEC.md native/src/knobs/canon_kit.rs canon-kit/checks/check-command-liveness.gate`.
- **Point 5, narrowing.** None: the arm is off by default, and on, it reads only spans no arm read before. §check-procedure-declaration's arm D walks a declared command through the tree arm alone and does not take the script arm, so a declared procedure's script stays (A)'s where it sits in a fence.

## Existing sections updated

Roster probe: `git grep -ln "CANON_KIT_COMMAND_LIVENESS_PATH" -- . ':!TASK-QUEUE.md' ':!.workflow' ':!docs/posts' ':!CHANGELOG.md'`.

- `canon-kit/SPEC.md` §Layout and configuration — the knob bullet (delta 1).
- `canon-kit/SPEC.md` §check-command-liveness — the script arm, the never-read bullet, the red, help, clean and exit-2 paragraphs, the honest limits and the case paragraphs (deltas 2 and 3).
- `native/src/knobs/canon_kit.rs` — the word-list row and its validation (delta 1).
- `native/src/gates/mod.rs` — the `check-command-liveness` registry row's declared knob (delta 3).
- `native/src/gates/command_liveness.rs` — the script token, the arm, the refusals and the counts (delta 2).
- `canon-kit/checks/check-command-liveness.gate` — the `couples=` tokens (delta 3).
- `canon-kit/gate-tests/check-command-liveness` and `canon-kit/gate-tests/check-command-liveness.test.sh` — the cases (delta 3).
- `.workflow/release-declarations.md`, Knob changes: `CANON_KIT_COMMAND_LIVENESS_SCRIPT_DIRS` — new, default empty. Problem: a bare script name in a doc span is unread by every gate. Probe: none decides it, since the default keeps the verdicts (delta 1).
- `docs/canon-kit/SPEC.md` — the generated mirror (all deltas).
- `docs/llms-full.txt` — the generated projection, regenerated with `--emit llms --write` (deltas 1 and 2).

## Retired spellings

- None — the arm is added beside the two resolvers, whose rules stand.

## Definition of Done

- [ ] **Causal completeness** — every point of canon-kit/SPEC.md §The causal-completeness check holds for each new state, event, interface and obligation.
- [ ] **Instruction surfaces: instruction only** — the knob bullet states its values and default alone, and the `help:` line names the fix.
- [ ] **Merged with no information lost** — the arm, its token and its grounds are stated once, in §check-command-liveness.
- [ ] **Amendment deleted** — this file removed on merge (`ls canon-kit/SPEC-*.md`).
- [ ] **Removals propagated** — `## Retired spellings` holds, and `check-amendment-retired-spelling` runs green.
- [ ] **Entry moved** — `bare-script-span-resolver` moves to Done before the drain stage.
- [ ] **Gaps filed** — cross-component gaps discovered during the work filed as debt tasks (a build-time causal gap is resolved that session, not deferred).
