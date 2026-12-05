mod battery;
mod display;
mod dmi;
mod helpers;
mod network;
mod pci;
mod sensor;
mod storage;
mod usb;

use crate::Error;
use crate::hardware::Hardware;

#[cfg(all(feature = "fuzzing", target_os = "linux"))]
pub(crate) fn fuzz_dmi(data: &[u8]) -> usize {
    dmi::fuzz_parse_memory(data)
}

#[cfg(all(feature = "fuzzing", target_os = "linux"))]
pub(crate) fn fuzz_edid(data: &[u8]) -> bool {
    display::fuzz_parse_edid(data)
}

pub(crate) fn load() -> Result<Hardware, Error> {
    Ok(Hardware {
        bios: dmi::bios(),
        board: dmi::board(),
        chassis: dmi::chassis(),
        memory_devices: dmi::memory_devices(),
        network_devices: network::load(),
        pci_devices: pci::load(),
        usb_devices: usb::load(),
        batteries: battery::load(),
        sensors: sensor::load(),
        displays: display::load(),
        storage_devices: storage::load(),
    })
}
