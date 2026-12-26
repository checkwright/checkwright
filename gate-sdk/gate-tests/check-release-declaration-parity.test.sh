#!/usr/bin/env bash
# Behavioral test of check-release-declaration-parity — the arms the
# one good/bad pair cannot hold. The pair proves the equal state and a note
# disagreeing in every section at once; this isolates each direction per section
# so neither can pass on another's finding, exercises the arming predicate
# against real tags in scratch repositories, and covers every refusal.
#
# Run by the --run-gate-tests arm (any <tests-dir>/*.test.sh; must exit 0).
set -uo pipefail
source "$(dirname "${BASH_SOURCE[0]}")/../../gate-sdk/lib/test-hermetic.sh"

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
GATES_DIR="$ROOT/gate-sdk/checks"

fails=0
tmp="$(mktemp -d)"
trap 'rm -rf "$tmp"' EXIT

# $1=dir  $2=version  $3=gates body  $4=knob-changes body  $5=behavior-changes body
# $6=platforms body
write_note() {
    mkdir -p "$1/posts"
    cat >"$1/posts/note-$2.md" <<EOF
---
release: v$2
---

# Fixture v$2

## In brief

- Fixture note.

## New and tightened gates

$3

## Knob changes

${4:-None.}

## Gate-authoring changes

None.

## Platforms

${6:-None.}

## Behavior changes

${5:-None.}
EOF
}

# $1=file  $2.. = platforms rows, each `<triple> <minimum> <status>`
write_page() {
    local row t m s
    {
        printf '# Install\n\n<!-- platforms:begin -->\n\n| System | Minimum | Binary | Status |\n|---|---|---|---|\n'
        for row in "${@:2}"; do
            read -r t m s <<<"$row"
            printf '| %s | %s | `%s` | %s |\n' "$t" "$m" "$t" "$s"
        done
        printf '\n<!-- platforms:end -->\n'
    } >"$1"
}

# $1=dir  $2=surface body below the header (empty => header only, the drained surface)
write_surface() {
    mkdir -p "$1"
    printf '# contract: gate-sdk/SPEC.md §upgrade-smoke — the accumulating release declaration surface.\n' >"$1/release-declarations.md"
    [[ -n "$2" ]] && printf '\n%s\n' "$2" >>"$1/release-declarations.md"
    return 0
}

# $1=label $2=dir $3=want-rc $4=want-substring
# The page pair defaults to two block-less pages, the empty diff a `None` Platforms equals;
# $5=`git` drops the base page, so arm P resolves the previous release through the tags.
check_case() {
    local out rc
    [[ -f "$2/install.md" ]] || : >"$2/install.md"
    [[ -f "$2/base-install.md" ]] || : >"$2/base-install.md"
    local base="base-install.md"
    [[ "${5:-}" == git ]] && base=""
    out="$(cd "$2" && gate_run check-release-declaration-parity "$GATES_DIR" posts release-declarations.md install.md $base 2>&1)"; rc=$?
    if [[ "$rc" -ne "$3" ]]; then
        echo "  FAIL [$1]: want exit $3, got $rc -- $out"; fails=$((fails + 1)); return
    fi
    if [[ -n "$4" ]] && ! grep -qF -- "$4" <<<"$out"; then
        echo "  FAIL [$1]: exit $rc OK but output lacks '$4': $out"; fails=$((fails + 1))
    fi
}

# A — a name on the surface and missing from the note: the gate tightened and is
# shipping undeclared, which licenses a red the upgrade smoke waves through.
a="$tmp/dropped"
write_note "$a" "99.1.0" '- `check-alpha` — landed new.'
write_surface "$a" '## Tightened gates

- `check-alpha`
- `check-beta`'
check_case "dropped-name-direction" "$a" 1 "New and tightened gates: on the surface, missing from the note"

# B — a name in the note and missing from the surface: declares a gate that never
# tightened. Containment in one direction only would miss this entirely.
b="$tmp/added"
write_note "$b" "99.1.0" '- `check-alpha` — landed new.
- `check-gamma` — never tightened.'
write_surface "$b" '## Tightened gates

- `check-alpha`'
check_case "added-name-direction" "$b" 1 "New and tightened gates: in the note, missing from the surface"

