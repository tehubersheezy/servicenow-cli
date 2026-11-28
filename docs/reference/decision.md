<!-- Generated from the command tree by tests/docs_reference.rs. Do not edit:
     regenerate with `UPDATE_DOCS_REFERENCE=1 cargo test --test docs_reference`. -->

# sn decision

Decision tables: list them, show one's inputs and decisions, run one against inputs.

**Commands**

- [`sn decision list`](#sn-decision-list): List decision tables (GET /api/now/table/sys_decision), ordered by name.
- [`sn decision show`](#sn-decision-show): One decision table: its inputs, answer elements, and decisions in evaluation order.
- [`sn decision run`](#sn-decision-run): Evaluate a decision table against inputs and report the matching decision(s).

## sn decision list

List decision tables (GET /api/now/table/sys_decision), ordered by name.

```text
sn decision list [--query QUERY] [--setlimit SETLIMIT] [--offset OFFSET] \
    [--display-value DISPLAY_VALUE] [GLOBAL_FLAG ...]
```

**Flags**

- `--query QUERY`, `-q`: Encoded query over sys_decision (e.g. `active=true^answer_table=chg_approval_def`). Also spelled `--sysparm-query`.
- `--setlimit SETLIMIT`: Maximum records returned. Maps to sysparm_limit. Also spelled --limit or --setLimit. Also spelled `--sysparm-limit`, `--limit`, `--setLimit`. Default: `100`.
- `--offset OFFSET`: Starting offset for manual pagination. Also spelled `--sysparm-offset`.
- `--display-value DISPLAY_VALUE`: Resolve reference/choice fields: true (display values), false (raw), or all (both). Also spelled `--sysparm-display-value`. Values: `true`, `false`, `all`. Default: `true`.

## sn decision show

One decision table: its inputs, answer elements, and decisions in evaluation order.

```text
sn decision show TABLE [GLOBAL_FLAG ...]
```

**Arguments**

- `TABLE`: Decision table: its sys_id, or its exact name (case-insensitive; must be unique).

## sn decision run

Evaluate a decision table against inputs and report the matching decision(s).

```text
sn decision run TABLE [--input NAME=VALUE ...] [--all-matches] \
    [GLOBAL_FLAG ...]
```

**Arguments**

- `TABLE`: Decision table: its sys_id, or its exact name (case-insensitive; must be unique).

**Flags**

- `--input NAME=VALUE`, `-i`: Repeatable input as name=value, using the input names `sn decision show` reports. Choice inputs take the choice value (not its label); reference inputs take a sys_id or the referenced record's number. Every mandatory input must be given (`name=` sends it empty).
- `--all-matches`: Report every matching decision instead of only the first.

Every command also takes the [global flags](README.md#global-flags). The synopsis notation is explained under [Syntax notation](README.md#syntax-notation).
