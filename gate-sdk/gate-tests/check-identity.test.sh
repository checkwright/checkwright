#!/usr/bin/env bash
# The `gh-account` kind's graded absence postures, which the good/bad pair cannot
# express: the pair fixes the match/mismatch axis, and this holds the three
# verdicts gate-sdk/SPEC.md §check-identity grades an absent, unreadable or
# host-block-less CLI config into — plus the `users`/`user` key collision, whose
# whole point is that a wrong implementation still passes the pair.
#
# Run by the --run-gate-tests arm (any <tests-dir>/*.test.sh; must exit 0).
set -uo pipefail
source "$(dirname "${BASH_SOURCE[0]}")/../lib/test-hermetic.sh"

DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"   # gate-sdk/
SANDBOX="$(mktemp -d)"
trap 'chmod -R u+rwX "$SANDBOX" 2>/dev/null; rm -rf "$SANDBOX"' EXIT

fails=0

printf 'dev@example.com\n' >"$SANDBOX/git-config-email"
printf 'origin git@github.com:example/example.git\n' >"$SANDBOX/git-remotes"

check_case() {  # $1=label  $2=want-rc  $3=want-substring  $4=hosts-file path  $5=manifest body
    local label="$1" want="$2" sub="$3" hosts="$4" body="$5"
    printf '%s\n' "$body" >"$SANDBOX/identity.conf"
    local out rc
    # spec: gate-sdk/SPEC.md §check-identity — the knobs are the ported member's only
    # redirection, so a case sets them where it used to pass `--fixture <dir>`
    out="$(
        gate_env \
            GATE_SDK_IDENTITY_FILE="$SANDBOX/identity.conf" \
            GATE_SDK_GIT_EMAIL_FILE="$SANDBOX/git-config-email" \
            GATE_SDK_GIT_REMOTES_FILE="$SANDBOX/git-remotes" \
            GATE_SDK_GH_HOSTS_FILE="$hosts" \
            GATE_SDK_GH_HOST="host.example"
        gate_run check-identity "$DIR/checks" 2>&1
    )"; rc=$?
    if [[ "$rc" -ne "$want" ]]; then
        echo "  FAIL [$label]: want exit $want, got $rc -- $out"; fails=$((fails + 1)); return
    fi
    if [[ -n "$sub" ]] && ! grep -qF -- "$sub" <<<"$out"; then
        echo "  FAIL [$label]: exit $rc OK but output lacks '$sub':"; printf '    %s\n' "$out"
        fails=$((fails + 1))
    fi
}

# The whole manifest, so the two established kinds stay clean and the account
# kind is the only axis each case moves.
MANIFEST='email dev@example.com
remote-host origin github.com
gh-account example-dev'

# Posture 1 — absent hosts file at the derived path, the CLI's own config-dir
# variable naming a directory that holds none: clean, and the fail-open caveat is
# named in the clean line rather than left for a reader to infer from a bare `clean`.
export GH_CONFIG_DIR="$SANDBOX/no-cli-config"
check_case "absent-clean-with-caveat" 0 "unverified" "" "$MANIFEST"

# The count in that clean line excludes the expectation it could not verify — a
# clean claiming three matches where one was never read is the false clean the
# caveat exists to prevent.
check_case "absent-count-excludes-unverified" 0 "2 expectation(s) match" "" "$MANIFEST"

# A hosts file the knob names is required, so a mistyped one refuses by name.
check_case "set-hosts-absent-refused" 2 "GATE_SDK_GH_HOSTS_FILE names nothing on disk" \
    "$SANDBOX/nonexistent-hosts.yml" "$MANIFEST"

# Posture 2 — present and unreadable: fail-closed. A directory at the path is
# present and unreadable whatever uid runs the battery, where a chmod-000 file
# is readable by root and would make this case pass vacuously in a container.
mkdir -p "$SANDBOX/hosts-is-a-dir"
check_case "unreadable-fail-closed" 3 "not readable" "$SANDBOX/hosts-is-a-dir" "$MANIFEST"

