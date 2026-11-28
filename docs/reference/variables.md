<!-- Generated from the command tree by tests/docs_reference.rs. Do not edit:
     regenerate with `UPDATE_DOCS_REFERENCE=1 cargo test --test docs_reference`. -->

# sn variables

Catalog variables on a record: read, and write with verification.

**Commands**

- [`sn variables get`](#sn-variables-get): Read a record's variables as `[{name, label, value}]`.
- [`sn variables set`](#sn-variables-set): Write variables and verify they persisted (PUT /api/sn_sc/servicecatalog/variables).

## sn variables get

Read a record's variables as `[{name, label, value}]`.

```text
sn variables get TABLE [SYS_ID] [GLOBAL_FLAG ...]
```

**Arguments**

- `TABLE`: Table the record lives in (sc_req_item, or a record producer's target like incident), or a combined `table:sys_id` / `table:number` reference. An sc_task is resolved to its request item.
- `SYS_ID`: sys_id of the record. Omit when TABLE is a `table:id` reference.

## sn variables set

Write variables and verify they persisted (PUT /api/sn_sc/servicecatalog/variables).

```text
sn variables set TABLE [SYS_ID] [--data DATA | --field FIELD ...] \
    [GLOBAL_FLAG ...]
```

**Arguments**

- `TABLE`: Table the record lives in (sc_req_item, or a record producer's target like incident), or a combined `table:sys_id` / `table:number` reference. An sc_task is resolved to its request item.
- `SYS_ID`: sys_id of the record. Omit when TABLE is a `table:id` reference.

**Flags**

- `--data DATA`, `-D`: Body source: inline JSON object of name/value pairs, @file (path), or @- (stdin). Names are case-sensitive; values are raw (reference → sys_id, checkbox → true/false). Can't be combined with `--field`.
- `--field FIELD`, `-F`: Repeatable name=value. Use name=@file to read the value from a file (e.g. multi-line text). Mutually exclusive with --data. Can't be combined with `--data`.

```text
BODY INPUT:
  --data '<inline JSON>'             inline JSON object
  --data @body.json                  read body from a file (multi-line safe)
  --data @-                          read body from stdin (e.g. piped from jq)
  --field name=value                 set one field
  --field description=@notes.md      read one field's value from a file
```

Every command also takes the [global flags](README.md#global-flags). The synopsis notation is explained under [Syntax notation](README.md#syntax-notation).
