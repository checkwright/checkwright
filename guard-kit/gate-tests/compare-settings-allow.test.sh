#!/usr/bin/env bash
# spec: guard-kit/SPEC.md §compare-settings-allow — the breadth question is guard::allow_match with its arguments swapped, so a local glob that auto-allows a configured probe is reported with that probe as its witness; an empty probe set omits the section entirely rather than printing a clean line, which is what keeps a consumer that declared no vocabulary from reading silence as coverage
set -uo pipefail
source "$(dirname "${BASH_SOURCE[0]}")/../../gate-sdk/lib/test-hermetic.sh"

cd "$(git rev-parse --show-toplevel 2>/dev/null || pwd)" || exit 2
# The subject is the arm, reached through the shipped front-end a consumer invokes. No `jq`
# precondition rides along:
# the arm reads both allow lists in-crate, and the sandbox JSON below is written with printf, so
# refusing a runnable suite on a machine that no longer needs the tool would be a false dividend.
CMP="gate-sdk/bin/run-gates.sh"
CMP_ARM=(--emit compare-settings-allow)
[[ -f "$CMP" ]] || { echo "compare-settings-allow.test: front-end not found: $CMP"; exit 2; }

sb="$(mktemp -d)"
trap 'rm -rf "$sb"' EXIT
mkdir -p "$sb/.claude"
printf '%s\n' '{ "permissions": { "allow": ["Bash(git status)"] } }' \
    > "$sb/.claude/settings.json"

fails=0
assert_has()    { grep -qF -- "$2" <<<"$3" || { echo "FAIL [$1]: expected present: $2"; fails=$((fails + 1)); }; }
assert_absent() { grep -qF -- "$2" <<<"$3" && { echo "FAIL [$1]: expected absent: $2"; fails=$((fails + 1)); }; return 0; }

# The consumer config is a sandbox file so this repo's own probe array cannot leak in, and the
# user-level file and the home are the sandbox's so no case reads the machine's own.
USER_FILE="$sb/home/none.json"
run() {
    local overlay="$1" cfg="$2"; shift 2
    GUARD_KIT_KNOB_FILE="$cfg" \
    GUARD_KIT_SETTINGS="$sb/.claude/settings.json" \
    HOME="$sb/home" CLAUDE_CONFIG_DIR="$sb/home/.claude" \
    DELEGATION_KIT_AGENT_DIR="$sb/agents" \
    GUARD_KIT_SETTINGS_USER="$USER_FILE" \
    GUARD_KIT_SETTINGS_LOCAL="$overlay" bash "$CMP" "${CMP_ARM[@]}" "$@"
}
run_user() { USER_FILE="$1" run "$sb/does-not-exist.json" "${2:-$sb/empty.knobs}"; }

printf '%s\n' '{ "permissions": { "allow": ["Bash(git *)"] } }' > "$sb/broad.json"
printf '%s\n' '{ "permissions": { "allow": ["Bash(git fetch --dry-run)"] } }' > "$sb/narrow.json"

printf '%s\n' 'GUARD_KIT_BREADTH_PROBES[] = Bash(git reset --hard)' > "$sb/probes.knobs"
printf '%s\n' '# no probes declared' > "$sb/empty.knobs"

# The declaration is keyed on the exact local allow-rule string; 'off-by-one.knobs'
# differs from the overlay entry by one character and must not silence it.
two_probes=$'GUARD_KIT_BREADTH_PROBES[] = Bash(git reset --hard)\nGUARD_KIT_BREADTH_PROBES[] = Bash(gh repo delete)'
{
    printf '%s\n' "$two_probes"
    printf '%s\n' 'GUARD_KIT_BREADTH_DECLARED[Bash(git *)] = sandbox repo, every git write is disposable'
} > "$sb/declared.knobs"
{
    printf '%s\n' "$two_probes"
    printf '%s\n' 'GUARD_KIT_BREADTH_DECLARED[Bash(git*)] = one character off the overlay entry'
} > "$sb/off-by-one.knobs"