# Posture 3 — present, no block for the configured host: a violation. The
# manifest says the account should be one thing and this machine is not logged
# in to that host at all, which is inside the manifest's authority.
cat >"$SANDBOX/other-host-only.yml" <<'EOF'
elsewhere.example:
    user: example-dev
EOF
check_case "no-host-block-violation" 1 "carries no block for host.example" \
    "$SANDBOX/other-host-only.yml" "$MANIFEST"

# An unrecognized shape is fail-closed rather than clean — the one posture that
# keeps a CLI config-format change from silently retiring the assertion.
cat >"$SANDBOX/no-user-key.yml" <<'EOF'
host.example:
    git_protocol: ssh
EOF
check_case "unrecognized-shape-fail-closed" 3 "no active-account key" \
    "$SANDBOX/no-user-key.yml" "$MANIFEST"

# The collision the parse is ruled over: `users` is the map of accounts available
# on this machine and the CLI writes it *before* the active-account key, so a
# startswith or substring match on `user` reads a structural key as a login. A
# login literally spelled `user` inside that map is reachable the same way, which
# is why the match is on the exact key token at the block's own indent.
cat >"$SANDBOX/collision.yml" <<'EOF'
host.example:
    users:
        example-dev:
            oauth_token: fixture-token
        user:
            oauth_token: fixture-token
    git_protocol: ssh
    user: example-dev
EOF
check_case "users-map-is-not-read-as-a-login" 0 "3 expectation(s) match" \
    "$SANDBOX/collision.yml" "$MANIFEST"

# The field count is fail-closed by the arm the manifest already had, not by a
# new one — a `gh-account` line carrying a host as well as a login is malformed.
check_case "wrong-field-count-fail-closed" 2 "malformed line(s)" \
    "$SANDBOX/collision.yml" 'gh-account host.example example-dev'

# --- the commit kinds, read live: the ident git would write, in a scratch repo ---
# The pair reaches the kinds through the redirect file; these cases read `git var`
# itself, outside CI's step-aside, so the live arm is the one under test.
REPO="$SANDBOX/repo"
mkdir -p "$REPO"
git -C "$REPO" init -q
git -C "$REPO" config user.name t
git -C "$REPO" config user.email dev@example.com

live_case() {  # $1=label  $2=want-rc  $3=want-substring  $4=manifest body  $5.. = NAME=VALUE env
    local label="$1" want="$2" sub="$3" body="$4"
    shift 4
    printf '%s\n' "$body" >"$SANDBOX/identity.conf"
    local out rc
    out="$(
        cd "$REPO" || exit 3
        unset CI GIT_AUTHOR_NAME GIT_AUTHOR_EMAIL GIT_COMMITTER_NAME GIT_COMMITTER_EMAIL
        gate_env GATE_SDK_IDENTITY_FILE="$SANDBOX/identity.conf" "$@"
        gate_run check-identity "$DIR/checks" 2>&1
    )"; rc=$?
    if [[ "$rc" -ne "$want" ]]; then
        echo "  FAIL [$label]: want exit $want, got $rc -- $out"; fails=$((fails + 1)); return
    fi
    if [[ -n "$sub" ]] && ! grep -qF -- "$sub" <<<"$out"; then
        echo "  FAIL [$label]: exit $rc OK but output lacks '$sub':"; printf '    %s\n' "$out"
        fails=$((fails + 1))
    fi
}

KINDS='author dev@example.com
committer dev@example.com'

live_case "commit-kinds-live-clean" 0 "2 expectation(s) match" "$KINDS"

# The ident environment overrides a matching config, which `user.email` misses.
live_case "author-env-over-config-red" 1 "author: manifest expects 'dev@example.com', a commit made now carries 'other@example.com'" \
    "$KINDS" GIT_AUTHOR_EMAIL=other@example.com

