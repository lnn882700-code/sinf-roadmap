use std::sync::OnceLock;

use libc::devstat_getversion;
use std::ptr::null_mut;

use crate::sys::ffi::{DEVSTAT_READ, DEVSTAT_WRITE, geom_stats_open};
use crate::sys::utils::c_buf_to_utf8_str;

use super::geom::GeomSnapshot;
use super::values::GetValues;

unsafe fn initialize_geom() -> Result<(), ()> {
    let version = unsafe { devstat_getversion(null_mut()) };
    if version != 6 {
        // Only devstat version 6 is handled for now.
        sinf_debug!("version {version} of devstat is not supported");
        return Err(());
    }
    let r = unsafe { geom_stats_open() };
    if r != 0 {
        sinf_debug!("`geom_stats_open` failed: {r}");
        Err(())
    } else {
        Ok(())
    }
}

pub(super) unsafe fn refresh_disk_io<T: GetValues>(disks: &mut [T]) {
    static GEOM_STATS: OnceLock<Result<(), ()>> = OnceLock::new();

    if GEOM_STATS
        .get_or_init(|| unsafe { initialize_geom() })
        .is_err()
    {
        return;
    }
    let snap = unsafe { GeomSnapshot::new() };
    let Some(mut snap) = snap else {
        return;
    };
    for device in snap.iter() {
        let device = unsafe { device.devstat.as_ref() };
        let Some(device_name) = c_buf_to_utf8_str(&device.device_name) else {
            continue;
        };
        let dev_stat_name = format!("{device_name}{}", device.unit_number);

        for disk in disks
            .iter_mut()
            .filter(|d| d.dev_id().is_some_and(|id| *id == dev_stat_name))
        {
            disk.update_old();
            *disk.get_read() = device.bytes[DEVSTAT_READ];
            *disk.get_written() = device.bytes[DEVSTAT_WRITE];
        }
    }

    // thread_local!

    // DEV_INFO.with_borrow_mut(|dev_info| { let Some(stat_info) = dev_info.get_devs() else { return };

    // let numdevs = (*dinfo).numdevs; if numdevs < 0 {

    // for disk in disks.iter_mut().filter(|d| d.dev_id().is_some_and(|id| *id == dev_stat_name)) { disk.update_old();
}
