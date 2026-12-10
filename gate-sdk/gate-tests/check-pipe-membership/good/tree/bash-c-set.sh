#!/usr/bin/env bash
set -eu
bash -c 'set -o pipefail; true'
members=(a b c)
if printf '%s\n' "${members[@]}" | grep -qxF "$1"; then
    echo present
fi
