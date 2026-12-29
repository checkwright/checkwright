# contract: lifecycle-kit/SPEC.md §The survey record — carried surveys, one block per survey; boundary-truncated, cited only behind a passing witness.

## 2026-12-30 scope — Which deferred entries outside the shell guard are worth this iteration
- corpus: native/tests/serial_stop.rs native/src/gates/release_channel_parity.rs native/src/gates/install_pin.rs .github/workflows/publish.yml
- oracle: bash gate-sdk/bin/run-gates.sh --emit queue-edges
- rev: 4d90fa7ebea28e4dfb83202b2eb0609fdc999a8f
- finding: serial-stop-macos-tests is the one iteration-cost row, and no entry cites it. release-channel-derived takes out one own gate, whose newest_tag has install_pin.rs as its one reader outside that module. No other deferred or iceboxed deliverable edits a name of either. copied-session-transcripts covers 22 files, 1.4 percent of the transcript bytes.
- inferred: The macOS terminal reading and the parser cause are inferred, since no Mac was run. The copied-transcript share is of this project alone.
