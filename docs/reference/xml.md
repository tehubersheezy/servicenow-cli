<!-- Generated from the command tree by tests/docs_reference.rs. Do not edit:
     regenerate with `UPDATE_DOCS_REFERENCE=1 cargo test --test docs_reference`. -->

# sn xml

Move records between instances as unload XML: export a query, import the file.

**Commands**

- [`sn xml export`](#sn-xml-export): Write the records a query matches to stdout as unload XML, with their journal entries and attachments. `sn xml import` loads the result.
- [`sn xml import`](#sn-xml-import): Upload an unload XML file. Writes straight to the tables the file names, keeping sys_ids and skipping business rules. Overwrites existing rows and honours DELETE actions: gated behind --yes. Requires admin. The instance reports nothing about the load, so a success means the file was accepted.

## sn xml export

Write the records a query matches to stdout as unload XML, with their journal entries and attachments. `sn xml import` loads the result.

```text
sn xml export TABLE QUERY [--limit LIMIT] [GLOBAL_FLAG ...]
```

**Arguments**

- `TABLE`: Table to export. A parent table's rows arrive under their child class.
- `QUERY`: Encoded query selecting the records (`active=true^priority=1`).

**Flags**

- `--limit LIMIT`, `-l`: Export at most this many records. The instance caps an export at its `glide.xml.export.limit` (10,000 by default) whatever this says.

## sn xml import

Upload an unload XML file. Writes straight to the tables the file names, keeping sys_ids and skipping business rules. Overwrites existing rows and honours DELETE actions: gated behind --yes. Requires admin. The instance reports nothing about the load, so a success means the file was accepted.

```text
sn xml import FILE [--yes] [GLOBAL_FLAG ...]
```

**Arguments**

- `FILE`: Unload XML file from `sn xml export`, or `-` for stdin.

**Flags**

- `--yes`, `-y`: Skip the confirmation prompt (required when stdin is not a terminal).

Every command also takes the [global flags](README.md#global-flags). The synopsis notation is explained under [Syntax notation](README.md#syntax-notation).
