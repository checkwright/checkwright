# fixture — docs-cmd bad

A renamed script the docs still invoke:

```bash
bash bin/ghost.sh
```

A retired knob the docs still name: `GATE_SDK_RETIRED_KNOB`.

A retired knob in a double-backtick span: ``GATE_SDK_RETIRED_KNOB_TWO``.

An ANSI-C string keeps its escaped apostrophe, so the command after it is read:

```bash
echo $'it\'s'; bash bin/ghost2.sh
```

A retired knob on the second line of a wrapped span: ``echo
GATE_SDK_RETIRED_KNOB_WRAPPED``.
