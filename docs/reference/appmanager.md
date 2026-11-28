<!-- Generated from the command tree by tests/docs_reference.rs. Do not edit:
     regenerate with `UPDATE_DOCS_REFERENCE=1 cargo test --test docs_reference`. -->

# sn appmanager

Application Manager: find and show store apps and plugins, install a plugin.

Covers installed, updatable and available ones (`sn appmanager list`, `sn appmanager search <TERM>`, `sn appmanager show <ID>`, `sn appmanager install <PLUGIN_ID>`). The app repository is `sn cicd app`.

**Commands**

- [`sn appmanager list`](#sn-appmanager-list): List store apps and plugins: installed ones by default, or those with an update (--updates) or not yet installed (--available).
- [`sn appmanager search`](#sn-appmanager-search): Find apps and plugins by substring across id, name, scope and description.
- [`sn appmanager show`](#sn-appmanager-show): One app or plugin: version, whether it is installed, whether an update is available, dependencies.
- [`sn appmanager install`](#sn-appmanager-install): Install (activate) a plugin by its plugin id. Cannot be undone: an activated plugin cannot be deactivated.

## sn appmanager list

List store apps and plugins: installed ones by default, or those with an update (--updates) or not yet installed (--available).

One row per app or plugin, sorted by name. `id` is what `sn appmanager show` takes: the scope for an app, the plugin id for a plugin. Plugin rows carry no version; `sn appmanager show` reports it. `--output raw` prints the instance's own response for one `--kind`.

```text
sn appmanager list [--updates | --available] [--kind KIND] [--limit N] \
    [--offset N] [GLOBAL_FLAG ...]
```

**Flags**

- `--updates`: Only installed apps and plugins that have an update available, as of the instance's last sync with the store. Can't be combined with `--available`.
- `--available`: What is not installed yet instead of what is. Can't be combined with `--updates`.
- `--kind KIND`, `-k`: Only store apps or only plugins. Default: both.

  - `app`: Store applications (scoped apps from the ServiceNow Store).
  - `plugin`: Platform plugins.
- `--limit N`, `-l`: Maximum rows to print. Default: all of them. A cut is reported on stderr.
- `--offset N`: Rows to skip before the first one printed. Default: `0`.

## sn appmanager search

Find apps and plugins by substring across id, name, scope and description.

Same rows and flags as `sn appmanager list`. `--output raw` prints the unfiltered response instead, as `sn appmanager list` does.

```text
sn appmanager search TERM [--updates | --available] [--kind KIND] [--limit N] \
    [--offset N] [GLOBAL_FLAG ...]
```

**Arguments**

- `TERM`: Case-insensitive substring, matched against id, name, scope and description.

**Flags**

- `--updates`: Only installed apps and plugins that have an update available, as of the instance's last sync with the store. Can't be combined with `--available`.
- `--available`: What is not installed yet instead of what is. Can't be combined with `--updates`.
- `--kind KIND`, `-k`: Only store apps or only plugins. Default: both.

  - `app`: Store applications (scoped apps from the ServiceNow Store).
  - `plugin`: Platform plugins.
- `--limit N`, `-l`: Maximum rows to print. Default: all of them. A cut is reported on stderr.
- `--offset N`: Rows to skip before the first one printed. Default: `0`.

## sn appmanager show

One app or plugin: version, whether it is installed, whether an update is available, dependencies.

An id nothing answers to is an error (exit 2), not `installed: false`.

```text
sn appmanager show ID [--kind KIND] [GLOBAL_FLAG ...]
```

**Arguments**

- `ID`: The `id` `sn appmanager list` prints: an app's scope (`sn_flow_designer`) or a plugin id (`com.snc.incident`). An app's sys_id works too.

**Flags**

- `--kind KIND`, `-k`: Look only among store apps or only among plugins. Needed only when an id answers to both.

  - `app`: Store applications (scoped apps from the ServiceNow Store).
  - `plugin`: Platform plugins.

## sn appmanager install

Install (activate) a plugin by its plugin id. Cannot be undone: an activated plugin cannot be deactivated.

Runs in the background on the instance; `--wait` blocks until it finishes, otherwise poll `links.progress.id` with `sn cicd progress`. Store apps are installed with `sn cicd app install`.

```text
sn appmanager install PLUGIN_ID [--demo-data] [--yes] [--wait] \
    [--wait-timeout SECS] [GLOBAL_FLAG ...]
```

**Arguments**

- `PLUGIN_ID`: The plugin id, as `sn appmanager list --available --kind plugin` prints it (e.g. `com.snc.document_management`).

**Flags**

- `--demo-data`: Also load the plugin's demo data.
- `--yes`, `-y`: Skip confirmation prompt (required for non-interactive use).
- `--wait`: Block until the operation completes (polls progress API).
- `--wait-timeout SECS`: Give up on --wait after this many seconds (exit 3). Default: no limit.

Every command also takes the [global flags](README.md#global-flags). The synopsis notation is explained under [Syntax notation](README.md#syntax-notation).
