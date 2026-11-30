# SPEC amendment: foreign-run-line-contract

Pairs `foreign-run-line-contract`. An adopter engine parses the `--foreign-run` and `--foreign-resume` lines by key, a reader outside the dispatcher. delegation-kit/SPEC.md §The foreign-vendor run grounds the line's having no published contract on its readers being the dispatcher and the landing commit, and this reader outdates that ground. This amendment publishes the three lines the two arms print as one versioned contract under `docs/contracts/foreign-run/v1/`. The contract fixes their fields and order, a value grammar that keeps each line one line and splittable by key, the verdict words, the exits and an additive-only evolution rule. The contract is a single line, held by `.txt` goldens, a new kind beside the JSON, JSON-lines and SARIF goldens there. The change spans delegation-kit's contract, gate-sdk's machine-form rule and the published `docs/contracts/` tree.

**What the tree does today**, each bullet with the probe that settled it:

- The run line and the resume line are rendered by `Run::line` and `Turn::line`, the close line by `foreign_close`, and none carries a version (`grep -n 'fn line' -A20 native/src/emit/foreign_run.rs`; `grep -n 'fn foreign_close' -A21 native/src/emit/foreign_run.rs`).
- `key=` prints the key as given, and `report=`, `patch=` and `sent=` print each path through `Path::display`. The key is refused only where it is not one path component, so it may carry a space or a control character. A path under a directory whose name holds a space, common on Windows, prints the space, and the line then no longer splits by key (`grep -n 'fn show' -A3 native/src/emit/foreign_run.rs`; `grep -n 'fn one_component' -A12 native/src/emit/foreign_run.rs`).
- The reason after ` -> ` is one-lined only where it names a refused workspace entry. A `FAILED` reason carrying git's standard error, a clone path or the prompt file's path prints it raw, so it can break the line, as the open debt `foreign-run-reason-byte-order` records (`grep -n 'one_line(' native/src/emit/foreign_run.rs`).
- A resume whose configuration fails prints `foreign-resume: key=<key> budget=- -> FAILED (config: <why>)`, its other fields missing. §Resuming a session states instead that a field the arm could not read before the spawn reads `-` (`grep -n 'budget=- -> FAILED (config' native/src/emit/foreign_run.rs`).
- Every directory under `docs/contracts/` holds `.json`, `.jsonl` or `.sarif` goldens, and each module's unit test byte-compares its own, with a trailing newline (`find docs/contracts -type f` by extension; `git grep -n 'docs/contracts' -- native/src`).

## What changes

### (1) The line is a published contract {design-bearing} {user-facing: the entry's deliverable — a versioned `docs/contracts/` entry for the lines with goldens a crate test byte-compares, and the no-contract paragraph rewritten to the new reader; the lead's direction (2026-11-30) — a `.txt`-golden line contract, a new kind}

**Not yet applied** — §The foreign-vendor run's paragraph **It is the verb a second-opinion caller runs.** keeps its first five sentences, and its rest becomes:

> The line is the machine result: every field a caller acts on is a `key=value` pair on it. A second format is minted only for a named reader that needs a field the line cannot carry, as a workspace run's record of what it sent is (§A caller-given workspace). The line is a published contract (§The line contract), since a reader outside the dispatcher parses it by key: an engine that launches unattended agent tasks and reads each turn's result. It is versioned as a line, not doubled by a JSON form, since that reader needs no field the line lacks, and two machine forms of one result would be two contracts to hold equal.

A new subsection after §Resuming a session:

> ### The line contract
>
> The run line, the resume line and the close line are one contract, published at `docs/contracts/foreign-run/v1/` and versioned under gate-sdk/SPEC.md §run-gates' verdict-contract rule. Each is one line on standard output, ended by a newline:
>
> - `foreign-run: contract=<version> adapter= mode= class= sandbox= key= budget= exit= wall_ms= tokens_in= tokens_out= tokens_cached= tokens_cache_write= cost= report= patch= sent= -> <tail>`
> - `foreign-resume: contract=<version> adapter= mode= class= sandbox= key= turn= budget= exit= wall_ms= tokens_in= tokens_out= tokens_cached= tokens_cache_write= cost= report= patch= -> <tail>`
> - `foreign-resume: contract=<version> key= -> <tail>`, the close's.
>
> The fields come in that order, one space apart, each `<key>=<value>`. A reader splits the line at its first ` -> `, each field at its first `=`, and finds a field by its key.

