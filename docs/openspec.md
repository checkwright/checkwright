---
title: OpenSpec
nav_parent: toolkits
nav_child_order: 2
---
<!-- subject: openspec -->

# Checkwright for OpenSpec

Install from your repository's root, in a clean worktree, with your system's line on the [install page](install.md#install) and these arguments. Run the commands `init` prints.

<!-- companion-install:begin -->

```text
checkwright init --profile prose --recipe openspec
```

<!-- companion-install:end -->

The recipe governs the markdown under `openspec/`, exempts `openspec/changes/` from the rule against history words once you register it, since a change's delta records what a requirement said before, and points `check-task-path-claim` at each in-flight change's `tasks.md`. The install records it, so an upgrade re-applies it with the release it was tested against.

It also points `check-delta-agreement` at each in-flight change's deltas, for the one disagreement no OpenSpec check catches: a change removing a requirement the capability's spec does not carry, which `openspec archive` takes as already removed.

**Delta checks at commit, beside OpenSpec's own.** `openspec archive` refuses a delta that disagrees with its spec, such as one modifying a requirement the spec lacks or adding one it already carries. It runs only once the change is committed, and one of its flags skips the refusal. The overlap re-checks those deltas at commit. Add it beside the recipe:

<!-- companion-overlap:begin -->

```text
checkwright init --profile prose --recipe openspec --recipe openspec-overlap
```

<!-- companion-overlap:end -->

OpenSpec's own checks stay on, and the overlap adds only the families `check-delta-agreement` reads.

**Keep each title unique within a spec.** OpenSpec specs often repeat a scenario title under two requirements. A citation of the second title would reach the first, so set `CANON_KIT_SPEC_POINTER_TITLE_ONCE = on` in `canon-config.knobs` to have `check-spec-pointer` red the repeat. Rename one apart, for instance *Idle timeout, web* and *Idle timeout, API*.

**Every kit OpenSpec does not replace.** This line installs `complement`:

<!-- companion-complement:begin -->

```text
checkwright init --profile full --without-kit lifecycle-kit --without-kit queue-kit --without-kit doctrine-kit --recipe openspec
```

<!-- companion-complement:end -->

`complement` leaves out each kit whose job OpenSpec already does. [`companion/exclusions.list`](https://github.com/checkwright/checkwright/blob/master/companion/exclusions.list) records the OpenSpec surface each one defers to, and the line carries one `--without-kit` per kit. It seeds evidence files under `.workflow/`, beside OpenSpec's own. To adopt a left-out kit later, run the `complement` line again without that kit's `--without-kit` and with `--replace-selection`, which replaces the recorded selection. It applies no lifecycle layer, since it leaves the stage machine to OpenSpec.

**Every kit.** This line installs `full`:

<!-- companion-full:begin -->

```text
checkwright init --profile full --recipe openspec --recipe openspec-lifecycle
```

<!-- companion-full:end -->

It costs what the [Spec Kit](speckit.md) `full` line costs: Checkwright's own workflow files beside OpenSpec's. The line also applies the lifecycle layer, which lets lifecycle-kit's stage machine read OpenSpec's in-flight changes: once you run the stage machine, a change touching two capabilities owes the align stage before build.

What the gates catch, what is tested and the limits: [Spec toolkits](spec-toolkits.md).
