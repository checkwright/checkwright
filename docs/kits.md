---
title: Kit Reference
nav_id: kits
nav_order: 7
---
<!-- subject: kit-reference -->

# Kit Reference

Find your problem here. Each kit's page shows what the kit prints when it happens. <!-- measured: kit-examples=held -->

## The kits

Start with gate-sdk: it runs the other kits' checks, git hooks and commands, so every profile carries it. Each other kit needs only gate-sdk, and doctrine-kit not even that.

- An agent commits a private name or a path from your machine: [gate-sdk](gate-sdk/index.md)
- An agent skips a stage, or closes work nobody validated: [lifecycle-kit](lifecycle-kit/index.md)
- An agent loses a task, or starts one that must wait: [queue-kit](queue-kit/index.md)
- A spec, document or ticked task names something that does not exist: [canon-kit](canon-kit/index.md)
- An agent's command destroys work, or stops for permission again: [guard-kit](guard-kit/index.md)
- A sub-agent weakens a check to get its commit through, or hits your usage limit: [delegation-kit](delegation-kit/index.md)
- The instructions every session loads keep growing: [context-kit](context-kit/index.md)
- Postponed work ages and costs rise, and no session notices: [drift-kit](drift-kit/index.md)
- Tests are called passing without a recorded run, or a known failure has no owner: [evidence-kit](evidence-kit/index.md)
- A page fine on GitHub breaks on your site: [site-kit](site-kit/index.md)
- You upgrade the delivery rules, and your agent's file lacks the new one: [doctrine-kit](doctrine-kit/index.md)
