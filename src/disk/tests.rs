/// Verifies that a new `Disks` can be created.
#[test]
fn check_disk_refresh_kind() {
    let r = crate::DiskRefreshKind::default();

    assert!(r.kind());
    assert!(r.storage());
    assert!(r.io_usage());
    assert!(!r.network());

    let r = crate::DiskRefreshKind::nothing();

    assert!(!r.kind());
    assert!(!r.storage());
    assert!(!r.io_usage());
    assert!(!r.network());

    let r = crate::DiskRefreshKind::everything();

    assert!(r.kind());
    assert!(r.storage());
    assert!(r.io_usage());
    assert!(r.network());
}
