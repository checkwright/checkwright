#!/usr/bin/env bash
# spec: guard-kit/SPEC.md §Testing — rule `worktree_confinement` from the one place it applies, a linked worktree's working tree, which the decision table's sandbox cannot be: the shell-guard member is driven from a scratch worktree this suite adds and removes, over a main checkout it builds
set -uo pipefail
source "$(dirname "${BASH_SOURCE[0]}")/../../gate-sdk/lib/test-hermetic.sh"

BIN="$GATE_SDK_NATIVE_BIN"
[[ -x "$BIN" ]] || { echo "worktree-confinement.test: the gate binary $BIN is absent — build it first"; exit 2; }
BIN="$(cd "$(dirname "$BIN")" && pwd -P)/$(basename "$BIN")"

SANDBOX="$(cd "$(mktemp -d)" && pwd -P)"
trap 'rm -rf "$SANDBOX"' EXIT

fails=0
checks=0

main="$SANDBOX/main"
mkdir -p "$main/docs"
printf 'foo\n' >"$main/docs/a.md"
printf '.tmp/\n.claude/worktrees/\n*.local.md\n' >"$main/.gitignore"
git -C "$main" init -q -b main
git -C "$main" -c user.email=t@example.invalid -c user.name=t add -A
git -C "$main" -c user.email=t@example.invalid -c user.name=t commit -qm seed
mkdir -p "$main/.tmp"
wt="$main/.claude/worktrees/agent-01"
git -C "$main" worktree add -q -b agent-branch "$wt" HEAD

# spec: guard-kit/SPEC.md §Testing — the measured isolated toolset carries no Glob or Grep, so the
# search tools are emptied and rules `find_glob` and `git_grep` leave the searches to rule `worktree_confinement`, as they do there
printf 'GUARD_KIT_SEARCH_TOOLS =\n' >"$SANDBOX/default.knobs"
printf 'GUARD_KIT_SEARCH_TOOLS =\nGUARD_KIT_WORKTREE_READS = off\n' >"$SANDBOX/off.knobs"
printf 'GUARD_KIT_SEARCH_TOOLS =\nGUARD_KIT_RO_BINS[] = grep\nGUARD_KIT_RO_BINS[] = awk\nGUARD_KIT_RO_FORMS[awk] = none\n' >"$SANDBOX/awk.knobs"
printf 'GUARD_KIT_SEARCH_TOOLS =\nGUARD_KIT_RO_BINS[] = grep\nGUARD_KIT_RO_BINS[] = lister\nGUARD_KIT_RO_BINS[] = md5sum\nGUARD_KIT_RO_FORMS[md5sum] = none\n' >"$SANDBOX/undeclared.knobs"

tool=Bash
at="$wt"
extra=""
payload() {  # the payload names the tool `tool` holds, with the fields `extra` holds
    local c="$1"
    c="${c//\\/\\\\}"
    c="${c//\"/\\\"}"
    c="${c//$'\n'/\\n}"
    printf '{"tool_name":"%s",%s"tool_input":{"command":"%s"}}' "$tool" "$extra" "$c"
}

decide() {  # $1=knob file $2=command, from the directory `at` holds — prints block, allow, fallthrough or other:<rc>
    local out rc
    out="$(cd "$at" && payload "$2" | GUARD_KIT_KNOB_FILE="$1" GATE_SDK_NATIVE_BIN="$BIN" GUARD_KIT_LOG="$SANDBOX/friction.log" "$BIN" --hook shell-guard 2>"$SANDBOX/err")"
    rc=$?
    if [[ "$rc" -eq 2 ]]; then
        echo block
    elif [[ "$rc" -ne 0 ]]; then
        echo "other:$rc"
    elif [[ "$out" == *'"permissionDecision":"allow"'* ]]; then
        echo allow
    elif [[ -z "$out" ]]; then
        echo fallthrough
    else
        echo "other:$out"
    fi
}

want() {  # $1=label $2=knob file $3=want $4=command [$5=block text]
    checks=$((checks + 1))
    local got
    got="$(decide "$2" "$4")"
    if [[ "$got" != "$3" ]]; then
        echo "  FAIL [$1]: '$4' gave $got, want $3 — $(cat "$SANDBOX/err")"
        fails=$((fails + 1))
    elif [[ -n "${5:-}" ]] && ! grep -qF -- "$5" "$SANDBOX/err"; then
        echo "  FAIL [$1]: '$4' blocked without '$5' — $(cat "$SANDBOX/err")"
        fails=$((fails + 1))
    fi
}

d="$SANDBOX/default.knobs"
refusal="reaches the main checkout"

# --- allowed: the journal by shell under the main scratch dir, reads of the main checkout, and a
#     read redirected into the session's own worktree; a journal append failing the literal test, a
#     quoted or heredoc one, takes no grant and reaches the harness's own path
want journal-append    "$d" allow "printf x >> $main/.tmp/journal.md"
want journal-quoted    "$d" fallthrough "printf 'x\n' >> $main/.tmp/journal.md"
want journal-heredoc   "$d" fallthrough "cat >> $main/.tmp/journal.md <<'EOF'"$'\n'"a finding"$'\n'"EOF"
want grep-main         "$d" allow "grep -rn foo $main/docs"
want grep-head-main    "$d" allow "grep -rn foo $main/docs | head -5"
want find-name-main    "$d" allow "find $main/docs -name a.md"
want read-to-own       "$d" fallthrough "grep -rn foo $main/docs > found.txt"
want banner-printf     "$d" allow "printf x; ls $main/docs"

# --- blocked: every write form over the main checkout, however it is spelled
want find-delete       "$d" block "find $main/docs -delete" "$refusal"
want find-fprint       "$d" block "find $main/docs -fprint found.txt" "$refusal"
want touch-main        "$d" block "touch $main/new.txt" "$refusal"
want traversal         "$d" block "touch ../../../new.txt" "$refusal"
want scratch-fold      "$d" block "touch $main/.tmp/../escape.txt" "$refusal"
want ignored-outside   "$d" block "printf 'x\n' >> $main/notes.local.md" "$refusal"
want git-c-amend       "$d" block "git -C $main commit --amend --no-edit" "$refusal"
want read-to-main      "$d" block "grep -rn foo $main/docs > $main/found.txt" "$refusal"
want read-dup-to-main  "$d" block "grep -rn foo $main/docs >& $main/found.txt" "$refusal"
# --- a redirect glued behind a path is no part of it, whether the path is the confined root, a file in it or
#     a quoted one; glued behind the own root or the scratch dir it leaves that path as it reads
for form in "touch @>>/dev/null" "touch @>/dev/null" "touch @&>/dev/null" "touch @/new.txt>/dev/null" "touch \"@\">/dev/null" \
    "rm -rf @<docs/a.md" "touch @>/dev/null 2>&1" "(touch @>/dev/null; ls)"; do
    want "glued-redirect $form" "$d" block "${form//@/$main}"
done
want glued-steer       "$d" block "rm -rf $main>/dev/null" "'$main' $refusal"
want glued-target      "$d" block "touch inside.txt>$main/new.txt" "$refusal"
want glued-own         "$d" fallthrough "touch $wt>>/dev/null"
want glued-scratch     "$d" fallthrough "touch $main/.tmp>/dev/null"
want glued-digit       "$d" fallthrough "touch ${main}2>/dev/null"
want glued-quoted-mark "$d" fallthrough "touch 'a>$main'"
# --- a `printf` that assigns is no banner: what it sets, the read's own name is resolved by
want printf-assigns    "$d" block "printf -v PATH d; ls $main/docs" "$refusal"
want printf-glued      "$d" block "printf -vPATH d; ls $main/docs" "$refusal"
want printf-quoted     "$d" block "printf '-v' PATH d; ls $main/docs" "$refusal"
# --- a definition named for a roster reader or a banner is that name's body and no read, whatever the
#     body's shape; a `find` group's parentheses are its own arguments, escaped or quoted
want defines-ls        "$d" block "ls () ( rm $main/docs/a.md ); ls x" "$refusal"
want defines-glued     "$d" block "ls() ( rm $main/docs/a.md ); ls x" "$refusal"
want defines-spaced    "$d" block "ls ( ) ( rm $main/docs/a.md ); ls x" "$refusal"
want defines-find      "$d" block "find () ( rm $main/docs/a.md ); find x" "$refusal"
want defines-echo      "$d" block "echo () ( rm $main/docs/a.md ); ls x; echo y" "$refusal"
want defines-test      "$d" block "ls () [[ -f $main/docs/a.md ]]; ls x" "$refusal"
want defines-arith     "$d" block "ls () (( 1 + $main/docs/a.md )); ls x" "$refusal"
want defines-newline   "$d" block "ls ()"$'\n'"( rm $main/docs/a.md )"$'\n'"ls x" "$refusal"
want defines-piped     "$d" block "ls x | cat () ( rm $main/docs/a.md )" "$refusal"
want defines-later     "$d" block "ls $main/docs; ls () ( ls ); ls x" "$refusal"
want find-group        "$d" fallthrough "find $main/docs \\( -name a.md -o -name b.md \\)"
want find-group-lead   "$d" fallthrough "find \\( -name a.md -o -path $main/docs \\)"
want find-group-quoted "$d" fallthrough "find $main/docs '(' -name a.md ')'"
want quoted-paren      "$d" block "touch $main/docs/a.md; ls '('" "$refusal"
want quoted-paren-read "$d" fallthrough "ls '(' $main/docs"
want banner-paren      "$d" fallthrough "echo '(x)'; ls $main/docs"
# --- off Windows a backslash is a filename byte, so a path spelling the own root or the scratch dir
#     with a backslash after it names a file beside that directory, in the main checkout
case "${OSTYPE:-}" in msys* | cygwin* | win32*) ;; *)
    want backslash-own     "$d" block "touch '$wt\\outside'" "$refusal"
    want backslash-scratch "$d" block "touch '$main/.tmp\\j.md'" "$refusal"
    ;;
