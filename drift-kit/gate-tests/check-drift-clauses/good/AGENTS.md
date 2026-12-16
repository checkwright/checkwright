# Agent file

- The consumer's own rules stay outside the markers.
<!-- drift-kit:knowledge-friction:begin -->
- **Knowledge-friction capture (any session):** the moment you re-derive a fact no doc owns, off an implementation, a gate's source, a commit, or a prior or sibling deliverable, stamp it with the gate binary's `--emit kfric "<fact>" "<surface>"`, which logs it to `.workflow/knowledge-friction.log`. Deferred capture is no capture (drift-kit/README.md, the knowledge-friction loop).
<!-- drift-kit:knowledge-friction:end -->
