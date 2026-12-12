# contract: lifecycle-kit/SPEC.md §The survey record — carried surveys, one block per survey; boundary-truncated, cited only behind a passing witness.

## 2026-12-12 scope — Does write-confinement-guard allow a backslash-led relative write off Windows?
- corpus: native/src/walk.rs native/src/guard
- oracle: ./native/target/release/checkwright-gates --scratch-run .tmp/probe-bs.sh
- rev: 8de7ef490c53b3a805f908456aafd16088b60235
- finding: From a scratch main checkout with a child declared to a linked worktree, session cwd the main checkout: docs/x.md exits 2; \notes.md and \docs\x.md exit 0, so the leading-backslash escape holds (confinement-backslash-root)
- inferred: none

## 2026-12-12 scope — Which advisory legs red on the macOS Intel floor, and why?
- corpus: none
- oracle: gh run view 48911470493 --log-failed
- rev: 8de7ef490c53b3a805f908456aafd16088b60235
- finding: Advisory runs 48891384107 and 48911470493 (attempt 2) red on native-artifacts x86_64-apple-darwin alone: no Homebrew bottles for that configuration, GNU source fetch timeouts, then gawk make check failing _timeout (macos-intel-floor)
- inferred: none
