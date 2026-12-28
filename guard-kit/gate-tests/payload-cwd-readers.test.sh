#!/usr/bin/env bash
# Direct test of the shell guard's file tests from a subdirectory session: the payload names a
# working directory below the toplevel the member runs at, and each test reads a relative word
# there. Each subdirectory case is built so the toplevel's same-named file answers the other way,
# beside its toplevel control, which the decision table's one working directory cannot vary.
#
# Run by the --run-gate-tests arm (any <tests-dir>/*.test.sh; must exit 0).
set -uo pipefail
source "$(dirname "${BASH_SOURCE[0]}")/../../gate-sdk/lib/test-hermetic.sh"

BIN="$GATE_SDK_NATIVE_BIN"
[[ -x "$BIN" ]] || { echo "payload-cwd-readers.test: the gate binary $BIN is absent — build it first"; exit 2; }
BIN="$(cd "$(dirname "$BIN")" && pwd -P)/$(basename "$BIN")"

fails=0
checks=0
tmp="$(cd "$(mktemp -d)" && pwd -P)"
trap 'rm -rf "$tmp"' EXIT
: >"$tmp/k.knobs"
printf 'GUARD_KIT_SCRATCH_DIRS[] = .tmp\nGUARD_KIT_SCRATCH_DIRS[] = sub/.tmp\n' >"$tmp/sub.knobs"
knobs="$tmp/k.knobs"

seed() {  # $1=checkout
    git -C "$1" init -q
    git -C "$1" add -A
    git -C "$1" -c user.email=t@example.invalid -c user.name=t commit -qm seed
}

# --- a: `.tmp/` ignored at the toplevel only; `keep.md` and `d` tracked in the subdirectory, `d` a
#     tracked file at the toplevel and a directory holding one below
a="$tmp/a"
mkdir -p "$a/.tmp" "$a/sub/.tmp" "$a/sub/d"
printf '/.tmp/\n' >"$a/.gitignore"
printf 'x\n' >"$a/sub/keep.md"
printf 'x\n' >"$a/sub/d/f"
printf 'x\n' >"$a/d"
seed "$a"

# --- b: `.tmp/` ignored everywhere; below, a link, a directory and a force-added tracked file
b="$tmp/b"
mkdir -p "$b/.tmp" "$b/sub/.tmp/held" "$b/elsewhere"
printf '.tmp/\n' >"$b/.gitignore"
printf 'x\n' >"$b/sub/keep.md"
printf 'x\n' >"$b/sub/.tmp/t"
printf 'x\n' >"$b/.tmp/a"
printf 'x\n' >"$b/sub/.tmp/a"
seed "$b"
git -C "$b" add -f sub/.tmp/t
git -C "$b" -c user.email=t@example.invalid -c user.name=t commit -qm tracked
ln -s ../../elsewhere "$b/sub/.tmp/l"

esc() { local c="$1"; c="${c//\\/\\\\}"; c="${c//\"/\\\"}"; c="${c//$'\n'/\\n}"; printf '%s' "$c"; }

# allow, block or fallthrough; the member runs at the toplevel, the payload naming the session's directory
verdict() {  # $1=toplevel $2=payload cwd $3=command
    (cd "$1" && printf '{"tool_name":"Bash","cwd":"%s","tool_input":{"command":"%s"}}' "$(esc "$2")" "$(esc "$3")" \
        | GUARD_KIT_KNOB_FILE="$knobs" GUARD_KIT_LOG="$tmp/friction.log" "$BIN" --hook shell-guard >"$tmp/out" 2>"$tmp/err")
    local rc=$?
    case $rc in
        2) echo block ;;
        0) if grep -qF '"permissionDecision":"allow"' "$tmp/out"; then echo allow; else echo fallthrough; fi ;;
        *) echo "exit $rc" ;;
    esac
}

want() {  # $1=label $2=toplevel $3=payload cwd $4=command $5=want (allow|block|withheld) [$6=text the block or the rewrite carries]
    checks=$((checks + 1))
    local got; got="$(verdict "$2" "$3" "$4")"
    [[ "$5" == withheld && "$got" != allow ]] && got=withheld
    if [[ "$got" != "$5" ]]; then
        echo "  FAIL [$1]: '$4' from ${3#"$tmp"/} gave $got, want $5 — $(cat "$tmp/err")"
        fails=$((fails + 1))
    elif [[ -n "${6:-}" ]] && ! grep -qF -- "$6" "$tmp/err" "$tmp/out"; then
        echo "  FAIL [$1]: '$4' from ${3#"$tmp"/} did not carry '$6' — $(cat "$tmp/err")"
        fails=$((fails + 1))
    fi
}

