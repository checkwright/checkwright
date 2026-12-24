#!/usr/bin/env bash
# spec: gate-sdk/SPEC.md §Consumer smoke — gate-sdk consumer-smoke install (README.md §Quick start)
# cwd = scratch-consumer root; SMOKE_KIT_ROOT = the vendored gate-sdk copy.
# no-port: gate-sdk/SPEC.md §Consumer smoke, The port disposition — legs 2 and 3.
set -euo pipefail
: "${SMOKE_KIT_ROOT:?run via --run-consumer-smoke on the gate binary}"
SDK="$SMOKE_KIT_ROOT"   # gate-sdk installs itself; its tools live here

# spec: gate-sdk/SPEC.md §check-gate-substrate-parity — assertion I's kit-vendored scope is a raw
# directory scan, and this harness copies every kit's tree into SCRATCH before any install.sh
# registers a gate; exporting narrows every command below to the process's one installed kit.
export GATE_SDK_KIT_DIRS="$SDK"

mkdir -p scripts .workflow

cat > scripts/gates.list <<'EOF'
# Consumer-smoke gate registry (gate-sdk meta-gates; kits append below).
check-shellcheck
check-psscriptanalyzer
check-gate-output
check-gate-fail-closed
check-gate-fixture-coverage
check-gate-exemption-tasks
check-gate-assertions
check-gate-substrate-parity
check-install-disposition
check-graph
check-commit-msg
check-tree-terms
check-path-names
check-binary-strings
check-pipefail-readers
check-script-preflight
check-site-count
check-migration-guard
check-exec-write
check-rust-orphan-module
check-portability-floor
check-projection-roster
check-assertion-strength
check-commit-subject
check-core-files
check-config-surface
check-exec-bit
check-leftover-files
check-identity
check-kit-enum
check-path-dialect
check-pipe-membership
check-front-end-fail-open
check-hook-knobs-fresh
check-readme-roster
check-reads-couples
check-smoke-entry-guard
check-template-copy-parity
check-template-registry-parity
check-test-hermetic
check-workflow-tiering
check-action-pinning
check-action-run-shell
check-action-run-path
check-action-gh-repo
check-action-permissions
check-action-job-ref
check-gate-sdk-clauses
# spec: gate-sdk/SPEC.md §check-gate-substrate-parity — assertion I's own declaration
# grammar (a sibling of §The install disposition's `# smoke-unregistered:`, on a second
# roster): gate-sdk-owned subcommands this leg's minimal registry deliberately omits,
# each read by name and reason so the residue is on the surface the assertion reads.
# unregistered: check-root-tiering — its subject is the consumer-curated root manifest, which no kit install can author: the vendored root set is per-adoption and gate-sdk installs first, before that set exists
# unregistered: check-enforcement-fresh — compares docs/enforcement.md against its emitter; the scratch consumer vendors no docs/ site
# unregistered: check-kit-registration — checks a root README kit-registry table and a fixture-runner doc; the scratch consumer vendors neither
# unregistered: check-text — the arm judges a text a caller names and no tree path, so a battery run could only skip it
# unregistered: check-break-declared — the scratch consumer runs no API break checker
# unregistered: check-member-command — the scratch consumer declares no members
# unregistered: check-marked-block-fresh — the scratch consumer declares no block whose emitter is outside the binary
# unregistered: check-gate-budget — the scratch consumer sets no cap
# unregistered: check-append-only-rows — the scratch consumer declares no append-only file set
# unregistered: check-release-bump — the scratch consumer binds no release declaration surface
# unregistered: check-tightened-gates-grammar — the scratch consumer binds no release declaration surface
# unregistered: check-release-declaration-parity — the scratch consumer binds no release declaration surface
# unregistered: check-release-table-fresh — the scratch consumer binds no release declaration surface
# unregistered: check-action-step-order — the scratch consumer binds no step-order action
EOF

# smoke-unregistered: check-root-tiering — its subject is the consumer-curated root manifest GATE_SDK_ROOT_ALLOWLIST (default scripts/root-allowlist.list), which no kit install can author: the vendored root set is per-adoption and gate-sdk installs first, before that set exists
# smoke-unregistered: check-text — the arm judges a text a caller names and no tree path, so a registered run over the scratch consumer could only skip it
# smoke-unregistered: check-break-declared — the scratch consumer runs no API break checker, so a registered run could only report it dormant
# smoke-unregistered: check-member-command — the scratch consumer declares no members and no command, so a registered run could only report it dormant
# smoke-unregistered: check-marked-block-fresh — the scratch consumer declares no block whose emitter is outside the binary, so a registered run could only report it dormant
# smoke-unregistered: check-gate-budget — the scratch consumer sets no cap, so a registered run could only report it dormant
# smoke-unregistered: check-append-only-rows — the scratch consumer declares no append-only file set and has no remote base, so a registered run could only report it dormant
# smoke-unregistered: check-release-bump — the scratch consumer binds no release declaration surface, so a registered run could only report it not applicable
# smoke-unregistered: check-tightened-gates-grammar — the scratch consumer binds no release declaration surface, so a registered run could only report it not applicable
# smoke-unregistered: check-release-declaration-parity — the scratch consumer binds no release declaration surface, so a registered run could only report it not applicable
# smoke-unregistered: check-release-table-fresh — the scratch consumer binds no release declaration surface, so a registered run could only report it not applicable
# smoke-unregistered: check-action-step-order — the scratch consumer binds no step-order action, so a registered run could only report it not applicable
# spec: gate-sdk/SPEC.md §Consumer smoke — ship the tracked default pattern list; the local companion is absent, exercising the fresh-clone path
cp "$SDK/templates/msg-patterns.list" scripts/msg-patterns.list

