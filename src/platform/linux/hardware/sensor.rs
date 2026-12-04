use std::fs;
use std::path::Path;

use crate::hardware::{Sensor, SensorKind};

use super::helpers::{read_trim, read_u64};

pub(super) fn load() -> Vec<Sensor> {
    let Ok(entries) = fs::read_dir("/sys/class/hwmon") else {
        return Vec::new();
    };
    let mut sensors = Vec::new();
    for entry in entries.flatten() {
        let path = entry.path();
        let device = read_trim(&path.join("name")).unwrap_or_else(|| "hwmon".to_string());
        let Some(hwmon) = path.file_name().and_then(|n| n.to_str()) else {
            continue;
        };
        collect(&path, hwmon, &device, &mut sensors);
    }
    sensors.sort_by(|a, b| a.id.cmp(&b.id));
    sensors
}

fn collect(path: &Path, hwmon: &str, device: &str, out: &mut Vec<Sensor>) {
    let Ok(entries) = fs::read_dir(path) else {
        return;
    };
    for entry in entries.flatten() {
        let file_name = entry.file_name().to_string_lossy().into_owned();
        let Some((prefix, channel)) = parse_name(&file_name) else {
            continue;
        };
        let channel_path = path.join(&file_name);
        let Some(raw) = read_u64(&channel_path) else {
            continue;
        };
        let label = read_trim(&path.join(format!("{prefix}{channel}_label")))
            .unwrap_or_else(|| format!("{prefix}{channel}"));
        let (kind, value) = match prefix {
            "temp" => (SensorKind::Temperature, raw as f32 / 1000.0),
            "fan" => (SensorKind::Fan, raw as f32),
            "in" => (SensorKind::Voltage, raw as f32 / 1000.0),
            "curr" => (SensorKind::Current, raw as f32 / 1000.0),
            "power" => (SensorKind::Power, raw as f32 / 1_000_000.0),
            _ => (SensorKind::Other, raw as f32),
        };
        let max = read_u64(&path.join(format!("{prefix}{channel}_max"))).map(|v| scale(kind, v));
        let critical = match prefix {
            "temp" => {
                read_u64(&path.join(format!("{prefix}{channel}_crit"))).map(|v| scale(kind, v))
            }
            _ => None,
        };
        out.push(Sensor {
            id: format!("{hwmon}_{file_name}"),
            device: device.to_string(),
            label,
            kind,
            value,
            max,
            critical,
        });
    }
}

fn parse_name(name: &str) -> Option<(&str, &str)> {
    let stem = name.strip_suffix("_input")?;
    let split = stem.find(|c: char| c.is_ascii_digit())?;
    let (prefix, channel) = stem.split_at(split);
    matches!(prefix, "temp" | "fan" | "in" | "curr" | "power").then_some((prefix, channel))
}

fn scale(kind: SensorKind, value: u64) -> f32 {
    match kind {
        SensorKind::Temperature | SensorKind::Voltage | SensorKind::Current => {
            value as f32 / 1000.0
        }
        SensorKind::Power => value as f32 / 1_000_000.0,
        _ => value as f32,
    }
}
