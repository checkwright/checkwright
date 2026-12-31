#!/usr/bin/env bash
# spec: guard-kit/SPEC.md §The declared confinement root — the write-confinement-guard member driven with Write, Edit, MultiEdit and NotebookEdit payloads over a main checkout and a linked worktree this suite builds, with child transcripts under a sandbox sessions dir, which no decision-table row can carry
set -uo pipefail
source "$(dirname "${BASH_SOURCE[0]}")/../../gate-sdk/lib/test-hermetic.sh"

BIN="$GATE_SDK_NATIVE_BIN"
[[ -x "$BIN" ]] || { echo "write-confinement-guard.test: the gate binary $BIN is absent — build it first"; exit 2; }
BIN="$(cd "$(dirname "$BIN")" && pwd -P)/$(basename "$BIN")"

SANDBOX="$(cd "$(mktemp -d)" && pwd -P)"
trap 'rm -rf "$SANDBOX"' EXIT

fails=0
checks=0
project=""

main="$SANDBOX/main"
mkdir -p "$main/docs"
printf 'foo\n' >"$main/docs/a.md"
printf '.tmp/\n.claude/worktrees/\n' >"$main/.gitignore"
git -C "$main" init -q -b main
git -C "$main" -c user.email=t@example.invalid -c user.name=t add -A
git -C "$main" -c user.email=t@example.invalid -c user.name=t commit -qm seed
mkdir -p "$main/.tmp"
wt="$main/.claude/worktrees/agent-01"
git -C "$main" worktree add -q -b agent-branch "$wt" HEAD
mkdir -p "$SANDBOX/elsewhere"
: >"$SANDBOX/defaults.knobs"

sessions="$SANDBOX/sessions"
mkdir -p "$sessions/s1/subagents"
child() {  # $1=child id $2=prompt — the child's transcript, its first user record the prompt
    printf '{"parentUuid":null,"isSidechain":true,"type":"user","message":{"role":"user","content":"%s"}}\n' "$2" \
        >"$sessions/s1/subagents/agent-$1.jsonl"
}
child declared 'do the task\nconfinement-root: '"$wt"'\n'
child relative 'confinement-root: .claude/worktrees/agent-01'
child twice 'confinement-root: '"$wt"'\nconfinement-root: '"$SANDBOX/elsewhere"
child unconfined 'confinement-root: '"$main"
child plain 'do the task'
# $1=child id $2=child id — $2's transcript opening on two attachment records, as a harness writes one
# dispatched with queued messages ahead of its prompt
led() {
    { printf '{"type":"attachment","attachment":{"type":"queued_command","prompt":"a queued note"}}\n%.0s' 1 2
      cat "$sessions/s1/subagents/agent-$1.jsonl"; } >"$sessions/s1/subagents/agent-$2.jsonl"
}
led declared led-declared
led plain led-plain
printf '{"type":"attachment","attachment":{"type":"queued_command","prompt":"a queued note"}}\n' >"$sessions/s1/subagents/agent-promptless.jsonl"

# $1=tool $2=path $3=cwd [$4=child id] — the payload, the path under the field the tool writes through
payload() {
    local field=file_path ids=""
    [[ "$1" == NotebookEdit ]] && field=notebook_path
    [[ -n "${4:-}" ]] && ids="\"agent_id\":\"$4\",\"transcript_path\":\"$sessions/s1.jsonl\","
    printf '{"tool_name":"%s","cwd":"%s",%s"tool_input":{"%s":"%s","content":"x"}}' "$1" "$3" "$ids" "$field" "$2"
}

# $1=label $2=knob file $3=want rc $4=payload $5=directory run from [$6=text the output carries]
want() {
    checks=$((checks + 1))
    local rc
    (cd "$5" && printf '%s' "$4" | GUARD_KIT_KNOB_FILE="$2" GATE_SDK_PROJECT="$project" "$BIN" --hook write-confinement-guard >"$SANDBOX/out" 2>"$SANDBOX/err")
    rc=$?
    if [[ "$rc" != "$3" ]]; then
        echo "  FAIL [$1]: rc=$rc, want $3 — $(cat "$SANDBOX/out" "$SANDBOX/err")"
        fails=$((fails + 1))
    elif [[ -n "${6:-}" ]] && ! grep -qF -- "$6" "$SANDBOX/out" "$SANDBOX/err"; then
        echo "  FAIL [$1]: the output did not carry '$6': $(cat "$SANDBOX/out" "$SANDBOX/err")"
        fails=$((fails + 1))
    fi
}

