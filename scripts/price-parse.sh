#!/usr/bin/env bash
# spec: drift-kit/SPEC.md §The price-refresh arm — this repo's DRIFT_KIT_PRICE_PARSE_CMD: the pricing page on stdin, one candidate row per model the page's Model pricing table prices on stdout, in the price table's row grammar (USD per token, the 5-minute write in column 5, column 6 empty, the 1-hour write in column 7)
# no-port: CLAUDE.md §The provenance seam (never cross it) — for this repo's scripts/ config-and-vocabulary class, on the vocabulary half of scripts/measured-claims.sh's cause alone (scripts/ riding no installer payload is the half this disposition deliberately does NOT declare on). This file IS this repo's reading of one provider's page format and its display-name-to-id mapping, the content drift-kit/SPEC.md §The price-refresh arm keeps out of the kit, so porting it into native/ would ship that format in every adopter's binary.
set -uo pipefail

heading='## Model pricing'

# comment-tier-exempt: the two cases are the display names the lowercase-and-hyphenate rule misses, a dated id and an unpriced tier
id_for() {
    case $1 in
        'Claude Haiku 4.5') echo claude-haiku-4-5-20251001 ;;
        *'(for prompts over '*) ;;
        *)
            local n=${1%% (*}
            n=${n,,}
            n=${n// /-}
            echo "${n//./-}"
            ;;
    esac
}

trim() {
    local s=$1
    s=${s#"${s%%[![:space:]]*}"}
    echo "${s%"${s##*[![:space:]]}"}"
}

# comment-tier-exempt: the point moves textually, so a row carries the page's exact decimal, never a float's rounding
per_token() {
    local cell=${1%%<*} n int frac digits point zeros out
    cell=$(trim "$cell")
    [[ $cell =~ ^\$([0-9]+(\.[0-9]+)?)\ /\ MTok$ ]] || { echo "price-parse: not a \$/MTok price: '$1'" >&2; return 1; }
    n=${BASH_REMATCH[1]}
    int=${n%%.*}
    frac=
    [[ $n == *.* ]] && frac=${n#*.}
    digits=$int$frac
    point=$((${#int} - 6))
    if ((point <= 0)); then
        printf -v zeros '%*s' $((-point)) ''
        out="0.${zeros// /0}$digits"
    else
        out="${digits:0:point}.${digits:point}"
    fi
    out=${out%"${out##*[!0]}"}
    out=${out%.}
    [[ $out == 0.* || $out == 0 ]] || out=${out#"${out%%[!0]*}"}
    echo "$out"
}

in_section=0
declare -A col=()
while IFS= read -r line || [[ -n $line ]]; do
    line=${line%$'\r'}
    if [[ $line == "$heading" ]]; then
        in_section=1
        continue
    fi
    ((in_section)) || continue
    [[ $line =~ ^#{1,2}[[:space:]] ]] && break
    [[ $line == '|'* ]] || continue
    IFS='|' read -r -a cells <<<"$line"
    if ((${#col[@]} == 0)); then
        for i in "${!cells[@]}"; do
            h=$(trim "${cells[$i]}")
            [[ -n $h ]] && col[$h]=$i
        done
        for h in Model 'Base input tokens' 'Output tokens' 'Cache hits and refreshes' '5m cache writes' '1h cache writes'; do
            [[ -n ${col[$h]:-} ]] || { echo "price-parse: the table under '$heading' has no '$h' column" >&2; exit 1; }
        done
        continue
    fi
    name=$(trim "${cells[${col[Model]}]}")
    [[ $name == :* || $name == -* ]] && continue
    id=$(id_for "$name")
    [[ -n $id ]] || continue
    row=$id
    for h in 'Base input tokens' 'Output tokens' 'Cache hits and refreshes' '5m cache writes'; do
        p=$(per_token "${cells[${col[$h]}]}") || exit 1
        row+=$'\t'$p
    done
    p=$(per_token "${cells[${col['1h cache writes']}]}") || exit 1
    printf '%s\t\t%s\n' "$row" "$p"
done

((in_section)) || { echo "price-parse: the page has no line '$heading'" >&2; exit 1; }
((${#col[@]})) || { echo "price-parse: no table under '$heading'" >&2; exit 1; }
