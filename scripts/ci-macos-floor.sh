#!/usr/bin/env bash
# spec: gate-sdk/SPEC.md §check-crate-arms — the macOS floor the crate-tests-unix legs owe, their tests spawning bash at the declared floor and a GNU userland; the build legs hold to a stock image (§Consumer payload) and call nothing here
# no-port: operator direction, 2026-09-08, lead-relayed. This body installs the interpreter and GNU userland the crate tests require, and it runs on a checkout-only runner where nothing has been compiled — so a ported arm would have to be executed by the artifact whose build precedes those tests. It is the runner-side face of the same irreducible the install bootstrap records (installer/SPEC.md §The install boundary). The cause is this file's and never a class: nothing else may cite it, and a second bootstrap is a new file with its own disposition.
# usage: ci-macos-floor.sh
#   A workflow step body its caller guards on a macOS runner. It writes
#   GITHUB_PATH, which reaches later steps only, so it stays its own step.
set -euo pipefail

if [ -z "${GITHUB_PATH:-}" ]; then
    echo "ci-macos-floor.sh: GITHUB_PATH is unset — this bootstraps a runner and" >&2
    echo "  has nowhere to publish the ordering it installs." >&2
    exit 2
fi

# spec: docs/requirements.md §Installing and running the shipped gates — the declared bash floor, installed rather than worked around; the stock interpreter is 3.2
brew install bash coreutils gawk

prefix="$(brew --prefix)"
# spec: gate-sdk/SPEC.md §Consumer payload — gnubin carries the members under their unprefixed names, ahead of /usr/bin, which is what ordering means for a path calling `sort` and `awk` rather than `gsort` and `gawk`
{
    echo "$prefix/opt/coreutils/libexec/gnubin"
    echo "$prefix/opt/gawk/libexec/gnubin"
    echo "$prefix/bin"
} >> "$GITHUB_PATH"
