#!/usr/bin/env bash
# spec: gate-sdk/SPEC.md §Consumer smoke — evidence-kit consumer-smoke install (README.md §Install)
# cwd = scratch-consumer root; SMOKE_KIT_ROOT = the vendored evidence-kit copy.
# no-port: gate-sdk/SPEC.md §Consumer smoke, The port disposition — legs 2 and 3.
set -euo pipefail
: "${SMOKE_KIT_ROOT:?run via --run-consumer-smoke on the gate binary}"
SDK="$SMOKE_KIT_ROOT/../gate-sdk"   # the vendored gate-sdk beside this kit

cat >> scripts/gates.list <<'EOF'
# evidence-kit
check-evidence-baseline
check-evidence-manifest
check-test-control
# spec: gate-sdk/SPEC.md §check-gate-substrate-parity — assertion I's own declaration grammar,
# a sibling of the `# smoke-unregistered:` line below on a second roster (§The install disposition)
# unregistered: check-battery-roster — its subject is the configured runner doc's battery-roster block vs EVIDENCE_KIT_SUITES; the scratch consumer vendors no root README carrying that block
# unregistered: check-producer-liveness — this consumer's own gates suite is the battery --run-validate itself invokes, so a registered liveness gate would red every validate run against its own lock
EOF

# smoke-unregistered: check-producer-liveness — entry-preflight only, never gates.list-registered: its subject is a producer-in-flight transition, not tree state, and a consumer battery that includes itself (this repo's does) would red every run against the lock run-validate just claimed (evidence-kit/SPEC.md §check-producer-liveness)

mkdir -p .workflow
[[ -f .workflow/validate-baseline.txt ]] \
    || printf '# contract: evidence-kit/SPEC.md §Baseline manifest — held-constant validate baseline: <suite> <scenario> <status> [<slug> [reproduces-at=<rev>]]\n' > .workflow/validate-baseline.txt
[[ -f .workflow/validate-evidence.txt ]] \
    || printf '# contract: evidence-manifest v2\n' > .workflow/validate-evidence.txt

bash "$SDK/bin/run-gates.sh" --emit graph > scripts/CHECK-GRAPH.html

# spec: evidence-kit/SPEC.md §bin/run-validate.sh — exercise the validate spine end-to-end (advisory tool, no fixture pair): a one-suite exit-code run appends a clean evidence line.
es="$PWD/.tmp/run-validate-smoke"
rm -rf "$es"; mkdir -p "$es/.workflow" "$es/scripts" "$es/.tmp"
printf '# baseline\ngreen green pass\nuntouched_tree untouched_tree pass\nmulti a pass\nmulti b pass\n' > "$es/.workflow/validate-baseline.txt"
printf '# contract: evidence-manifest v2\n' > "$es/.workflow/validate-evidence.txt"
printf '#!/usr/bin/env bash\nprintf "a pass\\nb pass\\n"\n' > "$es/scripts/multi-parser.sh"
# spec: evidence-kit/SPEC.md §Evidence manifest — a suite standing in for one whose precondition is a clean worktree: it reds if the manifest already carries a data line at its turn, which is what an earlier suite's row means. Second in the roster on purpose — first, it would pass under either writer
printf '#!/usr/bin/env bash\ngrep -qEv "^[[:space:]]*(#|$)" .workflow/validate-evidence.txt \\\n    && { echo "the spine wrote the tracked manifest before this suite ran" >&2; exit 1; }\nexit 0\n' \
    > "$es/scripts/untouched-tree.sh"
cat > "$es/scripts/evidence-config.knobs" <<'EOF'
EVIDENCE_KIT_SUITES[] = green
EVIDENCE_KIT_SUITES[] = untouched_tree
EVIDENCE_KIT_SUITES[] = multi
EVIDENCE_KIT_RUN_ID = smoke
EVIDENCE_KIT_RUN_green = true
EVIDENCE_KIT_RUN_untouched_tree = bash scripts/untouched-tree.sh
EVIDENCE_KIT_RUN_multi = true
EVIDENCE_KIT_PARSER_multi = bash scripts/multi-parser.sh
EOF
# spec: evidence-kit/SPEC.md §bin/run-validate.sh — the spine is the `--run-validate` arm, reached through the front end, so this scratch tree becomes its own git toplevel (the front end refuses outside a repository and resolves every relative knob against the toplevel it lands on) and the binary this consumer was given crosses absolute, its repo-relative default naming nothing inside the new toplevel.
( cd "$es" && git init -q . ) >/dev/null 2>&1
spine_bin="$PWD/$( ( source "$SDK/lib/gate.sh"; gate_native_bin ) )"
( cd "$es" && GATE_SDK_GATES_DIR=scripts GATE_SDK_NATIVE_BIN="$spine_bin" \
    bash "$SDK/bin/run-gates.sh" --run-validate >/dev/null )
