#!/usr/bin/env bash
# The range mode of check-commit-msg, check-commit-subject and check-tree-terms,
# which a fixture tree cannot hold: the mode reads a repository's history. A
# scratch repository of three commits carries one leaking message and one subject
# that does not parse; each gate must name its commit and nothing else, and the
# range edges must take the exit gate-sdk/SPEC.md §check-commit-msg gives them.
#
# Run by the --run-gate-tests arm (any <tests-dir>/*.test.sh; must exit 0).
set -uo pipefail
source "$(dirname "${BASH_SOURCE[0]}")/../lib/test-hermetic.sh"

DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"   # gate-sdk/

fails=0
tmp="$(mktemp -d)"; trap 'rm -rf "$tmp"' EXIT
repo="$tmp/repo"
mkdir -p "$repo"
printf '%s\n' '# a fixture pattern set' 'unused-[0-9]+' 'leak-[0-9]+' > "$tmp/patterns.list"

commit() {  # $1=message
    printf '%s\n' "$1" >> "$repo/f.txt"
    git -C "$repo" add f.txt && git -C "$repo" commit -q -m "$1"
}

git -C "$repo" init -q
git -C "$repo" config user.email dev@example.com
git -C "$repo" config user.name dev
git -C "$repo" config core.abbrev 7
commit 'feat: the root commit'
root="$(git -C "$repo" rev-parse HEAD)"
commit "$(printf 'fix: carry a body\n\nthis line leaks leak-42 into history')"
leaky="$(git -C "$repo" rev-parse --short HEAD)"
commit 'no type on this subject'
unparsed="$(git -C "$repo" rev-parse --short HEAD)"
leaky_sub="$(git -C "$repo" rev-parse --short HEAD~1)"

run_in_repo() {  # $1=gate  $2..=gate args; prints the gate's output, then its exit on the last line
    local out rc
    out="$(cd "$repo" && gate_run "$1" "$DIR/checks" "${@:2}" 2>&1)"; rc=$?
    printf '%s\n%s\n' "$out" "$rc"
}

expect() {  # $1=label  $2=want-rc  $3=output (rc last)  $4..=substrings the output must hold
    local label="$1" want="$2" out="$3" rc
    rc="${out##*$'\n'}"
    shift 3
    if [[ "$rc" != "$want" ]]; then
        echo "  FAIL [$label]: want exit $want, got $rc -- $out"; fails=$((fails + 1)); return
    fi
    local sub
    for sub in "$@"; do
        grep -qF -- "$sub" <<<"$out" || { echo "  FAIL [$label]: output lacks '$sub': $out"; fails=$((fails + 1)); }
    done
}

# --- check-commit-msg: the leaking commit, its line and its pattern's position ---
out="$(run_in_repo check-commit-msg --range "$root..HEAD" "$tmp/patterns.list")"
expect "msg names the leak" 1 "$out" "$leaky:3: pattern 2"
grep -qF 'leak-42' <<<"$out" && { echo "  FAIL [msg no-echo]: the record printed the matched text: $out"; fails=$((fails + 1)); }
[[ "$(grep -c ': pattern ' <<<"$out")" -eq 1 ]] || { echo "  FAIL [msg one record]: $out"; fails=$((fails + 1)); }
expect "msg names the rewrite" 1 "$out" "git rebase -i <base>"

# --- check-commit-subject: the other commit, never its subject ---
out="$(run_in_repo check-commit-subject --range "$root..HEAD")"
expect "subject names the commit" 1 "$out" "$unparsed: the subject does not parse"
grep -qF "$leaky_sub: the subject" <<<"$out" && { echo "  FAIL [subject one record]: $out"; fails=$((fails + 1)); }
grep -qF 'no type on this subject' <<<"$out" && { echo "  FAIL [subject no-echo]: the record printed the subject: $out"; fails=$((fails + 1)); }

# --- check-commit-subject: a body bound names the commit and the stored line ---
out="$(GATE_SDK_COMMIT_BODY_WIDTH=20 run_in_repo check-commit-subject --range "$root..HEAD")"
expect "subject body width" 1 "$out" "$leaky_sub:3: 36 characters, over the body width 20"

