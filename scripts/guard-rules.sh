#!/usr/bin/env bash
# spec: guard-kit/SPEC.md §Consumer rules — this repo's consumer rule command, run by the shell guard ahead of the generic ruleset: the hook payload on stdin, a block as exit 2 with its message on stderr, nothing printed when no rule fires
# no-port: CLAUDE.md §The provenance seam (never cross it) — this file is this project's own blocking rule content, whose messages name this repo's own instructions, which a kit is forbidden to hold: porting it into native/ would ship it in every adopter's binary. The ground its predecessor, the copied bash guard, declared. Structural, not a sizing judgment.
set -uo pipefail

# spec: gate-sdk/SPEC.md §lib/gate.sh — the binary a harness-integration arm runs, so a linked worktree reaches the main checkout's
# shellcheck source=../gate-sdk/lib/gate.sh
source "$(dirname "${BASH_SOURCE[0]}")/../gate-sdk/lib/gate.sh"
bin="$(gate_harness_bin)"

block() {
    printf 'guard-rules: %s\n' "$1" >&2
    exit 2
}

# spec: CLAUDE.md §This repo is governed by its own kits — a hook bypass is a one-off with cause, so it must stay visible: the allowlisted 'git commit -m *' glob would otherwise auto-allow a trailing bypass flag
msg_bypass="a hook bypass (--no-verify/-n) is a one-off with cause, never auto-allowed — fix the red gate instead, or run the bypass yourself with !<command> so the cause is on record."
# spec: CLAUDE.md §Housekeeping — .tmp/ is this repo's disposable scratch; the harness's per-session /tmp scratchpad leaks session work outside it, so the path prefix is blocked. Prefix-only match: kit mechanism legitimately uses TMPDIR (the hermetic bootstrap).
msg_scratchpad="the harness per-session scratchpad (/tmp/claude-...) is not this repo's scratch home — use repo-local .tmp/ instead (CLAUDE.md §Housekeeping): it survives crashes in-tree and is wiped at the scope boundary. If you genuinely need the harness path, run it yourself with !<command>."
# spec: CLAUDE.md §Housekeeping — .metric/ is gitignored persistent measurement trends and .tmp/ crash-recovery scratch; git clean -x/-X wipes both, so steer to the !<command> escape rather than let the destructive form auto-run
msg_clean="git clean -x/-X wipes gitignored state — the irreplaceable measurement trends under .metric/ and crash-recovery resume journals under .tmp/. If you mean to discard them, run it yourself with !<command> so the intent is on record."
# spec: CLAUDE.md §This repo is governed by its own kits — sessions share the main checkout, so a stash there takes a concurrent session's uncommitted edits with its own
msg_stash="a stash on the main checkout takes every uncommitted edit in the tree, a concurrent session's among them. Commit your own paths ('git commit -o <path>… -m <msg>'), or read another revision from 'git worktree add .tmp/<name> <rev>'. The forms 'list', 'show', 'create', 'store' and 'drop' are untouched, and so is a stash in a linked worktree."

# spec: guard-kit/SPEC.md §Consumer rules — the calling session's tree; a payload naming no directory counts as the main checkout
shared_tree() {
    local at
    at="$(printf '%s' "$payload" | "$bin" --guard-json field-or-empty .cwd)"
    [[ -z "$at" || "$(git -C "$at" rev-parse --absolute-git-dir 2>/dev/null)" != */worktrees/* ]]
}

# spec: guard-kit/SPEC.md §Consumer rules — every rule compares the command's word values, a segment to a line; a call the plain read does not read whole is split at its separators over the masked view, where no quoted text stands
payload="$(cat)"
words="$(printf '%s' "$payload" | "$bin" --guard-json words)" || {
    printf 'guard-rules: cannot read the command words through %s\n' "$bin" >&2
    exit 1
}
if [[ -z "$words" ]]; then
    words="$(printf '%s' "$payload" | "$bin" --guard-json view masked)" || {
        printf 'guard-rules: cannot read the command view through %s\n' "$bin" >&2
        exit 1
    }
    words="${words//[()\;&|]/$'\n'}"
    words="${words// /$'\t'}"
fi

[[ "$words" == *"/tmp/claude-"* ]] && leaks=1 || leaks=0
wipes=0 stashes=0

while IFS=$'\x1f' read -r -a w; do
    prev="" verb=""
    for x in "${w[@]+"${w[@]}"}"; do
        case "$verb" in
            commit) [[ "$x" == "--no-verify" || ("$x" == "-n" && "$prev" == "commit") ]] && block "$msg_bypass" ;;
            clean) [[ "$x" =~ ^-[A-Za-z]*[xX] ]] && wipes=1 ;;
            stash) [[ "$prev" == "stash" && "$x" =~ ^(list|show|create|store|drop|clear)$ ]] && stashes=$((stashes - 1)) ;;
            *) if [[ "$prev" == "git" && "$x" =~ ^(commit|clean|stash)$ ]]; then
                verb="$x"
                [[ "$x" == "stash" ]] && stashes=$((stashes + 1))
            fi ;;
        esac
        prev="$x"
    done
done <<<"${words//$'\t'/$'\x1f'}"

((leaks)) && block "$msg_scratchpad"
((wipes)) && block "$msg_clean"
((stashes > 0)) && shared_tree && block "$msg_stash"
exit 0
