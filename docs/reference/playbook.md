<!-- Generated from the command tree by tests/docs_reference.rs. Do not edit:
     regenerate with `UPDATE_DOCS_REFERENCE=1 cargo test --test docs_reference`. -->

# sn playbook

Playbook executions on a record: list, trigger by scoped name, launch by definition.

**Commands**

- [`sn playbook list`](#sn-playbook-list): List the playbook executions on a record, with their state (`sn playbook list incident:INC0010001`).
- [`sn playbook trigger`](#sn-playbook-trigger): Start a playbook, by scoped name, against a record (`sn playbook trigger incident:INC0010001 --scoped-name sn_app.my_playbook`).
- [`sn playbook launch`](#sn-playbook-launch): Start a playbook by its process definition sys_id, with optional inputs (`sn playbook launch <DEFINITION> --record <SYS_ID> --input k=v`).

## sn playbook list

List the playbook executions on a record, with their state (`sn playbook list incident:INC0010001`).

```text
sn playbook list TABLE [SYS_ID] [GLOBAL_FLAG ...]
```

**Arguments**

- `TABLE`: Table the record lives in (e.g. `incident`), or a combined `table:sys_id` / `table:number` reference (e.g. `incident:INC0010001`).
- `SYS_ID`: sys_id of the record. Omit when TABLE is a `table:id` reference.

## sn playbook trigger

Start a playbook, by scoped name, against a record (`sn playbook trigger incident:INC0010001 --scoped-name sn_app.my_playbook`).

```text
sn playbook trigger TABLE [SYS_ID] --scoped-name SCOPE.NAME [--only-if-none] \
    [GLOBAL_FLAG ...]
```

**Arguments**

- `TABLE`: Table the record lives in (e.g. `incident`), or a combined `table:sys_id` / `table:number` reference (e.g. `incident:INC0010001`).
- `SYS_ID`: sys_id of the record. Omit when TABLE is a `table:id` reference.

**Flags**

- `--scoped-name SCOPE.NAME`: The playbook's scoped name, `<scope>.<name>` (e.g. `sn_vsc.task_steps_5`; `sn playbook list` shows it as `scoped_name`). The instance does not check that the playbook was built for this record's table.
- `--only-if-none`: Start only if the record has no playbook execution at all — of any playbook, in any state (a cancelled one counts). Otherwise nothing starts and the output says `triggered: false` (exit 0), so a retry never stacks a second run. The API calls this onlyIfNoProcessRunning; it is broader than that name.

## sn playbook launch

Start a playbook by its process definition sys_id, with optional inputs (`sn playbook launch <DEFINITION> --record <SYS_ID> --input k=v`).

```text
sn playbook launch DEFINITION [--record SYS_ID] [--input KEY=VALUE ...] \
    [GLOBAL_FLAG ...]
```

**Arguments**

- `DEFINITION`: sys_id of the playbook's process definition (sys_pd_process_definition; `sn playbook list` shows it as `playbook_id`).

**Flags**

- `--record SYS_ID`: sys_id of the parent record. Its table is taken from the definition's own `parent_record` input, so only the sys_id is given. Required unless the playbook is on-demand.
- `--input KEY=VALUE`: Repeatable playbook input as key=value (split at the first `=`). Values are sent as strings; encoding for the instance's query-string parser is handled here, so `&`, `=` and `%` in a value are safe.

Every command also takes the [global flags](README.md#global-flags). The synopsis notation is explained under [Syntax notation](README.md#syntax-notation).