# An ident git cannot form fails the commit too, so the check never passes.
live_case "unformable-ident-exit-3" 3 "git var GIT_AUTHOR_IDENT cannot form an ident" \
    "$KINDS" GIT_AUTHOR_NAME=

# --- the range mode: each commit's stored ident ---
# A git hook running this suite exports the outer commit's author ident, which would outrank the
# scratch repo's config on these commits.
unset GIT_AUTHOR_NAME GIT_AUTHOR_EMAIL GIT_AUTHOR_DATE GIT_COMMITTER_NAME GIT_COMMITTER_EMAIL GIT_COMMITTER_DATE
git -C "$REPO" commit -q --allow-empty -m base
git -C "$REPO" commit -q --allow-empty -m kept
GIT_COMMITTER_EMAIL=foreign@example.com git -C "$REPO" commit -q --allow-empty -m foreign
foreign_short="$(git -C "$REPO" rev-parse --short HEAD)"

run_range() {  # $1=manifest body  $2=range — prints output, returns rc
    printf '%s\n' "$1" >"$SANDBOX/identity.conf"
    (
        cd "$REPO" || exit 3
        gate_env GATE_SDK_IDENTITY_FILE="$SANDBOX/identity.conf" CI=true
        gate_run check-identity "$DIR/checks" --range "$2" 2>&1
    )
}

expect_range() {  # $1=label  $2=want-rc  $3=want-substring  $4=output  $5=rc
    if [[ "$5" -ne "$2" ]]; then
        echo "  FAIL [$1]: want exit $2, got $5 -- $4"; fails=$((fails + 1)); return
    fi
    if [[ -n "$3" ]] && ! grep -qF -- "$3" <<<"$4"; then
        echo "  FAIL [$1]: exit $5 OK but output lacks '$3':"; printf '    %s\n' "$4"
        fails=$((fails + 1))
    fi
}

out="$(run_range "$KINDS" HEAD~2..HEAD~1)"; rc=$?
expect_range "range-matching-clean" 0 "IDENTITY: clean (1 commit(s) in HEAD~2..HEAD~1" "$out" "$rc"

out="$(run_range "$KINDS" HEAD~2..HEAD)"; rc=$?
expect_range "range-foreign-committer-red" 1 "$foreign_short: committer" "$out" "$rc"
if grep -qF -- "@example.com" <<<"$out"; then
    echo "  FAIL [range-record-names-no-email]: a range record printed an email:"; printf '    %s\n' "$out"
    fails=$((fails + 1))
fi
if grep -qF -- "$foreign_short: author" <<<"$out"; then
    echo "  FAIL [range-kinds-judged-apart]: the foreign committer also red its author:"; printf '    %s\n' "$out"
    fails=$((fails + 1))
fi

out="$(run_range "$KINDS" -HEAD)"; rc=$?
expect_range "range-value-opening-dash-refused" 2 "opens '-'" "$out" "$rc"

out="$(run_range "$KINDS" HEAD..HEAD)"; rc=$?
expect_range "range-empty-clean" 0 "not applicable: 0 commits in HEAD..HEAD" "$out" "$rc"

out="$(run_range 'email dev@example.com' HEAD~2..HEAD)"; rc=$?
expect_range "range-no-commit-kind-skipped" 0 "not applicable: no author or committer line" "$out" "$rc"

if [[ "$fails" -gt 0 ]]; then
    echo "check-identity.test.sh: $fails case(s) failed"
    exit 1
fi
echo "check-identity.test.sh: clean (absent clean-with-caveat, count excludes unverified, set hosts file absent refused, unreadable fail-closed, no-host-block red, unrecognized-shape fail-closed, users-map collision, wrong-field-count fail-closed, commit kinds live clean, ident env over config red, unformable ident exit 3, range matching clean, range foreign committer red with no email, range dash refused, range empty clean, range without commit kinds skipped)"
exit 0
