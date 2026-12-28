#!/usr/bin/env bash
# spec: gate-sdk/SPEC.md §The shipped roster — the publish run's jobs and the published Releases, fetched for the arm that says which targets the release ships and which a later try builds; the publish run's later tries and its pack job call it
# usage: ci-shipped-roster.sh <run-id> <attempt> <tag> <out>
set -euo pipefail

usage() {
    printf 'usage: %s <run-id> <attempt> <tag> <out>\n' "${0##*/}"
    printf '  <run-id>   the publish run\n'
    printf '  <attempt>  the run attempt whose build tries decide\n'
    printf '  <tag>      the release tag, as vX.Y.Z\n'
    printf '  <out>      receives the shipped roster\n'
}

case "${1:-}" in
    -h|--help) usage; exit 0 ;;
esac
if [ "$#" -ne 4 ]; then
    usage >&2
    exit 2
fi
for number in "$1" "$2"; do
    case "$number" in
        ''|*[!0-9]*) usage >&2; exit 2 ;;
    esac
done
run="$1"
attempt="$2"
version="${3#v}"
out="$4"

# spec: gate-sdk/SPEC.md §The shipped roster — the stall bound, a minute under the host's own wait for a runner
stalled_after=840

# shellcheck source=../gate-sdk/lib/gate.sh
source gate-sdk/lib/gate.sh

dir="$(mktemp -d)"
trap 'rm -rf "$dir"' EXIT

gate_native_targets > "$dir/targets" || {
    echo "ci-shipped-roster.sh: no target roster at $(gate_native_targets_file)" >&2
    exit 2
}

# spec: gate-sdk/SPEC.md §The shipped roster — a build job still open, or a listing short of its own count, is read again for up to a minute, since the listing can trail the run
for try in 1 2 3 4 5 6 7; do
    gh api --paginate "repos/{owner}/{repo}/actions/runs/$run/jobs?filter=all&per_page=100" > "$dir/pages.json"
    jq -s --argjson attempt "$attempt" '{jobs: [.[].jobs[] | select(.run_attempt <= $attempt)]}' "$dir/pages.json" > "$dir/jobs.json"
    # spec: gate-sdk/SPEC.md §The shipped roster — a listing short of a job could hide a later try, and a target ship absent for it
    short="$(jq -rs '(map(.jobs | length) | add) as $held | .[0].total_count as $count | if $held == $count then "" else "\($held) of \($count)" end' "$dir/pages.json")"
    # spec: gate-sdk/SPEC.md §The shipped roster — an attempt the listing does not hold yet never reads as the one before it
    listed="$(jq --argjson attempt "$attempt" 'any(.jobs[]; .run_attempt == $attempt)' "$dir/jobs.json")"
    open="$(jq -r --argjson attempt "$attempt" --rawfile targets "$dir/targets" '
        ($targets | split("\n") | map(select(. != ""))) as $t
        | .jobs[]
        | select(.run_attempt == $attempt and .status != "completed")
        | select(.name as $n | any($t[]; . as $one | $n | contains($one)))
        | .name' "$dir/jobs.json")"
    if [ "$listed" = true ] && [ -z "$short" ] && [ -z "$open" ]; then break; fi
    if [ "$try" -eq 7 ]; then break; fi
    printf 'attempt %s listed: %s; jobs missing from the listing: %s; read again in 10 s, still open:\n%s\n' "$attempt" "$listed" "${short:-none}" "$open" >&2
    sleep 10
done
if [ "$listed" != true ]; then
    echo "ci-shipped-roster.sh: run $run lists no job of attempt $attempt" >&2
    exit 2
fi
if [ -n "$short" ]; then
    echo "ci-shipped-roster.sh: the listing of run $run holds $short jobs, so a build job may be missing from it" >&2
    exit 2
fi
gh api --paginate 'repos/{owner}/{repo}/releases?per_page=100' | jq -s 'add' > "$dir/releases.json"

bash gate-sdk/bin/run-gates.sh --emit shipped-roster \
    --jobs "$dir/jobs.json" --releases "$dir/releases.json" \
    --version "$version" --stalled-after "$stalled_after" --out "$out"
