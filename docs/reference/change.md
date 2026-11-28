<!-- Generated from the command tree by tests/docs_reference.rs. Do not edit:
     regenerate with `UPDATE_DOCS_REFERENCE=1 cargo test --test docs_reference`. -->

# sn change

Change Management operations (normal, emergency, standard).

**Commands**

- [`sn change list`](#sn-change-list): List change requests.
- [`sn change get`](#sn-change-get): Get a change request by sys_id.
- [`sn change create`](#sn-change-create): Create a change request.
- [`sn change update`](#sn-change-update): Update (PATCH) a change request.
- [`sn change delete`](#sn-change-delete): Delete a change request.
- [`sn change nextstates`](#sn-change-nextstates): Get valid next states for a change.
- [`sn change approvals`](#sn-change-approvals): Update approval state on a change.
- [`sn change risk`](#sn-change-risk): Update the risk assessment of a change.
- [`sn change schedule`](#sn-change-schedule): Get the schedule for a change.
- [`sn change task`](#sn-change-task): Change task operations.
- [`sn change ci`](#sn-change-ci): CI relationship operations on a change.
- [`sn change conflict`](#sn-change-conflict): Conflict operations on a change.
- [`sn change models`](#sn-change-models): List change models.
- [`sn change templates`](#sn-change-templates): List standard change templates.

## sn change list

List change requests.

```text
sn change list [--type TYPE] [--query QUERY] [--fields FIELDS] \
    [--setlimit SETLIMIT] [--offset OFFSET] [--display-value DISPLAY_VALUE] \
    [ADVANCED_FLAG ...] [GLOBAL_FLAG ...]
```

**Flags**

- `--type TYPE`: Filter by change type. Values: `normal`, `emergency`, `standard`.
- `--query QUERY`, `-q`: Encoded query, e.g. `active=true^priority=1`. Also spelled `--sysparm-query`.
- `--fields FIELDS`, `-f`: Comma-separated fields to return. Also spelled `--sysparm-fields`.
- `--setlimit SETLIMIT`: Maximum records returned. Maps to sysparm_limit. Also spelled --limit or --setLimit. Also spelled `--sysparm-limit`, `--limit`, `--setLimit`. Default: `1000`.
- `--offset OFFSET`: Starting offset for manual pagination. Also spelled `--sysparm-offset`.
- `--display-value DISPLAY_VALUE`: Resolve reference/choice fields: true (display values), false (raw), or all (both). Also spelled `--sysparm-display-value`. Values: `true`, `false`, `all`. Default: `true`.

**Advanced flags**

- `--exclude-reference-link`: Strip reference-link URLs from reference fields. Also spelled `--sysparm-exclude-reference-link`.
- `--view VIEW`: Apply a named form/list view. Also spelled `--sysparm-view`.

## sn change get

Get a change request by sys_id.

```text
sn change get SYS_ID [--type TYPE] [--fields FIELDS] \
    [--display-value DISPLAY_VALUE] [ADVANCED_FLAG ...] [GLOBAL_FLAG ...]
```

**Arguments**

- `SYS_ID`: sys_id of the change request.

**Flags**

- `--type TYPE`: Get a specific change type (uses type-specific endpoint). Values: `normal`, `emergency`, `standard`.
- `--fields FIELDS`, `-f`: Comma-separated fields to return. Also spelled `--sysparm-fields`.
- `--display-value DISPLAY_VALUE`: Resolve reference/choice fields: true (display values), false (raw), or all (both). Also spelled `--sysparm-display-value`. Values: `true`, `false`, `all`. Default: `true`.

**Advanced flags**

- `--exclude-reference-link`: Strip reference-link URLs from reference fields. Also spelled `--sysparm-exclude-reference-link`.
- `--view VIEW`: Apply a named form/list view. Also spelled `--sysparm-view`.

## sn change create

Create a change request.

```text
sn change create [--type TYPE] [--template TEMPLATE] \
    [--data DATA | --field FIELD ...] [--fields FIELDS] \
    [--display-value DISPLAY_VALUE] [GLOBAL_FLAG ...]
```

**Flags**

- `--type TYPE`: Change type: normal, emergency, or standard. Values: `normal`, `emergency`, `standard`. Default: `normal`.
- `--template TEMPLATE`: Standard change template sys_id (required for --type standard).
- `--data DATA`, `-D`: Body source: inline JSON, @file (path), or @- (stdin). Use a file to avoid shell quoting on multi-line values. Can't be combined with `--field`.
- `--field FIELD`, `-F`: Repeatable name=value. Use name=@file to read the value from a file (e.g. multi-line text). Mutually exclusive with --data. Can't be combined with `--data`.
- `--fields FIELDS`, `-f`: Comma-separated fields to return. Also spelled `--sysparm-fields`.
- `--display-value DISPLAY_VALUE`: Resolve reference/choice fields: true (display values), false (raw), or all (both). Also spelled `--sysparm-display-value`. Values: `true`, `false`, `all`. Default: `true`.

```text
BODY INPUT:
  --data '<inline JSON>'             inline JSON object
  --data @body.json                  read body from a file (multi-line safe)
  --data @-                          read body from stdin (e.g. piped from jq)
  --field name=value                 set one field
  --field description=@notes.md      read one field's value from a file
```

## sn change update

Update (PATCH) a change request.

```text
sn change update SYS_ID [--type TYPE] [--data DATA | --field FIELD ...] \
    [--fields FIELDS] [--display-value DISPLAY_VALUE] [GLOBAL_FLAG ...]
```

**Arguments**

- `SYS_ID`: sys_id of the change request.

**Flags**

- `--type TYPE`: Change type: normal, emergency, or standard. Values: `normal`, `emergency`, `standard`.
- `--data DATA`, `-D`: Body source: inline JSON, @file (path), or @- (stdin). Use a file to avoid shell quoting on multi-line values. Can't be combined with `--field`.
- `--field FIELD`, `-F`: Repeatable name=value. Use name=@file to read the value from a file (e.g. multi-line text). Mutually exclusive with --data. Can't be combined with `--data`.
- `--fields FIELDS`, `-f`: Comma-separated fields to return. Also spelled `--sysparm-fields`.
- `--display-value DISPLAY_VALUE`: Resolve reference/choice fields: true (display values), false (raw), or all (both). Also spelled `--sysparm-display-value`. Values: `true`, `false`, `all`. Default: `true`.

```text
BODY INPUT:
  --data '<inline JSON>'             inline JSON object
  --data @body.json                  read body from a file (multi-line safe)
  --data @-                          read body from stdin (e.g. piped from jq)
  --field name=value                 set one field
  --field description=@notes.md      read one field's value from a file
```

## sn change delete

Delete a change request.

```text
sn change delete SYS_ID [--type TYPE] [--yes] [GLOBAL_FLAG ...]
```

**Arguments**

- `SYS_ID`: sys_id of the change request.

**Flags**

- `--type TYPE`: Change type: normal, emergency, or standard. Values: `normal`, `emergency`, `standard`.
- `--yes`, `-y`: Skip confirmation prompt (required for non-interactive use).

## sn change nextstates

Get valid next states for a change.

```text
sn change nextstates SYS_ID [GLOBAL_FLAG ...]
```

**Arguments**

- `SYS_ID`: sys_id of the change request.

## sn change approvals

Update approval state on a change.

```text
sn change approvals SYS_ID [--data DATA | --field FIELD ...] [GLOBAL_FLAG ...]
```

**Arguments**

- `SYS_ID`: sys_id of the change request.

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

## sn change risk

Update the risk assessment of a change.

```text
sn change risk SYS_ID [--data DATA | --field FIELD ...] [GLOBAL_FLAG ...]
```

**Arguments**

- `SYS_ID`: sys_id of the change request.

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

## sn change schedule

Get the schedule for a change.

```text
sn change schedule SYS_ID [GLOBAL_FLAG ...]
```

**Arguments**

- `SYS_ID`: sys_id of the change request.

## sn change task

Change task operations.

**Commands**

- [`sn change task list`](#sn-change-task-list): List tasks for a change.
- [`sn change task get`](#sn-change-task-get): Get a specific change task.
- [`sn change task create`](#sn-change-task-create): Create a task on a change.
- [`sn change task update`](#sn-change-task-update): Update a change task (PATCH).
- [`sn change task delete`](#sn-change-task-delete): Delete a change task.

## sn change task list

List tasks for a change.

```text
sn change task list CHANGE_SYS_ID [--fields FIELDS] [--setlimit SETLIMIT] \
    [GLOBAL_FLAG ...]
```

**Arguments**

- `CHANGE_SYS_ID`: sys_id of the parent change request.

**Flags**

- `--fields FIELDS`, `-f`: Comma-separated fields to return. Also spelled `--sysparm-fields`.
- `--setlimit SETLIMIT`: Maximum records returned. Maps to sysparm_limit. Also spelled --limit or --setLimit. Also spelled `--sysparm-limit`, `--limit`, `--setLimit`. Default: `100`.

## sn change task get

Get a specific change task.

```text
sn change task get CHANGE_SYS_ID TASK_SYS_ID [GLOBAL_FLAG ...]
```

**Arguments**

- `CHANGE_SYS_ID`: sys_id of the parent change request.
- `TASK_SYS_ID`: sys_id of the change task.

## sn change task create

Create a task on a change.

```text
sn change task create CHANGE_SYS_ID [--data DATA | --field FIELD ...] \
    [GLOBAL_FLAG ...]
```

**Arguments**

- `CHANGE_SYS_ID`: sys_id of the parent change request.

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

## sn change task update

Update a change task (PATCH).

```text
sn change task update CHANGE_SYS_ID TASK_SYS_ID \
    [--data DATA | --field FIELD ...] [GLOBAL_FLAG ...]
```

**Arguments**

- `CHANGE_SYS_ID`: sys_id of the parent change request.
- `TASK_SYS_ID`: sys_id of the change task.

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

## sn change task delete

Delete a change task.

```text
sn change task delete CHANGE_SYS_ID TASK_SYS_ID [--yes] [GLOBAL_FLAG ...]
```

**Arguments**

- `CHANGE_SYS_ID`: sys_id of the parent change request.
- `TASK_SYS_ID`: sys_id of the change task.

**Flags**

- `--yes`, `-y`: Skip confirmation prompt (required for non-interactive use).

## sn change ci

CI relationship operations on a change.

**Commands**

- [`sn change ci list`](#sn-change-ci-list): List CIs associated with a change.
- [`sn change ci add`](#sn-change-ci-add): Add a CI to a change.

## sn change ci list

List CIs associated with a change.

```text
sn change ci list SYS_ID [GLOBAL_FLAG ...]
```

**Arguments**

- `SYS_ID`: sys_id of the change request.

## sn change ci add

Add a CI to a change.

```text
sn change ci add CHANGE_SYS_ID [--data DATA | --field FIELD ...] \
    [GLOBAL_FLAG ...]
```

**Arguments**

- `CHANGE_SYS_ID`: sys_id of the parent change request.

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

## sn change conflict

Conflict operations on a change.

**Commands**

- [`sn change conflict get`](#sn-change-conflict-get): Get conflicts for a change.
- [`sn change conflict add`](#sn-change-conflict-add): Add a conflict to a change.
- [`sn change conflict remove`](#sn-change-conflict-remove): Remove conflicts from a change.

## sn change conflict get

Get conflicts for a change.

```text
sn change conflict get SYS_ID [GLOBAL_FLAG ...]
```

**Arguments**

- `SYS_ID`: sys_id of the change request.

## sn change conflict add

Add a conflict to a change.

```text
sn change conflict add SYS_ID [--data DATA | --field FIELD ...] \
    [GLOBAL_FLAG ...]
```

**Arguments**

- `SYS_ID`: sys_id of the change request.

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

## sn change conflict remove

Remove conflicts from a change.

```text
sn change conflict remove SYS_ID [--yes] [GLOBAL_FLAG ...]
```

**Arguments**

- `SYS_ID`: sys_id of the change request.

**Flags**

- `--yes`, `-y`: Skip confirmation prompt (required for non-interactive use).

## sn change models

List change models.

```text
sn change models [SYS_ID] [GLOBAL_FLAG ...]
```

**Arguments**

- `SYS_ID`: sys_id to fetch; omit to list all.

## sn change templates

List standard change templates.

```text
sn change templates [SYS_ID] [GLOBAL_FLAG ...]
```

**Arguments**

- `SYS_ID`: sys_id to fetch; omit to list all.

Every command also takes the [global flags](README.md#global-flags). The synopsis notation is explained under [Syntax notation](README.md#syntax-notation).
