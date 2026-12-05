/// Sensor kind.
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SensorKind {
    /// Temperature in °C.
    Temperature,
    /// Fan speed in RPM.
    Fan,
    /// Voltage in V.
    Voltage,
    /// Current in A.
    Current,
    /// Power in W.
    Power,
    /// Other.
    Other,
}

/// A hardware sensor.
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[derive(Debug, Clone, PartialEq)]
pub struct Sensor {
    /// Stable sensor identifier.
    pub id: String,
    /// Device name.
    pub device: String,
    /// Sensor label.
    pub label: String,
    /// Sensor kind.
    pub kind: SensorKind,
    /// Current value.
    pub value: f32,
    /// Maximum value.
    pub max: Option<f32>,
    /// Critical value.
    pub critical: Option<f32>,
}
