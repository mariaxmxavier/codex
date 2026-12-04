use super::*;
use pretty_assertions::assert_eq;
use tempfile::TempDir;

fn touch(dir: &TempDir, name: &str) -> PathBuf {
    let path = dir.path().join(name);
    std::fs::write(&path, b"#!/bin/sh\n").expect("write fake shell");
    path
}

#[test]
fn accepts_absolute_existing_bash_file() {
    let dir = TempDir::new().expect("tempdir");
    let path = touch(&dir, "bash");

    let shell = shell_from_configured_path(&path).expect("bash accepted");

    assert_eq!(shell.name(), "bash");
    assert_eq!(shell.shell_path, path);
}

#[test]
fn accepts_bash_exe_name() {
    let dir = TempDir::new().expect("tempdir");
    let path = touch(&dir, "bash.exe");

    let shell = shell_from_configured_path(&path).expect("bash.exe accepted");

    assert_eq!(shell.shell_type, ShellType::Bash);
}

#[test]
fn rejects_relative_path() {
    let err = shell_from_configured_path(Path::new("bash.exe")).expect_err("relative rejected");

    assert_eq!(
        err,
        ConfiguredShellError::NotAbsolute {
            path: PathBuf::from("bash.exe"),
        }
    );
}

#[test]
fn rejects_missing_file() {
    let dir = TempDir::new().expect("tempdir");
    let path = dir.path().join("bash.exe");

    let err = shell_from_configured_path(&path).expect_err("missing rejected");

    assert_eq!(err, ConfiguredShellError::NotAFile { path });
}

#[test]
fn rejects_directory_named_bash() {
    let dir = TempDir::new().expect("tempdir");
    let path = dir.path().join("bash.exe");
    std::fs::create_dir(&path).expect("create dir");

    let err = shell_from_configured_path(&path).expect_err("directory rejected");

    assert_eq!(err, ConfiguredShellError::NotAFile { path });
}

#[test]
fn rejects_powershell_executable() {
    let dir = TempDir::new().expect("tempdir");
    let path = touch(&dir, "pwsh.exe");

    let err = shell_from_configured_path(&path).expect_err("pwsh rejected");

    assert_eq!(
        err,
        ConfiguredShellError::NotBash {
            path,
            found: "powershell",
        }
    );
}

#[test]
fn rejects_unknown_executable_name() {
    let dir = TempDir::new().expect("tempdir");
    let path = touch(&dir, "winuxsh.exe");

    let err = shell_from_configured_path(&path).expect_err("unknown rejected");

    assert_eq!(
        err,
        ConfiguredShellError::NotBash {
            path,
            found: "unknown",
        }
    );
}

#[test]
fn unset_path_resolves_to_none() {
    assert_eq!(resolve_windows_shell(None), Ok(None));
}

#[test]
fn configured_path_error_is_reported_on_windows_only() {
    let missing = PathBuf::from(if cfg!(windows) {
        r"C:\definitely\missing\bash.exe"
    } else {
        "/definitely/missing/bash"
    });

    let result = resolve_windows_shell(Some(&missing));

    if cfg!(windows) {
        assert!(matches!(result, Err(ConfiguredShellError::NotAFile { .. })));
    } else {
        assert_eq!(result, Ok(None));
    }
}

fn bash_at(path: &str) -> Shell {
    Shell {
        shell_type: ShellType::Bash,
        shell_path: PathBuf::from(path),
    }
}

#[test]
fn user_shell_override_takes_precedence_over_configured_shell() {
    let override_shell = Shell {
        shell_type: ShellType::Zsh,
        shell_path: PathBuf::from("/bin/zsh"),
    };

    let selected = select_session_shell(
        Some(override_shell.clone()),
        Some(bash_at(r"C:\Tools\sill\bash.exe")),
        || panic!("default shell must not be detected when an override is set"),
    );

    assert_eq!(selected, override_shell);
}

#[test]
fn configured_shell_is_used_without_override() {
    let configured = bash_at(r"C:\Tools\sill\bash.exe");

    let selected = select_session_shell(None, Some(configured.clone()), || {
        panic!("default shell must not be detected when a shell is configured")
    });

    assert_eq!(selected, configured);
}

#[test]
fn unset_configuration_keeps_platform_default() {
    let default = bash_at("/bin/bash");

    let selected = select_session_shell(None, None, || default.clone());

    assert_eq!(selected, default);
}
