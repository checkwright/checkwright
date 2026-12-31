# shellcheck shell=bash
# spec: gate-sdk/SPEC.md §lib/gate.sh — sourced library: values + adapters, never gate structure
# no-port: gate-sdk/SPEC.md §lib/gate.sh, its port disposition — two grounds. Its API is shell functions sourced into bash callers (CI steps, the installer smoke, the author template, the front-ends and the test harness), and a binary arm cannot be sourced into bash; and its pre-binary accessors answer before any binary exists, the bootstrap cause bin/build-native.sh declares on. Structural, not a sizing judgment.

# spec: gate-sdk/SPEC.md §Fail-closed contract — non-zero capture status means the check could not run; exit 3, a tool error, never a false clean
fail_closed() {
    if [[ "$1" -ne 0 ]]; then
        printf '%s: %s exited %s — the check could not run; treating as ' \
            "$2" "$3" "$1" >&2
        printf 'failure (not clean)\n' >&2
        exit 3
    fi
}

# spec: gate-sdk/SPEC.md §lib/gate.sh — a value read on first use is memoised for one sourcing, never for the process, so a subshell re-sourcing under another environment reads its own
unset _gate_prune_loaded

gate_sdk_root() {
    ( cd "${BASH_SOURCE[0]%/*}/.." && pwd )
}

gate_sdk_gates_dir() {
    printf '%s\n' "${GATE_SDK_GATES_DIR:-scripts}"
}

# spec: gate-sdk/SPEC.md §lib/gate.sh — the executable suffix has one owner and no other surface spells `.exe`: given a target triple it answers for that triple, given nothing (or an empty triple, which *is* the host triple — the shape `--target`-less cargo builds for) it answers for the host
# shellcheck disable=SC2120  # the argument-passing callers are in other files (bin/build-native.sh, scripts/ci-build-artifact.sh), so an analyser reading this file sees only the argument-less call below and cannot see that the parameter is optional by contract rather than unused
gate_exe_suffix() {
    local triple="${1:-}"
    if [[ -n "$triple" ]]; then
        case "$triple" in
        *-windows-*) printf '.exe' ;;
        esac
        return 0
    fi
    case "$(uname -s 2>/dev/null)" in
    MINGW* | MSYS* | CYGWIN* | Windows_NT) printf '.exe' ;;
    esac
}

