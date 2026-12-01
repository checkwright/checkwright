# contract: gate-sdk/SPEC.md §upgrade-smoke — the accumulating release declaration surface; the note's declaration-bearing sections in the note's grammar, Platforms excepted since composition derives it, appended by the session landing a kit-shipped change or the one discovering its omission, composed into the release note and drained to this header at the tag.

## New and tightened gates

- `check-docs-cmd` — arms B and C read a paragraph's code spans across its wrapped lines, so a retired knob or a retired cited path on a wrapped span's second line now reds, reported at the line the span opens on; correct it or valve it (canon-kit/SPEC.md §The shared spec adapters).
- `check-docs-restatement-parity` — reads a paragraph's code spans across its wrapped lines, so a page token on a wrapped span's second line that its README lacks now reds; restate it there or drop it (canon-kit/SPEC.md §The shared spec adapters).
- `check-audit-roster` — assertion E reads a `prompt:`'s index mode, so a `prompt:` naming a submodule root reds where it passed before. Name the file the class sweeps from (lifecycle-kit/SPEC.md §check-audit-roster).
- `check-license-line`, `check-rust-orphan-module` — a TOML string carrying a raw control character TOML forbids, U+0000 to U+001F but tab and U+007F, is now refused as a value the gate cannot read, where it was taken as written; escape the character (installer/SPEC.md §init).

## Knob changes

- `GATE_SDK_UPDATE_SCOPE` — new: which upstreams the update check may read, `shared-host` for one on the host of a remote of this repository or with no host, `any-host` for any; the validator refuses any other value at exit 2. Default `shared-host`. Set `any-host` to keep the check in a tree with no remote on the upstream's host (installer/SPEC.md §The update notice).

## Behavior changes

- **The update check** — under the default `GATE_SDK_UPDATE_SCOPE`, a tree with no remote on the upstream's host no longer probes it; `doctor` reads `latest       not checked — no remote of this repository is on <host> (GATE_SDK_UPDATE_SCOPE is shared-host)`, and `init` prints its update-check statement only where the check would probe. Set `GATE_SDK_UPDATE_SCOPE = any-host` to probe from every tree (installer/SPEC.md §The update notice).
- **`init` and `update`, a kit directory outside the selection** — a payload kit directory on disk that the selection leaves out is named under `<n> kit director(y|ies) on disk outside the selection:`, with a `help:` line naming `--with-kit <kit>` and `git rm -r <kit>/`; nothing is removed. Nothing to do (installer/SPEC.md §Selecting kits and gates).
- **`init --dry-run`** — a registry the run keeps is planned under the kept heading alone, never also among the files it would write. Nothing to do (installer/SPEC.md §init).

- `check-gate-tamper` — assertion A counts the installer's seeded CI workflow, `.github/workflows/gates.yml` at the toplevel, as meta-layer at its reader beside `checkwright.lock`, so the commit `init` makes and an update re-seeding the workflow judge clean under `--range`. Nothing to do; a workflow the installer did not seed is still product code unless your `DELEGATION_KIT_META_PATHS` names it (delegation-kit/SPEC.md §Verify after every agent commit).
- **The CI workflow seed** — `init` writes `.github/workflows/gates.yml` only when a remote of the repository is on `github.com`, and otherwise prints `init: .github/workflows/gates.yml not seeded — no remote of this repository is on github.com.`; a re-run after adding a GitHub remote seeds it. `--without-seed <path>`, under `init` and `update`, declines a create-once seed (the queue file, an evidence manifest, the workflow-state file or the CI workflow), recorded in `checkwright.lock` so later runs keep it declined; a declined file already there is left for you to remove. A release before this one ignores the record and re-seeds once (installer/SPEC.md §Selecting kits and gates).
