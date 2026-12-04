use crate::InterfaceOperationalState;

impl InterfaceOperationalState {
    pub(crate) fn from_flag(flags: core::ffi::c_int, link_state: core::ffi::c_int) -> Self {
        // https://github.com/freebsd/freebsd-src/blob/7e7d4e711ff94d114c93fd522d4125aa9bd9f5cd/contrib/bsnmp/snmp_mibII/mibII_interfaces.c#L283-L298
        if (flags & libc::IFF_RUNNING) != 0 {
            if link_state != libc::LINK_STATE_UP {
                InterfaceOperationalState::Dormant
            } else {
                InterfaceOperationalState::Up
            }
        } else {
            InterfaceOperationalState::Down
        }
    }
}
