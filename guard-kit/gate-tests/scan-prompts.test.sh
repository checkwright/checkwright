#!/usr/bin/env bash
# spec: guard-kit/SPEC.md §scan-prompts — the ranker's output, asked through the shipped front end, the
# invocation a consumer makes; the key and the grant test are pinned in the arm's own tests.
set -uo pipefail
source "$(dirname "${BASH_SOURCE[0]}")/../../gate-sdk/lib/test-hermetic.sh"
# shellcheck source=../../gate-sdk/lib/gate.sh
source "$GATE_SDK_TEST_LIB_DIR/gate.sh"

cd "$(git rev-parse --show-toplevel 2>/dev/null || pwd)" || exit 2

# spec: gate-sdk/SPEC.md §check-gate-binary-fresh — no binary on an uncovered platform makes an
# output assertion vacuous, so the suite skips there.
BIN="$(gate_native_bin)"
if [[ ! -x "$BIN" ]]; then
    echo "scan-prompts.test: ok (0 assertions; skipped — no gate binary at $BIN, so nothing dispatches to the ported arm)"
    exit 0
fi

sb="$(mktemp -d)"
trap 'rm -rf "$sb"' EXIT
printf '%s\n' '{ "permissions": { "allow": ["Bash(git status:*)", "Bash(ls)", "Bash(python3 -*)"] } }' >"$sb/settings.json"
printf '%s\n' '{ "permissions": { "allow": ["Bash(npm test)"] } }' >"$sb/settings.local.json"
export GUARD_KIT_SETTINGS="$sb/settings.json" GUARD_KIT_SETTINGS_LOCAL="$sb/settings.local.json"
run() { bash gate-sdk/bin/run-gates.sh --emit scan-prompts "$@"; }

fails=0
fail()       { echo "FAIL [$1]: $2"; fails=$((fails + 1)); }
has()        { grep -qF -- "$2" <<<"$3" || fail "$1" "expected present: $2"; }
absent()     { grep -qF -- "$2" <<<"$3" && fail "$1" "expected absent: $2"; return 0; }
equal()      { [[ "$2" == "$3" ]] || fail "$1" "expected '$2', got '$3'"; }

# --- each segment is held to the allow entries, an overlay-only grant is off the headline, and the
#     commands the plain read does not open are one group with one sample
LOG="$sb/friction.log"
# shellcheck disable=SC2016  # the parameters are the logged commands' own text
printf '%s\n' 'npm test' 'git status && rm -rf x' 'git status && ls' 'make build' 'make "$T"' '[[ -n $x ]] && y' 'f() { z; }' >"$LOG"
full="$(run "$LOG")"
head_body="${full%%--- Overlay-covered*}"
overlay_body="${full#*--- Overlay-covered}"
has    headline        "prompting call(s) across" "$head_body"
has    split-compound  '1x  git status' "$head_body"
has    program-key     'x  make' "$head_body"
has    unread-group    'x  unread' "$head_body"
has    unread-sample   'such as: ' "$head_body"
absent overlay-off     'npm test' "$head_body"
has    overlay-listed  'npm test' "$overlay_body"
absent all-committed   'git status && ls' "$full"

# --- the count, by the knob and by the operand in either order; a refused option prints no number, and
#     '--' admits a log path that opens with a dash
count="$(GUARD_KIT_LOG="$LOG" run --count)"
[[ "$count" =~ ^[0-9]+/5$ ]] || fail count "expected <patterns>/5, got '$count'"
equal count-operand-last  "$count" "$(run --count "$LOG")"
equal count-operand-first "$count" "$(run "$LOG" --count)"
out="$(run --count --nonsense 2>/dev/null)"
equal refusal-status 2 "$?"
equal refusal-stdout '' "$out"
equal dash-operand '0/0' "$(run --count -- -dash.log)"

# --- the guard's own log write reads back: a heredoc as one encoded line, and a PowerShell call marked,
#     counted apart and on no Bash count
fire() { printf '{"tool_name":"%s","tool_input":{"command":"%s"}}' "$1" "$2" | GUARD_KIT_LOG="$3" bash gate-sdk/bin/run-gates.sh --hook shell-guard >/dev/null 2>&1; }
fire Bash "python3 - <<'PY'\\nprint('a\\\\b;\\tc')\\nPY" "$sb/wrote.log"
equal log-write "python3 - <<'PY'\\nprint('a\\\\b;\\tc')\\nPY" "$(cat "$sb/wrote.log")"
has   log-write-granted 'clean' "$(run "$sb/wrote.log")"
fire PowerShell 'Get-ChildItem -Recurse' "$sb/ps.log"
equal ps-write $'PowerShell\tGet-ChildItem -Recurse' "$(cat "$sb/ps.log")"
{ cat "$LOG" "$sb/ps.log"; printf 'PowerShell\t%s\n' 'get-childitem | Select-Object -First 3'; } >"$sb/mixed.log"
equal ps-count "$count" "$(run --count "$sb/mixed.log")"
has   ps-section '2 PowerShell fall-through(s), not ranked against the allowlist' "$(run "$sb/mixed.log")"
has   ps-key '2x  get-childitem' "$(run "$sb/mixed.log")"
absent ps-section-absent 'PowerShell fall-through' "$full"

[[ "$fails" -eq 0 ]] || { echo "scan-prompts.test: $fails assertion(s) failed"; exit 1; }
echo "scan-prompts.test: clean (each segment held to the allow entries, an overlay-only grant off the headline, the unread commands one group; the count by knob and by operand; a refused option and a dash-led log; the guard's log write read back, PowerShell apart)"
exit 0
