# SPEC amendment: exec-overwrite

Pairs `guard-running-binary-overwrite`. `cp` writes into an existing destination through the file already there. When that file is a binary another process is running, the write fails with `Text file busy` on Linux. On a host that allows the write, it changes the running image underneath its process, and a host that checks code signatures stops that process. This amendment adds a shell rule, `exec_in_place_write` (delta 1), which refuses an in-place `cp` or `install` onto an existing executable regular file and steers the session to write a temporary copy beside it and then rename it over. The rule reads no running state: the swap it steers to is correct whether or not the file is running.

**What the tree does today**, each bullet with the probe that settled it:

- No rule meets a write over an executable. Probe: `git grep -n -i -e "ETXTBSY" -e "text file busy" -- guard-kit native/src/guard` finds nothing.
- GNU `cp` onto a running binary fails, and GNU `install` onto the same file succeeds, because it unlinks the destination before it writes. Probe, run this session in scratch: a copy of `sleep` running, then `cp src dst` exits 1 with `Text file busy`, and `install src dst` exits 0.
- A rule may read host state at decision time: rule `git_mutation_under_producer` reads the OS's process table. Probe: §The generic ruleset, the artifact half.
- A steer whose subject a consumer could add to the grant rosters is placed before the auto-allow band. Probe: §The generic ruleset, *The auto-allow band*.

## What changes

### (1) The rule {design-bearing} {user-facing: the entry's deliverable, the in-place write refused and steered to write-to-temp then rename}

**Not yet applied** — §The rule roster gains, before the auto-allow band, after rule `git_stash`:

> - **An in-place write onto an executable** (`exec_in_place_write`) — Declares `raw`, `sq dq hd` and `dequoted`. Each segment is read through the command read, by value and past a wrapper. A segment whose program is `cp` or `install` names its **targets**:
>   - the value of `-t`, `-tDIR` or `--target-directory=` joined to each source's basename, where one is given;
>   - otherwise the last operand, or that operand joined to each source's basename where it is an existing directory and `-T` is absent.
>
>   A target fires when it exists, is a regular file once symlinks are followed, and carries any execute bit. A relative target is read against the payload's working directory. Three spellings already replace the file rather than write into it, and they pass: `cp --remove-destination`, a backup option (`-b`, `--backup`, `--backup=` plus a control), and `install -d`, which writes no file. Corrective: write a temporary copy beside the target, then rename it over the target, as in `cp <src> <target>.new && mv <target>.new <target>`. A rename replaces the directory entry, so a running process keeps its old image and the next run starts the new one.
>
>   - **The calibration is `GUARD_KIT_EXEC_OVERWRITE`**: `block`, the default, `advise` or `off`. Under `advise`, the corrective is an advise and not a block. Under `off`, the rule declines.
>   - **Why no running-state read.** Whether a file is running is a race the guard loses: a process can start between the read and the write. A process table also misses a binary run through an interpreter or held open by a loader, and reading one is per-host code. The steered swap is correct whether the file is running or not, so refusing every in-place write over an executable costs one re-issue on an idle target and needs no read that can be wrong.
>   - **Why `install` too.** GNU `install` replaces the destination, while other implementations differ, and a command word does not say which one the host runs. The steer is correct under every implementation.
>   - **Honest limits.** The rule reads the call's words and the filesystem at decision time, so it does not see a target built at run time, a write through `dd`, `tee` or a redirect, or a file that gains its execute bit after the check. It models the options of GNU and BSD `cp` and `install` that take an argument (`-S`, `-t`, and `install`'s `-g`, `-m` and `-o`). On any other option that takes a separate argument it declines, as §The generic ruleset's shared directions bias. On a host with no execute bit, Windows, it declines. There, a write to a running image fails with a sharing violation and does not corrupt the file. A PowerShell command does not meet it, on that class's ground.

§The generic ruleset's **Shell-substrate behavior** bullet gains the rule: whether a copy writes through an existing file is a property of the substrate's file utilities and the OS, shared by every consumer, and the rule interprets no project vocabulary. The two-part test's third class, the tool and discipline steers that read a bash utility's vocabulary, names it.