# the ignored-target test: rules `bounded_write` and `truncate_scratch`
want ignored-top       "$a" "$a"     "touch .tmp/a.txt" allow
want ignored-sub       "$a" "$a/sub" "touch .tmp/a.txt" withheld
want truncate-top      "$a" "$a"     ": > .tmp/a.txt" allow
want truncate-sub      "$a" "$a/sub" ": > .tmp/a.txt" withheld
# the tracked test: rule `rm_tracked`, and its directory read for the steer's `-r`
want tracked-sub       "$a" "$a/sub" "rm keep.md" block "git rm -q keep.md"
want tracked-dir-sub   "$a" "$a/sub" "rm -r d" block "git rm -q -r d"
want tracked-file-top  "$a" "$a"     "rm d" block "git rm -q d"
# rule `bounded_write`'s scratch clause: the word against the working directory, the member against
# the toplevel, so a subdirectory's ignored `.tmp` is no scratch dir until a member names it
want scratch-top       "$b" "$b"     "touch .tmp/x" allow
want scratch-sub       "$b" "$b/sub" "touch .tmp/x" withheld
knobs="$tmp/sub.knobs"
want scratch-sub-named "$b" "$b/sub" "touch .tmp/x" allow
# rule `bounded_write`'s tracked, link and directory-destination reads, the subdirectory's `.tmp` a member
want bounded-top       "$b" "$b"     "rm .tmp/t" allow
want bounded-tracked   "$b" "$b/sub" "rm .tmp/t" block "git rm -q .tmp/t"
want link-top          "$b" "$b"     "touch .tmp/l/x" allow
want link-sub          "$b" "$b/sub" "touch .tmp/l/x" withheld
want dest-top          "$b" "$b"     "cp .tmp/a .tmp/held" allow
want dest-sub          "$b" "$b/sub" "cp .tmp/a .tmp/held" withheld

