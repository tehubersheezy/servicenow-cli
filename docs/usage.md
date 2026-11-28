# Usage guide

Task-oriented examples for each command, and the conventions they share. For every
argument and flag, see the [command reference](reference/README.md).

- **JSON is the default for API data.** Check the exit code before using it, and see the
  [output contract](#output-contract) for exceptions and stderr diagnostics.
- **Commands that connect to an instance need a profile** saved by `sn init` or
  `sn profile add`. Local commands such as `--help`, `completion`, and `introspect`
  don't need credentials. See the [setup guide](setup.md) to connect.

Uppercase words such as *`SYS_ID`* are placeholders: replace them with values from your
instance. Each section explains the placeholders it uses. Sample output is illustrative.

Working with records:

- [Reading records](#reading-records)
- [Writing records](#writing-records)
- [Pagination](#pagination)
- [Watching records (live)](#watching-records-live)
- [Schema discovery](#schema-discovery)
- [Journal: comments and work notes](#journal-comments-and-work-notes)
- [Catalog variables](#catalog-variables)
- [Session context](#session-context)
- [Aggregate queries](#aggregate-queries)
- [GraphQL](#graphql)
- [Dot-walked reads](#dot-walked-reads-sn-gr)

ITSM and platform APIs:

- [Change Management](#change-management)
- [Attachments](#attachments)
- [CMDB](#cmdb)
- [Import Sets](#import-sets)
- [XML export and import](#xml-export-and-import)
- [Service Catalog](#service-catalog)
- [Identification & Reconciliation](#identification--reconciliation)
- [CICD operations](#cicd-operations)
- [Performance Analytics scorecards](#performance-analytics-scorecards)
- [Decision tables](#decision-tables)
- [Playbooks](#playbooks)
- [Flow Designer](#flow-designer)
- [Debugging flows](#debugging-flows)

Utilities:

- [API discovery](#api-discovery)
- [Code search](#code-search)
- [Application Manager](#application-manager)
- [Inspect and connect](#inspect-and-connect)
- [Acting as another user](#acting-as-another-user)
- [Open a record or list in the web UI](#open-a-record-or-list-in-the-web-ui)
- [Raw REST passthrough](#raw-rest-passthrough)
- [Background scripts](#background-scripts)
- [Human-readable table output](#human-readable-table-output)
- [Shell completions](#shell-completions)

The contract:

- [Output contract](#output-contract)
- [Exit codes](#exit-codes)
- [Parameters](#parameters)
- [Debugging](#debugging)

## Reading records

To list the records in a table, use the
[`sn table list` command](reference/table.md#sn-table-list). It returns up to 1,000 records:

```bash
sn table list incident
```

To filter, select fields, and limit the result, add the `--query`, `--fields`, and
`--setlimit` flags:

```bash
sn table list incident \
    --query 'active=true^priority=1' \
    --fields number,short_description,state \
    --setlimit 10
```

To read one record, use the [`sn table get` command](reference/table.md#sn-table-get):

```bash
sn table get incident SYS_ID
```

Replace *`SYS_ID`* with the record's sys_id.

Reference and choice fields come back as readable labels by default. The
`--display-value false` flag returns raw sys_ids and codes, and `--display-value all`
returns both. The default also renders dates in the calling user's timezone and locale
format, and a display-formatted date cannot be fed back into an encoded query. Use
`--display-value false` when a value has to round-trip.

A record reference names the record in one token, and every command that takes a table
and a sys_id accepts one, such as `sn journal` and `sn open`. A `table:sys_id` reference
is used directly. A `table:number` reference costs one lookup that fails loudly if the
table has no usable `number` field (rather than matching an arbitrary record):

```bash
sn table get incident:NUMBER
```

Replace *`NUMBER`* with the record's number, such as `INC0010001`.

To read a record plus its catalog variables and journal entries, use the
[`sn get` command](reference/get.md):

```bash
sn get NUMBER
```

`sn get` takes a reference, such as `incident:`*`SYS_ID`*, or a bare number. The standard
prefixes (INC, CHG, CTASK, PRB, REQ, RITM, SCTASK, KB, SIR) are built in. Any other
prefix is looked up once in the instance's `sys_number` table (admin-readable by default)
and cached. A prefix that several tables share is refused: name the table with
`table:number`.

You can omit `get` and `list` on `sn table` and `sn cmdb`. The short forms mirror the
REST path:

| Short form | Same as |
|---|---|
| `sn table incident SYS_ID` | `sn table get incident SYS_ID` |
| `sn table incident:NUMBER` | `sn table get incident:NUMBER` |
| `sn table incident` | `sn table list incident` |
| `sn cmdb cmdb_ci_server SYS_ID` | `sn cmdb get cmdb_ci_server SYS_ID` |

Use the full command for help (`sn table get --help` or `sn cmdb list --help`). Help on a
short form currently reports an unrecognized subcommand.

Only `get` and `list` are ever inferred, never a write, and only when the choice is
unambiguous: a `table:id` reference is a `get`, a bare table name is a `list`, and a table
name plus sys_id is a `get`. A misspelled command stays an error: `sn table lst incident`
still tells you it meant `list`.

### `sn get` nouns

In place of a record reference, [`sn get`](reference/get.md) takes a noun and reads one
piece of caller or instance state. For example, to read the current application scope:

```bash
sn get scope
```

The nouns are the following:

| Command | Reads |
|---|---|
| [`sn get scope`](reference/get.md#sn-get-scope) | Current application scope: version, vendor prefix |
| [`sn get updateset`](reference/get.md#sn-get-updateset) | Current update set: state, change count, latest 10 changes |
| `sn get updateset SET --all` | Any update set by name or sys_id, with every change |
| [`sn get property glide.ui.session_timeout`](reference/get.md#sn-get-property) | One system property |
| `sn get property 'glide.ui.session*'` | Properties by prefix (a trailing `*`) |
| [`sn get script JSUtil --source`](reference/get.md#sn-get-script) | Source of a script include, business rule, UI action, and so on |
| [`sn get choices incident.state`](reference/get.md#sn-get-choices) | A column's choice list |
| [`sn get me`](reference/get.md#sn-get-me) | Your record, roles, direct roles, groups |
| [`sn get instance`](reference/get.md#sn-get-instance) | Release, build tag, patch, node |
| [`sn get mine`](reference/get.md#sn-get-mine) | Your open tasks and unassigned work in your groups |
| [`sn get last`](reference/get.md#sn-get-last) | The task you last updated, read like `sn get NUMBER` |
| [`sn get logs --since 1h --mine --grep denied`](reference/get.md#sn-get-logs) | Recent log lines, filtered |

Every noun that filters checks each returned row against its filter, so a query term the
instance drops is an error (exit 2), not a page of strangers. `scope`, `updateset`,
`instance`, `logs` and runtime-only properties need admin. `sn set scope` and
`sn set updateset` change the context (see [Session context](#session-context)).

## Writing records

To create a record, use the [`sn table create` command](reference/table.md#sn-table-create)
with one `--field` flag per field:

```bash
sn table create incident \
    --field short_description='Disk full on prod-db-01' \
    --field urgency=2
```

`create` and `update` take the record body from `--field` or `--data`, which are mutually
exclusive:

- `--field` (`-F`): A `key=value` pair, repeatable. `key=@file` reads the value from a file.
- `--data` (`-D`): An inline JSON object. `@file.json` reads a file, and `@-` reads stdin.

To send a JSON body instead of fields:

```bash
sn table create incident \
    --data '{"short_description":"Server down","priority":"1"}'
```

To pipe the body from another tool, pass `--data @-`:

```bash
echo '{"short_description":"from pipe"}' | sn table create incident --data @-
```

To update a record, use the [`sn table update` command](reference/table.md#sn-table-update):

```bash
sn table update incident SYS_ID --field state=2
```

Replace *`SYS_ID`* with the record's sys_id.

An update is a PATCH, so it is partial: omitted fields keep their values. To clear a
field, set it explicitly, as in `--field description=''`.

To delete a record, use the [`sn table delete` command](reference/table.md#sn-table-delete):

```bash
sn table delete incident SYS_ID --yes
```

### Confirmation guard

`--yes` (`-y`) skips the confirmation, and without a terminal it is required — a non-interactive run
without it exits 1 naming the operation and its target rather than prompting into a void. Every
destructive command carries the same guard, not only the ones spelled `delete`:

- `table delete`
- `attachment delete`
- `change delete`
- `change task delete`
- `change conflict remove`
- `catalog cart-remove`
- `catalog cart-empty`
- `cmdb relation delete`
- `xml import`
- `cicd app rollback`
- `cicd updateset back-out`
- `appmanager install`
- `script run`
- `profile remove`

`sn raw` has no guard, including for `DELETE`.

## Pagination

Automatic pagination is available on **`sn table list`**. Other list commands use
their own paging flags, which the [command reference](reference/README.md) lists.

To stream every match as JSONL, one record per line, add the `--all` flag:

```bash
sn table list incident --query 'active=true' --all
```

The stream stops at 100,000 records by default. `--max-records` changes that cap, and
`--max-records 0` removes it. `--setlimit` controls page size, and `--offset` is ignored
with `--all`.

To buffer the records into one JSON array instead, add the `--array` flag:

```bash
sn table list incident --all --array --max-records 5000
```

A JSONL stream pipes directly into `jq`:

```bash
sn table list incident --all | jq -r '.number'
```

`--all` walks by `sys_id` (keyset). Each page is "rows after the last sys_id seen", with no
per-page count, so a table that changes during the walk never makes it skip or repeat a row.
Records arrive in `sys_id` order. A query with its own `ORDERBY`, `--paginate offset`, and
tables with no plain `sys_id` (database views) page by offset instead. `^OR` and `^NQ`
queries both work under keyset.

If a stream fails part-way, the error's `resume_from` names the last record written. To
continue with no gap and no overlap, rerun the command with `--resume-from` and append to
the same file:

```bash
sn table list incident --query 'active=true' --all \
    --resume-from SYS_ID >> incidents.jsonl
```

Replace *`SYS_ID`* with the `resume_from` value. `--array` writes nothing until the end,
so its failures carry no `resume_from`.

`--all` streams JSONL unless you add `--array`. Streaming refuses other output modes
with exit 1. For columns, buffer first: `--all --array --output table`.
`--output raw` has no equivalent: pagination flattens every page's `{"result": ...}` envelope into
a record stream, so there is nothing left to keep; page by hand with `--setlimit`/`--offset` if the
envelope is what you need.

## Watching records (live)

To stream record changes as they happen, use the [`sn watch` command](reference/watch.md).
It reads ServiceNow's AMB websocket and writes **JSONL on stdout**, flushed as it arrives:
one event per line, plus the occasional supervisor marker described under
[Gaps](#gaps-a-watch-is-best-effort-and-says-where-it-broke). Bound the stream, or it
runs until you stop it:

```bash
sn watch incident --query 'priority=1^active=true' --max-events 5
```

The following flags bound or narrow the stream:

- `--max-events 5`: Stops after 5 events.
- `--duration 60`: Stops after 60 seconds.
- `--idle-timeout 30`: Stops after 30 seconds of quiet.
- `--operation insert`: Reports only new records.
- `--on-change state,priority`: Reports only changes to these fields.

To watch one record, query on its sys_id:

```bash
sn watch incident --query 'sys_id=SYS_ID' --duration 60
```

Replace *`SYS_ID`* with the record's sys_id.

**An event carries the fields that changed, with their new values.** `record` holds every field named in `changes` as a `{display_value, value}` pair, plus a few `sys_*` audit columns. This is what you get by default, with no extra API call. The output is similar to the following, in which `urgency` carries its new value and `priority` appears because ServiceNow recomputed it:

```json
{"table_name":"incident","sys_id":"SYS_ID","display_value":"INC0008001",
 "operation":"update","changes":["urgency","priority"],
 "changes_with_users":{"urgency":"abeyahmad"},
 "record":{"urgency":{"display_value":"1 - High","value":"1"},
           "priority":{"display_value":"3 - Moderate","value":"3"},
           "sys_updated_by":{"display_value":"abeyahmad","value":"abeyahmad"}}}
```

What an event does **not** carry is any field that *didn't* change: an event about `urgency` has no `number` and no `assigned_to`, because nobody wrote them. When you need a field nobody touched, read it explicitly, which keeps the extra call visible and reads the row when *you* ask, not mid-stream:

```bash
sn table get incident SYS_ID --fields number,assigned_to
```

Worth knowing:

- **`changes` includes derived fields.** Writing `urgency` also reports `priority`, because ServiceNow recomputes it.
- **Inserts list every populated field** in `changes`, so an insert's `record` is the whole new row. **Deletes carry `changes: []`**, so `--on-change` never matches a delete — and no `record`, since there is nothing left to report.
- Ctrl-C exits 0. Works with both basic and OAuth/SSO profiles.
- `--insecure` and `--ca-cert` are honored. **Proxies are not supported**: a profile with a proxy configured exits 1 rather than connecting around it.

### Gaps: a watch is best-effort, and says where it broke

AMB has no replay and no cursor. A subscription starts at "now", so every change that happened
while a session was down is gone — no later message carries it and a reconnect cannot ask for it.
What the watcher *can* do is say where the hole is. After an established session drops and the
resubscribe succeeds, it writes one synthetic line. The output is similar to the following:

```json
{"sn_watch":"reconnected","downtime_ms":4100,"attempt":2}
```

Everything between the preceding line and that marker is missing. Without it, a lost feed and a
quiet table look identical.

- **The marker is keyed, not shaped like an event.** `sn_watch` appears on nothing else, and it
  carries neither `operation` nor `changes` — the two fields `--operation`/`--on-change` match on,
  and the two a `jq` predicate is most likely to test. A marker shaped like an event would be
  dropped by exactly the pipelines that most need to see it. Filter with
  `jq 'select(.sn_watch == null)'` if you want events only.
- **It is not an event**: it does not count against `--max-events` and does not reset the
  `--idle-timeout` clock.
- **Rotation outruns the reaper.** ServiceNow reaps a watcher's HTTP session every minute or
  two regardless of traffic, so the watcher preemptively replaces its session every 45 seconds
  (`--session-rotate` *`SECS`*, `0` disables): the replacement subscribes *before* the old
  session disconnects, the old socket is drained, and the overlap is deduplicated — no gap
  opens and no marker is written. A marker therefore means something genuinely broke (a network
  drop, or a rotation that lost its race to the reaper). When completeness matters, reconcile
  against the table over the marker's window, starting shortly *before* it — detection of a
  genuine death can lag by up to one ~30s long-poll cycle.
- **One marker per gap, not per attempt.** `downtime_ms` spans the whole outage however many
  reconnects it took; `attempt` is the ordinal of the one that succeeded. A clean run emits no
  marker at all.
- Anything that has to be complete must be reconciled against the table itself over the reported
  window — the marker gives you exactly the interval to re-query.

**`--idle-timeout` measures subscribed time, and only subscribed time.** The clock starts at the
first successful subscribe, not at process start, and every interval spent off the channel is
forgiven — `downtime_ms` is exactly what was forgiven. So `--idle-timeout 3` on an instance that
takes a second to mint a session runs about four seconds, and an outage longer than the timeout
cannot make the marker the last line of the stream. Silence still accumulates *across* sessions,
so a connection flapping faster than the timeout cannot hold a silent watcher open forever.

## Schema discovery

To explore an unfamiliar instance, use the [`sn schema` commands](reference/schema.md).

To find tables by keyword:

```bash
sn schema tables --filter incident
```

To list a table's writable columns:

```bash
sn schema columns incident --writable
```

To list the valid values for a choice field:

```bash
sn schema choices incident state
```

### Offline schema cache

`sn schema` asks the instance every time. To pull every table, its parent and its columns
into one local index, use the [`sn cache refresh` command](reference/cache.md#sn-cache-refresh).
It needs admin, and takes about 1 minute and 2.4 MB on a stock PDI:

```bash
sn cache refresh
```

After that, the following commands answer instantly with no network, and dynamic shell
completion reads the same file:

- [`sn cache status`](reference/cache.md#sn-cache-status): Reports where the index lives,
  when it was built, and how big it is.
- [`sn cache tables cmdb_ci_`](reference/cache.md#sn-cache-tables): Lists table names by prefix.
- [`sn cache columns incident`](reference/cache.md#sn-cache-columns): Lists every column,
  inherited ones included (such as `number` and `state` from `task`).

The index lives under the config directory at `cache/INSTANCE/schema.json`, one per instance
(profiles on the same instance share it). It is a snapshot: rerun `refresh` after schema changes.
Columns come from `sys_dictionary`, which only admin can read — a non-admin profile gets a
tables-only index and a warning. `refresh` defaults to a 120s per-request timeout; the work is
split into ~10,000-row requests, and one that still times out is halved and retried.

## Journal: comments and work notes

Journal entries live in `sys_journal_field`, which can have stricter read access than
the parent record. By default, `sn journal` fetches the record's rendered journal
fields over GraphQL and parses them into structured entries, newest first. Access
still depends on the record and field ACLs.

To read a record's entries, use the [`sn journal` command](reference/journal.md):

```bash
sn journal incident SYS_ID
```

Replace *`SYS_ID`* with the record's sys_id.

Each entry is `{created_on, author, element, label, text}`. The following flags narrow or
change the result:

- `--comments`: Returns customer-visible comments only.
- `--work-notes`: Returns work notes only.
- `--limit 5`: Returns the newest 5 entries.
- `--raw`: Returns the unparsed rendered stream, as a JSON string.
- `--source table`: Returns exact `sys_journal_field` rows (needs table ACL access).

`element` is the journal column (`comments` / `work_notes`); `label` is the rendered field
label the entry carried ("Comments", "Work notes", "Additional comments" —
instance-dependent). `--comments` and `--work-notes` are mutually exclusive.

The default `--source record` uses timestamps rendered in the calling user's timezone
and date format. `--source table` returns exact rows with UTC timestamps and usernames
instead, and no `label` — and when rows exist but ACLs filter them all, the command exits 2
saying so and pointing back at `--source record`, rather than emitting a misleading `[]`.

Adding an entry needs no dedicated command. To write one, update the journal field:

```bash
sn table update incident SYS_ID --field work_notes='Investigating'
```

## Catalog variables

To read a record's catalog variables, use the
[`sn variables get` command](reference/variables.md#sn-variables-get):

```bash
sn variables get sc_req_item:NUMBER
```

Replace *`NUMBER`* with the request item's number, such as `RITM0010001`.

The result is `[{name, label, value}]`, sorted by name. The same command reads
record-producer answers on other tables, as in `sn variables get incident`
*`SYS_ID`*.

To update variables by name and verify the write, use the
[`sn variables set` command](reference/variables.md#sn-variables-set):

```bash
sn variables set sc_req_item:NUMBER --field NAME=VALUE
```

Replace the following:

- *`NAME`*: a variable name that `sn variables get` returned
- *`VALUE`*: the raw value to store

To set several variables from JSON, pass `--data` with an object of names and values.

Reads walk whichever join holds the values: `sc_item_option` via `sc_item_option_mtom` for an
RITM, `question_answer` for a record produced by a record producer.

Use the names returned by `get`. Names are case-sensitive; values are raw (reference → sys_id,
checkbox → `true`/`false`, dates in internal format). The instance's write endpoint fails
silently — unknown names, wrong case, or a record that does not own the variables all return
200 with nothing written — so `set` checks for you:

- It validates names against a read first: an unknown name exits 1 listing the real names,
  before any write.
- It re-reads after the write and reports `{updated: {name: {from, to}}, unchanged: {...}}`.
  A value that did not persist (read-only variable, value normalization) exits 2 naming the keys.
- An `sc_task` target is resolved to its request item, which owns the variables; the hop is
  reported as `resolved_from`.

The write path gates on write access to the parent record, so it works for non-admin roles.
Multi-row variable sets are out of scope: they store row JSON, not per-variable values.

## Session context

Every tracked write (`sys_script`, `sys_properties`, dictionary, ACLs, …) is captured under
the account's current application scope and update set — per-user, server-side state.

To see which scope your tracked writes would land in, use the
[`sn get scope` command](reference/get.md#sn-get-scope):

```bash
sn get scope
```

To see which update set they would land in, with its state, change count and latest
changes, use the [`sn get updateset` command](reference/get.md#sn-get-updateset):

```bash
sn get updateset
```

To switch scope, use the [`sn set scope` command](reference/set.md#sn-set-scope):

```bash
sn set scope SCOPE
```

Replace *`SCOPE`* with the scope name (such as `x_myapp`), display name, or sys_id.

To switch update set, use the [`sn set updateset` command](reference/set.md#sn-set-updateset):

```bash
sn set updateset UPDATE_SET
```

Replace *`UPDATE_SET`* with the name or sys_id of an in-progress update set in the
current scope.

Both `set` commands verify by re-read and report the new context. The output is similar to
the following, in which `previous` holds the context before the switch:

```json
{
  "scope": {"sys_id": "global", "name": "Global", "scope": "global"},
  "update_set": {"sys_id": "UPDATE_SET_SYS_ID", "name": "Default"},
  "previous": {
    "scope": {"sys_id": "SCOPE_SYS_ID", "name": "SCOPE_NAME", "scope": "SCOPE"},
    "update_set": {"sys_id": "UPDATE_SET_SYS_ID", "name": "UPDATE_SET_NAME"}
  }
}
```

- **The answer is the instance's own resolution**, the same one the UI picker shows: if your
  preferred update set was completed, ignored, or belongs to another scope, `sn get updateset`
  reports the set your next tracked write will actually use. Reading it saves that resolution
  back to your preferences, as every UI page load does; where writes land is unchanged.
- **Switching scope also moves the update set** to the target scope's remembered (or default)
  set — the same coupling the UI pickers apply.
- **Admin only.** An account that cannot select update sets gets an explicit error (exit 2).
- A cross-scope or completed update set is refused with the reason. Selecting the set that is
  already current is a no-op success.

## Aggregate queries

To compute statistics on the server without fetching individual records, use the
[`sn aggregate` command](reference/aggregate.md).

To count records grouped by a field:

```bash
sn aggregate incident --count --group-by state
```

Groups are labeled by default; `--display-value false` returns raw codes.

To average a field over a filtered set:

```bash
sn aggregate incident --avg-fields reassignment_count --query 'active=true'
```

To run several aggregations in one call:

```bash
sn aggregate incident \
    --sum-fields reassignment_count \
    --min-fields priority \
    --max-fields priority
```

## GraphQL

`POST /api/now/graphql` serves ServiceNow's whole GraphQL surface, including the generated `GlideRecord_Query` / `GlideRecord_Mutation` / `GlideAggregateRecord_Query` namespaces — a query field and CRUD mutations for every table, with per-field display values, inline choice lists, ACL-evaluated metadata, and server-side dot-walking through reference fields.

To run a document against it under the profile's auth and the standard output and error
contract, use the [`sn graphql` command](reference/graphql.md):

```bash
sn graphql 'query {
  GlideRecord_Query {
    incident(queryConditions: "active=true", pagination: { limit: 5 }) {
      _rowCount
      _results { number { value } state { displayValue } }
    }
  }
}'
```

To read the document from a file, pass `@` and the path; `@-` reads stdin:

```bash
sn graphql @query.graphql --variables '{"limit": 5}'
```

The following flags set variables and select an operation:

- `--var id=SYS_ID`: Sets one string variable. The flag is repeatable, and only the first
  `=` splits, so encoded queries pass through.
- `--variables '{"limit": 5}'`: Takes a whole JSON object, for non-string variables. `--var`
  entries overlay it.
- `--operation GetIncident`: Picks one operation from a multi-operation document.

On success stdout gets `data` unwrapped — the GraphQL analogue of stripping `{"result": ...}` (`--output raw` keeps the whole response). GraphQL reports failure **in-band**: HTTP 200 with an `errors` array, sometimes alongside partial `data`. A response with errors exits 2 with the first error's message in the stderr envelope and the full array under `sn_error`; any partial `data` still reaches stdout first.

GraphQL can put a total match count in the response body (`_rowCount`), combine many
tables or queries in one request, and provide per-field `canRead`/`canWrite`
verdicts, choice lists resolved in record context (`_choices`), and structured dot-walking
through reference fields (`_reference`).

## Dot-walked reads (`sn gr`)

The [`sn gr` command](reference/gr.md) compiles field paths into a `GlideRecord_Query`
document. It follows reference fields through GraphQL's `_reference` selections in one
request, then flattens the results for use in scripts:

```bash
sn gr incident \
    --fields number,short_description,caller_id.manager.email \
    --query 'active=true' \
    --limit 20
```

Each dotted path nests through `_reference` (`caller_id.manager.email` compiles to
`caller_id { _reference { manager { _reference { email … } } } }`); paths sharing a prefix
are selected once. To select a reference itself plus a field behind it, name both, as in
`--fields caller_id,caller_id.email`. Results are flattened back to the dotted keys you
typed, so output looks like `sn table list` and pipes the same way. The output is similar
to the following:

```json
[{"number": "INC0010001", "caller_id.manager.email": "beth.anglin@example.com"}]
```

To get only the matching row count, add the `--count` flag:

```bash
sn gr incident --count --query 'active=true'
```

`--count` returns a JSON number in an object, such as `{"count":70}`. It cannot be
combined with `--fields`. Reads default to 100 records; use `--limit` and `--offset`
to page manually. `sn gr` has no `--all` flag. On GraphQL errors it exits 2 without
emitting partial records; use `sn graphql` when you need the partial response data.

`--display-value` works as everywhere (default `true`; `all` emits
`{display_value, value}` per field, the Table API's spelling). A null reference anywhere
along a path yields `null` for the whole key — dot-walking semantics. `ORDERBY`/
`ORDERBYDESC` clauses in `--query` are honored. Dot-walking through a non-reference field
fails with a message naming the mistake, and a table with no GraphQL query field is named
too. `sn graphql` remains the passthrough for everything the compiler doesn't reach:
mutations, aggregates, scripted namespaces, multi-operation documents.

## Change Management

The [`sn change` commands](reference/change.md) cover normal, emergency, and standard
change requests across their lifecycle.

To list change requests:

```bash
sn change list --type normal --query 'state=1' --setlimit 10
```

To create a change request:

```bash
sn change create --type normal \
    --field short_description='DB migration' \
    --field category=software
```

A standard change requires the `--template` flag:

```bash
sn change create --type standard \
    --template TEMPLATE_SYS_ID \
    --field short_description='Routine patching'
```

To update a change request:

```bash
sn change update SYS_ID --field state=2
```

To delete a change request:

```bash
sn change delete SYS_ID --yes
```

Replace the following:

- *`SYS_ID`*: the change request's sys_id
- *`TEMPLATE_SYS_ID`*: the sys_id of a standard change template, which
  `sn change templates` lists

The following commands support the change workflow:

| Command | What it does |
|---|---|
| `sn change nextstates SYS_ID` | Gets the valid next states |
| `sn change approvals SYS_ID --field approval=approved` | Updates the approval state |
| `sn change risk SYS_ID --data '{"risk_value":"moderate"}'` | Updates the risk assessment |
| `sn change schedule SYS_ID` | Gets the schedule |
| `sn change models` | Lists change models |
| `sn change templates` | Lists standard change templates |

### Change tasks, CIs, and conflicts

To list the tasks on a change, use the
[`sn change task list` command](reference/change.md#sn-change-task-list):

```bash
sn change task list CHANGE_SYS_ID
```

To create a task on a change, use the
[`sn change task create` command](reference/change.md#sn-change-task-create):

```bash
sn change task create CHANGE_SYS_ID --field short_description='Pre-check'
```

The other task, CI, and conflict commands are the following:

| Command | What it does |
|---|---|
| `sn change task update CHANGE_SYS_ID TASK_SYS_ID --field state=2` | Updates a task |
| `sn change task delete CHANGE_SYS_ID TASK_SYS_ID --yes` | Deletes a task |
| `sn change ci add CHANGE_SYS_ID --data '{"cmdb_ci_sys_id":"CI_SYS_ID"}'` | Adds a CI to the change |
| `sn change conflict get CHANGE_SYS_ID` | Gets the change's conflicts |
| `sn change conflict remove CHANGE_SYS_ID --yes` | Clears every conflict on the change; it takes no conflict ID |

Replace the following:

- *`CHANGE_SYS_ID`*: the change request's sys_id
- *`TASK_SYS_ID`*: the change task's sys_id
- *`CI_SYS_ID`*: the configuration item's sys_id

## Attachments

The [`sn attachment` commands](reference/attachment.md) manage files on any record.

To list attachments:

```bash
sn attachment list --query 'table_name=incident'
```

To read one attachment's metadata:

```bash
sn attachment get SYS_ID
```

To upload a file to a record:

```bash
sn attachment upload \
    --table incident \
    --record RECORD_SYS_ID \
    --file ./screenshot.png
```

The content type is detected from the file extension. To override it or the stored
name, add the `--content-type` and `--file-name` flags.

To download an attachment to a file (`-o` also works):

```bash
sn attachment download SYS_ID --out ./downloaded.png
```

To pipe the bytes to another program, omit `--out`:

```bash
sn attachment download SYS_ID | gzip > backup.gz
```

To delete an attachment:

```bash
sn attachment delete SYS_ID --yes
```

Replace the following:

- *`SYS_ID`*: the attachment's sys_id
- *`RECORD_SYS_ID`*: the sys_id of the record that the file attaches to

Downloads stream through a fixed 64 KiB buffer instead of buffering the whole file.
Three details matter when scripting them:

- **`--timeout` is a per-read idle timeout on a download**, not a cap on the whole transfer (it
  still is on every other command). A slow but healthy transfer runs as long as it needs; a stalled
  one dies `--timeout` seconds after the last byte. The connect and header phase stays bounded, so
  a 404 still fails immediately.
- **`--out` never leaves a truncated file behind.** Bytes are staged in a hidden `.part` file in the
  destination's own directory and renamed into place only once the transfer completes — same
  filesystem, so the rename is atomic. If the download fails, the staging file is removed and a file
  already at that path is left byte-for-byte untouched, so a retry is always safe. Ctrl-C removes the
  staging file and exits **130**.
- **stdout has no undo.** Bytes handed to a pipe cannot be recalled, so a mid-stream failure is exit
  3 with an error naming how many truncated bytes were already written. Prefer `--out` for anything
  large.

## CMDB

The [`sn cmdb` commands](reference/cmdb.md) read, create, and update configuration items,
inspect class schemas, and manage relationships.

To list the CIs in a class:

```bash
sn cmdb list cmdb_ci_server --query 'operational_status=1' --setlimit 20
```

To read one CI with its relations:

```bash
sn cmdb get cmdb_ci_server SYS_ID
```

To create a CI:

```bash
sn cmdb create cmdb_ci_server \
    --field name=web-server-01 \
    --field ip_address=10.0.1.50
```

To update a CI, which is a PATCH:

```bash
sn cmdb update cmdb_ci_server SYS_ID --field operational_status=2
```

To read a class's schema:

```bash
sn cmdb meta cmdb_ci_server
```

To add a relation to a CI:

```bash
sn cmdb relation add cmdb_ci_server SYS_ID --data '{
  "outbound_relations": [
    {"type": "REL_TYPE_SYS_ID", "target": "TARGET_SYS_ID"}
  ]
}'
```

To delete a relation:

```bash
sn cmdb relation delete cmdb_ci_server SYS_ID REL_SYS_ID --yes
```

Replace the following:

- *`SYS_ID`*: the CI's sys_id
- *`REL_TYPE_SYS_ID`*: the sys_id of a `cmdb_rel_type` record
- *`TARGET_SYS_ID`*: the sys_id of the CI at the other end of the relation
- *`REL_SYS_ID`*: the relation's sys_id

The CMDB Instance API takes writes in an envelope, `{"attributes": {...}, "source": "..."}`, and
`sn` builds it: give `create`/`update` flat fields exactly as on `table` and they are wrapped for
you. Values go out as strings, because the API casts each attribute to a Java `String` and answers a
JSON number or boolean with an HTTP 500 — so `--field cpu_count=8` sends `"8"`, while `null` is
left alone (it still clears a field) and an object or array is refused up front with a usage error.
A body whose `attributes` is a JSON object is taken as an envelope you wrote yourself and passed
through unchanged; that is how `inbound_relations` / `outbound_relations` ride along on a create.
The rule keys off the value's type, not the key's presence, because many CMDB classes carry a real
column named `attributes`: `--field attributes=raid=6` writes that column.

`cmdb get` nests the CI's fields under `attributes`, beside `inbound_relations` and
`outbound_relations`, so the CI's name is `.attributes.name`.

`--source` is the record's provenance and lands in `discovery_source`, as in
`--source 'Other Automated'`. It defaults to
`"Manual Entry"` — the truthful value for a CLI write. Name a real discovery source only when
standing in for it: the IRE reconciles by source, so borrowing a tool's name lets that tool's next
run overwrite the record. Valid values are the choices on `cmdb_ci.discovery_source`
(`sn schema choices cmdb_ci discovery_source`); a bad one fails server-side with the instance's
list in `detail`. Giving `source` in both a flat body and the flag — or in a flat body at all,
where the API would drop it — is a usage error rather than a silent preference. To write a class's
own `source` column, use an explicit envelope:
`{"attributes": {"source": "..."}, "source": "PROVENANCE"}`.

## Import Sets

The [`sn import` commands](reference/import.md) insert into staging tables for
transform-based imports.

To insert one row, use the [`sn import create` command](reference/import.md#sn-import-create).
For example, with a staging table that has the columns `u_name` and `u_ip`:

```bash
sn import create STAGING_TABLE --field u_name=Server-01 --field u_ip=10.0.1.1
```

To insert several rows, use the [`sn import bulk` command](reference/import.md#sn-import-bulk):

```bash
sn import bulk STAGING_TABLE \
    --data '[{"u_name":"Server-01"},{"u_name":"Server-02"}]'
```

To read an import set row, use the [`sn import get` command](reference/import.md#sn-import-get):

```bash
sn import get STAGING_TABLE SYS_ID
```

Replace the following:

- *`STAGING_TABLE`*: the name of the staging table
- *`SYS_ID`*: the import set row's sys_id

The result reports each transform outcome (`status`: `inserted`, `updated`, `skipped`, or `error`).

## XML export and import

The [`sn xml` commands](reference/xml.md) copy records between instances as unload XML,
the UI's Export > XML and Import XML.

To export the records that match a query, use the
[`sn xml export` command](reference/xml.md#sn-xml-export):

```bash
sn xml export incident 'active=true^priority=1' > p1.xml
```

To export one record, query on its number and add `--limit 1`.

To import the file on another instance, use the
[`sn xml import` command](reference/xml.md#sn-xml-import):

```bash
sn --profile TARGET_PROFILE xml import p1.xml --yes
```

To pipe one instance into another, import from `-`:

```bash
sn --profile SOURCE_PROFILE xml export sys_user_group 'active=true' \
    | sn --profile TARGET_PROFILE xml import - --yes
```

Replace the following:

- *`SOURCE_PROFILE`*: the profile of the instance to export from
- *`TARGET_PROFILE`*: the profile of the instance to import into

The export includes journal entries and attachments and keeps sys_ids and system fields. A query naming
a column the table doesn't have exits 1, because the instance would drop that term and export
unfiltered rows. The instance caps an export at `glide.xml.export.limit` (10,000 by default) without
saying so, so split larger sets with narrower queries.

An import writes directly to the tables the file names, skips business rules, overwrites rows
with the same sys_id, and honours `action="DELETE"`, so it needs `--yes` and the admin role.
**The instance reports nothing about the load:** a bad file, an unknown table or a non-admin caller
also answers success. Exit 0 means the file was uploaded, so check the records afterwards.
`sn xml import` can't run under `sn impersonate`.

Both commands work with basic and OAuth profiles. Under OAuth the export opens a short-lived UI
session, because the instance refuses bearer tokens on its export endpoint.

## Service Catalog

The [`sn catalog` commands](reference/catalog.md) browse catalogs and items, then order
directly or through the cart.

To search for catalog items:

```bash
sn catalog items --text laptop
```

To restrict the search to one catalog, add `--catalog` and a catalog sys_id from
`sn catalog list`.

To see the form fields that an order needs:

```bash
sn catalog item-variables ITEM_SYS_ID
```

To order an item immediately, bypassing the cart, use the
[`sn catalog order` command](reference/catalog.md#sn-catalog-order). Variables that
`item-variables` marks `mandatory: true` must be in the payload. For example, for an
item with an `urgency` variable:

```bash
sn catalog order ITEM_SYS_ID \
    --data '{"sysparm_quantity":"1","variables":{"urgency":"high"}}'
```

The other browsing and cart commands are the following:

| Command | What it does |
|---|---|
| `sn catalog list` | Lists service catalogs |
| `sn catalog categories CATALOG_SYS_ID` | Lists a catalog's categories |
| `sn catalog item ITEM_SYS_ID` | Gets one catalog item |
| `sn catalog add-to-cart ITEM_SYS_ID --data '{"sysparm_quantity":"1"}'` | Adds an item to the cart |
| `sn catalog cart` | Gets the current cart |
| `sn catalog cart-update CART_ITEM_ID --data '{"sysparm_quantity":"2"}'` | Updates a cart line |
| `sn catalog cart-remove CART_ITEM_ID --yes` | Drops one cart line |
| `sn catalog cart-empty CART_SYS_ID --yes` | Drops the whole cart; nothing restores it |
| `sn catalog checkout` | Checks out the cart |
| `sn catalog submit-order` | Submits the cart order |
| `sn catalog wishlist` | Gets the wishlist |

Replace the following:

- *`ITEM_SYS_ID`*: the catalog item's sys_id
- *`CATALOG_SYS_ID`*: the catalog's sys_id
- *`CART_ITEM_ID`*: the ID of a line in the cart
- *`CART_SYS_ID`*: the cart's sys_id

`cart-remove` and `cart-empty` are gated like a delete: on a terminal they prompt, and without a
terminal they need `--yes` or exit 1.

## Identification & Reconciliation

The [`sn identify` commands](reference/identify.md) create, update, or identify CIs
through the reconciliation engine. Each call takes an `items` payload.

To create or update a CI, use the
[`sn identify create-update` command](reference/identify.md#sn-identify-create-update).
The engine decides which from its identification rules. For example:

```bash
sn identify create-update --data '{
  "items": [
    {"className": "cmdb_ci_server",
     "values": {"name": "web-01", "ip_address": "10.0.1.1"}}
  ]
}'
```

The output is similar to the following:

```json
{"items":[{"sysId":"ci001","className":"cmdb_ci_server","operation":"INSERT","identifierEntrySysId":"id001"}]}
```

To identify a CI without modifying anything, use the
[`sn identify query` command](reference/identify.md#sn-identify-query):

```bash
sn identify query --data '{
  "items": [{"className": "cmdb_ci_server", "values": {"name": "web-01"}}]
}'
```

The enhanced commands, `create-update-enhanced` and `query-enhanced`, add the
`--data-source` and `--options` flags for partial payloads and partial commits:

```bash
sn identify create-update-enhanced \
    --data @payload.json \
    --data-source discovery \
    --options partial_payload:true,partial_commits:true
```

## CICD operations

`cicd app`, `cicd updateset`, and `cicd atf run` are asynchronous — they return a progress object and run in the background on the instance. For every command and flag, see the [`sn cicd` reference](reference/cicd.md).

To block until an operation finishes and emit the final result, add the `--wait` flag. For
example, to install an application from the app repository:

```bash
sn cicd app install --scope SCOPE --version VERSION --wait
```

Replace the following:

- *`SCOPE`*: the application's scope, such as `x_myapp`
- *`VERSION`*: the version to install, such as `1.2.0`

To bound the wait, add `--wait-timeout` and a number of seconds. On expiry `sn` exits 3
with a pointer to `sn cicd progress`.

Without `--wait`, take the ID from `links.progress.id` and poll with the
[`sn cicd progress` command](reference/cicd.md#sn-cicd-progress):

```bash
sn cicd progress PROGRESS_ID
```

The numeric `status` is the contract — `0` Pending, `1` Running, `2` Successful, `3` Failed, `4` Cancelled — while `status_label` is the instance's own string and varies by instance and operation.

The commands are the following:

| Command | What it does |
|---|---|
| `sn cicd app install --scope SCOPE --version VERSION --wait` | Installs an application from the app repository |
| `sn cicd app publish --scope SCOPE --version VERSION --dev-notes 'Bug fixes' --wait` | Publishes an application to the app repository |
| `sn cicd app rollback --scope SCOPE --version VERSION --wait --yes` | Rolls an application back to an earlier version |
| `sn cicd updateset create --name 'My Changes' --description 'Sprint 42 work'` | Creates an update set |
| `sn cicd updateset retrieve --update-set-id UPDATE_SET_ID --auto-preview` | Retrieves a remote update set into this instance |
| `sn cicd updateset preview REMOTE_UPDATE_SET_ID --wait` | Previews a retrieved remote update set |
| `sn cicd updateset commit REMOTE_UPDATE_SET_ID --wait` | Commits a previewed remote update set |
| `sn cicd updateset commit-multiple --ids ID_1,ID_2,ID_3` | Commits several remote update sets at once |
| `sn cicd updateset back-out --update-set-id UPDATE_SET_ID --wait --yes` | Backs out an applied update set |
| `sn cicd atf run --suite-name 'Regression Suite' --wait --wait-timeout 900` | Runs an ATF test suite |
| `sn cicd atf results RESULT_ID` | Gets the results of an ATF suite run |
| `sn cicd progress PROGRESS_ID` | Polls an operation already in flight |

`cicd app rollback` and `cicd updateset back-out` require `--yes` without a terminal, the same guard the
deletes carry. Back-out reverses tracked configuration changes and can encounter
conflicts; it is not a general data restore. See the ServiceNowDocs
[back-out procedure](https://github.com/ServiceNow/ServiceNowDocs/blob/brazil/markdown/application-development/system-update-sets/t_BackOutUpdateSet.md).
App rollback restores an earlier application version. Both operations run asynchronously.

`--wait` honors `--output raw` and `--output table`. A failed operation is exit 2 with empty
stdout and the progress object on stderr under `.error.sn_error`, and no `status_code`, since the
instance reported the failure inside an HTTP 200. If the initial response has no
`links.progress.id`, `--wait` emits it without polling; inspect that response before treating the
operation as complete. The [agent guide](agent-guide.md#cicd-waiting-and-polling) has exit-code
branching and a manual poll loop.

## Performance Analytics scorecards

To list scorecards, paged and sorted, use the
[`sn scores list` command](reference/scores.md#sn-scores-list):

```bash
sn scores list --per-page 20 --sort-by VALUE --sort-dir DESC
```

To read the historical scores for one indicator:

```bash
sn scores list --uuid UUID --include-scores --from 2026-01-01 --to 2026-04-01
```

To mark a scorecard as a favorite, use the
[`sn scores favorite` command](reference/scores.md#sn-scores-favorite);
[`sn scores unfavorite`](reference/scores.md#sn-scores-unfavorite) reverses it:

```bash
sn scores favorite UUID
```

Replace *`UUID`* with the indicator's UUID. In the first command, `VALUE` and `DESC` are
literal values, not placeholders.

## Decision tables

The [`sn decision` commands](reference/decision.md) read decision tables (`sys_decision`)
and evaluate them — "what does this policy decide for these inputs?" — without opening
Decision Builder.

To list every table, ordered by name:

```bash
sn decision list
```

To filter the list, add `--query`, as in `--query 'answer_table=chg_approval_def'`.

To show one table, name it by exact name (case-insensitive) or sys_id:

```bash
sn decision show 'Normal Change Policy'
```

To evaluate a table, use the [`sn decision run` command](reference/decision.md#sn-decision-run)
with one `--input` flag per input:

```bash
sn decision run 'Normal Change Policy' \
    --input change_request=NUMBER \
    --input manager_approved=false
```

Replace *`NUMBER`* with a change request number, such as `CHG0000008`.

To report every matching decision instead of the first, add the `--all-matches` flag.

`show` returns the table's row plus `inputs` (name, type, mandatory, choices, reference
table), `answer_elements` (multi-result tables only), `conditions`, and `decisions` in
evaluation order — each with its encoded-query `condition`, its `answer`, and
`default: true` on the fallback row the table answers when nothing else matches. `run`
returns `{sys_id, name, inputs, matches}`; each match names the decision (`sys_id`,
`label`, `order`, `default`) and its `answer`: `{value, display_value}` for a table whose
answer is a record, `{elements: {name: {value, display_value}}}` for a multi-result
table. `matches: []` means no decision (and no default) applies — that is an answer, exit 0.

The evaluator accepts every input mistake silently, answering with the default decision
as though the input were real, so `run` checks inputs against the table first (exit 1):
unknown names, missing mandatory inputs (`name=` sends one empty on purpose), a choice
*label* where the value belongs, and a boolean that is not `true`/`false`. A reference
input takes a sys_id or the referenced record's number, which is resolved first and
reported under `resolved_from`. Both `show` and `run` need the Decision Builder plugin
(`sn_decision_table`) and one of `decision_table_admin`, `decision_table_reader` or
`change_manager`; its API answers a caller without them with empty data rather than an
error, so `sn decision` reports that as exit 2 naming the roles. Editing tables is not
wired yet.

## Playbooks

The [`sn playbook` commands](reference/playbook.md) drive the workspace Playbook panel's
own API (the `snPlaybookExp` GraphQL schema, shipped with the Playbook Experience
application). Records take the usual table and sys_id pair or a `table:sys_id` /
`table:number` reference.

To list the playbook executions on a record:

```bash
sn playbook list incident:NUMBER
```

Each row is `{sys_id, title, scoped_name, playbook_id, state: {value, displayValue}, ...}`.

To start a playbook by scoped name:

```bash
sn playbook trigger incident:NUMBER --scoped-name SCOPED_NAME
```

To start nothing when the record already has an execution, add the `--only-if-none` flag.

To start a playbook by its process definition, with inputs:

```bash
sn playbook launch DEFINITION_SYS_ID --record SYS_ID --input priority=high
```

Replace the following:

- *`NUMBER`*: the record's number, such as `INC0010001`
- *`SCOPED_NAME`*: the playbook's scoped name, such as `sn_app.my_playbook`
- *`DEFINITION_SYS_ID`*: the process definition's sys_id, which `list` reports as
  `playbook_id`
- *`SYS_ID`*: the record's sys_id

`trigger` prints `{"triggered": true, "sys_id": "EXECUTION_SYS_ID", ...}`. With `--only-if-none`
it starts nothing — and prints `"triggered": false`, exit 0 — when the record already has
*any* playbook execution, of any playbook and in any state (a cancelled one counts), so a
retry never stacks a second run. `launch` prints `{"launched": true, ...}`; its `--input`
pairs are encoded for the instance's query-string parser, so `&`, `=` and `%` in values are
safe, as in `--input note='a&b'`.

Failures the API reports as typed errors (`PARENT_TABLE_NOT_VALID`,
`PARENT_RECORD_NOT_FOUND`, `PROCESS_DEFINITION_ID_NOT_VALID`, `INSUFFICIENT_PERMISSIONS`,
`TRIGGER_PLAYBOOK_FAILED`, `LAUNCH_PLAYBOOK_FAILED`) exit 2 with the error object in
`sn_error` — branch on `sn_error.errorType`. A record the profile cannot read and one that
does not exist are the same answer to `list` (exit 2, "or not readable by this profile").
An instance without the application exits 2 naming it. The API does not check that a
playbook was built for the record's table.

## Flow Designer

The [`sn flow` commands](reference/flow.md) find flows and subflows, read one, and show its
version history. This is read-only for now: no command writes a flow.

To list flows, which are `sys_hub_flow` rows with raw values, sorted by name:

```bash
sn flow list --scope global --type subflow --active
```

To filter the list, add `--query`, as in `--query 'nameLIKEincident' --limit 20`.

To read a flow's full designer model, which has about 70 keys:

```bash
sn flow get FLOW
```

To read only the header, triggers, and the ordered, nested steps, add the `--outline` flag:

```bash
sn flow get FLOW --outline
```

To read a flow's save and publish history:

```bash
sn flow versions FLOW
```

Replace *`FLOW`* with the flow's sys_id, its internal name, or `scope.internal_name`,
such as `sn_itsm.my_flow`.

Internal names repeat across scopes (`send_email` exists in more than one scope), so an
ambiguous name exits 1 and lists the qualified candidates. `get` and `versions` read the
designer's own undocumented `/api/now/processflow` API. It takes tens of seconds per flow,
so these two commands default to a 180s timeout, and they need Flow Designer rights: an
`itil`-only caller gets 403 (exit 4), even though `sn flow list` still works for it.
`--outline` gives each step its `order`, `depth`, `kind` (`action`/`flowlogic`/`subflow`),
and `parent` (the enclosing step's `order`), which is usually all an agent needs out of
a model that can run to hundreds of KB.

## Debugging flows

The execution side of Flow Designer, read from the flow engine's own tables
(`sys_flow_context`, `sys_flow_report`, `sys_flow_log`) instead of clicking through
execution details. A flow is named by sys_id, display name or internal name; an
execution by its `sys_flow_context` sys_id, which `runs` lists.

To list a flow's failed executions, newest first, use the
[`sn flow runs` command](reference/flow.md#sn-flow-runs):

```bash
sn flow runs 'Change - Normal - Assess' --errors --since 24h
```

To see what ran for one record:

```bash
sn flow runs --record incident:NUMBER
```

To get one document for one execution — the context, its first failed step with values,
the log tail, and notes — use the [`sn flow debug` command](reference/flow.md#sn-flow-debug):

```bash
sn flow debug CONTEXT_SYS_ID
```

To find out why a flow did not run for a record, use the
[`sn flow why-not` command](reference/flow.md#sn-flow-why-not):

```bash
sn flow why-not 'Delegate Roles in Group' --record change_request:NUMBER
```

Replace the following:

- *`NUMBER`*: the record's number, such as `INC0010001` or `CHG0030421`
- *`CONTEXT_SYS_ID`*: the execution's `sys_flow_context` sys_id

The other debugging commands are the following:

| Command | What it does |
|---|---|
| `sn flow steps CONTEXT_SYS_ID --failed --values` | Shows the per-step timeline |
| `sn flow logs CONTEXT_SYS_ID --level warn` | Shows engine log lines |
| `sn flow tail 'Change - Normal - Assess' --errors --duration 600` | Streams executions live, as JSONL |

Output uses raw values (`ERROR`, not `Error`) and UTC timestamps, so a value can be fed
straight back into a query.

**Steps exist only when the run was reported.** Per-step rows are written only when
the system property `com.snc.process_flow.reporting.level` is `BASIC` (states and
timings) or `FULL` (adds input/output values) at the time the flow runs, and it ships
as `OFF`. `steps` on an unreported run is an error that says so, and `debug` carries
the same explanation in its `notes` — an empty step list would read as "nothing ran".
Newer releases may not use `sys_flow_report` even then: on an Australia instance a run
recorded at `FULL` left it empty and wrote its values to `sys_flow_report_value`, which
REST cannot read even as admin. For such a run the message points at the UI
(`sn open sys_flow_context` *`CONTEXT_SYS_ID`*) instead of at the property.
Log lines at error level are shown by `debug` even when the run ended `COMPLETE`: a
script step that catches and logs its own failure leaves exactly that shape.

**`why-not`** reads the flow's published runtime trigger (`sys_hub_flow.remote_trigger_id`
→ `sys_flow_record_trigger`: table, condition, insert/update/delete, active) and
checks, in order: the flow is active and published, the trigger is active, the record
is in the trigger's table (or an extension of it, when the trigger runs on extended
tables), and the condition matches — clause by clause, so the output names the clause
that fails. It also lists any runs the flow *did* have for the record. Its limits are
reported, not hidden: change operators (`CHANGESTO`, `VALCHANGES`, `CHANGESFROM`) test
the triggering write and cannot be evaluated against stored values; the condition is
checked against the record as it is now, not as it was at the write; and a clause that
matches every row of the table is flagged, because ServiceNow silently drops a query
term it cannot parse.

All of these tables are row-ACL protected: a profile without `flow_operator`/`admin`
sees no executions (and a 404 for one read by sys_id).

## API discovery

`sn schema` answers "what does this table look like?"; `sn apisearch` answers "is there an API for this?"
It reads the same catalogue the instance's REST API Explorer does.

To find endpoints by substring, with their method and route, use the
[`sn apisearch` command](reference/apisearch.md):

```bash
sn apisearch attachment
```

To narrow the search, add the `--namespace` and `--method` flags:

```bash
sn apisearch cart --namespace sn_sc --method POST
```

To list every namespace with its API and endpoint counts, use the
[`sn apisearch list` command](reference/apisearch.md#sn-apisearch-list). With
`--namespace`, it lists the APIs in one namespace:

```bash
sn apisearch list
```

To print an API's OpenAPI 3 document, use the
[`sn apisearch spec` command](reference/apisearch.md#sn-apisearch-spec):

```bash
sn apisearch spec 'Table API'
```

To get YAML instead of JSON, add `--format yaml`.

To search for the word "list" itself, put it after `--`:

```bash
sn apisearch -- list
```

`search` matches case-insensitively across namespace, API name, route and both descriptions, and
each row carries what a call needs — `route` is relative to `/api`, so
`/now/attachment/{sys_id}` is `sn raw DELETE /api/now/attachment/`*`SYS_ID`*. `list` and `search`
summarize; `--output raw` prints the catalogue endpoint's own response instead (several hundred KB)
for piping to `jq`, and `--output table` renders either as columns.

`spec` takes the name `list` reports; a unique case-insensitive substring is enough, and an
ambiguous one exits 1 listing the candidates with their namespaces so `--namespace` can break the
tie. `--format yaml` goes to stdout verbatim and ignores `--pretty`/`--compact`/`--output`.

An unknown `--namespace` is a usage error naming the near miss — the endpoint answers a bad
namespace with `{"result":{}}` and HTTP 200, which would otherwise be indistinguishable from "no
matches". A genuine 404 keeps the instance's own explanation ("Version v99 not found for now/Table
API") instead of being rewritten as a guess about the release.

## Code search

To find a string in script and code fields across the instance in one call, use the
[`sn codesearch` command](reference/codesearch.md). It goes through the Code Search API
that Studio uses, and searches every configured table in every scope:

```bash
sn codesearch MyUtil
```

To search one table, add the `--table` flag:

```bash
sn codesearch "new GlideRecord('incident')" --table sys_script_include
```

To search one scope or change the limit, add the `--scope` and `--limit` flags.

Each row is one matching field — `{table, sys_id, name, field, count, lines}` — and `lines` holds
each matching line plus its neighbours, with `match` telling them apart. `table` and `sys_id` feed
straight into `sn table get` or `sn open`. The match is a case-insensitive literal substring over
the fields the instance's Code Search is configured for (31 tables stock), in every scope unless
`--scope` narrows it.

- Results only include records you can read, so a non-admin often gets an empty array.
- `--limit` (default 500, also the instance's stock ceiling) counts records the instance examines,
  not hits. When a result may have been cut short, stderr says which tables to narrow.
- A `--table` that Code Search doesn't cover exits 1 and lists the tables it does; a term
  containing `^` is refused, because the instance would split it into separate query terms. An
  empty term, and an empty result under a `--scope` that does not exist, exit 1 too.
- Without the Code Search application (`sn_codesearch`) the route answers HTTP 400, and the error
  says so.
- `--timeout` defaults to 120s for this command: a search across every table can take a while.

## Application Manager

The [`sn appmanager` commands](reference/appmanager.md) read what the Application Manager
page shows: store apps and plugins that are installed, have an update, or could be
installed. They can also install a plugin.

To list everything installed, apps and plugins:

```bash
sn appmanager list
```

To list store apps with an update available:

```bash
sn appmanager list --updates --kind app
```

To search what is not installed yet:

```bash
sn appmanager search incident --available
```

To show one plugin by its ID, or one store app by its scope or sys_id:

```bash
sn appmanager show com.snc.incident
```

To activate a plugin, use the
[`sn appmanager install` command](reference/appmanager.md#sn-appmanager-install):

```bash
sn appmanager install com.snc.document_management --yes --wait
```

Each list row is `{kind, id, name, scope, version, latest_version, installed, update_available,
vendor, description, sys_id}`, sorted by name. `id` is what `show` takes: the scope for an app,
the plugin id for a plugin.

- Plugin rows have no `version`; `show` reports it.
- `search` is a case-insensitive substring over id, name, scope and description.
- `--limit` and `--offset` cut the sorted rows; stderr says when rows were left out.
- `--updates` reflects the instance's last sync with the store.
- `show` on an id nothing answers to exits 2. An id that is both an app scope and a plugin id
  exits 1 and asks for `--kind`.
- `--output raw` needs `--kind` on `list` and `search`, and prints the instance's unfiltered response.
- `install` takes a plugin id only, needs `--yes` without a terminal, and cannot be undone: an
  activated plugin cannot be deactivated. It runs in the background like the
  [CICD operations](#cicd-operations): `--wait` blocks until it finishes, otherwise poll
  `links.progress.id` with `sn cicd progress`. An already-installed plugin exits 1; an unknown id
  exits 2 without asking the instance to install anything. `--demo-data` loads demo data too.
- Needs `admin`, `sn_appclient.app_client_user`, `sn_appclient.app_client_company_installer` or
  `unified_plugin_read_only`; anyone else gets exit 4.

To check several plugins at once, use `sn doctor --need-plugin`. Store apps are published and installed through the app repository with [`sn cicd app`](#cicd-operations).

## Inspect and connect

To check the selected profile's authentication, identity, latency and build, use the
[`sn ping` command](reference/ping.md):

```bash
sn ping
```

The output is similar to the following:

```json
{"ok":true,"profile":"prod","instance":"acme.service-now.com","username":"admin",
 "identity_source":"sg/impersonation/session","user_sys_id":null,"user_display_name":null,
 "admin":true,"can_impersonate":true,"impersonating":false,"original_user":"admin",
 "latency_ms":134,"build_name":null,"build_tag":null}
```

`ok` is always `true`: a failed ping is a nonzero exit with the error envelope, not `ok:false`.
`username` is **the instance's answer, not the configured one** — `sn ping` asks an endpoint that
names the caller, because echoing the profile back verifies nothing about identity and the two
disagree exactly when the profile is wrong. `identity_source` says which endpoint answered
(`sg/impersonation/session`, `ui/user/current_user`, `sys_user`, or `profile` for the configured
name as a last resort). `admin`, `can_impersonate`, `impersonating` and `original_user` come from
the same probe and are `null` when the endpoint that carries them is absent; `impersonating` is
`true` only when two present, non-blank names differ. `build_name`/`build_tag` need their own
`sys_properties` read and are `null` when it returns nothing — a Zurich PDI carries neither
`glide.buildname` nor `glide.buildtag`, so null there means "the instance doesn't publish it", not
a failure.

To read the caller's user record, roles and groups, use the
[`sn get me` command](reference/get.md#sn-get-me):

```bash
sn get me
```

### `sn doctor`

To check in one round trip whether the account is set up for what you're about to do,
use the [`sn doctor` command](reference/doctor.md) with one `--need-*` flag per
requirement:

```bash
sn doctor \
    --need-role itil,sn_change_write \
    --need-plugin com.snc.change_management \
    --need-property glide.servlet.uri \
    --need-property glide.ui.escape_text=true
```

The output is similar to the following:

```json
{"ok":false,"profile":"prod","instance":"acme.service-now.com","latency_ms":812,
 "user":{"user_name":"beth","sys_id":"USER_SYS_ID"},"admin":false,"build_tag":null,
 "capabilities":{"roles":{"available":true},
                 "plugins":{"available":false,"reason":"snWorkflowStudio.workflowStudio answered null: not readable by this account"},
                 "properties":{"available":false,"reason":"the property getter answered null: not readable by this account"}},
 "checks":[{"kind":"role","name":"itil","status":"pass","exists":true,"basis":"session"},
...
 ]}
```

`sn doctor` reports identity, whether the session is admin, which kinds of check this account can
run, and a `checks` array of `pass` / `fail` / `unavailable`.

- **Exit 0 only when every check passes.** Anything else writes the report to stdout and then
  exits 2 with an error naming the checks that did not pass (no `status_code` — every response
  was a 200). With no `--need-*` flags it checks nothing and exits 0: connectivity, identity and
  capabilities only.
- **`unavailable` is not `pass`.** Plugin and property checks need admin — for anyone else the
  instance answers `null`, which is reported as unavailable, never as "not installed" or "unset".
- **Roles:** an admin session answers *yes* to every role name, real or not, so a role passes
  only if `sys_user_role` says it exists; `basis: "admin"` marks a pass that rests on admin
  rather than a grant. Elevated roles (`security_admin`) fail until elevated.
- **Properties:** `NAME` passes when set, `NAME=VALUE` when equal. Unset and empty read as one
  state (`value: null`); password-type properties are never returned, so they come back
  `unavailable`.
- A namespace missing from the instance's schema turns its checks `unavailable` with the
  instance's own message rather than failing the command.

### `sn get me`

`sn get me` resolves the caller's sys_id and reads that one record — no `javascript:` term on the
wire, so a term the instance cannot evaluate cannot be silently dropped and leave you holding a
stranger's record. On an instance without that endpoint it falls back to the scripted `sys_user`
read and exits 2 if the filter was evidently dropped.

## Acting as another user

To run one command as another user and then end the impersonation, use the
[`sn impersonate` command](reference/impersonate.md). For example, to see why a user
can't read a record:

```bash
sn impersonate USER -- table get incident SYS_ID
```

Replace the following:

- *`USER`*: the user's `user_name`, such as `abel.tuter`, or their `sys_user` sys_id
- *`SYS_ID`*: the record's sys_id

To confirm the switch, run `ping`, which reports `impersonating: true` and you as
`original_user`:

```bash
sn impersonate USER -- ping
```

The server evaluates roles and ACLs as the target, so a record they cannot read comes back empty
or 403 exactly as it would for them. The profile's user needs the admin or impersonator role;
without it the command exits 4 before anything is attempted.

The command after `--` is any `sn` command (a leading `sn` is optional) except the ones that
manage local state or open a session of their own: `init`, `profile`, `watch`, `flow tail`,
`open`, `script`, `xml import`, `cache`, `completion`, `introspect`, and `impersonate` itself. Its stdout, stderr and exit code are its own.
Connection flags (`--profile`, `--proxy`, `--timeout`, TLS) go before `--`, since the session is
opened first; output flags work on either side:

```bash
sn impersonate USER --profile PROFILE --output table \
    -- table list incident --limit 5
```

The impersonation lives on a session private to this one process: minted with the profile's
credentials, then driven by cookie alone (a per-request credential would re-authenticate as you and
undo it), and never written to disk. Your browser and every other `sn` invocation are unaffected.
It ends on every exit — success, a failing command, Ctrl-C (exit 130) — by switching back, logging
the session out, and checking the session is gone. The switch is also verified before the command
runs: the instance answers the impersonate call with success even when it refused it.

## Open a record or list in the web UI

To open a record's form in your default browser, use the
[`sn open` command](reference/open.md). It works with any table, and record references
work too:

```bash
sn open incident SYS_ID
```

Replace *`SYS_ID`* with the record's sys_id.

To open a table's list view, name only the table:

```bash
sn open incident
```

To open a filtered list view, add the `--query` flag:

```bash
sn open incident --query 'active=true^priority=1'
```

To print the URL instead of opening it, add the `--print-url` flag:

```bash
sn open incident SYS_ID --print-url
```

A second argument (or a `table:id` reference) names a record; a bare table
names its list. `--query` filters the list only, so combining it with a record is a
usage error (exit 1). The query is encoded for you — pass it exactly as you would
to `sn table list --query`.

Opening emits `{"opened": true, "url": "..."}` and honors `--output`. `--print-url`
deliberately does not: it writes the bare URL and nothing else, under every
`--output` mode, so the command is directly usable in a shell substitution.

## Raw REST passthrough

To call an endpoint directly using the selected profile, use the
[`sn raw` command](reference/raw.md). The response must be JSON;
`sn raw` keeps its envelope but parses and formats it rather than copying raw bytes:

```bash
sn raw GET /api/now/v2/table/incident \
    -q sysparm_limit=5 \
    -q sysparm_query=active=true
```

To send a body, pass `--data` or `--field`, as on `sn table create`:

```bash
sn raw POST /api/now/table/incident \
    --data '{"short_description":"From sn raw"}'
```

To add request headers, repeat the `--header` (`-H`) flag:

```bash
sn raw GET /api/now/table/incident \
    -H 'X-no-response-body: true' \
    -H 'X-Trace: 1'
```

`PATCH` and `DELETE` take the record's path, as in
`sn raw DELETE /api/now/table/incident/`*`SYS_ID`*.

`sn raw` has no confirmation guard, including for `DELETE`, and takes no `--yes` flag.
`Authorization` must come from the profile, not from `--header`. Body inputs are JSON;
changing `Content-Type` does not change their encoding.

## Background scripts

The [`sn script run` command](reference/script.md#sn-script-run) executes server-side
JavaScript as the profile's user — the CLI's equivalent of *System Definition › Scripts -
Background* — and returns what it printed.
It is arbitrary code execution with that user's privileges (normally admin), so it is
gated like every destructive command: `--yes` is required whenever stdin is not a terminal.

To run an inline script:

```bash
sn script run 'gs.info(new GlideRecord("incident").getRowCount())' --yes
```

To run a script from a file and record the run so that its writes can be undone, pass `@`
and the path with the `--rollback` flag:

```bash
sn script run @cleanup.js --rollback --yes
```

To read the script from stdin, pass `@-`:

```bash
echo 'gs.info(gs.getUserName())' | sn script run @- --yes
```

To run in an application scope with a longer timeout, add the `--scope` and `--timeout`
flags:

```bash
sn script run @job.js --scope SCOPE --timeout 300 --yes
```

Replace *`SCOPE`* with the scope name (such as `x_acme_app`), display name, or sys_id.

The result is one JSON object. The output is similar to the following:

```json
{"ok": true, "scope": "global", "output": ["42"], "messages": [], "error": null,
 "elapsed_ms": 951, "history_id": "HISTORY_SYS_ID", "rollback_context": null}
```

- `output`: Each line the script logged (`gs.info`/`warn`/`error`/`debug`, a source-less
  `gs.log`, and `gs.print` in global), one element per call. Print
  `JSON.stringify(x)` to hand back structured data.
- `messages`: Anything else the platform printed during the run (slow-business-rule
  notices, `gs.log(msg, source)` lines, SQL debug), kept out of `output`.
- `error`: `{type: "compilation"|"execution", message, line, detail}`. A script error is
  still an HTTP 200, so the object above goes to stdout with `ok: false` (output printed
  before the error included) and the command exits 2 with `status_code: 200`.
- `history_id`: The run's `sys_script_execution_history` row.
- `rollback_context`: With `--rollback`, the `sys_rollback_context` that the run's writes
  can be rolled back from (`null` when the script wrote nothing).

`--scope` is resolved before anything runs:
the instance silently runs an unrecognised scope in global. Store application scopes are
refused by the instance even for admin. A user without the role to run background scripts
exits 4. The script runs synchronously, bounded by `--timeout` (default 30s) on this side
and the instance's transaction quota on the other; a client timeout does **not** stop it —
its result still lands in `sys_script_execution_history`.

## Human-readable table output

Most read commands accept the `--output table` flag for columns instead of JSON. It is
for interactive browsing; keep the default JSON for scripts and pipelines, and don't pipe
table output:

```bash
sn table list incident --setlimit 5 --output table
```

The flag works the same on other read commands, such as `sn schema columns`,
`sn aggregate`, and `sn apisearch`.

`--all` refuses it — a table cannot size a column without seeing every row, so buffer with
`--array`:

```bash
sn table list incident --query 'active=true' --all --array --output table
```

## Shell completions

To generate a completion script, use the [`sn completion` command](reference/completion.md).
Supported shells: `bash`, `zsh`, `fish`, `powershell`, `elvish`.

For zsh, write the script to a directory on your `fpath`:

```bash
mkdir -p ~/.zsh/completions && sn completion zsh > ~/.zsh/completions/_sn
```

Then add the following lines to `~/.zshrc` once, and restart your shell:

```zsh
fpath=(~/.zsh/completions $fpath)
autoload -Uz compinit && compinit
```

For bash, which requires the bash-completion package:

```bash
mkdir -p ~/.local/share/bash-completion/completions \
    && sn completion bash > ~/.local/share/bash-completion/completions/sn
```

For fish:

```bash
mkdir -p ~/.config/fish/completions \
    && sn completion fish > ~/.config/fish/completions/sn.fish
```

The `${fpath[1]}` shortcut some tools suggest fails when that directory doesn't exist (common on Apple Silicon Homebrew) — the dir-on-fpath recipe above is portable.

### Dynamic completion: table and column names

`--dynamic` emits a script that asks `sn` itself for candidates on every TAB, so it can also
complete table names (after `sn table list`, `sn gr`, `sn aggregate`, `sn watch`, and so on; CMDB
classes only for `sn cmdb`) and column names (`-f`, `--field`, the field of the last `-q` term,
`--group-by`) from the [offline schema cache](#offline-schema-cache). Build the cache first with
`sn cache refresh`; without one, those positions simply offer nothing. Completion never touches the
network.

Load the script at shell startup rather than saving it to a file, so that it tracks
upgrades. Use `eval`, not `source` with a process substitution, which macOS's stock bash
3.2 cannot do.

For zsh:

```bash
echo 'eval "$(sn completion zsh --dynamic)"' >> ~/.zshrc
```

For bash:

```bash
echo 'eval "$(sn completion bash --dynamic)"' >> ~/.bashrc
```

For fish:

```bash
echo 'sn completion fish --dynamic | source' \
    > ~/.config/fish/completions/sn.fish
```

The script calls back into `sn` with `SN_COMPLETE` set to the shell's name; that variable is what
switches the binary into completion mode, so don't export it yourself.

## Output contract

API data is JSON by default, pretty-printed on a terminal and compact when piped.
`--pretty` and `--compact` override that formatting. Most REST commands unwrap
ServiceNow's `{"result": ...}` envelope; `--output raw` keeps it, and `--output table`
renders columns for interactive reading.

| Command | Default stdout |
|---|---|
| `table list`, schema lists | JSON array; `table list --all` streams JSONL unless `--array` is set |
| `table get/create/update` | One record object |
| `get` | `{table, sys_id, record, variables, journal}`; `--output raw` is unsupported |
| `get NOUN` | One object (`scope`, `updateset`, `property`, `script`, `me`, `instance`), or an array (`mine`, `logs`, a `property` prefix); `last` is shaped like `get` |
| `xml export`, `get script --source` | Text, not JSON: the unload XML / the script source; `--output` is refused |
| `cmdb get` | Object containing `attributes` and relationships |
| Typed `delete` commands | Empty on success |
| `aggregate` | Stats object, or an array of groups with `--group-by` |
| `journal` | Entry array, or a JSON string with `--raw` |
| `variables get/set` | Variable array / verified change report |
| `set scope/updateset` | `{scope, update_set, previous}` |
| `graphql` | Unwrapped `data`; errors exit 2, but partial data is still emitted |
| `decision show/run` | One composed object (see [Decision tables](#decision-tables)); `--output raw` is refused, as for `get` |
| `script run` | `{ok, scope, output, messages, error, elapsed_ms, history_id, rollback_context}`; a script error still prints it (`ok: false`) and exits 2 |
| `gr` | Record array, or `{"count": N}` with `--count`; errors exit 2 without partial data |
| Async CICD operations / `progress` | Progress object; see [CICD operations](#cicd-operations) |
| `apisearch TERM`, `apisearch list` | Summary array; `--output raw` keeps the catalogue response |
| `apisearch spec` | OpenAPI JSON, or YAML text with `--format yaml` |
| `cache tables/columns` | Array of names; `cache refresh/status` return a summary object (`instance`, `path`, `tables`, `columns`, `columns_indexed`, `built_at`) |
| `raw` | Parsed JSON response, with no envelope unwrapping |
| `profile add/use/remove` | JSON result; removing a missing profile returns `removed:false` and exits 0 |
| `scores favorite/unfavorite` | Endpoint response; `unfavorite` supplies `{ok, uuid}` if there is no body |

Some commands deliberately produce other formats: `attachment download` writes file
bytes (or `{path, size}` JSON with `--out`); `open --print-url` writes a bare URL;
`completion` writes a shell script; help and version output are text. `sn init` reports
its result on stderr, and interactive setup prompts can appear on stdout.

`--all --output raw` is unsupported, including with `--array`.
`--all --output table` requires `--array`. Flags such as `open --print-url` and
`apisearch spec --format yaml` select their own format regardless of `--output`.

Errors go to stderr. The output is similar to the following:

```json
{"error":{"message":"MESSAGE","detail":"DETAIL","status_code":403}}
```

Only `message` is guaranteed. Optional keys are `detail`, `status_code`,
`transaction_id`, `sn_error` (the instance's error payload), and `resume_from` (only
on an interrupted `table list --all` stream). `status_code` is absent
when no HTTP status describes the failure, and it can be `200` for a failure reported
inside a successful HTTP response. Branch on the exit code first.

Argument-parsing errors use JSON when stderr is redirected and human-readable text
when stderr is a terminal. Runtime errors use JSON in either case. Warnings, OAuth
login messages, and `-d` diagnostics can also appear on stderr, so the entire stream
is not guaranteed to be one JSON document.

`--timeout` defaults to 30 seconds per HTTP request. Attachment downloads use a
per-read idle timeout for the body. Multi-request commands can take longer overall;
use `--wait-timeout` for CICD polling and the watch-specific duration flags for streams.

## Exit codes

| Code | Meaning |
|---|---|
| 0 | Success |
| 1 | Usage or config error — including a destructive command refused for want of `--yes`, and a config write that could not take the directory lock within 10s |
| 2 | API error (4xx/5xx, non-auth), or a failure the instance reported inside an HTTP 200 |
| 3 | Network / transport error |
| 4 | Auth error — every 401 and every 403 |

Exit 4 is wider than "wrong password": a 403 from an ACL, a field the role cannot write, or an
expired token all land here, and `status_code` is the only thing distinguishing them. There is no
exit 2 with `status_code: 403`. A 403 can reflect an ACL or API access policy, not just a missing role.
Check the error details before refreshing credentials; logging in again does not grant
additional access.

Ctrl-C during an attachment download exits `130`. `sn watch` exits `0` on Ctrl-C,
and a closed stdout pipe also exits `0`; a successful exit therefore does not always
mean every possible record was consumed.

## Parameters

The following Table API flags map to `sysparm_*` parameters. Other commands
support subsets, which the [command reference](reference/README.md) lists per command:

| Flag | Short | Alias | Values |
|---|---|---|---|
| `--query` | `-q` | `--sysparm-query` | Encoded query string |
| `--fields` | `-f` | `--sysparm-fields` | Comma-separated field list |
| `--setlimit` |  | `--limit`, `--setLimit`, `--sysparm-limit`; `--page-size` on `table list` only | Max records returned. Default 1000 on `table`/`change`/`cmdb` list; 100 on `gr`, `change task list`, `attachment list`, `catalog categories`, `catalog items` |
| `--offset` |  | `--sysparm-offset` | Starting offset |
| `--display-value` |  | `--sysparm-display-value` | `true` (default), `false`, `all` |
| `--exclude-reference-link` |  | `--sysparm-exclude-reference-link` | Flag (presence ⇒ true) |
| `--view` |  | `--sysparm-view` | Named UI view |
| `--input-display-value` |  | `--sysparm-input-display-value` | Flag (presence ⇒ true; writes) |
| `--suppress-auto-sys-field` |  | `--sysparm-suppress-auto-sys-field` | Flag (presence ⇒ true; writes) |
| `--suppress-pagination-header` |  | `--sysparm-suppress-pagination-header` | Flag (presence ⇒ true) |
| `--query-category` |  | `--sysparm-query-category` | Index-selection hint (string) |
| `--query-no-domain` |  | `--sysparm-query-no-domain` | Flag (presence ⇒ true) |
| `--no-count` |  | `--sysparm-no-count` | Flag (presence ⇒ true) |
| `--output` |  | (CLI only) | `default` (unwrapped JSON), `raw` (full envelope), or `table` (columnar — interactive only) |

## Debugging

To see each HTTP request's method, URL, and status, add the `-d` flag, which is one of
the [global flags](reference/README.md#global-flags):

```bash
sn -d table list incident
```

Repeat the letter for more detail:

- `-d`: Shows the HTTP method, URL, and status.
- `-dd`: Adds response headers.
- `-ddd`: Adds request and response bodies, with auth headers, cookies, and OAuth tokens
  masked.

To print the version, run `sn -v` (`-V` also works).
