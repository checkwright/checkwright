# Consumer agent file (fixture)

Resident rules the consumer keeps.

<!-- lifecycle-kit:begin -->
The repo runs lifecycle-kit's iteration state machine on `TASK-QUEUE.md` — one stage session per stage, each invoking its skill: `/scope` `/align` `/build` `/validate` `/close`. The state machine, its stamp protocol, and the per-stage contracts: [lifecycle-kit/SPEC.md](lifecycle-kit/SPEC.md).

- **Gap capture (any mid-iteration session):** a gap, task or defect goes to the gate binary's `--emit file-gap "<gap>"`, never a queue edit (lifecycle-kit/SPEC.md §The committed gap inbox).
- **Recurrence stamping (any session that judges one):** stamp a finding that recurred with `--queue recur <slug>`, in the commit you are already making. A session that may not write the queue files the judgment and its grounds as a gap bullet instead (lifecycle-kit/SPEC.md §The committed gap inbox).
- **Survey capture (any stage session):** read the survey record, `.workflow/survey-record.md`, and run its witness before buying a survey. Land one a later stage will want before acting on it, with `--emit file-survey "<question>" "<corpus>" "<oracle>" "<inferred>" "<finding>"` (lifecycle-kit/SPEC.md §The survey record).
<!-- lifecycle-kit:end -->