# C — equal sets in every section, the surface's sections in a different order
# from the note's: clean, since order carries no meaning.
c="$tmp/equal"
write_note "$c" "99.1.0" '- `check-alpha` — landed new.' '- `KIT_OLD` → `KIT_NEW` — renamed.' '- **`kit/bin/tool.sh`** — refuses.'
write_surface "$c" '## Behavior changes

- **`kit/bin/tool.sh`** — refuses a bare pair.

## Renamed knobs

- `KIT_OLD` → `KIT_NEW`

## Tightened gates

- `check-alpha`'
check_case "equal-sets-clean" "$c" 0 "RELEASE-DECLARATION-PARITY: clean"

# D — both sides empty: explicit None notes against a drained, header-only surface
# are equal, not a refusal. This is the state a release declaring nothing composes in.
d="$tmp/bothempty"
write_note "$d" "99.1.0" 'None.'
write_surface "$d" ''
check_case "both-empty-clean" "$d" 0 "RELEASE-DECLARATION-PARITY: clean"

# E — a rename on the surface the note dropped: a declared change lost at composition.
e="$tmp/knobdropped"
write_note "$e" "99.1.0" 'None.'
write_surface "$e" '## Renamed knobs

- `KIT_OLD` → `KIT_NEW`'
check_case "knob-dropped-direction" "$e" 1 "Knob changes: on the surface, missing from the note"

# F — a behavior change in the note the surface never held: close reconstructed it
# instead of the landing session declaring it.
f="$tmp/behavioradded"
write_note "$f" "99.1.0" 'None.' '' '- **`kit/bin/tool.sh`** — refuses.'
write_surface "$f" '## Behavior changes'
check_case "behavior-added-direction" "$f" 1 "Behavior changes: in the note, missing from the surface"

# G — the field RELEASING.md says each bullet carries over: the same lead token with its
# Problem clause or probe command swapped for another well-formed one reds, while edited
# prose around them stays clean.
fld='- **`kit/bin/tool.sh`** — refuses. Problem: a bare pair passed. Probe: `git log -1` — an error means affected.'
g="$tmp/fieldequal"
write_note "$g" "99.1.0" 'None.' '' '- **`kit/bin/tool.sh`** — refuses, reworded for the reader. Problem: a bare pair passed. Probe: `git log -1` — any output means you are affected.'
write_surface "$g" "## Behavior changes

$fld"
check_case "field-equal-clean" "$g" 0 "RELEASE-DECLARATION-PARITY: clean"

g="$tmp/probeswapped"
write_note "$g" "99.1.0" 'None.' '' '- **`kit/bin/tool.sh`** — refuses. Problem: a bare pair passed. Probe: `git status` — an error means affected.'
write_surface "$g" "## Behavior changes

$fld"
check_case "probe-swapped" "$g" 1 "tool.sh\` (Probe)"

g="$tmp/problemswapped"
write_note "$g" "99.1.0" 'None.' '' '- **`kit/bin/tool.sh`** — refuses. Problem: something else broke. Probe: `git log -1` — an error means affected.'
write_surface "$g" "## Behavior changes

$fld"
check_case "problem-swapped" "$g" 1 "tool.sh\` (Problem)"

g="$tmp/fielddropped"
write_note "$g" "99.1.0" 'None.' '' '- **`kit/bin/tool.sh`** — refuses.'
write_surface "$g" "## Behavior changes

$fld"
check_case "field-dropped" "$g" 1 "field missing or malformed on one side"

# --- the arming predicate, against real tags ---------------------------------
mkgit() {
    mkdir -p "$1"
    git -C "$1" init -q 2>/dev/null
    git -C "$1" config user.email t@example.invalid
    git -C "$1" config user.name t
    : >"$1/seed"
    git -C "$1" add seed
    git -C "$1" commit -qm seed
}

# G — every note tagged: dormant, and it says so. Comparing anyway would red on
# every clone forever, since the surface is drained by contract at the tag.
g="$tmp/dormant"
mkgit "$g"
write_note "$g" "99.1.0" '- `check-alpha` — landed new.'
write_surface "$g" ''
git -C "$g" tag -a v99.1.0 -m v99.1.0
check_case "all-tagged-dormant" "$g" 0 "RELEASE-DECLARATION-PARITY: dormant"

# H — the same tree before the tag: armed, and the disagreement reds. This is the
# live window the whole design turns on, proven against real tag resolution.
h="$tmp/armed"
mkgit "$h"
write_note "$h" "99.1.0" '- `check-alpha` — landed new.'
write_surface "$h" ''
check_case "untagged-arms" "$h" 1 "in the note, missing from the surface"