### (2) The knob {mechanical}

**Not yet applied** — guard-kit's table gains `GUARD_KIT_EXEC_OVERWRITE`, a scalar defaulting to `block`, whose empty value takes the default, with `block`, `advise` and `off` its only values. Any other value is a refused knob read. §Layout and configuration gains its bullet, and `guard::host::KNOBS` gains the name.

### (3) The tests {mechanical} {user-facing: the entry's deliverable, the repro refused}

**Not yet applied** — the rule's verdict depends on a file's mode on the host, and the decision table runs on Windows too, where the rule declines. So the firing cases live in a unix test:

- **`guard-kit/gate-tests/exec-overwrite.test.sh`**, new, skips with a stated reason on a host with no execute bit. In a scratch directory holding an executable `bin/tool` and a plain `notes.txt`, the member blocks:
  - `cp new-bin bin/tool`;
  - `cp new-bin bin`, where the directory holds `tool` and the source is named `tool`;
  - `cp -t bin tool`;
  - `install -m 755 new-bin bin/tool`.

  It passes:
  - `cp new-bin bin/tool.new && mv bin/tool.new bin/tool`;
  - `cp --remove-destination new-bin bin/tool`;
  - `cp -b new-bin bin/tool`;
  - `cp a notes.txt`;
  - `cp a absent`;
  - `install -d bin`.

  It holds `advise` and `off` under a sandbox knob file, and a refused third value.
- **`guard-kit/guard-tests/cases.tsv`** gains the rows true on every host: `cp a b` onto an absent target keeps its classification today.
- **`native/src/guard/` unit tests** hold the target derivation: the `-t` forms, the directory join, `-T`, and an option the walk does not model.

## Producers and consumers

- **The block or advise.** Producer: the shell guard on a `cp` or `install` segment whose target fires (delta 1). Consumer: the session, which re-issues through the corrective.
- **The knob.** Producer: a consumer's knob file. Consumer: the rule (delta 2).
- **Point 2, roster-holding readers.** §The rule roster, the crate's rule table, and `check-guard-registration`'s arms A to C, which hold the item grammar, the order and the declarations (delta 1). guard-kit's knob table and `guard::host::KNOBS` (delta 2). Probe: `git grep -n "git_stash" -- guard-kit/SPEC.md native/src/guard`, read for the roster and the rule table.
- **Point 5, narrowing.** A new red condition: an in-place `cp` or `install` onto an existing executable regular file, under the default `block`. It was granted, left to the harness, or run before. No other call changes verdict.
- **Fields.** The segment's program, options and operands, and the target's mode on the host.

## Existing sections updated

Roster probe: `git grep -n -e "Shell-substrate behavior" -e "pgrep_self_match" -- guard-kit/SPEC.md`.

- `guard-kit/SPEC.md` — the roster item (delta 1), the substrate half and the bash-only classes (delta 1), and the knob bullet (delta 2).
- `guard-kit/gate-tests/exec-overwrite.test.sh`, `guard-kit/guard-tests/cases.tsv` and the guard module's unit tests (delta 3).
- `docs/guard-kit/SPEC.md` — the generated mirror (all deltas).

## Retired spellings

- None — a new rule and a new knob, and no existing name moves.

## Definition of Done

- [ ] **Causal completeness** — every point of canon-kit/SPEC.md §The causal-completeness check holds for each new state, event, interface and obligation.
- [ ] **Instruction surfaces: instruction only** — the corrective names the swap and carries no grounds.
- [ ] **Merged with no information lost** — the substrate half gains a clause, and no list is restated.
- [ ] **Amendment deleted** — this file removed on merge (`ls guard-kit/SPEC-*.md`).
- [ ] **Removals propagated** — `## Retired spellings` holds.
- [ ] **Entry moved** — `guard-running-binary-overwrite` moves to Done before the drain stage.
- [ ] **Gaps filed** — cross-component gaps discovered during the work filed as debt tasks (a build-time causal gap is resolved that session, not deferred).
