# SPEC amendment: untrusted-reads

Pairs `guard-untrusted-download-reads`. A file downloaded from an untrusted source can reach a host-side reader, parser, archiver or interpreter with nothing to stop it, and an adopter has had an agent parse downloaded manifests on its host. This amendment adds a block for two paths into such a file: a shell rule, `untrusted_bundle_read`, and a member of its own on the read, search and glob tools, `untrusted-read-guard`. Both use one predicate, the bundle path. A bundle path lies under a configured root, by default the home Downloads directory, or has a component opening a configured prefix. A program that only lists, moves, copies, deletes or hashes bytes may still take one, so a session can still move a download into an isolated place.

**What the tree does today**, each bullet with the probe that settled it:

- No rule or member names a download root. Probe: `git grep -n -i -e "Downloads" -e "untrusted" -- guard-kit/SPEC.md native/src/guard native/src/hook` finds no rule.
- Rule `ro_pipeline` grants the grep, head, cat, find and jq family over any path, so `jq . ~/Downloads/a.json` is a grant candidate today. Probe: §Layout and configuration, `GUARD_KIT_RO_BINS`.
- Rule `abs_script` meets a script run by its absolute path. Probe: §The rule roster, rule `abs_script`. A block placed after it would never see such a run.
- `tool-guard` is rule-free by contract, and the kit's rules on the other tools are members of their own, each owning one subject. Probe: §The tool guard, *Why no generic ruleset behind it*.
- A `~/`-led value is read against `HOME` and compared lexically, a member matching itself and the paths below it at a component boundary. Probe: §The prior-art advisory, *A root word*, which this amendment's root reading follows.
- A tree-free member takes absolute paths only, so a `~/`-led default is refused under the mark. Probe: `grep -n "fn tree_free_path" native/src/hook/mod.rs` and gate-sdk/SPEC.md §The harness-integration arm, the fifth column.
- The shipped project wiring is held to each member's matcher by a unit test, and the plugin's hook file mirrors the template. Probe: `grep -n "project-scope wiring" native/src/hook/mod.rs` and `git grep -n -l "workflow-state-guard" -- plugin guard-kit/templates native/src/gates`.

## What changes

### (1) The bundle path {design-bearing} {user-facing: the entry's deliverable, a bundle path being under a home Downloads directory or having a component matching a consumer-knob prefix}

**Not yet applied** — guard-kit/SPEC.md gains `## Untrusted downloads` after §The binary-count note, opening with the predicate both halves read:

> A file a session downloaded is data from an untrusted source, and the danger is in what reads it: a parser with a flaw, an archive that writes outside its directory, or an interpreter that loads code from beside the script. This section's rule and member refuse a host-side read of such a file. A session handles it through programs that only move its bytes, and reads it in an isolated environment.
>
> **A bundle path** is a path that either:
>
> - **lies under a root**, a member of `GUARD_KIT_UNTRUSTED_ROOTS`, by default `~/Downloads`; or
> - **holds a component opening a prefix**, a member of `GUARD_KIT_UNTRUSTED_PREFIXES`, empty by default. The prefix serves a consumer whose bundles are unpacked into directories it names, such as `bundle-`.
>
> A root and a path are read as §The prior-art advisory reads its roots: a `~/`-led value against `HOME`, a relative one against the payload's working directory, both compared lexically with `..` folded, and a root matching itself and the paths below it at a component boundary. With both knobs empty, both halves are off.
>
> **Path-shaped text.** Code text can name a bundle path without being a path itself, for example an interpreter's `-c` argument or a heredoc body. Inside such text, a path-shaped run is a maximal run of characters that are not blanks, quotes, or `()[]{}<>|&;,=:`, and that holds a `/`. A run is read as a path only when it opens `/` or `~/`, since a relative run in code text has no working directory to resolve against.

### (2) The shell rule {design-bearing} {user-facing: the entry's deliverable, readers, parsers, archivers, a bundle file run or sourced, interpreter code text, `find -exec` and `xargs` refused, with `ls`, `cp` and `sha256sum` silent}

