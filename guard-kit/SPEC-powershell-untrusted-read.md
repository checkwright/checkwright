# SPEC amendment: powershell-untrusted-read

Pairs `powershell-untrusted-read`. Rule `untrusted_bundle_read` judges bash alone, so a PowerShell call that reads a download, such as `Get-Content`, `ConvertFrom-Json` or `Expand-Archive` on a Downloads path, meets no block. This amendment puts the rule under the two-part test and ports its arms, the heredoc arm as `SPEC-heredoc-data-read.md` narrows it, to the PowerShell reader. It lands after that amendment.

**What the tree does today**, each bullet with the probe that settled it:

- The rule's item carries no shells clause, so it applies to bash alone, and §The generic ruleset lists it among the tool and discipline steers that read a bash utility's vocabulary. Probe: `grep -n "untrusted_bundle_read" guard-kit/SPEC.md`, the roster item and the bash-only class list.
- The handler roster is compared by a basename cut at `/` and case-sensitively. Probe: `grep -n "fn handler" native/src/guard/untrusted.rs`.
- A path-shaped run opens `/` or `~/`, and a run is cut at `:`, so `~\Downloads`, `$HOME\Downloads` and `$env:USERPROFILE\Downloads` name no bundle path. Probe: `grep -n "fn runs\|fn run_break" native/src/guard/untrusted.rs`, and the prior-art root read, `grep -n "fn resolve" native/src/guard/prior_art.rs`, which takes no `~\`.
- The PowerShell reader answers no heredoc opener or body, since a here-string is a value inside its statement, and gives a here-string word the placeholder as its value and live faces, its text kept in the spelling face alone. Probe: `grep -n "fn heredoc_openers" -A2 native/src/guard/powershell.rs` and `grep -n "HD_MARK" native/src/guard/powershell.rs`, the word read's here-string arm.
- The PowerShell cases carry no bundle row. Probe: `grep -n -i "downloads" guard-kit/guard-tests/powershell-cases.tsv` finds none.
- On Windows the home is `USERPROFILE`. Probe: `grep -n "HOME_VAR" native/src/sessions.rs`.

## What changes

### (1) The rule meets the two-part test {design-bearing} {user-facing: a PowerShell read of a download goes from allow to block}

**Not yet applied** — rule `untrusted_bundle_read`'s item gains the clause `Shells` `bash` and `powershell`, and §The generic ruleset's bash-only steer class drops the rule. Both parts hold: its subject is the host's filesystem, a fact other than the shell, and its vocabulary under PowerShell is a roster of cmdlet names and aliases, the handler roster, plus the invocation grammar the clause admits. The item gains:

> Under PowerShell the rule takes the PowerShell reader's segments, pipe members and words, and fires when a member's program is a reader and any of these hold:
>
> - a word's value, through the word read, is a bundle path or holds a path-shaped run that is one, a host's `-Command` text included, and a here-string argument read by its spelling, since its value face holds the placeholder rather than its text;
> - a here-string heads a pipeline and the member it is piped to is an interpreter, or is a reader whose member carries no output redirect, as the heredoc arm reads its body under bash;
> - the program itself is a bundle path, a command word in path position or after the call operator `&` or the dot-source operator `.`;
> - an earlier member of the same pipeline names a bundle path in any word, since a PowerShell pipe binds what it carries to the next member's parameters as `xargs` binds words.
>
> A word holding a subexpression, `$(…)` or `(…)`, or a script block, `{…}`, is code text whose runs are judged whatever its member's program, since a handler's argument can hold a reader. Under PowerShell an interpreter is a host, `Invoke-Expression` and its alias `iex`, rule `sed_file`'s walker rows and every `GUARD_KIT_SCRIPT_INTERPRETERS` member; an output redirect is any stream operator writing the success stream, `>`, `>>`, `*>`, `*>>` and the same with an explicit `1`. PowerShell has no input redirect, and the `find` and `xargs` forms are bash's alone.

The rule's honest limits drop "A PowerShell command does not meet it, on the steers' ground under §The generic ruleset." and gain:

> Under PowerShell it does not see a path a script block builds from `$_`, a provider path other than the filesystem's, or an alias the consumer's profile defines.

### (2) The home anchors and the path-shaped run under PowerShell {design-bearing}

**Not yet applied** — §Untrusted downloads' paragraph on reading a root and a path gains:

> Under PowerShell a value opening `~\`, `$HOME`, `$env:HOME` or `$env:USERPROFILE`, followed by `/`, `\` or its end, is read against the home as `~/` is, the home being the variable the guard reads it from on that host. These are the expansions the shell resolves before any program runs, and the rule models them where every other rule declines on an expansion, since it errs toward refusing.

and §Untrusted downloads' **Path-shaped text** paragraph gains:

> Under PowerShell a run also opens `~\` or one of those variables, and a `:` does not cut a run after a drive letter or after `$env`.

The root knob's members are read the same way, so a `~\`-led root in a Windows consumer's knob file resolves.

### (3) The handler roster reaches the cmdlets {design-bearing}

**Not yet applied** — the `GUARD_KIT_UNTRUSTED_HANDLERS` bullet's default gains the PowerShell programs that list, move, copy, delete, hash, write or shape objects without opening a file's bytes:

> `Get-ChildItem gci dir Copy-Item cpi copy Move-Item mi move Remove-Item ri del erase rd Rename-Item rni ren New-Item ni Get-Item gi Get-FileHash Test-Path Resolve-Path Split-Path Join-Path Set-Location sl chdir Push-Location Write-Output Write-Host Set-Content Add-Content Out-File Out-Null Out-String Select-Object Sort-Object Where-Object Measure-Object Format-Table Format-List`

and its comparison sentence becomes:

> A program is compared by its command word's last path component, and under PowerShell without regard to case and less a trailing `.exe`.

One knob serves both shells: no member above is a bash program that reads a file's bytes. The template `guard-kit/templates/guard-config.knobs` carries the same default.

### (4) The cases {mechanical}

**Not yet applied** — `guard-kit/guard-tests/powershell-cases.tsv` gains a block under the rule, each row naming `~/Downloads/a.json` or `~\Downloads\a.json`:

- block: `Get-Content`, `gc`, `ConvertFrom-Json (Get-Content …)` through a handler's subexpression, `Expand-Archive`, `& ~\Downloads\x.ps1`, `. ~/Downloads/env.ps1`, `Get-ChildItem ~/Downloads | Get-Content`, `$env:USERPROFILE\Downloads\a.json` read by `Get-Content`, and a here-string naming the path piped to `python3`;
- fallthrough: `Get-ChildItem ~/Downloads`, `Copy-Item ~/Downloads/a.json C:\box\`, `Get-FileHash ~/Downloads/b.tgz`, `get-childitem ~/Downloads` in lower case, and a here-string naming the path piped to `Set-Content notes.md`.

`native/src/guard/untrusted.rs`' unit tests pin the `~\` and variable anchors and the drive-letter run.

## The seam

Kit mechanism: the PowerShell arms, the anchors and the default roster's cmdlets. Consumer config: an added handler, such as a sandbox launcher, and a root in the `.local` overlay, as before.

## Producers and consumers

- **The PowerShell verdict.** Producer: the rule, at every PowerShell tool call the shell guard receives. Consumer: the session, which reads the corrective already printed under bash.
- **The anchors.** Producer: the host's home variable. Consumers: the predicate's path and run reads, shared by both halves, so `untrusted-read-guard` reads a `~\` path the same way.
- **Point 2, roster-holding readers.** §The generic ruleset's bash-only class list and the shells clauses `check-guard-registration` reads against the crate's rule table (delta 1). Probe: `git grep -n "Shells" -- guard-kit/SPEC.md native/src/guard`.
- **Point 5, widening, no narrowing.** New red conditions, all blocks: a PowerShell reader taking a bundle path by word, here-string, program position or pipe. No bash verdict moves, and the default roster's additions are no bash reader. Probe: `grep -n -i "downloads" guard-kit/guard-tests/cases.tsv`, every row re-run under the widened roster.
- **Fields.** The roster's new members, read by `Config::handler`.

## Existing sections updated

Roster probe: `git grep -n -e "untrusted_bundle_read" -e "GUARD_KIT_UNTRUSTED_HANDLERS" -- guard-kit native/src/guard` over the kit and the guard module.

- `guard-kit/SPEC.md` §The rule roster, rule `untrusted_bundle_read` — the shells clause, the PowerShell arms and the honest limits (delta 1).
- `guard-kit/SPEC.md` §The generic ruleset — the bash-only steer class list, and the word-read list naming rules that read words under PowerShell (delta 1).
- `guard-kit/SPEC.md` §Untrusted downloads — the anchors and path-shaped text (delta 2).
- `guard-kit/SPEC.md` §Layout and configuration and `guard-kit/templates/guard-config.knobs` — the handler default and comparison (delta 3).
- `native/src/guard/untrusted.rs`, `native/src/guard/prior_art.rs` and `native/src/guard/rules/bundle.rs` (deltas 1, 2 and 3).
- `guard-kit/guard-tests/powershell-cases.tsv` (delta 4).
- `.workflow/release-declarations.md` — a Behavior changes bullet led by the rule's name, since a guard rule is no battery gate (delta 1).
- `docs/guard-kit/SPEC.md` — the generated mirror (all deltas).

## Retired spellings

- None — the rule keeps its name; the removed honest-limit sentence is prose, not a spelling.

## Definition of Done

- [ ] **Causal completeness** — every point of canon-kit/SPEC.md §The causal-completeness check holds for each new state, event, interface and obligation.
- [ ] **Instruction surfaces: instruction only** — the corrective is the bash one, unchanged.
- [ ] **Merged with no information lost** — the PowerShell arms are stated once in the item, each citing the bash arm it ports.
- [ ] **Amendment deleted** — this file removed on merge (`ls guard-kit/SPEC-*.md`).
- [ ] **Removals propagated** — `## Retired spellings` holds.
- [ ] **Entry moved** — `powershell-untrusted-read` moves to Done before the drain stage.
- [ ] **Gaps filed** — cross-component gaps discovered during the work filed as debt tasks (a build-time causal gap is resolved that session, not deferred).
