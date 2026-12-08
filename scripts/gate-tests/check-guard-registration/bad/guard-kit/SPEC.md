# Fixture guard spec

- ```text
  a list-item fence closes on its indented line, so the roster below is still read
  ```

## The generic ruleset

Prose cites rule `omega`, which no item carries, and rule 2 by number, and rule-5 hyphenated, and rules (3, 4) parenthesized.

### The rule roster

- **First rule** (`alpha`) — Declares `sq dq hd`. Blocked.
- **Third rule** (`gamma`) — Declares `sq dq hd`. Its table row holds `raw` as well.
- **Second rule** (`beta`) — Advised, carrying no declaration clause.
- **A title with no name** — Declares `raw`.
- **A repeat** (`alpha`) — Declares `sq dq hd`.

### The unread posture

| rule | trigger | posture | ground |
|---|---|---|---|
| `gamma` | `x` | advise | its table row holds deny |
| `beta` | `y` | deny | its table row holds none |
| `ghost` | `z` | deny | no roster item carries it |
| `gamma` | `x` | advise | a repeat |
