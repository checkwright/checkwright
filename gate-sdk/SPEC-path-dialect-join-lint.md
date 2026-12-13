# SPEC amendment — a literal-child `Path::join` is the join primitive wherever it sits in shipped code

`check-path-dialect`'s join arm reads a `Path::join` only where its own value escapes into a string on the same line. The defect it missed was a join that never escaped there. A kit root joined onto a literal `templates` by `Path::join` became the root of a walk whose entries `walk::child` spells. On Windows each entry's path then mixed `\` and `/` and never equalled the spelling a shim held, which left a shimmed skill unarmed on both Windows crate-test legs. The escape came statements later, which is the arm's stated honest limit. This amendment widens the arm to every literal-child join in shipped code, migrates the sites in the same commit, and keeps the same-line form for test code. Only the Windows crate-test legs judge the migration, so build pushes once after it lands.

## What changes

### (1) A `Path::join` handed one literal relative path is the primitive in shipped code, escape or none {design-bearing}

The locality arm's join form gains a second reading, applied to every line outside test code. A call `.join("<literal>")` whose argument is a single string literal naming a relative path is a finding, whether its value escapes or stays a `Path`. The literal names a relative path when it is one or more `/`-separated segments, each made of ASCII letters, digits, `.`, `_` and `-`, and holding at least one letter or digit. The remedy named is `walk::child`.

- **Why the whole call, not its escape.** A literal child is the root a later walk, prefix test or comparison starts from, and that reader is a statement or a module away. Only dataflow reaches it, and this one-line gate gives dataflow up. The remedy costs one call and is right for every literal child, because a literal is never rooted, so a rule that steers them all trades no false clearance for no lost case.
- **Why the literal tells a path join from a slice join.** `[_]::join` and `Path::join` share the spelling, and nothing on the line tells which a receiver is. The separator a slice join takes holds no letter or digit, or holds whitespace. At this rev, outside test code, the crate's 571 literal `.join(` arguments that are not relative paths are all of that shape: `" "`, `", "`, `"\n"`, `"/"`, `" and "` and their kind. None reads as a relative path. A crate unit test keeps that sample as its negative cases.
- **Why shipped code only.** The whole crate holds about 1220 literal-child joins, and most of the rest build a sandbox a test then operates on. Steering those would buy no reader. Shipped code is what §The test-code classifier answers as not test code, the reading every content gate shares. Test code keeps the same-line escape form, under the rule a test is a reader too (§Porting to Rust does not retire dialect exposure).
- **One finding per line per primitive, unchanged.** A literal-child join that also escapes is reported once, under the escape form's message, which already names `walk::child`.
- **Honest limits.** A computed child is not read: a `format!`, a constant or a variable argument. Neither is a join in a module the classifier names test code by its file name, such as an `--emit` arm's `*_tests.rs` module. The migration in delta 3 still moves those modules' literal sites, but no gate holds them afterwards.
- **It tightens an upgrading consumer whose crate the gate reads.** The new red is declared on the release declaration surface under §upgrade-smoke's grammar.

### (2) The clearances stay the locality arm's, and the namespace token covers a host-native reader {design-bearing}

The site is `walk.rs`, or it carries `// path-dialect-exempt: <reason>` with a non-empty reason, the window the arm already reads. No `spec:` verdict clears the form, on the arm's existing ground. §Porting to Rust does not retire dialect exposure's namespace paragraph replaces its bold lead and the sentence after it, which end at "is outside it.", with this text (**Not yet applied**):

> **The contract binds a value naming a filesystem location in the declared dialect.** A `/`-separated string in another namespace, such as a queue tag's `horizon/track` field or a markdown link target, is outside it. So is a location a host-native reader takes in the host's own spelling, where that reader refuses `/`.

The rest of that paragraph stands. The second case is expected to be empty, but that is inferred: the sites in delta 3 were counted, not each traced to its reader. `std::fs`, a spawn and the crate's own walks and comparisons all take `/` on Windows. A build that finds a reader which refuses `/` records the reason at the site and journals it.

### (3) Every shipped literal-child join moves to `walk::child` {mechanical}

Each site becomes `crate::walk::child(<receiver as &Path>, "<literal>")`, borrowing a `PathBuf` receiver. A multi-segment literal stays whole as `child`'s `name`, since `child` joins with `/` and the literal is already in the declared dialect. The sites, measured at this rev with the classifier's file and `#[cfg(test)]` cut and `walk.rs` excluded, number 100 in 25 files. Four are multi-segment. The three `--emit` arm modules named `run_gate_tests.rs`, `run_guard_tests.rs` and `run_index_tests.rs` hold 8 more, which the classifier names test code (delta 1's honest limit). They move too, for 108. The lint, its fixture cases and this migration land in one commit, since the battery reds on the lint alone.

### (4) Fixture and unit coverage {mechanical}

`bad/native/src/primitive.rs` gains a bare literal-child join bound to a `Path` and a multi-segment one, and the case's asserted count rises by two. `good/native/src/` gains a site spelling the child through `walk::child`, a slice join over each sampled separator, a computed-child join, and a literal-child join inside a `#[cfg(test)]` module, each of which must stay green. A crate unit test beside the predicate holds the literal reading: a relative path is read with one segment and with several, and `""`, `"."`, `".."`, whitespace-bearing and alphanumeric-free literals are not.

## Producers and consumers

- **The widened form.** Producer: `scan_locality` in `native/src/gates/path_dialect.rs`, a literal-child predicate beside `join_escape`, cut by `walk::test_code` over `GATE_SDK_TEST_GLOBS`. Consumer: the exit contract, read by the pre-commit hook, `run-gates` and CI. The finding's reader is the session that wrote the join.
- **The site verdict.** Producer: a build session that finds a site needing the host spelling. Consumer: the arm's existing window read.
- **The migrated sites.** Producer: the build session. Consumers: every reader of those paths, and the Windows crate-test legs that judge them on the push.
- **The release declaration.** Producer: the build session landing delta 1. Consumer: the close composing the release note.

## Existing sections updated

- `gate-sdk/SPEC.md` — §check-path-dialect: the third locality bullet, the paragraph *The join arm reads the occurrence, never the dataflow* and its honest limit, the corpus sentence naming the test-code cut, and the fixture bullets (deltas 1 and 4). §Porting to Rust does not retire dialect exposure: the namespace paragraph's bold lead and the sentence after it (delta 2).
- `docs/gate-sdk/SPEC.md` — the mirror, regenerated (deltas 1, 2 and 4).
- `native/src/gates/path_dialect.rs` — the predicate, the test-code cut and the unit test (deltas 1 and 4).
- `gate-sdk/gate-tests/check-path-dialect/good/`, `gate-sdk/gate-tests/check-path-dialect/bad/` — the cases and `bad/expect.txt` (delta 4).
- The migrated modules (delta 3). Roster probe: `find native/src -name '*.rs' -not -path native/src/walk.rs | sort | xargs awk -f <script>`. The script reads each `.join("<literal>")` whose literal matches delta 1's grammar, skipping files the classifier's default globs name and lines from a file's first trimmed `#[cfg(test)]` on. Re-run it with the file-name cut dropped for the 8 arm-module sites.
- `.workflow/release-declarations.md` — the tightening (delta 1).

## Retired spellings

- None — the amendment widens a form and renames nothing.

## Definition of Done

- `check-path-dialect` reds a literal-child `Path::join` in shipped code with or without an escape, names `walk::child`, and leaves slice joins, computed children and test code to the forms that already read them.
- The roster probe returns no site outside `walk.rs` and the cleared ones, and the battery is green.
- gate-sdk's fixture suite and the crate's unit tests are green, and the Windows crate-test legs are green on the one push after the commit.
- The release declaration surface names the tightening.
