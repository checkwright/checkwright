#!/usr/bin/env bash
# spec: canon-kit/SPEC.md §The shared spec adapters — the two-tree amendment walk under every arrangement
# of the queue's repository and the subject tree: which gate reads which tree, and the two reads that
# reconcile an amendment against files, §check-amendment-retired-spelling's and
# §check-spec-embedded-source's, over both.
#
# Run by the --run-gate-tests arm (any <tests-dir>/*.test.sh; must exit 0).
set -uo pipefail
source "$(dirname "${BASH_SOURCE[0]}")/../../gate-sdk/lib/test-hermetic.sh"

DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
SANDBOX="$(mktemp -d)"
trap 'chmod -R u+rwX "$SANDBOX" 2>/dev/null; rm -rf "$SANDBOX"' EXIT

fails=0
gitc() { git -c user.name=t -c user.email=t@e.test -c commit.gpgsign=false -c protocol.file.allow=always "$@"; }

source_body() { printf '%s\n' '#!/usr/bin/env bash' 'set -euo pipefail' 'alpha_one="first line of widget logic"' \
    'beta_two="second line of widget logic"' 'gamma_three="third line of widget logic"' \
    'delta_four="fourth line of widget logic"' 'epsilon_five="fifth line of widget logic"' \
    'zeta_six="sixth line of widget logic"' 'echo "widget processing complete"'; }

# One amendment each of the four gates reds on: no queue entry, a dangling delta, no retired-spelling
# block, and a fence copying the widget script.
write_fault() {  # $1=path
    { printf '%s\n' '# SPEC amendment' '' '## What changes' '' '### (1) one' ''
      echo '```bash'; source_body; echo '```'
      printf '%s\n' '' '## Existing sections updated' '' '- **component/SPEC.md** — a target (delta 2).'; } >"$1"
}
write_queue() {  # $1=path — a queue naming no amendment
    printf '%s\n' '# TASK-QUEUE.md' '' '## New Features' '' '## Technical Debt' '' '### entry' '' 'its body.' '' \
        '## Deferred' '' '## Done' >"$1"
}

layout() {  # $1=arrangement; sets work, project and top, each tree holding one commit
    chmod -R u+rwX "$SANDBOX/pair" 2>/dev/null; rm -rf "$SANDBOX/pair"
    work="$SANDBOX/pair/work"; project="$SANDBOX/pair/project"
    case "$1" in
        nested-project | submodule-project) project="$work/state" ;;
        nested-subject) project="$SANDBOX/pair" ;;
        submodule-subject) work="$project/code" ;;
    esac
    case "$1" in
        submodule-project | submodule-subject)
            local outer="$work" inner="$project"
            [[ "$1" == submodule-subject ]] && { outer="$project"; inner="$work"; }
            git init -q "$SANDBOX/pair/origin"; gitc -C "$SANDBOX/pair/origin" commit -q --allow-empty -m one
            git init -q "$outer"
            gitc -C "$outer" submodule --quiet add "$SANDBOX/pair/origin" "${inner##*/}" ;;
        linked-worktree)
            git init -q "$project"; gitc -C "$project" commit -q --allow-empty -m one
            git -C "$project" worktree add -q -b side "$work" ;;
        outside-any-repository) git init -q "$work"; mkdir -p "$project" ;;
        *) mkdir -p "$project" "$work"; git init -q "$project"; git init -q "$work" ;;
    esac
    top="$(git -C "$project" rev-parse --show-toplevel 2>/dev/null)" || top="$project"
}

gate_case() {  # $1=label  $2=gate  $3=want-rc  $4=want-substring  $5=want its lines  $6..=NAME=VALUE
    local label="$1" gate="$2" want="$3" sub="$4" count="$5" out rc n; shift 5
    out="$(cd "$work" && gate_env "$@" && gate_run "$gate" "$DIR/checks" 2>&1)"; rc=$?
    n="$(grep -cF -- "$sub" <<<"$out")"
    [[ "$rc" -eq "$want" && "$n" -eq "$count" ]] \
        || { echo "  FAIL [$label $gate]: want exit $want naming '$sub' on $count line(s), got $rc, $n line(s) -- $out"; fails=$((fails + 1)); }
}
declare -A FAULT=(
    [check-amendment-queue]='@ (expected a task tagged'
    [check-amendment-update-target]='@:21: cites delta 2'
    [check-amendment-retired-spelling]="@: no '## Retired spellings' section"
    [check-spec-embedded-source]='@:7  [bash]'
)
read_case() {  # $1=label  $2=the file each gate must name once, as a finding spells it; rest NAME=VALUE
    local label="$1" file="$2" gate; shift 2
    for gate in "${!FAULT[@]}"; do gate_case "$label" "$gate" 1 "${FAULT[$gate]/@/$file}" 1 "$@"; done
}
unread_case() {  # $1=label; rest NAME=VALUE — every gate is clean over an amendment it does not reach
    local label="$1" gate; shift
    for gate in "${!FAULT[@]}"; do gate_case "$label" "$gate" 0 "clean" 1 "$@"; done
}

