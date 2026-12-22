# SPEC amendment: a handler's options and variables that name a program are read

Amends `guard-kit/SPEC.md` §The rule roster (rule `untrusted_bundle_read`), §Layout and configuration (`GUARD_KIT_UNTRUSTED_HANDLERS`) and §Testing, for queue entry `untrusted-handler-operands`. Once the rule classes a segment's program as a handler it reads no further word of the call, though some handler options name a program to run. Probed on the hook under the default knobs, with `<bundle>` under the default root, each of these passes today: `rsync -e 'bash <bundle>/x.sh' a host:b`, `rsync --rsync-path=<bundle>/run.sh a host:b`, a leading `RSYNC_RSH='bash <bundle>/x.sh'` ahead of `rsync` or of `timeout 5 rsync`, and `find . -exec bash <bundle>/x.sh \;`. The bare `bash <bundle>/x.sh` is refused.

**Filed as a feature.** The entry reached this stage as debt. It needs a table the SPEC owns, which is a design ruling, so the entry moves to the feature section with this amendment (canon-kit/SPEC.md §The amendment lifecycle, the feature/debt litmus). The unit set is unchanged.

**The ruled reach.** The `find -exec` form and the leading-variable form stay in, as the same defect (lead decision, 2026-12-22). Ordinary `rsync`, `scp` and `find` calls keep passing, from the lead's dispatch.

**Stage decisions, inside that envelope:**

- *A table row applies to a listed handler and to a program named inside another row's value* (lead decision, 2026-12-22). So `rsync -e 'ssh -i <bundle>/key.pem' a host:b` keeps passing though `ssh` is no default handler, while `rsync -e 'ssh -o ProxyCommand=<bundle>/x' a host:b` blocks. An off-roster program that leads a segment, or that `find` or `xargs` runs, stays a reader, as today, so nothing here moves from block to allow.
- *A handler with no row stays unread.* Its listing is the consumer's claim, and the block's own corrective, a fixed-argv wrapper on the roster, depends on it.
- *An unknown option costs a refusal only where a bundle path stands beside it.* Refusing every call with an unknown option would block calls that name no bundle.

## What changes

### (1) The rule reads the options that name a program {design-bearing} {user-facing: judging a program-taking option's value as a reader word is the queue entry's deliverable, promoted by lead decision; ordinary calls keep passing by the lead's dispatch}

`guard-kit/SPEC.md` §The rule roster, rule `untrusted_bundle_read`, after the `find` and `xargs` bullets (**Not yet applied**):

> **A handler can be handed a program to run**, in an option or in a variable, and the table below holds the ones the rule reads. A row applies to a listed handler, whether it leads the segment or `find` or `xargs` runs it, and to a program named inside another row's value. A program off the roster that leads a segment, or that `find` or `xargs` runs, stays a reader.
>
> | program | options whose value is a command | options whose value is a file that can name a program | variables whose value is a command |
> | --- | --- | --- | --- |
> | `rsync` | `-e`, `--rsh`, `--rsync-path` | `--config` | `RSYNC_RSH`, `RSYNC_CONNECT_PROG`, `RSYNC_SHELL`, and the `ssh` row's |
> | `scp` | `-S`, `-D`, `-o` | `-F` | the `ssh` row's |
> | `sftp` | `-S`, `-D`, `-o` | `-F`, `-b` | the `ssh` row's |
> | `ssh` | `-o` | `-F`, `-I` | `SSH_ASKPASS`, `SSH_SK_HELPER` |
>
> - **A command value** is split into words as a shell splits them, quotes honoured, and judged as a segment of its own. Its first word is the program: a bundle path there fires, a program with a row is judged by that row, and any other program off the handler roster is a reader whose every word is judged.
> - **A file value** fires when it is a bundle path. The value `none` names no file.
> - **An `-o` value** is a keyword and its argument, apart by `=` or a blank, the keyword read without regard to case. The argument of `ProxyCommand`, `LocalCommand` and `KnownHostsCommand` is a command value, and that of `PKCS11Provider`, `SecurityKeyProvider`, `XAuthLocation` and `Include` a file value. `IdentityFile`, `CertificateFile`, `UserKnownHostsFile`, `GlobalKnownHostsFile`, `ControlPath`, `IdentityAgent` and `RevokedHostKeys` name data and pass. Any other keyword's argument is read as code text.
> - **An option is read in every spelling its program takes**: apart from its value, attached to it, behind `=`, and closing a cluster of short options (`-ave`). Options are read after operands too, and none after `--`.
> - **An option the table does not know** has its attached value and the word after it judged as a reader's words, since the rule cannot tell a value from an operand. The crate carries, per row, the program's other options and whether each takes a value; those pass unread. So a bundle path beside an unknown option is refused, and an unknown option elsewhere costs nothing.
> - **A variable** is read where a leading assignment of the segment sets it.
>
> A handler with no row is not read past its name.

