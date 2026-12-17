# SPEC amendment — the hook opt-in never chains a directory that already starts our hooks

Amends `gate-sdk/SPEC.md` and `installer/SPEC.md` for queue entry `install-hooks-chain-loop`. Where `core.hooksPath` names another tool's directory and that directory's hooks already start ours, a bare `--install-hooks` records the directory as the prior hooks and repoints the key. Each side then starts the other. Reproduced in a scratch repository: the next commit nested past a thousand hook starts in three seconds and ended only when killed. The repoint also put our launcher ahead of a directory whose owner needs it first, and the receipt said neither.

**The install decides, from what the directory holds (stage decision, not a ruling).** The met case kept our path in a data file beside the hook scripts, so a scan of the scripts alone misses it. The scan reads every file beside them. Where a pointer may exist that no scan can read, the default refuses instead of guessing. Another tool can point only at a clone already holding our hooks, so a default run there chains a directory in two cases alone: the record already names it, or the key is unset and git's default directory names nothing of ours, and no pointer was read in either. Refusing the first would stop the ordinary re-run over a hook manager that rewrites the key. The marker holds it.

**A run-time marker is the second line (stage decision, not a ruling).** It is one environment variable on a start the launcher already makes. It bounds what the install could not see, and a clone already looped whose hooks a build refreshes before anyone re-runs the opt-in.

Refused:

- *Reading the hook scripts alone.* It misses the case that happened.
- *Running the prior hooks to see whether they reach us.* A hook may push, write or prompt, and an opt-in may not start one to learn its shape.
- *`refuse` as the knob's default.* It stops every clone that another hook tool manages from opting in, though most hold no pointer to us.
- *A second chained directory.* Two records would order two tools, and the other tool already chose its order.
- *The launcher reading `core.hooksPath` at each start.* It adds a spawn to every commit for a state the opt-in settles once.

## What changes

### (1) A prior directory that names our hooks keeps the key {design-bearing} {user-facing: an opt-in over a tool that already starts our hooks leaves that tool first and refreshes ours in place}

`gate-sdk/SPEC.md` §install-hooks gains, before the bullet **The chain record** (**Not yet applied**):

> - **A prior directory that names the hooks directory keeps the key.** The prior directory is the one the key names, or git's default directory where the key is unset (the definition above). It names it where a regular file directly in it, a hook or any file beside one, symlinks followed and read to 1 MiB, holds the hooks directory's absolute path. The path is matched as configured and as it resolves physically, in the host's spelling, with forward slashes, with each backslash doubled, and in the `/c/...` form Git for Windows' shell prints, without regard to case on Windows. A bare run then places the served hooks, writes no key and no chain record, and removes a record and the forwarding hooks an earlier run left, forwarding hooks first. Git starts that directory's hooks, they start ours, and the gates run once. `GATE_SDK_HOOKS_FOREIGN_PATH=refuse` is met by this outcome, so it does not refuse. `--force` chains regardless, so the sentence of the foreign-path bullet that says `--force` lifts that refusal only is replaced.
> - **Honest limits of the reading.** A path that a file mentions and no hook uses keeps the key too, and the gates then do not run, so the receipt names the file it read and the `--force` route. It does not show that the directory starts both served hooks. A pointer held outside the directory, or spelled other than as an absolute path, is not seen.

### (2) A directory that took the key after the opt-in is not chained unread {design-bearing} {user-facing: a re-run over a hook tool that arrived after ours refuses, naming the two routes}

The same section gains (**Not yet applied**):

> - **A set `core.hooksPath` that the record does not name is refused where our hooks are already placed** (the hooks directory holds a served hook), at exit 2 with nothing written, unless the directory names ours (above) or holds no live hook. That tool arrived after our hooks did, so it may start them by a pointer this arm cannot read, and chaining it would build the loop. The help names both routes: call `<bin> --git-hook` from that directory's hooks (§git-hook), or re-run with `--force` where it does not start ours. A directory the record names is chained again as before, and so is git's default directory with the key unset, unless it names ours (above). **Honest limit:** a recorded directory that has since gained a pointer this arm cannot read is chained into a loop, which the marker ends (§git-hook). A first opt-in, with none of our hooks placed, chains as before.