grep -qE '^smoke green sha256=[0-9a-f]{64} pass=1 fail=0 ignore=0 verdict=clean ' \
    "$es/.workflow/validate-evidence.txt" \
    || { echo "smoke(run-validate): clean evidence line not appended" >&2; exit 1; }
# spec: evidence-kit/SPEC.md §Layout and configuration — the per-suite parser override reaches the spine: 'multi' counts its two scenarios while its sibling stays on the global exit-code adapter (one scenario, asserted above)
grep -qE '^smoke multi sha256=[0-9a-f]{64} pass=2 fail=0 ignore=0 verdict=clean ' \
    "$es/.workflow/validate-evidence.txt" \
    || { echo "smoke(run-validate): per-suite parser override did not reach the spine" >&2; exit 1; }
# spec: evidence-kit/SPEC.md §Evidence manifest — the single fold, asserted from the suite's own vantage rather than from the finished file: a spine writing per suite reddens this one, so its clean row is the property
grep -qE '^smoke untouched_tree sha256=[0-9a-f]{64} pass=1 fail=0 ignore=0 verdict=clean ' \
    "$es/.workflow/validate-evidence.txt" \
    || { echo "smoke(run-validate): the spine wrote the manifest before the roster finished" >&2; exit 1; }
# spec: evidence-kit/SPEC.md §Evidence manifest — the rows land in configured-suite order, so a repeat run relocates nothing
diff <(grep -v '^#' "$es/.workflow/validate-evidence.txt" | awk '{print $2}') \
     <(printf 'green\nuntouched_tree\nmulti\n') >/dev/null \
    || { echo "smoke(run-validate): the folded rows are not in configured-suite order" >&2; exit 1; }
rm -rf "$es"

# spec: evidence-kit/SPEC.md §bin/run-validate.sh — The Statement: a run on a committed tree writes one Statement, which the verify arm judges clean against that tree, fetched through the command knob, and which the import arm records as an origin=imported line once selected.
es="$PWD/.tmp/statement-smoke"
rm -rf "$es"; mkdir -p "$es/.workflow" "$es/scripts" "$es/.tmp"
printf '# baseline\ngreen green pass\n' > "$es/.workflow/validate-baseline.txt"
printf '# contract: evidence-manifest v2\n' > "$es/.workflow/validate-evidence.txt"
cat > "$es/scripts/evidence-config.knobs" <<'EOF'
EVIDENCE_KIT_SUITES[] = green
EVIDENCE_KIT_RUN_ID = smoke
EVIDENCE_KIT_RUN_green = true
EVIDENCE_KIT_STATEMENT_FILE = .tmp/statement.json
EVIDENCE_KIT_STATEMENT_CMD[] = cat
EVIDENCE_KIT_STATEMENT_CMD[] = .tmp/statement.json
EOF
printf '.tmp/\n' > "$es/.gitignore"
( cd "$es" && git init -q . && git add -A && git -c user.name=smoke -c user.email=smoke@example.invalid commit -q -m base ) >/dev/null 2>&1
_es() { ( cd "$es" && GATE_SDK_GATES_DIR=scripts GATE_SDK_NATIVE_BIN="$spine_bin" bash "$SDK/bin/run-gates.sh" "$@" ); }
_es --run-validate >/dev/null \
    || { echo "smoke(statement): the run did not exit 0" >&2; exit 1; }
grep -q '"predicateType":"https://checkwright.dev/gate-run/v1"' "$es/.tmp/statement.json" \
    || { echo "smoke(statement): no gate-run Statement written" >&2; exit 1; }
out="$(_es --verify-gate-run .tmp/statement.json)" && [[ "$out" == *"clean"*"ahead=0"* ]] \
    || { echo "smoke(statement): the verify arm did not judge the run's own Statement clean: $out" >&2; exit 1; }
out="$(_es --verify-gate-run)" && [[ "$out" == *"clean"* ]] \
    || { echo "smoke(statement): the verify arm did not read the Statement through EVIDENCE_KIT_STATEMENT_CMD: $out" >&2; exit 1; }
# spec: evidence-kit/SPEC.md §verify-gate-run — check 6, the installed adopter's merge predicate: a run of HEAD with every suite clean holds both requirement words
out="$(EVIDENCE_KIT_VERIFY_REQUIRE="head verdict" _es --verify-gate-run .tmp/statement.json)" && [[ "$out" == *"clean"*"ahead=0"* ]] \
    || { echo "smoke(statement): the merge predicate did not hold on a run of HEAD with every suite clean: $out" >&2; exit 1; }
