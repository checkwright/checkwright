The `feature-adoption` audit class's prompt (lifecycle-kit/SPEC.md §The shipped classes). A sweep runs from it at the cadence its roster block names. It reads, and edits nothing.

In the commands below, `<gates>` is the path of the gate binary `GATE_SDK_NATIVE_BIN` names. `init` places it beside your gate registry. `<log>` is a file and `<dir>` a directory of yours, both in a place git ignores.

## The sweep

1. **Run the battery once, with a log.** Start with nothing uncommitted, since the record names one commit. Set `GATE_SDK_SARIF_FILE=<log>` and `GATE_SDK_SARIF_RESULTS=all` in the environment, then run `<gates> --run`. A red gate does not stop the sweep.
2. **List the features.** Run `<gates> --emit feature-roster --json --sarif <log>`. Then run `<gates> --emit kit-roots`, which prints one path for each kit this tree vendors, the kit's name last. First drop each `gate` row whose `kit` is `-`: it is the tree's own, not a row of an unvendored kit. Then sort the rows left into two lists:
   - **The main list**: each `gate`, `hook` and `skill` row whose `kit` is a vendored one. Steps 4 to 6 read it.
   - **The duplicate list**: each `arm` row, and each `gate` and `hook` row of a kit this tree does not vendor. Only the **duplicated** test reads it.
3. **List what is narrowed.** A setting narrows where it skips, exempts or turns off what the default does not. A `gate` row's `settings` lists its moved knobs; a hook's or a skill's sit in the `*-config.knobs` files, `<gates> --emit knob-roster` the defaults. Add each exemption tag `git grep -I -n -e '-exempt:' -- ':!<kit>'` prints, with one `':!<kit>'` for each path step 2 printed, so the kits' own files stay out.
4. **Find the stated reason** for each narrowing, and for each row of the main list whose state is not `armed` or `failed`. Run `git grep -I -n -F -e '<name>' -- ':!checkwright.lock' ':!<kit>'`, again with one `':!<kit>'` for each kit. Read the registry's `# omitted:` lines and comments, the comment beside the setting, and your agents' instruction files for a reason that covers a whole kit. A mention that does not say why is not a reason.
5. **Test each reason.** Put it as a claim a command can settle, and run that command. A reason that still holds ends its row with no finding. So does one that nothing settles, such as a preference. For "it was red here", run `<gates> <name>` and read the exit code with the output:
   - exit 0: the reason lapsed. If the output says `not applicable`, the gate judged nothing, and that settles nothing.
   - exit 1: the reason holds.
   - exit 2 or 3: the gate could not judge, for example on `no governed file`. That settles nothing.
6. **Sort each row left.** Find its line below and take the first sort on it whose test passes. So `refused` wins over `duplicated`, and `duplicated` wins over `unused`, `inert` and `weakened`. A row that passes none is no finding.
   - A row of the duplicate list, whatever its state: duplicated.
   - `unarmed` or `omitted`: refused, duplicated, unused.
   - `not-configured`, `asserted-nothing` or `could-not-run`: duplicated, inert.
   - `armed` or `failed`: duplicated, weakened.
   - `unresolved`: skip it. It names nothing that ships, and the battery is already red on it.
7. **Write a findings record** (lifecycle-kit/SPEC.md §The findings record), one `finding:` line per feature, its subject `feature:<class>/<name>` with each blank in the name written `%20`. Open the note with the sort. Then give the command that shows it, what the command printed, and the local file the feature replaces where there is one. `<gates> --emit knob-values LIFECYCLE_KIT_AUDIT_SEVERITIES` always prints one line, with the set in its third column. Where that column is not empty, put one of its words and a space before the sort.

The record is filed by `--audit-file` (lifecycle-kit/SPEC.md §The filing arm).

## The test for each sort

Some tests ask whether the feature **has work here**:

- A gate has work here where `git ls-files` prints a file outside the kits that the gate reads, or would read once the setting its output names is filled. Run `<gates> <name>` to see what it read. With no such file there is nothing to do: a registered gate starts by itself when one arrives, and the next sweep finds an unregistered one.
- A hook, a skill or an arm never starts that way. It has work here where this tree's agents or people do by hand what its `purpose` names. Show it with a line of an instruction file, a guide or a checklist that tells them to, or with a commit that did it.

The tests:

- **refused** — step 5 ran a command, and what it printed contradicts the reason.
- **duplicated** — a script, git hook, CI job or agent hook of the tree's own does the feature's job. List those files with `git ls-files`, leave out the kits, and read what each one checks or prints against the rows' `purpose`.
  - It passes where you can name one input that both would refuse, or one question that both answer. A tool that only runs the feature is no duplicate.
  - An arm also passes where it has work here: the written step is the tree's own tool.
  - A gate of a kit this tree does not vendor has an empty `purpose`. Go by its name, then read the section of that name in that kit's published SPEC. `<gates> --emit knob-values GATE_SDK_SPEC_BASE_URL` always prints one line, with the address in its third column. Put the kit's name in place of `{dir}`, or add `/<kit>/SPEC` where there is no `{dir}`. Where the address holds `{version}`, put the version `checkwright.lock` records in its place. Where the third column is empty, or no version is recorded, go by the name alone.
  - Where the feature needs a setting to reach that input, the note names the setting. Where its kit is not vendored, the note names the kit.
  - Before you file a row of the duplicate list, look for the reason the tree keeps its own tool, and test it as in steps 4 and 5. A reason that holds ends the row.
- **unused** — step 4 found no reason, and the feature has work here.
- **inert** — both must hold: the gate judged nothing, and it has work here. A gate judged nothing where its state is `not-configured`, where it could not run, and where it ran and asserted nothing. A gate that asks for a message file judges in the `commit-msg` hook, so it is inert only where that hook is not installed.
- **weakened** — take the narrowing out and see what appears.
  - For a gate's setting, copy its knob file into `<dir>`, take the setting out of the copy, and run `<gates> --run-config-variant <dir>`. It passes where the gate's row reads `red`, or `moved` with more judged than before.
  - For an exemption tag, it passes where step 5 showed that the tag's reason lapsed.
  - For a hook or a skill, it passes where you can name a command, a file or a step in this tree that the setting lets through.

## The seed block

Copy this block into your audit roster to adopt the class, then edit `scope:` for your tree. The last step of the upgrade walk (lifecycle-kit/templates/upgrade.md) passes the event. If you upgrade without that walk, run `<gates> --emit audit-due --now <the current UTC time, as YYYY-MM-DDTHH:MM:SSZ> --event kit-upgrade` yourself, which prints the class when it is due.

```
class: feature-adoption
scope: one finding per shipped gate, hook or skill that needs an act, or arm the tree duplicates; name here any kit you leave out
due: event:kit-upgrade
prompt: lifecycle-kit/templates/audit/feature-adoption.md
last: never
```
