#!/usr/bin/env bash
# spec: gate-sdk/SPEC.md §git-hook — the binary under a served hook's name is that hook's launcher: git starts it with no interpreter, a clean commit lands on the summary line, a red member refuses the commit by gate name and prints its declared invariant at the location the runner resolves, a registry with no commit-msg member leaves that hook silent, a binary that cannot be started refuses naming the path and both remedies, a knob naming a hook's own name is refused at 2, a knob-file line naming any other knob is skipped unread while one setting the launcher's own knob as no scalar is refused at 2, a registered member whose declaration resolves and cannot be read refuses either hook at 2, and beside the chain record a placed hook runs the prior hook of its name first, a failing one ending the hook with the gates unrun, while a forwarding hook runs the prior hook of its own name; a placed hook started again by the hook it chained says so and exits 0, so a chain that comes back ends with the gates run once; a worktree whose registry is absent and untracked at HEAD commits with one note after its chained prior hook, the clone's gate-sdk.hooksNoInstall key answering where no knob layer is set, and a staged deletion of a tracked registry is refused
# spec: gate-sdk/SPEC.md §install-hooks — the arm places both hooks untracked in gate-hooks under the common git directory with an absolute core.hooksPath, so a linked worktree runs them, and its receipt states that reach; a re-run replaces both; an absent binary refuses at 3 and places nothing; a failed core.hooksPath write refuses at 3 ahead of the receipt; a failed blame.ignoreRevsFile write is reported with the status unmoved; a hook left behind by a replaced binary starts the binary now installed; --refresh re-places both hooks of an opted-in clone from a replaced binary with no config write, and does so where another tool's directory holds the key, naming it on a second line, and places nothing off the work-tree top or in a clone holding no served hook; a clone already running hooks is chained, its live prior hooks named on stdout; under GATE_SDK_HOOKS_FOREIGN_PATH=refuse a foreign core.hooksPath is refused at 2 with nothing placed, and the help's route, its own pre-commit calling --git-hook, runs the gates; a directory holding a live pre-commit or commit-msg and a file that names ours between path boundaries keeps the key under either policy with that tool's hook first and the gates once, a relative key's receipt naming the worktrees it does not reach, one holding the file and neither hook live gives it up, an unchaining that cannot place its hooks moves neither key nor record, an earlier chain that closed a loop is removed and the recorded key restored while a record naming a third directory stays, a directory that took the key after the opt-in and names nothing is refused at 2 with nothing moved, and --force chains either with the gates still run once, its record marked forced where the directory names ours and left by a bare run; --project refuses a directory holding no registry at 2 with nothing placed, else writes the marker so the clone's commits run the project's battery, and the launcher refuses a commit at 2 under a marker naming no directory
set -uo pipefail
source "$(dirname "${BASH_SOURCE[0]}")/../../gate-sdk/lib/test-hermetic.sh"

HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd -P)"
# shellcheck source=../lib/gate.sh
source "$HERE/gate-sdk/lib/gate.sh"
PINNED="$GATE_SDK_NATIVE_BIN"
[[ -x "$PINNED" ]] || { echo "native-git-hooks.test: the gate binary $PINNED is absent — build it first"; exit 2; }
unset GATE_SDK_NATIVE_BIN GATE_SDK_GATES_DIR GATE_SDK_KIT_DIRS GATE_SDK_ROOT GATE_SDK_VERBOSE

SANDBOX="$(mktemp -d)"
trap 'rm -rf "$SANDBOX"' EXIT
sfx="$(gate_exe_suffix)"

fails=0
note() { echo "  FAIL [$1]: $2"; fails=$((fails + 1)); }
g() { git -C "$repo" -c user.email=t@example.invalid -c user.name=t "$@"; }

