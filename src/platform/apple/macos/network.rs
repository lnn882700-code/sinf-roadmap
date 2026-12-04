use std::collections::{HashMap, hash_map};
use std::ffi::{OsString, c_char};
use std::mem::{MaybeUninit, size_of};
use std::os::unix::ffi::OsStringExt;
use std::ptr::null_mut;

use libc::{
    CTL_NET, IFDATA_GENERAL, IFF_RUNNING, IFF_UP, IFMIB_IFDATA, IFNAMSIZ, NET_RT_IFLIST2,
    NETLINK_GENERIC, PF_LINK, PF_ROUTE, RTM_IFINFO2, if_data64, if_indextoname, if_msghdr,
    if_msghdr2, ifmibdata, strlen, sysctl,
};

use crate::platform::network_data::{NetworkDataInner, NetworkSnapshot};
use crate::{InterfaceOperationalState, NetworkData};

#[allow(clippy::cast_ptr_alignment)]
#[allow(clippy::uninit_vec)]
#[allow(clippy::needless_late_init)]
pub(crate) fn update_networks(interfaces: &mut HashMap<OsString, NetworkData>) {
    let mib = &mut [CTL_NET, PF_ROUTE, 0, 0, NET_RT_IFLIST2, 0];
    let mib2 = &mut [
        CTL_NET,
        PF_LINK,
        NETLINK_GENERIC,
        IFMIB_IFDATA,
        0,
        IFDATA_GENERAL,
    ];

    let mut len = 0;
    unsafe {
        if sysctl(
            mib.as_mut_ptr(),
            mib.len() as _,
            null_mut(),
            &mut len,
            null_mut(),
            0,
        ) < 0
        {
            return;
        }
        let mut buf = Vec::with_capacity(len);
        buf.set_len(len);
        if sysctl(
            mib.as_mut_ptr(),
            mib.len() as _,
            buf.as_mut_ptr(),
            &mut len,
            null_mut(),
            0,
        ) < 0
        {
            return;
        }
        let buf = buf.as_ptr() as *const c_char;
        let limit = buf.add(len);
        let mut next = buf;

        while next < limit {
            let ifm = next as *const if_msghdr;
            next = next.offset((*ifm).ifm_msglen as isize);
            if (*ifm).ifm_type != RTM_IFINFO2 as u8 {
                continue;
            }

            let mut name = vec![0u8; IFNAMSIZ + 6];
            let if2m: *const if_msghdr2 = ifm as *const if_msghdr2;
            let pname = if_indextoname((*if2m).ifm_index as _, name.as_mut_ptr() as _);
            if pname.is_null() {
                continue;
            }
            name.set_len(strlen(pname));
            let name = OsString::from_vec(name);
            let mtu = (*if2m).ifm_data.ifi_mtu as u64;

            let baudrate = (*if2m).ifm_data.ifi_baudrate;
            let link_speed = (baudrate != 0).then_some(baudrate);
            let operational_state = InterfaceOperationalState::from_flags((*if2m).ifm_flags);

            // The previous sysctl caps the data size at 32 bits, so read the full counters.
            let mut mib_data: MaybeUninit<ifmibdata> = MaybeUninit::uninit();
            mib2[4] = (*if2m).ifm_index as _;
            let ret = sysctl(
                mib2.as_mut_ptr(),
                mib2.len() as _,
                mib_data.as_mut_ptr() as *mut _,
                &mut size_of::<ifmibdata>(),
                null_mut(),
                0,
            );

            match interfaces.entry(name) {
                hash_map::Entry::Occupied(mut entry) => {
                    let interface = &mut entry.get_mut().inner;
                    if ret < 0 {
                        sinf_debug!(
                            "Cannot get network interface data usage: sysctl failed: {ret}"
                        );
                        interface.update_metadata(mtu, link_speed, link_speed, operational_state);
                    } else {
                        let data = mib_data.assume_init();
                        interface.update(
                            snapshot(&data.ifmd_data),
                            mtu,
                            link_speed,
                            link_speed,
                            operational_state,
                        );
                    }
                }
                hash_map::Entry::Vacant(entry) => {
                    let snapshot = if ret < 0 {
                        sinf_debug!(
                            "Cannot get network interface data usage: sysctl failed: {ret}"
                        );
                        NetworkSnapshot::default()
                    } else {
                        snapshot(&mib_data.assume_init().ifmd_data)
                    };
                    entry.insert(NetworkData {
                        inner: NetworkDataInner::new(
                            snapshot,
                            mtu,
                            link_speed,
                            link_speed,
                            operational_state,
                        ),
                    });
                }
            }
        }
    }
}

fn snapshot(data: &if_data64) -> NetworkSnapshot {
    NetworkSnapshot::new(
        data.ifi_ibytes,
        data.ifi_obytes,
        data.ifi_ipackets,
        data.ifi_opackets,
        data.ifi_ierrors,
        data.ifi_oerrors,
    )
}

impl InterfaceOperationalState {
    fn from_flags(flags: core::ffi::c_int) -> Self {
        // Based on the BSD version in `src/platform/bsd/network/mod.rs`.
        if (flags & IFF_RUNNING) != 0 {
            if (flags & IFF_UP) != 0 {
                Self::Up
            } else {
                Self::Dormant
            }
        } else {
            Self::Down
        }
    }
}