# spec: gate-sdk/SPEC.md §lib/gate.sh — one knob file's scalar line for a name, into <outvar>; returns 1 when the file names none. The binary refuses a malformed line at its first gate-sdk read, so this read skips one
_gate_prebinary_file_value() {  # <file> <NAME> <outvar>
    local _gpf_file="$1" _gpf_name="$2" _gpf_line _gpf_head
    [[ -f "$_gpf_file" ]] || return 1
    while IFS= read -r _gpf_line || [[ -n "$_gpf_line" ]]; do
        _gpf_line="${_gpf_line#"${_gpf_line%%[![:blank:]]*}"}"
        [[ -n "$_gpf_line" && "$_gpf_line" != \#* && "$_gpf_line" == *=* ]] || continue
        _gpf_head="${_gpf_line%%=*}"
        _gpf_head="${_gpf_head%"${_gpf_head##*[![:blank:]]}"}"
        [[ "$_gpf_head" == "$_gpf_name" ]] || continue
        _gpf_line="${_gpf_line#*=}"
        _gpf_line="${_gpf_line#"${_gpf_line%%[![:blank:]]*}"}"
        printf -v "$3" '%s' "${_gpf_line%"${_gpf_line##*[![:blank:]]}"}"
        return 0
    done < "$_gpf_file"
    return 1
}

# spec: gate-sdk/SPEC.md §lib/gate.sh — a pre-binary knob over the static precedence: the environment, the local overlay unless GATE_SDK_KNOB_OVERLAYS is exactly `off`, the tracked file, each file at its locator where one is set, then the default its caller derives as the table does; an empty value takes the default, as each of these rows does
_gate_prebinary_knob() {  # <NAME> <default>
    local _gpk_name="$1" _gpk_dir="${GATE_SDK_GATES_DIR:-scripts}" _gpk_v=""
    if [[ -n "${!_gpk_name:-}" ]]; then
        printf '%s\n' "${!_gpk_name}"
        return 0
    fi
    if [[ "${GATE_SDK_KNOB_OVERLAYS:-}" != off ]] && _gate_prebinary_file_value "${GATE_SDK_LOCAL_KNOB_FILE:-$_gpk_dir/gate-sdk-config.local.knobs}" "$_gpk_name" _gpk_v && [[ -n "$_gpk_v" ]]; then
        printf '%s\n' "$_gpk_v"
        return 0
    fi
    if _gate_prebinary_file_value "${GATE_SDK_KNOB_FILE:-$_gpk_dir/gate-sdk-config.knobs}" "$_gpk_name" _gpk_v && [[ -n "$_gpk_v" ]]; then
        printf '%s\n' "$_gpk_v"
        return 0
    fi
    printf '%s\n' "$2"
}

# spec: gate-sdk/SPEC.md §lib/gate.sh — gate_overlay_bin_help
gate_overlay_bin_help() {
    local _gob_file="${GATE_SDK_LOCAL_KNOB_FILE:-${GATE_SDK_GATES_DIR:-scripts}/gate-sdk-config.local.knobs}" _gob_v=""
    [[ "${GATE_SDK_KNOB_OVERLAYS:-}" == off && -z "${GATE_SDK_NATIVE_BIN:-}" ]] || return 0
    _gate_prebinary_file_value "$_gob_file" GATE_SDK_NATIVE_BIN _gob_v && [[ -n "$_gob_v" ]] || return 0
    printf 'help: GATE_SDK_KNOB_OVERLAYS=off skips %s, which sets GATE_SDK_NATIVE_BIN\n' "$_gob_file"
}

# spec: gate-sdk/SPEC.md §Layout and configuration — GATE_SDK_NATIVE_BIN, read before any binary can answer for it
gate_native_bin() {
    _gate_prebinary_knob GATE_SDK_NATIVE_BIN "native/target/release/checkwright-gates$(gate_exe_suffix)"
}

# spec: gate-sdk/SPEC.md §lib/gate.sh — the shell's one owner of absoluteness, walk::path_root's predicate; POSIX sh because installer/bin/checkwright.sh carries it byte for byte, and the letters are spelled out because a bracket range reads by locale collation where globasciiranges is off
gate_path_rooted() {  # <path> — 0 when rooted in either dialect, walk::path_root's predicate
    case "$1" in
        /* | \\*) return 0 ;;
        [ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz]:/*) return 0 ;;
        [ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz]:\\*) return 0 ;;
    esac
    return 1
}

# spec: gate-sdk/SPEC.md §lib/gate.sh — the crosser's nested mark from the starting directory: the nearest .git entry of any type along the prefix's leading runs beneath <top>, printed; returns 1 emitting nothing where there is none, under a non-empty GIT_DIR, or where the entry is the repository git selected
gate_skipped_mark() {  # <top> <prefix>
    local top="$1" run="${2%/}" m t line g
    [[ -n "${GIT_DIR:-}" ]] && return 1
    while [[ -n "$run" ]]; do
        m="$top/$run/.git"
        if [[ -e "$m" || -L "$m" ]]; then
            t="$m"
            if [[ -f "$m" ]]; then
                line=''
                IFS= read -r line <"$m" || true
                t=''
                if [[ "$line" == "gitdir: "* ]]; then
                    t="${line#gitdir: }"
                    while [[ "$t" == *$'\r' ]]; do t="${t%$'\r'}"; done
                    gate_path_rooted "$t" || t="$top/$run/$t"
                fi
            fi
            g="$( { cd -P "$(git rev-parse --absolute-git-dir 2>/dev/null || echo /dev/null)" && pwd -P; } 2>/dev/null )"
            [[ -n "$t" && -n "$g" && "$g" == "$( { cd -P "$t" && pwd -P; } 2>/dev/null )" ]] && return 1
            printf '%s\n' "$m"
            return 0
        fi
        [[ "$run" == */* ]] || return 1
        run="${run%/*}"
    done
    return 1
}

# spec: gate-sdk/SPEC.md §lib/gate.sh — GATE_SDK_NATIVE_BIN's value as a COMMAND TOKEN rather than as a path: a relative value takes the `./` prefix, because a token carrying no `.` or `/` anchor is a PATH lookup to sh and no command at all to PowerShell. An already-anchored value — rooted by gate_path_rooted, or already `./` or `../` — is returned unchanged, so the prefix is applied once and never twice
gate_native_bin_spelled() {
    local b
    b="$(gate_native_bin)"
    if gate_path_rooted "$b"; then
        printf '%s\n' "$b"
        return 0
    fi
    case "$b" in
        ./* | ../*) printf '%s\n' "$b" ;;
        *) printf './%s\n' "$b" ;;
    esac
}

# spec: gate-sdk/SPEC.md §lib/gate.sh — inside a linked worktree whose common dir is <main>/.git, the main checkout's own resolution of the knob, rooted; returns 1 emitting nothing anywhere else
_gate_main_checkout_bin() {
    local git_dir common main b
    git_dir="$( { set -P; cd "$(git rev-parse --git-dir 2>/dev/null || echo /dev/null)" && pwd -P; } 2>/dev/null )"
    common="$( { set -P; cd "$(git rev-parse --git-common-dir 2>/dev/null || echo /dev/null)" && pwd -P; } 2>/dev/null )"
    [[ -n "$common" && "$git_dir" != "$common" && "${common##*/}" == .git ]] || return 1
    main="${common%/*}"
    b="$(cd "$main" && gate_native_bin)"
    gate_path_rooted "$b" || b="$main/$b"
    printf '%s\n' "$b"
}

# spec: gate-sdk/SPEC.md §lib/gate.sh — where the repository of a call is neither the project a harness names to its hooks nor a linked worktree of it, that project's toplevel, or the directory as named where git answers none; returns 1 emitting nothing anywhere else, and spawns nothing where the two directories are one spelling. The project is asked without the exported locators, and it alone says which work trees are its own
gate_other_project() {  # <named project> <the call's directory>
    local named="$1" here="$2" top='' common='' own='' theirs='' line
    [[ -n "$named" ]] || return 1
    [[ "$named" == "$here" && -z "${GIT_DIR-}${GIT_WORK_TREE-}${GIT_COMMON_DIR-}" ]] && return 1
    (
        unset CDPATH
        # spec: gate-sdk/SPEC.md §The path-dialect contract — recorded verdict: each answer is only opened, by `-ef` and a cd, never compared as a string
        { IFS= read -r top; IFS= read -r common; } < <(cd "$here" && git rev-parse --show-toplevel --git-common-dir 2>/dev/null)
        gate_path_rooted "$common" || common="$here/$common"
        unset GIT_DIR GIT_WORK_TREE GIT_COMMON_DIR
        # spec: gate-sdk/SPEC.md §The path-dialect contract — recorded verdict: as above, and the toplevel is printed for a cd and a message
        cd "$named" 2>/dev/null && { IFS= read -r own; IFS= read -r theirs; } < <(git rev-parse --show-toplevel --git-common-dir 2>/dev/null)
        if [[ -n "$top" && -n "$own" && "$common" -ef "$theirs" ]]; then
            [[ "$top" -ef "$own" ]] && exit 1
            while IFS= read -r line; do
                [[ "$line" == 'worktree '* && "$top" -ef "${line#worktree }" ]] && exit 1
            done < <(git worktree list --porcelain 2>/dev/null)
        fi
        printf '%s\n' "${own:-$named}"
    )
}

# spec: gate-sdk/SPEC.md §lib/gate.sh — the binary a harness-integration arm runs: the local door when executable; else, inside a linked worktree, the main checkout's binary when executable; else the local door unchanged
gate_harness_bin() {
    local door b
    door="$(gate_native_bin_spelled)"
    if [[ ! -x "$door" ]] && b="$(_gate_main_checkout_bin)" && [[ -x "$b" ]]; then
        printf '%s\n' "$b"
        return 0
    fi
    printf '%s\n' "$door"
}

# spec: gate-sdk/SPEC.md §lib/gate.sh — the binary a verdict-bearing arm runs: the local door when executable; inside a linked worktree otherwise, the main checkout's binary linked into the door path when the door is gitignored and, in a tree carrying crate source, its source stamp is the tree's. It never builds. A declined link prints the door and then one line naming the refused condition, so the caller fails closed and says why
gate_verdict_bin() {
    local door main_bin stamp
    door="$(gate_native_bin_spelled)"
    if [[ -x "$door" ]] || ! main_bin="$(_gate_main_checkout_bin)"; then
        printf '%s\n' "$door"
        return 0
    fi
    if [[ ! -x "$main_bin" ]]; then
        printf '%s\n%s\n' "$door" "the main checkout has no binary"
        return 0
    fi
    if ! git check-ignore -q -- "$door" 2>/dev/null; then
        printf '%s\n%s\n' "$door" "$door is not gitignored here, so a linked binary would enter the tree"
        return 0
    fi
    if gate_authoring_tree; then
        stamp="$(gate_native_source_stamp)" || stamp=''
        if [[ -z "$stamp" || "$("$main_bin" --source-stamp 2>/dev/null)" != "$stamp" ]]; then
            printf '%s\n%s\n' "$door" "the main checkout's binary was not built from this worktree's crate source"
            return 0
        fi
    fi
    mkdir -p "$(dirname "$door")" 2>/dev/null
    ln -s "$main_bin" "$door" 2>/dev/null || cp "$main_bin" "$door" 2>/dev/null
    if [[ ! -x "$door" ]]; then
        printf '%s\n%s\n' "$door" "the main checkout's binary could not be linked to $door"
        return 0
    fi
    printf '%s\n' "$door"
}

# spec: gate-sdk/SPEC.md §Layout and configuration — GATE_SDK_NATIVE_CRATE, its trailing `/` stripped where it resolves
gate_native_crate() {
    local c
    c="$(_gate_prebinary_knob GATE_SDK_NATIVE_CRATE native)"
    printf '%s\n' "${c%/}"
}

# spec: gate-sdk/SPEC.md §Layout and configuration — GATE_SDK_NATIVE_TARGETS_FILE, defaulted off GATE_SDK_NATIVE_CRATE so the crate's location keeps one owner
gate_native_targets_file() {
    _gate_prebinary_knob GATE_SDK_NATIVE_TARGETS_FILE "$(gate_native_crate)/targets.list"
}

# spec: gate-sdk/SPEC.md §Layout and configuration — GATE_SDK_NATIVE_RUNNERS_FILE, defaulted off GATE_SDK_NATIVE_CRATE beside the roster's own
gate_native_runners_file() {
    _gate_prebinary_knob GATE_SDK_NATIVE_RUNNERS_FILE "$(gate_native_crate)/runners.list"
}

# spec: gate-sdk/SPEC.md §The non-gate arm — the resolved value of each named static knob, read off the binary's `--emit-knob-values` arm: the crate is the value's one producer, so no bash here recomputes a default
gate_knob_values() {
    "$(gate_native_bin)" --emit-knob-values "$@"
}

# spec: gate-sdk/SPEC.md §lib/gate.sh — the prune set, read once on first use: the replacing knob's words, then the appending knob's, split on whitespace and expanded by nothing. It also fills GATE_GREP_EXCLUDES, which a gate splicing that array loads through this function first
gate_prune_load() {
    [[ -n "${_gate_prune_loaded:-}" ]] && return 0
    local out n el
    out="$(gate_knob_values GATE_SDK_PRUNE_DIRS GATE_SDK_PRUNE_EXTRA_DIRS)" || {
        n=$?
        echo "gate-sdk: the prune set could not be read from the gate binary; treating as failure (not clean)" >&2
        # spec: gate-sdk/SPEC.md §Output contract — the binary's refusal of a malformed knob stays 2; every other failure to answer is a tool error
        [[ "$n" -eq 2 ]] && exit 2
        exit 3
    }
    _gate_prune=()
    GATE_GREP_EXCLUDES=()
    while IFS=$'\t' read -r n _ el; do
        [[ -n "$n" ]] || continue
        read -ra _gate_prune_words <<<"$el"
        _gate_prune+=(${_gate_prune_words[@]+"${_gate_prune_words[@]}"})
    done <<<"$out"
    for el in ${_gate_prune[@]+"${_gate_prune[@]}"}; do GATE_GREP_EXCLUDES+=(--exclude-dir="$el"); done
    unset _gate_prune_words
    _gate_prune_loaded=1
}

gate_find() {
    gate_prune_load
    local prune=() d
    for d in ${_gate_prune[@]+"${_gate_prune[@]}"}; do prune+=(-name "$d" -o); done
    unset 'prune[${#prune[@]}-1]'
    find "$1" \( "${prune[@]}" \) -prune -o "${@:2}" -print
}

gate_path_pruned() {
    gate_prune_load
    local p="$1" d
    for d in ${_gate_prune[@]+"${_gate_prune[@]}"}; do
        [[ "$p" == "$d/"* || "$p" == "./$d/"* || "$p" == */"$d"/* ]] && return 0
    done
    return 1
}

gates_list_members() {
    grep -Ev '^[[:space:]]*(#|$)' "$1" || true
}

# spec: gate-sdk/SPEC.md §lib/gate.sh — resolve a gate name to its *declaration* path: the file whose text carries the `# graph:` manifest and the `# spec:`/`# assertion` directives. Dirs are tried consumer-first and `.sh` beats `.gate` within a dir, so a consumer shadowing a ported gate with its own shell script still wins. A dir carrying both spellings for one name is ambiguous dispatch, caught by check-gate-substrate-parity assertion A rather than silently ordered here.
gate_resolve() {
    local g="$1" d
    shift
    for d in "$@"; do
        if [[ -f "$d/$g.sh" ]]; then
            printf '%s\n' "$d/$g.sh"
            return 0
        fi
        if [[ -f "$d/$g.gate" ]]; then
            printf '%s\n' "$d/$g.gate"
            return 0
        fi
    done
    return 1
}

# spec: gate-sdk/SPEC.md §lib/gate.sh — the missing-binary remedy: a checkwright.lock recording a version decides first, then the crate, then neither
gate_absent_bin_remedy() {
    local line version='' untracked=''
    if [[ -f checkwright.lock ]]; then
        while IFS= read -r line || [[ -n "$line" ]]; do
            line="${line%$'\r'}"
            case "$line" in
                '  "binary": "untracked"' | '  "binary": "untracked",') untracked=1 ;;
                '  "version": "'*)
                    version="${line#'  "version": "'}"
                    version="${version%%\"*}"
                    ;;
            esac
        done <checkwright.lock
    fi
    if [[ -n "$version" && -n "$untracked" ]]; then
        printf 'Fetch it: re-run init with CHECKWRIGHT_VERSION=%s set before the one-line install\n' "$version"
    elif [[ -n "$version" ]]; then
        printf 'Restore it: git checkout the path GATE_SDK_NATIVE_BIN names, or re-run init with CHECKWRIGHT_VERSION=%s set before the one-line install\n' "$version"
    elif [[ -f "$(gate_native_crate)/Cargo.toml" ]]; then
        printf 'Build it: bash gate-sdk/bin/build-native.sh\n'
    else
        printf 'Place it: put a released gate binary at the path GATE_SDK_NATIVE_BIN names, since this tree holds no checkwright.lock naming a release and no crate to build\n'
    fi
}

# spec: gate-sdk/SPEC.md §lib/gate.sh — resolve a gate name to its *invocation argv*, one element per line; a `.gate` declaration's is the binary's `--emit gate-argv` answer. An absent or non-executable binary is a tool error at exit 3, and the arm's own refusal or error exits at its status — never a skip and never a pass (§Fail-closed contract).
gate_command() {
    local g="$1" d bin
    shift
    for d in "$@"; do
        if [[ -f "$d/$g.sh" ]]; then
            printf '%s\n' "$d/$g.sh"
            return 0
        fi
        if [[ -f "$d/$g.gate" ]]; then
            bin="$(gate_native_bin)"
            if [[ ! -x "$bin" ]]; then
                printf 'gate_command: %s dispatches to the native binary, but %s is ' "$g" "$bin" >&2
                printf 'absent or not executable — the gate could not run; treating as ' >&2
                printf 'failure (not clean). %s\n' "$(gate_absent_bin_remedy)" >&2
                exit 3
            fi
            "$bin" --emit gate-argv "$d/$g.gate" || exit
            return 0
        fi
    done
    return 1
}

# spec: gate-sdk/SPEC.md §check-gate-substrate-parity — the authoring-tree test: this tree carries the crate's *tracked source*, which is what makes it the tree that declared the kits it carries rather than a tree that vendored them. Source, so build output under the crate root cannot read as authorship. One holder for a predicate its readers scope themselves by; its honest limit is that it is tree-shaped, so a consumer authoring its own kit beside vendored ones reads as non-authoring.
gate_authoring_tree() {
    local crate
    crate="$(gate_native_crate)"
    [[ -d "$crate" ]] || return 1
    [[ -n "$(git -C "$crate" ls-files 2>/dev/null)" ]]
}

# spec: gate-sdk/SPEC.md §check-gate-output — the implementation module a .gate-dispatched member's rule lives in, derived from the gate name by the crate's own convention (drop the `check-` prefix, `-`→`_`) rather than held in a second registry that could drift from it
gate_native_module() {
    local g="${1#check-}"
    printf '%s/src/gates/%s.rs\n' "$(gate_native_crate)" "${g//-/_}"
}

# spec: gate-sdk/SPEC.md §check-gate-binary-fresh — the tree side of the source stamp: the same three git invocations native/build.rs bakes into the binary, so the comparison stays one algorithm rather than two implementations of one. Returns 1 emitting nothing when git cannot answer, so a caller fails closed rather than comparing against an empty string.
gate_native_source_stamp() {
    local crate listing hashed stamp i line
    local -a paths=() hashes=()
    crate="$(gate_native_crate)"
    listing="$(git -C "$crate" ls-files 2>/dev/null)" || return 1
    [[ -n "$listing" ]] || return 1
    while IFS= read -r line; do paths+=("$line"); done <<<"$listing"
    hashed="$(git -C "$crate" hash-object -- "${paths[@]}" 2>/dev/null)" || return 1
    while IFS= read -r line; do hashes+=("$line"); done <<<"$hashed"
    [[ ${#hashes[@]} -eq ${#paths[@]} ]] || return 1
    local manifest=""
    for ((i = 0; i < ${#paths[@]}; i++)); do
        manifest+="${hashes[i]} ${paths[i]}"$'\n'
    done
    stamp="$(printf '%s' "$manifest" | git -C "$crate" hash-object --stdin 2>/dev/null)" || return 1
    [[ -n "$stamp" ]] || return 1
    printf '%s\n' "$stamp"
}

# spec: gate-sdk/SPEC.md §lib/gate.sh — the target roster's single reader; an absent roster returns 1 and emits nothing, so a caller tells "no roster declared" from "a roster declaring nothing" rather than reading both as no targets
gate_native_targets() {
    local f
    f="$(gate_native_targets_file)"
    [[ -f "$f" ]] || return 1
    gates_list_members "$f"
}

# spec: gate-sdk/SPEC.md §lib/gate.sh — the target-to-runner map's runner reader: it prints the runner one target is built on and returns 1 emitting nothing for a target the map does not name, so a caller refuses that target rather than picking a host for it. An absent map returns 1 for every target, which is the same refusal reached one step earlier.
gate_native_runner() {
    local target="$1" f line
    f="$(gate_native_runners_file)"
    [[ -f "$f" ]] || return 1
    while IFS= read -r line; do
        [[ "${line%%[[:space:]]*}" == "$target" ]] || continue
        line="${line#"$target"}"
        line="${line#"${line%%[![:space:]]*}"}"
        [[ -n "$line" ]] || return 1
        printf '%s\n' "${line%%[[:space:]]*}"
        return 0
    done < <(gates_list_members "$f")
    return 1
}

# spec: gate-sdk/SPEC.md §lib/gate.sh — the map's class reader: an absent class token reads `binding`, and an unnamed target, a missing runner or a token outside the two classes returns 1 emitting nothing
gate_native_runner_class() {
    local target="$1" f line t runner class rest
    f="$(gate_native_runners_file)"
    [[ -f "$f" ]] || return 1
    while IFS= read -r line; do
        read -r t runner class rest <<<"$line"
        [[ "$t" == "$target" ]] || continue
        [[ -n "$runner" && -z "$rest" ]] || return 1
        case "${class:-binding}" in
            binding | advisory) printf '%s\n' "${class:-binding}" ;;
            *) return 1 ;;
        esac
        return 0
    done < <(gates_list_members "$f")
    return 1
}

# spec: gate-sdk/SPEC.md §Layout and configuration — the kit roots the gate binary derives from the GATE_SDK_ROOT locator and the GATE_SDK_KIT_DIRS override, one per line relative to the working directory
gate_kit_roots() {
    GATE_SDK_ROOT="${GATE_SDK_ROOT:-$(gate_sdk_root)}" "$(gate_native_bin)" --emit-kit-roots
}

gate_check_dirs() {
    gate_sdk_gates_dir
    local k roots
    roots="$(gate_kit_roots)" || return
    while IFS= read -r k; do
        [[ -n "$k" ]] && printf '%s/checks\n' "$k"
    done <<<"$roots"
}

# spec: gate-sdk/SPEC.md §Output contract — a lookup failure as the redirect's own error words it, status 0 so an errexit caller survives the probe
_gate_lookup_why() {
    local why
    why="$(LC_ALL=C; { : <"$1"; } 2>&1 || :)"
    printf '%s\n' "${why##*: }"
}

# spec: gate-sdk/SPEC.md §check-commit-msg — resolve the banned-pattern file set shared by check-commit-msg and check-tree-terms: explicit positional args win; otherwise GATE_SDK_MSG_PATTERN_FILES (tracked, must exist — fail-closed) plus GATE_SDK_MSG_PATTERN_FILES_LOCAL (gitignored, skipped when absent). Both are whitespace lists split with no expansion. Emits one existing readable file path per line; returns 2 when a required tracked file is absent, a directory included, and 3 when one is unreached, unreadable or a local path holds anything but a readable regular file.
gate_msg_pattern_files() {
    if [[ $# -gt 0 ]]; then
        printf '%s\n' "$@"
        return 0
    fi
    local f why dir="${GATE_SDK_GATES_DIR:-scripts}"
    local -a required=() local_files=()
    read -ra required <<<"$(_gate_prebinary_knob GATE_SDK_MSG_PATTERN_FILES "$dir/msg-patterns.list")"
    read -ra local_files <<<"$(_gate_prebinary_knob GATE_SDK_MSG_PATTERN_FILES_LOCAL "$dir/msg-patterns.local.list")"
    for f in ${required[@]+"${required[@]}"}; do
        if [[ ! -f "$f" ]]; then
            why=""
            [[ -e "$f" ]] || why="$(_gate_lookup_why "$f")"
            case "$why" in
                "" | "No such file or directory" | "Not a directory")
                    echo "gate_msg_pattern_files: required tracked pattern file missing: $f" >&2; return 2 ;;
            esac
            echo "gate_msg_pattern_files: required pattern file cannot be reached: $f ($why)" >&2
            return 3
        fi
        [[ -r "$f" ]] || { echo "gate_msg_pattern_files: pattern file not readable: $f" >&2; return 3; }
        printf '%s\n' "$f"
    done
    for f in ${local_files[@]+"${local_files[@]}"}; do
        if [[ ! -e "$f" && ! -L "$f" ]]; then
            # spec: gate-sdk/SPEC.md §Output contract — only a lookup failing as not-found is nothing at the path
            why="$(_gate_lookup_why "$f")"
            [[ "$why" == "No such file or directory" ]] && continue
            echo "gate_msg_pattern_files: local pattern file cannot be reached: $f ($why)" >&2
            return 3
        fi
        [[ -f "$f" && -r "$f" ]] || { echo "gate_msg_pattern_files: local pattern file is not a readable regular file: $f" >&2; return 3; }
        printf '%s\n' "$f"
    done
    return 0
}

# spec: gate-sdk/SPEC.md §lib/gate.sh — the self-repo blob-link prefix `<identity>/blob/<ref>/`, shared by check-md-refs' resolver and the reference-link producers (the enforcement map) so an emitted link and the pass that validates it derive one identity. Identity comes from `git remote get-url origin`; the git@ and https remote forms normalize to one https identity, so no kit ships a repo name (the provenance seam holds). Empty output ⇒ no origin or an unrecognized remote form, and the caller skips the self-repo pass. The ref is the caller's policy arg, never a literal here.
gate_self_repo_prefix() {
    local ref="$1" origin id rest
    origin="$(git remote get-url origin 2>/dev/null)" || return 0
    [[ -n "$origin" ]] || return 0
    id="${origin%.git}"; id="${id%/}"
    case "$id" in
        git@*:*)  rest="${id#git@}"; id="https://${rest/:/\/}" ;;
        https://*|http://*) ;;
        *) return 0 ;;
    esac
    printf '%s/blob/%s/\n' "$id" "$ref"
}

# spec: gate-sdk/SPEC.md §lib/gate.sh — the build and crate arms read one remapped RUSTFLAGS value
gate_native_rustflags() {
    local _nr_from
    local -a _nr_flags=()
    for _nr_from in "${CARGO_HOME:-$HOME/.cargo}" "${HOME:-}"; do
        [[ -n "$_nr_from" && "$_nr_from" != / ]] || continue
        _nr_flags+=("--remap-path-prefix=${_nr_from%/}=/builder")
    done
    printf '%s\n' "${RUSTFLAGS:+$RUSTFLAGS }${_nr_flags[*]}"
}
