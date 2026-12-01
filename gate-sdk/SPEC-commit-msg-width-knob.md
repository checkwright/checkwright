# SPEC amendment: commit-msg-width-knob

Pairs `commit-msg-width-knob`. No gate bounds the width of a commit subject or body line. This amendment adds two knobs to `check-commit-subject`, the message-shape gate: `GATE_SDK_COMMIT_SUBJECT_WIDTH` and `GATE_SDK_COMMIT_BODY_WIDTH`. Each is empty by default, which means no bound. A consumer sets the widths it holds, such as 72 and 72. The bounds ride the gate's own rule, so the hook mode and the range mode both apply them.

**What the tree does today**, each bullet with the probe that settled it:

- `check-commit-subject` parses the first line of the message against the type roster and has no width predicate. Neither does `check-commit-msg` (`grep -n -i 'width\|len()' native/src/gates/commit_subject.rs native/src/gates/commit_msg.rs`).
- The `commit-msg` hook receives the message before git's cleanup, so a `#` comment line is still in the file even under `--cleanup=strip`. Probed with a hook that copies its file, in a scratch repository.
- gate-sdk's knobs are rows of `native/src/knobs/gate_sdk.rs`, and the roster `GATE_SDK_COMMIT_TYPES` is one (gate-sdk/SPEC.md §Layout and configuration).

## What changes

### (1) The two bounds {design-bearing} {user-facing: the entry's adopter ask as the lead filed it, 2026-12-01 — a width knob on the commit-message members, off by default, the adopter binding 72}

**Not yet applied** — gate-sdk/SPEC.md §Layout and configuration gains two knob bullets:

> - `GATE_SDK_COMMIT_SUBJECT_WIDTH` (default empty, no bound): the most characters a commit subject may carry (§check-commit-subject).
> - `GATE_SDK_COMMIT_BODY_WIDTH` (default empty, no bound): the most characters a commit body line may carry (§check-commit-subject).

§check-commit-subject gains a paragraph:

> **Each bound, where set, holds the message's width.** A width is counted in Unicode scalar values, with the line feed and any carriage return excluded. The subject is the first line. The subject bound exempts the four carve-outs the subject parse already passes, a subject opening `Merge `, `Revert `, `fixup!` or `squash!`, a lead decision. The body is every line after the first blank line, except four kinds of line. In hook mode a line opening `#` is skipped, since git's default cleanup strips it after the hook has read it; in range mode the stored message is judged as it is, since a `-m` or `-F` commit keeps its `#` lines, so the skip is hook mode's alone, a lead decision. A line holding no space is skipped, since a URL or a path cannot be wrapped. A trailer-shaped line (`<Token>: <value>`) after the body's last blank line is skipped, since git trailers are one line by definition. In hook mode, everything from a scissors line (`# ------------------------ >8 ------------------------`) on is skipped; in range mode it is not. Each line over its bound is one finding: `<file>:<line>: <n> characters, over the <subject|body> width <w>`, and in the range mode `<short-sha>:<line>: …` (gate-sdk/SPEC.md §check-commit-msg, the range mode). A value that is not a positive integer refuses at exit 2, naming the knob.
>
> - **Why two knobs.** Common conventions bound the subject tighter than the body, and a consumer may hold one without the other.
> - **Why on this gate.** It is the message-shape gate, and `check-commit-msg` is the leak guard. Shape findings belong beside the parse.

The section's invariant sentence widens from the subject alone to the subject and, where a bound is set, the body's widths. This repo binds the defaults explicitly, a lead decision: `scripts/gate-sdk-config.knobs` carries an empty `GATE_SDK_COMMIT_SUBJECT_WIDTH` and `GATE_SDK_COMMIT_BODY_WIDTH`, each under a `# spec:` line, as it binds the commit-type roster, so a move of a kit default moves no verdict here (Policy-as-choice).

### (2) The cases {design-bearing}

**Not yet applied** — `check-commit-subject`'s `good/` gains a knob file setting both bounds to 72. Its message is at the bound, with a long URL line, a trailer and a `#` line. Its `bad/` gains the same knob file and a 73-character body line. Unit tests hold the counting in scalar values on a multi-byte line, each skipped kind of line, the scissors cut in hook mode and its absence in range mode, a `#` line over the bound read in range mode, the four subject carve-outs over the bound, and the refusal of `0` and `x`.

## Producers and consumers

- **The two knobs.** Producer: the consumer's knob file or overlay, or the environment (delta 1). Consumer: `check-commit-subject`, in both modes.
- **The width finding.** Producer: the gate (delta 1). Consumers: the author in the hook, and the CI log in the range mode.
- **Point 2, roster-holding readers.** The knob rosters and the gate's invariant sentence (all deltas). Roster probe: `git grep -n -e 'GATE_SDK_COMMIT_TYPES' -- gate-sdk/SPEC.md native/src/knobs/gate_sdk.rs`.
- **Point 5, narrowing.** None by default: an empty knob bounds nothing.
- **Point 6, every member.** The bounds sit on the one message-shape gate. The leak guard is a different invariant, so it is not bound.

## Existing sections updated

Roster probe: as point 2, over the tracked tree.

- `gate-sdk/SPEC.md` §Layout and configuration — the two knob bullets (delta 1).
- `gate-sdk/SPEC.md` §check-commit-subject — the bounds paragraph and the widened invariant (delta 1).
- `native/src/gates/commit_subject.rs` — the bounds and their unit tests (deltas 1 and 2).
- `native/src/knobs/gate_sdk.rs` — the knobs' rows (delta 1); `native/src/gates/mod.rs`'s declared-knob list for the gate (`&["GATE_SDK_COMMIT_TYPES"]` today) and the `# spec:` invariant line in `gate-sdk/checks/check-commit-subject.gate` (delta 1).
- `gate-sdk/gate-tests/check-commit-subject/` — the pair's knob files and messages (delta 2).
- `scripts/gate-sdk-config.knobs` — the two knobs bound empty, each under a `# spec:` line (delta 1).
- `docs/gate-sdk/SPEC.md` — the generated mirror (delta 1).

## Retired spellings

- None — the knobs and the paragraph are additions.

## Definition of Done

- [ ] **Causal completeness** — every point of canon-kit/SPEC.md §The causal-completeness check holds for each new state, event, interface and obligation.
- [ ] **Instruction surfaces: instruction only** — the finding names the count and the bound, never the grounds.
- [ ] **Merged with no information lost** — each addition re-phrases the canonical-spec text it refines rather than appending to it.
- [ ] **Amendment deleted** — this file removed on merge (`ls gate-sdk/SPEC-*.md`).
- [ ] **Removals propagated** — `## Retired spellings` holds.
- [ ] **Deployed and run** — the build-end push's battery runs the pair green.
- [ ] **Entry moved** — `commit-msg-width-knob` moves to Done before the drain stage.
- [ ] **Gaps filed** — cross-component gaps discovered during the work filed as debt tasks (a build-time causal gap is resolved that session, not deferred).
