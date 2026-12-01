# contract: gate-sdk/SPEC.md §upgrade-smoke — the accumulating release declaration surface; the note's declaration-bearing sections in the note's grammar, Platforms excepted since composition derives it, appended by the session landing a kit-shipped change or the one discovering its omission, composed into the release note and drained to this header at the tag.

## New and tightened gates

- `check-close-surfaces` — reads each literal `.gitignore` line naming a direct member of the workflow directory as a capture-tier member before any run writes it, so an undeclared one reds at the commit adding the ignore line, its row `absent` and `ignored`; a glob line, a bare name above the directory and the per-clone excludes still name no member until a file matches. Add a `close-surface:` declaration for any such member your tree ignores and has not declared (lifecycle-kit/SPEC.md §The close-surface roster).
- `check-authority-claim` — new, `install: on-surface`: on the surfaces you bind, a ruling claim must name a ruling your record holds or once held, and a stamped-class claim must carry its `, <date>` stamp. No kit markdown may fix an authority you bind through a slot. It is inert until a claim pattern is bound. Register it and bind the four knobs below to arm it (lifecycle-kit/SPEC.md §check-authority-claim).
- `check-gate-substrate-parity` — reds after upgrading through assertion I, which holds every gate the binary carries for a kit you vendor to be registered in your `gates.list` or declared `# unregistered:` there. If you vendor lifecycle-kit, the new `check-authority-claim` is such a gate: register it, since its battery run is a clean not-applicable line until you bind a claim pattern, or declare `# unregistered: check-authority-claim — <reason>`.

## Knob changes

- `LIFECYCLE_KIT_AUTHORITY_CLAIM_GLOBS` — new: the path globs `check-authority-claim` arms A and B scan. Default empty. Nothing to do (lifecycle-kit/SPEC.md §check-authority-claim).
- `LIFECYCLE_KIT_RULING_CLAIM_RE` — new: the phrasings that claim a ruling, arm A; binding one with an empty `LIFECYCLE_KIT_RULING_RECORD` exits 2. Default empty. Nothing to do (lifecycle-kit/SPEC.md §check-authority-claim).
- `LIFECYCLE_KIT_STAMPED_CLASS_RE` — new: the phrasings of a class whose claim owes its `, <date>` stamp, arm B. Default empty. Nothing to do (lifecycle-kit/SPEC.md §check-authority-claim).
- `LIFECYCLE_KIT_BOUND_AUTHORITY_RE` — new: the phrasings that fix a slot-bound authority in kit text, arm C. Default empty. Nothing to do (lifecycle-kit/SPEC.md §check-authority-claim).

## Behavior changes

- **`init` / `update`** — the source-tree refusal reads `native/Cargo.toml`'s package name in TOML's one-line spellings, so a name spelled with a trailing comment, as a literal string, or under a spaced or commented `[package]` header is the third mark too, where only the plain spelling was before. A name or key spelled with a `\u` escape still reads as no name. Nothing to do: a consumer's own crate bears another package name (installer/SPEC.md §init).
- **`--foreign-run --workspace`** — after a configured outbound check, the prompt is re-hashed against the hash recorded before the check, and a prompt the check changed, or left unreadable, fails the run as `FAILED (outbound check changed the prompt)` at exit 2 with nothing sent. Nothing to do unless your check rewrites the prompt; have it judge the prompt rather than edit it (delegation-kit/SPEC.md §A caller-given workspace).
- **`--foreign-resume`** — a resumed turn's report is now judged before the spend extractor runs, as an open and a workspace run already judged it, so an extractor writing `report.txt` no longer moves the verdict. Nothing to do (delegation-kit/SPEC.md §The foreign-vendor run).
