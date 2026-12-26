#!/usr/bin/env bash
# Behavioral test of check-tree-terms over the arms the good/+bad/ pair cannot
# reach. A case dir is not its own repository — `git ls-files` inside one returns
# the outer repo's index scoped to that subdir — so the non-repository arm is
# structurally unreachable from a case, and both cases pass a positional
# pattern-file, which short-circuits the whole env-knob resolution path. The
# record-order arm pins what a pair cannot: each expect.txt line is an independent
# substring assertion, so record *order* is assertable only here.
#
# The dangling-symlink arm is here for a different reason, and stating it is what
# stops the next reader moving it back into good/tree/. A fixture SHIPS
# (gate-sdk/SPEC.md §Consumer payload), so it is payload content and bound by what
# the payload's transport can carry — and `tar` cannot create a dangling symlink
# on a native Windows host, so the tracked link aborted the vendor mid-kit. The
# link is constructed at run time here instead. It must stay DANGLING: the module
# filters with `is_file()`, which follows the link, so a resolvable one is scanned
# rather than skipped and the arm would assert the opposite of what it exists for.
#
# Run by the --run-gate-tests arm (any <tests-dir>/*.test.sh; must exit 0).
set -uo pipefail
source "$(dirname "${BASH_SOURCE[0]}")/../../gate-sdk/lib/test-hermetic.sh"

DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"   # gate-sdk/
CHECKS="$DIR/checks"
CASES="$DIR/gate-tests/check-tree-terms"
SANDBOX="$(mktemp -d)"
trap 'rm -rf "$SANDBOX"' EXIT

fails=0

expect() {  # expect <label> <want-rc> <substring> <got-rc> <output>
    if [[ "$4" -ne "$2" ]]; then
        echo "  FAIL [$1]: want exit $2, got $4 -- $5"; fails=$((fails + 1))
    elif ! grep -qF -- "$3" <<<"$5"; then
        echo "  FAIL [$1]: exit $2 but output lacks '$3': $5"; fails=$((fails + 1))
    fi
}

# --- a non-repository cwd: fail-closed, never a clean report over zero files ---
mkdir -p "$SANDBOX/outside"
printf 'a-pattern\n' > "$SANDBOX/outside/patterns.list"
out="$( cd "$SANDBOX/outside" && gate_run check-tree-terms "$CHECKS" . patterns.list 2>&1 )"; rc=$?
expect non-repository 2 'not a git repository' "$rc" "$out"

# --- the env-knob resolution path, reached only with no positional pattern-file ---
mkdir -p "$SANDBOX/repo"
git -C "$SANDBOX/repo" init -q
printf 'nothing banned here\n' > "$SANDBOX/repo/a.txt"
git -C "$SANDBOX/repo" add a.txt
out="$( cd "$SANDBOX/repo" \
    && gate_env GATE_SDK_MSG_PATTERN_FILES="$SANDBOX/repo/absent.list" \
    && gate_run check-tree-terms "$CHECKS" . 2>&1 )"; rc=$?
expect missing-pattern-file 2 'required tracked pattern file missing' "$rc" "$out"

# --- an empty pattern set leaves the tree unchecked: clean, not fail-closed.
# The fail-closed obligation is on a missing file, never on an empty one.
printf '# only a comment\n\n' > "$SANDBOX/repo/empty.list"
out="$( cd "$SANDBOX/repo" \
    && gate_env GATE_SDK_MSG_PATTERN_FILES="$SANDBOX/repo/empty.list" \
    && gate_run check-tree-terms "$CHECKS" . 2>&1 )"; rc=$?
expect empty-pattern-set 0 '0 banned pattern(s) and 0 deny term(s) configured; tree unchecked' "$rc" "$out"

# --- a banned shape inside a tracked binary: a path-only record, and still red.
# Dead on this tree (no tracked binaries) and live in a consumer's, which is why
# it is asserted here rather than discovered there; the fixture pair stays at the
# three-way split its own measurement fixed. The banned shape is composed, not
# spelled: this file's directory is pruned, but the composition is the same rule
# the module itself carries and reads better held in one place.
printf 'PNG\x00\x01 clone into /%s/bob/x and more\x00bytes\n' home > "$SANDBOX/repo/blob.bin"
printf '/(home|Users)/[A-Za-z0-9._-]+\n' > "$SANDBOX/repo/banned.list"
git -C "$SANDBOX/repo" add blob.bin
out="$( cd "$SANDBOX/repo" && gate_run check-tree-terms "$CHECKS" . banned.list 2>&1 )"; rc=$?
expect binary-record 1 'blob.bin: [TEXT-DENIED]' "$rc" "$out"
if grep -qE '^blob\.bin:[0-9]+:' <<<"$out"; then
    echo "  FAIL [binary-record]: a binary match must not carry :lineno:line -- $out"
    fails=$((fails + 1))
fi

# --- a tracked dangling symlink is skipped, not scanned, proved by GREENNESS:
# its own blob content is a banned shape, so a run that scanned it would be red.
# The arm skips-and-declares where `ln -s` fails, creating a symlink needing a
# privilege an ordinary Windows account may not hold — the honest shape for an
# assertion whose *precondition* is a platform capability.
link_arm=skipped
mkdir -p "$SANDBOX/linkrepo"
git -C "$SANDBOX/linkrepo" init -q
printf 'nothing banned here\n' > "$SANDBOX/linkrepo/plain.txt"
printf '/(home|Users)/[A-Za-z0-9._-]+\n' > "$SANDBOX/linkrepo/banned.list"
if ln -s '/home/nobody/absent' "$SANDBOX/linkrepo/dangling-link" 2>/dev/null; then
    link_arm=run
    git -C "$SANDBOX/linkrepo" add plain.txt dangling-link
    # the plant is worthless unless it is TRACKED and a symlink in the index: an
    # unstaged plant leaves the arm running over nothing while the case still passes
    if [[ "$(git -C "$SANDBOX/linkrepo" ls-files -s -- dangling-link | cut -d' ' -f1)" != "120000" ]]; then
        echo "  FAIL [dangling-symlink]: the plant is not a tracked symlink, so the arm asserts nothing"
        fails=$((fails + 1))
    fi
    out="$( cd "$SANDBOX/linkrepo" && gate_run check-tree-terms "$CHECKS" . banned.list 2>&1 )"; rc=$?
    expect dangling-symlink 0 '1 tracked file(s) scanned' "$rc" "$out"
