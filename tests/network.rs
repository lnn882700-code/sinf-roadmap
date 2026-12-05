// This test verifies that networks are not loaded by default.

#![cfg(feature = "network")]

use sinf::network::Networks;

mod common;

#[test]
fn test_networks() {
    let Some(mut networks) = common::skip_unsupported(Networks::new()) else {
        return;
    };
    assert_eq!(networks.len(), 0);
    networks.refresh(false);
    assert_ne!(networks.len(), 0);
}

#[test]
fn test_mac_addr() {
    let Some(mut networks) = common::skip_unsupported(Networks::new()) else {
        return;
    };
    networks.refresh(false);
    assert_ne!(networks.len(), 0);
    assert!(
        networks
            .iter()
            .any(|(_, n)| !n.mac_address().is_unspecified()),
        "no interface reported a MAC address"
    );
}
