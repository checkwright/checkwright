# shellcheck shell=bash
# spec: gate-sdk/SPEC.md §lib/test-hermetic.sh — clear inherited kit-prefixed variables except GATE_SDK_NATIVE_BIN, then pin every kit's <KIT>_KNOB_FILE, <KIT>_LOCAL_KNOB_FILE and retired <KIT>_CONFIG_FILE to one shared empty file each so a bespoke gate-tests/*.test.sh runs on kit defaults, never the invoker's cwd config; knob-free by design (a config-pinning tool cannot be configured by the surface it pins)
# no-port: gate-sdk/SPEC.md §lib/test-hermetic.sh — this library's whole API is shell functions, gate_env, gate_run, gate_arm_run, gate_pair and gate_pair_commit, called *inside* the caller's own shell, and a binary arm cannot be sourced into bash: the */gate-tests/*.test.sh suites source this file as their first act, and there is no in-crate arm a source line can name. gate_env exists rather than an env prefix because env cannot invoke a shell function. It resolves no knob of its own and computes no default. Structural, not a sizing judgment.
# spec: gate-sdk/SPEC.md §The path-dialect contract — anchor the sourcing shell's cwd before the two roots below are derived and composed
# shellcheck disable=SC2164 # the anchor is the contract's bare builtin, which check-path-dialect clears only as the whole line; a failed chdir leaves the cwd where it was
cd "$(pwd -P)"
# spec: gate-sdk/SPEC.md §lib/test-hermetic.sh — git's own list of the variables aiming it at one repository, unset before any git runs
while IFS= read -r _th_name; do unset "$_th_name"; done < <(git rev-parse --local-env-vars 2>/dev/null)
_th_root="$(cd "${BASH_SOURCE[0]%/*}/../.." && pwd)"
_th_sep=:
case "${OSTYPE:-}" in msys* | cygwin* | win32*) _th_sep=';' ;; esac
# spec: gate-sdk/SPEC.md §lib/test-hermetic.sh — the empty files live in a directory private to this
# user, made mode 700 and owner-checked before use; a name that is not private is refused, never used
_th_dir="${TMPDIR:-/tmp}/gate-sdk-hermetic.$(id -u)"
# spec: gate-sdk/SPEC.md §lib/test-hermetic.sh — a name already present is left to the checks below, never an errexit death
mkdir -m 700 "$_th_dir" 2>/dev/null || :
_th_why=
if [[ -L "$_th_dir" || ! -d "$_th_dir" ]]; then
    _th_why='is not a directory'
elif [[ ! -O "$_th_dir" ]]; then
    _th_why='is owned by another user'
elif [[ "$_th_sep" == : ]]; then
    case "$(ls -ld "$_th_dir")" in d???------*) ;; *) _th_why='is open to group or other' ;; esac
fi
if [[ -n "$_th_why" ]]; then
    printf 'test-hermetic.sh: %s %s, so nothing is written there; remove it, or point TMPDIR at a directory of your own\n' \
        "$_th_dir" "$_th_why" >&2
    exit 3
fi
_th_empty="$_th_dir/empty.sh"
: >"$_th_empty"
_th_empty_knobs="$_th_dir/empty.knobs"
: >"$_th_empty_knobs"
for _th_kit in "$_th_root"/gate-sdk "$_th_root"/*-kit; do
    [[ -d "$_th_kit" ]] || continue
    _th_var="$(printf '%s' "${_th_kit##*/}" | tr '[:lower:]-' '[:upper:]_')"
    while IFS= read -r _th_name; do
        [[ "$_th_name" == GATE_SDK_NATIVE_BIN ]] || unset "$_th_name"
    done < <(compgen -A variable "${_th_var}_")
    export "${_th_var}_CONFIG_FILE=${_th_empty}"
    export "${_th_var}_KNOB_FILE=${_th_empty_knobs}"
    [[ "$_th_var" == GATE_SDK ]] || export "${_th_var}_LOCAL_KNOB_FILE=${_th_empty_knobs}"