repo="$SANDBOX/repo"
bin_rel="native/target/release/checkwright-gates$sfx"
mkdir -p "$repo/gate-sdk" "$repo/scripts" "$repo/${bin_rel%/*}"
cp -R "$HERE/gate-sdk/bin" "$HERE/gate-sdk/lib" "$repo/gate-sdk/"
cp "$PINNED" "$repo/$bin_rel"
printf 'native/target/\n' >"$repo/.gitignore"
printf 'check-probe-word\n' >"$repo/scripts/gates.list"
cat >"$repo/scripts/check-probe-word.sh" <<'EOF'
#!/bin/sh
# graph: couples=*.txt dir=one valve=none tier=precommit
# spec: a-kit/SPEC.md §Words — no note carries the forbidden word
if grep -l FORBIDDEN ./*.txt 2>/dev/null; then
    echo "check-probe-word: a tracked note carries the forbidden word"
    exit 1
fi
echo "PROBE-WORD: clean"
EOF
chmod +x "$repo/scripts/check-probe-word.sh"
git -C "$repo" init -q -b main
g add -A
g commit -qm seed

hooks="$repo/.git/gate-hooks"

# 1. an absent binary refuses the opt-in at 2 and places nothing
mv "$repo/$bin_rel" "$SANDBOX/held"
out="$( cd "$repo" && "$SANDBOX/held" --install-hooks 2>&1 )"; rc=$?
[[ "$rc" -eq 3 ]] || note absent-install-status "want exit 3 with no binary at the knob's path, got $rc -- $out"
grep -qF "no gate binary at $bin_rel" <<<"$out" || note absent-install-text "the refusal does not name the path: $out"
[[ -e "$hooks" ]] && note absent-install-wrote "a refused opt-in left a hooks directory"
[[ -z "$(git -C "$repo" config --get core.hooksPath)" ]] || note absent-install-config "a refused opt-in set core.hooksPath"
mv "$SANDBOX/held" "$repo/$bin_rel"

# 2. the opt-in places both hooks under the common git directory and points the clone at them
out="$( cd "$repo" && "./$bin_rel" --install-hooks 2>&1 )"; rc=$?
[[ "$rc" -eq 0 ]] || note install-status "want exit 0 from --install-hooks, got $rc -- $out"
for h in pre-commit commit-msg; do
    [[ -x "$hooks/$h$sfx" ]] || note "placed-$h" "no executable $h$sfx in $hooks"
    grep -qxF "  $h$sfx" <<<"$out" || note "receipt-$h" "the receipt does not list $h$sfx: $out"
done
grep -qxF 'install-hooks: these hooks run in every worktree of this clone; a worktree with no registry commits with no gate run (gate-sdk/SPEC.md §git-hook)' <<<"$out" || note receipt-reach "the receipt does not state the clone-wide reach: $out"
path="$(git -C "$repo" config --get core.hooksPath)"
gate_path_rooted "$path" || note hooks-path-absolute "core.hooksPath is not absolute: $path"
[[ "$(cd "$path" 2>/dev/null && pwd -P)" == "$(cd "$hooks" && pwd -P)" ]] || note hooks-path "core.hooksPath names $path, not $hooks"
[[ -z "$(g status --porcelain)" ]] || note untracked "the opt-in changed the work tree: $(g status --porcelain)"

# 3. a clean commit lands through the native hook, the commit-msg hook silent with no member at its tier
printf 'a note\n' >"$repo/a.txt"
g add a.txt
out="$(g commit -m 'docs: a clean note' 2>&1)"; rc=$?
[[ "$rc" -eq 0 ]] || note clean-status "a clean commit was refused ($rc): $out"
grep -qF 'pre-commit: 1 gate(s) passed.' <<<"$out" || note clean-summary "the pre-commit summary line is missing: $out"
grep -qF 'commit-msg:' <<<"$out" && note msg-silent "the commit-msg hook printed with no member at its tier: $out"

# 4. a violating commit is refused with the gate's name
printf 'FORBIDDEN\n' >"$repo/b.txt"
g add b.txt
out="$(g commit -m 'docs: a bad note' 2>&1)"; rc=$?
[[ "$rc" -ne 0 ]] || note red-status "a violating commit landed: $out"
grep -qF 'pre-commit: check-probe-word failed (see above).' <<<"$out" || note red-name "the refusal does not name the gate: $out"
grep -qxF '    spec: a-kit/SPEC.md §Words — no note carries the forbidden word' <<<"$out" || note red-spec "the refusal does not print the member's declared invariant: $out"
out="$(GATE_SDK_SPEC_BASE_URL=https://example.invalid g commit -m 'docs: a bad note' 2>&1)"
grep -qxF '    spec: https://example.invalid/a-kit/SPEC#words — no note carries the forbidden word' <<<"$out" || note red-spec-address "the refusal does not print the published address: $out"
g reset -q -- b.txt
rm -f "$repo/b.txt"

# 5. a linked worktree runs the same hooks, its own binary at the knob's path
wt="$SANDBOX/wt"
g worktree add -q -b side "$wt" HEAD
mkdir -p "$wt/${bin_rel%/*}"
cp "$PINNED" "$wt/$bin_rel"
printf 'FORBIDDEN\n' >"$wt/c.txt"
git -C "$wt" add c.txt
out="$(git -C "$wt" -c user.email=t@example.invalid -c user.name=t commit -m 'docs: from a worktree' 2>&1)"; rc=$?
[[ "$rc" -ne 0 ]] || note worktree-status "a violating commit landed from a linked worktree: $out"
grep -qF 'pre-commit: check-probe-word failed (see above).' <<<"$out" || note worktree-name "the worktree's refusal does not name the gate: $out"
g worktree remove --force "$wt"

# 6. a registered commit-msg member is reached with no re-install
cat >"$repo/scripts/check-probe-msg.sh" <<'EOF'
#!/bin/sh
# graph: couples=* dir=one valve=none tier=commit-msg
if grep -q WIP "$1"; then
    echo "check-probe-msg: a WIP subject"
    exit 1
fi
echo "PROBE-MSG: clean"
EOF
chmod +x "$repo/scripts/check-probe-msg.sh"
printf 'check-probe-word\ncheck-probe-msg\n' >"$repo/scripts/gates.list"
g add -A
out="$(g commit -m 'WIP: a subject' 2>&1)"; rc=$?
[[ "$rc" -ne 0 ]] || note msg-red-status "a commit-msg member's red did not refuse the commit: $out"
grep -qF 'commit-msg: check-probe-msg failed (see above).' <<<"$out" || note msg-red-name "the refusal does not name the commit-msg gate: $out"
out="$(g commit -m 'chore: register a message gate' 2>&1)"; rc=$?
[[ "$rc" -eq 0 ]] || note msg-green-status "a clean message was refused ($rc): $out"
grep -qF 'commit-msg: 1 gate(s) passed.' <<<"$out" || note msg-green-summary "the commit-msg summary line is missing: $out"

# 7. a hook left behind by a replaced binary starts the binary now installed
cat >"$SANDBOX/stub" <<'EOF'
#!/bin/sh
echo "stub started: $*"
exit 7
EOF
chmod +x "$SANDBOX/stub"
mv "$repo/$bin_rel" "$SANDBOX/held"
cp "$SANDBOX/stub" "$repo/$bin_rel"
if [[ -z "$sfx" ]]; then
    out="$( cd "$repo" && "$hooks/commit-msg" some-file 2>&1 )"; rc=$?
    [[ "$rc" -eq 7 ]] || note stale-status "the placed hook did not return the installed binary's status, got $rc -- $out"
    grep -qxF 'stub started: --git-hook commit-msg some-file' <<<"$out" || note stale-argv "the placed hook did not start the installed binary on the arm with git's operands: $out"
fi

# 8. a binary that cannot be started refuses the commit, naming the path and both remedies
rm -f "$repo/$bin_rel"
printf 'another note\n' >"$repo/d.txt"
g add d.txt
out="$(g commit -m 'docs: with no binary' 2>&1)"; rc=$?
[[ "$rc" -ne 0 ]] || note absent-status "a commit landed with no gate binary to judge it: $out"
grep -qF "pre-commit: cannot start the gate binary at $bin_rel" <<<"$out" || note absent-path "the refusal does not name the resolved path: $out"
grep -qF 'help: place it: put a released gate binary at the path GATE_SDK_NATIVE_BIN names' <<<"$out" || note absent-remedy "with no lock and no crate the refusal does not name the placement: $out"
printf '{\n  "version": "9.8.7"\n}\n' >"$repo/checkwright.lock"
out="$(g commit -m 'docs: with no binary' 2>&1)"
grep -qF 'help: restore it: git checkout the path GATE_SDK_NATIVE_BIN names, or re-run init with CHECKWRIGHT_VERSION=9.8.7 set' <<<"$out" || note absent-restore "under a tracked lock the refusal does not name the restore: $out"
rm -f "$repo/checkwright.lock"
grep -qF 'git commit --no-verify' <<<"$out" || note absent-bypass "the refusal does not name the bypass: $out"
out="$(g commit --no-verify -m 'docs: with no binary' 2>&1)" || note absent-bypass-works "the bypass did not land the commit: $out"
mv "$SANDBOX/held" "$repo/$bin_rel"

# 9. a knob naming a hook's own name is refused at 2, since the launcher would start itself
out="$( cd "$repo" && GATE_SDK_NATIVE_BIN="$hooks/pre-commit$sfx" "$hooks/pre-commit$sfx" 2>&1 )"; rc=$?
[[ "$rc" -eq 2 ]] || note self-status "want exit 2 on a knob naming a hook's own name, got $rc -- $out"
grep -qF 'the launcher would start itself' <<<"$out" || note self-text "the refusal does not say why: $out"

# 10. a re-run replaces both hooks and leaves the same two
rm -f "$hooks/commit-msg$sfx" "$hooks/pre-commit$sfx"
printf 'stale\n' >"$hooks/pre-commit$sfx"
out="$( cd "$repo" && "./$bin_rel" --install-hooks 2>&1 )"; rc=$?
[[ "$rc" -eq 0 ]] || note rerun-status "want exit 0 from a re-run, got $rc -- $out"
for h in pre-commit commit-msg; do
    cmp -s "$hooks/$h$sfx" "$repo/$bin_rel" || note "rerun-$h" "a re-run did not replace $h$sfx with the binary"
done
[[ "$(find "$hooks" -type f ! -name chain | wc -l | tr -d ' ')" -eq 2 ]] || note rerun-count "a re-run left other than the two hooks beside the chain record: $(ls "$hooks")"

# 11. a failed core.hooksPath write refuses the opt-in at 2, ahead of the receipt
: >"$repo/.git/config.lock"
out="$( cd "$repo" && "./$bin_rel" --install-hooks 2>&1 )"; rc=$?
rm -f "$repo/.git/config.lock"
[[ "$rc" -eq 3 ]] || note unwired-status "want exit 3 when core.hooksPath cannot be written, got $rc -- $out"
grep -qF 'could not set core.hooksPath' <<<"$out" || note unwired-text "the refusal does not name the key: $out"
grep -qF 'Active hooks:' <<<"$out" && note unwired-receipt "a refused opt-in printed its receipt: $out"

# 13. a failed blame.ignoreRevsFile write is reported and moves no status; a key already holding two values fails that write alone
: >"$repo/.git-blame-ignore-revs"
git -C "$repo" config --add blame.ignoreRevsFile one
git -C "$repo" config --add blame.ignoreRevsFile two
out="$( cd "$repo" && "./$bin_rel" --install-hooks 2>&1 )"; rc=$?
git -C "$repo" config --unset-all blame.ignoreRevsFile
rm -f "$repo/.git-blame-ignore-revs"
[[ "$rc" -eq 0 ]] || note blame-status "want exit 0 when only blame.ignoreRevsFile cannot be written, got $rc -- $out"
grep -qF 'could not set blame.ignoreRevsFile' <<<"$out" || note blame-text "the failed write is not reported by key: $out"
grep -qF 'Active hooks:' <<<"$out" || note blame-receipt "the opt-in printed no receipt: $out"

# 12. a registered member that resolves and cannot be read refuses either hook at 2; a host that reads through the mode (an administrator, a filesystem with no mode bits) cannot build the case
printf 'subject\n' >"$SANDBOX/msg"
printf 'a staged note\n' >"$repo/e.txt"
g add e.txt
for pair in "commit-msg:check-probe-msg" "pre-commit:check-probe-word"; do
    hook="${pair%%:*}"; member="$repo/scripts/${pair##*:}.sh"
    chmod 000 "$member"
    if ! head -c 1 "$member" >/dev/null 2>&1; then
        if [[ "$hook" == commit-msg ]]; then
            out="$( cd "$repo" && "./$bin_rel" --git-hook commit-msg "$SANDBOX/msg" 2>&1 )"; rc=$?
        else
            out="$( cd "$repo" && "./$bin_rel" --git-hook pre-commit 2>&1 )"; rc=$?
        fi
        [[ "$rc" -eq 3 ]] || note "unreadable-$hook-status" "want exit 3 over an unreadable resolved member, got $rc -- $out"
        grep -qF "$hook: cannot read the declaration scripts/${pair##*:}.sh" <<<"$out" || note "unreadable-$hook-text" "the refusal does not name the declaration: $out"
    fi
    chmod 755 "$member"
done
g reset -q -- e.txt
rm -f "$repo/e.txt"

# 14. the launcher reads its one knob and judges no other line: a name no table holds refuses the installed build and not the hook, which starts the binary the same file names
if [[ -z "$sfx" ]]; then
    cat >"$SANDBOX/pass" <<'EOF'
#!/bin/sh
echo "stub started: $*"
exit 0
EOF
    chmod +x "$SANDBOX/pass"
    # spec: gate-sdk/SPEC.md §lib/test-hermetic.sh — these cases read the sandbox repository's own overlay, so its pin is lifted for them
    overlay_pin="$GATE_SDK_LOCAL_KNOB_FILE"
    unset GATE_SDK_LOCAL_KNOB_FILE
    printf 'GATE_SDK_MINTED_BY_A_LATER_BUILD = on\nGATE_SDK_NATIVE_BIN = %s\n' "$SANDBOX/pass" >"$repo/scripts/gate-sdk-config.local.knobs"
    printf 'a later note\n' >"$repo/f.txt"
    g add f.txt
    out="$( cd "$repo" && "./$bin_rel" --git-hook pre-commit 2>&1 )"; rc=$?
    [[ "$rc" -eq 2 ]] || note unknown-knob-build-status "want exit 2 from the installed build over a name its table lacks, got $rc -- $out"
    grep -qF 'GATE_SDK_MINTED_BY_A_LATER_BUILD is not a gate-sdk knob' <<<"$out" || note unknown-knob-build-text "the installed build does not name the unknown knob: $out"
    out="$(g commit -m 'docs: past a knob the launcher does not know' 2>&1)"; rc=$?
    [[ "$rc" -eq 0 ]] || note unknown-knob-launcher-status "the launcher refused a commit over a knob-file line that is not its own ($rc): $out"
    grep -qxF 'stub started: --git-hook pre-commit' <<<"$out" || note unknown-knob-launcher-start "the launcher did not start the binary the knob file names: $out"
    printf 'GATE_SDK_NATIVE_BIN[] = %s\n' "$SANDBOX/pass" >"$repo/scripts/gate-sdk-config.local.knobs"
    out="$( cd "$repo" && "$hooks/pre-commit" 2>&1 )"; rc=$?
    [[ "$rc" -eq 2 ]] || note bin-line-status "want exit 2 from the launcher over a line setting its knob as no scalar, got $rc -- $out"
    grep -qF 'scripts/gate-sdk-config.local.knobs:1: ' <<<"$out" || note bin-line-text "the refusal does not name the file and line: $out"
    rm -f "$repo/scripts/gate-sdk-config.local.knobs"
    export GATE_SDK_LOCAL_KNOB_FILE="$overlay_pin"
fi

# 15. --refresh re-places both hooks from a replaced binary and does nothing else; off the work-tree top it places nothing, and an absent binary refuses at 3
digest() { git hash-object --no-filters -- "$1"; }
stale_hooks() { for h in pre-commit commit-msg; do rm -f "$hooks/$h$sfx"; printf 'stale\n' >"$hooks/$h$sfx"; done; }
stale_hooks
cp "$repo/$bin_rel" "$SANDBOX/rebuilt"
mv -f "$SANDBOX/rebuilt" "$repo/$bin_rel"
out="$( cd "$repo/scripts" && "../$bin_rel" --install-hooks --refresh 2>&1 )"; rc=$?
[[ "$rc" -eq 0 && -z "$out" ]] || note refresh-subdir "want a silent exit 0 off the work-tree top, got $rc -- $out"
[[ "$(cat "$hooks/pre-commit$sfx")" == stale ]] || note refresh-subdir-placed "a refresh off the work-tree top re-placed a hook"
mv "$repo/$bin_rel" "$SANDBOX/held"
out="$( cd "$repo" && "$SANDBOX/held" --install-hooks --refresh 2>&1 )"; rc=$?
[[ "$rc" -eq 3 ]] || note refresh-absent-status "want exit 3 from a refresh with no binary at the knob's path, got $rc -- $out"
grep -qF "no gate binary at $bin_rel" <<<"$out" || note refresh-absent-text "the refusal does not name the path: $out"
mv "$SANDBOX/held" "$repo/$bin_rel"
before="$(git -C "$repo" config --list --local)"
out="$( cd "$repo" && "./$bin_rel" --install-hooks --refresh 2>&1 )"; rc=$?
[[ "$rc" -eq 0 ]] || note refresh-status "want exit 0 from --refresh in an opted-in clone, got $rc -- $out"
[[ "$out" == "install-hooks: refreshed $(git -C "$repo" config --get core.hooksPath)" ]] || note refresh-line "want the one refreshed line naming the hooks directory, got: $out"
for h in pre-commit commit-msg; do
    [[ "$(digest "$hooks/$h$sfx")" == "$(digest "$repo/$bin_rel")" ]] || note "refresh-$h" "a refresh left $h$sfx other than the replaced binary's bytes"
    [[ -x "$hooks/$h$sfx" ]] || note "refresh-exec-$h" "a refresh left $h$sfx not executable"
done
[[ "$(git -C "$repo" config --list --local)" == "$before" ]] || note refresh-config "a refresh changed the clone's git config"

# 15a. --refresh from a linked worktree re-places nothing, since the hooks are the clone's, and says so
g worktree add -q -b refresh-side "$wt" HEAD
mkdir -p "$wt/${bin_rel%/*}"
cp "$PINNED" "$wt/$bin_rel"
stale_hooks
out="$( cd "$wt" && "./$bin_rel" --install-hooks --refresh 2>&1 )"; rc=$?
[[ "$rc" -eq 0 ]] || note refresh-linked-status "want exit 0 from a refresh in a linked worktree, got $rc -- $out"
grep -qF "install-hooks: this linked worktree shares the clone's hooks, so they were left as placed" <<<"$out" || note refresh-linked-line "the refresh does not say the hooks were left: $out"
[[ "$(cat "$hooks/pre-commit$sfx")" == stale ]] || note refresh-linked-placed "a refresh in a linked worktree re-placed the clone's hook"
g worktree remove --force "$wt"

# 15b. a linked worktree is one wherever the common git directory stands, and a bare clone's worktrees, its leaf .git included, have no main checkout and re-place
for shape in separate bare; do
    tree="$SANDBOX/$shape-linked"
    case "$shape" in
        separate) g clone -q --separate-git-dir "$SANDBOX/separate.git" "$repo" "$SANDBOX/separate"; at="$SANDBOX/separate"; common="$SANDBOX/separate.git" ;;
        bare) mkdir "$SANDBOX/holder"; g clone -q --bare "$repo" "$SANDBOX/holder/.git"; at="$SANDBOX/holder/.git"; common="$at" ;;
    esac
    git -C "$at" worktree add -q --detach "$tree" HEAD
    mkdir -p "$tree/${bin_rel%/*}" "$common/gate-hooks"
    cp "$PINNED" "$tree/$bin_rel"
    git -C "$at" config core.hooksPath "$common/gate-hooks"
    printf 'stale\n' >"$common/gate-hooks/pre-commit$sfx"
    out="$( cd "$tree" && "./$bin_rel" --install-hooks --refresh 2>&1 )"; rc=$?
    [[ "$rc" -eq 0 ]] || note "refresh-$shape-status" "want exit 0, got $rc -- $out"
    case "$shape" in
        separate) want='run --install-hooks --refresh in the main checkout to re-place them'; left=stale ;;
        bare) want='install-hooks: refreshed '; left="" ;;
    esac
    grep -qF "$want" <<<"$out" || note "refresh-$shape-line" "want '$want', got: $out"
    [[ "$(head -c 5 "$common/gate-hooks/pre-commit$sfx" | tr -d '\0')" == stale ]] && held=stale || held=""
    [[ "$held" == "$left" ]] || note "refresh-$shape-placed" "the clone's hook was not left or re-placed as its layout asks"
done

# 16. --refresh never opts a clone in: with core.hooksPath unset it places nothing and leaves the key unset
git -C "$repo" config --unset core.hooksPath
rm -rf "$hooks"
out="$( cd "$repo" && "./$bin_rel" --install-hooks --refresh 2>&1 )"; rc=$?
[[ "$rc" -eq 0 && -z "$out" ]] || note refresh-unopted "want a silent exit 0 in a clone not opted in, got $rc -- $out"
[[ -e "$hooks" ]] && note refresh-unopted-placed "a refresh placed hooks in a clone not opted in"
[[ -z "$(git -C "$repo" config --get core.hooksPath)" ]] || note refresh-unopted-config "a refresh set core.hooksPath"
out="$( cd "$repo" && "./$bin_rel" --install-hooks --refresh extra 2>&1 )"; rc=$?
[[ "$rc" -eq 2 ]] || note refresh-operand "want exit 2 from --refresh with an operand, got $rc -- $out"

# 16a. --refresh reaches an opted-in clone whose core.hooksPath another tool took, its hooks starting the placed launchers: both hooks re-placed from a replaced binary, the key unchanged, and a second line naming the held key
( cd "$repo" && "./$bin_rel" --install-hooks >/dev/null 2>&1 ) || note held-optin "the opt-in before the held-key case failed"
placed="$(git -C "$repo" config --get core.hooksPath)"
manager="$SANDBOX/manager-hooks"
mkdir -p "$manager"
printf '#!/bin/sh\nexec "%s/pre-commit%s" "$@"\n' "$hooks" "$sfx" >"$manager/pre-commit"
chmod +x "$manager/pre-commit"
git -C "$repo" config core.hooksPath "$manager"
stale_hooks
cp "$repo/$bin_rel" "$SANDBOX/rebuilt"
mv -f "$SANDBOX/rebuilt" "$repo/$bin_rel"
out="$( cd "$repo" && "./$bin_rel" --install-hooks --refresh 2>&1 )"; rc=$?
[[ "$rc" -eq 0 ]] || note held-status "want exit 0 from --refresh under a held key, got $rc -- $out"
want="install-hooks: refreshed $placed
install-hooks: core.hooksPath names $manager, so these hooks run only where that directory's hooks start them"
[[ "$out" == "$want" ]] || note held-lines "want the refreshed line and the held-key line, got: $out"
for h in pre-commit commit-msg; do
    [[ "$(digest "$hooks/$h$sfx")" == "$(digest "$repo/$bin_rel")" ]] || note "held-$h" "a refresh under a held key left $h$sfx other than the replaced binary's bytes"
done
[[ "$(git -C "$repo" config --get core.hooksPath)" == "$manager" ]] || note held-key "a refresh moved the held core.hooksPath"
git -C "$repo" config --unset core.hooksPath
out="$( cd "$repo" && "./$bin_rel" --install-hooks --refresh 2>&1 )"; rc=$?
grep -qxF "install-hooks: core.hooksPath is unset, so these hooks run only where another tool's hooks start them" <<<"$out" || note held-unset-line "want the unset-key line under a served hook, got $rc -- $out"
[[ -z "$(git -C "$repo" config --get core.hooksPath)" ]] || note held-unset-config "a refresh set core.hooksPath"

# 17. a clone already running hooks keeps them, each ahead of the gates where they share a hook, and a failing prior hook refuses the commit with the gates unrun; its hooks are sh scripts, so a host with an executable suffix skips it
if [[ -z "$sfx" ]]; then
    chained="$SANDBOX/chained"
    mkdir -p "$chained/gate-sdk" "$chained/scripts" "$chained/${bin_rel%/*}"
    cp -R "$HERE/gate-sdk/bin" "$HERE/gate-sdk/lib" "$chained/gate-sdk/"
    cp "$PINNED" "$chained/$bin_rel"
    printf 'native/target/\n' >"$chained/.gitignore"
    printf 'check-probe-word\n' >"$chained/scripts/gates.list"
    cp "$repo/scripts/check-probe-word.sh" "$chained/scripts/"
    git -C "$chained" init -q -b main
    for h in pre-commit post-commit; do
        printf '#!/bin/sh\necho %s >>"$(git rev-parse --git-dir)/chain-runs"\n' "$h" >"$chained/.git/hooks/$h"
        chmod +x "$chained/.git/hooks/$h"
    done
    gc() { git -C "$chained" -c user.email=t@example.invalid -c user.name=t "$@"; }
    out="$( cd "$chained" && "./$bin_rel" --install-hooks 2>/dev/null )"; rc=$?
    [[ "$rc" -eq 0 ]] || note chain-install-status "want exit 0 from --install-hooks over live prior hooks, got $rc -- $out"
    grep -qE '^install-hooks: this clone ran hooks from .* \(post-commit, pre-commit\); each now runs from ' <<<"$out" || note chain-line "the opt-in's stdout does not name the chained hooks: $out"
    printf 'a note\n' >"$chained/a.txt"
    gc add -A
    out="$(gc commit -m 'docs: through the chain' 2>&1)"; rc=$?
    [[ "$rc" -eq 0 ]] || note chain-clean-status "a clean commit through the chain was refused ($rc): $out"
    grep -qF 'pre-commit: 1 gate(s) passed.' <<<"$out" || note chain-clean-summary "the gates did not run after the chained pre-commit: $out"
    [[ "$(cat "$chained/.git/chain-runs" 2>/dev/null)" == $'pre-commit\npost-commit' ]] || note chain-runs "want the prior pre-commit then post-commit to run, got: $(cat "$chained/.git/chain-runs" 2>/dev/null)"
    printf '#!/bin/sh\nexit 1\n' >"$chained/.git/hooks/pre-commit"
    printf 'another note\n' >"$chained/b.txt"
    gc add b.txt
    out="$(gc commit -m 'docs: past a failing prior hook' 2>&1)"; rc=$?
    [[ "$rc" -ne 0 ]] || note chain-red-status "a commit landed past a failing prior pre-commit: $out"
    { grep -qF 'the chained hook' <<<"$out" && grep -qF 'the gates did not run' <<<"$out"; } || note chain-red-text "the refusal does not name the chained hook: $out"
    grep -qF 'gate(s) passed.' <<<"$out" && note chain-red-gates "the gates ran past a failing prior hook: $out"
    gc reset -q -- b.txt
    rm -f "$chained/b.txt"

    # 18. a commit staging the registry's deletion is refused, the registry tracked at HEAD
    printf '#!/bin/sh\necho pre-commit >>"$(git rev-parse --git-dir)/chain-runs"\n' >"$chained/.git/hooks/pre-commit"
    wt2="$SANDBOX/wt-noreg"
    gc worktree add -q -b noreg "$wt2" HEAD
    gw() { git -C "$wt2" -c user.email=t@example.invalid -c user.name=t "$@"; }
    gw rm -q scripts/gates.list
    out="$(gw commit -m 'chore: drop the registry' 2>&1)"; rc=$?
    [[ "$rc" -ne 0 ]] || note deletion-status "a commit deleting the tracked registry landed: $out"
    grep -qF 'no gate ran' <<<"$out" && note deletion-note "a commit deleting the tracked registry read as no install: $out"
    gw commit -q --no-verify -m 'chore: drop the registry' || note deletion-setup "the bypass did not land the deletion"

    # 19. a linked worktree whose HEAD tracks no registry commits through the placed hooks with one note under pass, its chained prior pre-commit run first; under refuse the commit is refused past that hook, and an unknown value refuses here and in the installed checkout
    runs="$(cd "$wt2" && cd "$(git rev-parse --git-dir)" && pwd -P)/chain-runs"
    rm -f "$runs"
    printf 'a sibling note\n' >"$wt2/c.txt"
    gw add c.txt
    head_before="$(gw rev-parse HEAD)"
    out="$(GATE_SDK_HOOKS_NO_INSTALL=refuse gw commit -m 'docs: refused with no install' 2>&1)"; rc=$?
    [[ "$rc" -ne 0 ]] || note noreg-refuse-status "a commit in a worktree with no registry landed under refuse: $out"
    grep -qF 'pre-commit: no registry at scripts/gates.list in this worktree, and GATE_SDK_HOOKS_NO_INSTALL is refuse — the commit is refused' <<<"$out" || note noreg-refuse-line "the refusal line did not print: $out"
    grep -qF 'git commit --no-verify' <<<"$out" || note noreg-refuse-help "the refusal's help does not name the bypass: $out"
    [[ "$(cat "$runs" 2>/dev/null)" == pre-commit ]] || note noreg-refuse-chain "want the prior pre-commit alone to run, got: $(cat "$runs" 2>/dev/null)"
    [[ "$(gw rev-parse HEAD)" == "$head_before" ]] || note noreg-refuse-landed "a commit landed under refuse"
    rm -f "$runs"
    out="$(GATE_SDK_HOOKS_NO_INSTALL=pass gw commit -m 'docs: from a worktree with no install' 2>&1)"; rc=$?
    [[ "$rc" -eq 0 ]] || note noreg-status "a commit in a worktree with no registry was refused ($rc): $out"
    grep -qF 'pre-commit: no registry at scripts/gates.list in this worktree — no gate ran (the hooks serve every worktree of this clone)' <<<"$out" || note noreg-note "the commit did not print the no-install note: $out"
    grep -qF 'gate(s) passed.' <<<"$out" && note noreg-gates "the gates ran in a worktree with no registry: $out"
    [[ "$(cat "$runs" 2>/dev/null)" == $'pre-commit\npost-commit' ]] || note noreg-chain "want the prior pre-commit then post-commit to run, got: $(cat "$runs" 2>/dev/null)"
    printf 'another sibling note\n' >"$wt2/d.txt"
    gw add d.txt
    out="$(GATE_SDK_HOOKS_NO_INSTALL=refsue gw commit -m 'docs: an unknown value' 2>&1)"; rc=$?
    [[ "$rc" -ne 0 ]] || note noreg-value-status "a commit landed under an unknown no-install value: $out"
    grep -qF "GATE_SDK_HOOKS_NO_INSTALL must be pass|refuse (got 'refsue')" <<<"$out" || note noreg-value-text "the refusal does not name the knob: $out"

    # 19b. the clone's gate-sdk.hooksNoInstall key, set in the main checkout, refuses the linked worktree where no knob layer is set; a layer's pass or empty value answers first, a key valued pass lands with the note, and an unknown key value refuses naming the key and its origin command
    gc config gate-sdk.hooksNoInstall refuse
    head_before="$(gw rev-parse HEAD)"
    out="$(gw commit -m 'docs: refused by the clone key' 2>&1)"; rc=$?
    [[ "$rc" -ne 0 ]] || note key-refuse-status "a commit landed under the clone key refuse: $out"
    grep -qF 'pre-commit: no registry at scripts/gates.list in this worktree, and gate-sdk.hooksNoInstall is refuse — the commit is refused' <<<"$out" || note key-refuse-line "the refusal line does not name the key: $out"
    [[ "$(gw rev-parse HEAD)" == "$head_before" ]] || note key-refuse-landed "a commit landed under the clone key refuse"
    for layer in pass ''; do
        printf 'a note under %s\n' "${layer:-empty}" >"$wt2/k-${layer:-empty}.txt"
        gw add "k-${layer:-empty}.txt"
        out="$(GATE_SDK_HOOKS_NO_INSTALL="$layer" gw commit -m 'docs: the knob over the clone key' 2>&1)"; rc=$?
        [[ "$rc" -eq 0 ]] || note "key-layer-${layer:-empty}-status" "the knob valued '${layer}' did not override the clone key ($rc): $out"
        grep -qF 'no gate ran (the hooks serve every worktree of this clone)' <<<"$out" || note "key-layer-${layer:-empty}-note" "the knob valued '${layer}' did not print the no-install note: $out"
    done
    gc config gate-sdk.hooksNoInstall pass
    printf 'a pass key note\n' >"$wt2/k-key-pass.txt"
    gw add k-key-pass.txt
    out="$(gw commit -m 'docs: the clone key valued pass' 2>&1)"; rc=$?
    [[ "$rc" -eq 0 ]] || note key-pass-status "the clone key valued pass did not land the commit ($rc): $out"
    grep -qF 'no gate ran (the hooks serve every worktree of this clone)' <<<"$out" || note key-pass-note "the clone key valued pass did not print the no-install note: $out"
    gc config gate-sdk.hooksNoInstall refsue
    printf 'a mistyped key note\n' >"$wt2/k-typo.txt"
    gw add k-typo.txt
    out="$(gw commit -m 'docs: an unknown key value' 2>&1)"; rc=$?
    [[ "$rc" -ne 0 ]] || note key-value-status "a commit landed under an unknown key value: $out"
    grep -qF "gate-sdk.hooksNoInstall must be pass|refuse (got 'refsue')" <<<"$out" || note key-value-text "the refusal does not name the key: $out"
    grep -qF 'git config --show-origin --get gate-sdk.hooksNoInstall' <<<"$out" || note key-value-origin "the refusal does not name the origin command: $out"
    gc config gate-sdk.hooksNoInstall refuse
    gc worktree remove --force "$wt2"
    printf 'an installed note\n' >"$chained/e.txt"
    gc add e.txt
    out="$(GATE_SDK_HOOKS_NO_INSTALL=refsue gc commit -m 'docs: an unknown value, installed' 2>&1)"; rc=$?
    [[ "$rc" -ne 0 ]] || note installed-value-status "a commit landed in the installed checkout under an unknown no-install value: $out"
    grep -qF "GATE_SDK_HOOKS_NO_INSTALL must be pass|refuse (got 'refsue')" <<<"$out" || note installed-value-text "the arm's refusal does not name the knob: $out"
    grep -qF 'gate(s) passed.' <<<"$out" && note installed-value-gates "the gates ran under an unknown no-install value: $out"
    out="$(gc commit -m 'docs: the clone key in an installed checkout' 2>&1)"; rc=$?
    [[ "$rc" -eq 0 ]] || note key-installed-status "the clone key refuse refused an installed checkout ($rc): $out"
    grep -qF 'gate(s) passed.' <<<"$out" || note key-installed-gates "the gates did not run in an installed checkout under the clone key: $out"
    gc config --unset gate-sdk.hooksNoInstall

    # 20. under refuse a foreign core.hooksPath is refused with nothing placed, and its help's route — the managing directory's own pre-commit calling --git-hook — runs the gates with the key left pointing at it
    routed="$SANDBOX/routed"
    mkdir -p "$routed/gate-sdk" "$routed/scripts" "$routed/${bin_rel%/*}" "$routed/managed"
    cp -R "$HERE/gate-sdk/bin" "$HERE/gate-sdk/lib" "$routed/gate-sdk/"
    cp "$PINNED" "$routed/$bin_rel"
    printf 'native/target/\n' >"$routed/.gitignore"
    printf 'check-probe-word\n' >"$routed/scripts/gates.list"
    cp "$repo/scripts/check-probe-word.sh" "$routed/scripts/"
    git -C "$routed" init -q -b main
    git -C "$routed" config core.hooksPath managed
    printf '#!/bin/sh\nexec ./%s --git-hook pre-commit\n' "$bin_rel" >"$routed/managed/pre-commit"
    chmod +x "$routed/managed/pre-commit"
    gr() { git -C "$routed" -c user.email=t@example.invalid -c user.name=t "$@"; }
    out="$( cd "$routed" && GATE_SDK_HOOKS_FOREIGN_PATH=refuse "./$bin_rel" --install-hooks 2>&1 )"; rc=$?
    [[ "$rc" -eq 2 ]] || note route-refusal-status "want exit 2 from --install-hooks over a foreign core.hooksPath under refuse, got $rc -- $out"
    grep -qF -- '--git-hook pre-commit' <<<"$out" || note route-refusal-help "the refusal's help does not name the --git-hook route: $out"
    [[ ! -e "$routed/.git/gate-hooks" ]] || note route-refusal-placed "a refused opt-in placed the hooks directory"
    [[ "$(git -C "$routed" config --get core.hooksPath)" == managed ]] || note route-refusal-key "a refused opt-in moved core.hooksPath"
    printf 'a note\n' >"$routed/a.txt"
    gr add -A
    out="$(gr commit -m 'docs: through the managed hook' 2>&1)"; rc=$?
    [[ "$rc" -eq 0 ]] || note route-status "a clean commit through the managed hook was refused ($rc): $out"
    grep -qF 'pre-commit: 1 gate(s) passed.' <<<"$out" || note route-gates "the managed hook's --git-hook call did not run the gates: $out"
    [[ "$(git -C "$routed" config --get core.hooksPath)" == managed ]] || note route-key "core.hooksPath no longer names the managed directory"

    # 21. another tool's directory that starts ours through a data file beside its dispatchers keeps the key: that tool's hook runs first, the gates once, and a re-run moves nothing; each commit and push is bounded twice, by the dispatcher refusing past a run count and by a killed process group, so a loop fails and never hangs
    bounded() {
        local log="$SANDBOX/bounded.log" pid n=0 st
        set -m
        "$@" >"$log" 2>&1 </dev/null &
        pid=$!
        set +m
        while kill -0 "$pid" 2>/dev/null; do
            n=$((n + 1))
            if [[ "$n" -gt 300 ]]; then
                kill -KILL -- "-$pid" 2>/dev/null
                wait "$pid" 2>/dev/null
                cat "$log"
                echo "bounded: killed after 60 seconds"
                return 124
            fi
            sleep 0.2
        done
        wait "$pid"
        st=$?
        cat "$log"
        return "$st"
    }
    gl() { git -C "$loop" -c user.email=t@example.invalid -c user.name=t "$@"; }
    clone_for_loop() {
        loop="$SANDBOX/$1"
        lhooks="$loop/.git/gate-hooks"
        runs="$loop/.git/runs"
        git clone -q "$SANDBOX/loop-seed" "$loop"
        mkdir -p "$loop/${bin_rel%/*}"
        cp "$PINNED" "$loop/$bin_rel"
    }
    opt_in() { ( cd "$loop" && "./$bin_rel" --install-hooks "$@" 2>&1 ); }
    key() { git -C "$loop" config --get core.hooksPath; }
    # dispatchers <dir> <tag> [next-line]: every hook of <dir> logs "<tag> <hook>" and then starts the same hook of the directory the next-line resolves
    dispatchers() {
        local h
        mkdir -p "$1"
        for h in pre-commit commit-msg pre-push; do
            cat >"$1/$h" <<EOF
#!/bin/sh
here="\$(cd "\$(dirname "\$0")" && pwd)"
common="\$(cd "\$(git rev-parse --git-common-dir)" && pwd)"
echo "$2 $h" >>"\$common/runs"
[ "\$(grep -c . "\$common/runs")" -le 20 ] || { echo "dispatcher: a loop"; exit 9; }
${3:-exit 0}
[ -x "\$next/$h" ] || exit 0
exec "\$next/$h" "\$@"
EOF
            chmod +x "$1/$h"
        done
    }
    through_file='next="$(cat "$here/downstream")"'
    commit_once() {
        rm -f "$runs"
        printf '%s\n' "$1" >"$loop/$1.txt"
        gl add "$1.txt"
        out="$(bounded gl commit -m "docs: $1")"; rc=$?
        [[ "$rc" -eq 0 ]] || note "$1-commit" "the commit was refused ($rc): $out"
        [[ "$(grep -cF 'gate(s) passed.' <<<"$out")" -eq 1 ]] || note "$1-gates" "want the gates to run once: $out"
        [[ "$(cat "$runs" 2>/dev/null)" == "$2" ]] || note "$1-runs" "want the other tool's hooks '$2', got: $(cat "$runs" 2>/dev/null)"
    }
    push_once() {
        rm -f "$runs"
        out="$(bounded gl push -q origin HEAD:refs/heads/"$1")"; rc=$?
        [[ "$rc" -eq 0 ]] || note "$1-push" "the push was refused ($rc): $out"
        [[ "$(cat "$runs" 2>/dev/null)" == "$2" ]] || note "$1-push-runs" "want the other tool's pre-push '$2', got: $(cat "$runs" 2>/dev/null)"
    }
    again='started again while the hook it chained, '
    theirs_once=$'theirs pre-commit\ntheirs commit-msg'

    seed="$SANDBOX/loop-seed"
    mkdir -p "$seed/gate-sdk" "$seed/scripts"
    cp -R "$HERE/gate-sdk/bin" "$HERE/gate-sdk/lib" "$seed/gate-sdk/"
    printf 'native/target/\n' >"$seed/.gitignore"
    printf 'check-probe-word\n' >"$seed/scripts/gates.list"
    cp "$repo/scripts/check-probe-word.sh" "$seed/scripts/"
    printf 'a note\n' >"$seed/a.txt"
    git -C "$seed" init -q -b main
    git -C "$seed" add -A
    git -C "$seed" -c user.email=t@example.invalid -c user.name=t commit -qm seed

    clone_for_loop loop-kept
    opt_in >/dev/null || note kept-first "the opt-in ahead of the other tool failed"
    dispatchers "$loop/.git/managed" theirs "$through_file"
    printf '%s\n' "$lhooks" >"$loop/.git/managed/downstream"
    gl config core.hooksPath "$loop/.git/managed"
    before="$(digest "$lhooks/chain")"
    for pass in first re-run; do
        out="$(opt_in)"; rc=$?
        [[ "$rc" -eq 0 ]] || note "kept-$pass-status" "want exit 0 over a directory that starts ours, got $rc -- $out"
        grep -qE '^install-hooks: core\.hooksPath stays at .*/managed, whose downstream names .*/gate-hooks; git starts that directory.s hooks first' <<<"$out" || note "kept-$pass-line" "the receipt does not say the key stays: $out"
        [[ "$(key)" == "$loop/.git/managed" ]] || note "kept-$pass-key" "the opt-in moved core.hooksPath to $(key)"
        [[ "$(digest "$lhooks/chain")" == "$before" && ! -e "$lhooks/pre-push" ]] || note "kept-$pass-files" "the opt-in chained: $(ls "$lhooks")"
        grep -qF 'still run behind ours' <<<"$out" && note "kept-$pass-idle" "the receipt names a chained directory that holds no hook: $out"
    done
    out="$( cd "$loop" && GATE_SDK_HOOKS_FOREIGN_PATH=refuse "./$bin_rel" --install-hooks 2>&1 )"; rc=$?
    [[ "$rc" -eq 0 && "$(key)" == "$loop/.git/managed" ]] || note kept-refuse "want the key kept at exit 0 under refuse, got $rc -- $out"
    commit_once kept "$theirs_once"
    grep -qF "$again" <<<"$out" && note kept-marker "the marker spoke where nothing is chained: $out"
    push_once kept 'theirs pre-push'

    # 22. a clone already looped: the marker alone ends each round with the gates run once, and the opt-in then restores the key and removes the chain
    ln "$lhooks/pre-commit" "$lhooks/pre-push"
    printf 'dir=%s\nrestore=%s\n' "$loop/.git/managed" "$loop/.git/managed" >"$lhooks/chain"
    gl config core.hooksPath "$lhooks"
    commit_once looped "$theirs_once"
    [[ "$(grep -cF "pre-commit: $again$loop/.git/managed/pre-commit, was running — no gate ran from this start; if that hook ran a git command of its own, such as a commit, there is nothing to undo; if it starts this hook itself, run --install-hooks to unchain it" <<<"$out")" -eq 1 ]] || note looped-line "the stopped start did not name the hook once: $out"
    push_once looped 'theirs pre-push'
    grep -qF "pre-push: $again" <<<"$out" || note looped-push-line "the stopped pre-push did not say so: $out"
    out="$(opt_in)"; rc=$?
    [[ "$rc" -eq 0 ]] || note unchain-status "want exit 0 from the opt-in over a looped clone, got $rc -- $out"
    grep -qF '; the earlier chain was removed' <<<"$out" || note unchain-line "the receipt does not say the chain went: $out"
    [[ "$(key)" == "$loop/.git/managed" ]] || note unchain-key "the recorded core.hooksPath was not restored, got $(key)"
    [[ ! -e "$lhooks/chain" && ! -e "$lhooks/pre-push" ]] || note unchain-files "the chain was left: $(ls "$lhooks")"
    commit_once unchained "$theirs_once"
    grep -qF "$again" <<<"$out" && note unchain-marker "the clone still loops after the opt-in: $out"

    # 23. --force bypasses the reading and the record says so: the marker alone bounds the loop, and a bare run leaves the record and the key
    out="$(opt_in --force)"; rc=$?
    [[ "$rc" -eq 0 && "$(key)" == "$(cd "$lhooks" && pwd -P)" ]] || note forced-status "want --force to chain at exit 0, got $rc, key $(key) -- $out"
    grep -qxF 'forced=yes' "$lhooks/chain" || note forced-record "the record does not say it was forced: $(cat "$lhooks/chain")"
    commit_once forced "$theirs_once"
    grep -qF "pre-commit: $again" <<<"$out" || note forced-line "the stopped start did not say so: $out"
    before="$(digest "$lhooks/chain")"
    out="$(opt_in)"; rc=$?
    [[ "$rc" -eq 0 && "$(digest "$lhooks/chain")" == "$before" && "$(key)" == "$(cd "$lhooks" && pwd -P)" ]] || note forced-kept "a bare run moved a forced chain ($rc): $out"
    push_once forced 'theirs pre-push'

    # 24. a directory that took the key after the opt-in, whose pointer no reading sees, is refused with nothing moved, and --force chains it with the marker ending the loop
    clone_for_loop loop-later
    opt_in >/dev/null || note later-first "the opt-in ahead of the other tool failed"
    dispatchers "$loop/.git/managed" theirs 'next="$common/gate""-hooks"'
    gl config core.hooksPath "$loop/.git/managed"
    before="$(digest "$lhooks/chain")"
    out="$(opt_in)"; rc=$?
    [[ "$rc" -eq 2 ]] || note later-status "want exit 2 over a directory no record names, got $rc -- $out"
    { grep -qF 'after these hooks were placed' <<<"$out" && grep -qF -- '--git-hook pre-commit' <<<"$out" && grep -qF -- '--force' <<<"$out"; } || note later-text "the refusal does not name the cause and both routes: $out"
    [[ "$(key)" == "$loop/.git/managed" && "$(digest "$lhooks/chain")" == "$before" && ! -e "$lhooks/pre-push" ]] || note later-moved "a refused run moved the clone: $(ls "$lhooks")"
    out="$( cd "$loop" && GATE_SDK_HOOKS_FOREIGN_PATH=refuse "./$bin_rel" --install-hooks 2>&1 )"; rc=$?
    [[ "$rc" -eq 2 ]] && grep -qF 'GATE_SDK_HOOKS_FOREIGN_PATH=refuse' <<<"$out" || note later-both "want the foreign-path refusal where both apply, got $rc -- $out"
    opt_in --force >/dev/null || note later-force "--force did not chain the directory"
    grep -qF 'forced=' "$lhooks/chain" && note later-force-record "a directory naming nothing of ours was recorded as forced over a pointer"
    commit_once later "$theirs_once"
    grep -qF "pre-commit: $again" <<<"$out" || note later-line "the stopped start did not say so: $out"

    # 25. a record naming a third directory stays where the key is kept: the pointing tool first, then that directory's hooks and the gates, each once
    clone_for_loop loop-third
    dispatchers "$loop/.git/third" third
    gl config core.hooksPath "$loop/.git/third"
    opt_in >/dev/null || note third-first "the opt-in over the first tool failed"
    dispatchers "$loop/.git/managed" theirs "$through_file"
    printf '%s\n' "$lhooks" >"$loop/.git/managed/downstream"
    gl config core.hooksPath "$loop/.git/managed"
    out="$(opt_in)"; rc=$?
    [[ "$rc" -eq 0 && "$(key)" == "$loop/.git/managed" ]] || note third-status "want the key kept at exit 0, got $rc, key $(key) -- $out"
    grep -qE '; the hooks of .*/third still run behind ours$' <<<"$out" || note third-line "the receipt does not name the directory still chained: $out"
    commit_once third $'theirs pre-commit\nthird pre-commit\ntheirs commit-msg\nthird commit-msg'
    push_once third $'theirs pre-push\nthird pre-push'

    # 26. git's default directory starting ours is kept with the key unset, its hooks first and the gates once
    clone_for_loop loop-default
    dispatchers "$loop/.git/hooks" theirs "$through_file"
    printf '%s\n' "$lhooks" >"$loop/.git/hooks/downstream"
    out="$(opt_in)"; rc=$?
    [[ "$rc" -eq 0 && -z "$(key)" ]] || note default-status "want the key left unset at exit 0, got $rc, key $(key) -- $out"
    grep -qF "install-hooks: git's default directory stays at " <<<"$out" || note default-line "the receipt does not name git's default directory: $out"
    commit_once default "$theirs_once"

    # 27. a directory holding only a data file that names ours can start nothing, so it gives up the key, on a re-run too, and a commit runs our hooks once; once it gains hooks that start ours the marker ends the loop and a re-run unchains it
    clone_for_loop loop-quiet
    mkdir -p "$loop/.git/managed"
    printf '%s\n' "$lhooks" >"$loop/.git/managed/downstream"
    gl config core.hooksPath "$loop/.git/managed"
    for pass in first re-run; do
        out="$(opt_in)"; rc=$?
        [[ "$rc" -eq 0 && "$(key)" == "$(cd "$lhooks" && pwd -P)" ]] || note "quiet-$pass" "want the key taken at exit 0 from a directory with no live hook, got $rc, key $(key) -- $out"
        grep -qF 'core.hooksPath stays at' <<<"$out" && note "quiet-$pass-line" "the receipt says the key stays: $out"
        commit_once "quiet-$pass" ""
    done
    dispatchers "$loop/.git/managed" theirs "$through_file"
    commit_once quiet-gained "$theirs_once"
    grep -qF "pre-commit: $again" <<<"$out" || note quiet-gained-line "the stopped start did not say so: $out"
    out="$(opt_in)"; rc=$?
    [[ "$rc" -eq 0 && "$(key)" == "$loop/.git/managed" && ! -e "$lhooks/chain" ]] || note quiet-unchained "want the gained loop unchained at exit 0, got $rc, key $(key) -- $out"
    commit_once quiet-unchained "$theirs_once"

    # 28. a kept key that is relative: the receipt shows it as configured and claims no worktree, and a linked worktree without that directory commits with no hook run
    clone_for_loop loop-relative
    dispatchers "$loop/managed" theirs "$through_file"
    rm "$loop/managed/commit-msg"
    printf '%s\n' "$lhooks" >"$loop/managed/downstream"
    gl config core.hooksPath managed
    out="$(opt_in)"; rc=$?
    [[ "$rc" -eq 0 && "$(key)" == managed ]] || note relative-status "want the relative key kept at exit 0, got $rc, key $(key) -- $out"
    grep -qF 'core.hooksPath stays at managed, whose downstream names ' <<<"$out" || note relative-line "the receipt does not show the key as configured: $out"
    grep -qF '; it holds no live commit-msg, so no commit-msg gate runs' <<<"$out" || note relative-idle "the receipt does not name the hook that will not run: $out"
    grep -qF 'core.hooksPath is relative, so a worktree without managed runs no hooks, the gates included' <<<"$out" || note relative-gap "the receipt does not name the worktree gap: $out"
    grep -qF 'every worktree of this clone' <<<"$out" && note relative-claim "the receipt claims every worktree: $out"
    commit_once relative 'theirs pre-commit'
    gl worktree add -q --detach "$SANDBOX/loop-relative-linked"
    printf 'b\n' >"$SANDBOX/loop-relative-linked/b.txt"
    git -C "$SANDBOX/loop-relative-linked" add b.txt
    out="$(bounded git -C "$SANDBOX/loop-relative-linked" -c user.email=t@example.invalid -c user.name=t commit -m 'docs: linked')"; rc=$?
    [[ "$rc" -eq 0 ]] && ! grep -qF 'gate(s) passed.' <<<"$out" || note relative-linked "the limit the receipt states has gone: $rc -- $out"

    # 29. an unchaining whose placement fails moves neither the key nor the record, so the other tool's hooks still run once, and a re-run finishes it; a host that writes past the mode cannot build the case
    clone_for_loop loop-half
    dispatchers "$loop/.git/managed" theirs "$through_file"
    gl config core.hooksPath "$loop/.git/managed"
    opt_in >/dev/null || note half-first "the opt-in over the other tool failed"
    printf '%s\n' "$lhooks" >"$loop/.git/managed/downstream"
    chmod a-w "$lhooks"
    if ! ( : >"$lhooks/probe" ) 2>/dev/null; then
        before="$(digest "$lhooks/chain")"
        out="$(opt_in)"; rc=$?
        [[ "$rc" -eq 3 && "$(key)" == "$(cd "$lhooks" && pwd -P)" && "$(digest "$lhooks/chain")" == "$before" ]] || note half-status "want exit 3 with the key and the record unmoved, got $rc, key $(key) -- $out"
        commit_once half "$theirs_once"
    fi
    chmod u+w "$lhooks"
    rm -f "$lhooks/probe"
    out="$(opt_in)"; rc=$?
    [[ "$rc" -eq 0 && "$(key)" == "$loop/.git/managed" && ! -e "$lhooks/chain" && ! -e "$lhooks/pre-push" ]] || note half-finished "want the re-run to finish the unchaining, got $rc, key $(key) -- $out"
    commit_once half-finished "$theirs_once"

    # 30. a directory that names a longer path ending in ours, and one that names ours with a post-checkout alone live, keep no key: each is chained and a commit runs the gates once
    clone_for_loop loop-prefix
    dispatchers "$loop/.git/managed" theirs
    printf '/srv%s\n' "$lhooks" >"$loop/.git/managed/downstream"
    gl config core.hooksPath "$loop/.git/managed"
    out="$(opt_in)"; rc=$?
    [[ "$rc" -eq 0 && "$(key)" == "$(cd "$lhooks" && pwd -P)" ]] || note prefix-status "want a directory naming another path chained, got $rc, key $(key) -- $out"
    commit_once prefix "$theirs_once"
    clone_for_loop loop-unserved
    dispatchers "$loop/.git/managed" theirs "$through_file"
    mv "$loop/.git/managed/pre-push" "$loop/.git/managed/post-checkout"
    rm "$loop/.git/managed/pre-commit" "$loop/.git/managed/commit-msg"
    printf '%s\n' "$lhooks" >"$loop/.git/managed/downstream"
    gl config core.hooksPath "$loop/.git/managed"
    for pass in first re-run; do
        out="$(opt_in)"; rc=$?
        [[ "$rc" -eq 0 && "$(key)" == "$(cd "$lhooks" && pwd -P)" && -e "$lhooks/post-checkout" ]] || note "unserved-$pass" "want the key taken from a directory with no served hook live, got $rc, key $(key) -- $out"
        commit_once "unserved-$pass" ""
    done

    # 31. a key moved from a chained directory to one with no live hook takes the key and keeps the record, so the chained tool's hooks still run once
    clone_for_loop loop-moved
    dispatchers "$loop/.git/managed" theirs
    gl config core.hooksPath "$loop/.git/managed"
    opt_in >/dev/null || note moved-first "the opt-in over the other tool failed"
    before="$(digest "$lhooks/chain")"
    mkdir "$loop/.git/quiet"
    gl config core.hooksPath "$loop/.git/quiet"
    out="$(opt_in)"; rc=$?
    [[ "$rc" -eq 0 && "$(key)" == "$(cd "$lhooks" && pwd -P)" && "$(digest "$lhooks/chain")" == "$before" ]] || note moved-status "want the key taken and the record kept at exit 0, got $rc, key $(key) -- $out"
    grep -qE '^install-hooks: the hooks of .*/managed \(.*\), chained earlier, still run from ' <<<"$out" || note moved-line "the receipt does not name the tool still chained: $out"
    commit_once moved "$theirs_once"

    # 32. an opt-in from a linked worktree lacking a relative key's directory chains the main checkout's
    clone_for_loop loop-linked-relative
    dispatchers "$loop/managed" theirs
    gl config core.hooksPath managed
    gl worktree add -q --detach "$SANDBOX/loop-linked-from"
    mkdir -p "$SANDBOX/loop-linked-from/${bin_rel%/*}"
    cp "$PINNED" "$SANDBOX/loop-linked-from/$bin_rel"
    out="$( cd "$SANDBOX/loop-linked-from" && "./$bin_rel" --install-hooks 2>&1 )"; rc=$?
    [[ "$rc" -eq 0 && "$(key)" == "$(cd "$lhooks" && pwd -P)" ]] || note linked-from-status "want the key taken at exit 0, got $rc, key $(key) -- $out"
    grep -qE '^install-hooks: this clone ran hooks from .*/managed ' <<<"$out" || note linked-from-line "the receipt does not name the main checkout's hooks: $out"
    commit_once linked-from "$theirs_once"

    # 33. a worktree-scope key answers ahead of the one written, so the opt-in there fails with no receipt
    clone_for_loop loop-scoped
    gl config extensions.worktreeConfig true
    mkdir "$loop/.git/other"
    gl config --worktree core.hooksPath "$loop/.git/other"
    out="$(opt_in)"; rc=$?
    [[ "$rc" -eq 3 ]] || note scoped-status "want exit 3 under a worktree-scope key, got $rc -- $out"
    grep -qF "core.hooksPath still reads '$loop/.git/other'" <<<"$out" || note scoped-line "the failure does not name the value: $out"
    grep -qF 'Active hooks:' <<<"$out" && note scoped-receipt "a key that did not take printed the receipt: $out"
    gl config --worktree --unset core.hooksPath
    opt_in >/dev/null || note scoped-cleared "the opt-in failed with the scope cleared"
    commit_once scoped ""
