---
title: Spec Kit
nav_parent: toolkits
nav_child_order: 1
---
<!-- subject: spec-kit -->

# Checkwright for Spec Kit

The extension is listed in Spec Kit's community catalog, which is discovery-only. `specify extension search checkwright` finds it. `specify extension info checkwright` prints the listed release's archive URL. Add the extension from that URL or from any Checkwright release, with `X.Y.Z` the release's version:

```sh
specify extension add checkwright --from https://github.com/checkwright/checkwright/releases/download/vX.Y.Z/checkwright-companion-X.Y.Z.zip
```

The project must be a git repository: `specify init` makes one only when asked to. `extension add` writes files under `.specify/` and your agent's command directory, so commit them, since the install refuses a worktree with uncommitted changes. Then ask your agent to run the extension's install command, `speckit.checkwright.install`. An integration that renders commands as skills names it `speckit-checkwright-install`, the form Spec Kit's own command list shows. The extension needs no configuration, whatever `extension add` prints. It installs `prose`, or `complement` or `full` when you ask for one, at the release the extension was tested with, with the Spec Kit recipe applied, and commits. The extension's `speckit.checkwright.check` command runs the battery, and an optional hook offers it after `implement`. The [extension's README](https://github.com/checkwright/checkwright/blob/master/companion/speckit/README.md) lists what it adds.

The Spec Kit recipe prunes `.specify/`, whose scripts are Spec Kit's own, governs the markdown under `specs/`, admits `Task:` as a command, the first word of each line in the task list's example block, and points the task gates at each feature's `tasks.md`, a `[USn]` label resolving to the `### User Story n` heading in the `spec.md` beside it.

The install command runs your system's line from the [install page](install.md#install), and the install's [Requirements](requirements.md) apply.

**Every kit Spec Kit does not replace.** Ask the install command for `complement`, or run your system's line from the install page with:

<!-- companion-complement:begin -->

```text
checkwright init --profile full --without-kit lifecycle-kit --without-kit queue-kit --without-kit doctrine-kit --recipe speckit
```

<!-- companion-complement:end -->

`complement` leaves out each kit whose job Spec Kit already does. [`companion/exclusions.list`](https://github.com/checkwright/checkwright/blob/master/companion/exclusions.list) records the Spec Kit surface each one defers to, and the line carries one `--without-kit` per kit. It seeds evidence files under `.workflow/`, beside Spec Kit's own. To adopt a left-out kit later, run the `complement` line again without that kit's `--without-kit` and with `--replace-selection`, which replaces the recorded selection.

**Every kit.** Ask the install command for `full`, or run your system's line from the install page with:

<!-- companion-full:begin -->

```text
checkwright init --profile full --recipe speckit
```

<!-- companion-full:end -->

`full` adds every kit's gates to the gates [the overview](spec-toolkits.md#what-the-gates-catch) names. It seeds Checkwright's own task queue and evidence files under `.workflow/` beside Spec Kit's own, and writes a doctrine block into your agent file.

Spec Kit has no lifecycle layer ([companion/SPEC.md §The lifecycle layer](https://github.com/checkwright/checkwright/blob/master/companion/SPEC.md#the-lifecycle-layer)).

What the gates catch, what is tested and the limits: [Spec toolkits](spec-toolkits.md).