done
# spec: gate-sdk/SPEC.md §lib/test-hermetic.sh — the temp dir the suite is handed heads the git ceiling list
_th_tmp="$(cd -P "${TMPDIR:-/tmp}" && pwd -P)"
export GIT_CEILING_DIRECTORIES="${_th_tmp}${GIT_CEILING_DIRECTORIES:+${_th_sep}${GIT_CEILING_DIRECTORIES}}"
# spec: gate-sdk/SPEC.md §lib/test-hermetic.sh — git reads no host global config, and no system config off native Windows
_th_git_global="$_th_dir/empty.gitconfig"
: >"$_th_git_global"
export GIT_CONFIG_GLOBAL="$_th_git_global"
[[ "$_th_sep" == ';' ]] || export GIT_CONFIG_NOSYSTEM=1
GATE_SDK_TEST_LIB_DIR="$(cd "${BASH_SOURCE[0]%/*}" && pwd)"
# spec: gate-sdk/SPEC.md §lib/test-hermetic.sh — the gate-sdk root locator, absolute from this library's own anchor, because a suite drives its subject from a sandbox cwd the default cannot reach
export GATE_SDK_ROOT="${GATE_SDK_TEST_LIB_DIR%/lib}"
# spec: gate-sdk/SPEC.md §lib/test-hermetic.sh — the accessor's answer absolutized against this
# library's own anchor, never a second default; the already-set guard keeps a value the invoker
# pinned, which that section owns.
if [[ -z "${GATE_SDK_NATIVE_BIN:-}" ]]; then
    # shellcheck source=./gate.sh
    source "$GATE_SDK_TEST_LIB_DIR/gate.sh"
    _th_bin="$(gate_native_bin)"
    gate_path_rooted "$_th_bin" || _th_bin="$_th_root/$_th_bin"
    export GATE_SDK_NATIVE_BIN="$_th_bin"
fi
# spec: gate-sdk/SPEC.md §lib/test-hermetic.sh — gate-sdk's overlay is pinned after the binary read above, outside its already-set guard
export GATE_SDK_LOCAL_KNOB_FILE="$_th_empty_knobs"
unset _th_name _th_root _th_empty _th_empty_knobs _th_kit _th_var _th_bin _th_sep _th_tmp _th_git_global _th_dir _th_why

# spec: gate-sdk/SPEC.md §run-gate-tests — invoke a gate through its declared dispatch rather
# than by script path, so a bespoke test names a gate and never a substrate: gate_command
# resolves a `.sh` path or the binary, under the caller's cwd and env.
gate_env() {  # $1.. = NAME=VALUE — a case's environment, applied in the caller's subshell
    local _ge_kv
    for _ge_kv in "$@"; do export "${_ge_kv?}"; done
    return 0
}

# spec: gate-sdk/SPEC.md §The non-gate arm — the arm counterpart of gate_run below: invoke an arm through the binary rather than through bin/run-gates.sh. That front-end cds to the git toplevel and refuses outside a repository, and a hermetic harness drives its subject from a non-git sandbox cwd, so the harness locates the binary itself — the sanctioned second caller, not a second entry point into the emission path. An absent binary is exit 3, a tool error, the verdict the dispatcher gives it.
gate_arm_run() {  # $1=arm flag  $2.. = the arm's own argv
    local _ar_bin
    # shellcheck source=./gate.sh
    source "$GATE_SDK_TEST_LIB_DIR/gate.sh"
    _ar_bin="$(gate_native_bin)"
    [[ -x "$_ar_bin" ]] || return 3
    "$_ar_bin" "$@"
}

gate_run() {  # $1=gate-name  $2=checks-dir (absolute)  $3.. = gate args
    local _gr_gate="$1" _gr_dir="$2"
    shift 2
    local _gr_out
    local -a _gr_argv=()
    # shellcheck source=./gate.sh
    source "$GATE_SDK_TEST_LIB_DIR/gate.sh"
    # spec: gate-sdk/SPEC.md §Fail-closed contract — an argv gate_command refused to build is
    # exit 2, the same verdict the dispatcher gives it, never a skipped assertion
    _gr_out="$(gate_command "$_gr_gate" "$_gr_dir")" && [[ -n "$_gr_out" ]] || return 2
    mapfile -t _gr_argv <<<"$_gr_out"
    "${_gr_argv[@]}" "$@"
}

# spec: gate-sdk/SPEC.md §lib/test-hermetic.sh — a subject tree and a project tree in one arrangement of
# their two repositories, rebuilt under $1, each repository holding one commit
gate_pair() {  # $1=directory  $2=arrangement; sets work, project and top, the project's toplevel
    chmod -R u+rwX "$1" 2>/dev/null; rm -rf "$1"
    work="$1/work"; project="$1/project"
    case "$2" in
        nested-project | nested-worktree | submodule-project) project="$work/state" ;;
        nested-subject) project="$1" ;;
        submodule-subject) work="$project/code" ;;
    esac
    case "$2" in
        submodule-project | submodule-subject)
            local _gp_outer="$work" _gp_inner="$project"
            [[ "$2" == submodule-subject ]] && { _gp_outer="$project"; _gp_inner="$work"; }
            _gate_pair_init "$1/origin"
            _gate_pair_init "$_gp_outer"
            git -C "$_gp_outer" -c protocol.file.allow=always submodule --quiet add "$1/origin" "${_gp_inner##*/}" ;;
        linked-worktree | nested-worktree)
            local _gp_main="$project" _gp_side="$work"
            [[ "$2" == nested-worktree ]] && { _gp_main="$work"; _gp_side="$project"; }
            _gate_pair_init "$_gp_main"
            git -C "$_gp_main" worktree add -q -b side "$_gp_side" ;;
        outside-any-repository) _gate_pair_init "$work"; mkdir -p "$project" ;;
        sibling | nested-project | nested-subject)
            _gate_pair_init "$project"; _gate_pair_init "$work" ;;
        *) printf 'gate_pair: no arrangement %s\n' "$2" >&2; return 2 ;;
    esac
    # spec: gate-sdk/SPEC.md §The path-dialect contract — left as git spells it, the spelling a gate prints for a holder
    # shellcheck disable=SC2034 # the third name the caller reads
    top="$(git -C "$project" rev-parse --show-toplevel 2>/dev/null)" || top="$project"
}

_gate_pair_init() { git init -q "$1"; _gate_pair_seal "$1"; }
_gate_pair_seal() { git -C "$1" -c user.name=t -c user.email=t@example.invalid -c commit.gpgsign=false commit -q --allow-empty -m one; }

gate_pair_commit() {  # $1=repository — commit everything in it, a repository nested in it as git records one
    git -C "$1" add -A 2>/dev/null || { printf 'gate_pair_commit: %s holds a file git cannot add\n' "$1" >&2; return 1; }
    _gate_pair_seal "$1"
}
