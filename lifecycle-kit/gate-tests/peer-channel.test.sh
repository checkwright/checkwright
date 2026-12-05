#!/usr/bin/env bash
# spec: lifecycle-kit/SPEC.md §The peer request channel — the four arms end-to-end on the binary over a scratch channel outside any repository
set -uo pipefail
source "$(dirname "${BASH_SOURCE[0]}")/../../gate-sdk/lib/test-hermetic.sh"

SANDBOX="$(mktemp -d)"
trap 'rm -rf "$SANDBOX"' EXIT

fails=0
note() { echo "  FAIL [$1]: $2"; fails=$((fails + 1)); }

CH="$SANDBOX/channel"
FREE="$SANDBOX/free"
mkdir -p "$CH" "$FREE"

arm() {  # $1=channel value  $2..=the arm flag and its argv; stdin is the caller's; runs in the non-git dir
    local ch="$1"; shift
    ( cd "$FREE" && gate_env LIFECYCLE_KIT_PEER_CHANNEL="$ch" && gate_arm_run "$@" 2>&1 )
}

BODY=$'## need\nthe gate refuses a path\n\n## repro\n```\n## a heading in a fence\n```\n\n## wanted\nadmit it\n\n## evidence\nthe log\n'

# --- a request files from a non-git directory, and lists as received ---
id="$(printf '%s' "$BODY" | arm "$CH" --emit-peer-file peer-a)"; rc=$?
[[ "$rc" -eq 0 && "$id" =~ ^r[0-9]{8}-[0-9a-f]{8}$ ]] || note file "want exit 0 and an id, got $rc -- $id"
[[ "$(head -n 1 "$CH/$id.md" 2>/dev/null)" == "# peer-request v1" ]] || note file-head "the request has no header line"
[[ -z "$(find "$CH" -name '*.tmp')" ]] || note file-tmp "the temporary file was left behind"
row="$(arm "$CH" --emit-peer-list)"; rc=$?
day="${id:1:4}-${id:5:2}-${id:7:2}"
[[ "$rc" -eq 0 && "$row" == "$id"$'\tpeer-a\t'"$day"$'\treceived\tthe gate refuses a path\t-' ]] \
    || note list-received "the row is not the received request (exit $rc): $row"

# --- an illegal move is refused, naming the request, and the reply is untouched ---
out="$(arm "$CH" --emit-peer-reply "$id" landed)"; rc=$?
[[ "$rc" -eq 2 && "$out" == *"$id"*"received"*"landed"* ]] || note illegal "want exit 2 naming the request, its state and the move, got $rc -- $out"
[[ -e "$CH/$id.reply" ]] && note illegal-write "a refused move wrote a reply"

# --- the legal walk: filed, re-filed, landed by the bulk form, shipped by the bulk form ---
out="$(arm "$CH" --emit-peer-reply "$id" filed first-slug)"; rc=$?
[[ "$rc" -eq 0 && "$out" == "$id filed first-slug" ]] || note filed "got $rc -- $out"
out="$(arm "$CH" --emit-peer-reply "$id" filed second-slug)"; rc=$?
[[ "$rc" -eq 0 && "$out" == "$id filed second-slug" ]] || note refiled "got $rc -- $out"
out="$(arm "$CH" --emit-peer-reply --landed first-slug)"; rc=$?
[[ "$rc" -eq 0 && -z "$out" ]] || note bulk-none "a bulk form matching none printed or failed ($rc): $out"
out="$(arm "$CH" --emit-peer-reply --landed second-slug)"; rc=$?
[[ "$rc" -eq 0 && "$out" == "$id landed" ]] || note bulk-landed "got $rc -- $out"
out="$(arm "$CH" --emit-peer-reply --shipped v999.0.0)"; rc=$?
[[ "$rc" -eq 0 && "$out" == "$id shipped v999.0.0" ]] || note bulk-shipped "got $rc -- $out"
before="$(cat "$CH/$id.reply")"
out="$(arm "$CH" --emit-peer-reply "$id" refused "too late")"; rc=$?
[[ "$rc" -eq 2 ]] || note final "a move off shipped was admitted ($rc): $out"
[[ "$(cat "$CH/$id.reply")" == "$before" ]] || note final-write "a refused move changed the reply"
[[ "$(head -n 1 "$CH/$id.reply")" == "# peer-reply v1" && "$(wc -l <"$CH/$id.reply" | tr -d ' ')" -eq 5 ]] \
    || note reply-shape "the reply is not a header and four moves: $before"
