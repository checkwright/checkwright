#!/usr/bin/env bash
# spec: lifecycle-kit/SPEC.md §The filing arm — the arm end-to-end in a sandbox repository: the inbox route seeded and absent, a re-run filing nothing twice, a stub command receiving the four operands, a record of a location and a feature, a failing, a hanging and a missing command, a floor splitting filed from reported, and each exit-2 refusal.
#
# Run by the --run-gate-tests arm (any <tests-dir>/*.test.sh; must exit 0).
set -uo pipefail
source "$(dirname "${BASH_SOURCE[0]}")/../../gate-sdk/lib/test-hermetic.sh"

SANDBOX="$(mktemp -d)"
trap 'rm -rf "$SANDBOX"' EXIT

fails=0
note() { echo "  FAIL [$1]: $2"; fails=$((fails + 1)); }

DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"   # lifecycle-kit/
repo="$SANDBOX/repo"
mkdir -p "$repo/.workflow"
git init -q "$repo"
printf 'one\ntwo\n' >"$repo/a.rs"
git -C "$repo" add a.rs
git -C "$repo" -c user.email=t@example.invalid -c user.name=t -c commit.gpgsign=false commit -q -m seed
rev="$(git -C "$repo" rev-parse HEAD)"
short="${rev:0:12}"
INBOX="$repo/.workflow/gap-inbox.md"

record() {  # $1=file  $2..=finding values
    local f="$repo/$1" x
    printf '# audit-findings v1\nclass: weekly\nrev: %s\nverdict: findings\n' "$rev" >"$f"
    shift
    for x in "$@"; do printf 'finding: %s\n' "$x" >>"$f"; done
}

