# SPEC amendment: a release asks again for a runner that never came

Amends **gate-sdk/SPEC.md** §The shipped roster and §Consumer payload, the publish workflow and **RELEASING.md** step 5, for queue entry `macos-binary-absent`. A build leg no runner took is started again, up to three tries in total, before the release goes on without its platform.

**Why another try, and not another way to build.** The readings are of 300 workflow runs, 2026-11-29 to 2026-12-27; the survey record holds the question and its command.

- A `macos-latest` leg either gets a runner within about 10 minutes or is cancelled by the host at 15 with no step run. Since 2026-12-21 half of them missed, 50 of 100.
- After a miss, the next leg to ask within 10 minutes was served 11 times of 19 since 2026-12-21, and 26 of 39 since 2026-12-15.
- Legs asking at the same moment tend to share their fate: of 70 pairs, 37 were both served, 15 both missed and 18 parted. So a second leg beside the first buys less than a second leg after it.
- That three tries in a row are independent is **inferred**. Nothing here promises a rate, and a release may still ship without macOS.

**Refused:** a cross-built binary, which no leg would have run; an archive added after the Release exists, which the npm package could not carry; another runner label, since a second label is a second image to hold and the host's own users report misses on it too; a hold with no bound, since a platform's missing runner never holds a release.

**Landing order.** Delta 1 first or together with delta 2, since the workflow reads the line delta 1 adds. Delta 3 lands with delta 2. One batch takes all three.

## What changes

### (1) The arm reads a target's tries and names what no runner took {design-bearing} {user-facing: lead decision, 2026-12-28, up to three tries for a leg no runner took}

`outcome()` in `native/src/emit/shipped_roster.rs` stops requiring one job per target. A try is a job whose matrix values hold the triple. Two tries of one target carry different job names, the text before the `(`, and two jobs of one name still refuse.

In §The shipped roster, the second paragraph's sentences on the job, which close the paragraph, and the table become (**Not yet applied**):

> For each live roster target it finds the jobs whose matrix values, the comma-separated list closing the job's name, hold the triple: the target's **tries**. A listing may hold several attempts of the run, told apart by `run_attempt`, and the newest attempt's jobs are the ones read. The tries are read in the order they ended, one still open last, and the last one decides:

> | the target's last try | its class | outcome |
> | --- | --- | --- |
> | succeeded | either | ships |
> | cancelled, no step run, at least the stall bound after its creation | `advisory` | absent |
> | cancelled, no step run, at least the stall bound after its creation | `binding` | refuse |
> | anything else: failed, timed out, cancelled sooner or after a step, still open, or no such job | either | refuse |

> - **Only a try no runner took is followed by another.** Each try before the last must itself read as absent by the table, so a leg that ran and failed refuses even where a later one succeeded. Two jobs that name one target under one job name, the text before the values, refuse as well: they are no sequence of tries.

The carried-leg bullet keeps its rule and says *try* where it says *leg*, since each try is resolved to the attempt that ran it before the table reads it.

The **Output** bullet gains the new line, between the target lines and the last one (**Not yet applied**):

> - **Output.** A first line opening `published:` says the Release already exists. One stdout line per target then says that it ships, or that it is absent with the last release carrying it. The line `unserved legs: <json>` is an array with one entry per target absent for want of a runner, each holding its `target`, `runner` and `class`. It is `[]` where there is none or the Release already exists. The last line, `front-door seats: <json>`, is an array with one entry per distinct runner the shipped targets map to. Each holds the `runner` and, as `previous`, the newest earlier published Release carrying any of that runner's shipped targets, or an empty string. A refusal prints the lines it reached beside its findings.

The arm's name, operands and exit codes stay, so no roster of arms moves.

**Tests**, in the module, over recorded listings and the `attempts` builder, which gains the job name:

- served on the first, on the second and on the third try ships, and prints `unserved legs: []`;
- one, two and three tries all missed is absent, and the line names the target, its runner and its class;
- a missed try followed by a failed one refuses, and so does a failed one followed by a served one;
- a missed try with the next still open refuses as open;
- a missed `binding` try refuses, a later served one included;
- two jobs of one name refuse, the case `two_jobs_naming_one_target_refuse` holds today;
- tries carried whole to a second attempt read as they did in the first;
- over a published Release the line is `[]`, whatever the listing holds.

`each_row_of_the_outcome_table_is_held` and the carried-leg cases stay, the wording of their messages aside.

### (2) The publish run builds in up to three tries {design-bearing} {user-facing: lead decision, 2026-12-28, up to three tries for a leg no runner took}

The jobs `roster` and `build` move out of `publish.yml` into a reusable workflow, `.github/workflows/publish-build.yml`, called three times:

```yaml
  build:
    uses: ./.github/workflows/publish-build.yml
    with: { try: 1 }
    permissions: { contents: read, actions: read }
  build-again:
    needs: build
    if: ${{ !cancelled() }}
    # as above, with try: 2
  build-last:
    needs: build-again
    if: ${{ !cancelled() }}
    # as above, with try: 3
  pack:
    needs: build-last
    if: ${{ !cancelled() }}
```

