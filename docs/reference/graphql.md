<!-- Generated from the command tree by tests/docs_reference.rs. Do not edit:
     regenerate with `UPDATE_DOCS_REFERENCE=1 cargo test --test docs_reference`. -->

# sn graphql

Run a GraphQL query against POST /api/now/graphql (`sn graphql <QUERY>`).

```text
sn graphql QUERY [--var KEY=VALUE ...] [--variables JSON] [--operation NAME] \
    [GLOBAL_FLAG ...]
```

**Arguments**

- `QUERY`: GraphQL document: inline text, @file (path), or @- (stdin).

**Flags**

- `--var KEY=VALUE`: Repeatable variable as key=value; the value is always a JSON string. For non-string variables (Int, input objects) use --variables.
- `--variables JSON`: All variables as one JSON object: inline, @file, or @- (stdin). --var entries are applied on top and win on conflict.
- `--operation NAME`: Operation name to execute, for a document that defines more than one.

Every command also takes the [global flags](README.md#global-flags). The synopsis notation is explained under [Syntax notation](README.md#syntax-notation).