printf '%s\n' '{ "permissions": { "allow": ["Bash(git *)", "Bash(gh *)"] } }' > "$sb/mixed.json"

# Firing probe: the blanket glob auto-allows the destructive probe, reported with its witness.
firing="$(run "$sb/broad.json" "$sb/probes.knobs")"
assert_has firing-section  'settings allowlist breadth' "$firing"
assert_has firing-glob     'Bash(git *)' "$firing"
assert_has firing-witness  'Bash(git reset --hard)' "$firing"

# Non-firing probe: a narrow local entry auto-allows nothing in the probe set.
nonfiring="$(run "$sb/narrow.json" "$sb/probes.knobs")"
assert_has nonfiring-section 'settings allowlist breadth' "$nonfiring"
assert_has nonfiring-clean   'no over-broad local entries' "$nonfiring"

# Empty knob: the section is omitted entirely, not printed clean.
silent="$(run "$sb/broad.json" "$sb/empty.knobs")"
assert_absent empty-knob-silent 'settings allowlist breadth' "$silent"
assert_has    empty-knob-redundancy 'settings allowlist redundancy' "$silent"

# --count carries both counts: redundancy first, breadth second.
c_firing="$(run "$sb/broad.json" "$sb/probes.knobs" --count)"
[[ "$c_firing" == "0 1" ]] || { echo "FAIL [count-firing]: expected '0 1', got '$c_firing'"; fails=$((fails + 1)); }
c_empty="$(run "$sb/broad.json" "$sb/empty.knobs" --count)"
[[ "$c_empty" == "0 0" ]] || { echo "FAIL [count-empty]: expected '0 0', got '$c_empty'"; fails=$((fails + 1)); }

# No overlay at all: the pre-existing early path keeps the same two-field count shape.
c_absent="$(run "$sb/does-not-exist.json" "$sb/probes.knobs" --count)"
[[ "$c_absent" == "0 0" ]] || { echo "FAIL [count-absent]: expected '0 0', got '$c_absent'"; fails=$((fails + 1)); }

# Empty declaration map (every case above): the declared subsection is absent too.
assert_absent empty-declared-silent 'advisory — declared intended' "$firing"

# An over-broad set that is entirely declared: the declared section prints with its
# reason, and no narrowing section and no false clean line appear.
all_declared="$(run "$sb/broad.json" "$sb/declared.knobs")"
assert_has    all-declared-section  'advisory — declared intended' "$all_declared"
assert_has    all-declared-reason   'sandbox repo, every git write is disposable' "$all_declared"
assert_absent all-declared-narrow   'advisory — narrowing candidates' "$all_declared"
assert_absent all-declared-clean    'no over-broad local entries' "$all_declared"

# A mixed set: the declared entry leaves the narrowing set, the undeclared one stays.
mixed="$(run "$sb/mixed.json" "$sb/declared.knobs")"
assert_has mixed-narrowing 'advisory — narrowing candidates' "$mixed"
assert_has mixed-undeclared 'Bash(gh *)  ⊇  Bash(gh repo delete)' "$mixed"
assert_has mixed-declared  'Bash(git *)  ⊇  Bash(git reset --hard)  — sandbox repo' "$mixed"
# The narrowing lane prints the pair bare; only the declared lane appends the reason,
# so an exact whole-line match on the bare pair is the partition assertion.
grep -qxF -- '  Bash(git *)  ⊇  Bash(git reset --hard)' <<<"$mixed" \
    && { echo "FAIL [mixed-partition]: the declared glob is still in the narrowing set"; fails=$((fails + 1)); }

# --count: the breadth number counts narrowing candidates, so the declared entry is excluded.
c_mixed="$(run "$sb/mixed.json" "$sb/declared.knobs" --count)"
[[ "$c_mixed" == "0 1" ]] || { echo "FAIL [count-declared]: expected '0 1', got '$c_mixed'"; fails=$((fails + 1)); }

