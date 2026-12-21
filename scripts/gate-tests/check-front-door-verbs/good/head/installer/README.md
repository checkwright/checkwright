# installer

| verb | asks | reads |
| --- | --- | --- |
| `init` | vendor | the payload |
| `doctor` | check | the toolchain |
| `diff` | compare | the manifest |
| `update` | upgrade | the manifest |
| `uninstall` | reverse | the manifest |
| `demo` | show | the payload |
| `prove` | prove | the head |
| `impact` | impact | the head |

| flag | verbs | means |
| --- | --- | --- |
| `--profile` | `init`, `update` | vendor this profile |
| `--recipe` | `init`, `update` | apply this recipe |
| `--no-recipe` | `init`, `update` | clear the recipes |
| `--dry-run` | `init`, `update`, `uninstall` | print the plan |
| `--force` | `init`, `update`, `uninstall` | overwrite |
| `--no-commit` | `init`, `update`, `uninstall` | leave the commit |
| `--personal` | `init`, `update` | install untracked |
| `--with-kit` | `init`, `update` | add a kit |
| `--without-kit` | `init`, `update` | remove a kit |
| `--with-gate` | `init`, `update` | add a gate |
| `--without-gate` | `init`, `update` | drop a gate |
| `--without-seed` | `init`, `update` | decline a seed |
| `--no-selection` | `init`, `update` | clear the selection |
| `--replace-selection` | `init`, `update` | replace the selection |
| `--libc` | `init`, `update` | prefer a libc |
| `--user` | `init`, `update`, `uninstall` | install one arm for the user |
| `--doctrine-only` | `init`, `update` | vendor the doctrine alone |
| `--doctrine-reference` | `init`, `update` | link the doctrine alone |
| `--binary` | `init`, `update` | commit the gate binary or keep it out of git |
| `--project` | `init` | place the hooks for a project elsewhere |
| `--target` | `impact` | preview the upgrade to this package |