# --- a clean range, an empty one, and the two refusals, for both gates ---
for gate in check-commit-msg check-commit-subject; do
    pats=()
    [[ "$gate" == check-commit-msg ]] && pats=("$tmp/patterns.list")
    out="$(run_in_repo "$gate" --range "$root" "${pats[@]}")"
    expect "$gate clean range" 0 "$out" "clean (1 "
    out="$(run_in_repo "$gate" --range HEAD..HEAD "${pats[@]}")"
    expect "$gate empty range" 0 "$out" "not applicable: 0 commits in HEAD..HEAD"
    out="$(run_in_repo "$gate" --range -x "${pats[@]}")"
    expect "$gate dash value" 2 "$out" "would read as an option"
    out="$(run_in_repo "$gate" --range nope..HEAD "${pats[@]}")"
    expect "$gate unresolvable" 2 "$out" "cannot resolve the range nope..HEAD"
done

# --- check-commit-subject: a trailer outside the permitted keys, under ban ---
commit "$(printf 'fix: carry trailers

Signed-off-by: A <a@example.com>
Reviewed-by: B <b@example.com>')"
trailed="$(git -C "$repo" rev-parse --short HEAD)"
out="$(GATE_SDK_COMMIT_TRAILERS=ban GATE_SDK_COMMIT_TRAILER_KEYS=Signed-off-by run_in_repo check-commit-subject --range HEAD~1..HEAD)"
expect "subject trailer ban" 1 "$out" "$trailed:4: a trailer outside the permitted keys"
grep -qF "Reviewed-by" <<<"$out" && { echo "  FAIL [trailer no-echo]: the record printed the key: $out"; fails=$((fails + 1)); }
out="$(run_in_repo check-commit-subject --range HEAD~1..HEAD)"
expect "subject trailers any" 0 "$out" "clean (1 "

# --- the records knob: a tree with no history, judged through a battery run ---
# The acceptance case: in a tree with no history, `--run --only check-commit-msg`, with the knob
# naming a message that carries a banned pattern, yields a finding.
hrepo="$tmp/hrepo" hgates="$tmp/hgates"
mkdir -p "$hrepo" "$hgates"
git -C "$hrepo" init -q
printf '%s
' check-commit-msg check-commit-subject > "$hgates/gates.list"
rsha=0123456789abcdef0123456789abcdef01234567
printf '%s
fix: carry a body

this line leaks leak-42 into history
\0' "$rsha" > "$tmp/records.bin"
run_history_free() {  # $1=gate  $2=records file; prints the battery output, then its exit on the last line
    local out rc
    out="$(cd "$hrepo" && env GATE_SDK_GATES_DIR="$hgates" GATE_SDK_KIT_DIRS="$DIR" GATE_SDK_TMP_DIR="$tmp/htmp" \
        GATE_SDK_MSG_PATTERN_FILES="$tmp/patterns.list" GATE_SDK_COMMIT_MSG_RECORDS="$2" \
        GATE_SDK_COMMIT_SUBJECT_GRAMMAR=off GATE_SDK_COMMIT_SUBJECT_WIDTH=10 \
        bash "$DIR/bin/run-gates.sh" --run --only "$1" 2>&1)"; rc=$?
    printf '%s
%s
' "$out" "$rc"
}
out="$(run_history_free check-commit-msg "$tmp/records.bin")"
expect "records msg finding" 1 "$out" "0123456:3: pattern 2"
grep -qF 'leak-42' <<<"$out" && { echo "  FAIL [records no-echo]: the record printed the matched text: $out"; fails=$((fails + 1)); }
out="$(run_history_free check-commit-subject "$tmp/records.bin")"
expect "records subject width" 1 "$out" "0123456:1: 17 characters, over the subject width 10"
: > "$tmp/empty.bin"
out="$(run_history_free check-commit-msg "$tmp/empty.bin")"
expect "records empty" 0 "$out"
out="$(cd "$hrepo" && GATE_SDK_COMMIT_MSG_RECORDS="$tmp/empty.bin" gate_run check-commit-msg "$DIR/checks" 2>&1; echo $?)"
expect "records empty line" 0 "$out" "not applicable: 0 records in $tmp/empty.bin"
printf '%s
fix: a
\0XYZ
fix: b
' "$rsha" > "$tmp/malformed.bin"
for gate in check-commit-msg check-commit-subject; do
    out="$(cd "$hrepo" && GATE_SDK_MSG_PATTERN_FILES="$tmp/patterns.list" GATE_SDK_COMMIT_MSG_RECORDS="$tmp/malformed.bin" gate_run "$gate" "$DIR/checks" 2>&1; echo $?)"
    expect "$gate records malformed sha" 2 "$out" "record 2 does not open with a sha"
    out="$(cd "$hrepo" && GATE_SDK_MSG_PATTERN_FILES="$tmp/patterns.list" GATE_SDK_COMMIT_MSG_RECORDS=absent.bin gate_run "$gate" "$DIR/checks" 2>&1; echo $?)"
    expect "$gate records absent" 2 "$out" "not there: absent.bin"