else
    echo "  SKIP [dangling-symlink]: ln -s failed — creating a symlink needs a privilege this account may not hold; the arm's precondition is a platform capability, so it declares the skip rather than reporting a failure."
fi

# --- a '# rule:' line whose id fails the class grammar is refused at 2, naming the
# file and line; a deny-term list that is there and is no regular file is input at 3.
printf 'a-pattern\n# rule: not-upper\nb-pattern\n' > "$SANDBOX/repo/badrule.list"
out="$( cd "$SANDBOX/repo" && gate_run check-tree-terms "$CHECKS" . badrule.list 2>&1 )"; rc=$?
expect malformed-rule-id 2 'badrule.list:2:' "$rc" "$out"
if grep -qF 'not-upper' <<<"$out"; then
    echo "  FAIL [malformed-rule-id]: the refusal must not print the id -- $out"; fails=$((fails + 1))
fi

# --- an attribute line before any '# rule:' line, and one whose key the pattern
# files do not take, are each refused at 2 by file and line, the value unprinted.
printf '# rule-except: orphan-value\na-pattern\n' > "$SANDBOX/repo/orphan.list"
out="$( cd "$SANDBOX/repo" && gate_run check-tree-terms "$CHECKS" . orphan.list 2>&1 )"; rc=$?
expect attribute-before-rule 2 'orphan.list:1:' "$rc" "$out"
if grep -qF 'orphan-value' <<<"$out"; then
    echo "  FAIL [attribute-before-rule]: the refusal must not print the value -- $out"; fails=$((fails + 1))
fi
printf '# rule: KEYED\n# rule-max: unknown-value\na-pattern\n' > "$SANDBOX/repo/unknown.list"
out="$( cd "$SANDBOX/repo" && gate_run check-tree-terms "$CHECKS" . unknown.list 2>&1 )"; rc=$?
expect unknown-attribute-key 2 'unknown.list:2:' "$rc" "$out"
if grep -qF 'unknown-value' <<<"$out"; then
    echo "  FAIL [unknown-attribute-key]: the refusal must not print the value -- $out"; fails=$((fails + 1))
fi
# --- a path-prune value that cannot name a directory from the root is refused at 2,
# naming the knob: a leading '/', a '..' component and a glob character.
for bad in /vendor/kit vendor/../kit 'vendor/k*'; do
    out="$( cd "$SANDBOX/repo" \
        && gate_env GATE_SDK_TREE_TERMS_PRUNE_PATHS="$bad" \
        && gate_run check-tree-terms "$CHECKS" . banned.list 2>&1 )"; rc=$?
    expect "prune-path '$bad'" 2 'GATE_SDK_TREE_TERMS_PRUNE_PATHS' "$rc" "$out"
done

# --- configured patterns over a tree every tracked file of which the path prune
# skips read nothing, so the clean line opens not applicable rather than a count.
mkdir -p "$SANDBOX/prunerepo/vendor"
git -C "$SANDBOX/prunerepo" init -q
printf 'nothing banned here\n' > "$SANDBOX/prunerepo/vendor/a.txt"
git -C "$SANDBOX/prunerepo" add vendor/a.txt
out="$( cd "$SANDBOX/prunerepo" \
    && gate_env GATE_SDK_TREE_TERMS_PRUNE_PATHS=vendor \
    && gate_run check-tree-terms "$CHECKS" . "$SANDBOX/repo/banned.list" 2>&1 )"; rc=$?
expect all-pruned 0 'clean (not applicable: 0 tracked file(s) left to scan' "$rc" "$out"

mkdir -p "$SANDBOX/repo/terms-dir.list"
out="$( cd "$SANDBOX/repo" \
    && gate_env GATE_SDK_DENY_TERMS="$SANDBOX/repo/terms-dir.list" \
    && gate_run check-tree-terms "$CHECKS" . empty.list 2>&1 )"; rc=$?
expect unreadable-term-list 3 'not a regular file' "$rc" "$out"

# --- GATE_SDK_TREE_TERMS_PATTERN_FILES: the tree scan's own pattern source, in place
# of the shared pair, beside the deny terms, below a positional list.
mkdir -p "$SANDBOX/vocab"
git -C "$SANDBOX/vocab" init -q
printf '# rule: RETIRED-PARCEL\nparcel\n' > "$SANDBOX/vocab/retired.list"
printf '# bans shared-only-1 and its kin; parcel is retired elsewhere\nshared-only-[0-9]+\n' > "$SANDBOX/vocab/msg-patterns.list"
printf 'shared-only-[0-9]+\n' > "$SANDBOX/vocab/pos.list"
printf 'ship the parcel\n' > "$SANDBOX/vocab/retired.txt"
printf 'carries shared-only-7\n' > "$SANDBOX/vocab/shared.txt"
printf 'plain text\n' > "$SANDBOX/vocab/plain.txt"
git -C "$SANDBOX/vocab" add retired.list msg-patterns.list retired.txt shared.txt plain.txt
vocab() {  # $1.. = NAME=VALUE pins; runs the tip scan in the vocab repo, rc last
    local out rc
    out="$( cd "$SANDBOX/vocab" && gate_env GATE_SDK_MSG_PATTERN_FILES=msg-patterns.list "$@" \
        && gate_run check-tree-terms "$CHECKS" . 2>&1 )"; rc=$?
    printf '%s\n%s\n' "$out" "$rc"
}
knob_out="$(vocab GATE_SDK_TREE_TERMS_PATTERN_FILES=retired.list)"
expect knob-retired-word 1 'retired.txt:1: [RETIRED-PARCEL]' "${knob_out##*$'\n'}" "$knob_out"
if grep -qF 'shared.txt' <<<"$knob_out"; then
    echo "  FAIL [knob-displaces-shared]: a file matching only the shared pair was judged under the knob -- $knob_out"; fails=$((fails + 1))
