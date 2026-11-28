<!-- Generated from the command tree by tests/docs_reference.rs. Do not edit:
     regenerate with `UPDATE_DOCS_REFERENCE=1 cargo test --test docs_reference`. -->

# sn flow

Flow Designer flows and subflows: find, inspect, and debug them.

**Commands**

- [`sn flow list`](#sn-flow-list): List flows and subflows (Table API over sys_hub_flow).
- [`sn flow get`](#sn-flow-get): The full Flow Designer model of one flow or subflow, or a compact outline of it.
- [`sn flow versions`](#sn-flow-versions): A flow's version history (saves and publishes).
- [`sn flow runs`](#sn-flow-runs): Executions of a flow, newest first (sys_flow_context). `--record` answers "what ran when this record changed?".
- [`sn flow debug`](#sn-flow-debug): One paste-able document for one execution: the context, its first failed step, a step summary, and the engine log tail.
- [`sn flow steps`](#sn-flow-steps): Per-step timeline of one execution, ordered as the engine ran it.
- [`sn flow logs`](#sn-flow-logs): Flow engine log lines for one execution (sys_flow_log).
- [`sn flow why-not`](#sn-flow-why-not): Trigger post-mortem: why did this flow not run for this record?
- [`sn flow tail`](#sn-flow-tail): Stream a flow's executions live as JSONL (an `sn watch` preset on sys_flow_context).

## sn flow list

List flows and subflows (Table API over sys_hub_flow).

```text
sn flow list [--scope SCOPE] [--type FLOW_TYPE] [--status STATUS] [--active] \
    [--query QUERY] [--fields FIELDS] [--setlimit SETLIMIT] [--offset OFFSET] \
    [GLOBAL_FLAG ...]
```

**Flags**

- `--scope SCOPE`: Only flows in this application scope, by its namespace (e.g. `global`, `x_acme_app`, `sn_itsm`).
- `--type FLOW_TYPE`: Only flows or only subflows. Values: `flow`, `subflow`.
- `--status STATUS`: Only draft or only published flows. Values: `draft`, `published`.
- `--active`: Only active flows.
- `--query QUERY`, `-q`: Extra encoded query ANDed onto the filters above, e.g. `nameLIKEincident`. Values come back raw (display values off). Also spelled `--sysparm-query`.
- `--fields FIELDS`, `-f`: Comma-separated fields to return instead of the default summary columns. Also spelled `--sysparm-fields`.
- `--setlimit SETLIMIT`: Maximum records returned. Maps to sysparm_limit. Also spelled --limit or --setLimit. Also spelled `--sysparm-limit`, `--limit`, `--setLimit`. Default: `100`.
- `--offset OFFSET`: Starting offset for manual pagination. Also spelled `--sysparm-offset`.

## sn flow get

The full Flow Designer model of one flow or subflow, or a compact outline of it.

Reads the designer's own undocumented `/api/now/processflow` API, which is slow (tens of seconds per flow), so the request timeout here defaults to 180s unless --timeout is given. Needs Flow Designer rights: a caller without them gets 403 (exit 4).

```text
sn flow get FLOW [--outline] [GLOBAL_FLAG ...]
```

**Arguments**

- `FLOW`: The flow: its sys_id, its internal name (e.g. `send_email`), or a scope-qualified internal name (`global.send_email`).

**Flags**

- `--outline`: Emit a compact outline — header, inputs/outputs, triggers, and the ordered, nested steps — instead of the full model.

## sn flow versions

A flow's version history (saves and publishes).

Same `/api/now/processflow` API and 180s default timeout as `get`.

```text
sn flow versions FLOW [GLOBAL_FLAG ...]
```

**Arguments**

- `FLOW`: The flow: its sys_id, its internal name, or a scope-qualified internal name (`scope.internal_name`).

## sn flow runs

Executions of a flow, newest first (sys_flow_context). `--record` answers "what ran when this record changed?".

```text
sn flow runs [FLOW] [--record REF] [--errors | --state STATE ...] \
    [--since DURATION] [--setlimit SETLIMIT] [GLOBAL_FLAG ...]
```

**Arguments**

- `FLOW`: The flow: its sys_id, display name, or internal name. Optional when --record is given (then every flow that ran for the record is listed).

**Flags**

- `--record REF`: Only runs triggered by this record: a `table:sys_id` or `table:number` reference (e.g. `incident:INC0010001`), or a bare sys_id.
- `--errors`: Only runs that ended in ERROR or recorded a caught/skipped error. Can't be combined with `--state`.
- `--state STATE`: Only runs in these states. Repeatable or comma-separated. Values: `waiting`, `complete`, `error`, `cancelled`, `in-progress`, `queued`, `continue-sync`, `presumed-interrupted`, `paused`, `paused-in-debug`. Can't be combined with `--errors`.
- `--since DURATION`: Only runs started within this window: a number plus s, m, h or d (e.g. `90m`, `24h`, `7d`).
- `--setlimit SETLIMIT`: Maximum records returned. Maps to sysparm_limit. Also spelled --limit or --setLimit. Also spelled `--sysparm-limit`, `--limit`, `--setLimit`. Default: `20`.

## sn flow debug

One paste-able document for one execution: the context, its first failed step, a step summary, and the engine log tail.

```text
sn flow debug CONTEXT [--log-lines N] [GLOBAL_FLAG ...]
```

**Arguments**

- `CONTEXT`: The execution's sys_flow_context sys_id (from `sn flow runs`).

**Flags**

- `--log-lines N`: How many of the newest engine log lines to include. Default: `20`.

## sn flow steps

Per-step timeline of one execution, ordered as the engine ran it.

```text
sn flow steps CONTEXT [--failed] [--values] [GLOBAL_FLAG ...]
```

**Arguments**

- `CONTEXT`: The execution's sys_flow_context sys_id (from `sn flow runs`).

**Flags**

- `--failed`: Only steps whose state is ERROR.
- `--values`: Include each step's runtime input and output values. These can carry record data; they are recorded only at reporting level FULL.

## sn flow logs

Flow engine log lines for one execution (sys_flow_log).

```text
sn flow logs CONTEXT [--level LEVEL] [--setlimit SETLIMIT] [GLOBAL_FLAG ...]
```

**Arguments**

- `CONTEXT`: The execution's sys_flow_context sys_id (from `sn flow runs`).

**Flags**

- `--level LEVEL`: Minimum level to include (`warn` includes errors). Default: all. Values: `debug`, `info`, `warn`, `error`.
- `--setlimit SETLIMIT`: Maximum records returned. Maps to sysparm_limit. Also spelled --limit or --setLimit. Also spelled `--sysparm-limit`, `--limit`, `--setLimit`. Default: `1000`.

## sn flow why-not

Trigger post-mortem: why did this flow not run for this record?

```text
sn flow why-not FLOW --record REF [GLOBAL_FLAG ...]
```

**Arguments**

- `FLOW`: The flow: its sys_id, display name, or internal name.

**Flags**

- `--record REF`: The record the flow did not run for: `table:sys_id` or `table:number` (e.g. `incident:INC0010001`).

## sn flow tail

Stream a flow's executions live as JSONL (an `sn watch` preset on sys_flow_context).

```text
sn flow tail FLOW [--errors] [--max-events N] [--duration SECS] \
    [--idle-timeout SECS] [GLOBAL_FLAG ...]
```

**Arguments**

- `FLOW`: The flow: its sys_id, display name, or internal name.

**Flags**

- `--errors`: Only emit runs as they enter the ERROR state.
- `--max-events N`: Stop cleanly after N events.
- `--duration SECS`: Stop cleanly after N seconds.
- `--idle-timeout SECS`: Stop cleanly if no event arrives for N seconds.

Every command also takes the [global flags](README.md#global-flags). The synopsis notation is explained under [Syntax notation](README.md#syntax-notation).