k="$SANDBOX/defaults.knobs"
refused="so this write is refused"
declared="confined from. Your own root is $wt, the confinement-root: line"

# a declared child, run from the main checkout
want decl-write         "$k" 2 "$(payload Write "$main/docs/x.md" "$main" declared)" "$main" "$declared"
want decl-edit-relative "$k" 2 "$(payload Edit docs/a.md "$main" declared)" "$main" "resolves to $main/docs/a.md"
want decl-multiedit     "$k" 2 "$(payload MultiEdit "$main/docs/a.md" "$main" declared)" "$main" "$refused"
want decl-notebook      "$k" 2 "$(payload NotebookEdit "$main/docs/n.ipynb" "$main" declared)" "$main" "$refused"
want decl-traversal     "$k" 2 "$(payload Write "$wt/../../../docs/x.md" "$main" declared)" "$main" "resolves to $main/docs/x.md"
want decl-corrective    "$k" 2 "$(payload Write "$main/docs/x.md" "$main" declared)" "$main" "the same file under your own root, $wt/docs/x.md"
want decl-under-root    "$k" 0 "$(payload Write "$wt/docs/x.md" "$main" declared)" "$main"
want decl-nested        "$k" 0 "$(payload Edit "$wt/docs/deep/er/x.md" "$main" declared)" "$main"
want decl-journal       "$k" 0 "$(payload Write "$main/.tmp/journal.md" "$main" declared)" "$main"
want decl-elsewhere     "$k" 0 "$(payload Write "$SANDBOX/elsewhere/x.md" "$main" declared)" "$main"
want decl-read-tool     "$k" 0 '{"tool_name":"Read","agent_id":"declared","tool_input":{"file_path":"'"$main"'/docs/a.md"}}' "$main"

# the main checkout is the repository holding the payload's working directory, not the hook's own:
# from a sibling repository the hook's project lies outside it, and from a directory no repository
# holds the hook's own repository stands
sib="$SANDBOX/sib"
mkdir -p "$sib/docs" "$sib/task"
git init -q -b main "$sib"
child sibling 'confinement-root: '"$sib/task"
want sib-hook-repo      "$k" 0 "$(payload Write "$main/docs/x.md" "$sib" sibling)" "$main"
want sib-own-repo       "$k" 2 "$(payload Write "$sib/docs/x.md" "$sib" sibling)" "$main" "Your own root is $sib/task"
want sib-under-root     "$k" 0 "$(payload Write "$sib/task/x.md" "$sib" sibling)" "$main"
want no-repo-cwd        "$k" 2 "$(payload Write "$main/docs/x.md" "$SANDBOX/elsewhere" declared)" "$main" "$declared"

# a root in another repository keys the main checkout to that repository, from the main checkout too,
# whose own main checkout stays held outside its scratch dir; a work repository's linked worktree placed
# under the main checkout's ignored directory keys to the work repository, and a linked worktree of the
# main checkout's own repository to it, as the declared child above holds
child across 'confinement-root: '"$sib/task"
want cross-root-repo    "$k" 2 "$(payload Write "$sib/docs/x.md" "$main" across)" "$main" "Your own root is $sib/task"
want cross-under-root   "$k" 0 "$(payload Write "$sib/task/x.md" "$main" across)" "$main"
want cross-held-cwd     "$k" 2 "$(payload Write "$main/docs/x.md" "$main" across)" "$main" "Your own root is $sib/task"
want cross-journal      "$k" 0 "$(payload Write "$main/.tmp/journal.md" "$main" across)" "$main"
work="$SANDBOX/work"
mkdir -p "$work/docs"
printf 'foo\n' >"$work/docs/a.md"
git -C "$work" init -q -b main
git -C "$work" -c user.email=t@example.invalid -c user.name=t add -A
git -C "$work" -c user.email=t@example.invalid -c user.name=t commit -qm seed
placed="$main/.claude/worktrees/work-01"
git -C "$work" worktree add -q -b work-branch "$placed" HEAD
child placed 'confinement-root: '"$placed"
want placed-work-main   "$k" 2 "$(payload Write "$work/docs/x.md" "$main" placed)" "$main" "Your own root is $placed"
want placed-under-root  "$k" 0 "$(payload Write "$placed/docs/x.md" "$main" placed)" "$main"
want placed-held-cwd    "$k" 2 "$(payload Write "$main/docs/x.md" "$main" placed)" "$main" "Your own root is $placed"

