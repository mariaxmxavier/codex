#![cfg(test)]

use crate::types::WindowsToml;
use pretty_assertions::assert_eq;
use std::path::PathBuf;

#[test]
fn windows_shell_path_parses_from_windows_table() -> anyhow::Result<()> {
    let windows: WindowsToml = toml::from_str(r#"shell_path = 'C:\Tools\sill\bash.exe'"#)?;

    assert_eq!(
        windows.shell_path,
        Some(PathBuf::from(r"C:\Tools\sill\bash.exe"))
    );
    Ok(())
}

#[test]
fn windows_shell_path_defaults_to_unset() -> anyhow::Result<()> {
    let windows: WindowsToml = toml::from_str("")?;

    assert_eq!(windows.shell_path, None);
    Ok(())
}

#[test]
fn windows_shell_path_round_trips_through_toml() -> anyhow::Result<()> {
    let windows = WindowsToml {
        shell_path: Some(PathBuf::from("/opt/sill/bash.exe")),
        ..Default::default()
    };

    let encoded = toml::to_string(&windows)?;
    let decoded: WindowsToml = toml::from_str(&encoded)?;

    assert_eq!(decoded, windows);
    Ok(())
}