done

# --- check-tree-terms: the lines each commit adds, in a second scratch repository ---
# A term one commit adds and the next removes, a pure rename, a term under a pruned
# directory and a binary change; only the adding commit's line reds.
trepo="$tmp/trepo"
mkdir -p "$trepo"
git -C "$trepo" init -q
git -C "$trepo" config user.email dev@example.com
git -C "$trepo" config user.name dev
git -C "$trepo" config core.abbrev 7
tcommit() {  # $1=message; stages everything first
    git -C "$trepo" add -A && git -C "$trepo" commit -q -m "$1"
}
printf '%s\n' 'a clean line' > "$trepo/a.txt"; tcommit 'feat: the root commit'
troot="$(git -C "$trepo" rev-parse HEAD)"
printf '%s\n' 'this line leaks leak-7' >> "$trepo/a.txt"; tcommit 'feat: add a line'
added="$(git -C "$trepo" rev-parse --short HEAD)"
printf '%s\n' 'a clean line' > "$trepo/a.txt"; tcommit 'fix: remove the line'
removed="$(git -C "$trepo" rev-parse HEAD)"
git -C "$trepo" mv a.txt b.txt; tcommit 'refactor: rename the file'
mkdir -p "$trepo/gate-tests"; printf '%s\n' 'pruned leak-9' > "$trepo/gate-tests/x.txt"; tcommit 'test: a pruned file'
printf 'leak-5\000\001' > "$trepo/b.dat"; tcommit 'feat: a binary file'

run_in_trepo() {  # as run_in_repo, in the second repository
    local out rc
    out="$(cd "$trepo" && gate_run "$1" "$DIR/checks" "${@:2}" 2>&1)"; rc=$?
    printf '%s\n%s\n' "$out" "$rc"
}

out="$(run_in_trepo check-tree-terms --range "$troot..HEAD" "$tmp/patterns.list")"
expect "tree-terms names the adding commit" 1 "$out" "$added:a.txt:2: [TEXT-DENIED]" "git rebase -i <base>"
[[ "$(grep -c ': \[' <<<"$out")" -eq 1 ]] || { echo "  FAIL [tree-terms one record]: $out"; fails=$((fails + 1)); }
grep -qF 'leak-7' <<<"$out" && { echo "  FAIL [tree-terms no-echo]: the record printed the line: $out"; fails=$((fails + 1)); }
out="$(run_in_trepo check-tree-terms --range "$removed..HEAD" "$tmp/patterns.list")"
expect "tree-terms rename, pruned and binary clean" 0 "$out" "clean (3 commit(s) in $removed..HEAD" "1 binary change(s) unread"
out="$(run_in_trepo check-tree-terms --range HEAD..HEAD "$tmp/patterns.list")"
expect "tree-terms empty range" 0 "$out" "not applicable: 0 commits in HEAD..HEAD"
out="$(run_in_trepo check-tree-terms --range -x "$tmp/patterns.list")"
expect "tree-terms dash value" 2 "$out" "would read as an option"

# --- a scoped id judges only the paths its globs match, in the range mode too ---
printf '%s\n' '# rule: DOC-ONLY' '# rule-scope: *.md' 'draft-[0-9]+' > "$tmp/scoped.list"
printf '%s\n' 'draft-1' > "$trepo/c.txt"; printf '%s\n' 'draft-2' > "$trepo/d.md"; tcommit 'docs: a scoped shape'
scoped="$(git -C "$trepo" rev-parse --short HEAD)"
out="$(run_in_trepo check-tree-terms --range HEAD~1..HEAD "$tmp/scoped.list")"
expect "tree-terms scoped range" 1 "$out" "$scoped:d.md:1: [DOC-ONLY]"
grep -qF 'c.txt' <<<"$out" && { echo "  FAIL [tree-terms scope]: an unscoped path was judged: $out"; fails=$((fails + 1)); }

