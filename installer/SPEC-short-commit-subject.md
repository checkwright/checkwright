# SPEC amendment: short-commit-subject

Pairs `installer-short-commit-subject`. `init`'s vendoring commit carries the profile phrase in its subject, so a long kit selection writes a subject far past the width a commit-message check holds a subject to. An adopter's selection reached 139 columns and failed its 72-column check, and the adopter rewrites that commit by hand. This amendment shortens the subject to the version alone and moves the phrase into the commit's body. The `INIT:` reports keep the phrase.

**Direction (the entry's deliverable, scope, not a ruling):** subject `chore: vendor Checkwright v<X.Y.Z>`, the profile phrase moved to the body; installer/SPEC.md's sentence changes, and the `INIT:` reports keep the phrase.

**What the tree does today**, each bullet with the probe that settles it:

- One format string builds the message, `chore: vendor Checkwright kits (<phrase>, v<version>)`, and both the vendoring commit and the no-op exit's residue commit take it. Probe: `git grep -n "vendor Checkwright" -- native/src`, one hit, `native/src/installer/init.rs`, read with the `message` uses after it.
- The message reaches git as one `-m` argument, so a message holding a blank line is a subject and a body. Probe: `git_commit` in `native/src/installer/mod.rs` runs `git commit -q -m <message>`.
- installer/SPEC.md §init says the phrase names the install in the commit subject. Probe: `git grep -n "in the commit subject" -- installer/SPEC.md`.
- Two readers assert on the subject: the consumer smoke's complement legs, which hold every left-out kit named in it, and the PowerShell leg, which matches `vendor Checkwright kits` on the newest commit. Probe: `git grep -n -e "format=%s" -e "vendor Checkwright kits" -- native/src/emit/installer_smoke .github`.
- The phrase holds no character but kit names, `profile`, `with`, `without`, `and`, commas and spaces, so a wrap on spaces never splits a kit name. Probe: `profile_phrase` in `native/src/installer/init.rs`.
- `uninstall`'s subject names the profile, never the phrase, and stays as it is. Probe: `git grep -n "remove Checkwright kits" -- native/src`.

## What changes

### (1) The vendoring message {mechanical} {user-facing: the entry's deliverable, the subject `chore: vendor Checkwright v<X.Y.Z>` with the profile phrase moved to the body}

**Not yet applied.** installer/SPEC.md §init's sentence opening "**The profile phrase names the install, in the commit subject and in every `INIT:` report.**" is re-phrased as:

> **The commit's subject names the version, and the profile phrase names the install, in the commit's body and in every `INIT:` report.** The subject is `chore: vendor Checkwright v<version>`, so its width is the version's alone and no selection lengthens it. The body is the phrase, wrapped on spaces into lines of at most 72 characters. The phrase is the profile, then `with` and …

The rest of the paragraph, the phrase's grammar and its example, stands. The §init sentence "It makes **one commit** naming the install and the version" stands, since the message still names both. The no-op exit's residue commit takes the same message, as "under the vendoring commit's message" already says.

**Why the body wraps.** A commit-message check bounding the subject commonly bounds each body line too, as gate-sdk/SPEC.md §check-commit-subject's `GATE_SDK_COMMIT_BODY_WIDTH` does, and a long selection's phrase is as long as the subject it left. The width is a fixed 72, with no knob: `init` commits before the tree holds any knob file it could read, and an adopter whose check is narrower commits under its own message with `--no-commit`, as §init already says for a `commit-msg` hook refusing the message. A single kit name longer than the width stands on its own line, unbroken.

`native/src/installer/init.rs` builds the message in one function, the subject, a blank line and the wrapped body, and both commits take it. Its unit test holds the subject's form, each body line at most 72 characters unless it is one word, and the body's words, joined by single spaces, equal to the phrase, for a selection whose phrase passes 139 characters.

### (2) The complement legs read the body {mechanical}

**Not yet applied.** installer/SPEC.md §The consumer smoke, *The `complement` legs*, ends "and the install's `INIT:` line and its commit's subject must each name every left-out kit". It becomes "and the install's `INIT:` line and its commit's body must each name every left-out kit".

`native/src/emit/installer_smoke/companion.rs` reads the body, `git log -1 --format=%b`, in place of the subject, and names it `commit body` in its refusal. The containment check stands, since the wrap breaks only on spaces.

### (3) The PowerShell leg's match {mechanical}

**Not yet applied.** `.github/workflows/platform-legs.yml`, the PowerShell leg's check "init committed the vendoring and left the consumer worktree clean", matches `vendor Checkwright v` on `git log --oneline -1` in place of `vendor Checkwright kits`. Its oracle is the remote run: the leg is `install-smoke-pwsh-windows`, run on a Windows runner alone, so it is read from the push's run.

## Producers and consumers

- **The vendoring message.** Producer: `init`, at its commit and at the no-op exit's residue commit, on every install that commits. Consumers: git; the adopter's `commit-msg` hooks, through git; the complement legs (delta 2), which read the body; the PowerShell leg (delta 3), which reads the subject.
- **The subject.** Read by an adopter's commit-message check and by the PowerShell leg. Its one field beyond the fixed words is the version, which the leg's match does not pin, so a release bump never reds it.
- **The body.** Read by the complement legs and by a human reading the log. It carries the phrase and nothing else, so every word has the reader the subject's parenthesis had.
- **Point 2, roster-holding readers.** The probe `git grep -n -e "vendor Checkwright" -e "format=%s" -e "commit's subject" -- installer native/src .github` lists every reader of the subject. `uninstall`'s message is its own and is not read by them.
- **Point 5, narrowing.** The subject narrows: it no longer carries the phrase. Its readers' red conditions are the complement legs' "names no left-out kit", moved to the body by delta 2, and the PowerShell leg's match, moved by delta 3. Before either move, each reds on the first install of the new message.

## Existing sections updated

Roster probe: `git grep -n -e "vendor Checkwright kits" -e "in the commit subject" -e "commit's subject" -- . ':!TASK-QUEUE.md' ':!.workflow'`.

- `installer/SPEC.md` §init — the profile-phrase sentence (delta 1).
- `installer/SPEC.md` §The consumer smoke — the complement legs' sentence (delta 2).
- `native/src/installer/init.rs` — the message function, both commits taking it, its unit test, and the comment above the phrase builder that says the commit subject shares the phrase (delta 1).
- `native/src/emit/installer_smoke/companion.rs` — the body read and its refusal's noun (delta 2).
- `.github/workflows/platform-legs.yml` — the PowerShell leg's match (delta 3).
- `.workflow/release-declarations.md` — a behaviour change: `init`'s vendoring commit subject is `chore: vendor Checkwright v<X.Y.Z>`, and the profile phrase is in the commit's body. Problem: a long kit selection wrote a subject past a commit-message check's width. Probe: none, since the subject is written at install time and an adopter's history is not rewritten (delta 1).
- `.workflow/surface-ceiling.txt` — the row for installer/SPEC.md, re-stamped with `--emit always-loaded --ceiling` (deltas 1 and 2).
- `docs/installer/SPEC.md` — the generated mirror (all deltas).

## Retired spellings

- `vendor Checkwright kits` — the subject's old fixed words, in the format string and the PowerShell leg's match (deltas 1 and 3).
- `in the commit subject and in every` — the §init sentence placing the phrase in the subject (delta 1).
- `commit's subject must each name` — the complement legs' sentence reading the subject (delta 2).

## Definition of Done

- [ ] **Causal completeness** — every point of canon-kit/SPEC.md §The causal-completeness check holds for each new state, event, interface and obligation.
- [ ] **Instruction surfaces: instruction only** — no instruction surface is touched.
- [ ] **Merged with no information lost** — §init's sentence is re-phrased in place, and the phrase's grammar is stated once.
- [ ] **Run the system** — the consumer smoke's complement legs run green locally against the new message, and the PowerShell leg reads green on the push's run.
- [ ] **Amendment deleted** — this file removed on merge (`ls installer/SPEC-*.md`).
- [ ] **Removals propagated** — `## Retired spellings` holds, and `check-amendment-retired-spelling` runs green.
- [ ] **Entry moved** — `installer-short-commit-subject` moves to Done before the drain stage, once the push's PowerShell leg is read, under build's remote-oracle rule.
- [ ] **Gaps filed** — cross-component gaps discovered during the work filed as debt tasks (a build-time causal gap is resolved that session, not deferred).