fi
if grep -qE '^(retired|msg-patterns)\.list' <<<"$knob_out"; then
    echo "  FAIL [knob-self-exempt]: the knob's file or the displaced shared file was scanned -- $knob_out"; fails=$((fails + 1))
fi
out="$(vocab GATE_SDK_TREE_TERMS_PATTERN_FILES=absent.list)"
expect knob-missing-file 2 'GATE_SDK_TREE_TERMS_PATTERN_FILES names a pattern file that is missing: absent.list' "${out##*$'\n'}" "$out"
if grep -qF 'help:' <<<"$out"; then
    echo "  FAIL [knob-missing-file]: a miss the root lacks too carries the below-root help -- $out"; fails=$((fails + 1))
fi
# --- below the root the tip scan reads a pattern-file path from where it stands, so a
# root-relative file is missing there, and the refusal names the root run.
mkdir -p "$SANDBOX/vocab/sub"
out="$( cd "$SANDBOX/vocab/sub" && gate_env GATE_SDK_MSG_PATTERN_FILES=msg-patterns.list GATE_SDK_TREE_TERMS_PATTERN_FILES=retired.list \
    && gate_run check-tree-terms "$CHECKS" . 2>&1 )"; rc=$?
expect knob-below-root 2 'help: retired.list exists from the repository root; a pattern file resolves from the working directory, so run from the root' "$rc" "$out"
printf 'plain\n' > "$SANDBOX/vocab/deny.list"
out="$(vocab GATE_SDK_TREE_TERMS_PATTERN_FILES=retired.list GATE_SDK_DENY_TERMS="$SANDBOX/vocab/deny.list")"
expect knob-beside-deny-terms 1 'plain.txt:1: [TEXT-DENIED]' "${out##*$'\n'}" "$out"
# --- the lexicon's two ids are reserved: a pattern file or a deny-term list naming
# either on a '# rule:' line is refused at 2 by file and line.
printf '# rule: TERM-RETIRED\nparcel\n' > "$SANDBOX/vocab/forged.list"
printf 'plain\n# rule: TERM-COLLISION\nship\n' > "$SANDBOX/vocab/forged-terms.list"
out="$(vocab GATE_SDK_TREE_TERMS_PATTERN_FILES=forged.list)"
expect reserved-id-pattern 2 'forged.list:1: ' "${out##*$'\n'}" "$out"
out="$(vocab GATE_SDK_TREE_TERMS_PATTERN_FILES=retired.list GATE_SDK_DENY_TERMS="$SANDBOX/vocab/forged-terms.list")"
expect reserved-id-term 2 'forged-terms.list:2: ' "${out##*$'\n'}" "$out"
out="$( cd "$SANDBOX/vocab" && gate_env GATE_SDK_TREE_TERMS_PATTERN_FILES=retired.list \
    && gate_run check-tree-terms "$CHECKS" . pos.list 2>&1 )"; rc=$?
expect positional-outranks-knob 1 'shared.txt:1: [TEXT-DENIED]' "$rc" "$out"
expect positional-shared-not-exempt 1 'msg-patterns.list:1: [TEXT-DENIED]' "$rc" "$out"
if grep -qF 'retired.txt' <<<"$out"; then
    echo "  FAIL [positional-outranks-knob]: the knob's patterns were read beside a positional list -- $out"; fails=$((fails + 1))
fi
git -C "$SANDBOX/vocab" rm -q --cached retired.txt shared.txt
out="$(vocab GATE_SDK_TREE_TERMS_PATTERN_FILES=retired.list)"
expect knob-clean-line 0 'patterns from GATE_SDK_TREE_TERMS_PATTERN_FILES, the shared message patterns not scanned' "${out##*$'\n'}" "$out"
out="$(vocab)"
if [[ "${out##*$'\n'}" -ne 0 ]] || grep -qF 'patterns from GATE_SDK_TREE_TERMS_PATTERN_FILES' <<<"$out"; then
    echo "  FAIL [shared-clean-line]: without the knob the clean line must not name it -- $out"; fails=$((fails + 1))
fi

# --- the lexicons (gate-sdk/SPEC.md §The lexicon): an own lexicon's retired names
# red, a tool's never do, a collision reds at both defining lines, and a lexicon is
# read only where the index holds it. Each lexicon a case names is added first.
mkdir -p "$SANDBOX/lex"
git -C "$SANDBOX/lex" init -q
printf '# nothing banned\n' > "$SANDBOX/lex/empty.list"
printf 'cargo\tshipping\tThe goods.\tparcel\n' > "$SANDBOX/lex/own.lexicon"
printf 'cargo\tshipping\tThe goods.\n' > "$SANDBOX/lex/own2.lexicon"
printf 'crate\tkit\tA box.\tbin\n' > "$SANDBOX/lex/tool.lexicon"
printf 'cargo\tshipping\tA box of goods.\n' > "$SANDBOX/lex/differ.lexicon"
printf 'cargo\tbilling\tA charge line.\n' > "$SANDBOX/lex/twoctx.lexicon"
printf 'cargo\tshipping\tThe   goods.\n' > "$SANDBOX/lex/agree.lexicon"
printf 'crate\tkit\tA crate.\n' > "$SANDBOX/lex/tool2.lexicon"
printf 'cargo\tShipping\tThe goods.\n' > "$SANDBOX/lex/bad.lexicon"
printf 'cargo\tshipping\tThe goods.\n' > "$SANDBOX/lex/loose.lexicon"
printf 'cargo\tshipping\tThe goods.\n' > "$SANDBOX/lex/gone.lexicon"
printf 'ship the parcel\n' > "$SANDBOX/lex/retired.txt"
printf 'a bin of things\n' > "$SANDBOX/lex/tool-retired.txt"
git -C "$SANDBOX/lex" add empty.list own.lexicon own2.lexicon tool.lexicon differ.lexicon twoctx.lexicon \
    agree.lexicon tool2.lexicon bad.lexicon gone.lexicon retired.txt tool-retired.txt
