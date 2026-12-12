# contract: release-declarations
## Behavior changes
- **`api::old_fn_v2` is removed** — call `api::new_fn` in its place. Problem: two spellings of one call. Probe: none. Replace the call.
