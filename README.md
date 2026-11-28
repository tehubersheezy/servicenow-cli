# sn

[![CI](https://github.com/tehubersheezy/servicenow-cli/actions/workflows/ci.yml/badge.svg)](https://github.com/tehubersheezy/servicenow-cli/actions/workflows/ci.yml)
[![Security](https://github.com/tehubersheezy/servicenow-cli/actions/workflows/security.yml/badge.svg)](https://github.com/tehubersheezy/servicenow-cli/actions/workflows/security.yml)
[![OpenSSF Scorecard](https://api.scorecard.dev/projects/github.com/tehubersheezy/servicenow-cli/badge)](https://scorecard.dev/viewer/?uri=github.com/tehubersheezy/servicenow-cli)
[![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg)](https://opensource.org/licenses/MIT)
[![Latest release](https://img.shields.io/github/v/release/tehubersheezy/servicenow-cli?display_name=tag&sort=semver)](https://github.com/tehubersheezy/servicenow-cli/releases/latest)

`sn` is a command-line tool for ServiceNow. Look up incidents, create change requests,
upload attachments, move update sets, and run tests from your terminal.

It connects to your instance through ServiceNow's APIs and runs as a single binary,
with nothing to install on the instance. Use it for a quick lookup, as part of a shell
script or CI pipeline, or with an AI coding agent. JSON is the default output; add
`--output table` when you'd rather read columns in the terminal.

## Quickstart

To install with Homebrew on macOS or Linux, run the following command:

```bash
brew install tehubersheezy/sn/sn
```

For Windows, shell installers, and pre-built binaries, see the
[setup guide](docs/setup.md#installation).

For OAuth or SSO, we recommend [creating an Application Registry entry and using its
client ID](docs/setup.md#create-an-oauth-application-registry-entry).

To connect to your instance, use the [`sn init` command](docs/reference/init.md). It asks
for the instance URL and credentials, checks the connection, and saves a profile for future
commands:

```bash
sn init
```

To check the connection, use the [`sn ping` command](docs/reference/ping.md):

```bash
sn ping
```

Try a few reads. To list up to five active incidents, use the
[`sn table list` command](docs/reference/table.md#sn-table-list):

```bash
sn table list incident --query 'active=true' --setlimit 5
```

To read one incident, including its catalog variables and work notes, use the
[`sn get` command](docs/reference/get.md):

```bash
sn get NUMBER
```

Replace *`NUMBER`* with an incident number from your instance, such as `INC0010001`.

To see which incident fields you can write, use the
[`sn schema columns` command](docs/reference/schema.md#sn-schema-columns):

```bash
sn schema columns incident --writable
```

To create an incident, use the
[`sn table create` command](docs/reference/table.md#sn-table-create):

```bash
sn table create incident --field short_description='Disk full on prod-db-01'
```

To watch for changes, use the [`sn watch` command](docs/reference/watch.md). Press
Control+C to stop:

```bash
sn watch incident --query 'active=true'
```

## What it can do

The [usage guide](docs/usage.md) has examples for each command, and the
[command reference](docs/reference/README.md) lists every argument and flag.

| Commands | What they cover |
|---|---|
| [`sn get` / `sn table`](docs/usage.md#reading-records) | Look up records by number or sys_id; create, update, and delete records |
| [`sn get NOUN`](docs/usage.md#sn-get-nouns) | Read the current scope, update set, a property, a script's source, your roles, your open work, recent logs |
| [`sn watch`](docs/usage.md#watching-records-live) | Stream record changes as they happen |
| [`sn schema`](docs/usage.md#schema-discovery) | Find tables, columns, and available choice values |
| [`sn cache`](docs/usage.md#offline-schema-cache) | Keep an offline index of tables and columns for instant lookups and shell completion |
| [`sn journal`](docs/usage.md#journal-comments-and-work-notes) | Read comments and work notes as structured entries |
| [`sn aggregate`](docs/usage.md#aggregate-queries) | Get counts, sums, and averages without downloading every record |
| [`sn graphql`](docs/usage.md#graphql) | Run GraphQL queries and mutations |
| [`sn gr`](docs/usage.md#dot-walked-reads-sn-gr) | Read fields from related records using dot-walked references |
| [`sn playbook`](docs/usage.md#playbooks) | List, trigger, and launch playbook executions on a record |
| [`sn change`](docs/usage.md#change-management) | Manage change requests, tasks, affected CIs, conflicts, and approvals |
| [`sn attachment`](docs/usage.md#attachments) | Upload and download record attachments |
| [`sn xml`](docs/usage.md#xml-export-and-import) | Export records as unload XML and import the file on another instance |
| [`sn cmdb`](docs/usage.md#cmdb) | Manage configuration items and their relationships; inspect class schemas |
| [`sn import`](docs/usage.md#import-sets) | Load data into import staging tables |
| [`sn catalog`](docs/usage.md#service-catalog) | Browse the Service Catalog and place orders |
| [`sn variables`](docs/usage.md#catalog-variables) | Read catalog variables, or write them and verify the result |
| [`sn identify`](docs/usage.md#identification--reconciliation) | Identify and reconcile configuration items |
| [`sn appmanager`](docs/usage.md#application-manager) | List and search installed, updatable and available store apps and plugins; install a plugin |
| [`sn cicd`](docs/usage.md#cicd-operations) | Install and publish apps, move update sets, run Automated Test Framework suites, and poll their progress |
| [`sn set`](docs/usage.md#session-context) | Switch the session's application scope and update set (`sn get scope` / `sn get updateset` read them) |
| [`sn scores`](docs/usage.md#performance-analytics-scorecards) | Read Performance Analytics scorecards |
| [`sn flow`](docs/usage.md#flow-designer) | Find and read Flow Designer flows, and debug their executions |
| [`sn decision`](docs/usage.md#decision-tables) | List and inspect decision tables, and evaluate one against inputs |
| [`sn apisearch`](docs/usage.md#api-discovery) | Find REST endpoints on your instance and retrieve their OpenAPI specs |
| [`sn script run`](docs/usage.md#background-scripts) | Run server-side JavaScript and get what it printed back as JSON |
| [`sn codesearch`](docs/usage.md#code-search) | Find where a script include, table, or function is referenced in the instance's code |
| [`sn raw`](docs/usage.md#raw-rest-passthrough) | Call REST endpoints directly |
| [`sn impersonate`](docs/usage.md#acting-as-another-user) | Run a command as another user to see what their roles and ACLs allow |
| [`sn ping` / `sn doctor` / `sn open`](docs/usage.md#inspect-and-connect) | Check the connection, preflight required roles, plugins and properties, or open a record or list view in your browser |

## Using it in scripts

Record data goes to stdout as JSON, and errors go to stderr. To stream one record per
line, ready to pipe into `jq`, use the
[`sn table list` command](docs/reference/table.md#sn-table-list) with the `--all` flag:

```bash
sn table list incident --query 'active=true' --all | jq -r '.number'
```

Exit codes distinguish success (`0`), usage or configuration errors (`1`), API errors
(`2`), network errors (`3`), and authentication or permission errors (`4`). Commands
won't prompt when stdin isn't a terminal. Destructive operations require `--yes` in
that case; in an interactive terminal, they ask for confirmation. `sn raw` sends the
requested HTTP method directly and has no confirmation guard.

See the [output contract](docs/usage.md#output-contract) for response formats and the
[non-interactive setup guide](docs/setup.md#non-interactive-setup-ci-containers-agents)
for configuring profiles in CI.

## Using it with AI agents

An agent can use the [`sn schema` command](docs/reference/schema.md) to check available
fields before writing and parse command results and errors as JSON. The [agent usage guide](docs/agent-guide.md) covers these
workflows and can be added to an agent's context.

The repo also includes a [Claude Code plugin](docs/agent-integration.md#claude-code-plugin).
For other integrations, the [`sn introspect` command](docs/reference/introspect.md) exports
the command tree as JSON to help generate MCP tool definitions or function-call schemas.

## Documentation

| Doc | Contents |
|---|---|
| [Setup guide](docs/setup.md) | Installation, profiles, authentication, config files, proxy and TLS |
| [Usage guide](docs/usage.md) | Command examples, output formats, exit codes, and debugging |
| [Command reference](docs/reference/README.md) | Every command, argument and flag, generated from the command tree |
| [Agent integration](docs/agent-integration.md) | The Claude Code plugin and `sn introspect` |
| [Agent usage guide](docs/agent-guide.md) | Workflows and reference material for coding agents |
| [Changelog](CHANGELOG.md) | Release notes and breaking changes to check before upgrading |

## License

[MIT](LICENSE)
