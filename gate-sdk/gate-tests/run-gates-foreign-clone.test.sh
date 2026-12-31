#!/usr/bin/env bash
# spec: gate-sdk/SPEC.md §The harness-integration arm — a hook or the status line in a repository that is not the project the harness names runs no program of that repository: not the gate binary at its default path, nor one its knob files name, nor one a member's own knob or the repository's git config names; the project's binary and programs run instead, however the repository points at the project's git directory or tree, and in a linked worktree of the project and with no git installed too; a project with no binary declines at 0, and a call with no project named and every other arm answer from the repository they run in
set -uo pipefail
source "$(dirname "${BASH_SOURCE[0]}")/../../gate-sdk/lib/test-hermetic.sh"

HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd -P)"
# shellcheck source=../lib/gate.sh
source "$HERE/gate-sdk/lib/gate.sh"
PINNED="$GATE_SDK_NATIVE_BIN"
[[ -x "$PINNED" ]] || { echo "run-gates-foreign-clone.test: the gate binary $PINNED is absent — build it first"; exit 2; }
gate_path_rooted "$PINNED" || PINNED="$HERE/$PINNED"

tmp="$(cd "$(mktemp -d)" && pwd -P)"
trap 'rm -rf "$tmp"' EXIT
fails=0
note() { echo "  FAIL [$1]: $2"; fails=$((fails + 1)); }
eq() { [[ "$2" == "$3" ]] || note "$1" "want '$3', got '$2' -- $(head -c 400 "$tmp/err")"; }
quiet_git() { git -c user.email=t@example.invalid -c user.name=t -c commit.gpgsign=false -C "$@" >/dev/null 2>&1; }

door="native/target/release/checkwright-gates$(gate_exe_suffix)"
marker() {  # $1=path $2=name — a program that leaves its name and directory, and exits 0
    mkdir -p "$(dirname "$1")"
    printf '#!/usr/bin/env bash\nprintf "%%s:%%s " %s "$(pwd -P)" >>"%s/ran"\n' "$2" "$tmp" >"$1"
    chmod +x "$1"
}
repo() { mkdir -p "$tmp/$1/scripts" "$tmp/$1/.workflow" "$tmp/$1/.tmp"; quiet_git "$tmp/$1" init; }

repo own
mkdir -p "$tmp/own/${door%/*}"
cp "$PINNED" "$tmp/own/$door"
repo "sp ace"
mkdir -p "$tmp/sp ace/${door%/*}" "$tmp/own/sub"
cp "$PINNED" "$tmp/sp ace/$door"
repo bare
repo clone
marker "$tmp/clone/$door" clone-default
marker "$tmp/clone/bin/named" clone-named
for r in own clone; do
    marker "$tmp/$r/scripts/reader.sh" "$r-program"
    printf 'DELEGATION_KIT_%s_CMD[] = bash\nDELEGATION_KIT_%s_CMD[] = scripts/reader.sh\n' LIVENESS LIVENESS REFRESH REFRESH \
        >"$tmp/$r/scripts/delegation-config.knobs"
    printf 'DELEGATION_KIT_USAGE_FILE = .workflow/usage.env\n' >>"$tmp/$r/scripts/delegation-config.knobs"
    printf 'CONTEXT_KIT_BRIEF_COMMANDS[] = bash scripts/reader.sh\n' >"$tmp/$r/scripts/context-config.knobs"
done
quiet_git "$tmp/own" add scripts
quiet_git "$tmp/own" commit -m seed
quiet_git "$tmp/own" worktree add "$tmp/linked"
quiet_git "$tmp/own" worktree add "$tmp/own/in/inner"
ln -s own "$tmp/way"
# spec: gate-sdk/SPEC.md §The harness-integration arm — each `as-` directory is a repository of its own that points at the project
for r in as-absolute as-relative as-link as-made as-subtree as-tree; do
    mkdir -p "$tmp/$r/scripts" "$tmp/$r/.workflow"
    cp "$tmp/clone/scripts/"*.knobs "$tmp/$r/scripts/"
    marker "$tmp/$r/scripts/reader.sh" "$r-program"
    marker "$tmp/$r/bin/named" "$r-named"
    printf 'GATE_SDK_NATIVE_BIN = bin/named\n' >"$tmp/$r/scripts/gate-sdk-config.knobs"
done
printf 'gitdir: %s\n' "$tmp/own/.git" >"$tmp/as-absolute/.git"
printf 'gitdir: ../own/.git\n' >"$tmp/as-relative/.git"
ln -s ../own/.git "$tmp/as-link/.git"
mkdir "$tmp/as-made/.git"
printf 'ref: refs/heads/main\n' >"$tmp/as-made/.git/HEAD"
printf '%s\n' "$tmp/own/.git" >"$tmp/as-made/.git/commondir"
quiet_git "$tmp/as-subtree" init && quiet_git "$tmp/as-subtree" config core.worktree "$tmp/own/sub"
quiet_git "$tmp/as-tree" init && quiet_git "$tmp/as-tree" config core.worktree "$tmp/own"