esac

# --- a group's closing mark glued to a path is no part of it, however the group is opened, and a `case`
#     pattern's, an array's and a scratch path's stay as they read
for form in "(rm -rf @)" "(rm -rf @) &" "x && (rm -rf @)" "! (rm -rf @)" "!(rm -rf @)" "( (rm -rf @))" "((rm -rf @); ls)" \
    "if (rm -rf @); then ls; fi" "(rm -rf \"@\")" "f() (rm -rf @); f" "(case x in a) ls;; esac; rm -rf @)" \
    "(git commit -m \"a"$'\n'"b\"; rm -rf @)" "(touch ..)" "(ls ../..)"; do
    want "group-close ${form//$'\n'/ }" "$d" block "${form//@/$main}"
done
want group-close-steer  "$d" block "(rm -rf $main)" "'$main' $refusal"
want group-case         "$d" fallthrough "case x in $main) ls;; esac"
want group-case-inside  "$d" fallthrough "(case x in $main) ls;; esac)"
want group-array        "$d" fallthrough "a=(x $main); ls"
want group-escaped      "$d" fallthrough "(ls $main\\))"
want group-scratch      "$d" fallthrough "(touch $main/.tmp)"
want group-own          "$d" fallthrough "(touch inside.txt; ls $wt)"
tool=PowerShell
want group-close-ps     "$d" block "(Remove-Item -Recurse $main)" "$refusal"
tool=Bash

# --- fell through: a write inside the session's own worktree is not this rule's
want touch-own         "$d" fallthrough "touch inside.txt"
# --- and so is a stash from it: the worktree has an index and files of its own
want stash-own         "$d" fallthrough "git stash"

# --- the selector: under off, a search of the main checkout blocks and the journal is still granted
# --- behind a leading assignment, appended or not, an ssh's remote command is the remote host's, while
#     its option argument and its redirect target stay local
for lead in "FOO=x" "FOO+=x"; do
    want "ssh-$lead"          "$d" fallthrough "$lead ssh h1 touch $main/docs/x"
    want "ssh-$lead-key"      "$d" block "$lead ssh -i $main/docs/k h1 uptime" "$refusal"
    want "ssh-$lead-redirect" "$d" block "$lead ssh h1 uptime > $main/docs/x" "$refusal"
done
want off-grep          "$SANDBOX/off.knobs" block "grep -rn foo $main/docs" "$refusal"
want off-journal       "$SANDBOX/off.knobs" allow "printf x >> $main/.tmp/journal.md"
# --- under every selector value a linked worktree's refusal names the front end run from it
want front-end-ro      "$d" block "touch $main/new.txt" "through the front end 'bash gate-sdk/bin/run-gates.sh <arm>'"
want front-end-off     "$SANDBOX/off.knobs" block "touch $main/new.txt" "through the front end 'bash gate-sdk/bin/run-gates.sh <arm>'"

# --- a program-bearing tool is never admitted, whatever the roster declares of it
want awk-declared      "$SANDBOX/awk.knobs" block "awk '{print}' $main/docs/a.md" "$refusal"

# --- the path words are read by value off the word read, so an ANSI-C quoted path blocks as its plain
#     spelling does; the admitted read's checks read the dequoted view, which holds such a word by its
#     value, so a read so spelled is admitted as its plain spelling is, and falls through on the literal
#     test every grant takes, as one whose value carries a line feed, which that view holds unresolved, does
want ansi-c-grep       "$d" fallthrough "grep -rn foo \$'$main/docs'"
want ansi-c-held-grep  "$d" fallthrough "grep -rn \$'foo\\n' $main/docs"
want ansi-c-off-grep   "$SANDBOX/off.knobs" block "grep -rn foo \$'$main/docs'" "$refusal"
want ansi-c-traversal  "$SANDBOX/off.knobs" block "grep -rn foo \$'\\x2e\\x2e/\\x2e\\x2e/\\x2e\\x2e/docs'" "$refusal"
want ansi-c-awk        "$SANDBOX/awk.knobs" block "awk '{print}' \$'$main/docs/a.md'" "$refusal"
want off-cat-journal   "$SANDBOX/off.knobs" block "cat $main/docs/a.md >> $main/.tmp/journal.md" "$refusal"
want ansi-c-journal    "$SANDBOX/off.knobs" block "cat \$'$main/docs/a.md' >> $main/.tmp/journal.md" "$refusal"
want off-wait          "$SANDBOX/off.knobs" block "until grep -q foo $main/docs/a.md; do sleep 1; done" "$refusal"
want ansi-c-wait       "$SANDBOX/off.knobs" block "until grep -q foo \$'$main/docs/a.md'; do sleep 1; done" "$refusal"
want ansi-c-rm         "$d" block "rm \$'$main/docs/a.md'" "$refusal"
want ansi-c-touch-up   "$d" block "touch \$'\\x2e\\x2e/\\x2e\\x2e/\\x2e\\x2e/new.txt'" "$refusal"
# --- a call carrying a $-quoted span the word read refuses has no path word read off it, so it takes no
#     grant: an ANSI-C span resolving to a control and a locale-translated span fall through where the
#     plain spelling blocks
want off-cat-scratch   "$SANDBOX/off.knobs" block "cat $main/docs/a.md >> .tmp/j.md" "$refusal"
want ansi-c-refused    "$SANDBOX/off.knobs" fallthrough "cat \$'$main/docs/a.md\\cA' >> .tmp/j.md"
want locale-refused    "$SANDBOX/off.knobs" fallthrough "cat \$\"$main/docs/a.md\" >> .tmp/j.md"
# --- bash removes a backslash-newline between a '$' and its quote before it reads the word, so the
#     continued spelling is read as the joined one
want ansi-c-scratch    "$SANDBOX/off.knobs" block "cat \$'$main/docs/a.md' >> .tmp/j" "$refusal"
want ansi-c-continued  "$SANDBOX/off.knobs" block "cat \$\\"$'\n'"'$main/docs/a.md' >> .tmp/j" "$refusal"

# --- a read-only arm on the gate binary or the front end is admitted over the main checkout, in either
#     spelling of the arm; an arm outside the read-only set is refused
want arm-md-section    "$d" fallthrough "$BIN --emit md-section $main/docs/a.md \"H\""
want arm-md-section-2  "$d" fallthrough "$BIN --emit-md-section $main/docs/a.md \"H\""
want arm-front-end     "$d" fallthrough "bash gate-sdk/bin/run-gates.sh --emit md-section $main/docs/a.md \"H\""
want arm-writing       "$d" block "$BIN --emit md-unwrap --write $main/docs/a.md" "$refusal"

# --- rule `script_interpreter` reads the main checkout's scratch dir from here too, and steers the script to the
#     worktree's own scratch dir, since the runner refuses a main-checkout path from a worktree;
#     a script under the worktree's own scratch dir keeps the plain runner steer
want main-scratch-body "$d" block "bash $main/.tmp/x.sh" "write it under the worktree's own scratch dir ($wt/.tmp)"
want main-scratch-rel  "$d" block "bash ../../../.tmp/x.sh" "write it under the worktree's own scratch dir ($wt/.tmp)"
want own-scratch-body  "$d" block "bash .tmp/own.sh" "run a scratch script through the runner: '"

# --- the corrective interpolates the loaded roster rather than carrying a copy
checks=$((checks + 1))
decide "$d" "find $main/docs -delete" >/dev/null
grep -qF "(grep egrep fgrep" "$SANDBOX/err" || { echo "  FAIL [roster-named]: the refusal does not name the loaded roster — $(cat "$SANDBOX/err")"; fails=$((fails + 1)); }
# --- a member no GUARD_KIT_RO_FORMS line declares is refused, and named as withheld rather than as a reader
want undeclared-member "$SANDBOX/undeclared.knobs" block "lister $main/docs" "GUARD_KIT_RO_BINS roster (grep md5sum; withheld until a GUARD_KIT_RO_FORMS[<member>] line declares its write and execute forms: lister)"
want declared-member   "$SANDBOX/undeclared.knobs" allow "md5sum $main/docs/a.md"
decide "$d" "find $main/docs -delete" >/dev/null
# the roster it names omits the program-bearing members the admitted read excludes, and it names the
# read-only arms on the door
checks=$((checks + 1))
grep -qF " ls xargs)" "$SANDBOX/err" || { echo "  FAIL [roster-no-program]: the refusal's roster names sed or awk — $(cat "$SANDBOX/err")"; fails=$((fails + 1)); }
checks=$((checks + 1))
grep -qF -- "'$BIN --emit md-section'" "$SANDBOX/err" || { echo "  FAIL [arms-named]: the refusal does not name the read-only arms — $(cat "$SANDBOX/err")"; fails=$((fails + 1)); }

