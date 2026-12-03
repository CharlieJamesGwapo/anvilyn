use anvilyn_core::Config;
use anvilyn_policy::Policy;

#[test]
fn limited_read_refuses_oversized_sources_without_truncating_or_expanding_owner_bounds() {
    let root = tempfile::tempdir().unwrap();
    std::fs::write(root.path().join("source.txt"), b"0123456789").unwrap();
    let mut config = Config::default_at(root.path()).unwrap();
    config.limits.max_file_bytes = 8;
    let policy = Policy::new(&config).unwrap();
    assert!(policy.read_bytes_limited("source.txt", 100).is_err());
    assert!(policy.read_bytes_limited("source.txt", 4).is_err());
    assert!(policy.read_bytes_limited("source.txt", 0).is_err());
    std::fs::write(root.path().join("source.txt"), b"1234").unwrap();
    assert_eq!(policy.read_bytes_limited("source.txt", 4).unwrap(), b"1234");
    assert!(policy.read_bytes_limited("../source.txt", 4).is_err());
    assert_eq!(
        std::fs::read(root.path().join("source.txt")).unwrap(),
        b"1234"
    );
}

#[test]
fn limited_listing_counts_excluded_physical_entries_and_applies_the_tighter_limit() {
    let root = tempfile::tempdir().unwrap();
    for index in 0..20 {
        std::fs::write(root.path().join(format!(".env-{index}")), "private").unwrap();
    }
    let mut config = Config::default_at(root.path()).unwrap();
    config.limits.max_entries = 5;
    let policy = Policy::new(&config).unwrap();
    for (requested, cap) in [(3, 3), (100, 5)] {
        let listing = policy.list_dir_with_limit(".", requested).unwrap();
        assert!(listing.entries.is_empty());
        assert!(listing.truncated);
        assert_eq!(listing.examined, cap + 1);
    }
    assert!(policy.list_dir_with_limit(".", 0).is_err());
    assert!(policy.list_dir_with_limit("../", 2).is_err());
}
