---
title: guard-kit
nav_parent: kits
nav_child_order: 5
---

# guard-kit

An agent tried `git prune`, and the shell guard refused it, as `--guard-verdict "git prune"` shows without running it:

```text
block
shell-guard: 'git prune' removes every unreachable commit, however recent. Name what goes instead: 'git stash drop <entry>' prints the commit it drops, and plain 'git gc' keeps what is recent. [drop_recovery]
```

From the first release after v0.115.0, guard-kit refuses only a short list of commands that lose work, each refusal naming the form that keeps it. It lets a pipeline that only reads run without a prompt, leaves every other command to your agent's own permission settings, and ranks the prompts you still get.

[Install](README.md#install) · [`SPEC.md`](https://github.com/checkwright/checkwright/blob/master/guard-kit/SPEC.md#the-shell-guard) · [All kits](../kits.md)