# --- a read refused for its neighbour alone is told to stand alone, with no roster: each statement naming
#     the main checkout would be admitted as its own call, and the neighbour is named by its command word
alone() {  # $1=label $2=knob file $3=neighbour $4=command — refused with the short message naming the neighbour
    checks=$((checks + 1))
    local got
    got="$(decide "$2" "$4")"
    if [[ "$got" != block ]] || ! grep -qF -- "and '$3' beside it is not: " "$SANDBOX/err" || ! grep -qF "Issue the read as its own call." "$SANDBOX/err" || grep -qF "GUARD_KIT_RO_BINS" "$SANDBOX/err"; then
        echo "  FAIL [$1]: '$4' gave $got, want the short message naming '$3' — $(cat "$SANDBOX/err")"
        fails=$((fails + 1))
    fi
}
routes="Lawful routes: the Read tool"
want alone-whole      "$d" block "grep foo $main/a.md; make" "'$main/a.md' reaches the main checkout ($main/a.md). The read naming it is admitted as a call of its own, and 'make' beside it is not: a statement can change what a later reader's name runs, so the call is refused whole. Issue the read as its own call."
alone alone-seq       "$d" make "grep foo $main/a.md; make"
alone alone-and       "$d" make "grep foo $main/a.md && make"
alone alone-or        "$d" make "grep foo $main/a.md || make"
alone alone-newline   "$d" make "grep foo $main/a.md"$'\n'"make"
alone alone-pipe-kept "$d" make "make && grep foo $main/a.md | head -3"
alone alone-two-reads "$d" make "grep foo $main/a.md; make; ls $main/docs"
alone alone-or-true   "$d" true "grep foo $main/a.md || true"
alone alone-defines   "$d" ls "ls () ( ls ); grep foo $main/a.md"
alone alone-assigns   "$d" printf "printf -v X y; grep foo $main/a.md"
alone alone-stage     "$d" make "grep foo $main/a.md; grep bar x | make"
alone alone-quoted    "$d" make "grep 'a;b|c' '$main/a.md'; make"
alone alone-wrapped   "$d" make "timeout 5 make -k; grep foo $main/a.md"
alone alone-keyword   "$d" make "if ! make; then grep foo $main/a.md; fi"
alone alone-heredoc   "$d" python3 "grep foo $main/a.md; python3 - <<'EOF'"$'\n'"touch $main/x; y"$'\n'"EOF"
alone alone-banner    "$d" make "echo x; grep foo $main/a.md; make"
printf 'GUARD_KIT_SEARCH_TOOLS =\nGUARD_KIT_OFF_RULES[] = expansion\n' >"$SANDBOX/no-assign.knobs"
alone alone-assigned  "$SANDBOX/no-assign.knobs" "A=x y" "A='x y'; grep foo $main/a.md"
want general-write    "$d" block "touch $main/a.md; make" "$routes"
want general-piped    "$d" block "grep foo $main/a.md | make" "$routes"
want general-mixed    "$d" block "grep foo $main/a.md; touch $main/a.md" "$routes"
want general-subshell "$d" block "( grep foo $main/a.md ); make" "$routes"
want general-banner   "$d" block "echo $main/a.md; make" "$routes"
want general-redirect "$d" block "grep foo $main/a.md > $main/x; make" "$routes"
want general-off      "$SANDBOX/off.knobs" block "grep foo $main/a.md; make" "$routes"
want general-launch   "$d" block "grep foo $main/a.md; make & echo \"pid=\$! run=k\" > $main/.tmp/k.run" "$routes"
printf 'GUARD_KIT_SEARCH_TOOLS =\nGUARD_KIT_OFF_RULES[] = cd_compound\n' >"$SANDBOX/no-cd.knobs"
want general-moved    "$SANDBOX/no-cd.knobs" block "cd docs; grep foo ../../../../docs/a.md" "$routes"
want alone-unmoved    "$d" allow "ls x; grep foo $main/a.md"

# --- a comment is dropped before a quote, a backtick or a heredoc operator in it is read: it is no
#     neighbour of a read, names no path, and holds back no line below it
for lead in "it's" "5\" of" "a \`b" "<<EOF" "note \\" "\$(a" "a | b; c &"; do
    want "comment-over-read $lead"  "$d" fallthrough "# $lead"$'\n'"grep foo $main/a.md"
    want "comment-over-own $lead"   "$d" fallthrough "# $lead"$'\n'"touch own.txt"
    want "comment-after-read $lead" "$d" fallthrough "grep foo $main/a.md # $lead"
    want "comment-over-write $lead" "$d" block "# $lead"$'\n'"touch $main/a.md" "$refusal"
    want "comment-paired $lead"     "$d" block "# $lead"$'\n'"touch $main/a.md # $lead"$'\n'"make" "$refusal"
    alone "comment-over-make $lead" "$d" make "# $lead"$'\n'"make"$'\n'"grep foo $main/a.md"
done
want comment-names     "$d" fallthrough "make # not $main/a.md, it's"
want quoted-hash       "$d" block "ls '# x'; touch $main/a.md" "$refusal"
want word-hash         "$d" block "ls a#b; touch $main/a.md" "$refusal"
want comment-above     "$d" fallthrough "# note"$'\n'"grep foo $main/a.md"
want comment-below     "$d" fallthrough "grep foo $main/a.md"$'\n'"# note (one)"
want comment-between   "$d" fallthrough "ls x"$'\n'"  # note"$'\n'"grep foo $main/a.md"
alone comment-then     "$d" make "# note"$'\n'"make"$'\n'"grep foo $main/a.md"
want comment-write     "$d" block "# note"$'\n'"touch $main/a.md" "$refusal"
want comment-pipe      "$d" fallthrough "# note | touch $main/a.md"$'\n'"grep foo $main/a.md"
want comment-quote     "$d" block "# don't"$'\n'"touch $main/a.md # '"$'\n'"grep foo $main/a.md" "$refusal"
want comment-dquote    "$d" block "# 5\" of"$'\n'"touch $main/a.md # \""$'\n'"grep foo $main/a.md" "$refusal"
want comment-joined    "$d" block "# note \\"$'\n'"touch $main/a.md" "$refusal"
want comment-heredoc   "$d" block "# <<EOF"$'\n'"touch $main/a.md"$'\n'"EOF"$'\n'"grep foo $main/a.md" "$refusal"
want comment-word      "$d" block "ls x #note"$'\n'"touch $main/a.md" "$refusal"
want grant-plain       "$d" allow "ls docs # note"
want grant-root        "$d" block "ls docs $wt/docs"
want grant-named       "$d" fallthrough "ls docs # $wt/docs"
want grant-main        "$d" fallthrough "ls docs # > $main/docs/x"

# --- a PowerShell call meets the rule with no admitted read: a backslash is a separator, the
#     journal append under the main scratch dir falls through, and the corrective omits the read
tool=PowerShell
want ps-set-content    "$d" block "Set-Content -Path $main/new.txt -Value x" "$refusal"
want ps-backslash      "$d" block "Set-Content -Path ..\\..\\..\\new.txt -Value x" "$refusal"
want ps-journal        "$d" fallthrough "Add-Content -Path $main/.tmp/journal.md -Value x"
want ps-no-admission   "$d" block "grep -rn foo $main/docs" "$refusal"
checks=$((checks + 1))
! grep -qF "read-only pipeline" "$SANDBOX/err" || { echo "  FAIL [ps-no-admitted-read]: the PowerShell refusal offers the admitted read — $(cat "$SANDBOX/err")"; fails=$((fails + 1)); }
# rule `script_interpreter`'s PowerShell form steers a main-checkout scratch body to the worktree's own scratch dir
want ps-main-scratch   "$d" block "& $main/.tmp/x.ps1" "own scratch dir ($wt/.tmp)"
want ps-general        "$d" block "Get-Content $main/a.md; make" "$routes"
tool=Bash

# --- rules `git_mutation_under_producer`, `background_no_record` and `bounded_wait`'s arm (B) resolve the scratch dirs against the main checkout, the liveness
#     record's one home: a launch recording there is granted or passes, one recording into the own
#     worktree is refused naming the main home, and only a main-checkout record holds a git write
printf '{"permissions":{"allow":["Bash(make *)"]}}\n' >"$SANDBOX/settings.json"
printf 'GUARD_KIT_SEARCH_TOOLS =\nGUARD_KIT_SETTINGS = %s\n' "$SANDBOX/settings.json" >"$SANDBOX/rec.knobs"
r="$SANDBOX/rec.knobs"
launch="make build > $main/.tmp/b.log 2>&1 & echo \"pid=\$! run=b\" >"
want record-main       "$r" allow "$launch $main/.tmp/b.run; wait; rm -f $main/.tmp/b.run"
want record-main-rel   "$r" fallthrough "$launch ../../../.tmp/b.run"
want record-own        "$r" block "$launch .tmp/b.run; wait; rm -f .tmp/b.run" "> $main/.tmp/<key>.run"

sleep 60 &
live=$!
trap 'kill "$live" 2>/dev/null; rm -rf "$SANDBOX"' EXIT
printf 'pid=%s run=wt-live\n' "$live" >"$main/.tmp/wt-live.run"
want producer-main     "$r" block "git commit -m x" "wt-live"
rm -f "$main/.tmp/wt-live.run"
mkdir -p "$wt/.tmp"
printf 'pid=%s run=own-live\n' "$live" >"$wt/.tmp/own-live.run"
want producer-own      "$r" fallthrough "git commit -m x"

# --- the fall-through log at its relative default lands in the main checkout's capture tier from
#     the worktree (gate-sdk/SPEC.md §The workflow directory), and in its own from the main checkout
mkdir -p "$main/.workflow" "$wt/.workflow"
fallthrough_at() {  # $1=directory $2=command
    (cd "$1" && payload "$2" | GUARD_KIT_KNOB_FILE="$d" GATE_SDK_NATIVE_BIN="$BIN" "$BIN" --hook shell-guard >/dev/null 2>&1)
}
checks=$((checks + 1))
fallthrough_at "$wt" "touch from-the-worktree.txt"
grep -qF "from-the-worktree" "$main/.workflow/prompt-friction.log" 2>/dev/null || { echo "  FAIL [log-main-home]: the worktree's fall-through is not in the main checkout's log"; fails=$((fails + 1)); }
checks=$((checks + 1))
[[ -e "$wt/.workflow/prompt-friction.log" ]] && { echo "  FAIL [log-not-worktree]: the worktree's fall-through landed in the worktree's log"; fails=$((fails + 1)); }
checks=$((checks + 1))
fallthrough_at "$main" "touch from-the-main-checkout.txt"
grep -qF "from-the-main-checkout" "$main/.workflow/prompt-friction.log" 2>/dev/null || { echo "  FAIL [log-main-own]: the main checkout's fall-through is not in its own log"; fails=$((fails + 1)); }