row="$(arm "$CH" --emit-peer-list)"
[[ "$row" == *$'\tshipped v999.0.0\t'* ]] || note list-shipped "the row does not read shipped: $row"

# --- refused is final, from received ---
id2="$(printf '%s' "${BODY/the gate refuses a path/a second ask}" | arm "$CH" --emit-peer-file peer-b)"
out="$(arm "$CH" --emit-peer-reply "$id2" refused "out of scope")"; rc=$?
[[ "$rc" -eq 0 && "$out" == "$id2 refused out of scope" ]] || note refused "got $rc -- $out"
out="$(arm "$CH" --emit-peer-reply "$id2" filed late)"; rc=$?
[[ "$rc" -eq 2 ]] || note refused-final "a move off refused was admitted ($rc): $out"

# --- the ready notice: a later release prints, the peer's own requests only ---
out="$(arm "$CH" --emit-peer-ready peer-a)"; rc=$?
[[ "$rc" -eq 0 && "$out" == "peer request $id shipped in v999.0.0, not in this binary ("*"): the gate refuses a path" ]] \
    || note ready "got $rc -- $out"
out="$(arm "$CH" --emit-peer-ready peer-b)"; rc=$?
[[ "$rc" -eq 0 && -z "$out" ]] || note ready-other "another peer's request printed ($rc): $out"

# --- an earlier release is silent unless this binary carries no stamp it can compare ---
id3="$(printf '%s' "${BODY/the gate refuses a path/an old ask}" | arm "$CH" --emit-peer-file peer-c)"
arm "$CH" --emit-peer-reply "$id3" filed old >/dev/null
arm "$CH" --emit-peer-reply --landed old >/dev/null
printf '%s\n' "$(date -u +%Y-%m-%d) shipped v0.0.1" >>"$CH/$id3.reply"
out="$(arm "$CH" --emit-peer-ready peer-c)"; rc=$?
[[ "$rc" -eq 0 && ( -z "$out" || "$out" == *"(unknown)"* ) ]] || note ready-earlier "an adopted release printed ($rc): $out"

# --- an edited request is refused by every reader, naming the file ---
cp "$CH/$id.md" "$SANDBOX/keep.md"
printf 'more\n' >>"$CH/$id.md"
out="$(arm "$CH" --emit-peer-list)"; rc=$?
[[ "$rc" -eq 3 && "$out" == *"$id.md"*"edited after filing"* ]] || note edited "got $rc -- $out"
cp "$SANDBOX/keep.md" "$CH/$id.md"

# --- a malformed body is refused naming the section, and nothing is filed ---
n="$(find "$CH" -name '*.md' | wc -l)"
out="$(printf '## need\nx\n\n## wanted\ny\n' | arm "$CH" --emit-peer-file peer-a)"; rc=$?
[[ "$rc" -eq 3 && "$out" == *"## wanted"*"## repro"* ]] || note malformed "got $rc -- $out"
[[ "$(find "$CH" -name '*.md' | wc -l)" -eq "$n" ]] || note malformed-write "a malformed body was filed"

