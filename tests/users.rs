#![cfg(feature = "user")]

use sinf::user::{Groups, Users};

mod common;

// This test verifies that users are not loaded by default.
#[test]
fn test_users() {
    let Some(mut users) = common::skip_unsupported(Users::new()) else {
        return;
    };
    assert_eq!(users.iter().count(), 0);
    users.refresh();
    assert!(users.iter().count() > 0);
    let count = users.first().unwrap().groups().iter().len();
    for _ in 1..10 {
        assert!(users.first().unwrap().groups().iter().len() == count)
    }
}

// This test verifies that groups are listed, in particular on Windows.
#[test]
fn test_groups() {
    let Some(mut groups) = common::skip_unsupported(Groups::new()) else {
        return;
    };
    groups.refresh();
    assert!(groups.len() > 1);
}
