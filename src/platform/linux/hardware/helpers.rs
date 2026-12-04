use std::fs;
use std::path::Path;

pub(super) fn read_trim(path: &Path) -> Option<String> {
    let value = fs::read_to_string(path).ok()?;
    let value = value.trim();
    if value.is_empty() {
        None
    } else {
        Some(value.to_string())
    }
}

pub(super) fn read_u64(path: &Path) -> Option<u64> {
    read_trim(path)?.parse().ok()
}

pub(super) fn read_u32(path: &Path) -> Option<u32> {
    read_trim(path)?.parse().ok()
}

pub(super) fn read_u8(path: &Path) -> Option<u8> {
    read_trim(path)?.parse().ok()
}

pub(super) fn read_bool(path: &Path) -> Option<bool> {
    match read_trim(path)?.as_str() {
        "1" => Some(true),
        "0" => Some(false),
        _ => None,
    }
}

pub(super) fn read_hex_u8(path: &Path) -> Option<u8> {
    u8::from_str_radix(read_trim(path)?.trim_start_matches("0x"), 16).ok()
}

pub(super) fn read_hex_u16(path: &Path) -> Option<u16> {
    u16::from_str_radix(read_trim(path)?.trim_start_matches("0x"), 16).ok()
}

pub(super) fn read_hex_u32(path: &Path) -> Option<u32> {
    u32::from_str_radix(read_trim(path)?.trim_start_matches("0x"), 16).ok()
}

pub(super) fn read_link_name(path: &Path) -> Option<String> {
    fs::read_link(path)
        .ok()?
        .file_name()
        .map(|name| name.to_string_lossy().into_owned())
}
