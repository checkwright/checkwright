# SPEC amendment — a workspace run scans what it is about to send

Amends `delegation-kit/SPEC.md` and `gate-sdk/SPEC.md` for queue entry `foreign-outbound-scan`. A `--workspace` run records what it hands the vendor in `sent.txt`, and the only thing that judges the record is a command the consumer writes, `DELEGATION_KIT_FOREIGN_OUTBOUND_CMD`. An adopter keeping private terms from leaving therefore maintains its own scanner. This amendment adds a scan in the kit, configured by three per-adapter knobs, that reads the prompt, every file and every path in process before the command and the spawn.

**The scan rides beside the command, never in place of it (stage decision).** The lists state literal terms and patterns. A rule they cannot state, such as a secret scanner's, stays the command's, and both must pass.

**The gzip decoder is adopted, not written (lead decision, survey-settled).** `miniz_oxide` inflates and `adler2` is its one dependency. The gzip member header and trailer, and the CRC-32 the trailer carries, are hand-written. Both crates build at the crate's 1.71 floor and lock no other package.

Refused:

- *Reading `GATE_SDK_DENY_TERMS` by default.* Its lists are optional and judge the tracked tree. A required list fails closed where an optional one reads as empty, and what may leave for one vendor is a choice made per adapter.
- *Treating every compressed file as a hit.* It would make every tarball unsendable. Gzip is the format a built workspace commonly carries, and its decoder costs about 20 KB.
- *Exempting by path or by object existence.* A path says where a file sits, not what it holds. An object store also holds unpushed and dangling objects.
- *An `outbound=` field on the line.* The verdict's reason names the file, so the line contract gains no field.

## What changes

### (1) The outbound scan {design-bearing} {user-facing: the queue entry's deliverable, accepted reshaped — a workspace run with a list configured refuses a hit at exit 2 and records it in outbound.txt without the term}

`delegation-kit/SPEC.md` §A caller-given workspace gains, after the `sent.txt` paragraph and its grounds and before "**The outbound check refuses before anything is sent.**", the text below. **Applied** but for the `gzip:` and delta 2 record forms, the refs fault and the exemption paragraph with its last three grounds, which stay **Not yet applied** until the gzip reader and the exemption land. The applied text also names the prompt beside a file in no fault, since the prompt is read once before the record, and gains the stage decision above as a ground:

> **The outbound scan judges the record's bytes in process.** Where `DELEGATION_KIT_FOREIGN_OUTBOUND_TERMS` or `DELEGATION_KIT_FOREIGN_OUTBOUND_PATTERNS` names a list for the adapter, the executor scans after `sent.txt` is written and before the outbound check. It reads the prompt, each file the record lists, and the relative path of every entry in the snapshot, directories included. It reads each file once, and the bytes it scans are the bytes it hashes against the file's record line. Matching is on bytes, one line at a time, a line ending at `\n`.
>
> - **A term** hits a line by gate-sdk/SPEC.md §check-tree-terms' rule: no ASCII letter or digit on either side, ASCII case folded.
> - **A pattern** hits by §check-commit-msg's rule, `rule-except` included. An id with `rule-scope` judges only a file whose workspace-relative path one of its globs matches. It judges neither the prompt nor any path.
> - **The lists** take gate-sdk/SPEC.md §The deny-term list's term and ERE pattern-file grammars, `# rule:` ids included. Every list a knob names is required.
>
> **A hit refuses the send.** The run fails `FAILED (outbound: <n> hit(s), see outbound.txt)` at exit 2, as a refusing check does: the check is not run, nothing is spawned, `sent.txt` is removed, and the line reads `exit=-`, `wall_ms=-`, `report=none` and `sent=none`. `outbound.txt` in the run's directory holds one record per hitting line and id, ordered by subject, line and id:
>
> - `prompt:<line>: [<ID>]`;
> - `file:<path>:<line>: [<ID>]`;
> - `gzip:<path>:<line>: [<ID>]`, where `<line>` counts within the decompressed stream;
> - `name:<path>: [<ID>]`, a path that hits;
> - `file:<path>: gzip (<why>)` and `file:<path>: compressed (<format>)` (delta 2).
>
> `<ID>` is the `# rule:` id in force, else `TEXT-DENIED`. A record never prints a term, a matched span or a line. A new run under the key clears `outbound.txt` with the key's other returns.
>
> **It fails closed.** Each of these is `FAILED (outbound: <why>)` at exit 2, unsent and unrecorded, found before any byte is judged:
>
> - a named list that is absent, not a regular file, unreadable or malformed, or that holds no live term or pattern;
> - a pattern the engine refuses, its GNU escape named (gate-sdk/SPEC.md §The POSIX ERE matcher);
> - a declared ref that does not resolve, or a refs element for an adapter with no list;
> - the prompt or a file that is unreadable, or whose bytes do not match its record line.
>
> **The exemption is by content.** `DELEGATION_KIT_FOREIGN_OUTBOUND_REFS` names `<repository>:<ref>` pairs for the adapter. A file's content records are dropped when its raw bytes, hashed as a git blob in that repository, name a blob reachable from the ref. The records of an exempt gzip file's stream go with them, and so do its `gzip (<why>)` and `compressed (<format>)` records (lead ruling, align). The prompt and every path are never exempt. Each run with a list resolves every declared ref, whether or not anything hits. Reachability is read only when a file hits: one `git rev-list --objects` per ref, and one `git hash-object --stdin` per hitting file.
>
> - **Why in process.** The scan judges the bytes the record hashed, so no window opens between the record and the judgment.
> - **Why bytes.** A workspace file need not be UTF-8, and a term inside a binary leaves just as surely.
> - **Why reachable and not present.** An object store holds unpushed and dangling objects, which say nothing about what has already left.
> - **Why the ref names its repository.** The launching repository may not hold the public history.
> - **Honest limit:** a remote-tracking ref proves that the bytes reached that remote, not that the remote is public. A consumer declares refs of remotes it knows to be public.

