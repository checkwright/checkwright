# fixture — docs-cmd good

Run the suite (a command-position and a `bash`-prefixed invocation, both tracked):

```bash
bin/tool.sh
bash bin/tool.sh
```

A separator a string quotes stays inside its command, so the quoted text invokes nothing:

```bash
echo "then; bash bin/ghost.sh" | bash bin/tool.sh
```

Vendor an optional config. The destination is the consumer's — not tracked — and
rides in argument position, so neither `cp` operand is an invocation to resolve:

```bash
cp gate-sdk/templates/example-config.sh scripts/example-config.sh   # optional
```

Config knobs `GATE_SDK_GATES_DIR` and the cross-kit-read `GATE_SDK_NATIVE_BIN` resolve
against the kits' code, and the `CANON_KIT_COMMENT_*` family stem resolves too.

A never-tracked hypothetical `bin/never-tracked.sh` is no stale identifier, and the
kit-relative `lib/gate.sh` resolves under another kit root.

A separator inside an ANSI-C string with an escaped apostrophe stays inside its command:

```bash
echo $'a\'; bash bin/ghost.sh' | bash bin/tool.sh
```
