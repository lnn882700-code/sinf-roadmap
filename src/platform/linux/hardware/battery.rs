use std::fs;

use crate::hardware::Battery;

use super::helpers::{read_trim, read_u32, read_u64};

pub(super) fn load() -> Vec<Battery> {
    let Ok(entries) = fs::read_dir("/sys/class/power_supply") else {
        return Vec::new();
    };
    entries
        .flatten()
        .filter_map(|entry| {
            let path = entry.path();
            if read_trim(&path.join("type")).as_deref() != Some("Battery") {
                return None;
            }
            let name = path.file_name()?.to_string_lossy().into_owned();
            Some(Battery {
                name,
                status: read_trim(&path.join("status")),
                capacity: read_trim(&path.join("capacity")).and_then(|s| s.parse().ok()),
                energy_now: read_u64(&path.join("energy_now")),
                energy_full: read_u64(&path.join("energy_full")),
                power_draw: read_u64(&path.join("power_now")),
                voltage: read_u64(&path.join("voltage_now")),
                cycle_count: read_u32(&path.join("cycle_count")),
                health: read_trim(&path.join("health")),
                manufacturer: read_trim(&path.join("manufacturer")),
                model: read_trim(&path.join("model_name")),
                serial: read_trim(&path.join("serial_number")),
                technology: read_trim(&path.join("technology")),
            })
        })
        .collect()
}