# I — more than one untagged note: a state the choreography does not admit.
i="$tmp/twoflight"
write_note "$i" "99.1.0" 'None.'
write_note "$i" "99.2.0" 'None.'
write_surface "$i" ''
check_case "two-untagged-refuses" "$i" 2 "more than one untagged release note"

# J — a post with no release: key is not a note and must not be counted as one.
# The announcement post is exactly this, and counting it would trip I forever.
j="$tmp/nonnote"
write_note "$j" "99.1.0" 'None.'
write_surface "$j" ''
printf '# An announcement post, no front matter, not a release note.\n' >"$j/posts/announcement.md"
check_case "non-note-post-ignored" "$j" 0 "RELEASE-DECLARATION-PARITY: clean"

# --- refusals: exit 2, never a pass ------------------------------------------
k="$tmp/noheader"
write_note "$k" "99.1.0" 'None.'
printf '## Tightened gates\n\n- `check-alpha`\n' >"$k/release-declarations.md"
check_case "surface-missing-header" "$k" 2 "missing its required header line"

l="$tmp/nosection"
mkdir -p "$l/posts"
cat >"$l/posts/note.md" <<'EOF'
---
release: v99.1.0
---

# Fixture

## Tightened gates

None.

## Behavior changes

None.
EOF
write_surface "$l" ''
check_case "note-missing-section" "$l" 2 "has no 'Knob changes' section"

m="$tmp/unparseable"
write_note "$m" "99.1.0" '- **check-alpha** — bolded, which is not the canonical spelling.'
write_surface "$m" '## Tightened gates

- `check-alpha`'
check_case "note-section-unparseable" "$m" 2 "does not parse"

n="$tmp/surfaceunparseable"
write_note "$n" "99.1.0" 'None.'
write_surface "$n" '## Behavior changes

- kit/bin/tool.sh — no bolded lead, so no token.'
check_case "surface-section-unparseable" "$n" 2 "carries unreadable bullet(s)"

# --- arm P against real tags: the previous release's page through git ---------
# $1=dir — a repository whose v99.0.0 page joins alpha at v1 and holds gamma
mkplatforms() {
    mkgit "$1"
    write_page "$1/install.md" "alpha-unknown-os v1 joined" "gamma-unknown-os v1 held:runner"
    git -C "$1" add install.md
    git -C "$1" commit -qm page
    git -C "$1" tag -a v99.0.0 -m v99.0.0
    write_page "$1/install.md" "alpha-unknown-os v2 joined" "beta-unknown-os v1 joined" "gamma-unknown-os v1 held:runner"
    write_surface "$1" ''
}

# P — the note's Platforms equals the diff since the previous tag: clean.
p="$tmp/platforms-equal"
mkplatforms "$p"
write_note "$p" "99.1.0" 'None.' '' '' '- `alpha-unknown-os` — Minimum v1 → v2. Upgrade the host first.
- `beta-unknown-os` — added: Minimum v1, Status joined'
check_case "platforms-equal-via-tag" "$p" 0 "Platforms equals the platforms-table diff of install.md against v99.0.0" git

# P2 — the right triples with one bullet's text reworded: red, naming that triple, and the
# derived bullets print.
p="$tmp/platforms-reworded"
mkplatforms "$p"
write_note "$p" "99.1.0" 'None.' '' '' '- `alpha-unknown-os` — needs a newer host.
- `beta-unknown-os` — added: Minimum v1, Status joined'
drift="Platforms: on both, the note's bullet is not its backticked triple, an em dash and the whole derived text, on one line"
check_case "platforms-reworded-text" "$p" 1 "$drift" git
check_case "platforms-reworded-derivation-printed" "$p" 1 '- `alpha-unknown-os` — Minimum v1 → v2' git

# P3 — a note value longer than the derived one is another value, in each spelling: red.
for longer in 'v2.1' 'v2-rc1' 'v20'; do
    p="$tmp/platforms-longer-$longer"
    mkplatforms "$p"
    write_note "$p" "99.1.0" 'None.' '' '' '- `alpha-unknown-os` — Minimum v1 → '"$longer"'
- `beta-unknown-os` — added: Minimum v1, Status joined'
    check_case "platforms-longer-value-$longer" "$p" 1 "$drift" git
done

