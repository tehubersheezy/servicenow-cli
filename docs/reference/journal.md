<!-- Generated from the command tree by tests/docs_reference.rs. Do not edit:
     regenerate with `UPDATE_DOCS_REFERENCE=1 cargo test --test docs_reference`. -->

# sn journal

Comments and work notes for one record, parsed into entries.

```text
sn journal TABLE [SYS_ID] [--comments | --work-notes] \
    [--source SOURCE | --raw] [--limit N] [GLOBAL_FLAG ...]
```

**Arguments**

- `TABLE`: Table the record lives in (e.g. `incident`), or a combined `table:sys_id` / `table:number` reference (e.g. `incident:INC0010001`).
- `SYS_ID`: sys_id of the record. Omit when TABLE is a `table:id` reference.

**Flags**

- `--comments`: Only customer-visible comments. Can't be combined with `--work-notes`.
- `--work-notes`: Only work notes. Can't be combined with `--comments`.
- `--source SOURCE`: Where to read from. `record` parses the record's rendered journal columns (works for any role that can read the record; timestamps in the caller's timezone). `table` reads sys_journal_field rows (UTC timestamps, usernames — but ACL-locked to admin-ish roles by default). Values: `record`, `table`. Default: `record`. Can't be combined with `--raw`.
- `--limit N`: Keep only the newest N entries. With --source table the cap is applied server-side; otherwise after parsing. Can't be combined with `--raw`.
- `--raw`: Emit the unparsed rendered stream as a JSON string (record source only). Can't be combined with `--source`, `--limit`.

Every command also takes the [global flags](README.md#global-flags). The synopsis notation is explained under [Syntax notation](README.md#syntax-notation).
