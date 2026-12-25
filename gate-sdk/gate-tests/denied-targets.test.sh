#!/usr/bin/env bash
# spec: gate-sdk/SPEC.md §The bin/-tool contract — an arm over several files asks each before its first write: one denied target refuses at exit 3 with every file as it was, and the same run over writable files changes them all
set -uo pipefail
source "$(dirname "${BASH_SOURCE[0]}")/../../gate-sdk/lib/test-hermetic.sh"

SANDBOX="$(mktemp -d)"
trap 'chmod -R u+rwX "$SANDBOX"; rm -rf "$SANDBOX"' EXIT

fails=0
cases=0
note() { echo "  FAIL [$1]: $2"; fails=$((fails + 1)); }

printf 'x\n' >"$SANDBOX/probe"
chmod 444 "$SANDBOX/probe"
if ( : >>"$SANDBOX/probe" ) 2>/dev/null; then
    echo "denied-targets.test: SKIP — this account writes past a file's mode"
    exit 0
fi

# One case: the arm run over a seeded directory with its last target denied, then over the same
# directory with nothing denied, which proves the arm had every file to write.
arm_case() {  # $1=label  $2=the denied file  $3=the other files the arm writes, space-separated  rest=argv, with ENVV its environment
    local label="$1" denied="$2" others="$3" sb="$SANDBOX/$1" out rc f
    shift 3
    cases=$((cases + 1))
    rm -rf "$sb.before"
    cp -R "$sb" "$sb.before"
    chmod 444 "$sb/$denied"
    out="$( cd "$sb" && gate_env "${ENVV[@]}" && gate_arm_run "$@" 2>&1 )"; rc=$?
    [[ "$rc" -eq 3 ]] || note "$label" "want exit 3 over a denied $denied, got $rc -- $out"
    grep -qF "$denied: " <<<"$out" || note "$label" "the refusal does not name $denied: $out"
    grep -qF 'nothing written' <<<"$out" || note "$label" "the refusal does not say nothing was written: $out"
    chmod 644 "$sb/$denied"
    out="$(diff -rq "$sb.before" "$sb")" || note "$label" "the refused run changed the tree: $out"

    out="$( cd "$sb" && gate_env "${ENVV[@]}" && gate_arm_run "$@" 2>&1 )"; rc=$?
    [[ "$rc" -eq 0 ]] || note "$label" "want exit 0 with every file writable, got $rc -- $out"
    for f in $denied $others; do
        cmp -s "$sb.before/$f" "$sb/$f" && note "$label" "the writable run left $f as it was, so the case proves nothing: $out"
    done
}

idle_case() {  # $1=label  $2=the denied files, space-separated  rest=argv, whose targets already read what it writes
    local label="$1" files="$2" sb="$SANDBOX/$1" out rc f
    shift 2
    cases=$((cases + 1))
    rm -rf "$sb.before"
    cp -R "$sb" "$sb.before"
    for f in $files; do chmod 444 "$sb/$f"; done
    out="$( cd "$sb" && gate_env "${ENVV[@]}" && gate_arm_run "$@" 2>&1 )"; rc=$?
    [[ "$rc" -eq 0 ]] || note "$label" "want exit 0 where nothing changes, got $rc -- $out"
    for f in $files; do chmod 644 "$sb/$f"; done
    out="$(diff -rq "$sb.before" "$sb")" || note "$label" "the idle run changed the tree: $out"
}

seed() { mkdir -p "$SANDBOX/$1/${2:-}"; ENVV=(GATE_SDK_TMP_DIR="$SANDBOX/scratch"); }

knobs() {  # $1=case  $2=kit prefix  rest=knob lines
    printf '%s\n' "${@:3}" >"$SANDBOX/$1/$2.knobs"
    ENVV+=("$2_KNOB_FILE=$2.knobs")
}

local_knobs() {  # $1=case  rest=knob lines, declared on a descriptor of the case's own
    mkdir -p "$SANDBOX/$1/scripts"
    { printf '# graph: couples=*.md tier=precommit\n'; printf '# knob: %s\n' "${@:2}"; } >"$SANDBOX/$1/scripts/check-local.gate"
}

# --- the arms that rewrite several files ---
seed product-statement
printf 'category A category.\nsummary It says *one* thing.\nkeywords one two\n' >"$SANDBOX/product-statement/statement.conf"
for f in a b; do
    printf '# %s\n\n<!-- product-statement:begin -->\n\nstale\n\n<!-- product-statement:end -->\n' "$f" \
        >"$SANDBOX/product-statement/$f.md"
