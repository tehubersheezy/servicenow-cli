<!-- Generated from the command tree by tests/docs_reference.rs. Do not edit:
     regenerate with `UPDATE_DOCS_REFERENCE=1 cargo test --test docs_reference`. -->

# sn import

Import Set operations (staging table imports).

**Commands**

- [`sn import create`](#sn-import-create): Insert a single record into a staging table.
- [`sn import bulk`](#sn-import-bulk): Insert multiple records into a staging table.
- [`sn import get`](#sn-import-get): Retrieve an import set record.

## sn import create

Insert a single record into a staging table.

```text
sn import create STAGING_TABLE [--data DATA | --field FIELD ...] \
    [GLOBAL_FLAG ...]
```

**Arguments**

- `STAGING_TABLE`: Staging table name.

**Flags**

- `--data DATA`, `-D`: Body source: inline JSON, @file (path), or @- (stdin). Use a file to avoid shell quoting on multi-line values. Can't be combined with `--field`.
- `--field FIELD`, `-F`: Repeatable name=value. Use name=@file to read the value from a file (e.g. multi-line text). Mutually exclusive with --data. Can't be combined with `--data`.

```text
BODY INPUT:
  --data '<inline JSON>'             inline JSON object
  --data @body.json                  read body from a file (multi-line safe)
  --data @-                          read body from stdin (e.g. piped from jq)
  --field name=value                 set one field
  --field description=@notes.md      read one field's value from a file
```

## sn import bulk

Insert multiple records into a staging table.

```text
sn import bulk STAGING_TABLE --data DATA [GLOBAL_FLAG ...]
```

**Arguments**

- `STAGING_TABLE`: Staging table name.

**Flags**

- `--data DATA`, `-D`: JSON array of records (or `{"records": [...]}`), @file, or @- for stdin.

## sn import get

Retrieve an import set record.

```text
sn import get STAGING_TABLE SYS_ID [GLOBAL_FLAG ...]
```

**Arguments**

- `STAGING_TABLE`: Staging table name.
- `SYS_ID`: sys_id of the import set record.

Every command also takes the [global flags](README.md#global-flags). The synopsis notation is explained under [Syntax notation](README.md#syntax-notation).