**Not yet applied** — §The rule roster gains, as its first item:

> - **A host-side read of an untrusted download** (`untrusted_bundle_read`) — Declares `raw`, `sq dq hd`, `dequoted` and `body`. Blocked: a bundle path (§Untrusted downloads) reaching a program that may interpret its bytes. Each segment's program is read through the command read, by value and past a wrapper. A program on `GUARD_KIT_UNTRUSTED_HANDLERS` is a **handler**, and every other program is a **reader**. The rule fires when a segment's program is a reader and any of these hold:
>   - a word's value is a bundle path, or holds a path-shaped run that is one, which covers a path operand, a `-c`/`-e` code argument and a `--flag=<path>` operand;
>   - the segment's heredoc body holds such a run;
>   - an input redirect's target is a bundle path;
>   - the program itself is a bundle path, a file run by its path. Since `source` and `.` are readers, a sourced bundle file is covered as well.
>
>   Two forms pass a bundle path to a program the segment does not spell as its command word, and both are read:
>   - **`find` with `-exec`, `-execdir`, `-ok` or `-okdir`.** When a start operand is a bundle path, each such action's program is judged as a reader or a handler, and a reader fires.
>   - **`xargs`.** A segment whose program is `xargs` judges the program xargs runs. A reader there fires when an earlier segment of the same pipeline names a bundle path in any word.
>
>   The block names the path and the root or prefix it falls under. Corrective: copy the file into an isolated environment and read it there, since listing, copying and hashing it here stay open. Placed first in the roster, so no grant, rewrite or steer earlier in the walk meets a bundle read, rule `abs_script`'s grant and the auto-allow band among them.

The section gains the rule's grounds and limits:

> - **Why a roster of handlers and not of readers.** The programs that can interpret bytes are open-ended: every parser, viewer, archiver, interpreter and tool that opens a file. The programs that only move, list or hash bytes are few, and each is stable. A reader missing from a reader roster would let a download through without a word. A handler missing from a handler roster costs one re-issue through a handler that is on it. The rule is a block on a security subject, so it errs toward refusing.
> - **Why first.** A grant blesses the whole call (§The generic ruleset). A bundle read that met rule `ro_pipeline` or rule `abs_script` first would be allowed before this rule saw it.
> - **Honest limits.** The rule sees the call's words. It does not see a path a program builds at run time, a file reached through a symlink outside the roots, a bundle file copied out of the roots and then read, or a read inside a script whose own text the call does not carry. A consumer whose isolated environment is started by a command, such as a container runtime given a mount, adds that program to the handler roster. A PowerShell command does not meet it, on the steers' ground under §The generic ruleset.

### (3) The read-tool member {design-bearing} {user-facing: the entry's deliverable, Read and Grep tool calls on a bundle path refused}

**Not yet applied** — §Untrusted downloads gains:

> **`untrusted-read-guard` holds the read, search and glob tools to the same predicate.** It is a before-tool-call member on Read, Grep and Glob. It reads the payload's path fields: a Read's `file_path`, and a Grep's or a Glob's `path`, which defaults to the payload's working directory where it is absent. It also reads a Glob's `pattern` where that opens `/` or `~/`. Where any of them is a bundle path, the member blocks at exit 2 with the shell rule's message. Otherwise it prints nothing and exits 0, so the harness's own permission system decides. A refused knob read declines with an advise naming the knob file, as `tool-guard`'s does, since a block would stop nothing an edit repairs and the member never sees Edit. <!-- harness-binding: the payload fields the member reads -->
>
> - **Why a member of its own.** `tool-guard` runs the consumer's command and no generic ruleset (§The tool guard), and a kit rule on a tool is a member owning one subject. This member is that subject's owner.
> - **Why it reads a repository.** Its roots default `~/`-led, which the tree-free path rule refuses (gate-sdk/SPEC.md §The harness-integration arm). Its shell half lives in the tree-bound shell guard, so the two halves read the same project knob file and cannot disagree.

