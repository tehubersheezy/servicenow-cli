<!-- Generated from the command tree by tests/docs_reference.rs. Do not edit:
     regenerate with `UPDATE_DOCS_REFERENCE=1 cargo test --test docs_reference`. -->

# sn cache

Offline schema index: list tables and columns with no network.

Build it once, then list tables and columns (and complete them in the shell) offline.

**Commands**

- [`sn cache refresh`](#sn-cache-refresh): Build (or rebuild) the offline schema index for the profile's instance: every table, its parent, and its columns. Needs sys_dictionary read (admin); other profiles get a tables-only index. Requests default to a 120s timeout here.
- [`sn cache status`](#sn-cache-status): Show where the index lives, when it was built and what it holds. Offline.
- [`sn cache tables`](#sn-cache-tables): List table names from the index, optionally only those starting with PREFIX. Offline.
- [`sn cache columns`](#sn-cache-columns): List a table's columns from the index — its own plus every inherited one. Offline.

## sn cache refresh

Build (or rebuild) the offline schema index for the profile's instance: every table, its parent, and its columns. Needs sys_dictionary read (admin); other profiles get a tables-only index. Requests default to a 120s timeout here.

```text
sn cache refresh [GLOBAL_FLAG ...]
```

## sn cache status

Show where the index lives, when it was built and what it holds. Offline.

```text
sn cache status [GLOBAL_FLAG ...]
```

## sn cache tables

List table names from the index, optionally only those starting with PREFIX. Offline.

```text
sn cache tables [PREFIX] [GLOBAL_FLAG ...]
```

**Arguments**

- `PREFIX`: Only tables whose name starts with this (e.g. `cmdb_ci_`).

## sn cache columns

List a table's columns from the index — its own plus every inherited one. Offline.

```text
sn cache columns TABLE [GLOBAL_FLAG ...]
```

**Arguments**

- `TABLE`: Table name (e.g. `incident`).

Every command also takes the [global flags](README.md#global-flags). The synopsis notation is explained under [Syntax notation](README.md#syntax-notation).
