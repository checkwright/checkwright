# Page

Preamble text with a list no section owns:

1. one
2. two
3. three

## Release

Procedure: `bin/tool.sh run`

What the command does, in order:

1. builds
2. tags
3. publishes

## Release check
Procedure: bash bin/tool.sh check

## Release quoted
Procedure: bash -e "bin/tool.sh" 'run'

## Release echoed
Procedure: echo "then; bin/gone.sh" && bash bin/tool.sh check

## Release tools
Procedure: TOOL_MODE=dist make dist

## Release host
Procedure: /opt/release/run.sh --all

## Release fenced

```text
1. a fenced list
2. is no step list
3. under a selected heading
```

## Build
Procedure: steps

1. configure
2. build

## Notes

1. an undeclared list
2. under a heading
3. the set does not select
