<!-- Generated from the command tree by tests/docs_reference.rs. Do not edit:
     regenerate with `UPDATE_DOCS_REFERENCE=1 cargo test --test docs_reference`. -->

# sn get

Read one thing: a record by reference, or a noun (scope, updateset, me, logs, …).

A record comes with its variables and journal entries (`sn get INC0010001`, `sn get incident:<sys_id>`). A noun reads something else (`sn get scope`, `sn get updateset`, `sn get me`, `sn get logs`, …).

```text
sn get REF [--fields FIELDS] [--display-value DISPLAY_VALUE] \
    [ADVANCED_FLAG ...] [GLOBAL_FLAG ...]
```

**Arguments**

- `REF`: Record reference: `table:sys_id`, `table:number` (e.g. `incident:INC0010001`), or a bare number whose prefix names the table — the standard ones (INC, CHG, CTASK, PRB, REQ, RITM, SCTASK, KB, SIR) are built in, any other is looked up in the instance's sys_number table (admin-readable by default) and cached.

  In place of a reference, a noun reads one piece of caller or instance state instead: `sn get scope`, `sn get updateset`, `sn get me`, … (see the subcommand list).

**Flags**

- `--fields FIELDS`, `-f`: Comma-separated fields to return on the record (variables and journal are unaffected). Also spelled `--sysparm-fields`.
- `--display-value DISPLAY_VALUE`: Resolve reference/choice fields: true (display values), false (raw), or all (both). Also spelled `--sysparm-display-value`. Values: `true`, `false`, `all`. Default: `true`.

**Advanced flags**

- `--exclude-reference-link`: Strip reference-link URLs from reference fields. Also spelled `--sysparm-exclude-reference-link`.
- `--view VIEW`: Apply a named form/list view. Also spelled `--sysparm-view`.
- `--query-no-domain`: Cross-domain access if authorized. Also spelled `--sysparm-query-no-domain`.

**Commands**