# spec: gate-sdk/SPEC.md §Consumer smoke — the workflow template installed verbatim (starter-template conformance) is the Actions surface the check-action-* members above lint
mkdir -p .github/workflows
cp "$SDK/templates/gates-workflow.yml" .github/workflows/gates.yml

# spec: gate-sdk/SPEC.md §Consumer smoke — this leg's one tracked .workflow/ member: the drained release declaration surface, so the directory check-workflow-tiering reads survives the restore's clean
cat > .workflow/release-declarations.md <<'EOF'
# contract: gate-sdk/SPEC.md §upgrade-smoke — the accumulating release declaration surface; the note's declaration-bearing sections in the note's grammar, Platforms excepted since composition derives it, appended by the session landing a kit-shipped change or the one discovering its omission, composed into the release note and drained to this header at the tag.
EOF

bash "$SDK/bin/run-gates.sh" --emit graph > scripts/CHECK-GRAPH.html

# spec: gate-sdk/SPEC.md §run-gates — quiet green, loud red: green is one summary line, red prints verbatim, GATE_SDK_VERBOSE restores the banner roll
q="$PWD/.tmp/quiet-smoke"
rm -rf "$q"; mkdir -p "$q"
cat > "$q/check-smoke-pass.sh" <<'EOF'
#!/usr/bin/env bash
echo "SMOKE-PASS: clean (stub)"
EOF
cat > "$q/check-smoke-fail.sh" <<'EOF'
#!/usr/bin/env bash
echo "SMOKE-FAIL: 1 stub finding"
exit 1
EOF
chmod +x "$q"/check-smoke-pass.sh "$q"/check-smoke-fail.sh
printf 'check-smoke-pass\n' > "$q/gates.list"

qg_run() { env -u GATE_SDK_VERBOSE GATE_SDK_TMP_DIR="$q/tmp" bash "$SDK/bin/run-gates.sh" "$q"; }

out="$(qg_run)" || { echo "smoke(quiet): stub green battery went red" >&2; exit 1; }
grep -q 'All 1 gates passed' <<<"$out" || { echo "smoke(quiet): green summary line missing" >&2; exit 1; }
if grep -q 'SMOKE-PASS: clean' <<<"$out"; then echo "smoke(quiet): green run printed gate output" >&2; exit 1; fi
if grep -q '===== check-smoke-pass =====' <<<"$out"; then echo "smoke(quiet): green run printed a banner" >&2; exit 1; fi

out="$(GATE_SDK_TMP_DIR="$q/tmp" GATE_SDK_VERBOSE=1 bash "$SDK/bin/run-gates.sh" "$q")" || { echo "smoke(quiet): verbose green battery went red" >&2; exit 1; }
grep -q '===== check-smoke-pass =====' <<<"$out" || { echo "smoke(quiet): verbose run lost the banner" >&2; exit 1; }
grep -q 'SMOKE-PASS: clean' <<<"$out" || { echo "smoke(quiet): verbose run lost the gate output" >&2; exit 1; }

printf 'check-smoke-pass\ncheck-smoke-fail\n' > "$q/gates.list"
if out="$(qg_run)"; then echo "smoke(quiet): red battery exited green" >&2; exit 1; fi
grep -q '===== check-smoke-fail =====' <<<"$out" || { echo "smoke(quiet): red run lost the failing banner" >&2; exit 1; }
grep -q 'SMOKE-FAIL: 1 stub finding' <<<"$out" || { echo "smoke(quiet): red output not verbatim" >&2; exit 1; }
if grep -q 'SMOKE-PASS: clean' <<<"$out"; then echo "smoke(quiet): red run printed the passing gate's output" >&2; exit 1; fi

# spec: gate-sdk/SPEC.md §run-gates — --only selects by name off argv and refuses an unregistered
# one; the registry still holds the failing stub, so a leg that goes green proves the selection
# narrowed rather than that the battery happened to pass
only_run() { env -u GATE_SDK_VERBOSE GATE_SDK_GATES_DIR="$q" GATE_SDK_TMP_DIR="$q/tmp" bash "$SDK/bin/run-gates.sh" "$@"; }

