#!/usr/bin/env bash
# spec: canon-kit/SPEC.md §check-scaffold-marker — the file findings and passes against a real merge
# base, the no-lookup refusal and a failing item command: what a case dir, holding no base of its own
# and no exit-2 spelling, cannot reach
#
# Run by the --run-gate-tests arm (any <tests-dir>/*.test.sh; must exit 0).
set -uo pipefail
source "$(dirname "${BASH_SOURCE[0]}")/../../gate-sdk/lib/test-hermetic.sh"

DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
SANDBOX="$(mktemp -d)"
trap 'rm -rf "$SANDBOX"' EXIT

fails=0

# The item command prints items.txt; the lookup answers by the slug's prefix.
printf 'cat "%s/items.txt"\n' "$SANDBOX" >"$SANDBOX/items.sh"
printf 'exit 5\n' >"$SANDBOX/fail.sh"
cat >"$SANDBOX/lookup.sh" <<'EOF'
case "$1" in
    scaf-*) printf 'live once\n' ;;
    reuse-*) printf 'live reusable\n' ;;
    done-*) printf 'closed once\n' ;;
    *) printf 'unknown\n' ;;
esac
EOF
knobs() {  # $1 = knob file name, $2.. = its lines
    local f="$SANDBOX/$1"; shift
    printf '%s\n' "$@" >"$f"
}
knobs cmd.knobs "CANON_KIT_SCAFFOLD_ITEM_CMD[] = bash" "CANON_KIT_SCAFFOLD_ITEM_CMD[] = $SANDBOX/items.sh" \
    "CANON_KIT_TASK_LOOKUP_CMD[] = bash" "CANON_KIT_TASK_LOOKUP_CMD[] = $SANDBOX/lookup.sh"
knobs nolookup.knobs "CANON_KIT_SCAFFOLD_ITEM_CMD[] = bash" "CANON_KIT_SCAFFOLD_ITEM_CMD[] = $SANDBOX/items.sh"
knobs fail.knobs "CANON_KIT_SCAFFOLD_ITEM_CMD[] = bash" "CANON_KIT_SCAFFOLD_ITEM_CMD[] = $SANDBOX/fail.sh" \
    "CANON_KIT_TASK_LOOKUP_CMD[] = bash" "CANON_KIT_TASK_LOOKUP_CMD[] = $SANDBOX/lookup.sh"

# A repository on main holding an old marker and plain sources, a topic branch checked out over it.
R="$SANDBOX/repo"
mkdir -p "$R"
git -C "$R" init -q -b main
printf '#!/usr/bin/env bash\n# TODO(task: scaf-a) the earlier work\necho old\n' >"$R/old.sh"
printf '#!/usr/bin/env bash\necho plain\n' >"$R/plain.sh"
printf '#!/usr/bin/env bash\necho gone\n' >"$R/gone.sh"
printf 'data\n' >"$R/data.txt"
git -C "$R" add .
git -C "$R" -c user.name=t -c user.email=t@e.invalid commit -qm base
git -C "$R" checkout -qb topic

reset() {  # the topic tree back at the base
    git -C "$R" reset -q --hard main
    git -C "$R" clean -qfd
}

check_case() {  # $1=label  $2=want-rc  $3=want-substring  $4=items (one per line)  $5=knob file
    local label="$1" want="$2" sub="$3"
    printf '%b' "$4" >"$SANDBOX/items.txt"
    git -C "$R" add -A
    local out rc
    out="$(cd "$R" && gate_env "CANON_KIT_KNOB_FILE=$SANDBOX/$5" && gate_run check-scaffold-marker "$DIR/checks" 2>&1)"
    rc=$?
    if [[ "$rc" -ne "$want" ]]; then
        echo "  FAIL [$label]: want exit $want, got $rc -- $out"; fails=$((fails + 1)); return
    fi
    if ! grep -qF -- "$sub" <<<"$out"; then
        echo "  FAIL [$label]: exit $rc OK but output lacks '$sub':"; printf '    %s\n' "$out"
        fails=$((fails + 1))
    fi
}

# --- findings
reset
printf 'echo new\n' >"$R/new.sh"
check_case "added-file-no-marker" 1 "new.sh: adds 1 line(s) for once item scaf-a and binds none — mark one with TODO(task: scaf-a)" 'scaf-a\n' cmd.knobs
reset
printf 'echo more\n' >>"$R/old.sh"
check_case "edited-file-old-marker-only" 1 "old.sh: adds 1 line(s) for once item scaf-a and binds none" 'scaf-a\n' cmd.knobs
reset
check_case "unknown-item-is-unresolved" 1 "ghost-a is unresolved" 'ghost-a\n' cmd.knobs
reset
printf '# TODO(task: scaf-a) one\necho new\n' >"$R/new.sh"
check_case "two-items-each-need-a-marker" 1 "new.sh: adds 2 line(s) for once item scaf-b and binds none" 'scaf-a\nscaf-b\n' cmd.knobs

# --- passes
reset
printf '# TODO(task: scaf-a) the new work\necho new\n' >"$R/new.sh"
check_case "added-file-binds" 0 "SCAFFOLD-MARKER: clean (1 governed source(s) adding lines since" 'scaf-a\n' cmd.knobs
reset
printf '# TODO(task: scaf-a) more\necho more\n' >>"$R/plain.sh"
check_case "edited-file-binds-on-an-added-line" 0 "bind every once item: scaf-a" 'scaf-a\n' cmd.knobs
reset
git -C "$R" rm -q gone.sh
check_case "deleted-file-adds-nothing" 0 "clean (0 governed source(s)" 'scaf-a\n' cmd.knobs
reset
printf 'more data\n' >>"$R/data.txt"
check_case "off-surface-file-unread" 0 "clean (0 governed source(s)" 'scaf-a\n' cmd.knobs
reset
printf 'echo new\n' >"$R/new.sh"
check_case "no-item-named" 0 "named no item — the change serves none" '\n\n' cmd.knobs
check_case "reusable-item-arms-nothing" 0 "no item CANON_KIT_SCAFFOLD_ITEM_CMD names is live once (reuse-a)" 'reuse-a\n' cmd.knobs
check_case "closed-item-arms-nothing" 0 "is live once (done-a)" 'done-a\n' cmd.knobs

# --- refusals and failures
check_case "item-cmd-without-lookup-refuses" 2 "CANON_KIT_SCAFFOLD_ITEM_CMD is set and CANON_KIT_TASK_LOOKUP_CMD is empty" 'scaf-a\n' nolookup.knobs
check_case "item-cmd-non-zero-exit" 3 "the item command exited 5" 'scaf-a\n' fail.knobs
check_case "item-line-off-the-grammar" 3 "not a slug" 'Scaf A\n' cmd.knobs

if [[ "$fails" -gt 0 ]]; then
    echo "check-scaffold-marker.test.sh: $fails case(s) failed"
    exit 1
fi
echo "check-scaffold-marker.test.sh: clean (unmarked addition, pre-range marker, unknown item and a second item red; a marked addition or edit, a deletion, an off-surface file, no item, a reusable and a closed item pass; the no-lookup refusal, a failing item command and an off-grammar line)"
exit 0