# --- a declared root (guard-kit/SPEC.md §The declared confinement root): driven from the main
#     checkout with a child id whose transcript's first user record declares the worktree its root
sessions="$SANDBOX/sessions"
mkdir -p "$sessions/s1/subagents"
child() {  # $1=child id $2=prompt — the child's transcript, its first user record the prompt
    printf '{"parentUuid":null,"isSidechain":true,"type":"user","message":{"role":"user","content":"%s"}}\n{"type":"user","message":{"content":"confinement-root: /elsewhere"}}\n' "$2" \
        >"$sessions/s1/subagents/agent-$1.jsonl"
}
task="$SANDBOX/task"
mkdir -p "$task"
child c1 'do the task\nconfinement-root: '"$wt"'\n'
child c2 'confinement-root: .claude/worktrees/agent-01'
child c3 'confinement-root: '"$task"
as_child() {  # $1=child id — the payload fields naming it
    extra='"agent_id":"'"$1"'","transcript_path":"'"$sessions"'/s1.jsonl",'
}
at="$main"
as_child c1
declared="outside the root this session's dispatch declared ($wt)"
want decl-slash-word   "$d" block "touch sub/f" "$declared"
want decl-git-add      "$d" block "git add docs/x" "$declared"
want decl-copy         "$d" block "cp docs/a.md sub/b.md" "$declared"
want decl-traversal    "$d" block "touch .claude/worktrees/agent-01/../../new.txt" "$declared"
want decl-corrective   "$d" block "touch sub/f" "'git -C $wt' for a git command"
# an absolute main-checkout path from the main checkout meets the repo-root prefix steer first, a block too
want decl-touch-main   "$d" block "touch $main/sub/new.txt"
want decl-git-c-main   "$d" block "git -C $main commit --amend --no-edit"
want decl-under-root   "$d" fallthrough "touch .claude/worktrees/agent-01/new.txt"
want decl-git-c-root   "$d" fallthrough "git -C $wt add sub/x"
want decl-bare-name    "$d" fallthrough "touch f"
# a slashed ref reads as a path against the working directory, and 'git -C <root>' carries it under the root
want decl-slashed-ref  "$d" block "git log origin/main" "'git -C $wt' for a git command, which also carries a slashed ref"
want decl-slashed-ref-root "$d" fallthrough "git -C $wt log origin/main"
want decl-journal      "$d" allow "printf x >> .tmp/journal.md"
want decl-read         "$d" allow "grep -rn foo docs/a.md"
alone decl-alone       "$d" make "grep foo docs/a.md; make"
# a slashed word GUARD_KIT_NONPATH_ARGS declares for its program is no path, after its flag in both
# spellings or at its position; the knob empty, an option word ahead of the position, a traversal at a
# declared place, or a token of no listed shape leaves the slashed reading standing
printf 'GUARD_KIT_SEARCH_TOOLS =\nGUARD_KIT_NONPATH_ARGS[hosttool] = --repo pos:3\n' >"$SANDBOX/nonpath.knobs"
printf 'GUARD_KIT_SEARCH_TOOLS =\nGUARD_KIT_NONPATH_ARGS[hosttool] = repo\n' >"$SANDBOX/nonpath-bad.knobs"
n="$SANDBOX/nonpath.knobs"
want decl-nonpath-flag     "$n" fallthrough "hosttool pr view --repo owner/name"
want decl-nonpath-flag-eq  "$n" fallthrough "hosttool pr view --repo=owner/name"
want decl-nonpath-pos      "$n" fallthrough "hosttool repo view owner/name"
want decl-nonpath-empty    "$d" block "hosttool pr view --repo owner/name" "GUARD_KIT_NONPATH_ARGS[<program>]"
want decl-nonpath-behind   "$n" block "hosttool -q repo view owner/name" "$declared"
want decl-nonpath-climb    "$n" block "hosttool repo view docs/../owner" "$declared"
want decl-nonpath-bad      "$SANDBOX/nonpath-bad.knobs" block "hosttool repo owner/name" "$declared"
# a producer record's tree= statement is judged by the path it names, never as a slashed relative word
record() {  # $1=the record's tree path — the producer-record launch, its tree= line naming it
    printf '%s' "nohup cmd >.tmp/k.out 2>&1 & echo \"pid=\$! run=k\" > .tmp/k.run; echo \"tree=$1\" >> .tmp/k.run; wait; rm -f .tmp/k.run"
}
want decl-record-tree-out  "$d" fallthrough "$(record "$SANDBOX/elsewhere")"
want decl-record-tree-root "$d" fallthrough "$(record "$wt")"
want decl-record-tree-main "$d" block "$(record "$main/docs")" "$declared"
# arm (B0) grants a granted launch whose tree= names the declared root, the task's recorded tree, and
# withholds one naming a third repository's tree
third="$SANDBOX/third"
git init -q "$third"
granted() {  # $1=the record's tree path — an allowed launch recording under the main scratch dir
    printf '%s' "make build > .tmp/k.out 2>&1 & echo \"pid=\$! run=k\" > .tmp/k.run; echo \"tree=$1\" >> .tmp/k.run; wait; rm -f .tmp/k.run"
}
want decl-record-grant-root  "$r" allow "$(granted "$wt")"
want decl-record-grant-third "$r" fallthrough "$(granted "$third")"
# an executable beside the root is a path word, and the refusal names the project's two routes for
# one: an absolute scratch member, and an absolute read-only roster member with its forms declared
printf 'GUARD_KIT_SEARCH_TOOLS =\nGUARD_KIT_SCRATCH_DIRS[] = .tmp\nGUARD_KIT_SCRATCH_DIRS[] = %s/tools\n' "$main" >"$SANDBOX/abs-scratch.knobs"
printf 'GUARD_KIT_SEARCH_TOOLS =\nGUARD_KIT_OFF_RULES[] = abs_prefix\n' >"$SANDBOX/no-prefix.knobs"
{ cat "$SANDBOX/no-prefix.knobs"; printf 'GUARD_KIT_RO_BINS[] = %s/tools/lister\nGUARD_KIT_RO_FORMS[%s/tools/lister] = none\n' "$main" "$main"; } >"$SANDBOX/abs-ro.knobs"
want decl-exec-word     "$d" block "tools/gen.sh --check" "an absolute GUARD_KIT_SCRATCH_DIRS member"
want decl-exec-routes   "$d" block "tools/gen.sh --check" "an absolute-path GUARD_KIT_RO_BINS member whose write and execute forms GUARD_KIT_RO_FORMS declares"
want decl-route-scratch "$SANDBOX/abs-scratch.knobs" fallthrough "tools/gen.sh --check"
want decl-exec-abs      "$SANDBOX/no-prefix.knobs" block "$main/tools/lister docs" "$declared"
want decl-route-ro-bins "$SANDBOX/abs-ro.knobs" fallthrough "$main/tools/lister docs"
# an 'env -C <dir>' in any spelling moves its own command, and a 'cd' the commands it chains to by ';',
# '&&' or a newline; neither moves past where its reach ends
mkdir -p "$SANDBOX/pkg/bin"
rel=".claude/worktrees/agent-01"
want decl-env-c-root    "$d" fallthrough "env -C $rel sh $SANDBOX/pkg/bin/x.sh update --without-seed .github/workflows/gates.yml"
want decl-env-c-abs     "$SANDBOX/no-prefix.knobs" fallthrough "env -C $wt sh $SANDBOX/pkg/bin/x.sh update --without-seed .github/workflows/gates.yml"
want decl-env-chdir-eq  "$d" fallthrough "env --chdir=$rel touch docs/y"
want decl-env-chdir     "$d" fallthrough "env -i --chdir $rel touch docs/y"
want decl-env-glued     "$d" fallthrough "env -C$rel touch docs/y"
want decl-env-climb     "$d" block "env -C $rel touch ../../../docs/y" "$declared"
want decl-env-ends      "$d" block "env -C $rel true; touch docs/y" "$declared"
printf 'GUARD_KIT_SEARCH_TOOLS =\nGUARD_KIT_OFF_RULES[] = cd_compound\n' >"$SANDBOX/no-cd.knobs"
for tool in Bash PowerShell; do
    want "decl-cd-and-$tool"   "$SANDBOX/no-cd.knobs" fallthrough "cd $rel && touch docs/y"
    want "decl-cd-seq-$tool"   "$SANDBOX/no-cd.knobs" fallthrough "cd $rel; touch docs/y"
    want "decl-cd-line-$tool"  "$SANDBOX/no-cd.knobs" fallthrough "cd $rel"$'\n'"touch docs/y"
    want "decl-cd-chain-$tool" "$SANDBOX/no-cd.knobs" fallthrough "cd $rel && cd sub && touch docs/y"
    want "decl-cd-climb-$tool" "$SANDBOX/no-cd.knobs" block "cd $rel && touch ../../../docs/y" "$declared"
    want "decl-cd-pipe-$tool"  "$SANDBOX/no-cd.knobs" block "cd $rel | touch docs/y" "$declared"
    want "decl-cd-or-$tool"    "$SANDBOX/no-cd.knobs" block "cd $rel || touch docs/y" "$declared"
    want "decl-cd-cond-$tool"  "$SANDBOX/no-cd.knobs" block "true && cd $rel; touch docs/y" "$declared"