# --- a term added under a pruned path stays clean; the same term under the same
# basename outside that path reds, so the prune is by path and never by basename ---
mkdir -p "$trepo/vendor/kit" "$trepo/docs/kit"
printf '%s\n' 'leak-3' > "$trepo/vendor/kit/n.txt"; printf '%s\n' 'leak-4' > "$trepo/docs/kit/n.txt"; tcommit 'chore: vendor a kit'
vendored="$(git -C "$trepo" rev-parse --short HEAD)"
out="$(GATE_SDK_TREE_TERMS_PRUNE_PATHS=vendor/kit run_in_trepo check-tree-terms --range HEAD~1..HEAD "$tmp/patterns.list")"
expect "tree-terms pruned path range" 1 "$out" "$vendored:docs/kit/n.txt:1: [TEXT-DENIED]"
grep -qF 'vendor/kit' <<<"$out" && { echo "  FAIL [tree-terms pruned path]: a pruned path was judged: $out"; fails=$((fails + 1)); }

# --- the tree scan's own pattern knob holds in the range mode: a commit adding a
# retired word reds under its id, with no positional list ---
printf '%s\n' '# rule: RETIRED-PARCEL' 'parcel' > "$tmp/retired.list"
printf '%s\n' 'ship the parcel' > "$trepo/e.txt"; tcommit 'docs: a retired word'
retired="$(git -C "$trepo" rev-parse --short HEAD)"
out="$(GATE_SDK_TREE_TERMS_PATTERN_FILES="$tmp/retired.list" run_in_trepo check-tree-terms --range HEAD~1..HEAD)"
expect "tree-terms knob range" 1 "$out" "$retired:e.txt:1: [RETIRED-PARCEL]"

# --- an own lexicon's retired name reds in the range mode too, the lexicon tracked ---
printf 'crate\tshipping\tA box of goods.\tcasket\n' > "$trepo/own.lexicon"; tcommit 'chore: a lexicon'
printf '%s\n' 'pack the casket' > "$trepo/f.txt"; tcommit 'docs: a retired name'
lexret="$(git -C "$trepo" rev-parse --short HEAD)"
out="$(GATE_SDK_LEXICONS=own.lexicon run_in_trepo check-tree-terms --range HEAD~2..HEAD "$tmp/patterns.list")"
expect "tree-terms lexicon range" 1 "$out" "$lexret:f.txt:1: [TERM-RETIRED]"
grep -qF 'own.lexicon' <<<"$out" && { echo "  FAIL [tree-terms lexicon exempt]: the lexicon was judged: $out"; fails=$((fails + 1)); }

# --- a commit adding a retired name on a path GATE_SDK_LEXICON_EXEMPT matches stays clean ---
out="$(GATE_SDK_LEXICONS=own.lexicon GATE_SDK_LEXICON_EXEMPT='f.*' run_in_trepo check-tree-terms --range HEAD~1..HEAD "$tmp/patterns.list")"
expect "tree-terms lexicon exempt path range" 0 "$out" "clean (1 commit(s) in HEAD~1..HEAD"

# --- below the root the range mode resolves its knob paths against the toplevel: a
# root-relative pattern file is found and the lexicon stays exempt against patch paths ---
cp "$tmp/patterns.list" "$trepo/pat.list"; mkdir -p "$trepo/sub"; printf '%s\n' 'plain' > "$trepo/sub/keep.txt"; tcommit 'chore: a pattern file and a subdirectory'
out="$(cd "$trepo/sub" && GATE_SDK_MSG_PATTERN_FILES=pat.list GATE_SDK_LEXICONS=own.lexicon gate_run check-tree-terms "$DIR/checks" --range "$lexret~2..$lexret" 2>&1; echo $?)"
expect "tree-terms range below the root" 1 "$out" "$lexret:f.txt:1: [TERM-RETIRED]"
grep -qF 'own.lexicon' <<<"$out" && { echo "  FAIL [tree-terms range below the root]: the lexicon was judged: $out"; fails=$((fails + 1)); }

# --- a knob path is judged from the toplevel too, so below the root only one absent there refuses ---
out="$(cd "$trepo/sub" && GATE_SDK_LEXICONS='own.lexicon gone.lexicon' gate_run check-tree-terms "$DIR/checks" --range "$lexret~2..$lexret" "$tmp/patterns.list" 2>&1; echo $?)"
expect "tree-terms range, a dead lexicon" 2 "$out" "check-tree-terms: GATE_SDK_LEXICONS names nothing on disk: gone.lexicon"
grep -qF 'disk: own.lexicon' <<<"$out" && { echo "  FAIL [tree-terms range, a dead lexicon]: the present one was refused: $out"; fails=$((fails + 1)); }

