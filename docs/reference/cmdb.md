<!-- Generated from the command tree by tests/docs_reference.rs. Do not edit:
     regenerate with `UPDATE_DOCS_REFERENCE=1 cargo test --test docs_reference`. -->

# sn cmdb

CMDB CIs by class: list, get, create, update, relations and class metadata.

**Commands**

- [`sn cmdb list`](#sn-cmdb-list): List CI records for a CMDB class.
- [`sn cmdb get`](#sn-cmdb-get): Get a CI record with relations.
- [`sn cmdb create`](#sn-cmdb-create): Create a CI record.
- [`sn cmdb update`](#sn-cmdb-update): Update a CI record (PATCH).
- [`sn cmdb meta`](#sn-cmdb-meta): Get metadata for a CMDB class.
- [`sn cmdb relation`](#sn-cmdb-relation): Relation operations on a CI.

## sn cmdb list

List CI records for a CMDB class.

```text
sn cmdb list CLASS [--query QUERY] [--setlimit SETLIMIT] [--offset OFFSET] \
    [GLOBAL_FLAG ...]
```

**Arguments**

- `CLASS`: CMDB class name (e.g. `cmdb_ci_server`).

**Flags**

- `--query QUERY`, `-q`: Encoded query, e.g. `active=true^priority=1`. Also spelled `--sysparm-query`.
- `--setlimit SETLIMIT`: Maximum records returned. Maps to sysparm_limit. Also spelled --limit or --setLimit. Also spelled `--sysparm-limit`, `--limit`, `--setLimit`. Default: `1000`.
- `--offset OFFSET`: Starting offset for manual pagination. Also spelled `--sysparm-offset`.

## sn cmdb get

Get a CI record with relations.

```text
sn cmdb get CLASS [SYS_ID] [GLOBAL_FLAG ...]
```

**Arguments**

- `CLASS`: CMDB class name (e.g. `cmdb_ci_linux_server`), or a combined `class:sys_id` / `class:number` reference.
- `SYS_ID`: sys_id of the CI. Omit when CLASS is a `class:id` reference.

## sn cmdb create

Create a CI record.

```text
sn cmdb create CLASS [--data DATA | --field FIELD ...] [--source SOURCE] \
    [GLOBAL_FLAG ...]
```

**Arguments**

- `CLASS`: CMDB class name (e.g. `cmdb_ci_linux_server`).

**Flags**

- `--data DATA`, `-D`: Body source: inline JSON, @file (path), or @- (stdin). Give the CI's fields flat; they are wrapped into the `attributes` envelope this API requires. A body whose `attributes` is a JSON object is already an envelope and keeps its shape (so `inbound_relations`/`outbound_relations` can ride along). Attribute values go out as strings either way, since the API casts each to a Java String and answers a JSON number or boolean with an HTTP 500; an object or array is refused up front. A flat body's top-level `source` is refused as ambiguous — pass provenance as --source. Can't be combined with `--field`.
- `--field FIELD`, `-F`: Repeatable name=value, wrapped into `attributes` and sent as a string (`cpu_count=8` goes out as "8"; the API 500s on a JSON number). Use name=@file to read the value from a file (e.g. multi-line text). Mutually exclusive with --data. Can't be combined with `--data`.
- `--source SOURCE`: Discovery source to record; required by the API. A choice value from `cmdb_ci.discovery_source` (list them with `sn schema choices cmdb_ci discovery_source`). Defaults to "Manual Entry" — name a real source only when standing in for it, since the IRE reconciles by source and a borrowed name lets that tool's next run overwrite this record. Rejected if the body already carries `source`.

```text
BODY INPUT:
  --data '<inline JSON>'             inline JSON object
  --data @body.json                  read body from a file (multi-line safe)
  --data @-                          read body from stdin (e.g. piped from jq)
  --field name=value                 set one field
  --field description=@notes.md      read one field's value from a file
```

## sn cmdb update

Update a CI record (PATCH).

```text
sn cmdb update CLASS [SYS_ID] [--data DATA | --field FIELD ...] \
    [--source SOURCE] [GLOBAL_FLAG ...]
```

**Arguments**

- `CLASS`: CMDB class name (e.g. `cmdb_ci_linux_server`), or a combined `class:sys_id` / `class:number` reference.
- `SYS_ID`: sys_id of the CI. Omit when CLASS is a `class:id` reference.

**Flags**

- `--data DATA`, `-D`: Body source: inline JSON, @file (path), or @- (stdin). Give the CI's fields flat; they are wrapped into the `attributes` envelope this API requires. A body whose `attributes` is a JSON object is already an envelope and keeps its shape. Attribute values go out as strings either way, since the API casts each to a Java String and answers a JSON number or boolean with an HTTP 500; an object or array is refused up front. A flat body's top-level `source` is refused as ambiguous — pass provenance as --source. Can't be combined with `--field`.
- `--field FIELD`, `-F`: Repeatable name=value, wrapped into `attributes` and sent as a string (`operational_status=2` goes out as "2"; the API 500s on a JSON number). Use name=@file to read the value from a file (e.g. multi-line text). Mutually exclusive with --data. Can't be combined with `--data`.
- `--source SOURCE`: Discovery source to record; required by the API. A choice value from `cmdb_ci.discovery_source` (list them with `sn schema choices cmdb_ci discovery_source`). Defaults to "Manual Entry" — name a real source only when standing in for it, since the IRE reconciles by source and a borrowed name lets that tool's next run overwrite this record. Rejected if the body already carries `source`.

```text
BODY INPUT:
  --data '<inline JSON>'             inline JSON object
  --data @body.json                  read body from a file (multi-line safe)
  --data @-                          read body from stdin (e.g. piped from jq)
  --field name=value                 set one field
  --field description=@notes.md      read one field's value from a file
```

## sn cmdb meta

Get metadata for a CMDB class.

```text
sn cmdb meta CLASS [GLOBAL_FLAG ...]
```

**Arguments**

- `CLASS`: CMDB class name (e.g. `cmdb_ci_linux_server`).

## sn cmdb relation

Relation operations on a CI.

**Commands**

- [`sn cmdb relation add`](#sn-cmdb-relation-add): Create a relation on a CI.
- [`sn cmdb relation delete`](#sn-cmdb-relation-delete): Delete a relation from a CI.

## sn cmdb relation add

Create a relation on a CI.

```text
sn cmdb relation add CLASS [SYS_ID] [--data DATA | --field FIELD ...] \
    [GLOBAL_FLAG ...]
```

**Arguments**

- `CLASS`: CMDB class name (e.g. `cmdb_ci_linux_server`), or a combined `class:sys_id` / `class:number` reference.
- `SYS_ID`: sys_id of the CI. Omit when CLASS is a `class:id` reference.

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

## sn cmdb relation delete

Delete a relation from a CI.

```text
sn cmdb relation delete CLASS [SYS_ID] [REL_SYS_ID] [--yes] [GLOBAL_FLAG ...]
```

**Arguments**

- `CLASS`: CMDB class name (e.g. `cmdb_ci_linux_server`), or a combined `class:sys_id` / `class:number` reference.
- `SYS_ID`: sys_id of the CI. With a `class:id` reference this slot holds the relation sys_id instead (positionals fill in order).
- `REL_SYS_ID`: sys_id of the relation to delete. Omit when CLASS is a `class:id` reference — the relation then sits one slot earlier.

**Flags**

- `--yes`, `-y`: Skip confirmation prompt (required for non-interactive use).

Every command also takes the [global flags](README.md#global-flags). The synopsis notation is explained under [Syntax notation](README.md#syntax-notation).