done
tool=Bash
# off Windows a word led by a backslash is relative, so a slashed one resolves under the main checkout
case "${OSTYPE:-}" in msys* | cygwin* | win32*) ;; *)
    want decl-backslash-led "$d" block "touch '\\docs/x.md'" "$declared"
    ;;
esac
# an ssh's remote command runs on the remote host, quoted or not; its option arguments and its
# redirect targets stay local
want decl-ssh-quoted-cd "$d" fallthrough "ssh -n h1 'cd /var/log/app && tail -n 5 x.log'"
want decl-ssh-quoted    "$d" fallthrough "ssh -n h1 'tail -n 5 docs/x.log'"
want decl-ssh-unquoted  "$d" fallthrough "ssh -n h1 tail -n 5 docs/x.log"
want decl-ssh-key       "$d" block "ssh -i docs/key h1 uptime" "$declared"
want decl-ssh-redirect  "$d" block "ssh h1 'tail -n 5 x.log' >docs/out" "$declared"
# behind the leading wrappers the harness view strips, the same
want decl-ssh-timeout   "$d" fallthrough "timeout 55 ssh -n h1 'cd /var/log/app && tail -n 5 docs/x.log'"
want decl-ssh-timeout-k "$d" fallthrough "timeout -k 5 55 ssh -n h1 'tail -n 5 docs/x.log'"
want decl-ssh-nice      "$d" fallthrough "nice -n 10 ssh h1 tail -n 5 docs/x.log"
want decl-ssh-command   "$d" fallthrough "command ssh h1 'tail -n 5 docs/x.log'"
want decl-ssh-wrap-key  "$d" block "timeout 55 ssh -i docs/key h1 uptime" "$declared"
# an unquoted control operator ends the remote command, glued or not; a quoted or escaped one opens no ssh
want decl-ssh-then      "$d" block "ssh h1 uptime; touch docs/y" "$declared"
want decl-ssh-glued     "$d" block "ssh h1 uptime;touch docs/y" "$declared"
want decl-ssh-glued-bg  "$d" block "ssh h1 uptime& touch docs/y; echo \"pid=\$! run=k\" > .tmp/k.run; wait; rm -f .tmp/k.run" "$declared"
want decl-ssh-quoted-op "$d" block "cp '&' ssh h1 docs/y" "$declared"
want decl-ssh-esc-op    "$d" block "cp \\; ssh h1 docs/y" "$declared"
# the escape is read before the redirect: an escaped operator is remote text, and the bare `&` behind an escaped `>` ends the command
want decl-ssh-esc-semi  "$d" fallthrough "ssh h1 echo \\; docs/y"
want decl-ssh-find-exec "$d" fallthrough "ssh h1 find /x -exec rm '{}' \\; docs/y"
want decl-ssh-esc-angle "$d" block "ssh h1 uptime \\>& touch docs/y; echo \"pid=\$! run=k\" > .tmp/k.run; wait; rm -f .tmp/k.run" "$declared"
tool=PowerShell
want decl-ssh-ps        "$d" fallthrough "ssh h1 'tail -n 5 docs/x.log'"
# a wholly quoted remote redirect is remote text; a bare one is the local shell's
want decl-ssh-ps-quoted-redirect "$d" fallthrough "ssh h1 '>docs/out'"
want decl-ssh-ps-redirect        "$d" block "ssh h1 'tail x' >docs/out" "$declared"
want decl-ssh-ps-then   "$d" block "ssh h1 uptime; touch docs/y" "$declared"
want decl-ssh-ps-glued  "$d" block "ssh h1 uptime;touch docs/y" "$declared"
want decl-ssh-ps-quoted "$d" block "cp ';' ssh h1 docs/y" "$declared"
tool=Bash
# a remote copy's operand on another host is no path of this one, and each local operand beside it is
# one whatever its shape; the root is spelled relative, since an absolute one meets rule abs_prefix
want copy-rsync-in      "$d" fallthrough "rsync -a host:/abs/b $rel/"
want copy-scp-in        "$d" fallthrough "scp host:/abs/b $rel/"
want copy-timeout       "$d" fallthrough "timeout 5 rsync host:/x $rel/"
want copy-assigned      "$r" fallthrough "RSYNC_RSH=ssh rsync host:/x $rel/"
want copy-out           "$d" fallthrough "rsync -a $rel/docs/ host:/x/y"
want copy-module        "$d" fallthrough "rsync host::module/x $rel/"
want copy-env-c         "$d" fallthrough "env -C $rel rsync -a host:/x ./"
want copy-env-c-bare    "$d" fallthrough "env -C $rel scp host:x ."
want copy-cd            "$SANDBOX/no-cd.knobs" fallthrough "cd $rel && scp host:x ."
want copy-option-behind "$d" fallthrough "rsync host:/x $rel/ -av"
case "${OSTYPE:-}" in msys* | cygwin* | win32*) ;; *)
    want copy-both-remote "$d" fallthrough "rsync a:/b c:/d"
    ;;
esac
want copy-bare-dot      "$d" block "scp host:f ." "$declared"
want copy-bare-source   "$d" block "scp README.md host:" "$declared"
want copy-bare-named    "$d" block "scp README.md host:" "'README.md'"
want copy-url-dot       "$d" block "rsync rsync://h/m/x ." "$declared"
want copy-slashed       "$d" block "rsync host:/x docs/" "$declared"
want copy-slashed-out   "$d" block "scp docs/a.md host:/x" "$declared"
want copy-dot-colon     "$d" block "scp ./a:b host:/x" "$declared"
want copy-colon-led     "$d" block "rsync host:/x :b/c $rel/" "$declared"
want copy-unknown       "$d" block "rsync --newer-option host:/x $rel/" "$declared"
want copy-unknown-bare  "$d" block "rsync --newer-option f host:/x" "$declared"
want copy-key           "$d" block "scp -i docs/k host:x $rel/f" "$declared"
want copy-then          "$d" block "scp host:x $rel/f; touch docs/y" "$declared"
want copy-bare-both     "$d" fallthrough "rsync a b"
want copy-sftp          "$d" block "sftp host:/x" "$declared"
printf 'GUARD_KIT_SEARCH_TOOLS =\nGUARD_KIT_NONPATH_ARGS[scp] = pos:2\n' >"$SANDBOX/nonpath-copy.knobs"
want copy-nonpath       "$SANDBOX/nonpath-copy.knobs" fallthrough "scp host:x f"
want copy-nonpath-climb "$SANDBOX/nonpath-copy.knobs" block "scp host:x docs/../f" "$declared"
tool=PowerShell
want copy-ps-in         "$d" fallthrough "scp host:/abs/b $rel/"
want copy-ps-exe        "$d" fallthrough "scp.exe host:/abs/b $rel/"
want copy-ps-dot        "$d" block "scp host:f ." "$declared"
want copy-ps-glued      "$d" block "scp host:f .;ls" "$declared"
tool=Bash
# the untrusted-bundle rule keeps its own judgement of the same source: rsync is a handler, scp none
printf 'GUARD_KIT_SEARCH_TOOLS =\nGUARD_KIT_UNTRUSTED_PREFIXES = bundle-\n' >"$SANDBOX/prefixed.knobs"
{ cat "$SANDBOX/prefixed.knobs"; printf 'GUARD_KIT_UNTRUSTED_HANDLERS = rsync scp\n'; } >"$SANDBOX/prefixed-scp.knobs"
want copy-bundle-rsync  "$SANDBOX/prefixed.knobs" fallthrough "rsync -a host:/x/bundle-1 $rel/"
want copy-bundle-scp    "$SANDBOX/prefixed.knobs" block "scp host:/x/bundle-1 $rel/" "bundle-"
want copy-bundle-listed "$SANDBOX/prefixed-scp.knobs" fallthrough "scp host:/x/bundle-1 $rel/"
# from the linked worktree with no declaration a bare operand is the worktree's own, until a cd or the
# payload's working directory places it in the main checkout
at="$wt"
extra=""
want copy-wt-bare       "$SANDBOX/no-cd.knobs" fallthrough "scp host:x ."
want copy-wt-moved      "$SANDBOX/no-cd.knobs" block "cd $main && scp host:x ." "$refusal"
extra='"cwd":"'"$main/docs"'",'
want copy-wt-cwd        "$d" block "scp host:x ." "$refusal"
want copy-wt-cwd-local  "$d" fallthrough "scp a b"
at="$main"
as_child c1
# a `git -C` directory ends with its command, at an unquoted control operator glued to a word or not,
# and at no quoted or escaped one
for tool in PowerShell Bash; do
    for sep in ' ; ' '; ' ' ;' ';' ' | ' '| ' ' |' '|' ' && ' '&& ' ' &&' '&&' ' || ' '|| '; do
        want "decl-git-base-$tool-'$sep'" "$d" block "git -C /tmp status${sep}touch docs/y" "$declared"
    done
    want "decl-git-base-$tool-dir"     "$d" block "git -C /tmp; touch docs/y" "$declared"
    want "decl-git-base-$tool-dup"     "$d" block "git -C /tmp log 2>&1; touch docs/y" "$declared"
    want "decl-git-base-$tool-target"  "$d" block "git -C /tmp log >/dev/null; touch docs/y" "$declared"
    want "decl-git-base-$tool-apart"   "$d" block "git -C /tmp log > /dev/null; touch docs/y" "$declared"
    want "decl-git-base-$tool-head"    "$d" block "git status; cp -C /tmp docs/y" "$declared"
    want "decl-git-base-$tool-next"    "$d" block "git -C /tmp status; git add docs/y" "$declared"
    want "decl-git-base-$tool-again"   "$d" fallthrough "git -C /tmp status; git -C /tmp add docs/y"
    want "decl-git-base-$tool-quoted"  "$d" fallthrough "git -C /tmp add ';' docs/y"
    want "decl-git-base-$tool-and"     "$d" fallthrough "git -C /tmp add '&&' docs/y"
    want "decl-git-base-$tool-tail"    "$d" fallthrough "git -C /tmp add 'x;' docs/y"
    want "decl-git-base-$tool-message" "$d" fallthrough "git -C /tmp commit -m 'a; b' docs/y"
    want "decl-git-base-$tool-exe"     "$d" fallthrough "git.exe -C /tmp add docs/y"
    want "decl-git-base-$tool-exe-next" "$d" block "git.exe -C /tmp status; git add docs/y" "$declared"