- **Why versioned as a line.** The reader acts on the verdict word, the exit, the paths and the usage fields, all on the line already. A JSON form would add a second shape to hold equal to the first for no field the line lacks.
- **Why the close line is in the contract.** It is the third thing the arms print on standard output, and a reader closing a session reads its verdict word as it reads a turn's.

### (2) The version field {design-bearing} {user-facing: the entry's deliverable — a versioned contract with additive-only evolution}

**Not yet applied** — §The line contract continues:

> `contract` opens every line, `1.0.0` today. The minor rises when a field is added, inserted immediately before ` -> `, or a value is added to a value set. The major rises when a field is removed, renamed or moved, a field's meaning changes, a value set narrows, a verdict word is added or the exits change. A reader refuses a major it does not know and ignores a field it does not know. The arms write one major, never two side by side.

gate-sdk/SPEC.md §The non-gate arm gains, after the paragraph opening "The document is one object on stdout":

> An arm whose one output is already a single line of `key=value` fields that a machine caller parses versions that line instead of minting a JSON form beside it. `contract=<version>` is its first field, versioned under §run-gates' verdict-contract rule, with `.txt` goldens a unit test in the arm's module byte-compares. `--foreign-run` and `--foreign-resume` are its members (delegation-kit/SPEC.md §The line contract).

- **Why first.** A reader checks the major before it trusts any other field, and the first field after the prefix is the one place every form shares.
- **Why adding a verdict word is a major.** A reader switches on the word and on the exit together. A new word means a new outcome the reader has no branch for, unlike a new budget word, which a reader can read as unknown.

### (3) The value grammar {design-bearing} {user-facing: the entry's deliverable — the value grammar, for a reader parsing by key (the lead's direction, 2026-11-30); set here as percent-encoding}

**Not yet applied** — §The line contract continues:

> **A value is encoded so the line stays one line and splits by key.** Each value before ` -> ` prints every byte that is a space or other ASCII whitespace, a control character (`U+0000` to `U+001F`, `U+007F` and `U+0080` to `U+009F`), `%`, or part of no valid UTF-8 sequence as `%` and two uppercase hex digits. On Windows, a name that is not valid UTF-16 prints each unpaired surrogate as the percent-encoding of its three-byte generalized UTF-8 form. Every other byte prints as itself, so an ordinary path and an ordinary key print as they are, a Windows path's separators included. A reader decodes a value by turning each `%` and two hex digits back into a byte.
>
> - `adapter`: a run's operand as given, which may name no configured adapter, or a resume's recorded one, `-` where the resume read none. `mode`, `class`, `sandbox`: a name, or `-`.
> - `key`: the run's key.
> - `turn`: decimal digits, or `-`.
> - `budget`: `OK`, `RESET-OK`, `STALE`, `OFF`, `PAUSE` or `-`. A reader reads a word it does not know as budget-unknown.
> - `exit`: a decimal integer, negative on Windows for a status above `2^31 - 1`; `timeout`; `unknown`; or `-`.
> - `wall_ms` and the four token counts: decimal digits, or `-`. `cost`: decimal digits with an optional fraction, or `-`.
> - `report`, `patch`, `sent`: an absolute path, or `none`.

- **Why percent-encoding.** The reader decodes values into paths and a key, so the encoding must round-trip, and a value must hold no space or line break. A backslash escape would double every Windows separator. Percent-encoding leaves every byte an ordinary path holds as it is.
- **Why `%` itself is encoded.** Otherwise a literal `%41` in a name would decode as `A`.

### (4) The tail is one line {design-bearing} {user-facing: the entry's reshaping by `foreign-run-reason-byte-order` — a contract promising one line needs every reason one-lined}

**Not yet applied** — §The line contract continues:

> **The tail opens with the verdict word**, `OK`, `REFUSED`, `FAILED` or `CLOSED`, followed by the end of the line or by a space. What follows the word is text for a person and outside the contract, except that it holds no control character: each arm one-lines the whole tail as it prints, escaping each control character as `escape_default` spells it. Escaping is idempotent, so a reason already one-lined prints the same.