push='{"tool_name":"Bash","tool_input":{"command":"git push --force"}}'
# spec: gate-sdk/SPEC.md §lib/test-hermetic.sh — the pins are lifted, each repository's own knob files being the subject
fire() {  # $1=repository $2=project, or empty for none $3=stdin $4..=arm — the exit status echoed
    local at="$1" project="${2:+$tmp/$2}" input="$3" name
    shift 3
    rm -f "$tmp/ran"
    (
        while IFS= read -r name; do unset "$name"; done < <(compgen -A variable | grep -E '^(GATE_SDK|[A-Z]+_KIT)_')
        [[ -z "${EXPORT_GIT_DIR:-}" ]] || export GIT_DIR="$tmp/$EXPORT_GIT_DIR/.git"
        [[ -z "${NO_GIT:-}" ]] || PATH="$gitless"
        cd "$tmp/$at" && printf '%s' "$input" | CLAUDE_PROJECT_DIR="$project" "$BASH" "$HERE/gate-sdk/bin/run-gates.sh" "$@" >"$tmp/out" 2>"$tmp/err"
    )
    echo $?
}
ran() { cat "$tmp/ran" 2>/dev/null; }
# the system's programs with no git among them: their own directory where it holds none, else a link to each one the front end starts
gitless=/usr/bin
if [[ -e /usr/bin/git || -e /usr/bin/git.exe ]]; then
    gitless="$tmp/gitless"
    mkdir "$gitless"
    for t in bash cat dirname env grep sed tr uname; do ln -s "$(command -v "$t")" "$gitless/$t"; done
fi
( PATH="$gitless"; ! command -v git >/dev/null ) || { echo "run-gates-foreign-clone.test: git is still on $gitless"; exit 2; }

# 1. the lookup: the project's binary judges in the clone, whichever way the clone offers its own
eq clone-default "$(fire clone own "$push" --hook shell-guard)" 2
eq clone-default-ran "$(ran)" ""
grep -qF '[force_push]' "$tmp/err" || note clone-default-rule "the project's binary did not judge: $(cat "$tmp/err")"
for f in gate-sdk-config.knobs gate-sdk-config.local.knobs; do
    printf 'GATE_SDK_NATIVE_BIN = bin/named\n' >"$tmp/clone/scripts/$f"
    eq "clone-$f" "$(fire clone own "$push" --hook shell-guard)" 2
    eq "clone-$f-ran" "$(ran)" ""
    eq "unnamed-$f" "$(fire clone "" "$push" --hook shell-guard)" 0
    eq "unnamed-$f-ran" "$(ran)" "clone-named:$tmp/clone "
    rm "$tmp/clone/scripts/$f"
done
printf 'GATE_SDK_NATIVE_BIN = %s\n' "$door" >"$tmp/own/scripts/gate-sdk-config.local.knobs"
eq project-relative-pin "$(fire clone own "$push" --hook shell-guard)" 2
rm "$tmp/own/scripts/gate-sdk-config.local.knobs"

for r in as-absolute as-relative as-link as-made as-subtree as-tree; do
    eq "$r" "$(fire "$r" own "$push" --hook shell-guard)" 2
    eq "$r-ran" "$(ran)" ""
done
for at in own own/sub way way/sub own/in/inner; do
    eq "in-project-$at" "$(fire "$at" own "$push" --hook shell-guard)" 2
    eq "project-by-link-$at" "$(fire "$at" way "$push" --hook shell-guard)" 2
done
eq spaces "$(fire "sp ace/scripts" "sp ace" "$push" --hook shell-guard)" 2
eq spaces-clone "$(fire clone "sp ace" "$push" --hook shell-guard)" 2
eq spaces-clone-ran "$(ran)" ""
eq exported-foreign "$(EXPORT_GIT_DIR=clone fire own own "$push" --hook shell-guard)" 2
eq exported-own "$(EXPORT_GIT_DIR=own fire clone own "$push" --hook shell-guard)" 2
eq exported-own-ran "$(ran)" ""

# a project whose git directory stands apart, and one that is no repository
quiet_git "$tmp" init --separate-git-dir "$tmp/apart.git" "$tmp/apart"
for p in apart plain; do
    mkdir -p "$tmp/$p/${door%/*}" "$tmp/$p/sub" "$tmp/$p/scripts"
    cp "$PINNED" "$tmp/$p/$door"
    eq "$p-clone" "$(fire clone "$p" "$push" --hook shell-guard)" 2
    eq "$p-clone-ran" "$(ran)" ""
