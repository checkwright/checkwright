# contract: gate-sdk/SPEC.md §upgrade-smoke — the accumulating release declaration surface; the note's declaration-bearing sections in the note's grammar, Platforms excepted since composition derives it, appended by the session landing a kit-shipped change or the one discovering its omission, composed into the release note and drained to this header at the tag.

## New and tightened gates

- `check-command-liveness` — a new canon-kit gate, off until a consumer declares its corpus and a resolver: a command named in an inline code span of the declared prose still resolves, against a verb tree read from a list file or a bounded command, and a `PATH` arm whose span shape the consumer selects. Nothing to do unless you register it and arm it with `CANON_KIT_COMMAND_LIVENESS_GLOBS`.
- `check-gate-substrate-parity` — reds after upgrading through assertion I, which holds every gate the binary carries for a kit you vendor to be registered in your `gates.list` or declared `# unregistered:` there. If you vendor canon-kit, the new `check-command-liveness` is such a gate: register it, since its battery run is a clean skip until you name a corpus, or declare `# unregistered: check-command-liveness — <reason>`.
- `check-knob-citation` — a front-matter line opening a backtick fence, such as a YAML list item whose value opens on three backticks, no longer hides the rest of the page from it, so a restated knob value below such a line now reds.
- `check-unmarked-claim` — reads the body under a front-matter block whose YAML holds a fence-opening line, which that line used to hide, so an unmarked claim there now reds.
- `check-prose-enum` — the same front-matter fence line now hides nothing, and a partial enumeration in the page body it hid is reported.
- `check-manifest-count` — both arms read past a fence-opening front-matter line, the lead-in arm included, so a restated total or a miscounted lead-in it hid now reds.
- `check-provenance-seam` — a kit SPEC whose front matter carries a fence-opening line is read whole, so a provenance marker the line hid now reds.

## Knob changes

- `CANON_KIT_COMMAND_LIVENESS_GLOBS` — new: an array of globs, default empty, naming the files `check-command-liveness` reads.
- `CANON_KIT_COMMAND_LIVENESS_EXCLUDE` — new: an array of globs, default empty, dropping files from that corpus.
- `CANON_KIT_COMMAND_LIVENESS_VERBS_FILE` — new: a repository-root-relative list file, one verb path per line, default empty.
- `CANON_KIT_COMMAND_LIVENESS_VERBS_CMD` — new: a command knob printing that list, spawned once under a bound, default empty; at most one of the two verb sources is set.
- `CANON_KIT_COMMAND_LIVENESS_VERBS_TIMEOUT` — new: positive integer seconds bounding the command, default `10`.
- `CANON_KIT_COMMAND_LIVENESS_PATH` — new: `off`, `multi` or `all`, the spans the `PATH` arm reads, default `off`.

## Behavior changes

- **`--foreign-run` and `--foreign-resume`** — a turn whose status a wait error lost, as when the kernel reaps the adapter under an ignored `SIGCHLD`, now reports as spawned: `exit=unknown`, its `wall_ms`, the spend extractor run and a `@FAILED_RUN@` producer called, failing as `cannot wait for <program>: <error>` unless the clone's shape refuses first, which still reports `REFUSED`; it read `exit=- wall_ms=-` before. `wall_ms` now starts at the adapter's spawn, after the prompt and output files are opened and the program resolved. A reader of the line that matches `exit=` values adds `unknown`.
- **The manifest-prose walk's members** — `check-prose-bounds`, `check-prose-tells`, `check-knob-citation`, `check-unmarked-claim`, `check-prose-enum`, `check-manifest-count` and `check-provenance-seam` now hold a `~~~` fenced block out as they hold a backtick one, so a finding inside a tilde fence clears. `check-prose-bounds` and `check-prose-tells` also hold the front-matter block out, so a metadata value no longer reads as prose there; the other five keep reading it.