- [`sn get scope`](#sn-get-scope): The current application scope, with its version and vendor prefix.
- [`sn get updateset`](#sn-get-updateset): An update set — the current one by default — with its state, scope, change count and latest changes.
- [`sn get property`](#sn-get-property): A system property's value, type and scope (`sn get property glide.ui.session_timeout`; a trailing `*` lists by prefix).
- [`sn get script`](#sn-get-script): A script's source by name: script includes, business rules, client scripts, UI actions, UI scripts, scheduled jobs and fix scripts.
- [`sn get choices`](#sn-get-choices): A column's choice list (`sn get choices incident.state`).
- [`sn get me`](#sn-get-me): The calling user: their record, roles and groups.
- [`sn get instance`](#sn-get-instance): The instance: release, build, patch and the node that answered.
- [`sn get mine`](#sn-get-mine): Open tasks assigned to you, plus unassigned ones in your groups.
- [`sn get last`](#sn-get-last): The task you most recently updated, read like `sn get <REF>`.
- [`sn get logs`](#sn-get-logs): Recent system log entries, warnings and errors by default (`--since 15m`).

## sn get scope

The current application scope, with its version and vendor prefix.

```text
sn get scope [GLOBAL_FLAG ...]
```

## sn get updateset

An update set — the current one by default — with its state, scope, change count and latest changes.

```text
sn get updateset [SET] [--limit LIMIT | --all] [GLOBAL_FLAG ...]
```

**Arguments**

- `SET`: The update set to read, by name or sys_id; the current one when omitted.

**Flags**

- `--limit LIMIT`, `-l`: How many of the latest changes to list (0 lists none). Default: `10`. Can't be combined with `--all`.
- `--all`: List every change in the set instead of the latest `--limit`. Can't be combined with `--limit`.

## sn get property

A system property's value, type and scope (`sn get property glide.ui.session_timeout`; a trailing `*` lists by prefix).

```text
sn get property NAME [--scope SCOPE] [GLOBAL_FLAG ...]
```

**Arguments**

- `NAME`: Property name (e.g. `glide.ui.session_timeout`). End it with `*` to list every property with that prefix.

**Flags**

- `--scope SCOPE`: Only the property defined in this application scope (scope name, e.g. `x_acme_app`), when several scopes define the same name.

## sn get script

A script's source by name: script includes, business rules, client scripts, UI actions, UI scripts, scheduled jobs and fix scripts.

```text
sn get script NAME [--source] [--type KIND] [--scope SCOPE] [GLOBAL_FLAG ...]
```

**Arguments**

- `NAME`: Script name (a script include also matches on its API name, e.g. `global.JSUtil`).

**Flags**

- `--source`: Print only the script's source, as text, instead of the JSON record.
- `--type KIND`, `-t`: Only this kind of script.

  - `include`: Script include (sys_script_include).
  - `business-rule`: Business rule (sys_script).
  - `client`: Client script (sys_script_client).
  - `ui-action`: UI action (sys_ui_action).
  - `ui-script`: UI script (sys_ui_script).
  - `job`: Scheduled script job (sysauto_script).
  - `fix`: Fix script (sys_script_fix).
- `--scope SCOPE`: Only scripts in this application scope (scope name, e.g. `global`).

## sn get choices

A column's choice list (`sn get choices incident.state`).

```text
sn get choices TABLE.FIELD [FIELD] [GLOBAL_FLAG ...]
```

**Arguments**

- `TABLE.FIELD`: The column, as `table.field` (e.g. `incident.state`) or as two words (`incident state`).
- `FIELD`: The field, when the table is given on its own.

## sn get me

The calling user: their record, roles and groups.

```text
sn get me [GLOBAL_FLAG ...]
```

## sn get instance

The instance: release, build, patch and the node that answered.

```text
sn get instance [GLOBAL_FLAG ...]
```

## sn get mine

Open tasks assigned to you, plus unassigned ones in your groups.

```text
sn get mine [--me-only] [--table TABLE] [--limit LIMIT] [GLOBAL_FLAG ...]
```

**Flags**

- `--me-only`: Only tasks assigned to you, not unassigned work in your groups.
- `--table TABLE`: Only this task table (e.g. `incident`); every task type by default. Default: `task`.
- `--limit LIMIT`, `-l`: Maximum tasks to return. Default: `50`.

## sn get last

The task you most recently updated, read like `sn get <REF>`.

```text
sn get last [--table TABLE] [--fields FIELDS] [GLOBAL_FLAG ...]
```

**Flags**

- `--table TABLE`: Look in this table instead of every task (e.g. `incident`, `sys_script`). Default: `task`.
- `--fields FIELDS`, `-f`: Comma-separated fields to return on the record (variables and journal are unaffected).

## sn get logs

Recent system log entries, warnings and errors by default (`--since 15m`).

```text
sn get logs [--since SINCE] [--level LEVEL] [--mine] [--grep GREP] \
    [--source SOURCE] [--limit LIMIT] [GLOBAL_FLAG ...]
```

**Flags**

- `--since SINCE`: How far back to look: a number and a unit, `s`, `m`, `h` or `d` (e.g. `30s`, `15m`, `2h`, `1d`). Default: `15m`.
- `--level LEVEL`: The least severe level to include; everything more severe comes too. Default: `warning`.

  - `trace`: Everything, down to trace.
  - `debug`: Debug and above.
  - `info`: Information and above.
  - `warning`: Warnings and above.
  - `error`: Errors and fatals.
  - `fatal`: Fatals only.
- `--mine`: Only entries written by your own sessions.
- `--grep GREP`, `-g`: Only entries whose message contains this text (case-insensitive).
- `--source SOURCE`: Only entries whose source contains this text (case-insensitive).
- `--limit LIMIT`, `-l`: Maximum entries to return. Default: `100`.

Every command also takes the [global flags](README.md#global-flags). The synopsis notation is explained under [Syntax notation](README.md#syntax-notation).
