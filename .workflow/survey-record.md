# contract: lifecycle-kit/SPEC.md §The survey record — carried surveys, one block per survey; boundary-truncated, cited only behind a passing witness.

## 2026-12-17 scope — where does the Windows CI time go, and which part of it repeats
- corpus: .github/workflows/platform-legs.yml native/src/emit/installer_smoke native/src/emit/run_guard_tests.rs
- oracle: gh run view 50059575594 --json jobs
- rev: 30475ca4130702be65b0143b214e2223822f99c6
- finding: On run 50059575594 the x64 crate job took about 1180 s: host build 159, unit tests 458, front-end parity 58, guard decision table 436, liveness 28. The arm64 one runs no guard table and ended near 11.5 minutes. variant_lane starts one process per derived row and waits for each. The installer smoke's steps took 437, 554 and 606 s on x64 and 604, 595 and 761 on arm64, against 305 s for the whole roster on Linux. The setup arms, pack, install and the five profiles, repeat in every part: 241, 285 and 259 s on x64, of which the five profiles are 174, 221 and 204. Each part's own arms took 196, 263 and 340 s. Parts 2 and 3 read what the profile arm records: the seeded paths, the registries, the bash rows and the value reds.
- inferred: the three-way speedup of a worker pool on a four-core Windows runner; the arm64 figure after a split, scaled from x64

## 2026-12-17 scope — what already lets validate count a pass build recorded, and why it did not
- corpus: evidence-kit/SPEC.md scripts/evidence-config.knobs .claude/commands/build.md .claude/commands/validate.md
- oracle: git log -260 --grep=^fix --name-only
- rev: 30475ca4130702be65b0143b214e2223822f99c6
- finding: The reuse read covers every suite but gates, over equal content outside .workflow/ and TASK-QUEUE.md, under the iteration's run key, on the same day. Build sessions run the suites directly and write no manifest line, and CI's importable verdict comes with close's push, so validate at f0aacd95f found no line and ran all 22 suites, 36 minutes from stamp to evidence. Of the last 260 fix commits 227 touch native/, which every suite runs through, so a reach declared per suite would spare a rerun on the other 33 alone. No fix landed between a validate stamp and its evidence in the last five iterations.
- inferred: that a build-stage --run-validate is admitted end to end: each condition was read in the SPEC and no build-stage run was made

## 2026-12-17 scope — why the supervision cost rows repeat
- corpus: native/src/emit/stage_economics.rs drift-kit/SPEC.md
- oracle: none
- rev: 30475ca4130702be65b0143b214e2223822f99c6
- finding: supervision_pass sums a lead session's whole transcript and splits it by the count of stage sessions it dispatched per iteration; the fan-out rows take the same key. One lead session led about ten iterations, most with nine dispatched sessions, so they read one value: in=240 out=50412, cost 6.5844 for the model row, 0.9574 and 0.5635 for the fan-out rows.
- inferred: none