# under a project designation the scratch homes are the configuration root's, as rule
# worktree_confinement takes them: the designated repository's scratch dir passes and the working
# directory's main checkout's is no scratch home in its place
project="$sib"
want designated-journal     "$k" 0 "$(payload Write "$sib/.tmp/journal.md" "$main" across)" "$main"
want designated-cwd-scratch "$k" 2 "$(payload Write "$main/.tmp/journal.md" "$main" across)" "$main" "your journal under $sib/.tmp instead"
want designated-wt-scratch  "$k" 2 "$(payload Write "$main/.tmp/journal.md" "$wt")" "$wt" "your journal under $sib/.tmp instead"
project=""

# no child id in the main checkout, and a child declaring the main checkout, are unconfined
want main-no-child      "$k" 0 "$(payload Write "$main/docs/x.md" "$main")" "$main"
want main-unconfined    "$k" 0 "$(payload Write "$main/docs/x.md" "$main" unconfined)" "$main"

# a linked worktree confines with no declaration
want wt-into-main       "$k" 2 "$(payload Write "$main/docs/x.md" "$wt")" "$wt" "confined from. Your own root is $wt, the linked worktree this session runs in"
want wt-own             "$k" 0 "$(payload Write "$wt/docs/x.md" "$wt")" "$wt"
want wt-journal         "$k" 0 "$(payload Write "$main/.tmp/journal.md" "$wt")" "$wt"
# off Windows a backslash is a filename byte: the own root or the scratch dir with one after it is a
# file beside that directory, in the main checkout, and a word led by one is relative, never rooted
case "${OSTYPE:-}" in msys* | cygwin* | win32*) ;; *)
    want wt-backslash-own     "$k" 2 "$(payload Write "$wt\\\\outside" "$wt")" "$wt" "$refused"
    want wt-backslash-scratch "$k" 2 "$(payload Write "$main/.tmp\\\\j.md" "$wt")" "$wt" "$refused"
    want decl-backslash-led   "$k" 2 "$(payload Write "\\\\notes.md" "$main" declared)" "$main" "resolves to $main/\\notes.md"
    want decl-backslash-dir   "$k" 2 "$(payload Write "\\\\docs\\\\x.md" "$main" declared)" "$main" "resolves to $main/\\docs\\x.md"
    # a root led by a backslash is relative there, so the declaration is malformed and confines its own root too
    child backslash-root 'confinement-root: '"${wt//\//\\\\}"
    want decl-backslash-root  "$k" 2 "$(payload Write "$wt/docs/x.md" "$main" backslash-root)" "$main" "declares its confinement root malformed"
    ;;
esac

# a malformed declaration, relative or duplicate, has no own root: every main-checkout write outside the scratch dir blocks
want malformed-relative "$k" 2 "$(payload Write "$wt/docs/x.md" "$main" relative)" "$main" "confined from. This session's dispatch declares its confinement root malformed"
want malformed-twice    "$k" 2 "$(payload Write "$wt/docs/x.md" "$main" twice)" "$main" "confined from. This session's dispatch declares its confinement root malformed"
want malformed-journal  "$k" 0 "$(payload Write "$main/.tmp/journal.md" "$main" twice)" "$main"

