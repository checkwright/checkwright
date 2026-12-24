#!/usr/bin/env bash
# spec: gate-sdk/SPEC.md §run-gates — end-to-end lock-in for the dispatch capture's stream
# separation, which is `gate_command`'s contract rather than the battery's since the runner moved
# into the binary: its stdout *is* the invocation argv, its stderr is diagnostic text, and a
# diagnostic written by a *successful* call must never become argv[0] and be exec'd.
# spec: gate-sdk/SPEC.md §run-gates — plus the arm's own tails over a hermetic scratch registry:
# the exact green phrase, and the dispatch-harness-error tail a `.gate` naming a subcommand the
# binary does not carry still earns.
# Run by the --run-gate-tests arm.
set -uo pipefail
source "$(dirname "${BASH_SOURCE[0]}")/../../gate-sdk/lib/test-hermetic.sh"

ROOT="$( { cd "$(git rev-parse --show-toplevel 2>/dev/null)" && pwd -P; } 2>/dev/null || pwd)"
RUN="$ROOT/gate-sdk/bin/run-gates.sh"
[[ -x "$RUN" ]] || { echo "run-dispatch-streams.test: runner not found: $RUN"; exit 2; }

scratch="$(mktemp -d)"
trap 'rm -rf "$scratch"' EXIT

fails=0
assert_has()    { grep -qF -- "$2" <<<"$3" || { echo "FAIL [$1]: expected present: $2"; fails=$((fails + 1)); }; }
assert_absent() { grep -qF -- "$2" <<<"$3" && { echo "FAIL [$1]: expected absent: $2"; fails=$((fails + 1)); }; return 0; }

# A .gate member dispatching to a stand-in binary, so the resolved argv is observable without the
# real binary carrying the subcommand.
printf '# graph: couples=cfg dir=one valve=none tier=precommit trigger=*\n' \
    > "$scratch/check-noisy.gate"
cat > "$scratch/bin" <<'BIN'
#!/usr/bin/env bash
[[ "$1 $2" == "--emit gate-argv" ]] || exit 9
printf '%s\n%s\n' "$0" check-noisy
BIN
chmod +x "$scratch/bin"

printf 'check-noisy\n' > "$scratch/gates.list"

gate_command_argv() {
    GATE_SDK_GATES_DIR="$scratch" \
        GATE_SDK_NATIVE_BIN="$1" \
        bash -c 'cd "$2" && source "$1/gate-sdk/lib/gate.sh"; gate_command check-noisy "$2"' \
        bash "$ROOT" "$scratch" 2>"$scratch/err.txt"
}

# Arm 1 — a successful resolution: argv on stdout is exactly the binary and the member name, with
# no environment prefix, and nothing reaches stderr.
argv="$(gate_command_argv "$scratch/bin")"; rc=$?
err="$(<"$scratch/err.txt")"
[[ "$(paste -sd'|' - <<<"$argv")" == "$scratch/bin|check-noisy" ]] \
    || { echo "FAIL [stdout-argv]: argv was '$argv'"; fails=$((fails + 1)); }
[[ -z "$err" ]] || { echo "FAIL [stdout-argv]: stderr was '$err'"; fails=$((fails + 1)); }
[[ "$rc" -eq 0 ]] || { echo "FAIL [stdout-argv]: expected exit 0, got $rc"; fails=$((fails + 1)); }

# Arm 2 — the stderr the split must not discard: an absent binary is gate_command's exit 3, whose
# diagnostic body is stderr. Deleting the capture rather than splitting it would empty this report.
gate_command_argv "$scratch/absent-bin" >/dev/null; rc=$?
err="$(<"$scratch/err.txt")"
assert_has dispatch-err 'absent or not executable' "$err"
assert_has dispatch-err 'Place it: '               "$err"
mkdir -p "$scratch/native"; : >"$scratch/native/Cargo.toml"
gate_command_argv "$scratch/absent-bin" >/dev/null
assert_has crate-remedy 'Build it: bash gate-sdk/bin/build-native.sh' "$(<"$scratch/err.txt")"
printf '{\n  "version": "9.8.7"\n}\n' >"$scratch/checkwright.lock"
gate_command_argv "$scratch/absent-bin" >/dev/null; rc=$?
assert_has lock-remedy 'Restore it: git checkout the path GATE_SDK_NATIVE_BIN names, or re-run init with CHECKWRIGHT_VERSION=9.8.7 set' "$(<"$scratch/err.txt")"
rm -rf "$scratch/native" "$scratch/checkwright.lock"
[[ "$rc" -eq 3 ]] || { echo "FAIL [dispatch-err]: expected exit 3, got $rc"; fails=$((fails + 1)); }

# Arm 3 — the arm's own tails over a hermetic registry, run through the real binary: a shell member
# that passes earns the exact green phrase, and a `.gate` naming a subcommand the binary does not
# carry earns the dispatch-harness-error tail rather than a pass.
green="$scratch/green"
mkdir -p "$green"
printf 'check-ok\n' > "$green/gates.list"
cat > "$green/check-ok.sh" <<'OK'
#!/usr/bin/env bash
# graph: couples=cfg dir=one valve=none tier=precommit
echo "OK: clean"
OK
chmod +x "$green/check-ok.sh"

run_battery() {
    GATE_SDK_GATES_DIR="$1" GATE_SDK_TMP_DIR="$scratch/.tmp" \
        GATE_SDK_VERBOSE=1 bash "$RUN" 2>&1
}

out="$(run_battery "$green")"; rc=$?
assert_has    arm-green 'All 1 gates passed.' "$out"
assert_has    arm-green '  PASS: check-ok'    "$out"
assert_absent arm-green 'FAIL:'               "$out"
[[ "$rc" -eq 0 ]] || { echo "FAIL [arm-green]: expected exit 0, got $rc"; fails=$((fails + 1)); }

red="$scratch/red"
mkdir -p "$red"
printf 'check-noisy\n' > "$red/gates.list"
cp "$scratch/check-noisy.gate" "$red/check-noisy.gate"
out="$(run_battery "$red")"; rc=$?
assert_has arm-red '  FAIL: check-noisy (dispatch harness error, exit 3)' "$out"
assert_has arm-red 'no such gate subcommand'                              "$out"
assert_has arm-red '1 of 1 gates FAILED: check-noisy'                     "$out"
[[ "$rc" -eq 3 ]] || { echo "FAIL [arm-red]: expected exit 3 (an errored member alone is the error verdict), got $rc"; fails=$((fails + 1)); }

[[ "$fails" -eq 0 ]] || { echo "run-dispatch-streams.test: $fails assertion(s) failed"; exit 1; }
echo "run-dispatch-streams.test: clean (argv taken from stdout alone as the two-element binary form; the exit-2 diagnostic body still reaches the caller; the arm's green phrase and dispatch-harness-error tail hold over a hermetic registry)"
exit 0
