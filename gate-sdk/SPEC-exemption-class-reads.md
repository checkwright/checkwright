# SPEC amendment — the exemption class and a gate's moved settings are printed

Amends `gate-sdk/SPEC.md` for queue entries `exemption-class-knob-listing` and `roster-reading-settings`. The exemption-width policy judges only the knobs whose table row carries the exemption flag, and no arm prints that flag, so an adopter who chooses `file` or `bound` cannot list what the policy judges. The feature roster's JSON gives a gate's state and neither what its last clean run read nor which of its settings the consumer moved, so an adopter collects both by hand. Both read one fact, the row's exemption flag, so the listing lands the read and the roster reuses it.

**An operand, not a third arm (stage decision, not a ruling).** `--emit knob-values` is a second arm because a bare and an argued `knob-roster` would have given one spelling two meanings, defaults and resolved values. A subset of the defaults is the same meaning, so it rides `knob-roster` as an operand, and its rows keep the grammar consumers parse by position.

**A difference, never a direction (stage decision, not a ruling).** The knob table holds no strictness direction, so the roster says a setting moved and what it moved to, never that it is looser.

Refused:

- *A fourth column marking the class on every roster row.* Consumers parse the rows by position, and `check-docs-cmd` and `check-knob-default-coupling` read them.
- *The two keys on the person form.* The ask is the JSON's, and a padded row carrying a settings list would no longer be one line.

## What changes

### (1) `--emit knob-roster --exemption-class` {design-bearing} {user-facing: an adopter lists the knobs the exemption-width policy judges with one command}

`gate-sdk/SPEC.md` §The non-gate arm, the `--emit-knob-roster` paragraph, gains after its first sentence (**Not yet applied**):

> `--exemption-class` prints only the knobs whose row carries the exemption flag (§The exemption-width policy), in the same grammar and order. It is an operand selecting a subset of the same defaults, so the arm keeps one meaning. Any other argument is exit 2 naming the usage.

Its sentence "The arm takes no knob and reads no file." stands. The arm-table row's grammar names the one flag token, and the usage line drops "(it takes no argument)".

### (2) The policy names the command {mechanical}

`gate-sdk/SPEC.md` §The exemption-width policy replaces the sentence "No arm prints the class, so a clean run under `bound` says nothing about a knob outside it." with (**Not yet applied**):

> `--emit knob-roster --exemption-class` lists the class (§The non-gate arm). A clean run under `bound` says nothing about a knob outside it.

### (3) The roster's `reading` and `settings` keys {design-bearing} {user-facing: an adopter reads each gate's last clean line and every setting the tree moved off its default from one JSON document}

`gate-sdk/SPEC.md` §The feature roster, the `--json` paragraph, gains after its member list (**Not yet applied**):

> Each `gate` member also carries `reading` and `settings`; the other classes carry neither.
>
> - **`reading`** is the message of the gate's result in the `--sarif` log, verbatim, where that result is `pass` or `notApplicable`. A green member's message is its last clean line (§run-gates). It is `null` without `--sarif`, and where the log holds no result for the gate or a `fail`.
> - **`settings`** lists each knob the gate declares (§lib/gate.sh) whose resolved value in the invoking tree differs from its default, sorted by name. Each item carries `name`, `default`, `value` and `exemption`. The default is the one the knob resolves to with every knob at its default, so a derived default reads as the tree resolves it rather than as `--emit knob-roster` renders it. A scalar's `default` and `value` are strings, an indexed knob's arrays of strings in order, and a keyed knob's objects. A bound form (§The exemption-width policy) is stripped from the value, as every reader sees it. `exemption` is `true` where the row carries the exemption flag. A gate with no moved knob carries `[]`.
>
> The roster reports a difference and never calls one looser, since the knob table holds no strictness direction.

The paragraph's contract becomes `1.1.0`, an added field under the major (§run-gates, the verdict contract's version), and `docs/contracts/feature-roster/v1/roster.json` is regenerated with the two keys.

## Producers and consumers

- **Producers:** the knob tables' exemption flag, which the policy's class filters read inline today and the unit lifts into one predicate in `native/src/knobs/mod.rs` that the subset operand, the roster's `exemption` field and those filters all call; the SARIF log's green results; each gate's declared knob slice in its registry row.
- **Consumers:** an adopter, by hand or in a script; the shipped `feature-adoption` audit class's sweep, which reads this JSON already and by hand lists a gate's narrowed settings from the knob files (its step 3), so it ignores the new keys until its template takes them up, which this unit does not do; `init`'s post-upgrade view, which reads `(class, name)` alone and ignores the new keys.
- **Red on narrowing:** none. The roster rows, the knob-roster rows and the JSON's existing keys are unchanged.
- **Release surface:** `.workflow/release-declarations.md` gains one `added` bullet naming the operand and the two keys.

## Existing sections updated

The roster is from `git grep -n -E "knob-roster|feature-roster|No arm prints the class"` over the tracked tree outside `docs/posts`, read for the arms' grammar and the JSON's members.

- `gate-sdk/SPEC.md` §The non-gate arm — delta 1.
- `gate-sdk/SPEC.md` §The exemption-width policy — delta 2.
- `gate-sdk/SPEC.md` §The feature roster — delta 3.
- `native/src/knobs/mod.rs` — deltas 1 and 3, the class predicate and the subset.
- `native/src/emit/mod.rs` — delta 1, the arm-table row's grammar.
- `native/src/emit/feature_roster.rs` — delta 3, its `CONTRACT` and the two keys.
- `docs/contracts/feature-roster/v1/roster.json` — delta 3, regenerated.
- `.workflow/release-declarations.md` — deltas 1 and 3.
- `docs/gate-sdk/SPEC.md` and `docs/llms-full.txt` — all deltas, regenerated.

## Retired spellings

- None — "(it takes no argument)" leaves one usage line, and no name is retired.

## Definition of Done

- [ ] Deltas 1 to 3 merged with no information lost.
- [ ] Tests hold the subset equal to the class rows the tables flag, its rows byte-equal to the full roster's for the same knobs, and an unknown operand refused.
- [ ] Tests hold `reading` from a `pass`, from a `notApplicable`, `null` on a `fail` and without `--sarif`; `settings` empty at defaults, one item for a moved scalar, indexed and keyed knob each, a bound form stripped, and `exemption` set on a class knob.
- [ ] The golden regenerated and byte-compared; battery and the gate-sdk suite green.
- [ ] No SPEC carries a date, a version history or these units' slugs.
- [ ] Markers gone, amendment deleted, gaps filed.