# --- a tab is refused where peer-list prints it: the need line and a refused reason ---
TAB=$'\t'
out="$(printf '%s' "${BODY/the gate refuses a path/a tabbed${TAB}ask}" | arm "$CH" --emit-peer-file peer-a)"; rc=$?
[[ "$rc" -eq 3 && "$out" == *"holds a tab"* ]] || note tab-need "got $rc -- $out"
[[ "$(find "$CH" -name '*.md' | wc -l)" -eq "$n" ]] || note tab-need-write "a tabbed need line was filed"
out="$(arm "$CH" --emit-peer-reply "$id3" refused $'no\tthanks')"; rc=$?
[[ "$rc" -eq 2 && "$out" == *"holds a tab"* ]] || note tab-reason "got $rc -- $out"

# --- a multibyte character across the filing time's byte 10 is malformed at exit 3, never a panic ---
bad_id=r20261124-00000000
printf '# peer-request v1\nid: %s\nfrom: peer-a\nfiled: 2026-11-2\xc3\xa910:20:30Z\n\n%s' "$bad_id" "$BODY" >"$CH/$bad_id.md"
out="$(arm "$CH" --emit-peer-list)"; rc=$?
[[ "$rc" -eq 3 && "$out" == *"$bad_id.md"*"not a UTC time"* ]] || note multibyte-filed "got $rc -- $out"
rm -f "$CH/$bad_id.md"

# --- a collision is exit 2 with the existing id alone on stdout, the streams captured apart ---
# Two filings straddling a second boundary are two requests, so the pair refiles until one lands in one second.
split() {  # $1=channel value  $2..=the arm flag and its argv; stdout to $SANDBOX/out, stderr to $SANDBOX/err
    local ch="$1"; shift
    ( cd "$FREE" && gate_env LIFECYCLE_KIT_PEER_CHANNEL="$ch" && gate_arm_run "$@" >"$SANDBOX/out" 2>"$SANDBOX/err" )
}
CC="$SANDBOX/collide"
landed=''
for _ in 1 2 3 4 5; do
    rm -rf "$CC" && mkdir -p "$CC"
    printf '%s' "$BODY" | split "$CC" --emit-peer-file peer-a
    first="$(cat "$SANDBOX/out")"
    printf '%s' "$BODY" | split "$CC" --emit-peer-file peer-a; rc=$?
    if [[ "$rc" -ne 0 ]]; then landed=yes; break; fi
done
if [[ -z "$landed" ]]; then
    note collision-pair "five refilings never landed in one second"
else
    [[ "$rc" -eq 2 && "$(cat "$SANDBOX/out")" == "$first" && "$(wc -l <"$SANDBOX/out" | tr -d ' ')" -eq 1 ]] \
        || note collision "want exit 2 and the id alone on stdout, got $rc -- $(cat "$SANDBOX/out")"
    [[ "$(cat "$SANDBOX/err")" == *"$first"* ]] || note collision-err "stderr does not name the filed ask: $(cat "$SANDBOX/err")"
fi
# --- the collision is judged before the --re refusals: a same-second retry of a filed follow-up reads its id back ---
# A retry a second later meets the open-question refusal instead, so the pair refiles until one lands in one second.
CR="$SANDBOX/collide-re"
landed=''
for _ in 1 2 3 4 5; do
    rm -rf "$CR" && mkdir -p "$CR"
    asked="$(printf '%s' "$BODY" | arm "$CR" --emit-peer-file peer-a)"
    arm "$CR" --emit-peer-reply "$asked" asked "which path?" >/dev/null
    printf '%s' "${BODY/the gate refuses a path/the answer}" | split "$CR" --emit-peer-file peer-a --re "$asked"
    first="$(cat "$SANDBOX/out")"
    printf '%s' "${BODY/the gate refuses a path/the answer}" | split "$CR" --emit-peer-file peer-a --re "$asked"; rc=$?
    if [[ "$rc" -ne 2 || -s "$SANDBOX/out" || "$(cat "$SANDBOX/err")" != *"holds no open question"* ]]; then landed=yes; break; fi
done
if [[ -z "$landed" ]]; then
    note collision-re-pair "five follow-up refilings never landed in one second"