### (4) The knobs {mechanical}

**Not yet applied** — guard-kit's table gains three rows, and §Layout and configuration gains a bullet for each:

- `GUARD_KIT_UNTRUSTED_ROOTS` — an array of paths, defaulting to `~/Downloads`. Each member is absolute, `~/`-led, or relative to the toplevel. Empty, it turns the root half off.
- `GUARD_KIT_UNTRUSTED_PREFIXES` — a whitespace list of component prefixes, defaulting to empty. A member holding `/` refuses at exit 2, naming the knob.
- `GUARD_KIT_UNTRUSTED_HANDLERS` — a whitespace list of program names, defaulting to `ls cp mv rm ln mkdir rmdir touch chmod stat du find xargs cd pushd test [ [[ echo printf realpath readlink basename dirname rsync cksum md5sum b2sum sha1sum sha224sum sha256sum sha384sum sha512sum shasum`. A program is compared by its command word's basename. `find` and `xargs` are handlers, because the rule judges the programs they run (delta 2).

The shell guard's declared knob list, `guard::host::KNOBS`, gains all three, and the new member's row declares the same three.

### (5) The member row and its wiring {mechanical}

**Not yet applied** — `native/src/hook/mod.rs` `HOOKS` gains `untrusted-read-guard`: kit `guard-kit`, tree-bound with the reason of delta 3 in its comment, event before-tool-call, and matcher Read, Grep and Glob. The tree-bound roster test gains it. gate-sdk/SPEC.md §The harness-integration arm's fifth-column paragraph names it among the members that read a repository, with its reason. `guard-kit/templates/settings-hooks.json` gains its block, optional like the wakeup block. `plugin/hooks/hooks.json` gains the same block. guard-kit/README.md's wiring step names it. This repository's own settings registration is a settings edit: it is prepared as a diff and applied on the operator's behalf.

### (6) The tests {mechanical} {user-facing: the entry's deliverable, the firing and silent cases it lists}

**Not yet applied** — the tests are:

- **`guard-kit/guard-tests/cases.tsv`** gains block rows: `jq . ~/Downloads/a.json`, `bash ~/Downloads/x/install.sh`, `python3 -I -c "import json; json.load(open('~/Downloads/a.json'))"`, `python3 - <<EOF` with a body naming `~/Downloads/a.json`, `. ~/Downloads/env.sh`, `tar xf ~/Downloads/b.tgz`, `find ~/Downloads -name '*.json' -exec jq . {} +` and `find ~/Downloads -type f | xargs jq .`. Its rows that keep their classification today are `ls ~/Downloads`, `cp ~/Downloads/a.json /tmp/box/`, `sha256sum ~/Downloads/b.tgz`, `find ~/Downloads -name '*.json'` and `find ~/Downloads -type f | xargs sha256sum`.
- **`guard-kit/gate-tests/guard-config-knobs.test.sh`** gains the cases a fixed config cannot hold: an absolute path under a sandbox `HOME`'s Downloads, a prefix match, a consumer-added handler, both knobs empty turning the rule off, and a prefix holding `/` refused.
- **`guard-kit/gate-tests/untrusted-read-guard.test.sh`**, new, drives the member with payloads. A Read under the root, a Grep whose `path` is under it, a Glob whose `pattern` opens there, and a Grep with no `path` from a working directory under it each block at exit 2. A Read elsewhere is silent at exit 0, and so is every call with both knobs empty.
- **The unit tests in the shared predicate's module** hold the path-shaped run, the component boundary and the `..` fold.

## The seam

Kit mechanism: the predicate, the rule, the member, the default handler roster and the default root. Consumer config: added roots and prefixes, which may name private directories and so belong in the `.local` overlay, and added handlers.

## Producers and consumers

