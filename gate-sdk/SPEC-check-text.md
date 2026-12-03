# SPEC amendment: check-text

Pairs `check-text-shape-arm`. No arm judges arbitrary text against a shape list, so a caller outside any checkout has nothing to run. The cases are a pull-request title checked by a host, or a body checked before it is posted. This amendment adds `check-text`, a gate subcommand. It judges one text against the shapes one id names in a list file, plus that id's maximum length and its allowed-uppercase terms. It needs no repository and no knob file. The list uses gate-sdk/SPEC-rule-attributes.md's `# rule:` attribute syntax, so the two features share one grammar.

**What the tree does today**, each bullet with the probe that settled it:

- A 272-character title passes everything a consumer can run on it today. Probe: `git grep -n -e "max length" -e "shape list" -- gate-sdk/SPEC.md` finds no arm judging a caller's text. The message gates judge a commit message, a range or (gate-sdk/SPEC.md §check-commit-msg) a records file, never a text a caller names.
- A gate subcommand runs with no repository. `native/src/main.rs` dispatches `checkwright-gates <gate> …` through `gates::lookup` with no toplevel lookup. `bin/run-gates.sh` exits 2 outside a repository, so the outside-a-clone form is the binary's direct form (docs/binary-only.md, *Running one gate*).
- The class grammar `[A-Z][A-Z0-9_-]*` refuses the id `title-shape`. Probe: §The deny-term list, which takes the §Output contract's class grammar for `# rule:` ids.
- The binary-only recipe already has a hermetic oracle outside any checkout. `gate-sdk/gate-tests/binary-only-recipe.test.sh` runs the binary under `env -i` with `GIT_CEILING_DIRECTORIES` set to its scratch directory.

## What changes

### (1) The gate {design-bearing} {user-facing: the entry's deliverable, `check-text --shapes FILE --id ID` with the adopter-confirmed exit contract, and no repository and no knob files needed}

**Not yet applied** — gate-sdk/SPEC.md gains `### check-text` after §check-commit-subject:

> `checks/check-text.gate` (binary-dispatched, `install: never`). Invariant: a text a caller hands it fits the shapes, the maximum length and the uppercase allowance one id names in a shape list. It is the arm for text no other gate reads, such as a pull-request title or a body a host checks before it posts it, run outside any checkout as readily as inside one.
>
> **The form is `check-text --shapes <file> --id <id> [<text-file>]`.** The text is the file when one is named and stdin otherwise, with one trailing line feed removed, and a carriage return before it, so `echo "$title" |` hands the title as typed. The gate reads no knob, no registry and no repository, so it runs in any directory with only the list it is given. A no-argument run is a clean skip, `(not applicable: no shape list named)`. That is how the battery calls a registered member, and why this repo declares it `# unregistered:`.
>
> **The shape list is its own file, in §The deny-term list's grammar with the attribute syntax.** A `# rule: <id>` line opens an id, and each live line after it is one shape, a POSIX ERE. Two attributes serve this reader: `# rule-max: <n>`, a positive integer and single-valued, so a second `# rule-max:` under one id is a malformed list (gate-sdk/SPEC-rule-attributes.md), and `# rule-upper: <term>…`, whitespace-separated terms and list-valued. The ids follow a wider grammar here, `[A-Za-z][A-Za-z0-9_-]*`, since an id here is an argument a caller types, never a finding class. A shape before the first `# rule:` line is malformed, since no caller can name it.
>
> **The judgment.** For the id named:
>
> - **The maximum length** counts the text in Unicode scalar values. A text over it prints `<id>: <n> characters, over the max <m>`.
> - **The allowed-uppercase terms** each stand for themselves. Before the shapes are matched, each occurrence of a term that is bounded on both sides by a character that is not a letter or a digit is lowercased. A rule `^[a-z0-9-]+: [a-z]` then passes `gate-sdk: Rust port` when `Rust` is listed, and still refuses `gate-sdk: Port`.
> - **Each shape** is matched against the whole text as one string, `^` and `$` meaning its ends. A text matching no occurrence prints `<id>: does not match <shape>`.
>
> Every failing check prints its line, so one run names every defect. Text that is not UTF-8 prints `<id>: the text is not UTF-8` and judges nothing else.
>
> **The exit contract is the arm's own:** 0 every check passes; 1 a check failed, each printed as `<id>: <why>`; 2 a usage error, meaning a missing or repeated option, an unknown option, a text file that cannot be read, or an `--id` the list does not define; 3 a shape list that is unreadable or malformed. A malformed list covers an id, an attribute, a shape that is not a valid ERE, or a shape outside any id. It names the file and line.
>
> - **Why a file apart from msg-patterns.** The polarity is opposite. A deny line's match is a leak, and a shape line's non-match is a defect. One file holding both would make every line's meaning depend on a mode.
> - **Why the list is named and never resolved.** A caller outside a checkout has no gates dir to resolve a knob from. A list that is always named makes the run the same in a clone, in a container and on a host that has only the binary.
> - **Why the max length does not hold commit widths.** It bounds one text whole. §check-commit-subject's width bounds judge each line under the commit-message exemptions, in the hook, range and records modes.

