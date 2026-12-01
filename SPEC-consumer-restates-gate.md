# SPEC amendment: consumer-restates-gate

Pairs `consumer-restates-gate`. Content-tiering's instruction-surface sentence says an instruction surface carries instruction and never the grounds or a fact another surface owns. Its *Enforced by* clause says that sentence is read at authoring and is not gateable. That is true of the sentence at large. It is not true of the part a consumer can name. A consumer that knows the restatements its surfaces keep growing back can spell each as a pattern. This amendment adds a canon-kit gate, `check-restatement-patterns`. It reds a line matching a pattern the consumer declares, on a surface the consumer binds. Both knobs default empty, so an unconfigured consumer scans nothing.

**What the tree does today**, each bullet with the probe that settled it:

- Content-tiering's *Enforced by* names the anti-restatement gate family and says the instruction-surface sentence "is not gateable" (doctrine-kit/DOCTRINE.md, *Content-tiering / SSOT*).
- `check-docs-restatement-parity` holds a declared page's code tokens to its source README, so it asserts the opposite direction: a restatement still matches its source (canon-kit/SPEC.md §check-docs-restatement-parity).
- `check-prose-tells` assertion B reds a consumer-extended phrase list, case-insensitively, over the prose-tell surfaces. It strips inline code, and its surface set also arms the other assertions, A to F (canon-kit/SPEC.md §check-prose-tells).
- canon-kit's knobs are static array and scalar rows. A glob-array corpus knob couples as `knob:<NAME>`. A valve takes a mandatory reason in the shared exempt window (canon-kit/SPEC.md §Layout and configuration; §The shared spec adapters).
- `check-shim-restatement` reds a binding shim sharing a long n-gram with the agent file or a kit template. It is the shim-tier member of the family, and it has no consumer pattern (lifecycle-kit/SPEC.md §check-shim-restatement).
- No match for a gate reading a consumer-declared ERE list over consumer-declared instruction surfaces. The nearest members are `check-portability-floor` (an ERE roster over a corpus-pathspec knob, with a per-site valve; gate-sdk/SPEC.md §check-portability-floor) and `check-tree-terms` (over every tracked file), each bound to its own invariant and corpus, and the commit-message and strings-shape lists likewise (`git grep -n -e 'PATTERNS' -- canon-kit/SPEC.md gate-sdk/SPEC.md`).

## What changes

### (1) The gate {design-bearing} {user-facing: the entry's adopter ask as the lead filed it, 2026-12-01 — a consumer lists the restatement patterns its own surfaces must never carry and a gate reds a match, gating the declared subset; and the lead's policy-as-choice defaults, the case-sensitive match, fenced lines read, the valve spelling and exit codes as written here, and `install: zero-config` since an inert gate is the off member}

**Not yet applied** — canon-kit/SPEC.md gains §check-restatement-patterns after §check-docs-restatement-parity:

> ### check-restatement-patterns
>
> Invariant: no line of a declared surface matches a restatement pattern the consumer declares. The doctrine's instruction-surface sentence is judgment at large. The restatements a consumer can spell, such as a mechanism's knob value copied into a template or a rule's grounds pasted into an agent definition, are the decidable subset, and this gate holds them.
>
> - **Corpus:** files matching `CANON_KIT_RESTATEMENT_PATTERN_GLOBS`, an array of globs expanded like every canon-kit glob knob, default empty.
> - **Patterns:** `CANON_KIT_RESTATEMENT_PATTERNS`, an array of POSIX EREs (gate-sdk/SPEC.md §The POSIX ERE matcher), default empty. Each is a case-sensitive search over one line. A pattern the engine refuses is malformed config, refused at exit 2 by the kit's table validator.
> - **Every line is read, fenced or not.** A restated command in a fence is a restatement. Two kinds of line are held out. Generated `<!-- name:begin -->`…`<!-- name:end -->` regions are byte-gated elsewhere. A line carrying the valve with a reason is a deliberate copy.
> - **Valve:** `restatement-exempt: <reason>` on the matching line or the one above, in the shared exempt window (§The shared spec adapters). The reason is mandatory, and a reasonless valve exempts nothing and is named in the finding.
>
> **Red** is one finding per matching line and pattern: `<file>:<line>: CANON_KIT_RESTATEMENT_PATTERNS[<n>]`, then the line. The help says: replace the restated text with a pointer to the surface that owns it, and keep a copy that must stay with a `restatement-exempt:` reason. The clean line counts files, lines and patterns. An empty corpus knob or an empty pattern knob is a clean skip, `not applicable: no surface declared` or `not applicable: no pattern declared`. **Exit 3:** an unreadable file.
>
> `tier=precommit`, and the descriptor couples `knob:CANON_KIT_RESTATEMENT_PATTERN_GLOBS`. `install: zero-config`, since the empty default scans nothing, and one `# armed-by: CANON_KIT_RESTATEMENT_PATTERN_GLOBS` line, since the grammar takes one knob (gate-sdk/SPEC.md §The install disposition): an empty `CANON_KIT_RESTATEMENT_PATTERNS` is the clean line's own `not applicable: no pattern declared`.
>
> **Why a gate of its own.** `check-prose-tells`' phrase list is case-insensitive and literal, strips code, and arms six other assertions over the same surfaces. A consumer binding its instruction surfaces there would buy every prose tell with them. **Honest limit:** the gate holds what was declared. A restatement nobody spelt as a pattern, or one paraphrased past its pattern, stays the authoring read.

