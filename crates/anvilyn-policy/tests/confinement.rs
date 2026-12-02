use anvilyn_core::Config;
use anvilyn_policy::Policy;
use std::fs;

fn fixture() -> (tempfile::TempDir, Policy) {
    let dir = tempfile::tempdir().unwrap();
    fs::write(dir.path().join("public.txt"), "hello").unwrap();
    let policy = Policy::new(&Config::default_at(dir.path()).unwrap()).unwrap();
    (dir, policy)
}

#[test]
fn reads_public_files_and_lists_safe_entries() {
    let (_dir, policy) = fixture();
    assert_eq!(policy.read_text("public.txt").unwrap(), "hello");
    let entries = policy.list_dir(".").unwrap();
    assert_eq!(entries.len(), 1);
    assert_eq!(entries[0].path, "public.txt");
    assert!(!entries[0].is_dir);
}

#[test]
fn denies_traversal_absolute_and_portability_ambiguities() {
    let (_dir, policy) = fixture();
    for path in [
        "../public.txt",
        "/etc/passwd",
        "a/../../public.txt",
        "C:\\Windows\\file",
        "a\\..\\public.txt",
        "a//public.txt",
        "./public.txt",
        "",
        "file\nname",
    ] {
        assert!(policy.read_text(path).is_err(), "accepted {path:?}");
    }
}

#[test]
fn sensitive_components_are_hidden_and_unreadable() {
    let (dir, policy) = fixture();
    for name in [
        ".env",
        ".env.local",
        "secret.key",
        "id_rsa",
        "credentials.json",
        "auth.json",
    ] {
        fs::write(dir.path().join(name), "sensitive").unwrap();
        assert!(policy.read_text(name).is_err(), "read {name}");
    }
    for name in [".git", ".anvilyn", "secrets", "node_modules", "target"] {
        fs::create_dir(dir.path().join(name)).unwrap();
        fs::write(dir.path().join(name).join("innocent.txt"), "sensitive").unwrap();
        assert!(policy.read_text(&format!("{name}/innocent.txt")).is_err());
        assert!(policy.list_dir(name).is_err());
    }
    let names: Vec<_> = policy
        .list_dir(".")
        .unwrap()
        .into_iter()
        .map(|e| e.path)
        .collect();
    assert_eq!(names, ["public.txt"]);
}

#[test]
fn owner_config_cannot_enable_mutations_and_allowlist_is_enforced() {
    let (dir, _) = fixture();
    let mut config = Config::default_at(dir.path()).unwrap();
    config.permissions.capabilities = vec!["project_tree".into()];
    let policy = Policy::new(&config).unwrap();
    assert!(policy.authorize("project_tree").is_ok());
    assert!(policy.authorize("project_inspect").is_err());
    assert!(policy.authorize("shell_execute").is_err());
    config.permissions.file_write = true;
    assert!(Policy::new(&config).is_err());
}

#[test]
fn disabling_file_read_applies_at_every_access_boundary() {
    let (dir, _) = fixture();
    let mut config = Config::default_at(dir.path()).unwrap();
    config.permissions.file_read = false;
    let policy = Policy::new(&config).unwrap();
    assert!(policy.read_text("public.txt").is_err());
    assert!(policy.list_dir(".").is_err());
}

#[test]
fn file_size_and_configured_exclusions_are_enforced() {
    let (dir, _) = fixture();
    fs::write(dir.path().join("ignored.txt"), "ignored").unwrap();
    let mut config = Config::default_at(dir.path()).unwrap();
    config.limits.max_file_bytes = 4;
    config.filesystem.excluded.push("ignored.*".into());
    let policy = Policy::new(&config).unwrap();
    assert!(policy.read_text("public.txt").is_err());
    assert!(policy.read_text("ignored.txt").is_err());
    let entries = policy.list_dir(".").unwrap();
    assert_eq!(entries.len(), 1);
}

#[cfg(unix)]
#[test]
fn denies_external_internal_and_sensitive_symlink_aliases() {
    use std::os::unix::fs::symlink;
    let (dir, policy) = fixture();
    let outside = tempfile::tempdir().unwrap();
    fs::write(outside.path().join("private.txt"), "outside").unwrap();
    fs::create_dir(dir.path().join("secrets")).unwrap();
    fs::write(dir.path().join("secrets/private.txt"), "inside").unwrap();
    symlink(outside.path(), dir.path().join("escape")).unwrap();
    symlink("public.txt", dir.path().join("alias.txt")).unwrap();
    symlink("secrets", dir.path().join("alias-directory")).unwrap();
    for path in [
        "escape/private.txt",
        "alias.txt",
        "alias-directory/private.txt",
    ] {
        assert!(policy.read_text(path).is_err(), "read {path}");
    }
    assert_eq!(policy.list_dir(".").unwrap().len(), 1);
}

#[cfg(unix)]
#[test]
fn nonregular_files_are_rejected_before_reading() {
    use std::os::unix::net::UnixListener;
    let (dir, policy) = fixture();
    let _listener = UnixListener::bind(dir.path().join("socket")).unwrap();
    assert!(policy.read_text("socket").is_err());
    assert_eq!(policy.list_dir(".").unwrap().len(), 1);
}

#[test]
fn exclusion_globs_cover_case_aliases_and_all_ancestors() {
    let (dir, _) = fixture();
    fs::create_dir(dir.path().join("Restricted")).unwrap();
    fs::write(dir.path().join("Restricted/private.txt"), "private").unwrap();
    let mut config = Config::default_at(dir.path()).unwrap();
    config.filesystem.excluded = vec!["restricted".into()];
    let policy = Policy::new(&config).unwrap();
    assert!(!policy.is_visible("Restricted/private.txt"));
    assert!(policy.read_text("Restricted/private.txt").is_err());
    assert_eq!(policy.list_dir(".").unwrap().len(), 1);
}

#[test]
fn missing_paths_are_visible_only_when_lexically_safe() {
    let (_dir, policy) = fixture();
    assert!(policy.is_visible("deleted/file.rs"));
    assert!(!policy.is_visible("deleted/.env.local"));
    assert!(!policy.is_visible("deleted/../outside"));
}

#[test]
fn invalid_globs_and_duplicate_capabilities_are_rejected() {
    let (dir, _) = fixture();
    let mut config = Config::default_at(dir.path()).unwrap();
    config.filesystem.excluded = vec!["[".into()];
    assert!(Policy::new(&config).is_err());
    config.filesystem.excluded.clear();
    config.permissions.capabilities = vec!["project_tree".into(), "project_tree".into()];
    assert!(Policy::new(&config).is_err());
}

#[test]
fn bounded_listing_reports_truncation_instead_of_silent_omission() {
    let (dir, _) = fixture();
    for number in 0..5 {
        fs::write(dir.path().join(format!("file{number}.txt")), "file").unwrap();
    }
    let mut config = Config::default_at(dir.path()).unwrap();
    config.limits.max_entries = 3;
    let policy = Policy::new(&config).unwrap();
    let listing = policy.list_dir_bounded(".").unwrap();
    assert!(listing.truncated);
    assert!(listing.entries.len() <= 3);
    assert!(policy.list_dir(".").is_err());
}

#[test]
fn bounded_binary_reads_are_available_without_weakening_text_validation() {
    let (dir, policy) = fixture();
    fs::write(dir.path().join("image.bin"), [0xFF, 0x00, 0x01]).unwrap();
    assert_eq!(policy.read_bytes("image.bin").unwrap(), [0xFF, 0x00, 0x01]);
    assert!(policy.read_text("image.bin").is_err());
    assert!(policy.read_bytes(".env").is_err());
}
