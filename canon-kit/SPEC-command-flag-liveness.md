# SPEC amendment — check-command-liveness holds flags to the verb source, and reads a flag-led span against a named program

`check-command-liveness` ends its walk at a flag unless the verb source spells that flag as a path segment. A retired `--flag` after a live verb therefore passes, and the section lists "the flags after a verb" as deliberately not asserted. It also never reads a span opening with a flag, so a prose span naming a program's arm by a retired spelling (`--emit cache-ttl` after the arm became `--cache-ttl`) survives every check. This amendment adds two consumer-selected arms over the existing verb tree. The first holds every flag to the flags the verb source spells at its path. The second walks a flag-led span as if a named program opened it.

The amendment pairs two queue entries. Both arms ship as kit mechanism, inert by default. Arming this tree is filed separately: a verb source generated from the gate binary's arms, its freshness gate, the corpus knob over the queue and the governed prose, and a drain of what the arms find. So flag-span-arm-liveness delivers the kit arm, and its corpus is the consumer's choice, as every glob knob is.

## What changes

### (1) `CANON_KIT_COMMAND_LIVENESS_FLAGS=closed` holds each flag to the flags its path spells {design-bearing} {user-facing: a new knob, default `off`, under which the walk is today's}

The per-verb flag source is the verb source itself. A line spelling a flag after a path, `tool job --dry-run`, already declares that flag at that path, so no second list and no second owner is minted.

canon-kit/SPEC.md §check-command-liveness gains, after **The tree arm** bullet (**Not yet applied**):

> - **The flag mode**, `CANON_KIT_COMMAND_LIVENESS_FLAGS`, decides what a flag token means to the tree arm. A **flag** is `-` or `--`, then an ASCII letter, then letters, digits, `-` and `_`. A trailing `=value` is dropped before the flag is read, so `--emit=journal` reads as `--emit`. Under `off`, the default, a flag the path does not spell as a child ends the walk resolved, as above. Under `closed`, the verb source is also the flag source: the flags a path takes are its children that are flags. At a path:
>   - a flag naming a child that has children descends, as a verb does, so `tool --emit journal` walks as today;
>   - a flag naming a leaf child, or a marked child taking its one operand, is consumed and the walk stays at the path, since flags are siblings in any order;
>   - a flag naming no child reds, naming the path and the flags it takes.
>
>   Under `closed` the walk also reads past a leaf and past an operand. Each later flag is held to the deepest path the walk reached, and each later token that is not a flag is an operand. A shell operator still ends the walk, and so does `--` alone. So `tool job run --forse` reds against `tool job run`'s flags, and `tool item close <id> --force` holds `--force` to `tool item close`. A global flag is spelled at each path that takes it. The verb source is generated, so repeating a flag across paths costs the generator a loop and the reader nothing.

- **Why the verb source, not a flag file beside it.** A second list would give the tree two owners, and the verb source's own grammar already spells a flag at a path. Under `off` such a line keeps its meaning, a path segment. Under `closed` it is also the path's flag roster, so a consumer arming the mode regenerates its list with every flag per path.
- **Why off by default.** Under `closed`, a verb source spelling no flags reds every flag the prose carries. Arming the mode is a consumer's statement that its source is complete for flags, and that cannot be the default (doctrine-kit/DOCTRINE.md, Policy-as-choice).
- **The limits.** The **Deliberately not asserted** paragraph replaces "the flags after a verb, which need a per-verb flag grammar no list line carries" with "the flags after a verb under `off`, the default, since a verb source declares flags only where the consumer arms `closed`". **Honest limits** gains two sentences. A short-flag cluster, `-abc`, is one flag token and reds under `closed` unless a line spells it whole. A flag's own operand is known only where a line marks it with a placeholder, so an unmarked flag's value is read as the next token, an operand under `closed`.
- **§check-procedure-declaration arm D** walks a declared command through this arm's walk, so under `closed` it holds the declared command's flags too. Its paragraph names the mode beside the mark it already reads.
- **The validator** refuses a mode outside `off` and `closed`, naming the knob.

### (2) `CANON_KIT_COMMAND_LIVENESS_FLAG_ROOT` walks a flag-led span under a named program {design-bearing} {user-facing: a new knob, default empty, under which a flag-led span stays unread}

canon-kit/SPEC.md §check-command-liveness gains, after the flag mode bullet (**Not yet applied**):

> - **The flag-root arm** reads, while `CANON_KIT_COMMAND_LIVENESS_FLAG_ROOT` names a root, a span whose first token is a flag. It walks the span as if that root opened it. Prose about one tool names its arms bare, as `--emit file-gap` or `--cache-ttl`, and the root is the program those spans mean. So `--emit jornal` reds against the root's `--emit` children under either flag mode. A bare `--cache-tty` reds under `closed`, and under `off` it ends the walk resolved, as any unspelled flag does. A root the verb tree does not hold is exit 2, naming the knob, since every flag-led span would otherwise walk nothing.

