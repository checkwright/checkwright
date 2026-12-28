#!/usr/bin/env bash
# Direct test of the shell-guard member's rule `git_mutation_under_producer` — a tracked-tree mutation blocked
# while a recorded producer is still alive. The decision table cannot hold this
# rule's firing arm: its second conjunct is a *live* PID, and a sandbox carrying
# one would turn every other git row in that table into a block. The table keeps
# the decline arm (a dead record present); everything below needs a process the
# test itself owns. Each case runs the whole ruleset, so a case another rule
# decides first asserts that the block is not this rule's. Rule `wait_no_producer`'s
# record-set pair lives here on the same ground.
#
# Run by the --run-gate-tests arm (any <tests-dir>/*.test.sh; must exit 0).
set -uo pipefail
source "$(dirname "${BASH_SOURCE[0]}")/../../gate-sdk/lib/test-hermetic.sh"

BIN="$GATE_SDK_NATIVE_BIN"
[[ -x "$BIN" ]] || { echo "git-mutation-under-producer.test: the gate binary $BIN is absent — build it first"; exit 2; }
BIN="$(cd "$(dirname "$BIN")" && pwd -P)/$(basename "$BIN")"

fails=0
checks=0
tmp="$(cd "$(mktemp -d)" && pwd -P)"
live=""
cleanup() { [[ -n "$live" ]] && kill "$live" 2>/dev/null; rm -rf "$tmp"; }
trap cleanup EXIT

sleep 60 &
live=$!

mkdir -p "$tmp/scratch" "$tmp/cwd"
git -C "$tmp/cwd" init -q
printf 'notes.txt\n' >"$tmp/cwd/.gitignore"
printf 'GUARD_KIT_SCRATCH_DIRS[] = %s/scratch\n' "$tmp" >"$tmp/guard.knobs"

payload() {  # $1=command [$2=tool, default Bash]
    local c="$1"
    c="${c//\\/\\\\}"
    c="${c//\"/\\\"}"
    c="${c//$'\n'/\\n}"
    printf '{"tool_name":"%s","tool_input":{"command":"%s"}}' "${2:-Bash}" "$c"
}

# 2 = blocked, 0 = not blocked; the block text lands in $tmp/err. $2 names the tool.
verdict() {
    (cd "$tmp/cwd" && payload "$1" "${2:-Bash}" | GUARD_KIT_KNOB_FILE="$tmp/guard.knobs" GUARD_KIT_LOG="$tmp/friction.log" "$BIN" --hook shell-guard >/dev/null 2>"$tmp/err")
    echo $?
}

want() {  # $1=label $2=command $3=want-rc [$4=text the block must not carry] [$5=tool]
    checks=$((checks + 1))
    local got; got="$(verdict "$2" "${5:-Bash}")"
    if [[ "$got" != "$3" ]]; then
        echo "  FAIL [$1]: '$2' gave rc=$got, want $3 — $(cat "$tmp/err")"
        fails=$((fails + 1))
    elif [[ -n "${4:-}" ]] && grep -qF -- "$4" "$tmp/err"; then
        echo "  FAIL [$1]: '$2' was blocked by the producer rule, which should have declined — $(cat "$tmp/err")"
        fails=$((fails + 1))
    fi
}

# rule `wait_no_producer` reads the same record set: 2 = blocked, allow = rule `bounded_wait`'s grant.
# A banner-led wait earns no grant, so its non-firing verdict is 0.
waits() {  # $1=label $2=want (2|allow|0) [$3=lead]
    checks=$((checks + 1))
    local got
    (cd "$tmp/cwd" && printf '{"tool_name":"Bash","tool_input":{"command":"%suntil [ -f marker ]; do sleep 30; done","run_in_background":true}}' "${3:-}" \
        | GUARD_KIT_KNOB_FILE="$tmp/guard.knobs" GUARD_KIT_LOG="$tmp/friction.log" "$BIN" --hook shell-guard >"$tmp/out" 2>"$tmp/err")
    got=$?
    grep -qF '"permissionDecision":"allow"' "$tmp/out" && got=allow
    if [[ "$got" != "$2" ]]; then
        echo "  FAIL [$1]: a backgrounded file-test wait gave $got, want $2 — $(cat "$tmp/err")"
        fails=$((fails + 1))
    elif [[ "$got" == 2 ]] && ! grep -qF "no liveness record names a live producer" "$tmp/err"; then
        echo "  FAIL [$1]: the block is not rule wait_no_producer's — $(cat "$tmp/err")"
        fails=$((fails + 1))
    fi
}

# --- no record at all: the rule is inert, whatever the command
want "empty-dir-commit" "git commit -m done" 0
waits "wait-empty-set" 2
waits "led-wait-empty-set" 2 "echo start; "

# --- a record naming a dead pid is not a live producer
printf 'pid=2147483646 run=dead-run\n' >"$tmp/scratch/dead-run.run"
want "dead-record-commit" "git commit -m done" 0
want "dead-record-add"    "git add -A" 0
waits "wait-dead-record" 2

# --- a live record: the whole named write set blocks
printf 'pid=%s run=validate-batch\n' "$live" >"$tmp/scratch/validate-batch.run"
for sub in add commit rm mv restore checkout switch reset stash merge rebase \
    cherry-pick revert apply am clean; do
    want "live-blocks-$sub" "git $sub" 2
done
want "live-passes-stash-list" "git stash list" 0
want "live-passes-stash-show" "git stash show -p" 0
want "live-blocks-stash-pop"  "git stash pop" 2
waits "wait-live-record" allow
waits "led-wait-live-record" 0 "echo start; "

# The corrective must name the blocking run so the reader can tell 'wait for
# that' from 'reclaim a record whose owner is gone'.
verdict "git commit -m done" >/dev/null
checks=$((checks + 1))
if ! grep -qF "validate-batch" "$tmp/err" || ! grep -qF "$live" "$tmp/err"; then
    echo "  FAIL [names-the-run]: the block did not name the blocking run and pid: $(cat "$tmp/err")"
    fails=$((fails + 1))
fi

# --- a live record carrying the optional `handoff=` field is the same live producer: it parses
#     through the one grammar, so the guard blocks on it rather than skipping it
rm -f "$tmp/scratch/validate-batch.run"
printf 'pid=%s run=handoff-batch handoff=%s/handoff\n' "$live" "$tmp" >"$tmp/scratch/handoff-batch.run"
want "handoff-record-commit" "git commit -m done" 2
checks=$((checks + 1))
grep -qF "handoff-batch" "$tmp/err" || { echo "  FAIL [handoff-names-the-run]: $(cat "$tmp/err")"; fails=$((fails + 1)); }
rm -f "$tmp/scratch/handoff-batch.run"
printf 'pid=%s run=validate-batch\n' "$live" >"$tmp/scratch/validate-batch.run"

