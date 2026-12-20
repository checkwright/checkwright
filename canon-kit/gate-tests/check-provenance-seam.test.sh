#!/usr/bin/env bash
# Behavioral test of the config-driven paths the one-pair good/bad harness cannot
# hold: the kit-roots-off default, an absent queue file, the _EXTRA marker union,
# the fence skip as an absence (expect.txt asserts presence only), the fail-closed
# config arms, the dated arm beside an attribution, a seam surface's corpus and arm set,
# the corpus kept disjoint from the authority-claim surfaces, the completeness set, and one
# file reached by several spellings.
#
# Run by the --run-gate-tests arm (any <tests-dir>/*.test.sh; must exit 0).
set -uo pipefail
source "$(dirname "${BASH_SOURCE[0]}")/../../gate-sdk/lib/test-hermetic.sh"

DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"   # canon-kit/
SANDBOX="$(mktemp -d)"
trap 'rm -rf "$SANDBOX"' EXIT

fails=0

mkdir -p "$SANDBOX/widget-toolkit"
cat >"$SANDBOX/TASK-QUEUE.md" <<'EOF'
# TASK-QUEUE.md — sandbox queue

## New Features

### sprocket-rework-unit

rework the sprocket.
EOF
cat >"$SANDBOX/widget-toolkit/SPEC.md" <<'EOF'
# widget-toolkit — SPEC

The scan was signed off by the maintainer on 2026-08-12 and stays.

The retry cap is the `sprocket-rework-unit` entry's to settle.

