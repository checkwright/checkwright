#!/usr/bin/env bash
# Direct unit test of gate-sdk/lib/gate.sh — the runtime lock-in for the
# fail-closed contract. A green static check cannot prove fail-closed; this
# exercises both branches of the helper directly.
#
# Why a direct test and not per-gate input fixtures: a well-formed awk cannot be
# crashed on present, readable input, and a *missing* input trips each gate's
# pre-`-f` guard before reaching the capture fail_closed protects. So the helper
# is where the fail-closed contract is actually verifiable. Per-gate *wiring*
# (does the gate call fail_closed after its capture) is a structural property,
# verified by check-gate-fail-closed + check-shellcheck.
#
# Run by the --run-gate-tests arm (any <tests-dir>/*.test.sh; must exit 0).
set -uo pipefail
source "$(dirname "${BASH_SOURCE[0]}")/../../gate-sdk/lib/test-hermetic.sh"

DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"   # gate-sdk/
# shellcheck source=../lib/gate.sh
source "$DIR/lib/gate.sh"

fails=0

# Branch 1: zero status -> no-op (returns 0, does NOT exit the caller).
fail_closed 0 check-x awk
reached=yes
[[ "$reached" == yes ]] || { echo "  FAIL: fail_closed 0 aborted the caller"; fails=$((fails + 1)); }

# Branch 2: non-zero status -> exit 3 + diagnostic on stderr (run in a subshell
# so the exit doesn't abort this test).
out="$( ( fail_closed 2 check-x awk ) 2>&1 )"; rc=$?
[[ "$rc" -eq 3 ]] || { echo "  FAIL: fail_closed 2 should exit 3, exited $rc"; fails=$((fails + 1)); }
grep -qF 'the check could not run' <<<"$out" \
    || { echo "  FAIL: fail_closed 2 missing 'the check could not run': $out"; fails=$((fails + 1)); }

# --- discovery prune set: gate_path_pruned (pure predicate) ------------------
for p in 'a/target/b' './node_modules/x' 'kit/gate-tests/g/SPEC.md' '.tmp/s'; do
    gate_path_pruned "$p" || { echo "  FAIL: gate_path_pruned missed '$p'"; fails=$((fails + 1)); }
done
for p in 'src/main.rs' 'a/targets/b' 'some-service/proto/x.proto'; do
    gate_path_pruned "$p" && { echo "  FAIL: gate_path_pruned over-pruned '$p'"; fails=$((fails + 1)); }
done

# --- GATE_GREP_EXCLUDES: one --exclude-dir per pruned dir --------------------
gate_prune_load
# spec: gate-sdk/SPEC.md §run-gates — membership without a pipe: a short-circuiting consumer
# abandons its in-process producer mid-write, and under `set -o pipefail` the producer's SIGPIPE
# becomes the pipeline's status and flips this verdict
for d in target gate-tests node_modules; do
    found=0
    for x in "${GATE_GREP_EXCLUDES[@]}"; do [[ "$x" == "--exclude-dir=$d" ]] && { found=1; break; }; done
    (( found )) || { echo "  FAIL: GATE_GREP_EXCLUDES missing $d"; fails=$((fails + 1)); }
done

# --- gate_find: prunes the set, returns everything else ----------------------
sandbox="$(mktemp -d)"; trap 'rm -rf "$sandbox"' EXIT
mkdir -p "$sandbox/sub" "$sandbox/target" "$sandbox/gate-tests/x" "$sandbox/node_modules"
: >"$sandbox/a.proto"; : >"$sandbox/sub/b.proto"
: >"$sandbox/target/c.proto"; : >"$sandbox/gate-tests/x/d.proto"; : >"$sandbox/node_modules/e.proto"
got="$(gate_find "$sandbox" -name '*.proto' | sed "s#^$sandbox/##" | sort | paste -sd, -)"
[[ "$got" == 'a.proto,sub/b.proto' ]] \
    || { echo "  FAIL: gate_find returned '$got' (want 'a.proto,sub/b.proto')"; fails=$((fails + 1)); }

# --- a live agent worktree is out of the walk -------------------------------
# The default carries the leaf basename `worktrees`, not the path `.claude/worktrees`:
# a basename matcher cannot match a slash, so the path spelling is refused below
# rather than restoring the second copy of the repo the member exists to exclude.
mkdir -p "$sandbox/.claude/worktrees/agent-x" "$sandbox/.claude/commands"
: >"$sandbox/.claude/worktrees/agent-x/f.proto"; : >"$sandbox/.claude/commands/g.proto"
got="$(gate_find "$sandbox" -name '*.proto' | sed "s#^$sandbox/##" | sort | paste -sd, -)"
[[ "$got" == '.claude/commands/g.proto,a.proto,sub/b.proto' ]] \
    || { echo "  FAIL: worktree prune returned '$got' (want '.claude/commands/g.proto,a.proto,sub/b.proto')"; fails=$((fails + 1)); }