rm "$SANDBOX/lex/gone.lexicon" && mkdir "$SANDBOX/lex/gone.lexicon"
lexrun() {  # $1 = own lexicons, $2 = tool lexicons, $3.. = NAME=VALUE pins; the tip scan in the lex repo, rc last
    local out rc own="$1" tool="$2"
    shift 2
    out="$( cd "$SANDBOX/lex" && gate_env GATE_SDK_MSG_PATTERN_FILES=empty.list GATE_SDK_LEXICONS="$own" \
        GATE_SDK_TOOL_LEXICONS="$tool" "$@" && gate_run check-tree-terms "$CHECKS" . 2>&1 )"; rc=$?
    printf '%s\n%s\n' "$out" "$rc"
}
out="$(lexrun own.lexicon tool.lexicon)"
expect lexicon-retired 1 'retired.txt:1: [TERM-RETIRED]' "${out##*$'\n'}" "$out"
if grep -qE '^(tool-retired\.txt|own\.lexicon|tool\.lexicon)' <<<"$out"; then
    echo "  FAIL [lexicon-retired]: a tool's retired name was matched, or a lexicon was scanned -- $out"; fails=$((fails + 1))
fi
out="$(lexrun own2.lexicon differ.lexicon)"
expect lexicon-collision-own 1 'own2.lexicon:1: [TERM-COLLISION]' "${out##*$'\n'}" "$out"
expect lexicon-collision-other 1 'differ.lexicon:1: [TERM-COLLISION]' "${out##*$'\n'}" "$out"
out="$(lexrun own2.lexicon 'twoctx.lexicon agree.lexicon tool.lexicon tool2.lexicon')"
expect lexicon-no-collision 0 '; 5 lexicon(s) read)' "${out##*$'\n'}" "$out"
out="$(lexrun '' '')"
if [[ "${out##*$'\n'}" -ne 0 ]] || grep -qF 'lexicon(s) read' <<<"$out"; then
    echo "  FAIL [lexicon-clean-line]: with no lexicon the clean line must not name one -- $out"; fails=$((fails + 1))
fi
out="$(lexrun bad.lexicon '')"
expect lexicon-malformed 2 'bad.lexicon:1: the context' "${out##*$'\n'}" "$out"
out="$(lexrun '' absent.lexicon)"
expect lexicon-missing 2 'names a lexicon that is missing: absent.lexicon' "${out##*$'\n'}" "$out"
out="$(lexrun absent.lexicon '')"
expect lexicon-own-missing 2 'GATE_SDK_LEXICONS names nothing on disk: absent.lexicon (set in the environment)' "${out##*$'\n'}" "$out"
out="$(lexrun loose.lexicon '')"
expect lexicon-untracked 2 'not in the index: loose.lexicon' "${out##*$'\n'}" "$out"
out="$(lexrun gone.lexicon '')"
expect lexicon-directory 2 'names a lexicon that is not a file: gone.lexicon' "${out##*$'\n'}" "$out"
mkdir -p "$SANDBOX/lex/lexdir" && printf 'cargo\tshipping\tThe goods.\n' > "$SANDBOX/lex/lexdir/own.lexicon"
git -C "$SANDBOX/lex" add lexdir/own.lexicon
out="$(lexrun lexdir '')"
expect lexicon-tracked-directory 2 'names a lexicon that is not a file: lexdir' "${out##*$'\n'}" "$out"
printf 'cargo\tshipping\tThe goods.\n' > "$SANDBOX/lex/sealed.lexicon"
git -C "$SANDBOX/lex" add sealed.lexicon
if [[ "$(id -u)" != 0 ]] && chmod 000 "$SANDBOX/lex/sealed.lexicon"; then
    out="$(lexrun sealed.lexicon '')"
    chmod 600 "$SANDBOX/lex/sealed.lexicon"
    expect lexicon-unreadable 3 'not readable: sealed.lexicon' "${out##*$'\n'}" "$out"
else
    echo "  SKIP [lexicon-unreadable]: this account reads past a file's permissions, so no tracked lexicon is unreadable; the case declares the skip."
fi

# --- the retired-name match, the collision remedies and the exempt knob. A name
# joined by `_` is another identifier; a retired name another lexicon defines takes
# its own help line; an exempt path loses the retired names and keeps the deny terms.
printf 'the parcel_box stays\n' > "$SANDBOX/lex/joined.txt"
printf 'cargo\tshipping\tThe goods.\tcrate\n' > "$SANDBOX/lex/retcrate.lexicon"
printf 'cargo\tshipping\tThe goods.\tAsk::Pin\n' > "$SANDBOX/lex/colon.lexicon"
printf 'use Ask::Pin;\n' > "$SANDBOX/lex/colon.txt"
printf 'ship\n' > "$SANDBOX/lex/deny.list"
mkdir -p "$SANDBOX/lex/sub" && printf 'plain\n' > "$SANDBOX/lex/sub/keep.txt"
git -C "$SANDBOX/lex" add joined.txt retcrate.lexicon colon.lexicon colon.txt sub/keep.txt
out="$(lexrun own.lexicon '')"
if grep -qF 'joined.txt' <<<"$out"; then
    echo "  FAIL [lexicon-underscore]: a retired name joined by _ was matched -- $out"; fails=$((fails + 1))
fi
out="$(lexrun retcrate.lexicon tool.lexicon)"
expect lexicon-collision-retired 1 'drop the retired name from its row' "${out##*$'\n'}" "$out"
if grep -qF 'make the two rows agree' <<<"$out"; then
    echo "  FAIL [lexicon-collision-retired]: the meaning class's help line printed for a retired-name collision -- $out"; fails=$((fails + 1))
fi
out="$(lexrun own2.lexicon differ.lexicon)"
if grep -qF 'drop the retired name' <<<"$out"; then
    echo "  FAIL [lexicon-collision-meaning]: the retired class's help line printed for a meaning collision -- $out"; fails=$((fails + 1))