- **The bundle path predicate.** Producer: the knobs (delta 4). Consumers: the shell rule (delta 2) and `untrusted-read-guard` (delta 3), through one function in `native/src/guard/untrusted.rs`.
- **The block.** Producer: the rule or the member. Consumer: the session, which reads the corrective.
- **Point 2, roster-holding readers.**
  - §The rule roster and `check-guard-registration`'s arm D, which reads the roster against the crate's rule table (delta 2).
  - `HOOKS`, the tree-bound roster test, gate-sdk/SPEC.md's fifth-column paragraph, the settings template, the plugin's hook file, and the project-wiring and plugin-parity checks that read them (delta 5).
  - Probe: `git grep -n -l "workflow-state-guard" -- . ':!docs'` over the tracked tree, read for every roster of hook members.
- **Point 5, narrowing.** Two new red conditions, both blocks:
  - a bash call whose reader takes a bundle path, which was granted, steered or left to the harness before;
  - a read, search or glob call on a bundle path, where the member is wired.

  No call outside the roots and prefixes changes verdict. Probe: `grep -n -i "downloads" guard-kit/guard-tests/cases.tsv` finds no row today.
- **Fields.** The roots, the prefixes and the handlers, read by the predicate and the rule. The payload's `file_path`, `path` and `pattern`, read by the member.

## Existing sections updated

Roster probe: `git grep -n -e "tool-guard" -e "tree-free" -- guard-kit/SPEC.md guard-kit/README.md gate-sdk/SPEC.md` over the kit and the SDK.

- `guard-kit/SPEC.md` — the new section (deltas 1 and 3), the roster item and its grounds (delta 2), and the knob bullets (delta 4). §The generic ruleset's bash-only classes name the rule among the blocks whose vocabulary is a bash utility's (delta 2).
- `gate-sdk/SPEC.md` §The harness-integration arm — the fifth-column paragraph (delta 5).
- `gate-sdk/SPEC.md` §The hook contract — the payload role's tool-input list and the Claude Code row's tool-call line gain the search calls' `path` and `pattern`, and `native/src/hook/binding.rs` their spellings, since that module's unit test holds the table and the module to one set (delta 3). Probe: `grep -n "WRITTEN_PATH" native/src/hook/binding.rs` finds the one path spelling the module holds, `file_path`.
- `guard-kit/README.md`, `guard-kit/templates/settings-hooks.json`, `plugin/hooks/hooks.json` — the wiring (delta 5).
- `plugin/SPEC.md` §The guards — the Antigravity rendering's sentence naming the wake group as the group left out gains the read group, and `plugin/hooks.json` is unchanged, since gate-sdk/SPEC.md §The hook contract's Antigravity table names no read or search tool (delta 5). `check-plugin-parity` assertion C holds both files to the template. Probe: `grep -n "Tools:" gate-sdk/SPEC.md` over the Antigravity binding table.
- `guard-kit/guard-tests/cases.tsv`, `guard-kit/gate-tests/guard-config-knobs.test.sh`, `guard-kit/gate-tests/untrusted-read-guard.test.sh` (delta 6).
- `docs/guard-kit/SPEC.md` and `docs/gate-sdk/SPEC.md` — the generated mirrors (all deltas).

## Retired spellings

- None — a new rule, a new member and new knobs, and no existing name moves.

## Definition of Done

- [ ] **Causal completeness** — every point of canon-kit/SPEC.md §The causal-completeness check holds for each new state, event, interface and obligation.
- [ ] **Instruction surfaces: instruction only** — the block's corrective names the path and the remedy and carries no grounds.
- [ ] **Merged with no information lost** — the predicate is stated once, in §Untrusted downloads, and the rule and the member cite it.
- [ ] **Amendment deleted** — this file removed on merge (`ls guard-kit/SPEC-*.md`).
- [ ] **Removals propagated** — `## Retired spellings` holds.
- [ ] **Entry moved** — `guard-untrusted-download-reads` moves to Done before the drain stage.
- [ ] **Gaps filed** — cross-component gaps discovered during the work filed as debt tasks (a build-time causal gap is resolved that session, not deferred).