# --- GATE_SDK_PRUNE_EXTRA_DIRS appends to whichever set was resolved ---------
# Both branches, because the interaction with the replacing knob is the contract:
# an implementation appending only to the default passes the first case alone.
extra_probe() {
    # shellcheck source=../lib/gate.sh
    ( source "$DIR/lib/gate.sh"; gate_prune_load; printf '%s\n' "${GATE_GREP_EXCLUDES[@]#--exclude-dir=}" | paste -sd, - )
}
got="$(GATE_SDK_PRUNE_EXTRA_DIRS='vendor' extra_probe)"
[[ ",$got," == *",target,"* && ",$got," == *",vendor,"* ]] \
    || { echo "  FAIL: EXTRA_DIRS did not append to the default set (got '$got')"; fails=$((fails + 1)); }
got="$(GATE_SDK_PRUNE_DIRS='only' GATE_SDK_PRUNE_EXTRA_DIRS='vendor' extra_probe)"
[[ "$got" == 'only,vendor' ]] \
    || { echo "  FAIL: EXTRA_DIRS did not append to an explicit PRUNE_DIRS (got '$got', want 'only,vendor')"; fails=$((fails + 1)); }

# --- a name knob refuses a path spelling through the shell adapter -----------
# The basename matcher never honoured a slash, so the binary's refusal reaches the
# shell reader at 2, naming the path knob that holds paths.
for knob in GATE_SDK_PRUNE_DIRS GATE_SDK_PRUNE_EXTRA_DIRS; do
    rc=0; out="$(env "$knob=vendor/gate-sdk" bash -c "source '$DIR/lib/gate.sh'; gate_prune_load" 2>&1)" || rc=$?
    [[ "$rc" -eq 2 && "$out" == *"$knob value 'vendor/gate-sdk' contains '/'"* && "$out" == *GATE_SDK_PRUNE_PATHS* ]] \
        || { echo "  FAIL: a '/'-bearing $knob did not refuse at 2 naming GATE_SDK_PRUNE_PATHS (rc=$rc): $out"; fails=$((fails + 1)); }
done

# --- registry + resolution (gate-sdk additions) -------------------------------
list="$sandbox/gates.list"
printf '# comment\n\ncheck-one\ncheck-two\n' > "$list"
got="$(gates_list_members "$list" | paste -sd, -)"
[[ "$got" == 'check-one,check-two' ]] \
    || { echo "  FAIL: gates_list_members returned '$got' (want 'check-one,check-two')"; fails=$((fails + 1)); }
printf '\xef\xbb\xbf# comment\r\n\r\ncheck-one\r\ncheck-two\r\n' > "$sandbox/crlf.list"
got="$(gates_list_members "$sandbox/crlf.list" | paste -sd, -)"
[[ "$got" == 'check-one,check-two' ]] \
    || { printf '  FAIL: gates_list_members read a CRLF registry with a byte-order mark as %q\n' "$got"; fails=$((fails + 1)); }

mkdir -p "$sandbox/a" "$sandbox/b"
: >"$sandbox/b/check-one.sh"
got="$(gate_resolve check-one "$sandbox/a" "$sandbox/b")"
[[ "$got" == "$sandbox/b/check-one.sh" ]] \
    || { echo "  FAIL: gate_resolve returned '$got' (want '$sandbox/b/check-one.sh')"; fails=$((fails + 1)); }
gate_resolve check-missing "$sandbox/a" "$sandbox/b" >/dev/null \
    && { echo "  FAIL: gate_resolve found a nonexistent gate"; fails=$((fails + 1)); }

# --- declaration path vs invocation argv (the .gate dispatch seam) ------------
: >"$sandbox/b/check-ported.gate"
got="$(gate_resolve check-ported "$sandbox/a" "$sandbox/b")"
[[ "$got" == "$sandbox/b/check-ported.gate" ]] \
    || { echo "  FAIL: gate_resolve did not find a .gate declaration (got '$got')"; fails=$((fails + 1)); }

# .sh beats .gate within a dir — the shadowing property the registry contract rests on
: >"$sandbox/b/check-both.sh"; : >"$sandbox/b/check-both.gate"
got="$(gate_resolve check-both "$sandbox/a" "$sandbox/b")"
[[ "$got" == "$sandbox/b/check-both.sh" ]] \
    || { echo "  FAIL: gate_resolve let .gate win inside a dir (got '$got')"; fails=$((fails + 1)); }

# an earlier dir's .gate still beats a later dir's .sh — dir order is the outer loop
: >"$sandbox/a/check-order.gate"; : >"$sandbox/b/check-order.sh"
got="$(gate_resolve check-order "$sandbox/a" "$sandbox/b")"
[[ "$got" == "$sandbox/a/check-order.gate" ]] \
    || { echo "  FAIL: gate_resolve broke consumer-first dir order (got '$got')"; fails=$((fails + 1)); }

# gate_command: a shell gate yields its one-element argv
got="$(gate_command check-one "$sandbox/a" "$sandbox/b" | paste -sd' ' -)"
[[ "$got" == "$sandbox/b/check-one.sh" ]] \
    || { echo "  FAIL: gate_command shell argv was '$got'"; fails=$((fails + 1)); }

