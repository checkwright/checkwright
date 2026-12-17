The `feature-adoption` audit class's prompt (lifecycle-kit/SPEC.md §The shipped classes). A sweep runs from it at the cadence its roster block names. It reads, and edits nothing.

In the commands below, `<gates>` is the path of the gate binary `GATE_SDK_NATIVE_BIN` names. `init` places it beside your gate registry. `<log>` is a file and `<dir>` a directory of yours, both in a place git ignores.

## The sweep

1. **Run the battery once, with a log.** Start with nothing uncommitted, since the record names one commit. Set `GATE_SDK_SARIF_FILE=<log>` and `GATE_SDK_SARIF_RESULTS=all` in the environment, then run `<gates> --run`. A red gate does not stop the sweep.
2. **List the features.** Run `<gates> --emit feature-roster --json --sarif <log>`. Keep each `gate`, `hook` and `skill` row whose `kit` is the last part of a path `<gates> --emit kit-roots` prints. The others belong to a kit this tree does not vendor, or are the tree's own. Keep the `arm` rows for the duplicated test alone.
3. **List what is narrowed.** Read each `*-config.knobs` file beside the gate registry. A setting narrows a feature where it skips, exempts or turns off what the default does not; `<gates> --emit knob-roster` prints each default. Add each exemption tag outside the kits, which `git grep -I -n -e '-exempt:'` prints.
4. **Find the stated reason** for each narrowing, and for each row whose state is not `armed` or `failed`. Run `git grep -I -n -F -e '<name>'` and skip the hits inside a kit and in `checkwright.lock`. Read the registry's `# omitted:` lines and comments, the comment beside the setting, and your agents' instruction files for a reason that covers a whole kit. A mention that does not say why is not a reason.
5. **Test each reason.** Put it as a claim a command can settle, and run that command. For "it was red here", run `<gates> <name>`: exit 0 says the reason lapsed, unless the output says `not applicable`, which settles nothing. A reason that still holds ends its row with no finding. So does one no command can settle, such as a preference.
6. **Sort each row left** by its state. Take the first sort whose test below passes. A row that passes none is no finding.
   - `unarmed` or `omitted`: refused, duplicated, unused.
   - `not-configured`, `asserted-nothing` or `could-not-run`: duplicated, inert.
   - `armed` or `failed`: duplicated, weakened.
   - `unresolved`: skip it. It names nothing that ships, and the battery is already red on it.
7. **Write a findings record** (lifecycle-kit/SPEC.md §The findings record), one `finding:` line per feature, its subject `feature:<class>/<name>` with each blank in the name written `%20`. Open the note with the sort. Then give the command that shows it, what the command printed, and the local file the feature replaces where there is one. Where `<gates> --emit knob-values LIFECYCLE_KIT_AUDIT_SEVERITIES` prints a set, put one of its words and a space before the sort.

The record is filed by `--audit-file` (lifecycle-kit/SPEC.md §The filing arm).

## The test for each sort

- **refused** — step 5 ran a command, and what it printed contradicts the reason.
- **duplicated** — a script, git hook, CI job or agent hook of the tree's own does the feature's job. List those files with `git ls-files`, leave out the kits, and read what each one checks or prints against the rows' `purpose`. It passes where you can name one input that both would refuse, or one question that both answer. Where the feature needs a setting to reach that input, the note names the setting. A tool that only runs the feature is no duplicate.
- **unused** — step 4 found no reason, and the feature has work here. For a gate, run `<gates> <name>` and read what it judged. It passes where `git ls-files` prints a file outside the kits that the gate reads, or would read once the setting its output names is filled. A hook or a skill passes where the agents of this tree do what its `purpose` names.
- **inert** — run `<gates> <name>` and read why it judged nothing. It passes where the gate could not run, and where the tree holds a file the gate would read, as for unused. With no such file there is nothing to do, since the gate starts when one arrives. A gate that asks for a message file judges in the `commit-msg` hook, and is inert only where that hook is not installed.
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
