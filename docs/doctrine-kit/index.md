---
title: doctrine-kit
nav_parent: kits
nav_child_order: 11
---

# doctrine-kit

An agent brought in a newer set of delivery rules, and `check-doctrine-registration` found the one your agent's file lacked:

```text
check-doctrine-registration: the digest and the doctrine are out of lockstep in AGENT.md:
  doctrine rule absent from the digest: De-literalization
```

doctrine-kit ships one file of working rules for coding agents, [`DOCTRINE.md`](DOCTRINE.md), and puts a link to it and a line for each rule in the file your agent always loads. A rule you leave out is declared there with a reason, so an upgrade never adds or drops one unseen.

[Install](README.md#install) · [`SPEC.md`](https://github.com/checkwright/checkwright/blob/master/doctrine-kit/SPEC.md#check-doctrine-registration) · [All kits](../kits.md)