fi

# 34. --install-hooks --project serves a work clone from a project elsewhere: a directory holding no registry refuses at 2 with nothing placed; a relative GATE_SDK_NATIVE_BIN refuses at 3 naming the absolute path the project owes; a placed clone's commits run the project's battery over the clone's own files, the binary named absolute; a marker naming no directory refuses the commit at 2
work="$SANDBOX/work"
git init -q -b main "$work"
gk() { env GATE_SDK_NATIVE_BIN="$repo/$bin_rel" git -C "$work" -c user.email=t@example.invalid -c user.name=t "$@"; }
out="$( cd "$work" && env GATE_SDK_NATIVE_BIN="$repo/$bin_rel" "$repo/$bin_rel" --install-hooks --project "$SANDBOX" 2>&1 )"; rc=$?
[[ "$rc" -eq 2 ]] || note project-bare-status "want exit 2 for a project holding no registry, got $rc -- $out"
grep -qF 'which holds no registry' <<<"$out" || note project-bare-text "the refusal does not name the missing registry: $out"
[[ -e "$work/.git/gate-hooks" || -e "$work/.git/gate-project" ]] && note project-bare-wrote "a refused opt-in placed hooks or a marker"
out="$( cd "$work" && env GATE_SDK_NATIVE_BIN="$bin_rel" "$repo/$bin_rel" --install-hooks --project "$repo" 2>&1 )"; rc=$?
[[ "$rc" -eq 3 ]] || note project-relative-status "want exit 3 for a relative binary path under --project, got $rc -- $out"
grep -qF "set it to the binary's absolute path in the project's gate-sdk knob file" <<<"$out" || note project-relative-text "the refusal does not name the absolute path the project owes: $out"
[[ -e "$work/.git/gate-hooks" || -e "$work/.git/gate-project" ]] && note project-relative-wrote "a refused opt-in placed hooks or a marker"
out="$( cd "$work" && env GATE_SDK_NATIVE_BIN="$repo/$bin_rel" "$repo/$bin_rel" --install-hooks --project "$repo" 2>&1 )"; rc=$?
[[ "$rc" -eq 0 ]] || note project-status "want exit 0 from --install-hooks --project, got $rc -- $out"
[[ -s "$work/.git/gate-project" ]] || note project-marker "no marker beside the hooks directory"
grep -qF 'then:  delete the marker' <<<"$out" || note project-receipt "the receipt does not name the marker: $out"
printf 'FORBIDDEN\n' >"$work/x.txt"
gk add x.txt
out="$(gk commit -m 'docs: a bad note' 2>&1)"; rc=$?
[[ "$rc" -ne 0 ]] || note project-red-status "a violating commit in the work clone landed: $out"
grep -qF 'pre-commit: check-probe-word failed (see above).' <<<"$out" || note project-red-name "the refusal does not name the project's gate: $out"
printf 'a note\n' >"$work/x.txt"
gk add x.txt
out="$(gk commit -m 'docs: a clean note' 2>&1)"; rc=$?
[[ "$rc" -eq 0 ]] || note project-clean-status "a clean commit in the work clone was refused ($rc): $out"
grep -qF 'pre-commit: 1 gate(s) passed.' <<<"$out" || note project-clean-summary "the project's battery did not run: $out"
printf '%s\n' "$SANDBOX/gone" >"$work/.git/gate-project"
printf 'another note\n' >"$work/y.txt"
gk add y.txt
out="$(gk commit -m 'docs: past a stale marker' 2>&1)"; rc=$?
[[ "$rc" -ne 0 ]] || note project-stale-status "a commit under a marker naming no directory landed: $out"
grep -qF 'the hook could not run' <<<"$out" || note project-stale-text "the refusal does not say the hook could not run: $out"