### (2) Registration here {mechanical}

**Not yet applied** — `scripts/gates.list` gains `# unregistered: check-text — the arm judges a text a caller names and no tree path, so a battery run could only skip it`.

### (3) The binary-only page {mechanical} {user-facing: the entry's deliverable, the smoke case outside a clone, as the page's recipe}

**Not yet applied** — docs/binary-only.md's *Running one gate* gains a paragraph after its list of gates needing no kit or knob:

> `check-text` needs no checkout at all. `"$cwg" check-text --shapes shapes.list --id title-shape < title.txt` judges the title against the shapes the list names under `title-shape`, from any directory ([`gate-sdk/SPEC.md` §check-text](gate-sdk/SPEC.md#check-text)).

## The acceptance cases

Adopter-confirmed, carried as asked:

- **`check-text --shapes FILE --id ID`, text on stdin; exit 0 pass, 1 `<id>: <why>`, 2 usage, 3 bad list.** The fixture pair runs it through `--run-gate-tests`. `good/` holds a list and a title that fits. `bad/` holds the 272-character case below. `check-text.test.sh` pins the remaining exits: an unknown `--id` and a missing option at 2, and at 3 an unreadable list and a malformed list (an attribute before any id, an unknown key, a repeated `max`, an invalid ERE).
- **It runs with no repo and no knob files, given only the named list, with a smoke case outside a clone.** `binary-only-recipe.test.sh` gains the case. In its container, from a directory under its scratch with no repository above it and no knob file anywhere, a list and a title on stdin give exit 0, and the long title gives exit 1.
- **A 272-character title against id `title-shape`, max 100 and shape `^[a-z0-9-]+: [a-z]`, is refused.** The `bad/` case: the list holds `# rule: title-shape`, `# rule-max: 100` and the shape. The title is 272 characters and fits the shape, so the one line printed is `title-shape: 272 characters, over the max 100`, and the exit is 1.
- **A per-id allowed-uppercase term list for the lowercase-after-colon rule.** The `good/` list adds `# rule-upper:` naming a term, and a second good title opening that term after the colon passes. `check-text.test.sh` holds the same title with the term unlisted, exit 1 with `does not match`, and the term embedded in a longer word, which is not lowercased.

## Producers and consumers

- **The shape list.** Producer: the caller, an adopter's host or CI, which writes and names it. Consumer: `check-text` (delta 1), through `native/src/deny_terms.rs`' parse with this reader's id grammar and keys.
- **The verdict.** Producer: the gate. Consumer: the caller, which branches on the exit status and shows the `<id>: <why>` lines.
- **Point 2, roster-holding readers.** The gate rosters a new member lands on: the descriptor set under `gate-sdk/checks/`, `native/src/gates/mod.rs`' dispatch table, gate-sdk/README.md's gate list (`check-readme-roster`), the generated docs/enforcement.md table and `scripts/gates.list`'s unregistered declarations (delta 2). Probe: `git grep -n -l check-commit-subject` over the tracked tree.
- **Point 5, narrowing.** None. A new arm refuses nothing it did not exist to refuse.
- **Fields.** The id, the shapes, `max` and `upper`, each read by the judgment.

## Existing sections updated

Roster probe: as point 2 above.

- `gate-sdk/SPEC.md` — the new `### check-text` section (delta 1).
- `gate-sdk/checks/check-text.gate`, `gate-sdk/gate-tests/check-text/{good,bad}/` and `gate-sdk/gate-tests/check-text.test.sh` — the descriptor, the pair and the residue (delta 1).
- `gate-sdk/README.md` — the gate list gains the member (delta 1).
- `gate-sdk/gate-tests/binary-only-recipe.test.sh` — the outside-a-clone case (delta 3).
- `scripts/gates.list` — the declaration (delta 2).
- `docs/binary-only.md` — the paragraph (delta 3).
- `docs/gate-sdk/SPEC.md`, `docs/gate-sdk/README.md` and `docs/enforcement.md` — the generated projections (all deltas).

## Retired spellings

- None — a new arm, and no existing name moves.

## Definition of Done

- [ ] **Causal completeness** — every point of canon-kit/SPEC.md §The causal-completeness check holds for each new state, event, interface and obligation.
- [ ] **Instruction surfaces: instruction only** — the help names the form, the exit contract and the list grammar, with no grounds.
- [ ] **Merged with no information lost** — the new section reads alone, and its grammar points at §The deny-term list rather than restating it.
- [ ] **Amendment deleted** — this file removed on merge (`ls gate-sdk/SPEC-*.md`).
- [ ] **Removals propagated** — `## Retired spellings` holds.
- [ ] **Entry moved** — `check-text-shape-arm` moves to Done before the drain stage.
- [ ] **Gaps filed** — cross-component gaps discovered during the work filed as debt tasks (a build-time causal gap is resolved that session, not deferred).
