/// A connected display.
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Display {
    /// Connector name.
    pub name: String,
    /// Manufacturer PNP ID.
    pub manufacturer: Option<String>,
    /// Product code.
    pub product_code: Option<u16>,
    /// Serial number.
    pub serial: Option<u32>,
    /// Manufacturing week.
    pub week: Option<u8>,
    /// Manufacturing year.
    pub year: Option<u16>,
    /// Physical width in mm.
    pub width_mm: Option<u16>,
    /// Physical height in mm.
    pub height_mm: Option<u16>,
    /// Display model name.
    pub model: Option<String>,
}