# --- a PowerShell call meets the rule too: git's argv and the record are the same
#     under both tools, and its expansion decline is the PowerShell reader's any `$`
want "powershell-commit"    "git commit -m done" 2 "" PowerShell
want "powershell-expansion" "git commit -m \$msg" 0 "" PowerShell

# --- git's global options are walked, so a decorated invocation is still reached;
#     a '-c' override is refused by rule `git_c_root` before this rule reads it
want "global-C"        "git -C . commit -m done" 2
want "global-c"        "git -c user.name=x commit -m done" 2
want "global-no-pager" "git --no-pager stash" 2
want "global-glued"    "git --git-dir=.git commit -m done" 2

# --- and a compound fires on the mutating segment wherever it sits
want "compound-tail" "make build; git commit -m done" 2

# --- the words come through the git read: a quoted or escaped subcommand is the one the
#     shell passes, and the command word is git by its value, by its path and behind a
#     wrapper the matcher strips; a second program that runs git is not read
want "quoted-sub-sq"     "git 'commit' -m done" 2
want "quoted-sub-dq"     'git "add" -A' 2
want "escaped-sub"       'git comm\it -m done' 2
want "part-quoted-sub"   "git com'mit' -m done" 2
want "quoted-reset"      "git 'reset' --hard" 2
want "quoted-git"        "'git' commit -m done" 2
want "escaped-git"       '\git commit -m done' 2
want "command-git"       "command git commit -m done" 2
want "path-git"          "/usr/bin/git commit -m done" 2
want "env-git"           "env git commit -m done" 0
want "powershell-quoted-sub"  "git 'commit' -m done" 2 "" PowerShell
want "powershell-escaped-sub" 'git com`mit -m done' 2 "" PowerShell
# a Windows spelling of git, held by this rule: its `.exe` name, under PowerShell in any case, by its
# path and behind the call operator
held_here() {  # $1=label $2=command [$3=tool]
    want "$1" "$2" 2 "" "${3:-Bash}"
    checks=$((checks + 1))
    grep -qF "a producer you recorded" "$tmp/err" || { echo "  FAIL [$1]: not held by this rule — $(cat "$tmp/err")"; fails=$((fails + 1)); }
}
held_here "powershell-exe"         "git.exe reset --hard" PowerShell
held_here "powershell-exe-case"    "Git.EXE commit -m done" PowerShell
held_here "powershell-exe-path"    "& 'C:\\Program Files\\Git\\cmd\\git.exe' reset --hard" PowerShell
held_here "powershell-call"        "& git reset --hard" PowerShell
held_here "powershell-call-quoted" "& 'git' reset --hard" PowerShell
held_here "powershell-call-glued"  "&'git' reset --hard" PowerShell
held_here "exe-git"                "git.exe commit -m done"
want "powershell-call-status"      "& git status" 0 "" PowerShell

# --- read-only git passes: the harm is the mutation, not the producer's liveness
for sub in status log diff show rev-parse ls-files branch remote; do
    want "readonly-$sub" "git $sub" 0
done
want "readonly-args" "git log --oneline -3" 0