# attachment records ahead of the prompt neither hide a declaration nor make one
want led-declared       "$k" 2 "$(payload Write "$main/docs/x.md" "$main" led-declared)" "$main" "$declared"
want led-under-root     "$k" 0 "$(payload Write "$wt/docs/x.md" "$main" led-declared)" "$main"
for c in plain led-plain; do
    want "undeclared-$c" "$k" 0 "$(payload Write "$main/docs/x.md" "$main" "$c")" "$main"
    if [[ -s "$SANDBOX/out" || -s "$SANDBOX/err" ]]; then
        echo "  FAIL [undeclared-$c]: a dispatch with no declaration is not silent: $(cat "$SANDBOX/out" "$SANDBOX/err")"
        fails=$((fails + 1))
    fi
done

# a child id with no transcript, or one holding no prompt, advises that its declaration went unenforced
want unread             "$k" 0 "$(payload Write "$main/docs/x.md" "$main" missing)" "$main" "could not be read at"
want unread-promptless  "$k" 0 "$(payload Write "$main/docs/x.md" "$main" promptless)" "$main" "could not be read at"
# GUARD_KIT_UNREAD_ROOT: refuse confines an unread declaration rootless, off is silent, a linked
# worktree's roots judge it whatever the selector, and a refused value declines naming the knob
printf 'GUARD_KIT_UNREAD_ROOT = refuse\n' >"$SANDBOX/refuse.knobs"
printf 'GUARD_KIT_UNREAD_ROOT = off\n' >"$SANDBOX/off.knobs"
printf 'GUARD_KIT_UNREAD_ROOT = sometimes\n' >"$SANDBOX/bad.knobs"
for c in missing promptless; do
    want "unread-refuse-$c" "$SANDBOX/refuse.knobs" 2 "$(payload Write "$main/docs/x.md" "$main" "$c")" "$main" "could not be read at $sessions/s1/subagents/agent-$c.jsonl"
    want "unread-refuse-knob-$c" "$SANDBOX/refuse.knobs" 2 "$(payload Write "$main/docs/x.md" "$main" "$c")" "$main" "GUARD_KIT_UNREAD_ROOT"
done
want unread-refuse-journal "$SANDBOX/refuse.knobs" 0 "$(payload Write "$main/.tmp/journal.md" "$main" missing)" "$main"
want unread-off         "$SANDBOX/off.knobs" 0 "$(payload Write "$main/docs/x.md" "$main" missing)" "$main"
if [[ -s "$SANDBOX/out" || -s "$SANDBOX/err" ]]; then
    echo "  FAIL [unread-off]: an unread declaration under off is not silent: $(cat "$SANDBOX/out" "$SANDBOX/err")"
    fails=$((fails + 1))
fi
want unread-refuse-wt   "$SANDBOX/refuse.knobs" 2 "$(payload Write "$main/docs/x.md" "$wt" missing)" "$wt" "the linked worktree this session runs in"
want unread-refuse-wt-own "$SANDBOX/refuse.knobs" 0 "$(payload Write "$wt/docs/x.md" "$wt" missing)" "$wt"
want unread-bad-value   "$SANDBOX/bad.knobs" 0 "$(payload Write "$main/docs/x.md" "$main" missing)" "$main" "GUARD_KIT_UNREAD_ROOT"
# in a linked worktree the note an unread declaration owes is the selector's too: advise prints it,
# off silences it, and a refused value declines naming the knob
want unread-advise-wt-own "$k" 0 "$(payload Write "$wt/docs/x.md" "$wt" missing)" "$wt" "could not be read at"
want unread-off-wt-own  "$SANDBOX/off.knobs" 0 "$(payload Write "$wt/docs/x.md" "$wt" missing)" "$wt"
if [[ -s "$SANDBOX/out" || -s "$SANDBOX/err" ]]; then
    echo "  FAIL [unread-off-wt-own]: an unread declaration under off in a linked worktree is not silent: $(cat "$SANDBOX/out" "$SANDBOX/err")"
    fails=$((fails + 1))
fi
want unread-bad-value-wt-own "$SANDBOX/bad.knobs" 0 "$(payload Write "$wt/docs/x.md" "$wt" missing)" "$wt" "GUARD_KIT_UNREAD_ROOT"