The same section's **The spawn** paragraph says "**A workspace run reaches no object store of this repository.**", which the scan's reads make untrue of the executor, since a declared repository may be this one. The sentence becomes (**Not yet applied**):

> **A workspace run hands the vendor no object store of this repository.** No clone is made, the executor runs no git in the workspace, and the spawn's environment neither names a repository nor lets one be found. The outbound scan's git reads run before the spawn, from a declared repository and never in the workspace.

The scan reads the term rule through the crate's one implementation, `word_hit` in `native/src/gates/tree_terms.rs`, which already takes bytes, and writes no second.

### (2) Compressed files {design-bearing} {user-facing: the queue entry's deliverable — a gzip file is read through under a cap, and any other compressed format is a hit}

`delegation-kit/SPEC.md` §A caller-given workspace, after delta 1's text (**Not yet applied**):

> **A compressed file is read through or refused, judged by its leading bytes.** The scan reads every file's raw bytes. A file opening with gzip's magic, `1f 8b`, is also inflated, each RFC 1952 member in turn, and the stream is scanned as content. It is a hit, `gzip (<why>)`, when any of these holds:
>
> - a header has reserved flag bits set, or a header CRC that does not match;
> - the stream is corrupt or truncated;
> - a member's CRC-32 or size does not match its trailer;
> - bytes that are not a member follow the last member;
> - the output passes 64 MiB.
>
> A file opening with another compressed format's magic is a hit, `compressed (<format>)`. The formats are zip, bzip2, xz, zstd, 7z, lzip, lz4 and rar. So is a decompressed stream that itself opens with any of these magics, gzip included.
>
> - **Why a hit for what it cannot read.** A guard refuses what it cannot read. A caller sends such a file uncompressed or not at all.
> - **Why the magic and not the name.** A name says nothing about content.
> - **Why a cap.** A small stream can inflate without bound. The cap bounds the memory a run holds.
> - **Honest limit:** content compressed inside a container's own structure, such as a PNG, a PDF stream or a zip inside a tar, is read as raw bytes. So is a format with no magic, such as raw DEFLATE or brotli, and so is an encoding such as base64.

### (3) The knobs and the template {mechanical} {user-facing: the queue entry's deliverable — three indexed per-adapter knobs, default empty}

`delegation-kit/SPEC.md` §Layout and configuration gains, after `DELEGATION_KIT_FOREIGN_OUTBOUND_CMD`, the rows below; the first two are **Applied**, with their template lines, rows and validation, and the refs row is **Not yet applied**:

