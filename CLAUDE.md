# CLAUDE.md — Checkwright

Checkwright packages a coding-agent-assisted delivery methodology as installable kits; the kit map is [docs/kits.md](docs/kits.md). The **local-only, untracked** companion brief `BRIEF.local.md` carries the seam boundary, identity/namespace ownership and forward design memory — read it before roadmap or seam work.

This repo is public: no local paths, private repo/project names, accounts, or internal session/commit references in tracked files or commit messages — including the harness's `Claude-Session:` and `Co-Authored-By:` trailers.

## The provenance seam (never cross it)

A kit ships generic mechanism only — the two barred classes, the consumer-config pattern (`check-graph` / `scripts/graph-vocab.knobs` here) and the voice-not-content discriminator are gate-sdk/SPEC.md §The provenance seam, the one home every vendoring tree carries; a kit SPEC cites that section, never this one. **This project's provenance is the second class**: a dated operator stamp, a `TRAJECTORY.md`, queue-slug or `BRIEF.local.md` pointer, a refused alternative's grounds carried as provenance — belong in git history, never in a kit SPEC, which states the rule and its engineering grounds undated. This is a privacy boundary before it is a design one: a kit literal carrying a private vocabulary publishes it.

## This repo is governed by its own kits

The gates in [`scripts/gates.list`](scripts/gates.list) run on this tree — dogfooding is day-one and total, nothing exempt as unread by adopters (`operator 2026-09-25`), though *which* gates register is a tuning decision here as for any consumer (`operator 2026-09-10`). Every command below runs the gate binary at `GATE_SDK_NATIVE_BIN` (`bash gate-sdk/bin/run-gates.sh <arm>` resolves it). Before committing, run the full battery (`--run`) and the fixture suite of every kit the edit *reaches* — for a shared `native/src` module, every kit whose gates it implements, never the kit you edited; runner per kit in [README.md](README.md) §This repo, governed.

The git index is shared with any concurrent session: commit with `git commit -o <paths>`, which takes only those paths; `git add` new files first.

Internal work lands as **direct commits to master and never rides a pull request** — the PR channel is inbound-only, for external contributors. A master push is verified against the remote oracle: watch every binding run it triggers to green (the `advisory` run is read at release) before calling the push done — within the close binding's `push-budget` (`.claude/commands/close.md`). A finished run is read free with `gh run view <id> --log`; a new round is owed only for facts never printed. Commits accumulate locally and ride one watched push at close; a release tag earns the second run (`publish`). Every push also costs a `pages-build-deployment`, so drip-pushing multiplies the wall-clock. Never hand-dispatch `site-health` — it runs on a schedule.

One iteration per hardening or roadmap unit. The stage cursor has exactly one source, the last stamp in `.workflow/WORKFLOW-STATE.txt`, and stage motion never writes the queue (`check-stage-evidence` / `check-stage-entry` enforce the stamp protocol; `check-lifecycle-registration` holds the block below in lockstep with the machine).

<!-- lifecycle-kit:begin -->
The repo runs lifecycle-kit's iteration state machine on `TASK-QUEUE.md` — one stage session per stage, each invoking its skill: `/scope` `/spec` `/align` `/build` `/validate` `/close`. The state machine, its stamp protocol, and the per-stage contracts: [lifecycle-kit/SPEC.md](lifecycle-kit/SPEC.md).

- **Gap capture (any mid-iteration session):** a gap, task or defect goes to the gate binary's `--emit file-gap "<gap>"`, never a queue edit (lifecycle-kit/SPEC.md §The committed gap inbox).
- **Recurrence stamping (any session that judges one):** stamp a finding that recurred with `--queue recur <slug>`, in the commit you are already making. A session that may not write the queue files the judgment and its grounds as a gap bullet instead (lifecycle-kit/SPEC.md §The committed gap inbox).
- **Survey capture (any stage session):** read the survey record, `.workflow/survey-record.md`, and run its witness before buying a survey. Land one a later stage will want before acting on it, with `--emit file-survey "<question>" "<corpus>" "<oracle>" "<inferred>" "<finding>"` (lifecycle-kit/SPEC.md §The survey record).
<!-- lifecycle-kit:end -->

<!-- drift-kit:knowledge-friction:begin -->
- **Knowledge-friction capture (any session):** the moment you re-derive a fact no doc owns, off an implementation, a gate's source, a commit, or a prior or sibling deliverable, stamp it with the gate binary's `--emit kfric "<fact>" "<surface>"`, which appends `<date> <fact> ← <surface>` to `.workflow/knowledge-friction.log`. Deferred capture is no capture (drift-kit/SPEC.md §The knowledge-friction loop).
<!-- drift-kit:knowledge-friction:end -->

