#!/usr/bin/env bash
# spec: gate-sdk/SPEC.md §check-gate-exemption-tasks — the scope rule's other half, which the
# good/bad pair structurally cannot express: the pair runs in a case dir carrying no crate source,
# so every case there is the adopter reading. This stands the AUTHORING tree up — a sandbox whose
# crate path holds tracked source — and asserts that a kit-shipped declaration's stale disposition
# is a violation there, on both arms. Without this, the loosening the adopter cases prove would be
# indistinguishable from the gate having stopped asserting kit declarations altogether. The task
# lookup command's cases follow: a stub, its failures and its spawn log, which the pair cannot spell.
set -uo pipefail
source "$(dirname "${BASH_SOURCE[0]}")/../lib/test-hermetic.sh"

DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"   # gate-sdk/

fails=0
sb="$(mktemp -d)"
trap 'rm -rf "$sb"' EXIT

mkdir -p "$sb/scripts" "$sb/kitroot/checks" "$sb/native/src"
cat > "$sb/TASK-QUEUE.md" <<'EOF'
# TASK-QUEUE — synthetic queue

## New Features

### a-live-task

the only slug this queue carries.

## Done

- retired-task
EOF
cat > "$sb/kitroot/checks/check-vendored.sh" <<'EOF'
#!/usr/bin/env bash
# graph: couples=docs/*.md dir=one valve=none tier=precommit
# port-until: retired-task
# exception-list: surfaces excused
EXEMPT=(
    "kit-surface"   # until: retired-task
)
EOF

run() { ( cd "$sb" && gate_run check-gate-exemption-tasks "$DIR/checks" TASK-QUEUE.md scripts kitroot/checks 2>&1 ); }

# --- adopter reading: no crate source, so the kit-shipped declaration is out of scope ---
out="$(run)"; rc=$?
if [[ "$rc" -ne 0 ]]; then
    echo "  FAIL [adopter-clean]: want exit 0, got $rc -- $out"; fails=$((fails + 1))
elif ! grep -qF '1 kit-shipped declaration(s) out of scope' <<<"$out"; then
    echo "  FAIL [adopter-counted]: the skip is not reported, so it is indistinguishable from an empty corpus: $out"
    fails=$((fails + 1))
fi

# --- authoring reading: the crate's tracked source is here, so the same declaration is asserted ---
git -C "$sb" init -q
git -C "$sb" config user.email t@example.invalid
git -C "$sb" config user.name t
printf 'fn main() {}\n' > "$sb/native/src/main.rs"
git -C "$sb" add native/src/main.rs
out="$(run)"; rc=$?
if [[ "$rc" -ne 1 ]]; then
    echo "  FAIL [authoring-reds]: want exit 1, got $rc -- $out"; fails=$((fails + 1))
else
    for want in '# port-until: retired-task does not resolve' '# until: retired-task does not resolve'; do
        grep -qF -- "$want" <<<"$out" \
            || { echo "  FAIL [authoring-arms]: output lacks '$want': $out"; fails=$((fails + 1)); }
    done
fi

# --- untracked crate source is not authorship: a build artifact under the crate path is not source ---
git -C "$sb" rm -q --cached native/src/main.rs
out="$(run)"; rc=$?
[[ "$rc" -eq 0 ]] \
    || { echo "  FAIL [untracked-crate-is-not-authorship]: want exit 0, got $rc -- $out"; fails=$((fails + 1)); }

# --- the task lookup command: no queue file, a stub answering by its last argument and logging each
# --- spawn, and each annotation driven through it
lk="$sb/lookup"
mkdir -p "$lk/scripts"
cat > "$lk/lookup.sh" <<'EOS'
printf '%s\n' "$1" >>spawns.log
case "$1" in
    live-*) printf 'live once\n' ;;
    closed-*) printf 'closed reusable\r\n' ;;
    fail-*) printf 'live once\n'; exit 4 ;;
    slow-*) sleep 30 ;;
    none-*) : ;;
    *) printf 'unknown\n' ;;
esac
EOS
CMD_KNOBS=('GATE_SDK_TASK_LOOKUP_CMD[] = bash' 'GATE_SDK_TASK_LOOKUP_CMD[] = lookup.sh')
printf '%s\n' "${CMD_KNOBS[@]}" > "$lk/cmd.knobs"
printf '%s\n' "${CMD_KNOBS[@]}" 'GATE_SDK_TASK_LOOKUP_TIMEOUT = 1' > "$lk/slow.knobs"
printf '%s\n' "${CMD_KNOBS[@]}" 'GATE_SDK_TASK_LOOKUP_TIMEOUT = 0' > "$lk/zero.knobs"
printf '%s\n' 'GATE_SDK_TASK_LOOKUP_CMD[] = checkwright-no-such-lookup' > "$lk/absent.knobs"

