#!/usr/bin/env bash
# spec: guard-kit/SPEC.md §check-door-binding — assertion C's fail-closed exits, a pruned directory's
# among them, its read of a submodule and of a conflicted file, and of an entry the designated project
# holds. A fixture pair asserts exit 0 against exit 1 over one tree that is no git repository of its own.
#
# Run by the --run-gate-tests arm (any <tests-dir>/*.test.sh; must exit 0).
set -uo pipefail
source "$(dirname "${BASH_SOURCE[0]}")/../../gate-sdk/lib/test-hermetic.sh"

CHECKS_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/../checks" && pwd)"

fails=0
checks=0
tmp="$(mktemp -d)"
trap 'chmod -R u+rwX "$tmp" 2>/dev/null; rm -rf "$tmp"' EXIT

# A sandbox repository with one kit root, so assertions A and B have a corpus
# they pass on and only C's configured entry decides the exit.
mkdir -p "$tmp/alpha-kit"
printf '# alpha-kit\n\nNothing here names a door.\n' >"$tmp/alpha-kit/README.md"
printf 'GATE_SDK_KIT_DIRS = alpha-kit\n' >"$tmp/gate-sdk.knobs"
git -C "$tmp" init -q
git -C "$tmp" add -A
git -C "$tmp" -c user.email=t@t -c user.name=t commit -qm seed

want() {  # $1=label $2=roots-entries, one a line $3=want-rc $4=want-substring $5..=env assignments
    checks=$((checks + 1))
    local out rc entry
    while IFS= read -r entry; do printf 'GUARD_KIT_DOOR_ROOTS[] = %s\n' "$entry"; done <<<"$2" >"$tmp/guard.knobs"
    out="$(
        cd "$tmp" || exit 2
        gate_env "GUARD_KIT_KNOB_FILE=$tmp/guard.knobs" "GATE_SDK_KNOB_FILE=$tmp/gate-sdk.knobs" "${@:5}"
        gate_run check-door-binding "$CHECKS_DIR" . 2>&1
    )"
    rc=$?
    if [[ "$rc" != "$3" ]]; then
        echo "  FAIL [$1]: entry '$2' gave rc=$rc, want $3 — $out"
        fails=$((fails + 1))
    elif [[ "$out" != *"$4"* ]]; then
        echo "  FAIL [$1]: the output did not name '$4': $out"
        fails=$((fails + 1))
    fi
}

# --- the control: a tracked file entry resolves and the gate runs, which is what
# makes the two refusals below about the entry rather than about the file form
want "tracked-file-entry" "alpha-kit/README.md" 0 "configured surface(s) swept"

# --- a configured entry that is neither a tracked file nor a directory
want "absent-entry" "no/such/page.md" 2 "resolves to neither a tracked file nor a directory"

# --- present on disk but untracked is the same refusal: the corpus is the tracked
# tree, so an untracked entry is a misconfiguration and never a vacuous clean
printf 'untracked\n' >"$tmp/loose.md"
want "untracked-entry" "loose.md" 2 "resolves to neither a tracked file nor a directory"
mkdir -p "$tmp/loose"; printf 'untracked\n' >"$tmp/loose/page.md"
want "untracked-directory" $'alpha-kit/README.md\nloose' 2 "entry 'loose' is a directory with no tracked file"
rm -rf "$tmp/loose"

# --- a directory whose every tracked file lies under the prune sweeps nothing, so it is refused as
# an empty one is; one page beside the pruned directory makes it an entry again
mkdir -p "$tmp/fixtures/gate-tests"
printf 'bash gate-sdk/bin/run-gates.sh --run-demo\n' >"$tmp/fixtures/gate-tests/page.md"
git -C "$tmp" add fixtures
want "pruned-directory" $'alpha-kit/README.md\nfixtures' 2 "entry 'fixtures' is a directory whose every tracked file on disk lies under a pruned directory"
want "pruned-directory-itself" "fixtures/gate-tests" 2 "entry 'fixtures/gate-tests' is a directory whose every"
printf '# page\n\nNo door.\n' >"$tmp/fixtures/page.md"
git -C "$tmp" add fixtures/page.md
want "pruned-beside-a-page" "fixtures" 0 "1 configured surface(s) swept"

# --- a submodule is another repository's tree: a directory holding one is judged on its own files,
# and a directory holding nothing else has no tracked file
mkdir -p "$tmp/held/sub" "$tmp/bare/sub"
for sub in held/sub bare/sub; do
    printf 'bash gate-sdk/bin/run-gates.sh --run-demo\n' >"$tmp/$sub/page.md"
    git -C "$tmp/$sub" init -q
    git -C "$tmp/$sub" add -A
    git -C "$tmp/$sub" -c user.email=t@t -c user.name=t commit -qm sub
