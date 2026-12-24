#!/usr/bin/env bash
set -euo pipefail
case "$1" in
    fresh) echo same ;;
    stale) echo new ;;
    empty) echo ;;
    broken) echo "no source for this block" >&2; exit 3 ;;
    slow) sleep 30 ;;
esac
