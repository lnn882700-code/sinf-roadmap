use std::fs;

use crate::hardware::Display;

pub(super) fn load() -> Vec<Display> {
    let Ok(entries) = fs::read_dir("/sys/class/drm") else {
        return Vec::new();
    };
    let mut displays: Vec<Display> = entries
        .flatten()
        .filter_map(|entry| {
            let path = entry.path();
            let name = path.file_name()?.to_string_lossy().into_owned();
            if !name.contains('-') {
                return None;
            }
            let data = fs::read(path.join("edid")).ok()?;
            if data.len() > 64 * 1024 {
                return None;
            }
            parse_edid(&name, &data)
        })
        .collect();
    displays.sort_by(|a, b| a.name.cmp(&b.name));
    displays
}

#[cfg(all(feature = "fuzzing", target_os = "linux"))]
pub(super) fn fuzz_parse_edid(data: &[u8]) -> bool {
    parse_edid("fuzz", data).is_some()
}

fn parse_edid(name: &str, data: &[u8]) -> Option<Display> {
    if data.len() < 128 || data[..8] != [0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0x00] {
        return None;
    }
    let manufacturer = decode_pnp(data[8], data[9]);
    let product_code = u16::from_le_bytes([data[10], data[11]]);
    let serial = u32::from_le_bytes([data[12], data[13], data[14], data[15]]);
    let week = (data[16] != 0).then_some(data[16]);
    let year = (data[17] != 0).then_some(1990 + data[17] as u16);
    let width_mm = (data[21] != 0).then_some(data[21] as u16 * 10);
    let height_mm = (data[22] != 0).then_some(data[22] as u16 * 10);
    let mut model = None;
    for offset in (54..126).step_by(18) {
        if data[offset] == 0 && data[offset + 1] == 0 && data[offset + 3] == 0xfc {
            let text = &data[offset + 5..offset + 18];
            let text: String = text
                .iter()
                .copied()
                .take_while(|b| *b != 0 && *b != b'\n')
                .map(char::from)
                .collect();
            let text = text.trim().to_string();
            if !text.is_empty() {
                model = Some(text);
            }
            break;
        }
    }
    Some(Display {
        name: name.to_string(),
        manufacturer,
        product_code: Some(product_code),
        serial: (serial != 0).then_some(serial),
        week,
        year,
        width_mm,
        height_mm,
        model,
    })
}

fn decode_pnp(high: u8, low: u8) -> Option<String> {
    let value = u16::from_be_bytes([high, low]);
    let letters = [
        ((value >> 10) & 0x1f) as u8,
        ((value >> 5) & 0x1f) as u8,
        (value & 0x1f) as u8,
    ];
    if letters.iter().any(|v| !(1..=26).contains(v)) {
        return None;
    }
    Some(
        letters
            .into_iter()
            .map(|v| (b'A' + v - 1) as char)
            .collect(),
    )
}

#[cfg(test)]
mod tests {
    use super::parse_edid;

    #[test]
    fn parse_edid_does_not_panic_on_garbage() {
        for len in [0, 1, 7, 8, 127, 128, 129, 256] {
            let _ = parse_edid("bad", &vec![0xff; len]);
        }
    }

    #[test]
    fn parse_edid_does_not_panic_on_random_data() {
        let mut state = 0x9e37_79b9_u32;
        for len in 0..512 {
            let mut data = vec![0_u8; len];
            for byte in &mut data {
                state = state.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
                *byte = (state >> 24) as u8;
            }
            let _ = parse_edid("random", &data);
        }
    }

    #[test]
    fn parses_edid_header_and_model() {
        let mut data = [0u8; 128];
        data[..8].copy_from_slice(&[0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0x00]);
        // Manufacturer "DEL".
        data[8] = 0x10;
        data[9] = 0xac;
        data[10] = 0x34;
        data[11] = 0x12;
        data[16] = 20;
        data[17] = 30;
        data[21] = 52;
        data[22] = 32;
        let offset = 54;
        data[offset + 3] = 0xfc;
        data[offset + 5..offset + 15].copy_from_slice(b"Test Panel");
        let display = parse_edid("card0-eDP-1", &data).unwrap();
        assert_eq!(display.manufacturer.as_deref(), Some("DEL"));
        assert_eq!(display.model.as_deref(), Some("Test Panel"));
        assert_eq!(display.year, Some(2020));
        assert_eq!(display.width_mm, Some(520));
    }
}
