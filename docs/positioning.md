---
title: Where Checkwright sits
nav_parent: methodology
nav_child_order: 4
---

# Where Checkwright sits

A coding agent runs inside a stack of layers, and where a tool sits in that stack decides what it can and cannot promise. This page places Checkwright in that stack and states which harnesses it runs under and which it merely adapts to.

## The layer model

Read the stack from the model up:

1. **The model** — the language model that generates the work, token by token.
2. **The harness** — the agent runtime that loops the model over tools: read a file, write one, run a command.
3. **The harness prompt** — the closed system instructions the harness ships. The model cannot see around them, and project-level config loads *under* them: it can add, but it cannot override.
4. **Checkwright** — harness-loaded project content (CLAUDE.md, the stage skills) *plus* gates that run outside the model entirely. It shapes and audits the behavior the lower layers produce.

Checkwright is layer-4 content, and that subordination is the whole design constraint. A layer-4 instruction is a request the harness may honor; it is not a guarantee. The worked ceiling: [upstream Claude Code issue #75214](https://github.com/anthropics/claude-code/issues/75214), where project-level config cannot lift the harness's Task ask-first default, because the default lives in the closed layer-3 prompt. So anything that must hold lives in gates: programs that run outside the model, that a harness cannot re-interpret or decline. The instructions shape; the gates enforce. As [Agent orchestration](orchestration.md) frames it, Checkwright sits beneath the coordinating layer and claims no security or trust-layer ground.

## The bounded promise

<!-- prose-tell-exempt: operator-approved verbatim wording -->
Checkwright's own claims lead with what a gate does: it catches a reproducible class of unsupported claim before merge. A gate checks that the evidence a claim rests on exists and agrees with the tree (a recorded test run, a stage stamp, a path a task names). It does not judge whether the code does what the task says ([What the gates check against your code](spec-toolkits.md#what-the-gates-check-against-your-code)). So a headline, a release-note opener or a summary names the class caught, and never promises verification, correctness or a guarantee without qualifying it. Each such sentence stands alone, because a coding agent evaluating the tool quotes the sentence to a person, not the page around it.

## The tiered compatibility claim

Compatibility here is tiered, not blanket:

<!-- measured: gate-substrates=native -->
- **Tier one — runs anywhere.** The gate battery is a prebuilt binary, with bash left in the library and tooling around it, over a coreutils toolchain. No gate reads a harness surface, so the battery runs under any harness, under any CI, or under no harness at all. This is the layer that does the enforcing, and it has no harness dependency to compromise.
- **Tier two — configurable at the core, Claude-Code-native at the edges.** The always-loaded agent file is **configuration, not a port**: [the next section](#running-under-an-agentsmd-harness) runs the kits under an `AGENTS.md` harness. What stays genuinely Claude-Code-native is the residue with no cross-harness target: the stage-skill auto-load bindings (the `.claude/` shims that point a `/build` at its template — one binding, not the mechanism, which is plain markdown run by path) and the settings pins, the session-hook wiring, and memory-off enforcement (no standard cross-harness settings surface exists to port them to).

The part that must be portable — enforcement — is; only the harness-native bindings and settings residue are adapter work. The enforcement tier is tested beside two spec-authoring toolkits, each governed by a recipe on a tree in its own layout: [Spec toolkits](spec-toolkits.md).

## Running under an AGENTS.md harness

Checkwright defaults to `CLAUDE.md` as the always-loaded agent file, but no kit mechanism resolves that file by literal — each reads its kit's knob. A consumer whose harness reads `AGENTS.md` (or any other always-loaded agent file) runs every kit mechanism by pointing those knobs at that file. The path is exercised: context-kit's `--agents-md-smoke` arm stands up an `AGENTS.md` consumer, sets the knobs below, and runs the full battery green.

Set the agent-file knobs in your kit config seams, each to your agent file:

- `GATE_SDK_AGENT_FILE` — the root-tiering allowlist's agent-file entry (gate-sdk).
- `LIFECYCLE_KIT_AGENT_FILE` — the lifecycle registration + shim-restatement corpus (lifecycle-kit).
- `DOCTRINE_KIT_AGENT_FILE` — the always-loaded doctrine block's host (doctrine-kit).
- `CONTEXT_KIT_SURFACES` and `CONTEXT_KIT_BREVITY_FILE` — the measured always-loaded surface and the brevity target (context-kit).
- `CANON_KIT_MANIFEST_FILES` — the prose manifest that must govern the agent file (canon-kit).

The kit-injected always-loaded blocks (each kit's `<!-- kit:begin -->` / `<!-- kit:end -->` markers) land in whichever file `CONTEXT_KIT_SURFACES` names. The stage skills need no Claude shim grammar: an `AGENTS.md` harness runs a stage by invoking its template (`lifecycle-kit/templates/stages/*.md`) directly.

Two honest limits:

- **Settings stay Claude-Code-native.** The settings pins, the session-context hook wiring, and memory-off enforcement are the residue tier two names.
- **Trigger lists carry default literals.** The gates' `# graph:` manifests carry the default `CLAUDE.md` literal, and the pre-commit hook's selection and the graph artifact's trigger lists both read them. A nondefault agent file means adjusting the affected `# graph:` trigger lines and regenerating the graph artifact, or relying on full-battery runs (the gate binary's `--run`), which read the knobs and are agent-file-agnostic.

## The memory-off position

Durable guidance belongs in tracked manifests — the CLAUDE.md, the kit SPECs, committed briefs — that the whole team and every fresh session read identically from the tree. It does not belong in per-user harness memory, which forks silently: one operator's remembered fact is invisible to the next session and to every teammate, so the guidance an agent acts on stops being auditable from the repository alone. Checkwright therefore holds harness auto-memory off with a gate, across whichever memory convention a harness offers. The invariant is owned by [`context-kit/SPEC.md §The memory-off doctrine`](https://github.com/checkwright/checkwright/blob/master/context-kit/SPEC.md#the-memory-off-doctrine) and enforced by `check-memory-off`.

## The design-philosophy contrast

Approaches that make a coding agent follow a process cluster into recognizable stances. The contrast is drawn at the level of stance, not feature: a scored capability table would be a maintained artifact that rots the moment either side changes.

**Against the rules-file stance.** The common approach writes the process down as a conventions file the agent is asked to follow at load time. Checkwright loads such a file too, but treats it as the *shaping* half only; the enforcing half lives in gates that run outside the model. That split is what the provenance seam protects, the rule that a kit ships generic mechanism and never the rule content of the project it came from. So the mechanism ships and publishes no one's rules. A single conventions file instead fuses process and private content into one artifact you can neither share without leaking nor keep without re-authoring.

**Against the harness-memory stance.** The other approach lets the agent accumulate learned process in per-user memory that carries across sessions. Checkwright holds that memory off (the position above) and puts the process in a state machine instead: which stage a task sits in, and the evidence advancing it, are tracked files that every session and every teammate reads identically from the tree. Remembered process answers only to the operator who taught it; a state machine over the tree answers to the repository. The machine is owned by [`lifecycle-kit/SPEC.md §The state machine`](https://github.com/checkwright/checkwright/blob/master/lifecycle-kit/SPEC.md#the-state-machine).

Both other stances put what governs the work where only the model, or only one operator, can see it. Checkwright's wager is the opposite: enforcement outside the model, state on the tree, so the process that produced any commit is auditable from the repository alone.

## Matching effort to the stage

The stages do not make equal demands on the model, and it is worth dialing effort to match. Scope and align are the reasoning-dense stages: scope decides what a task *is* and where its boundary falls, and align reconciles the spec corpus and resolves cross-component amendments, where a wrong call travels furthest before code exists to catch it. Build is the mechanical stage: it implements a settled plan against a spec, with the gates there to catch a drifting hand. Validate and close stay judgment-heavy in another register: validate weighs whether the evidence earns the claim, and close triages what was learned against what to defer.

So spend the model's deepest reasoning where a mistake is a *design* mistake (scope, align) or a judgment over evidence (validate, close), and let a mechanical build run leaner. These are effort tiers, never a stage-to-model roster, which would rot with the next model lineup and bind the methodology to one vendor. Which model or setting realizes each tier is the operator's call.

This dial is orthogonal to delegation. The token lever owned by [`delegation-kit/SPEC.md §The delegation model`](https://github.com/checkwright/checkwright/blob/master/delegation-kit/SPEC.md#the-delegation-model) decides *where* work runs, fanning audits and sweeps out to sub-agents to spare the session's context, while effort-tiering decides *how hard the model thinks*. A build can be low-effort and heavily delegated, an align high-effort and not delegated at all.

## Where to go next

- [Why Checkwright](methodology.md) — the delivery-methodology essay behind the mechanism.
- [The kits](index.md#the-kits) — one page per kit, in reading order.