done
tool=PowerShell
want decl-git-base-ps-exe-case "$d" fallthrough "Git.EXE -C /tmp add docs/y"
tool=Bash
want decl-git-base-exe-case    "$d" block "GIT -C /tmp add docs/y" "$declared"
tool=PowerShell
want decl-git-base-ps-escaped  "$d" fallthrough "git -C /tmp add \`; docs/y"
want decl-git-base-ps-esc-tail "$d" fallthrough "git -C /tmp add x\`; docs/y"
want decl-git-base-ps-slash    "$d" block "git -C /tmp add x\\; touch docs/y" "$declared"
want decl-git-base-ps-bg       "$d" block "git -C /tmp status& touch docs/y" "$declared"
tool=Bash
want decl-git-base-escaped     "$d" fallthrough "git -C /tmp add \\; docs/y"
want decl-git-base-esc-tail    "$d" fallthrough "git -C /tmp add x\\; docs/y"
# the `|` of a `>|` redirect is no control operator, glued or spaced
want decl-git-base-clobber       "$d" fallthrough "git -C /tmp add >|out docs/y"
want decl-git-base-clobber-apart "$d" fallthrough "git -C /tmp add >| out docs/y"
want decl-git-base-esc-clobber   "$d" block "git -C /tmp add x\\>| touch docs/y" "$declared"
as_child c3
want decl-abs-root     "$d" fallthrough "touch $task/new.txt"
want decl-abs-main     "$d" block "touch sub/new.txt" "outside the root this session's dispatch declared ($task)"
# a child id with no transcript reads as undeclared, silently, and so does a call with no child id
as_child c9
want decl-unread       "$d" fallthrough "touch sub/f"
# under GUARD_KIT_UNREAD_ROOT=refuse the same child is confined rootless from the main checkout, and
# from a linked worktree the worktree's roots judge it
printf 'GUARD_KIT_SEARCH_TOOLS =\nGUARD_KIT_UNREAD_ROOT = refuse\n' >"$SANDBOX/unread-refuse.knobs"
want unread-refuse     "$SANDBOX/unread-refuse.knobs" block "touch sub/f" "could not be read at $sessions/s1/subagents/agent-c9.jsonl"
want unread-refuse-read "$SANDBOX/unread-refuse.knobs" allow "grep -rn foo docs/a.md"
alone unread-refuse-alone "$SANDBOX/unread-refuse.knobs" make "grep foo docs/a.md; make"
at="$wt"
want unread-refuse-wt  "$SANDBOX/unread-refuse.knobs" block "touch $main/new.txt" "from this linked worktree"
want unread-refuse-own "$SANDBOX/unread-refuse.knobs" fallthrough "touch inside.txt"
at="$main"
extra=""
want decl-no-child     "$d" fallthrough "touch sub/f"
want decl-no-child-git "$d" fallthrough "git add docs/x"
# a malformed declaration has no own root: every main-checkout write outside the scratch dir blocks,
# the would-be root's included, and the admitted read stands
as_child c2
want malformed-root    "$d" block "touch .claude/worktrees/agent-01/new.txt" "declares its confinement root malformed"
want malformed-read    "$d" allow "grep -rn foo docs/a.md"
alone malformed-alone  "$d" make "grep foo docs/a.md; make"
want malformed-journal "$d" allow "printf x >> .tmp/journal.md"
# a relative word resolves against the payload's working directory, not the toplevel the hook moves
# to, and a redirect target against the shell's own directory whatever a 'git -C' names
as_child c1
want decl-git-c-redirect "$d" block "git -C $wt status >docs/out" "$declared"
want decl-git-c-redir-sp "$d" block "git -C $wt status > docs/out" "$declared"
at="$main/docs"
extra="$extra"'"cwd":"'"$main/docs"'",'
want decl-payload-cwd  "$d" block "touch ../sub/f" "working directory ($main/docs)"
# the main working tree is git's for every layout: a separated git dir, a submodule, and a submodule's
# linked worktree all confine as a plain repository does
gc=()
for g in user.email=t@example.invalid user.name=t protocol.file.allow=always; do gc+=(-c "$g"); done
sep="$SANDBOX/sep"
mkdir -p "$sep/docs"
git init -q -b main --separate-git-dir="$SANDBOX/sep.git" "$sep"
printf 'foo\n' >"$sep/docs/a.md"
git -C "$sep" "${gc[@]}" add -A
git -C "$sep" "${gc[@]}" commit -qm seed
sub="$main/mod"
git -C "$main" "${gc[@]}" submodule add -q "$sep" mod >/dev/null 2>&1
subwt="$SANDBOX/mod-wt"
git -C "$sub" worktree add -q -b mod-branch "$subwt" HEAD
child c4 'confinement-root: '"$sep/task"
child c5 'confinement-root: '"$sub/task"
child c6 'confinement-root: '"$subwt"
for layout in "sep:$sep:c4" "sub:$sub:c5"; do
    IFS=: read -r name dir id <<<"$layout"
    at="$dir"
    as_child "$id"
    extra="$extra"'"cwd":"'"$dir"'",'
    want "$name-declared"  "$d" block "touch docs/x" "outside the root this session's dispatch declared ($dir/task)"
    as_child c2
    extra="$extra"'"cwd":"'"$dir"'",'
    want "$name-malformed" "$d" block "touch docs/x" "declares its confinement root malformed"