`native/src/guard/untrusted.rs` gains the rows and the inert-option rosters. `native/src/guard/rules/bundle.rs` gains one function that judges a program and its words, returning the hit and the program that earned it, and `reader`'s handler answer, `xargs_program` and `find_hit` route through it. `xargs_program` returns the program's words with it. The program's wrappers are dropped by the command read's own strip (`past_wrappers` in `native/src/guard/rules/mod.rs`). The leading assignments are the `stripped` words `untrusted_bundle_read` already holds.

The inert rosters are read off each program's own help or synopsis: `rsync --help` of rsync 3.5.2 with its `--no-<option>` forms, and the synopses of OpenSSH 10.6's `ssh`, `scp` and `sftp`. The build adds the spellings of the `rsync` macOS ships, whose help this stage could not read (inferred: it differs). A long option is matched whole, since rsync refuses an abbreviation (probed, `--rs=`).

### (2) A `find` action's words are judged whatever the start operand {design-bearing} {user-facing: the `find -exec` form stays in the deliverable, lead decision, 2026-12-22}

The `find` bullet of the same section is replaced by (**Not yet applied**):

> - **`find` with `-exec`, `-execdir`, `-ok` or `-okdir`.** Each action's words, up to its `;` or its `{} +`, are judged as a segment of their own, whatever the start operand, so a bundle program or a bundle operand of a reader fires. The word `{}` stands for what `find` found and is read as no path of its own: a reader taking the action fires as well when a start operand is a bundle path. A `find` with no start operand starts at the working directory.

In `native/src/guard/rules/bundle.rs`, `find_hit` judges the actions before it asks for a bundle start, and keeps today's verdict where one exists. A handler action on a bundle path (`-exec cp <bundle>/a . \;`) and a test naming one (`-newer <bundle>/a`) pass as today.

### (3) The block names the program it judged {mechanical} {user-facing: follows delta 1, whose refusal it explains, lead decision, 2026-12-22}

The same section's block paragraph, its first sentence replaced by (**Not yet applied**):

> The block names the path, the root or prefix it falls under, and the program judged a reader, with the option or variable that handed it over where one did. For an option the table does not know, it names the option.

`Hit` in `native/src/guard/untrusted.rs` carries that program and its carrier, both absent for `untrusted-read-guard`, whose message is unchanged. `message` prints them.

### (4) The PowerShell arm reads the same options {design-bearing} {user-facing: the same defect and direction as delta 1}

The same section's PowerShell arm gains, after its list (**Not yet applied**):

> A handler with a row has its options read by the table above, each word by this arm's own word read, so a word holding an expansion is declined. Its variables are not read, since PowerShell sets one in a statement of its own.

In `native/src/guard/rules/bundle.rs`, `powershell_read`'s handler branch calls delta 1's function rather than continuing.

### (5) The honest limits say what the table does not hold {mechanical}

The same section's **Honest limits** bullet gains (**Not yet applied**):

> The option table is a roster of programs the kit knows. A handler a consumer lists that has no row, and a variable the loader or the shell reads ahead of any program (`LD_PRELOAD`, `PATH`), can hand over a bundle program unseen. So can a variable set in an earlier call, an option arriving through `xargs`' input, a relative path given to an `-o` keyword the table does not name, and a configuration file outside the roots that names a bundle program.

§Layout and configuration's `GUARD_KIT_UNTRUSTED_HANDLERS` row gains (**Not yet applied**):

> Listing a program with a row in rule `untrusted_bundle_read`'s option table admits its operands, not a program its options name.

### (6) The cases and the behavior declaration {mechanical}

`guard-kit/guard-tests/cases.tsv` gains, under the rule's rows, with `<bundle>` spelled under the default root (**Not yet applied**):

- **block:** `rsync -e 'bash <bundle>/x.sh' a host:b`, and the same value as `-e=`, attached, closing `-ave`, as `--rsh=` and as `--rsh` apart; `--rsync-path=<bundle>/run.sh`; `rsync a host:b -e <bundle>/x.sh`; `rsync -e 'ssh -o ProxyCommand=<bundle>/x' a host:b`; the leading `RSYNC_RSH=` alone and ahead of `timeout 5 rsync`; `RSYNC_CONNECT_PROG=`; `rsync --not-an-option <bundle>/x host:b`; `find . -exec bash <bundle>/x.sh \;`; `find . -exec rsync -e 'bash <bundle>/x.sh' {} host:b \;`; `find /etc -name a | xargs rsync -e <bundle>/x.sh`; and, blocked today and still blocked since neither program is on the default roster, `find <bundle> -exec scp {} host:b \;`, `find <bundle> -exec ssh host cat {} +` and `cat <bundle>/x | xargs ssh host`.
- **fallthrough:** `rsync -av --delete --exclude=.git <bundle>/x/ host:b/`; `rsync -av -e ssh <bundle>/x host:b`; `rsync -av -e 'ssh -p 2222' <bundle>/x host:b`; `rsync -e 'ssh -i <bundle>/key.pem' a host:b`; `rsync --not-an-option a host:b`; `find . -exec cp <bundle>/a . \;`; `find . -newer <bundle>/a -print`.