mkdir -p "$q/tmp"; printf 'check-smoke-pass 7\nTOTAL 7\n' > "$q/tmp/gate-timings.txt"; cp "$q/tmp/gate-timings.txt" "$q/timings.seed"
out="$(only_run --only check-smoke-pass)" || { echo "smoke(--only): selecting the passing member of a red registry went red" >&2; exit 1; }
cmp -s "$q/tmp/gate-timings.txt" "$q/timings.seed" || { echo "smoke(--only): a filtered run rewrote the timings file" >&2; exit 1; }
grep -q 'All 1 gates passed' <<<"$out" || { echo "smoke(--only): summary N is not the selected count" >&2; exit 1; }
if grep -q 'SMOKE-FAIL: 1 stub finding' <<<"$out"; then echo "smoke(--only): ran a member that was not selected" >&2; exit 1; fi

if out="$(only_run --only check-smoke-absent 2>&1)"; then echo "smoke(--only): an unregistered name did not refuse" >&2; exit 1; fi
grep -q "check-smoke-absent" <<<"$out" || { echo "smoke(--only): refusal did not name the name" >&2; exit 1; }
grep -q "$q/gates.list" <<<"$out" || { echo "smoke(--only): refusal did not name the registry" >&2; exit 1; }
rm -rf "$q"

# spec: gate-sdk/SPEC.md §The bin/-tool contract — behavioural coverage of a bin/ tool's help and
# refusal, on the precedent that rule names: no gate reads it, so these two legs are what keeps
# `--help` from falling back through to the gates-dir positional
out="$(bash "$SDK/bin/run-gates.sh" --help 2>/dev/null)" || { echo "smoke(--help): a help request did not exit 0" >&2; exit 1; }
grep -q '^usage: --run' <<<"$out" || { echo "smoke(--help): usage did not reach stdout" >&2; exit 1; }

if err="$(bash "$SDK/bin/run-gates.sh" --smoke-nope 2>&1 >/dev/null)"; then echo "smoke(refusal): an unrecognized option was not refused" >&2; exit 1; fi
grep -q 'unrecognized option: --smoke-nope' <<<"$err" || { echo "smoke(refusal): refusal did not name the option" >&2; exit 1; }
grep -q '^usage: --run' <<<"$err" || { echo "smoke(refusal): usage did not reach stderr" >&2; exit 1; }

# spec: gate-sdk/SPEC.md §The bin/-tool contract — the help half binds `build-native.sh` too, and
# answers before the crate is probed: this scratch consumer carries no crate and, where the host has
# none, no cargo, so a clean exit here proves the branch precedes both refusals.
out="$(bash "$SDK/bin/build-native.sh" --help 2>/dev/null)" || { echo "smoke(build-native --help): a help request did not exit 0" >&2; exit 1; }
grep -q '^usage: build-native.sh' <<<"$out" || { echo "smoke(build-native --help): usage did not reach stdout" >&2; exit 1; }

# spec: gate-sdk/SPEC.md §git-hook — the placed hook's capture wrapper: green is one summary line, a red gate's output reprints verbatim; the opt-in is undone after, so the commits the driver makes later run no hook
bash "$SDK/bin/run-gates.sh" --install-hooks >/dev/null || { echo "smoke(hook): --install-hooks failed" >&2; exit 1; }
hook="$(git config --get core.hooksPath)/pre-commit$( source "$SDK/lib/gate.sh" >/dev/null 2>&1; gate_exe_suffix )"
[[ -x "$hook" ]] || { echo "smoke(hook): --install-hooks placed no executable $hook" >&2; exit 1; }
cat > scripts/smoke-hook-probe.sh <<'EOF'
#!/usr/bin/env bash
set -uo pipefail
echo "probe"
EOF
git add scripts/smoke-hook-probe.sh
out="$(env -u GATE_SDK_VERBOSE "$hook")" || { echo "smoke(hook): green hook run failed" >&2; exit 1; }
grep -qE 'pre-commit: [0-9]+ gate\(s\) passed\.' <<<"$out" || { echo "smoke(hook): green hook summary missing" >&2; exit 1; }
if grep -q ': clean' <<<"$out"; then echo "smoke(hook): green hook printed gate output" >&2; exit 1; fi