for shape in sibling nested-project nested-subject submodule-project submodule-subject linked-worktree; do
    layout "$shape"
    write_queue "$project/TASK-QUEUE.md"; source_body >"$project/widget.sh"
    write_fault "$project/SPEC-held.md"
    read_case "$shape: the holder's amendment" "$top/SPEC-held.md" GATE_SDK_PROJECT="$project"
    rm "$project/SPEC-held.md"
    unread_case "$shape: neither tree holds one" GATE_SDK_PROJECT="$project"
    write_fault "$work/SPEC-own.md"
    read_case "$shape: the subject's amendment" "SPEC-own.md" GATE_SDK_PROJECT="$project"
done

# The holder is found from the nearest standing directory above the queue path, a nested one included.
# An absent queue is check-amendment-queue's own clean, so the other three carry the case.
for shape in sibling nested-project submodule-project; do
    layout "$shape"
    source_body >"$project/widget.sh"; write_fault "$project/SPEC-held.md"
    for gate in check-amendment-update-target check-amendment-retired-spelling check-spec-embedded-source; do
        gate_case "$shape: absent queue directory" "$gate" 1 "${FAULT[$gate]/@/$top/SPEC-held.md}" 1 \
            GATE_SDK_PROJECT="$project" CANON_KIT_QUEUE_FILE=planning/deep/TASK-QUEUE.md
    done
done

# A project in no work tree has no holder: the subject alone is read, and its own fault still reds.
layout outside-any-repository
write_queue "$project/TASK-QUEUE.md"; source_body >"$project/widget.sh"
write_fault "$project/SPEC-held.md"
unread_case "outside any repository" GATE_SDK_PROJECT="$project"
source_body >"$work/widget.sh"; write_fault "$work/SPEC-own.md"
read_case "outside any repository, the subject's amendment" "SPEC-own.md" GATE_SDK_PROJECT="$project"

# A project repository git cannot read is refused, never read as no holder.
layout sibling
write_queue "$project/TASK-QUEUE.md"
rm -rf "$project/.git"; echo "gitdir: $SANDBOX/gone" >"$project/.git"
for gate in "${!FAULT[@]}"; do
    gate_case "unreadable project repository" "$gate" 3 "marks a repository" 1 GATE_SDK_PROJECT="$project"
done

# With no designation the subject is the whole corpus, a repository beside it unread.
layout sibling
write_queue "$work/TASK-QUEUE.md"; source_body >"$work/widget.sh"
write_fault "$project/SPEC-held.md"
for gate in "${!FAULT[@]}"; do gate_case "undesignated" "$gate" 0 "clean" 1; done

# A directory of either tree that cannot be walked refuses in all four, naming it and the way out;
# held out of the walk by name or by path, it is never opened.
sealed_case() {  # $1=label  $2=directory sealed for the run; rest NAME=VALUE
    local label="$1" dir="$2" gate; shift 2
    mkdir -p "$dir"; chmod 000 "$dir"
    if ls "$dir" >/dev/null 2>&1; then
        echo "  SKIP [$label]: this user walks a 0000 directory, as root does"
    else
        for gate in "${!FAULT[@]}"; do
            gate_case "$label" "$gate" 3 "${dir##*/}: " 1 "$@"
            gate_case "$label pruned by name" "$gate" 0 "clean" 1 GATE_SDK_PRUNE_EXTRA_DIRS=sealed "$@"
            gate_case "$label pruned by path" "$gate" 0 "clean" 1 GATE_SDK_PRUNE_PATHS=in/sealed "$@"
        done
        gate_case "$label names the way out" check-amendment-queue 3 \
            "make it readable, or hold it out of the walk with GATE_SDK_PRUNE_EXTRA_DIRS or GATE_SDK_PRUNE_PATHS" 1 "$@"
    fi
    chmod 755 "$dir"
}
layout sibling
write_queue "$work/TASK-QUEUE.md"; write_queue "$project/TASK-QUEUE.md"
sealed_case "sealed, undesignated" "$work/in/sealed"
sealed_case "sealed subject" "$work/in/sealed" GATE_SDK_PROJECT="$project"
sealed_case "sealed holder" "$project/in/sealed" GATE_SDK_PROJECT="$project"