The git hooks are **placed, never tracked** — `--install-hooks` puts the gate binary under each hook's name in the clone's git directory, per clone, and it reads the `# graph:` manifests at commit time. Every generated projection is rostered with its trigger, its regen command and the wide fan-outs in [docs/generated-projections.md](docs/generated-projections.md); each freshness gate prints its own command on red.

New gates here are **born native** — a Rust module, a `.gate` descriptor and a `good/`+`bad/` fixture pair; no gate is permanently shell, and a shell gate needs a cause from a live exception class, stated in its own SPEC section (gate-sdk/SPEC.md §The port-candidate criteria). The four contracts (output, fail-closed, fixture-pair, self-lint) are [gate-sdk/SPEC.md](gate-sdk/SPEC.md)'s, enforced by the meta-gates, and the port oracle (gate-sdk/SPEC.md §port-blockers) answers for the battery and, with `--tree`, for the project. A red gate is fixed, never bypassed with `--no-verify` except as a one-off with cause.

Comments are directives, else deleted — a passing `check-comment-tier` is the floor, not licence to keep a comment. Blessing a restatement (relocating prose behind a `spec:` or `comment-tier-exempt:` tag rather than deleting it) is itself the defect; the doctrine and the one-line-binding rule for `spec:` live in [canon-kit/SPEC.md](canon-kit/SPEC.md) §check-comment-tier.

<!-- doctrine-kit:begin -->
## Delivery doctrine

The cross-kit delivery rules live in [doctrine-kit/DOCTRINE.md](doctrine-kit/DOCTRINE.md) — re-vendor to upgrade. The always-loaded maintenance rules, one line each; the doctrine adds an engineering-craft section behind the link:

- **Content-tiering / SSOT** — one content tier per surface; point, never restate.
- **Enforcement-first** — the fix and the gate that catches it land in one unit; removing the duplication outranks gating it.
- **De-literalization** — prose cites names; code or the owning SPEC owns values.
- **Derivation-first** — derive the derivable (a roster, a count), never maintain it; a needed copy is generated and freshness-gated.
- **Always-loaded shape** — one line per rule here; the mechanism behind the pointer.
- **Load-trigger residency** — resident only when no stage, skill, or tool loads it.
- **Widest-true-tier placement** — the widest tier true for every reader of it.
- **Oracle-first** — run the gate, never emulate it; a red run is the feedback channel.
- **Spec-over-precedent** — the owner doc is ground truth; history answers what happened, never what is correct.
- **Gap disposition** — a gap you defer is costed and filed, never flagged-and-skipped, and leaves only by its own verdict.
- **Scope-gated intake** — a mid-session initiative is filed as a costed Deferred entry by default, never started; work enters only through scope or the bound ruler's hotfix of an impacting failure, minimal and test-and-doc-complete in one commit; a debt-shaped gap is no initiative, fixed at close's drain.
- **Probe-before-assertion** — a claim a cheap command or on-disk evidence settles is probed over the corpus it ranges over before it is asserted or relayed; inferred is for evidence out of reach.
- **Policy-as-choice** — a kit ships a calibration as a consumer-selectable set, off among them, never its author's one choice; each consumer binds its own.
- **Adopt, then feed back** — adopt what a relied-on product owns, searched infrastructure-first and asked of its owner; send its gaps to that owner with a data-free repro; a stopgap carries its retirement trigger.
- **Absence statements** — state an absence only where a reader must know it was considered, and then as a token; elsewhere omit it: an empty section is its heading alone.
<!-- doctrine-kit:end -->

## Conventions established in gate-sdk (keep every kit consistent)

- **Registry, not array:** gates register by name in `gates.list`, resolving consumer-first with kit shadowing — resolution order and the kit-dirs knob: gate-sdk/SPEC.md §Layout and configuration.
- **Config via env:** every kit takes `<KIT>_<KNOB>` with this repo's layout as the defaults; each kit's SPEC owns its knob roster and values.
- **Self-contained artifacts:** emitted HTML inlines its CSS and no kit output references an asset outside the kit — the one sanctioned exception and its honest limit: gate-sdk/SPEC.md §check-graph.
- **Kit-landing checklist:** README + SPEC.md, fixtures for every shipped gate, `smoke/`, and `gates.list` registration where applicable — gate-sdk/SPEC.md §Consumer smoke owns it.
- **Adopter constraints:** git the only unconditional floor member, every major OS natively, opacity, footprint, no toolchain assumed, an interpreter surface shrunk to the dual-implemented unavoidable — gate-sdk/SPEC.md §The adopter constraints owns each with its grounds.

