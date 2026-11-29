# Unread shapes

Never read: `--emit file-gap`, `./tool jbo`, `docs/a.md x`, `CANON_KIT_SPEC_NAME y`, `$ tool jbo`,
`spec::walk x`, `run_bounded() x`, `Program x` and `GIT_DIR=x`. A one-token `nosuchprog`
is unread under multi.

<!-- gen:begin -->
A generated `tool jbo run` is held out.
<!-- gen:end -->

```bash
`tool jbo run`
```

~~~
`tool jbo`
~~~

An inline comment <!-- `tool jbo` --> holds its span out.

<!-- command-liveness-exempt: a deliberately broken example -->
A valved example: `tool jbo run`.
