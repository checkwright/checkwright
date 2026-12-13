#!/usr/bin/env bash
# spec: gate-sdk/SPEC.md §check-gate-substrate-parity — the declaration configurations the
# good/+bad/ pair cannot hold, it being one invocation each. Every case is a sandbox rather than
# a live tree, so a coverage claim here cannot quietly stop being true when a cohort lands.
#
# The cases name **real registry members** and let the substrate answer for them. Before this
# member's own port they drove a stub binary answering `--list`, because the reader was a shell
# script asking a separate process; the compiled reader answers from its own registry, so a stub
# would be testing a provider the gate no longer has. What that retires is recorded rather than
# dropped silently: the absent-binary refusal and the roster-unread clean line are gone because
# the binary is running by construction, and the owner-column fallback is gone because a binary
# without the column is a binary without this subcommand. What it moves is assertion B's roster
# matrix — the subset vendoring, its near miss, the consumer sentinel in both directions and the
# reference-only allowance — into the crate unit tests beside the rule, where a roster is a value
# rather than a process.
#
# Run by the --run-gate-tests arm (any <tests-dir>/*.test.sh; must exit 0).
set -uo pipefail
source "$(dirname "${BASH_SOURCE[0]}")/../lib/test-hermetic.sh"

DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"   # gate-sdk/
REPO="$(cd "$DIR/.." && pwd)"
tmp="$(mktemp -d)"
trap 'rm -rf "$tmp"' EXIT

fails=0
cases=0

DESC='# graph: couples=docs/*.md dir=one valve=none tier=precommit
# spec: gate-sdk/SPEC.md §check-gate-substrate-parity — fixture descriptor'
SHELL_DECL='#!/usr/bin/env bash
# graph: couples=docs/*.md dir=one valve=none tier=precommit
echo "ALPHA: clean (stub)"'

make_sandbox() {  # make_sandbox <label>
    local d="$tmp/$1"
    mkdir -p "$d/scripts" "$d/kitroot/checks" "$d/impl"
    printf '%s\n' "$SHELL_DECL" > "$d/scripts/check-alpha.sh"
    printf 'fn f() {}\n' > "$d/impl/gate.rs"
    cat > "$d/conservation.md" <<'EOF'
## Meta-gate conservation for the binary substrate

| Meta-gate | Disposition |
|---|---|
| `check-unrelated` | Retained. |

## Next section
EOF
    printf '%s\n' "$d"
}

# The case's output lands in OUT rather than in a command substitution, so an assertion made
# after the run still increments this script's own counters: a `$( … )` capture would run the
# whole case in a subshell and lose every failure it recorded.
OUT="$tmp/case-output"

