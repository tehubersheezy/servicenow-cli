<!-- Generated from the command tree by tests/docs_reference.rs. Do not edit:
     regenerate with `UPDATE_DOCS_REFERENCE=1 cargo test --test docs_reference`. -->

# sn completion

Generate a shell completion script.

`--dynamic` adds table and column names from `sn cache`.

```text
sn completion SHELL [--dynamic] [GLOBAL_FLAG ...]
```

**Arguments**

- `SHELL`: Shell to generate completions for. Values: `bash`, `zsh`, `fish`, `powershell`, `elvish`.

**Flags**

- `--dynamic`: Emit a script that asks `sn` for candidates on every TAB, completing table and column names from the schema cache (`sn cache refresh`) as well as commands and flags. Load it at shell startup rather than saving it, e.g. `eval "$(sn completion zsh --dynamic)"` in ~/.zshrc, so it tracks upgrades.

Every command also takes the [global flags](README.md#global-flags). The synopsis notation is explained under [Syntax notation](README.md#syntax-notation).