run() {  # $1=cwd  $2.. = NAME=VALUE env, then -- then the arm's argv
    local cwd="$1"
    shift
    local -a env=()
    while [[ $# -gt 0 && "$1" != "--" ]]; do env+=("$1"); shift; done
    shift
    ( cd "$cwd" && gate_env "${env[@]}" && gate_arm_run --audit-file "$@" 2>&1 )
}

expect() {  # $1=label  $2=want-rc  $3=got-rc  $4=want-substring  $5=output
    if [[ "$3" -ne "$2" ]]; then note "$1" "want exit $2, got $3 -- $5"; return; fi
    [[ -z "$4" ]] || grep -qF -- "$4" <<<"$5" || note "$1" "output lacks '$4': $5"
}

# --- the inbox route: an absent inbox is seeded, each finding one bullet, a re-run files nothing ---
record two.txt "a.rs:1 an unchecked read" "a.rs:2 a stale count"
out="$(run "$repo" -- two.txt)"; rc=$?
expect inbox-absent 0 "$rc" "audit-file: 2 filed, 0 reported" "$out"
grep -q '^# contract: lifecycle-kit/SPEC.md §The committed gap inbox' "$INBOX" || note inbox-seeded "the absent inbox was not seeded with its contract header"
grep -qF "— audit weekly: a.rs:1 an unchecked read (rev $short)" "$INBOX" || note inbox-bullet "the bullet's prose is not the stated shape: $(cat "$INBOX")"
out="$(run "$repo" -- two.txt)"; rc=$?
expect inbox-rerun 0 "$rc" "audit-file: 0 filed, 0 reported" "$out"
grep -qF "already filed: weekly a.rs:2" <<<"$out" || note inbox-rerun-names "a skipped finding was not named: $out"
[[ "$(grep -c '^- ' "$INBOX")" -eq 2 ]] || note inbox-rerun-count "a re-run filed a finding twice"
record three.txt "a.rs:1 an unchecked read" "a.rs:1 a new reading"
out="$(run "$repo" -- three.txt)"; rc=$?
expect inbox-appends 0 "$rc" "audit-file: 1 filed, 0 reported" "$out"
( cd "$repo" && gate_env LIFECYCLE_KIT_GAP_INBOX_FILE=.workflow/gap-inbox.md && gate_run check-gap-inbox-neutrality "$DIR/checks" >/dev/null 2>&1 ) \
    || note inbox-neutral "the filed bullets fail check-gap-inbox-neutrality"
record broken.txt "a.rs:1 a fourth reading" "a.rs:2 one"$'\r'"two"
before="$(cksum <"$INBOX")"
out="$(run "$repo" -- broken.txt)"; rc=$?
expect inbox-line-break 2 "$rc" "a field holds a line break" "$out"
[[ "$(cksum <"$INBOX")" == "$before" ]] || note inbox-line-break-kept "a refused record filed its first finding"

# --- a command: the four operands after the argv, run from the toplevel ---
cat >"$SANDBOX/stub.sh" <<'EOF'
#!/usr/bin/env bash
printf '%s|' "$PWD" "$@" >>"${0%/*}/calls.txt"
printf '\n' >>"${0%/*}/calls.txt"
EOF
printf 'LIFECYCLE_KIT_AUDIT_FILE_CMD[] = bash\nLIFECYCLE_KIT_AUDIT_FILE_CMD[] = %s\nLIFECYCLE_KIT_AUDIT_FILE_CMD[] = --tracker\n' "$SANDBOX/stub.sh" >"$SANDBOX/cmd.knobs"
mkdir -p "$repo/sub"
cp "$repo/two.txt" "$repo/sub/two.txt"
out="$(run "$repo/sub" "LIFECYCLE_KIT_KNOB_FILE=$SANDBOX/cmd.knobs" -- two.txt)"; rc=$?
expect cmd-files 0 "$rc" "filed: weekly a.rs:2" "$out"
grep -qxF "$repo|--tracker|weekly|$rev|a.rs:1|an unchecked read|" "$SANDBOX/calls.txt" \
    || note cmd-operands "the stub did not receive the toplevel and the four operands: $(cat "$SANDBOX/calls.txt")"

# --- a record of both subjects: filed whole, each subject in the record's own spelling ---
record both.txt "a.rs:2 a location" "feature:arm/--emit%20audit-due unused no caller"
out="$(run "$repo" -- both.txt)"; rc=$?
expect both-inbox 0 "$rc" "filed: weekly feature:arm/--emit%20audit-due" "$out"
grep -qF "audit-file: 2 filed, 0 reported" <<<"$out" || note both-whole "the record was not filed whole: $out"
grep -qF "— audit weekly: feature:arm/--emit%20audit-due unused no caller (rev $short)" "$INBOX" || note both-bullet "the feature's bullet is not the stated shape: $(cat "$INBOX")"
out="$(run "$repo" -- both.txt)"; rc=$?
expect both-rerun 0 "$rc" "already filed: weekly feature:arm/--emit%20audit-due" "$out"
out="$(run "$repo" "LIFECYCLE_KIT_KNOB_FILE=$SANDBOX/cmd.knobs" -- both.txt)"; rc=$?
expect both-cmd 0 "$rc" "audit-file: 2 filed, 0 reported" "$out"
grep -qxF "$repo|--tracker|weekly|$rev|feature:arm/--emit%20audit-due|unused no caller|" "$SANDBOX/calls.txt" \
    || note both-operand "the stub did not receive the feature as its third operand: $(cat "$SANDBOX/calls.txt")"

printf '#!/usr/bin/env bash\nsleep 30\n' >"$SANDBOX/hang.sh"
for c in "false:exited 1" "/nonexistent/filer:could not run" "$SANDBOX/hang.sh:outlived its 1-second bound"; do
    if [[ "$c" == "$SANDBOX/hang.sh:"* ]]; then
        printf 'LIFECYCLE_KIT_AUDIT_FILE_CMD[] = bash\nLIFECYCLE_KIT_AUDIT_FILE_CMD[] = %s\n' "$SANDBOX/hang.sh" >"$SANDBOX/bad.knobs"
    else
        printf 'LIFECYCLE_KIT_AUDIT_FILE_CMD[] = %s\n' "${c%%:*}" >"$SANDBOX/bad.knobs"
    fi
    out="$(run "$repo" "LIFECYCLE_KIT_KNOB_FILE=$SANDBOX/bad.knobs" LIFECYCLE_KIT_AUDIT_FILE_TIMEOUT=1 -- two.txt)"; rc=$?
    expect "cmd-${c##*/}" 3 "$rc" "${c##*:}" "$out"
    grep -qF "for a.rs:1" <<<"$out" || note "cmd-${c##*/}-names" "the error does not name the finding it stopped at: $out"
done

# --- a floor splits filed from reported ---
printf 'LIFECYCLE_KIT_AUDIT_SEVERITIES[] = low\nLIFECYCLE_KIT_AUDIT_SEVERITIES[] = high\nLIFECYCLE_KIT_AUDIT_FILE_FLOOR = high\n' >"$SANDBOX/floor.knobs"
record ranked.txt "a.rs:1 low a nit" "a.rs:2 high a leak"
out="$(run "$repo" "LIFECYCLE_KIT_KNOB_FILE=$SANDBOX/floor.knobs" -- ranked.txt)"; rc=$?
expect floor 0 "$rc" "audit-file: 1 filed, 1 reported" "$out"
grep -qF "report: weekly a.rs:1 low a nit" <<<"$out" || note floor-report "the finding below the floor printed no report line: $out"
grep -qF "a.rs:1 low a nit" "$INBOX" && note floor-unfiled "a finding below the floor was filed"
record unranked.txt "a.rs:1 a nit"
out="$(run "$repo" "LIFECYCLE_KIT_KNOB_FILE=$SANDBOX/floor.knobs" -- unranked.txt)"; rc=$?
expect floor-unranked 2 "$rc" "nothing is filed" "$out"

# --- the exit-2 refusals ---
out="$(run "$repo" --)"; rc=$?
expect no-operand 2 "$rc" "usage: --audit-file" "$out"
printf '# audit-findings v1\nclass: weekly\nrev: %s\nverdict: maybe\n' "$rev" >"$repo/bad-verdict.txt"
out="$(run "$repo" -- bad-verdict.txt)"; rc=$?
expect refused-record 2 "$rc" "verdict 'maybe' is not in" "$out"
out="$(run "$repo" LIFECYCLE_KIT_GAP_INBOX_FILE= -- two.txt)"; rc=$?
expect empty-inbox-knob 2 "$rc" "LIFECYCLE_KIT_GAP_INBOX_FILE is empty" "$out"
git -C "$repo" worktree add -q "$SANDBOX/wt" 2>/dev/null
cp "$repo/two.txt" "$SANDBOX/wt/two.txt"
out="$(run "$SANDBOX/wt" -- two.txt)"; rc=$?
expect linked-worktree 2 "$rc" "linked worktree" "$out"
out="$(run "$repo" -- absent.txt)"; rc=$?
expect unreadable-record 3 "$rc" "record not readable" "$out"

[[ "$fails" -eq 0 ]] || { echo "audit-file.test: $fails assertion(s) failed"; exit 1; }
echo "audit-file.test: clean (the inbox route seeded and appended, a re-run filing nothing twice, the bullets neutral; a stub command given the toplevel and four operands; a record of a location and a feature filed whole on both routes; a failing, a missing and a hanging command at exit 3 naming their finding; a floor splitting filed from reported and refusing an unranked note; no operand, a refused record, an empty inbox knob and a linked worktree at exit 2, an unreadable record at 3)"
exit 0