# Exactness: a declaration one character off the overlay entry silences nothing.
off="$(run "$sb/broad.json" "$sb/off-by-one.knobs")"
assert_has    off-by-one-narrowing 'advisory — narrowing candidates' "$off"
assert_has    off-by-one-entry     'Bash(git *)  ⊇  Bash(git reset --hard)' "$off"
assert_absent off-by-one-declared  'advisory — declared intended' "$off"

# Dead path: a literal .sh grant that does not resolve from the repository root is listed; one
# that resolves is not.
printf '%s\n' '{ "permissions": { "allow": ["Bash(bash gate-sdk/bin/run-gates.sh)", "Bash(bash scripts/no-such-script.sh)"] } }' \
    > "$sb/dead.json"
dead="$(run "$sb/dead.json" "$sb/empty.knobs")"
assert_has    dead-path-section 'settings allowlist dead paths' "$dead"
assert_has    dead-path-listed  'Bash(bash scripts/no-such-script.sh) — no such file: scripts/no-such-script.sh' "$dead"
assert_absent dead-path-live    'Bash(bash gate-sdk/bin/run-gates.sh) — no such file' "$dead"

# The user-level section. A file holding one finding of each class lists them all, with the live
# or harmless twin beside each left out.
user_head='=== user-level settings (advisory — review candidates) ==='
mkdir -p "$sb/home/.git" "$sb/home/.claude" "$sb/home/bin" "$sb/home/proj/.git" "$sb/agents"
printf '%s\n' '#!/bin/sh' > "$sb/home/bin/live.sh"
for ttl in 5m 1h; do
    printf -- '---\nname: a%s\nexperimental:\n  cacheTtl: %s\n---\n' "$ttl" "$ttl" > "$sb/agents/a$ttl.md"
done
cat > "$sb/findings.json" <<'JSON'
{
  "permissions": { "allow": [
    "Bash(~/bin/gone.sh)", "Bash(~/bin/live.sh)", "Bash(bash scripts/no-such-script.sh)",
    "Bash(sed -n *)", "Bash(sort:*)", "Bash(find *)", "Bash(grep *)", "Bash(sort a.txt)",
    "PowerShell(RG *)", "PowerShell(grep *)", "Bash(git -C ~/proj log)"
  ] },
  "autoMode": { "allow": ["Reads are fine"], "soft_deny": ["$defaults", "Ask first"] },
  "effortLevel": "low", "autoCompactWindow": 9,
  "modelSettings": { "m1": { "effortLevel": "high", "autoCompactWindow": 9 } },
  "subagentPromptCacheTtl": "1h"
}
JSON
printf '%s\n' '{ "permissions": { "allow": ["Bash(~/bin/live.sh)", "Bash(grep *)"] }, "autoMode": { "allow": ["$defaults"] }, "effortLevel": "low", "modelSettings": { "m1": { "effortLevel": "low" } } }' \
    > "$sb/sound.json"

found="$(run_user "$sb/findings.json")"
assert_has    user-no-overlay       "$user_head" "$found"
assert_has    user-counts           "8 finding(s) in $sb/findings.json (11 allow rule(s) read, 2 script path(s) checked, 1 relative one(s) skipped)" "$found"
assert_has    user-dead             'Bash(~/bin/gone.sh) — no such file: ~/bin/gone.sh' "$found"
assert_absent user-dead-live        'Bash(~/bin/live.sh)' "$found"
assert_absent user-dead-relative    'scripts/no-such-script.sh' "$found"
assert_has    user-write-sed        'Bash(sed -n *) — also grants: -i, --in-place' "$found"
assert_has    user-write-prefix     'Bash(sort:*) — also grants: ' "$found"
assert_has    user-write-ps         'PowerShell(RG *) — also grants: --pre' "$found"
assert_absent user-write-ps-none    'PowerShell(grep *)' "$found"
assert_absent user-write-find       'Bash(find *)' "$found"
assert_absent user-write-none       'Bash(grep *)' "$found"
assert_absent user-write-exact      'Bash(sort a.txt)' "$found"
assert_has    user-lost             'autoMode.allow — holds no $defaults' "$found"
assert_absent user-lost-spliced     'autoMode.soft_deny' "$found"
assert_has    user-shadowed-model   'effortLevel "low" — replaced for m1 by modelSettings["m1"]: "high"' "$found"
assert_absent user-shadowed-equal   'autoCompactWindow' "$found"
assert_has    user-shadowed-ttl     "$sb/agents/a5m.md (5m) — replaced by subagentPromptCacheTtl: 1h" "$found"
assert_absent user-shadowed-ttl-eq  'a1h.md' "$found"
assert_has    user-project          "Bash(git -C ~/proj log) — inside the repository $sb/home/proj" "$found"

