#[test]
fn lookup_known_vendor() {
    assert_eq!(super::gpu_vendor_name(0x10de), Some("NVIDIA Corporation"));
    assert_eq!(super::gpu_vendor_name(0), None);
}

#[test]
fn lookup_unknown_vendor() {
    assert_eq!(super::gpu_vendor_name(0xffff_ffff), None);
}

#[test]
fn lookup_range_boundaries() {
    assert_eq!(super::gpu_vendor_name(0x1000), Some("Broadcom / LSI"));
    assert!(super::gpu_vendor_name(0x13ff).is_some());
    assert_eq!(super::gpu_vendor_name(0x1400), Some("Artx Inc"));
    assert_eq!(super::gpu_vendor_name(0x8086), Some("Intel Corporation"));
}
