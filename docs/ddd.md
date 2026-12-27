---
title: Domain-driven design
nav_parent: methodology
nav_child_order: 2
---

# Domain-driven design: enforcing the ubiquitous language

Domain-driven design asks a team to speak one **ubiquitous language** — a single agreed word for each concept, used identically in conversation, code, and specification. The discipline is famous and famously hard to hold: a synonym creeps in one plausible word at a time, and by the time anyone notices, the model and the vocabulary have quietly diverged.

That divergence is exactly the failure Checkwright exists to stop. A ubiquitous language is the kind of discipline prose alone cannot hold when stateless agent sessions do the writing — a fresh session was not in the room when the team chose the canonical term, so it reaches for whichever synonym reads well. But vocabulary consistency is mechanically decidable: whether a banned word appears in the tree is a question a program can answer. So it belongs to a gate, not to a reviewer's memory.

This page positions Checkwright as the enforcement layer for a ubiquitous language.

## The mechanisms

- **Banned-synonym enforcement.** A pattern file lists the synonyms that may never be committed; a gate scans every tracked file and blocks the commit when one appears. The canonical term wins because its rivals cannot land. Owned by [`gate-sdk/SPEC.md §check-tree-terms`](https://github.com/checkwright/checkwright/blob/master/gate-sdk/SPEC.md#check-tree-terms).
- **One meaning per term per context.** A lexicon lists each term with its context, its one meaning and the names it retired; the tree scan refuses a retired name and a term two lexicons define differently in one context, and `--emit term-overlap` names the words you share with the tools you use; the kits' own contexts and terms are [the domain model](domain-model.md). Owned by [`gate-sdk/SPEC.md §The lexicon`](https://github.com/checkwright/checkwright/blob/master/gate-sdk/SPEC.md#the-lexicon).
- **Comment and naming directives.** The language reaches comments and identifiers too, where a restated definition drifts from the one it copied. Comment discipline — a comment is a directive or it is deleted — is owned by [`canon-kit/SPEC.md §check-comment-tier`](https://github.com/checkwright/checkwright/blob/master/canon-kit/SPEC.md#check-comment-tier).
- **One home per definition.** A term is defined once and cited everywhere else, so there is a single place to change when the model moves. The content-tiering doctrine that makes each surface point rather than restate is owned by [`canon-kit/SPEC.md §Content tiering — the star topology`](https://github.com/checkwright/checkwright/blob/master/canon-kit/SPEC.md#content-tiering--the-star-topology).
- **Vocabulary as consumer config.** Every banned-word list here, a lexicon or a pattern file, takes the same shape: optional consumer configuration a project supplies, following the pattern [`gate-sdk/SPEC.md §check-graph`](https://github.com/checkwright/checkwright/blob/master/gate-sdk/SPEC.md#check-graph) establishes for rule content that lives outside the kit. This is the honesty clause. The kits ship generic mechanism and stay domain-neutral: no kit carries a domain word, and the coupling to any one domain — including the example below — lives in the consumer's config, never in Checkwright.

## An example

Take a fictional cargo-shipping domain — the classic domain-driven design teaching example — in which `cargo` is the canonical aggregate and `parcel` and `shipment` are synonyms the team has agreed to retire. The consumer writes a lexicon, `cargo.lexicon.list`, with one row for the term, its fields separated by tabs, shown here as `TAB`:

```
cargo TAB shipping TAB The goods one voyage carries, handled as one aggregate. TAB parcel TAB shipment
```

A retired name matches as a whole word, case folded, where `_` joins a word, so `parcel` matches `(parcel)` but not `parcel_id`, and no pattern is written by hand. A retired command form whose verb and flag other arguments may separate takes a standalone `...` between them: `tool grant ... --release` matches where the flag follows the verb on one command. `GATE_SDK_TREE_TERMS_PATTERN_FILES` stays for a shape no word list expresses.

Commit the lexicon and count what the tree still spells: run the gate binary with `--emit term-retired` while `GATE_SDK_LEXICONS` names the lexicon in its environment. Rename until it prints no `<path>:<line>:<name>` row. A migration note that names a retired name by design goes in `GATE_SDK_LEXICON_EXEMPT`; a word a pattern file bans takes its id's `# rule-exempt:` attribute instead ([`gate-sdk/SPEC.md §check-commit-msg`](https://github.com/checkwright/checkwright/blob/master/gate-sdk/SPEC.md#check-commit-msg)). Then register the tree scan, which no install profile registers for you (pass `--with-gate check-tree-terms` to `init`, or add the name to your `gates.list`), and name the lexicon in your `gate-sdk-config.knobs`:

```
GATE_SDK_LEXICONS = cargo.lexicon.list
```

From then on a session that writes `parcel` where the model says `cargo` is stopped at the commit, with the offending file and line named. Nothing in Checkwright knows what a `cargo` is; the lexicon is the consumer's, and the gate is the enforcement.

## Where to go next

- [Why Checkwright](methodology.md) — the delivery-methodology essay behind the mechanism.
- [The kits](index.md#the-kits) — one page per kit, in reading order.