The **Honest limits** bullet's sentence on a hook manager that writes the key again is replaced: *A hook manager the record names that writes `core.hooksPath` again on its own install step points git away from the gates, and a re-run chains it again. One the record does not name is refused as above.* The exit-code paragraph and §The non-gate arm's row for the arm gain the refusal among their exit 2 causes.

### (3) A clone already looped is put back {design-bearing} {user-facing: re-running the opt-in ends an existing loop and restores the other tool's key}

The same section gains (**Not yet applied**):

> - **A chained directory that names ours is unchained.** Where the key names the hooks directory and the record names a directory that names it back, a bare run restores the key as the record's `restore=` says, unsetting the local value where it is empty. It then proceeds as for a directory that keeps the key, and says so. Where the restored key does not resolve to the recorded directory, the run puts back the value it found and refuses at exit 2 naming both.

This is the one case where the arm writes a restore. §install-hooks' bullet **The restore is printed, never written** gains that exception.

### (4) The marker {design-bearing} {user-facing: a hook loop no install saw ends after one round with a line naming it}

`gate-sdk/SPEC.md` §git-hook gains, after the paragraph that ends on the interpreter limit of a chained script hook (**Not yet applied**), and the sentence listing what the launcher reads gains `CHECKWRIGHT_CHAINED_HOOK`:

> **A chained hook that starts ours again is stopped there.** The launcher starts a prior hook with `CHECKWRIGHT_CHAINED_HOOK` set to its own hook name and hooks directory. A served or forwarding hook started with that variable naming its own name and directory exits 0 at once, starting nothing, and prints `<hook>: started again by the hook it chained, <path> — no gate ran from this start; run --install-hooks to unchain it` on stderr. The outer start goes on to the binary, so the gates run once and their verdict stands. A value naming another hook or directory is replaced, not obeyed.
>
> **Honest limits.** A prior hook that clears its environment defeats the marker. A prior hook that itself commits in the same clone starts a marked hook, so that inner commit runs no gate and the line says so. Where the key names the other directory and the record still names it, that directory's hook runs twice until the opt-in is re-run.

### (5) The receipts and their other readers {mechanical} {user-facing: the opt-in, doctor and uninstall each say which directory git starts first}