cat > scripts/smoke-hook-probe.sh <<'EOF'
#!/usr/bin/env bash
set -uo pipefail
unused_var="never read"
echo "probe"
EOF
git add scripts/smoke-hook-probe.sh
if out="$(env -u GATE_SDK_VERBOSE "$hook" 2>&1)"; then echo "smoke(hook): red hook run passed" >&2; exit 1; fi
grep -q 'pre-commit: check-shellcheck failed' <<<"$out" || { echo "smoke(hook): red hook did not name the gate" >&2; exit 1; }
grep -q 'unused_var' <<<"$out" || { echo "smoke(hook): red hook output not verbatim" >&2; exit 1; }
git reset -q -- scripts/smoke-hook-probe.sh
rm scripts/smoke-hook-probe.sh
git config --unset core.hooksPath
rm -rf "${hook%/*}"

# spec: gate-sdk/SPEC.md §measure-commit — the kit smoke's cases, over a stub registry because this
# consumer is uncommitted until every kit has installed
mq="$PWD/.tmp/measure-smoke"
rm -rf "$mq"; mkdir -p "$mq"
printf '#!/usr/bin/env bash\n# graph: couples=* dir=one valve=none tier=precommit\necho "MEASURE-PASS: clean (stub)"\n' > "$mq/check-measure-pass.sh"
printf '#!/usr/bin/env bash\n# graph: couples=* dir=one valve=none tier=precommit\necho "MEASURE-FAIL: 1 stub finding"\nexit 1\n' > "$mq/check-measure-fail.sh"
chmod +x "$mq"/check-measure-pass.sh "$mq"/check-measure-fail.sh
printf 'check-measure-pass\n' > "$mq/gates.list"
mc_run() { env -u GATE_SDK_VERBOSE GATE_SDK_GATES_DIR="$mq" bash "$SDK/bin/run-gates.sh" --measure-commit "$@"; }
mc_before="$(git status --porcelain)"
out="$(mc_run)" || { echo "smoke(measure-commit): the stub registry did not measure: $out" >&2; exit 1; }
mc_paths="$(git ls-files | wc -l | tr -d ' ')"
grep -qE "^measure-commit: [0-9]+ms median of 3 \([0-9]+ms, [0-9]+ms, [0-9]+ms\) — 1 pre-commit member\(s\) over $mc_paths tracked path\(s\), every path selected$" <<<"$out" || {
    echo "smoke(measure-commit): the figure line lost its shape or its path count ($mc_paths): $out" >&2; exit 1; }
grep -qE '^host: [a-z0-9_]+ [a-z0-9_]+, [0-9]+ logical CPU\(s\)$' <<<"$out" || { echo "smoke(measure-commit): the host line lost its shape: $out" >&2; exit 1; }
[[ "$(git status --porcelain)" == "$mc_before" ]] || { echo "smoke(measure-commit): the run moved the tree or the index" >&2; exit 1; }
printf 'check-measure-pass\ncheck-measure-fail\n' > "$mq/gates.list"
mc_rc=0; out="$(mc_run 2>&1)" || mc_rc=$?
[[ "$mc_rc" -eq 1 ]] || { echo "smoke(measure-commit): a red member exited $mc_rc, not 1: $out" >&2; exit 1; }
grep -q 'pre-commit: check-measure-fail failed' <<<"$out" || { echo "smoke(measure-commit): a red member lost the hook's failure report: $out" >&2; exit 1; }
if grep -q '^measure-commit:' <<<"$out"; then echo "smoke(measure-commit): a red run printed a figure: $out" >&2; exit 1; fi
mc_rc=0; out="$(mc_run extra 2>&1)" || mc_rc=$?
[[ "$mc_rc" -eq 2 ]] || { echo "smoke(measure-commit): an operand exited $mc_rc, not 2" >&2; exit 1; }
grep -q "unexpected operand 'extra'" <<<"$out" || { echo "smoke(measure-commit): the operand refusal did not name it: $out" >&2; exit 1; }
rm -rf "$mq"

# spec: gate-sdk/SPEC.md §port-blockers — the tokenizer rules, exercised behaviourally because the
# arm owes no fixture pair and no in-crate test reaches the front-end path: a scan that truncates at
# a here-string, or steals a case-pattern close inside a substitution, loses the trailing requirement
pb="$(mktemp -d)"
printf '%s\n' 'check-smoke-tokenizer' > "$pb/gates.list"
cat > "$pb/check-smoke-tokenizer.sh" <<'EOF'
#!/usr/bin/env bash
# graph: couples=scripts/gates.list dir=one valve=none tier=precommit
set -uo pipefail
if [[ -n "$(pb_alpha_prog)" ]]; then
    pb_bravo_prog