else
    [[ "$rc" -eq 2 && "$(cat "$SANDBOX/out")" == "$first" && "$(wc -l <"$SANDBOX/out" | tr -d ' ')" -eq 1 ]] \
        || note collision-re "a same-second follow-up retry: want exit 2 and the first id alone on stdout, got $rc -- $(cat "$SANDBOX/out") // $(cat "$SANDBOX/err")"
fi
printf '## need\nx\n' | split "$CC" --emit-peer-file peer-a; rc=$?
[[ "$rc" -eq 3 && ! -s "$SANDBOX/out" ]] || note quiet-malformed "a malformed body printed to stdout or did not exit 3 ($rc)"
printf '%s' "$BODY" | split "" --emit-peer-file peer-a; rc=$?
[[ "$rc" -eq 2 && ! -s "$SANDBOX/out" ]] || note quiet-unset "an unset channel printed to stdout or did not exit 2 ($rc)"
printf '%s' "$BODY" | split "$CC" --emit-peer-file Peer_A; rc=$?
[[ "$rc" -eq 2 && ! -s "$SANDBOX/out" ]] || note quiet-peer "a peer outside its grammar printed to stdout or did not exit 2 ($rc)"

# --- a bad channel value is refused at exit 2 naming the knob ---
mkdir -p "$SANDBOX/repo" && git -C "$SANDBOX/repo" init -q
: >"$SANDBOX/a-file"
for bad in relative/channel "$SANDBOX/missing" "$SANDBOX/a-file" "$SANDBOX/repo"; do
    out="$(arm "$bad" --emit-peer-list)"; rc=$?
    [[ "$rc" -eq 2 && "$out" == *"LIFECYCLE_KIT_PEER_CHANNEL is '$bad'"* ]] || note "bad-channel $bad" "got $rc -- $out"
done

# --- unset: the readers and the bulk moves print nothing, the targeted writers refuse ---
out="$(arm "" --emit-peer-list)"; rc=$?
[[ "$rc" -eq 0 && -z "$out" ]] || note unset-list "got $rc -- $out"
out="$(arm "" --emit-peer-ready peer-a)"; rc=$?
[[ "$rc" -eq 0 && -z "$out" ]] || note unset-ready "got $rc -- $out"
out="$(arm "" --emit-peer-reply --landed a-slug)"; rc=$?
[[ "$rc" -eq 0 && -z "$out" ]] || note unset-bulk-landed "got $rc -- $out"
out="$(arm "" --emit-peer-reply --shipped v1.0.0)"; rc=$?
[[ "$rc" -eq 0 && -z "$out" ]] || note unset-bulk-shipped "got $rc -- $out"
out="$(printf '%s' "$BODY" | arm "" --emit-peer-file peer-a)"; rc=$?
[[ "$rc" -eq 2 && "$out" == *"is unset"* ]] || note unset-file "got $rc -- $out"
for move in "filed a-slug" "refused no" "landed"; do
    read -ra mv <<<"$move"
    out="$(arm "" --emit-peer-reply "$id" "${mv[@]}")"; rc=$?
    [[ "$rc" -eq 2 && "$out" == *"is unset"* ]] || note "unset-reply $move" "got $rc -- $out"
done

# --- with no repository a stray scripts/ knob file configures neither peer arm ---
mkdir -p "$FREE/scripts"
printf 'LIFECYCLE_KIT_PEER_CHANNEL = %s\n' "$CH" >"$FREE/scripts/lifecycle-config.knobs"
stray() { ( cd "$FREE" && unset LIFECYCLE_KIT_KNOB_FILE LIFECYCLE_KIT_LOCAL_KNOB_FILE && gate_arm_run "$@" 2>&1 ); }
n="$(find "$CH" -name '*.md' | wc -l)"
out="$(printf '%s' "$BODY" | stray --emit-peer-file peer-a)"; rc=$?
[[ "$rc" -eq 2 && "$out" == *"is unset"* ]] || note stray-file "the stray knob file configured peer-file ($rc): $out"
[[ "$(find "$CH" -name '*.md' | wc -l)" -eq "$n" ]] || note stray-write "a request was filed through the stray knob file"
out="$(stray --emit-peer-ready peer-a)"; rc=$?
[[ "$rc" -eq 0 && -z "$out" ]] || note stray-ready "the stray knob file configured peer-ready ($rc): $out"
out="$( ( cd "$FREE" && gate_env LIFECYCLE_KIT_KNOB_FILE=scripts/lifecycle-config.knobs && gate_arm_run --emit-peer-ready peer-a 2>&1 ) )"; rc=$?
[[ "$rc" -eq 2 && "$out" == *"LIFECYCLE_KIT_KNOB_FILE is 'scripts/lifecycle-config.knobs'"* ]] \
    || note relative-locator "a relative locator was not refused by name ($rc): $out"