- **A new arm, not a sibling member.** It reads the same corpus with the same span reader, walks the same tree from the same verb source, and reports in the same finding shape. A sibling member would duplicate the corpus knobs, the walk and the source spawn for a different first-token rule. Its clean-line count is the spans it read.
- **One root.** A prose corpus about several tools names their flags bare only where one tool is the subject. A consumer whose corpora differ in subject splits them with the exclude knob. A keyed root per glob would serve a case no ask names.
- **The Never read bullet** changes "a span opening with a flag (`--emit file-gap`)" to "a span opening with a flag (`--emit file-gap`), unless `CANON_KIT_COMMAND_LIVENESS_FLAG_ROOT` names a root".
- **The Red paragraph** and the clean line name the flag mode and the flag root beside the verb source.

### (3) The scenario tests hold both arms {mechanical}

The fixture pair binds one configuration, so both arms' cases go in `check-command-liveness.test.sh`:
- **Flag mode:** under `closed`, a spelled flag at a path, at a leaf and after a marked operand resolve, and a misspelt one reds at each. A marked flag takes its operand, and `--x=v` reads as `--x`. The same corpus under `off` stays clean.
- **Flag root:** a spelled flag-led span resolves; `--emit jornal` reds under `off`, and a bare misspelt flag reds under `closed` only. A root the tree lacks is exit 2. With the knob empty, the same corpus stays clean.
- **The validator:** a unit test in `native/src/knobs/canon_kit.rs` refuses a flag mode outside `off|closed`.

The `good/`+`bad/` pair is unchanged under the default `off`, which is the evidence the mode is inert unarmed.

## Producers and consumers

- **The flag mode.** Producer: the consumer's canon-kit config. Consumers: the tree arm's walk, §check-procedure-declaration arm D through that walk, the clean line, the validator and the knob roster.
- **The flag root.** Producer: the consumer's canon-kit config. Consumers: the flag-root arm, the clean line, the exit-2 check against the verb tree, and the knob roster.
- **The flag roster per path.** Producer: the consumer's verb source, a list file or a command, generated from its own tool. Consumer: the walk under `closed`. Nothing new reads it otherwise.
- **Red conditions on the narrowing.** `closed` narrows what passes: a flag the source does not spell at its path reds where it ended the walk resolved. A consumer arms it after generating flags into its source. The flag root narrows only spans that were unread.

## Existing sections updated

- `canon-kit/SPEC.md` — §check-command-liveness: the tree arm's following bullets, Never read, Red, the declaration paragraph, Honest limits and Deliberately not asserted (deltas 1, 2). §check-procedure-declaration arm D (delta 1). §Layout and configuration's command-liveness knob bullet (deltas 1, 2).
- `docs/canon-kit/SPEC.md` — the mirror, regenerated (deltas 1, 2).
- `native/src/knobs/canon_kit.rs` — two scalar rows, the config struct's fields, the validator and its unit test (deltas 1, 2, 3).
- `native/src/gates/command_liveness.rs` — the flag mode in the walk, the flag-root arm, the exit-2 root check and the clean line (deltas 1, 2).
- `native/src/gates/procedure_declaration.rs` — the walk call takes the mode (delta 1).
- `native/src/gates/mod.rs` — `check-command-liveness`'s declared knobs (deltas 1, 2), and `check-procedure-declaration`'s, which gain the flag mode alone, since arm D reads it through the shared walk and reads no flag root (delta 1).
- `canon-kit/gate-tests/check-command-liveness.test.sh` — the scenario cases (delta 3).
- `docs/check-graph.html` and any knob-roster projection — regenerated by their owning commands, as `docs/generated-projections.md` rosters them (all deltas).

The roster is from `grep -rn "COMMAND_LIVENESS" --include=*.rs --include=*.md --include=*.gate --include=*.sh .` over the tree at rev ea32751f0.

## Retired spellings

- None — every knob keeps its name, and a line spelling a flag keeps its meaning under the default mode.

## Definition of Done

- [ ] **Causal completeness** — every point of canon-kit/SPEC.md §The causal-completeness check holds for both knobs.
- [ ] **Merged with no information lost** — each addition re-phrases the canonical-spec text it refines rather than appending to it.
- [ ] **Amendment deleted** — this file removed on merge (`ls canon-kit/SPEC-*.md`).
- [ ] **Removals propagated** — none declared, and none made.
- [ ] **Battery and suites** — the full battery green and the canon-kit fixture suite run.
- [ ] **Gaps filed** — cross-component gaps discovered during the work filed as debt tasks, this tree's arming among them.