- The line **The run names what it chained** gains a clause: `; git now starts <hooks-dir> first`.
- A run that keeps the key prints, where the chain line stands in a run that chains, `install-hooks: core.hooksPath stays at <dir>, whose <file> names <hooks-dir>; git starts that directory's hooks first, and the gates run only where they start ours (--force chains it instead)`. Where the key is unset it says `git's default directory` for `core.hooksPath stays at <dir>`. After an unchaining it adds `; the earlier chain was removed`. Its `Disable with:` line is replaced by the pointer to that file, since there is no key of ours to unset.
- `installer/SPEC.md` §doctor: the hook line gains a state, `<dir> names the hooks directory in <file>, both hooks present`, or with the missing hook named, where the live prior directory, the key's or git's default with the key unset, holds the pointer. Today that clone reads `not opted in`. The state says the file names the directory, never that a hook starts it (delta 1's honest limit). The line counts as opted in for every reader of `doctor`'s hook reading.
- `installer/SPEC.md` §prove, whose `enforced` line names `doctor`'s hook state and whose `inactive` line names the hooks when not opted in: both read the new state, so a kept key is enforced there and never inactive.
- `installer/SPEC.md` §uninstall: where such a directory names the hooks directory just removed, the run prints the file and that its pointer now names nothing. It edits no file of the other tool's.
- `installer/SPEC.md` §Reviewing the pre-commit hook: the `core.hooksPath` bullet states the keep and the refusal, and points at §install-hooks.

Implementation notes for the build, none of them contract:

- The reading is one function over a directory and the hooks directory, taking the spellings from a second pure function over a path string. The second is unit-tested with Windows paths on every host, so no case waits on a hosted leg and no push is owed mid-iteration.
- Leave `Prior` and `prior()` as they are, so `installer/mod.rs`'s `judged_in`, which matches `Quiet` and `Live` and reads anything else as none, stays right. The scan is a separate call over the same directory.
- `hook_launcher` holds the function, since the arm, `doctor` and `uninstall` all call it. The launcher does not.
- Remove the forwarding hooks before the record: one left with no record beside it parses arms.
- Reuse `proc::run_to_env` for the marker on unix and Windows. The forwarding path and the served path set it at one site, `start_prior`.
- Write each case over a scratch repository, with a bound on the loop cases so a regression fails and does not hang.

## Producers and consumers

- **Producers**: an operator or agent running `--install-hooks`, which `init`'s follow-up block prints, and git starting a placed hook. `--refresh` delivers the marker to a placed clone on the next build or update, and changes nothing else.
- **Consumers**: git; the other tool, whose directory stays first; `doctor`, `prove` (through `doctor`'s hook reading), `uninstall` and `installer/mod.rs`'s `judged_in`, which already reads the key's directory and needs no change.
- **Fields**: the pointing file's name is read by the receipt, `doctor` and `uninstall`. The marker's hook name and directory are both read by the re-entry test.
- **Red on narrowing**: the suite's chain case stays green unedited, which holds a first opt-in's chain. New cases hold the met shape (a dispatcher script and a data file), a re-run over an unnamed later directory, a looped clone unchained, and the marker with the install reading bypassed by `--force`. Each counts the gates' summary line at one.
- **Honest limit**: stated in deltas 1, 2 and 4.
- **Release surface**: a fix row for the loop; a Behavior changes row for the kept key and for the refusal of delta 2, each with its probe, `git config --show-origin --get core.hooksPath`.

## Existing sections updated

The roster is from `git grep` for `install-hooks`, `hooksPath` and `GATE_SDK_HOOKS_FOREIGN_PATH` over the tracked tree outside `docs/posts`.

- `gate-sdk/SPEC.md` §install-hooks (deltas 1 to 3 and 5), its cases paragraphs among them and the foreign-path bullet's sentence on `--force`; §git-hook, the paragraph and the launcher's reads (delta 4); §The non-gate arm, the `--install-hooks` row (delta 2); §Layout and configuration, the `GATE_SDK_HOOKS_FOREIGN_PATH` row, which gains that a directory naming ours is kept under both values (delta 1).
- `installer/SPEC.md` §doctor, §prove, §uninstall and §Reviewing the pre-commit hook (delta 5).
- `native/src/emit/install_hooks.rs`, its `USAGE` among them (deltas 1 to 3 and 5), and `native/src/emit/hook_launcher.rs` (deltas 1 and 4).
- `native/src/installer/doctor.rs`, `native/src/installer/prove.rs`, which reads `doctor::hooks_reading` for its `opted in` test, and `native/src/installer/uninstall.rs` (delta 5).
- `native/src/runner.rs`, the arm's help: `--force` chains a directory either refusal names (delta 2).
- `gate-sdk/gate-tests/native-git-hooks.test.sh`, the new cases (deltas 1 to 4).
- `docs/gate-sdk/SPEC.md`, `docs/installer/SPEC.md` and `docs/llms-full.txt`, regenerated (all deltas).
- `.workflow/release-declarations.md`, the rows named above (deltas 1, 2 and 4).

## Retired spellings

- None — no name, flag or knob value leaves.

## Definition of Done

- [ ] Every delta is merged into its owning section with no information lost, and the reproduced shape is a suite case that opts in, commits once and counts each side's hook once.
- [ ] A test with the install reading bypassed shows the marker alone ends the loop with the gates run once.
- [ ] No SPEC carries a date, a version history or this unit's slug.
- [ ] The markers are gone, this amendment is deleted, the battery and the suites of gate-sdk and the installer are green, and what a batch leaves undone is filed.
