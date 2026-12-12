grep -q '^builds$' "$1" && exit 0
echo "only builds beside a sibling: $1" >&2
exit 1
