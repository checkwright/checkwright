#!/usr/bin/env bash
# spec: guard-kit/SPEC.md §The generic ruleset — rule `worktree_confinement` where the decision table cannot stand: a session inside a linked worktree, one whose transcript declares its root, and layouts git keeps apart from the work tree
set -uo pipefail
source "$(dirname "${BASH_SOURCE[0]}")/../../gate-sdk/lib/test-hermetic.sh"

BIN="$GATE_SDK_NATIVE_BIN"
[[ -x "$BIN" ]] || { echo "worktree-confinement.test: the gate binary $BIN is absent — build it first"; exit 2; }
BIN="$(cd "$(dirname "$BIN")" && pwd -P)/$(basename "$BIN")"

tmp="$(cd "$(mktemp -d)" && pwd -P)"
trap 'rm -rf "$tmp"' EXIT
fails=0
checks=0

lay() {  # $1=directory [$2..=git init options] — a main checkout with a linked worktree beside it
    local d="$1"
    shift
    git init -q -b main "$@" "$d"
    printf '.tmp/\n.workflow/*.log\n' >"$d/.gitignore"
    printf 'a\n' >"$d/a.md"
    git -C "$d" add -A
    git -C "$d" -c user.name=t -c user.email=t@example.invalid commit -qm seed
    git -C "$d" worktree add -q -b "side-$(basename "$d")" "$d-linked"
    mkdir -p "$d/.tmp" "$d-linked/.tmp" "$d/.workflow" "$d-linked/.workflow"
}
json() { local c="${1//\\/\\\\}"; printf '%s' "${c//\"/\\\"}"; }
want() {  # $1=label $2=block|pass $3=hook's directory $4=payload cwd $5=command [$6=extra payload fields, $7=text the block carries]
    checks=$((checks + 1))
    local rc got=pass
    (cd "$3" && printf '{"tool_name":"Bash","cwd":"%s",%s"tool_input":{"command":"%s"}}' "$(json "$4")" "${6:-}" "$(json "$5")" \
        | GUARD_KIT_KNOB_FILE="${KNOBS:-$tmp/none.knobs}" "$BIN" --hook shell-guard >"$tmp/out" 2>"$tmp/err")
    rc=$?
    [[ "$rc" == 2 ]] && got=block
    if [[ "$got" != "$2" ]] || { [[ "$got" == block ]] && ! grep -qF -- "${7:-[worktree_confinement]}" "$tmp/err"; }; then
        echo "  FAIL [$1]: '$5' from $4 — want $2, got: $(cat "$tmp/out" "$tmp/err")"
        fails=$((fails + 1))
    fi
}
: >"$tmp/none.knobs"

# --- a session in the linked worktree, nothing declared: its own tree is its root
m="$tmp/m" l="$tmp/m-linked"
lay "$m"
want main-write    block "$l" "$l" "echo x > $m/a.md"
want main-relative block "$l" "$l" "echo x > ../m/a.md"
want main-tee      block "$l" "$l" "ls | tee $m/b.md"
want main-copy     block "$l" "$l" "cp a.md $m/b.md"
want main-git      block "$l" "$l" "git -C $m commit -m x"
want main-journal  pass  "$l" "$l" "echo x >> $m/.tmp/journal.md"
want main-read     pass  "$l" "$l" "cat $m/a.md > b.md"
want own-write     pass  "$l" "$l" "echo x > a.md"
want own-stash     pass  "$l" "$l" "git stash"
want own-commit    pass  "$l" "$l" "git commit -m x"
want main-session  pass  "$m" "$m" "echo x > a.md"

# --- the fall-through log lands in the main checkout, whichever tree the session stands in
checks=$((checks + 1))
grep -qF 'git stash' "$m/.workflow/prompt-friction.log" 2>/dev/null && [[ ! -e "$l/.workflow/prompt-friction.log" ]] \
    || { echo "  FAIL [log-home]: the linked worktree's fall-through is not in the main checkout's log"; fails=$((fails + 1)); }

