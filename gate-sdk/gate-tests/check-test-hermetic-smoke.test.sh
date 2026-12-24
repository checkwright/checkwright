#!/usr/bin/env bash
# Direct unit test of check-test-hermetic assertion (B) via the --smoke mode.
# The good/bad fixture pair stays on assertion (A) (the gate-tests bootstrap
# scan), so the smoke credential-pin rule needs its own test: a
# credential-managing smoke script whose own-kit bin call carries no *_CRED_FILE
# pin reds; the same call pinned clears; a smoke script that manages no
# credentials is never triggered; and the # hermetic-exempt: valve opts a file
# out. A front-end call is held the same way where its arm reads a credential.
# The pin counts on the call's own command alone. Sourcing lib/test-hermetic.sh isolates the test from ambient config.
#
# Run by the --run-gate-tests arm (any <tests-dir>/*.test.sh; must exit 0).
set -uo pipefail
source "$(dirname "${BASH_SOURCE[0]}")/../../gate-sdk/lib/test-hermetic.sh"

DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"   # gate-sdk/

fails=0
tmp="$(mktemp -d)"; trap 'rm -rf "$tmp"' EXIT

# a credential-managing smoke script with the own-kit bin call PINNED — compliant
mkdir -p "$tmp/good"
cat > "$tmp/good/install.sh" <<'EOF'
#!/usr/bin/env bash
set -euo pipefail
: "${SMOKE_KIT_ROOT:?run via run-gates.sh --run-consumer-smoke}"
DEMO_KIT_CRED_FILE="$pp/absent.json" bash "$SMOKE_KIT_ROOT/bin/verdict.sh" "$snap"
EOF

# a credential-managing smoke script whose own-kit bin call is UNPINNED — leaks
mkdir -p "$tmp/bad"
cat > "$tmp/bad/install.sh" <<'EOF'
#!/usr/bin/env bash
set -euo pipefail
: "${SMOKE_KIT_ROOT:?run via run-gates.sh --run-consumer-smoke}"
DEMO_KIT_CRED_FILE="$pp/creds.json" bash "$SMOKE_KIT_ROOT/bin/poller.sh"
bash "$SMOKE_KIT_ROOT/bin/verdict.sh" "$snap"
EOF

# a smoke script that manages no credentials — the trigger never fires
mkdir -p "$tmp/neutral"
cat > "$tmp/neutral/install.sh" <<'EOF'
#!/usr/bin/env bash
set -euo pipefail
: "${SMOKE_KIT_ROOT:?run via run-gates.sh --run-consumer-smoke}"
bash "$SMOKE_KIT_ROOT/bin/install-thing.sh"
EOF

# the same leaky shape as bad/, but opted out with the hermetic-exempt valve
mkdir -p "$tmp/exempt"
cat > "$tmp/exempt/install.sh" <<'EOF'
#!/usr/bin/env bash
# hermetic-exempt: constructs its own HOME sandbox before any bin call.
set -euo pipefail
: "${SMOKE_KIT_ROOT:?run via run-gates.sh --run-consumer-smoke}"
DEMO_KIT_CRED_FILE="$pp/creds.json" bash "$SMOKE_KIT_ROOT/bin/poller.sh"
bash "$SMOKE_KIT_ROOT/bin/verdict.sh" "$snap"
EOF

run() { out="$(gate_run check-test-hermetic "$DIR/checks" --smoke "$1" 2>&1)"; rc=$?; }

run "$tmp/good"
[[ "$rc" -eq 0 ]] \
    || { echo "  FAIL: pinned own-kit bin call expected exit 0, got $rc: $out"; fails=$((fails + 1)); }

run "$tmp/bad"
[[ "$rc" -eq 1 ]] \
    || { echo "  FAIL: unpinned own-kit bin call expected exit 1, got $rc: $out"; fails=$((fails + 1)); }
grep -qF -- 'with no *_CRED_FILE= pin on the call'\''s own command' <<<"$out" \
    || { echo "  FAIL: red output does not name the ambient-credential leak: $out"; fails=$((fails + 1)); }

run "$tmp/neutral"
[[ "$rc" -eq 0 ]] \
    || { echo "  FAIL: credential-free smoke script must not trigger, got $rc: $out"; fails=$((fails + 1)); }

run "$tmp/exempt"
[[ "$rc" -eq 0 ]] \
    || { echo "  FAIL: hermetic-exempt smoke script expected exit 0, got $rc: $out"; fails=$((fails + 1)); }

# a front-end call in a credential-managing smoke script, one call per case
call() {
    mkdir -p "$tmp/$1"
    { printf 'DEMO_KIT_CRED_FILE="$pp/creds.json" true\n'; cat; } > "$tmp/$1/install.sh"
    run "$tmp/$1"
    [[ "$rc" -eq "$2" ]] \
        || { echo "  FAIL: front-end call ($1) expected exit $2, got $rc: $out"; fails=$((fails + 1)); }
}
call unpinned-arm 1 <<'EOF'
bash "$SDK/bin/run-gates.sh" --usage-verdict "$snap"
EOF
grep -qF -- 'unpinned-arm/install.sh:2' <<<"$out" \
    || { echo "  FAIL: red output does not name the unpinned front-end call: $out"; fails=$((fails + 1)); }
call unpinned-ps1 1 <<'EOF'
pwsh -File "$SDK/bin/run-gates.ps1" --usage-verdict "$snap"
EOF
call unpinned-hook 1 <<'EOF'
bash "$SDK/bin/run-gates.sh" --hook agent-budget-guard
EOF
call pinned-arm 0 <<'EOF'
DELEGATION_KIT_CRED_FILE="$pp/absent.json" bash "$SDK/bin/run-gates.sh" --usage-verdict "$snap"
EOF
call pinned-continued 0 <<'EOF'
DELEGATION_KIT_CRED_FILE="$pp/absent.json" \
    DELEGATION_KIT_USAGE_FILE="$snap" \
    bash "$SDK/bin/run-gates.sh" --usage-poll
EOF
call pinned-other-command 1 <<'EOF'
KIT_CRED_FILE=/nonexistent true; bash "$SDK/bin/run-gates.sh" --usage-poll
EOF
call pinned-other-stage 1 <<'EOF'
DELEGATION_KIT_CRED_FILE=/nonexistent bash run-gates.sh --usage-verdict |
    bash run-gates.sh --usage-poll
EOF
call pinned-other-list-member 1 <<'EOF'
DELEGATION_KIT_CRED_FILE="$p/none" true &&
    bash "$SMOKE_KIT_ROOT/bin/poller.sh"
EOF
call pinned-outside-substitution 1 <<'EOF'
DELEGATION_KIT_CRED_FILE="$p/none" echo "$(bash run-gates.sh --usage-poll)"
EOF
call pinned-by-env 0 <<'EOF'
env DELEGATION_KIT_CRED_FILE="$p/none" bash "$SDK/bin/run-gates.sh" --usage-poll
EOF
call credential-free-arm 0 <<'EOF'
bash "$SDK/bin/run-gates.sh" --emit graph
EOF
call credential-free-hook 0 <<'EOF'
bash "$SDK/bin/run-gates.sh" --hook subagent-stop-liveness
EOF
call unparseable 3 <<'EOF'
echo "never closed
EOF

if [[ "$fails" -gt 0 ]]; then
    echo "check-test-hermetic-smoke.test: $fails assertion(s) failed"
    exit 1
fi
echo "check-test-hermetic-smoke.test: ok (unpinned cred bin reds; pinned clears; no-cred untriggered; exempt opts out; a front-end call held by its arm)"
exit 0
