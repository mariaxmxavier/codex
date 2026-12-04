# Configuration

For basic configuration instructions, see [this documentation](https://developers.openai.com/codex/config-basic).

For advanced configuration instructions, see [this documentation](https://developers.openai.com/codex/config-advanced).

For a full configuration reference, see [this documentation](https://developers.openai.com/codex/config-reference).

## Lifecycle hooks

Admins can set top-level `allow_managed_hooks_only = true` in
`requirements.toml` to ignore user, project, and session hook configs while
still allowing managed hooks from requirements and managed config layers. This
setting is only supported in `requirements.toml`; putting it in `config.toml`
does not enable managed-hooks-only mode.

## Windows session shell

On Windows, Codex uses PowerShell as the default session shell. To run commands
through a bash executable instead, set an absolute path in `config.toml`:

```toml
[windows]
shell_path = 'C:\Tools\sill\bash.exe'
```

Codex validates the value when it loads the configuration:

- The path must be absolute and must name an existing file.
- The file name must identify a bash executable, such as `bash.exe`.
- Codex does not search `PATH` for it and never falls back to another shell.
  An invalid value stops configuration loading with an error that names the path.

When `shell_path` is unset, Windows behavior is unchanged. The setting has no
effect on other platforms. When a bash session is active, Codex omits the
PowerShell-specific guidance from the `exec_command` tool description. The
`user_shell_override` setting used by embedding programs still takes precedence.