# GUARD_KIT_CONFINEMENT_REACH: own-root holds a declared child to its root and the scratch members, a
# malformed declaration to the members alone, the default leaves every write outside the main checkout,
# an undeclared or unread one keeps the main checkout's reach, and a refused value declines naming the
# knob, an unconfined session in the main checkout excepted, which reads none
apart="$SANDBOX/trees/a"
git -C "$main" worktree add -q -b apart-branch "$apart" HEAD
git -C "$main" worktree add -q -b beside-branch "$SANDBOX/trees/b" HEAD
child apart 'confinement-root: '"$apart"
own="$SANDBOX/own-root.knobs"
printf 'GUARD_KIT_CONFINEMENT_REACH = own-root\nGUARD_KIT_SCRATCH_DIRS[] = .tmp\nGUARD_KIT_SCRATCH_DIRS[] = %s\n' "$SANDBOX/elsewhere" >"$own"
printf 'GUARD_KIT_CONFINEMENT_REACH = everywhere\n' >"$SANDBOX/bad-reach.knobs"
for at in "sibling $SANDBOX/trees/b/x.md" "beside $SANDBOX/trees/x.md" "temp ${TMPDIR:-/tmp}/confinement-probe.md"; do
    want "own-root-${at%% *}" "$own" 2 "$(payload Write "${at#* }" "$main" apart)" "$main" "GUARD_KIT_CONFINEMENT_REACH=own-root"
    want "default-${at%% *}"  "$k" 0 "$(payload Write "${at#* }" "$main" apart)" "$main"
done
want own-root-under     "$own" 0 "$(payload Write "$apart/docs/x.md" "$main" apart)" "$main"
want own-root-member    "$own" 0 "$(payload Write "$SANDBOX/elsewhere/r.md" "$main" apart)" "$main"
want own-root-journal   "$own" 0 "$(payload Write "$main/.tmp/journal.md" "$main" apart)" "$main"
want own-root-main      "$own" 2 "$(payload Write "$main/docs/x.md" "$main" apart)" "$main" "the same file under your own root, $apart/docs/x.md"
want own-root-malformed "$own" 2 "$(payload Write "$SANDBOX/trees/x.md" "$main" twice)" "$main" "every write outside the scratch dirs is refused"
want own-root-malformed-member "$own" 0 "$(payload Write "$SANDBOX/elsewhere/r.md" "$main" twice)" "$main"
want own-root-unread    "$own" 0 "$(payload Write "$SANDBOX/trees/x.md" "$main" missing)" "$main" "could not be read at"
want own-root-undeclared-wt "$own" 0 "$(payload Write "$SANDBOX/trees/x.md" "$wt")" "$wt"
want bad-reach          "$SANDBOX/bad-reach.knobs" 0 "$(payload Write "$main/docs/x.md" "$main" apart)" "$main" "GUARD_KIT_CONFINEMENT_REACH"
want bad-reach-undeclared "$SANDBOX/bad-reach.knobs" 0 "$(payload Write "$main/docs/x.md" "$main")" "$main"
if [[ -s "$SANDBOX/out" || -s "$SANDBOX/err" ]]; then
    echo "  FAIL [bad-reach-undeclared]: an unconfined session read the reach: $(cat "$SANDBOX/out" "$SANDBOX/err")"
    fails=$((fails + 1))
fi
# the kit's validator judges every knob at once, so in a linked worktree a session that declared
# nothing declines when it reads its scratch dirs, on a knob the member never reads among them
want bad-reach-wt       "$SANDBOX/bad-reach.knobs" 0 "$(payload Write "$main/docs/x.md" "$wt")" "$wt" "GUARD_KIT_CONFINEMENT_REACH"
printf 'GUARD_KIT_UNREAD_POSTURE = sometimes\n' >"$SANDBOX/bad-other.knobs"
want bad-other-wt       "$SANDBOX/bad-other.knobs" 0 "$(payload Write "$main/docs/x.md" "$wt")" "$wt" "GUARD_KIT_UNREAD_POSTURE"

# a write is judged where its links lead as well as where it is spelled; Git Bash's `ln -s` copies
case "${OSTYPE:-}" in msys* | cygwin* | win32*) echo "write-confinement-guard.test: link cases skipped (this shell's ln -s makes copies)" ;; *)
    ln -s "$main/docs" "$wt/linked"
    ln -s "$main/docs/a.md" "$wt/linked.md"
    ln -s "$main/docs/new.md" "$wt/dangling.md"
    ln -s "$main/.tmp" "$wt/scratch"
    ln -s loop "$wt/loop"
    ln -s "$wt" "$SANDBOX/alias"
    child aliased 'confinement-root: '"$SANDBOX/alias"
    want link-dir           "$k" 2 "$(payload Write "$wt/linked/x.md" "$main" declared)" "$main" "resolves to $wt/linked/x.md, which lands on disk at $main/docs/x.md"
    want link-file          "$k" 2 "$(payload Edit "$wt/linked.md" "$main" declared)" "$main" "which lands on disk at $main/docs/a.md"
    want link-dangling      "$k" 2 "$(payload Write "$wt/dangling.md" "$main" declared)" "$main" "which lands on disk at $main/docs/new.md"
    want link-undeclared-wt "$k" 2 "$(payload Write "$wt/linked/x.md" "$wt")" "$wt" "which lands on disk at $main/docs/x.md"
    want link-loop          "$k" 2 "$(payload Write "$wt/loop" "$main" declared)" "$main" "a path of more than 40 links"
    want link-scratch       "$k" 0 "$(payload Write "$wt/scratch/journal.md" "$main" declared)" "$main"
    want alias-resolved     "$k" 0 "$(payload Write "$wt/docs/x.md" "$main" aliased)" "$main"
    want alias-spelled      "$k" 0 "$(payload Write "$SANDBOX/alias/docs/x.md" "$main" aliased)" "$main"
    want alias-main         "$k" 2 "$(payload Write "$main/docs/x.md" "$main" aliased)" "$main" "Your own root is $SANDBOX/alias"
    ;;
