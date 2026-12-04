//! Validation of the `[windows] shell_path` setting.
//!
//! The configured path is used as the default session shell on Windows. It is
//! never searched for on `PATH` and never replaced by a fallback: a value that
//! is relative, missing, or not a bash executable is rejected at config load.

use std::path::Path;
use std::path::PathBuf;

use codex_shell_command::shell_detect::ShellType;
use codex_shell_command::shell_detect::detect_shell_type;

use super::Shell;

/// Reasons a `[windows] shell_path` value cannot be used as the session shell.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum ConfiguredShellError {
    /// The path is not absolute, so its meaning depends on the working directory.
    #[error("windows.shell_path must be an absolute path, got `{}`", path.display())]
    NotAbsolute {
        /// The rejected path exactly as configured.
        path: PathBuf,
    },
    /// The path does not exist or is a directory.
    #[error("windows.shell_path does not name an existing file: `{}`", path.display())]
    NotAFile {
        /// The rejected path exactly as configured.
        path: PathBuf,
    },
    /// The file name does not identify a bash executable.
    #[error(
        "windows.shell_path must name a bash executable (for example bash.exe), found {found} shell at `{}`",
        path.display()
    )]
    NotBash {
        /// The rejected path exactly as configured.
        path: PathBuf,
        /// The detected shell name, or `unknown` when the name is not recognized.
        found: &'static str,
    },
}

/// Resolves the configured Windows shell for the current platform.
///
/// Returns `Ok(None)` when no path is configured or when the platform is not
/// Windows, where the setting has no effect.
///
/// # Errors
///
/// Returns [`ConfiguredShellError`] when the path is set on Windows but is not
/// an absolute path to an existing bash executable.
pub fn resolve_windows_shell(path: Option<&Path>) -> Result<Option<Shell>, ConfiguredShellError> {
    match path {
        Some(path) if cfg!(windows) => shell_from_configured_path(path).map(Some),
        _ => Ok(None),
    }
}

/// Chooses the session's default shell.
///
/// A programmatic `user_shell_override` keeps precedence over the configured
/// `[windows] shell_path`; when neither is set, the platform default is
/// detected with `default_user_shell`, so unset configuration behaves exactly as
/// before.
pub fn select_session_shell(
    user_shell_override: Option<Shell>,
    configured_windows_shell: Option<Shell>,
    default_user_shell: impl FnOnce() -> Shell,
) -> Shell {
    user_shell_override
        .or(configured_windows_shell)
        .unwrap_or_else(default_user_shell)
}

/// Builds a bash [`Shell`] from an explicit absolute executable path.
///
/// Unlike model-provided shell paths, this does not search `PATH` or fall back
/// to another shell.
///
/// # Errors
///
/// Returns [`ConfiguredShellError::NotAbsolute`] for relative paths,
/// [`ConfiguredShellError::NotAFile`] for missing paths or directories, and
/// [`ConfiguredShellError::NotBash`] when the name is not bash.
pub fn shell_from_configured_path(path: &Path) -> Result<Shell, ConfiguredShellError> {
    if !path.is_absolute() {
        return Err(ConfiguredShellError::NotAbsolute {
            path: path.to_path_buf(),
        });
    }
    if !path.is_file() {
        return Err(ConfiguredShellError::NotAFile {
            path: path.to_path_buf(),
        });
    }
    match detect_shell_type(path) {
        Some(ShellType::Bash) => Ok(Shell {
            shell_type: ShellType::Bash,
            shell_path: path.to_path_buf(),
        }),
        other => Err(ConfiguredShellError::NotBash {
            path: path.to_path_buf(),
            found: other.map_or("unknown", ShellType::name),
        }),
    }
}

#[cfg(test)]
#[path = "configured_tests.rs"]
mod tests;