§Layout and configuration's knob list gains:

> - `CANON_KIT_RESTATEMENT_PATTERN_GLOBS` — array of globs, default empty: the surfaces `check-restatement-patterns` reads.
> - `CANON_KIT_RESTATEMENT_PATTERNS` — array of POSIX EREs, default empty: the restatements those surfaces never carry.

### (2) The doctrine's *Enforced by* {mechanical} {user-facing: the entry's deliverable as filed, 2026-12-01 — the rule's Enforced by clause naming the declared subset}

**Not yet applied** — *Content-tiering / SSOT*'s *Enforced by* sentence keeps its last clause and continues it:

> …and is not gateable at large; the subset a consumer declares as patterns is gated over the surfaces it binds ([canon-kit/SPEC.md](../canon-kit/SPEC.md) §check-restatement-patterns).

The rule's digest is unchanged. `doctrine-candidates-unit` edits the same file in other rules (SPEC-doctrine-candidates-unit.md), so the two land as separate hunks.

### (3) The registration and this repo's binding {mechanical}

**Not yet applied** — `canon-kit/checks/check-restatement-patterns.gate` carries the manifest, and `scripts/gates.list` registers the gate, since dogfooding here is total. This repo binds both knobs empty, because it declares no restatement pattern today. The gate runs counted-inert, and `doctor`'s armed-by report names it unarmed.

### (4) The cases {design-bearing}

**Not yet applied** — `canon-kit/gate-tests/check-restatement-patterns/`:

- **`bad/`'s** knob file declares two patterns over a template glob. It holds one match in prose, one in a fence and one under a reasonless valve, and expects exit 1 with three findings.
- **`good/`** has the same knobs. Its matches sit only inside a generated region or under a reasoned valve, and it expects the clean line's counts.

Unit tests hold the two not-applicable skips and the refusal of an ERE the engine rejects.

## Producers and consumers

- **The two knobs.** Producer: the consumer's knob file (delta 1). Consumers: the gate, the `knob:` couples token, and `doctor`'s armed-by report.
- **The finding.** Producer: the gate. Consumer: the committing session, which replaces the text with a pointer or valves it with a reason.
- **Point 2, roster-holding readers.** The canon-kit knob roster, the gate roster and the doctrine's *Enforced by* clause (all deltas). Roster probe: `git grep -n -e 'CANON_KIT_RESTATEMENT_PAGES' -e 'is not gateable' -- canon-kit doctrine-kit scripts/gates.list`.
- **Point 5, narrowing.** None: the default reads nothing.
- **Point 6, every member.** The gate reads whatever surfaces the consumer binds: templates, agent definitions and binding shims, the three the instruction-surface sentence names, or any other.

## Existing sections updated

Roster probe: as point 2, over the tracked tree.

- `canon-kit/SPEC.md` §check-restatement-patterns — new (delta 1).
- `canon-kit/SPEC.md` §Layout and configuration — the two knob rows (delta 1). Their `RESTATEMENT_` prefix is shared with `CANON_KIT_RESTATEMENT_PAGES`, a different gate's knob, and the two empty-corpus clean lines differ (`0 page(s)` there, `not applicable: …` here) (delta 1).
- `canon-kit/README.md`'s `<!-- gate-roster -->` row (held in name-parity by `check-readme-roster`), `canon-kit/smoke/install.sh`'s registration block (or a `# smoke-unregistered:` valve, `check-kit-registration`), and `native/src/gates/mod.rs`'s module and dispatch row (delta 3).
- The generated `docs/canon-kit/README.md`, `docs/check-graph.html` and `docs/enforcement.md` (docs/generated-projections.md) (delta 3).
- `doctrine-kit/DOCTRINE.md` — *Content-tiering / SSOT*'s *Enforced by* (delta 2).
- `native/src/gates/restatement_patterns.rs` — the module and its unit tests (deltas 1 and 4).
- `native/src/knobs/canon_kit.rs` — the knob rows (delta 1).
- `canon-kit/checks/check-restatement-patterns.gate` — the descriptor (delta 3).
- `scripts/gates.list` — the registration (delta 3).
- `canon-kit/gate-tests/check-restatement-patterns/` — the pair (delta 4).
- `docs/canon-kit/SPEC.md` — the generated mirror (delta 1).
- `docs/doctrine-kit/DOCTRINE.md` — the generated mirror (delta 2).

## Retired spellings

- None — the clause continues and the gate is new.

## Definition of Done

- [ ] **Causal completeness** — every point of canon-kit/SPEC.md §The causal-completeness check holds for each new state, event, interface and obligation.
- [ ] **Instruction surfaces: instruction only** — the help names the pointer and the valve, never the grounds.
- [ ] **Merged with no information lost** — each addition re-phrases the canonical-spec text it refines rather than appending to it.
- [ ] **Amendment deleted** — this file removed on merge (`ls SPEC-*.md`).
- [ ] **Removals propagated** — `## Retired spellings` holds.
- [ ] **Deployed and run** — the build-end push's battery runs the pair and the registered member green.
- [ ] **Entry moved** — `consumer-restates-gate` moves to Done before the drain stage.
- [ ] **Gaps filed** — cross-component gaps discovered during the work filed as debt tasks (a build-time causal gap is resolved that session, not deferred).
