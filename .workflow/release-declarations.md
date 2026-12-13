# contract: gate-sdk/SPEC.md §upgrade-smoke — the accumulating release declaration surface; the note's declaration-bearing sections in the note's grammar, Platforms excepted since composition derives it, appended by the session landing a kit-shipped change or the one discovering its omission, composed into the release note and drained to this header at the tag.

## New and tightened gates

- `check-provenance-seam` — refuses at exit 2 a file on both its corpus and the surfaces `LIFECYCLE_KIT_AUTHORITY_CLAIM_GLOBS` names, printing the file and the two knobs that put it there (canon-kit/SPEC.md §check-provenance-seam). Problem: such a file had no passing wording, since check-authority-claim asks a dated stamp and the seam refuses a dated attribution. Probe: `checkwright-gates --only check-provenance-seam`. Narrow `LIFECYCLE_KIT_AUTHORITY_CLAIM_GLOBS` or the seam knob the line names so no file is on both.

## Knob changes

- `GATE_SDK_LEXICON_ACCEPTED_OVERLAPS` — new, the accepted-pairs lists `check-tree-terms`' overlap arm reads, each a tracked path from the repository root holding `<term> TAB <own context> TAB <tool context>` lines, default empty, which leaves the arm off (gate-sdk/SPEC.md §check-tree-terms). Problem: a word your lexicon shares with a tool's in another context was only reported by `--emit term-overlap`, so a new overlap landed unread. Probe: `checkwright-gates --emit term-overlap` prints the pairs a list would have to name. Nothing to do; name a list to make every unlisted pair red as `[TERM-OVERLAP]`, and rename any `# rule: TERM-OVERLAP` id in your pattern or deny-term lists, since the id is reserved.

## Behavior changes

- **The kits' lexicon holds their whole term list** — `gate-sdk/templates/lexicon.list` grows from twelve rows to the full term list, grouped under comment lines by bounded context; `iteration stage`, `scope stage`, `roadmap track` and `test lane` replace the bare `stage`, `scope`, `track` and `lane` rows, and `handback` now means a dispatched session's report to its dispatcher (gate-sdk/SPEC.md §The lexicon). Problem: with twelve terms, `--emit term-overlap` could not compare a consumer's vocabulary with the kits'. Probe: `checkwright-gates --emit term-overlap` with the template named in `GATE_SDK_TOOL_LEXICONS` prints each word your lexicon shares with the kits'. Nothing to do; your own `stage`, `scope`, `track` or `lane` pairs with no row of the kits', and each word both lexicons hold prints one.