out="$( ( cd "$FREE" && gate_env LIFECYCLE_KIT_KNOB_FILE="$FREE/scripts/lifecycle-config.knobs" && gate_arm_run --emit-peer-ready peer-a 2>&1 ) )"; rc=$?
[[ "$rc" -eq 0 && "$out" == *"peer request $id shipped"* ]] || note absolute-locator "an absolute locator was not honored ($rc): $out"

# --- v2: a follow-up answers an asked request of its own peer, and the asked notice prints until it does ---
C2="$SANDBOX/channel2"
mkdir -p "$C2"
ida="$(printf '%s' "${BODY/the gate refuses a path/an unclear ask}" | arm "$C2" --emit-peer-file peer-d)"
[[ "$(head -n 1 "$C2/$ida.md")" == "# peer-request v1" ]] || note plain-head "a request with no re: line was not filed v1"
out="$(arm "$C2" --emit-peer-reply "$ida" asked "which path?")"; rc=$?
[[ "$rc" -eq 0 && "$out" == "$ida asked which path?" ]] || note asked "got $rc -- $out"
[[ "$(head -n 1 "$C2/$ida.reply" 2>/dev/null)" == "# peer-reply v2" ]] || note asked-head "the reply asked opens is not v2"
out="$(arm "$C2" --emit-peer-ready peer-d)"; rc=$?
[[ "$rc" -eq 0 && "$out" == "peer request $ida asked: which path?" ]] || note asked-notice "got $rc -- $out"
n="$(find "$C2" -name '*.md' | wc -l)"
out="$(printf '%s' "$BODY" | arm "$C2" --emit-peer-file peer-a --re "$ida")"; rc=$?
[[ "$rc" -eq 2 && "$(find "$C2" -name '*.md' | wc -l)" -eq "$n" ]] || note re-other "a follow-up to another peer's request was filed ($rc): $out"
idf="$(printf '%s' "${BODY/the gate refuses a path/the answer}" | arm "$C2" --emit-peer-file peer-d --re "$ida")"; rc=$?
[[ "$rc" -eq 0 && "$(head -n 1 "$C2/$idf.md")" == "# peer-request v2" && "$(head -n 5 "$C2/$idf.md" | tail -n 1)" == "re: $ida" ]] \
    || note re-file "the follow-up is not a v2 request naming $ida ($rc): $idf"
out="$(arm "$C2" --emit-peer-ready peer-d)"; rc=$?
[[ "$rc" -eq 0 && -z "$out" ]] || note asked-answered "an answered question still printed ($rc): $out"
out="$(arm "$C2" --emit-peer-list)"
[[ "$out" == *"$idf"$'\tpeer-d\t'*$'\treceived\tthe answer\t'"$ida"* && "$out" == *$'\tan unclear ask\t-'* ]] \
    || note re-column "the sixth column does not name the answered request: $out"

# --- v2: a follow-up needs an open question, refused quietly at exit 2 without one and filed once the request is asked again ---
n="$(find "$C2" -name '*.md' | wc -l)"
printf '%s' "${BODY/the gate refuses a path/a second answer}" | split "$C2" --emit-peer-file peer-d --re "$ida"; rc=$?
[[ "$rc" -eq 2 && ! -s "$SANDBOX/out" && "$(cat "$SANDBOX/err")" == *"is asked, with 1 follow-up(s) to 1"* && "$(find "$C2" -name '*.md' | wc -l)" -eq "$n" ]] \
    || note re-no-open "a follow-up to an answered request was not refused quietly at exit 2 naming its counts ($rc): $(cat "$SANDBOX/out") // $(cat "$SANDBOX/err")"