fi
out="$(lexrun own.lexicon '' 'GATE_SDK_LEXICON_EXEMPT=retired.*')"
expect lexicon-exempt 0 'TREE-TERMS: clean' "${out##*$'\n'}" "$out"
out="$(lexrun own.lexicon '' 'GATE_SDK_LEXICON_EXEMPT=retired.*' GATE_SDK_DENY_TERMS="$SANDBOX/lex/deny.list")"
expect lexicon-exempt-deny-term 1 'retired.txt:1: [TEXT-DENIED]' "${out##*$'\n'}" "$out"
if grep -qF '[TERM-RETIRED]' <<<"$out"; then
    echo "  FAIL [lexicon-exempt-deny-term]: an exempt path took a retired-name record -- $out"; fails=$((fails + 1))
fi
out="$(lexrun own.lexicon '' GATE_SDK_LEXICON_EXEMPT=/retired.txt)"
expect lexicon-exempt-rooted 2 'GATE_SDK_LEXICON_EXEMPT' "${out##*$'\n'}" "$out"

# --- a kit's shipped lexicon template under a declared kit root is self-exempt, with no
# tool-lexicon knob: own.lexicon retires parcel, and the template recording parcel takes
# no record, while the same file outside a declared kit root is tree prose and reds.
mkdir -p "$SANDBOX/lex/demo-kit/templates"
printf 'cargo\tshipping\tThe goods.\tparcel\n' > "$SANDBOX/lex/demo-kit/templates/lexicon.list"
git -C "$SANDBOX/lex" add demo-kit/templates/lexicon.list
out="$(lexrun own.lexicon '' GATE_SDK_KIT_DIRS=demo-kit)"
expect lexicon-template-exempt 1 'retired.txt:1: [TERM-RETIRED]' "${out##*$'\n'}" "$out"
if grep -qF 'demo-kit/templates/lexicon.list' <<<"$out"; then
    echo "  FAIL [lexicon-template-exempt]: the kit's lexicon template took a record -- $out"; fails=$((fails + 1))
fi
out="$(lexrun own.lexicon '' GATE_SDK_KIT_DIRS=sub)"
expect lexicon-template-undeclared 1 'demo-kit/templates/lexicon.list:1: [TERM-RETIRED]' "${out##*$'\n'}" "$out"
git -C "$SANDBOX/lex" rm -q --cached demo-kit/templates/lexicon.list && rm -r "$SANDBOX/lex/demo-kit"

# --- a split retired name: its tail after its head on one command reds, a `;` parts
# the command, and a row splitting twice is malformed.
printf 'cargo\tshipping\tThe goods.\ttool grant ... --release\n' > "$SANDBOX/lex/split.lexicon"
printf 'cargo\tshipping\tThe goods.\ta ... b ... c\n' > "$SANDBOX/lex/split-twice.lexicon"
printf 'tool grant --item X --release\n' > "$SANDBOX/lex/split-hit.txt"
printf 'tool grant x; other --release\n' > "$SANDBOX/lex/split-parted.txt"
git -C "$SANDBOX/lex" add split.lexicon split-twice.lexicon split-hit.txt split-parted.txt
out="$(lexrun split.lexicon '')"
expect lexicon-split-hit 1 'split-hit.txt:1: [TERM-RETIRED]' "${out##*$'\n'}" "$out"
if grep -qF 'split-parted.txt' <<<"$out"; then
    echo "  FAIL [lexicon-split-parted]: a tail past a ';' was matched -- $out"; fails=$((fails + 1))
fi
out="$(lexrun split-twice.lexicon '')"
expect lexicon-split-twice 2 'split-twice.lexicon:1: retired name 1 holds' "${out##*$'\n'}" "$out"

# --- the overlap arm (gate-sdk/SPEC.md §check-tree-terms): own2 and the tool lexicon
# twoctx define cargo in two contexts, a pair. Off while its knob is empty; with a list
# named, an unlisted pair reds at the own row, a listed one passes, a line naming no pair
# reds at the list, and a list is read as a lexicon is.
printf '# none accepted\n' > "$SANDBOX/lex/acc-none.list"
printf '# agreed with the tool\ncargo\tshipping\tbilling\n' > "$SANDBOX/lex/acc-ok.list"
printf 'cargo\tshipping\tbilling\nbox\tshipping\tkit\n' > "$SANDBOX/lex/acc-stale.list"
printf 'cargo\tshipping\n' > "$SANDBOX/lex/acc-bad.list"
printf 'cargo\tshipping\tbilling\nCargo\tshipping\tbilling\n' > "$SANDBOX/lex/acc-dup.list"
printf 'cargo\tshipping\tbilling\n' > "$SANDBOX/lex/acc-loose.list"
printf 'agreed\n' > "$SANDBOX/acc-deny.list"
printf '# rule: TERM-OVERLAP\nparcel\n' > "$SANDBOX/lex/forged-overlap.list"
git -C "$SANDBOX/lex" add acc-none.list acc-ok.list acc-stale.list acc-bad.list acc-dup.list
out="$(lexrun own2.lexicon twoctx.lexicon)"
if [[ "${out##*$'\n'}" -ne 0 ]] || grep -qF 'accepted' <<<"$out"; then
    echo "  FAIL [overlap-off]: with the knob empty a pair must stay clean and unnamed -- $out"; fails=$((fails + 1))
fi
out="$(lexrun own2.lexicon twoctx.lexicon GATE_SDK_LEXICON_ACCEPTED_OVERLAPS=acc-none.list)"
expect overlap-unlisted 1 'own2.lexicon:1: [TERM-OVERLAP]' "${out##*$'\n'}" "$out"
expect overlap-unlisted-help 1 'GATE_SDK_LEXICON_ACCEPTED_OVERLAPS names, or rename the own term' "${out##*$'\n'}" "$out"
out="$(lexrun own2.lexicon twoctx.lexicon GATE_SDK_LEXICON_ACCEPTED_OVERLAPS=acc-ok.list)"
expect overlap-listed 0 '; 2 lexicon(s) read; 1 overlap(s) accepted)' "${out##*$'\n'}" "$out"
out="$(lexrun own2.lexicon twoctx.lexicon GATE_SDK_LEXICON_ACCEPTED_OVERLAPS=acc-stale.list)"
expect overlap-stale 1 'acc-stale.list:2: [TERM-OVERLAP]' "${out##*$'\n'}" "$out"
if grep -qE '^(own2\.lexicon|acc-stale\.list:1):' <<<"$out"; then
    echo "  FAIL [overlap-stale]: the listed pair or its line took a record -- $out"; fails=$((fails + 1))
