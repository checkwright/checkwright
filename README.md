# Checkwright

[![gates](https://github.com/checkwright/checkwright/actions/workflows/gates.yml/badge.svg)](https://github.com/checkwright/checkwright/actions/workflows/gates.yml) [![release](https://img.shields.io/github/v/tag/checkwright/checkwright?label=release)](https://github.com/checkwright/checkwright/releases)

<!-- product-statement:begin -->

**Reproducible checks that catch unsupported claims in coding-agent delivery before merge:** a task marked done with no recorded test run, a skipped lifecycle stage, a spec naming a file the tree lacks. They prove the evidence a claim rests on exists, not that the code is correct.

<!-- product-statement:end -->

It ships as installable kits: gates plus an evidence-stamped iteration lifecycle designed for stateless agent sessions.

Who it is for, how it [complements the workflow you already run](docs/spec-toolkits.md), and a done claim it catches: <https://checkwright.dev>, the same pages served in-repo under [`docs/`](docs/index.md).

## Try it first

`demo` runs the whole arc in a scratch repository of its own and removes it, without touching yours; what it does: [`docs/install.md` §Try it first](docs/install.md#try-it-first). On Windows, with Node too, first run the `PATH` block in [`docs/install.md` §Windows](docs/install.md#windows) once, for the install below as well. On macOS with Apple silicon, v0.112.0 has no binary: until a later release has one, put `CHECKWRIGHT_VERSION=0.110.0` before `sh`, or write `npx checkwright@0.110.0`.

```sh
curl -fsSL https://checkwright.dev/install.sh | sh -s -- demo                  # macOS and Linux
```

```powershell
& ([scriptblock]::Create((irm https://checkwright.dev/install.ps1))) demo      # Windows, in PowerShell
```

```sh
npx checkwright demo                                                           # with Node
```

## Install

From your repository's root, in a new project or an existing one with every change committed, the same three routes without `demo` install the kits as one commit, the first two from the Release tarball:

```sh
curl -fsSL https://checkwright.dev/install.sh | sh                             # macOS and Linux
```

```powershell
irm https://checkwright.dev/install.ps1 | iex                                  # Windows, in PowerShell
```

```sh
npx checkwright init                                                           # with Node
```

[Profiles](docs/profiles.md), and [the other verbs](docs/maintenance.md#managing) with how to pass them arguments. From a harness's plugin marketplace instead: [`docs/install.md` §From a plugin marketplace](docs/install.md#from-a-plugin-marketplace).

To upgrade an install, run `npx checkwright@<version> update` from the same root; `npx checkwright@<version> impact` first previews which gates the release reds and what to fix. Every verb: [`installer/README.md` §What you can run](installer/README.md#what-you-can-run).

Where the project is heading, and what moves an item: [`ROADMAP.md`](ROADMAP.md). What is already *ruled* — the operator's standing overrides of business as usual — is [`TRAJECTORY.md`](TRAJECTORY.md), hand-authored rather than generated.

## The premise

When coding agents do the writing, discipline does not hold: conventions live in prose no stateless session reliably re-reads, and drift is silent. The remedy is mechanization — every cheap, low-false-positive, mechanically-decidable consistency axis is enforced by a gate that blocks the commit, and the human (or agent) residue is held to the irreducibly semantic judgment alone. Checkwright packages that machinery, and this repository governs itself with its own kits, day one. A *wright* is a craftsman — shipwright, playwright; this is the craft of checks.

## Kits

The kits, in reading order with a line on each: the [Kit Reference](docs/kits.md). Every kit ships its own fixtures, README, and SPEC in its own top-level directory. The repo is a monorepo — a kit is split out only if it earns independent adoption.

## This repo, governed

The gates registered in [`scripts/gates.list`](scripts/gates.list) run on this tree. What a *commit* owes is the full battery plus a selection of the fixture suites below — that selection rule is the carried rule [`scripts/carried-rules.md` §Committing](scripts/carried-rules.md#committing), stated there and not restated here.

The block below is a different thing: the **register of this repo's runnable verification suites**, the set the validate stage runs in full. It is held in name-set parity with the configured `EVIDENCE_KIT_SUITES` by `check-battery-roster`, so the register is complete by enforcement — a suite validate runs and this block omits is red, and so is a line whose command runs no configured suite.

<!-- battery-roster:begin -->
<!-- door-contributor: the contributor battery register — every line is a suite the validate stage runs in full, typed in a clone whose binary is built by construction -->
```bash
bash gate-sdk/bin/run-gates.sh                                                                  # full battery
bash gate-sdk/bin/run-gates.sh --run-gate-tests gate-sdk/gate-tests gate-sdk/checks             # gate-sdk fixtures
bash gate-sdk/bin/run-gates.sh --run-gate-tests lifecycle-kit/gate-tests lifecycle-kit/checks   # lifecycle-kit fixtures
bash gate-sdk/bin/run-gates.sh --run-gate-tests queue-kit/gate-tests queue-kit/checks           # queue-kit fixtures
bash gate-sdk/bin/run-gates.sh --run-gate-tests canon-kit/gate-tests canon-kit/checks           # canon-kit fixtures
bash gate-sdk/bin/run-gates.sh --run-gate-tests delegation-kit/gate-tests delegation-kit/checks # delegation-kit fixtures
bash gate-sdk/bin/run-gates.sh --run-gate-tests context-kit/gate-tests context-kit/checks       # context-kit fixtures
bash gate-sdk/bin/run-gates.sh --run-gate-tests evidence-kit/gate-tests evidence-kit/checks     # evidence-kit fixtures
bash gate-sdk/bin/run-gates.sh --run-gate-tests site-kit/gate-tests site-kit/checks             # site-kit fixtures
bash gate-sdk/bin/run-gates.sh --run-gate-tests doctrine-kit/gate-tests doctrine-kit/checks     # doctrine-kit fixtures
bash gate-sdk/bin/run-gates.sh --run-gate-tests drift-kit/gate-tests drift-kit/checks           # drift-kit fixtures
bash gate-sdk/bin/run-gates.sh --run-gate-tests scripts/gate-tests                              # consumer-gate fixtures
bash gate-sdk/bin/run-gates.sh --run-gate-tests guard-kit/gate-tests guard-kit/checks           # guard-kit fixtures + bespoke seam suites
bash gate-sdk/bin/run-gates.sh --run-guard-tests                                                # guard-kit decision table
bash gate-sdk/bin/run-gates.sh --run-index-tests                                                 # context-kit index tools
cargo test --release --manifest-path native/Cargo.toml --target-dir native/target/validate  # native crate unit tests
bash gate-sdk/bin/run-gates.sh --agents-md-smoke                                                # the AGENTS.md projection, end to end
bash gate-sdk/bin/run-gates.sh --run-consumer-smoke                                             # every kit installs into a scratch consumer
bash gate-sdk/bin/run-gates.sh --upgrade-smoke                                                  # a vendored tree upgrades in place
bash gate-sdk/bin/run-gates.sh --installer-smoke                                                # the activation path, per profile
bash gate-sdk/bin/run-gates.sh --run-demo                                                        # the adoption walkthrough
bash gate-sdk/bin/run-gates.sh --projection-witness                                              # each projection's declared trigger, perturbed
```
<!-- battery-roster:end -->

`--run-demo` is the adoption walkthrough, and it runs from a checkout because it copies the kits out of this tree: against a throwaway consumer repo, touching no tree but its own, it vendors the kits, passes the battery clean, introduces a defect and shows the gate that blocks it, then drops the defect and goes green again. A checkout tracks no binary, so `bash gate-sdk/bin/build-native.sh` builds one first. The arm is specified in [`gate-sdk/SPEC.md` §Consumer smoke](gate-sdk/SPEC.md#consumer-smoke).

The gate binary's `--install-hooks` arm places the pre-commit and commit-msg hooks in this clone. The repo also runs lifecycle-kit's own iteration state machine — [`TASK-QUEUE.md`](TASK-QUEUE.md) carries the iteration header, and one iteration carries one unit set.

A new commit here carries no `Co-Authored-By` trailer, since this repo's commit-msg gate bans it; older history still carries one naming the coding agent that drafted the commit with the maintainer. Work delegated to a coding agent returns as a report or a patch and lands in the delegating session's commit under the maintainer's name. The gates hold agent-drafted and hand-written changes alike.

Contributing: the fixture is the unit of contribution — see [`CONTRIBUTING.md`](CONTRIBUTING.md) and [`CODE_OF_CONDUCT.md`](CODE_OF_CONDUCT.md). Reporting a vulnerability: [`SECURITY.md`](SECURITY.md), never a public issue.

## License

Licensed under [Apache-2.0](LICENSE).