# DOC_ARGS is the conservation-doc positional, emptied for a case running on the default doc;
# CASE_SDK_ROOT re-points the gate-sdk root after the library pins it, so that default can be
# absent.
DOC_ARGS=(conservation.md)
run_case() {  # run_case <label> <sandbox> <want-rc> <substring>
    local label="$1" d="$2" want="$3" substr="$4" rc
    cases=$((cases + 1))
    ( cd "$d" && env CASE_KIT_DIRS="${KITDIRS:-kitroot}" CASE_NATIVE_CRATE=crate \
        CASE_NATIVE_SRC=impl CASE_SDK_ROOT="${CASE_SDK_ROOT:-}" \
        bash -c '
            source "$1"
            export GATE_SDK_KIT_DIRS="$CASE_KIT_DIRS"
            export GATE_SDK_NATIVE_CRATE="$CASE_NATIVE_CRATE"
            export GATE_SDK_NATIVE_SRC="$CASE_NATIVE_SRC"
            [[ -z "$CASE_SDK_ROOT" ]] || export GATE_SDK_ROOT="$CASE_SDK_ROOT"
            gate_run check-gate-substrate-parity "$2" scripts "${@:3}"
        ' \
        bash "$DIR/lib/test-hermetic.sh" "$DIR/checks" ${DOC_ARGS[@]+"${DOC_ARGS[@]}"} ) > "$OUT" 2>&1
    rc=$?
    if [[ "$rc" -ne "$want" ]]; then
        echo "  FAIL [$label]: want exit $want, got $rc --"; sed 's/^/    /' "$OUT"
        fails=$((fails + 1)); return 1
    fi
    if [[ -n "$substr" ]] && ! grep -qF -- "$substr" < "$OUT"; then
        echo "  FAIL [$label]: exit $rc OK but output lacks '$substr':"; sed 's/^/    /' "$OUT"
        fails=$((fails + 1)); return 1
    fi
    return 0
}

expect_absent() {  # expect_absent <label> <substring>
    cases=$((cases + 1))
    if grep -qF -- "$2" < "$OUT"; then
        echo "  FAIL [$1]: output carries '$2' when it must not:"; sed 's/^/    /' "$OUT"
        fails=$((fails + 1))
    fi
}

expect_present() {  # expect_present <label> <substring>
    cases=$((cases + 1))
    if ! grep -qF -- "$2" < "$OUT"; then
        echo "  FAIL [$1]: output lacks '$2':"; sed 's/^/    /' "$OUT"
        fails=$((fails + 1))
    fi
}

# --- A: no descriptors at all — the roster half is the only half with anything to say ---
# The post-revert tree, and the state a descriptor-count guard would blank out. Assertion E's
# sibling half scans nothing and says so; the roster half runs regardless.
A="$(make_sandbox no-descriptors)"
printf 'check-alpha\n' > "$A/scripts/gates.list"
run_case no-descriptors "$A" 0 '0 descriptor(s) in parity with the'

# --- B: descriptors present, none dispatching, no target roster ---
# Every vendored tree once a cohort's descriptors ship. Assertion F's missing-roster arm must
# stay quiet: a consumer receives kit roots, never the crate, so its roster is absent by
# construction.
B="$(make_sandbox none-dispatching)"
printf 'check-alpha\n' > "$B/scripts/gates.list"
printf '%s\n' "$DESC" > "$B/kitroot/checks/check-stage-entry.gate"
run_case none-dispatching "$B" 0 '1 member(s) with one declaration each, 0 of them dispatching to the binary' \
    && expect_absent none-dispatching-roster 'no target roster'

# --- C: a consumer dispatching to a placed binary with no crate, and no roster ---
# The vendored-tree shape the consumer smoke is in: assertion F stays quiet because declaring
# platform support is the publishing tree's act. The same run is assertion G's **empty corpus**:
# every registered member resolves to a descriptor, so the shell declaration set is zero and the
# verdict is green with a counted zero rather than a red for finding none.
C="$(make_sandbox consumer-dispatching)"
rm "$C/scripts/check-alpha.sh"
printf 'check-stage-entry\n' > "$C/scripts/gates.list"
printf '%s\n' "$DESC" > "$C/kitroot/checks/check-stage-entry.gate"
if run_case consumer-dispatching "$C" 0 '1 member(s) with one declaration each, 1 of them dispatching to the binary'; then
    expect_absent consumer-dispatching-roster 'no target roster'
    expect_present empty-declaration-corpus \
        "0 of the 0 shell declaration(s) declare '# no-port:' with a cause and 0 declare '# port-until:' with a slug"
fi

# --- D: the publishing counterpart — dispatching, crate source tracked, still no roster ---
# Source, not directory presence: build output under the crate root must not read as a publisher.
# The consumer's own descriptors are copied in because the publishing tree is precisely where the
# sentinel-owned subcommands come into scope, and the finding under test must be the only one.
D="$(make_sandbox publishing-no-roster)"
rm "$D/scripts/check-alpha.sh"
printf 'check-stage-entry\n' > "$D/scripts/gates.list"
printf '%s\n' "$DESC" > "$D/kitroot/checks/check-stage-entry.gate"
cp "$REPO"/scripts/*.gate "$D/scripts/"
mkdir -p "$D/crate"
printf 'fn main() {}\n' > "$D/crate/main.src"
git -C "$D" init -q
git -C "$D" add crate/main.src
run_case publishing-no-roster "$D" 1 'no target roster'

# --- E: assertion G's tree half, driven to a finding on each widened clause ---
# The good/+bad/ pair cannot reach this arm, and the reason is the **scope rule** rather than the
# corpus: a case directory sits inside this repository and its files are tracked, so `git ls-files`
# from one answers with the case's own shell files rather than with nothing — but both cases point
# GATE_SDK_NATIVE_CRATE at a directory that does not exist, so neither is a publishing tree and the
# tree half is out of scope inside the pair. This sandbox is a repository of its own with tracked
# crate source, which is the only shape that opens the arm.
E="$(make_sandbox tree-shape)"
printf 'check-alpha\n' > "$E/scripts/gates.list"
mkdir -p "$E/crate" "$E/tools"
printf 'fn main() {}\n' > "$E/crate/main.src"
printf '#!/usr/bin/env bash\n# no-port:\necho x\n'                        > "$E/tools/bare-cause.sh"
printf '#!/usr/bin/env bash\n# port-until:\necho x\n'                     > "$E/tools/no-slug.sh"
printf '#!/usr/bin/env bash\n# no-port: one\n# no-port: two\necho x\n'    > "$E/tools/doubled.sh"
printf '#!/usr/bin/env bash\n# port-until: a-one\n# port-until: a-two\necho x\n' > "$E/tools/doubled-hold.sh"
printf '#!/usr/bin/env bash\n# no-port: a cause\n# port-until: a-slug\necho x\n' > "$E/tools/both.sh"
printf '#!/usr/bin/env bash\n# no-port: a cause naming its ruling\necho x\n' > "$E/tools/clean.sh"
# The header block ends at the first code line, so a disposition token written *by* a script — the
# heredoc-literal class a live run found in gate-sdk/smoke/ — is correctly not read as a declaration.
printf '#!/usr/bin/env bash\necho x\n# no-port:\n# port-until:\n'         > "$E/tools/below-header.sh"
git -C "$E" init -q
git -C "$E" add crate/main.src tools scripts
if run_case tree-shape "$E" 1 "port declaration with no cause: tools/bare-cause.sh"; then
    expect_present tree-shape-slug   "hold declaration with no slug: tools/no-slug.sh"
    expect_present tree-shape-double "more than one port declaration: tools/doubled.sh carries 2"
    expect_present tree-shape-held   "more than one hold declaration: tools/doubled-hold.sh carries 2"
    expect_present tree-shape-both   "contradictory port declarations: tools/both.sh"
    expect_absent  tree-shape-clean  "tools/clean.sh"
    expect_absent  tree-shape-below  "tools/below-header.sh"
fi

# --- F: the same sandbox with no crate source — the tree half is out of scope and says so ---
# The scope rule's own boundary, and the shape the fixture pair is in: a vendored kit's malformed
# cause is the kit author's to fix, so an adopter is held to none of it. The declaration half still
# asserts, which is what makes the widening monotone.
F="$(make_sandbox tree-unscoped)"
printf 'check-alpha\n' > "$F/scripts/gates.list"
mkdir -p "$F/tools"
printf '#!/usr/bin/env bash\n# no-port:\necho x\n' > "$F/tools/bare-cause.sh"
git -C "$F" init -q
git -C "$F" add tools scripts
if run_case tree-unscoped "$F" 0 'the tracked shell tree beyond that set out of scope here'; then
    expect_absent tree-unscoped-quiet "tools/bare-cause.sh"
fi

# --- G: outside any repository at all — the corpus is empty and the verdict is still green ---
# `git ls-files` fails rather than answering, which walk::tracked_shell_tree degrades to an empty
# corpus. Case C above is the same shape by another route; this one names it directly, so the
# degradation is proved rather than inherited from a case that is about something else.
G="$(make_sandbox tree-no-repo)"
printf 'check-alpha\n' > "$G/scripts/gates.list"
mkdir -p "$G/crate"
printf 'fn main() {}\n' > "$G/crate/main.src"
run_case tree-no-repo "$G" 0 '0 file(s) read for header-declaration shape and 0 of them declaring'

# --- H: assertion J, each kit's smoke registry heredoc against the kit's owned subcommands ---
# Neither fixture case publishes, so the pair cannot reach J, for the reason E names for G's tree
# half. The kit root is named for a real kit so the binary's owner column answers for it, its
# descriptors are copied in, and the consumer's too where the sandbox publishes (a non-publishing
# tree holding one is assertion B's red), so assertion B has nothing to say, and every
# in-scope subcommand is declared unregistered so assertion I is quiet and nothing dispatches.
REGISTRY_HEREDOC="cat >> scripts/gates.list <<'EOF'
# site-kit
$(for g in "$REPO"/site-kit/checks/*.gate; do n="${g##*/}"; printf '%s\n' "${n%.gate}"; done)
EOF
"
smoke_sandbox() {  # smoke_sandbox <label> <smoke-body> [publishing: 1|0]
    local d g n
    d="$(make_sandbox "$1")"
    mkdir -p "$d/site-kit/checks" "$d/site-kit/smoke" "$d/crate"
    cp "$REPO"/site-kit/checks/*.gate "$d/site-kit/checks/"
    if [[ "${3:-1}" == 1 ]]; then cp "$REPO"/scripts/*.gate "$d/scripts/"; fi
    {
        printf 'check-alpha\n'
        for g in "$d"/site-kit/checks/*.gate "$d"/scripts/*.gate; do
            n="${g##*/}"
            printf '# unregistered: %s — sandbox\n' "${n%.gate}"
        done
    } > "$d/scripts/gates.list"
    printf '#!/usr/bin/env bash\nset -euo pipefail\n%s' "$2" > "$d/site-kit/smoke/install.sh"
    printf 'fn main() {}\n' > "$d/crate/main.src"
    git -C "$d" init -q
    git -C "$d" add scripts site-kit
    if [[ "${3:-1}" == 1 ]]; then git -C "$d" add crate/main.src; fi
    printf '%s\n' "$d"
}
KITDIRS=site-kit
H1="$(smoke_sandbox smoke-covered "$REGISTRY_HEREDOC")"
SITE_OWNED="$(grep -c '^check-' <<<"$REGISTRY_HEREDOC")"
run_case smoke-covered "$H1" 0 "assertion J read 1 kit smoke registry script(s), $SITE_OWNED owned member(s) registered there and 0 declared"
H2="$(smoke_sandbox smoke-omits "$(grep -v '^check-docs-render-fidelity$' <<<"$REGISTRY_HEREDOC")
")"
run_case smoke-omits "$H2" 1 "registered nowhere: the binary carries 'check-docs-render-fidelity' and site-kit/smoke/install.sh"
H3="$(smoke_sandbox smoke-foreign "$(sed 's/^# site-kit$/# site-kit\ncheck-graph/' <<<"$REGISTRY_HEREDOC")
")"
run_case smoke-foreign "$H3" 1 "foreign smoke registration: site-kit/smoke/install.sh registers 'check-graph'"
H4="$(smoke_sandbox smoke-stale "$(sed 's/^# site-kit$/# site-kit\n# unregistered: check-docs-cname-parity — stale/' <<<"$REGISTRY_HEREDOC")
")"
run_case smoke-stale "$H4" 1 "stale unregistered declaration: site-kit/smoke/install.sh declares 'check-docs-cname-parity'"
H5="$(smoke_sandbox smoke-no-heredoc 'mkdir -p scripts
')"
run_case smoke-no-heredoc "$H5" 1 "no smoke registry: site-kit/smoke/install.sh"
H6="$(smoke_sandbox smoke-two-heredocs "$REGISTRY_HEREDOC$REGISTRY_HEREDOC")"
run_case smoke-two-heredocs "$H6" 1 "2 smoke registries: site-kit/smoke/install.sh"
# The same omission with no tracked crate source: J is the publishing tree's, and says so.
H7="$(smoke_sandbox smoke-unscoped "$(grep -v '^check-docs-render-fidelity$' <<<"$REGISTRY_HEREDOC")
" 0)"
run_case smoke-unscoped "$H7" 0 "assertion J out of scope here" \
    && expect_absent smoke-unscoped-quiet "registered nowhere"