# --- a root declared by the dispatch, read from the child's transcript while the shell stands in the main checkout
session="$tmp/session"
declare_root() {  # $1=child id $2=declared value
    mkdir -p "$session/subagents"
    printf '{"type":"user","message":{"role":"user","content":"do the task\\nconfinement-root: %s\\n"}}\n' "$2" >"$session/subagents/agent-$1.jsonl"
}
child() { printf '"agent_id":"%s","transcript_path":"%s.jsonl",' "$1" "$session"; }
declare_root good "$l"
declare_root bad "relative/path"
want declared-main  block "$m" "$m" "echo x > a.md" "$(child good)"
want declared-own   pass  "$m" "$m" "echo x > $l/a.md" "$(child good)"
want declared-cd    pass  "$m" "$m" "cd $l && echo x > a.md" "$(child good)"
want declared-env   pass  "$m" "$m" "env -C $l git commit -m x" "$(child good)"
want declared-read  pass  "$m" "$m" "grep -rn x ." "$(child good)"
want declared-run   pass  "$m" "$m" "cd $l && bash $m/run.sh --check" "$(child good)"
want malformed-main block "$m" "$m" "echo x > a.md" "$(child bad)" "malformed"
want malformed-read pass  "$m" "$m" "cat a.md" "$(child bad)"
want untold-main    pass  "$m" "$m" "echo x > a.md" "$(child absent)"

# --- a link's text is no write target, so one pointing anywhere is made where it is named
mkdir -p "$l/a"
want link-text      pass  "$l" "$l" "ln -s ../m/c a/link"
want link-text-abs  pass  "$m" "$m" "ln -s ../b/c $l/a/link" "$(child good)"
want link-into-main block "$l" "$l" "ln -s ../a.md $m/link"

# --- a write is judged where a link leads; Git Bash's `ln -s` copies
case "${OSTYPE:-}" in msys* | cygwin* | win32*) echo "worktree-confinement.test: link cases skipped (this shell's ln -s makes copies)" ;; *)
    ln -s "$m" "$l/into"
    ln -s "$m/a.md" "$l/file.md"
    ln -s "$m/new.md" "$l/dangling.md"
    for c in "rm into/a.md" "rm -r into/sub" "cp a.md into/b.md" "cp a.md into" "cp a.md file.md" "ls | tee into/b.md" \
        "ls | tee dangling.md" "touch into/b.md" "touch file.md" "mkdir into/d" "mkdir -p into/d/e" "echo x > file.md"; do
        want "link $c"     block "$l" "$l" "$c"
        want "declared $c" block "$m" "$m" "cd $l && $c" "$(child good)"
    done
    want link-removed      pass "$l" "$l" "rm into"
    want link-read         pass "$l" "$l" "cp into/a.md b.md"
    ;;
esac

# --- GUARD_KIT_UNREAD_ROOT = refuse holds a child whose declaration cannot be read
printf 'GUARD_KIT_UNREAD_ROOT = refuse\n' >"$tmp/refuse.knobs"
KNOBS="$tmp/refuse.knobs" want refuse-untold block "$m" "$m" "echo x > a.md" "$(child absent)"
KNOBS="$tmp/refuse.knobs" want refuse-read   pass  "$m" "$m" "cat a.md" "$(child absent)"
KNOBS="$tmp/refuse.knobs" want refuse-parent pass  "$m" "$m" "echo x > a.md"

# --- the main work tree is git's own answer for a separated git directory and for a submodule
lay "$tmp/sep" --separate-git-dir "$tmp/sep.git"
declare_root sep "$tmp/sep-linked"
want separate-main block "$tmp/sep" "$tmp/sep" "echo x > a.md" "$(child sep)"
want separate-own  pass  "$tmp/sep-linked" "$tmp/sep-linked" "echo x > a.md" "$(child sep)"
git -C "$m" -c protocol.file.allow=always submodule add -q "$tmp/sep" sub 2>/dev/null
git -C "$m/sub" worktree add -q -b subside "$tmp/sub-linked"
declare_root sub "$tmp/sub-linked"
want submodule-main block "$tmp/sub-linked" "$tmp/sub-linked" "echo x > $m/sub/a.md" "$(child sub)"
want submodule-own  pass  "$tmp/sub-linked" "$tmp/sub-linked" "echo x > a.md" "$(child sub)"

if [[ "$fails" -gt 0 ]]; then
    echo "worktree-confinement.test: $fails of $checks assertion(s) failed"
    exit 1
fi
echo "worktree-confinement.test: ok ($checks assertions; a session in a linked worktree and a child whose transcript declares a root write in that root and the shared scratch directory and nowhere in the main checkout, reads of it pass, a malformed root holds every write there, and the log keeps its one home)"
exit 0
