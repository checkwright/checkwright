# SPEC amendment: powershell-untrusted-read

Pairs `powershell-untrusted-read`. Rule `untrusted_bundle_read` judges bash alone, so a PowerShell call that reads a download, such as `Get-Content` or `Expand-Archive` on a Downloads path, meets no block. This amendment puts the rule under the two-part test at the vocabulary the test admits: the cmdlet and alias roster plus the shell's invocation grammar, a root matched as a literal absolute path. It lands after the heredoc narrowing merged into guard-kit/SPEC.md §The rule roster, the rule's body arm that a later PowerShell arm ports.

**Direction (lead, 2026-12-03, not a ruling):** narrow. No PowerShell measurement is in the friction log and no adopter has a PowerShell repro, so the test's ground for an earned counterpart holds only for what it already admits. The home anchors (`~\`, `$HOME`, `$env:HOME`, `$env:USERPROFILE`), here-strings, subexpressions, script blocks and the `*>` stream operators are deferred, as one entry whose trigger is a PowerShell measurement in the friction log or an adopter's PowerShell repro.

**What the tree does today**, each bullet with the probe that settled it:

- The rule's item carries no shells clause, so it applies to bash alone, and §The generic ruleset lists it among the tool and discipline steers that read a bash utility's vocabulary. Probe: `grep -n "untrusted_bundle_read" guard-kit/SPEC.md`, the roster item and the bash-only class list.
- The handler roster is compared by a basename cut at `/` and case-sensitively. Probe: `grep -n "fn handler" native/src/guard/untrusted.rs`.
- The PowerShell cases carry no bundle row. Probe: `grep -n -i "downloads" guard-kit/guard-tests/powershell-cases.tsv` finds none.

## What changes

### (1) The rule meets the two-part test {design-bearing} {user-facing: a PowerShell read of a download goes from allow to block}

**Not yet applied** — rule `untrusted_bundle_read`'s item gains the clause `Shells` `bash` and `powershell`, and §The generic ruleset's bash-only steer class drops the rule. Both parts hold at this scope: its subject is the host's filesystem, a fact other than the shell, and its vocabulary under PowerShell is a roster of cmdlet names and aliases, the handler roster, plus the invocation grammar the test admits. The item gains:

> Under PowerShell the rule takes the PowerShell reader's segments, pipe members and words, and fires when a member's program is a reader and any of these holds:
>
> - a word's value, through the word read, is a bundle path or holds a path-shaped run that is one, a host's `-Command` text included;
> - the program itself is a bundle path, a command word in path position or after the call operator `&` or the dot-source operator `.`;
> - an earlier member of the same pipeline names a bundle path in any word, since a PowerShell pipe binds what it carries to the next member's parameters as `xargs` binds words.
>
> A root is matched as the literal absolute path its value spells. A word holding an expansion is declined as under every other rule, and the `find` and `xargs` forms are bash's alone.

The rule's honest limits drop "A PowerShell command does not meet it, on the steers' ground under §The generic ruleset." and gain:

> Under PowerShell it sees a path only as a literal word. It does not see a home anchor or other variable, a here-string, a subexpression or script block, a provider path other than the filesystem's, or an alias the consumer's profile defines.

### (2) The handler roster reaches the cmdlets {design-bearing}

**Not yet applied** — the `GUARD_KIT_UNTRUSTED_HANDLERS` bullet's default gains the PowerShell programs that list, move, copy, delete, hash, write or shape objects without opening a file's bytes:

> `Get-ChildItem gci dir Copy-Item cpi copy Move-Item mi move Remove-Item ri del erase rd Rename-Item rni ren New-Item ni Get-Item gi Get-FileHash Test-Path Resolve-Path Split-Path Join-Path Set-Location sl chdir Push-Location Write-Output Write-Host Set-Content Add-Content Out-File Out-Null Out-String Select-Object Sort-Object Where-Object Measure-Object Format-Table Format-List`

and its comparison sentence becomes:

> A program is compared by its command word's last path component, and under PowerShell without regard to case and less a trailing `.exe`.

One knob serves both shells: no member above is a bash program that reads a file's bytes. The template `guard-kit/templates/guard-config.knobs` carries the same default.

### (3) The cases {mechanical}

**Not yet applied** — `guard-kit/guard-tests/powershell-cases.tsv` gains a block under the rule, each row naming `~/Downloads/a.json`:

- block: `Get-Content`, `gc`, `Expand-Archive`, `& ~/Downloads/x.ps1`, `. ~/Downloads/env.ps1` and `Get-ChildItem ~/Downloads | Get-Content`;
- fallthrough: `Get-ChildItem ~/Downloads`, `Copy-Item ~/Downloads/a.json C:\box\`, `Get-FileHash ~/Downloads/b.tgz` and `get-childitem ~/Downloads` in lower case.

## The seam

Kit mechanism: the PowerShell arms and the default roster's cmdlets. Consumer config: an added handler, such as a sandbox launcher, and a root in the `.local` overlay, as before.

## Producers and consumers

- **The PowerShell verdict.** Producer: the rule, at every PowerShell tool call the shell guard receives. Consumer: the session, which reads the corrective already printed under bash.
- **Point 2, roster-holding readers.** §The generic ruleset's bash-only class list and the shells clauses `check-guard-registration` reads against the crate's rule table (delta 1). Probe: `git grep -n "Shells" -- guard-kit/SPEC.md native/src/guard`.
- **Point 5, widening, no narrowing.** New red conditions, all blocks: a PowerShell reader taking a bundle path by word, program position or pipe. No bash verdict moves, and the default roster's additions are no bash reader. Probe: `grep -n -i "downloads" guard-kit/guard-tests/cases.tsv`, every row re-run under the widened roster.
- **Fields.** The roster's new members, read by `Config::handler`.

## Existing sections updated

Roster probe: `git grep -n -e "untrusted_bundle_read" -e "GUARD_KIT_UNTRUSTED_HANDLERS" -- guard-kit native/src/guard` over the kit and the guard module.

- `guard-kit/SPEC.md` §The rule roster, rule `untrusted_bundle_read` — the shells clause, the PowerShell arms and the honest limits (delta 1).
- `guard-kit/SPEC.md` §The generic ruleset — the bash-only steer class list, and the word-read list naming rules that read words under PowerShell (delta 1).
- `guard-kit/SPEC.md` §Layout and configuration and `guard-kit/templates/guard-config.knobs` — the handler default and comparison (delta 2).
- `native/src/guard/untrusted.rs` and `native/src/guard/rules/bundle.rs` (deltas 1 and 2).
- `guard-kit/guard-tests/powershell-cases.tsv` (delta 3).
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
