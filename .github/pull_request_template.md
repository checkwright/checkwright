## What this changes

<!-- One paragraph: what the tree does after this PR that it did not before, and
why. For a gate change, state what it now catches or stops false-flagging. -->

<!-- Keep this PR — description and fixtures alike — to generic mechanism.
Never include your own private rule content (term lists, coupling
vocabularies, product constants); a fixture reproduces on structure, not on
your vocabulary. -->

<!-- reach-exempt: the forge opens this file into every new pull request, so no reader needs its path -->

## Checklist

- [ ] The gate battery passes locally (the bare gate binary) and CI is green.
- [ ] Gate changes ship the `good/`/`bad/` fixture pair that proves them.
- [ ] Every commit is DCO-signed (`git commit -s`).
