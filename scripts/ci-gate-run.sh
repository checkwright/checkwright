#!/usr/bin/env bash
# spec: evidence-kit/SPEC.md §import-gate-run — this repo's fetch of the Statements its push's gates run uploaded, for validate to import
# usage: ci-gate-run.sh <commit>
#   Prints each gate-run-* artifact of the gates workflow's last completed push
#   run on <commit>, one Statement per line, each line an --import-gate-run input.
set -euo pipefail

if [ "$#" -ne 1 ]; then
    echo "usage: ci-gate-run.sh <commit>" >&2
    exit 2
fi
sha="$(git rev-parse --verify --quiet "$1^{commit}")" || {
    echo "ci-gate-run.sh: '$1' names no commit" >&2
    exit 2
}

run="$(gh run list --workflow gates.yml --commit "$sha" --event push --json databaseId,status \
    --jq 'map(select(.status == "completed"))[0].databaseId // empty')"
if [ -z "$run" ]; then
    echo "ci-gate-run.sh: no completed push run of gates.yml on $sha" >&2
    exit 1
fi

dir="$(mktemp -d)"
trap 'rm -rf "$dir"' EXIT
gh run download "$run" --pattern 'gate-run-*' --dir "$dir"

found=0
for f in "$dir"/gate-run-*/*; do
    [ -f "$f" ] || continue
    tr -d '\n' < "$f"
    printf '\n'
    found=1
done
if [ "$found" -eq 0 ]; then
    echo "ci-gate-run.sh: run $run uploaded no gate-run-* Statement" >&2
    exit 1
fi