fi
out="$(lexrun own2.lexicon twoctx.lexicon GATE_SDK_LEXICON_ACCEPTED_OVERLAPS=acc-bad.list)"
expect overlap-malformed 2 'acc-bad.list:1: the line has other than three' "${out##*$'\n'}" "$out"
out="$(lexrun own2.lexicon twoctx.lexicon GATE_SDK_LEXICON_ACCEPTED_OVERLAPS=acc-dup.list)"
expect overlap-duplicate 2 'acc-dup.list:2: the line repeats' "${out##*$'\n'}" "$out"
out="$(lexrun own2.lexicon twoctx.lexicon GATE_SDK_LEXICON_ACCEPTED_OVERLAPS=absent.list)"
expect overlap-missing 2 'names an accepted-pairs list that is missing: absent.list' "${out##*$'\n'}" "$out"
out="$(lexrun own2.lexicon twoctx.lexicon GATE_SDK_LEXICON_ACCEPTED_OVERLAPS=acc-loose.list)"
expect overlap-untracked 2 'not in the index: acc-loose.list' "${out##*$'\n'}" "$out"
out="$(lexrun own2.lexicon twoctx.lexicon GATE_SDK_LEXICON_ACCEPTED_OVERLAPS=acc-ok.list GATE_SDK_DENY_TERMS="$SANDBOX/acc-deny.list")"
if [[ "${out##*$'\n'}" -ne 0 ]] || grep -qF 'acc-ok.list' <<<"$out"; then
    echo "  FAIL [overlap-self-exempt]: the named list was scanned -- $out"; fails=$((fails + 1))
fi
out="$(lexrun own2.lexicon '' GATE_SDK_TREE_TERMS_PATTERN_FILES=forged-overlap.list)"
expect reserved-id-overlap 2 'forged-overlap.list:1: ' "${out##*$'\n'}" "$out"

# --- the range mode judges a commit's retired names against that commit's own tree's
# lexicons: A adds a line naming parcel while its tree holds no lexicon, B retires parcel
# and respells A's line, C adds a new parcel. The range over A..C reds C alone; on a
# branch where B also adds a parcel, the range reds B and C.
lr="$SANDBOX/lexrange"
mkdir -p "$lr" && git -C "$lr" init -q
git -C "$lr" config user.email dev@example.com
git -C "$lr" config user.name dev
git -C "$lr" config core.abbrev 7
lrcommit() {  # $1 = message; stages everything first
    git -C "$lr" add -A && git -C "$lr" commit -q -m "$1"
}
lrrange() {  # $1 = range; the range mode in the lexrange repo, rc last
    local out rc
    out="$( cd "$lr" && gate_env GATE_SDK_MSG_PATTERN_FILES=empty.list GATE_SDK_LEXICONS=own.lexicon \
        && gate_run check-tree-terms "$CHECKS" --range "$1" 2>&1 )"; rc=$?
    printf '%s\n%s\n' "$out" "$rc"
}
printf '# nothing banned\n' > "$lr/empty.list"
printf 'a clean line\n' > "$lr/a.txt"; lrcommit 'the base'
lrbase="$(git -C "$lr" rev-parse HEAD)"
printf 'a clean line\nship the parcel\n' > "$lr/a.txt"; lrcommit 'A: name it'
lra="$(git -C "$lr" rev-parse --short HEAD)"
printf 'cargo\tshipping\tThe goods.\tparcel\n' > "$lr/own.lexicon"
printf 'a clean line\nship the cargo\n' > "$lr/a.txt"; lrcommit 'B: retire it'
lrb="$(git -C "$lr" rev-parse --short HEAD)"
printf 'a fresh parcel\n' > "$lr/c.txt"; lrcommit 'C: name it again'
lrc="$(git -C "$lr" rev-parse --short HEAD)"
out="$(lrrange "$lrbase..HEAD")"
expect lexicon-range-later 1 "$lrc:c.txt:1: [TERM-RETIRED]" "${out##*$'\n'}" "$out"
if grep -qE "^($lra|$lrb):" <<<"$out"; then
    echo "  FAIL [lexicon-range-later]: a commit whose own tree did not retire the name, or one adding none, took a record -- $out"; fails=$((fails + 1))
fi
git -C "$lr" checkout -q -b retiring-adds "$lra"
printf 'cargo\tshipping\tThe goods.\tparcel\n' > "$lr/own.lexicon"
printf 'a clean line\nship the cargo\n' > "$lr/a.txt"; printf 'one more parcel\n' > "$lr/b.txt"; lrcommit 'B: retire it and name it'
lrb2="$(git -C "$lr" rev-parse --short HEAD)"
printf 'a fresh parcel\n' > "$lr/c.txt"; lrcommit 'C: name it again'
lrc2="$(git -C "$lr" rev-parse --short HEAD)"
out="$(lrrange "$lrbase..HEAD")"
expect lexicon-range-retiring 1 "$lrb2:b.txt:1: [TERM-RETIRED]" "${out##*$'\n'}" "$out"
expect lexicon-range-retiring-later 1 "$lrc2:c.txt:1: [TERM-RETIRED]" "${out##*$'\n'}" "$out"
if grep -qE "^$lra:" <<<"$out"; then
    echo "  FAIL [lexicon-range-retiring]: the commit predating the row took a record -- $out"; fails=$((fails + 1))
fi