[[ "$fails" -eq 0 ]] || { echo "native-git-hooks.test: $fails assertion(s) failed"; exit 1; }
echo "native-git-hooks.test: clean (--install-hooks places both hooks untracked under the common git directory, absolute in core.hooksPath, refusing with nothing placed when the binary is absent; git starts the placed binary as each hook with no interpreter: a clean commit lands on the summary line, a red member refuses by gate name from the main checkout and from a linked worktree, the commit-msg hook is silent until a member registers at its tier and reaches one with no re-install; a hook outliving a replaced binary starts the installed one, an unstartable binary refuses naming the path and both remedies, a knob naming a hook is refused at 2, a re-run replaces both, a knob-file line naming a knob the launcher does not know is left to the installed build, --refresh re-places an opted-in clone's hooks and nothing else, and a held-key clone's with a line naming the key, a failed core.hooksPath write refuses at 3 with no receipt, a failed blame.ignoreRevsFile write is reported at exit 0, an unreadable resolved member refuses either hook at 3, and a clone already running hooks keeps them, a prior pre-commit ahead of the gates and a prior post-commit through its forwarding hook, a failing prior hook refusing the commit with the gates unrun; a linked worktree whose HEAD tracks no registry commits with one note after its prior hook under pass and is refused past it under refuse, an unknown value refusing there and in the installed checkout, the clone's gate-sdk.hooksNoInstall key refusing such a worktree where no knob layer is set, a pass or empty knob answering first, a key valued pass landing with the note and an unknown key value refused naming its origin command, the key leaving an installed checkout gated, and a staged deletion of a tracked registry is refused; under refuse a foreign core.hooksPath is refused with nothing placed while a managed pre-commit calling --git-hook runs the gates; a directory whose data file names ours keeps the key, its pre-commit and pre-push first and the gates once, one with that file and no live hook, a post-checkout alone or a longer path gives the key up and the gates run once, a relative key's receipt names the worktrees without its directory, an unchaining that cannot place its hooks moves nothing, a looped clone ends each round with the gates run once and is unchained by the opt-in, a forced chain is recorded as forced and left by a bare run, a later directory naming nothing is refused with nothing moved, a record naming a third directory stays, a key moved to a directory with no live hook keeps the record of the tool chained before, an opt-in from a linked worktree chains the directory a relative key names in the main checkout, a worktree-scope key answering ahead of the written one fails the opt-in with no receipt, and --install-hooks --project refuses a directory holding no registry and a relative binary path, runs the project's battery over a work clone's commits, and refuses a commit under a marker naming no directory)"
exit 0
