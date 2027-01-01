---
title: site-kit
nav_parent: kits
nav_child_order: 10
---

# site-kit

An agent wrote a collapsible section that GitHub shows well and the site prints raw, and `check-docs-collapsible` named the line:

```text
check-docs-collapsible: 5 collapsible region finding(s) on the docs pages:
  docs/regions.md:3: region opens without markdown="1" — the Pages parser prints its body raw
```

site-kit checks a docs site served from your repository: it renders each page as GitHub Pages will, and catches garbled output (`check-docs-render-fidelity`), a template error that would stop the build (`check-docs-liquid-parse`) and a link to an old host name (`check-docs-cname-parity`). A workflow you copy watches the live site.

[Install](README.md#install) · [`SPEC.md`](https://github.com/checkwright/checkwright/blob/master/site-kit/SPEC.md#check-docs-collapsible) · [All kits](../kits.md)