`publish-build.yml` takes `try`, a number, through `workflow_call` alone and holds two jobs.

- **`legs`** decides what this try builds and holds the bound, one named value, `TRIES`, set to 3.
  - Above the bound it outputs `[]`.
  - On try 1 it derives one leg per roster target, as the `roster` job does today, refusals included, and adds the class from `gate_native_runner_class`.
  - On a later try it downloads this run's `gate-binary-x86_64-unknown-linux-gnu` artifact, sets its mode, names it in `GATE_SDK_NATIVE_BIN`, calls `scripts/ci-shipped-roster.sh` for the run and attempt it is in, and outputs the JSON of the `unserved legs:` line. A failed fetch, a refusal or a report without the line fails the job.
- **`build`** needs `legs` and runs on `${{ !cancelled() && needs.legs.result == 'success' && needs.legs.outputs.legs != '[]' }}`. Its matrix is the output, its values the target, the runner and the class. Its body is today's build job, unchanged.

The permissions are among those `pack` already holds, so no job gains a wider token. The `legs` job compiles nothing, so it needs no toolchain step.

In §The shipped roster, the `pack` bullet and the bullet on a cancelled run change, and one bullet joins them before the `pack` one (**Not yet applied**):

> - **A leg no runner took is tried again, up to three tries in total.** Each try is one call of `.github/workflows/publish-build.yml`, started when the one before has ended. The first builds every roster target. A later one builds the targets the arm names on its `unserved legs:` line, on the same runner, and nothing where that line is `[]`. A leg that ran and failed is never tried again, since the arm refuses it. The bound is `TRIES` in that workflow's `legs` job: 1 turns the retry off, and a value above the number of calls in `publish.yml` adds nothing until a call is added. A miss costs the release about 15 minutes, so three tries hold it at most about 30 minutes longer than one. **Honest limits:** two requests close in time tend to be missed together, so three tries are not three independent chances, and a platform can still be absent. A missed try also leaves the run's own conclusion at `failure`, even where a later try was served, because the host counts the cancelled leg and its `continue-on-error` does not change that. So a release is read from its `release`, `npm` and `front-door` jobs, and `pack`'s log names the platforms it ships.
> - **`pack` runs on `!cancelled()` after the last try**, whatever the tries' results, and calls the script, with `actions: read` for the listing. The layout loop, the packer and `check-release-assets --dist` then run with `GATE_SDK_NATIVE_TARGETS_FILE` naming the written roster. So an absent target has no archive, sidecar, attestation or Release line, and the payload's roster copy says why.
> - **Cancelling the run stops a publish.** `!cancelled()` is false once the run is cancelled, so no later try and no publishing job starts after it. A Release already created stays, and a re-run publishes its bytes to npm. The host itself cancels a leg no runner took, and that leaves the run uncancelled, so the next try and `pack` still run.

The last sentence replaces an inferred limit. It is observed on the publish runs of v0.109.0, v0.111.0 and v0.112.0, whose macOS leg was missed and whose `pack` ran. For a call behind a call it is observed on a public run of another project: the host cancelled a job of a called workflow with no step run, and the calls behind it, on the same condition, ran. That a missed leg under `continue-on-error` still fails the run is observed on another project's public run too.

The build-leg bullet and the one on carried legs say *try* where they mean one build job.

In §Consumer payload the sentence on the matrix, and its second half on the shipped roster, become (**Not yet applied**):

> The publish workflow derives its build matrix from it, in the workflow it calls for each try, and §The shipped roster derives from it the roster one release ships.

`GATE_SDK_NATIVE_PUBLISH_WORKFLOW` in `scripts/gate-sdk-config.knobs` gains the new file after `publish.yml`, which stays first: §check-release-channel-parity reads the first name. Assertion F of §check-gate-substrate-parity then holds the new file's matrix and its digests. `scripts/core-files.list` gains it under the publish channel.

**Tests**, before a tag and with no push:

- `bash scripts/ci-shipped-roster.sh 52183726458 1 v0.112.1 <out>` reads the real run of v0.112.0 as if its Release did not exist, and must print `unserved legs:` with the one macOS entry. With `v0.112.0` it prints `published:` and `[]`.
- The battery over both workflow files: assertion F, `check-action-step-order` and the other action gates.
- Both files are read once by an Actions linter if the build session has one to hand. A fault in a called workflow is otherwise read only when it is called, which is at the tag.

**What only the next release shows:** that the called workflow starts; where a leg is missed, that a second one is queued; and that a binary from a later try reaches the Release.

### (3) The release procedure says what a missed leg looks like {mechanical}

RELEASING.md step 5 changes in three sentences (**Not yet applied**):

> The `pack` job runs once the last try of the build has ended, whatever its result.

