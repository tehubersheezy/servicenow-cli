<!-- Generated from the command tree by tests/docs_reference.rs. Do not edit:
     regenerate with `UPDATE_DOCS_REFERENCE=1 cargo test --test docs_reference`. -->

# sn cicd

CI/CD API: app repository, update sets, ATF runs and async job progress.

**Commands**

- [`sn cicd app`](#sn-cicd-app): App repository operations (install, publish, rollback).
- [`sn cicd updateset`](#sn-cicd-updateset): Update Set lifecycle operations.
- [`sn cicd atf`](#sn-cicd-atf): Automated Test Framework operations.
- [`sn cicd progress`](#sn-cicd-progress): Get pipeline/deployment progress by ID.

## sn cicd app

App repository operations (install, publish, rollback).

**Commands**

- [`sn cicd app install`](#sn-cicd-app-install): Install an application from the app repository.
- [`sn cicd app publish`](#sn-cicd-app-publish): Publish an application to the app repository.
- [`sn cicd app rollback`](#sn-cicd-app-rollback): Roll back an application to a previous version.

## sn cicd app install

Install an application from the app repository.

```text
sn cicd app install [--sys-id SYS_ID] [--scope SCOPE] [--version VERSION] \
    [--auto-upgrade-base-app] [--base-app-version BASE_APP_VERSION] [--wait] \
    [--wait-timeout SECS] [GLOBAL_FLAG ...]
```

At least one of `--sys-id`, `--scope` is required.

**Flags**

- `--sys-id SYS_ID`: sys_id of the application.
- `--scope SCOPE`: Application scope (e.g. `x_acme_myapp`).
- `--version VERSION`: Version to install.
- `--auto-upgrade-base-app`: Automatically upgrade the base application if needed.
- `--base-app-version BASE_APP_VERSION`: Version of the base application to use.
- `--wait`: Block until the operation completes (polls progress API).
- `--wait-timeout SECS`: Give up on --wait after this many seconds (exit 3). Default: no limit.

## sn cicd app publish

Publish an application to the app repository.

```text
sn cicd app publish [--sys-id SYS_ID] [--scope SCOPE] [--version VERSION] \
    [--dev-notes DEV_NOTES] [--wait] [--wait-timeout SECS] [GLOBAL_FLAG ...]
```

At least one of `--sys-id`, `--scope` is required.

**Flags**

- `--sys-id SYS_ID`: sys_id of the application.
- `--scope SCOPE`: Application scope (e.g. `x_acme_myapp`).
- `--version VERSION`: Version to publish.
- `--dev-notes DEV_NOTES`: Developer notes for this publish.
- `--wait`: Block until the operation completes (polls progress API).
- `--wait-timeout SECS`: Give up on --wait after this many seconds (exit 3). Default: no limit.

## sn cicd app rollback

Roll back an application to a previous version.

```text
sn cicd app rollback [--sys-id SYS_ID] [--scope SCOPE] --version VERSION \
    [--yes] [--wait] [--wait-timeout SECS] [GLOBAL_FLAG ...]
```

**Flags**

- `--sys-id SYS_ID`: sys_id of the application.
- `--scope SCOPE`: Application scope (e.g. `x_acme_myapp`).
- `--version VERSION`: Version to roll back to (required).
- `--yes`, `-y`: Skip confirmation prompt (required for non-interactive use).
- `--wait`: Block until the operation completes (polls progress API).
- `--wait-timeout SECS`: Give up on --wait after this many seconds (exit 3). Default: no limit.

## sn cicd updateset

Update Set lifecycle operations.

**Commands**

- [`sn cicd updateset create`](#sn-cicd-updateset-create): Create a new Update Set.
- [`sn cicd updateset retrieve`](#sn-cicd-updateset-retrieve): Retrieve a remote Update Set into this instance.
- [`sn cicd updateset preview`](#sn-cicd-updateset-preview): Preview a retrieved remote Update Set.
- [`sn cicd updateset commit`](#sn-cicd-updateset-commit): Commit a previewed remote Update Set.
- [`sn cicd updateset commit-multiple`](#sn-cicd-updateset-commit-multiple): Commit multiple remote Update Sets at once.
- [`sn cicd updateset back-out`](#sn-cicd-updateset-back-out): Back out (undo) an applied Update Set.

## sn cicd updateset create

Create a new Update Set.

```text
sn cicd updateset create --name NAME [--description DESCRIPTION] \
    [--sys-id SYS_ID] [--scope SCOPE] [GLOBAL_FLAG ...]
```

**Flags**

- `--name NAME`: Name for the new Update Set (required). Maps to the API's `update_set_name` query parameter. Also spelled `--update-set-name`.
- `--description DESCRIPTION`: Optional description.
- `--sys-id SYS_ID`: sys_id to assign to the new Update Set.
- `--scope SCOPE`: Application scope.

## sn cicd updateset retrieve

Retrieve a remote Update Set into this instance.

```text
sn cicd updateset retrieve --update-set-id UPDATE_SET_ID \
    [--update-source-id UPDATE_SOURCE_ID] \
    [--update-source-instance-id UPDATE_SOURCE_INSTANCE_ID] [--auto-preview] \
    [--cleanup-retrieved] [--wait] [--wait-timeout SECS] [GLOBAL_FLAG ...]
```

**Flags**

- `--update-set-id UPDATE_SET_ID`: sys_id of the Update Set to retrieve (required).
- `--update-source-id UPDATE_SOURCE_ID`: sys_id of the source's Remote Instance record (sys_update_set_source).
- `--update-source-instance-id UPDATE_SOURCE_INSTANCE_ID`: Instance ID of the source's Remote Instance (sys_update_set_source).
- `--auto-preview`: Automatically preview after retrieval.
- `--cleanup-retrieved`: Clean up retrieved set after preview/commit.
- `--wait`: Block until the operation completes (polls progress API).
- `--wait-timeout SECS`: Give up on --wait after this many seconds (exit 3). Default: no limit.

## sn cicd updateset preview

Preview a retrieved remote Update Set.

```text
sn cicd updateset preview REMOTE_UPDATE_SET_ID [--wait] [--wait-timeout SECS] \
    [GLOBAL_FLAG ...]
```

**Arguments**

- `REMOTE_UPDATE_SET_ID`: Remote Update Set sys_id.

**Flags**

- `--wait`: Block until the operation completes (polls progress API).
- `--wait-timeout SECS`: Give up on --wait after this many seconds (exit 3). Default: no limit.

## sn cicd updateset commit

Commit a previewed remote Update Set.

```text
sn cicd updateset commit REMOTE_UPDATE_SET_ID [--wait] [--wait-timeout SECS] \
    [GLOBAL_FLAG ...]
```

**Arguments**

- `REMOTE_UPDATE_SET_ID`: Remote Update Set sys_id.

**Flags**

- `--wait`: Block until the operation completes (polls progress API).
- `--wait-timeout SECS`: Give up on --wait after this many seconds (exit 3). Default: no limit.

## sn cicd updateset commit-multiple

Commit multiple remote Update Sets at once.

```text
sn cicd updateset commit-multiple --ids IDS [--wait] [--wait-timeout SECS] \
    [GLOBAL_FLAG ...]
```

**Flags**

- `--ids IDS`: Comma-separated list of remote Update Set sys_ids.
- `--wait`: Block until the operation completes (polls progress API).
- `--wait-timeout SECS`: Give up on --wait after this many seconds (exit 3). Default: no limit.

## sn cicd updateset back-out

Back out (undo) an applied Update Set.

```text
sn cicd updateset back-out --update-set-id UPDATE_SET_ID [--rollback-installs] \
    [--yes] [--wait] [--wait-timeout SECS] [GLOBAL_FLAG ...]
```

**Flags**

- `--update-set-id UPDATE_SET_ID`: sys_id of the Update Set to back out (required).
- `--rollback-installs`: Also roll back any application installs included in the set.
- `--yes`, `-y`: Skip confirmation prompt (required for non-interactive use).
- `--wait`: Block until the operation completes (polls progress API).
- `--wait-timeout SECS`: Give up on --wait after this many seconds (exit 3). Default: no limit.

## sn cicd atf

Automated Test Framework operations.

**Commands**

- [`sn cicd atf run`](#sn-cicd-atf-run): Run an ATF test suite.
- [`sn cicd atf results`](#sn-cicd-atf-results): Get results for an ATF test suite run.

## sn cicd atf run

Run an ATF test suite.

```text
sn cicd atf run [--suite-id SUITE_ID] [--suite-name SUITE_NAME] \
    [--browser-name BROWSER_NAME] [--browser-version BROWSER_VERSION] \
    [--os-name OS_NAME] [--os-version OS_VERSION] [--run-in-cloud] \
    [--performance-run] [--wait] [--wait-timeout SECS] [GLOBAL_FLAG ...]
```

At least one of `--suite-id`, `--suite-name` is required.

**Flags**

- `--suite-id SUITE_ID`: sys_id of the test suite.
- `--suite-name SUITE_NAME`: Name of the test suite.
- `--browser-name BROWSER_NAME`: Browser name (e.g. `chrome`).
- `--browser-version BROWSER_VERSION`: Browser version.
- `--os-name OS_NAME`: OS name.
- `--os-version OS_VERSION`: OS version.
- `--run-in-cloud`: Run tests in cloud browser.
- `--performance-run`: Record performance metrics during the run.
- `--wait`: Block until the operation completes (polls progress API).
- `--wait-timeout SECS`: Give up on --wait after this many seconds (exit 3). Default: no limit.

## sn cicd atf results

Get results for an ATF test suite run.

```text
sn cicd atf results RESULT_ID [GLOBAL_FLAG ...]
```

**Arguments**

- `RESULT_ID`: Test suite result sys_id.

## sn cicd progress

Get pipeline/deployment progress by ID.

```text
sn cicd progress PROGRESS_ID [GLOBAL_FLAG ...]
```

**Arguments**

- `PROGRESS_ID`: Progress ID returned by app/updateset/atf operations.

Every command also takes the [global flags](README.md#global-flags). The synopsis notation is explained under [Syntax notation](README.md#syntax-notation).
