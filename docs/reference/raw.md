<!-- Generated from the command tree by tests/docs_reference.rs. Do not edit:
     regenerate with `UPDATE_DOCS_REFERENCE=1 cargo test --test docs_reference`. -->

# sn raw

Generic REST passthrough for unmodeled endpoints (`sn raw <METHOD> <PATH>`).

```text
sn raw METHOD PATH [--query QUERY ...] [--header NAME: VALUE ...] \
    [--data DATA | --field FIELD ...] [GLOBAL_FLAG ...]
```

**Arguments**

- `METHOD`: HTTP method (GET, POST, PUT, PATCH, DELETE). Case-insensitive.
- `PATH`: Path on the instance, e.g. `/api/now/table/incident` or `/api/now/v2/table/incident/abc123`.

**Flags**

- `--query QUERY`, `-q`: Repeatable query parameter as `key=value` (e.g. `--query sysparm_limit=5`).
- `--header NAME: VALUE`, `-H`: Repeatable request header as `Name: Value` (e.g. `-H 'X-no-response-body: true'`). Overrides the header the client would otherwise send, `Content-Type` included; repeating a name sends it twice. `Authorization` is rejected — identity comes from the profile. Format is still JSON both ways: a non-JSON response fails to parse, and `--data`/`--field` always serialize JSON, so `Accept`/`Content-Type` cannot select another encoding.
- `--data DATA`, `-D`: Request body source: inline JSON, @file (path), or @- (stdin). Required for POST/PUT/PATCH if --field is not given. Can't be combined with `--field`.
- `--field FIELD`, `-F`: Repeatable name=value. Use name=@file for value from file. Mutually exclusive with --data. Can't be combined with `--data`.

```text
BODY INPUT:
  --data '<inline JSON>'             inline JSON object
  --data @body.json                  read body from a file (multi-line safe)
  --data @-                          read body from stdin (e.g. piped from jq)
  --field name=value                 set one field
  --field description=@notes.md      read one field's value from a file
```

Every command also takes the [global flags](README.md#global-flags). The synopsis notation is explained under [Syntax notation](README.md#syntax-notation).
