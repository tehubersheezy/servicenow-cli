<!-- Generated from the command tree by tests/docs_reference.rs. Do not edit:
     regenerate with `UPDATE_DOCS_REFERENCE=1 cargo test --test docs_reference`. -->

# Command reference

Every `sn` command, argument and flag, as `--help` prints them. For task-oriented
examples, see the [usage guide](../usage.md).

## Commands

| Command | Description |
|---|---|
| [`sn get`](get.md) | Read one thing: a record by reference, or a noun (scope, updateset, me, logs, …) |
| [`sn set`](set.md) | Switch the application scope or update set. Verified by re-read |
| [`sn table`](table.md) | Read and write records in any table (Table API) |
| [`sn gr`](gr.md) | Read records via GraphQL with dot-walked reference fields |
| [`sn aggregate`](aggregate.md) | Aggregate statistics for a table (GET /api/now/stats/{table}) |
| [`sn journal`](journal.md) | Comments and work notes for one record, parsed into entries |
| [`sn variables`](variables.md) | Catalog variables on a record: read, and write with verification |
| [`sn attachment`](attachment.md) | Attachment operations (upload, download, list, delete) |
| [`sn watch`](watch.md) | Watch records in a table change in real time (AMB websocket). Streams JSONL |
| [`sn open`](open.md) | Open a record form or a list view in the web UI |
| [`sn change`](change.md) | Change Management operations (normal, emergency, standard) |
| [`sn catalog`](catalog.md) | Service Catalog operations (catalogs, items, cart, ordering) |
| [`sn cmdb`](cmdb.md) | CMDB CIs by class: list, get, create, update, relations and class metadata |
| [`sn identify`](identify.md) | Identification and Reconciliation (CI create/update/query) |
| [`sn import`](import.md) | Import Set operations (staging table imports) |
| [`sn xml`](xml.md) | Move records between instances as unload XML: export a query, import the file |
| [`sn flow`](flow.md) | Flow Designer flows and subflows: find, inspect, and debug them |
| [`sn decision`](decision.md) | Decision tables: list them, show one's inputs and decisions, run one against inputs |
| [`sn playbook`](playbook.md) | Playbook executions on a record: list, trigger by scoped name, launch by definition |
| [`sn scores`](scores.md) | Performance Analytics scorecard operations |
| [`sn cicd`](cicd.md) | CI/CD API: app repository, update sets, ATF runs and async job progress |
| [`sn appmanager`](appmanager.md) | Application Manager: find and show store apps and plugins, install a plugin |
| [`sn schema`](schema.md) | List tables, columns and choice values from the instance |
| [`sn cache`](cache.md) | Offline schema index: list tables and columns with no network |
| [`sn apisearch`](apisearch.md) | Find REST endpoints on the instance by substring; `list` its APIs, print a `spec` |
| [`sn codesearch`](codesearch.md) | Find a string in script and code fields across the instance |
| [`sn raw`](raw.md) | Generic REST passthrough for unmodeled endpoints (`sn raw <METHOD> <PATH>`) |
| [`sn graphql`](graphql.md) | Run a GraphQL query against POST /api/now/graphql (`sn graphql <QUERY>`) |
| [`sn script`](script.md) | Run server-side JavaScript on the instance (Scripts - Background) |
| [`sn init`](init.md) | Create or update a profile interactively |
| [`sn profile`](profile.md) | Manage profiles and their auth sessions |
| [`sn ping`](ping.md) | Health check the configured instance (auth + latency + build version) |
| [`sn doctor`](doctor.md) | Preflight the instance: who you are, plus role, plugin and property checks |
| [`sn impersonate`](impersonate.md) | Run one sn command as another user, then end the impersonation |
| [`sn completion`](completion.md) | Generate a shell completion script |
| [`sn introspect`](introspect.md) | Dump the full command tree as JSON for agent/MCP generation |

## Global flags

Every command takes these flags, before or after the command name.

- `--profile PROFILE`, `-p`: Profile name (overrides default_profile).
- `--output OUTPUT`: Output mode: `raw` keeps the full SN envelope, `table` renders columns. Default: `default`.

  - `default`
  - `raw`
  - `table`: Render JSON results as a human-readable columnar table (suitable for interactive use, not piping).
- `--pretty`: Force pretty-printed JSON regardless of TTY detection. Can't be combined with `--compact`.
- `--compact`: Force compact JSON regardless of TTY detection. Can't be combined with `--pretty`.
- `--timeout SECS`: Request timeout in seconds. Defaults to 30s.
- `--verbose`, `-d`: Increase verbosity (-d requests, -dd headers, -ddd bodies).
- `--proxy URL`: Proxy URL (http://, https://, socks5://). Overrides SN_PROXY and profile config.
- `--no-proxy`: Bypass any configured proxy for this invocation.
- `--proxy-ca-cert PATH`: Custom CA certificate for the proxy connection.
- `--insecure`: Disable TLS certificate verification (DANGEROUS).
- `--ca-cert PATH`: Custom CA certificate bundle for the ServiceNow endpoint.

## Syntax notation

A synopsis shows how a command is typed. It isn't meant to be copied as is.

- `UPPERCASE`: a placeholder for a value that you supply
- `[ ]`: an optional argument
- `{ }` and `|`: mutually exclusive arguments, of which you choose one
- `...`: an argument that can repeat
- `ADVANCED_FLAG`: any flag listed under the command's advanced flags
- `GLOBAL_FLAG`: any of the [global flags](#global-flags)
