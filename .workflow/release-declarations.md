# contract: gate-sdk/SPEC.md §upgrade-smoke — the accumulating release declaration surface; the note's declaration-bearing sections in the note's grammar, Platforms excepted since composition derives it, appended by the session landing a kit-shipped change or the one discovering its omission, composed into the release note and drained to this header at the tag.

## New and tightened gates

- `check-duplicate-text` — a run starting inside a span already reported, which a different earlier unit carries further, is now reported at its own start and full length, where it was reported short from a later word. Two files resolving to distinct targets whose names are not UTF-8 are now two files, where they could collapse into one and pass unread. A tree that red before still reds, possibly with one more finding; nothing to do beyond collapsing the copies it names.

## Knob changes

- `DELEGATION_KIT_FOREIGN_SPEND_CMD` — new: each foreign adapter's spend extractor, indexed `<adapter>=<word>` elements with `@RUN_DIR@` the turn's run directory, run after every spawned turn of `--foreign-run` and `--foreign-resume` and printing the turn's `tokens_in=` `tokens_out=` `tokens_cached=` `tokens_cache_write=` `cost=`. Default empty, which leaves every usage field `-`; the kit ships no extractor.

## Behavior changes

- **`--foreign-run` and `--foreign-resume`** — the verdict line gains `wall_ms=<ms|->` directly after `exit=`: the adapter's own wall-clock in whole milliseconds, from its spawn to its exit or, on a timeout, to its reap after the kill, `-` wherever `exit` is. After it come five usage fields, `tokens_in=` `tokens_out=` `tokens_cached=` `tokens_cache_write=` `cost=`, each an integer (a USD decimal for `cost`) or `-`, filled only where `DELEGATION_KIT_FOREIGN_SPEND_CMD` gives the adapter an extractor; a failing extractor leaves them `-`, the verdict unchanged, with one `spend:` notice on standard error. A caller reading the line's `key=value` pairs needs nothing; one matching a fixed prefix that runs past `exit=` takes the new fields.