done
at="$subwt"
as_child c6
extra="$extra"'"cwd":"'"$subwt"'",'
want sub-wt-declared   "$d" block "touch $sub/docs/x" "outside the root this session's dispatch declared ($subwt)"
want sub-wt-own        "$d" fallthrough "touch docs/x"
git -C "$sub" worktree remove --force "$subwt"
# the main checkout is the repository holding the payload's working directory, not the hook's own:
# from a sibling repository the hook's project lies outside it, and from a directory no repository
# holds the hook's own repository stands; rule git_c_root's redundant -C names that repository's toplevel, none outside one
sib="$SANDBOX/sib"
mkdir -p "$sib/docs" "$sib/task"
git init -q -b main "$sib"
child c7 'confinement-root: '"$sib/task"
at="$main"
as_child c7
extra="$extra"'"cwd":"'"$sib"'",'
want sib-hook-repo     "$d" fallthrough "cp ../main/docs/a.md task/a.md"
want sib-own-repo      "$d" block "touch docs/x" "outside the root this session's dispatch declared ($sib/task)"
want sib-c-hook-root   "$d" fallthrough "git -C $main status"
# a read at a revision under a declared root: the route is named only where the bare form is refused, and
# each command a refusal names, a session started in the root included, passes the guard and prints the file
printf 'foo\n' >"$sib/docs/a.md"
git -C "$sib" "${gc[@]}" add -A
git -C "$sib" "${gc[@]}" commit -qm seed
rev="main:docs/a.md"
mainwt="$SANDBOX/main-wt"
git -C "$main" worktree add -q -b outside-branch "$mainwt" HEAD
in_dir() {  # $1=child id, or empty for none $2=directory — the payload and the hook both there
    at="$2"
    extra=""
    [[ -z "$1" ]] || as_child "$1"
    extra="$extra"'"cwd":"'"$2"'",'
}
miss() { echo "  FAIL [$1]: $2 — $(cat "$SANDBOX/err")"; fails=$((fails + 1)); }
posture="$d"
routes() {  # under the knob file `posture` holds: $1=label $2=child id $3=its root $4=directory $5=command $6...=each command the refusal names, '@' ahead of one run from the root
    local label="$1" id="$2" root="$3" dir="$4" cmd="$5" text form got named from
    shift 5
    in_dir "$id" "$dir"
    want "$label" "$posture" block "$cmd"
    text="$(cat "$SANDBOX/err")"
    named="$(grep -oE "'git -C [^' ]+ show <rev>:<path>'( passes)?" <<<"$text" | sort -u)"
    checks=$((checks + 1))
    got="$(while IFS= read -r form; do
        [[ -n "$form" ]] || continue
        from=""
        [[ "$form" != *" passes" ]] || from="@"
        form="${form#\'}"
        printf '%s%s\n' "$from" "${form%%\'*}"
    done <<<"$named" | sort)"
    [[ "$got" == "$(printf '%s\n' "$@" | sort)" ]] || miss "$label-named" "the refusal of '$cmd' names '$got'"
    for form in "$@"; do
        [[ -n "$form" ]] || continue
        from="$dir"
        [[ "$form" != @* ]] || from="$root"
        form="${form#@}"
        form="${form/<dir>/$mainwt}"
        form="${form/<rev>:<path>/$rev}"
        in_dir "$id" "$from"
        [[ "$form" != "$cmd" || "$from" != "$dir" ]] || miss "$label-loop" "the refusal names the command it refuses"
        want "$label-open" "$posture" fallthrough "$form"
        checks=$((checks + 1))
        [[ "$(cd "$from" && $form)" == foo ]] || miss "$label-prints" "'$form' from $from does not print the file"
    done
    in_dir "$id" "$dir"
}
other=("git -C <dir> show <rev>:<path>" "@git -C $main show <rev>:<path>")
# --- the root in a repository of its own, from the main checkout, the object forms closed
posture="$SANDBOX/off.knobs"
routes rev-c-main     c7 "$sib/task" "$main" "git -C $main show $rev" "${other[@]}"
routes rev-bare       c7 "$sib/task" "$main" "git show $rev" "${other[@]}"
posture="$d"
# --- the object forms open: the '-C' refusal names no route, since the bare read passes
routes rev-c-open     c7 "$sib/task" "$main" "git -C $main show $rev" ""
# --- from the repository holding the root, and from the main checkout whose worktree the root is
routes rev-c-holder   c7 "$sib/task" "$sib" "git -C $sib show $rev" "git -C $sib/task show <rev>:<path>"
routes rev-b-holder   c7 "$sib/task" "$sib" "git show $rev" "git -C $sib/task show <rev>:<path>"
routes rev-c-worktree c1 "$wt" "$main" "git -C $main show $rev" "git -C $wt show <rev>:<path>"
routes rev-b-worktree c1 "$wt" "$main" "git show $rev" "git -C $wt show <rev>:<path>"
# --- the root in no repository: a session started there keeps the hook's own checkout confined
posture="$SANDBOX/off.knobs"
routes rev-c-no-repo  c3 "$task" "$main" "git -C $main show $rev" "git -C <dir> show <rev>:<path>"
posture="$d"
routes rev-c-no-repo-open c3 "$task" "$main" "git -C $main show $rev" ""
# --- the object forms, from the main checkout with the root in another repository or in none: each falls
#     through and is granted nothing, and git itself takes it; the rules ahead of this one that refuse a
#     spelling below for a reason of their own are off for the refusals, so the refusal read is this rule's
git -C "$main" branch feature/x
{ printf 'GUARD_KIT_SEARCH_TOOLS =\n'; printf 'GUARD_KIT_OFF_RULES[] = %s\n' brace_glyph expansion git_c_root abs_prefix; } >"$SANDBOX/forms.knobs"
f="$SANDBOX/forms.knobs"
reads() {  # $1=label $2=command — falls through under the default, and git reads what it names
    want "$1" "$d" fallthrough "$2"
    checks=$((checks + 1))
    (cd "$main" && env GIT_PAGER=cat bash -c "$2") >/dev/null 2>"$SANDBOX/err" || miss "$1-runs" "git refuses '$2'"
}
refused() {  # $1=label $2=command — this rule's own refusal
    want "$1" "$f" block "$2" "$away"
}
form="git show $rev"
recorded="echo \"pid=\$! run=k\" > .tmp/k.run; wait; rm -f .tmp/k.run"
for held in "c7:$sib/task" "c3:$task"; do
    id="${held%%:*}"
    away="outside the root this session's dispatch declared (${held#*:})"
    in_dir "$id" "$main"
    reads "obj-$id-show"       "$form"
    reads "obj-$id-show-head"  "$form | head -n 3"
    reads "obj-$id-grep"       "git grep foo main -- docs/a.md"
    reads "obj-$id-grep-head"  "git grep foo main -- docs/a.md | head -n 3"
    reads "obj-$id-refs"       "git for-each-ref refs/heads"
    reads "obj-$id-refs-head"  "git for-each-ref refs/heads | head -n 3"
    refused "obj-$id-other"    "git log origin/main"
done
in_dir c7 "$main"
away="outside the root this session's dispatch declared ($sib/task)"
reads obj-show-two       "git show main:docs/a.md feature/x:docs/a.md"
reads obj-show-peeled    "git show 'HEAD^{commit}:docs/a.md'"
reads obj-show-ref       "git show feature/x:docs/a.md"
reads obj-show-pager     "git --no-pager show $rev"
reads obj-show-quoted    "git show 'main:docs/a.md'"
reads obj-show-own       "$form > .tmp/a.md"
reads obj-show-beside    "$form; git grep foo main -- docs/a.md; echo x"
reads obj-grep-slashes   "git grep foo feature/x -- docs/a.md"
reads obj-grep-two       "git grep foo main feature/x -- docs/a.md docs/"
reads obj-grep-bare      "git grep foo feature/x --"
reads obj-grep-cluster   "git grep -niw foo feature/x -- docs/a.md"
reads obj-grep-glued     "git grep -A2 foo feature/x -- docs/a.md"
reads obj-grep-apart     "git grep -C 2 -m 1 foo feature/x -- docs/a.md"
reads obj-grep-e         "git grep -e foo -e bar feature/x -- docs/a.md"
reads obj-grep-e-dash    "git grep -n -e foo main -- docs/a.md"
reads obj-grep-glob      "git grep foo main -- 'docs/*.md'"
want  obj-grep-pattern   "$d" fallthrough "git grep docs/a feature/x -- docs/a.md"
want  obj-grep-e-slash   "$d" fallthrough "git grep -e docs/a feature/x -- docs/a.md"
for letter in n i w v l L c h H E F G P o q a I; do
    want "obj-grep-$letter" "$d" fallthrough "git grep -$letter foo feature/x -- docs/a.md"
done
for option in --contains --no-contains --merged --no-merged --points-at; do
    reads "obj-refs$option"    "git for-each-ref $option feature/x refs/heads"
    reads "obj-refs$option-eq" "git for-each-ref $option=feature/x refs/heads"
done
reads obj-refs-count     "git for-each-ref --count 1 refs/heads"
reads obj-refs-count-eq  "git for-each-ref --count=1 refs/heads refs/tags"
# --- a word the form does not list, or cannot place, keeps the path reading
refused obj-show-output  "git show --output=docs/x $rev"
refused obj-show-out-end "git show $rev --output=docs/x"
refused obj-show-out-arg "git show --output docs/x $rev"
refused obj-show-textconv "git show --textconv $rev"
refused obj-show-extdiff "git show --ext-diff $rev"
refused obj-show-stat    "git show --stat $rev"
refused obj-show-ends    "git show -- $rev"
refused obj-show-paths   "git show $rev -- docs/a.md"
refused obj-show-commit  "git show origin/main"
refused obj-show-beside-commit "git show $rev origin/main"
refused obj-show-index   "git show :docs/a.md"
refused obj-show-not     "git show ^HEAD:docs/a.md"
refused obj-show-range   "git show HEAD~1..HEAD:docs/a.md"
refused obj-show-range-end "git show HEAD:docs/a.md..HEAD"
refused obj-show-range-open "git show HEAD:docs/a.md.."
refused obj-show-text    "git show 'HEAD^{/x: a/b}'"
refused obj-show-brace   "git show {HEAD,--output=docs/x}:docs/a.md"
refused obj-show-glob    "git show docs/*:a/b"
refused obj-show-param   "git show \$1 $rev"
refused obj-grep-no-ends "git grep foo feature/x docs/a.md"
refused obj-grep-no-rev  "git grep foo -- docs/a.md"
refused obj-grep-e-no-rev "git grep -n -e foo -- docs/a.md"
refused obj-grep-late    "git grep foo -n main -- docs/a.md"
refused obj-grep-late-rev "git grep foo main -O -- docs/a.md"
refused obj-grep-dash-rev "git grep foo -main -- docs/a.md"
refused obj-grep-dash-pattern "git grep -foo main -- docs/a.md"
refused obj-grep-pager   "git grep -O foo main -- docs/a.md"
refused obj-grep-pager-glued "git grep -Oless foo main -- docs/a.md"
refused obj-grep-pager-long "git grep --open-files-in-pager foo main -- docs/a.md"
refused obj-grep-pager-eq "git grep --open-files-in-pager=less foo main -- docs/a.md"
refused obj-grep-file    "git grep -f docs/x main -- docs/a.md"
refused obj-grep-file-glued "git grep -fdocs/x main -- docs/a.md"
refused obj-grep-no-index "git grep --no-index foo main -- docs/a.md"
refused obj-grep-textconv "git grep --textconv foo main -- docs/a.md"
refused obj-grep-lines   "git grep -3 foo main -- docs/a.md"
refused obj-grep-no-num  "git grep -A foo main -- docs/a.md"
refused obj-grep-no-num-glued "git grep -Ax foo main -- docs/a.md"
refused obj-grep-unlisted "git grep -nO foo main -- docs/a.md"
refused obj-grep-param   "git grep foo \$1 -- docs/a.md"
refused obj-grep-params  "git grep foo \"\$@\" -- docs/a.md"
refused obj-grep-comment "git grep foo #x -- docs/a.md"$'\n'"touch docs/x"
refused obj-refs-format  "git for-each-ref --format=a/b"
refused obj-refs-sort    "git for-each-ref --sort refname refs/heads"
refused obj-refs-shell   "git for-each-ref --shell refs/heads"
refused obj-refs-short   "git for-each-ref --cou 1 refs/heads"
refused obj-refs-stdin   "git for-each-ref --stdin refs/heads"
refused obj-refs-dash    "git for-each-ref --contains --shell refs/heads"
refused obj-refs-late    "git for-each-ref refs/heads --shell"
# --- every other subcommand, spelling of git and global option keeps it, and so does what stands beside a form
for other_call in "git add docs/x" "git diff origin/main" "git log -p origin/main" "git checkout main -- docs/a.md" \
    "git restore docs/a.md" "git cat-file -p $rev" "git -c a.b=c show $rev" "git --git-dir=x/y show $rev" \
    "git --git-dir x/y show $rev" "git --work-tree=x/y show $rev" "git --work-tree x/y show $rev" \
    "git --exec-path=x/y show $rev" "git -p show $rev" "git -C . show $rev" "/usr/bin/git show $rev" "timeout 5 git show $rev" "command git show $rev" \
    "$form; touch docs/x" "$form && touch docs/x" "$form | tee docs/x" "$form & touch docs/x; $recorded"; do
    refused "obj-other '$other_call'" "$other_call"
