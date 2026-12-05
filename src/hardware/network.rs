/// A network interface.
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NetworkDevice {
    /// Interface name.
    pub name: String,
    /// Bound driver.
    pub driver: Option<String>,
    /// Parent PCI address.
    pub pci_address: Option<String>,
    /// Whether the interface is virtual.
    pub virtual_device: bool,
}