rc=0; _es --import-gate-run .tmp/statement.json >/dev/null 2>&1 || rc=$?
[[ "$rc" -eq 2 ]] || { echo "smoke(statement): an import ran under the default refuse (rc=$rc)" >&2; exit 1; }
printf 'EVIDENCE_KIT_IMPORTED_RUNS = accept\n' >> "$es/scripts/evidence-config.knobs"
_es --import-gate-run .tmp/statement.json >/dev/null \
    || { echo "smoke(statement): the import arm did not record a verified Statement" >&2; exit 1; }
grep -qE '^smoke green sha256=[0-9a-f]{64} .* origin=imported$' "$es/.workflow/validate-evidence.txt" \
    || { echo "smoke(statement): no origin=imported line recorded" >&2; exit 1; }
# spec: evidence-kit/SPEC.md §bin/run-validate.sh — Storing Statements in git notes: with no Statement file and the pair bound, a run stores the note on its subject and the verify arm reads it clean through the read knob
cat > "$es/scripts/evidence-config.knobs" <<'EOF'
EVIDENCE_KIT_SUITES[] = green
EVIDENCE_KIT_RUN_ID = smoke
EVIDENCE_KIT_RUN_green = true
EVIDENCE_KIT_STATEMENT_WRITE_CMD[] = git
EVIDENCE_KIT_STATEMENT_WRITE_CMD[] = notes
EVIDENCE_KIT_STATEMENT_WRITE_CMD[] = --ref=gate-run
EVIDENCE_KIT_STATEMENT_WRITE_CMD[] = add
EVIDENCE_KIT_STATEMENT_WRITE_CMD[] = -f
EVIDENCE_KIT_STATEMENT_WRITE_CMD[] = -F
EVIDENCE_KIT_STATEMENT_WRITE_CMD[] = -
EVIDENCE_KIT_STATEMENT_CMD[] = git
EVIDENCE_KIT_STATEMENT_CMD[] = notes
EVIDENCE_KIT_STATEMENT_CMD[] = --ref=gate-run
EVIDENCE_KIT_STATEMENT_CMD[] = show
EVIDENCE_KIT_STATEMENT_CMD[] = HEAD
EOF
git -C "$es" config user.name smoke && git -C "$es" config user.email smoke@example.invalid
( cd "$es" && git add -A && git commit -q -m notes ) >/dev/null 2>&1
rm -f "$es/.tmp/statement.json"
out="$(_es --run-validate)" && [[ "$out" == *"Statement stored by EVIDENCE_KIT_STATEMENT_WRITE_CMD"* && ! -e "$es/.tmp/statement.json" ]] \
    || { echo "smoke(statement): the run did not store its Statement as a git note: $out" >&2; exit 1; }
out="$(_es --verify-gate-run)" && [[ "$out" == *"clean"*"ahead=0"* ]] \
    || { echo "smoke(statement): the verify arm did not read the stored note clean: $out" >&2; exit 1; }
rm -rf "$es"

# spec: evidence-kit/SPEC.md §bin/run-validate.sh — the reuse read end to end: a run, a commit touching only an ignored path, then a second run that reuses the suite and leaves the manifest byte-identical; under a declared reach, an edit outside it reuses and one inside it reruns
es="$PWD/.tmp/reuse-smoke"
rm -rf "$es"; mkdir -p "$es/.workflow" "$es/scripts" "$es/.tmp" "$es/src"
printf 'a\n' > "$es/src/a.txt"
printf '# baseline\ngreen green pass\n' > "$es/.workflow/validate-baseline.txt"
printf '# contract: evidence-manifest v2\n' > "$es/.workflow/validate-evidence.txt"
cat > "$es/scripts/evidence-config.knobs" <<'EOF'
EVIDENCE_KIT_SUITES[] = green
EVIDENCE_KIT_RUN_ID = smoke
EVIDENCE_KIT_RUN_green = true
EVIDENCE_KIT_REUSE_SUITES[] = green
EVIDENCE_KIT_REUSE_IGNORE[] = .workflow/
EOF
printf '.tmp/\n' > "$es/.gitignore"
( cd "$es" && git init -q . && git config user.name smoke && git config user.email smoke@example.invalid \
    && git add -A && git commit -q -m base ) >/dev/null 2>&1
_es --run-validate >/dev/null \
    || { echo "smoke(reuse): the first run did not exit 0" >&2; exit 1; }
( cd "$es" && git commit -q -am evidence ) >/dev/null 2>&1
cp "$es/.workflow/validate-evidence.txt" "$es/.tmp/manifest.before"
out="$(_es --run-validate 2>&1)" && [[ "$out" == *"green reused — clean at "*"every suite reused"* ]] \
    || { echo "smoke(reuse): the second run did not reuse the suite: $out" >&2; exit 1; }
