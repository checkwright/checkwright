# SPEC amendment — an empty upgrade view prints its absence

installer/SPEC.md §update says an upgrade whose new-and-unarmed set is empty prints nothing. That silence reads the same as a view that never ran, which is also how the earlier defect showed itself, when gates a release added were left out of the view. An adopter upgrading across a release that adds no gate or skill could not tell the two cases apart. This amendment makes the empty set print one token line. It follows doctrine-kit/DOCTRINE.md, *Absence statements*: here the reader has to know the view was considered, so the absence is stated as a token.

## What changes

### (1) An empty new-and-unarmed set prints `none` on the view's header line {mechanical} {user-facing: the queue entry's deliverable names the token line}

installer/SPEC.md §update, the paragraph after the view's two-line block, replaces its sentence "An empty set prints nothing." with (**Not yet applied**):

> An empty set prints the header alone, closed by the token: `new since v<old>, not armed: none`. So an upgrade that adds nothing unarmed reads differently from a view that never ran.

- **What prints it.** `upgrade_view` in `native/src/installer/init.rs` returns that one line, behind the same leading blank line the populated view takes, wherever the prior set parsed and the filtered rows are empty. It no longer returns an empty string. The `note:` line for a prior binary with no roster is unchanged. So is a non-upgrading run, which prints no view, and so is `--dry-run`, which skips it.
- **What it does not change.** The view still never sets the exit status. The populated block's header and row grammar are unchanged, so a reader that splits on `new since v<old>, not armed:` still finds the populated block.

### (2) The view's tests take the empty case end to end {mechanical}

- **The unit test.** `the_upgrade_view_names_what_is_new_and_unarmed` asserts an empty string for an upgrade whose new rows are all prior. It now asserts the `none` line.
- **The end-to-end test.** `native/tests/installer_upgrade.rs` gains a case that upgrades over the same stub prior binary to a release adding no gate. It asserts that stdout carries `new since v<old>, not armed: none` and no row line after it. The two-release fixture already there builds this case with one gate list in place of two.

## Producers and consumers

- **The token line.** Producer: `upgrade_view`, on an upgrading `init` or `update` whose prior roster parsed and whose filtered set is empty. Consumer: the adopter reading the upgrade's stdout. The SPEC sentence above is the line's grammar, and the two tests in delta 2 hold it.

## Existing sections updated

- `installer/SPEC.md` — §update, the upgrade-view paragraph's empty-set sentence (delta 1).
- `docs/installer/SPEC.md` — the mirror, regenerated (delta 1).
- `native/src/installer/init.rs` — `upgrade_view` and its unit test (deltas 1, 2).
- `native/tests/installer_upgrade.rs` — the end-to-end case (delta 2).

Probe for the roster: `git grep -n "not armed"` over the tracked tree, excluding the queue. It found the SPEC line and its mirror, the function, the unit test and the end-to-end split, along with two released notes. The notes are released history, which this amendment leaves as written.

## Retired spellings

- `An empty set prints nothing.` — the SPEC sentence delta 1 replaces (delta 1).

## Definition of Done

- installer/SPEC.md §update states the token line, and its mirror is regenerated.
- `upgrade_view` prints the token line on an empty set, and both the unit test and the end-to-end test assert it.
- The native crate builds, and the battery and the crate's tests are green.