## Agent execution (all stages)

Delegation is pre-authorized for read-heavy audits and mechanical rename/merge sweeps.

<!-- delegation-kit:protocol-pointer:begin -->
Before you dispatch an agent, invoke `/agent-execution`: the delegation protocol, its safety rules and its resume-journal mechanics load behind that trigger and are resident nowhere else (delegation-kit/SPEC.md §One template, a resident pointer).
<!-- delegation-kit:protocol-pointer:end -->

<!-- delegation-kit:wait-in-turn:begin -->
<!-- delegation-kit-clause-trim: a dispatched session here loads its agent definition, which carries or trims this clause by role -->
<!-- delegation-kit:wait-in-turn:end -->

<!-- delegation-kit:producer-record:begin -->
<!-- delegation-kit-clause-trim: a dispatched session here loads its agent definition, which carries or trims this clause by role -->
<!-- delegation-kit:producer-record:end -->

<!-- delegation-kit:durable-findings:begin -->
<!-- delegation-kit-clause-trim: a dispatched session here loads its agent definition, which carries or trims this clause by role -->
<!-- delegation-kit:durable-findings:end -->

<!-- delegation-kit:isolated-child:begin -->
<!-- delegation-kit-clause-trim: a dispatched session here loads its agent definition, which carries or trims this clause by role -->
<!-- delegation-kit:isolated-child:end -->

<!-- delegation-kit:resume-journal:begin -->
<!-- delegation-kit-clause-trim: a dispatched session here loads its agent definition, which carries or trims this clause by role -->
<!-- delegation-kit:resume-journal:end -->

<!-- delegation-kit:child-return:begin -->
<!-- delegation-kit-clause-trim: a dispatched session here loads its agent definition, which carries or trims this clause by role -->
<!-- delegation-kit:child-return:end -->

## Housekeeping

- `.tmp/` is gitignored disposable scratch the scope boundary wipes; `.metric/` is gitignored persistent, account-bearing measurement, **never committed**; `.workflow/` holds tracked projections beside gitignored capture (gate-sdk/SPEC.md §The workflow directory).
- Local-only and gitignored: `BRIEF.local.md` (private brief), `ENV.local.md` (machine profile, context-kit/SPEC.md §bin/env-probe) and `OPS.local.md`. Consult `OPS.local.md` before any domain, repo-settings, release or push work; run its account step before **any GitHub write**, per write, never per session.
- `reserve/` holds the crates.io name-reservation placeholder — do not develop in it.
- `native/` is the gate binary's Rust crate and **not a kit** (no `checks/`, no `smoke/`). The commit-time obligation is `bash gate-sdk/bin/build-native.sh` **plus** the battery; neither discharges the other, and an editor diagnostic discharges neither (gate-sdk/SPEC.md §Porting a gate to the binary substrate).
- The governed repo-meta pinned in `scripts/core-files.list` is tracked and gated like any doc; the fixture is the unit of contribution, so edit the guide, not GitHub UI settings.
- `ROADMAP.md` is a generated root projection of this queue's curated `[roadmap:]` tags — never hand-edit its marker block.
- [`TRAJECTORY.md`](TRAJECTORY.md) is the **override ledger**: a ruling is closed: file contrary evidence with `--emit file-consult`, never reverse, annotate or re-verify. **Only the operator rules, only via `/consult`**; operator words in a lead or stage session are a direction (lifecycle-kit/SPEC.md §The steering vocabulary).
- **A permission-settings edit is applied on the operator's behalf, never by hand** (`operator direction, 2026-09-13`): a high-impact edit waits for explicit confirmation, a low-impact one is applied and reported, and a delegated session only prepares the diff (guard-kit/SPEC.md §compare-settings-allow).
- `docs/` is the public GitHub-Pages site (served from `docs/` on master via its `CNAME`), repo-root-governed, no owning kit; its chrome, page-authoring rules, generated projections and docs gate roster open at the load-triggered [docs/site-architecture.md](docs/site-architecture.md).
- `installer/` is the published activation surface — a bash and a PowerShell bootstrap in front of the gate binary, shipped as a Release tarball and an npm package from one payload; repo-root-governed, and not a kit by the predicate under `native/` above. Its payload is never committed. Its `README.md` is the activation surface; layout, boundary and packing: installer/SPEC.md.
- **Direct queue entries:** an operator-directed direct entry is committed with the only-paths form under the shared-index rule above, and is the one exception to gap capture.
- No per-user memory files: durable guidance goes in tracked manifests (this file, kit SPECs) or `BRIEF.local.md`. Harness auto-memory is enforced off; doctrine: context-kit/SPEC.md §The memory-off doctrine.
