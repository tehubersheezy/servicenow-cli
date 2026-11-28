<!-- Generated from the command tree by tests/docs_reference.rs. Do not edit:
     regenerate with `UPDATE_DOCS_REFERENCE=1 cargo test --test docs_reference`. -->

# sn attachment

Attachment operations (upload, download, list, delete).

**Commands**

- [`sn attachment list`](#sn-attachment-list): List attachments with optional query filter.
- [`sn attachment get`](#sn-attachment-get): Get attachment metadata by sys_id.
- [`sn attachment upload`](#sn-attachment-upload): Upload a file as an attachment.
- [`sn attachment download`](#sn-attachment-download): Download attachment content to a file or stdout.
- [`sn attachment delete`](#sn-attachment-delete): Delete an attachment.

## sn attachment list

List attachments with optional query filter.

```text
sn attachment list [--query QUERY] [--setlimit SETLIMIT] [--offset OFFSET] \
    [GLOBAL_FLAG ...]
```

**Flags**

- `--query QUERY`, `-q`: Encoded query, e.g. `active=true^priority=1`. Also spelled `--sysparm-query`.
- `--setlimit SETLIMIT`: Maximum records returned. Maps to sysparm_limit. Also spelled --limit or --setLimit. Also spelled `--sysparm-limit`, `--limit`, `--setLimit`. Default: `100`.
- `--offset OFFSET`: Starting offset for manual pagination. Also spelled `--sysparm-offset`.

## sn attachment get

Get attachment metadata by sys_id.

```text
sn attachment get SYS_ID [GLOBAL_FLAG ...]
```

**Arguments**

- `SYS_ID`: sys_id of the attachment.

## sn attachment upload

Upload a file as an attachment.

```text
sn attachment upload [--table TABLE] --record RECORD --file FILE \
    [--file-name FILE_NAME] [--content-type CONTENT_TYPE] \
    [--encryption-context ENCRYPTION_CONTEXT] [GLOBAL_FLAG ...]
```

**Flags**

- `--table TABLE`: Table to attach to (e.g. `incident`). Optional when --record is a `table:id` reference.
- `--record RECORD`: sys_id of the record to attach to, or a combined `table:sys_id` / `table:number` reference (e.g. `incident:INC0010001`).
- `--file FILE`: Path to the file to upload.
- `--file-name FILE_NAME`: File name override (defaults to the file's basename).
- `--content-type CONTENT_TYPE`: Content type (auto-detected if not specified).
- `--encryption-context ENCRYPTION_CONTEXT`: Encryption context sys_id.

## sn attachment download

Download attachment content to a file or stdout.

```text
sn attachment download SYS_ID [--out PATH] [GLOBAL_FLAG ...]
```

**Arguments**

- `SYS_ID`: sys_id of the attachment.

**Flags**

- `--out PATH`, `-o`: Write the file here. Defaults to stdout.

  NOT `--output`: that name belongs to the global `--output default|raw|table`. clap merges args by id, so a second `output` here shadowed the global one's type and made `GlobalFlags` downcast an `OutputMode` out of a `String` — panicking on \*every\* `attachment download`, with or without the flag. Keep this id distinct from any global.

## sn attachment delete

Delete an attachment.

```text
sn attachment delete SYS_ID [--yes] [GLOBAL_FLAG ...]
```

**Arguments**

- `SYS_ID`: sys_id of the attachment.

**Flags**

- `--yes`, `-y`: Skip confirmation prompt (required for non-interactive use).

Every command also takes the [global flags](README.md#global-flags). The synopsis notation is explained under [Syntax notation](README.md#syntax-notation).