# --- c: the repo-root spelling's steer, rules `abs_script` and `abs_prefix`. Only the entries below
#     are allowed, so a rewrite shows the respelled command granted; `deep` lies so far down that no
#     relative path up is the shorter one
c="$tmp/c"
deep=d/d/d/d/d/d/d/d/d/d/d/d/d/d/d/d/d/d/d/d/d/d/d/d/d/d/d/d/d/d/d/d/d/d/d/d/d/d/d/d
mkdir -p "$c/scripts" "$c/sub/scripts" "$c/$deep"
for f in scripts/check-foo.sh scripts/run.sh sub/scripts/check-foo.sh sub/check-foo.sh; do printf 'x\n' >"$c/$f"; done
seed "$c"
ln -s sub/scripts "$c/link"
printf '{"permissions":{"allow":["Bash(scripts/check-*.sh *)","Bash(bash scripts/check-*.sh *)"]}}\n' >"$tmp/abs.json"
printf 'GUARD_KIT_SETTINGS = %s/abs.json\n' "$tmp" >"$tmp/abs.knobs"
knobs="$tmp/abs.knobs"
want script-top        "$c" "$c"     "$c/scripts/check-foo.sh -q" allow '"command":"scripts/check-foo.sh -q"'
want script-sub        "$c" "$c/sub" "$c/scripts/check-foo.sh -q" block "use '../scripts/check-foo.sh' in place of '$c/scripts/check-foo.sh'"
want script-sub-own    "$c" "$c/sub" "bash $c/sub/scripts/check-foo.sh -q" allow '"command":"bash scripts/check-foo.sh -q"'
want script-sub-args   "$c" "$c/sub" "$c/sub/scripts/check-foo.sh --in=$c/docs/a $c/sub/b /mnt$c/x" allow "\"command\":\"scripts/check-foo.sh --in=../docs/a ./b /mnt$c/x\""
want script-sub-bare   "$c" "$c/sub" "$c/sub/check-foo.sh" block "use './check-foo.sh' in place of"
want script-sub-link   "$c" "$c/link" "$c/scripts/check-foo.sh" block "use '../../scripts/check-foo.sh' in place of"
want script-sub-other  "$c" "$c/sub" "bash $c/scripts/run.sh" block "use '../scripts/run.sh' in place of"
want script-sub-long   "$c" "$c/$deep" "$c/scripts/check-foo.sh" block "or issue the command from the repo root as 'scripts/check-foo.sh'"
want script-top-other  "$c" "$c"     "bash $c/scripts/run.sh" block "use the repo-relative form 'scripts/run.sh' (cwd is the repo root)"
want script-top-bare   "$c" "$c"     "bash $c/check.sh" block "use the repo-relative form './check.sh' (cwd is the repo root)"
want script-long-bare  "$c" "$c/$deep" "$c/check.sh" block "or issue the command from the repo root as './check.sh'"
want script-quoted     "$c" "$c/sub" "bash $c/\"my dir\"/run.sh" block "use '../my dir/run.sh' (quotes included) in place of '$c/my dir/run.sh'"
want script-top-quoted "$c" "$c"     "bash $c/'my dir'/run.sh" block "use the repo-relative form 'my dir/run.sh' (quotes included) (cwd is the repo root)"
want script-top-unnamed "$c" "$c"    "bash $c/\"\$X\"/run.sh" block "use the repo-relative form of the script's path (cwd is the repo root)"
want prefix-top        "$c" "$c"     "wc -l $c/docs/a.md" block "cwd is the repo root, so the repo-relative path"
want prefix-sub        "$c" "$c/sub" "wc -l $c/docs/a.md" block "use '../docs/a.md' in place of '$c/docs/a.md'"
want prefix-sub-own    "$c" "$c/sub" "wc -l $c/sub/docs/a.md;ls" block "use 'docs/a.md' in place of '$c/sub/docs/a.md'"
want prefix-sub-long   "$c" "$c/$deep" "wc -l $c/a.md" block "no relative path from the working directory '$c/$deep' is shorter"
want prefix-top-root   "$c" "$c"     "wc -l $c/" block "and spell the path '.' — cwd is the repo root"
want prefix-top-bare   "$c" "$c"     "$c/run a" block "and spell the path './run' — cwd is the repo root"
want prefix-top-slash  "$c" "$c"     "wc -l $c//a.md" block "and spell the path './a.md' — cwd is the repo root"
want prefix-long-root  "$c" "$c/$deep" "wc -l $c/" block "or issue the command from the repo root as '.'"
want prefix-long-bare  "$c" "$c/$deep" "wc -l $c/a.md" block "or issue the command from the repo root as './a.md'"
# an escaped or a quoted path is named whole, the text's own quotes making it one word; where they
# cannot carry it, the text names none
want prefix-escaped    "$c" "$c/sub" "wc -l $c/my\\ dir/a.md" block "use '../my dir/a.md' (quotes included) in place of '$c/my dir/a.md'"
want prefix-escaped-op "$c" "$c/sub" "wc -l $c/a\\;b;ls" block "use '../a;b' (quotes included) in place of '$c/a;b'"
want prefix-quoted     "$c" "$c/sub" "wc -l $c/\"my dir\"/a.md" block "use '../my dir/a.md' (quotes included) in place of"
want prefix-quoted-sq  "$c" "$c/sub" "wc -l --in=$c/'my dir'/a.md" block "use '../my dir/a.md' (quotes included) in place of"
want prefix-quoted-own "$c" "$c/sub" "wc -l $c/sub/'my dir'/a.md" block "use 'my dir/a.md' (quotes included) in place of"
want prefix-unnamed-glob "$c" "$c/sub" "wc -l $c/'my dir'/*.md" block "use a relative spelling in place of the absolute one under '$c/'"
want prefix-unnamed-var  "$c" "$c/sub" "wc -l $c/\"\$X y\"/a.md" block "use a relative spelling in place of the absolute one under '$c/'"
want prefix-unnamed-quote "$c" "$c/sub" "wc -l $c/\"it's\"/a.md" block "use a relative spelling in place of the absolute one under '$c/'"
want prefix-glob       "$c" "$c/sub" "wc -l $c/docs/*.md" block "use '../docs/*.md' in place of '$c/docs/*.md'"
want prefix-inside     "$c" "$c/sub" "wc -l /mnt$c/x $c/docs/a" block "use '../docs/a' in place of '$c/docs/a'"
# the rewrite: a script at the root runs by `./`, the root itself is `.`, and a path that only holds the
# prefix further in stays; a quoted or an escaped path takes no rewrite, whatever is allowed
printf '{"permissions":{"allow":["Bash(./check-*.sh *)","Bash(scripts/check-*.sh *)"]}}\n' >"$tmp/bare.json"
printf 'GUARD_KIT_SETTINGS = %s/bare.json\n' "$tmp" >"$tmp/bare.knobs"
knobs="$tmp/bare.knobs"
want rewrite-top-bare   "$c" "$c"     "$c/check-top.sh -q" allow '"command":"./check-top.sh -q"'
want rewrite-top-args   "$c" "$c"     "$c/scripts/check-foo.sh $c/ --in=$c/a.md -f$c/docs/b /mnt$c/x" allow "\"command\":\"scripts/check-foo.sh . --in=a.md -fdocs/b /mnt$c/x\""
want rewrite-sub-plain  "$c" "$c/sub" "$c/sub/scripts/check-foo.sh $c/sub/a" allow '"command":"scripts/check-foo.sh ./a"'
want rewrite-sub-escape "$c" "$c/sub" "$c/sub/scripts/check-foo.sh $c/sub/my\\ dir/a" block "use 'scripts/check-foo.sh' in place of"
want rewrite-sub-quote  "$c" "$c/sub" "$c/sub/scripts/check-foo.sh $c/sub/'my dir'/a" block "use 'scripts/check-foo.sh' in place of"
want rewrite-top-escape "$c" "$c"     "$c/scripts/check-foo.sh $c/my\\ dir/a" block "use the repo-relative form 'scripts/check-foo.sh'"
want rewrite-top-quote  "$c" "$c"     "$c/scripts/check-foo.sh $c/\"my dir\"/a" block "use the repo-relative form 'scripts/check-foo.sh'"
knobs="$tmp/k.knobs"