# --- conservative in this ruleset's established directions: an expansion or a
#     substitution is refused by rule `expansion` first, and never by this rule
want "non-git"          "make build" 0
want "unknown-subcmd"   "git frobnicate --hard" 0
want "unknown-global"   "git --frobnicate commit -m done" 0
want "expansion"        "git commit -m \$MSG" 2 "validate-batch"
want "substitution"     "git commit -m \$(date)" 2 "validate-batch"
want "backtick"         'git commit -m `date`' 0
want "backtick-dq"      'git commit -m "read `date`"' 0
# where the shell substitutes nothing, a single-quoted span and a quoted heredoc's body, the mark is text and
# the commit is held; an unquoted heredoc's body substitutes, and a read naming the mark is a read
held_here "backtick-sq"    "git commit -m 'read \`date\`'"
held_here "expansion-sq"   "git commit -m 'read \$(date) and <(b)'"
held_here "backtick-hdq"   "git commit -F - <<'EOF'
read \`date\` and \$(b)
EOF"
held_here "arithmetic-shift" "((1<<2))
git commit -m done"
want "backtick-hd"         "git commit -F - <<EOF
read \`date\`
EOF" 0
want "backtick-sq-read"    "git log --grep '\`date\`'" 0
# A mutating verb inside a quoted span is not a command: the skeleton view is
# what makes that true, and a rule reading the raw text would false-block here.
want "quoted-mention"   "printf 'git commit -m x' >> notes.txt" 0

# --- a record that does not parse declines rather than blocks: a guard is not
#     where a corruption verdict is taken (check-producer-liveness exits 2 on one)
rm -f "$tmp/scratch/validate-batch.run" "$tmp/scratch/dead-run.run"
printf 'garbage\n' >"$tmp/scratch/broken.run"
want "unparseable-record" "git commit -m done" 0
waits "wait-unparseable-record" 2

# --- and a file without the '.run' suffix is not a record at all
printf 'pid=%s run=not-a-record\n' "$live" >"$tmp/scratch/notes.txt"
want "suffix-bound" "git commit -m done" 0

# --- rule `bounded_write`'s live-record clause: under a relative scratch member, a removal at or
#     over a live record is withheld while a removal beside it is granted
printf '.tmp/\n' >>"$tmp/cwd/.gitignore"
mkdir -p "$tmp/cwd/.tmp"
printf 'pid=%s run=live-run\n' "$live" >"$tmp/cwd/.tmp/live-run.run"
printf 'GUARD_KIT_SCRATCH_DIRS[] = .tmp\n' >"$tmp/relative.knobs"
granted() {  # $1=label $2=command $3=want (allow|withheld)
    checks=$((checks + 1))
    local got=withheld
    (cd "$tmp/cwd" && payload "$2" | GUARD_KIT_KNOB_FILE="$tmp/relative.knobs" GUARD_KIT_LOG="$tmp/friction.log" "$BIN" --hook shell-guard >"$tmp/out" 2>"$tmp/err")
    grep -qF '"permissionDecision":"allow"' "$tmp/out" && got=allow
    [[ "$got" == "$3" ]] || {
        echo "  FAIL [$1]: '$2' was $got, want $3 — $(cat "$tmp/err")"
        fails=$((fails + 1))
    }
}
granted "write-live-record"  "rm -f .tmp/live-run.run" withheld
granted "write-live-glob"    "rm -f .tmp/*.run" withheld
granted "write-beside-live"  "rm -f .tmp/old.txt" allow
granted "write-over-live"    "touch .tmp/live-run.run" allow

# --- a record naming its work tree: each case runs end to end from a session's own directory, once as
#     the main session and once as a child, over a clone whose record set is the main checkout's
clone="$tmp/clone"
other="$tmp/other"
spaced="$tmp/spaced tree"
nest="$clone/nest"
# the steers ahead of this rule judge the child alone here, so the main session meets this rule itself
{
    printf 'GUARD_KIT_SCRATCH_DIRS[] = .tmp\n'
    printf 'GUARD_KIT_CHILD_ONLY_RULES[] = %s\n' cd_compound git_c_root brace_glyph
} >"$tmp/clone.knobs"
seed() {  # $1=repository to create with one commit
    git init -q "$1"
    printf '.tmp/\nnest/\n' >"$1/.gitignore"
    mkdir -p "$1/sub/deep" && : >"$1/sub/deep/f"
    git -C "$1" add -A
    git -C "$1" -c user.name=t -c user.email=t@example.invalid commit -q -m seed
}
seed "$clone"
seed "$tmp/unrelated"
git -C "$clone" worktree add -q "$other" -b other
git -C "$clone" worktree add -q "$spaced" -b spaced
git -C "$clone" worktree add -q "$nest" -b nest
git -C "$clone" worktree add -q "$tmp/gone" -b gone
git -C "$clone" worktree add -q "$tmp/aimed" -b aimed
git -C "$clone" config extensions.worktreeConfig true
git -C "$tmp/aimed" config --worktree core.worktree "$other"
rm -rf "$tmp/gone"
cp -R "$other" "$tmp/copied"
git clone -q --bare "$clone" "$tmp/bare.git"
git -C "$tmp/bare.git" worktree add -q "$tmp/bare-a" -b bare-a
git -C "$tmp/bare.git" worktree add -q "$tmp/bare-b" -b bare-b
mkdir -p "$clone/.tmp" "$tmp/bare-a/.tmp"
ln -s "$other" "$tmp/link"
ln -s "$other/sub/deep" "$clone/sub/into"

quoted() {  # $1=text, as a JSON string
    local s="$1"
    s="${s//\\/\\\\}"; s="${s//\"/\\\"}"; s="${s//$'\n'/\\n}"
    printf '"%s"' "$s"
}
record() {  # $1=printf format of what follows the first line [$2=its argument]
    # shellcheck disable=SC2059 # the format is the case
    { printf 'pid=%s run=tree-run\n' "$live"; printf "$1" "${@:2}"; } >"$clone/.tmp/tree-run.run"
}
tree_case() {  # $1=label $2=want (pass|held|steered|refused) $3=working directory, empty for none $4=command [$5=tool]
    # steered: held in the main session, and refused in a child by a steer that reads the call first
    local who extra cwd got want
    for who in main child; do
        checks=$((checks + 1))
        extra=""; cwd=""
        [[ "$who" == child ]] && extra=',"agent_id":"a1","agent_type":"general-purpose"'
        [[ -n "$3" ]] && cwd=",\"cwd\":$(quoted "$3")"
        (cd "${3:-$clone}" 2>/dev/null || cd "$clone" || exit 9
            printf '{"tool_name":"%s","tool_input":{"command":%s}%s%s}' "${5:-Bash}" "$(quoted "$4")" "$cwd" "$extra" \
            | GUARD_KIT_KNOB_FILE="$tmp/clone.knobs" GUARD_KIT_LOG="$tmp/friction.log" "$BIN" --hook shell-guard >/dev/null 2>"$tmp/err")
        case $? in
            0) got=pass ;;
            2) if grep -qF "a producer you recorded" "$tmp/err"; then got=held; else got=refused; fi ;;
            *) got=error ;;
        esac
        want="$2"
        [[ "$want" == steered ]] && { want=held; [[ "$who" == child ]] && want=refused; }
        [[ "$got" == "$want" ]] || {
            echo "  FAIL [$1, $who]: '$4' from '$3' was $got, want $want — $(head -c 300 "$tmp/err")"
            fails=$((fails + 1))
        }
    done
}

# the verbs in another tree pass and in the named one are held, by directory and by `git -C`
record 'tree=%s\n' "$other"
for verb in "commit -m done" "cherry-pick other" "rebase other" "add -A" "merge other" "revert HEAD" "am x.patch"; do
    tree_case "elsewhere ${verb%% *}"    pass "$spaced" "git $verb"
    tree_case "main ${verb%% *}"         pass "$clone"  "git $verb"
    tree_case "elsewhere -C ${verb%% *}" pass "$other"  "git -C \"$spaced\" $verb"
    tree_case "named ${verb%% *}"        held "$other"  "git $verb"
    tree_case "named -C ${verb%% *}"     held "$spaced" "git -C $other $verb"
done
for verb in "clean -fd" "mv a b" "rm f" "checkout nest" "switch nest" "restore f" "reset --hard" "apply x.patch"; do
    tree_case "elsewhere ${verb%% *}" pass "$clone" "git $verb"
    tree_case "named ${verb%% *}"     held "$other" "git $verb"
done

# the directory is git's own reading of it, however it is spelled
tree_case "named subdirectory"       held "$other/sub" "git commit -m done"
tree_case "named through a link"     held "$tmp/link" "git commit -m done"
tree_case "named -C link"            held "$clone" "git -C $tmp/link commit -m done"
tree_case "relative chain in"        held "$clone/sub" "git -C .. -C ../other commit -m done"
tree_case "relative chain out"       pass "$other/sub" "git -C .. -C \"../spaced tree\" commit -m done"
tree_case "link then parent"         held "$clone" "git -C sub/into/.. commit -m done"
tree_case "link then parent, chain"  held "$clone" "git -C sub/into -C .. commit -m done"
tree_case "last of two -C"           held "$clone" "git -C \"$spaced\" -C $other commit -m done"
tree_case "quoted -C"                held "$clone" "git -C '$other' commit -m done"
tree_case "half-quoted -C"           held "$clone" "git -C $tmp/'ot'her commit -m done"
tree_case "escaped -C"               held "$clone" "git -C $tmp/ot\\her commit -m done"
tree_case "empty -C"                 held "$other" "git -C '' commit -m done"
tree_case "path-spelled git"         held "$clone" "/usr/bin/git -C $other commit -m done"
tree_case "copied worktree"          held "$tmp/copied" "git commit -m done"
tree_case "git dir aimed at the named tree" held "$tmp/aimed" "git commit -m done"
tree_case "unrelated repository"     pass "$clone" "git -C $tmp/unrelated commit -m done"
tree_case "outside any repository"   held "$clone" "git -C $tmp commit -m done"
tree_case "inside the git dir"       held "$clone" "git -C .git commit -m done"
tree_case "missing -C"               held "$clone" "git -C $tmp/absent commit -m done"
tree_case "tilde -C"                 held "$clone" "git -C ~/x commit -m done"
tree_case "glob -C"                  held "$clone" "git -C $tmp/spaced* commit -m done"
tree_case "brace -C"                 steered "$clone" "git -C $tmp/{spaced,other} commit -m done"
tree_case "no working directory"     held "" "git commit -m done"
tree_case "relative working directory" held "sub" "git commit -m done"

# a record naming another repository's tree holds that tree and what a containing tree can reach in it,
# never a tree neither contains, read from a session in the record's clone; a mutation the rule cannot
# place and a tree git cannot answer hold
seed "$other/nest"
tree_case "a clone nested in the named tree" held "$clone" "git -C $other/nest commit -m done"
record 'tree=%s\n' "$tmp/unrelated"
tree_case "foreign: own clone"           pass "$clone" "git reset --hard"
tree_case "foreign: own clone's other"   pass "$other" "git commit -m done"
tree_case "foreign: named subdirectory"  held "$clone" "git -C $tmp/unrelated/sub add -A"
tree_case "foreign: named -C"            held "$clone" "git -C $tmp/unrelated commit -m done"
tree_case "foreign: unplaced"            held "$clone" "git --work-tree=$other commit -m done"
tree_case "foreign: no working directory" held "" "git commit -m done"
tree_case "foreign: a locator in a message" pass "$clone" "git commit -m 'fix git_dirs read'"
tree_case "foreign: a locator in a path"    pass "$clone" "git commit -- src/git_config.rs"
record 'tree=%s\n' "$other/nest"
for verb in "clean -ffd" "mv sub moved" "am x.patch" "apply x.patch"; do
    tree_case "foreign nested: container ${verb}" held "$other" "git $verb"
done
for verb in "checkout clone" "reset --hard" "clean -fdx" "stash -u" "rm -r nest" "commit -m done"; do
    tree_case "foreign nested: container ${verb}" pass "$other" "git $verb"
done
tree_case "foreign nested: named"            held "$clone" "git -C $other/nest commit -m done"
tree_case "foreign nested: elsewhere"        pass "$clone" "git reset --hard"
record 'tree=%s\n' "$tmp"
tree_case "foreign: no tree answered"    held "$clone" "git commit -m done"

# sibling linked trees in the clone's ignored scratch dir pass each other, neither containing the other,
# whether the named one is the foreign repository's or the clone's own
seed "$tmp/m"
git -C "$tmp/m" worktree add -q "$clone/.tmp/wts/wt-a" -b wt-a
git -C "$tmp/m" worktree add -q "$clone/.tmp/wts/wt-b" -b wt-b
git -C "$clone" worktree add -q "$clone/.tmp/wts/c-a" -b c-a
for named in wt-a c-a; do
    record 'tree=%s\n' "$clone/.tmp/wts/$named"
    tree_case "sibling of $named: -C"        pass "$clone" "git -C $clone/.tmp/wts/wt-b commit -m done"
    tree_case "sibling of $named: the named" held "$clone" "git -C $clone/.tmp/wts/$named commit -m done"
done
record 'tree=%s\n' "$other"

# what moves git elsewhere keeps the block
tree_case "--git-dir"            held "$clone" "git --git-dir=$other/.git commit -m done"
tree_case "--git-dir, two words" held "$clone" "git --git-dir $other/.git commit -m done"
tree_case "--work-tree"          held "$clone" "git --work-tree=$other commit -m done"
tree_case "--work-tree, two words" held "$clone" "git --work-tree $other commit -m done"
tree_case "--namespace"          held "$clone" "git --namespace=n commit -m done"
tree_case "--bare"               held "$clone" "git --bare commit -m done"
tree_case "GIT_DIR ahead"        held "$clone" "GIT_DIR=$other/.git git commit -m done"
tree_case "exported GIT_WORK_TREE" held "$clone" "export GIT_WORK_TREE=$other; git commit -m done"
tree_case "quoted GIT_DIR"       held "$clone" "export 'GIT_'DIR=$other/.git; git commit -m done"
tree_case "escaped GIT_DIR"      held "$clone" "export GIT\\_DIR=$other/.git; git commit -m done"
tree_case "exported GIT_CONFIG"  held "$clone" "export GIT_CONFIG_COUNT=1; git commit -m done"
tree_case "a locator in a message" pass "$clone" "git commit -m 'fix git_dirs read'"
tree_case "a locator in a path"  pass "$clone" "git commit -- src/git_config.rs"
for move in "cd $other" "'cd' $other" "c\\d $other" "command cd $other" "builtin cd $other"; do
    tree_case "moved by $move" steered "$clone" "$move; git commit -m done"
done
for move in "pushd $other" "popd" "eval 'cd $other'" "alias g='cd $other'" ". ./env.sh" "source ./env.sh"; do
    tree_case "moved by $move" held "$clone" "$move; git commit -m done"
done
tree_case "moved in a subshell"  steered "$clone" "(cd $other; git commit -m done)"
tree_case "moved in a group"     steered "$clone" "{ . ./env.sh; git commit -m done; }"
tree_case "moved after the first" held "$clone" "git add -A; pushd $other; git commit -m done"
tree_case "moved across a bare &" steered "$clone" "git commit -m done&cd $other;git commit -m done"
tree_case "a second git behind &" held "$clone" "git commit -m done & git -C $other commit -m done"
tree_case "a git behind a wrapper" held "$clone" "env -C $other git commit -m done; git commit -m done"
tree_case "moved by PowerShell"  steered "$clone" "Set-Location $other; git commit -m done" PowerShell
tree_case "moved by PowerShell, glued" held "$clone" "cd..; git commit -m done" PowerShell
tree_case "moved on the line above" held "$clone" "cd $other"$'\n'"git commit -m done"
tree_case "moved in a condition" steered "$clone" "if cd $other; then git commit -m done; fi"
tree_case "moved by a trap"      held "$clone" "trap 'cd $other' DEBUG; git commit -m done"
tree_case "moved in a function"  steered "$clone" "go() { . ./env.sh; }; go; git commit -m done"
tree_case "moved by a listed directory" held "$clone" "pushd -n $other; popd; git commit -m done"
tree_case "moved by a script, PowerShell" held "$clone" ".\\go.ps1; git commit -m done" PowerShell
tree_case "moved by a sourced script, PowerShell" held "$clone" ". .\\go.ps1; git commit -m done" PowerShell
tree_case "moved by an alias, PowerShell" steered "$clone" "sl $other; git commit -m done" PowerShell
tree_case "-C after the verb moves nothing" pass "$clone" "git commit -C other"
tree_case "-C after the verb, named" held "$other" "git commit -C spaced"
tree_case "continued line"       held "$clone" "git \\"$'\n'"-C $other commit -m done"
tree_case "moved by a drive"    held "$clone" "D:; git commit -m done" PowerShell
tree_case "PowerShell named"     held "$clone" "git -C '$other' commit -m done" PowerShell
tree_case "PowerShell elsewhere" pass "$other" "git -C \"$spaced\" commit -m done" PowerShell
tree_case "PowerShell named, git.exe" held "$clone" "git.exe -C '$other' reset --hard" PowerShell
tree_case "PowerShell elsewhere, git.exe" pass "$other" "git.exe -C \"$spaced\" commit -m done" PowerShell
tree_case "PowerShell named, call operator" held "$spaced" "& 'git' -C '$other' commit -m done" PowerShell
tree_case "PowerShell elsewhere, call operator" pass "$other" "& git -C \"$spaced\" commit -m done" PowerShell
tree_case "PowerShell, git.exe the read does not reach" held "$clone" "cmd /c git.exe -C '$other' add -A; git commit -m done" PowerShell

# a name the call itself defines keeps the block
tree_case "alias writing core.worktree" steered "$clone" "git -c alias.w='config core.worktree $other' w; git commit -m done"
tree_case "alias shelling out"   steered "$clone" "git -c alias.w='!git -C $other add -A' w; git commit -m done"
tree_case "alias, upper case"    steered "$clone" "git -c ALIAS.w='!git -C $other add -A' w; git commit -m done"
tree_case "alias, glued value"   held "$clone" "git -calias.w='!git -C $other add -A' w; git commit -m done"
tree_case "alias, config-env"    held "$clone" "git --config-env=alias.w=W w; git commit -m done"
tree_case "alias, PowerShell"    held "$clone" "git -c alias.w='!git -C $other add -A' w; git commit -m done" PowerShell
tree_case "a function running git" steered "$clone" "g() { git -C $other add -A; }; g; git commit -m done"
tree_case "a function keyword running git" steered "$clone" "function g { git -C $other add -A; }; g; git commit -m done"
tree_case "a function, the body alone" steered "$clone" "g() { git -C $other commit -m done; }; g"
tree_case "a function, spaced parentheses" steered "$clone" "g () { git -C $other commit -m done; }; g"
tree_case "a function, subshell body" held "$clone" "g() ( git -C \"$spaced\" add -A ); g; git -C \"$spaced\" commit -m done"
tree_case "a function, git later in its body" steered "$clone" "g() { echo hi; git -C \"$spaced\" add -A; }; g; git -C \"$spaced\" commit -m done"
tree_case "a function, PowerShell" held "$other" "function g { git -C '$spaced' add -A }; g; git -C '$spaced' commit -m done" PowerShell
tree_case "a provider path by concatenation" held "$clone" "Set-Item ('En'+'v:HOME') $other/.git; git commit -m done" PowerShell
tree_case "a provider path in a script block" held "$clone" "Invoke-Command { Set-Item x y }; git commit -m done" PowerShell
tree_case "a provider path in a subexpression" held "$clone" "Set-Item @('En'+'v:HOME') x; git commit -m done" PowerShell
tree_case "a computed word git leads holds nothing" pass "$other" "git -C \"$spaced\" commit -m ('do'+'ne')" PowerShell
tree_case "a computed word ahead of git holds" held "$other" "Write-Output ('a'+'b'); git -C \"$spaced\" commit -m done" PowerShell

# an assignment ahead of git, whatever it names, and a variable set earlier in the call
tree_case "sequence editor with code" held "$clone" "GIT_SEQUENCE_EDITOR='touch $other/x; true' git rebase -i other"
tree_case "editor with code"     held "$clone" "GIT_EDITOR='touch $other/x; true' git commit -m done"
tree_case "editor with a quote"  held "$clone" "GIT_EDITOR='sh -c \"touch $other/x\"' git commit -m done"
for name in HOME XDG_CONFIG_HOME GIT_EXEC_PATH PATH UNLISTED; do
    tree_case "$name ahead"      held "$clone" "$name=$tmp git commit -m done"
done
tree_case "empty value ahead"    held "$clone" "HOME= git commit -m done"
tree_case "appended value ahead" held "$clone" "HOME+=/x git commit -m done"
tree_case "behind a wrapper"     held "$clone" "time HOME=$tmp git commit -m done"
tree_case "behind a quoted one"  held "$clone" "A='x\"y' HOME=$tmp git commit -m done"
tree_case "inert beside another" held "$clone" "GIT_EDITOR=true HOME=$tmp git commit -m done"
tree_case "true and more"        held "$clone" "GIT_EDITOR='true ; make' git commit -m done"
tree_case "assigned earlier"     refused "$clone" "HOME=$tmp; git commit -m done"
tree_case "assigned in a group"  steered "$clone" "{ HOME=$tmp; }; git commit -m done"
for set in "export HOME=$tmp" "export HOME\\=$tmp" "'export' HOME=$tmp" "builtin export HOME=$tmp" "declare -x HOME=$tmp" \
    "typeset -x HOME=$tmp" "readonly HOME=$tmp" "printf -v HOME %s $tmp" "unset HOME" "eval 'HOME=$tmp'" \
    "export GIT_EDITOR=true HOME=$tmp" "export GIT_EDITOR"; do
    tree_case "set by $set"      held "$clone" "$set; git commit -m done"
done
for set in "{ export HOME=$tmp; }" "e() { export HOME=$tmp; }; e"; do
    tree_case "set by $set"      steered "$clone" "$set; git commit -m done"
done
tree_case "set in a subshell"    held "$clone" "(export HOME=$tmp; git commit -m done)"
tree_case "set by a loop"        held "$clone" "for HOME in $tmp; do git commit -m done; done"
tree_case "set on the line above" held "$clone" "export HOME=$tmp"$'\n'"git commit -m done"
tree_case "set by PowerShell"    held "$clone" "Set-Item Env:HOME $tmp; git commit -m done" PowerShell
tree_case "set by .NET"          held "$clone" "[Environment]::SetEnvironmentVariable('HOME','$tmp'); git commit -m done" PowerShell
# an editor that runs nothing is the ordinary non-interactive rebase
for editor in "GIT_SEQUENCE_EDITOR=true" "GIT_SEQUENCE_EDITOR=:" "GIT_EDITOR=true" "GIT_EDITOR=:" "GIT_EDITOR='true'" \
    "GIT_EDITOR=true GIT_SEQUENCE_EDITOR=:" "export GIT_EDITOR=true;"; do
    tree_case "$editor"          pass "$clone" "$editor git rebase -i other"
    tree_case "$editor, named"   held "$other" "$editor git rebase -i other"
done
# an `=` that assigns nothing
for plain in "echo A=b" "grep --color=never x f" "git log --format=%h"; do
    tree_case "beside $plain"    pass "$clone" "$plain; git commit -m done"
done
tree_case "a message that assigns" pass "$clone" "git commit -m HOME=x"

# a `git config` of the same call, whatever it names
tree_case "core.worktree"        held "$clone" "git config core.worktree $other && git reset --hard"
tree_case "a worktree's own configuration" held "$clone" "git config extensions.worktreeConfig true && git config --worktree core.worktree $other && git reset --hard"
for config in "git config user.name x" "git 'config' user.name x" "git con\\fig user.name x" "git -C \"$spaced\" config user.name x" \
    "git --no-pager config user.name x" "git --frobnicate config user.name x" "/usr/bin/git config user.name x"; do
    tree_case "ahead, $config"   held "$clone" "$config; git commit -m done"
done
tree_case "a config behind"      held "$clone" "git commit -m done; git config user.name x"
tree_case "a config, PowerShell" held "$clone" "git config user.name x; git commit -m done" PowerShell
tree_case "a config alone"       pass "$other" "git config user.name x"
tree_case "a path named config"  pass "$clone" "git commit -m config -o config"

# one held pair blocks the call, and nothing beside a free one does
tree_case "one of two held"      held "$clone" "git add -A && git -C $other commit -m done"
tree_case "two free"             pass "$clone" "git add sub && git -C \"$spaced\" rebase other && git merge -m done"
tree_case "unmodelled beside"    held "$clone" "git commit -m done; git --frobnicate -C $other commit -m done"
tree_case "conventional message" pass "$clone" "git commit -m 'feat(cd): teach git & cd; (pushd) it'"
tree_case "message of two paragraphs" pass "$clone" $'git commit -m "title\n\nthe body; cd is a word"'
tree_case "message from a heredoc" pass "$clone" $'git commit -F - <<\'EOF\'\ntitle\n\nthe body; cd is a word\nEOF'
tree_case "read in the named tree" pass "$other" "git status"

# the block names the tree and the form that is read
tree_case "named" held "$other" "git commit -m done"
checks=$((checks + 1))
if ! grep -qF "for work tree $other" "$tmp/err" || ! grep -qF "git -C <tree>" "$tmp/err" || ! grep -qF "its record names that tree" "$tmp/err"; then
    echo "  FAIL [names-the-tree]: $(cat "$tmp/err")"; fails=$((fails + 1))
fi

# the record's path, as its writer may spell it
free_there() {  # $1=label: the record holds the other tree, and the main checkout is free
    tree_case "$1, named" held "$other" "git commit -m done"
    tree_case "$1, elsewhere" pass "$clone" "git commit -m done"
}
record 'tree=%s\r\n' "$other";          free_there "a carriage return"
record 'tree=%s\nnote\n' "$other";      free_there "a third line"
record 'tree=%s/sub/deep\n' "$other";   free_there "a subdirectory"
record 'tree=%s\n' "$tmp/link";         free_there "a link"
record 'tree=%s/\n' "$other";           free_there "a trailing slash"
record 'tree=%s\n' "$spaced"
tree_case "spaced, named"     held "$spaced" "git commit -m done"
tree_case "spaced, elsewhere" pass "$other" "git commit -m done"

# a record naming no tree git answers for holds the whole clone
for shape in "" "tree=$other" "tree=other\n" "tree=~/other\n" "tree=$tmp/absent\n" "tree=$tmp/gone\n" \
    "tree=$clone/.git\n" "tree= $other\n" "tree=$other \n" "\ntree=$other\n" "Tree=$other\n"; do
    record "$shape"
    tree_case "record tail '$shape'" held "$clone" "git commit -m done"
    tree_case "record tail '$shape', -C" held "$clone" "git -C \"$spaced\" rebase other"
done

# a second live record with no tree beside one naming another holds the clone; a dead one holds nothing
record 'tree=%s\n' "$other"
printf 'pid=%s run=whole-clone\n' "$live" >"$clone/.tmp/whole-clone.run"
tree_case "a whole-clone record beside" held "$clone" "git commit -m done"
checks=$((checks + 1))
if ! grep -qF "whole-clone" "$tmp/err" || grep -qF "'tree-run'" "$tmp/err"; then
    echo "  FAIL [names-the-holder]: $(cat "$tmp/err")"; fails=$((fails + 1))
fi
printf 'pid=2147483646 run=whole-clone\n' >"$clone/.tmp/whole-clone.run"
tree_case "a dead record beside" pass "$clone" "git commit -m done"
rm -f "$clone/.tmp/whole-clone.run"

# a live none record holds nothing, and a live whole-clone record beside the same commit holds the clone
record 'tree=none\n'
tree_case "a none record" pass "$clone" "git commit -m done"
tree_case "a none record, another tree" pass "$other" "git commit -m done"
record 'tree=\n'
tree_case "a whole-clone record" held "$clone" "git commit -m done"

# a producer nested in the acting tree: the verbs that reach into it stay held from the outer tree alone,
# the ref-moving and path-writing ones only where the outer checkout tracks the nest or leaves it unignored;
# a pass from the main checkout meets the steers after this rule, so it is asserted as theirs
record 'tree=%s\n' "$nest"
reaching=("clean -ffd" "clean -f -f -d" "clean -fdf" "clean --force --fo" "mv sub moved" "am x.patch" "apply x.patch")
set_aside=("checkout other" "switch other" "restore nest" "reset --hard" "cherry-pick other" "rebase other" \
    "merge other" "revert HEAD" "rm -r nest")
for verb in "${reaching[@]}"; do
    tree_case "outer ${verb}"              held "$clone" "git $verb"
    tree_case "outer subdirectory ${verb}" held "$clone/sub" "git $verb"
    tree_case "outer -C ${verb}"           held "$other" "git -C $clone $verb"
done
for verb in "${set_aside[@]}" "clean -fdx" "clean -f -d -e f" "stash -u" "stash -a" "stash pop" "commit -m done" "add -A"; do
    want=pass
    [[ "$verb" == stash* ]] && want=refused
    tree_case "outer ${verb}"              "$want" "$clone" "git $verb"
    tree_case "outer subdirectory ${verb}" "$want" "$clone/sub" "git $verb"
    tree_case "outer -C ${verb}"           refused "$other" "git -C $clone $verb"
done
for verb in "${reaching[@]}" "${set_aside[@]}" "stash" "commit -m done" "add -A"; do
    tree_case "beside ${verb}"    pass "$other" "git $verb"
    tree_case "beside -C ${verb}" pass "$clone" "git -C $other $verb"
    tree_case "nested ${verb}"    held "$nest" "git $verb"
done
# a nest the outer checkout tracks, or leaves unignored, is written by the ref-moving and path-writing verbs
git -C "$clone" add -f nest 2>/dev/null
for verb in "${set_aside[@]}"; do
    tree_case "outer, tracked nest: ${verb}" held "$clone" "git $verb"
done
tree_case "outer, tracked nest: stash -u" refused "$clone" "git stash -u"
git -C "$clone" rm -q --cached nest
git -C "$clone" worktree add -q "$clone/sub/inner" -b inner
record 'tree=%s\n' "$clone/sub/inner"
for verb in "${set_aside[@]}"; do
    tree_case "outer, unignored nest: ${verb}" held "$clone" "git $verb"
done
tree_case "outer, unignored nest: clean -fdx" pass "$clone" "git clean -fdx"
git -C "$clone" worktree remove --force "$clone/sub/inner"
record 'tree=%s\n' "$nest"
# the refusal names the way through and the narrowed set, and only where the acting tree contains the producer's
tree_case "outer, named" held "$clone" "git apply x.patch"
checks=$((checks + 1))
grep -qF "from a work tree that does not contain the producer's, or with 'git -C <that work tree>" "$tmp/err" \
    && grep -qF "where this checkout ignores the producer's tree and its index tracks nothing there" "$tmp/err" \
    || { echo "  FAIL [names-the-way-through]: $(cat "$tmp/err")"; fails=$((fails + 1)); }
# text the shell expands nothing in, naming git or a directory change, leaves the exemption standing, and
# the same text without a mark, a verb that reaches the nest and a call aimed at the nest stay held
tree_case "outer, a mark beside git's name"  pass "$clone" "echo 'the \`git add\` arm' && git add a.md"
tree_case "outer, a heredoc naming git"      pass "$clone" "cat <<'EOF'
cd x; git \$(b)
EOF
git commit -m done"
tree_case "outer, git's name and no mark"    held "$clone" "echo 'the git add arm' && git add a.md"
tree_case "outer, a mark beside an apply"    held "$clone" "echo 'the \`git add\` arm' && git apply x.patch"
tree_case "outer, a mark and the nest named" held "$clone" "echo 'the \`git add\` arm' && git -C nest add a.md"
tree_case "nested, a mark beside git's name" held "$nest" "echo 'the \`git add\` arm' && git add a.md"
tree_case "nested, named" held "$nest" "git cherry-pick other"
checks=$((checks + 1))
! grep -qF "does not contain the producer's" "$tmp/err" \
    || { echo "  FAIL [way-through-elsewhere]: $(cat "$tmp/err")"; fails=$((fails + 1)); }
# git itself: a commit adding a new path under the nest is what those verbs write there, and what `add`
# and `commit` do not
(
    set -e
    export GIT_AUTHOR_NAME=t GIT_AUTHOR_EMAIL=t@example.invalid GIT_COMMITTER_NAME=t GIT_COMMITTER_EMAIL=t@example.invalid
    cd "$tmp" && git init -q reach && cd reach
    : >f && git add f && git commit -qm seed && git branch inner
    git checkout -qb adds && mkdir in && echo outer >in/new && git add in/new && git commit -qm adds
    git checkout -q - && rm -rf in && git worktree add -q in inner
    git add in && git commit -q --allow-empty -am outer && [[ ! -e in/new ]]
    git rm -q --cached in && git commit -qm unlinked
    git cherry-pick adds
    [[ -e in/new ]]
) >"$tmp/reach.out" 2>&1 || { echo "  FAIL [a new path under the nest]: $(cat "$tmp/reach.out")"; fails=$((fails + 1)); }
checks=$((checks + 1))
record 'tree=%s\n' "$clone"
tree_case "nested clean under an outer producer" pass "$nest" "git clean -ffd"
tree_case "nested cherry-pick under an outer producer" pass "$nest" "git cherry-pick other"

# an option that lets a verb act outside its own tree keeps the block, under any abbreviation git takes
record 'tree=%s\n' "$other"
for opt in "--unsafe-paths" "--uns" "'--unsafe'-paths" "--unsafe\\-paths"; do
    tree_case "apply $opt" held "$clone" "git apply $opt x.patch"
done
tree_case "apply --unidiff-zero" pass "$clone" "git apply --unidiff-zero x.patch"
for opt in "--exec 'make'" "--exec='make'" "--ex 'make'" "-x 'make'" "-x'make'" "-ix 'make'" "'-x' make"; do
    tree_case "rebase $opt" held "$clone" "git rebase $opt other"
done
tree_case "rebase -Xtheirs"  pass "$clone" "git rebase -i -Xtheirs other"
tree_case "cherry-pick -x"   pass "$clone" "git cherry-pick -x other"
tree_case "PowerShell apply, quoted option" held "$clone" "git apply '--unsafe-paths' x.patch" PowerShell
record 'tree=%s\n' "$clone"
tree_case "outer commit under an outer producer" held "$clone" "git commit -m done"

# a variable of the hook's own environment that locates a repository answers alike for both trees
record 'tree=%s\n' "$other"
export GIT_DIR="$clone/.git"
tree_case "the hook's GIT_DIR" held "$clone" "git commit -m done"
unset GIT_DIR
export GIT_WORK_TREE="$clone"
tree_case "the hook's GIT_WORK_TREE" held "$clone" "git commit -m done"
unset GIT_WORK_TREE

# the block names the tree statement, this work tree filled in, where a held record holds the whole clone
names() {  # $1=label $2=working directory $3=text the block must carry, empty for no tree statement
    checks=$((checks + 1))
    (cd "$2" && printf '{"tool_name":"Bash","tool_input":{"command":"git commit -m done"},"cwd":%s}' "$(quoted "$2")" \
        | GUARD_KIT_KNOB_FILE="$tmp/clone.knobs" GUARD_KIT_LOG="$tmp/friction.log" "$BIN" --hook shell-guard >/dev/null 2>"$tmp/err")
    if [[ -n "$3" ]] && ! grep -qF -- "$3" "$tmp/err"; then
        echo "  FAIL [$1]: the block does not carry '$3' — $(cat "$tmp/err")"; fails=$((fails + 1))
    elif [[ -z "$3" ]] && grep -qF 'echo "tree=' "$tmp/err"; then
        echo "  FAIL [$1]: a treed record's block names a tree statement — $(cat "$tmp/err")"; fails=$((fails + 1))
    fi
}
names "a treed record's block" "$other" ""
record ''
names "an untreed record's block" "$clone" "echo \"tree=$clone\" >> "
names "an untreed record's block, its record" "$clone" "tree-run.run'"
rm -f "$clone/.tmp/tree-run.run"

# rule `bounded_wait`'s arm (B0) grants the tree statement naming the launch directory's own work tree
# alone, and the correctives teach it with that tree filled in
printf 'GUARD_KIT_SCRATCH_DIRS[] = .tmp\nGUARD_KIT_SETTINGS = %s/launch-settings.json\n' "$tmp" >"$tmp/launch.knobs"
printf '{"permissions":{"allow":["Bash(make build)"]}}\n' >"$tmp/launch-settings.json"
launched() {  # $1=label $2=want (allow|fallthrough|block) $3=working directory, empty for none $4=command [$5=text the block must carry] [$6=background] [$7=tool]
    checks=$((checks + 1))
    local cwd="" bg="" got
    [[ -n "$3" ]] && cwd=",\"cwd\":$(quoted "$3")"
    [[ -n "${6:-}" ]] && bg=',"run_in_background":true'
    (cd "${3:-$clone}" && printf '{"tool_name":"%s","tool_input":{"command":%s%s}%s}' "${7:-Bash}" "$(quoted "$4")" "$bg" "$cwd" \
        | GUARD_KIT_KNOB_FILE="$tmp/launch.knobs" GUARD_KIT_LOG="$tmp/friction.log" "$BIN" --hook shell-guard >"$tmp/out" 2>"$tmp/err")
    case $? in
        0) got=fallthrough; grep -qF '"permissionDecision":"allow"' "$tmp/out" && got=allow ;;
        2) got=block ;;
        *) got=error ;;
    esac
    if [[ "$got" != "$2" ]]; then
        echo "  FAIL [$1]: '$4' from '$3' was $got, want $2 — $(head -c 300 "$tmp/err")"; fails=$((fails + 1))
    elif [[ -n "${5:-}" ]] && ! grep -qF -- "$5" "$tmp/err"; then
        echo "  FAIL [$1]: the block does not carry '$5' — $(cat "$tmp/err")"; fails=$((fails + 1))
    fi
}
at() {  # $1=record path $2=tree statement's path, empty for none
    local tree=""
    [[ -n "$2" ]] && tree="echo \"tree=$2\" >> $1; "
    printf 'make build > .tmp/b.log 2>&1 & echo "pid=$! run=b" > %s; %swait; rm -f %s' "$1" "$tree" "$1"
}
launched "untreed launch"                allow       "$clone" "$(at .tmp/b.run "")"
launched "treed launch, its root"        allow       "$clone" "$(at .tmp/b.run "$clone")"
launched "treed launch, a directory"     allow       "$clone" "$(at .tmp/b.run "$clone/sub")"
launched "treed launch, from a subdir"   allow       "$clone/sub" "$(at ../.tmp/b.run "$clone")"
launched "treed launch, linked tree"     allow       "$other" "$(at "$clone/.tmp/b.run" "$other")"
launched "treed launch, the main tree"   block       "$other" "$(at "$clone/.tmp/b.run" "$clone")" "linked worktree"
launched "treed launch, another tree"    fallthrough "$clone" "$(at .tmp/b.run "$other")"
launched "treed launch, relative"        block       "$clone" "$(at .tmp/b.run "sub")" "'echo \"tree=$clone\" >> .tmp/b.run'"
launched "treed launch, relative, linked" block      "$clone" "$(at .tmp/b.run "../other")""'echo \"tree=$other\" >> .tmp/b.run'"
launched "treed launch, the forms named" block       "$clone" "$(at .tmp/b.run "sub")" "a rooted path, empty, or the word none"
launched "treed launch, relative, no cwd" block      ""       "$(at .tmp/b.run "sub")" "<the work tree's rooted path>"
launched "treed launch, relative, bg"    block       "$clone" "echo \"pid=\$\$ run=b\" > .tmp/b.run; echo \"tree=sub\" >> .tmp/b.run; make build" "no reader takes that value" bg
launched "treed launch, another repo"    fallthrough "$clone" "$(at .tmp/b.run "$tmp/unrelated")"
launched "treed launch, no work tree"    fallthrough "$clone" "$(at .tmp/b.run "$tmp")"
launched "treed launch, no cwd"          fallthrough ""       "$(at .tmp/b.run "$clone")"
launched "treed launch, another record"  fallthrough "$clone" "make build > .tmp/b.log 2>&1 & echo \"pid=\$! run=b\" > .tmp/b.run; echo \"tree=$clone\" >> .tmp/c.run; wait"
launched "tree before record"            fallthrough "$clone" "make build > .tmp/b.log 2>&1 & echo \"tree=$clone\" >> .tmp/b.run; echo \"pid=\$! run=b\" > .tmp/b.run; wait"
launched "unrecorded, treed corrective"  block       "$clone" "make build > .tmp/b.log 2>&1" "echo \"tree=$clone\" >> .tmp/<key>.run; wait" bg
launched "unrecorded, the tree's word"   block       "$clone" "make build > .tmp/b.log 2>&1" "depends on this work tree alone" bg
launched "wait, treed corrective"        block       "$clone" "until [ -f .tmp/m ]; do sleep 30; done" "echo \"tree=$clone\" >> .tmp/<key>.run; wait" bg
launched "unrecorded, no cwd"            block       ""       "make build > .tmp/b.log 2>&1" "> .tmp/<key>.run; wait; rm -f" bg
launched "PowerShell, treed corrective"  block       "$clone" "pwsh -File b.ps1" "-Value \"pid=\$PID run=<key>\`ntree=$clone\`n\"; try" bg PowerShell
launched "PowerShell, the tree's word"   block       "$clone" "pwsh -File b.ps1" "depends on this work tree alone" bg PowerShell
launched "PowerShell, no cwd"            block       ""       "pwsh -File b.ps1" "-Value \"pid=\$PID run=<key>\`n\"; try" bg PowerShell

# the worktrees of a bare clone are trees of one repository too
printf 'GUARD_KIT_SCRATCH_DIRS[] = %s/bare-a/.tmp\n' "$tmp" >"$tmp/clone.knobs"
printf 'pid=%s run=bare-run\ntree=%s\n' "$live" "$tmp/bare-b" >"$tmp/bare-a/.tmp/bare-run.run"
tree_case "bare clone, elsewhere" pass "$tmp/bare-a" "git commit -m done"
tree_case "bare clone, named"     held "$tmp/bare-b" "git commit -m done"

if [[ "$fails" -gt 0 ]]; then
    echo "git-mutation-under-producer.test: $fails of $checks assertion(s) failed"
    exit 1
fi
echo "git-mutation-under-producer.test: ok ($checks assertions; the write set blocks under a live record, a handoff-bearing one included, on a Bash or a PowerShell call however git and its subcommand are spelled, read-only git and every conservative direction decline, rule \`bounded_write\` withholds a removal of a live record, and rule \`wait_no_producer\` blocks a backgrounded file-test wait, bare or behind a banner, until a record names a live pid; a record naming its work tree holds that tree alone, a none record holds nothing, a tree of another repository passes unless it contains the record's or lies in it, and from a containing tree only the verbs that reach the nested one are held, the ref-moving ones where the containing checkout tracks it or leaves it unignored, for a main session and a child, and every directory the rule cannot read keeps the block; rule \`bounded_wait\` grants a launch whose tree statement names its own work tree alone and refuses one whose tree statement is relative, naming the rooted spelling, and the correctives and the block name that statement filled in, the PowerShell corrective naming the tree line in its record's value)"
exit 0