> - `DELEGATION_KIT_FOREIGN_OUTBOUND_TERMS` — each adapter's deny-term lists for the outbound scan (§A caller-given workspace): indexed `<adapter>=<path>` elements, any number per adapter. Each path is resolved from the toplevel and names a list in gate-sdk/SPEC.md §The deny-term list's term grammar. Default empty, which scans nothing. A malformed element is refused at validation, and so is an adapter `DELEGATION_KIT_FOREIGN_ADAPTERS` does not configure. A clone run reads no list.
> - `DELEGATION_KIT_FOREIGN_OUTBOUND_PATTERNS` — the same table for ERE pattern files, which take the `except` and `scope` attributes.
> - `DELEGATION_KIT_FOREIGN_OUTBOUND_REFS` — the scan's public refs: indexed `<adapter>=<repository>:<ref>` elements, split at the last `:`, since a ref name holds none. The repository is resolved from the toplevel, and the ref is a full name under `refs/remotes/`. A ref outside `refs/remotes/` is refused at validation, and so is an adapter `DELEGATION_KIT_FOREIGN_ADAPTERS` does not configure. Default empty, which exempts nothing.

§The foreign-vendor run's declared-knob sentence names the three. `delegation-kit/templates/delegation-config.knobs` gains a commented line for each knob. The pattern line's comment spells a word boundary in POSIX, `(^|[^[:alnum:]])word([^[:alnum:]]|$)`, and says the engine refuses `\b` and `\y` by name. `native/src/knobs/delegation_kit.rs` gains the three rows and their table validation.

### (4) The ERE subject is bytes {mechanical}

`gate-sdk/SPEC.md` §The POSIX ERE matcher, the contract list: `is_match`, `find`, `find_from` and `find_all` take their subject as a byte slice, and a `&str` subject passes through unchanged. The section's "**The engine is byte-wise and bounded.**" paragraph gains (**Applied**):

> The subject is bytes at the surface as well as inside, so a caller judging a file that is not UTF-8 never converts it lossily.

`native/src/deny_terms.rs`'s `Rule::hits` takes the same subject. `EreCapture` is unchanged, since its one reader judges text.

### (5) The deny-term list names the scan as a reader {mechanical}

`gate-sdk/SPEC.md` §The deny-term list, the first paragraph's reader sentence gains (**Applied**):

> delegation-kit's outbound scan reads lists in the same grammars, but only the lists its own knobs name, never these, and it requires each one it names (delegation-kit/SPEC.md §A caller-given workspace).

### (6) The third dependency {mechanical}

`gate-sdk/SPEC.md` §The settings cohort, and the crate's first dependency, gains after the `libc` paragraph and its list (**Not yet applied**):

> **The third dependency is `miniz_oxide`, with `adler2`.** It inflates the gzip streams the outbound scan reads (delegation-kit/SPEC.md §A caller-given workspace). It inflates from a byte slice, and neither crate's source walks a filesystem, spawns or opens a socket. Both forbid `unsafe` code. Both build at the floor with no move, and the lock gains these two packages and no optional one. The gzip header, the trailer and its CRC-32 are hand-written, since the crate exposes neither. Its stripped size is about 20 KB. Unlike §The POSIX ERE matcher, an inflate decoder carries no semantics a dependency could get subtly wrong: a stream has exactly one decoding, and the trailer's CRC verifies it.

`native/Cargo.toml` takes `miniz_oxide` with its default features. `native/src/walk.rs`'s `ADMITTED_CRATES` gains `adler2` and `miniz_oxide`, each with its clause.

§The non-gate arm, the spawn record's "**Changeable by a consumer's delegation knob or a gate's command knob.**" bullet, gains in its `--foreign-run` sentence: before a workspace run's outbound check, `git` against the repository each `DELEGATION_KIT_FOREIGN_OUTBOUND_REFS` element names (**Not yet applied**).

### (7) Tests {mechanical}

`delegation-kit/SPEC.md` §Testing, the foreign-vendor run's list, gains after the outbound check's row the text below. **Applied** for the scan's own cases, with the rerun clearing `outbound.txt` and a list another adapter names; the ref, reachability and gzip cases are **Not yet applied**:

