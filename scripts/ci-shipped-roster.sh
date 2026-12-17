#!/usr/bin/env bash
# spec: gate-sdk/SPEC.md §The shipped roster — the publish run's jobs and the published Releases, fetched for the arm that decides which targets the release ships
# usage: ci-shipped-roster.sh <run-id> <attempt> <tag> <out>
set -euo pipefail

usage() {
    printf 'usage: %s <run-id> <attempt> <tag> <out>\n' "${0##*/}"
    printf '  <run-id>   the publish run\n'
    printf '  <attempt>  the run attempt whose build legs are read\n'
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

# spec: gate-sdk/SPEC.md §The shipped roster — a build leg still open is read again for up to a minute, since the listing can trail the job
for try in 1 2 3 4 5 6 7; do
    gh api "repos/{owner}/{repo}/actions/runs/$run/attempts/$attempt/jobs?per_page=100" > "$dir/jobs.json"
    open="$(jq -r --rawfile targets "$dir/targets" '
        ($targets | split("\n") | map(select(. != ""))) as $t
        | .jobs[]
        | select(.status != "completed")
        | select(.name as $n | any($t[]; . as $one | $n | contains($one)))
        | .name' "$dir/jobs.json")"
    if [ -z "$open" ] || [ "$try" -eq 7 ]; then break; fi
    printf 'still open in the listing, read again in 10 s:\n%s\n' "$open" >&2
    sleep 10
done
gh api 'repos/{owner}/{repo}/releases?per_page=100' > "$dir/releases.json"

bash gate-sdk/bin/run-gates.sh --emit shipped-roster \
    --jobs "$dir/jobs.json" --releases "$dir/releases.json" \
    --version "$version" --stalled-after "$stalled_after" --out "$out"

# spec: RELEASING.md §The front-door rehearsal — the seats: each distinct runner the shipped targets map to
seats='[]'
while IFS= read -r target; do
    host="$(gate_native_runner "$target")" || {
        echo "ci-shipped-roster.sh: target '$target' has no runner in $(gate_native_runners_file)" >&2
        exit 2
    }
    seats="$(jq -c --arg r "$host" '. + [$r] | unique' <<<"$seats")"
done < <(GATE_SDK_NATIVE_TARGETS_FILE="$out" gate_native_targets)
echo "front-door seats: $seats"
