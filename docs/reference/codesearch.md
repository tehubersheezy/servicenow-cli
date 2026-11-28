<!-- Generated from the command tree by tests/docs_reference.rs. Do not edit:
     regenerate with `UPDATE_DOCS_REFERENCE=1 cargo test --test docs_reference`. -->

# sn codesearch

Find a string in script and code fields across the instance.

Uses the Code Search API (`sn codesearch <TERM>`). One row per matching field.

Searches every table the instance's Code Search is configured for (business rules, script includes, UI actions, client scripts, ACLs, …) in every application scope, in one call. Each row is `{table, sys_id, name, field, count, lines}`; `lines` holds each matching line with its neighbours, `match` telling them apart. Feed `table` and `sys_id` to `sn table get` or `sn open`.

Results are limited to records the caller can read: a caller without admin (or a delegated-developer role) typically sees few or none, under a successful exit. A search over every table can take a while, so `--timeout` defaults to 120s here.

```text
sn codesearch TERM [--table TABLE] [--scope SCOPE] [--limit N] \
    [GLOBAL_FLAG ...]
```

**Arguments**

- `TERM`: Text to find in script and code fields: a case-insensitive substring, matched literally (no wildcards or regex). Must not contain `^`, which the instance would split into separate query terms.

**Flags**

- `--table TABLE`: Search only this table (e.g. `sys_script_include`). Must be one of the tables Code Search is configured to search; an unknown one is refused with the list of those that are.
- `--scope SCOPE`: Search only one application scope: its name (`global`, `sn_codesearch`) or sys_id. Default: every scope.
- `--limit N`: Maximum records the instance examines (not hits: unreadable records count against it too). The instance clamps it to its `sn_codesearch.search.results.max` property, 500 unless changed. A result that may have been cut short is reported on stderr. Default: `500`.

Every command also takes the [global flags](README.md#global-flags). The synopsis notation is explained under [Syntax notation](README.md#syntax-notation).
