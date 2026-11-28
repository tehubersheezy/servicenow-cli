<!-- Generated from the command tree by tests/docs_reference.rs. Do not edit:
     regenerate with `UPDATE_DOCS_REFERENCE=1 cargo test --test docs_reference`. -->

# sn apisearch

Find REST endpoints on the instance by substring; `list` its APIs, print a `spec`.

`sn apisearch <TERM>` matches API names, routes and descriptions and prints one row per endpoint, carrying namespace, API name, version, method and route — enough to call it with `sn raw`. `--output raw` prints the unfiltered catalogue instead, as `sn apisearch list` does. `sn apisearch spec` prints one API's OpenAPI spec.

```text
sn apisearch TERM [--namespace NAMESPACE] [--method METHOD] [GLOBAL_FLAG ...]
```

**Arguments**

- `TERM`: Case-insensitive substring, matched against namespace, API name, endpoint route and both descriptions.

  `list` and `spec` name subcommands; to search for either word, put it after `--` (`sn apisearch -- list`).

**Flags**

- `--namespace NAMESPACE`, `-n`: Restrict the search to one namespace, which also makes it fetch only that namespace. Unknown names are an error.
- `--method METHOD`, `-m`: Only endpoints served by this HTTP method (e.g. `GET`). Case-insensitive.

**Commands**

- [`sn apisearch list`](#sn-apisearch-list): Summarize the instance's REST APIs: every namespace with counts, or one namespace's APIs.
- [`sn apisearch spec`](#sn-apisearch-spec): Print one API's OpenAPI 3 specification.

## sn apisearch list

Summarize the instance's REST APIs: every namespace with counts, or one namespace's APIs.

`--output raw` prints the catalogue endpoint's own response instead of the summary — several hundred kilobytes, for piping to jq.

```text
sn apisearch list [--namespace NAMESPACE] [GLOBAL_FLAG ...]
```

**Flags**

- `--namespace NAMESPACE`, `-n`: List the APIs inside one namespace (e.g. `now`) instead of summarizing every namespace.

## sn apisearch spec

Print one API's OpenAPI 3 specification.

```text
sn apisearch spec NAME [--namespace NAMESPACE] [--version VERSION] \
    [--format FORMAT] [GLOBAL_FLAG ...]
```

**Arguments**

- `NAME`: API name as `sn apisearch list` reports it (e.g. `Table API`). Case-insensitive; a unique substring is enough.

**Flags**

- `--namespace NAMESPACE`, `-n`: Namespace owning the API (e.g. `now`). Narrows the same name matching to one namespace, and fetches only it.
- `--version VERSION`: API version to export (e.g. `v2`). Defaults to whatever the instance calls latest.
- `--format FORMAT`: Serialization of the spec. `yaml` is written verbatim and ignores --pretty/--compact/--output. Values: `json`, `yaml`. Default: `json`.

Every command also takes the [global flags](README.md#global-flags). The synopsis notation is explained under [Syntax notation](README.md#syntax-notation).
