use std::cmp::Ordering;

use crate::{Gid, Uid, UserInner};

use super::Group;

/// Information about a user.
pub struct User {
    pub(crate) inner: UserInner,
}

impl PartialEq for User {
    fn eq(&self, other: &Self) -> bool {
        self.id() == other.id()
            && self.group_id() == other.group_id()
            && self.name() == other.name()
    }
}

impl Eq for User {}

impl PartialOrd for User {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for User {
    fn cmp(&self, other: &Self) -> Ordering {
        self.name().cmp(other.name())
    }
}

impl User {
    /// Returns the user ID.
    pub fn id(&self) -> &Uid {
        self.inner.id()
    }

    /// Returns the group ID of the user.
    pub fn group_id(&self) -> Gid {
        self.inner.group_id()
    }

    /// Returns the user name.
    pub fn name(&self) -> &str {
        self.inner.name()
    }

    /// Returns the groups the user belongs to.
    pub fn groups(&self) -> Vec<Group> {
        self.inner.groups()
    }
}