`guard-kit/gate-tests/payload-cwd-readers.test.sh` gains a session whose working directory is under a root: `rsync -av -e ssh a host:b`, `rsync -av -e 'ssh -p 2222' a host:b` and `LC_ALL=C ls a` pass. `guard-kit/gate-tests/guard-config-knobs.test.sh`, or a new suite beside it, holds the rows needing a handler roster of their own: with `scp` listed, `scp <bundle>/a host:b`, `scp -i <bundle>/key a host:b` and `scp -o IdentityFile=<bundle>/key a host:b` pass, and `-S`, `-F`, `-o ProxyCommand=` and `-o 'proxycommand …'` naming a bundle file block; a listed wrapper with no row passes a bundle operand. `guard-kit/guard-tests/powershell-cases.tsv` gains one blocked and one passing `rsync -e` row. `guard-kit/SPEC.md` §Testing names them where it names the rule's cases.

`.workflow/release-declarations.md` gains a bullet in its behavior section, in the building commit (gate-sdk/SPEC.md §upgrade-smoke), saying (**Not yet applied**): rule `untrusted_bundle_read` now blocks a download handed to a handler as a program, in `rsync`'s `-e`, `--rsh`, `--rsync-path` and `--config`, in `RSYNC_RSH`, `RSYNC_CONNECT_PROG` and `RSYNC_SHELL`, in a `find` execute action from any start, and, where a consumer lists them, in `ssh`, `scp` and `sftp`'s program-naming options. A download beside an `rsync` option the table does not know is blocked too. An `rsync`, `scp` or `find` call that only moves or lists a download passes as before, a download used as an ssh key included.

## Producers and consumers

- **The option table** (new contract). Producer: the crate, with no knob, so every configuration with a root or a prefix set has it, the default among them. Consumer: rule `untrusted_bundle_read` in both shells. No other reader classifies a handler: `grep -rn "\.handler(" native/src` names `native/src/guard/rules/bundle.rs` alone.
- **The hit's program and carrier** (new fields). Consumer: `message`, read by the rule; `untrusted-read-guard` leaves them absent.
- **`GUARD_KIT_UNTRUSTED_HANDLERS`** (narrowed). Its members and default stay. A listed program with a row no longer passes every word.
- **Point 5, narrowing.** The readers of the narrowed corpus are the sessions issuing these calls. The red condition is a bundle path in a program-naming position, or beside an option the table does not know.
- **Point 6.** Each default handler either has a row (`rsync`), is read by its own form (`find`, `xargs`), or takes no option naming a program, by this stage's reading of their manuals (inferred). `Where-Object` and `Sort-Object` take a script block, which the PowerShell arm's own limit already names.

## Existing sections updated

- `guard-kit/SPEC.md` §The rule roster — the table paragraph (delta 1), the `find` bullet (delta 2), the block paragraph (delta 3), the PowerShell arm (delta 4) and the honest limits (delta 5).
- `guard-kit/SPEC.md` §Layout and configuration — the `GUARD_KIT_UNTRUSTED_HANDLERS` row (delta 5).
- `guard-kit/SPEC.md` §Testing — the rule's cases (delta 6).
- `native/src/guard/untrusted.rs` — the rows, the inert rosters, `Hit` and `message` (deltas 1 and 3).
- `native/src/guard/rules/bundle.rs` — the judging function, `reader`, `find_hit`, `xargs_program`, `powershell_read` (deltas 1, 2 and 4).
- `guard-kit/guard-tests/cases.tsv` — the rows (delta 6).
- `guard-kit/guard-tests/powershell-cases.tsv` — the rows (delta 6).
- `guard-kit/gate-tests/payload-cwd-readers.test.sh` — the working directory under a root (delta 6).
- `guard-kit/gate-tests/guard-config-knobs.test.sh` — the consumer-listed rows (delta 6).
- `.workflow/release-declarations.md` — the behavior bullet (delta 6).
- `docs/guard-kit/SPEC.md` — the generated SPEC mirror, regenerated by the command its freshness gate prints (all deltas).

## Retired spellings

- None — the deltas add a table and narrow a verdict, and rename nothing.

## Definition of Done

- [ ] **Causal completeness** — every point of canon-kit/SPEC.md §The causal-completeness check holds for the option table and the hit's new fields.
- [ ] **Merged with no information lost** — the `find` bullet and the block sentence re-phrased in place.
- [ ] **Behaviour pinned** — every row of delta 6 passes in its suite, the passing rows among them.
- [ ] **Declared** — the behavior bullet lands in the building commit.
- [ ] **Entry moved** — `untrusted-handler-operands` moved to Done in a stage before the drain stage.
- [ ] **Amendment deleted** — this file removed on merge (`ls guard-kit/SPEC-*.md`).
- [ ] **Removals propagated** — no spelling retired.
- [ ] **Gaps filed** — cross-component gaps found during the work filed through `--emit file-gap`.
