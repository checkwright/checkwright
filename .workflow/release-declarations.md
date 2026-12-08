# contract: gate-sdk/SPEC.md §upgrade-smoke — the accumulating release declaration surface; the note's declaration-bearing sections in the note's grammar, Platforms excepted since composition derives it, appended by the session landing a kit-shipped change or the one discovering its omission, composed into the release note and drained to this header at the tag.

## Knob changes

- `DELEGATION_KIT_CONTEXT_HANDOFF_BANDS` — new: how many advisories each further hand-off size past the size brings, default 4, so the cadence is unchanged (delegation-kit/SPEC.md §The context-size check). Problem: the advisory's cadence was fixed at a quarter of the size. Probe: none decides it, since the default keeps the cadence and a consumer opts in.

## Behavior changes

- **`--emit compaction-census`** — a log it cannot read now exits 3 with the log untouched, where an unreadable or non-UTF-8 log read as empty and the rewrite replaced it with the run's lines alone; only a missing log starts empty (drift-kit/SPEC.md §The compaction census, Exit). Problem: a census run over a log it could not read destroyed the log's history, every other session's lines. Probe: `ls -l "$DRIFT_KIT_COMPACTION_LOG"` and `file` on it; a log your account can read changes nothing. Nothing to do.
- **`--emit context-census --all` and `--emit compaction-census --all`** — a sessions dir that exists and cannot be listed, or a session's `subagents` dir the listing cannot open, now exits 3, where each exited 0 over an empty census (delegation-kit/SPEC.md §The context-size check, Exit; drift-kit/SPEC.md §The compaction census, Exit). Problem: an unlistable dir read as no session past the size and no compaction. Probe: `ls "$DELEGATION_KIT_SESSIONS_DIR" >/dev/null` (and `$DRIFT_KIT_SESSIONS_DIR`); a dir your account lists changes nothing. Nothing to do.
