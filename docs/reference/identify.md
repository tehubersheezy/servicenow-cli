<!-- Generated from the command tree by tests/docs_reference.rs. Do not edit:
     regenerate with `UPDATE_DOCS_REFERENCE=1 cargo test --test docs_reference`. -->

# sn identify

Identification and Reconciliation (CI create/update/query).

**Commands**

- [`sn identify create-update`](#sn-identify-create-update): Create or update a CI (POST /api/now/identifyreconcile).
- [`sn identify query`](#sn-identify-query): Identify a CI without modifying (POST /api/now/identifyreconcile/query).
- [`sn identify create-update-enhanced`](#sn-identify-create-update-enhanced): Create or update with enhanced options.
- [`sn identify query-enhanced`](#sn-identify-query-enhanced): Identify with enhanced options.

## sn identify create-update

Create or update a CI (POST /api/now/identifyreconcile).

```text
sn identify create-update [--data DATA | --field FIELD ...] \
    [--data-source DATA_SOURCE] [GLOBAL_FLAG ...]
```

**Flags**

- `--data DATA`, `-D`: Body source: inline JSON, @file (path), or @- (stdin). Use a file to avoid shell quoting on multi-line values. Can't be combined with `--field`.
- `--field FIELD`, `-F`: Repeatable name=value. Use name=@file to read the value from a file (e.g. multi-line text). Mutually exclusive with --data. Can't be combined with `--data`.
- `--data-source DATA_SOURCE`: Data source identifier.

```text
BODY INPUT:
  --data '<inline JSON>'             inline JSON object
  --data @body.json                  read body from a file (multi-line safe)
  --data @-                          read body from stdin (e.g. piped from jq)
  --field name=value                 set one field
  --field description=@notes.md      read one field's value from a file
```

## sn identify query

Identify a CI without modifying (POST /api/now/identifyreconcile/query).

```text
sn identify query [--data DATA | --field FIELD ...] \
    [--data-source DATA_SOURCE] [GLOBAL_FLAG ...]
```

**Flags**

- `--data DATA`, `-D`: Body source: inline JSON, @file (path), or @- (stdin). Use a file to avoid shell quoting on multi-line values. Can't be combined with `--field`.
- `--field FIELD`, `-F`: Repeatable name=value. Use name=@file to read the value from a file (e.g. multi-line text). Mutually exclusive with --data. Can't be combined with `--data`.
- `--data-source DATA_SOURCE`: Data source identifier.

```text
BODY INPUT:
  --data '<inline JSON>'             inline JSON object
  --data @body.json                  read body from a file (multi-line safe)
  --data @-                          read body from stdin (e.g. piped from jq)
  --field name=value                 set one field
  --field description=@notes.md      read one field's value from a file
```

## sn identify create-update-enhanced

Create or update with enhanced options.

```text
sn identify create-update-enhanced [--data DATA | --field FIELD ...] \
    [--data-source DATA_SOURCE] [--options OPTIONS] [GLOBAL_FLAG ...]
```

**Flags**

- `--data DATA`, `-D`: Body source: inline JSON, @file (path), or @- (stdin). Use a file to avoid shell quoting on multi-line values. Can't be combined with `--field`.
- `--field FIELD`, `-F`: Repeatable name=value. Use name=@file to read the value from a file (e.g. multi-line text). Mutually exclusive with --data. Can't be combined with `--data`.
- `--data-source DATA_SOURCE`: Data source identifier.
- `--options OPTIONS`: Comma-separated key:value options (e.g. `partial_payload:true,partial_commits:true`).

```text
BODY INPUT:
  --data '<inline JSON>'             inline JSON object
  --data @body.json                  read body from a file (multi-line safe)
  --data @-                          read body from stdin (e.g. piped from jq)
  --field name=value                 set one field
  --field description=@notes.md      read one field's value from a file
```

## sn identify query-enhanced

Identify with enhanced options.

```text
sn identify query-enhanced [--data DATA | --field FIELD ...] \
    [--data-source DATA_SOURCE] [--options OPTIONS] [GLOBAL_FLAG ...]
```

**Flags**

- `--data DATA`, `-D`: Body source: inline JSON, @file (path), or @- (stdin). Use a file to avoid shell quoting on multi-line values. Can't be combined with `--field`.
- `--field FIELD`, `-F`: Repeatable name=value. Use name=@file to read the value from a file (e.g. multi-line text). Mutually exclusive with --data. Can't be combined with `--data`.
- `--data-source DATA_SOURCE`: Data source identifier.
- `--options OPTIONS`: Comma-separated key:value options (e.g. `partial_payload:true,partial_commits:true`).

```text
BODY INPUT:
  --data '<inline JSON>'             inline JSON object
  --data @body.json                  read body from a file (multi-line safe)
  --data @-                          read body from stdin (e.g. piped from jq)
  --field name=value                 set one field
  --field description=@notes.md      read one field's value from a file
```

Every command also takes the [global flags](README.md#global-flags). The synopsis notation is explained under [Syntax notation](README.md#syntax-notation).
