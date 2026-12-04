mod state;

use std::collections::HashMap;
use std::ffi::OsString;

use crate::NetworkData;

pub(crate) use crate::platform::network_data::NetworkDataInner;

pub(crate) fn remove_stale(
    interfaces: &mut HashMap<OsString, NetworkData>,
    remove_not_listed_interfaces: bool,
) {
    if remove_not_listed_interfaces {
        interfaces.retain(|_, interface| {
            if !interface.inner.updated {
                return false;
            }
            interface.inner.updated = false;
            true
        });
    } else {
        for interface in interfaces.values_mut() {
            interface.inner.updated = false;
        }
    }
}
