<!-- Generated from the command tree by tests/docs_reference.rs. Do not edit:
     regenerate with `UPDATE_DOCS_REFERENCE=1 cargo test --test docs_reference`. -->

# sn gr

Read records via GraphQL with dot-walked reference fields.

```text
sn gr TABLE [--fields FIELDS | --count] [--query QUERY] [--setlimit SETLIMIT] \
    [--offset OFFSET] [--display-value DISPLAY_VALUE] [GLOBAL_FLAG ...]
```

**Arguments**

- `TABLE`: Table to query (e.g. incident).

**Flags**

- `--fields FIELDS`, `-f`: Comma-separated field paths, dot-walked through reference fields: `number,caller_id.manager.email`. Required unless --count. Can't be combined with `--count`.
- `--query QUERY`, `-q`: Encoded query (GraphQL queryConditions). ORDERBY/ORDERBYDESC clauses are honored here, unlike some REST list endpoints.
- `--count`: Emit only the matching row count, as {"count": N}. Can't be combined with `--fields`.
- `--setlimit SETLIMIT`: Maximum records returned. Maps to sysparm_limit. Also spelled --limit or --setLimit. Also spelled `--sysparm-limit`, `--limit`, `--setLimit`. Default: `100`.
- `--offset OFFSET`: Starting offset for manual pagination. Also spelled `--sysparm-offset`.
- `--display-value DISPLAY_VALUE`: Resolve reference/choice fields: true (display values), false (raw), or all (both). Also spelled `--sysparm-display-value`. Values: `true`, `false`, `all`. Default: `true`.

Every command also takes the [global flags](README.md#global-flags). The synopsis notation is explained under [Syntax notation](README.md#syntax-notation).