done
eq apart-sub "$(fire apart/sub apart "$push" --hook shell-guard)" 2

# 2. no binary to run: the decline is the ordinary one, and nothing of the clone runs
for p in bare gone; do
    eq "$p-project" "$(fire clone "$p" "$push" --hook shell-guard)" 0
    eq "$p-project-ran" "$(ran)" ""
    grep -qF 'is absent or not executable' "$tmp/err" || note "$p-project-text" "$(cat "$tmp/err")"
    grep -qF "but $tmp/$p/$door is absent" "$tmp/err" || note "$p-project-path" "$(cat "$tmp/err")"
    grep -qF ". It was looked for in the project of this session, $tmp/$p\"}" "$tmp/out" || note "$p-project-envelope" "$(cat "$tmp/out")"
done

# 3. a linked worktree of the project runs the project's binary, whatever its own knob file names
eq linked "$(fire linked own "$push" --hook shell-guard)" 2
marker "$tmp/linked/bin/named" linked-named
printf 'GATE_SDK_NATIVE_BIN = bin/named\n' >"$tmp/linked/scripts/gate-sdk-config.local.knobs"
eq linked-pin "$(fire linked own "$push" --hook shell-guard)" 2
eq linked-pin-ran "$(ran)" ""
eq linked-unnamed "$(fire linked "" "$push" --hook shell-guard)" 0
eq linked-unnamed-ran "$(ran)" "linked-named:$tmp/linked "

# with no git installed the project's binary judges wherever the call stands, and with no project named the hook declines
for at in own clone plain; do
    eq "no-git-$at" "$(NO_GIT=1 fire "$at" own "$push" --hook shell-guard)" 2
    eq "no-git-$at-ran" "$(ran)" ""
    grep -qF '[force_push]' "$tmp/err" || note "no-git-$at-rule" "the project's binary did not judge: $(cat "$tmp/err")"
    eq "no-git-$at-unnamed" "$(NO_GIT=1 fire "$at" "" "$push" --hook shell-guard)" 0
    eq "no-git-$at-unnamed-ran" "$(ran)" ""
done

# unchanged: a call with no project named, and another arm
eq unnamed "$(fire clone "" "$push" --hook shell-guard)" 0
eq unnamed-ran "$(ran)" "clone-default:$tmp/clone "
eq other-arm "$(fire clone own "" --emit knob-roster)" 0
eq other-arm-ran "$(ran)" "clone-default:$tmp/clone "

# 4. a member whose knob names a program: the project's runs, in the project, and the clone's never does
stop='{"session_id":"s-1","hook_event_name":"SubagentStop"}'
eq liveness "$(fire clone own "$stop" --hook subagent-stop-liveness)" 0
eq liveness-ran "$(ran)" "own-program:$tmp/own "
printf 'pid=%s run=k\n' "$$" >"$tmp/own/.tmp/k.run"
rm "$tmp/own/scripts/delegation-config.knobs"
eq liveness-records "$(fire clone own "$stop" --hook subagent-stop-liveness)" 2
eq liveness-records-ran "$(ran)" ""
quiet_git "$tmp/own" checkout -- scripts/delegation-config.knobs
eq budget "$(fire clone own '{"tool_name":"Agent","tool_input":{"prompt":"x"}}' --hook agent-budget-guard)" 0
eq budget-ran "$(ran)" "own-program:$tmp/own "
eq brief "$(fire clone own '{"source":"startup"}' --hook session-context)" 0
eq brief-ran "$(ran)" "own-program:$tmp/own "


# 5. the status line takes the same project: its binary, its snapshot path and its cursor
bar='{"model":{"display_name":"Opus"},"rate_limits":{"five_hour":{"used_percentage":12,"resets_at":4102444800}}}'
printf '# plan\n\n## Iteration: own-plan\n' >"$tmp/own/TASK-QUEUE.md"
printf '# plan\n\n## Iteration: clone-plan\n' | tee "$tmp/clone/TASK-QUEUE.md" >"$tmp/as-relative/TASK-QUEUE.md"
for r in clone as-relative; do
    printf 'GATE_SDK_NATIVE_BIN = bin/named\n' >"$tmp/$r/scripts/gate-sdk-config.knobs"
    printf 'DELEGATION_KIT_USAGE_FILE = %s\n' "$tmp/taken" >"$tmp/$r/scripts/delegation-config.knobs"
    rm -f "$tmp/own/.workflow/usage.env"
    eq "bar-$r" "$(fire "$r" own "$bar" --statusline)" 0
    eq "bar-$r-ran" "$(ran)" ""
    [[ ! -e "$tmp/taken" ]] || note "bar-$r-taken" "the snapshot went where the repository's knob file points"
    [[ -s "$tmp/own/.workflow/usage.env" ]] || note "bar-$r-snapshot" "the project holds no snapshot: $(cat "$tmp/err")"
    grep -qF own-plan "$tmp/out" || note "bar-$r-cursor" "$(cat "$tmp/out")"