# --- --emit term-retired: the rows a rollout burns down, from the root and below it.
retrun() {  # $1 = directory under the lex repo, $2 = own lexicons, $3.. = NAME=VALUE pins, then -- and the arm's argv; rc last
    local out rc dir="$1" own="$2" pins=()
    shift 2
    while [[ $# -gt 0 && "$1" != -- ]]; do pins+=("$1"); shift; done
    [[ $# -gt 0 ]] && shift
    out="$( cd "$SANDBOX/lex/$dir" && gate_env GATE_SDK_MSG_PATTERN_FILES=empty.list GATE_SDK_LEXICONS="$own" \
        ${pins[@]+"${pins[@]}"} && gate_arm_run --emit-term-retired "$@" 2>&1 )"; rc=$?
    printf '%s\n%s\n' "$out" "$rc"
}
out="$(retrun . own.lexicon)"
expect term-retired-row 0 'retired.txt:1:parcel' "${out##*$'\n'}" "$out"
if grep -qE '^(joined\.txt|own\.lexicon)' <<<"$out"; then
    echo "  FAIL [term-retired-row]: a joined name or the lexicon printed a row -- $out"; fails=$((fails + 1))
fi
root_rows="$out"
none="$(printf '\n0')"
out="$(retrun sub own.lexicon)"
if [[ "$out" != "$root_rows" ]]; then
    echo "  FAIL [term-retired-below-root]: below the root the rows differ -- $out"; fails=$((fails + 1))
fi
out="$(retrun . own.lexicon 'GATE_SDK_LEXICON_EXEMPT=retired.*')"
if [[ "$out" != "$none" ]]; then
    echo "  FAIL [term-retired-exempt]: an exempt path printed a row -- $out"; fails=$((fails + 1))
fi
out="$(retrun . colon.lexicon)"
expect term-retired-colon 0 'colon.txt:1:Ask::Pin' "${out##*$'\n'}" "$out"
out="$(retrun . split.lexicon)"
expect term-retired-split 0 'split-hit.txt:1:tool grant ... --release' "${out##*$'\n'}" "$out"
if grep -qF 'split-parted.txt' <<<"$out"; then
    echo "  FAIL [term-retired-split]: a tail past a ';' printed a row -- $out"; fails=$((fails + 1))
fi
out="$(retrun . '')"
if [[ "$out" != "$none" ]]; then
    echo "  FAIL [term-retired-no-lexicon]: no own lexicon must print nothing -- $out"; fails=$((fails + 1))
fi
out="$(retrun . absent.lexicon)"
expect term-retired-missing 2 'names a lexicon that is missing: absent.lexicon' "${out##*$'\n'}" "$out"
printf '# rule: TERM-COLLISION\nship\n' > "$SANDBOX/lex/forged-terms.list"
out="$(retrun . own.lexicon GATE_SDK_DENY_TERMS="$SANDBOX/lex/forged-terms.list")"
expect term-retired-reserved-id 2 'forged-terms.list:1: ' "${out##*$'\n'}" "$out"
out="$(lexrun own.lexicon '' GATE_SDK_DENY_TERMS="$SANDBOX/lex/forged-terms.list")"
expect lexicon-reserved-id 2 'forged-terms.list:1: ' "${out##*$'\n'}" "$out"
if grep -qF '[TERM-' <<<"$out"; then
    echo "  FAIL [lexicon-reserved-id]: a record printed beside the refusal -- $out"; fails=$((fails + 1))
fi
out="$(retrun . own.lexicon -- extra)"
expect term-retired-argument 2 'usage: --emit term-retired' "${out##*$'\n'}" "$out"
out="$( cd "$SANDBOX/outside" && gate_arm_run --emit-term-retired 2>&1 )"; rc=$?
expect term-retired-outside 2 'not a git repository' "$rc" "$out"

# --- --emit term-overlap's operand: no regular file there is refused at 2, one under a
# regular file among them where the host reports not-a-directory, and one behind a
# directory it cannot search is an input error at 3.
out="$( cd "$SANDBOX/lex" && gate_arm_run --emit-term-overlap sub 2>&1 )"; rc=$?
expect overlap-directory-operand 2 'no file at sub' "$rc" "$out"
under_arm=run
case "${OSTYPE:-}" in msys* | cygwin* | win32*) under_arm=skipped ;; esac
if [[ "$under_arm" == run ]]; then
    out="$( cd "$SANDBOX/lex" && gate_arm_run --emit-term-overlap own.lexicon/x.txt 2>&1 )"; rc=$?
    expect overlap-operand-under-file 2 'no file at own.lexicon/x.txt' "$rc" "$out"
else
    echo "  SKIP [overlap-operand-under-file]: this host reports no not-a-directory lookup failure; the arm declares the skip."
fi
overlap_arm=skipped
if [[ "$(id -u)" != 0 ]] && mkdir -p "$SANDBOX/locked" && : > "$SANDBOX/locked/x.txt" && chmod 000 "$SANDBOX/locked"; then
    overlap_arm=run
    out="$( cd "$SANDBOX/lex" && gate_arm_run --emit-term-overlap "$SANDBOX/locked/x.txt" 2>&1 )"; rc=$?
    chmod 700 "$SANDBOX/locked"
    expect overlap-unsearchable-operand 3 'cannot read' "$rc" "$out"
else
    echo "  SKIP [overlap-unsearchable-operand]: this account reads past a directory's permissions, so no operand is unreachable; the arm declares the skip."
fi

# --- a lexicon tracked as a symbolic link, or reached through a linked directory, is
# refused before any row is read; where `ln -s` fails for want of a privilege the case skips and declares, as above.
lexlink_arm=skipped
if ln -s own.lexicon "$SANDBOX/lex/linked.lexicon" 2>/dev/null; then
    lexlink_arm=run
    git -C "$SANDBOX/lex" add linked.lexicon
    out="$(lexrun linked.lexicon '')"
    expect lexicon-link 2 'names a lexicon that is a symbolic link: linked.lexicon' "${out##*$'\n'}" "$out"
    if grep -qF '[TERM-RETIRED]' <<<"$out"; then
        echo "  FAIL [lexicon-link]: the link's rows were read -- $out"; fails=$((fails + 1))
    fi
    git -C "$SANDBOX/lex" rm -q --cached linked.lexicon && rm "$SANDBOX/lex/linked.lexicon"
    # the dirty state: the index still lists vocab/lex.list, while the working-tree
    # vocab is a directory link out of the tree.
    mkdir "$SANDBOX/lex/vocab" && cp "$SANDBOX/lex/own.lexicon" "$SANDBOX/lex/vocab/lex.list"
    git -C "$SANDBOX/lex" add vocab/lex.list
    mv "$SANDBOX/lex/vocab" "$SANDBOX/lexaway" && ln -s "$SANDBOX/lexaway" "$SANDBOX/lex/vocab"
    out="$(lexrun vocab/lex.list '')"
    expect lexicon-linked-parent 2 'names a lexicon through a symbolic link: vocab/lex.list' "${out##*$'\n'}" "$out"
    if grep -qF '[TERM-RETIRED]' <<<"$out"; then
        echo "  FAIL [lexicon-linked-parent]: the rows behind the link were read -- $out"; fails=$((fails + 1))
    fi
    rm "$SANDBOX/lex/vocab" && git -C "$SANDBOX/lex" rm -q --cached vocab/lex.list && rm -r "$SANDBOX/lexaway"
else
    echo "  SKIP [lexicon-link, lexicon-linked-parent]: ln -s failed — creating a symlink needs a privilege this account may not hold; the arm declares the skip."
fi

# --- multi-record order over the tracked bad/ case: path order, then line order,
# then id order, one record per matching *line* per distinct id however many
# patterns or terms hit it, and no dedup of two identical lines. Read off the
# pair so the corpus has one home; the knob files are pinned away here, so the
# case's term list is handed over by the environment.
out="$( cd "$CASES/bad" && gate_env GATE_SDK_DENY_TERMS=terms.list \
    && gate_run check-tree-terms "$CHECKS" tree patterns.list 2>&1 )"; rc=$?
got="$(grep -E '^tree/' <<<"$out")"
want="$(printf '%s\n' \
    'tree/accounts.txt:1: [TEXT-DENIED]' \
    'tree/leak.txt:1: [HOME-PATH]' \
    'tree/legal.txt:1: [NOT-LEGAL]' \
    'tree/msg-patterns.old.list:1: [HOME-PATH]' \
    'tree/multi.txt:1: [HOME-PATH]' \
    'tree/multi.txt:3: [HOME-PATH]' \
    'tree/multi.txt:4: [HOME-PATH]' \
    'tree/placeholders.txt:1: [SYNTHETIC-USER]' \
    'tree/second-leak.txt:2: [TEXT-DENIED]' \
    'tree/terms.txt:1: [CODENAME]' \
    'tree/terms.txt:1: [HOME-PATH]' \
    'tree/terms.txt:2: [TEXT-DENIED]')"
if [[ "$rc" -ne 1 ]]; then
    echo "  FAIL [record-order]: want exit 1, got $rc -- $out"; fails=$((fails + 1))
elif [[ "$got" != "$want" ]]; then
    echo "  FAIL [record-order]: record sequence is not path-then-line-then-id order:"
    printf '    %s\n' "$got"
    fails=$((fails + 1))
fi

if [[ "$fails" -gt 0 ]]; then
    echo "check-tree-terms.test.sh: $fails case(s) failed"
    exit 1
fi
arms="a non-repository cwd, the env-knob resolution path through a missing required pattern file, an empty pattern set leaving the tree unchecked, a banned shape inside a tracked binary yielding a path-only record, a tracked dangling symlink skipped rather than scanned, a malformed rule id, a pattern file and a deny-term list naming a reserved lexicon id, an attribute line before any rule and an unknown attribute key each refused without printing it, three path-prune values that cannot name a directory each refused naming the knob, a tree the prune empties reading not applicable, a deny-term list that is no regular file, the tree scan's own pattern knob (a retired word red under its id, the shared pair displaced and exempt, a missing file refused, one the root holds refused below the root with the help naming the root run, the deny terms beside it, a positional list outranking it and the shared file then not exempt, and the clean line naming it only under it), the lexicons (an own retired name red and a tool's not, a name joined by _ clean, the lexicons self-exempt, a collision red at both lines with each class's own help line, two contexts, agreeing rows and two tools disagreeing clean, a malformed row, a missing, an untracked, a directory, a linked lexicon and one reached through a linked directory refused, an unreadable one an input error, the clean line naming them only while one is in force, an exempt path clean of retired names while a deny term still reds it, a rooted exempt value refused, a kit's lexicon template self-exempt under a declared kit root and tree prose outside one, and a range judging each commit's retired names against its own tree's lexicons, so a line added before the retiring row stays clean while the retiring and a later commit's additions red), the overlap arm (off with its knob empty, an unlisted pair red at the own row, a listed pair clean with the accepted count named, a stale line red at the list, a malformed, a duplicate, a missing and an untracked list refused, a named list self-exempt, and a pattern file naming its id refused), --emit term-retired (a row, the same rows below the root, none for an exempt path or with no own lexicon, a name holding a colon printed whole, and a missing lexicon, a deny-term list naming a reserved id (beside the gate refusing it), an argument and a non-repository cwd refused), --emit term-overlap's operand (a directory and one under a regular file refused, one behind an unsearchable directory an input error), and the bad pair's record order"
skips=()
[[ "$link_arm" == run ]] || skips+=("the dangling-symlink arm, this host refusing ln -s")
[[ "$lexlink_arm" == run ]] || skips+=("the linked-lexicon arms, this host refusing ln -s")
[[ "$overlap_arm" == run ]] || skips+=("the unsearchable-operand arm, this account reading past a directory's permissions")
[[ "$under_arm" == run ]] || skips+=("the operand-under-a-file arm, this host reporting no not-a-directory lookup failure")
if [[ ${#skips[@]} -eq 0 ]]; then
    echo "check-tree-terms.test.sh: clean (the arms a case dir cannot reach or may not ship: $arms)"
else
    echo "check-tree-terms.test.sh: clean (the arms a case dir cannot reach or may not ship: $arms; skips declared above: ${skips[*]})"
fi
exit 0