done
local_knobs product-statement 'GATE_LOCAL_PRODUCT_STATEMENT_CONF = statement.conf' \
    'GATE_LOCAL_PRODUCT_STATEMENT_SURFACES[] = a.md' 'GATE_LOCAL_PRODUCT_STATEMENT_SURFACES[] = b.md'
arm_case product-statement b.md a.md --emit product-statement --write

seed always-loaded
printf '# A page\n' >"$SANDBOX/always-loaded/page.md"
printf '1cp page.md\n' >"$SANDBOX/always-loaded/ceiling.txt"
printf '1cp 1cp none\n' >"$SANDBOX/always-loaded/baseline.txt"
knobs always-loaded CONTEXT_KIT 'CONTEXT_KIT_SURFACES[] = page.md' 'CONTEXT_KIT_CEILING_FILE = ceiling.txt' \
    'CONTEXT_KIT_BASELINE_FILE = baseline.txt'
arm_case always-loaded baseline.txt ceiling.txt --emit always-loaded --update-baseline

seed md-unwrap
for f in a b; do printf 'One line\nand its rest.\n' >"$SANDBOX/md-unwrap/$f.md"; done
arm_case md-unwrap b.md a.md --emit md-unwrap --write a.md b.md

seed md-wrap
for f in a b; do printf 'These words run on past the width.\n' >"$SANDBOX/md-wrap/$f.md"; done
git -C "$SANDBOX/md-wrap" init -q
git -C "$SANDBOX/md-wrap" add a.md b.md
knobs md-wrap CANON_KIT 'CANON_KIT_LINE_WIDTH[] = 20 *.md'
arm_case md-wrap b.md a.md --emit md-wrap --write a.md b.md

seed pipefail-fix
for f in a b; do printf '#!/usr/bin/env bash\nset -o pipefail\nls | head -n 1\n' >"$SANDBOX/pipefail-fix/$f.sh"; done
arm_case pipefail-fix b.sh a.sh --emit pipefail-fix a.sh b.sh

seed agent-tiers agents
for f in a b; do
    printf -- '---\nname: %s\ndescription: One type.\ntier: judgment\nmodel: stale\n---\n\nBody.\n' "$f" \
        >"$SANDBOX/agent-tiers/agents/$f.md"
done
knobs agent-tiers DELEGATION_KIT 'DELEGATION_KIT_AGENT_DIR = agents' 'DELEGATION_KIT_TIER_MODEL[] = judgment=opus,high'
arm_case agent-tiers agents/b.md agents/a.md --emit agent-tiers --write

seed llms docs
printf 'title: A site\n' >"$SANDBOX/llms/docs/_config.yml"
printf 'site.example\n' >"$SANDBOX/llms/docs/CNAME"
printf -- '---\ntitle: Home\nnav_order: 1\n---\n\n# Home\n' >"$SANDBOX/llms/docs/index.md"
printf 'category A category.\nsummary It says one thing.\nkeywords one\n' >"$SANDBOX/llms/statement.conf"
for f in llms llms-full; do printf 'stale\n' >"$SANDBOX/llms/docs/$f.txt"; done
knobs llms SITE_KIT 'SITE_KIT_DOCS_DIR = docs'
local_knobs llms 'GATE_LOCAL_PRODUCT_STATEMENT_CONF = statement.conf'
arm_case llms docs/llms-full.txt docs/llms.txt --emit llms --write

seed docs-mirror docs/ref/a-kit
mkdir -p "$SANDBOX/docs-mirror/docs/ref/b-kit"
for f in a b; do
    mkdir -p "$SANDBOX/docs-mirror/$f-kit"
    printf '# %s\n' "$f" >"$SANDBOX/docs-mirror/$f-kit/SPEC.md"
    printf 'stale\n' >"$SANDBOX/docs-mirror/docs/ref/$f-kit/SPEC.md"
done
mkdir -p "$SANDBOX/docs-mirror/c-kit"
printf '# c, whose mirror directory a refused run must not leave behind\n' >"$SANDBOX/docs-mirror/c-kit/SPEC.md"
knobs docs-mirror CANON_KIT 'CANON_KIT_MIRROR_ROOT = docs/ref'
arm_case docs-mirror docs/ref/b-kit/SPEC.md docs/ref/a-kit/SPEC.md --emit docs-mirror --write

