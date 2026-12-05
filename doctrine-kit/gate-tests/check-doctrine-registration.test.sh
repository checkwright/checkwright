#!/usr/bin/env bash
# Behavioral test of check-doctrine-registration — the scenarios the
# one-pair good/bad harness cannot hold. The good/bad fixture pair covers the
# lockstep-clean case and the digest-missing-a-rule case (assertion B); the
# harness admits one bad/ dir, so this drives the digest-extra-line case
# (assertion C), another kit's marker block under the heading skipped, a heading inside it bounding no section,
# and an unpaired one graded, the declared-trim case (assertion B satisfied by a trim marker),
# the link-absent case (assertion A), the craft-trailer cases (assertion D:
# untagged and malformed), the digest-trailer cases (assertion E: untrailered,
# doubled and empty), the bullet-text cases (assertion F: a hand-edited summary,
# and the rule assertion E already owns being skipped rather than double-reported),
# the four fail-closed exits, and a stage map naming a stage no craft trailer routes
# to, which the kit validator refuses before the gate reads a file.
#
# Run by the --run-gate-tests arm (any <tests-dir>/*.test.sh; must exit 0).
set -uo pipefail
source "$(dirname "${BASH_SOURCE[0]}")/../../gate-sdk/lib/test-hermetic.sh"

DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"   # doctrine-kit/
SANDBOX="$(mktemp -d)"
trap 'rm -rf "$SANDBOX"' EXIT

fails=0

check_case() {  # $1=label  $2=sandbox-dir  $3=want-rc  $4=want-substring
    local out rc
    out="$(cd "$2" && gate_run check-doctrine-registration "$DIR/checks" AGENT.md DOCTRINE.md 2>&1)"; rc=$?
    if [[ "$rc" -ne "$3" ]]; then
        echo "  FAIL [$1]: want exit $3, got $rc -- $out"; fails=$((fails + 1)); return
    fi
    if [[ -n "$4" ]] && ! grep -qF -- "$4" <<<"$out"; then
        echo "  FAIL [$1]: exit $rc OK but output lacks '$4':"; printf '    %s\n' "$out"
        fails=$((fails + 1))
    fi
}

# A three-rule doctrine reused across cases (an engineering-craft rule sits
# outside the methodology section, so the digest never owes it a bullet).
write_doctrine() {  # $1=dir
    cat >"$1/DOCTRINE.md" <<'EOF'
# DOCTRINE.md — fixture doctrine

## Methodology-maintenance rules

1. **Content-tiering / SSOT.** One content tier per surface.
   *Digest:* one tier per surface.
2. **Enforcement-first.** The fix and the gate land in one unit.
   *Digest:* fix and gate in one unit.
3. **De-literalization.** Prose cites names; code owns values.
   *Digest:* prose cites names.

## Engineering-craft rules

4. **Rename is a full-surface sweep.** Behind the link — never digested.
   *Stages:* build
EOF
}

# --- extra: a digest bullet that owns no doctrine rule (assertion C) ---
x="$SANDBOX/extra"; mkdir -p "$x"; write_doctrine "$x"
cat >"$x/AGENT.md" <<'EOF'
# Agent (fixture)

## Delivery doctrine

Rules live in [DOCTRINE.md](DOCTRINE.md) — re-vendor to upgrade.

- **Content-tiering / SSOT** — one tier per surface.
- **Enforcement-first** — fix and gate in one unit.
- **De-literalization** — prose cites names.
- **Ghost rule** — a bullet the doctrine retired but the digest kept.
EOF
check_case "digest-extra-line" "$x" 1 "digest bullet owns no doctrine rule: Ghost rule"

# --- foreign-block: another kit's marker block appended under the digest heading is
# kit-written content, never digest content, so its bold bullets own no rule and are not read
o="$SANDBOX/foreign"; mkdir -p "$o"; write_doctrine "$o"
cat >"$o/AGENT.md" <<'EOF'
# Agent (fixture)

## Delivery doctrine

Rules live in [DOCTRINE.md](DOCTRINE.md) — re-vendor to upgrade.

- **Content-tiering / SSOT** — one tier per surface.
- **Enforcement-first** — fix and gate in one unit.
- **De-literalization** — prose cites names.

<!-- lifecycle-kit:begin -->
- **Gap capture (any mid-iteration session):** a bullet another kit's installer wrote.
<!-- lifecycle-kit:end -->
EOF
check_case "foreign-block-skipped" "$o" 0 "DOCTRINE-REGISTRATION: clean"