esac

if [[ "$fails" -gt 0 ]]; then
    echo "write-confinement-guard.test: $fails of $checks assertion(s) failed"
    exit 1
fi
echo "write-confinement-guard.test: ok ($checks assertions; a declared child's Write, Edit, MultiEdit and NotebookEdit into the main checkout from the main checkout block, a relative path and a '..' traversal resolved first and the root's own copy named, while a write under the root, its journal under the main scratch dir and a write outside the main checkout pass, as does a Read; the main checkout is the repository holding the root, a separate one or a work repository's linked worktree placed under the main checkout, whose write outside the root blocks while the root passes and the working directory's main checkout stays held with its journal passing; under a project designation the configuration root's scratch dir is the journal home, so a write there passes and one under the main checkout's scratch dir blocks naming it; where no repository holds the root it is the one holding the payload's working directory, the hook's own where none holds it; no child id or a declaration of the main checkout leaves a main-checkout session unconfined; a linked worktree confines with no declaration; a relative or duplicate declaration blocks every main-checkout write outside the scratch dir; attachment records ahead of the prompt hide no declaration, and a child with no declaration passes silently; and a child id with no transcript, or one holding no prompt, advises; under GUARD_KIT_UNREAD_ROOT=refuse such a child is refused every main-checkout write outside the scratch dir naming the path and the knob, under off it passes silently, from a linked worktree the worktree's roots judge it and its note follows the selector, off silent there too, and a refused value declines naming the knob; under GUARD_KIT_CONFINEMENT_REACH=own-root a declared child's write into a sibling worktree, beside its root or into the system temp dir blocks and one under an absolute scratch member passes, a malformed declaration leaves the scratch members alone open, a session that declared nothing keeps the main checkout's reach, and a refused value declines naming the knob where a session is confined and is silent where none is; a linked directory, a linked file and a dangling link into the main checkout block naming where the write lands, a link to the scratch dir passes, a link loop blocks, and a root declared through a link holds under both spellings)"
exit 0
