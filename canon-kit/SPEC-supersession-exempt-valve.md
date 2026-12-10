# SPEC amendment: supersession-exempt-valve

Pairs `supersession-exempt-valve`. canon-kit/SPEC.md §check-supersession's `spelling` kind is present while any tracked file in its corpus carries the literal, and the only way to hold a legitimate surviving mention out is a whole-path `CANON_KIT_RETIRED_SPELLING_EXCLUDE` glob, which blinds the gate to the rest of that file. This amendment adds a per-line valve, `supersession-exempt: <reason>`, in the shared exempt window, the reason mandatory, as `command-liveness-exempt:` takes it.

**Direction (the entry's deliverable, scope, not a ruling):** a `supersession-exempt: <reason>` valve in the shared exempt window, the reason mandatory, as `command-liveness-exempt` takes it; set with `exemption-width-policy`, whose `file` policy pushes a wide exclude glob onto this per-line route.

**What the tree does today**, each bullet with the probe that settles it:

- §check-supersession names no valve, and its `spelling` kind is decided by the first byte-for-byte occurrence in the corpus. Probe: `git grep -n "Valve" -- canon-kit/SPEC.md` lists no line in §check-supersession; `git grep -n "first_at" -- native/src/gates/supersession.rs` shows the one read.
- The gate's source carries no exempt marker. Probe: `git grep -n "exempt" -- native/src/gates/supersession.rs` exits 1.
- The precedent valve reads through `task_path_claim::valve_reason`, marks a reasonless valve's two lines, and names it in the finding. Probe: `git grep -n "valve_reason\|reasonless" -- native/src/gates/command_liveness.rs`.
- The shared exempt window is the flagged line or the one above, the marker a kit literal matched as a substring. Probe: `git grep -n "shared exempt window" -- canon-kit/SPEC.md`.
- A site valve that may sit in a code comment is on §check-comment-tier's built-in roster, as `rule-id-exempt:` is. Probe: `git grep -n '"rule-id-exempt:"' -- native/src/gates/comment_tier.rs`.
- The fixture pair's expected findings omit the spelling itself, since `expect.txt` is in the corpus. Probe: `head -4 canon-kit/gate-tests/check-supersession/bad/expect.txt`.

## What changes

### (1) The valve {mechanical} {user-facing: the entry's deliverable, a line carrying `supersession-exempt: <reason>`, or the line below it, no longer makes a spelling present}

**Not yet applied.** canon-kit/SPEC.md §check-supersession's `spelling` bullet is re-phrased whole:

> - `spelling` — a literal: present while a tracked file carries it, byte for byte, at an occurrence no valve exempts. The corpus is the tracked tree less the record itself (named by absolute path or relative, it is held out alike), the amendment set (`CANON_KIT_AMENDMENT_GLOB`), and `CANON_KIT_RETIRED_SPELLING_EXCLUDE`, the history-bearing surfaces. **Valve:** `supersession-exempt: <reason>`, in the shared exempt window (§The shared spec adapters), exempts an occurrence on its own line or the line below, the occurrence's line being the line its first byte sits on. The reason is mandatory: a valve without one exempts nothing, and the finding names it. A file stays in the corpus around a valved line, so a migration note or a changelog line keeps its mention and the rest of the file is still read.

The finding paragraph is re-phrased: a spelling names its first **unexempted** occurrence as `<path>:<line>`, and where that occurrence sits in a reasonless valve's window the finding adds ` (its supersession-exempt valve carries no reason)`. The clean line gains the valved occurrences, after the pending count: `<n> subject(s) armed and gone, <m> pending, <v> occurrence(s) valved, through …`, so a subject held gone only by valves reads as such.

The `present` read in `native/src/gates/supersession.rs` walks every occurrence of the needle in each corpus file in path order, skips one inside a reasoned valve's window, and returns the first it does not skip; the valve's window is read off the file's lines through `task_path_claim::valve_reason` with the marker `supersession-exempt:`, as `command_liveness.rs` reads its own.

### (2) The comment-tier roster {mechanical}

**Not yet applied.** A spelling may survive in a code comment, so the marker is a site valve on §check-comment-tier's built-in roster. canon-kit/SPEC.md §check-comment-tier's site-valve bullet gains `supersession-exempt: <reason>` (§check-supersession) beside `rule-id-exempt: <reason>`, and `native/src/gates/comment_tier.rs`' directive list gains `"supersession-exempt:"`. The token does not nest inside ordinary vocabulary, the roster's naming rule.

### (3) The cases {mechanical}

**Not yet applied.** The pair grows, each case reached through the existing done slug `retire-widget`:

- `good/` gains a component file carrying `frobnicate the legacy widget` on a line under a reasoned `<!-- supersession-exempt: … -->`, and another carrying it on the valve's own line, so the subject stays armed and gone and the clean line reads `2 occurrence(s) valved`;
- `bad/` gains a file whose first occurrence sits under a reasonless valve and is named with the reasonless clause, and the existing `component/notes.md` stays the bad occurrence a valve two lines above it does not reach.

canon-kit/SPEC.md §check-supersession's pair bullets are re-phrased to name the valved and reasonless cases. The crate's unit test holds the window: a valve on the line two above an occurrence exempts nothing.

### (4) The route a refused exclude glob takes {mechanical}

**Not yet applied, and it depends on `exemption-width-policy` landing.** That amendment's refusal names a fix per exemption-class knob. For `CANON_KIT_RETIRED_SPELLING_EXCLUDE` the fix names this valve for `check-supersession`'s spelling kind. This amendment lands the valve first, the width policy's refusal text second, in the same build. Absent the width policy the valve stands alone, and absent the valve the width policy's fix names the bound form only.

## Producers and consumers

- **The valve marker.** Producer: a consumer's tracked file, on the occurrence's line or the one above. Consumers: `check-supersession`'s `spelling` read; `check-comment-tier`, which blesses it as a site valve.
- **The valved count.** Producer: the `spelling` read. Consumer: the clean line alone.
- **Point 2, roster-holding readers.** §check-comment-tier's site-valve bullet and `comment_tier.rs`' directive list. Probe: `git grep -n "rule-id-exempt" -- canon-kit/SPEC.md native/src/gates/comment_tier.rs`.
- **Point 5, narrowing.** The valve narrows what reds: a valved occurrence no longer makes its subject present. It is the consumer's own mark, one line at a time, with a mandatory reason. `check-amendment-retired-spelling` reads the same corpus through `spec::spelling_corpus` and is unchanged, since the entry scopes the valve to `check-supersession`; that gate keeps its own bullet valve.

## Existing sections updated

Roster probe: `git grep -ln "check-supersession\|rule-id-exempt" -- . ':!TASK-QUEUE.md' ':!.workflow' ':!docs/posts' ':!CHANGELOG.md'`.

- `canon-kit/SPEC.md` §check-supersession — the `spelling` bullet, the finding and clean line, and the pair bullets (deltas 1 and 3).
- `canon-kit/SPEC.md` §check-comment-tier — the site-valve bullet (delta 2).
- `native/src/gates/supersession.rs` — the valved occurrence read, the reasonless clause, the clean line's count and the unit test (deltas 1 and 3).
- `native/src/gates/comment_tier.rs` — the directive list (delta 2).
- `canon-kit/gate-tests/check-supersession` — the valved and reasonless cases and the clean line (delta 3).
- `docs/canon-kit/SPEC.md` — the generated mirror (all deltas).
- `docs/llms-full.txt` — the generated projection, regenerated with `--emit llms --write` (deltas 1 and 2).

## Retired spellings

- None — the valve is added beside the spelling read, whose rule stands with the exemption added.

## Definition of Done

- [ ] **Causal completeness** — every point of canon-kit/SPEC.md §The causal-completeness check holds for each new state, event, interface and obligation.
- [ ] **Instruction surfaces: instruction only** — the gate's `help:` line is unchanged, since a valve is the consumer's choice and not the fix the help names.
- [ ] **Merged with no information lost** — the valve, its window and its count are stated once, in §check-supersession.
- [ ] **Amendment deleted** — this file removed on merge (`ls canon-kit/SPEC-*.md`).
- [ ] **Removals propagated** — `## Retired spellings` holds, and `check-amendment-retired-spelling` runs green.
- [ ] **Entry moved** — `supersession-exempt-valve` moves to Done before the drain stage.
- [ ] **Gaps filed** — cross-component gaps discovered during the work filed as debt tasks (a build-time causal gap is resolved that session, not deferred).