# --- foreign-unpaired: a begin marker with no end bounds nothing, so the bullet under it is
# graded as digest content (assertion C) rather than silently skipped
q="$SANDBOX/unpaired"; mkdir -p "$q"; cp "$o/DOCTRINE.md" "$q/"
grep -v 'lifecycle-kit:end' "$o/AGENT.md" >"$q/AGENT.md"
check_case "foreign-unpaired-graded" "$q" 1 "digest bullet owns no doctrine rule: Gap capture (any mid-iteration session):"

# --- foreign-heading: a heading inside another kit's block ends no section, so a bullet
# after the block is still graded as digest content (assertion C)
h="$SANDBOX/foreign-heading"; mkdir -p "$h"; write_doctrine "$h"
cat >"$h/AGENT.md" <<'EOF'
# Agent (fixture)

## Delivery doctrine

Rules live in [DOCTRINE.md](DOCTRINE.md) — re-vendor to upgrade.

- **Content-tiering / SSOT** — one tier per surface.
- **Enforcement-first** — fix and gate in one unit.

<!-- lifecycle-kit:begin -->
## Lifecycle
- **Gap capture (any mid-iteration session):** a bullet another kit's installer wrote.
<!-- lifecycle-kit:end -->

- **De-literalization** — prose cites names.
- **Ghost rule** — a bullet the doctrine retired but the digest kept.
EOF
check_case "foreign-heading-bounds-nothing" "$h" 1 "digest bullet owns no doctrine rule: Ghost rule"

# --- trim: an absent rule declared via a trim marker (assertion B satisfied) ---
t="$SANDBOX/trim"; mkdir -p "$t"; write_doctrine "$t"
cat >"$t/AGENT.md" <<'EOF'
# Agent (fixture)

## Delivery doctrine

Rules live in [DOCTRINE.md](DOCTRINE.md) — re-vendor to upgrade.

- **Content-tiering / SSOT** — one tier per surface.
- **Enforcement-first** — fix and gate in one unit.
<!-- doctrine-digest-trim: De-literalization — this consumer keeps it behind the link -->
EOF
check_case "declared-trim-clean" "$t" 0 "1 declared trim(s)"

# --- link-absent: no markdown link to the doctrine file (assertion A) ---
l="$SANDBOX/nolink"; mkdir -p "$l"; write_doctrine "$l"
cat >"$l/AGENT.md" <<'EOF'
# Agent (fixture)

## Delivery doctrine

The doctrine reference block was never installed — no link.
EOF
check_case "link-absent" "$l" 1 "carries no markdown link to the doctrine file"

# --- fail-closed: the doctrine file is missing ---
d="$SANDBOX/nodoctrine"; mkdir -p "$d"
cat >"$d/AGENT.md" <<'EOF'
# Agent (fixture)

## Delivery doctrine

Rules live in [DOCTRINE.md](DOCTRINE.md) — re-vendor to upgrade.

- **Content-tiering / SSOT** — one tier per surface.
EOF
check_case "doctrine-missing-failclosed" "$d" 2 "doctrine file not found"

# --- fail-closed: the digest section heading is absent ---
s="$SANDBOX/nosection"; mkdir -p "$s"; write_doctrine "$s"
cat >"$s/AGENT.md" <<'EOF'
# Agent (fixture)

## Resident rules

Rules live in [DOCTRINE.md](DOCTRINE.md) — the link is present, but there is no
digest section under the configured heading.
EOF
check_case "digest-section-missing-failclosed" "$s" 2 "DOCTRINE_KIT_DIGEST_SECTION"

# --- fail-closed: the doctrine's methodology section is absent ---
m="$SANDBOX/nomethod"; mkdir -p "$m"
cat >"$m/DOCTRINE.md" <<'EOF'
# DOCTRINE.md — fixture doctrine

## Engineering-craft rules

1. **Rename is a full-surface sweep.** No methodology section at all.
EOF
cat >"$m/AGENT.md" <<'EOF'
# Agent (fixture)

## Delivery doctrine

Rules live in [DOCTRINE.md](DOCTRINE.md) — re-vendor to upgrade.

- **Content-tiering / SSOT** — one tier per surface.
EOF
check_case "methodology-section-missing-failclosed" "$m" 3 "Methodology-maintenance rules"

# A reusable full-digest agent file: all three methodology rules present, so a
# craft-side finding fires alone.
write_full_agent() {  # $1=dir
    cat >"$1/AGENT.md" <<'EOF'
# Agent (fixture)

## Delivery doctrine

Rules live in [DOCTRINE.md](DOCTRINE.md) — re-vendor to upgrade.

- **Content-tiering / SSOT** — one tier per surface.
- **Enforcement-first** — fix and gate in one unit.
- **De-literalization** — prose cites names.
EOF
}