done
printf '# page\n\nNo door.\n' >"$tmp/held/page.md"
git -C "$tmp" -c advice.addEmbeddedRepo=false add held bare 2>/dev/null
[[ "$(git -C "$tmp" ls-files -s held bare | grep -c '^160000 ')" == 2 ]] || { echo "door-binding-corpus.test: the sandbox holds no submodule entry"; exit 2; }
want "submodule-beside-a-page" "held" 0 "1 configured surface(s) swept"
want "submodule-alone" $'alpha-kit/README.md\nbare' 2 "entry 'bare' is a directory with no tracked file"
printf '# page\n\nbash gate-sdk/bin/run-gates.sh --run-demo\n' >"$tmp/held/page.md"
want "submodule-beside-a-door" "held" 1 "  held/page.md:3: "

# --- a tracked link to a directory is no page: git tracks no file under it
mkdir -p "$tmp/linking"
if ln -s ../held "$tmp/linking/away" 2>/dev/null && [[ -L "$tmp/linking/away" ]]; then
    git -C "$tmp" add linking
    want "linked-directory-alone" $'alpha-kit/README.md\nlinking' 2 "entry 'linking' is a directory with no tracked file"
    printf '# page\n\nNo door.\n' >"$tmp/linking/page.md"
    git -C "$tmp" add linking
    want "linked-directory-beside-a-page" "linking" 0 "1 configured surface(s) swept"
    git -C "$tmp" rm -rqf --cached linking
else
    echo "  note: skipping the linked-directory cases — this host makes no symbolic link"
fi
rm -rf "$tmp/linking"

# --- a page beside the pruned directory that is tracked and gone from disk is no file to sweep
rm "$tmp/fixtures/page.md"
want "pruned-beside-a-deleted-page" "fixtures" 2 "whose every tracked file on disk lies under a pruned directory"

# --- a file entry in a merge conflict, which the index lists once per stage, is one page
mkdir -p "$tmp/torn"
printf '# page\n\nNo door.\n' >"$tmp/torn/page.md"
blob="$(git -C "$tmp" hash-object -w torn/page.md)"
printf '100644 %s 1\ttorn/page.md\n100644 %s 2\ttorn/page.md\n100644 %s 3\ttorn/page.md\n' "$blob" "$blob" "$blob" \
    | git -C "$tmp" update-index --index-info
[[ "$(git -C "$tmp" ls-files -u torn | wc -l)" -eq 3 ]] || { echo "door-binding-corpus.test: the sandbox holds no conflicted entry"; exit 2; }
want "conflicted-file" "torn/page.md" 0 "1 configured surface(s) swept"
want "conflicted-file-directory" "torn" 0 "1 configured surface(s) swept"
printf '# page\n\nbash gate-sdk/bin/run-gates.sh --run-demo\n' >"$tmp/torn/page.md"
want "conflicted-file-door" "torn/page.md" 1 "  torn/page.md:3: "
git -C "$tmp" rm -rqf --cached fixtures held bare torn 2>/dev/null
rm -rf "$tmp/torn"
rm -rf "$tmp/fixtures" "$tmp/held" "$tmp/bare"

# --- an unreadable configured surface: exit 3 rather than a clean over a corpus
# the gate could not read. Skipped for a caller that reads a mode-000 file anyway.
mkdir -p "$tmp/locked"
printf 'bash gate-sdk/bin/run-gates.sh --run-demo\n' >"$tmp/locked/page.md"
git -C "$tmp" add -A
git -C "$tmp" -c user.email=t@t -c user.name=t commit -qm locked
chmod 000 "$tmp/locked/page.md"
if head -c1 "$tmp/locked/page.md" >/dev/null 2>&1; then
    echo "  note: skipping the unreadable-surface case — this caller reads a mode-000 file"
else
    want "unreadable-surface" "locked" 3 "unreadable corpus file"
fi
chmod 644 "$tmp/locked/page.md"