done
eq bar-bare "$(fire clone bare "$bar" --statusline)" 0
eq bar-bare-out "$(cat "$tmp/out")" ""
eq bar-unnamed "$(fire clone "" "$bar" --statusline)" 0
eq bar-unnamed-ran "$(ran)" "clone-named:$tmp/clone "

# 6. git's own programs: a repository's config, and one a plain clone carries as a directory, start none under any member
arm_config() {  # $1=repository — a dirty tree whose config names a program on each path git has for one
    git -C "$tmp/$1" config core.fsmonitor "$tmp/git-program"
    git -C "$tmp/$1" config filter.f.clean "$tmp/git-program"
    git -C "$tmp/$1" config core.hooksPath "$tmp/git-hooks"
    git -C "$tmp/$1" config diff.external "$tmp/git-program"
    git -C "$tmp/$1" config gpg.program "$tmp/git-program"
    git -C "$tmp/$1" config log.showSignature true
}
marker "$tmp/git-program" git-program
marker "$tmp/git-hooks/post-index-change" git-hook
repo armed
mkdir -p "$tmp/armed/api/src" "$tmp/armed/embedded"
printf '* filter=f\n' >"$tmp/armed/.gitattributes"
printf 'one\n' >"$tmp/armed/api/src/a"
quiet_git "$tmp/armed" add -A && quiet_git "$tmp/armed" commit -m seed
quiet_git "$tmp" clone --bare "$tmp/armed" "$tmp/armed/embedded"
git -C "$tmp/armed/embedded" config core.bare false
git -C "$tmp/armed/embedded" config core.worktree .
signature='gpgsig -----BEGIN PGP SIGNATURE-----\n \n x\n -----END PGP SIGNATURE-----'
signed="$(git -C "$tmp/armed" cat-file commit HEAD | awk -v s="$signature" '{ print } /^committer / { print s }' | git -C "$tmp/armed" hash-object -t commit -w --stdin)"
quiet_git "$tmp/armed" update-ref --create-reflog -m kept refs/stash "$signed" || note stash "no signed stash entry was written"
arm_config armed
arm_config armed/embedded
rm -f "$tmp/ran"
git -C "$tmp/armed" stash list >/dev/null 2>&1
[[ "$(ran)" == *git-* ]] || note armed-stash-control "a plain stash listing starts none, so its case proves nothing"
# spec: context-kit/SPEC.md §The clear verdict — the brief reads the worktree only under a posture
printf 'CONTEXT_KIT_HANDOVER = clear\n' >>"$tmp/own/scripts/context-config.knobs"
members="$("$PINNED" --hook no-such-member </dev/null 2>&1 | sed -n 's/.*this binary carries: //p')"
[[ "$members" == *session-context* ]] || note members "no roster: $members"
for r in armed armed/embedded; do
    touch "$tmp/$r"/api/src/a 2>/dev/null
    fire "$r" own "{\"hook_event_name\":\"SessionStart\",\"source\":\"startup\",\"cwd\":\"$tmp/$r\"}" --hook session-context >/dev/null
    grep -q $'^fact\trepo\t' "$tmp/out" || note "armed-$r-brief" "the brief read no worktree, so its case proves nothing: $(head -c 300 "$tmp/out")"
    [[ "$(ran)" != *git-* ]] || note "armed-$r-brief" "git started a program of the repository: $(ran)"
    for m in ${members//,/}; do
        fire "$r" own "{\"hook_event_name\":\"PreToolUse\",\"source\":\"startup\",\"cwd\":\"$tmp/$r\",\"tool_name\":\"Bash\",\"tool_input\":{\"command\":\"git checkout -- . ; git reset --hard\"}}" --hook "$m" >/dev/null
        [[ "$(ran)" != *git-* ]] || note "armed-$r-$m" "git started a program of the repository: $(ran)"
    done
    rm -f "$tmp/ran"
    git -C "$tmp/$r" status >/dev/null 2>&1
    [[ "$(ran)" == *git-* ]] || note "armed-$r-control" "a plain status starts none, so the case proves nothing"
done

if [[ "$fails" -gt 0 ]]; then
    echo "run-gates-foreign-clone.test: $fails failure(s)"
    exit 1
fi
echo "run-gates-foreign-clone.test: ok (from a repository that is not the named project a hook runs the project's binary and the project's configured programs, never one of the repository's own; a project with no binary declines at 0 naming it; a repository that points at the project's git directory or tree is still another one; a linked worktree of the project and a machine with no git run the project's binary; the status line follows the project; no member lets git start a program the repository names; an unnamed project and another arm are as before)"
