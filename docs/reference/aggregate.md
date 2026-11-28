<!-- Generated from the command tree by tests/docs_reference.rs. Do not edit:
     regenerate with `UPDATE_DOCS_REFERENCE=1 cargo test --test docs_reference`. -->

# sn aggregate

Aggregate statistics for a table (GET /api/now/stats/{table}).

```text
sn aggregate TABLE [--query QUERY] [--avg-fields AVG_FIELDS] [--count] \
    [--min-fields MIN_FIELDS] [--max-fields MAX_FIELDS] \
    [--sum-fields SUM_FIELDS] [--group-by GROUP_BY] [--order-by ORDER_BY] \
    [--having HAVING] [--display-value DISPLAY_VALUE] \
    [--query-category QUERY_CATEGORY] [GLOBAL_FLAG ...]
```

**Arguments**

- `TABLE`: Table name (e.g. `incident`).

**Flags**

- `--query QUERY`, `-q`: Encoded query filter. Also spelled `--sysparm-query`.
- `--avg-fields AVG_FIELDS`: Comma-separated fields to average. Also spelled `--sysparm-avg-fields`.
- `--count`: Count the number of records in the query. Also spelled `--sysparm-count`.
- `--min-fields MIN_FIELDS`: Comma-separated fields for minimum value. Also spelled `--sysparm-min-fields`.
- `--max-fields MAX_FIELDS`: Comma-separated fields for maximum value. Also spelled `--sysparm-max-fields`.
- `--sum-fields SUM_FIELDS`: Comma-separated fields to sum. Also spelled `--sysparm-sum-fields`.
- `--group-by GROUP_BY`: Comma-separated fields to group by. Also spelled `--sysparm-group-by`.
- `--order-by ORDER_BY`: Comma-separated fields to order by. Also spelled `--sysparm-order-by`.
- `--having HAVING`: Aggregate filter (HAVING clause). Also spelled `--sysparm-having`.
- `--display-value DISPLAY_VALUE`: Resolve reference/choice fields: true (display values), false (raw), or all (both). Also spelled `--sysparm-display-value`. Values: `true`, `false`, `all`. Default: `true`.
- `--query-category QUERY_CATEGORY`: Query category for index selection. Also spelled `--sysparm-query-category`.

Every command also takes the [global flags](README.md#global-flags). The synopsis notation is explained under [Syntax notation](README.md#syntax-notation).
