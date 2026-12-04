//! Config-load tests for `[windows] shell_path`.

use super::Config;
use super::ConfigOverrides;
use crate::shell::ShellType;
use codex_config::config_toml::ConfigToml;
use core_test_support::TempDirExt;
use pretty_assertions::assert_eq;
use std::path::Path;
use tempfile::TempDir;

fn config_with_shell_path(path: &Path) -> anyhow::Result<ConfigToml> {
    let mut windows = toml::Table::new();
    windows.insert(
        "shell_path".to_string(),
        toml::Value::String(path.to_string_lossy().into_owned()),
    );
    let mut root = toml::Table::new();
    root.insert("windows".to_string(), toml::Value::Table(windows));
    Ok(toml::Value::Table(root).try_into()?)
}

async fn load(cfg: ConfigToml, codex_home: &TempDir) -> std::io::Result<Config> {
    Config::load_from_base_config_with_overrides(cfg, ConfigOverrides::default(), codex_home.abs())
        .await
}

/// Loads `path` as `[windows] shell_path` and returns the load error on Windows.
///
/// On other platforms the setting is ignored, so loading must succeed with no
/// configured shell; the function then returns `None`.
async fn load_error_for(path: &Path) -> anyhow::Result<Option<std::io::Error>> {
    let codex_home = TempDir::new()?;
    let result = load(config_with_shell_path(path)?, &codex_home).await;
    if cfg!(windows) {
        Ok(Some(
            result.expect_err("invalid shell_path must fail on Windows"),
        ))
    } else {
        assert_eq!(result?.windows_shell, None);
        Ok(None)
    }
}

fn assert_invalid_input(err: &std::io::Error, path: &Path, reason: &str) {
    assert_eq!(err.kind(), std::io::ErrorKind::InvalidInput);
    let message = err.to_string();
    assert!(
        message.contains(&path.display().to_string()),
        "error must name the path: {message}"
    );
    assert!(
        message.contains(reason),
        "error must give the reason: {message}"
    );
}

#[tokio::test]
async fn unset_shell_path_leaves_windows_shell_unset() -> anyhow::Result<()> {
    let codex_home = TempDir::new()?;

    let config = load(ConfigToml::default(), &codex_home).await?;

    assert_eq!(config.windows_shell, None);
    Ok(())
}

#[tokio::test]
async fn existing_bash_exe_is_loaded_on_windows() -> anyhow::Result<()> {
    let codex_home = TempDir::new()?;
    let shell_dir = TempDir::new()?;
    let bash = shell_dir.path().join("bash.exe");
    std::fs::write(&bash, b"")?;

    let config = load(config_with_shell_path(&bash)?, &codex_home).await?;

    if cfg!(windows) {
        let shell = config.windows_shell.expect("configured shell");
        assert_eq!(shell.shell_type, ShellType::Bash);
        assert_eq!(shell.shell_path, bash);
    } else {
        assert_eq!(config.windows_shell, None);
    }
    Ok(())
}

#[tokio::test]
async fn missing_shell_path_fails_to_load() -> anyhow::Result<()> {
    let shell_dir = TempDir::new()?;
    let missing = shell_dir.path().join("bash.exe");

    if let Some(err) = load_error_for(&missing).await? {
        assert_invalid_input(&err, &missing, "does not name an existing file");
    }
    Ok(())
}

#[tokio::test]
async fn relative_shell_path_fails_to_load() -> anyhow::Result<()> {
    let relative = Path::new(r"sill\bash.exe");

    if let Some(err) = load_error_for(relative).await? {
        assert_invalid_input(&err, relative, "must be an absolute path");
    }
    Ok(())
}

#[tokio::test]
async fn directory_shell_path_fails_to_load() -> anyhow::Result<()> {
    let shell_dir = TempDir::new()?;
    let directory = shell_dir.path().join("bash.exe");
    std::fs::create_dir(&directory)?;

    if let Some(err) = load_error_for(&directory).await? {
        assert_invalid_input(&err, &directory, "does not name an existing file");
    }
    Ok(())
}

#[tokio::test]
async fn powershell_shell_path_fails_to_load() -> anyhow::Result<()> {
    let shell_dir = TempDir::new()?;
    let pwsh = shell_dir.path().join("pwsh.exe");
    std::fs::write(&pwsh, b"")?;

    if let Some(err) = load_error_for(&pwsh).await? {
        assert_invalid_input(&err, &pwsh, "found powershell shell");
    }
    Ok(())
}

#[tokio::test]
async fn unknown_shell_name_fails_to_load() -> anyhow::Result<()> {
    let shell_dir = TempDir::new()?;
    let unknown = shell_dir.path().join("winuxsh.exe");
    std::fs::write(&unknown, b"")?;

    if let Some(err) = load_error_for(&unknown).await? {
        assert_invalid_input(&err, &unknown, "found unknown shell");
    }
    Ok(())
}
