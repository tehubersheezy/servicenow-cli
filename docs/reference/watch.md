<!-- Generated from the command tree by tests/docs_reference.rs. Do not edit:
     regenerate with `UPDATE_DOCS_REFERENCE=1 cargo test --test docs_reference`. -->

# sn watch

Watch records in a table change in real time (AMB websocket). Streams JSONL.

```text
sn watch TABLE --query QUERY [--operation OP ...] [--on-change FIELDS ...] \
    [--session-rotate SECS] [--max-events N] [--duration SECS] \
    [--idle-timeout SECS] [GLOBAL_FLAG ...]
```

**Arguments**

- `TABLE`: Table name (e.g. `incident`).

**Flags**

- `--query QUERY`, `-q`: Encoded query to watch, e.g. `priority=1^active=true` — or `sys_id=<SYS_ID>` for a single record. Also spelled `--sysparm-query`.
- `--operation OP`: Only emit these operations, e.g. `--operation insert`. Repeatable. Default: all. Values: `insert`, `update`, `delete`.
- `--on-change FIELDS`: Only emit when one of these fields changed, e.g. `--on-change state,priority`. Also spelled `--watch-fields`.
- `--session-rotate SECS`: Replace the session every N seconds, before the instance can reap it (measured floor ~60s). The replacement subscribes before the old session disconnects, so rotation opens no gap. 0 disables rotation. Default: `45`.
- `--max-events N`: Stop cleanly after N events.
- `--duration SECS`: Stop cleanly after N seconds.
- `--idle-timeout SECS`: Stop cleanly if no event arrives for N seconds.

Every command also takes the [global flags](README.md#global-flags). The synopsis notation is explained under [Syntax notation](README.md#syntax-notation).
