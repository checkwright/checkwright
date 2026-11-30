# contract: gate-sdk/SPEC.md §upgrade-smoke — the accumulating release declaration surface; the note's declaration-bearing sections in the note's grammar, Platforms excepted since composition derives it, appended by the session landing a kit-shipped change or the one discovering its omission, composed into the release note and drained to this header at the tag.

## Knob changes

- `DELEGATION_KIT_FOREIGN_KILL_GRACE` — new: the seconds between `SIGTERM` and `SIGKILL` when a foreign run stops a spawned program's group, an integer from `0` to `300`, `0` sending `SIGKILL` alone; default `30`, read on unix only. Nothing to do (delegation-kit/SPEC.md §Layout and configuration).

## Behavior changes

- **`--foreign-run` / `--foreign-resume`** — every program the two arms spawn (the adapter, the spend extractor, the usage producer) now runs as its own process group, or Windows job, and that group is stopped at the program's exit as well as at its bound: `SIGTERM`, then `DELEGATION_KIT_FOREIGN_KILL_GRACE` seconds (new knob, default `30`, `0` to `300`, unix only), then `SIGKILL`; on Windows the job is terminated with no grace. A helper an adapter backgrounds no longer outlives its turn. A `SIGINT`, `SIGTERM` or `SIGHUP` reaching the arm while a group runs is forwarded to that group, and the arm then ends by that signal with no line. Nothing to do unless an adapter relied on a child outliving its turn (delegation-kit/SPEC.md §The foreign-vendor run, **The stop**).