cmp -s "$es/.tmp/manifest.before" "$es/.workflow/validate-evidence.txt" \
    || { echo "smoke(reuse): a run reusing every suite rewrote the manifest" >&2; exit 1; }
printf 'EVIDENCE_KIT_REUSE_REACH_green = src/\n' >> "$es/scripts/evidence-config.knobs"
( cd "$es" && git commit -q -am reach ) >/dev/null 2>&1
out="$(_es --run-validate 2>&1)" && [[ "$out" == *"green reused — clean at "*"over EVIDENCE_KIT_REUSE_REACH_green"* ]] \
    || { echo "smoke(reuse): an edit outside the declared reach did not reuse the suite: $out" >&2; exit 1; }
printf 'b\n' > "$es/src/a.txt"
( cd "$es" && git commit -q -am inside ) >/dev/null 2>&1
out="$(_es --run-validate 2>&1)" && [[ "$out" != *"green reused"* ]] \
    || { echo "smoke(reuse): an edit inside the declared reach did not rerun the suite: $out" >&2; exit 1; }
rm -rf "$es"

# spec: evidence-kit/SPEC.md §Test controls — Surviving mutants end to end: a scripted command handed the since commit prints one survivor (exit 1), nothing but stderr narration it never parses (exit 0), then exits 1 (a failed run); each run supersedes the key's mutation line, and a set command with no since commit refuses
es="$PWD/.tmp/mutation-smoke"
rm -rf "$es"; mkdir -p "$es/.workflow" "$es/scripts" "$es/.tmp"
printf '# baseline\ngreen green pass\n' > "$es/.workflow/validate-baseline.txt"
printf '# contract: evidence-manifest v2\n' > "$es/.workflow/validate-evidence.txt"
printf '#!/usr/bin/env bash\n[ -n "$1" ] || exit 9\ncase "$(cat .tmp/mut-mode)" in\n  survive) printf "\\nsrc/a.rs:3: replaced + with -\\n" ;;\n  clean) printf "mutating 1 line\\n" >&2 ;;\n  fail) exit 1 ;;\nesac\n' > "$es/scripts/mutate.sh"
cat > "$es/scripts/evidence-config.knobs" <<'EOF'
EVIDENCE_KIT_SUITES[] = green
EVIDENCE_KIT_RUN_ID = smoke
EVIDENCE_KIT_RUN_green = true
EVIDENCE_KIT_MUTATION_CMD[] = bash
EVIDENCE_KIT_MUTATION_CMD[] = scripts/mutate.sh
EOF
printf '.tmp/\n' > "$es/.gitignore"
( cd "$es" && git init -q . && git config user.name smoke && git config user.email smoke@example.invalid \
    && git add -A && git commit -q -m base ) >/dev/null 2>&1
rc=0; out="$(_es --run-validate 2>&1)" || rc=$?
[[ "$rc" -eq 2 && "$out" == *"EVIDENCE_KIT_CONTROL_SINCE"* ]] \
    || { echo "smoke(mutation): a set command with no since commit did not refuse at 2 (rc=$rc): $out" >&2; exit 1; }
printf 'EVIDENCE_KIT_CONTROL_SINCE = HEAD\n' >> "$es/scripts/evidence-config.knobs"
printf 'survive\n' > "$es/.tmp/mut-mode"
rc=0; out="$(_es --run-validate 2>&1)" || rc=$?
[[ "$rc" -eq 1 && "$out" == *"missing control: src/a.rs:3: replaced + with -"* ]] \
    && grep -qE '^smoke - mutation=survivors survivors=1 [0-9-]{10} commit=[0-9a-f]{40,64} cmd=[0-9a-f]{64}$' "$es/.workflow/validate-evidence.txt" \
    || { echo "smoke(mutation): a survivor did not fail the run with its missing-control line (rc=$rc): $out" >&2; exit 1; }
printf 'clean\n' > "$es/.tmp/mut-mode"
_es --run-validate >/dev/null \
    && [[ "$(grep -c ' mutation=' "$es/.workflow/validate-evidence.txt")" -eq 1 ]] \
    && grep -q '^smoke - mutation=clean survivors=0 ' "$es/.workflow/validate-evidence.txt" \
    || { echo "smoke(mutation): no survivor did not record one clean mutation line at exit 0" >&2; exit 1; }
printf 'fail\n' > "$es/.tmp/mut-mode"
rc=0; _es --run-validate >/dev/null 2>&1 || rc=$?
[[ "$rc" -eq 1 ]] && grep -q '^smoke - mutation=failed survivors=- ' "$es/.workflow/validate-evidence.txt" \
    || { echo "smoke(mutation): a failing command did not record mutation=failed at exit 1 (rc=$rc)" >&2; exit 1; }
rm -rf "$es"
