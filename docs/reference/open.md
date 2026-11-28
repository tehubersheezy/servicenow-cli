<!-- Generated from the command tree by tests/docs_reference.rs. Do not edit:
     regenerate with `UPDATE_DOCS_REFERENCE=1 cargo test --test docs_reference`. -->

# sn open

Open a record form or a list view in the web UI.

```text
sn open TABLE [SYS_ID] [--query QUERY] [--print-url] [GLOBAL_FLAG ...]
```

**Arguments**

- `TABLE`: Table name (e.g. `incident`), or a combined `table:sys_id` / `table:number` reference (e.g. `incident:INC0010001`).
- `SYS_ID`: sys_id of the record. Omit it (and use a bare TABLE) to open the table's list view instead of a record form. Can't be combined with `--query`.

**Flags**

- `--query QUERY`, `-q`: Encoded query filtering the list view, e.g. `active=true^priority=1`. List view only: refused together with a record (SYS_ID or a `table:id` reference). Also spelled `--sysparm-query`. Can't be combined with `SYS_ID`.
- `--print-url`: Print the URL to stdout instead of opening a browser.

Every command also takes the [global flags](README.md#global-flags). The synopsis notation is explained under [Syntax notation](README.md#syntax-notation).