# off Windows a backslash in the payload's working directory is a filename byte: a backslashed `..`
# folds nothing, and a directory led by one is no rooted one, so rule `untrusted_bundle_read` reads
# a relative word against the toplevel
case "${OSTYPE:-}" in msys* | cygwin* | win32*) ;; *)
    want cwd-backslash-up "$a" "$a/sub\\.." "touch .tmp/a.txt" withheld
    h="$tmp/h"
    mkdir -p "$h/Downloads"
    printf 'x\n' >"$h/Downloads/f"
    HOME="$h" want bundle-cwd           "$a" "$h/Downloads" "head f" block "untrusted root"
    HOME="$h" want bundle-cwd-backslash "$a" "${h//\//\\}\\Downloads" "head f" allow
    # a handler's program-naming option and a leading assignment hold no relative word of a reader
    HOME="$h" want bundle-cwd-rsh          "$a" "$h/Downloads" "rsync -av -e ssh a host:b" fallthrough
    HOME="$h" want bundle-cwd-rsh-args     "$a" "$h/Downloads" "rsync -av -e 'ssh -p 2222' a host:b" fallthrough
    HOME="$h" want bundle-cwd-assignment   "$a" "$h/Downloads" "LC_ALL=C ls a" fallthrough
    HOME="$h" want bundle-cwd-append       "$a" "$h/Downloads" "LC_ALL+=C ls a" fallthrough
    HOME="$h" want bundle-cwd-append-read  "$a" "$h/Downloads" "LC_ALL+=C jq . a" block "It reaches 'jq', judged a reader"
    HOME="$h" want bundle-cwd-rsh-program  "$a" "$h/Downloads" "rsync -av -e 'bash f' a host:b" block "It reaches 'bash', judged a reader, through '-e'"
    # an optioned `xargs` running `find` takes find's own start operand, never the working directory
    # for one it did not spell: the control is the bare form
    HOME="$h" want bundle-cwd-find          "$a" "$h/Downloads" "find /etc -exec /usr/bin/wc '{}' ';'" fallthrough
    HOME="$h" want bundle-cwd-xargs-find    "$a" "$h/Downloads" "xargs -n1 find /etc -exec /usr/bin/wc '{}' ';'" fallthrough
    HOME="$h" want bundle-cwd-xargs-wrapped "$a" "$h/Downloads" "xargs -n1 find /etc -exec timeout 5 ls '{}' ';'" fallthrough
    HOME="$h" want bundle-cwd-xargs-bare    "$a" "$h/Downloads" "xargs -n1 find -exec /usr/bin/wc '{}' ';'" block "don't read '.'"
    HOME="$h" want bundle-cwd-xargs-start   "$a" "$h/Downloads" "xargs -n1 find sub -exec /usr/bin/wc '{}' ';'" block "don't read 'sub'"
    HOME="$h" want bundle-cwd-xargs-replace "$a" "$h/Downloads" "ls | xargs -I% find % -exec /usr/bin/wc '{}' ';'" block "don't read '%'"
    HOME="$h" want bundle-cwd-xargs-operand "$a" "$h/Downloads" "xargs -n1 find /etc -exec /usr/bin/wc f ';'" block "don't read 'f'"
    HOME="$h" want bundle-cwd-xargs-program "$a" "$h/Downloads" "xargs -n1 find /etc -exec ./f '{}' ';'" block "don't read './f'"
    # its own segment's list is a feed, a relative one read from the working directory; no other word of
    # xargs is one
    HOME="$h" want bundle-cwd-xargs-list    "$a" "$h/Downloads" "xargs -n1 -a list find /etc -exec /usr/bin/wc '{}' ';'" block "don't read 'list'"
    HOME="$h" want bundle-cwd-xargs-input   "$a" "$h/Downloads" "xargs -n1 find /etc -exec /usr/bin/wc '{}' ';' < list" block "don't read 'list'"
    HOME="$h" want bundle-xargs-list-long   "$a" "$h" "xargs --arg-file=Downloads/list find /etc -exec /usr/bin/wc '{}' ';'" block "don't read 'Downloads/list'"
    HOME="$h" want bundle-xargs-list-glued  "$a" "$h" "xargs -aDownloads/list find /etc -exec /usr/bin/wc '{}' ';'" block "don't read 'Downloads/list'"
    HOME="$h" want bundle-xargs-list-abs    "$a" "$h" "xargs -a$h/Downloads/list find /etc -exec /usr/bin/wc '{}' ';'" block "don't read '$h/Downloads/list'"
    HOME="$h" want bundle-xargs-list-reader    "$a" "$h" "xargs -aDownloads/list cat" block "don't read 'Downloads/list'"
    HOME="$h" want bundle-xargs-list-reader-long "$a" "$h" "xargs --arg-file=Downloads/list cat" block "don't read 'Downloads/list'"
    HOME="$h" want bundle-xargs-list-wrapped   "$a" "$h" "xargs -a$h/Downloads/list timeout 5 find /etc -exec cat '{}' ';'" block "don't read '$h/Downloads/list'"
    HOME="$h" want bundle-xargs-list-launched  "$a" "$h" "env xargs -a$h/Downloads/list find /etc -exec cat '{}' ';'" block "don't read '$h/Downloads/list'"
    HOME="$h" want bundle-xargs-list-sudo      "$a" "$h" "sudo xargs -a$h/Downloads/list cat" block "don't read '$h/Downloads/list'"
    HOME="$h" want bundle-xargs-list-handler   "$a" "$h" "env xargs -aDownloads/list timeout 5 ls" block "It reaches 'xargs', judged a reader"
    HOME="$h" want bundle-cwd-xargs-list-out "$a" "$h/Downloads" "xargs -n1 -a /etc/list find /etc -exec /usr/bin/wc '{}' ';'" fallthrough
    HOME="$h" want bundle-cwd-xargs-list-handler "$a" "$h/Downloads" "xargs -n1 -a list find /etc -exec ls '{}' ';'" block "don't read 'list'"
    # xargs reads its input and its list file whatever it runs, and a reader a `find` action runs reads the
    # `find`'s own input
    HOME="$h" want bundle-xargs-input-handler     "$a" "$h" "xargs ls < Downloads/list" block "It reaches 'xargs', judged a reader"
    HOME="$h" want bundle-xargs-list-program      "$a" "$h" "xargs -a Downloads/list ls" block "It reaches 'xargs', judged a reader"
    HOME="$h" want bundle-cwd-xargs-input-handler "$a" "$h/Downloads" "xargs ls < list" block "don't read 'list'"
    HOME="$h" want bundle-cwd-xargs-list-named    "$a" "$h/Downloads" "xargs -a list ls" block "don't read 'list'"
    HOME="$h" want bundle-cwd-xargs-list-bare     "$a" "$h/Downloads" "xargs -a list" block "don't read 'list'"
    HOME="$h" want bundle-cwd-xargs-input-out     "$a" "$h/Downloads" "xargs ls < /etc/list" allow
    HOME="$h" want bundle-cwd-find-input          "$a" "$h/Downloads" "find /etc -exec /usr/bin/wc ';' < list" block "don't read 'list'"
    HOME="$h" want bundle-cwd-find-input-xargs    "$a" "$h/Downloads" "find /etc -exec xargs ls ';' < list" block "It reaches 'xargs', judged a reader"
    HOME="$h" want bundle-cwd-find-input-out      "$a" "$h/Downloads" "find /etc -exec /usr/bin/wc ';' < /etc/list" fallthrough
    HOME="$h" want bundle-cwd-find-input-handler  "$a" "$h/Downloads" "find /etc -exec ls ';' < list" fallthrough
    # a relative or an empty element of a loader variable is read from the working directory
    HOME="$h" want bundle-cwd-path-rel      "$a" "$h/Downloads" "PATH=bin:/usr/bin ls" block "It is loaded through 'PATH', ahead of 'ls'"
    HOME="$h" want bundle-cwd-path-empty    "$a" "$h/Downloads" "PATH=/usr/bin: ls" block "don't read '.'"
    HOME="$h" want bundle-cwd-preload-rel   "$a" "$h/Downloads" "LD_PRELOAD=./x.so cp /etc/a /etc/b" block "It is loaded through 'LD_PRELOAD', ahead of 'cp'"
    HOME="$h" want bundle-cwd-path-abs      "$a" "$h/Downloads" "PATH=/opt/x/bin:/usr/bin ls" fallthrough
    HOME="$h" want bundle-cwd-path-unset    "$a" "$h/Downloads" "PATH= ls" fallthrough
    HOME="$h" want bundle-cwd-preload-name  "$a" "$h/Downloads" "LD_PRELOAD=libm.so ls" fallthrough
    HOME="$h" want bundle-path-rel-reader   "$a" "$h" "PATH=/usr/bin:Downloads make" block "It is loaded through 'PATH', ahead of 'make'"
    # a subscripted assignment ahead of the variable does not hide it
    HOME="$h" want bundle-path-subscript    "$a" "$h" "A[0]=x PATH=/usr/bin:Downloads ls" block "It is loaded through 'PATH', ahead of 'ls'"
    HOME="$h" want bundle-path-subscripted  "$a" "$h" "A[0]=x PATH=/usr/bin ls" fallthrough
    # with no program behind it the variable stands for the call's later commands, set by assignments
    # alone or by a declaration builtin; a word of another program sets nothing
    late="set for the call's later commands"
    HOME="$h" want bundle-path-no-program   "$a" "$h" "PATH=Downloads A[0]=x" block "It is loaded through 'PATH', $late"
    HOME="$h" want bundle-path-no-program-plain "$a" "$h" "PATH=Downloads FOO=x" block "It is loaded through 'PATH', $late"
    HOME="$h" want bundle-path-alone-later  "$a" "$h" "PATH=Downloads FOO=x; make" block "It is loaded through 'PATH', $late"
    HOME="$h" want bundle-path-export       "$a" "$h" "export PATH=Downloads; make" block "It is loaded through 'PATH', $late"
    HOME="$h" want bundle-path-export-later "$a" "$h" "export FOO=x PATH+=:Downloads; make" block "It is loaded through 'PATH', $late"
    HOME="$h" want bundle-path-declare      "$a" "$h" "declare -x LD_PRELOAD=Downloads/x.so; make" block "It is loaded through 'LD_PRELOAD', $late"
    HOME="$h" want bundle-path-alone-abs    "$a" "$h" "PATH=/opt/x/bin A[0]=x" fallthrough
    HOME="$h" want bundle-path-export-abs   "$a" "$h" "export PATH=/opt/x/bin:/usr/bin; make" fallthrough
    HOME="$h" want bundle-path-export-other "$a" "$h" "export FOO=Downloads; make" fallthrough
    HOME="$h" want bundle-path-export-bare  "$a" "$h" "export PATH; make" fallthrough
    HOME="$h" want bundle-path-word         "$a" "$h" "make PATH=Downloads" fallthrough
    # the parentheses of a group or a `case` pattern, a keyword and a function's opening hide no loader
    # variable, and `env`, `sudo` and `exec` set one for the program they run
    HOME="$h" want bundle-loader-group-export  "$a" "$h" "(export PATH=Downloads; make)" block "It is loaded through 'PATH', $late"
    HOME="$h" want bundle-loader-group-declare "$a" "$h" "(declare -x PATH=Downloads; make)" block "It is loaded through 'PATH', $late"
    HOME="$h" want bundle-loader-group-after   "$a" "$h" "true && (export PATH=Downloads; make)" block "It is loaded through 'PATH', $late"
    HOME="$h" want bundle-loader-group-preload "$a" "$h" "(export LD_PRELOAD=Downloads/x.so; ls)" block "It is loaded through 'LD_PRELOAD', $late"
    HOME="$h" want bundle-loader-group-bash-env "$a" "$h" "(export BASH_ENV=Downloads/rc; bash x.sh)" block "It is loaded through 'BASH_ENV', $late"
    HOME="$h" want bundle-loader-group-plain   "$a" "$h" "(PATH=Downloads; make)" block "It is loaded through 'PATH', $late"
    HOME="$h" want bundle-loader-group-ahead   "$a" "$h" "(PATH=Downloads make)" block "It is loaded through 'PATH', ahead of 'make'"
    HOME="$h" want bundle-loader-case-export   "$a" "$h" "case x in x) export PATH=Downloads;; esac; make" block "It is loaded through 'PATH', $late"
    HOME="$h" want bundle-loader-case-plain    "$a" "$h" "case x in x) PATH=Downloads;; esac; make" block "It is loaded through 'PATH', $late"
    HOME="$h" want bundle-loader-case-open     "$a" "$h" "case x in (x | y) export PATH=Downloads;; esac; make" block "It is loaded through 'PATH', $late"
    HOME="$h" want bundle-loader-function      "$a" "$h" "f() (export PATH=Downloads; make); f" block "It is loaded through 'PATH', $late"
    HOME="$h" want bundle-loader-coproc        "$a" "$h" "coproc PATH=Downloads make" block "It is loaded through 'PATH', ahead of 'make'"
    HOME="$h" want bundle-loader-env           "$a" "$h" "env PATH=Downloads make" block "It is loaded through 'PATH', ahead of 'make'"
    HOME="$h" want bundle-loader-env-options   "$a" "$h" "env -i -u X PATH=Downloads make" block "It is loaded through 'PATH', ahead of 'make'"
    HOME="$h" want bundle-loader-sudo          "$a" "$h" "sudo PATH=Downloads make" block "It is loaded through 'PATH', ahead of 'make'"
    HOME="$h" want bundle-loader-exec-env      "$a" "$h" "exec env PATH=Downloads make" block "It is loaded through 'PATH', ahead of 'make'"
    HOME="$h" want bundle-loader-env-wrapped   "$a" "$h" "timeout 5 env PATH=Downloads make" block "It is loaded through 'PATH', ahead of 'make'"
    HOME="$h" want bundle-loader-group-abs     "$a" "$h" "(export PATH=/opt/x/bin; make)" fallthrough
    HOME="$h" want bundle-loader-group-other   "$a" "$h" "(export FOO=Downloads; make)" fallthrough
    HOME="$h" want bundle-loader-group-word    "$a" "$h" "(echo export PATH=Downloads)" fallthrough
    HOME="$h" want bundle-loader-case-other    "$a" "$h" "case x in x) export FOO=Downloads;; esac; make" fallthrough
    HOME="$h" want bundle-loader-case-word     "$a" "$h" "case x in x) make PATH=Downloads;; esac" fallthrough
    HOME="$h" want bundle-loader-quoted        "$a" "$h" "echo '(export PATH=Downloads; make)'" fallthrough
    HOME="$h" want bundle-loader-env-abs       "$a" "$h" "env PATH=/opt/x/bin:/usr/bin make" fallthrough
    HOME="$h" want bundle-loader-env-other     "$a" "$h" "env FOO=Downloads make" fallthrough
    HOME="$h" want bundle-loader-env-word      "$a" "$h" "env make PATH=Downloads" fallthrough
    # the shell's other ways to set one: a `printf -v`, a `read` from a here-string, an `env`'s split
    # string, an `eval`, and an assignment behind an array's words
    HOME="$h" want bundle-loader-printf        "$a" "$h" "printf -v PATH Downloads; make" block "It is loaded through 'PATH', $late"
    HOME="$h" want bundle-loader-printf-glued  "$a" "$h" "printf -vPATH '%s:%s' /usr/bin Downloads; make" block "don't read 'Downloads'"
    HOME="$h" want bundle-loader-read          "$a" "$h" "read PATH <<< Downloads; make" block "It is loaded through 'PATH', $late"
    HOME="$h" want bundle-loader-read-field    "$a" "$h" "IFS=, read -r A PATH <<< x,Downloads; make" block "It is loaded through 'PATH', $late"
    HOME="$h" want bundle-loader-split         "$a" "$h" "env -S 'PATH=Downloads make'" block "It is loaded through 'PATH', ahead of 'make'"
    HOME="$h" want bundle-loader-split-cluster "$a" "$h" "env -iS'PATH=Downloads make'" block "It is loaded through 'PATH', ahead of 'make'"
    HOME="$h" want bundle-loader-split-long    "$a" "$h" "env --split-string='PATH=Downloads make'" block "It is loaded through 'PATH', ahead of 'make'"
    HOME="$h" want bundle-loader-array         "$a" "$h" "A=(x y) PATH=Downloads; make" block "It is loaded through 'PATH', $late"
    HOME="$h" want bundle-loader-array-ahead   "$a" "$h" "A=(x y) PATH=Downloads make" block "It is loaded through 'PATH', ahead of 'make'"
    HOME="$h" want bundle-loader-eval          "$a" "$h" "eval 'PATH=Downloads'; make" block "It is loaded through 'PATH', $late"
    HOME="$h" want bundle-loader-eval-export   "$a" "$h" "eval export PATH=Downloads; make" block "It is loaded through 'PATH', $late"
    HOME="$h" want bundle-loader-printf-other  "$a" "$h" "printf -v OUT Downloads; make" fallthrough
    HOME="$h" want bundle-loader-printf-abs    "$a" "$h" "printf -v PATH '%s:%s' /opt/x/bin /usr/bin; make" fallthrough
    HOME="$h" want bundle-loader-read-other    "$a" "$h" "read -r LINE <<< Downloads; make" fallthrough
    HOME="$h" want bundle-loader-read-first    "$a" "$h" "read -r A PATH <<< 'Downloads /usr/bin'; make" fallthrough
    HOME="$h" want bundle-loader-split-other   "$a" "$h" "env -S 'make -j4 PATH=Downloads'" fallthrough
    HOME="$h" want bundle-loader-split-sudo    "$a" "$h" "sudo -S make PATH=Downloads" fallthrough
    HOME="$h" want bundle-loader-array-word    "$a" "$h" "A=(x PATH=Downloads) make" fallthrough
    HOME="$h" want bundle-loader-eval-other    "$a" "$h" "eval 'echo PATH=Downloads'" fallthrough
    # a value glued to a short option is the word its apart spelling is
    HOME="$h" want bundle-glued-value          "$a" "$h" "grep -fDownloads/f a" block "don't read 'Downloads/f'"
    HOME="$h" want bundle-glued-cluster        "$a" "$h" "grep -nf$h/Downloads/f a" block "don't read '$h/Downloads/f'"
    HOME="$h" want bundle-glued-handler        "$a" "$h" "timeout 5 ls -IDownloads/f a" fallthrough
    HOME="$h" want bundle-glued-elsewhere      "$a" "$h" "timeout 5 make -flib/Downloads/f a" fallthrough
    HOME="$h" want bundle-glued-xargs-word     "$a" "$h" "grep xargs -fDownloads/f a" block "It reaches 'grep', judged a reader"
    HOME="$h" want bundle-glued-xargs-piped    "$a" "$h" "true | grep xargs -fDownloads/f a" block "It reaches 'grep', judged a reader"
    HOME="$h" want bundle-glued-xargs-own      "$a" "$h" "sudo env xargs -IDownloads/f grep a" fallthrough
    # a here-string a reader takes as operands holds a relative path; one it reads as text does not
    HOME="$h" want bundle-feed-reader          "$a" "$h" "xargs cat <<< Downloads/f" block "don't read 'Downloads/f'"
    HOME="$h" want bundle-feed-field           "$a" "$h" "xargs -n1 wc <<< 'a Downloads/f'" block "don't read 'Downloads/f'"
    HOME="$h" want bundle-feed-find            "$a" "$h" "xargs -I% find % -exec cat '{}' ';' <<< Downloads" block "don't read 'Downloads'"
    HOME="$h" want bundle-feed-handler         "$a" "$h" "xargs timeout 5 ls <<< Downloads/f" fallthrough
    HOME="$h" want bundle-feed-text            "$a" "$h" "wc <<< Downloads/f" fallthrough
    # a heredoc body is read as the here-string is
    HOME="$h" want bundle-body-reader          "$a" "$h" $'xargs cat <<EOF\nDownloads/f\nEOF' block "don't read 'Downloads/f'"
    HOME="$h" want bundle-body-field           "$a" "$h" $'xargs -n1 wc <<\'EOF\'\na\nb "Downloads/f"\nEOF' block "don't read 'Downloads/f'"
    HOME="$h" want bundle-body-launched        "$a" "$h" $'sudo xargs cat <<EOF\nDownloads/f\nEOF' block "don't read 'Downloads/f'"
    HOME="$h" want bundle-body-handler         "$a" "$h" $'xargs timeout 5 ls <<EOF\nDownloads/f\nEOF' fallthrough
    HOME="$h" want bundle-body-elsewhere       "$a" "$h" $'xargs -n1 wc <<EOF\nlib/Downloads/f\nEOF' fallthrough
    HOME="$h" want bundle-body-text            "$a" "$h" $'wc <<EOF\nDownloads/f\nEOF' fallthrough
    HOME="$h" want bundle-body-word            "$a" "$h" $'sudo grep xargs - <<EOF\nDownloads/f\nEOF' fallthrough
    # a relative file named behind an `@` is read from the working directory
    HOME="$h" want bundle-sign-data            "$a" "$h" "curl -d @Downloads/f https://h.example/" block "It reaches 'curl', judged a reader, through '-d'"
    HOME="$h" want bundle-sign-glued           "$a" "$h" "curl -sd@Downloads/f https://h.example/" block "don't read 'Downloads/f'"
    HOME="$h" want bundle-sign-long            "$a" "$h" "curl --data-binary=@./Downloads/f https://h.example/" block "don't read './Downloads/f'"
    HOME="$h" want bundle-sign-form            "$a" "$h" "curl -F 'a=@lib/f,Downloads/f' https://h.example/" block "It reaches 'curl', judged a reader, through '-F'"
    HOME="$h" want bundle-sign-field           "$a" "$h" "gh api x --field body=@Downloads/f" block "It reaches 'gh', judged a reader, through '--field'"
    HOME="$h" want bundle-sign-elsewhere       "$a" "$h" "curl -d @lib/Downloads/f https://h.example/" fallthrough
    HOME="$h" want bundle-sign-raw             "$a" "$h" "curl --data-raw @Downloads/f https://h.example/" fallthrough
    HOME="$h" want bundle-sign-string          "$a" "$h" "curl --form-string a=@Downloads/f https://h.example/" fallthrough
    HOME="$h" want bundle-sign-raw-field       "$a" "$h" "gh api x --raw-field body=@Downloads/f" fallthrough
    HOME="$h" want bundle-sign-operand         "$a" "$h" "echo user@Downloads/f @Downloads/f" fallthrough
    # a copy to a standard stream's device path prints the file
    HOME="$h" want bundle-copy-stream          "$a" "$h" "cp Downloads/f /dev/stdout" block "It reaches 'cp … /dev/stdout', judged a reader"
    HOME="$h" want bundle-copy-stream-fed      "$a" "$h" "xargs -I% cp % /dev/stderr <<< Downloads/f" block "It reaches 'cp … /dev/stderr', judged a reader"
    HOME="$h" want bundle-copy-null            "$a" "$h" "cp Downloads/f /dev/null" fallthrough
    HOME="$h" want bundle-copy-stream-other    "$a" "$h" "cp lib/f /dev/stdout" fallthrough
    ;;
esac

if [[ $fails -gt 0 ]]; then
    echo "payload-cwd-readers.test: $fails of $checks assertion(s) FAILED"
    exit 1
fi
echo "payload-cwd-readers.test: ok ($checks assertions)"