# --- check-commit-msg reads the ids, so a malformed one is refused at 2 by file and line ---
printf '%s\n' 'leak-[0-9]+' '# rule: lower' > "$tmp/badrule.list"
out="$(run_in_repo check-commit-msg --range "$root..HEAD" "$tmp/badrule.list")"
expect "msg malformed rule" 2 "$out" "badrule.list:2:"

# --- GATE_SDK_COMMIT_MSG_RETIRED=parent: a message is judged against the lexicon of the
# commit it follows, so the retiring commit may name what it retires and the next may not ---
mrepo="$tmp/mrepo"
mkdir -p "$mrepo"
git -C "$mrepo" init -q
git -C "$mrepo" config user.email dev@example.com
git -C "$mrepo" config user.name dev
git -C "$mrepo" config core.abbrev 7
mcommit() {  # $1=message; stages everything first
    git -C "$mrepo" add -A && git -C "$mrepo" commit -q -m "$1"
}
run_in_mrepo() {  # $1=knob value  $2..=gate args; as run_in_repo, with the lexicon named
    local out rc
    out="$(cd "$mrepo" && GATE_SDK_LEXICONS=lex.list GATE_SDK_COMMIT_MSG_RETIRED="$1" gate_run check-commit-msg "$DIR/checks" "${@:2}" 2>&1)"; rc=$?
    printf '%s\n%s\n' "$out" "$rc"
}
write_lexicon() { printf 'crate\tshipping\tA box of goods.\tcasket\tpack ... --tight\n' > "$mrepo/lex.list"; }
printf '%s\n' 'chore: pack the casket' > "$tmp/casket.msg"
write_lexicon   # on disk and in no commit, so the revision alone decides
out="$(run_in_mrepo parent "$tmp/casket.msg" "$tmp/patterns.list")"
expect "retired first commit" 0 "$out" "; 0 retired name(s) read"
rm "$mrepo/lex.list"; printf '%s\n' 'plain' > "$mrepo/a.txt"; mcommit 'feat: the root casket'
write_lexicon
out="$(run_in_mrepo parent "$tmp/casket.msg" "$tmp/patterns.list")"
expect "retired parent lacks the lexicon" 0 "$out" "; 0 retired name(s) read"
mcommit 'chore: retire casket for crate'
retiring="$(git -C "$mrepo" rev-parse --short HEAD)"
out="$(run_in_mrepo parent "$tmp/casket.msg" "$tmp/patterns.list")"
expect "retired hook" 1 "$out" "casket.msg:1: [TERM-RETIRED] casket (now crate)" "in the retired name's place" "re-issue"
printf '%s\n' 'chore: retire casket for crate' > "$tmp/amend.msg"
out="$(run_in_mrepo parent "$tmp/amend.msg" "$tmp/patterns.list")"
expect "retired amend of the retiring commit" 1 "$out" "amend.msg:1: [TERM-RETIRED] casket (now crate)"
printf '%s\n' 'chore: pack the crate' > "$tmp/crate.msg"
out="$(run_in_mrepo parent "$tmp/crate.msg" "$tmp/patterns.list")"
expect "retired hook clean" 0 "$out" "; 2 retired name(s) read"
printf '%s\n' 'chore: pack the crate --tight' > "$tmp/split.msg"
out="$(run_in_mrepo parent "$tmp/split.msg" "$tmp/patterns.list")"
expect "retired split name" 1 "$out" "split.msg:1: [TERM-RETIRED] pack ... --tight (now crate)"
printf '%s\n' 'more' >> "$mrepo/a.txt"; mcommit 'docs: pack the casket'
naming="$(git -C "$mrepo" rev-parse --short HEAD)"
out="$(run_in_mrepo parent --range HEAD "$tmp/patterns.list")"
expect "retired range" 1 "$out" "$naming:1: [TERM-RETIRED] casket (now crate)" "in the retired name's place" "git rebase -i <base>"
[[ "$(grep -c 'TERM-RETIRED' <<<"$out")" -eq 1 ]] || { echo "  FAIL [retired range one record]: the root or the retiring commit was judged: $out"; fails=$((fails + 1)); }
grep -qF "$retiring:" <<<"$out" && { echo "  FAIL [retired retiring commit]: $out"; fails=$((fails + 1)); }
out="$(run_in_mrepo parent --range HEAD~1 "$tmp/patterns.list")"
expect "retired range clean" 0 "$out" "clean (2 commit message(s) in HEAD~1 match none of 2 banned pattern(s); 0 retired name(s) read)"
for value in off ''; do
    out="$(run_in_mrepo "$value" --range HEAD "$tmp/patterns.list")"
    expect "retired value '$value'" 0 "$out" "clean (3 commit message(s) in HEAD match none of 2 banned pattern(s))"
