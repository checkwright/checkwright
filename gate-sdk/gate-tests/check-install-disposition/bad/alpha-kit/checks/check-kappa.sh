#!/usr/bin/env bash
# graph: couples=scripts/kappa.list dir=one valve=none tier=precommit
# install: never
# requires: knob:GATE_SDK_QUEUE_FILE
# spec: alpha-kit/SPEC.md §check-kappa — requires a path through another kit's knob, which its own couples= never names
set -uo pipefail
exit 0