seed docs-since site
mkdir -p "$SANDBOX/docs-since/notes"
for f in a b; do printf -- '---\ntitle: %s\nsince: unreleased\n---\n\n# %s\n' "$f" "$f" >"$SANDBOX/docs-since/site/$f.md"; done
printf -- '---\nrelease: v0.2.0\n---\n\n# v0.2.0\n' >"$SANDBOX/docs-since/notes/note.md"
git -C "$SANDBOX/docs-since" init -q
knobs docs-since SITE_KIT 'SITE_KIT_SINCE_PAGES[] = site/*.md' 'SITE_KIT_RELEASE_NOTES_DIR = notes'
arm_case docs-since site/b.md site/a.md --emit docs-since --write

seed hook-knobs hooks
for f in shell-guard wakeup-guard; do
    printf '# %s\n\n<!-- hook-knobs:begin -->\n\nstale\n\n<!-- hook-knobs:end -->\n' "$f" >"$SANDBOX/hook-knobs/hooks/$f.md"
done
ENVV+=(GATE_SDK_HOOK_PAGES_DIR=hooks)
arm_case hook-knobs hooks/wakeup-guard.md hooks/shell-guard.md --emit hook-knobs --write

KITS="$(cd "$GATE_SDK_ROOT/.." && pwd)"
if [[ -d "$KITS/context-kit/index-tests" ]]; then
    seed run-index-tests context-kit
    cp -R "$KITS/context-kit/index-tests" "$SANDBOX/run-index-tests/context-kit/index-tests"
    for f in always-loaded md-index; do printf 'stale\n' >"$SANDBOX/run-index-tests/context-kit/index-tests/expected/$f.txt"; done
    ENVV+=("GATE_SDK_KIT_DIRS=$GATE_SDK_ROOT $SANDBOX/run-index-tests/context-kit")
    arm_case run-index-tests context-kit/index-tests/expected/always-loaded.txt context-kit/index-tests/expected/md-index.txt \
        --run-index-tests --update
fi

# --- the arms that write a marker block ---
seed install-lifecycle
printf '# Agent file\n' >"$SANDBOX/install-lifecycle/CLAUDE.md"
printf '*.txt text\n' >"$SANDBOX/install-lifecycle/.gitattributes"
git -C "$SANDBOX/install-lifecycle" init -q
arm_case install-lifecycle .gitattributes CLAUDE.md --install-lifecycle CLAUDE.md
idle_case install-lifecycle '.gitattributes CLAUDE.md' --install-lifecycle CLAUDE.md

seed install-lifecycle-agent
printf '# Agent file\n' >"$SANDBOX/install-lifecycle-agent/CLAUDE.md"
git -C "$SANDBOX/install-lifecycle-agent" init -q
arm_case install-lifecycle-agent CLAUDE.md '' --install-lifecycle CLAUDE.md
[[ -f "$SANDBOX/install-lifecycle-agent/.gitattributes" ]] || note install-lifecycle-agent "the writable run made no attributes file"

seed install-gate-sdk
for f in a b; do printf '# %s\n' "$f" >"$SANDBOX/install-gate-sdk/$f.md"; done
knobs install-gate-sdk GATE_SDK 'GATE_SDK_CLAUSE_TARGETS[] = a.md' 'GATE_SDK_CLAUSE_TARGETS[] = b.md' \
    'GATE_SDK_PRACTICES_FILE = PRACTICES.md'
arm_case install-gate-sdk b.md a.md --install-gate-sdk
idle_case install-gate-sdk 'a.md b.md' --install-gate-sdk
arm_case install-gate-sdk b.md a.md --install-gate-sdk --remove

seed install-doctrine
printf '# Agent file\n' >"$SANDBOX/install-doctrine/CLAUDE.md"
printf '# Doctrine\n\n## Methodology-maintenance rules\n\n1. **A rule.** Its body.\n\n   *Digest:* the one line.\n' \
    >"$SANDBOX/install-doctrine/DOCTRINE.md"
arm_case install-doctrine CLAUDE.md '' --install-doctrine CLAUDE.md DOCTRINE.md
arm_case install-doctrine CLAUDE.md '' --install-doctrine --remove CLAUDE.md

seed env-probe
printf '# Profile\n' >"$SANDBOX/env-probe/ENV.local.md"
ENVV+=(CONTEXT_KIT_ENV_PROFILE_FILE=ENV.local.md)
arm_case env-probe ENV.local.md '' --emit env-probe

[[ "$fails" -eq 0 ]] || { echo "denied-targets.test: $fails assertion(s) failed"; exit 1; }
echo "denied-targets.test: clean (a denied target refuses each arm with every file as it was, the same run over writable files changes them all, and an install that changes nothing asks for nothing; $cases cases)"
exit 0