# --- craft-untagged: a craft rule with no *Stages:* trailer (assertion D) ---
u="$SANDBOX/untagged"; mkdir -p "$u"; write_full_agent "$u"
cat >"$u/DOCTRINE.md" <<'EOF'
# DOCTRINE.md — fixture doctrine

## Methodology-maintenance rules

1. **Content-tiering / SSOT.** One content tier per surface.
   *Digest:* one tier per surface.
2. **Enforcement-first.** The fix and the gate land in one unit.
   *Digest:* fix and gate in one unit.
3. **De-literalization.** Prose cites names; code owns values.
   *Digest:* prose cites names.

## Engineering-craft rules

4. **Rename is a full-surface sweep.** Untagged — no *Stages:* trailer.
EOF
check_case "craft-untagged" "$u" 1 "carries 0 *Stages:* trailer(s)"

# --- craft-malformed: a *Stages:* value that breaks the grammar (assertion D) ---
f="$SANDBOX/malformed"; mkdir -p "$f"; write_full_agent "$f"
cat >"$f/DOCTRINE.md" <<'EOF'
# DOCTRINE.md — fixture doctrine

## Methodology-maintenance rules

1. **Content-tiering / SSOT.** One content tier per surface.
   *Digest:* one tier per surface.
2. **Enforcement-first.** The fix and the gate land in one unit.
   *Digest:* fix and gate in one unit.
3. **De-literalization.** Prose cites names; code owns values.
   *Digest:* prose cites names.

## Engineering-craft rules

4. **Rename is a full-surface sweep.** Uppercase stage token.
   *Stages:* Build
EOF
check_case "craft-malformed" "$f" 1 "*Stages:* value is malformed"

# --- fail-closed: the doctrine's engineering-craft section is absent ---
c="$SANDBOX/nocraft"; mkdir -p "$c"; write_full_agent "$c"
cat >"$c/DOCTRINE.md" <<'EOF'
# DOCTRINE.md — fixture doctrine

## Methodology-maintenance rules

1. **Content-tiering / SSOT.** One content tier per surface.
   *Digest:* one tier per surface.
2. **Enforcement-first.** The fix and the gate land in one unit.
   *Digest:* fix and gate in one unit.
3. **De-literalization.** Prose cites names; code owns values.
   *Digest:* prose cites names.
EOF
check_case "craft-section-missing-failclosed" "$c" 3 "Engineering-craft rules"

# --- meth-untrailered: a methodology rule with no *Digest:* trailer (assertion E) ---
# The defect this assertion exists for: the rule reaches the doctrine, the digest
# has nothing to generate its bullet from, and every fresh install ships one short.
n="$SANDBOX/untrailered"; mkdir -p "$n"; write_full_agent "$n"
cat >"$n/DOCTRINE.md" <<'EOF'
# DOCTRINE.md — fixture doctrine

## Methodology-maintenance rules

1. **Content-tiering / SSOT.** One content tier per surface.
   *Digest:* one tier per surface.
2. **Enforcement-first.** The fix and the gate land in one unit.
   *Digest:* fix and gate in one unit.
3. **De-literalization.** Untrailered — no *Digest:* line.

## Engineering-craft rules

4. **Rename is a full-surface sweep.** Behind the link — never digested.
   *Stages:* build
EOF
check_case "meth-untrailered" "$n" 1 "carries 0 *Digest:* trailer(s)"

# --- meth-double-trailer: two *Digest:* trailers on one rule (assertion E) ---
# Two trailers is not a harmless duplicate: the installer would silently pick one
# and the rule's digest line would stop being decidable from the doctrine.
w="$SANDBOX/doubled"; mkdir -p "$w"; write_full_agent "$w"
cat >"$w/DOCTRINE.md" <<'EOF'
# DOCTRINE.md — fixture doctrine

## Methodology-maintenance rules

1. **Content-tiering / SSOT.** One content tier per surface.
   *Digest:* one tier per surface.
2. **Enforcement-first.** The fix and the gate land in one unit.
   *Digest:* fix and gate in one unit.
3. **De-literalization.** Two trailers, so the bullet is undecidable.
   *Digest:* prose cites names.
   *Digest:* code owns values.

## Engineering-craft rules

4. **Rename is a full-surface sweep.** Behind the link — never digested.
   *Stages:* build
EOF
check_case "meth-double-trailer" "$w" 1 "carries 2 *Digest:* trailer(s)"