done
out="$(run_in_mrepo tip --range HEAD "$tmp/patterns.list")"
expect "retired unknown value" 2 "$out" "GATE_SDK_COMMIT_MSG_RETIRED must be off|parent (got 'tip')"

# A shallow clone's boundary commit shows no parent though it has one, so a range reaching it
# refuses at 3 naming the unshallow; a range above the boundary still judges against the parent.
git clone -q --depth 2 "file://$mrepo" "$tmp/mshallow"
git -C "$tmp/mshallow" config core.abbrev 7
out="$(cd "$tmp/mshallow" && GATE_SDK_LEXICONS=lex.list GATE_SDK_COMMIT_MSG_RETIRED=parent gate_run check-commit-msg "$DIR/checks" --range HEAD "$tmp/patterns.list" 2>&1; echo $?)"
expect "retired shallow boundary" 3 "$out" "$retiring sits on this shallow clone's boundary" "git fetch --unshallow"
out="$(cd "$tmp/mshallow" && GATE_SDK_LEXICONS=lex.list GATE_SDK_COMMIT_MSG_RETIRED=parent gate_run check-commit-msg "$DIR/checks" --range HEAD~1..HEAD "$tmp/patterns.list" 2>&1; echo $?)"
expect "retired above the shallow boundary" 1 "$out" "$naming:1: [TERM-RETIRED] casket (now crate)"

# A parent holding the lexicon as a link refuses; the index entry is written directly, so
# the case needs no symlink privilege and runs on every platform.
linkoid="$(printf 'elsewhere.list' | git -C "$mrepo" hash-object -w --stdin)"
git -C "$mrepo" rm -q --cached lex.list
git -C "$mrepo" update-index --add --cacheinfo "120000,$linkoid,lex.list"
git -C "$mrepo" commit -q -m 'chore: link the lexicon'
linked="$(git -C "$mrepo" rev-parse --short HEAD)"
git -C "$mrepo" commit -q --allow-empty -m 'docs: after the link'
out="$(run_in_mrepo parent --range HEAD~1..HEAD "$tmp/patterns.list")"
expect "retired link parent" 2 "$out" "$linked holds as a symbolic link: lex.list" "start the range after $linked"
git -C "$mrepo" rm -q --cached lex.list
printf 'crate\tshipping\n' > "$mrepo/lex.list"; mcommit 'chore: a malformed lexicon'
malformed="$(git -C "$mrepo" rev-parse --short HEAD)"
git -C "$mrepo" commit -q --allow-empty -m 'docs: after the malformed lexicon'
out="$(run_in_mrepo parent --range HEAD~1..HEAD "$tmp/patterns.list")"
expect "retired malformed parent" 2 "$out" "$malformed:lex.list:1: the row has fewer than three tab-separated fields"

# --- a records run under parent says the arm read nothing ---
printf '%s\nfix: a clean record\n\0' "$rsha" > "$tmp/clean.bin"
out="$(cd "$hrepo" && GATE_SDK_MSG_PATTERN_FILES="$tmp/patterns.list" GATE_SDK_COMMIT_MSG_RECORDS="$tmp/clean.bin" GATE_SDK_COMMIT_MSG_RETIRED=parent gate_run check-commit-msg "$DIR/checks" 2>&1; echo $?)"
expect "retired records unjudged" 0 "$out" "retired names unjudged: records carry no parent"

if [[ "$fails" -gt 0 ]]; then
    echo "commit-msg-range.test: $fails assertion(s) failed"
    exit 1
fi
echo "commit-msg-range.test: ok (leak record without its text; unparsed subject named; body width named; trailer outside the permitted keys named; records judged in a tree with no history, with their empty, malformed and absent edges; clean, empty, dash and unresolvable ranges; added lines per commit, rename, pruned and binary clean; a scoped id judging its paths alone; a pruned path skipped and its basename elsewhere judged; a retired word under the tree scan's own pattern knob; an own lexicon's retired name, the lexicon exempt; a retired name on an exempt path clean; a run below the root resolving its knob paths against the toplevel; a malformed rule id refused; an own lexicon's retired name judged against the parent's lexicon in the hook and range modes, the retiring, root and first commits clean, an amend red, a shallow boundary refused and a range above it judged, a link or malformed parent refused, off and empty silent, an unknown value refused, records unjudged)"
exit 0
