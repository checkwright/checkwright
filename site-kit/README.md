# site-kit

Deployment-truth governance for a docs site served from the repo (GitHub Pages and the like): gates that hold the tree honest — about the site's host, and about whether each page renders faithfully and parses under the site's template engine — and a template that watches the live deployment the tree cannot see. The problem this kit answers, by example: [site-kit on the site](https://checkwright.dev/site-kit/).

`check-docs-cname-parity` makes the CNAME file the single gated source of truth for the docs host: no tracked file may cite a *configured host alias* other than that host in a `://` URL, so a domain rename is a one-line edit to the CNAME that the gate then propagates. The alias set is consumer config (`SITE_KIT_ALIASES`), never a kit literal — a kit that shipped a project's host names would publish them.

`check-docs-render-fidelity` renders every tracked docs page through the pinned Pages parser (kramdown-GFM) and asserts no fence or heading leakage — the divergence class where a source-green tree ships a garbled site because GitHub Pages' parser is not github.com's. It fails closed when the renderer is absent; the dependency joins a consumer's toolchain only when the gate is registered.

`check-docs-liquid-parse` parses every docs file the Pages build runs Liquid over — the markdown pages, any file carrying front matter, and the layout, include and post templates — through the Liquid parser Pages runs, so one unbalanced `{{` or unclosed tag reds in the tree instead of failing the site's build and freezing the deployment. It fails closed when the parser is absent or cannot detect an error.

`check-docs-collapsible` holds every `<details>` region on a docs page to the form the Pages parser renders: `markdown="1"` on the opening tag, a `<summary>` naming what opens, no heading inside and a closing tag. It reads source only, so it needs no renderer.

`check-docs-highlight-coverage` holds a layout that restyles code highlighting to the theme it restyles: every token class a tracked snapshot says the theme colours must have an override rule, or it keeps the theme's colour — black on a dark code background, for one. It is disarmed until `SITE_KIT_HIGHLIGHT_TOKENS` names the snapshot.

`check-docs-since` holds the pages you declare to a `since:` front-matter key, `unreleased` or the first release that carries what the page says, so a reader can tell a page about master from one about a release. While a release note is untagged it reds every page still saying `unreleased`, and `--emit docs-since --write` writes the note's version in the note's commit. It is disarmed until `SITE_KIT_SINCE_PAGES` names pages, and its note rule is off until `SITE_KIT_RELEASE_NOTES_DIR` names your notes.

The template — `templates/site-health.yml` — is a scheduled probe of the live site (apex/www/http HTTPS, redirects, certificate expiry, release-body note pointers, and theme highlight-class drift against that snapshot). It verifies a *deployment*, not a tree, so it ships as a workflow a consumer copies, never a gate: the line is where the asserted object lives, and none of what it asserts is in any checkout. See [SPEC.md](SPEC.md#the-monitor-boundary) for why that boundary is load-bearing.

This file ships in the installer payload; what that payload withholds, and where this page's `SPEC.md` links then resolve, is [gate-sdk/SPEC.md §Consumer payload](../gate-sdk/SPEC.md#consumer-payload).

## Install

Procedure: steps

Vendor the kit beside [gate-sdk](../gate-sdk/), which it requires, or elsewhere [with the kit set declared](../gate-sdk/README.md#quick-start), then:

1. Register the gates — add to your `gates.list`:

   <!-- gate-roster:begin -->
   ```
   check-docs-cname-parity
   check-docs-highlight-coverage
   check-docs-render-fidelity
   check-docs-collapsible
   check-docs-liquid-parse
   check-docs-since
   ```
   <!-- gate-roster:end -->

   The pre-commit hook runs the gates their `# graph:` manifests trigger, read at commit; `--install-hooks` on the gate binary `GATE_SDK_NATIVE_BIN` names places both hooks in a clone once, and a gate registered later is reached with no re-install. `check-docs-render-fidelity` needs ruby plus the kramdown-parser-gfm gem (the Pages parser), and `check-docs-liquid-parse` needs ruby with the `liquid` gem; a consumer without a published docs site simply omits both, and one whose host runs no Liquid omits the second.

2. Establish the host source of truth — a CNAME file holding exactly one host line, at the path `SITE_KIT_CNAME` names (site-kit/SPEC.md owns its fallback).

3. Declare your aliases — write a `site-config.knobs` in your gates dir with one `SITE_KIT_ALIASES[] = <host>` line per reachable host that is *not* the cited docs host (www subdomains, redirect domains, the pre-CNAME Pages host). With no such line the gate holds on defaults and finds nothing.

### Optional

1. Highlight coverage — if your layout restyles code highlighting, track a snapshot of the classes your theme's stylesheet colours (one `.<class>` per line under a `# contract:` header) and set `SITE_KIT_HIGHLIGHT_TOKENS` to it in `site-config.knobs`. The monitor's theme-drift arm prints the list to paste.

2. Live monitor — copy `templates/site-health.yml` verbatim into `.github/workflows/`, then set three groups of step env or delete the arm each belongs to: `ALT_DOMAIN` (drop the alternate-host probe if you serve no redirect alias), `RELEASE_NOTE_GLOB` / `RELEASE_NOTE_TAG_KEY` / `RELEASE_NOTE_URL_PATH` (drop the release-body arm if you publish no release notes), and `HIGHLIGHT_CSS_PATH` / `HIGHLIGHT_TOKENS_FILE` (the theme-drift arm, skipped while both are empty). The two `RESAMPLE_*` values bound the resample, and `RESAMPLE_ATTEMPTS: '1'` turns it off ([SPEC](SPEC.md#templatessite-healthyml) states their sets). A failure reds the run. Set the report step's `ISSUE_TRACKING: 'on'` and add `issues: write` to the permissions block to have it also open, update and close a `site-health` issue. The release-body arm needs the template's `contents: read` permission — it is an allowlist, not an addition — and `RELEASE_NOTE_URL_PATH` is the value worth checking twice: [site-kit/SPEC.md §templates/site-health.yml](SPEC.md#templatessite-healthyml) names the trap.

## Test

Run this arm with the gate binary `GATE_SDK_NATIVE_BIN` names, where `init` places it. In PowerShell, spell the line `./scripts/checkwright-gates <arm>` at the repository root, with `.exe` on native Windows:

```sh
gates="${GATE_SDK_NATIVE_BIN:-./scripts/checkwright-gates}"
"$gates" --run-gate-tests site-kit/gate-tests site-kit/checks
```

## License

Licensed under Apache-2.0, with the text in `LICENSE` beside this file in an installed copy and at the repository root in the source tree.