fi
v="$( case "$1" in a) pb_charlie_prog ;; *) pb_delta_prog ;; esac )"
read -r w <<<"$v"
for f in ./*.sh; do pb_tail_prog "$f" "$w"; done
fail_closed 0 SMOKE-TOKENIZER probe
EOF
# spec: gate-sdk/SPEC.md §The non-gate arm — the arm is reached through the front-end with an
# explicit --gates-dir, so the invocation asserted here is the one a caller actually makes
pb_run() { GATE_SDK_GATES_DIR="$pb" bash "$SDK/bin/run-gates.sh" --emit port-blockers --gates-dir "$pb" "$@"; }

out="$(pb_run)" || { echo "smoke(port-blockers): default arm exited non-zero" >&2; exit 1; }
for prog in pb_bravo_prog pb_charlie_prog pb_delta_prog pb_tail_prog; do
    grep -q "	$prog	" <<<"$out" || {
        echo "smoke(port-blockers): scan lost $prog — the tokenizer truncated: $out" >&2; exit 1; }
done
if grep -q 'pb_alpha_prog' <<<"$out"; then
    echo "smoke(port-blockers): reported a word inside [[ ]], which is not command position: $out" >&2; exit 1
fi

out="$(pb_run --group)" || { echo "smoke(port-blockers): --group exited non-zero" >&2; exit 1; }
grep -q '1 group(s) formed, 0 undecidable' <<<"$out" || {
    echo "smoke(port-blockers): --group did not key a fully-scannable member: $out" >&2; exit 1; }
grep -q 'libs=fail_closed globs=\*.sh' <<<"$out" || {
    echo "smoke(port-blockers): --group key lost a factor: $out" >&2; exit 1; }
# spec: gate-sdk/SPEC.md §port-blockers — the count is asserted exactly, against the planted declaration's own length rather than a transcribed number, because a lines=[0-9]+ shape match would pass a field counting the wrong file, which is the failure the column's whole value rests on
pb_decl_lines=$(( $(wc -l < "$pb/check-smoke-tokenizer.sh") ))
grep -Eq "check-smoke-tokenizer +lines=$pb_decl_lines +c2=" <<<"$out" || {
    echo "smoke(port-blockers): --group lost lines=$pb_decl_lines on the member row, or moved it out of the fixed-width run: $out" >&2; exit 1; }

if pb_run --nope >/dev/null 2>&1; then
    echo "smoke(port-blockers): an unrecognized argument was not refused" >&2; exit 1
fi
# spec: gate-sdk/SPEC.md §port-blockers — --help is an unrecognized argument in any position, and
# its refusal carries the usage on stderr, through the front-end a caller reaches it by
if err="$(bash "$SDK/bin/run-gates.sh" --emit port-blockers --help --group 2>&1 >/dev/null)"; then
    echo "smoke(port-blockers): --help was not refused" >&2; exit 1
fi
grep -q '^usage: --emit port-blockers' <<<"$err" || {
    echo "smoke(port-blockers): the --help refusal did not carry the usage: $err" >&2; exit 1; }
# spec: gate-sdk/SPEC.md §port-blockers — the missing-registry refusal, structurally absent from
# every in-crate test: a registry arm handed a directory with no gates.list refuses rather than
# reporting an empty battery
mkdir -p "$pb/empty"
if err="$(GATE_SDK_GATES_DIR="$pb" bash "$SDK/bin/run-gates.sh" --emit port-blockers \
    --gates-dir "$pb/empty" 2>&1 >/dev/null)"; then
    echo "smoke(port-blockers): a missing registry did not refuse" >&2; exit 1
fi
grep -q 'registry not found' <<<"$err" || {
    echo "smoke(port-blockers): missing-registry refusal did not name its cause: $err" >&2; exit 1; }
rm -rf "$pb"

# spec: gate-sdk/SPEC.md §port-blockers — the tree arm's corpus rules and its three dispositions,
# exercised behaviourally on the terms §The bin/-tool contract states; asserted as *deltas* against a
# baseline run rather than as absolute counts, because the surrounding consumer tree's own shell
# corpus is not this assertion's subject and pinning it would break on every unrelated addition
# spec: gate-sdk/SPEC.md §port-blockers — the four counts are lifted by matching the trailer's whole
# grammar, so a trailer that changed shape fails here rather than silently yielding a wrong field
pbt_counts() {
    tail -1 | sed -nE 's/^port-blockers --tree: ([0-9]+) file\(s\) scanned, ([0-9]+) declared no-port, ([0-9]+) temporarily held, ([0-9]+) owed$/\1 \2 \3 \4/p'
}
pbt_tree() { bash "$SDK/bin/run-gates.sh" --emit port-blockers --tree; }
pbt_before="$(pbt_tree | pbt_counts)"
[[ -n "$pbt_before" ]] || { echo "smoke(port-blockers): --tree trailer did not match its specified grammar" >&2; exit 1; }
read -r pbt_n0 pbt_p0 pbt_h0 pbt_o0 <<<"$pbt_before"
mkdir -p pbtree/gate-tests
cat > pbtree/plain.sh <<'EOF'
#!/usr/bin/env bash
echo plain
EOF
cat > pbtree/permanent.sh <<'EOF'
#!/usr/bin/env bash
# no-port: the adoption bootstrap runs before any binary exists
echo permanent
EOF
cat > pbtree/held.sh <<'EOF'
#!/usr/bin/env bash
# port-until: check-smoke-blocker
echo held
EOF
# spec: gate-sdk/SPEC.md §The `# graph:` manifest — the three ill-formed declarations, each of
# which must leave its file owed: a bare hold naming no work, a cause with no payload, and both
# fields at once contradicting the pair's mutual exclusion
cat > pbtree/bare.sh <<'EOF'
#!/usr/bin/env bash
# port-until:
echo bare
EOF
cat > pbtree/empty-cause.sh <<'EOF'
#!/usr/bin/env bash
# no-port:
echo empty
EOF
cat > pbtree/both.sh <<'EOF'
#!/usr/bin/env bash
# no-port: a permanent cause
# port-until: check-smoke-blocker
echo both
EOF
cp pbtree/permanent.sh pbtree/excluded.test.sh
cp pbtree/permanent.sh pbtree/gate-tests/fixture.sh
git add pbtree
pbt="$(pbt_tree)"
read -r pbt_n1 pbt_p1 pbt_h1 pbt_o1 <<<"$(pbt_counts <<<"$pbt")"

for row in "pbtree/plain.sh	owed" "pbtree/permanent.sh	no-port" \
    "pbtree/held.sh	port-until:check-smoke-blocker" "pbtree/bare.sh	owed" \
    "pbtree/empty-cause.sh	owed" "pbtree/both.sh	owed"; do
    grep -q "^$row	lines=" <<<"$pbt" || {
        echo "smoke(port-blockers): --tree missed the row '$row': $pbt" >&2; exit 1; }
done
for excluded in pbtree/excluded.test.sh pbtree/gate-tests/fixture.sh; do
    if grep -q "^$excluded	" <<<"$pbt"; then
        echo "smoke(port-blockers): --tree scanned $excluded, which its corpus rules exclude" >&2; exit 1
    fi
done
# spec: gate-sdk/SPEC.md §port-blockers — the counts are asserted as exact deltas, so a trailer that
# merely moved would not pass: six files enter the corpus, one declares no-port, one is held, four
# are owed, and the two excluded files must move nothing at all
[[ $((pbt_n1 - pbt_n0)) -eq 6 && $((pbt_p1 - pbt_p0)) -eq 1 &&
    $((pbt_h1 - pbt_h0)) -eq 1 && $((pbt_o1 - pbt_o0)) -eq 4 ]] || {
    echo "smoke(port-blockers): --tree trailer deltas wrong — scanned +$((pbt_n1 - pbt_n0)) (want 6), no-port +$((pbt_p1 - pbt_p0)) (want 1), held +$((pbt_h1 - pbt_h0)) (want 1), owed +$((pbt_o1 - pbt_o0)) (want 4)" >&2
    exit 1
}
# spec: gate-sdk/SPEC.md §port-blockers — lines= is asserted against the planted file's own length
# rather than a shape match, on the ground the --group arm's own count assertion above records
pbt_held_lines=$(($(wc -l < pbtree/held.sh)))
grep -q "^pbtree/held.sh	port-until:check-smoke-blocker	lines=$pbt_held_lines$" <<<"$pbt" || {
    echo "smoke(port-blockers): --tree row lost lines=$pbt_held_lines: $pbt" >&2; exit 1; }
git rm -rqf pbtree

# spec: gate-sdk/SPEC.md §port-blockers — the non-repository refusal, the one place this arm
# diverges from the shared corpus rule it is built on: that rule degrades to an empty corpus, and a
# silently empty one would print the completion predicate where the arm must refuse
# spec: gate-sdk/SPEC.md §run-gates — reached by invoking the binary rather than the front-end, and
# that is the finding rather than a shortcut: run-gates.sh refuses a non-repository before it execs,
# so the front-end cannot reach this branch and a leg run through it would pass on the wrong refusal
pbt_bin="$( source "$SDK/lib/gate.sh" >/dev/null 2>&1; b="$(gate_native_bin)"; gate_path_rooted "$b" || b="$PWD/$b"; printf '%s\n' "$b" )"
nogit="$(mktemp -d)"
if out="$(cd "$nogit" && "$pbt_bin" --emit-port-blockers --tree 2>&1)"; then
    echo "smoke(port-blockers): --tree did not refuse outside a repository: $out" >&2
    rm -rf "$nogit"; exit 1
fi
grep -q 'not a git repository' <<<"$out" || {
    echo "smoke(port-blockers): non-repository refusal did not name its cause: $out" >&2
    rm -rf "$nogit"; exit 1; }
if grep -q ' owed' <<<"$out"; then
    echo "smoke(port-blockers): --tree printed a count over an empty corpus: $out" >&2
    rm -rf "$nogit"; exit 1
fi
rm -rf "$nogit"

# spec: gate-sdk/SPEC.md §lib/gate.sh — the map's two readers over one file: the class token is optional, the runner reader ignores it, and the class reader refuses an unnamed target, a missing runner, an unknown class and a fourth token
rmap="$(mktemp)"
printf '%s\n' 'a-plain r1' 'a-binding r2 binding' 'a-advisory r3 advisory' 'a-unknown r4 weekly' 'a-extra r5 advisory more' 'a-bare' > "$rmap"
rclass() ( source "$SDK/lib/gate.sh" >/dev/null 2>&1; GATE_SDK_NATIVE_RUNNERS_FILE="$rmap" gate_native_runner_class "$1" )
rrunner() ( source "$SDK/lib/gate.sh" >/dev/null 2>&1; GATE_SDK_NATIVE_RUNNERS_FILE="$rmap" gate_native_runner "$1" )
for want in 'a-plain binding' 'a-binding binding' 'a-advisory advisory'; do
    read -r t c <<<"$want"
    got="$(rclass "$t")" && [ "$got" = "$c" ] || { echo "smoke(runner-class): $t read '$got', not $c" >&2; rm -f "$rmap"; exit 1; }
done
for t in a-unknown a-extra a-bare a-absent; do
    if got="$(rclass "$t")" || [ -n "$got" ]; then
        echo "smoke(runner-class): $t was not refused emitting nothing: '$got'" >&2; rm -f "$rmap"; exit 1
    fi
done
[ "$(rrunner a-advisory)" = r3 ] || { echo "smoke(runner-class): the runner reader did not ignore the class token" >&2; rm -f "$rmap"; exit 1; }
rm -f "$rmap"

# spec: gate-sdk/SPEC.md §install-gate-sdk — the arm's round trip over a scratch agent file, bound through a per-invocation knob file since an indexed knob takes no environment override
gs="$PWD/.tmp/practices-smoke"
rm -rf "$gs"; mkdir -p "$gs"
gs_out="$(mktemp -d)"
printf '# Agent file\n\nThe consumer prose outside the markers.\n' > "$gs/AGENTS.md"
cp "$gs/AGENTS.md" "$gs/AGENTS.md.pre"
gs_bin="$( source "$SDK/lib/gate.sh" >/dev/null 2>&1; gate_native_bin_spelled )"
gs_knobs() { printf 'GATE_SDK_CLAUSE_TARGETS[] = .tmp/practices-smoke/AGENTS.md\nGATE_SDK_PRACTICES_FILE = %s\n' "$1" > "$gs/gate-sdk.knobs"; }
gs_arm() { GATE_SDK_KNOB_FILE="$gs/gate-sdk.knobs" bash "$SDK/bin/run-gates.sh" --install-gate-sdk "$@"; }
gs_gate() { GATE_SDK_KNOB_FILE="$gs/gate-sdk.knobs" "$gs_bin" check-gate-sdk-clauses; }
gs_fail() { echo "smoke(install-gate-sdk): $1" >&2; rm -rf "$gs" "$gs_out"; exit 1; }
gs_knobs ""
gs_arm >/dev/null 2>&1 && rc=0 || rc=$?
[[ "$rc" -eq 2 ]] || gs_fail "an empty practices path: want exit 2, got $rc"
cmp -s "$gs/AGENTS.md" "$gs/AGENTS.md.pre" || gs_fail "an empty practices path wrote the target"
gs_knobs .tmp/practices-smoke/PRACTICES.md
gs_arm >/dev/null || gs_fail "the first install failed"
grep -qF '`.tmp/practices-smoke/PRACTICES.md`' "$gs/AGENTS.md" || gs_fail "the block does not carry the practices path"
gs_gate > "$gs/red" && rc=0 || rc=$?
[[ "$rc" -eq 1 ]] || gs_fail "an absent practices file: want exit 1, got $rc"
grep -qF ".tmp/practices-smoke/PRACTICES.md: the practices file GATE_SDK_PRACTICES_FILE names no file (set in $gs/gate-sdk.knobs)" "$gs/red" ||
    gs_fail "the red did not name the path and its knob file: $(cat "$gs/red")"
cp "$SDK/templates/practices.md" "$gs/PRACTICES.md"
gs_gate >/dev/null || gs_fail "the gate reds on an intact install whose practices file exists"
cp "$gs/AGENTS.md" "$gs/AGENTS.md.once"
gs_arm >/dev/null || gs_fail "the re-run failed"
cmp -s "$gs/AGENTS.md" "$gs/AGENTS.md.once" || gs_fail "a re-run over unchanged input changed bytes"
# spec: gate-sdk/SPEC.md §install-gate-sdk — an absolute path is rendered as written and checked as written
cp "$SDK/templates/practices.md" "$gs_out/PRACTICES.md"
gs_knobs "$gs_out/PRACTICES.md"
gs_arm >/dev/null || gs_fail "the install over an absolute path failed"
grep -qF "\`$gs_out/PRACTICES.md\`" "$gs/AGENTS.md" || gs_fail "the absolute path was not rendered as written"
gs_gate >/dev/null || gs_fail "the gate reds on an absolute practices path that exists"
# spec: gate-sdk/SPEC.md §The adopt-arm contract — a trim declared inside the block is carried by the re-run and reads green
trim='<!-- gate-sdk-clause-trim: the smoke declines this clause here -->'
awk -v t="$trim" '/^<!-- gate-sdk:practices:begin -->$/{print; print t; skip=1; next} /^<!-- gate-sdk:practices:end -->$/{skip=0} !skip' \
    "$gs/AGENTS.md" > "$gs/trimmed" && mv "$gs/trimmed" "$gs/AGENTS.md"
gs_arm >/dev/null || gs_fail "the re-run over a trim failed"
grep -qxF "$trim" "$gs/AGENTS.md" || gs_fail "the re-run dropped the declared trim"
gs_gate >/dev/null || gs_fail "the gate reds on a trimmed install"
# spec: gate-sdk/SPEC.md §The adopt-arm contract — a removal renders nothing, so the emptied path refuses the install and not the removal
gs_knobs ""
gs_arm --remove >/dev/null || gs_fail "the removal under an empty practices path failed"
cmp -s "$gs/AGENTS.md" "$gs/AGENTS.md.pre" || gs_fail "the removal did not restore the pre-install bytes"
rm -rf "$gs" "$gs_out"

# spec: gate-sdk/SPEC.md §The lexicon — a consumer reads the vendored kits' lexicon as a tool lexicon beside its own: the overlap emitter names the term both define, and the tree scan stays clean, a tool row in another context being no collision
lx="$PWD/.tmp/lexicon-smoke"
rm -rf "$lx"; mkdir -p "$lx/gate-sdk/templates"
lx_fail() { echo "smoke(lexicon): $1" >&2; rm -rf "$lx"; exit 1; }
git -C "$lx" init -q
cp "$SDK/templates/lexicon.list" "$lx/gate-sdk/templates/lexicon.list"
printf 'gate\tfencing\tA hinged barrier in a fence.\twicket\n' > "$lx/own.lexicon.list"
printf '# nothing banned\n' > "$lx/empty.list"
git -C "$lx" add gate-sdk/templates/lexicon.list own.lexicon.list empty.list
lx_bin="$( source "$SDK/lib/gate.sh" >/dev/null 2>&1; b="$(gate_native_bin)"; gate_path_rooted "$b" || b="$PWD/$b"; printf '%s\n' "$b" )"
lx_run() ( cd "$lx" && GATE_SDK_MSG_PATTERN_FILES=empty.list GATE_SDK_LEXICONS=own.lexicon.list \
    GATE_SDK_TOOL_LEXICONS=gate-sdk/templates/lexicon.list "$lx_bin" "$@" 2>&1 )
out="$(lx_run --emit-term-overlap)" || lx_fail "the overlap emitter failed: $out"
grep -q "^gate	fencing: A hinged barrier in a fence\.	checkwright: " <<<"$out" || lx_fail "the shared term was not named: $out"
[ "$(grep -c . <<<"$out")" -eq 1 ] || lx_fail "the overlap named more than the shared term: $out"
out="$(lx_run check-tree-terms)" || lx_fail "the tree scan reds over the two lexicons: $out"
grep -qF '; 2 lexicon(s) read' <<<"$out" || lx_fail "the clean line did not name the lexicons: $out"
# spec: gate-sdk/SPEC.md §The lexicon — a rollout's count: the retired name spelled as a word prints one row, the one joined by `_` none, and an exempt path none
printf 'the wicket swings\nthe item_wicket stays\n' > "$lx/note.txt"
git -C "$lx" add note.txt
out="$(lx_run --emit-term-retired)" || lx_fail "the retired-name emitter failed: $out"
[ "$out" = "note.txt:1:wicket" ] || lx_fail "the retired-name rows are not the one word hit: $out"
out="$(GATE_SDK_LEXICON_EXEMPT=note.txt lx_run --emit-term-retired)" || lx_fail "the retired-name emitter failed under the exempt knob: $out"
[ -z "$out" ] || lx_fail "an exempt path printed a retired-name row: $out"
rm -rf "$lx"

# spec: gate-sdk/SPEC.md §Consumer smoke — the leg's last act: its graph artifact describes every vendored kit root, the tree the battery reads, so it is regenerated outside this leg's narrowing once the narrowed hook exercise above is done
env -u GATE_SDK_KIT_DIRS bash "$SDK/bin/run-gates.sh" --emit graph > scripts/CHECK-GRAPH.html
