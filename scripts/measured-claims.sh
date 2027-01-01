#!/usr/bin/env bash
# spec: canon-kit/SPEC.md §check-measured-claim — this repo's measured-claim oracle: one <key><TAB><value> line per fact a governed sentence is allowed to state, recomputed off the tree so the sentence that cites it cannot go stale silently. A value is a cardinal or an extent, since the sentences that most need an oracle carry no number. A key joins here before a marker names it; a marker naming a key absent from this roster fails the gate closed.
# no-port: CLAUDE.md §The provenance seam (never cross it), ruled for these keys in this knob's own comment at scripts/canon-config.knobs — this file is not kit mechanism but the VALUE of CANON_KIT_MEASURED_CLAIMS_CMD, scripts/ rides no installer payload (the --pack-installer arm assembles from the kit roots alone), and its keys are this repo's claim vocabulary, so porting it into native/ would ship that vocabulary in every adopter's binary.
set -uo pipefail

REPO="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
# shellcheck source=../gate-sdk/lib/gate.sh
source "$REPO/gate-sdk/lib/gate.sh"
cd "$REPO" || exit 2

# spec: canon-kit/SPEC.md §check-measured-claim — how much of the battery dispatches to the
# binary, read through the registry and the resolution order the battery itself runs on
# rather than by counting descriptors, so a consumer's `.sh` shadow is respected
mapfile -t _mc_members < <(gates_list_members "$(gate_sdk_gates_dir)/gates.list")
(( ${#_mc_members[@]} > 0 )) || { echo "measured-claims: the gate registry lists no member" >&2; exit 2; }
mapfile -t _mc_dirs < <(gate_check_dirs)
_mc_ported=0
_mc_shell=0
for _mc_m in "${_mc_members[@]}"; do
    _mc_src="$(gate_resolve "$_mc_m" "${_mc_dirs[@]}")" \
        || { echo "measured-claims: registered gate $_mc_m resolves to no declaration path" >&2; exit 2; }
    if [[ "$_mc_src" == *.gate ]]; then _mc_ported=$((_mc_ported + 1)); else _mc_shell=$((_mc_shell + 1)); fi
done
printf 'ported-gate-members\t%s\n' "$_mc_ported"

# spec: canon-kit/SPEC.md §check-measured-claim — the live substrate set the enforcement core
# runs on, as an extent rather than a count, so a sentence carrying no cardinal is still
# self-correcting
_mc_sub=""
(( _mc_ported > 0 )) && _mc_sub="native"
(( _mc_shell > 0 )) && _mc_sub="${_mc_sub:+$_mc_sub+}shell"
[[ -n "$_mc_sub" ]] || { echo "measured-claims: the registry resolved no member to either substrate" >&2; exit 2; }
printf 'gate-substrates\t%s\n' "$_mc_sub"

# spec: canon-kit/SPEC.md §check-measured-claim — the directive's completion predicate as a number,
# read off port-blockers' --tree trailer rather than re-derived, and deliberately not the
# ported-gate-members key widened (gate-sdk/SPEC.md §port-blockers)
_mc_tree="$("$(gate_native_bin_spelled)" --emit port-blockers --tree | tail -1)"
_mc_owed="${_mc_tree##*, }"
_mc_owed="${_mc_owed% owed}"
[[ "$_mc_owed" =~ ^[0-9]+$ ]] || { echo "measured-claims: --emit port-blockers --tree did not report an owed count: $_mc_tree" >&2; exit 2; }
printf 'tree-shell-owed\t%s\n' "$_mc_owed"

# spec: canon-kit/SPEC.md §check-measured-claim — the boundary sweep's cap and order as the scope
# binding states them, the extent CONTRIBUTING.md's disposition promise binds to; a source off
# the cap or the order has no value to emit
_mc_scope=.claude/commands/scope.md
_mc_cap="$(sed -n 's/.*Cap: the top \([a-z]*\) items per source per boundary.*/\1/p' "$_mc_scope" | head -n 1)"
[[ -n "$_mc_cap" ]] || { echo "measured-claims: $_mc_scope states no 'Cap: the top <n> items per source per boundary'" >&2; exit 2; }
_mc_sources="$(grep -c '^- \*\*[A-Za-z]*\*\* — ' "$_mc_scope")"
_mc_ordered="$(grep -c "^- \*\*[A-Za-z]*\*\* — .*; take the top $_mc_cap, oldest first\. " "$_mc_scope")"
(( _mc_sources > 0 && _mc_sources == _mc_ordered )) \
    || { echo "measured-claims: $_mc_ordered of $_mc_sources sweep source(s) in $_mc_scope read 'take the top $_mc_cap, oldest first'" >&2; exit 2; }
printf 'boundary-sweep\t%s-oldest-per-source\n' "$_mc_cap"

# spec: evidence-kit/SPEC.md §The baseline-claims arm — each validate-baseline row as a key a
# sentence quoting the row binds to
"$(gate_native_bin_spelled)" --emit baseline-claims \
    || { echo "measured-claims: --emit baseline-claims failed" >&2; exit 2; }

# spec: canon-kit/SPEC.md §check-measured-claim — whether each kit page's example is what its
# command prints, one command per page (docs/page-authoring.md, Kit pages); a page at fault is named.
# A commit under native/ that rewords a finding reds in the battery, not at the hook
declare -A _mc_example=(
    [gate-sdk]='check-tree-terms'
    [lifecycle-kit]='check-stage-entry'
    [queue-kit]='check-queue-prose-precondition'
    [canon-kit]='check-task-path-claim'
    [guard-kit]='--guard-verdict "git prune"'
    [delegation-kit]='check-gate-tamper'
    [context-kit]='check-surface-ratchet'
    [drift-kit]='--emit drift-report'
    [evidence-kit]='check-evidence-baseline'
    [site-kit]='check-docs-collapsible'
    [doctrine-kit]='check-doctrine-registration'
)
_mc_bin="$(gate_native_bin_spelled)"
gate_path_rooted "$_mc_bin" || _mc_bin="$REPO/$_mc_bin"

_mc_example_output() {  # <kit> <command>
    local case_dir args=()
    if [[ "$2" == check-* ]]; then
        case_dir="$1/gate-tests/$2/bad"
        [[ ! -f "$case_dir/args" ]] || read -r -d '' -a args < <(grep -v '^#' "$case_dir/args")
        (cd "$case_dir" && env -u GATE_SDK_PROJECT "$_mc_bin" "$2" "${args[@]}") 2>&1
    else
        eval "args=($2)"
        "$_mc_bin" "${args[@]}" 2>&1
    fi
}

_mc_example_held() {  # <kit> <page>
    local cmd="${_mc_example[$1]:-}" block output want have
    [[ -n "$cmd" ]] && grep -qF "\`$cmd\`" "$2" || return 1
    block="$(awk '/^```text$/ { on = 1; next } on && /^```$/ { exit } on' "$2")"
    [[ -n "$block" ]] || return 1
    output="$(_mc_example_output "$1" "$cmd")"
    if [[ "$1" == drift-kit ]]; then
        block="$(sed 's/[0-9][0-9]*/0/g' <<<"$block")"
        output="$(sed 's/[0-9][0-9]*/0/g' <<<"$output")"
    fi
    exec 3<<<"$output"
    while IFS= read -r want; do
        while :; do
            IFS= read -r have <&3 || return 1
            [[ "$have" != "$want" ]] || break
        done
    done <<<"$block"
}

_mc_pages=0
_mc_stale=""
for _mc_page in docs/*/index.md; do
    _mc_kit="$(basename "$(dirname "$_mc_page")")"
    [[ -f "$_mc_kit/SPEC.md" ]] || continue
    _mc_pages=$((_mc_pages + 1))
    _mc_example_held "$_mc_kit" "$_mc_page" || _mc_stale="${_mc_stale:+$_mc_stale+}$_mc_kit"
done
(( _mc_pages > 0 )) || { echo "measured-claims: no kit page found under docs/" >&2; exit 2; }
if [[ -n "$_mc_stale" ]]; then printf 'kit-examples\tstale:%s\n' "$_mc_stale"; else printf 'kit-examples\theld\n'; fi