arm "$C2" --emit-peer-reply "$ida" asked "and which file?" >/dev/null
idg="$(printf '%s' "${BODY/the gate refuses a path/a second answer}" | arm "$C2" --emit-peer-file peer-d --re "$ida")"; rc=$?
[[ "$rc" -eq 0 && "$idg" =~ ^r[0-9]{8}-[0-9a-f]{8}$ ]] || note re-asked-again "a follow-up to a request asked again was refused ($rc): $idg"

# --- v2: landed commits over a scratch receiver, shipped by ancestry, adopted in a peer checkout ---
RECV="$SANDBOX/recv"
PEER="$SANDBOX/peer-checkout"
g() { git -C "$1" -c user.name=t -c user.email=t@e.test -c commit.gpgsign=false "${@:2}"; }
mkdir -p "$RECV"
g "$RECV" init -q
printf 'install it\n' >"$RECV/NOTE.md"
g "$RECV" add NOTE.md && g "$RECV" commit -q -m first
c1="$(g "$RECV" rev-parse HEAD)"
g "$RECV" tag v1.0.0
git clone -q "$RECV" "$PEER"
g "$RECV" commit -q --allow-empty -m second
c2="$(g "$RECV" rev-parse HEAD)"
recv() {  # $1=channel value  $2..=the arm flag and its argv; runs in the receiving repository
    local ch="$1"; shift
    ( cd "$RECV" && gate_env LIFECYCLE_KIT_PEER_CHANNEL="$ch" && gate_arm_run "$@" 2>&1 )
}
C3="$SANDBOX/channel3"
mkdir -p "$C3"
file3() { printf '%s' "${BODY/the gate refuses a path/$2}" | arm "$C3" --emit-peer-file "$1"; }
ib="$(file3 peer-e 'a bare ask')"; il="$(file3 peer-e 'a bulk ask')"; i1="$(file3 peer-e 'a first ask')"; i2="$(file3 peer-e 'a second ask')"
for i in "$ib" "$il" "$i1" "$i2"; do recv "$C3" --emit-peer-reply "$i" filed "s-$i" >/dev/null; done
out="$(recv "$C3" --emit-peer-reply "$ib" landed)"; rc=$?
[[ "$rc" -eq 0 && "$out" == "$ib landed" ]] || note bare-landed "got $rc -- $out"
out="$(recv "$C3" --emit-peer-reply --landed "s-$il")"; rc=$?
[[ "$rc" -eq 0 && "$out" == "$il landed" ]] || note bare-bulk-landed "got $rc -- $out"
for i in "$ib" "$il"; do
    [[ "$(head -n 1 "$C3/$i.reply")" == "# peer-reply v1" && "$(tail -n 1 "$C3/$i.reply")" == *" landed" ]] \
        || note "bare-reply $i" "a bare landed recorded a commit or left v1: $(cat "$C3/$i.reply")"
