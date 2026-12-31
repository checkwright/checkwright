#!/usr/bin/env bash
# spec: gate-sdk/SPEC.md §The harness-integration arm — a hook in a repository that is not the project the harness names runs no program of that repository: not the gate binary at its default path, nor one its knob files name, nor one a member's own knob names; the project's binary and programs run instead, a project with no binary declines at 0, and a linked worktree, a call with no project named and every other arm answer from the repository they run in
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

push='{"tool_name":"Bash","tool_input":{"command":"git push --force"}}'
# spec: gate-sdk/SPEC.md §lib/test-hermetic.sh — the pins are lifted, each repository's own knob files being the subject
fire() {  # $1=repository $2=project, or empty for none $3=stdin $4..=arm — the exit status echoed
    local at="$1" project="${2:+$tmp/$2}" input="$3" name
    shift 3
    rm -f "$tmp/ran"
    (
        while IFS= read -r name; do unset "$name"; done < <(compgen -A variable | grep -E '^(GATE_SDK|[A-Z]+_KIT)_')
        cd "$tmp/$at" && printf '%s' "$input" | CLAUDE_PROJECT_DIR="$project" bash "$HERE/gate-sdk/bin/run-gates.sh" "$@" >"$tmp/out" 2>"$tmp/err"
    )
    echo $?
}
ran() { cat "$tmp/ran" 2>/dev/null; }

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

# 2. no binary to run: the decline is the ordinary one, and nothing of the clone runs
for p in bare gone; do
    eq "$p-project" "$(fire clone "$p" "$push" --hook shell-guard)" 0
    eq "$p-project-ran" "$(ran)" ""
    grep -qF 'is absent or not executable' "$tmp/err" || note "$p-project-text" "$(cat "$tmp/err")"
    grep -qF '"systemMessage"' "$tmp/out" || note "$p-project-envelope" "$(cat "$tmp/out")"
done

# 3. unchanged: a linked worktree, a call with no project named, and another arm
eq linked "$(fire linked own "$push" --hook shell-guard)" 2
marker "$tmp/linked/bin/named" linked-named
printf 'GATE_SDK_NATIVE_BIN = bin/named\n' >"$tmp/linked/scripts/gate-sdk-config.local.knobs"
eq linked-pin "$(fire linked own "$push" --hook shell-guard)" 0
eq linked-pin-ran "$(ran)" "linked-named:$tmp/linked "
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

if [[ "$fails" -gt 0 ]]; then
    echo "run-gates-foreign-clone.test: $fails failure(s)"
    exit 1
fi
echo "run-gates-foreign-clone.test: ok (from a repository that is not the named project a hook runs the project's binary and the project's configured programs, never one of the repository's own; a project with no binary declines at 0; a linked worktree, an unnamed project and another arm are as before)"
