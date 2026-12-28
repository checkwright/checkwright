# contract: lifecycle-kit/SPEC.md §The survey record — carried surveys, one block per survey; boundary-truncated, cited only behind a passing witness.

## 2026-12-28 scope — Which deferred entries form the macos-binary-pass unit set
- corpus: TASK-QUEUE.md
- oracle: bash gate-sdk/bin/run-gates.sh --emit queue-edges
- rev: c5ca0b0272174fc3306821333df15068d83f98bc
- finding: Ten units: macos-binary-absent leads as the one release-reach failure among the event/high rows; the rest share the installer, the shell guard, one knob, or are accepted adopter asks. No live inbound edge ranks a candidate and no entry reaches the recurrence threshold. Pairings: refused-commit-invariant after spec-url-version-no-lock, group-redirect-reads after command-head-reads. Probed with --guard-verdict on 2026-12-28: each form command-head-reads lists falls through, its rows behind if or do sampled and not swept, and so do three of the four guard-heredoc-reads forms; the producer-rule form was not probed again. uninstall-half-done, graph-page-overwrite, pinned-package-fixed-checks and refused-commit-invariant hold by reading their source.
- inferred: effort figures, and that no unnamed entry pairs with the set

## 2026-12-28 scope — How often a macOS leg gets a hosted runner, and what follows a miss
- corpus: .github/workflows native/runners.list
- oracle: gh api repos/{owner}/{repo}/actions/runs/<id>/jobs over the latest 66 publish, gates and advisory runs
- rev: c5ca0b0272174fc3306821333df15068d83f98bc
- finding: The publish macOS build leg ran for v0.102.0, v0.105.0, v0.107.0, v0.108.0 and v0.110.0, and was cancelled at 15 minutes with no step run for v0.103.0, v0.104.0, v0.106.0, v0.109.0, v0.111.0 and v0.112.0; the release assets agree. Every leg asks for macos-latest. A served leg had its runner in about 0, 5 or 10 minutes, none later. Two legs of one run often part. Front-door legs cancelled at first passed on a re-run in v0.105.0, v0.107.0, v0.108.0 and v0.110.0. After v0.112.0, advisory run 52187580323 built the binary, and run 52181516633 passed the crate tests while its artifact leg was cancelled. gate-sdk/SPEC.md §The shipped roster bars changing a published set, and native/targets.list bars a build for a target its runner cannot execute.
- inferred: that another macOS label has a shorter queue; no other label was ever tried

## 2026-12-28 spec — Which way of retrying gets a macOS leg its runner, and does another label miss less
- corpus: .github/workflows native/runners.list
- oracle: gh api repos/{owner}/{repo}/actions/runs/<id>/jobs over 300 runs of publish, gates, advisory and site-health, 2026-11-29 to 2026-12-27
- rev: e3cb5b60d63817a336571c759c4074aaf3127efc
- finding: Corrects the block above: another label was tried. macos-15-intel ran 78 judged legs from 2026-11-29 to 2026-12-15 and missed none, while macos-latest missed 18 of 94 in the same span. Since 2026-12-21 macos-latest missed 50 of 100, each ended by the host at 15 minutes with no step run; served legs waited about 0, 5 or 10 minutes. A try started within 10 minutes of a miss was served 11 of 19 times since 2026-12-21 and 26 of 39 since 2026-12-15. Two legs created together since 2026-12-15 both ran 37 times, parted 18 and both missed 15. The host's annotation names capacity for macOS arm64 runners. Neither the 15 minute end nor a setting that lengthens it is documented. The advisory build leg on the release commit, before the tag, ran for 5 of the last 11 releases and for neither v0.111.0 nor v0.112.0.
- inferred: that macos-15, the other arm64 label, misses less than macos-latest here: other public repositories show no such miss on either, and only a leg run in this repository settles it. That one try's odds stay near the figure below inside one shortage

## 2026-12-28 align — Which files and sections do the debt units of macos-binary-pass change beyond what their entries name
- corpus: native/src docs guard-kit gate-sdk installer
- oracle: grep -rn 'has_expansion\|declines_expansion\|spec_base\|claim_known\|assertion_strength\|template_registry' native/src
- rev: e8aba859b0d03b6c71e237b85e2ecfbaf02a0820
- finding: refused-commit: emit/git_hook.rs KNOBS, report, run_over and its exact-text test; runner.rs invariant and spec_base made crate-visible; docs/running-checks.md When a check fails also turns false. spec-url: runner.rs Dispatch and resolved_location carry a per-pointer fallback. guard-heredoc: rules/liveness.rs and rules/reach.rs decline reads, each rule row's views in rules/mod.rs, and the Declares clauses in guard-kit/SPEC.md. command-head: rules/grants.rs, rules/tools.rs, emit/guard_variants.rs, emit/run_guard_tests.rs, variant-limits.tsv. graph-page: installer/init.rs, only the no-recorded-row arm, plus the every-run list in installer/SPEC.md What init seeds. uninstall: installer/uninstall.rs preconditions, a read-only pair check in doctrine.rs. pinned-package: gates/assertion_strength.rs and gates/template_registry_parity.rs clean lines.
- inferred: that no other doc sentence is falsified, the suites each unit reaches, and that no build finds a further caller