annotate() {  # $1=until|port-until|exception|task|none  $2..=slugs, one annotation each
    local kind="$1" s; shift
    rm -f "$lk/scripts/"*.sh "$lk/scripts/"*.gate "$lk/spawns.log"
    : > "$lk/canon.knobs"
    case "$kind" in
        until)
            { printf '#!/usr/bin/env bash\n# exception-list: surfaces excused\nEXEMPT=(\n'
              for s in "$@"; do printf '    "x"   # until: %s\n' "$s"; done; printf ')\n'; } > "$lk/scripts/check-a.sh" ;;
        port-until)
            for s in "$@"; do printf '#!/usr/bin/env bash\n# port-until: %s\n' "$s" > "$lk/scripts/check-$s.sh"; done ;;
        exception)
            { printf '# graph: couples=docs/*.md dir=one valve=none tier=precommit\n'
              for s in "$@"; do printf '# exception: docs/a.md # until: %s\n' "$s"; done; } > "$lk/scripts/check-d.gate" ;;
        task)
            for s in "$@"; do printf 'CANON_KIT_MDREF_EXCLUDE[] = docs/*.md task:%s\n' "$s"; done > "$lk/canon.knobs" ;;
    esac
}
n=3
lookup_case() {  # $1=label  $2=want-rc  $3=want-substring  $4=knob file
    local out rc
    n=$((n + 1))
    out="$(cd "$lk" && gate_env GATE_SDK_KNOB_FILE="$lk/$4" CANON_KIT_KNOB_FILE="$lk/canon.knobs" \
        && gate_run check-gate-exemption-tasks "$DIR/checks" TASK-QUEUE.md scripts 2>&1)"; rc=$?
    if [[ "$rc" -ne "$2" ]] || ! grep -qF -- "$3" <<<"$out"; then
        echo "  FAIL [$1]: want exit $2 with '$3', got $rc -- $out"; fails=$((fails + 1))
    fi
    if [[ "$2" -eq 3 ]] && grep -qF 'does not resolve' <<<"$out"; then
        echo "  FAIL [$1]: a failed lookup printed a finding: $out"; fails=$((fails + 1))
    fi
}
spawned() {  # $1=label  $2=want spawn count
    local got=0
    [[ ! -f "$lk/spawns.log" ]] || got="$(grep -c . "$lk/spawns.log")"
    [[ "$got" -eq "$2" ]] || { echo "  FAIL [$1]: want $2 spawn(s), got $got"; fails=$((fails + 1)); }
}
BY='by GATE_SDK_TASK_LOOKUP_CMD (bash))'
for kind in until port-until exception task; do
    annotate "$kind" live-a
    lookup_case "$kind-live" 0 "resolved through GATE_SDK_TASK_LOOKUP_CMD (bash)" cmd.knobs
    annotate "$kind" closed-a
    lookup_case "$kind-closed" 1 "closed-a does not resolve to a live task (closed $BY" cmd.knobs
    annotate "$kind" ghost-a
    lookup_case "$kind-unknown" 1 "ghost-a does not resolve to a live task (unknown $BY" cmd.knobs
done
# --- a failing lookup follows a closed slug, so a finding was already in hand when it failed
annotate until closed-a fail-a
lookup_case "lookup-non-zero-exit" 3 "GATE_SDK_TASK_LOOKUP_CMD: the lookup of 'fail-a' exited 4" cmd.knobs
annotate until closed-a slow-a
lookup_case "lookup-timeout" 3 "outlived its 1-second bound (GATE_SDK_TASK_LOOKUP_TIMEOUT)" slow.knobs
annotate until closed-a none-a
lookup_case "lookup-prints-nothing" 3 "not one line" cmd.knobs
annotate until closed-a
lookup_case "lookup-absent-program" 3 "GATE_SDK_TASK_LOOKUP_CMD: the lookup of 'closed-a' could not run" absent.knobs
annotate none
lookup_case "no-annotation-spawns-nothing" 0 "not applicable" absent.knobs
annotate port-until live-a
lookup_case "a-zero-bound-refuses" 2 "GATE_SDK_TASK_LOOKUP_TIMEOUT must be a positive integer" zero.knobs
annotate until live-a live-a
lookup_case "one-slug-twice" 0 "clean" cmd.knobs
spawned "one-spawn-per-slug" 1
annotate port-until -off
lookup_case "off-grammar-is-unknown" 1 "the word is no task slug" cmd.knobs
spawned "off-grammar-spawns-nothing" 0
printf '## New Features\n\n### closed-a\n\n## Done\n\n- live-a\n' > "$lk/TASK-QUEUE.md"
annotate until live-a
lookup_case "the-command-over-the-queue-live" 0 "clean" cmd.knobs
annotate until closed-a
lookup_case "the-command-over-the-queue-closed" 1 "(closed $BY" cmd.knobs

if [[ "$fails" -gt 0 ]]; then
    echo "check-gate-exemption-tasks.test.sh: $fails assertion(s) failed"
    exit 1
fi
echo "check-gate-exemption-tasks.test.sh: clean (a kit-shipped declaration's stale disposition is out of scope and counted in an adopter tree, a violation on both arms in the authoring tree, and an untracked crate path is not authorship; under the task lookup command with no queue file, live, closed and unknown for each annotation, a failing, slow, silent and absent command at exit 3 with no finding, one spawn per slug, an off-grammar word unspawned, and the command deciding over a queue — $n cases)"
exit 0
