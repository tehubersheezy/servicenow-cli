<!-- Generated from the command tree by tests/docs_reference.rs. Do not edit:
     regenerate with `UPDATE_DOCS_REFERENCE=1 cargo test --test docs_reference`. -->

# sn doctor

Preflight the instance: who you are, plus role, plugin and property checks.

One round trip: who you are, whether you are admin, and pass/fail checks for required roles, plugins and properties.

```text
sn doctor [--need-role ROLE ...] [--need-plugin PLUGIN_ID ...] \
    [--need-property NAME[=VALUE] ...] [GLOBAL_FLAG ...]
```

**Flags**

- `--need-role ROLE`: Role the session must hold (repeatable or comma-separated). Checked against sys_user_role, so an admin session does not pass a name that is not a role.
- `--need-plugin PLUGIN_ID`: Plugin that must be installed and active, by plugin id (repeatable or comma-separated), e.g. com.snc.change_management.
- `--need-property NAME[=VALUE]`: System property that must be set (NAME) or equal a value (NAME=VALUE). Repeatable. Unset and empty read the same.

Every command also takes the [global flags](README.md#global-flags). The synopsis notation is explained under [Syntax notation](README.md#syntax-notation).
