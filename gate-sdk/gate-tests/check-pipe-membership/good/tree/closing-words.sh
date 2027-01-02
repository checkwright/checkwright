#!/usr/bin/env bash
set -euo pipefail
by_if() { if true; then echo a; fi }
by_loop() { while false; do echo a; done }
by_case() { case "$1" in a) echo a; esac }
by_last_case() { case "$1" in a) echo a ;; esac }
by_test() { [[ -n "$1" ]] }
by_sum() { (($1 > 1)) }
by_group() { { echo a; } }
by_shell() { (echo a) }
by_all() { if [[ -n "$1" ]] then while (($1 > 1)) do { by_if; } done fi }
by_if | grep -q a
by_substitution() { x=$(case "$1" in a) echo a ;; esac); }
by_word() { case "$1" in (esac) ;; b) echo "$x" ;; esac; }
