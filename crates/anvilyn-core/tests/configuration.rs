use anvilyn_core::{Config, Lifecycle, State, TOOLS};
use std::fs;

#[test]
fn defaults_are_read_only_and_bounded() {
    let dir = tempfile::tempdir().unwrap();
    let config = Config::default_at(dir.path()).unwrap();
    assert!(config.filesystem.read_only);
    assert!(config.permissions.file_read);
    assert!(!config.permissions.file_write);
    assert!(!config.permissions.shell_execution);
    assert_eq!(config.permissions.capabilities.len(), 10);
    assert!(
        config
            .permissions
            .capabilities
            .contains(&"project_context".into())
    );
    assert_eq!(TOOLS.len(), 10);
    assert_eq!(config.limits.max_depth, 6);
    assert_eq!(config.limits.max_entries, 1000);
    assert_eq!(config.limits.max_file_bytes, 262144);
}

#[test]
fn root_is_relative_to_configuration_not_process_directory() {
    let dir = tempfile::tempdir().unwrap();
    fs::create_dir(dir.path().join("project")).unwrap();
    let path = dir.path().join("anvilyn.toml");
    fs::write(&path, "[filesystem]\nroot = 'project'\n").unwrap();
    let config = Config::load(&path).unwrap();
    assert_eq!(
        config.filesystem.root,
        dir.path().join("project").canonicalize().unwrap()
    );
}

#[test]
fn malformed_unknown_and_privileged_configuration_are_rejected() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("anvilyn.toml");
    for input in [
        "[broken",
        "unknown = true",
        "[permissions]\nmisspelled = true",
        "[permissions]\nfile_write = true",
        "[permissions]\nshell_execution = true",
        "[permissions]\nnetwork_access = true",
        "[permissions]\ngit_commit = true",
        "[filesystem]\nread_only = false",
        "[approval]\nrequire_before_write = false",
        "[approval]\nrequire_before_execute = false",
        "[limits]\nmax_depth = 100",
        "[permissions]\ncapabilities = ['run_shell']",
        "[filesystem]\nroot = '..'",
    ] {
        fs::write(&path, input).unwrap();
        assert!(Config::load(&path).is_err(), "accepted {input}");
    }
}

#[test]
fn parse_errors_do_not_disclose_secret_values() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("anvilyn.toml");
    fs::write(&path, "unknown = 'super-secret-value'\n").unwrap();
    let error = Config::load(&path).unwrap_err();
    assert!(!error.to_string().contains("super-secret-value"));
    assert_eq!(error.code(), "configuration_error");
}

#[test]
fn configuration_can_only_reduce_capabilities() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("anvilyn.toml");
    fs::write(
        &path,
        "[permissions]\ncapabilities = ['project_inspect']\nfile_read = false\n",
    )
    .unwrap();
    let config = Config::load(&path).unwrap();
    assert_eq!(config.permissions.capabilities, ["project_inspect"]);
    assert!(!config.permissions.file_read);
}

#[test]
fn lifecycle_is_explicit_and_cannot_restart_after_shutdown() {
    let mut lifecycle = Lifecycle::new();
    assert_eq!(lifecycle.health().state, State::Starting);
    assert!(!lifecycle.health().ready);
    lifecycle.mark_ready().unwrap();
    assert_eq!(lifecycle.health().state, State::Ready);
    lifecycle.shutdown();
    lifecycle.shutdown();
    assert_eq!(lifecycle.health().state, State::Stopped);
    assert!(lifecycle.mark_ready().is_err());
}

#[cfg(unix)]
#[test]
fn configuration_symlinks_are_rejected() {
    use std::os::unix::fs::symlink;
    let dir = tempfile::tempdir().unwrap();
    fs::write(dir.path().join("actual.toml"), "").unwrap();
    symlink("actual.toml", dir.path().join("anvilyn.toml")).unwrap();
    assert!(Config::load(&dir.path().join("anvilyn.toml")).is_err());
}