# --- §check-amendment-retired-spelling, arm B over both trees ---
write_retiring() {  # $1=path — retires `zzoldword`, its roster naming docs/named.md
    printf '%s\n' '# SPEC amendment' '' '## What changes' '' '### (1) one' '' '## Existing sections updated' '' \
        '- `docs/named.md` — its one surface (delta 1).' '' '## Retired spellings' '' '- `zzoldword` — by delta 1.' >"$1"
}
spelling_case() { gate_case "$1" check-amendment-retired-spelling "$2" "$3" 1 GATE_SDK_PROJECT="$project" "${@:4}"; }
echo 'CANON_KIT_RETIRED_SPELLING_EXCLUDE[] = docs/missed.md' >"$SANDBOX/exclude.knobs"
for home in project work; do
    layout sibling
    mkdir -p "$work/docs" "$project/docs"
    echo 'zzoldword' | tee "$work/docs/named.md" >"$project/docs/named.md"
    write_retiring "${!home}/SPEC-retire.md"
    git -C "$work" add -A; git -C "$project" add -A
    spelling_case "a roster path covers both trees, amendment in $home" 0 "clean (1 amendment(s), 1 spelling(s)"
    echo 'zzoldword' >"$project/docs/missed.md"; git -C "$project" add -A
    spelling_case "survivor in the holder, amendment in $home" 1 "zzoldword survives at $top/docs/missed.md:1"
    echo 'zzoldword' >"$work/docs/missed.md"; git -C "$work" add -A
    spelling_case "survivor in the subject, amendment in $home" 1 "zzoldword survives at docs/missed.md:1"
    spelling_case "one survivor in each tree, amendment in $home" 1 "zzoldword survives at $top/docs/missed.md:1"
    spelling_case "the exclude knob holds out both, amendment in $home" 0 "clean (1 amendment(s), 1 spelling(s)" \
        CANON_KIT_KNOB_FILE="$SANDBOX/exclude.knobs"
done
# A linked worktree of the project: the two trees are two checkouts of one history, so a spelling gone
# from the worktree survives in the main one until it is merged.
layout linked-worktree
write_retiring "$project/SPEC-retire.md"; echo 'zzoldword' >"$project/old.md"
gitc -C "$project" add -A; gitc -C "$project" commit -q -m two; gitc -C "$work" merge -q --ff-only "$(git -C "$project" rev-parse HEAD)"
git -C "$work" rm -q old.md
gate_case "linked worktree, main checkout behind" check-amendment-retired-spelling 1 "survives at $top/old.md:1" 2 GATE_SDK_PROJECT="$project"
git -C "$project" rm -q old.md
gate_case "linked worktree, both clear" check-amendment-retired-spelling 0 "clean (2 amendment(s)" 1 GATE_SDK_PROJECT="$project"

# --- §check-spec-embedded-source: an amendment is read against both trees' sources, a canonical spec
# against the subject's ---
embed_case() { gate_case "$1" check-spec-embedded-source "$2" "$3" 1 GATE_SDK_PROJECT="$project"; }
layout sibling
source_body >"$work/widget.sh"; write_fault "$project/SPEC-held.md"
embed_case "holder amendment, subject source" 1 "$top/SPEC-held.md:7  [bash]"
rm "$project/SPEC-held.md" "$work/widget.sh"
source_body >"$project/widget.sh"; write_fault "$work/SPEC-own.md"
embed_case "subject amendment, holder source" 1 "$top/widget.sh"
rm "$work/SPEC-own.md"
write_fault "$work/SPEC.md"
embed_case "canonical spec, holder source" 0 "clean (1 spec file(s)"
source_body >"$work/widget.sh"
embed_case "canonical spec, subject source" 1 "SPEC.md:7  [bash]"

if [[ "$fails" -gt 0 ]]; then
    echo "amendment-holder.test.sh: $fails case(s) failed"
    exit 1
fi
echo "amendment-holder.test.sh: clean (the four amendment gates read the holder's amendments and the subject's, each once, for a sibling, nested, submodule and linked-worktree holder and for a queue path whose directory is absent; a project in no work tree has no holder, an unreadable one refuses, an undesignated tree reads itself alone; an unwalkable directory refuses unless pruned; a retired spelling is sought in both trees, and an embedded block is read against both trees' sources in an amendment alone)"
exit 0