# P4 — the right text in the wrong form, an ASCII hyphen or a wrapped line: red, naming the form.
p="$tmp/platforms-hyphen"
mkplatforms "$p"
write_note "$p" "99.1.0" 'None.' '' '' '- `alpha-unknown-os` - Minimum v1 → v2
- `beta-unknown-os` — added: Minimum v1, Status joined'
check_case "platforms-ascii-hyphen" "$p" 1 "$drift" git
p="$tmp/platforms-wrapped"
mkplatforms "$p"
write_note "$p" "99.1.0" 'None.' '' '' '- `alpha-unknown-os` — Minimum v1
  → v2
- `beta-unknown-os` — added: Minimum v1, Status joined'
check_case "platforms-wrapped-text" "$p" 1 "$drift" git

# P5 — one row moved since the tag, its bullet right and then wrong. $1=label $2=the row in
# the tree, empty for a dropped one $3=the derived text $4=a wrong text
one_row_moved() {
    local d
    for d in right wrong; do
        mkgit "$tmp/$1-$d"
        write_page "$tmp/$1-$d/install.md" "alpha-unknown-os v1 joined" "gamma-unknown-os v1 joined"
        git -C "$tmp/$1-$d" add install.md
        git -C "$tmp/$1-$d" commit -qm page
        git -C "$tmp/$1-$d" tag -a v99.0.0 -m v99.0.0
        write_page "$tmp/$1-$d/install.md" "alpha-unknown-os v1 joined" ${2:+"$2"}
        write_surface "$tmp/$1-$d" ''
    done
    write_note "$tmp/$1-right" "99.1.0" 'None.' '' '' "- \`gamma-unknown-os\` — $3"
    check_case "$1-right-text" "$tmp/$1-right" 0 "Platforms equals the platforms-table diff of install.md against v99.0.0" git
    write_note "$tmp/$1-wrong" "99.1.0" 'None.' '' '' "- \`gamma-unknown-os\` — $4"
    check_case "$1-wrong-text" "$tmp/$1-wrong" 1 "$drift" git
    check_case "$1-derivation-printed" "$tmp/$1-wrong" 1 "- \`gamma-unknown-os\` — $3" git
}
one_row_moved "platforms-removed" "" "removed (was Minimum v1, Status joined)" "no longer built."
one_row_moved "platforms-held" "gamma-unknown-os v1 held: a runner" "Status joined → held: a runner" "Status held: a runner → joined"

# Q — the note states None where the table moved: red, and the derived bullets print.
q="$tmp/platforms-none"
mkplatforms "$q"
write_note "$q" "99.1.0" 'None.'
check_case "platforms-dropped-via-tag" "$q" 1 "Platforms: in the platforms-table diff, missing from the note" git
check_case "platforms-derivation-printed" "$q" 1 '- `alpha-unknown-os` — Minimum v1 → v2' git

# R — a triple the table never moved, announced in the note: red the other way.
r="$tmp/platforms-added"
mkplatforms "$r"
write_note "$r" "99.1.0" 'None.' '' '' '- `alpha-unknown-os` — Minimum v1 → v2
- `beta-unknown-os` — added: Minimum v1, Status joined
- `gamma-unknown-os` — joined, says the note.'
check_case "platforms-unmoved-in-note" "$r" 1 "Platforms: in the note, missing from the platforms-table diff" git

# S — no tag below the note: the previous page is the empty table, so every row is added.
s="$tmp/platforms-first"
mkgit "$s"
write_page "$s/install.md" "alpha-unknown-os v1 joined"
write_surface "$s" ''
write_note "$s" "99.1.0" 'None.' '' '' '- `alpha-unknown-os` — added: Minimum v1, Status joined'
check_case "platforms-first-release" "$s" 0 "against no previous release" git

# T — a tag outside the version grammar is refused rather than ordered by guess.
t="$tmp/platforms-rc"
mkplatforms "$t"
git -C "$t" tag -a v99.1.0-rc1 -m rc
write_note "$t" "99.1.0" 'None.'
check_case "platforms-prerelease-tag-refused" "$t" 2 "is outside the grammar this gate orders" git