# spec: gate-sdk/SPEC.md §Layout and configuration — an entry under the workflow directory is the
# designated project's and every other the tree's: the tree holds the page and no declarations file,
# the project the declarations file and no page. A door in each reds under the path its holder spells.
state="$(mktemp -d)"
trap 'chmod -R u+rwX "$tmp" 2>/dev/null; rm -rf "$tmp" "$state"' EXIT
mkdir -p "$state/.workflow" "$tmp/docs"
git -C "$state" init -q
printf '# declarations\n\nbash gate-sdk/bin/run-gates.sh --run-demo\n' >"$state/.workflow/declared.md"
printf '# page\n\nNo door.\n' >"$tmp/docs/page.md"
git -C "$state" add -A
git -C "$tmp" add docs
split=$'docs\n.workflow/declared.md'
printf 'GATE_SDK_KIT_DIRS = %s\n' "$tmp/alpha-kit" >"$tmp/gate-sdk.knobs"
want "state-entry-undesignated" "$split" 2 "entry '.workflow/declared.md' resolves to neither"
want "state-entry-door" "$split" 1 "  .workflow/declared.md:3: bash gate-sdk/bin/run-gates.sh --run-demo" "GATE_SDK_PROJECT=$state"
want "state-directory-door" $'docs\n.workflow' 1 "  .workflow/declared.md:3: " "GATE_SDK_PROJECT=$state"
printf '# declarations\n' >"$state/.workflow/declared.md"
want "state-entry-clean" "$split" 0 "2 configured surface(s) swept" "GATE_SDK_PROJECT=$state"
printf '# page\n\nbash gate-sdk/bin/run-gates.sh --run-demo\n' >"$tmp/docs/page.md"
want "subject-page-still-swept" "$split" 1 "  docs/page.md:3: " "GATE_SDK_PROJECT=$state"
want "state-entry-nobody-holds" ".workflow/absent.md" 2 "entry '$state/.workflow/absent.md' resolves to neither" "GATE_SDK_PROJECT=$state"
# The project's repository standing inside the tree, or around it, is read the same way.
work='' project=''; sweep="$tmp"
for shape in nested-project nested-worktree submodule-project nested-subject submodule-subject linked-worktree; do
    gate_pair "$state/pair" "$shape"
    mkdir -p "$project/.workflow" "$work/docs" "$work/alpha-kit"
    printf '# alpha-kit\n' >"$work/alpha-kit/README.md"
    printf '# page\n\nNo door.\n' >"$work/docs/page.md"
    printf '# declarations\n\nbash gate-sdk/bin/run-gates.sh --run-demo\n' >"$project/.workflow/declared.md"
    git -C "$project" add .workflow; git -C "$work" add docs alpha-kit
    tmp="$work"
    printf 'GATE_SDK_KIT_DIRS = %s\n' "$work/alpha-kit" >"$work/gate-sdk.knobs"
    want "$shape-directory-door" $'docs\n.workflow' 1 "  .workflow/declared.md:3: " "GATE_SDK_PROJECT=$project"
    want "$shape-absolute-entry-undesignated" $'docs\n'"$project/.workflow" 1 "  .workflow/declared.md:3: "
    printf '# declarations\n' >"$project/.workflow/declared.md"
    want "$shape-directory-clean" $'docs\n.workflow' 0 "2 configured surface(s) swept" "GATE_SDK_PROJECT=$project"
    case "$shape" in nested-project | nested-worktree | submodule-project)
        want "$shape-root" $'docs\nstate' 2 "entry 'state' is a directory with no tracked file"
        want "$shape-root-absolute" $'docs\n'"$project" 2 "entry '$project' is a directory with no tracked file" ;;
    esac
done
gate_pair "$state/pair" nested-project
mkdir -p "$project/.workflow" "$work/alpha-kit"
printf '# alpha-kit\n' >"$work/alpha-kit/README.md"; git -C "$work" add alpha-kit
rm -rf "$project/.git"; printf 'gitdir: %s/absent\n' "$state" >"$project/.git"
tmp="$work"; printf 'GATE_SDK_KIT_DIRS = %s\n' "$work/alpha-kit" >"$work/gate-sdk.knobs"
want "nested-project-unreadable" .workflow 3 "marks a repository" "GATE_SDK_PROJECT=$project"
tmp="$sweep"
bare="$(mktemp -d)"
trap 'chmod -R u+rwX "$tmp" 2>/dev/null; rm -rf "$tmp" "$state" "$bare"' EXIT
mkdir -p "$bare/.workflow"
printf '# declarations\n' >"$bare/.workflow/declared.md"
want "state-directory-in-no-repository" ".workflow" 2 "resolves to neither" "GATE_SDK_PROJECT=$bare"

echo "door-binding-corpus: $checks check(s), $fails failure(s)"
[[ "$fails" -eq 0 ]]