> **A build leg no runner took is tried again, up to three tries in total, and after the last it holds the release only for a Linux target.** For a macOS or Windows one the run then ships without that platform, the watch reads the absent targets from `pack`'s log for step 4's drain commit, and nobody re-runs the publish run to add the platform, since the next release carries it. A run with a missed leg concludes `failure` even where a later try was served and every channel published, so the watch reads the channel jobs and never the run's conclusion.

> `gh run rerun --job <job-id>` re-runs one job and those behind it, and is the cheaper form, since `--failed` also re-runs every missed build leg.

The watch's own parenthesis, "and then to its conclusion", says that the watch ends with the run and the verdict is the channel jobs'.

## Producers and consumers

- **The `unserved legs:` line** — produced by the arm on every report that is not refused; read by the `legs` job of a later try. `pack` reads the same report for its seats line and its `published:` line, and passes over this one.
- **`try` and `TRIES`** — the caller states the first and the called workflow the second; the `legs` job reads both.
- **`legs`, the output** — produced by the `legs` job, read by `build`'s condition and matrix in the same file. No output crosses the call, so nothing rests on what a call with a cancelled leg reports.
- **`class` in the matrix** — produced from the runner map and shown in the job's name, where a reader of the run sees which legs a release may lose. `Job::builds` reads the name's values one by one, so a third value moves nothing.
- **`gate-binary-x86_64-unknown-linux-gnu`** — uploaded by try 1, read by a later try's `legs` job and by `pack`. Where its own leg failed or was missed, the later `legs` job goes red on the fetch, and the arm holds the release in any case.
- **Readers of one job per target.** The arm's `outcome()` and its unit tests are the only ones the probe below found, over `native/src/emit/shipped_roster/ran.json`, `stalled.json` and `stopped.json`, which keep their single tries. `scripts/ci-shipped-roster.sh` waits for any open job that names a target, so it reads several tries as it stands. `native/src/emit/installer_smoke/absent.rs` writes one job per target and stays valid. No registered gate and no gate fixture reads the rule.
- **Narrowed corpus: none.** `publish.yml` loses its build matrix, and the file that takes it joins the same knob in the same commit.

## Existing sections updated

The roster comes from `git grep -nE "publish\.yml|shipped-roster|build leg|roster job|runner took"` over the tracked tree at this amendment's parent commit.

- `gate-sdk/SPEC.md` — §The shipped roster, the second paragraph, the table and the bullets named above (deltas 1, 2); §Consumer payload, the sentence on the matrix (delta 2).
- `RELEASING.md` — step 5 (delta 3).
- `native/src/emit/shipped_roster.rs` — `outcome()`, the report line, their directives and tests (delta 1).
- `.github/workflows/publish.yml` — the three calls, `pack`'s need, and the header directive on the derived matrix (delta 2).
- `.github/workflows/platform-legs.yml` — the comment naming publish.yml's build leg (delta 2).
- `scripts/ci-shipped-roster.sh` — its directive, which the later tries now share with `pack` (delta 2).
- `scripts/gate-sdk-config.knobs` — the workflow list and its directive, which counts two workflows (delta 2).
- `scripts/core-files.list` — the new file (delta 2).
- `native/runners.list` — the header sentence on publish.yml's roster job (delta 2).
- `docs/check-graph.html` — generated; regenerated where a member's lines moved (delta 1).

The new file is `.github/workflows/publish-build.yml` (delta 2). The descriptor of `check-gate-substrate-parity` couples `publish.yml` by its literal path and stays: it ships, so it names no extra workflow of this repository, and the whole battery reads the new file.

## Retired spellings

- None — no name leaves: the jobs `roster` and `build` move file, and `roster` as a job name was no surface's contract.

## Definition of Done

- [ ] **Causal completeness** — every point of canon-kit/SPEC.md §The causal-completeness check holds for the new line, the input, the bound and the called workflow.
- [ ] **Instruction surfaces: instruction only** — RELEASING.md step 5 says what to watch and do; the readings stay in this file and leave with it.
- [ ] **Merged with no information lost** — each replacement re-phrases the text it refines; the merged spec reads as one document alone.
- [ ] **Released changes declared** — `.workflow/release-declarations.md` says that a release asks up to three times for a runner before it ships without a platform.
- [ ] **The real miss is read** — the two script calls of delta 2 print what it states, at the landing commit.
- [ ] **Amendment deleted** — this file removed on merge; none remain at the repository root (`ls SPEC-*.md`).
- [ ] **Removals propagated** — `check-amendment-retired-spelling` is clean over the declaration above.
- [ ] **Gaps filed** — a gap found on the way is filed, a causal one closed in the session.

**Known limits.** The front page and `docs/index.md` still send an Apple silicon user to v0.110.0. They change after a release carries the binary, which no commit of this work shows. A front-door leg no runner took is not tried again: it publishes nothing, and its re-run stays with the release procedure. The host announced more macOS capacity for January and February 2027, so the bound is worth a second look then.
