<!-- Generated from the command tree by tests/docs_reference.rs. Do not edit:
     regenerate with `UPDATE_DOCS_REFERENCE=1 cargo test --test docs_reference`. -->

# sn set

Switch the application scope or update set. Verified by re-read.

Changes the session context: the application scope or update set the caller's tracked writes are captured under (`sn set scope x_app`, `sn set updateset "My fixes"`).

**Commands**

- [`sn set scope`](#sn-set-scope): Switch the current application scope (by scope name, display name, or sys_id) and stage that scope's update set; verified by re-read.
- [`sn set updateset`](#sn-set-updateset): Switch the current update set (by name or sys_id; must be in progress and in the current scope); verified by re-read.

## sn set scope

Switch the current application scope (by scope name, display name, or sys_id) and stage that scope's update set; verified by re-read.

```text
sn set scope TARGET [GLOBAL_FLAG ...]
```

**Arguments**

- `TARGET`: The scope or update set to switch to: name or sys_id.

## sn set updateset

Switch the current update set (by name or sys_id; must be in progress and in the current scope); verified by re-read.

```text
sn set updateset TARGET [GLOBAL_FLAG ...]
```

**Arguments**

- `TARGET`: The scope or update set to switch to: name or sys_id.

Every command also takes the [global flags](README.md#global-flags). The synopsis notation is explained under [Syntax notation](README.md#syntax-notation).
