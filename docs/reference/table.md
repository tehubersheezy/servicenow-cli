<!-- Generated from the command tree by tests/docs_reference.rs. Do not edit:
     regenerate with `UPDATE_DOCS_REFERENCE=1 cargo test --test docs_reference`. -->

# sn table

Read and write records in any table (Table API).

**Commands**

- [`sn table list`](#sn-table-list): List records.
- [`sn table get`](#sn-table-get): Get a single record by sys_id.
- [`sn table create`](#sn-table-create): Create a record.
- [`sn table update`](#sn-table-update): Patch a record (partial update).
- [`sn table delete`](#sn-table-delete): Delete a record.

## sn table list

List records.

```text
sn table list TABLE [--query QUERY] [--fields FIELDS] [--setlimit SETLIMIT] \
    [--offset OFFSET] [--display-value DISPLAY_VALUE] [--all] [--array] \
    [--max-records MAX_RECORDS] [--resume-from SYS_ID] [ADVANCED_FLAG ...] \
    [GLOBAL_FLAG ...]
```

**Arguments**

- `TABLE`: Table name (e.g. `incident`).

**Flags**

- `--query QUERY`, `-q`: Encoded query, e.g. `active=true^priority=1`. Also spelled `--sysparm-query`.
- `--fields FIELDS`, `-f`: Comma-separated fields to return. Also spelled `--sysparm-fields`.
- `--setlimit SETLIMIT`: Maximum records returned (default 1000). Maps to sysparm_limit. Also spelled --limit or --setLimit. Also spelled `--limit`, `--setLimit`, `--sysparm-limit`, `--page-size`. Default: `1000`.
- `--offset OFFSET`: Starting offset for manual pagination (ignored with --all). Also spelled `--sysparm-offset`.
- `--display-value DISPLAY_VALUE`: Resolve reference/choice fields: true (display values), false (raw), or all (both). Also spelled `--sysparm-display-value`. Values: `true`, `false`, `all`. Default: `true`.
- `--all`: Auto-paginate: stream every matching record (JSONL unless --array).
- `--array`: With --all, buffer into a single JSON array instead of JSONL.
- `--max-records MAX_RECORDS`: Cap total records returned (default 100000; 0 = unlimited). Default: `100000`.
- `--resume-from SYS_ID`: With --all, continue a keyset walk after this sys_id — the `resume_from` value an interrupted run printed in its error. Use the same query and fields as that run.

**Advanced flags**

- `--exclude-reference-link`: Strip reference-link URLs from reference fields. Also spelled `--sysparm-exclude-reference-link`.
- `--suppress-pagination-header`: Skip X-Total-Count calculation. Also spelled `--sysparm-suppress-pagination-header`.
- `--view VIEW`: Apply a named form/list view. Also spelled `--sysparm-view`.
- `--query-category QUERY_CATEGORY`: Query category for index selection. Also spelled `--sysparm-query-category`.
- `--query-no-domain`: Cross-domain access if authorized. Also spelled `--sysparm-query-no-domain`.
- `--no-count`: Skip the count query. Also spelled `--sysparm-no-count`.
- `--paginate PAGINATE`: With --all, how to walk pages. `keyset` (the default unless the query has its own ORDERBY) seeks past the last sys_id seen: no row is skipped or repeated when the table changes mid-walk, and no per-page count is run. `offset` follows the Link header, and is what a query with ORDERBY gets automatically.

  - `keyset`: `sys_id>last^ORDERBYsys_id` per page.
  - `offset`: Follow `Link: rel="next"` (sysparm_offset).

## sn table get

Get a single record by sys_id.

```text
sn table get TABLE [SYS_ID] [--fields FIELDS] [--display-value DISPLAY_VALUE] \
    [ADVANCED_FLAG ...] [GLOBAL_FLAG ...]
```

**Arguments**

- `TABLE`: Table name (e.g. `incident`), or a combined `table:sys_id` / `table:number` reference (e.g. `incident:INC0010001`).
- `SYS_ID`: sys_id of the record to fetch. Omit when TABLE is a `table:id` reference.

**Flags**

- `--fields FIELDS`, `-f`: Comma-separated fields to return. Also spelled `--sysparm-fields`.
- `--display-value DISPLAY_VALUE`: Resolve reference/choice fields: true (display values), false (raw), or all (both). Also spelled `--sysparm-display-value`. Values: `true`, `false`, `all`. Default: `true`.

**Advanced flags**

- `--exclude-reference-link`: Strip reference-link URLs from reference fields. Also spelled `--sysparm-exclude-reference-link`.
- `--view VIEW`: Apply a named form/list view. Also spelled `--sysparm-view`.
- `--query-no-domain`: Cross-domain access if authorized. Also spelled `--sysparm-query-no-domain`.

## sn table create

Create a record.

```text
sn table create TABLE [--data DATA | --field FIELD ...] [--fields FIELDS] \
    [--display-value DISPLAY_VALUE] [ADVANCED_FLAG ...] [GLOBAL_FLAG ...]
```

**Arguments**

- `TABLE`: Table name (e.g. `incident`).

**Flags**

- `--data DATA`, `-D`: Body source: inline JSON, @file (path), or @- (stdin). Use a file to avoid shell quoting on multi-line values. Can't be combined with `--field`.
- `--field FIELD`, `-F`: Repeatable name=value. Use name=@file to read the value from a file (e.g. multi-line text). Mutually exclusive with --data. Can't be combined with `--data`.
- `--fields FIELDS`, `-f`: Comma-separated fields to return on the created record. Also spelled `--sysparm-fields`.
- `--display-value DISPLAY_VALUE`: Resolve reference/choice fields: true (display values), false (raw), or all (both). Also spelled `--sysparm-display-value`. Values: `true`, `false`, `all`. Default: `true`.

**Advanced flags**

- `--exclude-reference-link`: Strip reference-link URLs from reference fields. Also spelled `--sysparm-exclude-reference-link`.
- `--input-display-value`: Interpret submitted values as display values (e.g. a user's name instead of its sys_id). Also spelled `--sysparm-input-display-value`.
- `--suppress-auto-sys-field`: Suppress auto-generation of the sys_created/sys_updated audit fields. Also spelled `--sysparm-suppress-auto-sys-field`.
- `--view VIEW`: Apply a named form/list view. Also spelled `--sysparm-view`.

```text
BODY INPUT:
  --data '<inline JSON>'             inline JSON object
  --data @body.json                  read body from a file (multi-line safe)
  --data @-                          read body from stdin (e.g. piped from jq)
  --field name=value                 set one field
  --field description=@notes.md      read one field's value from a file
```

## sn table update

Patch a record (partial update).

```text
sn table update TABLE [SYS_ID] [--data DATA | --field FIELD ...] \
    [--fields FIELDS] [--display-value DISPLAY_VALUE] [ADVANCED_FLAG ...] \
    [GLOBAL_FLAG ...]
```

**Arguments**

- `TABLE`: Table name (e.g. `incident`), or a combined `table:sys_id` / `table:number` reference (e.g. `incident:INC0010001`).
- `SYS_ID`: sys_id of the record to patch. Omit when TABLE is a `table:id` reference.

**Flags**

- `--data DATA`, `-D`: Body source: inline JSON, @file (path), or @- (stdin). Use a file to avoid shell quoting on multi-line values. Can't be combined with `--field`.
- `--field FIELD`, `-F`: Repeatable name=value. Use name=@file to read the value from a file (e.g. multi-line text). Mutually exclusive with --data. Can't be combined with `--data`.
- `--fields FIELDS`, `-f`: Comma-separated fields to return on the updated record. Also spelled `--sysparm-fields`.
- `--display-value DISPLAY_VALUE`: Resolve reference/choice fields: true (display values), false (raw), or all (both). Also spelled `--sysparm-display-value`. Values: `true`, `false`, `all`. Default: `true`.

**Advanced flags**

- `--exclude-reference-link`: Strip reference-link URLs from reference fields. Also spelled `--sysparm-exclude-reference-link`.
- `--input-display-value`: Interpret submitted values as display values (e.g. a user's name instead of its sys_id). Also spelled `--sysparm-input-display-value`.
- `--suppress-auto-sys-field`: Suppress auto-generation of the sys_created/sys_updated audit fields. Also spelled `--sysparm-suppress-auto-sys-field`.
- `--view VIEW`: Apply a named form/list view. Also spelled `--sysparm-view`.
- `--query-no-domain`: Cross-domain access if authorized. Also spelled `--sysparm-query-no-domain`.

```text
BODY INPUT:
  --data '<inline JSON>'             inline JSON object
  --data @body.json                  read body from a file (multi-line safe)
  --data @-                          read body from stdin (e.g. piped from jq)
  --field name=value                 set one field
  --field description=@notes.md      read one field's value from a file
```

## sn table delete

Delete a record.

```text
sn table delete TABLE [SYS_ID] [--yes] [ADVANCED_FLAG ...] [GLOBAL_FLAG ...]
```

**Arguments**

- `TABLE`: Table name (e.g. `incident`), or a combined `table:sys_id` / `table:number` reference (e.g. `incident:INC0010001`).
- `SYS_ID`: sys_id of the record to delete. Omit when TABLE is a `table:id` reference.

**Flags**

- `--yes`, `-y`: Skip confirmation prompt (required for non-interactive use).

**Advanced flags**

- `--query-no-domain`: Cross-domain access if authorized. Also spelled `--sysparm-query-no-domain`.

Every command also takes the [global flags](README.md#global-flags). The synopsis notation is explained under [Syntax notation](README.md#syntax-notation).