# gate_command: a .gate member yields the binary's `--emit gate-argv` answer when it is executable
cat >"$sandbox/fakebin" <<'EOF'
#!/bin/sh
[ "$1 $2" = "--emit gate-argv" ] || exit 9
b=${3##*/}
printf '%s\n%s\n' "$0" "${b%.gate}"
EOF
chmod +x "$sandbox/fakebin"
got="$(GATE_SDK_NATIVE_BIN="$sandbox/fakebin" gate_command check-ported "$sandbox/a" "$sandbox/b" | paste -sd' ' -)"
[[ "$got" == "$sandbox/fakebin check-ported" ]] \
    || { echo "  FAIL: gate_command native argv was '$got'"; fails=$((fails + 1)); }

# gate_command: an exec member yields the host, its arguments and the target, from the real arm
bin="$(gate_native_bin)"
printf '# exec: check-ps.ps1\n' >"$sandbox/a/check-ps.gate"
: >"$sandbox/a/check-ps.ps1"; : >"$sandbox/pwsh"
got="$(GATE_SDK_POWERSHELL="$sandbox/pwsh" gate_command check-ps "$sandbox/a" | paste -sd' ' -)"
[[ "$got" == "$sandbox/pwsh -NoLogo -NoProfile -NonInteractive -ExecutionPolicy Bypass -File $sandbox/a/check-ps.ps1" ]] \
    || { echo "  FAIL: gate_command exec argv was '$got' (binary $bin)"; fails=$((fails + 1)); }

# gate_command: an executable exec member yields its suffixed path alone, from the real arm
printf '# exec: bin/check-rs\n' >"$sandbox/a/check-rs.gate"
mkdir -p "$sandbox/a/bin"; : >"$sandbox/a/bin/check-rs$(gate_exe_suffix)"; chmod +x "$sandbox/a/bin/check-rs$(gate_exe_suffix)"
got="$(gate_command check-rs "$sandbox/a" | paste -sd' ' -)"
[[ "$got" == "$sandbox/a/bin/check-rs$(gate_exe_suffix)" ]] \
    || { echo "  FAIL: gate_command executable argv was '$got' (binary $bin)"; fails=$((fails + 1)); }

# fail-closed: the arm's refusal, here an empty host, is exit 2 and never return 1
( GATE_SDK_POWERSHELL='' gate_command check-ps "$sandbox/a" >/dev/null 2>&1 )
[[ "$?" -eq 2 ]] \
    || { echo "  FAIL: gate_command did not exit 2 on the arm's refusal"; fails=$((fails + 1)); }

# fail-closed: an absent binary is exit 3, never a skip and never a pass
( GATE_SDK_NATIVE_BIN="$sandbox/nope" gate_command check-ported "$sandbox/a" "$sandbox/b" >/dev/null 2>&1 )
[[ "$?" -eq 3 ]] \
    || { echo "  FAIL: gate_command did not exit 3 on an absent native binary"; fails=$((fails + 1)); }

# fail-closed: present but non-executable is the same tool error
: >"$sandbox/notexec"; chmod -x "$sandbox/notexec"
( GATE_SDK_NATIVE_BIN="$sandbox/notexec" gate_command check-ported "$sandbox/a" "$sandbox/b" >/dev/null 2>&1 )
[[ "$?" -eq 3 ]] \
    || { echo "  FAIL: gate_command did not exit 3 on a non-executable native binary"; fails=$((fails + 1)); }

# a knob file saved with CRLF line ends and a byte-order mark names the binary its LF twin does, on this read before the binary too
mkdir -p "$sandbox/prebin"
printf 'GATE_SDK_NATIVE_BIN = vendor/a b/gates\nGATE_SDK_TMP_DIR = .scratch\n' >"$sandbox/prebin/lf.knobs"
{ printf '\xef\xbb\xbf'; sed 's/$/\r/' "$sandbox/prebin/lf.knobs"; } >"$sandbox/prebin/crlf.knobs"
for knob in GATE_SDK_NATIVE_BIN GATE_SDK_TMP_DIR; do
    lf="" crlf=""
    _gate_prebinary_file_value "$sandbox/prebin/lf.knobs" "$knob" lf
    _gate_prebinary_file_value "$sandbox/prebin/crlf.knobs" "$knob" crlf
    [[ -n "$lf" && "$crlf" == "$lf" ]] \
        || { echo "  FAIL: the pre-binary read of $knob gave $(printf '%q' "$crlf") from a CRLF file (want '$lf')"; fails=$((fails + 1)); }
done

if [[ "$fails" -gt 0 ]]; then
    echo "lib-gate.test: $fails assertion(s) failed"
    exit 1
fi
echo "lib-gate.test: ok (fail_closed branches; gate_path_pruned; GATE_GREP_EXCLUDES; gate_find prune incl. the worktrees leaf; PRUNE_EXTRA_DIRS append over both branches; a slash in a name knob refused; registry + resolution; .gate declaration/argv split + PowerShell and executable exec argv + dispatch fail-closed)"
exit 0