done
for within in "git show $main/HEAD:a" "git show HEAD:docs $main/x:y" "git grep foo main -- $main/docs/a.md" \
    "git for-each-ref $main/refs" "git show HEAD:docs/../a.md" "git grep foo main -- docs/../a.md" \
    "git for-each-ref refs/../heads" "$form > docs/x" "$form >docs/x" "$form>docs/x" "$form >> docs/x" "$form 2> docs/x" \
    "git grep foo main -- docs/a.md > docs/x" "git for-each-ref refs/heads > docs/x"; do
    refused "obj-within '$within'" "$within"
done
# --- a command of the call that can set a variable git reads, or that names or evaluates what sets one
for sets in "A=b" "A+=b" "A[0]=b" "export GIT_DIR=x" "declare -x GIT_DIR=x" "typeset -x GIT_DIR=x" "local GIT_DIR=x" \
    "readonly GIT_DIR=x" "unset HOME" "set -a" "builtin export GIT_DIR=x" "command export GIT_DIR=x" "command -p export GIT_DIR=x" \
    "for HOME in x; do :; done" "select HOME in x; do :; done" "read HOME <<<x" "read -r HOME <.tmp/x" "mapfile HOME <.tmp/x" \
    "readarray HOME <.tmp/x" "getopts a HOME" "let HOME=1" "printf -v HOME x" "printf -vHOME x" "eval x" "source x" ". x" \
    "git () { :; }" "git() { :; }" "function git { :; }" "trap x EXIT" "alias git=x" "hash -p x git" "enable -f x y" \
    "wait -n -p HOME" "exec {HOME}>.tmp/x" "((HOME=1))" "(( HOME = 1 ))" "[[ x =~ x ]]" "coproc HOME { :; }" \
    "if export GIT_DIR=x; then :; fi" "{ export GIT_DIR=x; }" "! export GIT_DIR=x" "'export' GIT_DIR=x" "exp\\ort GIT_DIR=x" \
    "time export GIT_DIR=x" ">.tmp/x export GIT_DIR=x" "> .tmp/x export GIT_DIR=x" "e* GIT_DIR=x"; do
    refused "obj-sets '$sets'" "$sets; $form"
    refused "obj-sets-line '$sets'" "$sets"$'\n'"$form"
done
refused obj-sets-lead    "GIT_DIR=x $form"
refused obj-sets-behind  "$form; export GIT_DIR=x"
refused obj-sets-bg      "true & export GIT_DIR=x; $form; $recorded"
# --- what names a setter without running one sets nothing
for beside in "echo export" "ls x" "grep read f" "printf '%s' x"; do
    want "obj-beside '$beside'" "$d" fallthrough "$beside; $form"
done
# --- the forms close with the selector, in PowerShell, on a declaration not read or not well formed, and where one repository
#     holds the root and the working directory
closed() {  # $1=label $2=knob file $3=text — each form refused with the text
    want "$1-show" "$2" block "$form" "$3"
    want "$1-grep" "$2" block "git grep foo main -- docs/a.md" "$3"
    want "$1-refs" "$2" block "git for-each-ref refs/heads" "$3"
}
closed obj-off "$SANDBOX/off.knobs" "$away"
tool=PowerShell
closed obj-ps "$d" "$away"
tool=Bash
in_dir c1 "$main"
closed obj-one-repo "$d" "$declared"
in_dir c7 "$sib"
closed obj-holder "$d" "$away"
in_dir c2 "$main"
closed obj-malformed "$d" "declares its confinement root malformed"
in_dir c9 "$main"
closed obj-unread "$SANDBOX/unread-refuse.knobs" "could not be read at"
# --- the refusal names the three forms with their options, and each form it names passes
in_dir c7 "$main"
want obj-named-root  "$d" block "touch docs/x" "or 'git -C $sib/task' for a git command on the root's own tree. A read of the objects of the repository at the working directory passes in three forms, with nothing added: 'git show <rev>:<path>...'; 'git grep [options] <pattern> <rev>... -- [<pathspec>...]', options -n -i -w -v -l -L -c -h -H -E -F -G -P -o -q -a -I, -A -B -C -m with a number, and -e; and 'git for-each-ref [<pattern>...]' with --contains --no-contains --merged --no-merged --points-at --count. Any other relative word holding a '/' is read here as a path, a slashed ref such as origin/main included."
want obj-named-c     "$d" fallthrough "git -C $sib/task status"
# --- from the root the bare form passes, so neither rule names a route
routes rev-c-in-root  c1 "$wt" "$wt" "git -C $wt show $rev" ""
routes rev-c-status   c1 "$wt" "$wt" "git -C $wt status" ""
routes rev-b-in-root  c1 "$wt" "$wt" "touch $main/docs/x" ""
# --- nor does the declared refusal name the root's '-C' spelling there, which rule git_c_root refuses:
#     from the root and a directory below it the bare form it names passes, a slashed ref with it
want git-in-root       "$d" block "touch $main/docs/x" "never the root, or the bare 'git <subcommand>' for a git command"
want git-in-root-ref   "$d" fallthrough "git log origin/main"
want rev-in-root       "$d" fallthrough "git show $rev"
mkdir -p "$wt/docs/deep"
in_dir c1 "$wt/docs/deep"
want git-below-root    "$d" block "touch $main/docs/x" "never the root, or the bare 'git <subcommand>' for a git command"
want git-below-root-c  "$d" block "git -C $wt log origin/main" "drop 'git -C $wt '"
want git-below-root-ref "$d" fallthrough "git log origin/main"
rmdir "$wt/docs/deep"
routes rev-c-in-task  c7 "$sib/task" "$sib/task" "git -C $sib show $rev" ""
want rev-in-task       "$d" fallthrough "git show $rev"
# --- and with no root declared the '-C' refusal carries none
routes rev-undeclared "" "$main" "$main" "git -C $main show $rev" ""
at="$main"
git -C "$main" worktree remove --force "$mainwt"
as_child c1
extra="$extra"'"cwd":"'"$task"'",'
want no-repo-cwd       "$d" block "touch ../main/docs/x" "$declared"
extra='"cwd":"'"$task"'",'
want no-repo-c-root    "$d" fallthrough "git -C $main status"
extra='"cwd":"'"$sib"'",'
want sib-main-c-own    "$d" block "git -C $sib status" "drop 'git -C $sib '"
want sib-main-c-hook   "$d" fallthrough "git -C $main status"
extra=""
at="$wt"

git -C "$main" worktree remove --force "$wt"

[[ "$fails" -eq 0 ]] || { echo "worktree-confinement.test: $fails of $checks assertion(s) failed"; exit 1; }
echo "worktree-confinement.test: ok ($checks assertions; from a linked worktree the journal append under the main scratch dir and read-only searches of the main checkout pass, every write naming the main checkout outside its scratch dir is refused with the loaded roster named and a member with no declaration named as withheld, a PowerShell call meets the same refusal with no admitted read and has a main-checkout scratch body steered to the own scratch dir, a write in the own worktree is not the rule's, 'off' refuses the search and keeps the journal, the refusal names the front end run from the own worktree under every selector value, an ANSI-C quoted path blocks as its plain spelling does and a call carrying an ANSI-C quoted word whose value carries a line feed or a \$-quoted span the word read refuses is refused every grant, a program-bearing tool is never admitted while a read-only arm of the gate binary is and the refusal names both forms, and the liveness record resolves to the main checkout's scratch dir for the launch, its grant and the git-write hold, and a fall-through at the relative log default lands in the main checkout's log; a child whose transcript declares a root is confined to it from the main checkout, a relative word holding a '/' read against its working directory and a bare name not read, a NAME=value word such as a producer record's tree= judged by its value, the corrective naming 'git -C <root>', which carries a slashed ref the rule reads as a path, and GUARD_KIT_NONPATH_ARGS, whose declared flag in both spellings or position lifts that reading while the knob empty, an option word ahead of the position, a traversal or a token of no listed shape leaves it, an ssh's remote command, behind the harness view's leading wrappers too, not read while its option arguments and redirect targets are, a remote copy's operand on another host not read while each local operand beside it is, a bare name included, no transcript or no child id leaving the rule silent while GUARD_KIT_UNREAD_ROOT=refuse confines that child rootless outside a linked worktree and leaves it to the worktree's roots inside one, a malformed declaration refusing every main-checkout write while the admitted read stands, a relative word read against the payload's working directory and a redirect target against the shell's own whatever a 'git -C' names, a separated git dir, a submodule and a submodule's linked worktree confining as a plain repository does, the main checkout keyed, where no repository holds the root, to the repository holding the payload's working directory and to the hook's own where none holds it, and an executable beside the root refused naming the absolute scratch member and read-only roster member routes, each of which lets it through, and rule git_c_root's redundant '-C' keyed to the toplevel holding the payload's working directory, none where no repository holds it, a read at a revision under a declared root, refused bare and through '-C' from the main checkout and from the repository holding the root, passing through each form a refusal names while no refusal from the root names one, a git object's name in one of the three closed forms not read as a path where another repository or none holds the root, and read as one in every other spelling, in a call that can set a variable and where a condition of the forms fails, a comment beside an admitted read leaving it admitted whatever the comment holds and hiding no write on the lines below it, and an ssh's remote command behind a leading assignment, appended or not, not read)"
exit 0