```text
The retry cap is the sprocket-rework-unit entry's, signed off 2026-08-12.
```
EOF
: >"$SANDBOX/off.knobs"
cat >"$SANDBOX/on.knobs" <<'EOF'
CANON_KIT_SCAN_KIT_ROOTS = 1
EOF
cat >"$SANDBOX/extra.knobs" <<'EOF'
CANON_KIT_SCAN_KIT_ROOTS = 1
CANON_KIT_SEAM_AUTHORITY_MARKERS_EXTRA[] = signed off
EOF
cat >"$SANDBOX/badallow.knobs" <<'EOF'
CANON_KIT_SCAN_KIT_ROOTS = 1
CANON_KIT_SEAM_HEX_ALLOW[] = ssh-ed25519
EOF
cat >"$SANDBOX/badere.knobs" <<'EOF'
CANON_KIT_SCAN_KIT_ROOTS = 1
CANON_KIT_SEAM_AUTHORITY_MARKERS_EXTRA[] = (unclosed
EOF

run() {  # $1=knob file  $2..=extra env assignments; prints output, returns rc
    local kf="$1"; shift
    (cd "$SANDBOX" && gate_env GATE_SDK_KIT_DIRS=widget-toolkit CANON_KIT_KNOB_FILE="$kf" "$@" \
        && gate_run check-provenance-seam "$DIR/checks" 2>&1)
}

check_case() {  # $1=label  $2=want-rc  $3=want-substring  $4=output  $5=rc
    if [[ "$5" -ne "$2" ]]; then
        echo "  FAIL [$1]: want exit $2, got $5 -- $4"; fails=$((fails + 1)); return
    fi
    if [[ -n "$3" ]] && ! grep -qF -- "$3" <<<"$4"; then
        echo "  FAIL [$1]: exit $5 OK but output lacks '$3':"; printf '    %s\n' "$4"
        fails=$((fails + 1))
    fi
}

# The default leaves kit roots a dependency's: nothing is scanned, and the clean
# line says why rather than claiming a clean corpus.
out="$(run "$SANDBOX/off.knobs")"; rc=$?
check_case "kit-roots-off" 0 "CANON_KIT_SCAN_KIT_ROOTS is 0" "$out" "$rc"

# The bundled markers do not know "signed off", so the date trips the dated arm and
# the slug trips its own — once each, the fenced copy adding nothing.
out="$(run "$SANDBOX/on.knobs")"; rc=$?
check_case "slug-trips" 1 "widget-toolkit/SPEC.md:5  queue-slug: sprocket-rework-unit" "$out" "$rc"
check_case "dated-trips" 1 "widget-toolkit/SPEC.md:3  dated: 2026-08-12" "$out" "$rc"
if [[ "$(grep -c '  widget-toolkit/SPEC.md:' <<<"$out")" -ne 2 ]]; then
    echo "  FAIL [fence-skipped]: want exactly two findings, the fenced copies adding none:"
    printf '    %s\n' "$out"; fails=$((fails + 1))
fi

# The extra unions onto the bundled base: the consumer's marker now dates an
# attribution, which the dated arm then leaves alone, and the base's slug finding
# still stands beside it.
out="$(run "$SANDBOX/extra.knobs")"; rc=$?
check_case "extra-union" 1 "widget-toolkit/SPEC.md:3  dated-attribution: 2026-08-12 with marker 'signed off'" "$out" "$rc"
check_case "extra-keeps-base" 1 "queue-slug: sprocket-rework-unit" "$out" "$rc"
if grep -qF "  dated: " <<<"$out"; then
    echo "  FAIL [attribution-not-dated]: a sentence the dated-attribution arm reports takes no dated finding:"
    printf '    %s\n' "$out"; fails=$((fails + 1))
fi

# An absent queue file switches the slug arm off and says so; the other arms judge.
mv "$SANDBOX/TASK-QUEUE.md" "$SANDBOX/queue.off"
out="$(run "$SANDBOX/on.knobs")"; rc=$?
check_case "absent-queue-others-judge" 1 "widget-toolkit/SPEC.md:3  dated: 2026-08-12" "$out" "$rc"
cp "$SANDBOX/widget-toolkit/SPEC.md" "$SANDBOX/spec.keep"
grep -v '2026-08-12' "$SANDBOX/spec.keep" >"$SANDBOX/widget-toolkit/SPEC.md"
out="$(run "$SANDBOX/on.knobs")"; rc=$?
check_case "absent-queue" 0 "queue-slug arm off: no queue file" "$out" "$rc"
mv "$SANDBOX/spec.keep" "$SANDBOX/widget-toolkit/SPEC.md"
mv "$SANDBOX/queue.off" "$SANDBOX/TASK-QUEUE.md"

# Fail-closed: a marker that does not compile, an allow element the hex arm could never
# report, and a slug floor that is not positive.
out="$(run "$SANDBOX/badere.knobs")"; rc=$?
check_case "malformed-marker" 2 "does not compile" "$out" "$rc"
out="$(run "$SANDBOX/badallow.knobs")"; rc=$?
check_case "unreportable-allow" 2 "CANON_KIT_SEAM_HEX_ALLOW element 'ssh-ed25519'" "$out" "$rc"
out="$(run "$SANDBOX/on.knobs" CANON_KIT_SEAM_SLUG_MIN_LEN=0)"; rc=$?
check_case "zero-floor" 2 "CANON_KIT_SEAM_SLUG_MIN_LEN" "$out" "$rc"

# A seam surface is the consumer's own by declaration: it is scanned with kit roots
# off, takes the provenance arms, and quoting its own configured roster is no finding.
cat >"$SANDBOX/PUBLIC.md" <<'EOF'
# Public record

The operator ruled on 2026-08-12 that the packer stays.

The generated pages are `gen/a.md` and `gen/b.md`.
EOF
cat >"$SANDBOX/surface.knobs" <<'EOF'
CANON_KIT_SEAM_SURFACE_GLOBS[] = PUBLIC.md
CANON_KIT_MDREF_EXCLUDE[] = gen/a.md
CANON_KIT_MDREF_EXCLUDE[] = gen/b.md
EOF
out="$(run "$SANDBOX/surface.knobs")"; rc=$?
check_case "surface-kit-roots-off" 1 "PUBLIC.md:3  dated-attribution: 2026-08-12" "$out" "$rc"
if grep -qF "consumer-roster: " <<<"$out"; then
    echo "  FAIL [surface-no-roster]: a seam surface quoting its own roster must add no consumer-roster finding:"
    printf '    %s\n' "$out"; fails=$((fails + 1))
fi

# The seam corpus and the authority-claim surfaces are disjoint: a file on both is a
# configuration with no passing wording, refused before a line is read and naming the
# seam knob that put it there beside the claim knob.
mkdir -p "$SANDBOX/notes"
printf '# Notes\n\nPlain.\n' >"$SANDBOX/notes/log.md"
cat >"$SANDBOX/claim-surface.lifecycle" <<'EOF'
LIFECYCLE_KIT_AUTHORITY_CLAIM_GLOBS[] = PUBLIC.md
EOF
cat >"$SANDBOX/claim-kit.lifecycle" <<'EOF'
LIFECYCLE_KIT_AUTHORITY_CLAIM_GLOBS[] = widget-toolkit/*.md
EOF
cat >"$SANDBOX/claim-apart.lifecycle" <<'EOF'
LIFECYCLE_KIT_AUTHORITY_CLAIM_GLOBS[] = notes/*.md
EOF
out="$(run "$SANDBOX/surface.knobs" LIFECYCLE_KIT_KNOB_FILE="$SANDBOX/claim-surface.lifecycle")"; rc=$?
check_case "overlap-surface" 2 "PUBLIC.md — on both surfaces through CANON_KIT_SEAM_SURFACE_GLOBS and LIFECYCLE_KIT_AUTHORITY_CLAIM_GLOBS" "$out" "$rc"
check_case "overlap-help" 2 "help: narrow LIFECYCLE_KIT_AUTHORITY_CLAIM_GLOBS" "$out" "$rc"
out="$(run "$SANDBOX/on.knobs" LIFECYCLE_KIT_KNOB_FILE="$SANDBOX/claim-kit.lifecycle")"; rc=$?
check_case "overlap-kit-spec" 2 "widget-toolkit/SPEC.md — on both surfaces through CANON_KIT_SCAN_KIT_ROOTS" "$out" "$rc"
out="$(run "$SANDBOX/surface.knobs" LIFECYCLE_KIT_KNOB_FILE="$SANDBOX/claim-apart.lifecycle")"; rc=$?
check_case "disjoint-judges" 1 "PUBLIC.md:3  dated-attribution: 2026-08-12" "$out" "$rc"

# The completeness set: with no corpus at all, each tracked file it matches is owed on one of
# the two lists, and an untracked one is named in no output.
UNLISTED="unlisted: on neither CANON_KIT_SEAM_SURFACE_GLOBS nor LIFECYCLE_KIT_AUTHORITY_CLAIM_GLOBS"
mkdir -p "$SANDBOX/pages"
printf '# Open\n\nPlain.\n' >"$SANDBOX/pages/open.md"
printf '# Claim\n\nPlain.\n' >"$SANDBOX/pages/claim.md"
printf '# Kept\n\nPlain.\n' >"$SANDBOX/pages/kept.md"
cat >"$SANDBOX/complete.knobs" <<'EOF'
CANON_KIT_SEAM_COMPLETE_GLOBS[] = pages/*.md
EOF
out="$(run "$SANDBOX/complete.knobs" GIT_CEILING_DIRECTORIES="$(dirname "$SANDBOX")")"; rc=$?
check_case "complete-no-repository" 3 "check-provenance-seam: " "$out" "$rc"

git -C "$SANDBOX" init -q
git -C "$SANDBOX" add pages/open.md pages/claim.md pages/kept.md
printf '# Private\n\nPlain.\n' >"$SANDBOX/pages/private-name.md"
no_private() {  # $1=label  $2=output
    if grep -qF "private-name" <<<"$2"; then
        echo "  FAIL [$1]: an untracked file is named:"; printf '    %s\n' "$2"; fails=$((fails + 1))
    fi
}
out="$(run "$SANDBOX/complete.knobs")"; rc=$?
check_case "unlisted" 1 "  pages/open.md  $UNLISTED" "$out" "$rc"
check_case "unlisted-count" 1 "3 tracked file(s) CANON_KIT_SEAM_COMPLETE_GLOBS matches are on neither list" "$out" "$rc"
check_case "unlisted-help" 1 "help: add the file to CANON_KIT_SEAM_SURFACE_GLOBS" "$out" "$rc"
no_private "unlisted-untracked" "$out"

# One page on the seam list, one on the claim list, one excluded: each settles its finding.
cat >"$SANDBOX/settled.knobs" <<'EOF'
CANON_KIT_SEAM_SURFACE_GLOBS[] = pages/open.md
CANON_KIT_SEAM_COMPLETE_GLOBS[] = pages/*.md
CANON_KIT_SEAM_COMPLETE_EXCLUDE[] = pages/kept.md
EOF
cat >"$SANDBOX/claim-page.lifecycle" <<'EOF'
LIFECYCLE_KIT_AUTHORITY_CLAIM_GLOBS[] = pages/claim.md
EOF
out="$(run "$SANDBOX/settled.knobs" LIFECYCLE_KIT_KNOB_FILE="$SANDBOX/claim-page.lifecycle")"; rc=$?
check_case "settled" 0 "2 tracked file(s) CANON_KIT_SEAM_COMPLETE_GLOBS matches, each on a list" "$out" "$rc"
no_private "settled-untracked" "$out"
out="$(run "$SANDBOX/settled.knobs")"; rc=$?
check_case "claim-page-unlisted" 1 "  pages/claim.md  $UNLISTED" "$out" "$rc"
if [[ "$(grep -cF "$UNLISTED" <<<"$out")" -ne 1 ]]; then
    echo "  FAIL [one-unlisted]: want the one page on no list, and neither the listed nor the excluded one:"
    printf '    %s\n' "$out"; fails=$((fails + 1))
fi

# A glob matching nothing passes, and a set matching only an untracked file counts none.
printf 'CANON_KIT_SEAM_COMPLETE_GLOBS[] = absent/*.md\n' >"$SANDBOX/nothing.knobs"
out="$(run "$SANDBOX/nothing.knobs")"; rc=$?
check_case "matches-nothing" 0 "0 tracked file(s) CANON_KIT_SEAM_COMPLETE_GLOBS matches" "$out" "$rc"
printf 'CANON_KIT_SEAM_COMPLETE_GLOBS[] = pages/private*.md\n' >"$SANDBOX/untracked.knobs"
out="$(run "$SANDBOX/untracked.knobs")"; rc=$?
check_case "untracked-only" 0 "0 tracked file(s) CANON_KIT_SEAM_COMPLETE_GLOBS matches" "$out" "$rc"
no_private "untracked-only-unnamed" "$out"

# A file is one file by whatever spelling reaches it: each list settles a page the completeness
# globs spell another way, the disjoint test meets an overlap, and no page is scanned twice.
spell() { if command -v cygpath >/dev/null 2>&1; then cygpath -m "$1"; else printf '%s' "$1"; fi; }
spelled() {  # $1=seam glob  $2=completeness glob  $3=exclude glob  $4=claim glob; prints output, returns rc
    printf 'CANON_KIT_SEAM_SURFACE_GLOBS[] = %s\nCANON_KIT_SEAM_COMPLETE_GLOBS[] = %s\nCANON_KIT_SEAM_COMPLETE_EXCLUDE[] = %s\n' \
        "$1" "$2" "$3" >"$SANDBOX/spelled.knobs"
    printf 'LIFECYCLE_KIT_AUTHORITY_CLAIM_GLOBS[] = %s\n' "$4" >"$SANDBOX/spelled.lifecycle"
    run "$SANDBOX/spelled.knobs" LIFECYCLE_KIT_KNOB_FILE="$SANDBOX/spelled.lifecycle"
}
root="$(spell "$(cd "$SANDBOX" && pwd -P)")"
for as in "./" "././" "$root/" "pages/../"; do
    out="$(spelled "${as}pages/open.md" "pages/*.md" "${as}pages/kept.md" "${as}pages/claim.md")"; rc=$?
    check_case "lists-spelled ${as/"$root"/<root>}" 0 "2 tracked file(s) CANON_KIT_SEAM_COMPLETE_GLOBS matches, each on a list" "$out" "$rc"
    out="$(spelled "pages/open.md" "${as}pages/*.md" "pages/kept.md" "pages/claim.md")"; rc=$?
    check_case "globs-spelled ${as/"$root"/<root>}" 0 "2 tracked file(s) CANON_KIT_SEAM_COMPLETE_GLOBS matches, each on a list" "$out" "$rc"
    out="$(spelled "${as}pages/open.md" "pages/open.md" "absent.md" "pages/open.md")"; rc=$?
    check_case "overlap-spelled ${as/"$root"/<root>}" 2 "pages/open.md — on both surfaces through CANON_KIT_SEAM_SURFACE_GLOBS" "$out" "$rc"
done
printf 'CANON_KIT_SEAM_SURFACE_GLOBS[] = PUBLIC.md\nCANON_KIT_SEAM_SURFACE_GLOBS[] = ./PUBLIC.md\n' >"$SANDBOX/twice.knobs"
out="$(run "$SANDBOX/twice.knobs")"; rc=$?
check_case "scanned-once" 1 "  PUBLIC.md:3  dated-attribution: 2026-08-12" "$out" "$rc"
if [[ "$(grep -c 'dated-attribution: 2026' <<<"$out")" -ne 1 ]]; then
    echo "  FAIL [scanned-once-count]: two spellings of one surface report its finding twice:"
    printf '    %s\n' "$out"; fails=$((fails + 1))
fi

# The completeness globs read the tracked names and open no directory, so a glob over the whole tree
# never names an untracked one it may not read.
printf 'CANON_KIT_SEAM_COMPLETE_GLOBS[] = **/*.md\nCANON_KIT_SEAM_COMPLETE_EXCLUDE[] = **/kept.md\n' >"$SANDBOX/broad.knobs"
mkdir -p "$SANDBOX/private-name-dir"
chmod 000 "$SANDBOX/private-name-dir"
out="$(run "$SANDBOX/broad.knobs")"; rc=$?
chmod 755 "$SANDBOX/private-name-dir"
check_case "unreadable-directory" 1 "2 tracked file(s) CANON_KIT_SEAM_COMPLETE_GLOBS matches are on neither list" "$out" "$rc"
no_private "unreadable-directory-unnamed" "$out"

# A tracked name that is no file in the work tree owes nothing: one deleted there, a link with no
# target or to a directory, and whatever a submodule holds, whose names are its own repository's.
git -C "$SANDBOX" init -q side
printf '# Inner\n\nPlain.\n' >"$SANDBOX/side/inner.md"
git -C "$SANDBOX" update-index --add --cacheinfo 160000,1111111111111111111111111111111111111111,side
printf '# Gone\n\nPlain.\n' >"$SANDBOX/gone.md"
git -C "$SANDBOX" add gone.md
rm "$SANDBOX/gone.md"
out="$(run "$SANDBOX/broad.knobs")"; rc=$?
check_case "no-file-owes-nothing" 1 "2 tracked file(s) CANON_KIT_SEAM_COMPLETE_GLOBS matches are on neither list" "$out" "$rc"
if ln -s absent.md "$SANDBOX/dangling.md" 2>/dev/null && ln -s pages "$SANDBOX/dir.md" 2>/dev/null \
    && ln -s pages/open.md "$SANDBOX/linked.md" 2>/dev/null && [[ -L "$SANDBOX/linked.md" ]]; then
    git -C "$SANDBOX" add dangling.md dir.md linked.md
    out="$(run "$SANDBOX/broad.knobs")"; rc=$?
    check_case "only-the-live-link-owed" 1 "3 tracked file(s) CANON_KIT_SEAM_COMPLETE_GLOBS matches are on neither list" "$out" "$rc"
    check_case "live-link-named" 1 "  linked.md  $UNLISTED" "$out" "$rc"
else
    echo "  SKIP [links]: ln -s makes no symlink here, so the linked names are not tested."
fi

# A provenance finding and an unlisted file are both reported in one run.
cat >"$SANDBOX/both.knobs" <<'EOF'
CANON_KIT_SEAM_SURFACE_GLOBS[] = PUBLIC.md
CANON_KIT_SEAM_COMPLETE_GLOBS[] = pages/open.md
EOF
out="$(run "$SANDBOX/both.knobs")"; rc=$?
check_case "both-provenance" 1 "PUBLIC.md:3  dated-attribution: 2026-08-12" "$out" "$rc"
check_case "both-unlisted" 1 "  pages/open.md  $UNLISTED" "$out" "$rc"

if [[ "$fails" -gt 0 ]]; then
    echo "check-provenance-seam.test.sh: $fails case(s) failed"
    exit 1
fi
echo "check-provenance-seam.test.sh: clean (kit-roots-off default + fence skip + dated arm + _EXTRA union + absent queue file + malformed marker + non-positive slug floor + seam surface at kit-roots off, roster arm off + a file on both the seam corpus and the claim surfaces, through a seam glob and through the kit roots, refused; disjoint globs judged; completeness set unlisted, on either list, excluded, untracked unnamed, an unreadable directory unnamed, deleted, linked and submodule names, matching nothing, beside a provenance finding and outside a repository; each list, the completeness globs and the overlap spelled with a dot, a climb and absolute)"
exit 0
