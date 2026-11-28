<!-- Generated from the command tree by tests/docs_reference.rs. Do not edit:
     regenerate with `UPDATE_DOCS_REFERENCE=1 cargo test --test docs_reference`. -->

# sn schema

List tables, columns and choice values from the instance.

**Commands**

- [`sn schema tables`](#sn-schema-tables): List every table on the instance.
- [`sn schema columns`](#sn-schema-columns): List a table's columns, with type, mandatory and reference metadata.
- [`sn schema choices`](#sn-schema-choices): List the choice values available for one column.

## sn schema tables

List every table on the instance.

```text
sn schema tables [--filter FILTER] [--reference-only] [GLOBAL_FLAG ...]
```

**Flags**

- `--filter FILTER`: Case-insensitive substring filter on table name or label.
- `--reference-only`: Only tables that are referenced by another table.

## sn schema columns

List a table's columns, with type, mandatory and reference metadata.

```text
sn schema columns TABLE [--filter FILTER] [--type TYPE] [--mandatory] \
    [--writable] [--choices-only] [--references-only] [GLOBAL_FLAG ...]
```

**Arguments**

- `TABLE`: Table name (e.g. `incident`).

**Flags**

- `--filter FILTER`: Case-insensitive substring filter on column name or label.
- `--type TYPE`: Only columns of this internal type (e.g. `string`, `reference`).
- `--mandatory`: Only mandatory columns.
- `--writable`: Only columns the caller can write.
- `--choices-only`: Only columns backed by a choice list.
- `--references-only`: Only reference columns.

## sn schema choices

List the choice values available for one column.

```text
sn schema choices TABLE FIELD [GLOBAL_FLAG ...]
```

**Arguments**

- `TABLE`: Table name (e.g. `incident`).
- `FIELD`: Column to read the choice list from (e.g. `state`).

Every command also takes the [global flags](README.md#global-flags). The synopsis notation is explained under [Syntax notation](README.md#syntax-notation).
