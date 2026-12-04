use std::fs;
use std::path::Path;

use crate::hardware::UsbDevice;

use super::helpers::{read_hex_u16, read_link_name, read_trim, read_u8};

pub(super) fn load() -> Vec<UsbDevice> {
    load_from(Path::new("/sys/bus/usb/devices"))
}

fn load_from(root: &Path) -> Vec<UsbDevice> {
    let Ok(entries) = fs::read_dir(root) else {
        return Vec::new();
    };
    let mut devices: Vec<UsbDevice> = entries
        .flatten()
        .map(|entry| entry.path())
        .filter_map(|path| {
            let name = path.file_name()?.to_string_lossy();
            if name.contains(':') {
                return None;
            }
            Some(UsbDevice {
                bus: read_u8(&path.join("busnum"))?,
                device: read_u8(&path.join("devnum"))?,
                vendor_id: read_hex_u16(&path.join("idVendor"))?,
                product_id: read_hex_u16(&path.join("idProduct"))?,
                manufacturer: read_trim(&path.join("manufacturer")),
                product: read_trim(&path.join("product")),
                serial: read_trim(&path.join("serial")),
                class: read_u8(&path.join("bDeviceClass")).unwrap_or(0),
                speed: read_trim(&path.join("speed")).and_then(|s| s.parse().ok()),
                version: read_trim(&path.join("version")),
                driver: read_link_name(&path.join("driver")),
            })
        })
        .collect();
    devices.sort_by_key(|d| (d.bus, d.device));
    devices
}

#[cfg(test)]
mod tests {
    use std::fs;

    #[test]
    fn parses_usb_entries_and_skips_interfaces() {
        let root = tempfile::tempdir().unwrap();
        let device = root.path().join("1-1");
        fs::create_dir(&device).unwrap();
        for (name, value) in [
            ("busnum", "1"),
            ("devnum", "2"),
            ("idVendor", "1d6b"),
            ("idProduct", "0002"),
            ("bDeviceClass", "09"),
            ("speed", "480"),
        ] {
            fs::write(device.join(name), value).unwrap();
        }
        fs::create_dir(root.path().join("1-1:1.0")).unwrap();

        let devices = super::load_from(root.path());
        assert_eq!(devices.len(), 1);
        let device = &devices[0];
        assert_eq!(device.bus, 1);
        assert_eq!(device.device, 2);
        assert_eq!(device.vendor_id, 0x1d6b);
        assert_eq!(device.product_id, 0x0002);
        assert_eq!(device.speed, Some(480.0));
    }
}
