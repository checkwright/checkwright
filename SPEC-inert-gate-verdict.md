# SPEC amendment — the inert verdict, counted apart

A member that evaluated no instance of its rule already prints `not applicable: ` and exits 0, and the SARIF log already reads it as `notApplicable`. Two readers still count it a pass: the `--run` summary and `doctor`. A member that cannot run in a vendoring layout exits non-zero with nothing naming what it lacked. This amendment names the first the **inert verdict**, counts it apart where a person reads the battery, and gives the second a cause line.

## What changes

### (1) The inert verdict is the not-applicable clean line, and it stays exit 0 {design-bearing} {user-facing: the queue entry's deliverable (1), with exit 0 settled here}

gate-sdk/SPEC.md §Output contract names the `not applicable: ` clean line the **inert verdict**: the member asserted nothing. It keeps exit 0 and the clean line, and no new status is minted. The section's existing grounds hold unchanged: every reader keyed on `: clean (` stays untouched, and a new status would make every caller learn a value. The inert verdict is a reading of the clean line, never a status, so the run's verdict, the JSON `members` kinds and the SARIF kinds are unchanged.

### (2) `--run` prints the inert count beside the summary, on a line of its own {design-bearing} {user-facing: the queue entry's deliverable (1), the summary grammar; `--run` alone prints it, by lead direction at spec}

Where at least one green member's last clean line opens `not applicable: `, `--run` prints one line after the summary and any omission lines:

    inert: <n> asserted nothing (not applicable): <name>, <name>, …

The names are in registry order. A run with no inert member prints nothing extra. The line is apart from the summary and carries none of its text, on §run-gates' omission-line grounds: `--run-consumer-smoke` and the installer smoke match the green phrase, so a count folded into the summary would break them or blur them. The line opens on no two-space verdict prefix, so `--emit parse-gates-log` reads no scenario off it.

The pre-commit hook arm prints no inert line. It runs on every commit, and the inert set moves only when configuration moves, so `--run` and `doctor` carry that reading and a per-commit repeat would be pure spend.

### (3) `doctor` counts its disarmed lines {design-bearing} {user-facing: the queue entry's deliverable (1), doctor's reading}

`doctor` already names each disarmed member, the static form of the inert verdict (installer/SPEC.md §doctor). After the last disarmed line it prints one count line:

    disarmed     <n> of <m> registered members assert nothing yet

`<m>` is the number of live registry members it read. The line prints only where `<n>` is at least one. It takes the disarmed lines' class: it reports and never sets the exit status. `doctor` stays no second runner, so a member inert only by an empty corpus is the `--run` line's to count, never `doctor`'s.

### (4) A member that cannot run names what it lacked {design-bearing} {user-facing: the queue entry's deliverable (2)}

gate-sdk/SPEC.md §Output contract gains the rule. A shipped member that exits non-zero because an input its tree may lack is absent must name that input in its output: the knob that names it and the path read. The owning SPEC section then settles which of two readings applies:

- **Optional subject.** The absence reads as not applicable, naming the knob and path. Example: a stage machine's state file in a tree that runs no stage machine.
- **Required subject.** The member keeps its non-zero exit and its cause line names the input. Where a path knob names the input, it declares `# requires:` (§The requirement declaration).

The build diagnoses each member the queue entry lists in a tree `init` makes and applies one of the two readings. A member whose repair is more than a cause line or an absence reading is filed as its own entry with `--emit file-gap`, never fixed in this unit.

### (5) Tests {mechanical}

- **The inert line.** A runner unit test holds the line for zero, one and several inert members, and holds that it is absent from the hook arm's output.
- **The `doctor` count.** A unit test holds the count line with one disarmed member and holds that it is absent with none.
- **The cause line.** `native/tests/empty_corpus.rs` gains a second case. Every bundled gate that exits non-zero in the one-file repository prints a line naming a knob from its own `couples=` or the path it read. A real refusal the test admits is named with its cause, on the `REAL_PASSES` precedent.
- **Smoke parity.** The consumer smoke's green-phrase assertions stay byte-unchanged.

## Producers and consumers

- **Inert line.** The producer is the runner's summary in `native/src/runner.rs`. The consumer is the person reading `--run`, plus `/adopt`'s verbose step, which already treats a not-applicable line as a configuration item.
- **Disarmed count.** The producer is `native/src/installer/doctor.rs`, after the disarmed lines. The consumer is the adopter.
- **Cause line.** The producer is each diagnosed gate module. The consumers are the adopter, and the feature roster's `could-not-run` state, which reads a SARIF `fail` result carrying `properties.exitStatus` 2 or 3 (§run-gates), the field `native/src/sarif.rs` emits under the feature roster amendment's delta 7. A fail result with status 1 reads `failed`, so a refusal and a red run stay apart.

## Existing sections updated

- `gate-sdk/SPEC.md` — §Output contract names the inert verdict (delta 1) and gains the cause-line rule (delta 4). §run-gates gains the inert line beside the omission line (delta 2).
- `installer/SPEC.md` — §doctor gains the disarmed count line (delta 3).
- `native/src/runner.rs` — the inert line, printed by `--run` and not by the hook arm (delta 2).
- `native/src/installer/doctor.rs` — the count line (delta 3).
- `native/tests/empty_corpus.rs` — the cause-line case (delta 5).
<!-- update-target-exempt: the field is the feature roster amendment's delta 7, which this amendment's cause line (delta 4) is read through -->
- `native/src/sarif.rs` — a fail result's `properties.exitStatus`, so the cause line's refusal is distinguishable in the log; the fixture case is `sarif.rs`' unit test.

## Retired spellings

- None — the amendment names an existing clean-line form and adds lines, renaming nothing.

## Definition of Done

- **Inert line.** `--run` on this tree prints the inert line naming every registered member that reports not applicable, and the hook arm prints none.
- **Disarmed count.** `doctor` prints the count line under its disarmed lines.
- **Diagnosis.** Every gate the queue entry lists is diagnosed in an `init`-made tree. Each one names its missing input or reads the absence as not applicable, or is filed as its own entry.
- **Tests.** The empty-corpus suite's cause-line case is green. gate-sdk's and installer's fixture suites and the consumer smoke are green.