# --- meth-empty-trailer: a *Digest:* trailer with no summary (assertion E) ---
e="$SANDBOX/emptytrailer"; mkdir -p "$e"; write_full_agent "$e"
cat >"$e/DOCTRINE.md" <<'EOF'
# DOCTRINE.md — fixture doctrine

## Methodology-maintenance rules

1. **Content-tiering / SSOT.** One content tier per surface.
   *Digest:* one tier per surface.
2. **Enforcement-first.** The fix and the gate land in one unit.
   *Digest:* fix and gate in one unit.
3. **De-literalization.** Present but empty — a bullet with no summary.
   *Digest:*

## Engineering-craft rules

4. **Rename is a full-surface sweep.** Behind the link — never digested.
   *Stages:* build
EOF
check_case "meth-empty-trailer" "$e" 1 "*Digest:* value is empty"

# --- digest-text-diverges: a bullet whose name is right and whose text was hand-extended
# (assertion F). The attested defect: the name-only assertions stay green while the next
# --install-doctrine run reverts the wording, so the local edit is lost without a red.
v="$SANDBOX/divergent"; mkdir -p "$v"; write_doctrine "$v"
cat >"$v/AGENT.md" <<'EOF'
# Agent (fixture)

## Delivery doctrine

Rules live in [DOCTRINE.md](DOCTRINE.md) — re-vendor to upgrade.

- **Content-tiering / SSOT** — one tier per surface.
- **Enforcement-first** — fix and gate in one unit.
- **De-literalization** — prose cites names, and this clause was hand-added locally.
EOF
check_case "digest-text-diverges" "$v" 1 "digest bullet's text is not its rule's *Digest:* trailer: De-literalization"

# --- untrailered-text-not-double-reported: assertion E owns a rule whose trailer is
# unreadable, so F skips it rather than reporting the same rule twice.
p="$SANDBOX/skipped"; mkdir -p "$p"
cat >"$p/DOCTRINE.md" <<'EOF'
# DOCTRINE.md — fixture doctrine

## Methodology-maintenance rules

1. **Content-tiering / SSOT.** One content tier per surface.
   *Digest:* one tier per surface.
2. **Enforcement-first.** The fix and the gate land in one unit.
   *Digest:* fix and gate in one unit.
3. **De-literalization.** Untrailered — no *Digest:* line to compare against.

## Engineering-craft rules

4. **Rename is a full-surface sweep.** Behind the link — never digested.
   *Stages:* build
EOF
write_full_agent "$p"
out="$(cd "$p" && gate_run check-doctrine-registration "$DIR/checks" AGENT.md DOCTRINE.md 2>&1)"
if grep -qF "digest bullet's text is not its rule's" <<<"$out"; then
    echo "  FAIL [untrailered-text-not-double-reported]: assertion F reported a rule E already owns:"
    printf '    %s\n' "$out"; fails=$((fails + 1))
fi

# --- a stage map naming a stage no craft trailer routes to refuses the gate over a clean tree ---
s="$SANDBOX/stage-map"; mkdir -p "$s"; cp "$DIR/gate-tests/check-doctrine-registration/good/"*.md "$s/"
printf '%s\n' 'DOCTRINE_KIT_DOCTRINE_FILE = DOCTRINE.md' 'DOCTRINE_KIT_STAGE_MAP[] = code=biuld' >"$SANDBOX/stage-map.knobs"
out="$(cd "$s" && gate_env DOCTRINE_KIT_KNOB_FILE="$SANDBOX/stage-map.knobs" \
    && gate_run check-doctrine-registration "$DIR/checks" AGENT.md DOCTRINE.md 2>&1)"; rc=$?
if [[ "$rc" -ne 2 ]] || ! grep -qF "DOCTRINE_KIT_STAGE_MAP[0] = 'code=biuld' maps the stage 'biuld'" <<<"$out"; then
    echo "  FAIL [stage-map-unknown-stage]: want exit 2 naming the entry, got $rc -- $out"
    fails=$((fails + 1))
fi

if [[ "$fails" -gt 0 ]]; then
    echo "check-doctrine-registration.test.sh: $fails case(s) failed"
    exit 1
fi
echo "check-doctrine-registration.test.sh: clean (extra-line + foreign-block-skipped + foreign-unpaired-graded + foreign-heading-bounds-nothing + declared-trim + link-absent + craft-untagged + craft-malformed + meth-untrailered + meth-double-trailer + meth-empty-trailer + digest-text-diverges + untrailered-text-not-double-reported + 4 fail-closed + stage-map-unknown-stage, 18 cases)"
exit 0