sound="$(run_user "$sb/sound.json")"
assert_has user-clean "no findings in $sb/sound.json (2 allow rule(s) read, 1 script path(s) checked, 0 relative one(s) skipped)" "$sound"

# A breadth declaration and a forms declaration each reach the write-form class.
printf '%s\n' 'GUARD_KIT_BREADTH_DECLARED[Bash(sed -n *)] = the edits are meant' 'GUARD_KIT_RO_FORMS[sort] = none' > "$sb/user.knobs"
ruled="$(run_user "$sb/findings.json" "$sb/user.knobs")"
assert_has    user-declared     'Bash(sed -n *) — the edits are meant' "$ruled"
assert_absent user-declared-out 'Bash(sed -n *) — also grants' "$ruled"
assert_absent user-forms        'Bash(sort:*)' "$ruled"

# With an overlay the section closes the report; `off` omits it; the default is the config home's own.
assert_has user-with-overlay "$user_head" "$(USER_FILE="$sb/findings.json" run "$sb/broad.json" "$sb/probes.knobs")"
assert_absent user-off 'user-level settings' "$(run_user off)"
printf '%s\n' '{ "permissions": { "allow": ["Bash(rg *)"] } }' > "$sb/home/.claude/settings.json"
assert_has user-default "in $sb/home/.claude/settings.json (1 allow rule(s) read" "$(run_user '')"
cp "$sb/sound.json" "$sb/home/sound.json"
# shellcheck disable=SC2088  # the arm expands the literal `~/`, not this shell
assert_has user-home-led "no findings in $sb/home/sound.json" "$(run_user '~/sound.json')"

# Neither an absent nor an unreadable file prints a clean line or changes the exit code.
printf '%s\n' '{ "permissions": ' > "$sb/torn.json"
printf '%s\n' '["Bash(ls)"]' > "$sb/array.json"
for f in none:"no $sb/none.json — nothing to read" torn:"cannot read $sb/torn.json" array:"cannot read $sb/array.json"; do
    got="$(run_user "$sb/${f%%:*}.json")"; rc=$?
    assert_has "user-${f%%:*}" "${f#*:}" "$got"
    assert_absent "user-${f%%:*}-clean" 'no findings in' "$got"
    [[ "$rc" -eq 0 ]] || { echo "FAIL [user-${f%%:*}-exit]: expected 0, got $rc"; fails=$((fails + 1)); }
done
c_user="$(USER_FILE="$sb/findings.json" run "$sb/mixed.json" "$sb/declared.knobs" --count)"
[[ "$c_user" == "0 1" ]] || { echo "FAIL [count-user]: expected '0 1', got '$c_user'"; fails=$((fails + 1)); }

[[ "$fails" -eq 0 ]] || { echo "compare-settings-allow.test: $fails assertion(s) failed"; exit 1; }
echo "compare-settings-allow.test: clean (a firing probe names its witnessing glob, a non-firing probe reports clean, an empty probe set omits the section, a declared breadth moves out of the narrowing set and out of --count, an exactness miss silences nothing, a dead literal script grant is listed while a live one is not, and the user-level section lists each class of finding with no overlay needed, leaves the sound twin of each out, reads no file under off, and never moves --count or the exit code)"
exit 0