done
out="$(recv "$C3" --emit-peer-reply "$i1" landed HEAD~1 NOTE.md)"; rc=$?
[[ "$rc" -eq 0 && "$out" == "$i1 landed $c1 NOTE.md" ]] || note landed-commit "got $rc -- $out"
[[ "$(head -n 1 "$C3/$i1.reply")" == "# peer-reply v1" ]] || note landed-head "a v2 move rewrote the v1 header"
out="$(recv "$C3" --emit-peer-reply "$i2" landed HEAD NOPE.md)"; rc=$?
[[ "$rc" -eq 2 && "$out" == *"NOPE.md"* ]] || note bad-note "got $rc -- $out"
out="$(recv "$C3" --emit-peer-reply "$i2" landed no-such-rev)"; rc=$?
[[ "$rc" -eq 2 && "$out" == *"no-such-rev"* ]] || note bad-commit "got $rc -- $out"
recv "$C3" --emit-peer-reply "$i2" landed "$c2" >/dev/null
out="$(recv "$C3" --emit-peer-reply --shipped v1.0.0)"; rc=$?
want="$(printf '%s shipped v1.0.0\n' "$ib" "$il" "$i1" | sort)"
[[ "$rc" -eq 0 && "$(sort <<<"$out")" == "$want" ]] || note shipped-ancestry "want the bare two and the contained commit, got $rc -- $out"
[[ "$(tail -n 1 "$C3/$i2.reply")" == *" landed $c2" ]] || note shipped-left "a commit the release lacks moved"
out="$(arm "$C3" --emit-peer-ready peer-e --repo "$PEER")"; rc=$?
[[ "$rc" -eq 0 && -z "$out" ]] || note ready-repo-adopted "a release the checkout carries printed ($rc): $out"
out="$(recv "$C3" --emit-peer-reply --shipped HEAD)"; rc=$?
[[ "$rc" -eq 0 && "$out" == "$i2 shipped $c2" ]] || note shipped-commit "a ref that is no tag was not written as its commit ($rc): $out"
out="$(arm "$C3" --emit-peer-ready peer-e --repo "$PEER")"; rc=$?
[[ "$rc" -eq 0 && "$out" == "peer request $i2 shipped in $c2, not in $PEER (unknown): a second ask" ]] \
    || note ready-repo-unknown "an unfetched commit did not read unknown ($rc): $out"
out="$(arm "$C3" --emit-peer-ready peer-e)"; rc=$?
[[ "$rc" -eq 0 && "$out" == *"peer request $i2 shipped in $c2, not in this binary (unknown): a second ask"* ]] \
    || note ready-binary-commit "a commit-shipped request did not read unknown against the binary ($rc): $out"
g "$PEER" pull -q 2>/dev/null
out="$(arm "$C3" --emit-peer-ready peer-e --repo "$PEER")"; rc=$?
[[ "$rc" -eq 0 && -z "$out" ]] || note ready-repo-pulled "the checkout carries the commit and still printed ($rc): $out"
out="$(arm "$C3" --emit-peer-ready peer-e --repo "$SANDBOX/free")"; rc=$?
[[ "$rc" -eq 2 ]] || note ready-repo-none "a --repo that is no repository was not refused ($rc): $out"
printf '%s\n' "$(date -u +%Y-%m-%d) shipped v999.0.0" >>"$C3/$i1.reply"
out="$(arm "$C3" --emit-peer-ready peer-e)"; rc=$?
[[ "$rc" -eq 0 && "$out" == *"peer request $i1 shipped in v999.0.0, not in this binary ("*"), install note NOTE.md: a first ask"* ]] \
    || note ready-note "the install note did not print ($rc): $out"

# --- a newer-version file is skipped and named on stderr, every other request still read at exit 0 ---
v3="r20261124-00000003"
printf '# peer-request v3\nid: %s\nwhatever a later revision writes\n' "$v3" >"$C2/$v3.md"
( cd "$FREE" && gate_env LIFECYCLE_KIT_PEER_CHANNEL="$C2" && gate_arm_run --emit-peer-list >"$SANDBOX/out" 2>"$SANDBOX/err" ); rc=$?
[[ "$rc" -eq 0 && "$(cat "$SANDBOX/out")" == *"$ida"* && "$(cat "$SANDBOX/err")" == "$v3.md: v3, this reader reads up to v2" ]] \
    || note skip "want exit 0, the filed rows and one stderr line, got $rc -- $(cat "$SANDBOX/out") // $(cat "$SANDBOX/err")"

if [[ "$fails" -eq 0 ]]; then echo "peer-channel: all cases passed"; exit 0; fi
echo "peer-channel: $fails case(s) failed"; exit 1
