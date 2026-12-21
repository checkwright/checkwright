## Committing

The git index is shared with concurrent sessions: `git add` a new file first, then commit with `git commit -o <paths>`, which takes only those paths.

Before committing, run the full battery (`bash gate-sdk/bin/run-gates.sh --run`) and the fixture suite of every kit the edit reaches, never just the kit you edited: for a shared `native/src` module, every kit whose gates it implements. Runner per kit: README.md §This repo, governed.

A `native/` edit also owes `bash gate-sdk/bin/build-native.sh`. Neither it nor the battery discharges the other, and an editor diagnostic discharges neither.