unset KITDIRS

# --- I: the conservation doc is owed by the tree that authors the dispositions ---
# The gate-sdk root is re-pointed at a directory carrying no SPEC.md, the shape of an installed
# tree whose payload withholds it. Outside a publishing tree the default doc's absence leaves
# disposition coverage unasserted and says so; with crate source tracked it is still exit 2; and a
# doc given as a positional is a steer whose absence is exit 2 in every tree.
DOC_ARGS=()
I1="$(make_sandbox doc-absent-consumer)"
printf 'check-alpha\n' > "$I1/scripts/gates.list"
CASE_SDK_ROOT="$I1/sdk"
mkdir -p "$CASE_SDK_ROOT"
run_case doc-absent-consumer "$I1" 0 'substrate-sensitive member(s) not dispositioned here, the conservation doc being absent in a tree that publishes no crate'
I2="$(make_sandbox doc-absent-publishing)"
printf 'check-alpha\n' > "$I2/scripts/gates.list"
CASE_SDK_ROOT="$I2/sdk"
mkdir -p "$CASE_SDK_ROOT" "$I2/crate"
printf 'fn main() {}\n' > "$I2/crate/main.src"
git -C "$I2" init -q
git -C "$I2" add crate/main.src
run_case doc-absent-publishing "$I2" 2 "conservation doc not found: $I2/sdk/SPEC.md"
unset CASE_SDK_ROOT
DOC_ARGS=(missing.md)
I3="$(make_sandbox doc-steer-missing)"
printf 'check-alpha\n' > "$I3/scripts/gates.list"
run_case doc-steer-missing "$I3" 2 'conservation doc not found: missing.md'
DOC_ARGS=(conservation.md)

if [[ "$fails" -gt 0 ]]; then
    echo "check-gate-substrate-parity.test.sh: $fails case(s) failed"
    exit 1
fi
echo "check-gate-substrate-parity.test.sh: clean (declaration configurations: no descriptors, where the roster half is the only live half; descriptors present with none dispatching and no roster, where assertion F stays quiet; a consumer dispatching with no crate, which is also assertion G's empty shell-declaration corpus reported as a counted zero; and the publishing counterpart, where the same absent roster reds. Assertion G's tree half adds three: every widened clause driven to a finding over tracked shell files in a publishing sandbox, with a well-formed declaration and a below-header token both correctly silent; the same tree out of scope where no crate source is tracked; and the empty corpus outside any repository. Assertion J adds seven: a kit smoke registry covering its owned subcommands, then one omitting a member, registering a foreign one, carrying a stale declaration, carrying no heredoc and carrying two, each red, and the omission out of scope where no crate source is tracked. The conservation doc adds three: the default doc absent outside a publishing tree, read as coverage not asserted, and the same absence in a publishing tree and a missing positional doc, each exit 2 — $cases assertions over 17 sandboxes, with assertion B's roster matrix and J's per-kit comparison held in the crate unit tests beside the rule)"
exit 0