# --- arm K against real tags: the previous release's knob tables through git ---
# $1=file  $2.. = the rows' names, one holding `::` a constant's path, NAMED and the wrapped WRAPPED
# the ones its module defines; `family:<prefix>` is a prefix family, `//<name>` a row commented out
# and `test-item` a test-only item with a second table after it
write_table() {
    local n at="${1%/knobs/*}/gates"
    mkdir -p "$(dirname "$1")" "$at"
    printf 'pub const NAMED: &str = "KIT_NAMED";\npub const WRAPPED: &str =\n    "KIT_WRAPPED";\n' >"$at/named.rs"
    {
        printf 'pub static ROWS: &[Row] = &[\n'
        for n in "${@:2}"; do
            case "$n" in
                test-item) printf '];\n\n#[cfg(test)]\nuse super::Shape;\n\npub static MORE: &[Row] = &[\n' ;;
                family:*) printf '];\n\npub static FAMILIES: &[Family] = &[\n    Family { prefix: "%s", derive: None },\n' "${n#family:}" ;;
                //*) printf '    // Row::scalar("%s", "", "a row"),\n' "${n#//}" ;;
                *::*) printf '    Row::scalar(%s, "", "a row"),\n' "$n" ;;
                *) printf '    Row::scalar("%s", "", "a row"),\n' "$n" ;;
            esac
        done
        printf '];\n\n#[cfg(test)]\nmod tests {\n    const T: Row = Row::scalar("KIT_TEST_ONLY", "", "");\n}\n'
    } >"$1"
}
# $1=label $2=want-rc $3=want-substring $4=knob-changes body, on the surface and in the note
# alike $5=names tagged at v99.0.0, `-` for a tag with no table $6=names in the tree
knobs_moved() {
    local d="$tmp/knobs-$1"
    mkgit "$d"
    if [[ "$5" != - ]]; then
        write_table "$d/src/knobs/kit.rs" $5
        git -C "$d" add src
        git -C "$d" commit -qm tables
    fi
    git -C "$d" tag -a v99.0.0 -m v99.0.0
    rm -rf "$d/src"
    write_table "$d/src/knobs/kit.rs" $6
    write_note "$d" "99.1.0" 'None.' "$4"
    write_surface "$d" "## Knob changes

${4:-None.}"
    : >"$d/install.md"; : >"$d/base-install.md"
    local out rc
    out="$(cd "$d" && gate_run check-release-declaration-parity "$GATES_DIR" posts release-declarations.md install.md base-install.md src/knobs 2>&1)"; rc=$?
    if [[ "$rc" -ne "$2" ]] || ! grep -qF -- "$3" <<<"$out"; then
        echo "  FAIL [knobs-$1]: want exit $2 and '$3', got $rc -- $out"; fails=$((fails + 1))
    fi
}
gained="Knob changes: gained by the knob tables of src/knobs against v99.0.0"
lost="Knob changes: lost by the knob tables of src/knobs against v99.0.0"
# V — surface and note equal, both silent on a knob: each direction reds alone, and naming it clears.
knobs_moved gained 1 "$gained" "" "KIT_A" "KIT_A KIT_B"
knobs_moved gained-named 0 "Knob changes names every knob src/knobs gained or lost against v99.0.0" '- `KIT_B` — new.' "KIT_A" "KIT_A KIT_B"
knobs_moved lost 1 "$lost" "" "KIT_A KIT_B" "KIT_A"
knobs_moved lost-named 0 "RELEASE-DECLARATION-PARITY: clean" '- `KIT_B` → ∅' "KIT_A KIT_B" "KIT_A"
# V2 — a rename's one bullet names both; the new name inside a longer one names neither.
knobs_moved renamed 0 "RELEASE-DECLARATION-PARITY: clean" '- `KIT_B` → `KIT_C`' "KIT_A KIT_B" "KIT_A KIT_C"
knobs_moved longer-name 1 "$gained" '- `KIT_B_LONGER` — new.' "KIT_A" "KIT_A KIT_B"
# V3 — a tag with no table reads as no knob; tables that hold still and a test's row are silent.
knobs_moved first-tables 1 "$gained" "" - "KIT_A"
knobs_moved unmoved 0 "RELEASE-DECLARATION-PARITY: clean" "" "KIT_A" "KIT_A"
# V4 — a table directory with no row the arm reads was not read: refused.
knobs_moved unreadable 2 "holds no knob row this gate reads" "" "KIT_A" ""
# V5 — a row named by a constant is read off the constant's module at each state, and one no module
# defines is refused.
knobs_moved constant 1 "KIT_NAMED" "" "KIT_A" "KIT_A crate::gates::named::NAMED"
knobs_moved constant-lost 1 "KIT_NAMED" "" "KIT_A crate::gates::named::NAMED" "KIT_A"
knobs_moved constant-unmoved 0 "RELEASE-DECLARATION-PARITY: clean" "" "KIT_A KIT_NAMED" "KIT_A crate::gates::named::NAMED"
knobs_moved constant-unread 2 "which no module this gate finds defines as one string" "" "KIT_A" "KIT_A crate::gates::named::ABSENT"
knobs_moved constant-wrapped 1 "KIT_WRAPPED" "" "KIT_A" "KIT_A crate::gates::named::WRAPPED"
# V6 — a prefix family is named by its prefix, never by one of its members.
knobs_moved family-gained 1 "KIT_FAM_" "" "KIT_A" "KIT_A family:KIT_FAM_"
knobs_moved family-lost 1 "$lost" "" "KIT_A family:KIT_FAM_" "KIT_A"
knobs_moved family-named 0 "RELEASE-DECLARATION-PARITY: clean" '- `KIT_FAM_<suite>` — new.' "KIT_A" "KIT_A family:KIT_FAM_"
knobs_moved family-member 1 "$gained" '- `KIT_FAM_ONE` — new.' "KIT_A" "KIT_A family:KIT_FAM_"
# V7 — a row commented out is lost, and one after a test-only item is read.
knobs_moved commented-out 1 "$lost" "" "KIT_A KIT_B" "KIT_A //KIT_B"
knobs_moved after-test-item 1 "$gained" "" "KIT_A" "KIT_A test-item KIT_B"
# V8 — a tree with no table directory: the arm is not applicable and says so.
check_case "knobs-no-tables" "$d" 0 "Knob changes not derived: no knob table directory"