> - the outbound scan, on stub lists: a term in the prompt, in a file, in a file that is not UTF-8 and in a directory name each refuse at exit 2. Each writes the record its form takes, never the term, with `sent=none` and no adapter spawned. A pattern under a scoped id hits only inside its glob, and an excused span passes. A missing list, an empty one, a `\b` pattern, a file changed after the record and an unresolvable ref each fail unsent. A file whose blob is reachable from a declared ref passes, a path and the prompt holding the same term still hit, and a blob that is present but unreachable still hits. A gzip file holding a term hits as `gzip:`, and corrupt, truncated, CRC-mismatched and over-cap streams each hit. A zip and a gzip stream that opens with a zip each hit as `compressed`. A run with no list behaves as it did before, and a hit runs no outbound command.

The same section's sentence on the outbound table's refusals (a malformed element, an unconfigured adapter) names the three new tables beside it, and a ref outside `refs/remotes/` is one of them; the terms and patterns tables are **Applied**.

The gzip reader's header, trailer and CRC-32 take unit tests beside it, against streams `gzip` wrote.

## Producers and consumers

- **Producers:** the scan (deltas 1 and 2) writes `outbound.txt` and the verdict's reason. The knob table (delta 3) produces the lists and refs the scan reads.
- **Consumers:** a caller reading the line's reason and `outbound.txt`. `clear_returns` clears the file with a key's returns. The outbound command runs only after a clean scan. Each existing reader of `Rule::hits` and the ERE subject keeps its verdict (delta 4), and the battery holds every one of them. The `ADMITTED_CRATES` test reads the lock (delta 6).
- **Red on narrowing:** none for a consumer who sets no new knob. A run with no list is unchanged, so no existing verdict moves.
- **Release surface:** `.workflow/release-declarations.md` gains one bullet: the three knobs and the scan, with a probe that sets a terms list for an adapter and sends a workspace holding a term.

## Existing sections updated

The roster comes from `git grep -n -E "OUTBOUND_CMD|sent\.txt|clear_returns|fn hits|is_match\(&self|ADMITTED_CRATES|second dependency"` over the tracked tree outside `docs/posts`. Each hit was read for a statement of what a workspace run checks, what the ERE subject is, or which crates the build takes.

- `delegation-kit/SPEC.md` §A caller-given workspace — deltas 1 and 2, delta 1 re-phrasing **The spawn** paragraph's object-store sentence. §Layout and configuration and the declared-knob sentence in §The foreign-vendor run — delta 3. §Testing — delta 7.
- `delegation-kit/templates/delegation-config.knobs` — delta 3.
- `native/src/emit/foreign_run.rs` (`in_workspace`, `clear_returns`, `config`) — deltas 1 to 3. The scan and the gzip reader take modules of their own.
- `native/src/knobs/delegation_kit.rs` — delta 3.
- `native/src/runner.rs` — the `--foreign-run` usage names the scan beside the outbound command, delta 1.
- `gate-sdk/SPEC.md` §The POSIX ERE matcher — delta 4. §The deny-term list — delta 5. §The settings cohort and §The non-gate arm's spawn record — delta 6.
- `native/src/ere.rs` and `native/src/deny_terms.rs` — delta 4. `native/src/gates/tree_terms.rs` — delta 1 reads its `word_hit` and changes nothing.
- `native/Cargo.toml`, `native/Cargo.lock` and `native/src/walk.rs` — delta 6.
- `.workflow/release-declarations.md` — deltas 1 to 3.
- `docs/delegation-kit/SPEC.md` and `docs/gate-sdk/SPEC.md` — regenerated from deltas 1 to 7.

## Retired spellings

- None — every name is new, and the outbound command keeps its spelling and contract.

## Definition of Done

- [ ] **Causal completeness** — every point of SPEC §The causal-completeness check holds for each new state, event, interface and obligation.
- [ ] **Instruction surfaces: instruction only** — replacement text for a template, agent definition or shim carries no grounds; a delta places them (the Content-tiering / SSOT rule).
- [ ] **Merged with no information lost** — each addition re-phrases the canonical-spec text it refines rather than appending to it; the merged spec reads as one document a reader who never saw the amendment can use alone.
- [ ] **Amendment deleted** — this file removed on merge; none remain for the component (`ls <component>/SPEC-*.md`).
- [ ] **Removals propagated** — every name this change retired is declared in `## Retired spellings` above, and `check-amendment-retired-spelling` runs each declaration against the whole tracked tree, not against the specs alone.
- [ ] **Gaps filed** — cross-component gaps discovered during the work filed as debt tasks (a build-time causal gap is resolved that session, not deferred).
