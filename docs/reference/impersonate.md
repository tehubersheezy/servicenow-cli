<!-- Generated from the command tree by tests/docs_reference.rs. Do not edit:
     regenerate with `UPDATE_DOCS_REFERENCE=1 cargo test --test docs_reference`. -->

# sn impersonate

Run one sn command as another user, then end the impersonation.

```text
sn impersonate USER [GLOBAL_FLAG ...] -- COMMAND ...
```

**Arguments**

- `USER`: The user to act as: a `user_name` (`abel.tuter`) or a `sys_user` sys_id. The profile's user needs the admin or impersonator role.
- `COMMAND`: The sn command to run as that user, after `--` (`-- table list incident`; a leading `sn` is accepted). Connection options (`--profile`, `--proxy`, `--timeout`, TLS) go before `--` — the session is opened before the command runs; output options work on either side. Its stdout, stderr and exit code are the command's own. The impersonation ends when it finishes, fails, or is interrupted.

Every command also takes the [global flags](README.md#global-flags). The synopsis notation is explained under [Syntax notation](README.md#syntax-notation).