# The empty knobs: with no posts positional and GATE_SDK_RELEASE_POSTS_DIR empty the gate is
# not applicable, and with no page positional and GATE_SDK_INSTALL_DOCS empty arm P alone is.
mkdir -p "$tmp/no-knob"
out="$(cd "$tmp/no-knob" && gate_run check-release-declaration-parity "$GATES_DIR" 2>&1)"; rc=$?
if [[ "$rc" -ne 0 ]] || ! grep -qF "not applicable: GATE_SDK_RELEASE_POSTS_DIR is empty" <<<"$out"; then
    echo "  FAIL [posts-knob-empty]: want exit 0 and the not-applicable line, got $rc -- $out"; fails=$((fails + 1))
fi
out="$(cd "$c" && gate_run check-release-declaration-parity "$GATES_DIR" posts release-declarations.md 2>&1)"; rc=$?
if [[ "$rc" -ne 0 ]] || ! grep -qF "Platforms not applicable: GATE_SDK_INSTALL_DOCS is empty" <<<"$out"; then
    echo "  FAIL [install-docs-knob-empty]: want exit 0 with Platforms not applicable, got $rc -- $out"; fails=$((fails + 1))
fi

if [[ "$fails" -gt 0 ]]; then
    echo "check-release-declaration-parity.test: $fails assertion(s) failed"
    exit 1
fi
echo "check-release-declaration-parity.test: ok (each direction of the set inequality reds in isolation, in the gates section and in each prose section; equal sets in any section order and both-empty sets pass; a shared lead token whose Problem clause or probe command differs, or whose field the note dropped, reds while reworded prose around an equal field passes; the arming predicate resolves real tags, going dormant once tagged and arming before; two untagged notes refuse and a post without a release: key is not counted; a headerless surface, an absent note section, and an unparseable note or surface section each fail closed; arm P resolves the previous release through the tags, passes a Platforms section equal to the table's diff, reds and prints the derived bullets in either direction and where a shared triple's bullet opens with another text, extends the derived value or takes another form, passes a dropped and a newly held platform on the derived text alone, reads no prior tag as the empty table, and refuses a tag outside the version grammar; arm K reads the knob tables through the previous tag and reds a gained and a lost knob the section does not name whole, passes each once named and a rename on its one bullet, reads a tag with no table as no knob and a tree with none as not applicable, reads a row named by a constant off its module, wrapped or not, holds a prefix family to its prefix, reads a commented-out row as lost and a row after a test-only item as declared, and refuses a table directory with no row and a constant no module defines; an empty posts knob reads the gate not applicable and an empty install-docs knob arm P alone)"
exit 0
