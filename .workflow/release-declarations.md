# contract: gate-sdk/SPEC.md §upgrade-smoke — the accumulating release declaration surface; the note's declaration-bearing sections in the note's grammar, Platforms excepted since composition derives it, appended by the session landing a kit-shipped change or the one discovering its omission, composed into the release note and drained to this header at the tag.

## Behavior changes

- **guard-kit's `inline_eval` and `sed_file` rules** — a loosening fix: the shared option walk now ends at the script word for `python` and `perl` as it already did for `node` and `ruby`, so a `-c`, `-e` or `-i` after the script is read as the script's own argument (guard-kit/SPEC.md §The generic ruleset, the walker rows). Problem: `python3 script.py -c '<loader>'` and `perl script.pl -e '<loader>'` were blocked as inline loaders, and `perl script.pl -i <file>` as an in-place rewrite, with a wrong steer. Probe: none, since the change only lets through calls that were blocked before. Nothing to do.
