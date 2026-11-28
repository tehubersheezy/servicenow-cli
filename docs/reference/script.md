<!-- Generated from the command tree by tests/docs_reference.rs. Do not edit:
     regenerate with `UPDATE_DOCS_REFERENCE=1 cargo test --test docs_reference`. -->

# sn script

Run server-side JavaScript on the instance (Scripts - Background).

**Commands**

- [`sn script run`](#sn-script-run): Run server-side JavaScript as the profile's user and return what it printed. Arbitrary code execution: gated behind --yes.

## sn script run

Run server-side JavaScript as the profile's user (System Definition > Scripts - Background) and return what it printed.

This executes arbitrary code with that user's full privileges — normally admin — and it is not undoable unless --rollback recorded it. It is gated: pass --yes (required whenever stdin is not a terminal).

Output is one JSON object: `output` holds each line the script logged (gs.info, gs.warn, gs.error, gs.debug, gs.log, and gs.print in global), `messages` anything else the platform printed while it ran, `error` a compilation or runtime error (then `ok` is false and the exit code is 2), plus `scope`, `elapsed_ms`, `history_id` (its sys_script_execution_history row) and `rollback_context`. Print JSON.stringify(x) to hand back structured data.

The script runs synchronously inside one transaction: a long one is bounded by the instance's transaction quota, and by --timeout (default 30s) on this side. A client timeout does not stop the script — it keeps running, and its result lands in sys_script_execution_history.

```text
EXAMPLES:
  sn script run 'gs.info(new GlideRecord("incident").getRowCount())' --yes
  sn script run @cleanup.js --rollback --yes
  echo 'gs.info(gs.getUserName())' | sn script run @- --yes
  sn script run @job.js --scope x_acme_app --timeout 300 --yes
```

```text
sn script run SCRIPT [--scope SCOPE] [--rollback] [--yes] [GLOBAL_FLAG ...]
```

**Arguments**

- `SCRIPT`: The script: inline JavaScript, @file (path), or @- (stdin).

**Flags**

- `--scope SCOPE`: Application scope to run in: scope name (x_acme_app), display name, or sys_id. Resolved before the script runs, because the instance silently runs an unrecognised scope in global. Store application scopes are refused by the instance. Default: `global`.
- `--rollback`: Record the run for rollback and report the rollback context (sys_rollback_context) its writes can be undone from. Slows the run.
- `--yes`, `-y`: Run without asking. Required when stdin is not a terminal.

Every command also takes the [global flags](README.md#global-flags). The synopsis notation is explained under [Syntax notation](README.md#syntax-notation).