The act depends on `foreign-run-reason-byte-order`. Where that debt lands first, its per-reason one-lining stands, and the print-time pass leaves its output unchanged and covers every reason it did not reach. Where the two land in one batch, the debt's second half, "every `FAILED` reason naming a path is one-lined", is discharged by this print-time pass, and the debt keeps its first half, the snapshot keyed on raw paths, and its crate case.

- **Why at print and not per reason.** A reason gathers git's standard error, a caller's paths and a vendor's text. One pass at the line's one writer covers a reason added later, where a per-reason escape is a site to forget.

### (5) The exits {design-bearing} {user-facing: the entry's deliverable — the exits}

**Not yet applied** — §The line contract continues:

> **Every exit 0, 1 and 2 that is not a shape refusal prints exactly one line.** Exit 0 is `OK` or `CLOSED`, 1 is `REFUSED` and 2 is `FAILED`. A shape refusal is exit 2 with no line on standard output and the usage on standard error. Any other status, the binary's exit 3, a death by a signal or a crash, prints no line, and the run's state is unknown: the caller reads its run directory or stops by key. The `--budget` form prints §The keyed verdict's line, which is outside this contract.

The resume's configuration fault prints the whole resume line, each field the arm could not read `-`, the shape §Resuming a session already states, in place of today's `key=` and `budget=` alone. The close's configuration fault keeps the close line's shape, `contract=` and `key=` before its `FAILED` tail, as every other close failure does.

- **Why the shape refusal carries no line.** It is the caller's malformed request, read from the exit and standard error as every arm's is (gate-sdk/SPEC.md §Output contract), and no key was validated to print.
- **Why the config fault is fixed here.** A contract whose resume form has two shapes would make every reader special-case the fault. The SPEC already gives one shape, so the arm comes into line with it.

### (6) The goldens and their test {mechanical}

**Not yet applied** — §The line contract closes:

> **The goldens** are in `docs/contracts/foreign-run/v1/`, each one line and its newline: `run-ok.txt` (a resumable `OK` with every usage field), `run-workspace.txt` (an `OK` with `sent=`), `run-refused.txt` (`audit wrote`, clone kept), `run-timeout.txt` (`exit=timeout`), `run-paused.txt` (`budget=PAUSE`, `exit=-`), `run-config.txt` (a pre-spawn fault, each field the arm had not read `-` or `none`), `run-encoded.txt` (a key holding a space, a path holding a control character, and a reason holding a line break), `resume-ok.txt`, `resume-config.txt`, `close.txt` and `close-failed.txt`. Each is rendered from fixed values, so it carries no live path. `native/src/emit/foreign_run.rs`' unit test byte-compares each against the arm's renderer. A renderer change that moves a golden is a visible contract diff, judged against the version rule and landed with the golden edited. No command rewrites one: a moved golden takes the bytes its failing comparison prints.

### (7) The rosters and the help {mechanical} {user-facing: delta 2's version field, which the help restates}

**Not yet applied** —

- §The foreign-vendor run's **The verdict line** and §Resuming a session's line sentence each gain `contract=<version>` after their prefix, and their `--close` sentence prints `foreign-resume: contract=<version> key=<key> -> CLOSED`.
- `native/src/runner.rs`' `--foreign-run` help gains: "The line is a versioned contract (contract=), its values percent-encoded."
- The `delegation-kit/README.md` arm block is not lengthened, since its comments already carry the exits.

## Producers and consumers

- **The `contract` field.** Producer: each arm's line renderer (delta 2). Consumers: an adopter engine's parser, which refuses an unknown major, and the goldens' unit test (delta 6). The enabling configuration is any configured adapter: every line carries it.
- **The encoded values.** Producer: the renderer (delta 3). Consumers: an adopter engine, which decodes them; the dispatcher reading `report=` and `patch=` (lifecycle-kit/SPEC.md §The host protocol), for whom a path holding no encoded byte prints as before, a checkout path with a space or a `%` being where it first meets `%20`; and the landing commit, which quotes the line as text.
- **The one-lined tail.** Producer: the renderer's print-time pass (delta 4). Consumer: every reader that splits stdout by line.
- **The resume config fault's whole line.** Producer: `resume` on a failed `config()` (delta 5). Consumer: the parser, which meets one resume shape.
- **The goldens.** Producer: the commit landing the renderer. Consumers: the unit test and an outside reader's own tests, from the published `/contracts/foreign-run/v1/`.
- **Point 2, roster-holding readers.** `docs/contracts/` gains a directory. Nothing enumerates that tree: the goldens are read by name from each arm's own test (`git grep -n 'docs/contracts' -- native/src scripts docs/site-architecture.md docs/generated-projections.md`). gate-sdk/SPEC.md §The non-gate arm's member roster of JSON forms does not gain the arms, since they mint none; its new line-form sentence names them (delta 2).
- **Point 5, narrowing.** A reader that took `key=` or a path raw now meets `%20` where the value holds a space. Its red condition is a value holding a byte delta 3 encodes. Probe for this tree's parsing readers: `git grep -n -e 'report=' -e 'patch=' -- lifecycle-kit delegation-kit/templates native/tests`, which returns none. The host protocol's agent reads the line as text and opens the report path, which holds no such byte unless the checkout's path or the run's key does, a space being the case it meets `%20` in, and it decodes the path before it opens it. A reader that matched the line's opening `foreign-run: adapter=` now meets `contract=` first; the probe `git grep -n 'foreign-run: adapter=\|foreign-resume: adapter=\|foreign-resume: key='` finds only the arm and its SPEC.
- **Point 6, every member.** The obligation "one line, versioned and encoded" ranges over every line the two arms print on standard output. Probe: `grep -n 'line: format!\|\.line(&\|\.failed(&' native/src/emit/foreign_run.rs`, whose hits all route through `Run::line`, `Turn::line` or `foreign_close`'s two formats, plus `resume`'s two config-fault formats: the turn's, which delta 5 routes through `Turn::line`, and the close's, which keeps `foreign_close`'s shape and takes the field and the encoding with its two formats. Each takes the field and the encoding where it is rendered.

## Existing sections updated

Roster probe: `git grep -n -l -e 'foreign-run: adapter=' -e 'foreign-resume: adapter=' -e 'foreign-resume: key=' -e 'no reader to hold it' -e 'one object on stdout'` over the tracked tree, less `docs/posts/`.

- delegation-kit/SPEC.md §The foreign-vendor run — the second-opinion paragraph's rest and **The verdict line**'s spelling (deltas 1 and 7).
- delegation-kit/SPEC.md §Resuming a session — the line sentence and the close's spelling (delta 7).
- delegation-kit/SPEC.md §The line contract — new (deltas 1, 2, 3, 4, 5 and 6).
- gate-sdk/SPEC.md §The non-gate arm — the line-form sentence (delta 2).
- docs/contracts/foreign-run/v1/ — the goldens (delta 6).
- native/src/emit/foreign_run.rs — the renderers, the encoding, the tail pass, the resume config fault and the golden test (deltas 2, 3, 4, 5 and 6).
- native/src/runner.rs — the help sentence (delta 7).
- docs/delegation-kit/SPEC.md, docs/gate-sdk/SPEC.md — the generated mirrors (all deltas).

## Retired spellings

- None — every key keeps its name and the lines gain a field; the resume config fault's short spelling is a defect against the SPEC, not a published name.

## Definition of Done

- [ ] **Causal completeness** — every point of canon-kit/SPEC.md §The causal-completeness check holds for each new state, event, interface and obligation.
- [ ] **Instruction surfaces: instruction only** — the help sentence carries the contract's existence, never its grounds.
- [ ] **Merged with no information lost** — each addition re-phrases the canonical-spec text it refines rather than appending to it.
- [ ] **Amendment deleted** — this file removed on merge (`ls delegation-kit/SPEC-*.md`).
- [ ] **Removals propagated** — `## Retired spellings` holds.
- [ ] **Deployed and run** — one live `--foreign-run` on an adapter this repo's overlay configures prints a line opening `contract=1.0.0`, which splits by key into the contract's fields in order.
- [ ] **Entry moved** — `foreign-run-line-contract` moves to Done before the drain stage.
- [ ] **Gaps filed** — cross-component gaps discovered during the work filed as debt tasks.
